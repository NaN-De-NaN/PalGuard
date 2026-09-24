//! PM-33: the deliberately narrow single-LogicMod-install operation.
//!
//! The renderer supplies only two untrusted locators.  This module derives the
//! destination, owns the operation-specific journal, and revalidates every
//! identity at the execute boundary. It does not implement batch, overwrite,
//! update, uninstall, archive extraction, or configuration mutation.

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
use tauri::{AppHandle, Runtime, State};

const LOGIC_MOD_DIRECTORY: &str = "logic-mod-install-v1";
const JOURNAL_NAME: &str = "journal.jsonl";
const MAX_JOURNAL_BYTES: u64 = 256 * 1024;
const MAX_LOGIC_MOD_OPERATIONS: usize = 16;
static LOGIC_MOD_COUNTER: AtomicU64 = AtomicU64::new(0);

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
pub(crate) struct PrepareLogicModInstallRequest {
    pub candidate_root: String,
    pub source_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteLogicModInstallRequest {
    pub operation_id: String,
    pub approved: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LogicModInstallResponse {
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
pub(crate) struct PendingLogicModInstall {
    pub(crate) operation_id: String,
    pub(crate) state_directory: PathBuf,
    pub(crate) recovery: bool,
}

/// Read-only PM-33 evidence that a single LogicMod PAK was published by a
/// complete committed install transaction. This intentionally omits source
/// paths and staging details that do not contribute to uninstall authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommittedLogicModInstall {
    pub(crate) operation_id: String,
    pub(crate) candidate_root: String,
    pub(crate) root_identity: String,
    pub(crate) logicmods_identity: String,
    pub(crate) destination_ref: String,
    pub(crate) published_identity: String,
    pub(crate) source_size: u64,
    pub(crate) source_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct LogicModInstallRecord {
    version: String,
    operation_id: String,
    candidate_root: String,
    source_path: String,
    root_identity: String,
    logicmods_identity: String,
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
struct LogicModFreshEvidence {
    root_identity: String,
    logicmods_identity: String,
    source_identity: String,
    source_size: u64,
    source_sha256: String,
}

fn response(
    status: &str,
    operation_id: Option<String>,
    record: Option<&LogicModInstallRecord>,
    approval_required: bool,
    blockers: Vec<String>,
) -> LogicModInstallResponse {
    LogicModInstallResponse {
        status: status.into(),
        action_kind: "single-logic-mod-install".into(),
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
    let counter = LOGIC_MOD_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm33-logic-mod-install-{timestamp:x}-{counter:x}")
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
    {
        return Err("SOURCE_MUST_BE_SINGLE_PAK".into());
    }
    Ok(name.into())
}

fn valid_pak_leaf(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !name.is_empty()
        && name.len() <= 240
        && !name.contains(['\\', '/', ':'])
        && lower.ends_with(".pak")
        && !lower.ends_with(".pak.disabled")
}

/// Validate the locator representation that PM-33 writes into its journal.
///
/// The writer persists the caller's ordinary Win32 drive-rooted path string;
/// it does not persist a normalized or canonicalized replacement. Keep this
/// check lexical and strict so a durable locator cannot be repaired into
/// authority by resolving it against the current filesystem or working
/// directory. Only drive-letter paths are supported by this operation; UNC,
/// device, and verbatim namespaces are not writer-produced authority.
fn valid_writer_absolute_locator(value: &str, require_pak_leaf: bool) -> bool {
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
        return !require_pak_leaf;
    }
    if tail.ends_with('\\') || tail.ends_with('/') {
        return false;
    }
    if tail.split(['\\', '/']).any(|component| {
        component.is_empty()
            || component == "."
            || component == ".."
            || component
                .chars()
                .any(|character| matches!(character, '*' | '?' | '"' | '<' | '>' | '|'))
    }) {
        return false;
    }

    !require_pak_leaf || source_leaf_from_locator(value).is_some_and(valid_pak_leaf)
}

fn source_leaf_from_locator(source_path: &str) -> Option<&str> {
    source_path
        .rsplit(['\\', '/'])
        .next()
        .filter(|leaf| !leaf.is_empty())
}

fn destination_ref(name: &str) -> String {
    format!(r"Pal\Content\Paks\LogicMods\{name}")
}

fn staging_name(operation_id: &str) -> String {
    format!(".palguard-{operation_id}.staging")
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

fn ensure_logic_mod_state_directory(rename_state: &Path) -> Result<PathBuf, String> {
    let directory = logic_mod_state_path(&rename_state);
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

fn logic_mod_state_path(rename_state: &Path) -> PathBuf {
    rename_state.join(LOGIC_MOD_DIRECTORY)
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

fn append_record(
    directory: &Path,
    record: &LogicModInstallRecord,
    create: bool,
) -> Result<(), String> {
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

fn read_records(directory: &Path) -> Result<Vec<LogicModInstallRecord>, String> {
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
        let record: LogicModInstallRecord =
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

fn record_directory_matches(directory: &Path, record: &LogicModInstallRecord) -> bool {
    directory
        .file_name()
        .and_then(|value| value.to_str())
        .is_some_and(|name| name == record.operation_id)
}

fn valid_record_shape(record: &LogicModInstallRecord) -> bool {
    let source_leaf = source_leaf_from_locator(&record.source_path).unwrap_or_default();
    let destination_suffix = record
        .destination_ref
        .strip_prefix(r"Pal\Content\Paks\LogicMods\")
        .unwrap_or_default();
    record.version == "palguard.logic-mod-install.v1"
        && valid_operation_id(&record.operation_id)
        && valid_writer_absolute_locator(&record.candidate_root, false)
        && valid_writer_absolute_locator(&record.source_path, true)
        && record.source_size > 0
        && parse_digest(&record.source_sha256).is_ok()
        && valid_pak_leaf(source_leaf)
        && valid_pak_leaf(destination_suffix)
        && source_leaf == destination_suffix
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

fn logic_mod_record_evidence_is_valid(record: &LogicModInstallRecord) -> bool {
    valid_record_shape(record)
        && transaction::identity_from_string(&record.root_identity).is_ok()
        && transaction::identity_from_string(&record.logicmods_identity).is_ok()
        && transaction::identity_from_string(&record.source_identity).is_ok()
        && transaction::identity_from_string(&record.backup_root_identity).is_ok()
        && parse_digest(&record.source_sha256).is_ok()
        && record
            .staging_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && record
            .published_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && record
            .backup_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
}

fn immutable_record_fields_match(
    first: &LogicModInstallRecord,
    current: &LogicModInstallRecord,
) -> bool {
    first.version == current.version
        && first.operation_id == current.operation_id
        && first.candidate_root == current.candidate_root
        && first.source_path == current.source_path
        && first.root_identity == current.root_identity
        && first.logicmods_identity == current.logicmods_identity
        && first.source_identity == current.source_identity
        && first.source_size == current.source_size
        && first.source_sha256 == current.source_sha256
        && first.backup_root_identity == current.backup_root_identity
        && first.destination_ref == current.destination_ref
        && first.staging_name == current.staging_name
}

fn phase_fields_are_valid(record: &LogicModInstallRecord) -> bool {
    let backup = record.backup_identity.is_some();
    let staging = record.staging_identity.is_some();
    let published = record.published_identity.is_some();
    match record.phase.as_str() {
        "prepared" => !backup && !staging && !published,
        "backup-verified" => backup && !staging && !published,
        "staging-created" | "staging-verified" => backup && staging && !published,
        "published" | "verified" | "committed" => backup && staging && published,
        "rolled-back" => true,
        _ => false,
    }
}

fn optional_identities_are_stable(
    previous: &LogicModInstallRecord,
    current: &LogicModInstallRecord,
) -> bool {
    (previous.staging_identity.is_none() || previous.staging_identity == current.staging_identity)
        && (previous.published_identity.is_none()
            || previous.published_identity == current.published_identity)
        && (previous.backup_identity.is_none()
            || previous.backup_identity == current.backup_identity)
}

/// Validate the complete persisted PM-33 history before classifying the
/// current record. A terminal phase name alone is not historical evidence, and
/// an unfinished phase name alone is not recovery evidence.
fn valid_logic_mod_history(records: &[LogicModInstallRecord]) -> bool {
    let Some(first) = records.first() else {
        return false;
    };
    if first.phase != "prepared"
        || records
            .iter()
            .any(|record| !logic_mod_record_evidence_is_valid(record))
        || records
            .iter()
            .any(|record| !immutable_record_fields_match(first, record))
    {
        return false;
    }

    let committed_phases = [
        "prepared",
        "backup-verified",
        "staging-created",
        "staging-verified",
        "published",
        "verified",
        "committed",
    ];
    let phases: Vec<&str> = records.iter().map(|record| record.phase.as_str()).collect();
    let valid_prefix = |prefix: &[&str]| {
        prefix.len() <= committed_phases.len()
            && prefix == &committed_phases[..prefix.len()]
            && records
                .iter()
                .take(prefix.len())
                .all(phase_fields_are_valid)
    };

    if phases.last() == Some(&"committed") {
        if phases.as_slice() != committed_phases || !records.iter().all(phase_fields_are_valid) {
            return false;
        }
    } else if phases.last() == Some(&"rolled-back") {
        if phases.len() < 2 || !valid_prefix(&phases[..phases.len() - 1]) {
            return false;
        }
        let previous = &records[records.len() - 2];
        let terminal = records.last().expect("records has at least two entries");
        if !matches!(
            previous.phase.as_str(),
            "prepared"
                | "backup-verified"
                | "staging-created"
                | "staging-verified"
                | "published"
                | "verified"
        ) {
            return false;
        }
        if terminal.staging_identity != previous.staging_identity
            || terminal.published_identity != previous.published_identity
            || terminal.backup_identity != previous.backup_identity
        {
            return false;
        }
    } else if !valid_prefix(&phases) {
        return false;
    }

    records
        .windows(2)
        .all(|window| optional_identities_are_stable(&window[0], &window[1]))
}

fn current_record(directory: &Path) -> Result<LogicModInstallRecord, String> {
    let mut records = read_records(directory)?;
    if !valid_logic_mod_history(&records) {
        return Err("RECOVERY_REQUIRED".into());
    }
    let record = records
        .pop()
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    if !record_directory_matches(directory, &record) {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(record)
}

pub(crate) fn logic_mod_state_directory_from_state(state: &Path) -> Result<PathBuf, String> {
    let directory = logic_mod_state_path(state);
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(directory),
        Ok(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err("PROVENANCE_NOT_FOUND".into())
        }
        Err(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
    }
}

fn discover_logic_mod_recovery(state: &Path) -> Result<Option<LogicModInstallRecord>, String> {
    let mut found = None;
    for (index, entry) in fs::read_dir(state)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?
        .enumerate()
    {
        if index >= MAX_LOGIC_MOD_OPERATIONS {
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
        if !valid_logic_mod_history(&records) {
            return Err("RECOVERY_REQUIRED".into());
        }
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
pub(crate) fn has_unfinished_logic_mod_install(rename_state: &Path) -> Result<bool, String> {
    let install_state = match logic_mod_state_directory_from_state(rename_state) {
        Ok(path) => path,
        Err(error) if error == "PROVENANCE_NOT_FOUND" => return Ok(false),
        Err(_) => return Err("RECOVERY_BLOCKED".into()),
    };
    Ok(discover_logic_mod_recovery(&install_state)?.is_some())
}

/// Read every bounded PM-33 journal and return only fully validated committed
/// publications. An unreadable, malformed, or ambiguously located history is
/// never downgraded to an absent provenance record.
pub(crate) fn committed_logic_mod_installs(
    rename_state: &Path,
) -> Result<Vec<CommittedLogicModInstall>, String> {
    let install_state = match logic_mod_state_directory_from_state(rename_state) {
        Ok(path) => path,
        Err(error) if error == "PROVENANCE_NOT_FOUND" => return Ok(Vec::new()),
        Err(_) => return Err("PROVENANCE_DISCOVERY_BLOCKED".into()),
    };
    let mut committed = Vec::new();
    for (index, entry) in fs::read_dir(&install_state)
        .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?
        .enumerate()
    {
        if index >= MAX_LOGIC_MOD_OPERATIONS {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let entry = entry.map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        let metadata = fs::symlink_metadata(entry.path())
            .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        if !metadata.is_dir() || metadata_is_reparse(&metadata) {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let operation_id = entry.file_name().to_string_lossy().into_owned();
        if !valid_operation_id(&operation_id) {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let records = read_records(&entry.path())?;
        if !valid_logic_mod_history(&records)
            || records.first().map(|record| record.operation_id.as_str())
                != Some(operation_id.as_str())
            || !record_directory_matches(&entry.path(), records.last().expect("non-empty history"))
        {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let Some(record) = records.last().filter(|record| record.phase == "committed") else {
            // Valid rolled-back and incomplete PM-33 histories are not delete
            // authority, even if they mention the same destination name.
            continue;
        };
        let Some(published_identity) = record.published_identity.clone() else {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        };
        committed.push(CommittedLogicModInstall {
            operation_id: record.operation_id.clone(),
            candidate_root: record.candidate_root.clone(),
            root_identity: record.root_identity.clone(),
            logicmods_identity: record.logicmods_identity.clone(),
            destination_ref: record.destination_ref.clone(),
            published_identity,
            source_size: record.source_size,
            source_sha256: record.source_sha256.clone(),
        });
    }
    committed.sort_by(|left, right| left.operation_id.cmp(&right.operation_id));
    Ok(committed)
}

#[cfg(windows)]
fn compare_root_and_source(root: &Path, source: &Path) -> Result<LogicModFreshEvidence, String> {
    if !root.is_absolute() || !source.is_absolute() {
        return Err("ABSOLUTE_PATH_REQUIRED".into());
    }
    let name = source_name(source)?;
    let source_parent = source
        .parent()
        .ok_or_else(|| "SOURCE_ANCESTRY_UNSAFE".to_string())?;
    let pal_path = root.join("Pal");
    let content_path = pal_path.join("Content");
    let paks_path = content_path.join("Paks");
    let logicmods_path = paks_path.join("LogicMods");
    let _boundary_lock = transaction::lock_directories(&[root, &logicmods_path, source_parent])?;
    let (root_handle, root_identity) = transaction::open_verified_directory(root)?;
    let (pal_handle, _) = transaction::open_verified_directory(&pal_path)?;
    let (content_handle, _) = transaction::open_verified_directory(&content_path)?;
    let (paks_handle, _) = transaction::open_verified_directory(&paks_path)?;
    let (logicmods_handle, logicmods_identity) =
        transaction::open_verified_directory(&logicmods_path)?;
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
    for entry in fs::read_dir(&logicmods_path).map_err(|_| "LOGICMODS_STATE_UNSAFE".to_string())? {
        let entry = entry.map_err(|_| "LOGICMODS_STATE_UNSAFE".to_string())?;
        let entry_metadata =
            fs::symlink_metadata(entry.path()).map_err(|_| "LOGICMODS_STATE_UNSAFE")?;
        if metadata_is_reparse(&entry_metadata) {
            return Err("LOGICMODS_REPARSE_CHILD".into());
        }
        let entry_path = entry.path();
        if entry_metadata.is_file() {
            transaction::open_verified_regular(&entry_path)
                .map_err(|_| "LOGICMODS_CHILD_IDENTITY_UNVERIFIED".to_string())?;
        } else if entry_metadata.is_dir() {
            transaction::open_verified_directory(&entry_path)
                .map_err(|_| "LOGICMODS_CHILD_IDENTITY_UNVERIFIED".to_string())?;
        } else {
            return Err("LOGICMODS_CHILD_UNSAFE".into());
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
    let _ = (
        &root_handle,
        &pal_handle,
        &content_handle,
        &paks_handle,
        &logicmods_handle,
    );
    Ok(LogicModFreshEvidence {
        root_identity: transaction::identity_string(&root_identity),
        logicmods_identity: transaction::identity_string(&logicmods_identity),
        source_identity: transaction::identity_string(&source_identity),
        source_size: metadata.len(),
        source_sha256: digest_hex(&digest),
    })
}

#[cfg(not(windows))]
fn compare_root_and_source(_root: &Path, _source: &Path) -> Result<LogicModFreshEvidence, String> {
    Err("UNSUPPORTED_HOST".into())
}

fn record_matches_evidence(
    record: &LogicModInstallRecord,
    evidence: &LogicModFreshEvidence,
) -> bool {
    record.root_identity == evidence.root_identity
        && record.logicmods_identity == evidence.logicmods_identity
        && record.source_identity == evidence.source_identity
        && record.source_size == evidence.source_size
        && record
            .source_sha256
            .eq_ignore_ascii_case(&evidence.source_sha256)
}

fn mark_terminal(
    directory: &Path,
    record: &mut LogicModInstallRecord,
    phase: &str,
) -> Result<(), String> {
    record.phase = phase.into();
    append_record(directory, record, false)
}

#[cfg(windows)]
fn target_leaf(record: &LogicModInstallRecord) -> Result<String, String> {
    record
        .destination_ref
        .rsplit_once('\\')
        .map(|(_, name)| name.to_owned())
        .filter(|name| !name.is_empty() && !name.contains(['\\', '/', ':']))
        .ok_or_else(|| "RECOVERY_REQUIRED".into())
}

#[cfg(windows)]
fn rollback_held_exact(
    record: &LogicModInstallRecord,
    logicmods: &File,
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
        logicmods,
        leaf,
        &identity,
        record.source_size,
        &digest,
    )
}

#[cfg(windows)]
fn execute_windows(
    directory: &Path,
    mut record: LogicModInstallRecord,
) -> Result<LogicModInstallResponse, String> {
    let root = PathBuf::from(&record.candidate_root);
    let source = PathBuf::from(&record.source_path);
    let evidence = match compare_root_and_source(&root, &source) {
        Ok(evidence) => evidence,
        Err(blocker) => {
            return Ok(response(
                "blocked",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec![blocker],
            ));
        }
    };
    if !record_matches_evidence(&record, &evidence) {
        return Ok(response(
            "blocked",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["TARGET_CHANGED_SINCE_PREVIEW".into()],
        ));
    }
    let logicmods_path = root
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join("LogicMods");
    let (logicmods, logicmods_identity) = transaction::open_verified_directory(&logicmods_path)?;
    if transaction::identity_string(&logicmods_identity) != record.logicmods_identity {
        return Err("LOGICMODS_IDENTITY_CHANGED".into());
    }
    let (mut source_file, source_identity) = transaction::open_verified_regular(&source)?;
    if transaction::identity_string(&source_identity) != record.source_identity {
        return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
    }
    let tx_dir = directory.to_path_buf();
    let root_path = PathBuf::from(&record.candidate_root);
    let _state_boundary = transaction::lock_directories(&[&root_path, &logicmods_path, directory])?;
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
    let mut staging =
        match transaction::open_relative_regular(&logicmods, &staging_name, true, true) {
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
        let rollback = rollback_held_exact(&record, &logicmods, &staging, &staging_name);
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
        let rollback = rollback_held_exact(&record, &logicmods, &staging, &staging_name);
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
    if transaction::rename_held_source_no_replace(&staging, &logicmods, &destination_name).is_err()
    {
        let rollback = rollback_held_exact(&record, &logicmods, &staging, &staging_name);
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
    let logicmods_name =
        transaction::file_name_info(&logicmods).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let expected_name = format!(
        r"{}\{}",
        logicmods_name.trim_end_matches('\\'),
        destination_name
    );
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
    _record: LogicModInstallRecord,
) -> Result<LogicModInstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn recover_windows(
    directory: &Path,
    mut record: LogicModInstallRecord,
) -> Result<LogicModInstallResponse, String> {
    let root = PathBuf::from(&record.candidate_root);
    let logicmods_path = root
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join("LogicMods");
    let _state_boundary = transaction::lock_directories(&[&root, &logicmods_path, directory])?;
    let (_, root_identity) =
        transaction::open_verified_directory(&root).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let (_, backup_root_identity) = transaction::open_verified_directory(directory)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if transaction::identity_string(&root_identity) != record.root_identity
        || transaction::identity_string(&backup_root_identity) != record.backup_root_identity
    {
        return Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    let (logicmods, logicmods_identity) = transaction::open_verified_directory(&logicmods_path)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if transaction::identity_string(&logicmods_identity) != record.logicmods_identity {
        return Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    if matches!(record.phase.as_str(), "prepared" | "backup-verified") {
        let staging = logicmods_path.join(&record.staging_name);
        let staging_absent = matches!(
            fs::symlink_metadata(staging),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound
        );
        // No LogicMods target is owned in these phases. A target that appeared
        // after preview is foreign state and must be preserved; only an
        // unexpected staging name makes recovery ambiguous.
        if !staging_absent {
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
    let identity_text = record
        .published_identity
        .as_deref()
        .or(record.staging_identity.as_deref())
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    let identity = transaction::identity_from_string(identity_text)?;
    let digest = parse_digest(&record.source_sha256)?;
    let leaves = [record.staging_name.clone(), target_leaf(&record)?];
    let mut owned_files = Vec::new();
    for leaf in leaves {
        match fs::symlink_metadata(logicmods_path.join(&leaf)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Err("RECOVERY_REQUIRED".into()),
            Ok(_) => {}
        }
        let mut file = transaction::open_relative_regular(&logicmods, &leaf, false, false)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        let found_identity =
            transaction::query_ntfs_identity(&file).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        let size = file.metadata().map_err(|_| "RECOVERY_REQUIRED")?.len();
        let found_digest =
            transaction::digest_handle(&mut file).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        if found_identity != identity || size != record.source_size || found_digest != digest {
            return Err("RECOVERY_REQUIRED".into());
        }
        owned_files.push(leaf);
    }
    if owned_files.len() > 1 {
        return Err("RECOVERY_REQUIRED".into());
    }
    if let Some(leaf) = owned_files.first() {
        let file = transaction::open_file_by_id(&root, &identity)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        transaction::delete_held_file_if_identity(
            &file,
            &logicmods,
            leaf,
            &identity,
            record.source_size,
            &digest,
        )?;
    }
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
    _record: LogicModInstallRecord,
) -> Result<LogicModInstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

pub(crate) fn prepare_logic_mod_install<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareLogicModInstallRequest,
) -> Result<LogicModInstallResponse, String> {
    let rename_state = transaction_state_directory(app)?;
    prepare_logic_mod_install_at_state(state, request, rename_state)
}

pub(crate) fn prepare_logic_mod_install_at_state(
    state: &ManualPakWriteState,
    request: PrepareLogicModInstallRequest,
    rename_state: PathBuf,
) -> Result<LogicModInstallResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_writer_absolute_locator(&request.candidate_root, false)
        || !valid_writer_absolute_locator(&request.source_path, true)
    {
        return Err("INVALID_REQUEST".into());
    }
    if state.single_pending()?
        || state
            .batch_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .logic_mod_pending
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
    if matches!(
        transaction::discover_real_recovery_for_logic_mod(&rename_state),
        Ok(Some(_)) | Err(_)
    ) || crate::ue4ss_transaction::has_unfinished_recovery(&rename_state)
        || manual_pak_batch::has_unfinished_batch(&rename_state)?
        || crate::manual_pak_install::has_unfinished_install(&rename_state)?
        || crate::manual_pak_uninstall::has_unfinished_uninstall(&rename_state)?
        || crate::manual_pak_batch_install::has_unfinished_batch_install(&rename_state)?
        || crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(&rename_state)?
        || crate::logic_mod_uninstall::has_unfinished_logic_mod_uninstall(&rename_state)?
        || crate::logic_mod_update::has_unfinished_logic_mod_update(&rename_state)?
    {
        return Ok(response(
            "blocked",
            None,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    let state_directory = ensure_logic_mod_state_directory(&rename_state)?;
    if let Some(recovery) = discover_logic_mod_recovery(&state_directory)? {
        let pending = PendingLogicModInstall {
            operation_id: recovery.operation_id.clone(),
            state_directory: state_directory.clone(),
            recovery: true,
        };
        *state
            .logic_mod_pending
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
    let record = LogicModInstallRecord {
        version: "palguard.logic-mod-install.v1".into(),
        operation_id: operation_id.clone(),
        candidate_root: request.candidate_root,
        source_path: request.source_path,
        root_identity: evidence.root_identity,
        logicmods_identity: evidence.logicmods_identity,
        source_identity: evidence.source_identity,
        source_size: evidence.source_size,
        source_sha256: evidence.source_sha256,
        backup_root_identity: transaction::identity_string(&backup_root_identity),
        destination_ref: destination_ref(&name),
        staging_name: staging_name(&operation_id),
        staging_identity: None,
        published_identity: None,
        backup_identity: None,
        phase: "prepared".into(),
    };
    append_record(&directory, &record, true)?;
    *state
        .logic_mod_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingLogicModInstall {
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

pub(crate) fn execute_logic_mod_install(
    state: &ManualPakWriteState,
    request: ExecuteLogicModInstallRequest,
) -> Result<LogicModInstallResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_operation_id(&request.operation_id) || !request.approved {
        return Err("APPROVAL_REQUIRED".into());
    }
    let pending = state
        .logic_mod_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?
        .take()
        .ok_or_else(|| "NO_PENDING_LOGIC_MOD_INSTALL".to_string())?;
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

#[tauri::command(rename = "prepare_logic_mod_install")]
pub(crate) fn prepare_logic_mod_install_command(
    app: AppHandle,
    state: State<'_, ManualPakWriteState>,
    request: PrepareLogicModInstallRequest,
) -> Result<LogicModInstallResponse, String> {
    prepare_logic_mod_install(&app, &state, request)
}

#[tauri::command(rename = "execute_logic_mod_install")]
pub(crate) fn execute_logic_mod_install_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteLogicModInstallRequest,
) -> Result<LogicModInstallResponse, String> {
    execute_logic_mod_install(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_identity(seed: u64) -> String {
        transaction::identity_string(&transaction::NtfsFileIdentity {
            volume_serial: 1,
            file_id: seed,
            creation_time: seed,
        })
    }

    fn temp_root(label: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("palguard-pm33-{label}-{timestamp}"))
    }

    fn synthetic_record(operation_id: &str, phase: &str) -> LogicModInstallRecord {
        LogicModInstallRecord {
            version: "palguard.logic-mod-install.v1".into(),
            operation_id: operation_id.into(),
            candidate_root: r"C:\Palworld".into(),
            source_path: r"D:\Mods\Cool.pak".into(),
            root_identity: test_identity(1),
            logicmods_identity: test_identity(2),
            source_identity: test_identity(3),
            source_size: 4,
            source_sha256: "aa".repeat(32),
            backup_root_identity: test_identity(4),
            destination_ref: r"Pal\Content\Paks\LogicMods\Cool.pak".into(),
            staging_name: format!(".Cool.pak.palguard-{operation_id}.staging"),
            staging_identity: None,
            published_identity: None,
            backup_identity: None,
            phase: phase.into(),
        }
    }

    fn write_logic_mod_journal(state: &Path, operation_id: &str) {
        let namespace = logic_mod_state_path(state);
        let operation = namespace.join(operation_id);
        fs::create_dir_all(&operation).unwrap();
        append_record(
            &operation,
            &synthetic_record(operation_id, "prepared"),
            true,
        )
        .unwrap();
    }

    fn synthetic_history(operation_id: &str, phases: &[&str]) -> Vec<LogicModInstallRecord> {
        let mut records: Vec<LogicModInstallRecord> = phases
            .iter()
            .map(|phase| {
                let mut record = synthetic_record(operation_id, phase);
                if matches!(
                    *phase,
                    "backup-verified"
                        | "staging-created"
                        | "staging-verified"
                        | "published"
                        | "verified"
                        | "committed"
                ) {
                    record.backup_identity = Some(test_identity(4));
                }
                if matches!(
                    *phase,
                    "staging-created" | "staging-verified" | "published" | "verified" | "committed"
                ) {
                    record.staging_identity = Some(test_identity(5));
                }
                if matches!(*phase, "published" | "verified" | "committed") {
                    record.published_identity = Some(test_identity(6));
                }
                record
            })
            .collect();
        for index in 1..records.len() {
            if records[index].phase == "rolled-back" {
                records[index].backup_identity = records[index - 1].backup_identity.clone();
                records[index].staging_identity = records[index - 1].staging_identity.clone();
                records[index].published_identity = records[index - 1].published_identity.clone();
            }
        }
        records
    }

    fn write_history(state: &Path, operation_id: &str, phases: &[&str]) {
        let namespace = logic_mod_state_path(state);
        let operation = namespace.join(operation_id);
        fs::create_dir_all(&operation).unwrap();
        for (index, record) in synthetic_history(operation_id, phases).iter().enumerate() {
            append_record(&operation, record, index == 0).unwrap();
        }
    }

    fn write_unfinished_manual_install(state: &Path) {
        let operation = state.join("manual-pak-install-v1").join("manual-test");
        fs::create_dir_all(&operation).unwrap();
        let record = serde_json::json!({
            "version": "palguard.manual-pak-install.v1",
            "operationId": "manual-test",
            "candidateRoot": r"C:\Palworld",
            "sourcePath": r"D:\Mods\Cool.pak",
            "rootIdentity": test_identity(11),
            "paksIdentity": test_identity(12),
            "sourceIdentity": test_identity(13),
            "sourceSize": 4,
            "sourceSha256": "aa".repeat(32),
            "backupRootIdentity": test_identity(14),
            "destinationRef": r"Pal\Content\Paks\Cool.pak",
            "stagingName": ".Cool.pak.palguard-manual-test.staging",
            "stagingIdentity": null,
            "publishedIdentity": null,
            "backupIdentity": null,
            "phase": "prepared"
        });
        fs::write(
            operation.join(JOURNAL_NAME),
            format!("{}\n", serde_json::to_string(&record).unwrap()),
        )
        .unwrap();
    }

    #[test]
    fn fixed_destination_and_single_pak_source_contract() {
        let name = source_name(Path::new("D:/Mods/Cool Mod.pak")).unwrap();
        assert_eq!(name, "Cool Mod.pak");
        assert_eq!(
            destination_ref(&name),
            r"Pal\Content\Paks\LogicMods\Cool Mod.pak"
        );
        assert!(source_name(Path::new("D:/Mods/Cool.pak.disabled")).is_err());
        assert!(source_name(Path::new("D:/Mods/Cool.zip")).is_err());
        assert!(source_name(Path::new("")).is_err());
        assert!(valid_pak_leaf("Cool.pak"));
        assert!(!valid_pak_leaf("Cool.pak.disabled"));
        let long_source_name = format!("{}.pak", "x".repeat(236));
        assert!(source_name(Path::new(&long_source_name)).is_ok());
        assert!(staging_name("pm33-test").len() < 128);
    }

    #[test]
    fn unfinished_logic_mod_journal_blocks_manual_recovery_discovery() {
        let state_directory = temp_root("logicmod-interlock");
        fs::create_dir_all(&state_directory).unwrap();
        write_logic_mod_journal(&state_directory, "logic-op");

        assert!(has_unfinished_logic_mod_install(&state_directory).unwrap());
        assert!(transaction::discover_real_recovery(&state_directory).is_err());
        assert!(crate::manual_pak_write::real_recovery_blocks_new_operation(
            &state_directory
        ));

        let write_state = ManualPakWriteState::default();
        let response = crate::manual_pak_install::prepare_manual_pak_install_at_state(
            &write_state,
            crate::manual_pak_install::PrepareManualPakInstallRequest {
                candidate_root: r"C:\Palworld".into(),
                source_path: r"D:\Mods\Cool.pak".into(),
            },
            state_directory.clone(),
        )
        .unwrap();
        assert_eq!(response.status, "blocked");

        fs::remove_dir_all(state_directory).unwrap();
    }

    #[test]
    fn logic_mod_prepare_can_surface_its_own_recovery_candidate() {
        let state_directory = temp_root("own-recovery");
        fs::create_dir_all(&state_directory).unwrap();
        write_logic_mod_journal(&state_directory, "logic-recovery");

        let write_state = ManualPakWriteState::default();
        let response = prepare_logic_mod_install_at_state(
            &write_state,
            PrepareLogicModInstallRequest {
                candidate_root: r"C:\Palworld".into(),
                source_path: r"D:\Mods\Cool.pak".into(),
            },
            state_directory.clone(),
        )
        .unwrap();
        assert_eq!(response.status, "recovery-required");
        assert_eq!(response.operation_id.as_deref(), Some("logic-recovery"));
        assert!(response.approval_required);
        assert!(
            transaction::discover_real_recovery_for_logic_mod(&state_directory)
                .unwrap()
                .is_none()
        );

        fs::remove_dir_all(state_directory).unwrap();
    }

    #[test]
    fn unfinished_manual_install_blocks_logic_mod_prepare() {
        let state_directory = temp_root("manual-interlock");
        fs::create_dir_all(&state_directory).unwrap();
        write_unfinished_manual_install(&state_directory);

        let write_state = ManualPakWriteState::default();
        let response = prepare_logic_mod_install_at_state(
            &write_state,
            PrepareLogicModInstallRequest {
                candidate_root: r"C:\Palworld".into(),
                source_path: r"D:\Mods\Cool.pak".into(),
            },
            state_directory.clone(),
        )
        .unwrap();
        assert_eq!(response.status, "blocked");
        assert!(response.blockers.contains(&"RECOVERY_BLOCKED".to_string()));

        fs::remove_dir_all(state_directory).unwrap();
    }

    #[cfg(windows)]
    fn create_fixture(label: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
        let base = temp_root(label);
        let root = base.join("Palworld");
        let source = base.join("External").join("Cool.pak");
        let rename_state = base.join("write-state");
        fs::create_dir_all(root.join(r"Pal\Content\Paks\LogicMods")).unwrap();
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::create_dir_all(&rename_state).unwrap();
        fs::write(&source, b"synthetic-logic-mod-pak").unwrap();
        (base, root, source, rename_state)
    }

    #[cfg(windows)]
    fn prepare_fixture(
        state: &ManualPakWriteState,
        root: &Path,
        source: &Path,
        rename_state: &Path,
    ) -> LogicModInstallResponse {
        prepare_logic_mod_install_at_state(
            state,
            PrepareLogicModInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            rename_state.to_path_buf(),
        )
        .unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_single_logic_mod_install_commits_and_preserves_source() {
        let (base, root, source, rename_state) = create_fixture("success");
        let state = ManualPakWriteState::default();
        let preview = prepare_fixture(&state, &root, &source, &rename_state);
        assert_eq!(preview.status, "prepared");
        assert_eq!(preview.action_kind, "single-logic-mod-install");
        assert_eq!(
            preview.destination_ref.as_deref(),
            Some(r"Pal\Content\Paks\LogicMods\Cool.pak")
        );

        let result = execute_logic_mod_install(
            &state,
            ExecuteLogicModInstallRequest {
                operation_id: preview.operation_id.clone().unwrap(),
                approved: true,
            },
        )
        .unwrap();
        let destination = root.join(r"Pal\Content\Paks\LogicMods\Cool.pak");
        assert_eq!(result.status, "committed");
        assert!(destination.is_file());
        assert_eq!(fs::read(&source).unwrap(), b"synthetic-logic-mod-pak");
        let (mut destination_handle, destination_identity) =
            transaction::open_verified_regular(&destination).unwrap();
        let destination_digest =
            digest_hex(&transaction::digest_handle(&mut destination_handle).unwrap());
        assert_eq!(destination_digest, result.source_sha256.unwrap());
        let operation = operation_directory(
            &logic_mod_state_path(&rename_state),
            result.operation_id.as_deref().unwrap(),
        )
        .unwrap();
        let journal = current_record(&operation).unwrap();
        assert_eq!(journal.phase, "committed");
        assert!(journal.backup_identity.is_some());
        assert_eq!(
            Some(transaction::identity_string(&destination_identity)),
            journal.published_identity
        );
        let record = discover_logic_mod_recovery(&logic_mod_state_path(&rename_state)).unwrap();
        assert!(record.is_none());
        assert!(!has_unfinished_logic_mod_install(&rename_state).unwrap());
        assert!(transaction::discover_real_recovery(&rename_state)
            .unwrap()
            .is_none());

        drop(destination_handle);
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn logic_mod_directory_must_exist_and_both_slot_names_block() {
        let (base, root, source, rename_state) = create_fixture("missing-directory");
        fs::remove_dir(root.join(r"Pal\Content\Paks\LogicMods")).unwrap();
        assert!(compare_root_and_source(&root, &source).is_err());
        fs::create_dir(root.join(r"Pal\Content\Paks\LogicMods")).unwrap();

        for collision in ["Cool.pak", "Cool.pak.disabled"] {
            fs::write(
                root.join(r"Pal\Content\Paks\LogicMods").join(collision),
                b"existing-content",
            )
            .unwrap();
            let result = compare_root_and_source(&root, &source);
            assert_eq!(result.unwrap_err(), "DESTINATION_COLLISION");
            fs::remove_file(root.join(r"Pal\Content\Paks\LogicMods").join(collision)).unwrap();
        }
        fs::remove_dir_all(base).unwrap();
        let _ = rename_state;
    }

    #[cfg(windows)]
    #[test]
    fn empty_source_is_rejected_before_prepare() {
        let (base, root, source, _) = create_fixture("empty-source");
        fs::write(&source, b"").unwrap();
        assert_eq!(
            compare_root_and_source(&root, &source).unwrap_err(),
            "SOURCE_EMPTY"
        );
        fs::remove_dir_all(base).unwrap();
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
        assert!(result.status.success(), "mklink failed");
    }

    #[cfg(windows)]
    #[test]
    fn logic_mod_reparse_directory_or_child_is_rejected() {
        let (base, root, source, _) = create_fixture("reparse");
        let logicmods = root.join(r"Pal\Content\Paks\LogicMods");
        let outside = base.join("outside");
        fs::create_dir(&outside).unwrap();
        fs::remove_dir(&logicmods).unwrap();
        create_junction(&logicmods, &outside);
        assert!(compare_root_and_source(&root, &source).is_err());
        fs::remove_dir(&logicmods).unwrap();
        fs::create_dir(&logicmods).unwrap();
        create_junction(&logicmods.join("unrelated-child"), &outside);
        assert_eq!(
            compare_root_and_source(&root, &source).unwrap_err(),
            "LOGICMODS_REPARSE_CHILD"
        );
        fs::remove_dir(&logicmods.join("unrelated-child")).unwrap();
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn source_inside_selected_root_is_rejected() {
        let (base, root, _, _) = create_fixture("source-inside-root");
        let source = root.join("External").join("Cool.pak");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(&source, b"synthetic-logic-mod-pak").unwrap();
        assert_eq!(
            compare_root_and_source(&root, &source).unwrap_err(),
            "SOURCE_INSIDE_TARGET_ROOT"
        );
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn root_logicmods_and_source_changes_fail_closed_after_preview() {
        let (base, root, source, rename_state) = create_fixture("identity-change");
        let state = ManualPakWriteState::default();
        let preview = prepare_fixture(&state, &root, &source, &rename_state);
        fs::write(&source, b"changed-source-content").unwrap();
        let result = execute_logic_mod_install(
            &state,
            ExecuteLogicModInstallRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(result.status, "blocked");
        assert!(!root.join(r"Pal\Content\Paks\LogicMods\Cool.pak").exists());
        assert!(has_unfinished_logic_mod_install(&rename_state).unwrap());

        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn replacing_source_with_same_bytes_changes_identity_and_blocks() {
        let (base, root, source, rename_state) = create_fixture("source-identity");
        let state = ManualPakWriteState::default();
        let preview = prepare_fixture(&state, &root, &source, &rename_state);
        let before_identity = transaction::open_verified_regular(&source).unwrap().1;
        fs::remove_file(&source).unwrap();
        fs::write(&source, b"synthetic-logic-mod-pak").unwrap();
        let after_identity = transaction::open_verified_regular(&source).unwrap().1;
        assert_ne!(before_identity, after_identity);

        let result = execute_logic_mod_install(
            &state,
            ExecuteLogicModInstallRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(result.status, "blocked");
        assert!(!root.join(r"Pal\Content\Paks\LogicMods\Cool.pak").exists());
        assert_eq!(fs::read(&source).unwrap(), b"synthetic-logic-mod-pak");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn post_preview_destination_collision_is_never_overwritten() {
        let (base, root, source, rename_state) = create_fixture("publish-collision");
        let state = ManualPakWriteState::default();
        let preview = prepare_fixture(&state, &root, &source, &rename_state);
        let destination = root.join(r"Pal\Content\Paks\LogicMods\Cool.pak");
        fs::write(&destination, b"foreign-target").unwrap();

        let result = execute_logic_mod_install(
            &state,
            ExecuteLogicModInstallRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(result.status, "blocked");
        assert!(result
            .blockers
            .contains(&"DESTINATION_COLLISION".to_string()));
        assert_eq!(fs::read(&destination).unwrap(), b"foreign-target");
        assert_eq!(fs::read(&source).unwrap(), b"synthetic-logic-mod-pak");

        let recovery = prepare_fixture(&state, &root, &source, &rename_state);
        assert_eq!(recovery.status, "recovery-required");
        let recovered = execute_logic_mod_install(
            &state,
            ExecuteLogicModInstallRequest {
                operation_id: recovery.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(recovered.status, "rolled-back");
        assert_eq!(fs::read(&destination).unwrap(), b"foreign-target");
        assert!(transaction::discover_real_recovery(&rename_state)
            .unwrap()
            .is_none());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn recovery_keeps_staging_file_when_identity_and_size_match_but_digest_does_not() {
        let (base, root, source, rename_state) = create_fixture("unknown-recovery");
        let state = ManualPakWriteState::default();
        let preview = prepare_fixture(&state, &root, &source, &rename_state);
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_pending
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .clone();
        let operation = operation_directory(&pending.state_directory, &operation_id).unwrap();
        let mut record = current_record(&operation).unwrap();
        let backup_path = operation.join("backup.bin");
        fs::copy(&source, &backup_path).unwrap();
        let (_, backup_identity) = transaction::open_verified_regular(&backup_path).unwrap();
        record.backup_identity = Some(transaction::identity_string(&backup_identity));
        record.phase = "backup-verified".into();
        append_record(&operation, &record, false).unwrap();

        let staging_path = root
            .join(r"Pal\Content\Paks\LogicMods")
            .join(&record.staging_name);
        let mut changed_bytes = fs::read(&source).unwrap();
        changed_bytes[0] ^= 1;
        fs::write(&staging_path, &changed_bytes).unwrap();
        let (_, staging_identity) = transaction::open_verified_regular(&staging_path).unwrap();
        record.staging_identity = Some(transaction::identity_string(&staging_identity));
        record.phase = "staging-created".into();
        append_record(&operation, &record, false).unwrap();

        assert_eq!(
            recover_windows(&operation, record).unwrap_err(),
            "RECOVERY_REQUIRED"
        );
        assert_eq!(fs::read(&staging_path).unwrap(), changed_bytes);
        assert!(has_unfinished_logic_mod_install(&rename_state).unwrap());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn changed_root_or_logicmods_identity_blocks_execution() {
        for replace_logicmods in [false, true] {
            let label = if replace_logicmods {
                "logicmods-id"
            } else {
                "root-id"
            };
            let (base, root, source, rename_state) = create_fixture(label);
            let state = ManualPakWriteState::default();
            let preview = prepare_fixture(&state, &root, &source, &rename_state);
            let operation_id = preview.operation_id.unwrap();
            let logicmods = root.join(r"Pal\Content\Paks\LogicMods");
            if replace_logicmods {
                fs::rename(&logicmods, root.join(r"Pal\Content\Paks\LogicMods-old")).unwrap();
                fs::create_dir(&logicmods).unwrap();
            } else {
                fs::rename(&root, base.join("Palworld-old")).unwrap();
                fs::create_dir_all(root.join(r"Pal\Content\Paks\LogicMods")).unwrap();
            }
            let result = execute_logic_mod_install(
                &state,
                ExecuteLogicModInstallRequest {
                    operation_id,
                    approved: true,
                },
            )
            .unwrap();
            assert_eq!(result.status, "blocked");
            assert!(!root.join(r"Pal\Content\Paks\LogicMods\Cool.pak").exists());
            assert!(has_unfinished_logic_mod_install(&rename_state).unwrap());
            fs::remove_dir_all(base).unwrap();
        }
    }

    #[cfg(windows)]
    #[test]
    fn approval_and_operation_id_are_bound_to_preview() {
        let (base, root, source, rename_state) = create_fixture("approval");
        let state = ManualPakWriteState::default();
        let preview = prepare_fixture(&state, &root, &source, &rename_state);
        let operation_id = preview.operation_id.unwrap();
        assert_eq!(
            execute_logic_mod_install(
                &state,
                ExecuteLogicModInstallRequest {
                    operation_id: operation_id.clone(),
                    approved: false,
                }
            )
            .unwrap_err(),
            "APPROVAL_REQUIRED"
        );
        assert_eq!(
            execute_logic_mod_install(
                &state,
                ExecuteLogicModInstallRequest {
                    operation_id: "different-operation".into(),
                    approved: true,
                }
            )
            .unwrap_err(),
            "APPROVAL_BINDING_MISMATCH"
        );
        assert!(!root.join(r"Pal\Content\Paks\LogicMods\Cool.pak").exists());
        assert_eq!(fs::read(&source).unwrap(), b"synthetic-logic-mod-pak");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn preexisting_staging_name_is_preserved_and_never_published() {
        let (base, root, source, rename_state) = create_fixture("stage-collision");
        let state = ManualPakWriteState::default();
        let preview = prepare_fixture(&state, &root, &source, &rename_state);
        let operation_id = preview.operation_id.unwrap();
        let staging = root
            .join(r"Pal\Content\Paks\LogicMods")
            .join(staging_name(&operation_id));
        fs::write(&staging, b"unknown-staging-content").unwrap();
        let result = execute_logic_mod_install(
            &state,
            ExecuteLogicModInstallRequest {
                operation_id,
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(result.status, "rolled-back");
        assert_eq!(fs::read(&staging).unwrap(), b"unknown-staging-content");
        assert!(!root.join(r"Pal\Content\Paks\LogicMods\Cool.pak").exists());
        assert_eq!(fs::read(&source).unwrap(), b"synthetic-logic-mod-pak");

        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn committed_provenance_reader_returns_only_complete_published_installs() {
        let state = temp_root("provenance-reader");
        fs::create_dir_all(&state).unwrap();
        let committed_phases = [
            "prepared",
            "backup-verified",
            "staging-created",
            "staging-verified",
            "published",
            "verified",
            "committed",
        ];
        write_history(&state, "committed-op", &committed_phases);
        write_history(
            &state,
            "rolled-back-op",
            &[
                "prepared",
                "backup-verified",
                "staging-created",
                "rolled-back",
            ],
        );
        write_history(&state, "incomplete-op", &["prepared"]);

        let provenance = committed_logic_mod_installs(&state).unwrap();
        assert_eq!(provenance.len(), 1);
        assert_eq!(provenance[0].operation_id, "committed-op");
        assert_eq!(
            provenance[0].destination_ref,
            r"Pal\Content\Paks\LogicMods\Cool.pak"
        );
        assert_eq!(provenance[0].published_identity, test_identity(6));
        assert_eq!(provenance[0].source_size, 4);
        assert_eq!(provenance[0].source_sha256, "aa".repeat(32));
        fs::remove_dir_all(state).unwrap();
    }

    #[test]
    fn committed_provenance_reader_rejects_malformed_and_duplicate_history() {
        let malformed = temp_root("provenance-malformed");
        let operation = logic_mod_state_path(&malformed).join("bad-op");
        fs::create_dir_all(&operation).unwrap();
        fs::write(operation.join(JOURNAL_NAME), b"not-json\n").unwrap();
        assert!(committed_logic_mod_installs(&malformed).is_err());
        fs::remove_dir_all(malformed).unwrap();

        let duplicate = temp_root("provenance-duplicate");
        fs::create_dir_all(&duplicate).unwrap();
        let committed_phases = [
            "prepared",
            "backup-verified",
            "staging-created",
            "staging-verified",
            "published",
            "verified",
            "committed",
        ];
        write_history(&duplicate, "committed-a", &committed_phases);
        write_history(&duplicate, "committed-b", &committed_phases);
        let provenance = committed_logic_mod_installs(&duplicate).unwrap();
        assert_eq!(provenance.len(), 2);
        assert_eq!(provenance[0].destination_ref, provenance[1].destination_ref);
        assert_eq!(
            provenance[0].published_identity,
            provenance[1].published_identity
        );
        fs::remove_dir_all(duplicate).unwrap();
    }
}
