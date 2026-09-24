//! PM-12B: single Manual PAK uninstall for a committed PM-12A install only.
//!
//! This module deliberately has no renderer path authority and no generic
//! delete surface.  It resolves one immutable PM-12A provenance record, then
//! backs up and deletes that exact current identity through a held handle.

use crate::manual_pak_batch;
use crate::manual_pak_batch_install;
use crate::manual_pak_install::{self, CommittedManualPakInstall};
#[cfg(not(test))]
use crate::manual_pak_write::process_blocker;
use crate::manual_pak_write::{transaction_state_directory, ManualPakWriteState};
use crate::transaction;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::fs::File;
#[cfg(not(windows))]
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Runtime, State};

const UNINSTALL_DIRECTORY: &str = "manual-pak-uninstall-v1";
const JOURNAL_NAME: &str = "journal.jsonl";
const MAX_JOURNAL_BYTES: u64 = 256 * 1024;
static UNINSTALL_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareManualPakUninstallRequest {
    pub install_operation_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteManualPakUninstallRequest {
    pub operation_id: String,
    pub approved: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualPakUninstallResponse {
    pub status: String,
    pub action_kind: String,
    pub operation_id: Option<String>,
    pub install_operation_id: Option<String>,
    pub target_ref: Option<String>,
    pub target_size: Option<u64>,
    pub target_sha256: Option<String>,
    pub approval_digest: Option<String>,
    pub backup_planned: bool,
    pub rollback_possible: bool,
    pub approval_required: bool,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingManualPakUninstall {
    pub(crate) operation_id: String,
    pub(crate) state_directory: PathBuf,
    pub(crate) recovery: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UninstallRecord {
    version: String,
    operation_id: String,
    install_operation_id: String,
    candidate_root: String,
    root_identity: String,
    paks_identity: String,
    target_ref: String,
    target_identity: String,
    target_size: u64,
    target_sha256: String,
    backup_root_identity: String,
    backup_identity: Option<String>,
    phase: String,
}

fn response(
    status: &str,
    operation_id: Option<String>,
    record: Option<&UninstallRecord>,
    approval_required: bool,
    blockers: Vec<String>,
) -> ManualPakUninstallResponse {
    ManualPakUninstallResponse {
        status: status.into(),
        action_kind: "single-manual-pak-uninstall".into(),
        operation_id,
        install_operation_id: record.map(|value| value.install_operation_id.clone()),
        target_ref: record.map(|value| value.target_ref.clone()),
        target_size: record.map(|value| value.target_size),
        target_sha256: record.map(|value| value.target_sha256.clone()),
        approval_digest: record.map(approval_digest),
        backup_planned: record.is_some(),
        rollback_possible: record.is_some(),
        approval_required,
        blockers,
    }
}

fn valid_text(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && !value.contains('\0')
}

fn valid_operation_id(value: &str) -> bool {
    valid_text(value, 96)
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

fn next_operation_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let counter = UNINSTALL_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm12b-uninstall-{timestamp:x}-{counter:x}")
}

fn digest_hex(digest: &[u8; 32]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn approval_digest(record: &UninstallRecord) -> String {
    let binding = (
        "UNINSTALL",
        record.operation_id.as_str(),
        record.install_operation_id.as_str(),
        record.target_ref.as_str(),
        record.root_identity.as_str(),
        record.paks_identity.as_str(),
        record.target_identity.as_str(),
        record.target_size,
        record.target_sha256.as_str(),
    );
    let bytes = serde_json::to_vec(&binding).unwrap_or_default();
    let digest: [u8; 32] = Sha256::digest(bytes).into();
    digest_hex(&digest)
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

#[cfg(windows)]
fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn ensure_uninstall_state_directory(existing: &Path) -> Result<PathBuf, String> {
    let parent = existing
        .parent()
        .ok_or_else(|| "TRANSACTION_STATE_UNSAFE".to_string())?;
    let directory = parent.join(UNINSTALL_DIRECTORY);
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(directory),
        Ok(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&directory).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
            Ok(directory)
        }
        Err(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
    }
}

fn operation_directory(state: &Path, operation_id: &str) -> Result<PathBuf, String> {
    if !valid_operation_id(operation_id) {
        return Err("INVALID_OPERATION_ID".into());
    }
    Ok(state.join(operation_id))
}

fn create_operation_directory(state: &Path, operation_id: &str) -> Result<PathBuf, String> {
    let directory = operation_directory(state, operation_id)?;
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

fn append_record(directory: &Path, record: &UninstallRecord, create: bool) -> Result<(), String> {
    let bytes = serde_json::to_vec(record).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    #[cfg(windows)]
    let mut file = {
        let (directory_handle, _) = transaction::open_verified_directory(directory)?;
        let mut file =
            transaction::open_relative_regular(&directory_handle, JOURNAL_NAME, true, create)
                .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
        if !create {
            file.seek(SeekFrom::End(0))
                .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
        }
        file
    };
    #[cfg(not(windows))]
    let mut file = {
        let path = directory.join(JOURNAL_NAME);
        let mut options = OpenOptions::new();
        options.write(true).append(true);
        if create {
            options.create_new(true);
        } else {
            options.create(false);
        }
        options
            .open(path)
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
        .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())
}

fn read_records(directory: &Path) -> Result<Vec<UninstallRecord>, String> {
    #[cfg(windows)]
    let mut file = {
        let (directory_handle, _) = transaction::open_verified_directory(directory)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        transaction::open_relative_regular(&directory_handle, JOURNAL_NAME, false, false)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?
    };
    #[cfg(not(windows))]
    let mut file = File::open(directory.join(JOURNAL_NAME)).map_err(|_| "RECOVERY_REQUIRED")?;
    let metadata = file
        .metadata()
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if !metadata.is_file() || metadata_is_reparse(&metadata) || metadata.len() > MAX_JOURNAL_BYTES {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let mut records = Vec::new();
    for line in bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
    {
        let record: UninstallRecord =
            serde_json::from_slice(line).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        if !valid_record_shape(&record) {
            return Err("RECOVERY_REQUIRED".into());
        }
        records.push(record);
    }
    if records.is_empty() {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(records)
}

fn record_directory_matches(directory: &Path, record: &UninstallRecord) -> bool {
    directory
        .file_name()
        .and_then(|value| value.to_str())
        .is_some_and(|name| name == record.operation_id)
}

fn target_leaf(target_ref: &str) -> Result<String, String> {
    let leaf = target_ref
        .strip_prefix(r"Pal\Content\Paks\")
        .ok_or_else(|| "PROVENANCE_INVALID".to_string())?;
    if leaf.is_empty()
        || leaf.contains(['\\', '/', ':'])
        || !leaf.to_ascii_lowercase().ends_with(".pak")
        || leaf.to_ascii_lowercase().ends_with(".pak.disabled")
    {
        return Err("PROVENANCE_INVALID".into());
    }
    Ok(leaf.to_owned())
}

fn valid_record_shape(record: &UninstallRecord) -> bool {
    record.version == "palguard.manual-pak-uninstall.v1"
        && valid_operation_id(&record.operation_id)
        && valid_operation_id(&record.install_operation_id)
        && valid_text(&record.candidate_root, 32_768)
        && valid_text(&record.root_identity, 512)
        && valid_text(&record.paks_identity, 512)
        && valid_text(&record.target_identity, 512)
        && valid_text(&record.backup_root_identity, 512)
        && transaction::identity_from_string(&record.root_identity).is_ok()
        && transaction::identity_from_string(&record.paks_identity).is_ok()
        && transaction::identity_from_string(&record.target_identity).is_ok()
        && transaction::identity_from_string(&record.backup_root_identity).is_ok()
        && record.target_size > 0
        && parse_digest(&record.target_sha256).is_ok()
        && target_leaf(&record.target_ref).is_ok()
        && record
            .backup_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && matches!(
            record.phase.as_str(),
            "prepared"
                | "approval-consumed"
                | "backup-verified"
                | "delete-intent"
                | "delete-verified"
                | "committed"
                | "rolled-back"
        )
}

fn valid_uninstall_history(records: &[UninstallRecord]) -> bool {
    let Some(first) = records.first() else {
        return false;
    };
    if first.phase != "prepared"
        || records.iter().any(|record| {
            record.operation_id != first.operation_id
                || record.install_operation_id != first.install_operation_id
                || record.candidate_root != first.candidate_root
                || record.root_identity != first.root_identity
                || record.paks_identity != first.paks_identity
                || record.target_ref != first.target_ref
                || record.target_identity != first.target_identity
                || record.target_size != first.target_size
                || record.target_sha256 != first.target_sha256
                || record.backup_root_identity != first.backup_root_identity
        })
    {
        return false;
    }
    for pair in records.windows(2) {
        let allowed = matches!(
            (pair[0].phase.as_str(), pair[1].phase.as_str()),
            ("prepared", "approval-consumed")
                | ("prepared", "backup-verified")
                | ("prepared", "rolled-back")
                | ("approval-consumed", "backup-verified")
                | ("approval-consumed", "rolled-back")
                | ("backup-verified", "delete-intent")
                | ("backup-verified", "rolled-back")
                | ("delete-intent", "delete-verified")
                | ("delete-intent", "rolled-back")
                | ("delete-verified", "committed")
        );
        if !allowed {
            return false;
        }
    }
    let mut backup_identity = None;
    for record in records {
        if matches!(record.phase.as_str(), "prepared" | "approval-consumed")
            && record.backup_identity.is_some()
        {
            return false;
        }
        if matches!(
            record.phase.as_str(),
            "backup-verified" | "delete-intent" | "delete-verified" | "committed"
        ) {
            let Some(current) = record.backup_identity.as_deref() else {
                return false;
            };
            if backup_identity.is_some_and(|value: &str| value != current) {
                return false;
            }
            backup_identity = Some(current);
        }
    }
    if records
        .iter()
        .skip(1)
        .any(|record| record.phase == "prepared")
    {
        return false;
    }
    let last = records.last().expect("records is non-empty");
    if last.phase == "committed" && records.len() < 4 {
        return false;
    }
    true
}

#[cfg(windows)]
fn validate_terminal_evidence(directory: &Path, record: &UninstallRecord) -> Result<(), String> {
    if record.phase == "committed" || record.backup_identity.is_some() {
        verify_persisted_backup(directory, record)?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn validate_terminal_evidence(_directory: &Path, _record: &UninstallRecord) -> Result<(), String> {
    Ok(())
}

fn current_record(directory: &Path) -> Result<UninstallRecord, String> {
    let records = read_records(directory)?;
    let record = records
        .last()
        .cloned()
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    if !record_directory_matches(directory, &record) || !valid_uninstall_history(&records) {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(record)
}

fn discover_recovery(state: &Path) -> Result<Option<UninstallRecord>, String> {
    let metadata = fs::symlink_metadata(state).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if metadata_is_reparse(&metadata) || !metadata.is_dir() {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut found = None;
    for (index, entry) in fs::read_dir(state)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?
        .enumerate()
    {
        if index >= 16 {
            return Err("RECOVERY_REQUIRED".into());
        }
        let entry = entry.map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_REQUIRED")?;
        if metadata_is_reparse(&metadata) || !metadata.is_dir() {
            return Err("RECOVERY_REQUIRED".into());
        }
        let record = current_record(&entry.path())?;
        if record.phase == "committed" || record.phase == "rolled-back" {
            validate_terminal_evidence(&entry.path(), &record)?;
            continue;
        }
        if found.is_some() {
            return Err("RECOVERY_REQUIRED".into());
        }
        found = Some(record);
    }
    Ok(found)
}

pub(crate) fn has_unfinished_uninstall(rename_state: &Path) -> Result<bool, String> {
    let state = rename_state
        .parent()
        .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?
        .join(UNINSTALL_DIRECTORY);
    match fs::symlink_metadata(&state) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => {}
        Ok(_) => return Err("RECOVERY_BLOCKED".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(_) => return Err("RECOVERY_BLOCKED".into()),
    }
    Ok(discover_recovery(&state)?.is_some())
}

fn mark_terminal(
    directory: &Path,
    record: &mut UninstallRecord,
    phase: &str,
) -> Result<(), String> {
    record.phase = phase.into();
    append_record(directory, record, false)
}

fn record_from_provenance(
    provenance: CommittedManualPakInstall,
    operation_id: String,
    backup_root_identity: String,
) -> Result<UninstallRecord, String> {
    let _ = target_leaf(&provenance.destination_ref)?;
    Ok(UninstallRecord {
        version: "palguard.manual-pak-uninstall.v1".into(),
        operation_id,
        install_operation_id: provenance.operation_id,
        candidate_root: provenance.candidate_root,
        root_identity: provenance.root_identity,
        paks_identity: provenance.paks_identity,
        target_ref: provenance.destination_ref,
        target_identity: provenance.published_identity,
        target_size: provenance.source_size,
        target_sha256: provenance.source_sha256,
        backup_root_identity,
        backup_identity: None,
        phase: "prepared".into(),
    })
}

#[cfg(windows)]
fn validate_target_handles(
    record: &UninstallRecord,
    paks: &File,
    target: &mut File,
) -> Result<(), String> {
    let expected_identity = transaction::identity_from_string(&record.target_identity)?;
    if transaction::query_ntfs_identity(paks).map_err(|_| "PAKS_IDENTITY_UNVERIFIED".to_string())?
        != transaction::identity_from_string(&record.paks_identity)?
    {
        return Err("PAKS_IDENTITY_CHANGED".into());
    }
    if transaction::query_ntfs_identity(target)
        .map_err(|_| "TARGET_IDENTITY_UNVERIFIED".to_string())?
        != expected_identity
    {
        return Err("TARGET_IDENTITY_CHANGED".into());
    }
    let metadata = target
        .metadata()
        .map_err(|_| "TARGET_IDENTITY_UNVERIFIED".to_string())?;
    if !metadata.is_file() || metadata.len() != record.target_size {
        return Err("TARGET_CONTENT_CHANGED".into());
    }
    let digest =
        transaction::digest_handle(target).map_err(|_| "TARGET_CONTENT_CHANGED".to_string())?;
    if digest_hex(&digest).eq_ignore_ascii_case(&record.target_sha256) == false {
        return Err("TARGET_CONTENT_CHANGED".into());
    }
    let parent_name = transaction::file_name_info(paks).map_err(|_| "PATH_UNSAFE".to_string())?;
    let file_name = transaction::file_name_info(target).map_err(|_| "PATH_UNSAFE".to_string())?;
    let leaf = target_leaf(&record.target_ref)?;
    let expected_path = format!(r"{}\{}", parent_name.trim_end_matches('\\'), leaf);
    if !file_name.eq_ignore_ascii_case(&expected_path) {
        return Err("TARGET_PATH_CHANGED".into());
    }
    Ok(())
}

#[cfg(windows)]
fn open_current_target(
    record: &UninstallRecord,
) -> Result<(File, File, transaction::NtfsFileIdentity), String> {
    let root = PathBuf::from(&record.candidate_root);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let _boundary = transaction::lock_directories(&[&root, &paks_path])?;
    let (_, root_identity) = transaction::open_verified_directory(&root)?;
    if transaction::identity_string(&root_identity) != record.root_identity {
        return Err("ROOT_IDENTITY_CHANGED".into());
    }
    let (paks, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    if transaction::identity_string(&paks_identity) != record.paks_identity {
        return Err("PAKS_IDENTITY_CHANGED".into());
    }
    let target_path = paks_path.join(target_leaf(&record.target_ref)?);
    let mut target = transaction::open_exclusive_regular(&target_path)
        .map_err(|_| "TARGET_NOT_PRESENT_OR_UNSAFE".to_string())?;
    validate_target_handles(record, &paks, &mut target)?;
    let identity = transaction::query_ntfs_identity(&target)
        .map_err(|_| "TARGET_IDENTITY_UNVERIFIED".to_string())?;
    Ok((paks, target, identity))
}

#[cfg(not(windows))]
fn open_current_target(
    _record: &UninstallRecord,
) -> Result<(File, File, transaction::NtfsFileIdentity), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn execute_windows(
    directory: &Path,
    mut record: UninstallRecord,
) -> Result<ManualPakUninstallResponse, String> {
    let (paks, mut target, _) =
        open_current_target(&record).map_err(|_| "TARGET_CHANGED_SINCE_PREVIEW".to_string())?;
    let (tx_parent, tx_identity) = transaction::open_verified_directory(directory)?;
    if transaction::identity_string(&tx_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = transaction::open_relative_regular(&tx_parent, "backup.bin", true, true)
        .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    let copied = transaction::copy_handle(&mut target, &mut backup)
        .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    let digest =
        transaction::digest_handle(&mut backup).map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
    if copied.bytes_copied != record.target_size
        || digest_hex(&digest).eq_ignore_ascii_case(&record.target_sha256) == false
        || backup.metadata().map_err(|_| "BACKUP_VERIFY_FAILED")?.len() != record.target_size
    {
        let _ = mark_terminal(directory, &mut record, "rolled-back");
        return Ok(response(
            "rolled-back",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["BACKUP_VERIFY_FAILED".into(), "ROLLED_BACK".into()],
        ));
    }
    record.backup_identity = Some(transaction::identity_string(
        &transaction::query_ntfs_identity(&backup)
            .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?,
    ));
    mark_terminal(directory, &mut record, "backup-verified")?;
    if let Some(blocker) = uninstall_process_blocker() {
        mark_terminal(directory, &mut record, "rolled-back")?;
        return Ok(response(
            "rolled-back",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![blocker, "ROLLED_BACK".into()],
        ));
    }
    validate_target_handles(&record, &paks, &mut target)
        .map_err(|_| "TARGET_CHANGED_BEFORE_DELETE".to_string())?;
    mark_terminal(directory, &mut record, "delete-intent")?;
    let leaf = target_leaf(&record.target_ref)?;
    let expected_identity = transaction::identity_from_string(&record.target_identity)?;
    let expected_digest = parse_digest(&record.target_sha256)?;
    if transaction::delete_held_file_if_identity(
        &target,
        &paks,
        &leaf,
        &expected_identity,
        record.target_size,
        &expected_digest,
    )
    .is_err()
    {
        return Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["DELETE_FAILED_RECOVERY_REQUIRED".into()],
        ));
    }
    drop(target);
    let target_path = PathBuf::from(&record.candidate_root)
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join(&leaf);
    match fs::symlink_metadata(&target_path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Ok(_) => {
            return Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec!["UNEXPECTED_REPLACEMENT_RECOVERY_REQUIRED".into()],
            ))
        }
        Err(_) => {
            return Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec!["DELETE_VERIFY_FAILED".into(), "RECOVERY_REQUIRED".into()],
            ))
        }
    }
    mark_terminal(directory, &mut record, "delete-verified")?;
    mark_terminal(directory, &mut record, "committed")?;
    Ok(response(
        "committed",
        Some(record.operation_id.clone()),
        Some(&record),
        false,
        vec!["RESCAN_REQUIRED".into()],
    ))
}

#[cfg(not(windows))]
fn execute_windows(
    _directory: &Path,
    _record: UninstallRecord,
) -> Result<ManualPakUninstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(test)]
fn uninstall_process_blocker() -> Option<String> {
    None
}

#[cfg(not(test))]
fn uninstall_process_blocker() -> Option<String> {
    process_blocker()
}

fn peer_recovery_blocked(state_directory: &Path) -> Result<bool, String> {
    let parent = state_directory
        .parent()
        .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
    let rename_state = parent.join("manual-pak-disable-v1");
    Ok(
        crate::manual_pak_write::real_recovery_blocks_new_operation(&rename_state)
            || manual_pak_batch::has_unfinished_batch(&rename_state)?
            || manual_pak_install::has_unfinished_install(&rename_state)?,
    )
}

fn provenance_matches_record(
    provenance: &CommittedManualPakInstall,
    record: &UninstallRecord,
) -> bool {
    provenance.operation_id == record.install_operation_id
        && provenance.candidate_root == record.candidate_root
        && provenance.root_identity == record.root_identity
        && provenance.paks_identity == record.paks_identity
        && provenance.destination_ref == record.target_ref
        && provenance.published_identity == record.target_identity
        && provenance.source_size == record.target_size
        && provenance
            .source_sha256
            .eq_ignore_ascii_case(&record.target_sha256)
}

fn revalidate_pm12a_provenance(
    pending: &PendingManualPakUninstall,
    record: &UninstallRecord,
) -> Result<(), String> {
    let parent = pending
        .state_directory
        .parent()
        .ok_or_else(|| "PROVENANCE_INVALID".to_string())?;
    let rename_state = parent.join("manual-pak-disable-v1");
    let install_state = manual_pak_install::install_state_directory_from_state(&rename_state)
        .map_err(|_| "PROVENANCE_INVALID".to_string())?;
    let provenance = manual_pak_install::committed_install_provenance(
        &install_state,
        &record.install_operation_id,
    )
    .map_err(|_| "PROVENANCE_INVALID".to_string())?;
    if provenance_matches_record(&provenance, record) {
        Ok(())
    } else {
        Err("PROVENANCE_CHANGED".into())
    }
}

#[cfg(windows)]
fn restore_from_verified_backup(
    directory: &Path,
    record: &mut UninstallRecord,
) -> Result<(), String> {
    let root = PathBuf::from(&record.candidate_root);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let _boundary = transaction::lock_directories(&[&root, &paks_path, directory])?;
    let (_, root_identity) = transaction::open_verified_directory(&root)?;
    if transaction::identity_string(&root_identity) != record.root_identity {
        return Err("ROOT_IDENTITY_CHANGED".into());
    }
    let (paks, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    if transaction::identity_string(&paks_identity) != record.paks_identity {
        return Err("PAKS_IDENTITY_CHANGED".into());
    }
    let target_path = paks_path.join(target_leaf(&record.target_ref)?);
    if fs::symlink_metadata(&target_path).is_ok() {
        return Err("RESTORE_COLLISION".into());
    }
    let (tx_parent, tx_identity) = transaction::open_verified_directory(directory)?;
    if transaction::identity_string(&tx_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = transaction::open_relative_regular(&tx_parent, "backup.bin", false, false)
        .map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?;
    let backup_identity = transaction::query_ntfs_identity(&backup)
        .map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?;
    let persisted_backup_identity = transaction::identity_string(&backup_identity);
    if record.backup_identity.as_deref() != Some(persisted_backup_identity.as_str()) {
        return Err("RECOVERY_BACKUP_IDENTITY_CHANGED".into());
    }
    let digest = transaction::digest_handle(&mut backup)
        .map_err(|_| "BACKUP_INTEGRITY_FAILED".to_string())?;
    if backup
        .metadata()
        .map_err(|_| "BACKUP_INTEGRITY_FAILED")?
        .len()
        != record.target_size
        || digest_hex(&digest).eq_ignore_ascii_case(&record.target_sha256) == false
    {
        return Err("BACKUP_INTEGRITY_FAILED".into());
    }
    let staging_name = format!(
        ".{}.palguard-{}.restore",
        target_leaf(&record.target_ref)?,
        record.operation_id
    );
    let mut staging = match transaction::open_relative_regular(&paks, &staging_name, true, true) {
        Ok(file) => file,
        Err(_) => transaction::open_relative_regular(&paks, &staging_name, true, false)
            .map_err(|_| "RESTORE_STAGING_COLLISION".to_string())?,
    };
    let mut stage_digest = transaction::digest_handle(&mut staging)
        .map_err(|_| "RESTORE_STAGING_VERIFY_FAILED".to_string())?;
    if staging
        .metadata()
        .map_err(|_| "RESTORE_STAGING_VERIFY_FAILED")?
        .len()
        == 0
    {
        let copied = transaction::copy_handle(&mut backup, &mut staging)
            .map_err(|_| "RESTORE_STAGING_COPY_FAILED".to_string())?;
        if copied.bytes_copied != record.target_size {
            return Err("RESTORE_STAGING_VERIFY_FAILED".into());
        }
        stage_digest = copied.digest;
    }
    if staging
        .metadata()
        .map_err(|_| "RESTORE_STAGING_VERIFY_FAILED")?
        .len()
        != record.target_size
        || stage_digest != parse_digest(&record.target_sha256)?
    {
        return Err("RESTORE_STAGING_VERIFY_FAILED".into());
    }
    transaction::rename_held_source_no_replace(&staging, &paks, &target_leaf(&record.target_ref)?)
        .map_err(|_| "RESTORE_COLLISION".to_string())?;
    drop(staging);
    let mut restored = transaction::open_exclusive_regular(&target_path)
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    let metadata = restored
        .metadata()
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    let restored_digest = transaction::digest_handle(&mut restored)
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    if !metadata.is_file()
        || metadata.len() != record.target_size
        || restored_digest != parse_digest(&record.target_sha256)?
    {
        return Err("RESTORE_POST_VERIFY_FAILED".into());
    }
    Ok(())
}

#[cfg(windows)]
fn verify_persisted_backup(directory: &Path, record: &UninstallRecord) -> Result<(), String> {
    let (tx_parent, tx_identity) = transaction::open_verified_directory(directory)?;
    if transaction::identity_string(&tx_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = transaction::open_relative_regular(&tx_parent, "backup.bin", false, false)
        .map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?;
    let backup_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(&backup)
            .map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?,
    );
    if record.backup_identity.as_deref() != Some(backup_identity.as_str()) {
        return Err("RECOVERY_BACKUP_IDENTITY_CHANGED".into());
    }
    if backup
        .metadata()
        .map_err(|_| "BACKUP_INTEGRITY_FAILED")?
        .len()
        != record.target_size
        || digest_hex(
            &transaction::digest_handle(&mut backup)
                .map_err(|_| "BACKUP_INTEGRITY_FAILED".to_string())?,
        )
        .eq_ignore_ascii_case(&record.target_sha256)
            == false
    {
        return Err("BACKUP_INTEGRITY_FAILED".into());
    }
    Ok(())
}

#[cfg(not(windows))]
fn verify_persisted_backup(_directory: &Path, _record: &UninstallRecord) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(not(windows))]
fn restore_from_verified_backup(
    _directory: &Path,
    _record: &mut UninstallRecord,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn recover_windows(
    directory: &Path,
    mut record: UninstallRecord,
) -> Result<ManualPakUninstallResponse, String> {
    match record.phase.as_str() {
        "prepared" | "approval-consumed" | "backup-verified" => {
            let target = open_current_target(&record);
            if target.is_ok() {
                mark_terminal(directory, &mut record, "rolled-back")?;
                return Ok(response(
                    "recovery-completed",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec!["RECOVERY_COMPLETED_RESCAN_REQUIRED".into()],
                ));
            }
            return Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec!["TARGET_STATE_AMBIGUOUS".into(), "RECOVERY_REQUIRED".into()],
            ));
        }
        "delete-intent" => {
            let root = PathBuf::from(&record.candidate_root);
            let target_path = root
                .join("Pal")
                .join("Content")
                .join("Paks")
                .join(target_leaf(&record.target_ref)?);
            match fs::symlink_metadata(&target_path) {
                Ok(_) => {
                    if open_current_target(&record).is_ok() {
                        mark_terminal(directory, &mut record, "rolled-back")?;
                        return Ok(response(
                            "recovery-completed",
                            Some(record.operation_id.clone()),
                            Some(&record),
                            false,
                            vec!["RECOVERY_COMPLETED_RESCAN_REQUIRED".into()],
                        ));
                    }
                    return Ok(response(
                        "recovery-required",
                        Some(record.operation_id.clone()),
                        Some(&record),
                        false,
                        vec!["TARGET_IDENTITY_CHANGED".into(), "RECOVERY_REQUIRED".into()],
                    ));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => {
                    return Ok(response(
                        "recovery-required",
                        Some(record.operation_id.clone()),
                        Some(&record),
                        false,
                        vec!["TARGET_STATE_AMBIGUOUS".into(), "RECOVERY_REQUIRED".into()],
                    ))
                }
            }
            match restore_from_verified_backup(directory, &mut record) {
                Ok(()) => {
                    mark_terminal(directory, &mut record, "rolled-back")?;
                    Ok(response(
                        "recovery-completed",
                        Some(record.operation_id.clone()),
                        Some(&record),
                        false,
                        vec!["ROLLED_BACK_RESCAN_REQUIRED".into()],
                    ))
                }
                Err(error) => Ok(response(
                    "recovery-required",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec![error, "RECOVERY_REQUIRED".into()],
                )),
            }
        }
        "delete-verified" => {
            if let Err(error) = verify_persisted_backup(directory, &record) {
                return Ok(response(
                    "recovery-required",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec![error, "RECOVERY_REQUIRED".into()],
                ));
            }
            let root = PathBuf::from(&record.candidate_root);
            let target_path = root
                .join("Pal")
                .join("Content")
                .join("Paks")
                .join(target_leaf(&record.target_ref)?);
            match fs::symlink_metadata(target_path) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    mark_terminal(directory, &mut record, "committed")?;
                    Ok(response(
                        "committed",
                        Some(record.operation_id.clone()),
                        Some(&record),
                        false,
                        vec!["RESCAN_REQUIRED".into()],
                    ))
                }
                _ => Ok(response(
                    "recovery-required",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec![
                        "DELETE_VERIFICATION_INVALID".into(),
                        "RECOVERY_REQUIRED".into(),
                    ],
                )),
            }
        }
        _ => Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["RECOVERY_REQUIRED".into()],
        )),
    }
}

#[cfg(not(windows))]
fn recover_windows(
    _directory: &Path,
    _record: UninstallRecord,
) -> Result<ManualPakUninstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

pub(crate) fn prepare_manual_pak_uninstall<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareManualPakUninstallRequest,
) -> Result<ManualPakUninstallResponse, String> {
    let rename_state = transaction_state_directory(app)?;
    prepare_manual_pak_uninstall_at_state(state, request, rename_state)
}

pub(crate) fn prepare_manual_pak_uninstall_at_state(
    state: &ManualPakWriteState,
    request: PrepareManualPakUninstallRequest,
    rename_state: PathBuf,
) -> Result<ManualPakUninstallResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_operation_id(&request.install_operation_id) {
        return Err("INVALID_REQUEST".into());
    }
    if state.single_pending()?
        || state
            .batch_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .batch_install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .batch_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .logic_mod_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .logic_mod_update_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
    {
        return Ok(response(
            "blocked",
            None,
            None,
            false,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    if crate::manual_pak_write::real_recovery_blocks_new_operation(&rename_state)
        || manual_pak_batch::has_unfinished_batch(&rename_state)?
        || manual_pak_install::has_unfinished_install(&rename_state)?
        || manual_pak_batch_install::has_unfinished_batch_install(&rename_state)?
        || crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(&rename_state)?
        || crate::logic_mod_uninstall::has_unfinished_logic_mod_uninstall(&rename_state)?
        || has_unfinished_uninstall(&rename_state)?
    {
        return Ok(response(
            "blocked",
            None,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    let state_directory = ensure_uninstall_state_directory(&rename_state)?;
    if let Some(recovery) = discover_recovery(&state_directory)? {
        *state
            .uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingManualPakUninstall {
            operation_id: recovery.operation_id.clone(),
            state_directory: state_directory.clone(),
            recovery: true,
        });
        return Ok(response(
            "recovery-required",
            Some(recovery.operation_id.clone()),
            Some(&recovery),
            true,
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    if let Some(blocker) = uninstall_process_blocker() {
        return Ok(response("blocked", None, None, false, vec![blocker]));
    }
    let provenance_state = manual_pak_install::install_state_directory_from_state(&rename_state)?;
    let provenance = match manual_pak_install::committed_install_provenance(
        &provenance_state,
        &request.install_operation_id,
    ) {
        Ok(value) => value,
        Err(error) => {
            return Ok(response(
                "blocked",
                None,
                None,
                false,
                vec![error, "FAIL_CLOSED_NO_DELETE".into()],
            ))
        }
    };
    let operation_id = next_operation_id();
    let mut record = record_from_provenance(provenance, operation_id.clone(), String::new())?;
    if open_current_target(&record).is_err() {
        return Ok(response(
            "blocked",
            None,
            Some(&record),
            false,
            vec![
                "TARGET_NOT_PRESENT_OR_IDENTITY_MISMATCH".into(),
                "FAIL_CLOSED_NO_DELETE".into(),
            ],
        ));
    }
    let directory = create_operation_directory(&state_directory, &operation_id)?;
    let (_, backup_root_identity) = transaction::open_verified_directory(&directory)?;
    record.backup_root_identity = transaction::identity_string(&backup_root_identity);
    append_record(&directory, &record, true)?;
    *state
        .uninstall_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingManualPakUninstall {
        operation_id: operation_id.clone(),
        state_directory,
        recovery: false,
    });
    Ok(response(
        "prepared",
        Some(operation_id),
        Some(&record),
        true,
        Vec::new(),
    ))
}

pub(crate) fn execute_manual_pak_uninstall(
    state: &ManualPakWriteState,
    request: ExecuteManualPakUninstallRequest,
) -> Result<ManualPakUninstallResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_operation_id(&request.operation_id)
        || !request.approved
        || parse_digest(&request.approval_digest).is_err()
    {
        return Err("APPROVAL_REQUIRED".into());
    }
    let pending = {
        let pending_guard = state
            .uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
        let pending = pending_guard
            .as_ref()
            .ok_or_else(|| "NO_PENDING_UNINSTALL".to_string())?;
        if pending.operation_id != request.operation_id {
            return Err("APPROVAL_BINDING_MISMATCH".into());
        }
        let directory = operation_directory(&pending.state_directory, &pending.operation_id)?;
        let record = current_record(&directory)?;
        if approval_digest(&record) != request.approval_digest {
            return Err("APPROVAL_BINDING_MISMATCH".into());
        }
        pending.clone()
    };
    state
        .uninstall_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?
        .take()
        .ok_or_else(|| "NO_PENDING_UNINSTALL".to_string())?;
    let directory = operation_directory(&pending.state_directory, &pending.operation_id)?;
    let record = current_record(&directory)?;
    if let Err(error) = revalidate_pm12a_provenance(&pending, &record) {
        return Ok(response(
            "blocked",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![error, "FAIL_CLOSED_NO_DELETE".into()],
        ));
    }
    if pending.recovery {
        return recover_windows(&directory, record);
    }
    if let Some(blocker) = uninstall_process_blocker() {
        return Ok(response(
            "blocked",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![blocker],
        ));
    }
    if peer_recovery_blocked(&pending.state_directory)? {
        return Ok(response(
            "blocked",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    let mut approval_record = record.clone();
    mark_terminal(&directory, &mut approval_record, "approval-consumed")?;
    execute_windows(&directory, approval_record)
}

#[tauri::command(rename = "prepare_manual_pak_uninstall")]
pub(crate) fn prepare_manual_pak_uninstall_command(
    app: AppHandle,
    state: State<'_, ManualPakWriteState>,
    request: PrepareManualPakUninstallRequest,
) -> Result<ManualPakUninstallResponse, String> {
    prepare_manual_pak_uninstall(&app, &state, request)
}

#[tauri::command(rename = "execute_manual_pak_uninstall")]
pub(crate) fn execute_manual_pak_uninstall_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteManualPakUninstallRequest,
) -> Result<ManualPakUninstallResponse, String> {
    execute_manual_pak_uninstall(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(phase: &str) -> UninstallRecord {
        UninstallRecord {
            version: "palguard.manual-pak-uninstall.v1".into(),
            operation_id: "pm12b-uninstall-1".into(),
            install_operation_id: "pm12-install-1".into(),
            candidate_root: r"C:\Palworld".into(),
            root_identity: r#"{"volumeSerial":1,"fileId":2,"creationTime":3}"#.into(),
            paks_identity: r#"{"volumeSerial":1,"fileId":4,"creationTime":5}"#.into(),
            target_ref: r"Pal\Content\Paks\Cool.pak".into(),
            target_identity: r#"{"volumeSerial":1,"fileId":6,"creationTime":7}"#.into(),
            target_size: 4,
            target_sha256: "aa".repeat(32),
            backup_root_identity: r#"{"volumeSerial":1,"fileId":8,"creationTime":9}"#.into(),
            backup_identity: None,
            phase: phase.into(),
        }
    }

    #[test]
    fn only_exact_single_pak_destination_is_valid() {
        assert_eq!(
            target_leaf(r"Pal\Content\Paks\Cool.pak").unwrap(),
            "Cool.pak"
        );
        assert!(target_leaf(r"Pal\Content\Paks\Cool.pak.disabled").is_err());
        assert!(target_leaf(r"Pal\Content\Paks\..\Other.pak").is_err());
        assert!(valid_record_shape(&record("prepared")));
    }

    #[test]
    fn phase_and_provenance_shape_fail_closed() {
        let mut value = record("prepared");
        value.target_identity.clear();
        assert!(!valid_record_shape(&value));
        let mut value = record("prepared");
        value.phase = "committed".into();
        assert!(valid_record_shape(&value));
        value.target_sha256 = "not-a-digest".into();
        assert!(!valid_record_shape(&value));
    }

    #[test]
    fn approval_digest_binds_action_operation_target_and_identity() {
        let value = record("prepared");
        let digest = approval_digest(&value);
        let mut changed = value.clone();
        changed.target_ref = r"Pal\Content\Paks\Other.pak".into();
        assert_ne!(approval_digest(&changed), digest);
        changed = value.clone();
        changed.target_identity = r#"{"volumeSerial":9,"fileId":8,"creationTime":7}"#.into();
        assert_ne!(approval_digest(&changed), digest);
        changed = value.clone();
        changed.operation_id = "pm12b-uninstall-other".into();
        assert_ne!(approval_digest(&changed), digest);
        changed = value.clone();
        changed.target_size = 5;
        assert_ne!(approval_digest(&changed), digest);
    }

    #[test]
    fn provenance_mismatch_is_rejected_without_path_reconstruction() {
        let value = record("prepared");
        let provenance = CommittedManualPakInstall {
            operation_id: value.install_operation_id.clone(),
            candidate_root: value.candidate_root.clone(),
            root_identity: value.root_identity.clone(),
            paks_identity: value.paks_identity.clone(),
            destination_ref: value.target_ref.clone(),
            published_identity: value.target_identity.clone(),
            source_size: value.target_size,
            source_sha256: value.target_sha256.clone(),
        };
        assert!(provenance_matches_record(&provenance, &value));
        let mut changed = value.clone();
        changed.target_ref = r"Pal\Content\Paks\Other.pak".into();
        assert!(!provenance_matches_record(&provenance, &changed));
        changed = value.clone();
        changed.root_identity = r#"{"volumeSerial":9,"fileId":8,"creationTime":7}"#.into();
        assert!(!provenance_matches_record(&provenance, &changed));
    }

    #[test]
    fn recovery_history_rejects_phase_skips_and_backup_gaps() {
        let prepared = record("prepared");
        let mut committed = prepared.clone();
        committed.phase = "committed".into();
        assert!(!valid_uninstall_history(&[prepared.clone(), committed]));

        let mut backup_verified = prepared;
        backup_verified.phase = "backup-verified".into();
        assert!(!valid_uninstall_history(&[backup_verified]));
    }

    #[test]
    fn recovery_discovery_ignores_only_terminal_records() {
        let base = std::env::temp_dir().join(format!("palguard-pm12b-{}", next_operation_id()));
        fs::create_dir_all(&base).unwrap();
        let directory = base.join("pm12b-uninstall-1");
        fs::create_dir_all(&directory).unwrap();
        let prepared = record("prepared");
        append_record(&directory, &prepared, true).unwrap();
        let rolled_back = record("rolled-back");
        append_record(&directory, &rolled_back, false).unwrap();
        assert_eq!(discover_recovery(&base).unwrap(), None);
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn semantically_invalid_terminal_history_blocks_recovery_discovery() {
        let base =
            std::env::temp_dir().join(format!("palguard-pm12b-corrupt-{}", next_operation_id()));
        let directory = base.join("pm12b-uninstall-1");
        fs::create_dir_all(&directory).unwrap();
        let prepared = record("prepared");
        append_record(&directory, &prepared, true).unwrap();
        let mut committed = prepared;
        committed.phase = "committed".into();
        append_record(&directory, &committed, false).unwrap();
        assert_eq!(discover_recovery(&base).unwrap_err(), "RECOVERY_REQUIRED");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    fn windows_fixture() -> (PathBuf, PathBuf, UninstallRecord) {
        let base =
            std::env::temp_dir().join(format!("palguard-pm12b-fixture-{}", next_operation_id()));
        let root = base.join("Palworld");
        let paks_path = root.join(r"Pal\Content\Paks");
        let state = base.join("state").join("pm12b-uninstall-1");
        let operation = "pm12b-uninstall-1";
        fs::create_dir_all(&paks_path).unwrap();
        fs::create_dir_all(&state).unwrap();
        let target_path = paks_path.join("Cool.pak");
        fs::write(&target_path, b"cool-pak").unwrap();
        let (_, root_identity) = transaction::open_verified_directory(&root).unwrap();
        let (_, paks_identity) = transaction::open_verified_directory(&paks_path).unwrap();
        let mut target = transaction::open_exclusive_regular(&target_path).unwrap();
        let target_identity = transaction::query_ntfs_identity(&target).unwrap();
        let target_digest = transaction::digest_handle(&mut target).unwrap();
        let (_, backup_root_identity) = transaction::open_verified_directory(&state).unwrap();
        let record = UninstallRecord {
            version: "palguard.manual-pak-uninstall.v1".into(),
            operation_id: operation.into(),
            install_operation_id: "pm12-install-1".into(),
            candidate_root: root.to_string_lossy().into_owned(),
            root_identity: transaction::identity_string(&root_identity),
            paks_identity: transaction::identity_string(&paks_identity),
            target_ref: r"Pal\Content\Paks\Cool.pak".into(),
            target_identity: transaction::identity_string(&target_identity),
            target_size: 8,
            target_sha256: digest_hex(&target_digest),
            backup_root_identity: transaction::identity_string(&backup_root_identity),
            backup_identity: None,
            phase: "prepared".into(),
        };
        append_record(&state, &record, true).unwrap();
        (base, state, record)
    }

    #[cfg(windows)]
    #[test]
    fn exact_delete_requires_current_identity_and_keeps_verified_backup() {
        let (base, state, record) = windows_fixture();
        let result = execute_windows(&state, record).unwrap();
        assert_eq!(result.status, "committed");
        assert!(!base.join(r"Palworld\Pal\Content\Paks\Cool.pak").exists());
        assert_eq!(fs::read(state.join("backup.bin")).unwrap(), b"cool-pak");
        assert_eq!(current_record(&state).unwrap().phase, "committed");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn backup_tamper_is_rejected_by_terminal_evidence_validation() {
        let (base, state, record) = fixture_with_verified_backup();
        fs::write(state.join("backup.bin"), b"tampered").unwrap();
        assert!(verify_persisted_backup(&state, &record).is_err());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn crash_before_delete_closes_without_mutation() {
        let (base, state, mut record) = windows_fixture();
        let target = base.join(r"Palworld\Pal\Content\Paks\Cool.pak");
        let backup = state.join("backup.bin");
        fs::copy(&target, &backup).unwrap();
        let backup_file = transaction::open_exclusive_regular(&backup).unwrap();
        record.backup_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&backup_file).unwrap(),
        ));
        drop(backup_file);
        record.phase = "backup-verified".into();
        append_record(&state, &record, false).unwrap();
        let result = recover_windows(&state, record).unwrap();
        assert_eq!(result.status, "recovery-completed");
        assert!(target.exists());
        assert_eq!(current_record(&state).unwrap().phase, "rolled-back");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn replacement_identity_is_rejected_before_delete() {
        let (base, state, record) = windows_fixture();
        let target = base.join(r"Palworld\Pal\Content\Paks\Cool.pak");
        fs::remove_file(&target).unwrap();
        fs::write(&target, b"replacement").unwrap();
        assert_eq!(
            execute_windows(&state, record).unwrap_err(),
            "TARGET_CHANGED_SINCE_PREVIEW"
        );
        assert_eq!(fs::read(&target).unwrap(), b"replacement");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    fn fixture_with_verified_backup() -> (PathBuf, PathBuf, UninstallRecord) {
        let (base, state, mut record) = windows_fixture();
        let target = base.join(r"Palworld\Pal\Content\Paks\Cool.pak");
        let backup = state.join("backup.bin");
        fs::copy(&target, &backup).unwrap();
        let backup_file = transaction::open_exclusive_regular(&backup).unwrap();
        record.backup_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&backup_file).unwrap(),
        ));
        drop(backup_file);
        record.phase = "backup-verified".into();
        append_record(&state, &record, false).unwrap();
        record.phase = "delete-intent".into();
        append_record(&state, &record, false).unwrap();
        fs::remove_file(&target).unwrap();
        (base, state, record)
    }

    #[cfg(windows)]
    #[test]
    fn delete_boundary_recovery_restores_after_delete_before_verification() {
        let (base, state, record) = fixture_with_verified_backup();
        let result = recover_windows(&state, record).unwrap();
        assert_eq!(result.status, "recovery-completed");
        assert_eq!(
            fs::read(base.join(r"Palworld\Pal\Content\Paks\Cool.pak")).unwrap(),
            b"cool-pak"
        );
        assert_eq!(current_record(&state).unwrap().phase, "rolled-back");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn delete_verified_recovery_commits_after_absence_recheck() {
        let (base, state, mut record) = fixture_with_verified_backup();
        record.phase = "delete-verified".into();
        append_record(&state, &record, false).unwrap();
        let result = recover_windows(&state, record).unwrap();
        assert_eq!(result.status, "committed");
        assert_eq!(current_record(&state).unwrap().phase, "committed");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn restore_collision_fails_closed_without_overwrite() {
        let (base, state, record) = fixture_with_verified_backup();
        let target = base.join(r"Palworld\Pal\Content\Paks\Cool.pak");
        fs::write(&target, b"unexpected").unwrap();
        let result = recover_windows(&state, record).unwrap();
        assert_eq!(result.status, "recovery-required");
        assert_eq!(fs::read(&target).unwrap(), b"unexpected");
        fs::remove_dir_all(base).unwrap();
    }
}
