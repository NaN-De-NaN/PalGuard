//! PM-12I bounded UE4SS update transaction reused by PM-18.
//!
//! This module owns the bounded UE4SS update mechanics reused by PM-18.
//! Callers must supply an operation-bound plan and verified archive.  The
//! production command layer owns approval and runtime gates; this module does
//! not infer ownership or accept renderer-provided operations.

use crate::palschema_transaction;
use crate::transaction;
use crate::ue4ss_management::{Ue4ssPackageMember, Ue4ssUpdatePlan};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(test)]
use std::time::{SystemTime, UNIX_EPOCH};

const PLAN_SCHEMA: &str = "palguard.pm12h.ue4ss-update-plan.v1";
const TRANSACTION_RECORD_SCHEMA: &str = "palguard.pm19.ue4ss-transaction.v1";
const UE4SS_STATE_NAMESPACE: &str = "ue4ss-update-v1";
const MAX_PATH_LENGTH: usize = 512;
const MAX_TRANSACTION_RECORD_BYTES: u64 = 1024 * 1024;
const MAX_RECOVERY_OPERATIONS: usize = 16;
#[cfg(test)]
static WORKSPACE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FailurePoint {
    None,
    MidApply,
    BeforeCommit,
    InterruptAfterAdd,
    InterruptAfterReplace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Ue4ssTransactionRecord {
    schema: String,
    operation_id: String,
    root_ref: String,
    root_identity: String,
    target_package_identity: String,
    known_targets: Vec<String>,
    add_targets: Vec<String>,
    replace_targets: Vec<String>,
    backup_refs: Vec<String>,
    backup_files: BTreeMap<String, String>,
    pre_state_hashes: BTreeMap<String, String>,
    pre_states: BTreeMap<String, FileState>,
    expected_post_state_hashes: BTreeMap<String, String>,
    post_states: BTreeMap<String, FileState>,
    protected_states: BTreeMap<String, FileState>,
    phase: String,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Ue4ssRecoveryCandidate {
    pub operation_id: String,
    pub root_ref: String,
    pub root_identity: String,
    pub phase: String,
    pub add_targets: Vec<String>,
    pub replace_targets: Vec<String>,
    pub backup_targets: Vec<String>,
    pub target_count: usize,
    pub approval_digest: String,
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
    let bounded_pretransition_version_unknown = is_bounded_pretransition_version_unknown(plan);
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
        || (!bounded_pretransition_version_unknown && !plan.fresh_assessment.blockers.is_empty())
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
        || (plan.fresh_assessment.assessment != "UE4SS_MANAGEMENT_ASSESSMENT_READY"
            && !bounded_pretransition_version_unknown)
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
    if plan.root_ref.is_empty() || plan.current_ue4ss.root_ref.is_empty() {
        return Err("SINGLE_UE4SS_LAYOUT_REQUIRED".to_owned());
    }
    validate_operations(plan)
}

fn is_bounded_pretransition_version_unknown(plan: &Ue4ssUpdatePlan) -> bool {
    const ALLOWED_BLOCKERS: [&str; 2] = [
        "INSTALLED_UE4SS_VERSION_UNKNOWN",
        "UE4SS_TARGET_COMPARISON_UNKNOWN",
    ];

    plan.bounded_pretransition
        && plan.fresh_assessment.installed.state == "DETECTED_VERSION_UNKNOWN"
        && plan.fresh_assessment.target_status == "UNKNOWN"
        && plan.fresh_assessment.assessment == "UNKNOWN"
        && plan.fresh_assessment.blockers.len() == ALLOWED_BLOCKERS.len()
        && ALLOWED_BLOCKERS.iter().all(|allowed| {
            plan.fresh_assessment
                .blockers
                .iter()
                .any(|actual| actual == allowed)
        })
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

/// Execute the complete PM-12I transaction sequence for synthetic proof tests.
/// Production commands use the durable entrypoint; this helper never accepts
/// arbitrary operations.
#[cfg(test)]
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

/// Execute a transaction with an app-data journal that remains available if
/// the process stops after target mutation and before COMMITTED is written.
/// This is the only durable UE4SS transaction entrypoint; the caller still
/// owns the PM-18 authority and real-target gate.
pub(crate) fn run_durable_transaction(
    plan: &Ue4ssUpdatePlan,
    root: &Path,
    root_ref: &str,
    root_identity: &str,
    state_directory: &Path,
    operation_id: &str,
    archive_bytes: &[u8],
    failure: FailurePoint,
) -> Result<SyntheticUe4ssTransactionProof, String> {
    validate_transaction_candidate(plan, true, archive_bytes)?;
    let archive = validated_archive(plan, archive_bytes)?;
    let workspace = create_durable_workspace(state_directory, operation_id)?;
    let mut transaction = SyntheticTransaction::new_with_context(
        root,
        &workspace,
        plan,
        operation_id,
        root_ref,
        root_identity,
    )?;
    transaction.capture_protected()?;
    transaction.write_phase("CREATED")?;
    let result = (|| {
        transaction.write_phase("VALIDATED")?;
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
    match result {
        Ok(proof) => Ok(proof),
        Err(error)
            if matches!(
                failure,
                FailurePoint::InterruptAfterAdd | FailurePoint::InterruptAfterReplace
            ) && error == "TRANSACTION_INTERRUPTED" =>
        {
            Err(error)
        }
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
    }
}

pub(crate) fn has_unfinished_recovery(state_directory: &Path) -> bool {
    match read_durable_records(state_directory) {
        Ok(records) => records
            .iter()
            .any(|(_, record)| is_unfinished_phase(&record.phase)),
        Err(_) => true,
    }
}

pub(crate) fn discover_recovery_at_state(
    state_directory: &Path,
    current_root_ref: &str,
    current_root_identity: &str,
) -> Result<Option<Ue4ssRecoveryCandidate>, String> {
    let records = read_durable_records(state_directory)?;
    let mut unfinished = records
        .into_iter()
        .filter(|(_, record)| is_unfinished_phase(&record.phase))
        .collect::<Vec<_>>();
    if unfinished.is_empty() {
        return Ok(None);
    }
    if unfinished.len() != 1 {
        return Err("MULTIPLE_CONFLICTING_UNFINISHED_UE4SS_OPERATIONS".to_owned());
    }
    let (workspace, record) = unfinished.pop().expect("one unfinished record");
    if !same_root_ref(&record.root_ref, current_root_ref)
        || record.root_identity != current_root_identity
    {
        return Err("UE4SS_RECOVERY_ROOT_MISMATCH".to_owned());
    }
    Ok(Some(recovery_candidate(&workspace, &record)?))
}

pub(crate) fn recover_transaction(
    state_directory: &Path,
    root: &Path,
    current_root_ref: &str,
    current_root_identity: &str,
    operation_id: &str,
    approval_digest: &str,
) -> Result<SyntheticUe4ssTransactionProof, String> {
    let records = read_durable_records(state_directory)?;
    let (workspace, mut record) = records
        .into_iter()
        .find(|(_, record)| record.operation_id == operation_id)
        .ok_or_else(|| "NO_RECOVERY_FOUND".to_owned())?;
    if !is_unfinished_phase(&record.phase) {
        return Err("RECOVERY_ALREADY_TERMINAL".to_owned());
    }
    if !same_root_ref(&record.root_ref, current_root_ref)
        || record.root_identity != current_root_identity
    {
        return Err("UE4SS_RECOVERY_ROOT_MISMATCH".to_owned());
    }
    if recovery_approval_digest(&record)? != approval_digest {
        return Err("APPROVAL_BINDING_MISMATCH".to_owned());
    }
    if matches!(
        record.phase.as_str(),
        "CREATED" | "VALIDATED" | "STAGED" | "BACKED_UP"
    ) {
        record.phase = "ROLLED_BACK".to_owned();
        write_record(&workspace.join("transaction.json"), &record)?;
        return Ok(recovery_proof(&record, "ABORTED_BEFORE_TARGET_MUTATION"));
    }

    validate_recovery_root(root, &record)?;

    let mut add_removals = Vec::new();
    let mut replace_restores = Vec::new();
    for path in &record.add_targets {
        let target = safe_join(root, path)?;
        match fs::symlink_metadata(&target) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if record.post_states.contains_key(path) {
                    return Err("RECOVERY_ADD_TARGET_MISSING".to_owned());
                }
            }
            Err(_) => return Err("RECOVERY_REQUIRED".to_owned()),
            Ok(_) => {
                let expected = record
                    .post_states
                    .get(path)
                    .ok_or_else(|| "RECOVERY_ADD_IDENTITY_UNPROVEN".to_owned())?;
                let current = capture_state(&target)
                    .map_err(|_| "RECOVERY_ADD_IDENTITY_UNPROVEN".to_owned())?;
                if current != *expected {
                    return Err("RECOVERY_ADD_IDENTITY_MISMATCH".to_owned());
                }
                add_removals.push((path.clone(), current));
            }
        }
    }
    for path in &record.replace_targets {
        let before = record
            .pre_states
            .get(path)
            .ok_or_else(|| "RECOVERY_PRE_STATE_MISSING".to_owned())?;
        let backup_ref = record
            .backup_files
            .get(path)
            .ok_or_else(|| "RECOVERY_BACKUP_REFERENCE_MISSING".to_owned())?;
        let backup = safe_join(&workspace, backup_ref)?;
        let backup_state =
            capture_state(&backup).map_err(|_| "RECOVERY_BACKUP_MISSING".to_owned())?;
        if !same_content(&backup_state, before) {
            return Err("RECOVERY_BACKUP_INTEGRITY_FAILED".to_owned());
        }
        let target = safe_join(root, path)?;
        match fs::symlink_metadata(&target) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err("RECOVERY_TARGET_MISSING".to_owned())
            }
            Err(_) => return Err("RECOVERY_REQUIRED".to_owned()),
            Ok(_) => {
                let current = capture_state(&target).map_err(|_| "RECOVERY_REQUIRED".to_owned())?;
                if current == *before {
                    continue;
                }
                let expected = record
                    .post_states
                    .get(path)
                    .ok_or_else(|| "RECOVERY_REPLACE_IDENTITY_UNPROVEN".to_owned())?;
                if current != *expected {
                    return Err("RECOVERY_REPLACE_IDENTITY_MISMATCH".to_owned());
                }
                replace_restores.push((path.clone(), backup, before.clone()));
            }
        }
    }

    record.phase = "ROLLING_BACK".to_owned();
    write_record(&workspace.join("transaction.json"), &record)?;
    for (path, current) in add_removals {
        let target = safe_join(root, &path)?;
        if capture_state(&target).map_err(|_| "RECOVERY_REQUIRED".to_owned())? != current {
            return Err("RECOVERY_IDENTITY_CHANGED_DURING_ROLLBACK".to_owned());
        }
        fs::remove_file(target).map_err(|_| "RECOVERY_REMOVE_FAILED".to_owned())?;
    }
    for (path, backup, before) in replace_restores {
        let target = safe_join(root, &path)?;
        let current = capture_state(&target).map_err(|_| "RECOVERY_REQUIRED".to_owned())?;
        if record
            .post_states
            .get(&path)
            .is_none_or(|expected| *expected != current)
        {
            return Err("RECOVERY_IDENTITY_CHANGED_DURING_ROLLBACK".to_owned());
        }
        fs::remove_file(&target).map_err(|_| "RECOVERY_REMOVE_FAILED".to_owned())?;
        create_safe_parents(root, &path)?;
        let bytes = fs::read(&backup).map_err(|_| "RECOVERY_BACKUP_MISSING".to_owned())?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(|_| "RECOVERY_RESTORE_COLLISION".to_owned())?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| "RECOVERY_RESTORE_FAILED".to_owned())?;
        drop(file);
        if !same_content(
            &capture_state(&target).map_err(|_| "RECOVERY_RESTORE_VERIFY_FAILED".to_owned())?,
            &before,
        ) {
            return Err("RECOVERY_RESTORE_VERIFY_FAILED".to_owned());
        }
    }
    validate_recovery_root(root, &record)?;
    record.phase = "ROLLED_BACK".to_owned();
    write_record(&workspace.join("transaction.json"), &record)?;
    Ok(recovery_proof(&record, "EXACT_PRE_STATE:RESTART_RECOVERY"))
}

fn recovery_proof(
    record: &Ue4ssTransactionRecord,
    rollback: &str,
) -> SyntheticUe4ssTransactionProof {
    SyntheticUe4ssTransactionProof {
        status: "ROLLED_BACK".to_owned(),
        rollback: rollback.to_owned(),
        phase: "ROLLED_BACK".to_owned(),
        staged_targets: record
            .add_targets
            .iter()
            .chain(record.replace_targets.iter())
            .cloned()
            .collect(),
        backup_targets: record.backup_refs.clone(),
        real_environment_writes: 0,
    }
}

impl SyntheticTransaction {
    #[cfg(test)]
    fn new(root: &Path, workspace: &Path, plan: &Ue4ssUpdatePlan) -> Result<Self, String> {
        let root_ref = root.to_string_lossy().into_owned();
        let root_identity = format!("synthetic-root:{root_ref}");
        Self::new_with_context(
            root,
            workspace,
            plan,
            &format!(
                "pm12i-synthetic-{}",
                WORKSPACE_COUNTER.load(Ordering::Relaxed)
            ),
            &root_ref,
            &root_identity,
        )
    }

    fn new_with_context(
        root: &Path,
        workspace: &Path,
        plan: &Ue4ssUpdatePlan,
        operation_id: &str,
        root_ref: &str,
        root_identity: &str,
    ) -> Result<Self, String> {
        let selected = plan
            .selected_pal_schema_release
            .as_ref()
            .ok_or_else(|| "TARGET_PALSCHEMA_RELEASE_UNKNOWN".to_owned())?;
        let package = &plan.target_ue4ss;
        let mut add_targets = Vec::new();
        let mut replace_targets = Vec::new();
        let mut known_targets = Vec::new();
        let mut expected_post = BTreeMap::new();
        for operation in &plan.operations {
            let path = safe_relative(&operation.relative_path)?;
            match operation.action.as_str() {
                "ADD" => add_targets.push(folded(&path)),
                "REPLACE" => replace_targets.push(folded(&path)),
                _ => {}
            }
            if matches!(
                operation.action.as_str(),
                "KEEP" | "ADD" | "REPLACE" | "PRESERVE_PROTECTED"
            ) {
                known_targets.push(folded(&path));
            }
            if let Some(hash) = operation.target_sha256.as_deref() {
                if matches!(operation.action.as_str(), "ADD" | "REPLACE") {
                    expected_post.insert(folded(&path), hash.to_owned());
                }
            }
        }
        add_targets.sort();
        replace_targets.sort();
        known_targets.sort();
        known_targets.dedup();
        let record = Ue4ssTransactionRecord {
            schema: TRANSACTION_RECORD_SCHEMA.to_owned(),
            operation_id: operation_id.to_owned(),
            root_ref: root_ref.to_owned(),
            root_identity: root_identity.to_owned(),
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
            known_targets,
            backup_files: BTreeMap::new(),
            pre_state_hashes: BTreeMap::new(),
            pre_states: BTreeMap::new(),
            expected_post_state_hashes: expected_post,
            post_states: BTreeMap::new(),
            protected_states: BTreeMap::new(),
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
        write_record(&self.record_path, &self.record)
    }

    fn capture_protected(&mut self) -> Result<(), String> {
        for (path, full) in list_regular_files(&self.root)? {
            if is_protected(&path) {
                let state = capture_state(&full)?;
                self.protected_before.insert(path.clone(), state.clone());
                self.record.protected_states.insert(path, state);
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
        let install_base_coordinates = plan
            .target_ue4ss
            .members
            .iter()
            .any(|member| is_package_install_base_coordinate(&member.relative_path));
        for directory in list_directories(&self.root)? {
            let prefix = format!("{}\\", folded(&directory));
            if (!install_base_coordinates || is_management_namespace_path(&directory))
                && !is_protected(&directory)
                && !allowed.iter().any(|path| path.starts_with(&prefix))
            {
                return Err("UNKNOWN_UE4SS_CONTENT".to_owned());
            }
        }
        for (path, _) in list_regular_files(&self.root)? {
            if (!install_base_coordinates || is_management_namespace_path(&path))
                && !is_protected(&path)
                && !allowed.contains(&folded(&path))
                && folded(&path) != "ue4ss\\ue4ss.log"
            {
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
            self.record
                .pre_states
                .insert(key.clone(), source_state.clone());
            self.record
                .backup_files
                .insert(key.clone(), format!("backup\\{}", key.replace('/', "\\")));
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
            self.published.insert(key.clone(), state);
            if let Some(published) = self.published.get(&key) {
                self.record
                    .post_states
                    .insert(key.clone(), published.clone());
            }
            self.write_phase("APPLYING")?;
            applied += 1;
            if failure == FailurePoint::MidApply && applied >= 1 {
                return Err("FAILURE_MID_APPLY".to_owned());
            }
            if (failure == FailurePoint::InterruptAfterAdd && operation.action == "ADD")
                || (failure == FailurePoint::InterruptAfterReplace && operation.action == "REPLACE")
            {
                return Err("TRANSACTION_INTERRUPTED".to_owned());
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

fn create_durable_workspace(state_directory: &Path, operation_id: &str) -> Result<PathBuf, String> {
    if !valid_operation_id(operation_id) {
        return Err("INVALID_TRANSACTION_ID".to_owned());
    }
    let metadata =
        fs::symlink_metadata(state_directory).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_owned())?;
    if !metadata.is_dir() || is_reparse(&metadata) {
        return Err("TRANSACTION_STATE_UNSAFE".to_owned());
    }
    let namespace = state_directory.join(UE4SS_STATE_NAMESPACE);
    match fs::symlink_metadata(&namespace) {
        Ok(metadata) if metadata.is_dir() && !is_reparse(&metadata) => {}
        Ok(_) => return Err("TRANSACTION_STATE_UNSAFE".to_owned()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&namespace).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_owned())?;
        }
        Err(_) => return Err("TRANSACTION_STATE_UNSAFE".to_owned()),
    }
    let workspace = namespace.join(operation_id);
    if fs::symlink_metadata(&workspace).is_ok() {
        return Err("UE4SS_TRANSACTION_ALREADY_EXISTS".to_owned());
    }
    fs::create_dir(&workspace).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_owned())?;
    fs::create_dir(workspace.join("staging")).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_owned())?;
    fs::create_dir(workspace.join("backup")).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_owned())?;
    Ok(workspace)
}

fn write_record(path: &Path, record: &Ue4ssTransactionRecord) -> Result<(), String> {
    if let Ok(metadata) = fs::symlink_metadata(path) {
        if is_reparse(&metadata) || !metadata.is_file() {
            return Err("RECORD_WRITE_FAILED".to_owned());
        }
    }
    let bytes = serde_json::to_vec(record).map_err(|_| "RECORD_SERIALIZE_FAILED".to_owned())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .map_err(|_| "RECORD_WRITE_FAILED".to_owned())?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| "RECORD_WRITE_FAILED".to_owned())
}

fn read_durable_records(
    state_directory: &Path,
) -> Result<Vec<(PathBuf, Ue4ssTransactionRecord)>, String> {
    let namespace = state_directory.join(UE4SS_STATE_NAMESPACE);
    let metadata = match fs::symlink_metadata(&namespace) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err("RECOVERY_REQUIRED".to_owned()),
        Ok(metadata) => metadata,
    };
    if !metadata.is_dir() || is_reparse(&metadata) {
        return Err("RECOVERY_REQUIRED".to_owned());
    }
    let mut records = Vec::new();
    for (index, entry) in fs::read_dir(&namespace)
        .map_err(|_| "RECOVERY_REQUIRED".to_owned())?
        .enumerate()
    {
        if index >= MAX_RECOVERY_OPERATIONS {
            return Err("RECOVERY_REQUIRED".to_owned());
        }
        let entry = entry.map_err(|_| "RECOVERY_REQUIRED".to_owned())?;
        let operation_id = entry.file_name().to_string_lossy().into_owned();
        if !valid_operation_id(&operation_id) {
            return Err("RECOVERY_REQUIRED".to_owned());
        }
        let workspace = entry.path();
        let workspace_metadata =
            fs::symlink_metadata(&workspace).map_err(|_| "RECOVERY_REQUIRED".to_owned())?;
        if !workspace_metadata.is_dir() || is_reparse(&workspace_metadata) {
            return Err("RECOVERY_REQUIRED".to_owned());
        }
        for child in fs::read_dir(&workspace).map_err(|_| "RECOVERY_REQUIRED".to_owned())? {
            let child = child.map_err(|_| "RECOVERY_REQUIRED".to_owned())?;
            let name = child.file_name().to_string_lossy().into_owned();
            if !matches!(name.as_str(), "transaction.json" | "staging" | "backup") {
                return Err("RECOVERY_REQUIRED".to_owned());
            }
            let child_metadata =
                fs::symlink_metadata(child.path()).map_err(|_| "RECOVERY_REQUIRED".to_owned())?;
            if (name == "staging" || name == "backup")
                && (!child_metadata.is_dir() || is_reparse(&child_metadata))
            {
                return Err("RECOVERY_REQUIRED".to_owned());
            }
            if name == "transaction.json"
                && (!child_metadata.is_file()
                    || is_reparse(&child_metadata)
                    || child_metadata.len() > MAX_TRANSACTION_RECORD_BYTES)
            {
                return Err("RECOVERY_REQUIRED".to_owned());
            }
        }
        let record_path = workspace.join("transaction.json");
        let bytes = fs::read(&record_path).map_err(|_| "RECOVERY_REQUIRED".to_owned())?;
        let record: Ue4ssTransactionRecord =
            serde_json::from_slice(&bytes).map_err(|_| "RECOVERY_REQUIRED".to_owned())?;
        validate_record(&record, &operation_id)?;
        records.push((workspace, record));
    }
    Ok(records)
}

fn validate_record(record: &Ue4ssTransactionRecord, directory_id: &str) -> Result<(), String> {
    if record.schema != TRANSACTION_RECORD_SCHEMA
        || record.operation_id != directory_id
        || !valid_operation_id(&record.operation_id)
        || record.root_ref.is_empty()
        || record.root_ref.len() > MAX_PATH_LENGTH * 64
        || record.root_ref.contains('\0')
        || record.root_identity.is_empty()
        || record.root_identity.len() > MAX_PATH_LENGTH * 8
        || record.target_package_identity.is_empty()
    {
        return Err("RECOVERY_JOURNAL_INVALID".to_owned());
    }
    if !matches!(
        record.phase.as_str(),
        "CREATED"
            | "VALIDATED"
            | "STAGED"
            | "BACKED_UP"
            | "APPLYING"
            | "APPLIED"
            | "ROLLING_BACK"
            | "COMMITTED"
            | "ROLLED_BACK"
    ) {
        return Err("RECOVERY_JOURNAL_INVALID".to_owned());
    }
    let mut known_targets = HashSet::new();
    for path in &record.known_targets {
        let normalized = safe_relative(path).map_err(|_| "RECOVERY_JOURNAL_INVALID".to_owned())?;
        if folded(&normalized) != *path || !known_targets.insert(path.clone()) {
            return Err("RECOVERY_JOURNAL_INVALID".to_owned());
        }
    }
    for path in record
        .add_targets
        .iter()
        .chain(record.replace_targets.iter())
        .chain(record.backup_refs.iter())
    {
        let normalized = safe_relative(path).map_err(|_| "RECOVERY_JOURNAL_INVALID".to_owned())?;
        if folded(&normalized) != *path {
            return Err("RECOVERY_JOURNAL_INVALID".to_owned());
        }
    }
    let add = record.add_targets.iter().cloned().collect::<HashSet<_>>();
    let replace = record
        .replace_targets
        .iter()
        .cloned()
        .collect::<HashSet<_>>();
    if add.len() != record.add_targets.len()
        || replace.len() != record.replace_targets.len()
        || !add.is_disjoint(&replace)
        || record.backup_refs.iter().collect::<HashSet<_>>() != replace.iter().collect()
        || !record
            .known_targets
            .iter()
            .all(|path| safe_relative(path).is_ok())
    {
        return Err("RECOVERY_JOURNAL_INVALID".to_owned());
    }
    let expected = add
        .iter()
        .chain(replace.iter())
        .cloned()
        .collect::<HashSet<_>>();
    if record.expected_post_state_hashes.len() != expected.len()
        || !record
            .expected_post_state_hashes
            .iter()
            .all(|(path, hash)| expected.contains(path) && valid_digest(hash))
        || record.pre_states.keys().any(|path| !replace.contains(path))
        || record
            .post_states
            .keys()
            .any(|path| !expected.contains(path))
        || record.pre_states.keys().any(|path| {
            record.pre_state_hashes.get(path)
                != record.pre_states.get(path).map(|state| &state.sha256)
        })
        || record.post_states.iter().any(|(path, state)| {
            !valid_digest(&state.sha256)
                || record.expected_post_state_hashes.get(path) != Some(&state.sha256)
                || state.identity.is_empty()
        })
        || record
            .protected_states
            .keys()
            .any(|path| !is_protected(path))
    {
        return Err("RECOVERY_JOURNAL_INVALID".to_owned());
    }
    for (path, backup) in &record.backup_files {
        if !replace.contains(path)
            || !backup.starts_with("backup\\")
            || safe_relative(backup).is_err()
        {
            return Err("RECOVERY_JOURNAL_INVALID".to_owned());
        }
    }
    if !record
        .backup_files
        .keys()
        .all(|path| replace.contains(path))
    {
        return Err("RECOVERY_JOURNAL_INVALID".to_owned());
    }
    Ok(())
}

fn valid_operation_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 160
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn is_unfinished_phase(phase: &str) -> bool {
    !matches!(phase, "COMMITTED" | "ROLLED_BACK")
}

fn same_root_ref(left: &str, right: &str) -> bool {
    #[cfg(windows)]
    {
        left.eq_ignore_ascii_case(right)
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

fn recovery_approval_digest(record: &Ue4ssTransactionRecord) -> Result<String, String> {
    let bytes = serde_json::to_vec(record).map_err(|_| "APPROVAL_BINDING_FAILED".to_owned())?;
    Ok(digest_bytes(&bytes))
}

fn recovery_candidate(
    _workspace: &Path,
    record: &Ue4ssTransactionRecord,
) -> Result<Ue4ssRecoveryCandidate, String> {
    Ok(Ue4ssRecoveryCandidate {
        operation_id: record.operation_id.clone(),
        root_ref: record.root_ref.clone(),
        root_identity: record.root_identity.clone(),
        phase: record.phase.clone(),
        add_targets: record.add_targets.clone(),
        replace_targets: record.replace_targets.clone(),
        backup_targets: record.backup_refs.clone(),
        target_count: record.add_targets.len() + record.replace_targets.len(),
        approval_digest: recovery_approval_digest(record)?,
    })
}

fn validate_recovery_root(root: &Path, record: &Ue4ssTransactionRecord) -> Result<(), String> {
    let metadata =
        fs::symlink_metadata(root).map_err(|_| "RECOVERY_ROOT_UNAVAILABLE".to_owned())?;
    if !metadata.is_dir() || is_reparse(&metadata) {
        return Err("RECOVERY_ROOT_UNSAFE".to_owned());
    }
    let files = list_regular_files(root)?;
    let directories = list_directories(root)?;
    let known = record
        .known_targets
        .iter()
        .map(|value| folded(value))
        .collect::<HashSet<_>>();
    let install_base_coordinates = record
        .known_targets
        .iter()
        .any(|path| is_package_install_base_coordinate(path));
    for directory in directories {
        let prefix = format!("{}\\", folded(&directory));
        if (!install_base_coordinates || is_management_namespace_path(&directory))
            && !is_protected(&directory)
            && !known.iter().any(|path| path.starts_with(&prefix))
        {
            return Err("RECOVERY_UNKNOWN_CONTENT".to_owned());
        }
    }
    for (path, _) in files {
        if (!install_base_coordinates || is_management_namespace_path(&path))
            && !is_protected(&path)
            && !known.contains(&folded(&path))
        {
            return Err("RECOVERY_UNKNOWN_CONTENT".to_owned());
        }
    }
    if !record.protected_states.is_empty() {
        let current = list_regular_files(root)?
            .into_iter()
            .filter(|(path, _)| is_protected(path))
            .map(|(path, full)| capture_state(&full).map(|state| (path, state)))
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        if current != record.protected_states {
            return Err("RECOVERY_PROTECTED_CONTENT_CHANGED".to_owned());
        }
    }
    Ok(())
}

#[cfg(test)]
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
    let path = path.strip_prefix("ue4ss\\").unwrap_or(&path);
    path == "ue4ss-settings.ini"
        || path == "mods.txt"
        || path == "mods.json"
        || path == "mods"
        || path.starts_with("mods\\")
}

pub(crate) fn is_protected_path(path: &str) -> bool {
    is_protected(path)
}

fn is_management_namespace_path(path: &str) -> bool {
    let path = folded(path);
    path == "ue4ss" || path.starts_with("ue4ss\\") || path == "dwmapi.dll"
}

fn is_package_install_base_coordinate(path: &str) -> bool {
    let path = folded(path);
    path == "dwmapi.dll" || path.starts_with("ue4ss\\")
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
        Ue4ssCompositeLayoutCorrelation, Ue4ssCurrentState, Ue4ssExpectedPostState,
        Ue4ssFileClassification, Ue4ssOfficialPackageEvidence, Ue4ssPackageMember,
        Ue4ssSelectedPalSchemaRelease, Ue4ssTargetPackage, Ue4ssUpdateOperation,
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
            package_identity: crate::ue4ss_management::Ue4ssPackageIdentityAssessment {
                status: "MATCH".to_owned(),
                members: Vec::new(),
                manifest_issues: Vec::new(),
                evidence_issues: Vec::new(),
                placement_qualification: None,
            },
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
            ambiguous_candidates: Vec::new(),
            composite_layout_correlation: Ue4ssCompositeLayoutCorrelation {
                status: "NOT_APPLICABLE".to_owned(),
                release_tag: None,
                legacy_core_qualification:
                    crate::ue4ss_management::Ue4ssCoreCandidateQualification {
                        relative_path: "Pal\\Binaries\\Win64\\UE4SS.dll".to_owned(),
                        status: "UNVERIFIABLE".to_owned(),
                        comparison_target_tag: None,
                    },
                evidence: Vec::new(),
            },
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
            bounded_pretransition: false,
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
    fn win64_package_coordinate_transaction_ignores_game_files_and_recovers_same_targets() {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm20-transaction-coordinate-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("ue4ss/UE4SS_SDK_Backends")).expect("Win64 base");
        fs::write(root.join("dwmapi.dll"), b"old proxy").expect("old proxy");
        fs::write(root.join("ue4ss/UE4SS.dll"), b"old core").expect("old core");
        fs::write(root.join("Palworld-Win64-Shipping.exe"), b"game").expect("game file");

        let bytes = archive(&[
            ("dwmapi.dll", b"new proxy"),
            ("ue4ss/UE4SS.dll", b"new core"),
            ("ue4ss/UE4SS_SDK_Backends/UE4SS.json", b"backend manifest"),
        ]);
        let mut plan = plan(&root, &bytes);
        let members = vec![
            Ue4ssPackageMember {
                relative_path: "dwmapi.dll".to_owned(),
                entry_type: "FILE".to_owned(),
                uncompressed_size: b"new proxy".len() as u64,
                sha256: sha(b"new proxy"),
            },
            Ue4ssPackageMember {
                relative_path: "ue4ss\\UE4SS.dll".to_owned(),
                entry_type: "FILE".to_owned(),
                uncompressed_size: b"new core".len() as u64,
                sha256: sha(b"new core"),
            },
            Ue4ssPackageMember {
                relative_path: "ue4ss\\UE4SS_SDK_Backends\\UE4SS.json".to_owned(),
                entry_type: "FILE".to_owned(),
                uncompressed_size: b"backend manifest".len() as u64,
                sha256: sha(b"backend manifest"),
            },
        ];
        plan.target_ue4ss.members = members.clone();
        plan.fresh_assessment.official_package.members = members;
        plan.current_ue4ss.root_ref = "pal\\binaries\\win64\\ue4ss".to_owned();
        plan.root_ref = "C:\\Palworld".to_owned();
        plan.operations = vec![
            Ue4ssUpdateOperation {
                action: "REPLACE".to_owned(),
                relative_path: "dwmapi.dll".to_owned(),
                current_sha256: Some(sha(b"old proxy")),
                target_sha256: Some(sha(b"new proxy")),
            },
            Ue4ssUpdateOperation {
                action: "REPLACE".to_owned(),
                relative_path: "ue4ss\\UE4SS.dll".to_owned(),
                current_sha256: Some(sha(b"old core")),
                target_sha256: Some(sha(b"new core")),
            },
            Ue4ssUpdateOperation {
                action: "ADD".to_owned(),
                relative_path: "ue4ss\\UE4SS_SDK_Backends\\UE4SS.json".to_owned(),
                current_sha256: None,
                target_sha256: Some(sha(b"backend manifest")),
            },
        ];
        plan.affected_targets = vec![
            "dwmapi.dll".to_owned(),
            "ue4ss\\UE4SS.dll".to_owned(),
            "ue4ss\\UE4SS_SDK_Backends\\UE4SS.json".to_owned(),
        ];
        plan.backup_candidate_refs = vec!["dwmapi.dll".to_owned(), "ue4ss\\UE4SS.dll".to_owned()];
        plan.protected_refs.clear();
        plan.expected_post_state = plan
            .affected_targets
            .iter()
            .map(|path| Ue4ssExpectedPostState {
                relative_path: path.clone(),
                state: "TARGET_PACKAGE".to_owned(),
                sha256: Some(match path.as_str() {
                    "dwmapi.dll" => sha(b"new proxy"),
                    "ue4ss\\UE4SS.dll" => sha(b"new core"),
                    _ => sha(b"backend manifest"),
                }),
            })
            .collect();

        let state = durable_state("package-coordinate");
        let root_ref = "C:\\Palworld";
        let root_identity = "synthetic-palworld-root";
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                root_ref,
                root_identity,
                &state,
                "pm20-package-coordinate-0",
                &bytes,
                FailurePoint::InterruptAfterAdd,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        assert_eq!(
            fs::read(root.join("dwmapi.dll")).expect("new proxy"),
            b"new proxy"
        );
        assert!(root.join("ue4ss/UE4SS_SDK_Backends/UE4SS.json").exists());
        assert!(root.join("Palworld-Win64-Shipping.exe").exists());

        let candidate = discover_recovery_at_state(&state, root_ref, root_identity)
            .expect("discover coordinate recovery")
            .expect("unfinished coordinate recovery");
        recover_transaction(
            &state,
            &root,
            root_ref,
            root_identity,
            &candidate.operation_id,
            &candidate.approval_digest,
        )
        .expect("recover coordinate transaction");
        assert_eq!(
            fs::read(root.join("dwmapi.dll")).expect("restored proxy"),
            b"old proxy"
        );
        assert_eq!(
            fs::read(root.join("ue4ss/UE4SS.dll")).expect("restored core"),
            b"old core"
        );
        assert!(!root.join("ue4ss/UE4SS_SDK_Backends/UE4SS.json").exists());
        assert!(root.join("Palworld-Win64-Shipping.exe").exists());
        assert!(!has_unfinished_recovery(&state));
        fs::remove_dir_all(root).expect("remove coordinate transaction root");
        fs::remove_dir_all(state).expect("remove coordinate transaction state");
    }

    fn durable_state(label: &str) -> PathBuf {
        let state = std::env::temp_dir().join(format!(
            "palguard-pm19-state-{label}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(&state).expect("durable state");
        state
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
    fn bounded_pretransition_allows_only_exact_version_unknown_assessment() {
        let (root, archive, mut plan) = fixture("pretransition-version-unknown");
        plan.bounded_pretransition = true;
        plan.fresh_assessment.installed = InstalledVersionEvidence {
            state: "DETECTED_VERSION_UNKNOWN".to_owned(),
            version: None,
            evidence: vec!["bounded legacy fallback evidence".to_owned()],
        };
        plan.fresh_assessment.target_status = "UNKNOWN".to_owned();
        plan.fresh_assessment.assessment = "UNKNOWN".to_owned();
        plan.fresh_assessment.blockers = vec![
            "INSTALLED_UE4SS_VERSION_UNKNOWN".to_owned(),
            "UE4SS_TARGET_COMPARISON_UNKNOWN".to_owned(),
        ];

        assert!(validate_transaction_candidate(&plan, true, &archive).is_ok());

        let mut fallback = plan.clone();
        fallback.bounded_pretransition = false;
        assert_eq!(
            validate_transaction_candidate(&fallback, true, &archive).unwrap_err(),
            "UNKNOWN_OR_UNSAFE_UE4SS_STATE"
        );

        let mut extra_blocker = plan.clone();
        extra_blocker
            .fresh_assessment
            .blockers
            .push("UNKNOWN_UE4SS_CONTENT".to_owned());
        assert_eq!(
            validate_transaction_candidate(&extra_blocker, true, &archive).unwrap_err(),
            "UNKNOWN_OR_UNSAFE_UE4SS_STATE"
        );

        let mut unknown_file = plan.clone();
        unknown_file
            .fresh_assessment
            .files
            .push(Ue4ssFileClassification {
                relative_path: "ue4ss\\external.dll".to_owned(),
                classification: "unknown/external content".to_owned(),
                package_member: None,
                evidence: "untrusted".to_owned(),
            });
        assert_eq!(
            validate_transaction_candidate(&unknown_file, true, &archive).unwrap_err(),
            "UNKNOWN_OR_UNSAFE_UE4SS_STATE"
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
    fn exact_ue4ss_runtime_log_is_preserved_and_not_a_transaction_target() {
        let (root, archive, mut plan) = fixture("runtime-log");
        let ue4ss = root.join("ue4ss");
        fs::create_dir(&ue4ss).expect("ue4ss directory");
        fs::write(ue4ss.join("sentinel.dll"), b"sentinel").expect("known descendant");
        let log = ue4ss.join("UE4SS.log");
        fs::write(&log, b"runtime evidence").expect("runtime log");
        plan.operations.push(Ue4ssUpdateOperation {
            action: "KEEP".to_owned(),
            relative_path: "ue4ss\\sentinel.dll".to_owned(),
            current_sha256: None,
            target_sha256: Some(sha(b"sentinel")),
        });

        assert!(!plan.operations.iter().any(|operation| {
            operation.relative_path.eq_ignore_ascii_case("ue4ss\\UE4SS.log")
        }));
        assert!(!plan
            .backup_candidate_refs
            .iter()
            .any(|path| path.eq_ignore_ascii_case("ue4ss\\UE4SS.log")));
        let proof = run_bounded_transaction(&plan, &root, &archive, FailurePoint::None)
            .expect("exact runtime evidence log is allowed");
        assert!(!proof
            .staged_targets
            .iter()
            .any(|path| path.eq_ignore_ascii_case("ue4ss\\UE4SS.log")));
        assert!(!proof
            .backup_targets
            .iter()
            .any(|path| path.eq_ignore_ascii_case("ue4ss\\UE4SS.log")));
        assert_eq!(fs::read(&log).expect("runtime log remains"), b"runtime evidence");
        assert_eq!(proof.real_environment_writes, 0);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn other_ue4ss_log_remains_unknown_content() {
        let (root, archive, mut plan) = fixture("other-log");
        let ue4ss = root.join("ue4ss");
        fs::create_dir(&ue4ss).expect("ue4ss directory");
        fs::write(ue4ss.join("sentinel.dll"), b"sentinel").expect("known descendant");
        fs::write(ue4ss.join("Other.log"), b"other log").expect("other log");
        plan.operations.push(Ue4ssUpdateOperation {
            action: "KEEP".to_owned(),
            relative_path: "ue4ss\\sentinel.dll".to_owned(),
            current_sha256: None,
            target_sha256: Some(sha(b"sentinel")),
        });
        assert_eq!(
            run_bounded_transaction(&plan, &root, &archive, FailurePoint::None).unwrap_err(),
            "UNKNOWN_UE4SS_CONTENT"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn nested_ue4ss_runtime_log_remains_unknown_content() {
        let (root, archive, mut plan) = fixture("nested-runtime-log");
        let nested = root.join("ue4ss/nested");
        fs::create_dir_all(&nested).expect("nested ue4ss directory");
        fs::write(nested.join("sentinel.dll"), b"sentinel").expect("known nested descendant");
        fs::write(nested.join("UE4SS.log"), b"nested runtime log").expect("nested log");
        plan.operations.push(Ue4ssUpdateOperation {
            action: "KEEP".to_owned(),
            relative_path: "ue4ss\\nested\\sentinel.dll".to_owned(),
            current_sha256: None,
            target_sha256: Some(sha(b"sentinel")),
        });
        assert_eq!(
            run_bounded_transaction(&plan, &root, &archive, FailurePoint::None).unwrap_err(),
            "UNKNOWN_UE4SS_CONTENT"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn ue4ss_runtime_log_directory_is_not_runtime_evidence() {
        let (root, archive, mut plan) = fixture("runtime-log-directory");
        let ue4ss = root.join("ue4ss");
        fs::create_dir(&ue4ss).expect("ue4ss directory");
        fs::write(ue4ss.join("sentinel.dll"), b"sentinel").expect("known descendant");
        fs::create_dir_all(ue4ss.join("UE4SS.log")).expect("runtime log directory");
        plan.operations.push(Ue4ssUpdateOperation {
            action: "KEEP".to_owned(),
            relative_path: "ue4ss\\sentinel.dll".to_owned(),
            current_sha256: None,
            target_sha256: Some(sha(b"sentinel")),
        });
        assert_eq!(
            run_bounded_transaction(&plan, &root, &archive, FailurePoint::None).unwrap_err(),
            "UNKNOWN_UE4SS_CONTENT"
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
    fn prefixed_protected_operation_is_rejected_before_transaction() {
        let (root, archive, mut plan) = fixture("prefixed-protected-gate");
        plan.operations.push(Ue4ssUpdateOperation {
            action: "ADD".to_owned(),
            relative_path: "ue4ss\\Mods\\mods.json".to_owned(),
            current_sha256: None,
            target_sha256: Some("a".repeat(64)),
        });
        assert_eq!(
            validate_transaction_candidate(&plan, true, &archive).unwrap_err(),
            "PROTECTED_OR_INVALID_ADD"
        );
        let _ = fs::remove_dir_all(root);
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

    #[test]
    fn restart_recovery_removes_only_transaction_created_add_after_interruption() {
        let (root, archive, plan) = fixture("pm19-add-restart");
        let state = durable_state("add-restart");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                &root_ref,
                &root_identity,
                &state,
                "pm19-add-restart-0",
                &archive,
                FailurePoint::InterruptAfterAdd,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        let candidate = discover_recovery_at_state(&state, &root_ref, &root_identity)
            .expect("discover")
            .expect("unfinished");
        assert_eq!(candidate.phase, "APPLYING");
        assert_eq!(candidate.add_targets, vec!["new.dll"]);
        let proof = recover_transaction(
            &state,
            &root,
            &root_ref,
            &root_identity,
            &candidate.operation_id,
            &candidate.approval_digest,
        )
        .expect("restart recovery");
        assert_eq!(proof.status, "ROLLED_BACK");
        assert!(!root.join("new.dll").exists());
        assert_eq!(
            fs::read(root.join("ue4ss.dll")).expect("replace restored"),
            b"old"
        );
        assert_eq!(
            fs::read(root.join("UE4SS-settings.ini")).expect("protected"),
            b"user settings"
        );
        assert!(
            discover_recovery_at_state(&state, &root_ref, &root_identity)
                .expect("completed discovery")
                .is_none()
        );
        assert!(!has_unfinished_recovery(&state));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);
    }

    #[test]
    fn restart_recovery_restores_verified_replace_after_interruption() {
        let (root, archive, plan) = fixture("pm19-replace-restart");
        let state = durable_state("replace-restart");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                &root_ref,
                &root_identity,
                &state,
                "pm19-replace-restart-0",
                &archive,
                FailurePoint::InterruptAfterReplace,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        assert_eq!(
            fs::read(root.join("ue4ss.dll")).expect("new target"),
            b"new"
        );
        let candidate = discover_recovery_at_state(&state, &root_ref, &root_identity)
            .expect("discover")
            .expect("unfinished");
        let proof = recover_transaction(
            &state,
            &root,
            &root_ref,
            &root_identity,
            &candidate.operation_id,
            &candidate.approval_digest,
        )
        .expect("restart recovery");
        assert_eq!(proof.status, "ROLLED_BACK");
        assert_eq!(fs::read(root.join("ue4ss.dll")).expect("restored"), b"old");
        assert!(!root.join("new.dll").exists());
        assert!(!has_unfinished_recovery(&state));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);
    }

    #[test]
    fn restart_recovery_fails_closed_on_add_collision_or_missing_target() {
        let (root, archive, plan) = fixture("pm19-add-collision");
        let state = durable_state("add-collision");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                &root_ref,
                &root_identity,
                &state,
                "pm19-add-collision-0",
                &archive,
                FailurePoint::InterruptAfterAdd,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        fs::write(root.join("new.dll"), b"collision").expect("collision");
        let candidate = discover_recovery_at_state(&state, &root_ref, &root_identity)
            .expect("discover")
            .expect("unfinished");
        assert_eq!(
            recover_transaction(
                &state,
                &root,
                &root_ref,
                &root_identity,
                &candidate.operation_id,
                &candidate.approval_digest,
            )
            .unwrap_err(),
            "RECOVERY_ADD_IDENTITY_MISMATCH"
        );
        assert!(has_unfinished_recovery(&state));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);
    }

    #[test]
    fn pre_mutation_recovery_aborts_unknown_content_without_target_mutation() {
        for (index, phase) in ["CREATED", "VALIDATED", "STAGED", "BACKED_UP"]
            .iter()
            .copied()
            .enumerate()
        {
            let (root, archive, plan) = fixture(&format!("pm20-pre-mutation-{index}"));
            let state = durable_state(&format!("pm20-pre-mutation-{index}"));
            let root_ref = root.to_string_lossy().to_string();
            let root_identity = format!("synthetic-root:{root_ref}");
            let operation_id = format!("pm20-pre-mutation-{index}");
            fs::write(root.join("external.dll"), b"unknown").expect("unknown content");

            assert_eq!(
                run_durable_transaction(
                    &plan,
                    &root,
                    &root_ref,
                    &root_identity,
                    &state,
                    &operation_id,
                    &archive,
                    FailurePoint::None,
                )
                .unwrap_err(),
                "UNKNOWN_UE4SS_CONTENT"
            );

            let (workspace, mut record) = read_durable_records(&state)
                .expect("pre-mutation journal")
                .into_iter()
                .next()
                .expect("one pre-mutation journal");
            assert_eq!(record.phase, "VALIDATED");
            record.phase = phase.to_owned();
            write_record(&workspace.join("transaction.json"), &record).expect("phase update");

            let candidate = discover_recovery_at_state(&state, &root_ref, &root_identity)
                .expect("discover pre-mutation recovery")
                .expect("pre-mutation candidate");
            assert_eq!(candidate.phase, phase);
            assert_eq!(candidate.operation_id, operation_id);

            if phase == "VALIDATED" {
                assert_eq!(
                    recover_transaction(
                        &state,
                        &root,
                        &root_ref,
                        &root_identity,
                        "wrong-operation",
                        &candidate.approval_digest,
                    )
                    .unwrap_err(),
                    "NO_RECOVERY_FOUND"
                );
                assert_eq!(
                    recover_transaction(
                        &state,
                        &root,
                        "wrong-root",
                        &root_identity,
                        &candidate.operation_id,
                        &candidate.approval_digest,
                    )
                    .unwrap_err(),
                    "UE4SS_RECOVERY_ROOT_MISMATCH"
                );
                assert_eq!(
                    recover_transaction(
                        &state,
                        &root,
                        &root_ref,
                        "wrong-identity",
                        &candidate.operation_id,
                        &candidate.approval_digest,
                    )
                    .unwrap_err(),
                    "UE4SS_RECOVERY_ROOT_MISMATCH"
                );
                assert_eq!(
                    recover_transaction(
                        &state,
                        &root,
                        &root_ref,
                        &root_identity,
                        &candidate.operation_id,
                        "wrong-approval",
                    )
                    .unwrap_err(),
                    "APPROVAL_BINDING_MISMATCH"
                );
            }

            let before = [
                fs::read(root.join("ue4ss.dll")).expect("replace before"),
                fs::read(root.join("keep.dll")).expect("keep before"),
                fs::read(root.join("UE4SS-settings.ini")).expect("protected before"),
                fs::read(root.join("external.dll")).expect("unknown before"),
            ];
            let proof = recover_transaction(
                &state,
                &root,
                &root_ref,
                &root_identity,
                &candidate.operation_id,
                &candidate.approval_digest,
            )
            .expect("pre-mutation recovery");
            assert_eq!(proof.status, "ROLLED_BACK");
            assert_eq!(proof.rollback, "ABORTED_BEFORE_TARGET_MUTATION");
            assert_eq!(proof.phase, "ROLLED_BACK");
            assert_eq!(proof.real_environment_writes, 0);
            assert_eq!(
                [
                    fs::read(root.join("ue4ss.dll")).expect("replace after"),
                    fs::read(root.join("keep.dll")).expect("keep after"),
                    fs::read(root.join("UE4SS-settings.ini")).expect("protected after"),
                    fs::read(root.join("external.dll")).expect("unknown after"),
                ],
                before
            );
            assert!(!has_unfinished_recovery(&state));

            let _ = fs::remove_dir_all(root);
            let _ = fs::remove_dir_all(state);
        }
    }

    #[test]
    fn applying_recovery_keeps_unknown_content_fail_closed() {
        let (root, archive, plan) = fixture("pm20-applying-unknown");
        let state = durable_state("pm20-applying-unknown");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                &root_ref,
                &root_identity,
                &state,
                "pm20-applying-unknown",
                &archive,
                FailurePoint::InterruptAfterReplace,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        fs::write(root.join("external.dll"), b"unknown").expect("unknown content");
        let candidate = discover_recovery_at_state(&state, &root_ref, &root_identity)
            .expect("discover applying recovery")
            .expect("applying candidate");
        assert_eq!(candidate.phase, "APPLYING");
        assert_eq!(
            recover_transaction(
                &state,
                &root,
                &root_ref,
                &root_identity,
                &candidate.operation_id,
                &candidate.approval_digest,
            )
            .unwrap_err(),
            "RECOVERY_UNKNOWN_CONTENT"
        );
        assert!(has_unfinished_recovery(&state));

        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);
    }

    #[test]
    fn malformed_and_ambiguous_journals_are_not_recovery_authority() {
        let state = durable_state("malformed");
        let namespace = state.join(UE4SS_STATE_NAMESPACE);
        fs::create_dir(&namespace).expect("namespace");
        let operation = namespace.join("pm19-malformed-0");
        fs::create_dir(&operation).expect("operation");
        fs::create_dir(operation.join("staging")).expect("staging");
        fs::create_dir(operation.join("backup")).expect("backup");
        fs::write(operation.join("transaction.json"), b"not-json").expect("malformed");
        assert!(discover_recovery_at_state(&state, "root", "identity").is_err());
        assert!(has_unfinished_recovery(&state));
        let _ = fs::remove_dir_all(state);

        let (root, archive, plan) = fixture("pm19-ambiguous");
        let state = durable_state("ambiguous");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                &root_ref,
                &root_identity,
                &state,
                "pm19-ambiguous-0",
                &archive,
                FailurePoint::InterruptAfterReplace,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        let first = state.join(UE4SS_STATE_NAMESPACE).join("pm19-ambiguous-0");
        let second = state.join(UE4SS_STATE_NAMESPACE).join("pm19-ambiguous-1");
        fs::create_dir(&second).expect("second operation");
        fs::create_dir(second.join("staging")).expect("second staging");
        fs::create_dir(second.join("backup")).expect("second backup");
        let mut record: serde_json::Value =
            serde_json::from_slice(&fs::read(first.join("transaction.json")).expect("record"))
                .expect("record json");
        record["operation_id"] = serde_json::Value::String("pm19-ambiguous-1".to_owned());
        fs::write(
            second.join("transaction.json"),
            serde_json::to_vec(&record).expect("second record"),
        )
        .expect("second journal");
        assert_eq!(
            discover_recovery_at_state(&state, &root_ref, &root_identity).unwrap_err(),
            "MULTIPLE_CONFLICTING_UNFINISHED_UE4SS_OPERATIONS"
        );
        assert!(has_unfinished_recovery(&state));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);
    }

    #[test]
    fn recovery_fails_closed_on_drift_missing_backup_and_wrong_root() {
        let (root, archive, plan) = fixture("pm19-fail-closed");
        let state = durable_state("fail-closed");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                &root_ref,
                &root_identity,
                &state,
                "pm19-fail-closed-0",
                &archive,
                FailurePoint::InterruptAfterReplace,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        assert!(discover_recovery_at_state(&state, "wrong-root", &root_identity).is_err());
        fs::write(root.join("ue4ss.dll"), b"drift").expect("drift");
        let candidate = discover_recovery_at_state(&state, &root_ref, &root_identity)
            .expect("discover")
            .expect("unfinished");
        assert_eq!(
            recover_transaction(
                &state,
                &root,
                &root_ref,
                &root_identity,
                &candidate.operation_id,
                &candidate.approval_digest,
            )
            .unwrap_err(),
            "RECOVERY_REPLACE_IDENTITY_MISMATCH"
        );
        assert!(has_unfinished_recovery(&state));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);

        let (root, archive, plan) = fixture("pm19-missing-backup");
        let state = durable_state("missing-backup");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                &root_ref,
                &root_identity,
                &state,
                "pm19-missing-backup-0",
                &archive,
                FailurePoint::InterruptAfterReplace,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        fs::remove_file(
            state
                .join(UE4SS_STATE_NAMESPACE)
                .join("pm19-missing-backup-0")
                .join("backup")
                .join("ue4ss.dll"),
        )
        .expect("remove backup");
        let candidate = discover_recovery_at_state(&state, &root_ref, &root_identity)
            .expect("discover")
            .expect("unfinished");
        assert_eq!(
            recover_transaction(
                &state,
                &root,
                &root_ref,
                &root_identity,
                &candidate.operation_id,
                &candidate.approval_digest,
            )
            .unwrap_err(),
            "RECOVERY_BACKUP_MISSING"
        );
        assert!(has_unfinished_recovery(&state));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);
    }

    #[test]
    fn committed_journal_is_historical_and_does_not_block_interlock() {
        let (root, archive, plan) = fixture("pm19-committed");
        let state = durable_state("committed");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        let proof = run_durable_transaction(
            &plan,
            &root,
            &root_ref,
            &root_identity,
            &state,
            "pm19-committed-0",
            &archive,
            FailurePoint::None,
        )
        .expect("commit");
        assert_eq!(proof.status, "COMMITTED");
        assert!(
            discover_recovery_at_state(&state, &root_ref, &root_identity)
                .expect("historical discovery")
                .is_none()
        );
        assert!(!has_unfinished_recovery(&state));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);
    }

    #[test]
    fn unfinished_journal_blocks_existing_write_interlock_until_recovery() {
        let (root, archive, plan) = fixture("pm19-interlock");
        let state = durable_state("interlock");
        let root_ref = root.to_string_lossy().to_string();
        let root_identity = format!("synthetic-root:{root_ref}");
        assert_eq!(
            run_durable_transaction(
                &plan,
                &root,
                &root_ref,
                &root_identity,
                &state,
                "pm19-interlock-0",
                &archive,
                FailurePoint::InterruptAfterAdd,
            )
            .unwrap_err(),
            "TRANSACTION_INTERRUPTED"
        );
        assert!(crate::manual_pak_write::has_unfinished_write_recovery(&state).expect("gate"));
        assert!(crate::manual_pak_write::real_recovery_blocks_new_operation(
            &state
        ));

        let candidate = discover_recovery_at_state(&state, &root_ref, &root_identity)
            .expect("discover")
            .expect("unfinished");
        recover_transaction(
            &state,
            &root,
            &root_ref,
            &root_identity,
            &candidate.operation_id,
            &candidate.approval_digest,
        )
        .expect("recovery");
        assert!(!crate::manual_pak_write::has_unfinished_write_recovery(&state).expect("gate"));
        assert!(!crate::manual_pak_write::real_recovery_blocks_new_operation(&state));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(state);
    }
}
