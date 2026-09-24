//! PM-15: provenance-bound, all-or-nothing batch uninstall for Manual PAKs.
//!
//! This operation accepts only opaque committed-install references.  It does
//! not accept renderer paths, inventory ids, filenames, or `.pak.disabled`
//! entries as authority.  The journal is operation-specific so recovery can
//! be reconstructed from PalGuard-owned state without trusting a path alone.

use crate::manual_pak_batch;
use crate::manual_pak_batch_install;
use crate::manual_pak_install;
use crate::manual_pak_uninstall;
#[cfg(not(test))]
use crate::manual_pak_write::process_blocker;
use crate::manual_pak_write::{
    existing_transaction_state_directory, transaction_state_directory, ManualPakWriteState,
};
use crate::transaction;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
#[cfg(test)]
use std::cell::RefCell;
use std::collections::HashSet;
#[cfg(not(windows))]
use std::fs::OpenOptions;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Runtime, State};

const NAMESPACE: &str = "manual-pak-batch-uninstall-v1";
const JOURNAL_NAME: &str = "journal.jsonl";
const VERSION: &str = "palguard.manual-pak-batch-uninstall.v1";
const MAX_TARGETS: usize = 64;
const MAX_JOURNAL_BYTES: u64 = 4 * 1024 * 1024;
static COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum TestFailure {
    Backup(usize),
    Delete(usize),
}

#[cfg(test)]
thread_local! {
    static TEST_FAILURE: RefCell<Option<TestFailure>> = const { RefCell::new(None) };
    static TEST_PROCESS_BLOCKER: RefCell<Option<String>> = const { RefCell::new(None) };
}

#[cfg(test)]
fn set_test_failure(failure: Option<TestFailure>) {
    TEST_FAILURE.with(|value| *value.borrow_mut() = failure);
}

#[cfg(test)]
fn should_inject_failure(failure: TestFailure) -> bool {
    TEST_FAILURE.with(|value| value.borrow().as_ref() == Some(&failure))
}

#[cfg(test)]
fn set_test_process_blocker(blocker: Option<&str>) {
    TEST_PROCESS_BLOCKER.with(|value| *value.borrow_mut() = blocker.map(str::to_owned));
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareManualPakBatchUninstallRequest {
    pub managed_install_refs: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ListCommittedManualPakInstallsRequest {
    pub candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct DiscoverManualPakBatchUninstallRecoveryRequest {
    pub candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteManualPakBatchUninstallRequest {
    pub operation_id: String,
    pub approved: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualPakBatchUninstallTarget {
    pub provenance_ref: String,
    pub provenance_source: String,
    pub target_ref: String,
    pub target_identity: String,
    pub target_size: u64,
    pub target_sha256: String,
    pub backup_identity: Option<String>,
    pub deleted: bool,
    pub restored: bool,
    pub backup_planned: bool,
    pub rollback_possible: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualPakBatchUninstallResponse {
    pub status: String,
    pub action_kind: String,
    pub operation_id: Option<String>,
    pub root_identity: Option<String>,
    pub paks_identity: Option<String>,
    pub selected_count: usize,
    pub backup_verified_count: usize,
    pub deleted_count: usize,
    pub targets: Vec<ManualPakBatchUninstallTarget>,
    pub approval_required: bool,
    pub approval_digest: Option<String>,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingManualPakBatchUninstall {
    pub(crate) operation_id: String,
    pub(crate) state_directory: PathBuf,
    pub(crate) recovery: bool,
    pub(crate) approval_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UninstallRecord {
    version: String,
    operation_id: String,
    state_identity: String,
    candidate_root: String,
    root_identity: String,
    paks_identity: String,
    targets: Vec<UninstallTarget>,
    phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UninstallTarget {
    provenance_ref: String,
    provenance_source: String,
    target_ref: String,
    target_identity: String,
    target_size: u64,
    target_sha256: String,
    backup_identity: Option<String>,
    deleted: bool,
    restored: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResolvedTarget {
    provenance_ref: String,
    provenance_source: String,
    candidate_root: String,
    root_identity: String,
    paks_identity: String,
    target_ref: String,
    target_identity: String,
    target_size: u64,
    target_sha256: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CommittedManualPakInstallCandidate {
    pub provenance_ref: String,
    pub operation_id: String,
    pub provenance_source: String,
    pub target_ref: String,
    pub target_basename: String,
    pub committed_status: String,
    pub root_identity: String,
    pub paks_identity: String,
    pub target_identity: String,
    pub target_size: u64,
    pub target_sha256: String,
}

fn valid_text(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && !value.contains('\0')
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn valid_operation_id(value: &str) -> bool {
    valid_text(value, 96)
        && value.starts_with("pm15-batch-uninstall-")
        && value["pm15-batch-uninstall-".len()..]
            .chars()
            .all(|character| character.is_ascii_hexdigit() || character == '-')
}

fn valid_install_ref(value: &str) -> bool {
    if value.starts_with("pm12-install-") {
        return valid_text(value, 96)
            && value["pm12-install-".len()..]
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-');
    }
    let Some((operation, index)) = value.rsplit_once('#') else {
        return false;
    };
    value.len() <= 128
        && operation.starts_with("pm14-batch-install-")
        && operation["pm14-batch-install-".len()..]
            .chars()
            .all(|character| character.is_ascii_hexdigit() || character == '-')
        && !index.is_empty()
        && index.chars().all(|character| character.is_ascii_digit())
}

fn valid_absolute_locator(value: &str) -> bool {
    if !valid_text(value, 32_768) {
        return false;
    }
    let bytes = value.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
        && !value[3..].contains(':')
        && !value[3..].split(['\\', '/']).any(|part| {
            part.is_empty()
                || part == "."
                || part == ".."
                || part
                    .chars()
                    .any(|character| matches!(character, '*' | '?' | '"' | '<' | '>' | '|'))
        })
}

fn target_leaf(reference: &str) -> Result<String, String> {
    let leaf = reference
        .strip_prefix(r"Pal\Content\Paks\")
        .ok_or_else(|| "PROVENANCE_INVALID".to_string())?;
    if leaf.is_empty()
        || leaf.contains(['\\', '/', ':'])
        || !leaf.to_ascii_lowercase().ends_with(".pak")
        || leaf.to_ascii_lowercase().ends_with(".pak.disabled")
        || leaf.eq_ignore_ascii_case("Pal-Windows.pak")
    {
        return Err("PROVENANCE_INVALID".into());
    }
    Ok(leaf.to_owned())
}

fn digest_hex(value: &[u8; 32]) -> String {
    value.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn parse_digest(value: &str) -> Result<[u8; 32], String> {
    if !valid_digest(value) {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut output = [0u8; 32];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        output[index] = u8::from_str_radix(std::str::from_utf8(pair).unwrap_or_default(), 16)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    }
    Ok(output)
}

fn next_operation_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm15-batch-uninstall-{timestamp:x}-{counter:x}")
}

#[cfg(windows)]
fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn namespace_path(state: &Path) -> Result<PathBuf, String> {
    let path = state.join(NAMESPACE);
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(path),
        Ok(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&path).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
            Ok(path)
        }
        Err(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
    }
}

fn existing_namespace_path(state: &Path) -> Result<Option<PathBuf>, String> {
    let path = state.join(NAMESPACE);
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(Some(path)),
        Ok(_) => Err("PROVENANCE_DISCOVERY_BLOCKED".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("PROVENANCE_DISCOVERY_BLOCKED".into()),
    }
}

fn operation_path(namespace: &Path, operation_id: &str) -> Result<PathBuf, String> {
    if !valid_operation_id(operation_id) {
        return Err("INVALID_OPERATION_ID".into());
    }
    Ok(namespace.join(operation_id))
}

fn create_operation_path(namespace: &Path, operation_id: &str) -> Result<PathBuf, String> {
    let path = operation_path(namespace, operation_id)?;
    if fs::symlink_metadata(&path).is_ok() {
        return Err("TRANSACTION_ALREADY_EXISTS".into());
    }
    fs::create_dir(&path).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
    let metadata = fs::symlink_metadata(&path).map_err(|_| "TRANSACTION_STATE_UNSAFE")?;
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("TRANSACTION_STATE_UNSAFE".into());
    }
    Ok(path)
}

#[cfg(not(windows))]
fn journal_path(directory: &Path) -> PathBuf {
    directory.join(JOURNAL_NAME)
}

fn append_record(directory: &Path, record: &UninstallRecord, create: bool) -> Result<(), String> {
    if !valid_record(record) {
        return Err("JOURNAL_WRITE_FAILED".into());
    }
    let bytes = serde_json::to_vec(record).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    #[cfg(windows)]
    let mut file = {
        let (parent, _) = transaction::open_verified_directory(directory)?;
        let mut file = transaction::open_relative_regular(&parent, JOURNAL_NAME, true, create)
            .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
        if !create {
            file.seek(SeekFrom::End(0))
                .map_err(|_| "JOURNAL_WRITE_FAILED")?;
        }
        file
    };
    #[cfg(not(windows))]
    let mut file = {
        let mut options = OpenOptions::new();
        options.write(true).append(true);
        if create {
            options.create_new(true);
        }
        options
            .open(journal_path(directory))
            .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?
    };
    let current = file.metadata().map_err(|_| "JOURNAL_WRITE_FAILED")?.len();
    if current + bytes.len() as u64 + 1 > MAX_JOURNAL_BYTES {
        return Err("JOURNAL_LIMIT".into());
    }
    file.write_all(&bytes)
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.sync_all())
        .map_err(|_| "JOURNAL_WRITE_FAILED".into())
}

fn read_history(directory: &Path) -> Result<Vec<UninstallRecord>, String> {
    #[cfg(windows)]
    let mut file = {
        let (parent, _) = transaction::open_verified_directory(directory)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        transaction::open_relative_regular(&parent, JOURNAL_NAME, false, false)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?
    };
    #[cfg(not(windows))]
    let mut file = File::open(journal_path(directory)).map_err(|_| "RECOVERY_REQUIRED")?;
    let metadata = file.metadata().map_err(|_| "RECOVERY_REQUIRED")?;
    if !metadata.is_file() || metadata_is_reparse(&metadata) || metadata.len() > MAX_JOURNAL_BYTES {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| "RECOVERY_REQUIRED")?;
    let mut records = Vec::new();
    for line in bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
    {
        let record: UninstallRecord =
            serde_json::from_slice(line).map_err(|_| "RECOVERY_REQUIRED")?;
        if !valid_record(&record) {
            return Err("RECOVERY_REQUIRED".into());
        }
        records.push(record);
    }
    if records.is_empty() || !valid_history(&records) {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(records)
}

fn valid_record(record: &UninstallRecord) -> bool {
    let mut refs = HashSet::new();
    let mut targets = HashSet::new();
    let mut identities = HashSet::new();
    record.version == VERSION
        && valid_operation_id(&record.operation_id)
        && valid_text(&record.state_identity, 4096)
        && transaction::identity_from_string(&record.state_identity).is_ok()
        && valid_absolute_locator(&record.candidate_root)
        && transaction::identity_from_string(&record.root_identity).is_ok()
        && transaction::identity_from_string(&record.paks_identity).is_ok()
        && record.targets.len() >= 2
        && record.targets.len() <= MAX_TARGETS
        && record.targets.iter().all(|target| {
            valid_install_ref(&target.provenance_ref)
                && refs.insert(target.provenance_ref.clone())
                && (target.provenance_source == "pm12a" || target.provenance_source == "pm14")
        })
        && record.targets.iter().all(|target| {
            target_leaf(&target.target_ref).is_ok()
                && targets.insert(target.target_ref.to_ascii_lowercase())
                && identities.insert(target.target_identity.clone())
                && transaction::identity_from_string(&target.target_identity).is_ok()
                && target.target_size > 0
                && valid_digest(&target.target_sha256)
                && target
                    .backup_identity
                    .as_deref()
                    .is_none_or(|value| transaction::identity_from_string(value).is_ok())
                && (!target.restored || target.deleted)
        })
        && valid_phase(&record.phase)
}

fn valid_phase(value: &str) -> bool {
    matches!(
        value,
        "prepared"
            | "approval-consumed"
            | "backup-verified"
            | "recovery-required"
            | "committed"
            | "rolled-back"
    ) || ["deleting-", "deleted-"].iter().any(|prefix| {
        value
            .strip_prefix(prefix)
            .is_some_and(|suffix| !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()))
    })
}

fn valid_history(records: &[UninstallRecord]) -> bool {
    let Some(first) = records.first() else {
        return false;
    };
    if first.phase != "prepared"
        || records.iter().any(|record| {
            record.version != first.version
                || record.operation_id != first.operation_id
                || record.state_identity != first.state_identity
                || record.candidate_root != first.candidate_root
                || record.root_identity != first.root_identity
                || record.paks_identity != first.paks_identity
                || record.targets.len() != first.targets.len()
                || record.targets.iter().enumerate().any(|(index, target)| {
                    first.targets.get(index).is_none_or(|original| {
                        target.provenance_ref != original.provenance_ref
                            || target.provenance_source != original.provenance_source
                            || target.target_ref != original.target_ref
                            || target.target_identity != original.target_identity
                            || target.target_size != original.target_size
                            || target.target_sha256 != original.target_sha256
                    })
                })
        })
    {
        return false;
    }
    records.windows(2).all(|pair| {
        let previous = &pair[0];
        let current = &pair[1];
        match (previous.phase.as_str(), current.phase.as_str()) {
            ("prepared", "prepared" | "approval-consumed" | "rolled-back")
            | ("approval-consumed", "approval-consumed" | "backup-verified" | "rolled-back")
            | ("backup-verified", "backup-verified" | "deleting-0" | "rolled-back")
            | ("recovery-required", "recovery-required" | "rolled-back" | "committed") => true,
            (previous_phase, current_phase) if previous_phase.starts_with("deleting-") => {
                let Some(index) = previous_phase
                    .strip_prefix("deleting-")
                    .and_then(|v| v.parse::<usize>().ok())
                else {
                    return false;
                };
                current_phase == previous_phase
                    || current_phase == format!("deleted-{index}")
                    || current_phase == "recovery-required"
                    || current_phase == "rolled-back"
            }
            (previous_phase, current_phase) if previous_phase.starts_with("deleted-") => {
                let Some(index) = previous_phase
                    .strip_prefix("deleted-")
                    .and_then(|v| v.parse::<usize>().ok())
                else {
                    return false;
                };
                current_phase == previous_phase
                    || current_phase == format!("deleting-{}", index + 1)
                    || current_phase == "recovery-required"
                    || current_phase == "rolled-back"
                    || current_phase == "committed"
            }
            _ => false,
        }
    }) && records.iter().all(|record| {
        if record.phase == "committed" {
            record.targets.iter().all(|target| {
                target.deleted && !target.restored && target.backup_identity.is_some()
            })
        } else if record.phase == "rolled-back" {
            record
                .targets
                .iter()
                .all(|target| !target.deleted || target.restored)
        } else {
            true
        }
    })
}

fn current_record(directory: &Path) -> Result<UninstallRecord, String> {
    read_history(directory)?
        .last()
        .cloned()
        .ok_or_else(|| "RECOVERY_REQUIRED".into())
}

fn approval_digest(record: &UninstallRecord) -> Result<String, String> {
    #[derive(Serialize)]
    struct Approval<'a> {
        version: &'a str,
        operation_id: &'a str,
        state_identity: &'a str,
        candidate_root: &'a str,
        root_identity: &'a str,
        paks_identity: &'a str,
        targets: Vec<ApprovalTarget<'a>>,
    }
    #[derive(Serialize)]
    struct ApprovalTarget<'a> {
        provenance_ref: &'a str,
        provenance_source: &'a str,
        target_ref: &'a str,
        target_identity: &'a str,
        target_size: u64,
        target_sha256: &'a str,
    }
    let bytes = serde_json::to_vec(&Approval {
        version: &record.version,
        operation_id: &record.operation_id,
        state_identity: &record.state_identity,
        candidate_root: &record.candidate_root,
        root_identity: &record.root_identity,
        paks_identity: &record.paks_identity,
        targets: record
            .targets
            .iter()
            .map(|target| ApprovalTarget {
                provenance_ref: &target.provenance_ref,
                provenance_source: &target.provenance_source,
                target_ref: &target.target_ref,
                target_identity: &target.target_identity,
                target_size: target.target_size,
                target_sha256: &target.target_sha256,
            })
            .collect(),
    })
    .map_err(|_| "APPROVAL_DIGEST_FAILED".to_string())?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(digest_hex(&hasher.finalize().into()))
}

fn target_preview(target: &UninstallTarget) -> ManualPakBatchUninstallTarget {
    ManualPakBatchUninstallTarget {
        provenance_ref: target.provenance_ref.clone(),
        provenance_source: target.provenance_source.clone(),
        target_ref: target.target_ref.clone(),
        target_identity: target.target_identity.clone(),
        target_size: target.target_size,
        target_sha256: target.target_sha256.clone(),
        backup_identity: target.backup_identity.clone(),
        deleted: target.deleted,
        restored: target.restored,
        backup_planned: true,
        rollback_possible: target.backup_identity.is_some() || !target.deleted,
    }
}

fn response(
    status: &str,
    action_kind: &str,
    operation_id: Option<String>,
    record: Option<&UninstallRecord>,
    approval_required: bool,
    approval: Option<String>,
    blockers: Vec<String>,
) -> ManualPakBatchUninstallResponse {
    ManualPakBatchUninstallResponse {
        status: status.into(),
        action_kind: action_kind.into(),
        operation_id: operation_id.clone(),
        root_identity: record.map(|value| value.root_identity.clone()),
        paks_identity: record.map(|value| value.paks_identity.clone()),
        selected_count: record.map_or(0, |value| value.targets.len()),
        backup_verified_count: record.map_or(0, |value| {
            value
                .targets
                .iter()
                .filter(|target| target.backup_identity.is_some())
                .count()
        }),
        deleted_count: record.map_or(0, |value| {
            value
                .targets
                .iter()
                .filter(|target| target.deleted && !target.restored)
                .count()
        }),
        targets: record.map_or_else(Vec::new, |value| {
            value.targets.iter().map(target_preview).collect()
        }),
        approval_required,
        approval_digest: approval,
        blockers,
    }
}

fn resolve_reference(state: &Path, reference: &str) -> Result<ResolvedTarget, String> {
    if reference.starts_with("pm12-install-") {
        let provenance_state = manual_pak_install::install_state_directory_from_state(state)?;
        let value = manual_pak_install::committed_install_provenance(&provenance_state, reference)
            .map_err(|_| "PROVENANCE_INVALID".to_string())?;
        return Ok(ResolvedTarget {
            provenance_ref: reference.into(),
            provenance_source: "pm12a".into(),
            candidate_root: value.candidate_root,
            root_identity: value.root_identity,
            paks_identity: value.paks_identity,
            target_ref: value.destination_ref,
            target_identity: value.published_identity,
            target_size: value.source_size,
            target_sha256: value.source_sha256,
        });
    }
    let (operation, index_text) = reference
        .rsplit_once('#')
        .ok_or_else(|| "PROVENANCE_INVALID".to_string())?;
    let index = index_text
        .parse::<usize>()
        .map_err(|_| "PROVENANCE_INVALID".to_string())?;
    let targets = manual_pak_batch_install::committed_batch_install_provenance(state, operation)
        .map_err(|_| "PROVENANCE_INVALID".to_string())?;
    let value = targets
        .get(index)
        .ok_or_else(|| "PROVENANCE_INVALID".to_string())?;
    if value.provenance_ref != reference {
        return Err("PROVENANCE_INVALID".into());
    }
    Ok(ResolvedTarget {
        provenance_ref: value.provenance_ref.clone(),
        provenance_source: "pm14".into(),
        candidate_root: value.candidate_root.clone(),
        root_identity: value.root_identity.clone(),
        paks_identity: value.paks_identity.clone(),
        target_ref: value.destination_ref.clone(),
        target_identity: value.published_identity.clone(),
        target_size: value.source_size,
        target_sha256: value.source_sha256.clone(),
    })
}

/// Read only the valid terminal PM-15 records that can retire provenance.
///
/// An unfinished, rolled-back, malformed, or otherwise unverifiable PM-15
/// journal is deliberately not evidence that an install was uninstalled.  It
/// is therefore ignored here; the existing recovery discovery remains the
/// strict authority for blocking and recovering such journals.
fn list_committed_uninstall_records(state: &Path) -> Result<Vec<UninstallRecord>, String> {
    let Some(namespace) = existing_namespace_path(state)? else {
        return Ok(Vec::new());
    };
    let mut records = Vec::new();
    for (index, entry) in fs::read_dir(&namespace)
        .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?
        .enumerate()
    {
        if index >= MAX_TARGETS {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let Ok(entry) = entry else {
            continue;
        };
        let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if !metadata.is_dir() || metadata_is_reparse(&metadata) {
            continue;
        }
        let operation_id = entry.file_name().to_string_lossy().into_owned();
        if !valid_operation_id(&operation_id) {
            continue;
        }
        let Ok(history) = read_history(&entry.path()) else {
            continue;
        };
        let Some(record) = history.last() else {
            continue;
        };
        if record.operation_id == operation_id && record.phase == "committed" {
            records.push(record.clone());
        }
    }
    Ok(records)
}

fn candidate_root_matches(record_root: &str, requested_root: &str) -> bool {
    #[cfg(windows)]
    {
        record_root.eq_ignore_ascii_case(requested_root)
    }
    #[cfg(not(windows))]
    {
        record_root == requested_root
    }
}

fn uninstall_record_retires_candidate(
    record: &UninstallRecord,
    candidate_root: &str,
    candidate: &CommittedManualPakInstallCandidate,
) -> bool {
    record.phase == "committed"
        && candidate_root_matches(&record.candidate_root, candidate_root)
        && record.root_identity == candidate.root_identity
        && record.paks_identity == candidate.paks_identity
        && record.targets.iter().any(|target| {
            target.provenance_ref == candidate.provenance_ref
                && target.provenance_source == candidate.provenance_source
                && target.target_ref == candidate.target_ref
                && target.target_identity == candidate.target_identity
                && target.target_size == candidate.target_size
                && target.target_sha256 == candidate.target_sha256
        })
}

/// Read-only PM-15 candidate discovery backed exclusively by the committed
/// PM-12A and PM-14 journals.  No inventory item, filename, or target path is
/// treated as ownership evidence here.
pub(crate) fn list_committed_manual_pak_installs_at_state(
    state: &Path,
    candidate_root: &str,
) -> Result<Vec<CommittedManualPakInstallCandidate>, String> {
    if !valid_text(candidate_root, 32_768) {
        return Err("INVALID_CANDIDATE_ROOT".into());
    }
    let committed_uninstalls = list_committed_uninstall_records(state)?;
    let mut candidates = Vec::new();
    for value in manual_pak_install::list_committed_install_provenance(state, candidate_root)? {
        let candidate = CommittedManualPakInstallCandidate {
            provenance_ref: value.operation_id.clone(),
            operation_id: value.operation_id,
            provenance_source: "pm12a".into(),
            target_ref: value.destination_ref.clone(),
            target_basename: target_leaf(&value.destination_ref)?,
            committed_status: "committed".into(),
            root_identity: value.root_identity,
            paks_identity: value.paks_identity,
            target_identity: value.published_identity,
            target_size: value.source_size,
            target_sha256: value.source_sha256,
        };
        if !committed_uninstalls
            .iter()
            .any(|record| uninstall_record_retires_candidate(record, candidate_root, &candidate))
        {
            candidates.push(candidate);
        }
    }
    for value in
        manual_pak_batch_install::list_committed_batch_install_provenance(state, candidate_root)?
    {
        let operation_id = value
            .provenance_ref
            .split_once('#')
            .map(|(operation, _)| operation.to_owned())
            .ok_or_else(|| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        let candidate = CommittedManualPakInstallCandidate {
            provenance_ref: value.provenance_ref.clone(),
            operation_id,
            provenance_source: "pm14".into(),
            target_ref: value.destination_ref.clone(),
            target_basename: target_leaf(&value.destination_ref)?,
            committed_status: "committed".into(),
            root_identity: value.root_identity,
            paks_identity: value.paks_identity,
            target_identity: value.published_identity,
            target_size: value.source_size,
            target_sha256: value.source_sha256,
        };
        if !committed_uninstalls
            .iter()
            .any(|record| uninstall_record_retires_candidate(record, candidate_root, &candidate))
        {
            candidates.push(candidate);
        }
    }
    candidates.sort_by(|left, right| left.provenance_ref.cmp(&right.provenance_ref));
    Ok(candidates)
}

fn discover_recovery(namespace: &Path) -> Result<Option<UninstallRecord>, String> {
    let metadata = fs::symlink_metadata(namespace).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut found = None;
    for (index, entry) in fs::read_dir(namespace)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?
        .enumerate()
    {
        if index >= MAX_TARGETS {
            return Err("RECOVERY_REQUIRED".into());
        }
        let entry = entry.map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_REQUIRED")?;
        if !metadata.is_dir() || metadata_is_reparse(&metadata) {
            return Err("RECOVERY_REQUIRED".into());
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        if !valid_operation_id(&id) {
            return Err("RECOVERY_REQUIRED".into());
        }
        let record = current_record(&entry.path())?;
        if record.operation_id != id {
            return Err("RECOVERY_REQUIRED".into());
        }
        if matches!(record.phase.as_str(), "committed" | "rolled-back") {
            continue;
        }
        if found.is_some() {
            return Err("MULTIPLE_CONFLICTING_UNFINISHED_OPERATIONS".into());
        }
        found = Some(record);
    }
    Ok(found)
}

fn recovery_response_for_current_root(
    record: &UninstallRecord,
    candidate_root: &str,
) -> Result<Option<ManualPakBatchUninstallResponse>, String> {
    if record.candidate_root != candidate_root {
        return Ok(None);
    }
    let approval = approval_digest(record)?;
    Ok(Some(response(
        "recovery-required",
        "batch-uninstall-recovery",
        Some(record.operation_id.clone()),
        Some(record),
        true,
        Some(approval),
        vec!["RECOVERY_REQUIRED".into()],
    )))
}

pub(crate) fn has_unfinished_batch_uninstall(state: &Path) -> Result<bool, String> {
    let namespace = state.join(NAMESPACE);
    match fs::symlink_metadata(&namespace) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err("RECOVERY_BLOCKED".into()),
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => {
            Ok(discover_recovery(&namespace)?.is_some())
        }
        Ok(_) => Err("RECOVERY_BLOCKED".into()),
    }
}

pub(crate) fn discover_manual_pak_batch_uninstall_recovery_at_state(
    state: &Path,
    candidate_root: &str,
) -> Result<Option<ManualPakBatchUninstallResponse>, String> {
    if !valid_text(candidate_root, 32_768) {
        return Err("INVALID_CANDIDATE_ROOT".into());
    }
    let namespace = state.join(NAMESPACE);
    let metadata = match fs::symlink_metadata(&namespace) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("RECOVERY_REQUIRED".into()),
        Ok(metadata) => metadata,
    };
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("RECOVERY_REQUIRED".into());
    }
    let Some(record) = discover_recovery(&namespace)? else {
        return Ok(None);
    };
    recovery_response_for_current_root(&record, candidate_root)
}

fn peer_recovery_blocked(state: &Path) -> Result<bool, String> {
    Ok(
        crate::manual_pak_write::real_recovery_blocks_new_operation(state)
            || manual_pak_batch::has_unfinished_batch(state)?
            || manual_pak_install::has_unfinished_install(state)?
            || manual_pak_uninstall::has_unfinished_uninstall(state)?
            || manual_pak_batch_install::has_unfinished_batch_install(state)?,
    )
}

fn prepare_record(
    state: &Path,
    refs: Vec<String>,
    operation_id: String,
) -> Result<(PathBuf, UninstallRecord), String> {
    let mut resolved = Vec::with_capacity(refs.len());
    let mut seen_refs = HashSet::new();
    let mut seen_targets = HashSet::new();
    let mut seen_identities = HashSet::new();
    for reference in refs {
        if !valid_install_ref(&reference) || !seen_refs.insert(reference.clone()) {
            return Err("DUPLICATE_PROVENANCE_OR_INVALID_REF".into());
        }
        let value = resolve_reference(state, &reference)?;
        if !seen_targets.insert(value.target_ref.to_ascii_lowercase())
            || !seen_identities.insert(value.target_identity.clone())
        {
            return Err("TARGET_COLLISION_IN_BATCH".into());
        }
        resolved.push(value);
    }
    if resolved.len() < 2 {
        return Err("SINGLE_TARGET_REJECTED".into());
    }
    if resolved.len() > MAX_TARGETS {
        return Err("BATCH_LIMIT".into());
    }
    let first = resolved
        .first()
        .ok_or_else(|| "INVALID_SELECTION".to_string())?;
    if resolved.iter().any(|value| {
        value.candidate_root != first.candidate_root
            || value.root_identity != first.root_identity
            || value.paks_identity != first.paks_identity
    }) {
        return Err("ROOT_OR_PAKS_MISMATCH".into());
    }
    let (_, state_identity) = transaction::open_verified_directory(state)?;
    let record = UninstallRecord {
        version: VERSION.into(),
        operation_id: operation_id.clone(),
        state_identity: transaction::identity_string(&state_identity),
        candidate_root: first.candidate_root.clone(),
        root_identity: first.root_identity.clone(),
        paks_identity: first.paks_identity.clone(),
        targets: resolved
            .into_iter()
            .map(|value| UninstallTarget {
                provenance_ref: value.provenance_ref,
                provenance_source: value.provenance_source,
                target_ref: value.target_ref,
                target_identity: value.target_identity,
                target_size: value.target_size,
                target_sha256: value.target_sha256,
                backup_identity: None,
                deleted: false,
                restored: false,
            })
            .collect(),
        phase: "prepared".into(),
    };
    preview_matches_live(&record)?;
    let namespace = namespace_path(state)?;
    let directory = create_operation_path(&namespace, &operation_id)?;
    append_record(&directory, &record, true)?;
    Ok((directory, record))
}

#[cfg(windows)]
fn preview_matches_live(record: &UninstallRecord) -> Result<(), String> {
    let root = PathBuf::from(&record.candidate_root);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let (root_handle, root_identity) = transaction::open_verified_directory(&root)
        .map_err(|_| "TARGET_NOT_PRESENT_OR_IDENTITY_MISMATCH".to_string())?;
    let (paks_handle, paks_identity) = transaction::open_verified_directory(&paks_path)
        .map_err(|_| "TARGET_NOT_PRESENT_OR_IDENTITY_MISMATCH".to_string())?;
    if transaction::identity_string(&root_identity) != record.root_identity
        || transaction::identity_string(&paks_identity) != record.paks_identity
    {
        return Err("ROOT_OR_PAKS_IDENTITY_CHANGED".into());
    }
    for target in &record.targets {
        let mut file =
            transaction::open_exclusive_regular(&paks_path.join(target_leaf(&target.target_ref)?))
                .map_err(|_| "TARGET_NOT_PRESENT_OR_IDENTITY_MISMATCH".to_string())?;
        validate_live_target(record, &root_handle, &paks_handle, &mut file, target)?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn preview_matches_live(_record: &UninstallRecord) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn validate_live_target(
    record: &UninstallRecord,
    root: &File,
    paks: &File,
    target: &mut File,
    expected: &UninstallTarget,
) -> Result<(), String> {
    if transaction::query_ntfs_identity(root).map_err(|_| "ROOT_IDENTITY_CHANGED".to_string())?
        != transaction::identity_from_string(&record.root_identity)?
        || transaction::query_ntfs_identity(paks)
            .map_err(|_| "PAKS_IDENTITY_CHANGED".to_string())?
            != transaction::identity_from_string(&record.paks_identity)?
    {
        return Err("ROOT_OR_PAKS_IDENTITY_CHANGED".into());
    }
    let identity = transaction::query_ntfs_identity(target)
        .map_err(|_| "TARGET_IDENTITY_CHANGED".to_string())?;
    let metadata = target
        .metadata()
        .map_err(|_| "TARGET_IDENTITY_CHANGED".to_string())?;
    let digest =
        transaction::digest_handle(target).map_err(|_| "TARGET_DIGEST_CHANGED".to_string())?;
    if identity != transaction::identity_from_string(&expected.target_identity)?
        || !metadata.is_file()
        || metadata.len() != expected.target_size
        || digest_hex(&digest).eq_ignore_ascii_case(&expected.target_sha256) == false
    {
        return Err("TARGET_IDENTITY_OR_DIGEST_CHANGED".into());
    }
    let _ = (root, paks);
    Ok(())
}

#[cfg(not(windows))]
fn validate_live_target(
    _record: &UninstallRecord,
    _root: &File,
    _paks: &File,
    _target: &mut File,
    _expected: &UninstallTarget,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
struct HeldTarget {
    target: Option<File>,
    backup: Option<File>,
}

#[cfg(windows)]
struct HeldBatch {
    _boundary: transaction::BoundaryLock,
    _state: File,
    root: File,
    paks: File,
    targets: Vec<HeldTarget>,
}

#[cfg(windows)]
fn acquire_held(record: &UninstallRecord, directory: &Path) -> Result<HeldBatch, String> {
    let root_path = PathBuf::from(&record.candidate_root);
    let paks_path = root_path.join("Pal").join("Content").join("Paks");
    let state_path = directory
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| "PATH_LOCK_FAILED".to_string())?;
    let boundary = transaction::lock_directories(&[&root_path, &paks_path, directory, state_path])
        .map_err(|_| "PATH_LOCK_FAILED".to_string())?;
    let (root, root_identity) = transaction::open_verified_directory(&root_path)?;
    let (paks, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    let (state, state_identity) = transaction::open_verified_directory(state_path)?;
    if transaction::identity_string(&root_identity) != record.root_identity
        || transaction::identity_string(&paks_identity) != record.paks_identity
        || transaction::identity_string(&state_identity) != record.state_identity
    {
        return Err("ROOT_OR_PAKS_IDENTITY_CHANGED".into());
    }
    let mut targets = Vec::with_capacity(record.targets.len());
    for expected in &record.targets {
        let target_path = paks_path.join(target_leaf(&expected.target_ref)?);
        let mut target = transaction::open_exclusive_regular(&target_path)
            .map_err(|_| "TARGET_CHANGED_SINCE_PREVIEW".to_string())?;
        validate_live_target(record, &root, &paks, &mut target, expected)?;
        targets.push(HeldTarget {
            target: Some(target),
            backup: None,
        });
    }
    Ok(HeldBatch {
        _boundary: boundary,
        _state: state,
        root,
        paks,
        targets,
    })
}

#[cfg(not(windows))]
struct HeldBatch;

#[cfg(not(windows))]
fn acquire_held(_record: &UninstallRecord, _directory: &Path) -> Result<HeldBatch, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn backup_all(
    directory: &Path,
    record: &mut UninstallRecord,
    held: &mut HeldBatch,
) -> Result<(), String> {
    let backup_path = directory.join("backup");
    fs::create_dir(&backup_path).map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    let (backup_dir, _) = transaction::open_verified_directory(&backup_path)
        .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    for index in 0..record.targets.len() {
        let expected = &record.targets[index];
        #[cfg(test)]
        if should_inject_failure(TestFailure::Backup(index)) {
            return Err("BACKUP_CREATE_FAILED".into());
        }
        let mut backup =
            transaction::open_relative_regular(&backup_dir, &format!("{index}.bin"), true, true)
                .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
        let held_target = held
            .targets
            .get_mut(index)
            .ok_or_else(|| "BACKUP_CREATE_FAILED".to_string())?;
        let target = held_target
            .target
            .as_mut()
            .ok_or_else(|| "BACKUP_CREATE_FAILED".to_string())?;
        let copied = transaction::copy_handle(target, &mut backup)
            .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
        let size = backup.metadata().map_err(|_| "BACKUP_VERIFY_FAILED")?.len();
        let digest = transaction::digest_handle(&mut backup).map_err(|_| "BACKUP_VERIFY_FAILED")?;
        let identity =
            transaction::query_ntfs_identity(&backup).map_err(|_| "BACKUP_VERIFY_FAILED")?;
        if copied.bytes_copied != expected.target_size
            || size != expected.target_size
            || digest_hex(&digest).eq_ignore_ascii_case(&expected.target_sha256) == false
        {
            return Err("BACKUP_VERIFY_FAILED".into());
        }
        record.targets[index].backup_identity = Some(transaction::identity_string(&identity));
        held_target.backup = Some(backup);
        append_record(directory, record, false)?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn backup_all(
    _directory: &Path,
    _record: &mut UninstallRecord,
    _held: &mut HeldBatch,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn verify_backup(backup: &mut File, expected: &UninstallTarget) -> Result<(), String> {
    let identity = transaction::query_ntfs_identity(backup).map_err(|_| "BACKUP_VERIFY_FAILED")?;
    if expected.backup_identity.as_deref() != Some(transaction::identity_string(&identity).as_str())
    {
        return Err("BACKUP_IDENTITY_CHANGED".into());
    }
    let metadata = backup.metadata().map_err(|_| "BACKUP_VERIFY_FAILED")?;
    let digest = transaction::digest_handle(backup).map_err(|_| "BACKUP_VERIFY_FAILED")?;
    if metadata.len() != expected.target_size
        || digest_hex(&digest).eq_ignore_ascii_case(&expected.target_sha256) == false
    {
        return Err("BACKUP_VERIFY_FAILED".into());
    }
    Ok(())
}

#[cfg(windows)]
fn restore_one(
    directory: &Path,
    record: &UninstallRecord,
    paks: &File,
    index: usize,
) -> Result<(), String> {
    let expected = record
        .targets
        .get(index)
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    let backup_path = directory.join("backup");
    let (backup_dir, _) = transaction::open_verified_directory(&backup_path)
        .map_err(|_| "RECOVERY_BACKUP_DIRECTORY_MISSING".to_string())?;
    let mut backup =
        transaction::open_relative_regular(&backup_dir, &format!("{index}.bin"), false, false)
            .map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?;
    verify_backup(&mut backup, expected)?;
    let name = target_leaf(&expected.target_ref)?;
    let root = PathBuf::from(&record.candidate_root);
    let target_path = root.join("Pal").join("Content").join("Paks").join(&name);
    match fs::symlink_metadata(&target_path) {
        Ok(_) => {
            let mut existing = transaction::open_exclusive_regular(&target_path)
                .map_err(|_| "RESTORE_COLLISION".to_string())?;
            let metadata = existing.metadata().map_err(|_| "RESTORE_COLLISION")?;
            let digest =
                transaction::digest_handle(&mut existing).map_err(|_| "RESTORE_COLLISION")?;
            if metadata.len() == expected.target_size
                && digest_hex(&digest).eq_ignore_ascii_case(&expected.target_sha256)
            {
                return Ok(());
            }
            return Err("RESTORE_COLLISION".into());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err("RESTORE_COLLISION".into()),
    }
    let stage_name = format!(".{name}.palguard-{}.restore", record.operation_id);
    let mut staging = transaction::open_relative_regular(paks, &stage_name, true, true)
        .map_err(|_| "RESTORE_STAGING_COLLISION".to_string())?;
    let copied = transaction::copy_handle(&mut backup, &mut staging)
        .map_err(|_| "RESTORE_STAGING_COPY_FAILED".to_string())?;
    let stage_size = staging
        .metadata()
        .map_err(|_| "RESTORE_STAGING_VERIFY_FAILED")?
        .len();
    let stage_digest =
        transaction::digest_handle(&mut staging).map_err(|_| "RESTORE_STAGING_VERIFY_FAILED")?;
    if copied.bytes_copied != expected.target_size
        || stage_size != expected.target_size
        || digest_hex(&stage_digest).eq_ignore_ascii_case(&expected.target_sha256) == false
    {
        return Err("RESTORE_STAGING_VERIFY_FAILED".into());
    }
    transaction::rename_held_source_no_replace(&staging, paks, &name)
        .map_err(|_| "RESTORE_COLLISION".to_string())?;
    drop(staging);
    let mut restored = transaction::open_exclusive_regular(&target_path)
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    let metadata = restored
        .metadata()
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED")?;
    let digest =
        transaction::digest_handle(&mut restored).map_err(|_| "RESTORE_POST_VERIFY_FAILED")?;
    if metadata.len() != expected.target_size
        || digest_hex(&digest).eq_ignore_ascii_case(&expected.target_sha256) == false
    {
        return Err("RESTORE_POST_VERIFY_FAILED".into());
    }
    let _ = directory;
    Ok(())
}

#[cfg(not(windows))]
fn restore_one(
    _directory: &Path,
    _record: &UninstallRecord,
    _paks: &File,
    _index: usize,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn rollback_deleted(
    directory: &Path,
    record: &mut UninstallRecord,
    paks: &File,
    reason: &str,
) -> ManualPakBatchUninstallResponse {
    record.phase = "recovery-required".into();
    if append_record(directory, record, false).is_err() {
        return response(
            "recovery-required",
            "batch-uninstall",
            Some(record.operation_id.clone()),
            Some(record),
            false,
            None,
            vec![reason.into(), "RECOVERY_REQUIRED".into()],
        );
    }
    for index in (0..record.targets.len()).rev() {
        if !record.targets[index].deleted || record.targets[index].restored {
            continue;
        }
        if let Err(_error) = restore_one(directory, record, paks, index) {
            return response(
                "recovery-required",
                "batch-uninstall",
                Some(record.operation_id.clone()),
                Some(record),
                false,
                None,
                vec![
                    reason.into(),
                    "RESTORE_FAILED".into(),
                    "RECOVERY_REQUIRED".into(),
                ],
            );
        }
        record.targets[index].restored = true;
        if append_record(directory, record, false).is_err() {
            return response(
                "recovery-required",
                "batch-uninstall",
                Some(record.operation_id.clone()),
                Some(record),
                false,
                None,
                vec!["JOURNAL_WRITE_FAILED".into(), "RECOVERY_REQUIRED".into()],
            );
        }
    }
    record.phase = "rolled-back".into();
    if append_record(directory, record, false).is_err() {
        return response(
            "recovery-required",
            "batch-uninstall",
            Some(record.operation_id.clone()),
            Some(record),
            false,
            None,
            vec!["JOURNAL_WRITE_FAILED".into(), "RECOVERY_REQUIRED".into()],
        );
    }
    response(
        "rolled-back",
        "batch-uninstall",
        Some(record.operation_id.clone()),
        Some(record),
        false,
        None,
        vec![reason.into(), "ROLLED_BACK".into()],
    )
}

#[cfg(not(windows))]
fn rollback_deleted(
    _directory: &Path,
    _record: &mut UninstallRecord,
    _paks: &File,
    _reason: &str,
) -> ManualPakBatchUninstallResponse {
    response(
        "recovery-required",
        "batch-uninstall",
        None,
        None,
        false,
        None,
        vec!["UNSUPPORTED_HOST".into()],
    )
}

#[cfg(windows)]
fn execute_windows(
    directory: &Path,
    mut record: UninstallRecord,
) -> Result<ManualPakBatchUninstallResponse, String> {
    let mut held = match acquire_held(&record, directory) {
        Ok(value) => value,
        Err(error) => {
            return Ok(response(
                "blocked",
                "batch-uninstall",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                None,
                vec![error, "FAIL_CLOSED_NO_DELETE".into()],
            ))
        }
    };
    if let Err(error) = backup_all(directory, &mut record, &mut held) {
        record.phase = "rolled-back".into();
        if append_record(directory, &record, false).is_err() {
            return Ok(response(
                "recovery-required",
                "batch-uninstall",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                None,
                vec![error, "RECOVERY_REQUIRED".into()],
            ));
        }
        return Ok(response(
            "rolled-back",
            "batch-uninstall",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            None,
            vec![error, "ZERO_TARGETS_DELETED".into()],
        ));
    }
    record.phase = "backup-verified".into();
    append_record(directory, &record, false)?;
    for (index, expected) in record.targets.iter().enumerate() {
        let held_target = held
            .targets
            .get_mut(index)
            .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
        let backup = held_target
            .backup
            .as_mut()
            .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
        verify_backup(backup, expected)?;
        let target = held_target
            .target
            .as_mut()
            .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
        validate_live_target(&record, &held.root, &held.paks, target, expected)?;
    }
    for index in 0..record.targets.len() {
        record.phase = format!("deleting-{index}");
        if append_record(directory, &record, false).is_err() {
            return Ok(response(
                "recovery-required",
                "batch-uninstall",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                None,
                vec!["JOURNAL_WRITE_FAILED".into(), "RECOVERY_REQUIRED".into()],
            ));
        }
        let expected = &record.targets[index];
        #[cfg(test)]
        let injected_delete_failure = should_inject_failure(TestFailure::Delete(index));
        #[cfg(not(test))]
        let injected_delete_failure = false;
        let deleted = if injected_delete_failure {
            Err("synthetic delete failure".to_string())
        } else {
            let held_target = held
                .targets
                .get(index)
                .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
            let target = held_target
                .target
                .as_ref()
                .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
            transaction::delete_held_file_if_identity(
                target,
                &held.paks,
                &target_leaf(&expected.target_ref)?,
                &transaction::identity_from_string(&expected.target_identity)?,
                expected.target_size,
                &parse_digest(&expected.target_sha256)?,
            )
        };
        if deleted.is_err() {
            // The held backup handles are opened exclusively.  Release them
            // before recovery reopens the operation-bound backup files.
            for held_target in &mut held.targets {
                held_target.target.take();
                held_target.backup.take();
            }
            let paks_path = PathBuf::from(&record.candidate_root)
                .join("Pal")
                .join("Content")
                .join("Paks");
            drop(held);
            let paks = match transaction::open_verified_directory(&paks_path) {
                Ok((paks, _)) => paks,
                Err(_) => {
                    return Ok(response(
                        "recovery-required",
                        "batch-uninstall",
                        Some(record.operation_id.clone()),
                        Some(&record),
                        false,
                        None,
                        vec!["RESTORE_FAILED".into(), "RECOVERY_REQUIRED".into()],
                    ))
                }
            };
            return Ok(rollback_deleted(
                directory,
                &mut record,
                &paks,
                "DELETE_FAILED",
            ));
        }
        if let Some(held_target) = held.targets.get_mut(index) {
            held_target.target.take();
        }
        record.targets[index].deleted = true;
        record.phase = format!("deleted-{index}");
        if append_record(directory, &record, false).is_err() {
            return Ok(response(
                "recovery-required",
                "batch-uninstall",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                None,
                vec!["JOURNAL_WRITE_FAILED".into(), "RECOVERY_REQUIRED".into()],
            ));
        }
    }
    let root = PathBuf::from(&record.candidate_root);
    for expected in &record.targets {
        let path = root
            .join("Pal")
            .join("Content")
            .join("Paks")
            .join(target_leaf(&expected.target_ref)?);
        if fs::symlink_metadata(path).is_ok() {
            return Ok(rollback_deleted(
                directory,
                &mut record,
                &held.paks,
                "DELETE_VERIFY_FAILED",
            ));
        }
    }
    record.phase = "committed".into();
    append_record(directory, &record, false)?;
    Ok(response(
        "committed",
        "batch-uninstall",
        Some(record.operation_id.clone()),
        Some(&record),
        false,
        None,
        vec!["RESCAN_REQUIRED".into()],
    ))
}

#[cfg(not(windows))]
fn execute_windows(
    _directory: &Path,
    _record: UninstallRecord,
) -> Result<ManualPakBatchUninstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn recover_windows(
    directory: &Path,
    mut record: UninstallRecord,
) -> Result<ManualPakBatchUninstallResponse, String> {
    let root = PathBuf::from(&record.candidate_root);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let state = directory
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    let boundary = transaction::lock_directories(&[&root, &paks_path, state, directory])
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let (root_handle, root_identity) = transaction::open_verified_directory(&root)?;
    let (paks, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    let (_, state_identity) = transaction::open_verified_directory(state)?;
    if transaction::identity_string(&root_identity) != record.root_identity
        || transaction::identity_string(&paks_identity) != record.paks_identity
        || transaction::identity_string(&state_identity) != record.state_identity
    {
        return Ok(response(
            "recovery-required",
            "batch-uninstall-recovery",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            None,
            vec![
                "ROOT_OR_PAKS_IDENTITY_CHANGED".into(),
                "RECOVERY_REQUIRED".into(),
            ],
        ));
    }
    if record.targets.iter().all(|target| !target.deleted) {
        if record.phase == "backup-verified"
            || record.phase == "approval-consumed"
            || record.phase == "prepared"
        {
            record.phase = "rolled-back".into();
            append_record(directory, &record, false)?;
            return Ok(response(
                "recovery-completed",
                "batch-uninstall-recovery",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                None,
                vec!["RECOVERY_COMPLETED_RESCAN_REQUIRED".into()],
            ));
        }
        return Ok(response(
            "recovery-required",
            "batch-uninstall-recovery",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            None,
            vec!["TARGET_STATE_AMBIGUOUS".into(), "RECOVERY_REQUIRED".into()],
        ));
    }
    for index in 0..record.targets.len() {
        if record.targets[index].deleted && !record.targets[index].restored {
            if restore_one(directory, &record, &paks, index).is_err() {
                return Ok(response(
                    "recovery-required",
                    "batch-uninstall-recovery",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    None,
                    vec!["RESTORE_FAILED".into(), "RECOVERY_REQUIRED".into()],
                ));
            }
            record.targets[index].restored = true;
            append_record(directory, &record, false)?;
        }
    }
    record.phase = "rolled-back".into();
    append_record(directory, &record, false)?;
    let _ = (&root_handle, &boundary);
    Ok(response(
        "recovery-completed",
        "batch-uninstall-recovery",
        Some(record.operation_id.clone()),
        Some(&record),
        false,
        None,
        vec!["ROLLED_BACK_RESCAN_REQUIRED".into()],
    ))
}

#[cfg(not(windows))]
fn recover_windows(
    _directory: &Path,
    _record: UninstallRecord,
) -> Result<ManualPakBatchUninstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(test)]
fn uninstall_process_blocker() -> Option<String> {
    TEST_PROCESS_BLOCKER.with(|value| value.borrow().clone())
}

#[cfg(not(test))]
fn uninstall_process_blocker() -> Option<String> {
    process_blocker()
}

#[tauri::command(rename = "list_committed_manual_pak_installs")]
pub(crate) fn list_committed_manual_pak_installs_command(
    app: AppHandle,
    request: ListCommittedManualPakInstallsRequest,
) -> Result<Vec<CommittedManualPakInstallCandidate>, String> {
    let Some(state_directory) = existing_transaction_state_directory(&app)? else {
        return Ok(Vec::new());
    };
    list_committed_manual_pak_installs_at_state(&state_directory, &request.candidate_root)
}

#[tauri::command(rename = "discover_manual_pak_batch_uninstall_recovery")]
pub(crate) fn discover_manual_pak_batch_uninstall_recovery_command(
    app: AppHandle,
    request: DiscoverManualPakBatchUninstallRecoveryRequest,
) -> Result<Option<ManualPakBatchUninstallResponse>, String> {
    let Some(state_directory) = existing_transaction_state_directory(&app)? else {
        return Ok(None);
    };
    discover_manual_pak_batch_uninstall_recovery_at_state(&state_directory, &request.candidate_root)
}

pub(crate) fn prepare_manual_pak_batch_uninstall<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareManualPakBatchUninstallRequest,
) -> Result<ManualPakBatchUninstallResponse, String> {
    let state_directory = transaction_state_directory(app)?;
    prepare_manual_pak_batch_uninstall_at_state(state, request, state_directory)
}

pub(crate) fn prepare_manual_pak_batch_uninstall_at_state(
    state: &ManualPakWriteState,
    request: PrepareManualPakBatchUninstallRequest,
    state_directory: PathBuf,
) -> Result<ManualPakBatchUninstallResponse, String> {
    let _gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if request.managed_install_refs.len() < 2 {
        return Err("SINGLE_TARGET_REJECTED".into());
    }
    if request.managed_install_refs.len() > MAX_TARGETS {
        return Err("BATCH_LIMIT".into());
    }
    if state.single_pending()?
        || state
            .batch_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .batch_install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .batch_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .logic_mod_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
    {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            false,
            None,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    if peer_recovery_blocked(&state_directory)? {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            false,
            None,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if let Some(blocker) = uninstall_process_blocker() {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            false,
            None,
            vec![blocker],
        ));
    }
    let namespace = namespace_path(&state_directory)?;
    if let Some(recovery) = discover_recovery(&namespace)? {
        let approval = approval_digest(&recovery)?;
        *state
            .batch_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")? = Some(PendingManualPakBatchUninstall {
            operation_id: recovery.operation_id.clone(),
            state_directory,
            recovery: true,
            approval_digest: approval.clone(),
        });
        return Ok(response(
            "recovery-required",
            "batch-uninstall-recovery",
            Some(recovery.operation_id.clone()),
            Some(&recovery),
            true,
            Some(approval),
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    let operation_id = next_operation_id();
    let (_directory, record) = prepare_record(
        &state_directory,
        request.managed_install_refs,
        operation_id.clone(),
    )?;
    let approval = approval_digest(&record)?;
    *state
        .batch_uninstall_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED")? = Some(PendingManualPakBatchUninstall {
        operation_id: record.operation_id.clone(),
        state_directory,
        recovery: false,
        approval_digest: approval.clone(),
    });
    Ok(response(
        "prepared",
        "batch-uninstall",
        Some(record.operation_id.clone()),
        Some(&record),
        true,
        Some(approval),
        Vec::new(),
    ))
}

pub(crate) fn execute_manual_pak_batch_uninstall(
    state: &ManualPakWriteState,
    request: ExecuteManualPakBatchUninstallRequest,
) -> Result<ManualPakBatchUninstallResponse, String> {
    let _gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_operation_id(&request.operation_id)
        || !request.approved
        || !valid_digest(&request.approval_digest)
    {
        return Err("APPROVAL_REQUIRED".into());
    }
    let pending = state
        .batch_uninstall_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED")?
        .as_ref()
        .cloned()
        .ok_or_else(|| "NO_PENDING_BATCH_UNINSTALL".to_string())?;
    if pending.operation_id != request.operation_id
        || pending.approval_digest != request.approval_digest
    {
        return Err("APPROVAL_BINDING_MISMATCH".into());
    }
    let namespace = namespace_path(&pending.state_directory)?;
    let directory = operation_path(&namespace, &pending.operation_id)?;
    let record = current_record(&directory)?;
    if approval_digest(&record)? != request.approval_digest {
        return Err("APPROVAL_BINDING_MISMATCH".into());
    }
    state
        .batch_uninstall_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED")?
        .take();
    if pending.recovery {
        return recover_windows(&directory, record);
    }
    if peer_recovery_blocked(&pending.state_directory)? {
        return Ok(response(
            "blocked",
            "batch-uninstall",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            None,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    let mut current = record.clone();
    for target in &current.targets {
        let resolved = resolve_reference(&pending.state_directory, &target.provenance_ref)
            .map_err(|_| "PROVENANCE_CHANGED".to_string())?;
        if resolved.target_ref != target.target_ref
            || resolved.target_identity != target.target_identity
            || resolved.target_size != target.target_size
            || !resolved
                .target_sha256
                .eq_ignore_ascii_case(&target.target_sha256)
            || resolved.root_identity != current.root_identity
            || resolved.paks_identity != current.paks_identity
        {
            return Ok(response(
                "blocked",
                "batch-uninstall",
                Some(current.operation_id.clone()),
                Some(&current),
                false,
                None,
                vec!["PROVENANCE_CHANGED".into(), "FAIL_CLOSED_NO_DELETE".into()],
            ));
        }
    }
    current.phase = "approval-consumed".into();
    append_record(&directory, &current, false)?;
    if let Some(blocker) = uninstall_process_blocker() {
        current.phase = "rolled-back".into();
        append_record(&directory, &current, false)?;
        return Ok(response(
            "rolled-back",
            "batch-uninstall",
            Some(current.operation_id.clone()),
            Some(&current),
            false,
            None,
            vec![blocker, "ROLLED_BACK".into()],
        ));
    }
    execute_windows(&directory, current)
}

#[tauri::command(rename = "prepare_manual_pak_batch_uninstall")]
pub(crate) fn prepare_manual_pak_batch_uninstall_command(
    app: AppHandle,
    state: State<'_, ManualPakWriteState>,
    request: PrepareManualPakBatchUninstallRequest,
) -> Result<ManualPakBatchUninstallResponse, String> {
    prepare_manual_pak_batch_uninstall(&app, &state, request)
}

#[tauri::command(rename = "execute_manual_pak_batch_uninstall")]
pub(crate) fn execute_manual_pak_batch_uninstall_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteManualPakBatchUninstallRequest,
) -> Result<ManualPakBatchUninstallResponse, String> {
    execute_manual_pak_batch_uninstall(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(seed: u64) -> String {
        transaction::identity_string(&transaction::NtfsFileIdentity {
            volume_serial: 1,
            file_id: seed,
            creation_time: seed,
        })
    }

    fn record(count: usize, phase: &str) -> UninstallRecord {
        let operation_id = "pm15-batch-uninstall-a-0".to_string();
        let targets = (0..count)
            .map(|index| UninstallTarget {
                provenance_ref: format!("pm12-install-{index}"),
                provenance_source: "pm12a".into(),
                target_ref: format!(r"Pal\Content\Paks\M{index}.pak"),
                target_identity: identity(index as u64 + 10),
                target_size: 1,
                target_sha256: format!("{index:064x}"),
                backup_identity: None,
                deleted: false,
                restored: false,
            })
            .collect();
        UninstallRecord {
            version: VERSION.into(),
            operation_id,
            state_identity: identity(2),
            candidate_root: r"C:\Palworld".into(),
            root_identity: identity(3),
            paks_identity: identity(4),
            targets,
            phase: phase.into(),
        }
    }

    #[test]
    fn recovery_candidate_is_bound_to_current_root_and_preserves_prepared_evidence() {
        let record = record(2, "prepared");
        assert!(recovery_response_for_current_root(&record, r"C:\Temp")
            .unwrap()
            .is_none());

        let candidate = recovery_response_for_current_root(&record, r"C:\Palworld")
            .unwrap()
            .expect("current-root recovery candidate");
        assert_eq!(candidate.status, "recovery-required");
        assert_eq!(candidate.action_kind, "batch-uninstall-recovery");
        assert_eq!(candidate.selected_count, 2);
        assert_eq!(candidate.backup_verified_count, 0);
        assert_eq!(candidate.deleted_count, 0);
        assert_eq!(candidate.blockers, vec!["RECOVERY_REQUIRED"]);
    }

    #[test]
    fn only_matching_committed_uninstall_retires_install_provenance() {
        let mut committed = record(2, "committed");
        committed.targets.iter_mut().for_each(|target| {
            target.backup_identity = Some(identity(100));
            target.deleted = true;
        });
        let candidate = CommittedManualPakInstallCandidate {
            provenance_ref: committed.targets[0].provenance_ref.clone(),
            operation_id: "pm12-install-0".into(),
            provenance_source: committed.targets[0].provenance_source.clone(),
            target_ref: committed.targets[0].target_ref.clone(),
            target_basename: "M0.pak".into(),
            committed_status: "committed".into(),
            root_identity: committed.root_identity.clone(),
            paks_identity: committed.paks_identity.clone(),
            target_identity: committed.targets[0].target_identity.clone(),
            target_size: committed.targets[0].target_size,
            target_sha256: committed.targets[0].target_sha256.clone(),
        };

        assert!(uninstall_record_retires_candidate(
            &committed,
            r"C:\Palworld",
            &candidate
        ));
        for phase in ["prepared", "recovery-required", "rolled-back"] {
            committed.phase = phase.into();
            assert!(!uninstall_record_retires_candidate(
                &committed,
                r"C:\Palworld",
                &candidate
            ));
        }
        committed.phase = "committed".into();
        committed.candidate_root = r"C:\OtherPalworld".into();
        assert!(!uninstall_record_retires_candidate(
            &committed,
            r"C:\Palworld",
            &candidate
        ));
        committed.candidate_root = r"C:\Palworld".into();
        committed.targets[0].provenance_ref = "pm12-install-unrelated".into();
        assert!(!uninstall_record_retires_candidate(
            &committed,
            r"C:\Palworld",
            &candidate
        ));
    }

    #[cfg(windows)]
    struct SyntheticInstallFixture {
        base: PathBuf,
        root: PathBuf,
        paks: PathBuf,
        state: PathBuf,
        refs: Vec<String>,
    }

    #[cfg(windows)]
    fn install_pm14_fixture(count: usize) -> SyntheticInstallFixture {
        let base = std::env::temp_dir().join(format!("pm15-boundary-{}", next_operation_id()));
        let root = base.join("target");
        let paks = root.join("Pal").join("Content").join("Paks");
        let sources = base.join("sources");
        let state = base.join("state");
        fs::create_dir_all(&paks).expect("synthetic paks");
        fs::create_dir_all(&sources).expect("synthetic sources");
        fs::create_dir_all(&state).expect("synthetic state");
        let source_paths = (0..count)
            .map(|index| {
                let path = sources.join(format!("M{index}.pak"));
                fs::write(&path, format!("pm15-{index}")).expect("synthetic source");
                path.to_string_lossy().into_owned()
            })
            .collect::<Vec<_>>();
        let state_handle = ManualPakWriteState::default();
        let prepared = manual_pak_batch_install::prepare_manual_pak_batch_install_at_state(
            &state_handle,
            manual_pak_batch_install::PrepareManualPakBatchInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_paths,
            },
            state.clone(),
        )
        .expect("PM-14 prepare");
        assert_eq!(prepared.status, "prepared");
        let operation_id = prepared.operation_id.clone().expect("PM-14 operation");
        let approval_digest = prepared.approval_digest.clone().expect("PM-14 approval");
        let executed = manual_pak_batch_install::execute_manual_pak_batch_install(
            &state_handle,
            manual_pak_batch_install::ExecuteManualPakBatchInstallRequest {
                operation_id: operation_id.clone(),
                approved: true,
                approval_digest,
            },
        )
        .expect("PM-14 execute");
        assert_eq!(executed.status, "committed");
        assert_eq!(executed.published_count, count);
        let refs = (0..count)
            .map(|index| format!("{operation_id}#{index}"))
            .collect();
        SyntheticInstallFixture {
            base,
            root,
            paks,
            state,
            refs,
        }
    }

    #[cfg(windows)]
    fn install_pm14_split_fixture(count: usize) -> SyntheticInstallFixture {
        let base =
            std::env::temp_dir().join(format!("pm15-boundary-pm14-split-{}", next_operation_id()));
        let root = base.join("target");
        let paks = root.join("Pal").join("Content").join("Paks");
        let sources = base.join("sources");
        let state = base.join("state");
        fs::create_dir_all(&paks).expect("synthetic paks");
        fs::create_dir_all(&sources).expect("synthetic sources");
        fs::create_dir_all(&state).expect("synthetic state");
        for index in 0..count {
            let source = sources.join(format!("M{index}.pak"));
            fs::write(&source, format!("pm15-{index}")).expect("synthetic source");
        }
        let mut refs = Vec::with_capacity(count);
        for chunk in (0..count).collect::<Vec<_>>().chunks(32) {
            let source_paths = chunk
                .iter()
                .map(|index| {
                    sources
                        .join(format!("M{index}.pak"))
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            let state_handle = ManualPakWriteState::default();
            let prepared = manual_pak_batch_install::prepare_manual_pak_batch_install_at_state(
                &state_handle,
                manual_pak_batch_install::PrepareManualPakBatchInstallRequest {
                    candidate_root: root.to_string_lossy().into_owned(),
                    source_paths,
                },
                state.clone(),
            )
            .expect("PM-14 prepare");
            assert_eq!(prepared.status, "prepared");
            let operation_id = prepared.operation_id.clone().expect("PM-14 operation");
            let approval_digest = prepared.approval_digest.clone().expect("PM-14 approval");
            let executed = manual_pak_batch_install::execute_manual_pak_batch_install(
                &state_handle,
                manual_pak_batch_install::ExecuteManualPakBatchInstallRequest {
                    operation_id: operation_id.clone(),
                    approved: true,
                    approval_digest,
                },
            )
            .expect("PM-14 execute");
            assert_eq!(executed.status, "committed");
            refs.extend((0..chunk.len()).map(|index| format!("{operation_id}#{index}")));
        }
        SyntheticInstallFixture {
            base,
            root,
            paks,
            state,
            refs,
        }
    }

    #[cfg(windows)]
    fn install_one_pm12a(root: &Path, state: &Path, source: &Path) -> String {
        let state_handle = ManualPakWriteState::default();
        let prepared = manual_pak_install::prepare_manual_pak_install_at_state(
            &state_handle,
            manual_pak_install::PrepareManualPakInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            state.to_path_buf(),
        )
        .expect("PM-12A prepare");
        assert_eq!(prepared.status, "prepared");
        let operation_id = prepared.operation_id.clone().expect("PM-12A operation");
        let executed = manual_pak_install::execute_manual_pak_install(
            &state_handle,
            manual_pak_install::ExecuteManualPakInstallRequest {
                operation_id: operation_id.clone(),
                approved: true,
            },
        )
        .expect("PM-12A execute");
        assert_eq!(executed.status, "committed");
        operation_id
    }

    #[cfg(windows)]
    fn uninstall_one_pm12b(state: &Path, install_operation_id: String) {
        let state_handle = ManualPakWriteState::default();
        let prepared = manual_pak_uninstall::prepare_manual_pak_uninstall_at_state(
            &state_handle,
            manual_pak_uninstall::PrepareManualPakUninstallRequest {
                install_operation_id,
            },
            state.to_path_buf(),
        )
        .expect("PM-12B prepare");
        assert_eq!(prepared.status, "prepared");
        let executed = manual_pak_uninstall::execute_manual_pak_uninstall(
            &state_handle,
            manual_pak_uninstall::ExecuteManualPakUninstallRequest {
                operation_id: prepared.operation_id.expect("PM-12B operation"),
                approved: true,
                approval_digest: prepared.approval_digest.expect("PM-12B approval"),
            },
        )
        .expect("PM-12B execute");
        assert_eq!(executed.status, "committed");
    }

    #[cfg(windows)]
    fn same_target_refs(case_variant: bool) -> (PathBuf, Vec<String>) {
        let base = std::env::temp_dir().join(format!("pm15-collision-{}", next_operation_id()));
        let root = base.join("target");
        let paks = root.join("Pal").join("Content").join("Paks");
        let sources = base.join("sources");
        let state = base.join("manual-pak-disable-v1");
        fs::create_dir_all(&paks).expect("collision paks");
        fs::create_dir_all(&sources).expect("collision sources");
        fs::create_dir_all(&state).expect("collision state");
        let first = sources.join("A.pak");
        let second = sources.join(if case_variant { "a.pak" } else { "A.pak" });
        fs::write(&first, b"same-target-a").expect("first source");
        if case_variant {
            fs::write(&second, b"same-target-a").expect("case variant source");
        }
        let first_id =
            manual_pak_install::write_test_committed_install_for_collision(&state, &root, &first)
                .expect("synthetic PM-12A first install");
        uninstall_one_pm12b(&state, first_id.clone());
        let second_id =
            manual_pak_install::write_test_committed_install_for_collision(&state, &root, &second)
                .expect("synthetic PM-12A second install");
        (base, vec![format!("{first_id}"), format!("{second_id}")])
    }

    #[cfg(windows)]
    fn prepare_pm15(
        state: &Path,
        refs: Vec<String>,
        write_state: &ManualPakWriteState,
    ) -> ManualPakBatchUninstallResponse {
        prepare_manual_pak_batch_uninstall_at_state(
            write_state,
            PrepareManualPakBatchUninstallRequest {
                managed_install_refs: refs,
            },
            state.to_path_buf(),
        )
        .expect("PM-15 prepare")
    }

    #[cfg(windows)]
    fn execute_pm15(
        write_state: &ManualPakWriteState,
        prepared: &ManualPakBatchUninstallResponse,
    ) -> ManualPakBatchUninstallResponse {
        execute_manual_pak_batch_uninstall(
            write_state,
            ExecuteManualPakBatchUninstallRequest {
                operation_id: prepared.operation_id.clone().expect("PM-15 operation"),
                approved: true,
                approval_digest: prepared.approval_digest.clone().expect("PM-15 approval"),
            },
        )
        .expect("PM-15 execute")
    }

    #[cfg(windows)]
    fn partial_recovery_fixture() -> (PathBuf, PathBuf, PathBuf, UninstallRecord) {
        let (base, paks, _fixture_record) = synthetic_fixture();
        let record_state = base.join("state");
        let operation = record_state
            .join(NAMESPACE)
            .join("pm15-batch-uninstall-a-0");
        let backup = operation.join("backup");
        fs::create_dir(&backup).expect("recovery backup");
        fs::copy(paks.join("A.pak"), backup.join("0.bin")).expect("backup A");
        fs::copy(paks.join("B.pak"), backup.join("1.bin")).expect("backup B");
        let mut record = current_record(&operation).expect("prepared record");
        for (index, target) in record.targets.iter_mut().enumerate() {
            let backup_file =
                transaction::open_verified_regular(&backup.join(format!("{index}.bin")))
                    .expect("backup handle")
                    .0;
            target.backup_identity = Some(transaction::identity_string(
                &transaction::query_ntfs_identity(&backup_file).expect("backup identity"),
            ));
        }
        record.phase = "approval-consumed".into();
        append_record(&operation, &record, false).expect("approval record");
        record.phase = "backup-verified".into();
        append_record(&operation, &record, false).expect("backup record");
        record.phase = "deleting-0".into();
        append_record(&operation, &record, false).expect("delete intent");
        record.targets[0].deleted = true;
        record.phase = "deleted-0".into();
        append_record(&operation, &record, false).expect("partial delete record");
        fs::remove_file(paks.join("A.pak")).expect("partial delete target");
        (base, paks, record_state, record)
    }

    #[cfg(windows)]
    fn create_junction(link: &Path, target: &Path) {
        let result = std::process::Command::new("cmd.exe")
            .args([
                "/C",
                "mklink",
                "/J",
                &link.to_string_lossy(),
                &target.to_string_lossy(),
            ])
            .output()
            .expect("mklink junction command");
        assert!(
            result.status.success(),
            "mklink failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    #[cfg(windows)]
    fn assert_recovery_blocked(response: &ManualPakBatchUninstallResponse) {
        assert_eq!(response.status, "blocked");
        assert!(response
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));
    }

    #[cfg(windows)]
    #[test]
    fn committed_provenance_enumeration_survives_fresh_state_and_fails_closed() {
        let fixture = install_pm14_fixture(2);
        let root = fixture.root.to_string_lossy().into_owned();
        let candidates = list_committed_manual_pak_installs_at_state(&fixture.state, &root)
            .expect("committed PM-14 provenance discovery");
        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().all(|candidate| {
            candidate.provenance_source == "pm14"
                && candidate.committed_status == "committed"
                && candidate.target_ref.starts_with("Pal\\Content\\Paks\\")
        }));

        let prepared_source = fixture.base.join("sources").join("Prepared.pak");
        let prepared_source_two = fixture.base.join("sources").join("PreparedTwo.pak");
        fs::write(&prepared_source, b"prepared-only").expect("prepared source");
        fs::write(&prepared_source_two, b"prepared-only-two").expect("prepared source two");
        let prepared = manual_pak_batch_install::prepare_manual_pak_batch_install_at_state(
            &ManualPakWriteState::default(),
            manual_pak_batch_install::PrepareManualPakBatchInstallRequest {
                candidate_root: root.clone(),
                source_paths: vec![
                    prepared_source.to_string_lossy().into_owned(),
                    prepared_source_two.to_string_lossy().into_owned(),
                ],
            },
            fixture.state.clone(),
        )
        .expect("prepared operation");
        assert_eq!(prepared.status, "prepared");
        assert_eq!(
            list_committed_manual_pak_installs_at_state(&fixture.state, &root)
                .expect("discovery with prepared PM-14 history")
                .len(),
            2
        );

        let pm12_base =
            std::env::temp_dir().join(format!("pm15-pm12-discovery-{}", next_operation_id()));
        let pm12_root = pm12_base.join("target");
        let pm12_state = pm12_base.join("state");
        let pm12_source = pm12_base.join("source.pak");
        fs::create_dir_all(pm12_root.join("Pal/Content/Paks")).expect("PM-12A paks");
        fs::create_dir_all(&pm12_state).expect("PM-12A state");
        fs::write(&pm12_source, b"pm12a").expect("PM-12A source");
        install_one_pm12a(&pm12_root, &pm12_state, &pm12_source);
        let pm12_candidates =
            list_committed_manual_pak_installs_at_state(&pm12_state, &pm12_root.to_string_lossy())
                .expect("committed PM-12A provenance discovery");
        assert_eq!(pm12_candidates.len(), 1);
        assert_eq!(pm12_candidates[0].provenance_source, "pm12a");

        let namespace = fixture.state.join("manual-pak-batch-install-v1");
        fs::write(namespace.join("unexpected"), b"corrupt namespace entry")
            .expect("corrupt namespace entry");
        assert_eq!(
            list_committed_manual_pak_installs_at_state(&fixture.state, &root).unwrap_err(),
            "PROVENANCE_DISCOVERY_BLOCKED"
        );

        fs::remove_dir_all(&fixture.base).expect("remove PM-14 discovery fixture");
        fs::remove_dir_all(&pm12_base).expect("remove PM-12A discovery fixture");
    }

    #[cfg(windows)]
    #[test]
    fn committed_pm15_uninstall_retires_matching_install_candidates_on_fresh_rescan() {
        let base = std::env::temp_dir().join(format!("pm15-retire-{}", next_operation_id()));
        let root = base.join("target");
        let paks = root.join("Pal/Content/Paks");
        let state = base.join("state");
        let sources = base.join("sources");
        fs::create_dir_all(&paks).expect("retire paks");
        fs::create_dir_all(&state).expect("retire state");
        fs::create_dir_all(&sources).expect("retire sources");
        let source_a = sources.join("A.pak");
        let source_b = sources.join("B.pak");
        fs::write(&source_a, b"retire-a").expect("retire source A");
        fs::write(&source_b, b"retire-b").expect("retire source B");
        manual_pak_install::write_test_committed_install_for_collision(&state, &root, &source_a)
            .expect("PM-12A install A");
        manual_pak_install::write_test_committed_install_for_collision(&state, &root, &source_b)
            .expect("PM-12A install B");

        let root_text = root.to_string_lossy().into_owned();
        let candidates = list_committed_manual_pak_installs_at_state(&state, &root_text)
            .expect("initial install discovery");
        assert_eq!(candidates.len(), 2);
        let namespace = namespace_path(&state).expect("PM-15 namespace");
        let operation = create_operation_path(&namespace, "pm15-batch-uninstall-deadbeef-0")
            .expect("PM-15 operation");
        let targets = candidates
            .iter()
            .enumerate()
            .map(|(index, candidate)| UninstallTarget {
                provenance_ref: candidate.provenance_ref.clone(),
                provenance_source: candidate.provenance_source.clone(),
                target_ref: candidate.target_ref.clone(),
                target_identity: candidate.target_identity.clone(),
                target_size: candidate.target_size,
                target_sha256: candidate.target_sha256.clone(),
                backup_identity: Some(identity(900 + index as u64)),
                deleted: true,
                restored: false,
            })
            .collect();
        let base_record = UninstallRecord {
            version: VERSION.into(),
            operation_id: "pm15-batch-uninstall-deadbeef-0".into(),
            state_identity: identity(902),
            candidate_root: root_text.clone(),
            root_identity: candidates[0].root_identity.clone(),
            paks_identity: candidates[0].paks_identity.clone(),
            targets,
            phase: "prepared".into(),
        };
        append_record(&operation, &base_record, true).expect("PM-15 prepared journal");
        let mut next = base_record.clone();
        for phase in ["approval-consumed", "backup-verified", "deleting-0"] {
            next.phase = phase.into();
            append_record(&operation, &next, false).expect("PM-15 progress journal");
        }
        next.phase = "deleted-0".into();
        next.targets[0].deleted = true;
        append_record(&operation, &next, false).expect("PM-15 first delete journal");
        next.phase = "deleting-1".into();
        append_record(&operation, &next, false).expect("PM-15 second delete intent");
        next.phase = "deleted-1".into();
        next.targets[1].deleted = true;
        append_record(&operation, &next, false).expect("PM-15 second delete journal");
        next.phase = "committed".into();
        append_record(&operation, &next, false).expect("PM-15 committed journal");

        assert_eq!(
            list_committed_manual_pak_installs_at_state(&state, &root_text)
                .expect("fresh install discovery after PM-15")
                .len(),
            0
        );
        fs::remove_dir_all(&base).expect("remove committed PM-15 fixture");
    }

    #[cfg(windows)]
    #[test]
    fn prepare_bounds_and_provenance_authority_are_fail_closed() {
        let fixture = install_pm14_split_fixture(64);
        let state = ManualPakWriteState::default();
        // The one-target check returns an error before a response is built.
        assert_eq!(
            prepare_manual_pak_batch_uninstall_at_state(
                &state,
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: fixture.refs[..1].to_vec(),
                },
                fixture.state.clone(),
            )
            .unwrap_err(),
            "SINGLE_TARGET_REJECTED"
        );
        let accepted = prepare_pm15(
            &fixture.state,
            fixture.refs.clone(),
            &ManualPakWriteState::default(),
        );
        assert_eq!(accepted.status, "prepared");
        assert_eq!(accepted.selected_count, 64);
        let too_many = (0..65)
            .map(|index| format!("pm14-batch-install-a-0#{index}"))
            .collect();
        assert_eq!(
            prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: too_many
                },
                fixture.state.clone(),
            )
            .unwrap_err(),
            "BATCH_LIMIT"
        );
        drop(accepted);
        fs::remove_dir_all(&fixture.base).expect("remove bounds fixture");

        let fixture = install_pm14_fixture(2);
        let duplicate_ref = vec![fixture.refs[0].clone(), fixture.refs[0].clone()];
        assert_eq!(
            prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: duplicate_ref,
                },
                fixture.state.clone(),
            )
            .unwrap_err(),
            "DUPLICATE_PROVENANCE_OR_INVALID_REF"
        );
        fs::remove_dir_all(&fixture.base).expect("remove duplicate provenance fixture");

        for case_variant in [false, true] {
            let (base, refs) = same_target_refs(case_variant);
            let state = base.join("manual-pak-disable-v1");
            let error = prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: refs,
                },
                state,
            )
            .unwrap_err();
            assert_eq!(error, "TARGET_COLLISION_IN_BATCH");
            fs::remove_dir_all(base).expect("remove target collision fixture");
        }

        let fixture = install_pm14_fixture(2);
        let invalid = prepare_manual_pak_batch_uninstall_at_state(
            &ManualPakWriteState::default(),
            PrepareManualPakBatchUninstallRequest {
                managed_install_refs: vec!["renderer-path".into(), fixture.refs[0].clone()],
            },
            fixture.state.clone(),
        )
        .unwrap_err();
        assert_eq!(invalid, "DUPLICATE_PROVENANCE_OR_INVALID_REF");
        fs::remove_dir_all(&fixture.base).expect("remove invalid provenance fixture");

        let base = std::env::temp_dir().join(format!("pm15-uncommitted-{}", next_operation_id()));
        let root = base.join("target");
        let sources = base.join("sources");
        let state_path = base.join("state");
        fs::create_dir_all(root.join("Pal").join("Content").join("Paks")).expect("root");
        fs::create_dir_all(&sources).expect("sources");
        fs::create_dir_all(&state_path).expect("state");
        let source = sources.join("A.pak");
        fs::write(&source, b"uncommitted").expect("source");
        let unfinished = manual_pak_install::prepare_manual_pak_install_at_state(
            &ManualPakWriteState::default(),
            manual_pak_install::PrepareManualPakInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            state_path.clone(),
        )
        .expect("uncommitted PM-12A prepare");
        let blocked = prepare_manual_pak_batch_uninstall_at_state(
            &ManualPakWriteState::default(),
            PrepareManualPakBatchUninstallRequest {
                managed_install_refs: vec![
                    unfinished.operation_id.unwrap(),
                    "renderer-path".into(),
                ],
            },
            state_path.clone(),
        )
        .expect("uncommitted provenance response");
        assert_recovery_blocked(&blocked);
        fs::remove_dir_all(base).expect("remove uncommitted fixture");

        let base = std::env::temp_dir().join(format!("pm15-corrupt-pm14-{}", next_operation_id()));
        let state_path = base.join("state");
        let operation = state_path
            .join("manual-pak-batch-install-v1")
            .join("pm14-batch-install-a-0");
        fs::create_dir_all(&operation).expect("corrupt PM-14 state");
        fs::write(operation.join("journal.jsonl"), b"not-json\n").expect("corrupt journal");
        assert_eq!(
            prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec![
                        "pm14-batch-install-a-0#0".into(),
                        "pm14-batch-install-a-0#1".into()
                    ],
                },
                state_path,
            )
            .unwrap_err(),
            "RECOVERY_REQUIRED"
        );
        fs::remove_dir_all(base).expect("remove corrupt PM-14 fixture");
    }

    #[cfg(windows)]
    #[test]
    fn execute_revalidation_and_approval_are_exact_and_single_use() {
        for drift in ["target-identity", "target-digest", "root", "paks"] {
            let fixture = install_pm14_fixture(2);
            let state = ManualPakWriteState::default();
            let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
            match drift {
                "target-identity" => {
                    fs::remove_file(fixture.paks.join("M0.pak")).expect("remove target");
                    fs::write(fixture.paks.join("M0.pak"), b"replacement").expect("replacement");
                }
                "target-digest" => {
                    fs::write(fixture.paks.join("M0.pak"), b"pm15-x").expect("digest drift");
                }
                "root" => {
                    fs::remove_dir_all(&fixture.root).expect("remove root");
                    fs::create_dir_all(fixture.root.join("Pal").join("Content").join("Paks"))
                        .expect("recreate root");
                    fs::write(fixture.paks.join("M0.pak"), b"pm14-0").expect("recreate target A");
                    fs::write(fixture.paks.join("M1.pak"), b"pm14-1").expect("recreate target B");
                }
                "paks" => {
                    fs::remove_dir_all(&fixture.paks).expect("remove paks");
                    fs::create_dir_all(&fixture.paks).expect("recreate paks");
                    fs::write(fixture.paks.join("M0.pak"), b"pm14-0").expect("recreate target A");
                    fs::write(fixture.paks.join("M1.pak"), b"pm14-1").expect("recreate target B");
                }
                _ => unreachable!(),
            }
            let executed = execute_pm15(&state, &prepared);
            assert_eq!(
                executed.status, "blocked",
                "{drift}: {:?}",
                executed.blockers
            );
            assert!(executed.blockers.iter().any(|value| {
                value == "TARGET_CHANGED_SINCE_PREVIEW"
                    || value == "TARGET_IDENTITY_OR_DIGEST_CHANGED"
                    || value == "ROOT_OR_PAKS_IDENTITY_CHANGED"
                    || value == "FAIL_CLOSED_NO_DELETE"
            }));
            fs::remove_dir_all(&fixture.base).expect("remove drift fixture");
        }

        let fixture = install_pm14_fixture(2);
        let state = ManualPakWriteState::default();
        let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
        let mut tampered = prepared.approval_digest.clone().expect("approval");
        tampered.replace_range(0..1, if &tampered[..1] == "0" { "1" } else { "0" });
        let result = execute_manual_pak_batch_uninstall(
            &state,
            ExecuteManualPakBatchUninstallRequest {
                operation_id: prepared.operation_id.clone().expect("operation"),
                approved: true,
                approval_digest: tampered,
            },
        );
        assert_eq!(result.unwrap_err(), "APPROVAL_BINDING_MISMATCH");
        assert!(fixture.paks.join("M0.pak").exists());
        fs::remove_dir_all(&fixture.base).expect("remove approval tamper fixture");

        let fixture = install_pm14_fixture(2);
        let state = ManualPakWriteState::default();
        let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
        let request = ExecuteManualPakBatchUninstallRequest {
            operation_id: prepared.operation_id.clone().expect("operation"),
            approved: true,
            approval_digest: prepared.approval_digest.clone().expect("approval"),
        };
        assert_eq!(
            execute_manual_pak_batch_uninstall(&state, request.clone())
                .expect("first execute")
                .status,
            "committed"
        );
        assert_eq!(
            execute_manual_pak_batch_uninstall(&state, request).unwrap_err(),
            "NO_PENDING_BATCH_UNINSTALL"
        );
        fs::remove_dir_all(&fixture.base).expect("remove replay fixture");
    }

    #[cfg(windows)]
    #[test]
    fn backup_all_before_delete_is_enforced() {
        for failure in [TestFailure::Backup(0), TestFailure::Backup(1)] {
            let fixture = install_pm14_fixture(2);
            let state = ManualPakWriteState::default();
            let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
            set_test_failure(Some(failure));
            let executed = execute_pm15(&state, &prepared);
            set_test_failure(None);
            assert_eq!(executed.status, "rolled-back", "{:?}", executed.blockers);
            assert!(executed
                .blockers
                .iter()
                .any(|value| value == "ZERO_TARGETS_DELETED"));
            assert_eq!(executed.deleted_count, 0);
            assert!(fixture.paks.join("M0.pak").exists());
            assert!(fixture.paks.join("M1.pak").exists());
            fs::remove_dir_all(&fixture.base).expect("remove backup failure fixture");
        }
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_two_target_prepare_execute_commits_exact_targets() {
        let fixture = install_pm14_fixture(2);
        let state = ManualPakWriteState::default();
        let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
        assert_eq!(prepared.status, "prepared");
        assert_eq!(prepared.selected_count, 2);
        let executed = execute_pm15(&state, &prepared);
        assert_eq!(executed.status, "committed");
        assert_eq!(executed.backup_verified_count, 2);
        assert_eq!(executed.deleted_count, 2);
        assert!(!fixture.paks.join("M0.pak").exists());
        assert!(!fixture.paks.join("M1.pak").exists());
        assert!(!has_unfinished_batch_uninstall(&fixture.state).expect("recovery discovery"));
        fs::remove_dir_all(&fixture.base).expect("remove execute fixture");
    }

    #[cfg(windows)]
    #[test]
    fn mid_delete_failure_restores_exact_deleted_targets() {
        let fixture = install_pm14_fixture(2);
        let state = ManualPakWriteState::default();
        let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
        set_test_failure(Some(TestFailure::Delete(1)));
        let executed = execute_pm15(&state, &prepared);
        set_test_failure(None);
        assert_eq!(executed.status, "rolled-back", "{:?}", executed.blockers);
        assert!(executed
            .blockers
            .iter()
            .any(|value| value == "DELETE_FAILED"));
        assert_eq!(executed.deleted_count, 0);
        assert_eq!(
            fs::read(fixture.paks.join("M0.pak")).expect("restored A"),
            b"pm15-0"
        );
        assert_eq!(
            fs::read(fixture.paks.join("M1.pak")).expect("unchanged B"),
            b"pm15-1"
        );
        assert!(!has_unfinished_batch_uninstall(&fixture.state).expect("recovery discovery"));
        fs::remove_dir_all(&fixture.base).expect("remove mid-delete fixture");
    }

    #[cfg(windows)]
    #[test]
    fn recovery_restart_collision_and_journal_ambiguity_fail_closed() {
        let (base, paks, state_path, _record) = partial_recovery_fixture();
        let recovery_state = ManualPakWriteState::default();
        let prepared = prepare_pm15(
            &state_path,
            vec!["ignored-a".into(), "ignored-b".into()],
            &recovery_state,
        );
        let foreign = base.join("foreign");
        fs::create_dir(&foreign).expect("foreign directory");
        fs::write(foreign.join("keep"), b"foreign").expect("foreign content");
        create_junction(&paks.join("A.pak"), &foreign);
        let collision = execute_pm15(&recovery_state, &prepared);
        assert_eq!(collision.status, "recovery-required");
        assert!(collision
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_REQUIRED"));
        assert!(paks.join("A.pak").is_dir());
        assert_eq!(
            fs::read(paks.join("A.pak").join("keep")).expect("foreign preserved"),
            b"foreign"
        );
        fs::remove_dir(&paks.join("A.pak")).expect("remove target junction");
        fs::remove_dir_all(&base).expect("remove collision recovery fixture");

        let (base, paks, state_path, _record) = partial_recovery_fixture();
        let recovery_state = ManualPakWriteState::default();
        let prepared = prepare_pm15(
            &state_path,
            vec!["ignored-a".into(), "ignored-b".into()],
            &recovery_state,
        );
        let recovered = execute_pm15(&recovery_state, &prepared);
        assert_eq!(recovered.status, "recovery-completed");
        assert_eq!(
            fs::read(paks.join("A.pak")).expect("restart restored A"),
            b"pm15-0"
        );
        assert_eq!(
            fs::read(paks.join("B.pak")).expect("restart preserved B"),
            b"pm15-1"
        );
        assert!(!has_unfinished_batch_uninstall(&state_path).expect("recovery complete"));
        fs::remove_dir_all(&base).expect("remove restart recovery fixture");

        let (base, _paks, record) = synthetic_fixture();
        let state_path = base.join("state");
        let namespace = state_path.join(NAMESPACE);
        let second_operation = namespace.join("pm15-batch-uninstall-b-0");
        fs::create_dir(&second_operation).expect("ambiguous operation");
        let mut second = record;
        second.operation_id = "pm15-batch-uninstall-b-0".into();
        append_record(&second_operation, &second, true).expect("ambiguous journal");
        assert_eq!(
            prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec!["ignored-a".into(), "ignored-b".into()],
                },
                state_path,
            )
            .unwrap_err(),
            "MULTIPLE_CONFLICTING_UNFINISHED_OPERATIONS"
        );
        fs::remove_dir_all(base).expect("remove ambiguous recovery fixture");

        let base =
            std::env::temp_dir().join(format!("pm15-corrupt-journal-{}", next_operation_id()));
        let state_path = base.join("state");
        let operation = state_path.join(NAMESPACE).join("pm15-batch-uninstall-a-0");
        fs::create_dir_all(&operation).expect("corrupt PM-15 operation");
        fs::write(operation.join(JOURNAL_NAME), b"not-json\n").expect("corrupt PM-15 journal");
        assert_eq!(
            prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec!["ignored-a".into(), "ignored-b".into()],
                },
                state_path,
            )
            .unwrap_err(),
            "RECOVERY_REQUIRED"
        );
        fs::remove_dir_all(base).expect("remove corrupt recovery fixture");
    }

    #[cfg(windows)]
    #[test]
    fn unfinished_pm15_blocks_all_existing_mutation_prepare_boundaries() {
        let fixture = install_pm14_fixture(2);
        let state = ManualPakWriteState::default();
        let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
        assert_eq!(prepared.status, "prepared");

        let pm11 = crate::manual_pak_write::prepare_manual_pak_action_at_state(
            &ManualPakWriteState::default(),
            fixture.root.to_string_lossy().into_owned(),
            "synthetic-item".into(),
            false,
            fixture.state.clone(),
        )
        .expect("PM-11 prepare boundary");
        assert_eq!(pm11.status, "blocked");
        assert!(pm11
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        let pm12a = manual_pak_install::prepare_manual_pak_install_at_state(
            &ManualPakWriteState::default(),
            manual_pak_install::PrepareManualPakInstallRequest {
                candidate_root: fixture.root.to_string_lossy().into_owned(),
                source_path: fixture
                    .base
                    .join("sources")
                    .join("M0.pak")
                    .to_string_lossy()
                    .into_owned(),
            },
            fixture.state.clone(),
        )
        .expect("PM-12A prepare boundary");
        assert_eq!(pm12a.status, "blocked");
        assert!(pm12a
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        let pm12b = manual_pak_uninstall::prepare_manual_pak_uninstall_at_state(
            &ManualPakWriteState::default(),
            manual_pak_uninstall::PrepareManualPakUninstallRequest {
                install_operation_id: "pm12-install-missing".into(),
            },
            fixture.state.clone(),
        )
        .expect("PM-12B prepare boundary");
        assert_eq!(pm12b.status, "blocked");
        assert!(pm12b
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        let pm13 = manual_pak_batch::prepare_manual_pak_batch_at_state(
            &ManualPakWriteState::default(),
            manual_pak_batch::PrepareManualPakBatchRequest {
                candidate_root: fixture.root.to_string_lossy().into_owned(),
                selected_item_ids: vec!["synthetic-item".into()],
                requested_action: "disable".into(),
                selection_mode: "selected".into(),
            },
            fixture.state.clone(),
        )
        .expect("PM-13 prepare boundary");
        assert_eq!(pm13.status, "blocked");
        assert!(pm13
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        let pm14 = manual_pak_batch_install::prepare_manual_pak_batch_install_at_state(
            &ManualPakWriteState::default(),
            manual_pak_batch_install::PrepareManualPakBatchInstallRequest {
                candidate_root: fixture.root.to_string_lossy().into_owned(),
                source_paths: vec![
                    fixture
                        .base
                        .join("sources")
                        .join("M0.pak")
                        .to_string_lossy()
                        .into_owned(),
                    fixture
                        .base
                        .join("sources")
                        .join("M1.pak")
                        .to_string_lossy()
                        .into_owned(),
                ],
            },
            fixture.state.clone(),
        )
        .expect("PM-14 prepare boundary");
        assert_eq!(pm14.status, "blocked");
        assert!(pm14
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));
        fs::remove_dir_all(&fixture.base).expect("remove PM-15 interlock fixture");
    }

    #[cfg(windows)]
    #[test]
    fn unfinished_peer_operations_block_pm15_prepare_boundary() {
        // PM-11
        {
            let base = std::env::temp_dir().join(format!("pm15-peer-pm11-{}", next_operation_id()));
            let root = base.join("target");
            let state_path = base.join("state");
            fs::create_dir_all(root.join("Pal").join("Content").join("Paks")).expect("PM-11 root");
            fs::create_dir_all(&state_path).expect("PM-11 state");
            fs::write(
                root.join("Pal").join("Content").join("Paks").join("A.pak"),
                b"a",
            )
            .expect("PM-11 target");
            transaction::RenameTransaction::prepare_real(
                &root,
                &state_path,
                "pm11-ac7-peer-0".into(),
                r"Pal\Content\Paks\A.pak".into(),
            )
            .expect("unfinished PM-11");
            let blocked = prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec!["ignored-a".into(), "ignored-b".into()],
                },
                state_path,
            )
            .expect("PM-11 peer block");
            assert_recovery_blocked(&blocked);
            fs::remove_dir_all(base).expect("remove PM-11 peer fixture");
        }

        // PM-12A
        {
            let base =
                std::env::temp_dir().join(format!("pm15-peer-pm12a-{}", next_operation_id()));
            let root = base.join("target");
            let source = base.join("sources").join("A.pak");
            let state_path = base.join("state");
            fs::create_dir_all(root.join("Pal").join("Content").join("Paks")).expect("PM-12A root");
            fs::create_dir_all(source.parent().expect("source parent")).expect("PM-12A sources");
            fs::create_dir_all(&state_path).expect("PM-12A state");
            fs::write(&source, b"a").expect("PM-12A source");
            manual_pak_install::prepare_manual_pak_install_at_state(
                &ManualPakWriteState::default(),
                manual_pak_install::PrepareManualPakInstallRequest {
                    candidate_root: root.to_string_lossy().into_owned(),
                    source_path: source.to_string_lossy().into_owned(),
                },
                state_path.clone(),
            )
            .expect("unfinished PM-12A");
            let blocked = prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec!["ignored-a".into(), "ignored-b".into()],
                },
                state_path,
            )
            .expect("PM-12A peer block");
            assert_recovery_blocked(&blocked);
            fs::remove_dir_all(base).expect("remove PM-12A peer fixture");
        }

        // PM-12B
        {
            let base =
                std::env::temp_dir().join(format!("pm15-peer-pm12b-{}", next_operation_id()));
            let root = base.join("target");
            let source = base.join("sources").join("A.pak");
            let state_path = base.join("state");
            fs::create_dir_all(root.join("Pal").join("Content").join("Paks")).expect("PM-12B root");
            fs::create_dir_all(source.parent().expect("source parent")).expect("PM-12B sources");
            fs::create_dir_all(&state_path).expect("PM-12B state");
            fs::write(&source, b"a").expect("PM-12B source");
            let install_id = install_one_pm12a(&root, &state_path, &source);
            let prepared = manual_pak_uninstall::prepare_manual_pak_uninstall_at_state(
                &ManualPakWriteState::default(),
                manual_pak_uninstall::PrepareManualPakUninstallRequest {
                    install_operation_id: install_id,
                },
                state_path.clone(),
            )
            .expect("unfinished PM-12B");
            assert_eq!(prepared.status, "prepared");
            let blocked = prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec!["ignored-a".into(), "ignored-b".into()],
                },
                state_path,
            )
            .expect("PM-12B peer block");
            assert_recovery_blocked(&blocked);
            fs::remove_dir_all(base).expect("remove PM-12B peer fixture");
        }

        // PM-13
        {
            let base = std::env::temp_dir().join(format!("pm15-peer-pm13-{}", next_operation_id()));
            let state_path = base.join("state");
            fs::create_dir_all(&state_path).expect("PM-13 state");
            manual_pak_batch::write_test_unfinished_batch_for_interlock(&state_path)
                .expect("unfinished PM-13");
            let blocked = prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec!["ignored-a".into(), "ignored-b".into()],
                },
                state_path,
            )
            .expect("PM-13 peer block");
            assert_recovery_blocked(&blocked);
            fs::remove_dir_all(base).expect("remove PM-13 peer fixture");
        }

        // PM-14
        {
            let fixture = install_pm14_fixture(2);
            for index in 0..2 {
                fs::write(
                    fixture.base.join("sources").join(format!("N{index}.pak")),
                    format!("pm15-peer-{index}"),
                )
                .expect("PM-14 peer source");
            }
            let source_paths = (0..2)
                .map(|index| {
                    fixture
                        .base
                        .join("sources")
                        .join(format!("N{index}.pak"))
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            let prepared = manual_pak_batch_install::prepare_manual_pak_batch_install_at_state(
                &ManualPakWriteState::default(),
                manual_pak_batch_install::PrepareManualPakBatchInstallRequest {
                    candidate_root: fixture.root.to_string_lossy().into_owned(),
                    source_paths,
                },
                fixture.state.clone(),
            )
            .expect("unfinished PM-14");
            assert_eq!(prepared.status, "prepared");
            let blocked = prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec!["ignored-a".into(), "ignored-b".into()],
                },
                fixture.state.clone(),
            )
            .expect("PM-14 peer block");
            assert_recovery_blocked(&blocked);
            fs::remove_dir_all(&fixture.base).expect("remove PM-14 peer fixture");
        }
    }

    #[cfg(windows)]
    #[test]
    fn runtime_unsafe_states_block_pm15_before_mutation() {
        for (blocker, expected) in [
            ("WRITE_BLOCKED_GAME_RUNNING", "WRITE_BLOCKED_GAME_RUNNING"),
            (
                "WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED",
                "WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED",
            ),
        ] {
            let fixture = install_pm14_fixture(2);
            let state = ManualPakWriteState::default();
            set_test_process_blocker(Some(blocker));
            let result = prepare_manual_pak_batch_uninstall_at_state(
                &state,
                PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: fixture.refs.clone(),
                },
                fixture.state.clone(),
            )
            .expect("runtime gate response");
            set_test_process_blocker(None);
            assert_eq!(result.status, "blocked");
            assert!(result.blockers.iter().any(|value| value == expected));
            assert!(fixture.paks.join("M0.pak").exists());
            assert!(fixture.paks.join("M1.pak").exists());
            fs::remove_dir_all(&fixture.base).expect("remove runtime fixture");
        }
    }

    #[cfg(windows)]
    #[test]
    fn reparse_boundaries_are_rejected_before_pm15_mutation() {
        // Target reparse: the target is replaced by a junction after Prepare.
        let fixture = install_pm14_fixture(2);
        let state = ManualPakWriteState::default();
        let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
        let foreign = fixture.base.join("foreign-target");
        fs::create_dir(&foreign).expect("foreign target directory");
        fs::write(foreign.join("keep"), b"foreign").expect("foreign target content");
        let target = fixture.paks.join("M0.pak");
        fs::remove_file(&target).expect("remove target");
        create_junction(&target, &foreign);
        let result = execute_pm15(&state, &prepared);
        assert_eq!(result.status, "blocked");
        assert!(result.blockers.iter().any(|value| {
            value == "TARGET_CHANGED_SINCE_PREVIEW" || value == "FAIL_CLOSED_NO_DELETE"
        }));
        assert!(target.is_dir());
        assert!(fixture.paks.join("M1.pak").exists());
        fs::remove_dir(&target).expect("remove target junction");
        fs::remove_dir_all(&fixture.base).expect("remove target reparse fixture");

        // Transaction-state reparse: the operation directory is a junction.
        let fixture = install_pm14_fixture(2);
        let state = ManualPakWriteState::default();
        let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
        let operation_id = prepared.operation_id.clone().expect("operation");
        let namespace = fixture.state.join(NAMESPACE);
        let operation = namespace.join(&operation_id);
        let foreign_operation = fixture.base.join("foreign-operation");
        fs::create_dir(&foreign_operation).expect("foreign operation");
        fs::copy(
            operation.join(JOURNAL_NAME),
            foreign_operation.join(JOURNAL_NAME),
        )
        .expect("copy transaction journal");
        fs::remove_dir_all(&operation).expect("remove operation directory");
        create_junction(&operation, &foreign_operation);
        let result = execute_manual_pak_batch_uninstall(
            &state,
            ExecuteManualPakBatchUninstallRequest {
                operation_id,
                approved: true,
                approval_digest: prepared.approval_digest.expect("approval"),
            },
        );
        assert_eq!(result.unwrap_err(), "RECOVERY_REQUIRED");
        assert!(fixture.paks.join("M0.pak").exists());
        assert!(fixture.paks.join("M1.pak").exists());
        fs::remove_dir(&operation).expect("remove operation junction");
        fs::remove_dir_all(&fixture.base).expect("remove state reparse fixture");

        // Backup/state artifact reparse: an operation-bound backup junction
        // fails before any target delete and leaves both targets untouched.
        let fixture = install_pm14_fixture(2);
        let state = ManualPakWriteState::default();
        let prepared = prepare_pm15(&fixture.state, fixture.refs.clone(), &state);
        let operation = fixture
            .state
            .join(NAMESPACE)
            .join(prepared.operation_id.clone().expect("operation"));
        let foreign_backup = fixture.base.join("foreign-backup");
        fs::create_dir(&foreign_backup).expect("foreign backup");
        create_junction(&operation.join("backup"), &foreign_backup);
        let result = execute_pm15(&state, &prepared);
        assert_eq!(result.status, "rolled-back");
        assert_eq!(result.deleted_count, 0);
        assert!(fixture.paks.join("M0.pak").exists());
        assert!(fixture.paks.join("M1.pak").exists());
        fs::remove_dir(&operation.join("backup")).expect("remove backup junction");
        fs::remove_dir_all(&fixture.base).expect("remove backup reparse fixture");
    }

    #[test]
    fn bounds_and_duplicate_target_rules_are_fail_closed() {
        assert!(!valid_record(&record(1, "prepared")));
        assert!(valid_record(&record(2, "prepared")));
        assert!(valid_record(&record(64, "prepared")));
        assert!(!valid_record(&record(65, "prepared")));
        assert!(!valid_install_ref("renderer-path"));
        assert!(valid_install_ref("pm14-batch-install-a-0#3"));
        assert!(!valid_install_ref("pm14-batch-install-a-0#"));
        assert!(!valid_operation_id("pm12-install-a"));

        let mut duplicate = record(2, "prepared");
        duplicate.targets[1].provenance_ref = duplicate.targets[0].provenance_ref.clone();
        assert!(!valid_record(&duplicate));
        let mut target_collision = record(2, "prepared");
        target_collision.targets[1].target_ref = target_collision.targets[0].target_ref.clone();
        assert!(!valid_record(&target_collision));
        let mut case_collision = record(2, "prepared");
        case_collision.targets[1].target_ref =
            case_collision.targets[0].target_ref.to_ascii_lowercase();
        assert!(!valid_record(&case_collision));
        let mut identity_collision = record(2, "prepared");
        identity_collision.targets[1].target_identity =
            identity_collision.targets[0].target_identity.clone();
        assert!(!valid_record(&identity_collision));
    }

    #[test]
    fn approval_digest_is_order_and_identity_bound() {
        let first = record(2, "prepared");
        let mut second = first.clone();
        second.targets.swap(0, 1);
        assert_ne!(
            approval_digest(&first).unwrap(),
            approval_digest(&second).unwrap()
        );
        let mut tampered = first.clone();
        tampered.targets[0].target_size += 1;
        assert_ne!(
            approval_digest(&first).unwrap(),
            approval_digest(&tampered).unwrap()
        );
    }

    #[test]
    fn corrupt_or_ambiguous_journal_is_a_recovery_blocker() {
        let base = std::env::temp_dir().join(format!(
            "pm15-journal-{}",
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let operation = base.join(NAMESPACE).join("pm15-batch-uninstall-a-0");
        fs::create_dir_all(&operation).expect("journal fixture");
        fs::write(operation.join(JOURNAL_NAME), b"not-json\n").expect("corrupt journal");
        assert!(has_unfinished_batch_uninstall(&base).is_err());
        fs::remove_dir_all(base).expect("cleanup journal fixture");
    }

    #[test]
    fn history_rejects_committed_partial_and_accepts_rollback() {
        let prepared = record(2, "prepared");
        let mut approval = prepared.clone();
        approval.phase = "approval-consumed".into();
        let mut backup = approval.clone();
        backup.phase = "backup-verified".into();
        backup.targets.iter_mut().for_each(|target| {
            target.backup_identity = Some(identity(100));
        });
        let mut deleting_zero = backup.clone();
        deleting_zero.phase = "deleting-0".into();
        let mut deleted_zero = deleting_zero.clone();
        deleted_zero.phase = "deleted-0".into();
        deleted_zero.targets[0].deleted = true;
        let mut deleting_one = deleted_zero.clone();
        deleting_one.phase = "deleting-1".into();
        let mut deleted_one = deleting_one.clone();
        deleted_one.phase = "deleted-1".into();
        deleted_one.targets[1].deleted = true;
        let mut committed = deleted_one.clone();
        committed.phase = "committed".into();
        assert!(valid_history(&[
            prepared,
            approval,
            backup,
            deleting_zero,
            deleted_zero,
            deleting_one,
            deleted_one,
            committed,
        ]));
        let mut rolled_back = record(2, "prepared");
        rolled_back.phase = "rolled-back".into();
        assert!(valid_history(&[record(2, "prepared"), rolled_back]));
    }

    #[cfg(windows)]
    fn synthetic_fixture() -> (PathBuf, PathBuf, UninstallRecord) {
        let base = std::env::temp_dir().join(format!("pm15-ac7-{}", next_operation_id()));
        let root = base.join("target");
        let paks_path = root.join("Pal").join("Content").join("Paks");
        let state = base.join("state");
        fs::create_dir_all(&paks_path).expect("synthetic paks");
        fs::create_dir_all(&state).expect("synthetic state");
        let names = ["A.pak", "B.pak"];
        for (index, name) in names.iter().enumerate() {
            fs::write(paks_path.join(name), format!("pm15-{index}")).expect("synthetic target");
        }
        let (root_handle, root_identity) =
            transaction::open_verified_directory(&root).expect("root");
        let (paks_handle, paks_identity) =
            transaction::open_verified_directory(&paks_path).expect("paks");
        let state_identity = transaction::identity_string(
            &transaction::open_verified_directory(&state)
                .expect("state")
                .1,
        );
        let mut targets = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let path = paks_path.join(name);
            let (mut file, identity) = transaction::open_verified_regular(&path).expect("target");
            let size = file.metadata().expect("metadata").len();
            let digest = digest_hex(&transaction::digest_handle(&mut file).expect("digest"));
            targets.push(UninstallTarget {
                provenance_ref: format!("pm12-install-{index}"),
                provenance_source: "pm12a".into(),
                target_ref: format!(r"Pal\Content\Paks\{name}"),
                target_identity: transaction::identity_string(&identity),
                target_size: size,
                target_sha256: digest,
                backup_identity: None,
                deleted: false,
                restored: false,
            });
        }
        let record = UninstallRecord {
            version: VERSION.into(),
            operation_id: "pm15-batch-uninstall-a-0".into(),
            state_identity,
            candidate_root: root.to_string_lossy().into_owned(),
            root_identity: transaction::identity_string(&root_identity),
            paks_identity: transaction::identity_string(&paks_identity),
            targets,
            phase: "prepared".into(),
        };
        let operation = state.join(NAMESPACE).join(&record.operation_id);
        fs::create_dir_all(&operation).expect("operation");
        append_record(&operation, &record, true).expect("journal");
        let _ = (root_handle, paks_handle);
        (base, paks_path, record)
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_two_target_execute_deletes_only_committed_provenance_targets() {
        let (base, paks, record) = synthetic_fixture();
        let operation = base
            .join("state")
            .join(NAMESPACE)
            .join(&record.operation_id);
        let result = execute_windows(&operation, record).expect("execute");
        assert_eq!(result.status, "committed", "{:?}", result.blockers);
        assert_eq!(result.deleted_count, 2);
        assert!(!paks.join("A.pak").exists());
        assert!(!paks.join("B.pak").exists());
        fs::remove_dir_all(base).expect("cleanup synthetic fixture");
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_restore_collision_never_overwrites_foreign_target() {
        let (base, paks, mut record) = synthetic_fixture();
        let operation = base
            .join("state")
            .join(NAMESPACE)
            .join(&record.operation_id);
        let backup_dir = operation.join("backup");
        fs::create_dir(&backup_dir).expect("backup dir");
        fs::copy(paks.join("A.pak"), backup_dir.join("0.bin")).expect("backup");
        let backup = transaction::open_verified_regular(&backup_dir.join("0.bin"))
            .expect("backup handle")
            .0;
        record.targets[0].backup_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&backup).expect("backup identity"),
        ));
        record.targets[0].deleted = true;
        let paks_handle = transaction::open_verified_directory(&paks)
            .expect("paks handle")
            .0;
        fs::write(paks.join("A.pak"), b"foreign").expect("foreign replacement");
        drop(backup);
        let result = restore_one(&operation, &record, &paks_handle, 0);
        assert_eq!(result, Err("RESTORE_COLLISION".into()));
        assert_eq!(
            fs::read(paks.join("A.pak")).expect("foreign content"),
            b"foreign"
        );
        drop(paks_handle);
        fs::remove_dir_all(base).expect("cleanup collision fixture");
    }
}
