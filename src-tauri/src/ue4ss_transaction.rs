//! PM-12I bounded UE4SS update transaction reused by PM-18.
//!
//! This module owns the bounded UE4SS update mechanics reused by PM-18.
//! Callers must supply an operation-bound plan and verified archive.  The
//! production command layer owns approval and runtime gates; this module does
//! not infer ownership or accept renderer-provided operations.

use crate::palschema_transaction;
use crate::transaction;
use crate::ue4ss_management::{Ue4ssPackageMember, Ue4ssUpdatePlan};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const PLAN_SCHEMA: &str = "palguard.pm12h.ue4ss-update-plan.v1";
const MAX_PATH_LENGTH: usize = 512;
static WORKSPACE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FailurePoint {
    None,
    MidApply,
    BeforeCommit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FileState {
    size: u64,
    sha256: String,
    identity: String,
}

#[derive(Debug, Clone)]
struct ArchiveFile {
    entry_type: String,
    size: u64,
    sha256: String,
    bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize)]
struct Ue4ssTransactionRecord {
    operation_id: String,
    target_package_identity: String,
    add_targets: Vec<String>,
    replace_targets: Vec<String>,
    backup_refs: Vec<String>,
    pre_state_hashes: BTreeMap<String, String>,
    expected_post_state_hashes: BTreeMap<String, String>,
    phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SyntheticUe4ssTransactionProof {
    pub status: String,
    pub rollback: String,
    pub phase: String,
    pub staged_targets: Vec<String>,
    pub backup_targets: Vec<String>,
    pub real_environment_writes: u32,
}

#[derive(Debug)]
struct SyntheticTransaction {
    root: PathBuf,
    staging: PathBuf,
    backup: PathBuf,
    record_path: PathBuf,
    record: Ue4ssTransactionRecord,
    staged: BTreeMap<String, PathBuf>,
    backups: BTreeMap<String, (PathBuf, FileState)>,
    protected_before: BTreeMap<String, FileState>,
    published: BTreeMap<String, FileState>,
    replace_touched: HashSet<String>,
    apply_started: bool,
}

/// Validate the exact PM-12H plan and the exact official archive before any
/// synthetic filesystem mutation is attempted.
pub(crate) fn validate_transaction_candidate(
    plan: &Ue4ssUpdatePlan,
    fresh_scan_complete: bool,
    archive_bytes: &[u8],
) -> Result<(), String> {
    let _ = validated_archive(plan, archive_bytes)?;
    if plan.schema != PLAN_SCHEMA || plan.plan_status != "UE4SS_UPDATE_PLAN_READY" {
        return Err("UE4SS_UPDATE_PLAN_NOT_READY".to_owned());
    }
    if !fresh_scan_complete {
        return Err("FRESH_SCAN_INCOMPLETE".to_owned());
    }
    if plan.apply_authority != "NOT_GRANTED"
        || plan.ownership != "NOT_GRANTED"
        || plan.approval_token_generated
        || plan.transaction_started
        || plan.real_environment_writes != 0
    {
        return Err("UE4SS_PRODUCTION_AUTHORITY_PRESENT".to_owned());
    }
    if !plan.blockers.is_empty()
        || !plan.fresh_assessment.blockers.is_empty()
        || !plan.unknown_refs.is_empty()
        || plan.fresh_assessment.unknown_content_count != 0
        || plan
            .fresh_assessment
            .files
            .iter()
            .any(|file| file.classification == "unknown/external content")
    {
        return Err("UNKNOWN_OR_UNSAFE_UE4SS_STATE".to_owned());
    }
    let selected = plan
        .selected_pal_schema_release
        .as_ref()
        .ok_or_else(|| "TARGET_PALSCHEMA_RELEASE_UNKNOWN".to_owned())?;
    if selected.release_id == 0
        || selected.asset_id == 0
        || selected.tag.is_empty()
        || selected.asset_name != format!("PalSchema_{}.zip", selected.tag)
        || plan.fresh_assessment.assessment != "UE4SS_MANAGEMENT_ASSESSMENT_READY"
    {
        return Err("EXACT_PALSCHEMA_RELEASE_REQUIRED".to_owned());
    }
    let target = &plan.target_ue4ss;
    let official = &plan.fresh_assessment.official_package;
    if target.release_id.is_none_or(|value| value == 0)
        || target.asset_id.is_none_or(|value| value == 0)
        || target.asset_name.as_deref().is_none_or(str::is_empty)
        || target.tag.as_deref() != Some(selected.required_ue4ss.as_str())
        || official.status != "VERIFIED"
        || official.repository != "Okaetsu/RE-UE4SS"
        || official.release_id != target.release_id
        || official.tag != target.tag
        || official.asset_id != target.asset_id
        || official.asset_name != target.asset_name
        || official.archive_sha256 != target.archive_sha256
        || !same_package_members(&target.members, &official.members)
    {
        return Err("EXACT_OFFICIAL_UE4SS_PACKAGE_REQUIRED".to_owned());
    }
    if plan.root_ref != plan.current_ue4ss.root_ref || plan.current_ue4ss.root_ref.is_empty() {
        return Err("SINGLE_UE4SS_LAYOUT_REQUIRED".to_owned());
    }
    validate_operations(plan)
}

fn same_package_members(left: &[Ue4ssPackageMember], right: &[Ue4ssPackageMember]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let to_map = |members: &[Ue4ssPackageMember]| {
        members
            .iter()
            .map(|member| {
                (
                    folded(&member.relative_path),
                    (
                        member.entry_type.clone(),
                        member.uncompressed_size,
                        member.sha256.to_ascii_lowercase(),
                    ),
                )
            })
            .collect::<BTreeMap<_, _>>()
    };
    let left_map = to_map(left);
    left_map.len() == left.len() && left_map == to_map(right)
}

fn validate_operations(plan: &Ue4ssUpdatePlan) -> Result<(), String> {
    let mut paths = HashSet::new();
    let mut affected = BTreeSet::new();
    let mut backups = BTreeSet::new();
    for operation in &plan.operations {
        let path = safe_relative(&operation.relative_path)?;
        let key = folded(&path);
        if !paths.insert(key.clone()) {
            return Err("DUPLICATE_NORMALIZED_UE4SS_TARGET".to_owned());
        }
        match operation.action.as_str() {
            "KEEP" => {
                if operation
                    .target_sha256
                    .as_deref()
                    .is_none_or(|value| !valid_digest(value))
                {
                    return Err("PLAN_HASH_INVALID".to_owned());
                }
            }
            "ADD" => {
                if is_protected(&path)
                    || operation.current_sha256.is_some()
                    || operation
                        .target_sha256
                        .as_deref()
                        .is_none_or(|value| !valid_digest(value))
                {
                    return Err("PROTECTED_OR_INVALID_ADD".to_owned());
                }
                affected.insert(key);
            }
            "REPLACE" => {
                if is_protected(&path)
                    || operation
                        .current_sha256
                        .as_deref()
                        .is_none_or(|value| !valid_digest(value))
                    || operation
                        .target_sha256
                        .as_deref()
                        .is_none_or(|value| !valid_digest(value))
                {
                    return Err("PROTECTED_OR_INVALID_REPLACE".to_owned());
                }
                affected.insert(key.clone());
                backups.insert(key);
            }
            "PRESERVE_PROTECTED" if is_protected(&path) => {}
            _ => return Err("PLAN_ACTION_INVALID".to_owned()),
        }
    }
    let declared_affected = plan
        .affected_targets
        .iter()
        .map(|path| safe_relative(path).map(|value| folded(&value)))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let declared_backups = plan
        .backup_candidate_refs
        .iter()
        .map(|path| safe_relative(path).map(|value| folded(&value)))
        .collect::<Result<BTreeSet<_>, _>>()?;
    if declared_affected != affected || declared_backups != backups {
        return Err("PLAN_TARGET_SET_MISMATCH".to_owned());
    }
    Ok(())
}

fn validated_archive(
    plan: &Ue4ssUpdatePlan,
    archive_bytes: &[u8],
) -> Result<BTreeMap<String, ArchiveFile>, String> {
    let archive_sha256 = digest_bytes(archive_bytes);
    if plan
        .target_ue4ss
        .archive_sha256
        .as_deref()
        .is_none_or(|expected| !expected.eq_ignore_ascii_case(&archive_sha256))
    {
        return Err("OFFICIAL_ARCHIVE_DIGEST_MISMATCH".to_owned());
    }
    let expected = plan
        .target_ue4ss
        .members
        .iter()
        .map(|member| {
            let path = safe_relative(&member.relative_path)?;
            Ok::<_, String>((
                folded(&path),
                (
                    member.entry_type.clone(),
                    member.uncompressed_size,
                    member.sha256.to_ascii_lowercase(),
                ),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    if expected.len() != plan.target_ue4ss.members.len() {
        return Err("DUPLICATE_NORMALIZED_PACKAGE_MEMBER".to_owned());
    }
    let entries = palschema_transaction::inspect_bounded_archive_files(archive_bytes)?;
    let mut actual = BTreeMap::new();
    for (entry, bytes) in entries {
        let path = safe_relative(&entry.relative_path)?;
        let key = folded(&path);
        if actual
            .insert(
                key,
                ArchiveFile {
                    entry_type: entry.entry_type,
                    size: entry.uncompressed_size,
                    sha256: entry.sha256,
                    bytes,
                },
            )
            .is_some()
        {
            return Err("DUPLICATE_NORMALIZED_ARCHIVE_MEMBER".to_owned());
        }
    }
    if actual.len() != expected.len() {
        return Err("ARCHIVE_MANIFEST_MISMATCH".to_owned());
    }
    for (path, (entry_type, size, sha256)) in &expected {
        let file = actual
            .get(path)
            .ok_or_else(|| "ARCHIVE_MANIFEST_MISMATCH".to_owned())?;
        if &file.entry_type != entry_type
            || file.size != *size
            || !file.sha256.eq_ignore_ascii_case(sha256)
            || (file.entry_type == "FILE"
                && (file.bytes.len() as u64 != *size || digest_bytes(&file.bytes) != *sha256))
        {
            return Err("ARCHIVE_MEMBER_MANIFEST_MISMATCH".to_owned());
        }
    }
    Ok(actual)
}

/// Execute the complete PM-12I transaction sequence on a caller-owned root.
/// The same function is used by synthetic proof and the operation-specific
/// command boundary; it never accepts arbitrary operations.
pub(crate) fn run_bounded_transaction(
    plan: &Ue4ssUpdatePlan,
    root: &Path,
    archive_bytes: &[u8],
    failure: FailurePoint,
) -> Result<SyntheticUe4ssTransactionProof, String> {
    validate_transaction_candidate(plan, true, archive_bytes)?;
    let archive = validated_archive(plan, archive_bytes)?;
    let workspace = fresh_workspace(root)?;
    let mut transaction = SyntheticTransaction::new(root, &workspace, plan)?;
    let result = (|| {
        transaction.write_phase("VALIDATED")?;
        transaction.capture_protected()?;
        transaction.validate_root_contents(plan)?;
        transaction.stage(plan, &archive)?;
        transaction.backup(plan)?;
        transaction.apply(plan, failure)?;
        transaction.verify_post_state(plan)?;
        if failure == FailurePoint::BeforeCommit {
            return Err("TRANSACTION_ABORTED_BEFORE_COMMIT".to_owned());
        }
        transaction.write_phase("COMMITTED")?;
        Ok(SyntheticUe4ssTransactionProof {
            status: "COMMITTED".to_owned(),
            rollback: "NOT_REQUIRED".to_owned(),
            phase: "COMMITTED".to_owned(),
            staged_targets: transaction.staged.keys().cloned().collect(),
            backup_targets: transaction.backups.keys().cloned().collect(),
            real_environment_writes: 0,
        })
    })();
    let final_result = match result {
        Ok(proof) => Ok(proof),
        Err(error) if transaction.apply_started => match transaction.rollback(plan) {
            Ok(()) => Ok(SyntheticUe4ssTransactionProof {
                status: "ROLLED_BACK".to_owned(),
                rollback: format!("EXACT_PRE_STATE:{error}"),
                phase: "ROLLED_BACK".to_owned(),
                staged_targets: transaction.staged.keys().cloned().collect(),
                backup_targets: transaction.backups.keys().cloned().collect(),
                real_environment_writes: 0,
            }),
            Err(_) => Err("RECOVERY_REQUIRED".to_owned()),
        },
        Err(error) => Err(error),
    };
    if !matches!(&final_result, Err(error) if error == "RECOVERY_REQUIRED") {
        let _ = fs::remove_dir_all(&workspace);
    }
    final_result
}

impl SyntheticTransaction {
    fn new(root: &Path, workspace: &Path, plan: &Ue4ssUpdatePlan) -> Result<Self, String> {
        let selected = plan
            .selected_pal_schema_release
            .as_ref()
            .ok_or_else(|| "TARGET_PALSCHEMA_RELEASE_UNKNOWN".to_owned())?;
        let package = &plan.target_ue4ss;
        let mut add_targets = Vec::new();
        let mut replace_targets = Vec::new();
        let mut expected_post = BTreeMap::new();
        for operation in &plan.operations {
            match operation.action.as_str() {
                "ADD" => add_targets.push(folded(&safe_relative(&operation.relative_path)?)),
                "REPLACE" => {
                    replace_targets.push(folded(&safe_relative(&operation.relative_path)?))
                }
                _ => {}
            }
            if let Some(hash) = operation.target_sha256.as_deref() {
                if matches!(operation.action.as_str(), "ADD" | "REPLACE") {
                    expected_post.insert(
                        folded(&safe_relative(&operation.relative_path)?),
                        hash.to_owned(),
                    );
                }
            }
        }
        add_targets.sort();
        replace_targets.sort();
        let record = Ue4ssTransactionRecord {
            operation_id: format!(
                "pm12i-synthetic-{}",
                WORKSPACE_COUNTER.load(Ordering::Relaxed)
            ),
            target_package_identity: format!(
                "{}:{}:{}:{}:{}",
                selected.release_id,
                selected.required_ue4ss,
                package.asset_id.unwrap_or_default(),
                package.asset_name.as_deref().unwrap_or_default(),
                package.archive_sha256.as_deref().unwrap_or_default()
            ),
            add_targets,
            replace_targets,
            backup_refs: plan
                .backup_candidate_refs
                .iter()
                .map(|path| folded(&safe_relative(path).expect("validated plan path")))
                .collect(),
            pre_state_hashes: BTreeMap::new(),
            expected_post_state_hashes: expected_post,
            phase: "CREATED".to_owned(),
        };
        let staging = workspace.join("staging");
        let backup = workspace.join("backup");
        fs::create_dir_all(&staging).map_err(|_| "STAGE_CREATE_FAILED".to_owned())?;
        fs::create_dir_all(&backup).map_err(|_| "BACKUP_CREATE_FAILED".to_owned())?;
        let record_path = workspace.join("transaction.json");
        let mut transaction = Self {
            root: root.to_path_buf(),
            staging,
            backup,
            record_path,
            record,
            staged: BTreeMap::new(),
            backups: BTreeMap::new(),
            protected_before: BTreeMap::new(),
            published: BTreeMap::new(),
            replace_touched: HashSet::new(),
            apply_started: false,
        };
        transaction.write_phase("CREATED")?;
        Ok(transaction)
    }

    fn write_phase(&mut self, phase: &str) -> Result<(), String> {
        self.record.phase = phase.to_owned();
        let bytes =
            serde_json::to_vec(&self.record).map_err(|_| "RECORD_SERIALIZE_FAILED".to_owned())?;
        fs::write(&self.record_path, bytes).map_err(|_| "RECORD_WRITE_FAILED".to_owned())
    }

    fn capture_protected(&mut self) -> Result<(), String> {
        for (path, full) in list_regular_files(&self.root)? {
            if is_protected(&path) {
                self.protected_before.insert(path, capture_state(&full)?);
            }
        }
        Ok(())
    }

    fn validate_root_contents(&self, plan: &Ue4ssUpdatePlan) -> Result<(), String> {
        let allowed = plan
            .operations
            .iter()
            .filter(|operation| matches!(operation.action.as_str(), "KEEP" | "ADD" | "REPLACE"))
            .map(|operation| {
                folded(&safe_relative(&operation.relative_path).expect("validated plan path"))
            })
            .collect::<HashSet<_>>();
        for directory in list_directories(&self.root)? {
            let prefix = format!("{}\\", folded(&directory));
            if !is_protected(&directory) && !allowed.iter().any(|path| path.starts_with(&prefix)) {
                return Err("UNKNOWN_UE4SS_CONTENT".to_owned());
            }
        }
        for (path, _) in list_regular_files(&self.root)? {
            if !is_protected(&path) && !allowed.contains(&folded(&path)) {
                return Err("UNKNOWN_UE4SS_CONTENT".to_owned());
            }
        }
        Ok(())
    }

    fn stage(
        &mut self,
        plan: &Ue4ssUpdatePlan,
        archive: &BTreeMap<String, ArchiveFile>,
    ) -> Result<(), String> {
        for operation in plan
            .operations
            .iter()
            .filter(|operation| matches!(operation.action.as_str(), "ADD" | "REPLACE"))
        {
            let path = safe_relative(&operation.relative_path)?;
            let key = folded(&path);
            let member = archive
                .get(&key)
                .filter(|member| member.entry_type == "FILE")
                .ok_or_else(|| "ARCHIVE_MEMBER_NOT_FOUND".to_owned())?;
            if operation.target_sha256.as_deref().is_none_or(|hash| {
                !hash.eq_ignore_ascii_case(&member.sha256)
                    || !hash.eq_ignore_ascii_case(&digest_bytes(&member.bytes))
            }) {
                return Err("STAGE_MANIFEST_MISMATCH".to_owned());
            }
            let staged = safe_join(&self.staging, &path)?;
            create_safe_parents(&self.staging, &path)?;
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&staged)
                .map_err(|_| "STAGE_WRITE_FAILED".to_owned())?;
            file.write_all(&member.bytes)
                .and_then(|_| file.sync_all())
                .map_err(|_| "STAGE_WRITE_FAILED".to_owned())?;
            drop(file);
            let state = capture_state(&staged)?;
            if state.size != member.size || state.sha256 != member.sha256 {
                return Err("STAGE_VERIFY_FAILED".to_owned());
            }
            self.staged.insert(key, staged);
        }
        self.write_phase("STAGED")
    }

    fn backup(&mut self, plan: &Ue4ssUpdatePlan) -> Result<(), String> {
        for operation in plan
            .operations
            .iter()
            .filter(|operation| operation.action == "REPLACE")
        {
            let path = safe_relative(&operation.relative_path)?;
            let key = folded(&path);
            let target = safe_join(&self.root, &path)?;
            let (mut source, source_identity) = transaction::open_verified_regular(&target)
                .map_err(|_| "BACKUP_SOURCE_UNSAFE".to_owned())?;
            let source_state = capture_state(&target)?;
            if operation.current_sha256.as_deref() != Some(source_state.sha256.as_str()) {
                return Err("IDENTITY_DRIFT_BEFORE_BACKUP".to_owned());
            }
            let backup_path = safe_join(&self.backup, &path)?;
            create_safe_parents(&self.backup, &path)?;
            let mut destination = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&backup_path)
                .map_err(|_| "BACKUP_CREATE_FAILED".to_owned())?;
            transaction::copy_handle(&mut source, &mut destination)
                .map_err(|_| "BACKUP_COPY_FAILED".to_owned())?;
            drop(source);
            drop(destination);
            let verified = capture_state(&backup_path)?;
            if verified.size != source_state.size
                || verified.sha256 != source_state.sha256
                || transaction::identity_string(&source_identity) != source_state.identity
            {
                return Err("BACKUP_VERIFY_FAILED".to_owned());
            }
            self.record
                .pre_state_hashes
                .insert(key.clone(), source_state.sha256.clone());
            self.backups.insert(key, (backup_path, source_state));
        }
        self.write_phase("BACKED_UP")
    }

    fn apply(&mut self, plan: &Ue4ssUpdatePlan, failure: FailurePoint) -> Result<(), String> {
        for operation in plan
            .operations
            .iter()
            .filter(|operation| matches!(operation.action.as_str(), "ADD" | "REPLACE"))
        {
            let path = safe_relative(&operation.relative_path)?;
            let key = folded(&path);
            let destination = safe_join(&self.root, &path)?;
            if operation.action == "ADD" {
                if fs::symlink_metadata(&destination).is_ok() {
                    return Err("ADD_DESTINATION_PRESENT".to_owned());
                }
            } else {
                let (_, before) = self
                    .backups
                    .get(&key)
                    .ok_or_else(|| "BACKUP_MISSING".to_owned())?;
                if capture_state(&destination)? != *before {
                    return Err("IDENTITY_DRIFT_BEFORE_APPLY".to_owned());
                }
            }
        }
        self.apply_started = true;
        self.write_phase("APPLYING")?;
        let mut applied = 0;
        for operation in plan
            .operations
            .iter()
            .filter(|operation| matches!(operation.action.as_str(), "ADD" | "REPLACE"))
        {
            let path = safe_relative(&operation.relative_path)?;
            let key = folded(&path);
            let destination = safe_join(&self.root, &path)?;
            if operation.action == "REPLACE" {
                let (_, before) = self
                    .backups
                    .get(&key)
                    .ok_or_else(|| "BACKUP_MISSING".to_owned())?;
                if capture_state(&destination)? != *before {
                    return Err("IDENTITY_DRIFT_BEFORE_APPLY".to_owned());
                }
                self.replace_touched.insert(key.clone());
                fs::remove_file(&destination).map_err(|_| "REPLACE_REMOVE_FAILED".to_owned())?;
            }
            create_safe_parents(&self.root, &path)?;
            let staged = self
                .staged
                .get(&key)
                .ok_or_else(|| "STAGE_MEMBER_MISSING".to_owned())?;
            let bytes = fs::read(staged).map_err(|_| "STAGE_READ_FAILED".to_owned())?;
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&destination)
                .map_err(|_| "APPLY_COLLISION".to_owned())?;
            file.write_all(&bytes)
                .and_then(|_| file.sync_all())
                .map_err(|_| "APPLY_WRITE_FAILED".to_owned())?;
            drop(file);
            let state = capture_state(&destination)?;
            if operation.target_sha256.as_deref() != Some(state.sha256.as_str()) {
                return Err("POST_HASH_MISMATCH".to_owned());
            }
            self.published.insert(key, state);
            applied += 1;
            if failure == FailurePoint::MidApply && applied >= 1 {
                return Err("FAILURE_MID_APPLY".to_owned());
            }
            self.validate_root_contents(plan)?;
        }
        self.write_phase("APPLIED")
    }

    fn verify_post_state(&self, plan: &Ue4ssUpdatePlan) -> Result<(), String> {
        self.validate_root_contents(plan)?;
        for operation in &plan.operations {
            if matches!(operation.action.as_str(), "ADD" | "REPLACE" | "KEEP") {
                let path = safe_relative(&operation.relative_path)?;
                let state = capture_state(&safe_join(&self.root, &path)?)?;
                if operation.target_sha256.as_deref() != Some(state.sha256.as_str()) {
                    return Err("POST_HASH_MISMATCH".to_owned());
                }
            }
        }
        self.verify_protected()?;
        Ok(())
    }

    fn verify_protected(&self) -> Result<(), String> {
        let after = list_regular_files(&self.root)?
            .into_iter()
            .filter(|(path, _)| is_protected(path))
            .map(|(path, full)| capture_state(&full).map(|state| (path, state)))
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        if after != self.protected_before {
            return Err("PROTECTED_CONTENT_CHANGED".to_owned());
        }
        Ok(())
    }

    fn rollback(&mut self, plan: &Ue4ssUpdatePlan) -> Result<(), String> {
        self.write_phase("ROLLING_BACK")?;
        for (path, post) in self.published.iter().rev() {
            let full = safe_join(&self.root, path)?;
            let current = capture_state(&full)?;
            if current != *post {
                return Err("ROLLBACK_IDENTITY_COLLISION".to_owned());
            }
            fs::remove_file(full).map_err(|_| "ROLLBACK_FAILED".to_owned())?;
        }
        for (path, (backup, before)) in self.backups.iter() {
            let destination = safe_join(&self.root, path)?;
            let current = fs::symlink_metadata(&destination);
            if current.is_ok() {
                let state = capture_state(&destination)?;
                if state == *before {
                    continue;
                }
                if !self.replace_touched.contains(path) {
                    return Err("ROLLBACK_IDENTITY_COLLISION".to_owned());
                }
                fs::remove_file(&destination).map_err(|_| "ROLLBACK_FAILED".to_owned())?;
            } else if !self.replace_touched.contains(path) {
                return Err("ROLLBACK_TARGET_MISSING".to_owned());
            }
            create_safe_parents(&self.root, path)?;
            let bytes = fs::read(backup).map_err(|_| "RECOVERY_BACKUP_MISSING".to_owned())?;
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&destination)
                .map_err(|_| "ROLLBACK_FAILED".to_owned())?;
            file.write_all(&bytes)
                .and_then(|_| file.sync_all())
                .map_err(|_| "ROLLBACK_FAILED".to_owned())?;
            drop(file);
            if !same_content(&capture_state(&destination)?, before) {
                return Err("ROLLBACK_VERIFY_FAILED".to_owned());
            }
        }
        for operation in &plan.operations {
            if operation.action == "ADD" {
                let path = safe_relative(&operation.relative_path)?;
                if fs::symlink_metadata(safe_join(&self.root, &path)?).is_ok() {
                    return Err("ROLLBACK_ADD_REMAINS".to_owned());
                }
            }
        }
        self.verify_protected()?;
        self.validate_root_contents(plan)?;
        self.write_phase("ROLLED_BACK")
    }
}

fn fresh_workspace(root: &Path) -> Result<PathBuf, String> {
    let parent = root
        .parent()
        .ok_or_else(|| "SYNTHETIC_ROOT_PARENT_INVALID".to_owned())?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let counter = WORKSPACE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let workspace = parent.join(format!(".palguard-pm12i-{now:x}-{counter:x}"));
    fs::create_dir(&workspace).map_err(|_| "WORKSPACE_CREATE_FAILED".to_owned())?;
    Ok(workspace)
}

fn list_regular_files(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    transaction::open_verified_directory(root).map_err(|_| "ROOT_UNSAFE".to_owned())?;
    let mut files = Vec::new();
    walk_files(root, root, &mut files)?;
    Ok(files)
}

fn list_directories(root: &Path) -> Result<Vec<String>, String> {
    transaction::open_verified_directory(root).map_err(|_| "ROOT_UNSAFE".to_owned())?;
    let mut directories = Vec::new();
    walk_directories(root, root, &mut directories)?;
    Ok(directories)
}

fn walk_directories(root: &Path, directory: &Path, output: &mut Vec<String>) -> Result<(), String> {
    for entry in fs::read_dir(directory).map_err(|_| "ROOT_READ_FAILED".to_owned())? {
        let entry = entry.map_err(|_| "ROOT_READ_FAILED".to_owned())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|_| "ROOT_READ_FAILED".to_owned())?;
        if is_reparse(&metadata) {
            return Err("REPARSE_REJECTED".to_owned());
        }
        if metadata.is_dir() {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| "ROOT_CONTAINMENT_FAILED".to_owned())?
                .to_string_lossy()
                .replace('/', "\\");
            output.push(relative);
            walk_directories(root, &path, output)?;
        } else if !metadata.is_file() {
            return Err("UNKNOWN_TARGET_ENTRY".to_owned());
        }
    }
    Ok(())
}

fn walk_files(
    root: &Path,
    directory: &Path,
    output: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
    for entry in fs::read_dir(directory).map_err(|_| "ROOT_READ_FAILED".to_owned())? {
        let entry = entry.map_err(|_| "ROOT_READ_FAILED".to_owned())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|_| "ROOT_READ_FAILED".to_owned())?;
        if is_reparse(&metadata) {
            return Err("REPARSE_REJECTED".to_owned());
        }
        let relative = path
            .strip_prefix(root)
            .map_err(|_| "ROOT_CONTAINMENT_FAILED".to_owned())?
            .to_string_lossy()
            .replace('/', "\\");
        if metadata.is_dir() {
            walk_files(root, &path, output)?;
        } else if metadata.is_file() {
            output.push((relative, path));
        } else {
            return Err("UNKNOWN_TARGET_ENTRY".to_owned());
        }
    }
    Ok(())
}

fn create_safe_parents(root: &Path, relative: &str) -> Result<(), String> {
    let parts = safe_parts(relative)?;
    if parts.len() <= 1 {
        return Ok(());
    }
    let mut current = root.to_path_buf();
    for part in &parts[..parts.len() - 1] {
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if is_reparse(&metadata) || !metadata.is_dir() => {
                return Err("PATH_UNSAFE".to_owned())
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&current).map_err(|_| "DIRECTORY_CREATE_FAILED".to_owned())?;
            }
            Err(_) => return Err("PATH_UNSAFE".to_owned()),
        }
    }
    Ok(())
}

fn safe_join(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let parts = safe_parts(relative)?;
    let mut path = root.to_path_buf();
    for part in parts {
        path.push(part);
    }
    Ok(path)
}

fn safe_relative(value: &str) -> Result<String, String> {
    let parts = safe_parts(value)?;
    Ok(parts.join("\\"))
}

fn safe_parts(value: &str) -> Result<Vec<String>, String> {
    if value.is_empty() || value.len() > MAX_PATH_LENGTH || value.contains('\0') {
        return Err("UNSAFE_RELATIVE_PATH".to_owned());
    }
    if value.starts_with(['\\', '/']) || (value.len() >= 2 && value.as_bytes()[1] == b':') {
        return Err("UNSAFE_RELATIVE_PATH".to_owned());
    }
    let parts = value
        .replace('/', "\\")
        .split('\\')
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if parts.is_empty()
        || parts
            .iter()
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err("UNSAFE_RELATIVE_PATH".to_owned());
    }
    Ok(parts)
}

fn folded(value: &str) -> String {
    value.replace('/', "\\").to_ascii_lowercase()
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn digest_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn same_content(left: &FileState, right: &FileState) -> bool {
    left.size == right.size && left.sha256.eq_ignore_ascii_case(&right.sha256)
}

fn is_protected(path: &str) -> bool {
    let path = folded(path);
    path == "ue4ss-settings.ini"
        || path == "mods.txt"
        || path == "mods.json"
        || path == "mods"
        || path.starts_with("mods\\")
}

fn capture_state(path: &Path) -> Result<FileState, String> {
    let metadata = fs::symlink_metadata(path).map_err(|_| "FILE_IDENTITY_UNVERIFIED".to_owned())?;
    if is_reparse(&metadata) || !metadata.is_file() {
        return Err("FILE_IDENTITY_UNVERIFIED".to_owned());
    }
    let (size, sha256) = transaction::read_only_file_digest(path)
        .map_err(|_| format!("FILE_IDENTITY_UNVERIFIED:{}", path.display()))?;
    let identity =
        file_identity(path, size, &sha256).map_err(|error| format!("{error}:{path:?}"))?;
    Ok(FileState {
        size,
        sha256,
        identity,
    })
}

#[cfg(windows)]
fn file_identity(path: &Path, _size: u64, _sha256: &str) -> Result<String, String> {
    let (_file, identity) = transaction::open_verified_regular(path)?;
    Ok(transaction::identity_string(&identity))
}

#[cfg(not(windows))]
fn file_identity(path: &Path, size: u64, sha256: &str) -> Result<String, String> {
    let _ = fs::symlink_metadata(path).map_err(|_| "FILE_IDENTITY_UNVERIFIED".to_owned())?;
    Ok(format!("synthetic:{size}:{sha256}"))
}

#[cfg(windows)]
fn is_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn is_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prerequisite::InstalledVersionEvidence;
    use crate::ue4ss_management::{
        Ue4ssCurrentState, Ue4ssExpectedPostState, Ue4ssFileClassification,
        Ue4ssOfficialPackageEvidence, Ue4ssPackageMember, Ue4ssSelectedPalSchemaRelease,
        Ue4ssTargetPackage, Ue4ssUpdateOperation,
    };
    use std::io::Cursor;

    fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(&mut cursor);
        let options = zip::write::SimpleFileOptions::default();
        for (path, bytes) in files {
            writer.start_file(*path, options).expect("archive member");
            writer.write_all(bytes).expect("archive bytes");
        }
        writer.finish().expect("archive finish");
        cursor.into_inner()
    }

    fn sha(bytes: &[u8]) -> String {
        digest_bytes(bytes)
    }

    fn plan(root: &Path, archive_bytes: &[u8]) -> Ue4ssUpdatePlan {
        let old = sha(b"old");
        let same = sha(b"same");
        let new = sha(b"new");
        let added = sha(b"added");
        let settings = sha(b"user settings");
        let members = vec![
            Ue4ssPackageMember {
                relative_path: "ue4ss.dll".to_owned(),
                entry_type: "FILE".to_owned(),
                uncompressed_size: 3,
                sha256: new.clone(),
            },
            Ue4ssPackageMember {
                relative_path: "keep.dll".to_owned(),
                entry_type: "FILE".to_owned(),
                uncompressed_size: 4,
                sha256: same.clone(),
            },
            Ue4ssPackageMember {
                relative_path: "new.dll".to_owned(),
                entry_type: "FILE".to_owned(),
                uncompressed_size: 5,
                sha256: added.clone(),
            },
            Ue4ssPackageMember {
                relative_path: "UE4SS-settings.ini".to_owned(),
                entry_type: "FILE".to_owned(),
                uncompressed_size: 13,
                sha256: settings.clone(),
            },
        ];
        let package = Ue4ssOfficialPackageEvidence {
            status: "VERIFIED".to_owned(),
            repository: "Okaetsu/RE-UE4SS".to_owned(),
            release_id: Some(10),
            tag: Some("2281fa31".to_owned()),
            asset_id: Some(20),
            asset_name: Some("UE4SS-Palworld-g2281fa31.zip".to_owned()),
            official_digest: None,
            archive_sha256: Some(sha(archive_bytes)),
            namespace: "UE4SS runtime archive".to_owned(),
            members: members.clone(),
            error: None,
        };
        let assessment = crate::ue4ss_management::Ue4ssManagementAssessment {
            schema: "palguard.pm12g.ue4ss-management-assessment.v1".to_owned(),
            installed: InstalledVersionEvidence {
                state: "VERSION_KNOWN".to_owned(),
                version: Some("old".to_owned()),
                evidence: vec!["fresh".to_owned()],
            },
            target_required_ue4ss: Some("2281fa31".to_owned()),
            target_status: "CHANGE_REQUIRED".to_owned(),
            official_package: package.clone(),
            management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
            files: vec![
                Ue4ssFileClassification {
                    relative_path: "ue4ss.dll".to_owned(),
                    classification: "official-package evidence".to_owned(),
                    package_member: Some("ue4ss.dll".to_owned()),
                    evidence: "fresh".to_owned(),
                },
                Ue4ssFileClassification {
                    relative_path: "keep.dll".to_owned(),
                    classification: "official-package evidence".to_owned(),
                    package_member: Some("keep.dll".to_owned()),
                    evidence: "fresh".to_owned(),
                },
                Ue4ssFileClassification {
                    relative_path: "UE4SS-settings.ini".to_owned(),
                    classification: "protected mutable/user content".to_owned(),
                    package_member: Some("UE4SS-settings.ini".to_owned()),
                    evidence: "preserve".to_owned(),
                },
            ],
            protected_content_count: 1,
            unknown_content_count: 0,
            assessment: "UE4SS_MANAGEMENT_ASSESSMENT_READY".to_owned(),
            blockers: Vec::new(),
            apply_authority: "NOT_GRANTED".to_owned(),
            ownership: "NOT_GRANTED".to_owned(),
            real_environment_writes: 0,
        };
        Ue4ssUpdatePlan {
            schema: PLAN_SCHEMA.to_owned(),
            selected_pal_schema_release: Some(Ue4ssSelectedPalSchemaRelease {
                release_id: 1,
                tag: "0.6.71".to_owned(),
                required_ue4ss: "2281fa31".to_owned(),
                asset_id: 2,
                asset_name: "PalSchema_0.6.71.zip".to_owned(),
            }),
            target_ue4ss: Ue4ssTargetPackage {
                release_id: Some(10),
                tag: Some("2281fa31".to_owned()),
                asset_id: Some(20),
                asset_name: Some("UE4SS-Palworld-g2281fa31.zip".to_owned()),
                archive_sha256: Some(sha(archive_bytes)),
                members,
            },
            current_ue4ss: Ue4ssCurrentState {
                root_ref: root.to_string_lossy().to_string(),
                installed: assessment.installed.clone(),
                management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
                observed_file_count: 3,
            },
            root_ref: root.to_string_lossy().to_string(),
            root_identity: None,
            plan_status: "UE4SS_UPDATE_PLAN_READY".to_owned(),
            operations: vec![
                Ue4ssUpdateOperation {
                    action: "REPLACE".to_owned(),
                    relative_path: "ue4ss.dll".to_owned(),
                    current_sha256: Some(old),
                    target_sha256: Some(new),
                },
                Ue4ssUpdateOperation {
                    action: "KEEP".to_owned(),
                    relative_path: "keep.dll".to_owned(),
                    current_sha256: Some(same.clone()),
                    target_sha256: Some(same),
                },
                Ue4ssUpdateOperation {
                    action: "ADD".to_owned(),
                    relative_path: "new.dll".to_owned(),
                    current_sha256: None,
                    target_sha256: Some(added.clone()),
                },
                Ue4ssUpdateOperation {
                    action: "PRESERVE_PROTECTED".to_owned(),
                    relative_path: "UE4SS-settings.ini".to_owned(),
                    current_sha256: None,
                    target_sha256: None,
                },
            ],
            affected_targets: vec!["new.dll".to_owned(), "ue4ss.dll".to_owned()],
            backup_candidate_refs: vec!["ue4ss.dll".to_owned()],
            protected_refs: vec!["UE4SS-settings.ini".to_owned()],
            unknown_refs: Vec::new(),
            expected_post_state: vec![Ue4ssExpectedPostState {
                relative_path: "new.dll".to_owned(),
                state: "TARGET_PACKAGE".to_owned(),
                sha256: Some(added),
            }],
            blockers: Vec::new(),
            fresh_assessment: assessment,
            apply_authority: "NOT_GRANTED".to_owned(),
            ownership: "NOT_GRANTED".to_owned(),
            approval_token_generated: false,
            transaction_started: false,
            real_environment_writes: 0,
        }
    }

    fn fixture(label: &str) -> (PathBuf, Vec<u8>, Ue4ssUpdatePlan) {
        let root =
            std::env::temp_dir().join(format!("palguard-pm12i-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("fixture root");
        fs::write(root.join("ue4ss.dll"), b"old").expect("old");
        fs::write(root.join("keep.dll"), b"same").expect("keep");
        fs::write(root.join("UE4SS-settings.ini"), b"user settings").expect("settings");
        // The protected package member is intentionally not a staging target;
        // its manifest bytes still must be exact and the synthetic fixture
        // retains the user's protected content.
        let bytes = archive(&[
            ("ue4ss.dll", b"new"),
            ("keep.dll", b"same"),
            ("new.dll", b"added"),
            ("UE4SS-settings.ini", b"user settings"),
        ]);
        let plan = plan(&root, &bytes);
        (root, bytes, plan)
    }

    #[test]
    fn ready_exact_plan_stages_add_replace_and_commits_without_touching_protected_or_keep() {
        let (root, archive, plan) = fixture("commit");
        assert!(
            validate_transaction_candidate(&plan, true, &archive).is_ok(),
            "{:?}",
            validate_transaction_candidate(&plan, true, &archive)
        );
        assert_eq!(
            validate_transaction_candidate(&plan, false, &archive).unwrap_err(),
            "FRESH_SCAN_INCOMPLETE"
        );
        let proof =
            run_bounded_transaction(&plan, &root, &archive, FailurePoint::None).expect("commit");
        assert_eq!(proof.status, "COMMITTED");
        assert_eq!(fs::read(root.join("ue4ss.dll")).expect("replace"), b"new");
        assert_eq!(fs::read(root.join("keep.dll")).expect("keep"), b"same");
        assert_eq!(fs::read(root.join("new.dll")).expect("add"), b"added");
        assert_eq!(
            fs::read(root.join("UE4SS-settings.ini")).expect("protected"),
            b"user settings"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn mid_apply_rolls_back_exact_add_and_replace_and_never_commits_partial_state() {
        let (root, archive, plan) = fixture("rollback");
        let proof = run_bounded_transaction(&plan, &root, &archive, FailurePoint::MidApply)
            .expect("rollback");
        assert_eq!(proof.status, "ROLLED_BACK");
        assert_eq!(fs::read(root.join("ue4ss.dll")).expect("restored"), b"old");
        assert_eq!(fs::read(root.join("keep.dll")).expect("keep"), b"same");
        assert!(!root.join("new.dll").exists());
        assert_eq!(
            fs::read(root.join("UE4SS-settings.ini")).expect("protected"),
            b"user settings"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn add_first_failure_removes_only_the_transaction_created_add() {
        let (root, archive, mut plan) = fixture("add-rollback");
        plan.operations
            .sort_by_key(|operation| if operation.action == "ADD" { 0 } else { 1 });
        let proof = run_bounded_transaction(&plan, &root, &archive, FailurePoint::MidApply)
            .expect("add rollback");
        assert_eq!(proof.status, "ROLLED_BACK");
        assert!(!root.join("new.dll").exists());
        assert_eq!(fs::read(root.join("ue4ss.dll")).expect("untouched"), b"old");
        assert_eq!(fs::read(root.join("keep.dll")).expect("keep"), b"same");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn unknown_content_and_preserve_unknown_are_fail_closed() {
        let (root, archive, mut plan) = fixture("unknown");
        fs::write(root.join("external.dll"), b"external").expect("external");
        assert_eq!(
            run_bounded_transaction(&plan, &root, &archive, FailurePoint::None).unwrap_err(),
            "UNKNOWN_UE4SS_CONTENT"
        );
        let _ = fs::remove_file(root.join("external.dll"));
        plan.unknown_refs.push("external.dll".to_owned());
        assert_eq!(
            validate_transaction_candidate(&plan, true, &archive).unwrap_err(),
            "UNKNOWN_OR_UNSAFE_UE4SS_STATE"
        );
        plan.plan_status = "UE4SS_UPDATE_PLAN_BLOCKED".to_owned();
        assert_eq!(
            validate_transaction_candidate(&plan, true, &archive).unwrap_err(),
            "UE4SS_UPDATE_PLAN_NOT_READY"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn blocked_pm12h_plan_is_rejected_without_transaction_authority() {
        let (root, archive, mut plan) = fixture("blocked-plan");
        plan.plan_status = "UE4SS_UPDATE_PLAN_BLOCKED".to_owned();
        plan.blockers
            .push("DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned());
        assert_eq!(
            validate_transaction_candidate(&plan, true, &archive).unwrap_err(),
            "UE4SS_UPDATE_PLAN_NOT_READY"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn empty_external_directory_is_unknown_and_blocks_before_apply() {
        let (root, archive, plan) = fixture("unknown-directory");
        fs::create_dir(root.join("external")).expect("external directory");
        assert_eq!(
            run_bounded_transaction(&plan, &root, &archive, FailurePoint::None).unwrap_err(),
            "UNKNOWN_UE4SS_CONTENT"
        );
        assert!(root.join("ue4ss.dll").is_file());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn preserve_unknown_action_and_unsafe_path_are_rejected() {
        let (root, archive, mut plan) = fixture("plan-gates");
        plan.operations.push(Ue4ssUpdateOperation {
            action: "PRESERVE_UNKNOWN".to_owned(),
            relative_path: "external.dll".to_owned(),
            current_sha256: None,
            target_sha256: None,
        });
        assert_eq!(
            validate_transaction_candidate(&plan, true, &archive).unwrap_err(),
            "PLAN_ACTION_INVALID"
        );
        let (root2, archive2, mut unsafe_plan) = fixture("unsafe-path");
        unsafe_plan.operations[0].relative_path = "..\\escape.dll".to_owned();
        assert_eq!(
            validate_transaction_candidate(&unsafe_plan, true, &archive2).unwrap_err(),
            "UNSAFE_RELATIVE_PATH"
        );
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(root2);
    }

    #[test]
    fn add_collision_is_blocked_before_publication() {
        let (root, archive, plan) = fixture("collision");
        fs::write(root.join("new.dll"), b"preexisting").expect("collision");
        assert_eq!(
            run_bounded_transaction(&plan, &root, &archive, FailurePoint::None).unwrap_err(),
            "ADD_DESTINATION_PRESENT"
        );
        assert_eq!(fs::read(root.join("ue4ss.dll")).expect("unchanged"), b"old");
        let _ = fs::remove_dir_all(root);
    }
}
