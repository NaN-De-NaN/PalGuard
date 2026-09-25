//! PM-34: exact enable/disable for one direct-child LogicMod PAK component.
//!
//! The renderer supplies a Palworld root, one inventory item id, and an action.
//! Fresh inventory evidence and all source/destination paths are resolved here.
//! The durable rename transaction is isolated under `logic-mod-toggle-v1`.

#[cfg(not(test))]
use crate::manual_pak_write::process_blocker;
use crate::manual_pak_write::{transaction_state_directory, ManualPakWriteState};
use crate::transaction::{self, RecoveryCandidate, RenameTransaction, TransactionResult};
use crate::{scan_steam_client, ScanRequest};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Runtime, State};

const LOGIC_MOD_TOGGLE_DIRECTORY: &str = "logic-mod-toggle-v1";
const EVIDENCE_NAME: &str = "operation.json";
const LOGIC_MODS_PREFIX: &str = r"Pal\Content\Paks\LogicMods\";
const MAX_EVIDENCE_BYTES: u64 = 16 * 1024;
const MAX_TOGGLE_OPERATIONS: usize = 16;
static OPERATION_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum LogicModToggleAction {
    Enable,
    Disable,
}

impl LogicModToggleAction {
    fn wire(self) -> &'static str {
        match self {
            Self::Enable => "logic-mod-pak-enable",
            Self::Disable => "logic-mod-pak-disable",
        }
    }

    fn is_enable(self) -> bool {
        self == Self::Enable
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareLogicModToggleRequest {
    pub candidate_root: String,
    pub selected_item_id: String,
    pub requested_action: LogicModToggleAction,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteLogicModToggleRequest {
    pub operation_id: String,
    pub approved: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LogicModToggleResponse {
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
pub(crate) struct PendingLogicModToggle {
    operation_id: String,
    state_directory: PathBuf,
    record: LogicModToggleRecord,
    recovery: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct LogicModToggleRecord {
    version: String,
    operation_id: String,
    candidate_root: String,
    selected_item_id: String,
    action: LogicModToggleAction,
    source_ref: String,
    destination_ref: String,
    root_identity: String,
    logicmods_identity: String,
    source_identity: String,
    source_size: u64,
    source_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LogicModFreshEvidence {
    selected_item_id: String,
    source_ref: String,
    destination_ref: String,
    root_identity: String,
    logicmods_identity: String,
    source_identity: String,
    source_size: u64,
    source_sha256: String,
}

fn response(
    status: &str,
    operation_id: Option<String>,
    record: Option<&LogicModToggleRecord>,
    approval_required: bool,
    blockers: Vec<String>,
) -> LogicModToggleResponse {
    LogicModToggleResponse {
        status: status.into(),
        action_kind: record
            .map(|value| value.action.wire())
            .unwrap_or("logic-mod-pak-disable")
            .into(),
        operation_id,
        source_ref: record.map(|value| value.source_ref.clone()),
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

fn response_for_action(
    status: &str,
    action: LogicModToggleAction,
    blockers: Vec<String>,
) -> LogicModToggleResponse {
    LogicModToggleResponse {
        status: status.into(),
        action_kind: action.wire().into(),
        operation_id: None,
        source_ref: None,
        destination_ref: None,
        source_size: None,
        source_sha256: None,
        ownership: "unverified",
        runtime_effect: "unverified",
        compatibility: "unverified",
        approval_required: false,
        blockers,
    }
}

fn valid_text(value: &str, maximum: usize) -> bool {
    !value.is_empty() && value.len() <= maximum && !value.contains('\0')
}

fn valid_operation_id(value: &str) -> bool {
    valid_text(value, 96)
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

fn valid_root_locator(value: &str) -> bool {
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

fn next_operation_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let counter = OPERATION_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm34-logic-mod-toggle-{timestamp:x}-{counter:x}")
}

fn toggle_state_path(rename_state: &Path) -> PathBuf {
    rename_state.join(LOGIC_MOD_TOGGLE_DIRECTORY)
}

fn ensure_toggle_state_directory(rename_state: &Path) -> Result<PathBuf, String> {
    let directory = toggle_state_path(rename_state);
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(directory),
        Ok(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&directory).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
            let metadata = fs::symlink_metadata(&directory)
                .map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
            if !metadata.is_dir() || metadata_is_reparse(&metadata) {
                return Err("TRANSACTION_STATE_UNSAFE".into());
            }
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

#[cfg(windows)]
fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn pair_from_source(source_ref: &str, action: LogicModToggleAction) -> Result<String, String> {
    let leaf = source_ref
        .strip_prefix(LOGIC_MODS_PREFIX)
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    if leaf.is_empty() || leaf.contains(['\\', '/', ':']) {
        return Err("UNSUPPORTED_SOURCE_LAYOUT".into());
    }
    let lower = leaf.to_ascii_lowercase();
    match action {
        LogicModToggleAction::Disable
            if lower.ends_with(".pak") && !lower.ends_with(".pak.disabled") =>
        {
            Ok(format!("{source_ref}.disabled"))
        }
        LogicModToggleAction::Enable
            if lower.ends_with(".pak.disabled")
                && !lower[..lower.len() - ".disabled".len()].ends_with(".disabled") =>
        {
            Ok(source_ref[..source_ref.len() - ".disabled".len()].to_owned())
        }
        _ => Err("UNSUPPORTED_SOURCE".into()),
    }
}

fn action_for_source(source_ref: &str) -> Result<LogicModToggleAction, String> {
    let leaf = source_ref
        .strip_prefix(LOGIC_MODS_PREFIX)
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    if leaf.is_empty() || leaf.contains(['\\', '/', ':']) {
        return Err("UNSUPPORTED_SOURCE_LAYOUT".into());
    }
    let lower = leaf.to_ascii_lowercase();
    if lower.ends_with(".pak.disabled")
        && !lower[..lower.len() - ".disabled".len()].ends_with(".disabled")
    {
        Ok(LogicModToggleAction::Enable)
    } else if lower.ends_with(".pak") {
        Ok(LogicModToggleAction::Disable)
    } else {
        Err("UNSUPPORTED_SOURCE".into())
    }
}

fn source_from_item(item: &crate::inventory::InventoryItem) -> Result<String, String> {
    if !item.technology_candidate.eq_ignore_ascii_case("logic-mod")
        || item.kind.eq_ignore_ascii_case("directory")
    {
        return Err("SELECTED_ITEM_NOT_LOGIC_MOD_PAK_COMPONENT".into());
    }
    let source_ref = item.relative_path.replace('/', "\\");
    let leaf = source_ref
        .strip_prefix(LOGIC_MODS_PREFIX)
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    if leaf.is_empty() || leaf.contains(['\\', '/', ':']) {
        return Err("UNSUPPORTED_SOURCE_LAYOUT".into());
    }
    action_for_source(&source_ref)?;
    if item.id != format!("logic-mod:{}", source_ref.to_ascii_lowercase()) {
        return Err("SELECTED_ITEM_ID_MISMATCH".into());
    }
    Ok(source_ref)
}

fn select_fresh_inventory_item(
    items: impl IntoIterator<Item = crate::inventory::InventoryItem>,
    selected_item_id: &str,
) -> Result<crate::inventory::InventoryItem, String> {
    let mut matches = items.into_iter().filter(|item| item.id == selected_item_id);
    let selected = matches
        .next()
        .ok_or_else(|| "SELECTED_ITEM_NOT_FOUND".to_string())?;
    if matches.next().is_some() {
        return Err("SELECTED_ITEM_AMBIGUOUS".into());
    }
    source_from_item(&selected)?;
    Ok(selected)
}

fn resolve_inventory_item(
    candidate_root: &str,
    selected_item_id: &str,
) -> Result<crate::inventory::InventoryItem, String> {
    let scan = scan_steam_client(ScanRequest {
        candidate_root: candidate_root.into(),
    })?;
    if !scan.complete || !scan.inventory.complete {
        return Err("DETECTOR_INCOMPLETE".into());
    }
    let logic_mod_detector = scan
        .inventory
        .detectors
        .iter()
        .find(|detector| detector.detector == "logicMods")
        .ok_or_else(|| "DETECTOR_INCOMPLETE".to_string())?;
    if logic_mod_detector.status != crate::inventory::DetectorStatus::Complete {
        return Err("DETECTOR_INCOMPLETE".into());
    }
    select_fresh_inventory_item(scan.inventory.items, selected_item_id)
}

fn evidence_from_item(
    root: &Path,
    item: &crate::inventory::InventoryItem,
    action: LogicModToggleAction,
) -> Result<LogicModFreshEvidence, String> {
    let source_ref = source_from_item(item)?;
    if action_for_source(&source_ref)? != action {
        return Err("REQUESTED_ACTION_DOES_NOT_MATCH_COMPONENT_STATE".into());
    }
    let destination_ref = pair_from_source(&source_ref, action)?;
    let file_evidence = capture_logic_mod_file(root, &source_ref)?;
    ensure_counterpart_absent(root, &destination_ref)?;
    Ok(LogicModFreshEvidence {
        selected_item_id: item.id.clone(),
        source_ref,
        destination_ref,
        root_identity: file_evidence.0,
        logicmods_identity: file_evidence.1,
        source_identity: file_evidence.2,
        source_size: file_evidence.3,
        source_sha256: file_evidence.4,
    })
}

fn fresh_candidate(
    root: &Path,
    selected_item_id: &str,
    action: LogicModToggleAction,
) -> Result<LogicModFreshEvidence, String> {
    let root_text = root.to_string_lossy();
    let item = resolve_inventory_item(&root_text, selected_item_id)?;
    evidence_from_item(root, &item, action)
}

/// Return a tuple of selected root identity, LogicMods identity, file identity,
/// size, and SHA-256 from verified native handles.
fn capture_logic_mod_file(
    root: &Path,
    source_ref: &str,
) -> Result<(String, String, String, u64, String), String> {
    if !root.is_absolute()
        || root.components().any(|component| {
            matches!(
                component,
                std::path::Component::CurDir | std::path::Component::ParentDir
            )
        })
    {
        return Err("INVALID_ROOT".into());
    }
    let leaf = source_ref
        .strip_prefix(LOGIC_MODS_PREFIX)
        .filter(|value| !value.is_empty() && !value.contains(['\\', '/', ':']))
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    let lower = leaf.to_ascii_lowercase();
    if !(lower.ends_with(".pak") || lower.ends_with(".pak.disabled"))
        || (lower.ends_with(".pak.disabled")
            && lower[..lower.len() - ".disabled".len()].ends_with(".disabled"))
    {
        return Err("UNSUPPORTED_SOURCE".into());
    }
    let pal_path = root.join("Pal");
    let content_path = pal_path.join("Content");
    let paks_path = content_path.join("Paks");
    let logicmods_path = paks_path.join("LogicMods");
    let source_path = logicmods_path.join(leaf);
    let _boundary_lock = transaction::lock_directories(&[
        root,
        &pal_path,
        &content_path,
        &paks_path,
        &logicmods_path,
    ])?;
    let (_, root_identity) = transaction::open_verified_directory(root)?;
    let (_, _) = transaction::open_verified_directory(&pal_path)?;
    let (_, _) = transaction::open_verified_directory(&content_path)?;
    let (_, _) = transaction::open_verified_directory(&paks_path)?;
    let (_, logicmods_identity) = transaction::open_verified_directory(&logicmods_path)
        .map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING".to_string())?;
    let (mut source_handle, source_identity) = transaction::open_verified_regular(&source_path)
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
    let source_metadata = source_handle
        .metadata()
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
    if source_metadata.len() == 0 {
        return Err("SOURCE_EMPTY".into());
    }
    let digest = transaction::digest_handle(&mut source_handle)
        .map_err(|_| "SOURCE_DIGEST_UNVERIFIED".to_string())?;
    if source_handle
        .metadata()
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?
        .len()
        != source_metadata.len()
    {
        return Err("SOURCE_CHANGED_DURING_HASH".into());
    }
    for entry in fs::read_dir(&logicmods_path).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")? {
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
    Ok((
        transaction::identity_string(&root_identity),
        transaction::identity_string(&logicmods_identity),
        transaction::identity_string(&source_identity),
        source_metadata.len(),
        digest.iter().map(|byte| format!("{byte:02x}")).collect(),
    ))
}

fn ensure_counterpart_absent(root: &Path, destination_ref: &str) -> Result<(), String> {
    let leaf = destination_ref
        .strip_prefix(LOGIC_MODS_PREFIX)
        .filter(|value| !value.is_empty() && !value.contains(['\\', '/', ':']))
        .ok_or_else(|| "UNSUPPORTED_DESTINATION_LAYOUT".to_string())?;
    let directory = root
        .join("Pal")
        .join("Content")
        .join("Paks")
        .join("LogicMods");
    for entry in fs::read_dir(&directory).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")? {
        let entry = entry.map_err(|_| "LOGICMODS_CHILD_UNSAFE")?;
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(leaf)
        {
            return Err("DESTINATION_ALREADY_EXISTS".into());
        }
    }
    Ok(())
}

fn optional_safe_path_exists(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata_is_reparse(&metadata) => Err("PATH_REPARSE_REJECTED".into()),
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err("PATH_IDENTITY_UNVERIFIED".into()),
    }
}

fn record_from_evidence(
    operation_id: String,
    candidate_root: String,
    action: LogicModToggleAction,
    evidence: &LogicModFreshEvidence,
) -> LogicModToggleRecord {
    LogicModToggleRecord {
        version: "palguard.logic-mod-toggle.v1".into(),
        operation_id,
        candidate_root,
        selected_item_id: evidence.selected_item_id.clone(),
        action,
        source_ref: evidence.source_ref.clone(),
        destination_ref: evidence.destination_ref.clone(),
        root_identity: evidence.root_identity.clone(),
        logicmods_identity: evidence.logicmods_identity.clone(),
        source_identity: evidence.source_identity.clone(),
        source_size: evidence.source_size,
        source_sha256: evidence.source_sha256.clone(),
    }
}

fn transaction_evidence(record: &LogicModToggleRecord) -> transaction::LogicModToggleEvidence {
    transaction::LogicModToggleEvidence {
        root_identity: record.root_identity.clone(),
        logicmods_identity: record.logicmods_identity.clone(),
        source_identity: record.source_identity.clone(),
        source_size: record.source_size,
        source_sha256: record.source_sha256.clone(),
    }
}

fn valid_record(record: &LogicModToggleRecord, directory: &Path) -> bool {
    if record.version != "palguard.logic-mod-toggle.v1"
        || !valid_operation_id(&record.operation_id)
        || directory.file_name().and_then(|name| name.to_str()) != Some(&record.operation_id)
        || !valid_root_locator(&record.candidate_root)
        || record.source_size == 0
        || record.source_sha256.len() != 64
        || !record
            .source_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
        || transaction::identity_from_string(&record.root_identity).is_err()
        || transaction::identity_from_string(&record.logicmods_identity).is_err()
        || transaction::identity_from_string(&record.source_identity).is_err()
        || record.selected_item_id
            != format!("logic-mod:{}", record.source_ref.to_ascii_lowercase())
    {
        return false;
    }
    pair_from_source(&record.source_ref, record.action)
        .is_ok_and(|destination| destination == record.destination_ref)
}

fn write_record(directory: &Path, record: &LogicModToggleRecord) -> Result<(), String> {
    let bytes = serde_json::to_vec(record).map_err(|_| "EVIDENCE_WRITE_FAILED".to_string())?;
    if bytes.len() as u64 > MAX_EVIDENCE_BYTES {
        return Err("EVIDENCE_LIMIT".into());
    }
    let (directory_handle, _) = transaction::open_verified_directory(directory)?;
    let mut file = transaction::open_relative_regular(&directory_handle, EVIDENCE_NAME, true, true)
        .map_err(|_| "EVIDENCE_WRITE_FAILED".to_string())?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| "EVIDENCE_WRITE_FAILED".to_string())?;
    drop(file);
    let path = directory.join(EVIDENCE_NAME);
    let mut permissions = fs::metadata(&path)
        .map_err(|_| "EVIDENCE_WRITE_FAILED".to_string())?
        .permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).map_err(|_| "EVIDENCE_WRITE_FAILED".to_string())
}

fn read_record(directory: &Path) -> Result<LogicModToggleRecord, String> {
    let (directory_handle, _) = transaction::open_verified_directory(directory)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let mut file =
        transaction::open_relative_regular(&directory_handle, EVIDENCE_NAME, false, false)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let metadata = file
        .metadata()
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if !metadata.is_file()
        || metadata_is_reparse(&metadata)
        || !metadata.permissions().readonly()
        || metadata.len() > MAX_EVIDENCE_BYTES
    {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut bytes)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let record: LogicModToggleRecord =
        serde_json::from_slice(&bytes).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if !valid_record(&record, directory) {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(record)
}

fn validate_namespace(state: &Path) -> Result<PathBuf, String> {
    let directory = toggle_state_path(state);
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(directory),
        Ok(_) => Err("RECOVERY_BLOCKED".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err("PROVENANCE_NOT_FOUND".into())
        }
        Err(_) => Err("RECOVERY_BLOCKED".into()),
    }
}

fn validate_namespace_records(namespace: &Path) -> Result<(), String> {
    let mut count = 0;
    for entry in fs::read_dir(namespace).map_err(|_| "RECOVERY_BLOCKED".to_string())? {
        count += 1;
        if count > MAX_TOGGLE_OPERATIONS {
            return Err("RECOVERY_BLOCKED".into());
        }
        let entry = entry.map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_BLOCKED")?;
        if metadata_is_reparse(&metadata) || !metadata.is_dir() {
            return Err("RECOVERY_BLOCKED".into());
        }
        let _ = read_record(&entry.path())?;
    }
    Ok(())
}

fn active_recovery(
    rename_state: &Path,
) -> Result<Option<(RecoveryCandidate, LogicModToggleRecord, PathBuf)>, String> {
    let namespace = match validate_namespace(rename_state) {
        Ok(value) => value,
        Err(error) if error == "PROVENANCE_NOT_FOUND" => return Ok(None),
        Err(error) => return Err(error),
    };
    validate_namespace_records(&namespace)?;
    let Some(candidate) = transaction::discover_real_logic_mod_toggle_recovery(&namespace)? else {
        return Ok(None);
    };
    let directory = operation_directory(&namespace, &candidate.transaction_id)?;
    let record = read_record(&directory)?;
    if record.candidate_root != candidate.root_ref
        || record.source_ref != candidate.source_ref
        || record.destination_ref != candidate.destination_ref
    {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(Some((candidate, record, namespace)))
}

/// Read-only check called by all other write recovery scanners. An invalid or
/// ambiguous LogicMod toggle namespace remains a blocker.
pub(crate) fn has_unfinished_logic_mod_toggle(rename_state: &Path) -> Result<bool, String> {
    Ok(active_recovery(rename_state)?.is_some())
}

fn cross_operation_blocked(rename_state: &Path) -> Result<bool, String> {
    Ok(crate::config_edit::blocks_new_operation(rename_state)
        || matches!(
            transaction::discover_real_recovery_for_logic_mod_toggle(rename_state),
            Ok(Some(_)) | Err(_)
        )
        || crate::ue4ss_transaction::has_unfinished_recovery(rename_state)
        || crate::manual_pak_batch::has_unfinished_batch(rename_state)?
        || crate::manual_pak_install::has_unfinished_install(rename_state)?
        || crate::manual_pak_uninstall::has_unfinished_uninstall(rename_state)?
        || crate::manual_pak_batch_install::has_unfinished_batch_install(rename_state)?
        || crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(rename_state)?
        || crate::logic_mod_install::has_unfinished_logic_mod_install(rename_state)?
        || crate::logic_mod_uninstall::has_unfinished_logic_mod_uninstall(rename_state)?
        || crate::logic_mod_update::has_unfinished_logic_mod_update(rename_state)?)
}

fn process_gate() -> Option<String> {
    #[cfg(test)]
    {
        None
    }
    #[cfg(not(test))]
    {
        process_blocker()
    }
}

fn evidence_matches(record: &LogicModToggleRecord, evidence: &LogicModFreshEvidence) -> bool {
    record.selected_item_id == evidence.selected_item_id
        && record.source_ref == evidence.source_ref
        && record.destination_ref == evidence.destination_ref
        && record.root_identity == evidence.root_identity
        && record.logicmods_identity == evidence.logicmods_identity
        && record.source_identity == evidence.source_identity
        && record.source_size == evidence.source_size
        && record
            .source_sha256
            .eq_ignore_ascii_case(&evidence.source_sha256)
}

fn response_for_record(
    status: &str,
    record: &LogicModToggleRecord,
    approval_required: bool,
    blockers: Vec<String>,
) -> LogicModToggleResponse {
    response(
        status,
        Some(record.operation_id.clone()),
        Some(record),
        approval_required,
        blockers,
    )
}

fn prepare_recovery_for_selected_item(
    state: &ManualPakWriteState,
    requested_root: &str,
    root: &Path,
    selected_source: &str,
    candidate: &RecoveryCandidate,
    record: LogicModToggleRecord,
    namespace: PathBuf,
) -> LogicModToggleResponse {
    if record.candidate_root != requested_root
        || (selected_source != record.source_ref && selected_source != record.destination_ref)
        || candidate.transaction_id != record.operation_id
        || validate_recovery_live_evidence(root, &record).is_err()
    {
        return response_for_record(
            "blocked",
            &record,
            false,
            vec!["RECOVERY_ROOT_ITEM_OR_EVIDENCE_MISMATCH".into()],
        );
    }
    match state.logic_mod_toggle_pending.lock() {
        Ok(mut pending) => {
            *pending = Some(PendingLogicModToggle {
                operation_id: record.operation_id.clone(),
                state_directory: namespace,
                record: record.clone(),
                recovery: true,
            });
            response_for_record(
                "recovery-required",
                &record,
                true,
                vec!["RECOVERY_REQUIRED".into()],
            )
        }
        Err(_) => response_for_record("blocked", &record, false, vec!["STATE_LOCK_FAILED".into()]),
    }
}

fn result_response(
    result: TransactionResult,
    record: &LogicModToggleRecord,
) -> LogicModToggleResponse {
    match result {
        TransactionResult::Committed => response_for_record("committed", record, false, Vec::new()),
        TransactionResult::RolledBack => {
            response_for_record("rolled-back", record, false, vec!["ROLLED_BACK".into()])
        }
        TransactionResult::Blocked(code) => {
            response_for_record("blocked", record, false, vec![code])
        }
        TransactionResult::RecoveryBlocked(code)
        | TransactionResult::RollbackFailed(code)
        | TransactionResult::JournalFailed(code) => response_for_record(
            "recovery-required",
            record,
            false,
            vec!["RECOVERY_REQUIRED".into(), code],
        ),
    }
}

pub(crate) fn prepare_logic_mod_toggle<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareLogicModToggleRequest,
) -> Result<LogicModToggleResponse, String> {
    let rename_state = transaction_state_directory(app)?;
    prepare_logic_mod_toggle_at_state(state, request, rename_state)
}

pub(crate) fn prepare_logic_mod_toggle_at_state(
    state: &ManualPakWriteState,
    request: PrepareLogicModToggleRequest,
    rename_state: PathBuf,
) -> Result<LogicModToggleResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_root_locator(&request.candidate_root) || !valid_text(&request.selected_item_id, 512) {
        return Err("INVALID_REQUEST".into());
    }
    if crate::manual_pak_write::has_pending_operation(state)? {
        return Ok(response_for_action(
            "blocked",
            request.requested_action,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    if cross_operation_blocked(&rename_state)? {
        return Ok(response_for_action(
            "blocked",
            request.requested_action,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if let Some(blocker) = process_gate() {
        return Ok(response_for_action(
            "blocked",
            request.requested_action,
            vec![blocker],
        ));
    }
    let root = PathBuf::from(&request.candidate_root);
    let selected = match resolve_inventory_item(&request.candidate_root, &request.selected_item_id)
    {
        Ok(item) => item,
        Err(error) => {
            return Ok(response_for_action(
                "blocked",
                request.requested_action,
                vec![error],
            ))
        }
    };
    let selected_source = match source_from_item(&selected) {
        Ok(value) => value,
        Err(error) => {
            return Ok(response_for_action(
                "blocked",
                request.requested_action,
                vec![error],
            ))
        }
    };
    let toggle_state = ensure_toggle_state_directory(&rename_state)?;

    if let Some((candidate, record, namespace)) = active_recovery(&rename_state)? {
        return Ok(prepare_recovery_for_selected_item(
            state,
            &request.candidate_root,
            &root,
            &selected_source,
            &candidate,
            record,
            namespace,
        ));
    }

    let evidence = match evidence_from_item(&root, &selected, request.requested_action) {
        Ok(value) => value,
        Err(error) => {
            return Ok(response_for_action(
                "blocked",
                request.requested_action,
                vec![error],
            ))
        }
    };
    if let Some(blocker) = process_gate() {
        return Ok(response_for_action(
            "blocked",
            request.requested_action,
            vec![blocker],
        ));
    }
    let operation_id = next_operation_id();
    let record = record_from_evidence(
        operation_id.clone(),
        request.candidate_root,
        request.requested_action,
        &evidence,
    );
    let _transaction = match RenameTransaction::prepare_real_logic_mod_toggle(
        &root,
        &toggle_state,
        operation_id.clone(),
        record.source_ref.clone(),
        record.action.is_enable(),
        transaction_evidence(&record),
    ) {
        Ok(value) => value,
        Err(error) => {
            return Ok(response_for_action(
                "blocked",
                request.requested_action,
                vec![error],
            ))
        }
    };
    let directory = operation_directory(&toggle_state, &operation_id)?;
    write_record(&directory, &record)?;
    // Creation alone is not authorization. Keep the prepared transaction
    // pending until the matching user approval reaches Execute.
    *state
        .logic_mod_toggle_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingLogicModToggle {
        operation_id: operation_id.clone(),
        state_directory: toggle_state,
        record: record.clone(),
        recovery: false,
    });
    Ok(response_for_record("prepared", &record, true, Vec::new()))
}

fn validate_recovery_live_evidence(
    root: &Path,
    record: &LogicModToggleRecord,
) -> Result<(), String> {
    let root_path = PathBuf::from(&record.candidate_root);
    if &root_path != root {
        return Err("RECOVERY_ROOT_MISMATCH".into());
    }
    let source_path = root.join(
        record
            .source_ref
            .replace('\\', std::path::MAIN_SEPARATOR_STR),
    );
    let destination_path = root.join(
        record
            .destination_ref
            .replace('\\', std::path::MAIN_SEPARATOR_STR),
    );
    let source_present = optional_safe_path_exists(&source_path)?;
    let destination_present = optional_safe_path_exists(&destination_path)?;
    if source_present == destination_present {
        return Err("RECOVERY_PATH_STATE_AMBIGUOUS".into());
    }
    let current_ref = if source_present {
        &record.source_ref
    } else {
        &record.destination_ref
    };
    let (root_identity, logicmods_identity, source_identity, source_size, source_sha256) =
        capture_logic_mod_file(root, current_ref)?;
    if root_identity != record.root_identity
        || logicmods_identity != record.logicmods_identity
        || source_identity != record.source_identity
        || source_size != record.source_size
        || !source_sha256.eq_ignore_ascii_case(&record.source_sha256)
    {
        return Err("RECOVERY_EVIDENCE_MISMATCH".into());
    }
    Ok(())
}

fn verify_moved_destination(root: &Path, record: &LogicModToggleRecord) -> Result<(), String> {
    let source_path = root.join(
        record
            .source_ref
            .replace('\\', std::path::MAIN_SEPARATOR_STR),
    );
    if optional_safe_path_exists(&source_path)? {
        return Err("SOURCE_STILL_PRESENT".into());
    }
    let (root_identity, logicmods_identity, destination_identity, size, digest) =
        capture_logic_mod_file(root, &record.destination_ref)?;
    if root_identity != record.root_identity
        || logicmods_identity != record.logicmods_identity
        || destination_identity != record.source_identity
        || size != record.source_size
        || !digest.eq_ignore_ascii_case(&record.source_sha256)
    {
        return Err("DESTINATION_VERIFICATION_FAILED".into());
    }
    Ok(())
}

fn execute_logic_mod_toggle_with_reader<F>(
    state: &ManualPakWriteState,
    request: ExecuteLogicModToggleRequest,
    mut fresh_reader: F,
) -> Result<LogicModToggleResponse, String>
where
    F: FnMut(&PendingLogicModToggle) -> Result<LogicModFreshEvidence, String>,
{
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_operation_id(&request.operation_id) || !request.approved {
        return Err("APPROVAL_REQUIRED".into());
    }
    let pending = {
        let mut guard = state
            .logic_mod_toggle_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
        let current = guard
            .as_ref()
            .ok_or_else(|| "NO_PENDING_LOGIC_MOD_TOGGLE".to_string())?;
        if current.operation_id != request.operation_id {
            return Err("APPROVAL_BINDING_MISMATCH".into());
        }
        guard.take().expect("pending checked above")
    };
    let root = PathBuf::from(&pending.record.candidate_root);
    if let Some(blocker) = process_gate() {
        return Ok(response_for_record(
            "blocked",
            &pending.record,
            false,
            vec![blocker],
        ));
    }
    if pending.recovery {
        if validate_recovery_live_evidence(&root, &pending.record).is_err() {
            return Ok(response_for_record(
                "recovery-required",
                &pending.record,
                false,
                vec!["RECOVERY_EVIDENCE_MISMATCH".into()],
            ));
        }
        let result = RenameTransaction::recover_existing_real_logic_mod_toggle(
            &root,
            &pending.state_directory,
            &pending.operation_id,
            transaction_evidence(&pending.record),
        );
        if result == TransactionResult::RolledBack
            && validate_recovery_source_restored(&root, &pending.record).is_err()
        {
            return Ok(response_for_record(
                "recovery-required",
                &pending.record,
                false,
                vec!["RECOVERY_VERIFICATION_FAILED".into()],
            ));
        }
        return Ok(result_response(result, &pending.record));
    }

    let fresh = match fresh_reader(&pending) {
        Ok(value) => value,
        Err(error) => {
            return Ok(response_for_record(
                "blocked",
                &pending.record,
                false,
                vec![error],
            ))
        }
    };
    if !evidence_matches(&pending.record, &fresh) {
        return Ok(response_for_record(
            "blocked",
            &pending.record,
            false,
            vec!["TARGET_CHANGED_SINCE_PREVIEW".into()],
        ));
    }
    let mut transaction = RenameTransaction::open_existing_real_logic_mod_toggle(
        &root,
        &pending.state_directory,
        &pending.operation_id,
        transaction_evidence(&pending.record),
    )?;
    let mut approval = transaction.approval();
    transaction.consume_approval(&mut approval)?;
    if let Err(error) = transaction.backup() {
        return Ok(response_for_record(
            "recovery-required",
            &pending.record,
            false,
            vec!["BACKUP_FAILED".into(), error],
        ));
    }
    let after_backup = match fresh_reader(&pending) {
        Ok(value) => value,
        Err(error) => {
            return Ok(response_for_record(
                "blocked",
                &pending.record,
                false,
                vec![error],
            ))
        }
    };
    if !evidence_matches(&pending.record, &after_backup) {
        return Ok(response_for_record(
            "blocked",
            &pending.record,
            false,
            vec!["TARGET_CHANGED_BEFORE_APPLY".into()],
        ));
    }
    if let Some(blocker) = process_gate() {
        return Ok(response_for_record(
            "blocked",
            &pending.record,
            false,
            vec![blocker],
        ));
    }
    if let Err(result) = transaction.apply_with_final_gate(|| process_gate().map_or(Ok(()), Err)) {
        return Ok(result_response(result, &pending.record));
    }
    if verify_moved_destination(&root, &pending.record).is_err() {
        return Ok(match transaction.rollback() {
            Ok(()) => response_for_record(
                "rolled-back",
                &pending.record,
                false,
                vec![
                    "DESTINATION_VERIFICATION_FAILED".into(),
                    "ROLLED_BACK".into(),
                ],
            ),
            Err(error) => response_for_record(
                "recovery-required",
                &pending.record,
                false,
                vec!["RECOVERY_REQUIRED".into(), error],
            ),
        });
    }
    let result = transaction.finalize();
    Ok(result_response(result, &pending.record))
}

fn validate_recovery_source_restored(
    root: &Path,
    record: &LogicModToggleRecord,
) -> Result<(), String> {
    let (root_identity, logicmods_identity, _source_identity, source_size, digest) =
        capture_logic_mod_file(root, &record.source_ref)?;
    let destination = root.join(
        record
            .destination_ref
            .replace('\\', std::path::MAIN_SEPARATOR_STR),
    );
    if optional_safe_path_exists(&destination)?
        || root_identity != record.root_identity
        || logicmods_identity != record.logicmods_identity
        || source_size != record.source_size
        || !digest.eq_ignore_ascii_case(&record.source_sha256)
    {
        return Err("RECOVERY_VERIFICATION_FAILED".into());
    }
    Ok(())
}

pub(crate) fn execute_logic_mod_toggle(
    state: &ManualPakWriteState,
    request: ExecuteLogicModToggleRequest,
) -> Result<LogicModToggleResponse, String> {
    execute_logic_mod_toggle_with_reader(state, request, |pending| {
        fresh_candidate(
            Path::new(&pending.record.candidate_root),
            &pending.record.selected_item_id,
            pending.record.action,
        )
    })
}

#[tauri::command(rename = "prepare_logic_mod_toggle")]
pub(crate) fn prepare_logic_mod_toggle_command<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, ManualPakWriteState>,
    request: PrepareLogicModToggleRequest,
) -> Result<LogicModToggleResponse, String> {
    prepare_logic_mod_toggle(&app, &state, request)
}

#[tauri::command(rename = "execute_logic_mod_toggle")]
pub(crate) fn execute_logic_mod_toggle_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteLogicModToggleRequest,
) -> Result<LogicModToggleResponse, String> {
    execute_logic_mod_toggle(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transaction;
    use std::fs::OpenOptions;
    use std::sync::atomic::{AtomicU64, Ordering};

    static FIXTURE_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn fixture(label: &str) -> (PathBuf, PathBuf, PathBuf) {
        let id = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let base =
            std::env::temp_dir().join(format!("palguard-pm34-{}-{label}-{id}", std::process::id()));
        let root = base.join("Palworld");
        let rename_state = base.join("write-transactions");
        fs::create_dir_all(root.join(r"Pal\Content\Paks\LogicMods")).unwrap();
        fs::create_dir_all(&rename_state).unwrap();
        (base, root, rename_state)
    }

    fn inventory_item(source_ref: &str) -> crate::inventory::InventoryItem {
        crate::inventory::InventoryItem {
            id: format!("logic-mod:{}", source_ref.to_ascii_lowercase()),
            technology_candidate: "logic-mod".into(),
            relative_path: source_ref.into(),
            kind: if source_ref.to_ascii_lowercase().ends_with(".pak") {
                "pak".into()
            } else {
                "file".into()
            },
            validation_state: "candidate".into(),
            evidence_summary: "synthetic fixture".into(),
            diagnostics: Vec::new(),
        }
    }

    fn prepare_synthetic(
        state: &ManualPakWriteState,
        root: &Path,
        rename_state: &Path,
        source_ref: &str,
        action: LogicModToggleAction,
    ) -> LogicModToggleResponse {
        let item = inventory_item(source_ref);
        let evidence = evidence_from_item(root, &item, action).unwrap();
        let state_directory = ensure_toggle_state_directory(rename_state).unwrap();
        let operation_id = next_operation_id();
        let candidate_root = root.to_string_lossy().into_owned();
        let record = record_from_evidence(operation_id.clone(), candidate_root, action, &evidence);
        let _transaction = RenameTransaction::prepare_real_logic_mod_toggle(
            root,
            &state_directory,
            operation_id.clone(),
            source_ref.into(),
            action.is_enable(),
            transaction_evidence(&record),
        )
        .unwrap();
        let directory = operation_directory(&state_directory, &operation_id).unwrap();
        write_record(&directory, &record).unwrap();
        *state.logic_mod_toggle_pending.lock().unwrap() = Some(PendingLogicModToggle {
            operation_id: operation_id.clone(),
            state_directory,
            record: record.clone(),
            recovery: false,
        });
        response_for_record("prepared", &record, true, Vec::new())
    }

    fn fixture_fresh_reader(
        root: PathBuf,
    ) -> impl FnMut(&PendingLogicModToggle) -> Result<LogicModFreshEvidence, String> {
        move |pending| {
            let item = inventory_item(&pending.record.source_ref);
            evidence_from_item(&root, &item, pending.record.action)
        }
    }

    fn prepare_request(root: &Path) -> PrepareLogicModToggleRequest {
        PrepareLogicModToggleRequest {
            candidate_root: root.to_string_lossy().into_owned(),
            selected_item_id: "logic-mod:pal\\content\\paks\\logicmods\\example.pak".into(),
            requested_action: LogicModToggleAction::Disable,
        }
    }

    #[test]
    fn exact_pairs_preserve_basename_and_reject_nested_or_double_suffix() {
        assert_eq!(
            pair_from_source(
                r"Pal\Content\Paks\LogicMods\Example.pak",
                LogicModToggleAction::Disable
            )
            .unwrap(),
            r"Pal\Content\Paks\LogicMods\Example.pak.disabled"
        );
        assert_eq!(
            pair_from_source(
                r"Pal\Content\Paks\LogicMods\Example.pak.disabled",
                LogicModToggleAction::Enable
            )
            .unwrap(),
            r"Pal\Content\Paks\LogicMods\Example.pak"
        );
        for path in [
            r"Pal\Content\Paks\LogicMods\Sub\Example.pak",
            r"Pal\Content\Paks\Other\Example.pak",
            r"Pal\Content\Paks\LogicMods\Example.pak.disabled.disabled",
        ] {
            assert!(action_for_source(path).is_err(), "{path}");
        }
    }

    #[test]
    fn selected_item_requires_logic_mod_technology_and_exact_direct_child() {
        let valid = inventory_item(r"Pal\Content\Paks\LogicMods\Example.pak");
        assert_eq!(source_from_item(&valid).unwrap(), valid.relative_path);
        let mut wrong_technology = valid.clone();
        wrong_technology.technology_candidate = "manual-pak".into();
        assert!(source_from_item(&wrong_technology).is_err());
        let mut stale_id = valid.clone();
        stale_id.id = "logic-mod:stale-item-id".into();
        assert_eq!(
            source_from_item(&stale_id).unwrap_err(),
            "SELECTED_ITEM_ID_MISMATCH"
        );
        assert_eq!(
            select_fresh_inventory_item(vec![valid.clone()], "logic-mod:missing").unwrap_err(),
            "SELECTED_ITEM_NOT_FOUND"
        );
        assert_eq!(
            select_fresh_inventory_item(vec![valid.clone(), valid.clone()], &valid.id).unwrap_err(),
            "SELECTED_ITEM_AMBIGUOUS"
        );
        let mut nested = valid;
        nested.relative_path = r"Pal\Content\Paks\LogicMods\Sub\Example.pak".into();
        nested.id = format!("logic-mod:{}", nested.relative_path.to_ascii_lowercase());
        assert!(source_from_item(&nested).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_disable_and_enable_commit_with_digest_and_journal_preserved() {
        for (label, source_ref, action, destination_ref) in [
            (
                "disable",
                r"Pal\Content\Paks\LogicMods\Example.pak",
                LogicModToggleAction::Disable,
                r"Pal\Content\Paks\LogicMods\Example.pak.disabled",
            ),
            (
                "enable",
                r"Pal\Content\Paks\LogicMods\Example2.pak.disabled",
                LogicModToggleAction::Enable,
                r"Pal\Content\Paks\LogicMods\Example2.pak",
            ),
        ] {
            let (base, root, rename_state) = fixture(label);
            let source = root.join(source_ref.replace('\\', std::path::MAIN_SEPARATOR_STR));
            fs::write(&source, b"synthetic-logic-mod-pak").unwrap();
            let state = ManualPakWriteState::default();
            let preview = prepare_synthetic(&state, &root, &rename_state, source_ref, action);
            let record = state
                .logic_mod_toggle_pending
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .record
                .clone();
            let result = execute_logic_mod_toggle_with_reader(
                &state,
                ExecuteLogicModToggleRequest {
                    operation_id: preview.operation_id.unwrap(),
                    approved: true,
                },
                fixture_fresh_reader(root.clone()),
            )
            .unwrap();
            let destination =
                root.join(destination_ref.replace('\\', std::path::MAIN_SEPARATOR_STR));
            assert_eq!(result.status, "committed");
            assert!(!source.exists());
            assert_eq!(fs::read(&destination).unwrap(), b"synthetic-logic-mod-pak");
            let destination_digest = transaction::read_only_file_digest(&destination).unwrap();
            assert_eq!(destination_digest.0, record.source_size);
            assert_eq!(destination_digest.1, record.source_sha256);
            let journal = fs::read_to_string(
                operation_directory(&toggle_state_path(&rename_state), &record.operation_id)
                    .unwrap()
                    .join("journal.jsonl"),
            )
            .unwrap();
            assert!(journal.contains("COMMITTED"));
            assert!(
                transaction::discover_real_logic_mod_toggle_recovery(&toggle_state_path(
                    &rename_state
                ))
                .unwrap()
                .is_none()
            );
            assert!(!has_unfinished_logic_mod_toggle(&rename_state).unwrap());
            assert!(transaction::discover_real_recovery(&rename_state)
                .unwrap()
                .is_none());
            fs::remove_dir_all(base).unwrap();
        }
    }

    #[cfg(windows)]
    #[test]
    fn destination_collision_and_identity_drift_block_without_overwrite() {
        let (base, root, rename_state) = fixture("collision");
        let source = root.join(r"Pal\Content\Paks\LogicMods\Example.pak");
        let destination = root.join(r"Pal\Content\Paks\LogicMods\Example.pak.disabled");
        fs::write(&source, b"original-content").unwrap();
        fs::write(&destination, b"foreign-content").unwrap();
        let state = ManualPakWriteState::default();
        let error = evidence_from_item(
            &root,
            &inventory_item(r"Pal\Content\Paks\LogicMods\Example.pak"),
            LogicModToggleAction::Disable,
        )
        .unwrap_err();
        assert_eq!(error, "DESTINATION_ALREADY_EXISTS");
        assert_eq!(fs::read(&destination).unwrap(), b"foreign-content");

        fs::remove_file(&destination).unwrap();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            r"Pal\Content\Paks\LogicMods\Example.pak",
            LogicModToggleAction::Disable,
        );
        fs::remove_file(&source).unwrap();
        fs::write(&source, b"original-content").unwrap();
        let result = execute_logic_mod_toggle_with_reader(
            &state,
            ExecuteLogicModToggleRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
            },
            fixture_fresh_reader(root.clone()),
        )
        .unwrap();
        assert_eq!(result.status, "blocked");
        assert_eq!(fs::read(&source).unwrap(), b"original-content");
        assert!(!destination.exists());
        fs::remove_dir_all(base).unwrap();

        let (base, root, rename_state) = fixture("content-drift");
        let source = root.join(r"Pal\Content\Paks\LogicMods\Example.pak");
        let destination = root.join(r"Pal\Content\Paks\LogicMods\Example.pak.disabled");
        fs::write(&source, b"original-content").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            r"Pal\Content\Paks\LogicMods\Example.pak",
            LogicModToggleAction::Disable,
        );
        fs::write(&source, b"changed-content-and-size").unwrap();
        let result = execute_logic_mod_toggle_with_reader(
            &state,
            ExecuteLogicModToggleRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
            },
            fixture_fresh_reader(root.clone()),
        )
        .unwrap();
        assert_eq!(result.status, "blocked");
        assert_eq!(fs::read(&source).unwrap(), b"changed-content-and-size");
        assert!(!destination.exists());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn case_insensitive_destination_collision_is_blocked_and_preserved() {
        let (base, root, _) = fixture("case-collision");
        let source = root.join(r"Pal\Content\Paks\LogicMods\Example.pak");
        let collision = root.join(r"Pal\Content\Paks\LogicMods\EXAMPLE.PAK.DISABLED");
        fs::write(&source, b"original-content").unwrap();
        let mut foreign = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&collision)
            .unwrap();
        foreign.write_all(b"foreign-content").unwrap();
        drop(foreign);

        let result = evidence_from_item(
            &root,
            &inventory_item(r"Pal\Content\Paks\LogicMods\Example.pak"),
            LogicModToggleAction::Disable,
        );
        assert_eq!(result.unwrap_err(), "DESTINATION_ALREADY_EXISTS");
        assert_eq!(fs::read(&collision).unwrap(), b"foreign-content");
        assert_eq!(fs::read(&source).unwrap(), b"original-content");
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn missing_or_reparse_logicmods_directory_is_rejected() {
        let (base, root, _) = fixture("logicmods-boundary");
        let logicmods = root.join(r"Pal\Content\Paks\LogicMods");
        let source = logicmods.join("Example.pak");
        fs::write(&source, b"synthetic-pak").unwrap();
        let item = inventory_item(r"Pal\Content\Paks\LogicMods\Example.pak");
        fs::remove_dir_all(&logicmods).unwrap();
        assert!(capture_logic_mod_file(&root, &item.relative_path).is_err());

        fs::create_dir(&logicmods).unwrap();
        fs::write(&source, b"synthetic-pak").unwrap();
        let outside = base.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::remove_file(&source).unwrap();
        fs::remove_dir(&logicmods).unwrap();
        let result = std::process::Command::new("cmd.exe")
            .args([
                "/C",
                "mklink",
                "/J",
                &logicmods.to_string_lossy(),
                &outside.to_string_lossy(),
            ])
            .output()
            .expect("mklink junction command");
        assert!(result.status.success(), "mklink failed");
        assert!(capture_logic_mod_file(&root, &item.relative_path).is_err());
        fs::remove_dir(&logicmods).unwrap();
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn backup_failure_and_final_gate_never_apply_the_rename() {
        let (base, root, rename_state) = fixture("backup-final-gate");
        let source_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let source = root.join(source_ref);
        let destination = root.join(r"Pal\Content\Paks\LogicMods\Example.pak.disabled");
        fs::write(&source, b"synthetic-pak").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            source_ref,
            LogicModToggleAction::Disable,
        );
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_toggle_pending
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let operation = operation_directory(&pending.state_directory, &operation_id).unwrap();
        fs::write(operation.join("backup.bin"), b"foreign-backup").unwrap();
        *state.logic_mod_toggle_pending.lock().unwrap() = Some(pending.clone());
        let result = execute_logic_mod_toggle_with_reader(
            &state,
            ExecuteLogicModToggleRequest {
                operation_id: operation_id.clone(),
                approved: true,
            },
            fixture_fresh_reader(root.clone()),
        )
        .unwrap();
        assert_eq!(result.status, "recovery-required");
        assert_eq!(fs::read(&source).unwrap(), b"synthetic-pak");
        assert!(!destination.exists());

        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn final_transaction_gate_and_directory_identity_are_revalidated() {
        let (base, root, rename_state) = fixture("final-gate");
        let source_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let source = root.join(source_ref);
        let destination = root.join(r"Pal\Content\Paks\LogicMods\Example.pak.disabled");
        fs::write(&source, b"synthetic-pak").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            source_ref,
            LogicModToggleAction::Disable,
        );
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_toggle_pending
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let mut transaction = RenameTransaction::open_existing_real_logic_mod_toggle(
            &root,
            &pending.state_directory,
            &operation_id,
            transaction_evidence(&pending.record),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        let result = transaction.apply_with_final_gate(|| Err("WRITE_BLOCKED_GAME_RUNNING".into()));
        assert!(matches!(
            result,
            Err(TransactionResult::Blocked(code)) if code == "WRITE_BLOCKED_GAME_RUNNING"
        ));
        assert!(source.is_file());
        assert!(!destination.exists());
        fs::remove_dir_all(base).unwrap();

        let (base, root, rename_state) = fixture("directory-identity");
        let source = root.join(source_ref);
        fs::write(&source, b"synthetic-pak").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            source_ref,
            LogicModToggleAction::Disable,
        );
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_toggle_pending
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let mut transaction = RenameTransaction::open_existing_real_logic_mod_toggle(
            &root,
            &pending.state_directory,
            &operation_id,
            transaction_evidence(&pending.record),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        let logicmods = root.join(r"Pal\Content\Paks\LogicMods");
        fs::rename(&logicmods, root.join(r"Pal\Content\Paks\LogicMods-old")).unwrap();
        fs::create_dir(&logicmods).unwrap();
        fs::write(logicmods.join("Example.pak"), b"synthetic-pak").unwrap();
        let result = transaction.apply();
        assert!(matches!(
            result,
            Err(TransactionResult::Blocked(code)) if code == "ROOT_OR_LOGICMODS_IDENTITY_CHANGED"
        ));
        assert!(logicmods.join("Example.pak").is_file());
        assert!(!logicmods.join("Example.pak.disabled").exists());
        fs::remove_dir_all(base).unwrap();

        let (base, root, rename_state) = fixture("root-identity");
        let source = root.join(source_ref);
        fs::write(&source, b"synthetic-pak").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            source_ref,
            LogicModToggleAction::Disable,
        );
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_toggle_pending
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let mut transaction = RenameTransaction::open_existing_real_logic_mod_toggle(
            &root,
            &pending.state_directory,
            &operation_id,
            transaction_evidence(&pending.record),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        let moved_root = base.join("Palworld-old");
        fs::rename(&root, &moved_root).unwrap();
        fs::create_dir_all(root.join(r"Pal\Content\Paks\LogicMods")).unwrap();
        fs::write(root.join(source_ref), b"synthetic-pak").unwrap();
        let result = transaction.apply();
        assert!(matches!(
            result,
            Err(TransactionResult::Blocked(code)) if code == "ROOT_OR_LOGICMODS_IDENTITY_CHANGED"
        ));
        assert!(source.is_file());
        assert!(!root
            .join(r"Pal\Content\Paks\LogicMods\Example.pak.disabled")
            .exists());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn rollback_preserves_replaced_destination_and_requires_recovery() {
        let (base, root, rename_state) = fixture("unknown-destination-rollback");
        let source_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let source = root.join(source_ref);
        let destination = root.join(r"Pal\Content\Paks\LogicMods\Example.pak.disabled");
        fs::write(&source, b"synthetic-pak").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            source_ref,
            LogicModToggleAction::Disable,
        );
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_toggle_pending
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let mut transaction = RenameTransaction::open_existing_real_logic_mod_toggle(
            &root,
            &pending.state_directory,
            &operation_id,
            transaction_evidence(&pending.record),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        transaction.apply().unwrap();

        fs::remove_file(&destination).unwrap();
        fs::write(&destination, b"synthetic-pak").unwrap();
        let result = transaction.finalize();
        assert!(matches!(result, TransactionResult::RollbackFailed(_)));
        assert!(!source.exists());
        assert_eq!(fs::read(&destination).unwrap(), b"synthetic-pak");
        let journal = fs::read_to_string(
            operation_directory(&toggle_state_path(&rename_state), &operation_id)
                .unwrap()
                .join("journal.jsonl"),
        )
        .unwrap();
        assert!(!journal.contains("COMMITTED"));
        assert!(has_unfinished_logic_mod_toggle(&rename_state).unwrap());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn own_unfinished_toggle_is_recoverable_and_foreign_operations_are_blocked() {
        let (base, root, rename_state) = fixture("recovery");
        let source = root.join(r"Pal\Content\Paks\LogicMods\Example.pak");
        fs::write(&source, b"recovery-content").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            r"Pal\Content\Paks\LogicMods\Example.pak",
            LogicModToggleAction::Disable,
        );
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_toggle_pending
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let mut transaction = RenameTransaction::open_existing_real_logic_mod_toggle(
            &root,
            &pending.state_directory,
            &operation_id,
            transaction_evidence(&pending.record),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        assert!(has_unfinished_logic_mod_toggle(&rename_state).unwrap());
        assert!(transaction::discover_real_recovery(&rename_state).is_err());
        assert!(crate::manual_pak_write::real_recovery_blocks_new_operation(
            &rename_state
        ));

        let namespace = toggle_state_path(&rename_state);
        let candidate = transaction::discover_real_logic_mod_toggle_recovery(&namespace)
            .unwrap()
            .unwrap();
        let record = read_record(&operation_directory(&namespace, &operation_id).unwrap()).unwrap();
        let recovery = prepare_recovery_for_selected_item(
            &state,
            &root.to_string_lossy(),
            &root,
            r"Pal\Content\Paks\LogicMods\Example.pak",
            &candidate,
            record,
            namespace,
        );
        assert_eq!(recovery.status, "recovery-required");
        let recovered = execute_logic_mod_toggle(
            &state,
            ExecuteLogicModToggleRequest {
                operation_id: recovery.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(recovered.status, "rolled-back");
        assert!(source.is_file());
        assert!(!root
            .join(r"Pal\Content\Paks\LogicMods\Example.pak.disabled")
            .exists());
        assert!(!has_unfinished_logic_mod_toggle(&rename_state).unwrap());
        fs::remove_dir_all(base).unwrap();

        let (base, root, rename_state) = fixture("enable-recovery");
        let source_ref = r"Pal\Content\Paks\LogicMods\Example2.pak.disabled";
        let source = root.join(source_ref);
        let destination = root.join(r"Pal\Content\Paks\LogicMods\Example2.pak");
        fs::write(&source, b"enable-recovery-content").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            source_ref,
            LogicModToggleAction::Enable,
        );
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_toggle_pending
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let mut transaction = RenameTransaction::open_existing_real_logic_mod_toggle(
            &root,
            &pending.state_directory,
            &operation_id,
            transaction_evidence(&pending.record),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        let candidate =
            transaction::discover_real_logic_mod_toggle_recovery(&toggle_state_path(&rename_state))
                .unwrap()
                .unwrap();
        let record = read_record(
            &operation_directory(&toggle_state_path(&rename_state), &operation_id).unwrap(),
        )
        .unwrap();
        let recovery = prepare_recovery_for_selected_item(
            &state,
            &root.to_string_lossy(),
            &root,
            source_ref,
            &candidate,
            record,
            toggle_state_path(&rename_state),
        );
        assert_eq!(recovery.status, "recovery-required");
        let result = execute_logic_mod_toggle(
            &state,
            ExecuteLogicModToggleRequest {
                operation_id: recovery.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(result.status, "rolled-back");
        assert!(source.is_file());
        assert!(!destination.exists());
        assert!(!has_unfinished_logic_mod_toggle(&rename_state).unwrap());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn shared_write_interlock_blocks_manual_and_logic_mod_install_in_both_directions() {
        let (base, root, rename_state) = fixture("manual-to-toggle-interlock");
        let manual_source = root.join(r"Pal\Content\Paks\Manual.pak");
        fs::write(&manual_source, b"manual-pak").unwrap();
        RenameTransaction::prepare_real(
            &root,
            &rename_state,
            "manual-pending".into(),
            r"Pal\Content\Paks\Manual.pak".into(),
        )
        .unwrap();
        let toggle_result = prepare_logic_mod_toggle_at_state(
            &ManualPakWriteState::default(),
            prepare_request(&root),
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(toggle_result.status, "blocked");
        fs::remove_dir_all(base).unwrap();

        let (base, root, rename_state) = fixture("install-to-toggle-interlock");
        let external_source = base.join("external.pak");
        fs::write(&external_source, b"external-pak").unwrap();
        let state = ManualPakWriteState::default();
        let install_result = crate::logic_mod_install::prepare_logic_mod_install_at_state(
            &state,
            crate::logic_mod_install::PrepareLogicModInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: external_source.to_string_lossy().into_owned(),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(install_result.status, "prepared");
        state.logic_mod_pending.lock().unwrap().take();
        let toggle_result = prepare_logic_mod_toggle_at_state(
            &ManualPakWriteState::default(),
            prepare_request(&root),
            rename_state,
        )
        .unwrap();
        assert_eq!(toggle_result.status, "blocked");
        fs::remove_dir_all(base).unwrap();

        let (base, root, rename_state) = fixture("toggle-to-foreign-interlock");
        let source = root.join(r"Pal\Content\Paks\LogicMods\Example.pak");
        fs::write(&source, b"synthetic-pak").unwrap();
        let state = ManualPakWriteState::default();
        let preview = prepare_synthetic(
            &state,
            &root,
            &rename_state,
            r"Pal\Content\Paks\LogicMods\Example.pak",
            LogicModToggleAction::Disable,
        );
        let operation_id = preview.operation_id.unwrap();
        let pending = state
            .logic_mod_toggle_pending
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let mut transaction = RenameTransaction::open_existing_real_logic_mod_toggle(
            &root,
            &pending.state_directory,
            &operation_id,
            transaction_evidence(&pending.record),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        assert!(crate::manual_pak_write::real_recovery_blocks_new_operation(
            &rename_state
        ));
        let external_source = base.join("external.pak");
        fs::write(&external_source, b"external-pak").unwrap();
        let install_result = crate::logic_mod_install::prepare_logic_mod_install_at_state(
            &ManualPakWriteState::default(),
            crate::logic_mod_install::PrepareLogicModInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: external_source.to_string_lossy().into_owned(),
            },
            rename_state,
        )
        .unwrap();
        assert_eq!(install_result.status, "blocked");
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn unapproved_or_mismatched_execute_is_rejected() {
        let state = ManualPakWriteState::default();
        assert_eq!(
            execute_logic_mod_toggle(
                &state,
                ExecuteLogicModToggleRequest {
                    operation_id: "invalid".into(),
                    approved: false,
                }
            )
            .unwrap_err(),
            "APPROVAL_REQUIRED"
        );
        let pending = PendingLogicModToggle {
            operation_id: "pm34-test".into(),
            state_directory: PathBuf::new(),
            record: LogicModToggleRecord {
                version: "palguard.logic-mod-toggle.v1".into(),
                operation_id: "pm34-test".into(),
                candidate_root: "C:\\Palworld".into(),
                selected_item_id: "logic-mod:pal\\content\\paks\\logicmods\\a.pak".into(),
                action: LogicModToggleAction::Disable,
                source_ref: r"Pal\Content\Paks\LogicMods\A.pak".into(),
                destination_ref: r"Pal\Content\Paks\LogicMods\A.pak.disabled".into(),
                root_identity: "{}".into(),
                logicmods_identity: "{}".into(),
                source_identity: "{}".into(),
                source_size: 1,
                source_sha256: "0".repeat(64),
            },
            recovery: false,
        };
        *state.logic_mod_toggle_pending.lock().unwrap() = Some(pending);
        assert_eq!(
            execute_logic_mod_toggle(
                &state,
                ExecuteLogicModToggleRequest {
                    operation_id: "pm34-other".into(),
                    approved: true,
                }
            )
            .unwrap_err(),
            "APPROVAL_BINDING_MISMATCH"
        );
    }
}
