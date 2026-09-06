//! PM-12: the deliberately narrow SINGLE_MANUAL_PAK_INSTALL operation.
//!
//! The renderer supplies only two untrusted locators.  This module derives the
//! destination, owns the operation-specific journal, and revalidates every
//! identity at the execute boundary.  It does not implement batch, overwrite,
//! update, uninstall, archive, LogicMods, or configuration mutation.

use crate::manual_pak_batch;
#[cfg(not(test))]
use crate::manual_pak_write::process_blocker;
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
use tauri::{AppHandle, State};

const INSTALL_DIRECTORY: &str = "manual-pak-install-v1";
const JOURNAL_NAME: &str = "journal.jsonl";
const MAX_JOURNAL_BYTES: u64 = 256 * 1024;
static INSTALL_COUNTER: AtomicU64 = AtomicU64::new(0);

fn install_process_blocker() -> Option<String> {
    #[cfg(test)]
    {
        // Unit tests use synthetic temp roots; the host tasklist command is
        // not part of the install transaction proof and is denied in some
        // restricted test runners. Production always uses the shared gate.
        None
    }
    #[cfg(not(test))]
    {
        process_blocker()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareManualPakInstallRequest {
    pub candidate_root: String,
    pub source_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteManualPakInstallRequest {
    pub operation_id: String,
    pub approved: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualPakInstallResponse {
    pub status: String,
    pub action_kind: String,
    pub operation_id: Option<String>,
    pub source_ref: Option<String>,
    pub destination_ref: Option<String>,
    pub source_size: Option<u64>,
    pub source_sha256: Option<String>,
    pub ownership: &'static str,
    pub runtime_effect: &'static str,
    pub compatibility: &'static str,
    pub approval_required: bool,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingManualPakInstall {
    pub(crate) operation_id: String,
    pub(crate) state_directory: PathBuf,
    pub(crate) recovery: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct InstallRecord {
    version: String,
    operation_id: String,
    candidate_root: String,
    source_path: String,
    root_identity: String,
    paks_identity: String,
    source_identity: String,
    source_size: u64,
    source_sha256: String,
    backup_root_identity: String,
    destination_ref: String,
    staging_name: String,
    staging_identity: Option<String>,
    published_identity: Option<String>,
    backup_identity: Option<String>,
    phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FreshEvidence {
    root_identity: String,
    paks_identity: String,
    source_identity: String,
    source_size: u64,
    source_sha256: String,
}

fn response(
    status: &str,
    operation_id: Option<String>,
    record: Option<&InstallRecord>,
    approval_required: bool,
    blockers: Vec<String>,
) -> ManualPakInstallResponse {
    ManualPakInstallResponse {
        status: status.into(),
        action_kind: "single-manual-pak-install".into(),
        operation_id,
        source_ref: record.map(|value| value.source_path.clone()),
        destination_ref: record.map(|value| value.destination_ref.clone()),
        source_size: record.map(|value| value.source_size),
        source_sha256: record.map(|value| value.source_sha256.clone()),
        ownership: "unverified",
        runtime_effect: "unverified",
        compatibility: "unverified",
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
    let counter = INSTALL_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm12-install-{timestamp:x}-{counter:x}")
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

fn source_name(source_path: &Path) -> Result<String, String> {
    let name = source_path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "SOURCE_NAME_INVALID".to_string())?;
    let lower = name.to_ascii_lowercase();
    if name.is_empty()
        || name.len() > 240
        || name.contains(['\\', '/', ':'])
        || !lower.ends_with(".pak")
        || lower.ends_with(".pak.disabled")
        || name.eq_ignore_ascii_case("Pal-Windows.pak")
    {
        return Err(if name.eq_ignore_ascii_case("Pal-Windows.pak") {
            "PROTECTED_SOURCE".into()
        } else {
            "SOURCE_MUST_BE_SINGLE_PAK".into()
        });
    }
    Ok(name.into())
}

fn destination_ref(name: &str) -> String {
    format!(r"Pal\Content\Paks\{name}")
}

fn staging_name(name: &str, operation_id: &str) -> String {
    format!(".{name}.palguard-{operation_id}.staging")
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

fn install_state_directory(app: &AppHandle) -> Result<PathBuf, String> {
    let existing = transaction_state_directory(app)?;
    let parent = existing
        .parent()
        .ok_or_else(|| "TRANSACTION_STATE_UNSAFE".to_string())?;
    let directory = parent.join(INSTALL_DIRECTORY);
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

fn append_record(directory: &Path, record: &InstallRecord, create: bool) -> Result<(), String> {
    let bytes = serde_json::to_vec(record).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    #[cfg(not(windows))]
    let path = directory.join(JOURNAL_NAME);
    #[cfg(windows)]
    let mut file = {
        let (directory_handle, _) = transaction::open_verified_directory(directory)?;
        let mut file =
            transaction::open_relative_regular(&directory_handle, JOURNAL_NAME, true, create)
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
            .open(&path)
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

fn read_records(directory: &Path) -> Result<Vec<InstallRecord>, String> {
    #[cfg(not(windows))]
    let path = directory.join(JOURNAL_NAME);
    #[cfg(windows)]
    let mut file = {
        let (directory_handle, _) = transaction::open_verified_directory(directory)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        transaction::open_relative_regular(&directory_handle, JOURNAL_NAME, false, false)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?
    };
    #[cfg(not(windows))]
    let mut file = File::open(&path).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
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
        let record: InstallRecord =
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

fn record_directory_matches(directory: &Path, record: &InstallRecord) -> bool {
    directory
        .file_name()
        .and_then(|value| value.to_str())
        .is_some_and(|name| name == record.operation_id)
}

fn valid_record_shape(record: &InstallRecord) -> bool {
    let destination_suffix = record
        .destination_ref
        .strip_prefix(r"Pal\Content\Paks\")
        .unwrap_or_default();
    record.version == "palguard.manual-pak-install.v1"
        && valid_operation_id(&record.operation_id)
        && valid_text(&record.candidate_root, 32_768)
        && valid_text(&record.source_path, 32_768)
        && record.source_size > 0
        && parse_digest(&record.source_sha256).is_ok()
        && !destination_suffix.is_empty()
        && !destination_suffix.contains(['\\', '/', ':'])
        && !record.staging_name.is_empty()
        && record.staging_name.starts_with('.')
        && record.staging_name.contains(&record.operation_id)
        && !record.staging_name.contains(['\\', '/', ':'])
        && !record.staging_name.ends_with(".pak")
        && !record.staging_name.ends_with(".pak.disabled")
        && matches!(
            record.phase.as_str(),
            "prepared"
                | "backup-verified"
                | "staging-created"
                | "staging-verified"
                | "published"
                | "verified"
                | "committed"
                | "rolled-back"
        )
}

fn current_record(directory: &Path) -> Result<InstallRecord, String> {
    let record = read_records(directory)?
        .pop()
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    if !record_directory_matches(directory, &record) || !valid_record_shape(&record) {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(record)
}

fn discover_recovery(state: &Path) -> Result<Option<InstallRecord>, String> {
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
        let records = match read_records(&entry.path()) {
            Ok(records) => records,
            Err(error) if error == "RECOVERY_REQUIRED" => return Err(error),
            Err(error) => return Err(error),
        };
        let record = records
            .last()
            .cloned()
            .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
        if !record_directory_matches(&entry.path(), &record) {
            return Err("RECOVERY_REQUIRED".into());
        }
        if record.phase == "committed" || record.phase == "rolled-back" {
            continue;
        }
        if found.is_some() {
            return Err("RECOVERY_REQUIRED".into());
        }
        found = Some(record);
    }
    Ok(found)
}

/// Check the install journal from the other operation modules.  This is kept
/// read-only and conservative: an unreadable or incomplete journal blocks all
/// other mutations rather than being treated as absent.
pub(crate) fn has_unfinished_install(rename_state: &Path) -> Result<bool, String> {
    let install_state = rename_state
        .parent()
        .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?
        .join(INSTALL_DIRECTORY);
    match fs::symlink_metadata(&install_state) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => {}
        Ok(_) => return Err("RECOVERY_BLOCKED".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(_) => return Err("RECOVERY_BLOCKED".into()),
    }
    Ok(discover_recovery(&install_state)?.is_some())
}

#[cfg(windows)]
fn compare_root_and_source(root: &Path, source: &Path) -> Result<FreshEvidence, String> {
    if !root.is_absolute() || !source.is_absolute() {
        return Err("ABSOLUTE_PATH_REQUIRED".into());
    }
    let name = source_name(source)?;
    let source_parent = source
        .parent()
        .ok_or_else(|| "SOURCE_ANCESTRY_UNSAFE".to_string())?;
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let _boundary_lock = transaction::lock_directories(&[root, &paks_path, source_parent])?;
    let (root_handle, root_identity) = transaction::open_verified_directory(root)?;
    let (paks_handle, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    let (source_handle, source_identity) = transaction::open_verified_regular(source)?;
    let metadata = source_handle
        .metadata()
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
    if metadata.len() == 0 {
        return Err("SOURCE_EMPTY".into());
    }
    for ancestor in source_parent.ancestors() {
        let (_, identity) = transaction::open_verified_directory(ancestor)
            .map_err(|_| "SOURCE_ANCESTRY_UNSAFE".to_string())?;
        if identity == root_identity {
            return Err("SOURCE_INSIDE_TARGET_ROOT".into());
        }
    }
    let mut digest_handle = source_handle
        .try_clone()
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
    let digest = transaction::digest_handle(&mut digest_handle)
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
    let mut names = [name.clone(), format!("{name}.disabled")];
    names.sort_unstable_by_key(|value| value.to_ascii_lowercase());
    for entry in fs::read_dir(&paks_path).map_err(|_| "PAKS_STATE_UNSAFE".to_string())? {
        let entry = entry.map_err(|_| "PAKS_STATE_UNSAFE".to_string())?;
        let entry_metadata = fs::symlink_metadata(entry.path()).map_err(|_| "PAKS_STATE_UNSAFE")?;
        if metadata_is_reparse(&entry_metadata) {
            return Err("PAKS_REPARSE_CHILD".into());
        }
        let actual = entry.file_name().to_string_lossy().into_owned();
        if names
            .iter()
            .any(|candidate| actual.eq_ignore_ascii_case(candidate))
        {
            return Err("DESTINATION_COLLISION".into());
        }
    }
    // Keep the parent handle alive through the validation boundary.  The
    // execute path reacquires it and does not trust these path observations.
    let _ = (&root_handle, &paks_handle);
    Ok(FreshEvidence {
        root_identity: transaction::identity_string(&root_identity),
        paks_identity: transaction::identity_string(&paks_identity),
        source_identity: transaction::identity_string(&source_identity),
        source_size: metadata.len(),
        source_sha256: digest_hex(&digest),
    })
}

#[cfg(not(windows))]
fn compare_root_and_source(_root: &Path, _source: &Path) -> Result<FreshEvidence, String> {
    Err("UNSUPPORTED_HOST".into())
}

fn record_matches_evidence(record: &InstallRecord, evidence: &FreshEvidence) -> bool {
    record.root_identity == evidence.root_identity
        && record.paks_identity == evidence.paks_identity
        && record.source_identity == evidence.source_identity
        && record.source_size == evidence.source_size
        && record
            .source_sha256
            .eq_ignore_ascii_case(&evidence.source_sha256)
}

fn mark_terminal(directory: &Path, record: &mut InstallRecord, phase: &str) -> Result<(), String> {
    record.phase = phase.into();
    append_record(directory, record, false)
}

#[cfg(windows)]
fn target_leaf(record: &InstallRecord) -> Result<String, String> {
    record
        .destination_ref
        .rsplit_once('\\')
        .map(|(_, name)| name.to_owned())
        .filter(|name| !name.is_empty() && !name.contains(['\\', '/', ':']))
        .ok_or_else(|| "RECOVERY_REQUIRED".into())
}

#[cfg(windows)]
fn rollback_held_exact(
    record: &InstallRecord,
    paks: &File,
    held: &File,
    leaf: &str,
) -> Result<(), String> {
    let identity_text = record
        .staging_identity
        .as_deref()
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    let identity = transaction::identity_from_string(identity_text)?;
    let digest = parse_digest(&record.source_sha256)?;
    transaction::delete_held_file_if_identity(
        held,
        paks,
        leaf,
        &identity,
        record.source_size,
        &digest,
    )
}

#[cfg(windows)]
fn execute_windows(
    directory: &Path,
    mut record: InstallRecord,
) -> Result<ManualPakInstallResponse, String> {
    let root = PathBuf::from(&record.candidate_root);
    let source = PathBuf::from(&record.source_path);
    let evidence = compare_root_and_source(&root, &source)
        .map_err(|_| "TARGET_CHANGED_SINCE_PREVIEW".to_string())?;
    if !record_matches_evidence(&record, &evidence) {
        return Ok(response(
            "blocked",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["TARGET_CHANGED_SINCE_PREVIEW".into()],
        ));
    }
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let (paks, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    if transaction::identity_string(&paks_identity) != record.paks_identity {
        return Err("PAKS_IDENTITY_CHANGED".into());
    }
    let (mut source_file, source_identity) = transaction::open_verified_regular(&source)?;
    if transaction::identity_string(&source_identity) != record.source_identity {
        return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
    }
    let tx_dir = directory.to_path_buf();
    let _state_boundary = transaction::lock_directories(&[directory, &tx_dir])?;
    let (backup_parent, backup_root_identity) = transaction::open_verified_directory(&tx_dir)?;
    if transaction::identity_string(&backup_root_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = transaction::open_relative_regular(&backup_parent, "backup.bin", true, true)
        .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    let copied = transaction::copy_handle(&mut source_file, &mut backup)
        .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    let backup_size = backup.metadata().map_err(|_| "BACKUP_VERIFY_FAILED")?.len();
    let backup_digest =
        transaction::digest_handle(&mut backup).map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
    let backup_identity = transaction::query_ntfs_identity(&backup)
        .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
    if copied.bytes_copied != record.source_size
        || backup_size != record.source_size
        || digest_hex(&backup_digest) != record.source_sha256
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
    record.backup_identity = Some(transaction::identity_string(&backup_identity));
    mark_terminal(directory, &mut record, "backup-verified")?;
    if let Some(blocker) = install_process_blocker() {
        mark_terminal(directory, &mut record, "rolled-back")?;
        return Ok(response(
            "rolled-back",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![blocker, "ROLLED_BACK".into()],
        ));
    }

    let staging_name = record.staging_name.clone();
    let mut staging = match transaction::open_relative_regular(&paks, &staging_name, true, true) {
        Ok(file) => file,
        Err(_) => {
            mark_terminal(directory, &mut record, "rolled-back")?;
            return Ok(response(
                "rolled-back",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec!["STAGING_CREATE_FAILED".into(), "ROLLED_BACK".into()],
            ));
        }
    };
    let staging_identity =
        transaction::query_ntfs_identity(&staging).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    record.staging_identity = Some(transaction::identity_string(&staging_identity));
    // This event is the recovery point: after it is durable, deletion is only
    // allowed when the persisted identity and current name still match.
    if let Err(error) = mark_terminal(directory, &mut record, "staging-created") {
        return Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![error, "RECOVERY_REQUIRED".into()],
        ));
    }
    let copied = transaction::copy_handle(&mut source_file, &mut staging);
    let staging_size = staging.metadata().map_err(|_| "RECOVERY_REQUIRED")?.len();
    let staging_digest =
        transaction::digest_handle(&mut staging).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if copied.is_err()
        || copied
            .as_ref()
            .map(|value| value.bytes_copied)
            .unwrap_or_default()
            != record.source_size
        || staging_size != record.source_size
        || digest_hex(&staging_digest) != record.source_sha256
    {
        let rollback = rollback_held_exact(&record, &paks, &staging, &staging_name);
        return if rollback.is_ok() {
            mark_terminal(directory, &mut record, "rolled-back")?;
            Ok(response(
                "rolled-back",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec!["STAGING_COPY_FAILED".into(), "ROLLED_BACK".into()],
            ))
        } else {
            Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec!["STAGING_COPY_FAILED".into(), "RECOVERY_REQUIRED".into()],
            ))
        };
    }
    mark_terminal(directory, &mut record, "staging-verified")?;
    if let Some(blocker) = install_process_blocker() {
        let rollback = rollback_held_exact(&record, &paks, &staging, &staging_name);
        return if rollback.is_ok() {
            mark_terminal(directory, &mut record, "rolled-back")?;
            Ok(response(
                "rolled-back",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec![blocker, "ROLLED_BACK".into()],
            ))
        } else {
            Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec![blocker, "RECOVERY_REQUIRED".into()],
            ))
        };
    }
    let destination_name = target_leaf(&record)?;
    if transaction::rename_held_source_no_replace(&staging, &paks, &destination_name).is_err() {
        let rollback = rollback_held_exact(&record, &paks, &staging, &staging_name);
        return if rollback.is_ok() {
            mark_terminal(directory, &mut record, "rolled-back")?;
            Ok(response(
                "rolled-back",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec![
                    "PUBLICATION_COLLISION_OR_FAILED".into(),
                    "ROLLED_BACK".into(),
                ],
            ))
        } else {
            Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec![
                    "PUBLICATION_COLLISION_OR_FAILED".into(),
                    "RECOVERY_REQUIRED".into(),
                ],
            ))
        };
    }
    let published_identity =
        transaction::query_ntfs_identity(&staging).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let published_name =
        transaction::file_name_info(&staging).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let paks_name =
        transaction::file_name_info(&paks).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let expected_name = format!(r"{}\{}", paks_name.trim_end_matches('\\'), destination_name);
    if published_identity != staging_identity
        || !published_name.eq_ignore_ascii_case(&expected_name)
        || transaction::digest_handle(&mut staging.try_clone().map_err(|_| "RECOVERY_REQUIRED")?)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?
            != parse_digest(&record.source_sha256)?
    {
        return Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![
                "PUBLICATION_VERIFY_FAILED".into(),
                "RECOVERY_REQUIRED".into(),
            ],
        ));
    }
    record.published_identity = Some(transaction::identity_string(&published_identity));
    mark_terminal(directory, &mut record, "published")?;
    mark_terminal(directory, &mut record, "verified")?;
    mark_terminal(directory, &mut record, "committed")?;
    Ok(response(
        "committed",
        Some(record.operation_id.clone()),
        Some(&record),
        false,
        Vec::new(),
    ))
}

#[cfg(not(windows))]
fn execute_windows(
    _directory: &Path,
    _record: InstallRecord,
) -> Result<ManualPakInstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn recover_windows(
    directory: &Path,
    mut record: InstallRecord,
) -> Result<ManualPakInstallResponse, String> {
    let root = PathBuf::from(&record.candidate_root);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let tx_dir = directory.to_path_buf();
    let _state_boundary = transaction::lock_directories(&[directory, &tx_dir])?;
    let (paks, paks_identity) = transaction::open_verified_directory(&paks_path)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if transaction::identity_string(&paks_identity) != record.paks_identity {
        return Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    if matches!(record.phase.as_str(), "prepared" | "backup-verified") {
        let destination = paks_path.join(target_leaf(&record)?);
        let staging = paks_path.join(&record.staging_name);
        let destination_absent = matches!(
            fs::symlink_metadata(destination),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound
        );
        let staging_absent = matches!(
            fs::symlink_metadata(staging),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound
        );
        if !destination_absent || !staging_absent {
            return Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec!["RECOVERY_REQUIRED".into()],
            ));
        }
        mark_terminal(directory, &mut record, "rolled-back")?;
        return Ok(response(
            "rolled-back",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["ROLLED_BACK".into()],
        ));
    }
    let (identity_text, leaf) = if record.published_identity.is_some() {
        (
            record.published_identity.clone().unwrap_or_default(),
            target_leaf(&record)?,
        )
    } else {
        (
            record
                .staging_identity
                .clone()
                .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?,
            record.staging_name.clone(),
        )
    };
    let identity = transaction::identity_from_string(&identity_text)?;
    let file = transaction::open_file_by_id(&root, &identity)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let _ = &paks;
    let digest = parse_digest(&record.source_sha256)?;
    transaction::delete_held_file_if_identity(
        &file,
        &paks,
        &leaf,
        &identity,
        record.source_size,
        &digest,
    )?;
    mark_terminal(directory, &mut record, "rolled-back")?;
    Ok(response(
        "recovery-completed",
        Some(record.operation_id.clone()),
        Some(&record),
        false,
        vec!["RECOVERY_COMPLETED_RESCAN_REQUIRED".into()],
    ))
}

#[cfg(not(windows))]
fn recover_windows(
    _directory: &Path,
    _record: InstallRecord,
) -> Result<ManualPakInstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

pub(crate) fn prepare_manual_pak_install(
    app: &AppHandle,
    state: &ManualPakWriteState,
    request: PrepareManualPakInstallRequest,
) -> Result<ManualPakInstallResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_text(&request.candidate_root, 32_768) || !valid_text(&request.source_path, 32_768) {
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
    {
        return Ok(response(
            "blocked",
            None,
            None,
            false,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    let rename_state = transaction_state_directory(app)?;
    if transaction::discover_real_recovery(&rename_state).is_err() {
        return Ok(response(
            "blocked",
            None,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if manual_pak_batch::has_unfinished_batch(&rename_state)? {
        return Ok(response(
            "blocked",
            None,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    let state_directory = install_state_directory(app)?;
    if let Some(recovery) = discover_recovery(&state_directory)? {
        let pending = PendingManualPakInstall {
            operation_id: recovery.operation_id.clone(),
            state_directory: state_directory.clone(),
            recovery: true,
        };
        *state
            .install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(pending);
        return Ok(response(
            "recovery-required",
            Some(recovery.operation_id.clone()),
            Some(&recovery),
            true,
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    if let Some(blocker) = install_process_blocker() {
        return Ok(response("blocked", None, None, false, vec![blocker]));
    }
    let root = PathBuf::from(&request.candidate_root);
    let source = PathBuf::from(&request.source_path);
    let name = source_name(&source)?;
    let evidence = compare_root_and_source(&root, &source)?;
    let operation_id = next_operation_id();
    let directory = create_operation_directory(&state_directory, &operation_id)?;
    let (_, backup_root_identity) = transaction::open_verified_directory(&directory)?;
    let record = InstallRecord {
        version: "palguard.manual-pak-install.v1".into(),
        operation_id: operation_id.clone(),
        candidate_root: request.candidate_root,
        source_path: request.source_path,
        root_identity: evidence.root_identity,
        paks_identity: evidence.paks_identity,
        source_identity: evidence.source_identity,
        source_size: evidence.source_size,
        source_sha256: evidence.source_sha256,
        backup_root_identity: transaction::identity_string(&backup_root_identity),
        destination_ref: destination_ref(&name),
        staging_name: staging_name(&name, &operation_id),
        staging_identity: None,
        published_identity: None,
        backup_identity: None,
        phase: "prepared".into(),
    };
    append_record(&directory, &record, true)?;
    *state
        .install_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingManualPakInstall {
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

pub(crate) fn execute_manual_pak_install(
    state: &ManualPakWriteState,
    request: ExecuteManualPakInstallRequest,
) -> Result<ManualPakInstallResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_operation_id(&request.operation_id) || !request.approved {
        return Err("APPROVAL_REQUIRED".into());
    }
    let pending = state
        .install_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?
        .take()
        .ok_or_else(|| "NO_PENDING_INSTALL".to_string())?;
    if pending.operation_id != request.operation_id {
        return Err("APPROVAL_BINDING_MISMATCH".into());
    }
    let directory = operation_directory(&pending.state_directory, &pending.operation_id)?;
    let record = current_record(&directory)?;
    if pending.recovery {
        return recover_windows(&directory, record);
    }
    if let Some(blocker) = install_process_blocker() {
        return Ok(response(
            "blocked",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![blocker],
        ));
    }
    execute_windows(&directory, record)
}

#[tauri::command(rename = "prepare_manual_pak_install")]
pub(crate) fn prepare_manual_pak_install_command(
    app: AppHandle,
    state: State<'_, ManualPakWriteState>,
    request: PrepareManualPakInstallRequest,
) -> Result<ManualPakInstallResponse, String> {
    prepare_manual_pak_install(&app, &state, request)
}

#[tauri::command(rename = "execute_manual_pak_install")]
pub(crate) fn execute_manual_pak_install_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteManualPakInstallRequest,
) -> Result<ManualPakInstallResponse, String> {
    execute_manual_pak_install(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install_record(operation_id: &str, phase: &str) -> InstallRecord {
        InstallRecord {
            version: "palguard.manual-pak-install.v1".into(),
            operation_id: operation_id.into(),
            candidate_root: r"C:\Palworld".into(),
            source_path: r"D:\Mods\Cool.pak".into(),
            root_identity: "root".into(),
            paks_identity: "paks".into(),
            source_identity: "source".into(),
            source_size: 4,
            source_sha256: "aa".repeat(32),
            backup_root_identity: "state".into(),
            destination_ref: r"Pal\Content\Paks\Cool.pak".into(),
            staging_name: format!(".Cool.pak.palguard-{operation_id}.staging"),
            staging_identity: None,
            published_identity: None,
            backup_identity: None,
            phase: phase.into(),
        }
    }

    fn write_install_record(state: &Path, record: &InstallRecord) {
        let directory = state.join(&record.operation_id);
        fs::create_dir_all(&directory).unwrap();
        append_record(&directory, record, true).unwrap();
    }

    #[test]
    fn single_pak_name_and_destination_are_exact() {
        let name = source_name(Path::new(r"C:\Mods\Cool Mod.pak")).unwrap();
        assert_eq!(name, "Cool Mod.pak");
        assert_eq!(destination_ref(&name), r"Pal\Content\Paks\Cool Mod.pak");
        assert!(!staging_name(&name, "op1").ends_with(".pak"));
        assert!(!staging_name(&name, "op1").ends_with(".pak.disabled"));
    }

    #[test]
    fn protected_and_disabled_sources_are_rejected() {
        assert_eq!(
            source_name(Path::new(r"C:\Mods\Pal-Windows.pak")).unwrap_err(),
            "PROTECTED_SOURCE"
        );
        assert!(source_name(Path::new(r"C:\Mods\Cool.pak.disabled")).is_err());
        assert!(source_name(Path::new(r"C:\Mods\Cool.zip")).is_err());
    }

    #[test]
    fn recovery_requires_persisted_identity_and_expected_leaf() {
        let record = InstallRecord {
            version: "palguard.manual-pak-install.v1".into(),
            operation_id: "op1".into(),
            candidate_root: r"C:\Palworld".into(),
            source_path: r"D:\Mods\Cool.pak".into(),
            root_identity: "root".into(),
            paks_identity: "paks".into(),
            source_identity: "source".into(),
            source_size: 4,
            source_sha256: "00".repeat(32),
            backup_root_identity: "state".into(),
            destination_ref: r"Pal\Content\Paks\Cool.pak".into(),
            staging_name: ".Cool.pak.palguard-op1.staging".into(),
            staging_identity: None,
            published_identity: None,
            backup_identity: None,
            phase: "staging-created".into(),
        };
        assert!(record.staging_identity.is_none());
        assert_eq!(target_leaf(&record), Ok("Cool.pak".into()));
    }

    #[test]
    fn source_digest_binding_detects_preview_change() {
        let record = InstallRecord {
            version: "palguard.manual-pak-install.v1".into(),
            operation_id: "op1".into(),
            candidate_root: "root".into(),
            source_path: "source".into(),
            root_identity: "root".into(),
            paks_identity: "paks".into(),
            source_identity: "source".into(),
            source_size: 4,
            source_sha256: "aa".repeat(32),
            backup_root_identity: "state".into(),
            destination_ref: r"Pal\Content\Paks\Cool.pak".into(),
            staging_name: "stage".into(),
            staging_identity: None,
            published_identity: None,
            backup_identity: None,
            phase: "prepared".into(),
        };
        let mut evidence = FreshEvidence {
            root_identity: "root".into(),
            paks_identity: "paks".into(),
            source_identity: "source".into(),
            source_size: 4,
            source_sha256: "aa".repeat(32),
        };
        assert!(record_matches_evidence(&record, &evidence));
        evidence.source_sha256 = "bb".repeat(32);
        assert!(!record_matches_evidence(&record, &evidence));
    }

    #[test]
    fn recovery_discovery_ignores_only_valid_terminal_install_records() {
        for phase in ["committed", "rolled-back"] {
            let state = std::env::temp_dir().join(format!("palguard-pm12-discovery-{phase}"));
            fs::create_dir_all(&state).unwrap();
            write_install_record(&state, &install_record("op1", phase));
            assert_eq!(discover_recovery(&state).unwrap(), None);
            fs::remove_dir_all(state).unwrap();
        }
    }

    #[test]
    fn unfinished_and_ambiguous_install_records_block_discovery() {
        let state = std::env::temp_dir().join("palguard-pm12-active-discovery");
        fs::create_dir_all(&state).unwrap();
        write_install_record(&state, &install_record("op1", "prepared"));
        assert_eq!(
            discover_recovery(&state).unwrap().unwrap().phase,
            "prepared"
        );

        write_install_record(&state, &install_record("op2", "prepared"));
        assert_eq!(discover_recovery(&state).unwrap_err(), "RECOVERY_REQUIRED");
        fs::remove_dir_all(state).unwrap();
    }

    #[test]
    fn corrupt_install_journal_blocks_discovery() {
        let state = std::env::temp_dir().join("palguard-pm12-corrupt-discovery");
        let directory = state.join("op1");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join(JOURNAL_NAME), b"not-json\n").unwrap();
        assert_eq!(discover_recovery(&state).unwrap_err(), "RECOVERY_REQUIRED");
        fs::remove_dir_all(state).unwrap();
    }

    #[test]
    fn absent_or_terminal_install_state_does_not_block_peers() {
        let base = std::env::temp_dir().join("palguard-pm12-peer-gate");
        let rename_state = base.join("manual-pak-disable-v1");
        fs::create_dir_all(&rename_state).unwrap();
        assert!(!has_unfinished_install(&rename_state).unwrap());

        let install_state = base.join(INSTALL_DIRECTORY);
        fs::create_dir_all(&install_state).unwrap();
        write_install_record(&install_state, &install_record("op1", "committed"));
        assert!(!has_unfinished_install(&rename_state).unwrap());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn valid_single_pak_install_commits_in_synthetic_fixture() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("palguard-pm12-install-{suffix}"));
        let root = base.join("Palworld");
        let source = base.join("External").join("Cool.pak");
        let state = base.join("state").join("op1");
        fs::create_dir_all(root.join(r"Pal\Content\Paks")).unwrap();
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::create_dir_all(&state).unwrap();
        fs::write(&source, b"synthetic-pak-bytes").unwrap();
        let evidence = compare_root_and_source(&root, &source).unwrap();
        let (_, state_identity) = transaction::open_verified_directory(&state).unwrap();
        let mut record = InstallRecord {
            version: "palguard.manual-pak-install.v1".into(),
            operation_id: "op1".into(),
            candidate_root: root.to_string_lossy().into_owned(),
            source_path: source.to_string_lossy().into_owned(),
            root_identity: evidence.root_identity,
            paks_identity: evidence.paks_identity,
            source_identity: evidence.source_identity,
            source_size: evidence.source_size,
            source_sha256: evidence.source_sha256,
            backup_root_identity: transaction::identity_string(&state_identity),
            destination_ref: r"Pal\Content\Paks\Cool.pak".into(),
            staging_name: ".Cool.pak.palguard-op1.staging".into(),
            staging_identity: None,
            published_identity: None,
            backup_identity: None,
            phase: "prepared".into(),
        };
        append_record(&state, &record, true).unwrap();
        let result = execute_windows(&state, record.clone()).unwrap();
        assert_eq!(result.status, "committed");
        assert_eq!(
            fs::read(root.join(r"Pal\Content\Paks\Cool.pak")).unwrap(),
            b"synthetic-pak-bytes"
        );
        assert_eq!(fs::read(&source).unwrap(), b"synthetic-pak-bytes");
        record = current_record(&state).unwrap();
        assert_eq!(record.phase, "committed");
        assert!(state.join("backup.bin").is_file());
        let _ = fs::remove_dir_all(base);
    }
}
