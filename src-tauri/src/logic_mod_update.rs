//! PM-36: update one exact PM-33-managed LogicMod PAK component.
//!
//! This operation preserves the component's logical filename and current
//! enabled/disabled slot. It owns a durable update journal and uses the shared
//! NTFS identity, copy, delete, and no-replace publication primitives.

use crate::logic_mod_install::{self, CommittedLogicModInstall};
use crate::manual_pak_write::{transaction_state_directory, ManualPakWriteState};
use crate::transaction;
use serde::{Deserialize, Serialize};
use std::fs;
use std::fs::File;
#[cfg(not(windows))]
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Runtime, State};

const UPDATE_DIRECTORY: &str = "logic-mod-update-v1";
const JOURNAL_NAME: &str = "journal.jsonl";
const LOGICMODS_PREFIX: &str = r"Pal\Content\Paks\LogicMods\";
const MAX_JOURNAL_BYTES: u64 = 256 * 1024;
const MAX_UPDATE_OPERATIONS: usize = 16;
static UPDATE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareLogicModUpdateRequest {
    pub candidate_root: String,
    pub selected_item_id: String,
    pub source_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareLogicModUpdateRecoveryRequest {
    pub candidate_root: String,
    pub operation_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct DiscoverLogicModUpdateRecoveryRequest {
    pub candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteLogicModUpdateRequest {
    pub operation_id: String,
    pub approved: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LogicModUpdateResponse {
    pub status: String,
    pub action_kind: &'static str,
    pub operation_id: Option<String>,
    pub install_operation_id: Option<String>,
    pub current_ref: Option<String>,
    pub logical_destination_ref: Option<String>,
    pub current_state: Option<&'static str>,
    pub current_identity: Option<String>,
    pub current_size: Option<u64>,
    pub current_sha256: Option<String>,
    pub source_ref: Option<String>,
    pub source_identity: Option<String>,
    pub source_size: Option<u64>,
    pub source_sha256: Option<String>,
    pub backup_planned: bool,
    pub managed_authority: &'static str,
    pub approval_required: bool,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingLogicModUpdate {
    pub(crate) operation_id: String,
    pub(crate) state_directory: PathBuf,
    pub(crate) recovery: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UpdateRecord {
    version: String,
    operation_id: String,
    candidate_root: String,
    install_operation_id: String,
    prior_update_operation_id: Option<String>,
    logical_destination_ref: String,
    target_ref: String,
    root_identity: String,
    logicmods_identity: String,
    target_identity: String,
    target_size: u64,
    target_sha256: String,
    source_path: String,
    source_identity: String,
    source_size: u64,
    source_sha256: String,
    backup_root_identity: String,
    backup_identity: Option<String>,
    staging_identity: Option<String>,
    published_identity: Option<String>,
    restore_staging_identity: Option<String>,
    restored_identity: Option<String>,
    phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FreshFile {
    root_identity: String,
    logicmods_identity: String,
    file_identity: String,
    size: u64,
    sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ManagedLogicModProvenance {
    pub(crate) install: CommittedLogicModInstall,
    pub(crate) current_update_operation_id: Option<String>,
}

fn response(
    status: &str,
    record: Option<&UpdateRecord>,
    approval_required: bool,
    blockers: Vec<String>,
) -> LogicModUpdateResponse {
    LogicModUpdateResponse {
        status: status.into(),
        action_kind: "single-managed-logic-mod-update",
        operation_id: record.map(|value| value.operation_id.clone()),
        install_operation_id: record.map(|value| value.install_operation_id.clone()),
        current_ref: record.map(|value| value.target_ref.clone()),
        logical_destination_ref: record.map(|value| value.logical_destination_ref.clone()),
        current_state: record.map(|value| current_state(&value.target_ref)),
        current_identity: record.map(|value| {
            value
                .restored_identity
                .clone()
                .unwrap_or_else(|| value.target_identity.clone())
        }),
        current_size: record.map(|value| value.target_size),
        current_sha256: record.map(|value| value.target_sha256.clone()),
        source_ref: record.map(|value| value.source_path.clone()),
        source_identity: record.map(|value| value.source_identity.clone()),
        source_size: record.map(|value| value.source_size),
        source_sha256: record.map(|value| value.source_sha256.clone()),
        backup_planned: record.is_some(),
        managed_authority: if record.is_some() {
            "PalGuard-managed exact provenance"
        } else {
            "not granted"
        },
        approval_required,
        blockers,
    }
}

fn valid_text(value: &str, maximum: usize) -> bool {
    !value.is_empty() && value.len() <= maximum && !value.contains('\0')
}

fn valid_operation_id(value: &str) -> bool {
    valid_text(value, 96)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn next_operation_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let counter = UPDATE_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm36-logic-mod-update-{timestamp:x}-{counter:x}")
}

fn digest_hex(digest: &[u8; 32]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn parse_digest(value: &str) -> Result<[u8; 32], String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut output = [0u8; 32];
    for (index, chunk) in value.as_bytes().chunks_exact(2).enumerate() {
        output[index] = u8::from_str_radix(std::str::from_utf8(chunk).unwrap_or(""), 16)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    }
    Ok(output)
}

fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

fn valid_drive_locator(value: &str, require_file: bool) -> bool {
    if !valid_text(value, 32_768) {
        return false;
    }
    let bytes = value.as_bytes();
    if bytes.len() < 3
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1] != b':'
        || !matches!(bytes[2], b'\\' | b'/')
        || value[3..].contains(':')
    {
        return false;
    }
    let tail = &value[3..];
    if tail.is_empty() {
        return !require_file;
    }
    if tail.ends_with(['\\', '/'])
        || tail.split(['\\', '/']).any(|part| {
            part.is_empty()
                || part == "."
                || part == ".."
                || part
                    .chars()
                    .any(|character| matches!(character, '*' | '?' | '"' | '<' | '>' | '|'))
        })
    {
        return false;
    }
    true
}

fn source_leaf(path: &str) -> Option<&str> {
    path.rsplit(['\\', '/'])
        .next()
        .filter(|leaf| !leaf.is_empty())
}

fn valid_pak_leaf(leaf: &str, allow_disabled: bool) -> bool {
    if leaf.is_empty() || leaf.len() > 240 || leaf.contains(['\\', '/', ':']) {
        return false;
    }
    let lower = leaf.to_ascii_lowercase();
    if allow_disabled && lower.ends_with(".pak.disabled") {
        let pak = &lower[..lower.len() - ".disabled".len()];
        return pak.ends_with(".pak") && !pak[..pak.len() - ".pak".len()].ends_with(".disabled");
    }
    lower.ends_with(".pak") && !lower.ends_with(".pak.disabled")
}

fn logical_leaf(leaf: &str) -> Result<&str, String> {
    if leaf.to_ascii_lowercase().ends_with(".pak.disabled") {
        Ok(&leaf[..leaf.len() - ".disabled".len()])
    } else if leaf.to_ascii_lowercase().ends_with(".pak") {
        Ok(leaf)
    } else {
        Err("UNSUPPORTED_CURRENT_STATE".into())
    }
}

fn logical_destination_ref(target_ref: &str) -> Result<String, String> {
    let leaf = target_ref
        .strip_prefix(LOGICMODS_PREFIX)
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    if !valid_pak_leaf(leaf, true) {
        return Err("UNSUPPORTED_CURRENT_STATE".into());
    }
    Ok(format!("{LOGICMODS_PREFIX}{}", logical_leaf(leaf)?))
}

fn current_state(target_ref: &str) -> &'static str {
    if target_ref.to_ascii_lowercase().ends_with(".pak.disabled") {
        "disabled"
    } else {
        "enabled"
    }
}

fn state_path(rename_state: &Path) -> PathBuf {
    rename_state.join(UPDATE_DIRECTORY)
}

fn ensure_state_directory(rename_state: &Path) -> Result<PathBuf, String> {
    let namespace = state_path(rename_state);
    match fs::symlink_metadata(&namespace) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(namespace),
        Ok(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&namespace).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
            let metadata = fs::symlink_metadata(&namespace)
                .map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
            if !metadata.is_dir() || metadata_is_reparse(&metadata) {
                return Err("TRANSACTION_STATE_UNSAFE".into());
            }
            Ok(namespace)
        }
        Err(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
    }
}

fn operation_directory(namespace: &Path, operation_id: &str) -> Result<PathBuf, String> {
    if !valid_operation_id(operation_id) {
        return Err("INVALID_OPERATION_ID".into());
    }
    Ok(namespace.join(operation_id))
}

fn create_operation_directory(namespace: &Path, operation_id: &str) -> Result<PathBuf, String> {
    let directory = operation_directory(namespace, operation_id)?;
    match fs::symlink_metadata(&directory) {
        Ok(_) => return Err("TRANSACTION_ALREADY_EXISTS".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err("TRANSACTION_STATE_UNSAFE".into()),
    }
    fs::create_dir(&directory).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
    let metadata = fs::symlink_metadata(&directory).map_err(|_| "TRANSACTION_STATE_UNSAFE")?;
    if metadata_is_reparse(&metadata) || !metadata.is_dir() {
        return Err("TRANSACTION_STATE_UNSAFE".into());
    }
    Ok(directory)
}

fn append_record(directory: &Path, record: &UpdateRecord, create: bool) -> Result<(), String> {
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
        } else {
            options.create(false);
        }
        options
            .open(directory.join(JOURNAL_NAME))
            .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?
    };
    if file
        .metadata()
        .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?
        .len()
        + bytes.len() as u64
        + 1
        > MAX_JOURNAL_BYTES
    {
        return Err("JOURNAL_LIMIT".into());
    }
    file.write_all(&bytes)
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.sync_all())
        .map_err(|_| "JOURNAL_WRITE_FAILED".into())
}

fn read_records(directory: &Path) -> Result<Vec<UpdateRecord>, String> {
    #[cfg(windows)]
    let mut file = {
        let (parent, _) = transaction::open_verified_directory(directory)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        transaction::open_relative_regular(&parent, JOURNAL_NAME, false, false)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?
    };
    #[cfg(not(windows))]
    let mut file =
        File::open(directory.join(JOURNAL_NAME)).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let metadata = file
        .metadata()
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if !metadata.is_file() || metadata_is_reparse(&metadata) || metadata.len() > MAX_JOURNAL_BYTES {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let records = bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            let record: UpdateRecord =
                serde_json::from_slice(line).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
            if !valid_record_shape(&record) {
                return Err("RECOVERY_REQUIRED".into());
            }
            Ok(record)
        })
        .collect::<Result<Vec<_>, String>>()?;
    if records.is_empty() {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(records)
}

fn valid_root_locator(value: &str) -> bool {
    valid_drive_locator(value, false)
}

fn valid_source_path(value: &str) -> bool {
    valid_drive_locator(value, true)
        && source_leaf(value).is_some_and(|leaf| valid_pak_leaf(leaf, false))
}

fn valid_target_ref(value: &str) -> bool {
    value
        .strip_prefix(LOGICMODS_PREFIX)
        .is_some_and(|leaf| valid_pak_leaf(leaf, true))
}

fn valid_record_shape(record: &UpdateRecord) -> bool {
    record.version == "palguard.logic-mod-update.v1"
        && valid_operation_id(&record.operation_id)
        && valid_operation_id(&record.install_operation_id)
        && record
            .prior_update_operation_id
            .as_deref()
            .is_none_or(valid_operation_id)
        && valid_root_locator(&record.candidate_root)
        && valid_target_ref(&record.target_ref)
        && logical_destination_ref(&record.target_ref).as_deref()
            == Ok(record.logical_destination_ref.as_str())
        && valid_source_path(&record.source_path)
        && source_leaf(&record.source_path).is_some_and(|leaf| {
            logical_leaf(leaf).is_ok_and(|name| {
                name.eq_ignore_ascii_case(
                    record
                        .logical_destination_ref
                        .strip_prefix(LOGICMODS_PREFIX)
                        .unwrap_or_default(),
                )
            })
        })
        && valid_text(&record.root_identity, 512)
        && valid_text(&record.logicmods_identity, 512)
        && valid_text(&record.target_identity, 512)
        && valid_text(&record.source_identity, 512)
        && valid_text(&record.backup_root_identity, 512)
        && transaction::identity_from_string(&record.root_identity).is_ok()
        && transaction::identity_from_string(&record.logicmods_identity).is_ok()
        && transaction::identity_from_string(&record.target_identity).is_ok()
        && transaction::identity_from_string(&record.source_identity).is_ok()
        && transaction::identity_from_string(&record.backup_root_identity).is_ok()
        && record.target_size > 0
        && record.source_size > 0
        && parse_digest(&record.target_sha256).is_ok()
        && parse_digest(&record.source_sha256).is_ok()
        && record
            .backup_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && record
            .staging_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && record
            .published_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && record
            .restore_staging_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && record
            .restored_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && matches!(
            record.phase.as_str(),
            "prepared"
                | "approval-consumed"
                | "backup-verified"
                | "staged-verified"
                | "replace-intent"
                | "old-removed"
                | "new-published"
                | "old-hold-deleted"
                | "rollback-started"
                | "restore-staged"
                | "recovery-required"
                | "committed"
                | "rolled-back"
        )
}

fn immutable_fields_match(first: &UpdateRecord, current: &UpdateRecord) -> bool {
    first.version == current.version
        && first.operation_id == current.operation_id
        && first.candidate_root == current.candidate_root
        && first.install_operation_id == current.install_operation_id
        && first.prior_update_operation_id == current.prior_update_operation_id
        && first.logical_destination_ref == current.logical_destination_ref
        && first.target_ref == current.target_ref
        && first.root_identity == current.root_identity
        && first.logicmods_identity == current.logicmods_identity
        && first.target_identity == current.target_identity
        && first.target_size == current.target_size
        && first.target_sha256 == current.target_sha256
        && first.source_path == current.source_path
        && first.source_identity == current.source_identity
        && first.source_size == current.source_size
        && first.source_sha256 == current.source_sha256
        && first.backup_root_identity == current.backup_root_identity
}

fn valid_transition(previous: &str, next: &str) -> bool {
    matches!(
        (previous, next),
        ("prepared", "approval-consumed" | "rolled-back")
            | ("approval-consumed", "backup-verified" | "rolled-back")
            | (
                "backup-verified",
                "staged-verified" | "recovery-required" | "rolled-back"
            )
            | (
                "staged-verified",
                "replace-intent" | "recovery-required" | "rolled-back"
            )
            | (
                "replace-intent",
                "old-removed" | "rollback-started" | "recovery-required" | "rolled-back"
            )
            | (
                "old-removed",
                "new-published" | "rollback-started" | "recovery-required" | "rolled-back"
            )
            | (
                "new-published",
                "old-hold-deleted" | "rollback-started" | "recovery-required"
            )
            | (
                "old-hold-deleted",
                "committed" | "rollback-started" | "recovery-required"
            )
            | (
                "rollback-started",
                "restore-staged" | "rolled-back" | "recovery-required"
            )
            | ("restore-staged", "rolled-back" | "recovery-required")
            | (
                "recovery-required",
                "restore-staged" | "rollback-started" | "rolled-back" | "recovery-required"
            )
    )
}

fn valid_history(records: &[UpdateRecord]) -> bool {
    let Some(first) = records.first() else {
        return false;
    };
    if first.phase != "prepared"
        || records
            .iter()
            .any(|record| !valid_record_shape(record) || !immutable_fields_match(first, record))
    {
        return false;
    }
    let mut backup_identity: Option<&str> = None;
    let mut staging_identity: Option<&str> = None;
    let mut published_identity: Option<&str> = None;
    let mut restore_staging_identity: Option<&str> = None;
    for (index, record) in records.iter().enumerate() {
        if index > 0 && !valid_transition(&records[index - 1].phase, &record.phase) {
            return false;
        }
        if matches!(record.phase.as_str(), "prepared" | "approval-consumed")
            && (record.backup_identity.is_some()
                || record.staging_identity.is_some()
                || record.published_identity.is_some()
                || record.restore_staging_identity.is_some()
                || record.restored_identity.is_some())
        {
            return false;
        }
        let prior_has_backup = records[..=index]
            .iter()
            .any(|entry| entry.backup_identity.is_some());
        if matches!(
            record.phase.as_str(),
            "backup-verified"
                | "staged-verified"
                | "replace-intent"
                | "old-removed"
                | "new-published"
                | "old-hold-deleted"
                | "rollback-started"
                | "recovery-required"
                | "committed"
        ) && record.backup_identity.is_none()
        {
            return false;
        }
        if matches!(
            record.phase.as_str(),
            "staged-verified"
                | "replace-intent"
                | "old-removed"
                | "new-published"
                | "old-hold-deleted"
                | "rollback-started"
                | "committed"
        ) && record.staging_identity.is_none()
        {
            return false;
        }
        if matches!(
            record.phase.as_str(),
            "new-published" | "old-hold-deleted" | "committed"
        ) && record.published_identity.is_none()
        {
            return false;
        }
        if record.phase == "rolled-back" && record.restored_identity.is_some() && !prior_has_backup
        {
            return false;
        }
        if record.phase == "recovery-required" && record.restored_identity.is_some() {
            return false;
        }
        if record.phase == "restore-staged" && record.restore_staging_identity.is_none() {
            return false;
        }
        if record.restored_identity.is_some() && record.phase != "rolled-back" {
            return false;
        }
        if let Some(current) = record.backup_identity.as_deref() {
            if backup_identity.is_some_and(|previous| previous != current) {
                return false;
            }
            backup_identity = Some(current);
        }
        if let Some(current) = record.staging_identity.as_deref() {
            if staging_identity.is_some_and(|previous| previous != current) {
                return false;
            }
            staging_identity = Some(current);
        }
        if let Some(current) = record.published_identity.as_deref() {
            if published_identity.is_some_and(|previous| previous != current) {
                return false;
            }
            published_identity = Some(current);
        }
        if let Some(current) = record.restore_staging_identity.as_deref() {
            if restore_staging_identity.is_some_and(|previous| previous != current) {
                return false;
            }
            restore_staging_identity = Some(current);
        }
    }
    let _ = (
        staging_identity,
        published_identity,
        restore_staging_identity,
    );
    let last = records.last().expect("non-empty update history");
    last.phase != "committed" || records.iter().any(|record| record.phase == "new-published")
}

fn record_directory_matches(directory: &Path, record: &UpdateRecord) -> bool {
    directory.file_name().and_then(|name| name.to_str()) == Some(&record.operation_id)
}

fn current_record(directory: &Path) -> Result<UpdateRecord, String> {
    let records = read_records(directory)?;
    let record = records
        .last()
        .cloned()
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    if !valid_history(&records) || !record_directory_matches(directory, &record) {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(record)
}

fn mark_phase(directory: &Path, record: &mut UpdateRecord, phase: &str) -> Result<(), String> {
    let mut next = record.clone();
    next.phase = phase.into();
    let mut history = read_records(directory)?;
    history.push(next.clone());
    if !valid_history(&history) {
        return Err("INVALID_PHASE_TRANSITION".into());
    }
    append_record(directory, &next, false)?;
    *record = next;
    Ok(())
}

fn committed_update_records(rename_state: &Path) -> Result<Vec<UpdateRecord>, String> {
    let namespace = state_path(rename_state);
    let metadata = match fs::symlink_metadata(&namespace) {
        Ok(value) => value,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err("PROVENANCE_DISCOVERY_BLOCKED".into()),
    };
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
    }
    let mut committed = Vec::new();
    for (index, entry) in fs::read_dir(&namespace)
        .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?
        .enumerate()
    {
        if index >= MAX_UPDATE_OPERATIONS {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let entry = entry.map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        let child_metadata = fs::symlink_metadata(entry.path())
            .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        if !child_metadata.is_dir() || metadata_is_reparse(&child_metadata) {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let records =
            read_records(&entry.path()).map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        let operation_id = entry
            .file_name()
            .into_string()
            .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        let Some(last) = records.last() else {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        };
        if !valid_history(&records)
            || operation_id != last.operation_id
            || !record_directory_matches(&entry.path(), last)
        {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        match last.phase.as_str() {
            "committed" | "rolled-back" => committed.push(last.clone()),
            _ => return Err("RECOVERY_REQUIRED".into()),
        }
    }
    Ok(committed)
}

/// Return each valid PM-33 install with its latest committed PM-36 identity.
/// A filename or old PM-33 identity alone never grants current authority.
pub(crate) fn committed_managed_logic_mod_installs(
    rename_state: &Path,
) -> Result<Vec<ManagedLogicModProvenance>, String> {
    let base = logic_mod_install::committed_logic_mod_installs(rename_state)
        .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
    let mut managed = base
        .into_iter()
        .map(|install| ManagedLogicModProvenance {
            install,
            current_update_operation_id: None,
        })
        .collect::<Vec<_>>();
    let mut pending = committed_update_records(rename_state)?;
    while !pending.is_empty() {
        let mut ready = Vec::new();
        for (index, update) in pending.iter().enumerate() {
            let matches = managed
                .iter()
                .enumerate()
                .filter(|(_, value)| value.install.operation_id == update.install_operation_id)
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
            }
            let (managed_index, current) = matches[0];
            if update.prior_update_operation_id.as_deref()
                == current.current_update_operation_id.as_deref()
            {
                ready.push((index, managed_index));
            }
        }
        if ready.is_empty() {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        for (position, (_, managed_index)) in ready.iter().enumerate() {
            if ready[position + 1..]
                .iter()
                .any(|(_, other_index)| other_index == managed_index)
            {
                return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
            }
        }
        let (pending_index, managed_index) = ready[0];
        let update = pending.swap_remove(pending_index);
        let current = &mut managed[managed_index];
        let install = &mut current.install;
        if update.candidate_root != install.candidate_root
            || update.root_identity != install.root_identity
            || update.logicmods_identity != install.logicmods_identity
            || update.logical_destination_ref != install.destination_ref
            || update.target_identity != install.published_identity
            || update.target_size != install.source_size
            || !update
                .target_sha256
                .eq_ignore_ascii_case(&install.source_sha256)
        {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        if update.phase == "committed" {
            install.published_identity = update
                .published_identity
                .clone()
                .ok_or_else(|| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
            install.source_size = update.source_size;
            install.source_sha256 = update.source_sha256;
        } else {
            install.published_identity = update
                .restored_identity
                .clone()
                .unwrap_or_else(|| update.target_identity.clone());
            install.source_size = update.target_size;
            install.source_sha256 = update.target_sha256.clone();
        }
        current.current_update_operation_id = Some(update.operation_id);
    }
    Ok(managed)
}

fn valid_operation_namespace(namespace: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(namespace).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("RECOVERY_REQUIRED".into());
    }
    for (index, entry) in fs::read_dir(namespace)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?
        .enumerate()
    {
        if index >= MAX_UPDATE_OPERATIONS {
            return Err("RECOVERY_REQUIRED".into());
        }
        let entry = entry.map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        let child_metadata =
            fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        if !child_metadata.is_dir() || metadata_is_reparse(&child_metadata) {
            return Err("RECOVERY_REQUIRED".into());
        }
        let record = current_record(&entry.path())?;
        if !record_directory_matches(&entry.path(), &record) {
            return Err("RECOVERY_REQUIRED".into());
        }
    }
    Ok(())
}

fn discover_recovery(namespace: &Path) -> Result<Option<UpdateRecord>, String> {
    let metadata = match fs::symlink_metadata(namespace) {
        Ok(value) => value,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("RECOVERY_REQUIRED".into()),
    };
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut found = None;
    for (index, entry) in fs::read_dir(namespace)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?
        .enumerate()
    {
        if index >= MAX_UPDATE_OPERATIONS {
            return Err("RECOVERY_REQUIRED".into());
        }
        let entry = entry.map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        let metadata =
            fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        if !metadata.is_dir() || metadata_is_reparse(&metadata) {
            return Err("RECOVERY_REQUIRED".into());
        }
        let record = current_record(&entry.path())?;
        if !matches!(record.phase.as_str(), "committed" | "rolled-back") {
            if found.replace(record).is_some() {
                return Err("RECOVERY_REQUIRED".into());
            }
        }
    }
    Ok(found)
}

pub(crate) fn has_unfinished_logic_mod_update(rename_state: &Path) -> Result<bool, String> {
    let namespace = state_path(rename_state);
    if !namespace.exists() {
        return match fs::symlink_metadata(&namespace) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            _ => Err("RECOVERY_REQUIRED".into()),
        };
    }
    Ok(discover_recovery(&namespace)?.is_some())
}

fn source_item_ref(item: &crate::inventory::InventoryItem) -> Result<String, String> {
    if !item.technology_candidate.eq_ignore_ascii_case("logic-mod")
        || item.kind.eq_ignore_ascii_case("directory")
    {
        return Err("SELECTED_ITEM_NOT_LOGIC_MOD_PAK_COMPONENT".into());
    }
    let reference = item.relative_path.replace('/', "\\");
    let leaf = reference
        .strip_prefix(LOGICMODS_PREFIX)
        .filter(|value| !value.is_empty() && !value.contains(['\\', '/', ':']))
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    if !valid_pak_leaf(leaf, true) {
        return Err("UNSUPPORTED_CURRENT_STATE".into());
    }
    if item.id != format!("logic-mod:{}", reference.to_ascii_lowercase()) {
        return Err("SELECTED_ITEM_ID_MISMATCH".into());
    }
    Ok(reference)
}

fn resolve_inventory_item(
    candidate_root: &str,
    selected_item_id: &str,
) -> Result<crate::inventory::InventoryItem, String> {
    let scan = crate::scan_steam_client(crate::ScanRequest {
        candidate_root: candidate_root.into(),
    })?;
    if !scan.complete || !scan.inventory.complete {
        return Err("DETECTOR_INCOMPLETE".into());
    }
    let detector = scan
        .inventory
        .detectors
        .iter()
        .find(|value| value.detector == "logicMods")
        .ok_or_else(|| "DETECTOR_INCOMPLETE".to_string())?;
    if detector.status != crate::inventory::DetectorStatus::Complete {
        return Err("DETECTOR_INCOMPLETE".into());
    }
    let mut matches = scan
        .inventory
        .items
        .into_iter()
        .filter(|item| item.id == selected_item_id);
    let selected = matches
        .next()
        .ok_or_else(|| "SELECTED_ITEM_NOT_FOUND".to_string())?;
    if matches.next().is_some() {
        return Err("SELECTED_ITEM_AMBIGUOUS".into());
    }
    source_item_ref(&selected)?;
    Ok(selected)
}

fn verify_logicmods_children(directory: &Path) -> Result<(), String> {
    for entry in fs::read_dir(directory).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")? {
        let entry = entry.map_err(|_| "LOGICMODS_CHILD_UNSAFE")?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(|_| "LOGICMODS_CHILD_UNSAFE")?;
        if metadata_is_reparse(&metadata) {
            return Err("LOGICMODS_REPARSE_CHILD".into());
        }
        if metadata.is_file() {
            transaction::open_verified_regular(&entry.path())
                .map_err(|_| "LOGICMODS_CHILD_IDENTITY_UNVERIFIED")?;
        } else if metadata.is_dir() {
            transaction::open_verified_directory(&entry.path())
                .map_err(|_| "LOGICMODS_CHILD_IDENTITY_UNVERIFIED")?;
        } else {
            return Err("LOGICMODS_CHILD_UNSAFE".into());
        }
    }
    Ok(())
}

fn ensure_exact_slot(root: &Path, target_ref: &str) -> Result<(), String> {
    let leaf = target_ref
        .strip_prefix(LOGICMODS_PREFIX)
        .filter(|value| valid_pak_leaf(value, true))
        .ok_or_else(|| "UNSUPPORTED_CURRENT_STATE".to_string())?;
    let logical = logical_leaf(leaf)?;
    let disabled = format!("{logical}.disabled");
    let directory = root
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join("LogicMods");
    let mut found = Vec::new();
    for entry in fs::read_dir(&directory).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")? {
        let entry = entry.map_err(|_| "LOGICMODS_CHILD_UNSAFE")?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "LOGICMODS_CHILD_UNSAFE".to_string())?;
        if name.eq_ignore_ascii_case(logical) || name.eq_ignore_ascii_case(&disabled) {
            found.push(name);
        }
    }
    if found.len() != 1 || !found[0].eq_ignore_ascii_case(leaf) {
        return Err("LOGIC_MOD_TWIN_COLLISION".into());
    }
    Ok(())
}

fn capture_current(root: &Path, target_ref: &str) -> Result<FreshFile, String> {
    let leaf = target_ref
        .strip_prefix(LOGICMODS_PREFIX)
        .filter(|value| valid_pak_leaf(value, true))
        .ok_or_else(|| "UNSUPPORTED_CURRENT_STATE".to_string())?;
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods = paks.join("LogicMods");
    let target_path = logicmods.join(leaf);
    let _boundary = transaction::lock_directories(&[root, &pal, &content, &paks, &logicmods])?;
    let (_, root_identity) = transaction::open_verified_directory(root)?;
    transaction::open_verified_directory(&pal).map_err(|_| "ROOT_IDENTITY_UNVERIFIED")?;
    transaction::open_verified_directory(&content).map_err(|_| "ROOT_IDENTITY_UNVERIFIED")?;
    transaction::open_verified_directory(&paks).map_err(|_| "ROOT_IDENTITY_UNVERIFIED")?;
    let (_, logicmods_identity) = transaction::open_verified_directory(&logicmods)
        .map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")?;
    let (mut file, file_identity) = transaction::open_verified_regular(&target_path)
        .map_err(|_| "CURRENT_IDENTITY_UNVERIFIED")?;
    let before = file.metadata().map_err(|_| "CURRENT_IDENTITY_UNVERIFIED")?;
    if before.len() == 0 {
        return Err("CURRENT_SIZE_MISMATCH".into());
    }
    let digest = transaction::digest_handle(&mut file).map_err(|_| "CURRENT_DIGEST_UNVERIFIED")?;
    if file
        .metadata()
        .map_err(|_| "CURRENT_IDENTITY_UNVERIFIED")?
        .len()
        != before.len()
    {
        return Err("CURRENT_SIZE_MISMATCH".into());
    }
    verify_logicmods_children(&logicmods)?;
    ensure_exact_slot(root, target_ref)?;
    Ok(FreshFile {
        root_identity: transaction::identity_string(&root_identity),
        logicmods_identity: transaction::identity_string(&logicmods_identity),
        file_identity: transaction::identity_string(&file_identity),
        size: before.len(),
        sha256: digest_hex(&digest),
    })
}

fn capture_source(root: &Path, source_path: &Path) -> Result<FreshFile, String> {
    if !root.is_absolute()
        || !source_path.is_absolute()
        || root.components().any(|component| {
            matches!(
                component,
                std::path::Component::CurDir | std::path::Component::ParentDir
            )
        })
        || source_path.components().any(|component| {
            matches!(
                component,
                std::path::Component::CurDir | std::path::Component::ParentDir
            )
        })
    {
        return Err("INVALID_REQUEST".into());
    }
    let parent = source_path
        .parent()
        .ok_or_else(|| "SOURCE_ANCESTRY_UNSAFE".to_string())?;
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods = paks.join("LogicMods");
    let _boundary =
        transaction::lock_directories(&[root, &pal, &content, &paks, &logicmods, parent])?;
    let (_, root_identity) = transaction::open_verified_directory(root)?;
    transaction::open_verified_directory(&pal).map_err(|_| "ROOT_IDENTITY_UNVERIFIED")?;
    transaction::open_verified_directory(&content).map_err(|_| "ROOT_IDENTITY_UNVERIFIED")?;
    transaction::open_verified_directory(&paks).map_err(|_| "ROOT_IDENTITY_UNVERIFIED")?;
    let (_, logicmods_identity) = transaction::open_verified_directory(&logicmods)
        .map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")?;
    let (mut source, source_identity) = transaction::open_verified_regular(source_path)
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?;
    let metadata = source
        .metadata()
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?;
    if metadata.len() == 0 {
        return Err("SOURCE_EMPTY".into());
    }
    for ancestor in parent.ancestors() {
        let (_, identity) =
            transaction::open_verified_directory(ancestor).map_err(|_| "SOURCE_ANCESTRY_UNSAFE")?;
        if identity == root_identity {
            return Err("SOURCE_INSIDE_TARGET_ROOT".into());
        }
    }
    let digest = transaction::digest_handle(&mut source).map_err(|_| "SOURCE_DIGEST_UNVERIFIED")?;
    if source
        .metadata()
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?
        .len()
        != metadata.len()
    {
        return Err("SOURCE_SIZE_MISMATCH".into());
    }
    verify_logicmods_children(&logicmods)?;
    Ok(FreshFile {
        root_identity: transaction::identity_string(&root_identity),
        logicmods_identity: transaction::identity_string(&logicmods_identity),
        file_identity: transaction::identity_string(&source_identity),
        size: metadata.len(),
        sha256: digest_hex(&digest),
    })
}

fn validate_current_handle(
    record: &UpdateRecord,
    logicmods: &File,
    current: &mut File,
) -> Result<(), String> {
    let directory_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(logicmods)
            .map_err(|_| "LOGICMODS_IDENTITY_MISMATCH".to_string())?,
    );
    if directory_identity != record.logicmods_identity {
        return Err("LOGICMODS_IDENTITY_MISMATCH".into());
    }
    let identity = transaction::identity_string(
        &transaction::query_ntfs_identity(current)
            .map_err(|_| "CURRENT_IDENTITY_MISMATCH".to_string())?,
    );
    if identity != record.target_identity {
        return Err("CURRENT_IDENTITY_MISMATCH".into());
    }
    if current
        .metadata()
        .map_err(|_| "CURRENT_SIZE_MISMATCH")?
        .len()
        != record.target_size
    {
        return Err("CURRENT_SIZE_MISMATCH".into());
    }
    let digest = transaction::digest_handle(current).map_err(|_| "CURRENT_DIGEST_MISMATCH")?;
    if !digest_hex(&digest).eq_ignore_ascii_case(&record.target_sha256) {
        return Err("CURRENT_DIGEST_MISMATCH".into());
    }
    Ok(())
}

fn resolve_managed_provenance(
    rename_state: &Path,
    logical_destination: &str,
    fresh: &FreshFile,
) -> Result<ManagedLogicModProvenance, String> {
    let committed = committed_managed_logic_mod_installs(rename_state)
        .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
    let same_destination = committed
        .into_iter()
        .filter(|value| value.install.destination_ref == logical_destination)
        .collect::<Vec<_>>();
    if same_destination.is_empty() {
        return Err("MANAGED_PROVENANCE_NOT_FOUND".into());
    }
    let same_directories = same_destination
        .into_iter()
        .filter(|value| {
            value.install.root_identity == fresh.root_identity
                && value.install.logicmods_identity == fresh.logicmods_identity
        })
        .collect::<Vec<_>>();
    if same_directories.is_empty() {
        return Err("CURRENT_IDENTITY_MISMATCH".into());
    }
    let same_identity = same_directories
        .into_iter()
        .filter(|value| value.install.published_identity == fresh.file_identity)
        .collect::<Vec<_>>();
    if same_identity.is_empty() {
        return Err("CURRENT_IDENTITY_MISMATCH".into());
    }
    let same_size = same_identity
        .into_iter()
        .filter(|value| value.install.source_size == fresh.size)
        .collect::<Vec<_>>();
    if same_size.is_empty() {
        return Err("CURRENT_SIZE_MISMATCH".into());
    }
    let same_digest = same_size
        .into_iter()
        .filter(|value| {
            value
                .install
                .source_sha256
                .eq_ignore_ascii_case(&fresh.sha256)
        })
        .collect::<Vec<_>>();
    if same_digest.is_empty() {
        return Err("CURRENT_DIGEST_MISMATCH".into());
    }
    if same_digest.len() != 1 {
        return Err("AMBIGUOUS_MANAGED_TARGET".into());
    }
    Ok(same_digest
        .into_iter()
        .next()
        .expect("one exact provenance"))
}

fn evidence_response(
    status: &str,
    target_ref: Option<&str>,
    logical_destination_ref: Option<&str>,
    current: Option<&FreshFile>,
    source_path: Option<&str>,
    source: Option<&FreshFile>,
    install_operation_id: Option<&str>,
    authority_granted: bool,
    backup_planned: bool,
    blockers: Vec<String>,
) -> LogicModUpdateResponse {
    LogicModUpdateResponse {
        status: status.into(),
        action_kind: "single-managed-logic-mod-update",
        operation_id: None,
        install_operation_id: install_operation_id.map(str::to_owned),
        current_ref: target_ref.map(str::to_owned),
        logical_destination_ref: logical_destination_ref.map(str::to_owned),
        current_state: target_ref.map(current_state),
        current_identity: current.map(|value| value.file_identity.clone()),
        current_size: current.map(|value| value.size),
        current_sha256: current.map(|value| value.sha256.clone()),
        source_ref: source_path.map(str::to_owned),
        source_identity: source.map(|value| value.file_identity.clone()),
        source_size: source.map(|value| value.size),
        source_sha256: source.map(|value| value.sha256.clone()),
        backup_planned,
        managed_authority: if authority_granted {
            "PalGuard-managed exact provenance"
        } else {
            "not granted"
        },
        approval_required: false,
        blockers,
    }
}

fn response_for_record(
    status: &str,
    record: &UpdateRecord,
    approval_required: bool,
    blockers: Vec<String>,
) -> LogicModUpdateResponse {
    response(status, Some(record), approval_required, blockers)
}

fn process_blocker() -> Option<String> {
    #[cfg(test)]
    {
        None
    }
    #[cfg(not(test))]
    {
        crate::manual_pak_write::process_blocker()
    }
}

fn peer_recovery_blocked(rename_state: &Path) -> Result<bool, String> {
    Ok(matches!(
        transaction::discover_real_recovery_for_logic_mod_update(rename_state),
        Ok(Some(_)) | Err(_)
    ) || crate::ue4ss_transaction::has_unfinished_recovery(rename_state)
        || crate::manual_pak_batch::has_unfinished_batch(rename_state)?
        || crate::manual_pak_install::has_unfinished_install(rename_state)?
        || crate::manual_pak_uninstall::has_unfinished_uninstall(rename_state)?
        || crate::manual_pak_batch_install::has_unfinished_batch_install(rename_state)?
        || crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(rename_state)?
        || logic_mod_install::has_unfinished_logic_mod_install(rename_state)?
        || crate::logic_mod_toggle::has_unfinished_logic_mod_toggle(rename_state)?
        || crate::logic_mod_uninstall::has_unfinished_logic_mod_uninstall(rename_state)?)
}

fn path_state(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata_is_reparse(&metadata) => Err("PATH_REPARSE_REJECTED".into()),
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err("PATH_IDENTITY_UNVERIFIED".into()),
    }
}

fn expected_staging_name(record: &UpdateRecord) -> String {
    format!(".palguard-{}.staging", record.operation_id)
}

fn expected_old_hold_name(record: &UpdateRecord) -> String {
    format!(".palguard-{}.old", record.operation_id)
}

fn record_leaf(record: &UpdateRecord) -> Result<&str, String> {
    record
        .target_ref
        .strip_prefix(LOGICMODS_PREFIX)
        .filter(|leaf| valid_pak_leaf(leaf, true))
        .ok_or_else(|| "UNSUPPORTED_CURRENT_STATE".to_string())
}

fn make_record(
    operation_id: String,
    candidate_root: String,
    managed: ManagedLogicModProvenance,
    target_ref: String,
    source_path: String,
    current: FreshFile,
    source: FreshFile,
    backup_root_identity: String,
) -> Result<UpdateRecord, String> {
    let logical_destination_ref = logical_destination_ref(&target_ref)?;
    Ok(UpdateRecord {
        version: "palguard.logic-mod-update.v1".into(),
        operation_id,
        candidate_root,
        install_operation_id: managed.install.operation_id,
        prior_update_operation_id: managed.current_update_operation_id,
        logical_destination_ref,
        target_ref,
        root_identity: current.root_identity,
        logicmods_identity: current.logicmods_identity,
        target_identity: current.file_identity,
        target_size: current.size,
        target_sha256: current.sha256,
        source_path,
        source_identity: source.file_identity,
        source_size: source.size,
        source_sha256: source.sha256,
        backup_root_identity,
        backup_identity: None,
        staging_identity: None,
        published_identity: None,
        restore_staging_identity: None,
        restored_identity: None,
        phase: "prepared".into(),
    })
}

fn recovery_matches_request(record: &UpdateRecord, request: &PrepareLogicModUpdateRequest) -> bool {
    record
        .candidate_root
        .eq_ignore_ascii_case(&request.candidate_root)
        && request.selected_item_id
            == format!("logic-mod:{}", record.target_ref.to_ascii_lowercase())
}

pub(crate) fn prepare_logic_mod_update<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareLogicModUpdateRequest,
) -> Result<LogicModUpdateResponse, String> {
    let rename_state = transaction_state_directory(app)?;
    prepare_logic_mod_update_at_state(state, request, rename_state)
}

fn prepare_logic_mod_update_at_state(
    state: &ManualPakWriteState,
    request: PrepareLogicModUpdateRequest,
    rename_state: PathBuf,
) -> Result<LogicModUpdateResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_root_locator(&request.candidate_root)
        || !valid_text(&request.selected_item_id, 512)
        || !valid_source_path(&request.source_path)
    {
        return Err("INVALID_REQUEST".into());
    }
    if crate::manual_pak_write::has_pending_operation(state)? {
        return Ok(response(
            "blocked",
            None,
            false,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    if let Some(blocker) = process_blocker() {
        return Ok(response("blocked", None, false, vec![blocker]));
    }
    let namespace = state_path(&rename_state);
    if let Some(recovery) = discover_recovery(&namespace)? {
        if !recovery_matches_request(&recovery, &request) {
            return Ok(response_for_record(
                "blocked",
                &recovery,
                false,
                vec!["RECOVERY_ROOT_OR_COMPONENT_MISMATCH".into()],
            ));
        }
        *state
            .logic_mod_update_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingLogicModUpdate {
            operation_id: recovery.operation_id.clone(),
            state_directory: namespace,
            recovery: true,
        });
        return Ok(response_for_record(
            "recovery-required",
            &recovery,
            true,
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    valid_operation_namespace_if_present(&namespace)?;
    if peer_recovery_blocked(&rename_state)? {
        return Ok(response(
            "blocked",
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    let selected = match resolve_inventory_item(&request.candidate_root, &request.selected_item_id)
    {
        Ok(value) => value,
        Err(error) => return Ok(response("blocked", None, false, vec![error])),
    };
    let target_ref = match source_item_ref(&selected) {
        Ok(value) => value,
        Err(error) => return Ok(response("blocked", None, false, vec![error])),
    };
    let logical_ref = match logical_destination_ref(&target_ref) {
        Ok(value) => value,
        Err(error) => return Ok(response("blocked", None, false, vec![error])),
    };
    let source_path = PathBuf::from(&request.source_path);
    let source_name = source_path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "SOURCE_NAME_INVALID".to_string())?;
    let logical_name = logical_ref
        .strip_prefix(LOGICMODS_PREFIX)
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    if !source_name.eq_ignore_ascii_case(logical_name) {
        return Ok(evidence_response(
            "blocked",
            Some(&target_ref),
            Some(&logical_ref),
            None,
            Some(&request.source_path),
            None,
            None,
            false,
            false,
            vec!["SOURCE_FILENAME_MISMATCH".into()],
        ));
    }
    let root = PathBuf::from(&request.candidate_root);
    let current = match capture_current(&root, &target_ref) {
        Ok(value) => value,
        Err(error) => return Ok(response("blocked", None, false, vec![error])),
    };
    let source = match capture_source(&root, &source_path) {
        Ok(value) => value,
        Err(error) => {
            return Ok(evidence_response(
                "blocked",
                Some(&target_ref),
                Some(&logical_ref),
                Some(&current),
                Some(&request.source_path),
                None,
                None,
                false,
                false,
                vec![error],
            ));
        }
    };
    if !source_name.eq_ignore_ascii_case(logical_name) {
        return Ok(evidence_response(
            "blocked",
            Some(&target_ref),
            Some(&logical_ref),
            Some(&current),
            Some(&request.source_path),
            Some(&source),
            None,
            false,
            false,
            vec!["SOURCE_FILENAME_MISMATCH".into()],
        ));
    }
    let managed = match resolve_managed_provenance(&rename_state, &logical_ref, &current) {
        Ok(value) => value,
        Err(error) => {
            return Ok(evidence_response(
                "blocked",
                Some(&target_ref),
                Some(&logical_ref),
                Some(&current),
                Some(&request.source_path),
                Some(&source),
                None,
                false,
                false,
                vec![error],
            ));
        }
    };
    if current.sha256.eq_ignore_ascii_case(&source.sha256) {
        return Ok(evidence_response(
            "no-change",
            Some(&target_ref),
            Some(&logical_ref),
            Some(&current),
            Some(&request.source_path),
            Some(&source),
            Some(&managed.install.operation_id),
            true,
            false,
            vec!["SOURCE_DIGEST_UNCHANGED".into()],
        ));
    }
    let state_directory = ensure_state_directory(&rename_state)?;
    let operation_id = next_operation_id();
    let directory = create_operation_directory(&state_directory, &operation_id)?;
    let (_, backup_root_identity) = transaction::open_verified_directory(&directory)?;
    let record = make_record(
        operation_id.clone(),
        request.candidate_root,
        managed,
        target_ref,
        request.source_path,
        current,
        source,
        transaction::identity_string(&backup_root_identity),
    )?;
    append_record(&directory, &record, true)?;
    *state
        .logic_mod_update_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingLogicModUpdate {
        operation_id,
        state_directory,
        recovery: false,
    });
    Ok(response_for_record("prepared", &record, true, Vec::new()))
}

fn valid_operation_namespace_if_present(namespace: &Path) -> Result<(), String> {
    match fs::symlink_metadata(namespace) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Ok(_) => valid_operation_namespace(namespace),
        Err(_) => Err("RECOVERY_REQUIRED".into()),
    }
}

fn verify_backup(directory: &Path, record: &UpdateRecord) -> Result<(), String> {
    let (parent, identity) = transaction::open_verified_directory(directory)
        .map_err(|_| "BACKUP_ROOT_IDENTITY_CHANGED".to_string())?;
    if transaction::identity_string(&identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = transaction::open_relative_regular(&parent, "backup.bin", false, false)
        .map_err(|_| "BACKUP_MISSING".to_string())?;
    let backup_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(&backup).map_err(|_| "BACKUP_IDENTITY_UNVERIFIED")?,
    );
    if record.backup_identity.as_deref() != Some(backup_identity.as_str()) {
        return Err("BACKUP_IDENTITY_MISMATCH".into());
    }
    if backup.metadata().map_err(|_| "BACKUP_SIZE_MISMATCH")?.len() != record.target_size {
        return Err("BACKUP_SIZE_MISMATCH".into());
    }
    if !digest_hex(
        &transaction::digest_handle(&mut backup).map_err(|_| "BACKUP_DIGEST_UNVERIFIED")?,
    )
    .eq_ignore_ascii_case(&record.target_sha256)
    {
        return Err("BACKUP_DIGEST_MISMATCH".into());
    }
    Ok(())
}

fn verify_old_handle(record: &UpdateRecord, file: &mut File) -> Result<(), String> {
    let identity = transaction::identity_string(
        &transaction::query_ntfs_identity(file).map_err(|_| "CURRENT_IDENTITY_MISMATCH")?,
    );
    if identity != record.target_identity {
        return Err("CURRENT_IDENTITY_MISMATCH".into());
    }
    if file.metadata().map_err(|_| "CURRENT_SIZE_MISMATCH")?.len() != record.target_size {
        return Err("CURRENT_SIZE_MISMATCH".into());
    }
    if !digest_hex(&transaction::digest_handle(file).map_err(|_| "CURRENT_DIGEST_MISMATCH")?)
        .eq_ignore_ascii_case(&record.target_sha256)
    {
        return Err("CURRENT_DIGEST_MISMATCH".into());
    }
    Ok(())
}

fn is_published_identity_candidate(record: &UpdateRecord, identity: &str) -> bool {
    if record
        .published_identity
        .as_deref()
        .is_some_and(|expected| expected != identity)
    {
        return false;
    }
    let Ok(actual) = transaction::identity_from_string(identity) else {
        return false;
    };
    let Ok(staged) =
        transaction::identity_from_string(record.staging_identity.as_deref().unwrap_or_default())
    else {
        return false;
    };
    let Ok(old_target) = transaction::identity_from_string(&record.target_identity) else {
        return false;
    };
    // NTFS filename tunneling can carry the prior destination name's creation
    // time onto a renamed file. Volume and file id remain tied to the held,
    // verified staging handle.
    actual.volume_serial == staged.volume_serial
        && actual.file_id == staged.file_id
        && (actual.creation_time == staged.creation_time
            || actual.creation_time == old_target.creation_time)
}

fn verify_new_handle(
    record: &UpdateRecord,
    file: &mut File,
    logicmods: &File,
) -> Result<(), String> {
    let identity = transaction::identity_string(
        &transaction::query_ntfs_identity(file).map_err(|_| "NEW_IDENTITY_MISMATCH")?,
    );
    if !is_published_identity_candidate(record, &identity) {
        return Err("NEW_IDENTITY_MISMATCH".into());
    }
    if file.metadata().map_err(|_| "NEW_SIZE_MISMATCH")?.len() != record.source_size {
        return Err("NEW_SIZE_MISMATCH".into());
    }
    if !digest_hex(&transaction::digest_handle(file).map_err(|_| "NEW_DIGEST_MISMATCH")?)
        .eq_ignore_ascii_case(&record.source_sha256)
    {
        return Err("NEW_DIGEST_MISMATCH".into());
    }
    let parent_name = transaction::file_name_info(logicmods)
        .map_err(|_| "NEW_DESTINATION_UNVERIFIED".to_string())?;
    let expected_path = format!(
        r"{}\{}",
        parent_name.trim_end_matches('\\'),
        record_leaf(record)?
    );
    let actual_path =
        transaction::file_name_info(file).map_err(|_| "NEW_DESTINATION_UNVERIFIED".to_string())?;
    if !actual_path.eq_ignore_ascii_case(&expected_path) {
        return Err("NEW_DESTINATION_UNVERIFIED".into());
    }
    Ok(())
}

fn verify_old_hold(record: &UpdateRecord, file: &mut File, logicmods: &File) -> Result<(), String> {
    verify_old_handle(record, file)?;
    let parent_name = transaction::file_name_info(logicmods)
        .map_err(|_| "OLD_HOLD_IDENTITY_UNVERIFIED".to_string())?;
    let expected_path = format!(
        r"{}\{}",
        parent_name.trim_end_matches('\\'),
        expected_old_hold_name(record)
    );
    let actual_path = transaction::file_name_info(file)
        .map_err(|_| "OLD_HOLD_IDENTITY_UNVERIFIED".to_string())?;
    if !actual_path.eq_ignore_ascii_case(&expected_path)
        || transaction::identity_string(
            &transaction::query_ntfs_identity(logicmods)
                .map_err(|_| "LOGICMODS_IDENTITY_MISMATCH".to_string())?,
        ) != record.logicmods_identity
    {
        return Err("OLD_HOLD_IDENTITY_MISMATCH".into());
    }
    Ok(())
}

fn open_update_directories(
    record: &UpdateRecord,
    directory: &Path,
) -> Result<(File, File, File), String> {
    let root = PathBuf::from(&record.candidate_root);
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods_path = paks.join("LogicMods");
    let (root_handle, root_identity) = transaction::open_verified_directory(&root)
        .map_err(|_| "ROOT_IDENTITY_MISMATCH".to_string())?;
    if transaction::identity_string(&root_identity) != record.root_identity {
        return Err("ROOT_IDENTITY_MISMATCH".into());
    }
    transaction::open_verified_directory(&pal).map_err(|_| "ROOT_IDENTITY_MISMATCH")?;
    transaction::open_verified_directory(&content).map_err(|_| "ROOT_IDENTITY_MISMATCH")?;
    transaction::open_verified_directory(&paks).map_err(|_| "ROOT_IDENTITY_MISMATCH")?;
    let (logicmods, logicmods_identity) = transaction::open_verified_directory(&logicmods_path)
        .map_err(|_| "LOGICMODS_IDENTITY_MISMATCH".to_string())?;
    if transaction::identity_string(&logicmods_identity) != record.logicmods_identity {
        return Err("LOGICMODS_IDENTITY_MISMATCH".into());
    }
    let (operation_directory, operation_identity) = transaction::open_verified_directory(directory)
        .map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
    if transaction::identity_string(&operation_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    Ok((root_handle, logicmods, operation_directory))
}

fn expected_target_path(record: &UpdateRecord) -> Result<PathBuf, String> {
    Ok(PathBuf::from(&record.candidate_root)
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join("LogicMods")
        .join(record_leaf(record)?))
}

fn counterpart_path(record: &UpdateRecord) -> Result<PathBuf, String> {
    let leaf = record_leaf(record)?;
    let active = logical_leaf(leaf)?;
    let other = if current_state(&record.target_ref) == "disabled" {
        active.to_owned()
    } else {
        format!("{active}.disabled")
    };
    Ok(PathBuf::from(&record.candidate_root)
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join("LogicMods")
        .join(other))
}

fn ensure_restore_slots_empty(record: &UpdateRecord) -> Result<(), String> {
    if path_state(&expected_target_path(record)?)? || path_state(&counterpart_path(record)?)? {
        return Err("RESTORE_DESTINATION_COLLISION".into());
    }
    Ok(())
}

fn is_restored_identity_candidate(record: &UpdateRecord, identity: &str) -> bool {
    if record
        .restored_identity
        .as_deref()
        .is_some_and(|expected| expected != identity)
    {
        return false;
    }
    let Ok(actual) = transaction::identity_from_string(identity) else {
        return false;
    };
    let Ok(staged) = transaction::identity_from_string(
        record
            .restore_staging_identity
            .as_deref()
            .unwrap_or_default(),
    ) else {
        return false;
    };
    let Ok(old_target) = transaction::identity_from_string(&record.target_identity) else {
        return false;
    };
    actual.volume_serial == staged.volume_serial
        && actual.file_id == staged.file_id
        && (actual.creation_time == staged.creation_time
            || actual.creation_time == old_target.creation_time)
}

fn verify_target_old(
    record: &UpdateRecord,
    file: &mut File,
    logicmods: &File,
) -> Result<(), String> {
    let identity = transaction::identity_string(
        &transaction::query_ntfs_identity(file).map_err(|_| "RESTORE_POST_VERIFY_FAILED")?,
    );
    if identity != record.target_identity && !is_restored_identity_candidate(record, &identity) {
        return Err("RESTORE_POST_VERIFY_FAILED".into());
    }
    if file
        .metadata()
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED")?
        .len()
        != record.target_size
        || !digest_hex(&transaction::digest_handle(file).map_err(|_| "RESTORE_POST_VERIFY_FAILED")?)
            .eq_ignore_ascii_case(&record.target_sha256)
    {
        return Err("RESTORE_POST_VERIFY_FAILED".into());
    }
    let parent_name = transaction::file_name_info(logicmods)
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    let expected = format!(
        r"{}\{}",
        parent_name.trim_end_matches('\\'),
        record_leaf(record)?
    );
    let actual =
        transaction::file_name_info(file).map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    if !actual.eq_ignore_ascii_case(&expected) {
        return Err("RESTORE_POST_VERIFY_FAILED".into());
    }
    Ok(())
}

fn cleanup_update_staging(record: &UpdateRecord, logicmods: &File) -> Result<(), String> {
    let path = PathBuf::from(&record.candidate_root)
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join("LogicMods")
        .join(expected_staging_name(record));
    if !path_state(&path)? {
        return Ok(());
    }
    let expected_identity = record
        .staging_identity
        .as_deref()
        .ok_or_else(|| "STAGING_IDENTITY_UNVERIFIED".to_string())?;
    let mut staging = transaction::open_exclusive_regular(&path)
        .map_err(|_| "STAGING_IDENTITY_UNVERIFIED".to_string())?;
    let identity = transaction::identity_string(
        &transaction::query_ntfs_identity(&staging).map_err(|_| "STAGING_IDENTITY_UNVERIFIED")?,
    );
    if identity != expected_identity
        || staging
            .metadata()
            .map_err(|_| "STAGING_SIZE_MISMATCH")?
            .len()
            != record.source_size
        || !digest_hex(
            &transaction::digest_handle(&mut staging).map_err(|_| "STAGING_DIGEST_MISMATCH")?,
        )
        .eq_ignore_ascii_case(&record.source_sha256)
    {
        return Err("STAGING_IDENTITY_MISMATCH".into());
    }
    transaction::delete_held_file_if_identity(
        &staging,
        logicmods,
        &expected_staging_name(record),
        &transaction::identity_from_string(expected_identity)?,
        record.source_size,
        &parse_digest(&record.source_sha256)?,
    )
}

fn restore_from_backup(
    directory: &Path,
    record: &mut UpdateRecord,
    logicmods: &File,
) -> Result<String, String> {
    verify_backup(directory, record)?;
    ensure_restore_slots_empty(record)?;
    let (backup_parent, backup_root_identity) = transaction::open_verified_directory(directory)
        .map_err(|_| "BACKUP_ROOT_IDENTITY_CHANGED".to_string())?;
    if transaction::identity_string(&backup_root_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = transaction::open_relative_regular(&backup_parent, "backup.bin", false, false)
        .map_err(|_| "BACKUP_MISSING".to_string())?;
    let restore_name = format!(".palguard-{}.restore", record.operation_id);
    let mut restore = transaction::open_relative_regular(logicmods, &restore_name, true, true)
        .map_err(|_| "RESTORE_STAGING_COLLISION".to_string())?;
    let copied = transaction::copy_handle(&mut backup, &mut restore)
        .map_err(|_| "RESTORE_STAGING_COPY_FAILED".to_string())?;
    restore
        .sync_all()
        .map_err(|_| "RESTORE_STAGING_COPY_FAILED")?;
    if copied.bytes_copied != record.target_size
        || copied.digest != parse_digest(&record.target_sha256)?
        || restore
            .metadata()
            .map_err(|_| "RESTORE_STAGING_VERIFY_FAILED")?
            .len()
            != record.target_size
    {
        return Err("RESTORE_STAGING_VERIFY_FAILED".into());
    }
    let restore_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(&restore).map_err(|_| "RESTORE_STAGING_VERIFY_FAILED")?,
    );
    record.restore_staging_identity = Some(restore_identity.clone());
    mark_phase(directory, record, "restore-staged")?;
    transaction::rename_held_source_no_replace(&restore, logicmods, record_leaf(record)?)
        .map_err(|_| "RESTORE_DESTINATION_COLLISION".to_string())?;
    let published_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(&restore)
            .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?,
    );
    if !is_restored_identity_candidate(record, &published_identity) {
        return Err("RESTORE_POST_VERIFY_FAILED".into());
    }
    record.restored_identity = Some(published_identity.clone());
    verify_target_old(record, &mut restore, logicmods)?;
    drop(restore);
    ensure_exact_slot(&PathBuf::from(&record.candidate_root), &record.target_ref)?;
    Ok(published_identity)
}

fn restore_from_old_hold(record: &UpdateRecord, logicmods: &File) -> Result<(), String> {
    ensure_restore_slots_empty(record)?;
    let name = expected_old_hold_name(record);
    let path = PathBuf::from(&record.candidate_root)
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join("LogicMods")
        .join(&name);
    let mut hold = transaction::open_exclusive_regular(&path)
        .map_err(|_| "OLD_HOLD_IDENTITY_UNVERIFIED".to_string())?;
    verify_old_hold(record, &mut hold, logicmods)?;
    transaction::rename_held_source_no_replace(&hold, logicmods, record_leaf(record)?)
        .map_err(|_| "RESTORE_DESTINATION_COLLISION".to_string())?;
    verify_target_old(record, &mut hold, logicmods)
}

fn mark_recovery_required(directory: &Path, record: &mut UpdateRecord) {
    if record.phase == "recovery-required" {
        return;
    }
    let _ = mark_phase(directory, record, "recovery-required");
}

fn rollback_update(directory: &Path, mut record: UpdateRecord) -> Result<UpdateRecord, String> {
    let root = PathBuf::from(&record.candidate_root);
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods_path = paks.join("LogicMods");
    let _boundary =
        transaction::lock_directories(&[&root, &pal, &content, &paks, &logicmods_path, directory])?;
    let (_, logicmods, _) = open_update_directories(&record, directory)?;

    if matches!(
        record.phase.as_str(),
        "prepared" | "approval-consumed" | "backup-verified" | "staged-verified"
    ) {
        cleanup_update_staging(&record, &logicmods)?;
        mark_phase(directory, &mut record, "rolled-back")?;
        return Ok(record);
    }

    if record.phase == "restore-staged" {
        let identity = record
            .restore_staging_identity
            .clone()
            .ok_or_else(|| "RESTORE_STAGING_IDENTITY_UNVERIFIED".to_string())?;
        let target_path = expected_target_path(&record)?;
        if path_state(&target_path)? {
            let mut target = transaction::open_exclusive_regular(&target_path)
                .map_err(|_| "FOREIGN_DESTINATION_PRESERVED".to_string())?;
            let actual_identity = transaction::identity_string(
                &transaction::query_ntfs_identity(&target)
                    .map_err(|_| "RESTORE_POST_VERIFY_FAILED")?,
            );
            if !is_restored_identity_candidate(&record, &actual_identity) {
                return Err("FOREIGN_DESTINATION_PRESERVED".into());
            }
            verify_target_old(&record, &mut target, &logicmods)?;
            record.restored_identity = Some(actual_identity);
        } else {
            let restore_name = format!(".palguard-{}.restore", record.operation_id);
            let restore_path = logicmods_path.join(&restore_name);
            if !path_state(&restore_path)? {
                return Err("RESTORE_STAGING_MISSING".into());
            }
            let mut restore = transaction::open_exclusive_regular(&restore_path)
                .map_err(|_| "RESTORE_STAGING_IDENTITY_UNVERIFIED".to_string())?;
            if transaction::identity_string(
                &transaction::query_ntfs_identity(&restore)
                    .map_err(|_| "RESTORE_STAGING_IDENTITY_UNVERIFIED")?,
            ) != identity
            {
                return Err("RESTORE_STAGING_IDENTITY_MISMATCH".into());
            }
            verify_old_handle(&record, &mut restore)?;
            transaction::rename_held_source_no_replace(&restore, &logicmods, record_leaf(&record)?)
                .map_err(|_| "RESTORE_DESTINATION_COLLISION".to_string())?;
            let published_identity = transaction::identity_string(
                &transaction::query_ntfs_identity(&restore)
                    .map_err(|_| "RESTORE_POST_VERIFY_FAILED")?,
            );
            if !is_restored_identity_candidate(&record, &published_identity) {
                return Err("RESTORE_POST_VERIFY_FAILED".into());
            }
            verify_target_old(&record, &mut restore, &logicmods)?;
            record.restored_identity = Some(published_identity);
        }
        cleanup_update_staging(&record, &logicmods)?;
        mark_phase(directory, &mut record, "rolled-back")?;
        ensure_exact_slot(&root, &record.target_ref)?;
        return Ok(record);
    }

    if !matches!(
        record.phase.as_str(),
        "replace-intent"
            | "old-removed"
            | "new-published"
            | "old-hold-deleted"
            | "rollback-started"
            | "recovery-required"
    ) {
        return Err("RECOVERY_REQUIRED".into());
    }
    if record.phase != "rollback-started" && record.phase != "recovery-required" {
        mark_phase(directory, &mut record, "rollback-started")?;
    }

    let target_path = expected_target_path(&record)?;
    let counterpart = counterpart_path(&record)?;
    let target_present = path_state(&target_path)?;
    let hold_path = logicmods_path.join(expected_old_hold_name(&record));
    let hold_present = path_state(&hold_path)?;
    let mut old_already_present = false;

    if target_present && path_state(&counterpart)? {
        return Err("FOREIGN_TWIN_DESTINATION_PRESERVED".into());
    }

    if target_present {
        let mut target = transaction::open_exclusive_regular(&target_path)
            .map_err(|_| "FOREIGN_DESTINATION_PRESERVED".to_string())?;
        let identity = transaction::identity_string(
            &transaction::query_ntfs_identity(&target)
                .map_err(|_| "DESTINATION_IDENTITY_UNVERIFIED")?,
        );
        if identity == record.target_identity {
            verify_target_old(&record, &mut target, &logicmods)?;
            if hold_present {
                return Err("OLD_HOLD_AMBIGUOUS".into());
            }
            record.restored_identity = None;
            old_already_present = true;
            drop(target);
        } else if is_published_identity_candidate(&record, &identity) {
            verify_new_handle(&record, &mut target, &logicmods)?;
            transaction::delete_held_file_if_identity(
                &target,
                &logicmods,
                record_leaf(&record)?,
                &transaction::identity_from_string(&identity)?,
                record.source_size,
                &parse_digest(&record.source_sha256)?,
            )?;
            drop(target);
        } else if is_restored_identity_candidate(&record, &identity) {
            verify_target_old(&record, &mut target, &logicmods)?;
            record.restored_identity = Some(identity);
            drop(target);
            cleanup_update_staging(&record, &logicmods)?;
            mark_phase(directory, &mut record, "rolled-back")?;
            ensure_exact_slot(&root, &record.target_ref)?;
            return Ok(record);
        } else {
            return Err("FOREIGN_DESTINATION_PRESERVED".into());
        }
    }

    if old_already_present {
        cleanup_update_staging(&record, &logicmods)?;
        mark_phase(directory, &mut record, "rolled-back")?;
        ensure_exact_slot(&root, &record.target_ref)?;
        return Ok(record);
    }

    if path_state(&target_path)? {
        return Err("RESTORE_DESTINATION_COLLISION".into());
    }
    if path_state(&counterpart)? {
        return Err("FOREIGN_TWIN_DESTINATION_PRESERVED".into());
    }

    if hold_present {
        restore_from_old_hold(&record, &logicmods)?;
        record.restored_identity = None;
    } else {
        let restored_identity = restore_from_backup(directory, &mut record, &logicmods)?;
        record.restored_identity = Some(restored_identity);
    }
    cleanup_update_staging(&record, &logicmods)?;
    mark_phase(directory, &mut record, "rolled-back")?;
    ensure_exact_slot(&root, &record.target_ref)?;
    Ok(record)
}

fn verify_source_handle(
    record: &UpdateRecord,
    root_identity: &str,
    source: &mut File,
) -> Result<(), String> {
    let path = PathBuf::from(&record.source_path);
    let leaf = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "SOURCE_NAME_INVALID".to_string())?;
    let logical = record
        .logical_destination_ref
        .strip_prefix(LOGICMODS_PREFIX)
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    if !leaf.eq_ignore_ascii_case(logical) {
        return Err("SOURCE_FILENAME_MISMATCH".into());
    }
    let identity = transaction::identity_string(
        &transaction::query_ntfs_identity(source)
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?,
    );
    if identity != record.source_identity {
        return Err("SOURCE_IDENTITY_MISMATCH".into());
    }
    if source.metadata().map_err(|_| "SOURCE_SIZE_MISMATCH")?.len() != record.source_size {
        return Err("SOURCE_SIZE_MISMATCH".into());
    }
    if !digest_hex(&transaction::digest_handle(source).map_err(|_| "SOURCE_DIGEST_UNVERIFIED")?)
        .eq_ignore_ascii_case(&record.source_sha256)
    {
        return Err("SOURCE_DIGEST_MISMATCH".into());
    }
    let parent = path
        .parent()
        .ok_or_else(|| "SOURCE_ANCESTRY_UNSAFE".to_string())?;
    for ancestor in parent.ancestors() {
        let (_, ancestor_identity) =
            transaction::open_verified_directory(ancestor).map_err(|_| "SOURCE_ANCESTRY_UNSAFE")?;
        if transaction::identity_string(&ancestor_identity) == root_identity {
            return Err("SOURCE_INSIDE_TARGET_ROOT".into());
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn apply_update(
    _rename_state: &Path,
    _directory: &Path,
    _record: &mut UpdateRecord,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn apply_update(
    rename_state: &Path,
    directory: &Path,
    record: &mut UpdateRecord,
) -> Result<(), String> {
    let root = PathBuf::from(&record.candidate_root);
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods_path = paks.join("LogicMods");
    let source_path = PathBuf::from(&record.source_path);
    let source_parent = source_path
        .parent()
        .ok_or_else(|| "SOURCE_ANCESTRY_UNSAFE".to_string())?;
    let _boundary = transaction::lock_directories(&[
        &root,
        &pal,
        &content,
        &paks,
        &logicmods_path,
        source_parent,
        directory,
    ])?;
    mark_phase(directory, record, "approval-consumed")?;

    let (root_handle, logicmods, operation_directory) = open_update_directories(record, directory)?;
    verify_logicmods_children(&logicmods_path)?;
    ensure_exact_slot(&root, &record.target_ref)?;
    let target_path = expected_target_path(record)?;
    let mut target = transaction::open_exclusive_regular(&target_path)
        .map_err(|_| "CURRENT_IDENTITY_MISMATCH".to_string())?;
    validate_current_handle(record, &logicmods, &mut target)?;
    let root_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(&root_handle)
            .map_err(|_| "ROOT_IDENTITY_MISMATCH".to_string())?,
    );
    let mut source = transaction::open_exclusive_regular(&source_path)
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
    verify_source_handle(record, &root_identity, &mut source)?;

    let mut backup =
        transaction::open_relative_regular(&operation_directory, "backup.bin", true, true)
            .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    let copied = transaction::copy_handle(&mut target, &mut backup)
        .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    backup.sync_all().map_err(|_| "BACKUP_CREATE_FAILED")?;
    if copied.bytes_copied != record.target_size
        || copied.digest != parse_digest(&record.target_sha256)?
        || backup.metadata().map_err(|_| "BACKUP_VERIFY_FAILED")?.len() != record.target_size
    {
        return Err("BACKUP_VERIFY_FAILED".into());
    }
    record.backup_identity = Some(transaction::identity_string(
        &transaction::query_ntfs_identity(&backup).map_err(|_| "BACKUP_IDENTITY_UNVERIFIED")?,
    ));
    drop(backup);
    mark_phase(directory, record, "backup-verified")?;
    verify_backup(directory, record)?;

    let stage_name = expected_staging_name(record);
    let mut stage = transaction::open_relative_regular(&logicmods, &stage_name, true, true)
        .map_err(|_| "STAGING_COLLISION".to_string())?;
    let staged = transaction::copy_handle(&mut source, &mut stage)
        .map_err(|_| "STAGING_COPY_FAILED".to_string())?;
    stage.sync_all().map_err(|_| "STAGING_COPY_FAILED")?;
    if staged.bytes_copied != record.source_size
        || staged.digest != parse_digest(&record.source_sha256)?
        || stage.metadata().map_err(|_| "STAGING_VERIFY_FAILED")?.len() != record.source_size
    {
        return Err("STAGING_VERIFY_FAILED".into());
    }
    record.staging_identity = Some(transaction::identity_string(
        &transaction::query_ntfs_identity(&stage).map_err(|_| "STAGING_IDENTITY_UNVERIFIED")?,
    ));
    if record.staging_identity.as_deref() == Some(record.target_identity.as_str()) {
        return Err("STAGING_IDENTITY_COLLISION".into());
    }
    mark_phase(directory, record, "staged-verified")?;

    if peer_recovery_blocked(rename_state)? {
        return Err("RECOVERY_BLOCKED".into());
    }
    if let Some(blocker) = process_blocker() {
        return Err(blocker);
    }
    validate_current_handle(record, &logicmods, &mut target)?;
    verify_source_handle(record, &root_identity, &mut source)?;
    verify_backup(directory, record)?;
    ensure_exact_slot(&root, &record.target_ref)?;
    mark_phase(directory, record, "replace-intent")?;

    let old_hold_name = expected_old_hold_name(record);
    transaction::rename_held_source_no_replace(&target, &logicmods, &old_hold_name)
        .map_err(|_| "CURRENT_MOVE_FAILED".to_string())?;
    verify_old_hold(record, &mut target, &logicmods)?;
    if path_state(&target_path)? {
        return Err("FOREIGN_DESTINATION_PRESERVED".into());
    }
    mark_phase(directory, record, "old-removed")?;

    transaction::rename_held_source_no_replace(&stage, &logicmods, record_leaf(record)?)
        .map_err(|_| "DESTINATION_COLLISION_PRESERVED".to_string())?;
    let published_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(&stage)
            .map_err(|_| "NEW_IDENTITY_MISMATCH".to_string())?,
    );
    if !is_published_identity_candidate(record, &published_identity) {
        return Err("NEW_IDENTITY_MISMATCH".into());
    }
    record.published_identity = Some(published_identity);
    mark_phase(directory, record, "new-published")?;
    verify_new_handle(record, &mut stage, &logicmods)?;
    verify_backup(directory, record)?;

    let old_identity = transaction::identity_from_string(&record.target_identity)?;
    transaction::delete_held_file_if_identity(
        &target,
        &logicmods,
        &old_hold_name,
        &old_identity,
        record.target_size,
        &parse_digest(&record.target_sha256)?,
    )
    .map_err(|_| "OLD_HOLD_DELETE_FAILED".to_string())?;
    drop(target);
    if path_state(&logicmods_path.join(&old_hold_name))? {
        return Err("OLD_HOLD_DELETE_UNVERIFIED".into());
    }
    mark_phase(directory, record, "old-hold-deleted")?;
    verify_new_handle(record, &mut stage, &logicmods)?;
    mark_phase(directory, record, "committed")?;
    Ok(())
}

fn discover_logic_mod_update_recovery_at_state(
    candidate_root: &str,
    rename_state: &Path,
) -> Result<LogicModUpdateResponse, String> {
    if !valid_root_locator(candidate_root) {
        return Err("INVALID_REQUEST".into());
    }
    let namespace = state_path(rename_state);
    let Some(record) = discover_recovery(&namespace)? else {
        return Ok(response("clear", None, false, Vec::new()));
    };
    if !record.candidate_root.eq_ignore_ascii_case(candidate_root) {
        return Ok(response_for_record(
            "blocked",
            &record,
            false,
            vec!["RECOVERY_ROOT_MISMATCH".into()],
        ));
    }
    Ok(response_for_record(
        "recovery-required",
        &record,
        false,
        vec!["RECOVERY_REQUIRED".into()],
    ))
}

pub(crate) fn discover_logic_mod_update_recovery<R: Runtime>(
    app: &AppHandle<R>,
    request: DiscoverLogicModUpdateRecoveryRequest,
) -> Result<LogicModUpdateResponse, String> {
    let rename_state = crate::manual_pak_write::existing_transaction_state_directory(app)?;
    match rename_state {
        Some(path) => discover_logic_mod_update_recovery_at_state(&request.candidate_root, &path),
        None if valid_root_locator(&request.candidate_root) => {
            Ok(response("clear", None, false, Vec::new()))
        }
        None => Err("INVALID_REQUEST".into()),
    }
}

fn prepare_logic_mod_update_recovery_at_state(
    state: &ManualPakWriteState,
    request: PrepareLogicModUpdateRecoveryRequest,
    rename_state: PathBuf,
) -> Result<LogicModUpdateResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_root_locator(&request.candidate_root) || !valid_operation_id(&request.operation_id) {
        return Err("INVALID_REQUEST".into());
    }
    if crate::manual_pak_write::has_pending_operation(state)? {
        return Ok(response(
            "blocked",
            None,
            false,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    let namespace = state_path(&rename_state);
    let Some(record) = discover_recovery(&namespace)? else {
        return Ok(response(
            "blocked",
            None,
            false,
            vec!["RECOVERY_NOT_FOUND".into()],
        ));
    };
    if record.operation_id != request.operation_id
        || !record
            .candidate_root
            .eq_ignore_ascii_case(&request.candidate_root)
    {
        return Ok(response_for_record(
            "blocked",
            &record,
            false,
            vec!["RECOVERY_ROOT_OR_OPERATION_MISMATCH".into()],
        ));
    }
    if peer_recovery_blocked(&rename_state)? {
        return Ok(response_for_record(
            "blocked",
            &record,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    *state
        .logic_mod_update_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingLogicModUpdate {
        operation_id: record.operation_id.clone(),
        state_directory: namespace,
        recovery: true,
    });
    Ok(response_for_record(
        "recovery-required",
        &record,
        true,
        vec!["RECOVERY_REQUIRED".into()],
    ))
}

pub(crate) fn prepare_logic_mod_update_recovery<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareLogicModUpdateRecoveryRequest,
) -> Result<LogicModUpdateResponse, String> {
    let rename_state = transaction_state_directory(app)?;
    prepare_logic_mod_update_recovery_at_state(state, request, rename_state)
}

pub(crate) fn execute_logic_mod_update(
    state: &ManualPakWriteState,
    request: ExecuteLogicModUpdateRequest,
) -> Result<LogicModUpdateResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_operation_id(&request.operation_id) || !request.approved {
        return Err("APPROVAL_REQUIRED".into());
    }
    let pending = state
        .logic_mod_update_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?
        .as_ref()
        .filter(|pending| pending.operation_id == request.operation_id)
        .cloned()
        .ok_or_else(|| "NO_PENDING_LOGIC_MOD_UPDATE".to_string())?;
    let directory = operation_directory(&pending.state_directory, &pending.operation_id)?;
    let record = current_record(&directory)?;
    let rename_state = pending
        .state_directory
        .parent()
        .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
    if pending.recovery {
        if peer_recovery_blocked(rename_state)? {
            return Ok(response_for_record(
                "recovery-required",
                &record,
                true,
                vec!["RECOVERY_BLOCKED".into()],
            ));
        }
        if let Some(blocker) = process_blocker() {
            return Ok(response_for_record(
                "recovery-required",
                &record,
                true,
                vec![blocker, "RECOVERY_REQUIRED".into()],
            ));
        }
        match rollback_update(&directory, record.clone()) {
            Ok(restored) => {
                *state
                    .logic_mod_update_pending
                    .lock()
                    .map_err(|_| "STATE_LOCK_FAILED".to_string())? = None;
                Ok(response_for_record(
                    "recovery-completed",
                    &restored,
                    false,
                    vec!["OLD_COMPONENT_RESTORED_AND_VERIFIED".into()],
                ))
            }
            Err(error) => {
                let mut latest = current_record(&directory).unwrap_or(record);
                mark_recovery_required(&directory, &mut latest);
                *state
                    .logic_mod_update_pending
                    .lock()
                    .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingLogicModUpdate {
                    operation_id: pending.operation_id,
                    state_directory: pending.state_directory,
                    recovery: true,
                });
                Ok(response_for_record(
                    "recovery-required",
                    &latest,
                    true,
                    vec![error, "RECOVERY_REQUIRED".into()],
                ))
            }
        }
    } else {
        if let Some(blocker) = process_blocker() {
            return Ok(response_for_record(
                "prepared",
                &record,
                true,
                vec![blocker],
            ));
        }
        match apply_update(rename_state, &directory, &mut record.clone()) {
            Ok(()) => {
                let committed = current_record(&directory)?;
                *state
                    .logic_mod_update_pending
                    .lock()
                    .map_err(|_| "STATE_LOCK_FAILED".to_string())? = None;
                Ok(response_for_record(
                    "committed",
                    &committed,
                    false,
                    Vec::new(),
                ))
            }
            Err(error) => {
                let latest = current_record(&directory).unwrap_or(record.clone());
                match rollback_update(&directory, latest.clone()) {
                    Ok(rolled_back) => {
                        *state
                            .logic_mod_update_pending
                            .lock()
                            .map_err(|_| "STATE_LOCK_FAILED".to_string())? = None;
                        Ok(response_for_record(
                            "rolled-back",
                            &rolled_back,
                            false,
                            vec![error, "OLD_COMPONENT_RESTORED_AND_VERIFIED".into()],
                        ))
                    }
                    Err(rollback_error) => {
                        let mut latest = current_record(&directory).unwrap_or(latest);
                        mark_recovery_required(&directory, &mut latest);
                        *state
                            .logic_mod_update_pending
                            .lock()
                            .map_err(|_| "STATE_LOCK_FAILED".to_string())? =
                            Some(PendingLogicModUpdate {
                                operation_id: pending.operation_id,
                                state_directory: pending.state_directory,
                                recovery: true,
                            });
                        Ok(response_for_record(
                            "recovery-required",
                            &latest,
                            true,
                            vec![error, rollback_error, "RECOVERY_REQUIRED".into()],
                        ))
                    }
                }
            }
        }
    }
}

#[tauri::command(rename = "discover_logic_mod_update_recovery")]
pub(crate) fn discover_logic_mod_update_recovery_command<R: Runtime>(
    app: AppHandle<R>,
    request: DiscoverLogicModUpdateRecoveryRequest,
) -> Result<LogicModUpdateResponse, String> {
    discover_logic_mod_update_recovery(&app, request)
}

#[tauri::command(rename = "prepare_logic_mod_update")]
pub(crate) fn prepare_logic_mod_update_command<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, ManualPakWriteState>,
    request: PrepareLogicModUpdateRequest,
) -> Result<LogicModUpdateResponse, String> {
    prepare_logic_mod_update(&app, &state, request)
}

#[tauri::command(rename = "prepare_logic_mod_update_recovery")]
pub(crate) fn prepare_logic_mod_update_recovery_command<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, ManualPakWriteState>,
    request: PrepareLogicModUpdateRecoveryRequest,
) -> Result<LogicModUpdateResponse, String> {
    prepare_logic_mod_update_recovery(&app, &state, request)
}

#[tauri::command(rename = "execute_logic_mod_update")]
pub(crate) fn execute_logic_mod_update_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteLogicModUpdateRequest,
) -> Result<LogicModUpdateResponse, String> {
    execute_logic_mod_update(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic_mod_install::{ExecuteLogicModInstallRequest, PrepareLogicModInstallRequest};
    use crate::logic_mod_toggle::{
        ExecuteLogicModToggleRequest, LogicModToggleAction, PrepareLogicModToggleRequest,
    };
    use crate::logic_mod_uninstall::PrepareLogicModUninstallRequest;
    use std::time::{SystemTime, UNIX_EPOCH};

    const ACTIVE_REF: &str = r"Pal\Content\Paks\LogicMods\Example.pak";
    const DISABLED_REF: &str = r"Pal\Content\Paks\LogicMods\Example.pak.disabled";

    fn temp_root(label: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("palguard-pm36-{label}-{timestamp}"))
    }

    fn item_id(target_ref: &str) -> String {
        format!("logic-mod:{}", target_ref.to_ascii_lowercase())
    }

    #[cfg(windows)]
    fn create_fixture(label: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
        let base = temp_root(label);
        let library = base.join("SteamLibrary");
        let root = library.join(r"steamapps\common\Palworld");
        let source = base.join("External").join("Example.pak");
        let rename_state = base.join("write-transactions");
        fs::create_dir_all(root.join(r"Pal\Content\Paks\LogicMods")).unwrap();
        fs::create_dir_all(root.join(r"Pal\Content\Paks\~WorkshopMods")).unwrap();
        fs::create_dir_all(root.join(r"Pal\Binaries\Win64")).unwrap();
        fs::create_dir_all(library.join(r"steamapps\workshop\content\1623730\1234567890")).unwrap();
        fs::write(
            root.join(r"Pal\Content\Paks\base.pak"),
            b"synthetic-base-pak",
        )
        .unwrap();
        fs::write(
            root.join(r"Pal\Binaries\Win64\loader.dll"),
            b"synthetic-loader",
        )
        .unwrap();
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::create_dir_all(&rename_state).unwrap();
        fs::write(&source, b"synthetic-logic-mod-pak").unwrap();
        (base, root, source, rename_state)
    }

    #[cfg(windows)]
    fn commit_pm33(root: &Path, source: &Path, rename_state: &Path) -> String {
        let state = ManualPakWriteState::default();
        let preview = logic_mod_install::prepare_logic_mod_install_at_state(
            &state,
            PrepareLogicModInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            rename_state.to_path_buf(),
        )
        .unwrap();
        assert_eq!(preview.status, "prepared");
        let operation_id = preview.operation_id.unwrap();
        let result = logic_mod_install::execute_logic_mod_install(
            &state,
            ExecuteLogicModInstallRequest {
                operation_id: operation_id.clone(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(result.status, "committed", "{:?}", result.blockers);
        operation_id
    }

    #[cfg(windows)]
    fn prepare_update(
        state: &ManualPakWriteState,
        root: &Path,
        rename_state: &Path,
        target_ref: &str,
        source: &Path,
    ) -> LogicModUpdateResponse {
        prepare_logic_mod_update_at_state(
            state,
            PrepareLogicModUpdateRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: item_id(target_ref),
                source_path: source.to_string_lossy().into_owned(),
            },
            rename_state.to_path_buf(),
        )
        .unwrap()
    }

    #[cfg(windows)]
    fn run_toggle(
        state: &ManualPakWriteState,
        root: &Path,
        rename_state: &Path,
        target_ref: &str,
        action: LogicModToggleAction,
    ) -> crate::logic_mod_toggle::LogicModToggleResponse {
        let preview = crate::logic_mod_toggle::prepare_logic_mod_toggle_at_state(
            state,
            PrepareLogicModToggleRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: item_id(target_ref),
                requested_action: action,
            },
            rename_state.to_path_buf(),
        )
        .unwrap();
        assert_eq!(preview.status, "prepared", "{:?}", preview.blockers);
        crate::logic_mod_toggle::execute_logic_mod_toggle(
            state,
            ExecuteLogicModToggleRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap()
    }

    #[cfg(windows)]
    fn simulate_published_update(directory: &Path, record: &mut UpdateRecord) {
        mark_phase(directory, record, "approval-consumed").unwrap();
        let (root_handle, logicmods, operation) =
            open_update_directories(record, directory).unwrap();
        let root_identity =
            transaction::identity_string(&transaction::query_ntfs_identity(&root_handle).unwrap());
        let target_path = expected_target_path(record).unwrap();
        let mut target = transaction::open_exclusive_regular(&target_path).unwrap();
        validate_current_handle(record, &logicmods, &mut target).unwrap();
        let mut source =
            transaction::open_exclusive_regular(Path::new(&record.source_path)).unwrap();
        verify_source_handle(record, &root_identity, &mut source).unwrap();

        let mut backup =
            transaction::open_relative_regular(&operation, "backup.bin", true, true).unwrap();
        let copied = transaction::copy_handle(&mut target, &mut backup).unwrap();
        backup.sync_all().unwrap();
        assert_eq!(copied.bytes_copied, record.target_size);
        record.backup_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&backup).unwrap(),
        ));
        drop(backup);
        mark_phase(directory, record, "backup-verified").unwrap();
        verify_backup(directory, record).unwrap();

        let mut stage = transaction::open_relative_regular(
            &logicmods,
            &expected_staging_name(record),
            true,
            true,
        )
        .unwrap();
        let copied = transaction::copy_handle(&mut source, &mut stage).unwrap();
        stage.sync_all().unwrap();
        assert_eq!(copied.bytes_copied, record.source_size);
        record.staging_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&stage).unwrap(),
        ));
        mark_phase(directory, record, "staged-verified").unwrap();
        mark_phase(directory, record, "replace-intent").unwrap();

        let old_hold_name = expected_old_hold_name(record);
        transaction::rename_held_source_no_replace(&target, &logicmods, &old_hold_name).unwrap();
        verify_old_hold(record, &mut target, &logicmods).unwrap();
        mark_phase(directory, record, "old-removed").unwrap();
        transaction::rename_held_source_no_replace(
            &stage,
            &logicmods,
            record_leaf(record).unwrap(),
        )
        .unwrap();
        record.published_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&stage).unwrap(),
        ));
        assert!(is_published_identity_candidate(
            record,
            record.published_identity.as_deref().unwrap()
        ));
        mark_phase(directory, record, "new-published").unwrap();
        verify_new_handle(record, &mut stage, &logicmods).unwrap();
    }

    #[cfg(windows)]
    fn simulate_old_removed_update(directory: &Path, record: &mut UpdateRecord) {
        mark_phase(directory, record, "approval-consumed").unwrap();
        let (root_handle, logicmods, operation) =
            open_update_directories(record, directory).unwrap();
        let root_identity =
            transaction::identity_string(&transaction::query_ntfs_identity(&root_handle).unwrap());
        let target_path = expected_target_path(record).unwrap();
        let mut target = transaction::open_exclusive_regular(&target_path).unwrap();
        validate_current_handle(record, &logicmods, &mut target).unwrap();
        let mut source =
            transaction::open_exclusive_regular(Path::new(&record.source_path)).unwrap();
        verify_source_handle(record, &root_identity, &mut source).unwrap();

        let mut backup =
            transaction::open_relative_regular(&operation, "backup.bin", true, true).unwrap();
        transaction::copy_handle(&mut target, &mut backup).unwrap();
        backup.sync_all().unwrap();
        record.backup_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&backup).unwrap(),
        ));
        drop(backup);
        mark_phase(directory, record, "backup-verified").unwrap();

        let mut stage = transaction::open_relative_regular(
            &logicmods,
            &expected_staging_name(record),
            true,
            true,
        )
        .unwrap();
        transaction::copy_handle(&mut source, &mut stage).unwrap();
        stage.sync_all().unwrap();
        record.staging_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&stage).unwrap(),
        ));
        mark_phase(directory, record, "staged-verified").unwrap();
        mark_phase(directory, record, "replace-intent").unwrap();
        transaction::rename_held_source_no_replace(
            &target,
            &logicmods,
            &expected_old_hold_name(record),
        )
        .unwrap();
        verify_old_hold(record, &mut target, &logicmods).unwrap();
        mark_phase(directory, record, "old-removed").unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn active_update_commits_new_provenance_and_keeps_pm34_pm35_authority() {
        let (base, root, source, rename_state) = create_fixture("active-continuity");
        let install_id = commit_pm33(&root, &source, &rename_state);
        fs::write(&source, b"replacement-logic-mod-pak-v2").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_update(&state, &root, &rename_state, ACTIVE_REF, &source);
        assert_eq!(preview.status, "prepared");
        assert!(preview.approval_required);
        assert!(preview.backup_planned);
        assert_eq!(
            preview.managed_authority,
            "PalGuard-managed exact provenance"
        );
        let operation_id = preview.operation_id.clone().unwrap();
        let result = execute_logic_mod_update(
            &state,
            ExecuteLogicModUpdateRequest {
                operation_id: operation_id.clone(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(result.status, "committed", "{:?}", result.blockers);
        let target = root.join(ACTIVE_REF);
        assert_eq!(fs::read(&target).unwrap(), b"replacement-logic-mod-pak-v2");
        assert!(!root.join(DISABLED_REF).exists());

        let directory = operation_directory(&state_path(&rename_state), &operation_id).unwrap();
        let committed = current_record(&directory).unwrap();
        assert_eq!(committed.phase, "committed");
        assert_eq!(committed.install_operation_id, install_id);
        let (mut current, identity) = transaction::open_verified_regular(&target).unwrap();
        assert_eq!(
            committed.published_identity.as_deref(),
            Some(transaction::identity_string(&identity).as_str())
        );
        assert_eq!(current.metadata().unwrap().len(), committed.source_size);
        assert_eq!(
            digest_hex(&transaction::digest_handle(&mut current).unwrap()),
            committed.source_sha256
        );
        drop(current);

        fs::write(&source, b"replacement-logic-mod-pak-v3").unwrap();
        let second = prepare_update(&state, &root, &rename_state, ACTIVE_REF, &source);
        assert_eq!(second.status, "prepared");
        let second_id = second.operation_id.clone().unwrap();
        let second_result = execute_logic_mod_update(
            &state,
            ExecuteLogicModUpdateRequest {
                operation_id: second_id.clone(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(
            second_result.status, "committed",
            "{:?}",
            second_result.blockers
        );
        let second_record =
            current_record(&operation_directory(&state_path(&rename_state), &second_id).unwrap())
                .unwrap();
        assert_eq!(
            second_record.prior_update_operation_id.as_deref(),
            Some(operation_id.as_str())
        );

        let effective = committed_managed_logic_mod_installs(&rename_state).unwrap();
        assert_eq!(effective.len(), 1);
        assert_eq!(effective[0].install.operation_id, install_id);
        assert_eq!(
            effective[0].current_update_operation_id.as_deref(),
            Some(second_id.as_str())
        );
        assert_eq!(
            effective[0].install.source_sha256,
            second_record.source_sha256
        );

        assert_eq!(
            run_toggle(
                &state,
                &root,
                &rename_state,
                ACTIVE_REF,
                LogicModToggleAction::Disable
            )
            .status,
            "committed"
        );
        assert!(root.join(DISABLED_REF).is_file());
        assert_eq!(
            run_toggle(
                &state,
                &root,
                &rename_state,
                DISABLED_REF,
                LogicModToggleAction::Enable
            )
            .status,
            "committed"
        );
        let uninstall = crate::logic_mod_uninstall::prepare_logic_mod_uninstall_at_state(
            &state,
            PrepareLogicModUninstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: item_id(ACTIVE_REF),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(uninstall.status, "prepared");
        assert_eq!(
            uninstall.delete_authority,
            "PalGuard-managed exact install provenance"
        );
        assert_eq!(
            uninstall.install_operation_id.as_deref(),
            Some(install_id.as_str())
        );
        drop(state);
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn disabled_update_keeps_disabled_slot_and_uninstall_authority() {
        let (base, root, source, rename_state) = create_fixture("disabled-retention");
        let install_id = commit_pm33(&root, &source, &rename_state);
        let state = ManualPakWriteState::default();
        assert_eq!(
            run_toggle(
                &state,
                &root,
                &rename_state,
                ACTIVE_REF,
                LogicModToggleAction::Disable
            )
            .status,
            "committed"
        );
        fs::write(&source, b"replacement-for-disabled-component").unwrap();
        let preview = prepare_update(&state, &root, &rename_state, DISABLED_REF, &source);
        assert_eq!(preview.status, "prepared");
        assert_eq!(preview.current_ref.as_deref(), Some(DISABLED_REF));
        assert_eq!(preview.current_state, Some("disabled"));
        let result = execute_logic_mod_update(
            &state,
            ExecuteLogicModUpdateRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(result.status, "committed", "{:?}", result.blockers);
        assert!(!root.join(ACTIVE_REF).exists());
        assert_eq!(
            fs::read(root.join(DISABLED_REF)).unwrap(),
            b"replacement-for-disabled-component"
        );

        let uninstall = crate::logic_mod_uninstall::prepare_logic_mod_uninstall_at_state(
            &state,
            PrepareLogicModUninstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: item_id(DISABLED_REF),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(uninstall.status, "prepared");
        assert_eq!(uninstall.current_state, Some("disabled suffix observed"));
        assert_eq!(
            uninstall.install_operation_id.as_deref(),
            Some(install_id.as_str())
        );
        drop(state);
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn preview_blocks_unmanaged_identity_digest_twin_and_source_mismatch() {
        let (base, root, source, rename_state) = create_fixture("unmanaged");
        let unmanaged_target = root.join(ACTIVE_REF);
        fs::write(&unmanaged_target, b"synthetic-logic-mod-pak").unwrap();
        fs::write(&source, b"replacement-logic-mod-pak").unwrap();
        let unmanaged = prepare_update(
            &ManualPakWriteState::default(),
            &root,
            &rename_state,
            ACTIVE_REF,
            &source,
        );
        assert_eq!(unmanaged.status, "blocked");
        assert!(unmanaged
            .blockers
            .iter()
            .any(|value| value == "MANAGED_PROVENANCE_NOT_FOUND"));
        assert_eq!(
            fs::read(&unmanaged_target).unwrap(),
            b"synthetic-logic-mod-pak"
        );
        fs::remove_dir_all(base).unwrap();

        for (label, blocker) in [
            ("identity", "CURRENT_IDENTITY_MISMATCH"),
            ("digest", "CURRENT_DIGEST_MISMATCH"),
            ("twin", "LOGIC_MOD_TWIN_COLLISION"),
            ("source-name", "SOURCE_FILENAME_MISMATCH"),
        ] {
            let (base, root, source, rename_state) = create_fixture(label);
            commit_pm33(&root, &source, &rename_state);
            fs::write(&source, b"replacement-logic-mod-pak").unwrap();
            let target = root.join(ACTIVE_REF);
            let selected_source = if label == "source-name" {
                let other = base.join("External").join("Other.pak");
                fs::write(&other, b"replacement-logic-mod-pak").unwrap();
                other
            } else {
                source.clone()
            };
            match label {
                "identity" => {
                    fs::remove_file(&target).unwrap();
                    fs::write(&target, b"synthetic-logic-mod-pak").unwrap();
                }
                "digest" => {
                    let mut bytes = fs::read(&target).unwrap();
                    bytes[0] ^= 0x5a;
                    fs::write(&target, bytes).unwrap();
                }
                "twin" => fs::write(root.join(DISABLED_REF), b"foreign-twin").unwrap(),
                "source-name" => {}
                _ => unreachable!(),
            }
            let response = prepare_update(
                &ManualPakWriteState::default(),
                &root,
                &rename_state,
                ACTIVE_REF,
                &selected_source,
            );
            assert_eq!(
                response.status, "blocked",
                "case {label}: {:?}",
                response.blockers
            );
            assert!(
                response.blockers.iter().any(|value| value == blocker),
                "case {label}: {:?}",
                response.blockers
            );
            if label == "twin" {
                assert_eq!(fs::read(root.join(DISABLED_REF)).unwrap(), b"foreign-twin");
            }
            fs::remove_dir_all(base).unwrap();
        }
    }

    #[cfg(windows)]
    #[test]
    fn verified_backup_restores_old_bytes_when_old_hold_is_already_deleted() {
        let (base, root, source, rename_state) = create_fixture("backup-restore");
        let install_id = commit_pm33(&root, &source, &rename_state);
        let old_target = root.join(ACTIVE_REF);
        let old_bytes = fs::read(&old_target).unwrap();
        fs::write(&source, b"replacement-after-old-hold-delete").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_update(&state, &root, &rename_state, ACTIVE_REF, &source);
        let operation_id = preview.operation_id.unwrap();
        let directory = operation_directory(&state_path(&rename_state), &operation_id).unwrap();
        let mut record = current_record(&directory).unwrap();
        simulate_published_update(&directory, &mut record);
        let (_, logicmods, _) = open_update_directories(&record, &directory).unwrap();
        let hold_name = expected_old_hold_name(&record);
        let hold_path = root.join(r"Pal\Content\Paks\LogicMods").join(&hold_name);
        let mut hold = transaction::open_exclusive_regular(&hold_path).unwrap();
        verify_old_hold(&record, &mut hold, &logicmods).unwrap();
        transaction::delete_held_file_if_identity(
            &hold,
            &logicmods,
            &hold_name,
            &transaction::identity_from_string(&record.target_identity).unwrap(),
            record.target_size,
            &parse_digest(&record.target_sha256).unwrap(),
        )
        .unwrap();
        drop(hold);
        drop(logicmods);
        mark_phase(&directory, &mut record, "old-hold-deleted").unwrap();
        assert!(!hold_path.exists());

        let rolled_back = rollback_update(&directory, current_record(&directory).unwrap()).unwrap();
        assert_eq!(rolled_back.phase, "rolled-back");
        assert_eq!(fs::read(&old_target).unwrap(), old_bytes);
        assert!(!root.join(DISABLED_REF).exists());
        let (mut restored, identity) = transaction::open_verified_regular(&old_target).unwrap();
        let restored_identity = transaction::identity_string(&identity);
        assert_ne!(restored_identity, rolled_back.target_identity);
        assert_eq!(
            rolled_back.restored_identity.as_deref(),
            Some(restored_identity.as_str())
        );
        assert_eq!(
            digest_hex(&transaction::digest_handle(&mut restored).unwrap()),
            rolled_back.target_sha256
        );
        drop(restored);
        drop(state);

        let uninstall = crate::logic_mod_uninstall::prepare_logic_mod_uninstall_at_state(
            &ManualPakWriteState::default(),
            PrepareLogicModUninstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: item_id(ACTIVE_REF),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(uninstall.status, "prepared");
        assert_eq!(
            uninstall.install_operation_id.as_deref(),
            Some(install_id.as_str())
        );
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn post_publish_failure_rolls_back_and_foreign_destination_requires_recovery() {
        let (base, root, source, rename_state) = create_fixture("rollback-success");
        let install_id = commit_pm33(&root, &source, &rename_state);
        let old_target = root.join(ACTIVE_REF);
        let old_bytes = fs::read(&old_target).unwrap();
        let (mut old_handle, old_identity) =
            transaction::open_verified_regular(&old_target).unwrap();
        let old_identity = transaction::identity_string(&old_identity);
        let old_digest = digest_hex(&transaction::digest_handle(&mut old_handle).unwrap());
        drop(old_handle);
        fs::write(&source, b"replacement-for-rollback").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_update(&state, &root, &rename_state, ACTIVE_REF, &source);
        let operation_id = preview.operation_id.unwrap();
        let directory = operation_directory(&state_path(&rename_state), &operation_id).unwrap();
        let mut record = current_record(&directory).unwrap();
        simulate_published_update(&directory, &mut record);
        drop(record);
        let rolled_back = rollback_update(&directory, current_record(&directory).unwrap()).unwrap();
        assert_eq!(rolled_back.phase, "rolled-back");
        assert_eq!(fs::read(&old_target).unwrap(), old_bytes);
        assert!(!root.join(DISABLED_REF).exists());
        let (mut restored, identity) = transaction::open_verified_regular(&old_target).unwrap();
        assert_eq!(transaction::identity_string(&identity), old_identity);
        assert_eq!(
            digest_hex(&transaction::digest_handle(&mut restored).unwrap()),
            old_digest
        );
        let effective = committed_managed_logic_mod_installs(&rename_state).unwrap();
        assert_eq!(effective[0].install.operation_id, install_id);
        assert_eq!(effective[0].install.published_identity, old_identity);

        drop(restored);
        drop(state);
        fs::remove_dir_all(base).unwrap();

        let (base, root, source, rename_state) = create_fixture("foreign-recovery");
        commit_pm33(&root, &source, &rename_state);
        fs::write(&source, b"replacement-for-foreign").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_update(&state, &root, &rename_state, ACTIVE_REF, &source);
        let operation_id = preview.operation_id.unwrap();
        let directory = operation_directory(&state_path(&rename_state), &operation_id).unwrap();
        let mut record = current_record(&directory).unwrap();
        simulate_old_removed_update(&directory, &mut record);
        drop(record);
        let foreign = b"foreign destination must remain untouched";
        fs::write(root.join(ACTIVE_REF), foreign).unwrap();
        let error = rollback_update(&directory, current_record(&directory).unwrap()).unwrap_err();
        assert_eq!(error, "FOREIGN_DESTINATION_PRESERVED");
        let mut latest = current_record(&directory).unwrap();
        mark_recovery_required(&directory, &mut latest);
        assert_eq!(fs::read(root.join(ACTIVE_REF)).unwrap(), foreign);
        assert!(root
            .join(r"Pal\Content\Paks\LogicMods")
            .join(expected_old_hold_name(&latest))
            .is_file());
        assert!(has_unfinished_logic_mod_update(&rename_state).unwrap());
        let discovery =
            discover_logic_mod_update_recovery_at_state(&root.to_string_lossy(), &rename_state)
                .unwrap();
        assert_eq!(discovery.status, "recovery-required");
        assert_eq!(fs::read(root.join(ACTIVE_REF)).unwrap(), foreign);
        drop(state);
        fs::remove_dir_all(base).unwrap();
    }
}
