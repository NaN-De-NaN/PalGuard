//! PM-35: uninstall one exact LogicMod PAK published by a committed PM-33 install.
//!
//! This module owns a narrowly scoped delete operation. It never infers
//! authority from an inventory name and never deletes Lua/C++ companions,
//! directories, or more than one direct-child PAK component.

use crate::logic_mod_install::{self, CommittedLogicModInstall};
#[cfg(not(test))]
use crate::manual_pak_write::process_blocker;
use crate::manual_pak_write::{transaction_state_directory, ManualPakWriteState};
use crate::transaction;
use crate::{scan_steam_client, ScanRequest};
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

const UNINSTALL_DIRECTORY: &str = "logic-mod-uninstall-v1";
const JOURNAL_NAME: &str = "journal.jsonl";
const LOGICMODS_PREFIX: &str = r"Pal\Content\Paks\LogicMods\";
const MAX_JOURNAL_BYTES: u64 = 256 * 1024;
const MAX_UNINSTALL_OPERATIONS: usize = 16;
static UNINSTALL_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareLogicModUninstallRequest {
    pub candidate_root: String,
    pub selected_item_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteLogicModUninstallRequest {
    pub operation_id: String,
    pub approved: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LogicModUninstallResponse {
    pub status: String,
    pub action_kind: &'static str,
    pub operation_id: Option<String>,
    pub install_operation_id: Option<String>,
    pub target_ref: Option<String>,
    pub current_state: Option<&'static str>,
    pub target_size: Option<u64>,
    pub target_sha256: Option<String>,
    pub approval_digest: Option<String>,
    pub backup_planned: bool,
    pub delete_authority: &'static str,
    pub runtime_effect: &'static str,
    pub compatibility: &'static str,
    pub approval_required: bool,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingLogicModUninstall {
    pub(crate) operation_id: String,
    pub(crate) state_directory: PathBuf,
    pub(crate) recovery: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UninstallRecord {
    version: String,
    operation_id: String,
    candidate_root: String,
    install_operation_id: String,
    target_ref: String,
    root_identity: String,
    logicmods_identity: String,
    target_identity: String,
    target_size: u64,
    target_sha256: String,
    backup_root_identity: String,
    backup_identity: Option<String>,
    phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FreshTarget {
    target_ref: String,
    destination_ref: String,
    root_identity: String,
    logicmods_identity: String,
    target_identity: String,
    target_size: u64,
    target_sha256: String,
}

fn response(
    status: &str,
    operation_id: Option<String>,
    record: Option<&UninstallRecord>,
    approval_required: bool,
    blockers: Vec<String>,
) -> LogicModUninstallResponse {
    LogicModUninstallResponse {
        status: status.into(),
        action_kind: "single-managed-logic-mod-uninstall",
        operation_id,
        install_operation_id: record.map(|value| value.install_operation_id.clone()),
        target_ref: record.map(|value| value.target_ref.clone()),
        current_state: record.map(|value| {
            if value
                .target_ref
                .to_ascii_lowercase()
                .ends_with(".pak.disabled")
            {
                "disabled suffix observed"
            } else {
                "active"
            }
        }),
        target_size: record.map(|value| value.target_size),
        target_sha256: record.map(|value| value.target_sha256.clone()),
        approval_digest: record.map(approval_digest),
        backup_planned: record.is_some(),
        delete_authority: if record.is_some() {
            "PalGuard-managed exact install provenance"
        } else {
            "not granted"
        },
        runtime_effect: "unverified",
        compatibility: "unverified",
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
    let counter = UNINSTALL_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm35-logic-mod-uninstall-{timestamp:x}-{counter:x}")
}

fn digest_hex(digest: &[u8; 32]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn approval_digest(record: &UninstallRecord) -> String {
    let binding = (
        "LOGIC_MOD_UNINSTALL",
        record.operation_id.as_str(),
        record.install_operation_id.as_str(),
        record.target_ref.as_str(),
        record.root_identity.as_str(),
        record.logicmods_identity.as_str(),
        record.target_identity.as_str(),
        record.target_size,
        record.target_sha256.as_str(),
    );
    digest_hex(&Sha256::digest(serde_json::to_vec(&binding).unwrap_or_default()).into())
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

fn uninstall_state_path(rename_state: &Path) -> PathBuf {
    rename_state.join(UNINSTALL_DIRECTORY)
}

fn ensure_uninstall_state_directory(rename_state: &Path) -> Result<PathBuf, String> {
    let directory = uninstall_state_path(rename_state);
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

fn create_operation_directory(state: &Path, operation_id: &str) -> Result<PathBuf, String> {
    let directory = operation_directory(state, operation_id)?;
    match fs::symlink_metadata(&directory) {
        Ok(_) => return Err("TRANSACTION_ALREADY_EXISTS".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err("TRANSACTION_STATE_UNSAFE".into()),
    }
    fs::create_dir(&directory).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
    let metadata = fs::symlink_metadata(&directory).map_err(|_| "TRANSACTION_STATE_UNSAFE")?;
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("TRANSACTION_STATE_UNSAFE".into());
    }
    Ok(directory)
}

fn append_record(directory: &Path, record: &UninstallRecord, create: bool) -> Result<(), String> {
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

fn read_records(directory: &Path) -> Result<Vec<UninstallRecord>, String> {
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

fn target_leaf(target_ref: &str) -> Result<&str, String> {
    let leaf = target_ref
        .strip_prefix(LOGICMODS_PREFIX)
        .ok_or_else(|| "PROVENANCE_INVALID".to_string())?;
    let lower = leaf.to_ascii_lowercase();
    if leaf.is_empty()
        || leaf.contains(['\\', '/', ':'])
        || !(lower.ends_with(".pak") || lower.ends_with(".pak.disabled"))
        || (lower.ends_with(".pak.disabled")
            && lower[..lower.len() - ".disabled".len()].ends_with(".disabled"))
    {
        return Err("PROVENANCE_INVALID".into());
    }
    Ok(leaf)
}

fn original_destination_ref(target_ref: &str) -> Result<String, String> {
    let leaf = target_leaf(target_ref)?;
    let active_leaf = if leaf.to_ascii_lowercase().ends_with(".pak.disabled") {
        &leaf[..leaf.len() - ".disabled".len()]
    } else {
        leaf
    };
    if !active_leaf.to_ascii_lowercase().ends_with(".pak") {
        return Err("UNSUPPORTED_SOURCE_LAYOUT".into());
    }
    Ok(format!("{LOGICMODS_PREFIX}{active_leaf}"))
}

fn source_ref_from_item(item: &crate::inventory::InventoryItem) -> Result<String, String> {
    if item.technology_candidate != "logic-mod" {
        return Err("SELECTED_ITEM_NOT_LOGIC_MOD".into());
    }
    let target_ref = item.relative_path.replace('/', "\\");
    let leaf = target_leaf(&target_ref)?;
    if item.id != format!("logic-mod:{}", target_ref.to_ascii_lowercase()) || leaf.is_empty() {
        return Err("SELECTED_ITEM_ID_MISMATCH".into());
    }
    Ok(target_ref)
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
    source_ref_from_item(&selected)?;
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
    let detector = scan
        .inventory
        .detectors
        .iter()
        .find(|detector| detector.detector == "logicMods")
        .ok_or_else(|| "DETECTOR_INCOMPLETE".to_string())?;
    if detector.status != crate::inventory::DetectorStatus::Complete {
        return Err("DETECTOR_INCOMPLETE".into());
    }
    select_fresh_inventory_item(scan.inventory.items, selected_item_id)
}

/// Capture root, LogicMods directory, file identity, size, and digest using
/// verified native handles. The target reference has already been restricted
/// to one direct child of the exact LogicMods directory.
fn capture_target(root: &Path, target_ref: &str) -> Result<FreshTarget, String> {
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
    let leaf = target_leaf(target_ref)?;
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods_path = paks.join("LogicMods");
    let target_path = logicmods_path.join(leaf);
    let _boundary = transaction::lock_directories(&[root, &pal, &content, &paks, &logicmods_path])?;
    let (_, root_identity) = transaction::open_verified_directory(root)?;
    transaction::open_verified_directory(&pal).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")?;
    transaction::open_verified_directory(&content).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")?;
    transaction::open_verified_directory(&paks).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")?;
    let (_, logicmods_identity) = transaction::open_verified_directory(&logicmods_path)
        .map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")?;
    let (mut target, target_identity) = transaction::open_verified_regular(&target_path)
        .map_err(|_| "TARGET_IDENTITY_UNVERIFIED")?;
    let before = target
        .metadata()
        .map_err(|_| "TARGET_IDENTITY_UNVERIFIED")?;
    if before.len() == 0 {
        return Err("TARGET_EMPTY".into());
    }
    let digest = transaction::digest_handle(&mut target).map_err(|_| "TARGET_DIGEST_UNVERIFIED")?;
    if target
        .metadata()
        .map_err(|_| "TARGET_IDENTITY_UNVERIFIED")?
        .len()
        != before.len()
    {
        return Err("TARGET_CHANGED_DURING_HASH".into());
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
    Ok(FreshTarget {
        target_ref: target_ref.into(),
        destination_ref: original_destination_ref(target_ref)?,
        root_identity: transaction::identity_string(&root_identity),
        logicmods_identity: transaction::identity_string(&logicmods_identity),
        target_identity: transaction::identity_string(&target_identity),
        target_size: before.len(),
        target_sha256: digest_hex(&digest),
    })
}

fn ensure_exact_pair(root: &Path, target_ref: &str) -> Result<(), String> {
    let leaf = target_leaf(target_ref)?;
    let active_leaf = if leaf.to_ascii_lowercase().ends_with(".pak.disabled") {
        &leaf[..leaf.len() - ".disabled".len()]
    } else {
        leaf
    };
    let disabled_leaf = format!("{active_leaf}.disabled");
    let directory = root.join(r"Pal\Content\Paks\LogicMods");
    let mut found = Vec::new();
    for entry in fs::read_dir(&directory).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING")? {
        let entry = entry.map_err(|_| "LOGICMODS_CHILD_UNSAFE")?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.eq_ignore_ascii_case(active_leaf) || name.eq_ignore_ascii_case(&disabled_leaf) {
            found.push(name);
        }
    }
    if found.len() != 1 || found[0] != leaf {
        return Err("AMBIGUOUS_MANAGED_TARGET".into());
    }
    Ok(())
}

fn resolve_committed_install(
    rename_state: &Path,
    fresh: &FreshTarget,
) -> Result<CommittedLogicModInstall, String> {
    let committed = crate::logic_mod_update::committed_managed_logic_mod_installs(rename_state)
        .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
    let same_destination = committed
        .iter()
        .filter(|value| value.install.destination_ref == fresh.destination_ref)
        .collect::<Vec<_>>();
    if same_destination.is_empty() {
        return Err("PALGUARD_MANAGED_PROVENANCE_NOT_FOUND".into());
    }
    let same_directories = same_destination
        .into_iter()
        .filter(|value| {
            value.install.root_identity == fresh.root_identity
                && value.install.logicmods_identity == fresh.logicmods_identity
        })
        .collect::<Vec<_>>();
    if same_directories.is_empty() {
        return Err("MANAGED_IDENTITY_MISMATCH".into());
    }
    let same_file = same_directories
        .into_iter()
        .filter(|value| value.install.published_identity == fresh.target_identity)
        .collect::<Vec<_>>();
    if same_file.is_empty() {
        return Err("MANAGED_IDENTITY_MISMATCH".into());
    }
    let same_content = same_file
        .into_iter()
        .filter(|value| {
            value.install.source_size == fresh.target_size
                && value
                    .install
                    .source_sha256
                    .eq_ignore_ascii_case(&fresh.target_sha256)
        })
        .collect::<Vec<_>>();
    if same_content.is_empty() {
        return Err("MANAGED_CONTENT_MISMATCH".into());
    }
    if same_content.len() != 1 {
        return Err("AMBIGUOUS_MANAGED_TARGET".into());
    }
    Ok(same_content[0].install.clone())
}

fn record_from_evidence(
    operation_id: String,
    candidate_root: String,
    install: CommittedLogicModInstall,
    fresh: FreshTarget,
    backup_root_identity: String,
) -> UninstallRecord {
    UninstallRecord {
        version: "palguard.logic-mod-uninstall.v1".into(),
        operation_id,
        candidate_root,
        install_operation_id: install.operation_id,
        target_ref: fresh.target_ref,
        root_identity: fresh.root_identity,
        logicmods_identity: fresh.logicmods_identity,
        target_identity: fresh.target_identity,
        target_size: fresh.target_size,
        target_sha256: fresh.target_sha256,
        backup_root_identity,
        backup_identity: None,
        phase: "prepared".into(),
    }
}

fn valid_record_shape(record: &UninstallRecord) -> bool {
    record.version == "palguard.logic-mod-uninstall.v1"
        && valid_operation_id(&record.operation_id)
        && valid_operation_id(&record.install_operation_id)
        && valid_root_locator(&record.candidate_root)
        && valid_text(&record.root_identity, 512)
        && valid_text(&record.logicmods_identity, 512)
        && valid_text(&record.target_identity, 512)
        && valid_text(&record.backup_root_identity, 512)
        && transaction::identity_from_string(&record.root_identity).is_ok()
        && transaction::identity_from_string(&record.logicmods_identity).is_ok()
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

fn immutable_fields_match(first: &UninstallRecord, current: &UninstallRecord) -> bool {
    first.version == current.version
        && first.operation_id == current.operation_id
        && first.candidate_root == current.candidate_root
        && first.install_operation_id == current.install_operation_id
        && first.target_ref == current.target_ref
        && first.root_identity == current.root_identity
        && first.logicmods_identity == current.logicmods_identity
        && first.target_identity == current.target_identity
        && first.target_size == current.target_size
        && first.target_sha256 == current.target_sha256
        && first.backup_root_identity == current.backup_root_identity
}

fn valid_history(records: &[UninstallRecord]) -> bool {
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
    for (index, record) in records.iter().enumerate() {
        if index > 0 {
            let previous = &records[index - 1];
            if !matches!(
                (previous.phase.as_str(), record.phase.as_str()),
                ("prepared", "approval-consumed")
                    | ("prepared", "rolled-back")
                    | ("approval-consumed", "backup-verified")
                    | ("approval-consumed", "rolled-back")
                    | ("backup-verified", "delete-intent")
                    | ("backup-verified", "rolled-back")
                    | ("delete-intent", "delete-verified")
                    | ("delete-intent", "rolled-back")
                    | ("delete-verified", "committed")
                    | ("delete-verified", "rolled-back")
            ) {
                return false;
            }
        }
        if matches!(record.phase.as_str(), "prepared" | "approval-consumed") {
            if record.backup_identity.is_some() {
                return false;
            }
        } else if matches!(
            record.phase.as_str(),
            "backup-verified" | "delete-intent" | "delete-verified" | "committed"
        ) {
            let Some(current) = record.backup_identity.as_deref() else {
                return false;
            };
            if backup_identity.is_some_and(|value| value != current) {
                return false;
            }
            backup_identity = Some(current);
        } else if record.phase == "rolled-back"
            && record
                .backup_identity
                .as_deref()
                .is_some_and(|current| backup_identity.is_some_and(|previous| previous != current))
        {
            return false;
        }
    }
    let last = records.last().expect("records is non-empty");
    last.phase != "committed" || records.len() >= 5
}

fn record_directory_matches(directory: &Path, record: &UninstallRecord) -> bool {
    directory
        .file_name()
        .and_then(|value| value.to_str())
        .is_some_and(|name| name == record.operation_id)
}

fn current_record(directory: &Path) -> Result<UninstallRecord, String> {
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

fn mark_phase(directory: &Path, record: &mut UninstallRecord, phase: &str) -> Result<(), String> {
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

fn discover_recovery(state: &Path) -> Result<Option<UninstallRecord>, String> {
    let metadata = fs::symlink_metadata(state).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut found = None;
    for (index, entry) in fs::read_dir(state)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?
        .enumerate()
    {
        if index >= MAX_UNINSTALL_OPERATIONS {
            return Err("RECOVERY_REQUIRED".into());
        }
        let entry = entry.map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_REQUIRED")?;
        if !metadata.is_dir() || metadata_is_reparse(&metadata) {
            return Err("RECOVERY_REQUIRED".into());
        }
        let record = current_record(&entry.path())?;
        if matches!(record.phase.as_str(), "committed" | "rolled-back") {
            if record.backup_identity.is_some() {
                verify_persisted_backup(&entry.path(), &record)?;
            }
            continue;
        }
        if found.is_some() {
            return Err("RECOVERY_REQUIRED".into());
        }
        found = Some(record);
    }
    Ok(found)
}

pub(crate) fn has_unfinished_logic_mod_uninstall(rename_state: &Path) -> Result<bool, String> {
    let namespace = uninstall_state_path(rename_state);
    match fs::symlink_metadata(&namespace) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(_) => return Err("RECOVERY_BLOCKED".into()),
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => {}
        Ok(_) => return Err("RECOVERY_BLOCKED".into()),
    }
    Ok(discover_recovery(&namespace)?.is_some())
}

#[cfg(test)]
fn process_blocker_for_state(state: crate::manual_pak_write::RuntimeSafetyState) -> Option<String> {
    match state {
        crate::manual_pak_write::RuntimeSafetyState::Stopped => None,
        crate::manual_pak_write::RuntimeSafetyState::Running => {
            Some("WRITE_BLOCKED_GAME_RUNNING".into())
        }
        crate::manual_pak_write::RuntimeSafetyState::Unknown => {
            Some("WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED".into())
        }
    }
}

fn uninstall_process_blocker() -> Option<String> {
    #[cfg(test)]
    {
        None
    }
    #[cfg(not(test))]
    {
        process_blocker()
    }
}

fn peer_recovery_blocked(rename_state: &Path) -> Result<bool, String> {
    Ok(matches!(
        transaction::discover_real_recovery(rename_state),
        Ok(Some(_)) | Err(_)
    ) || matches!(
        transaction::discover_real_recovery_for_logic_mod(rename_state),
        Ok(Some(_)) | Err(_)
    ) || crate::ue4ss_transaction::has_unfinished_recovery(rename_state)
        || crate::manual_pak_batch::has_unfinished_batch(rename_state)?
        || crate::manual_pak_install::has_unfinished_install(rename_state)?
        || crate::manual_pak_uninstall::has_unfinished_uninstall(rename_state)?
        || crate::manual_pak_batch_install::has_unfinished_batch_install(rename_state)?
        || crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(rename_state)?
        || logic_mod_install::has_unfinished_logic_mod_install(rename_state)?
        || crate::logic_mod_toggle::has_unfinished_logic_mod_toggle(rename_state)?
        || crate::logic_mod_update::has_unfinished_logic_mod_update(rename_state)?)
}

fn validate_pm33_provenance(rename_state: &Path, record: &UninstallRecord) -> Result<(), String> {
    let matches = crate::logic_mod_update::committed_managed_logic_mod_installs(rename_state)
        .map_err(|_| "PROVENANCE_REVALIDATION_FAILED".to_string())?
        .into_iter()
        .filter(|value| value.install.operation_id == record.install_operation_id)
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err("PROVENANCE_REVALIDATION_FAILED".into());
    }
    let provenance = &matches[0].install;
    if provenance.root_identity != record.root_identity
        || provenance.logicmods_identity != record.logicmods_identity
        || provenance.destination_ref != original_destination_ref(&record.target_ref)?
        || provenance.published_identity != record.target_identity
        || provenance.source_size != record.target_size
        || !provenance
            .source_sha256
            .eq_ignore_ascii_case(&record.target_sha256)
    {
        return Err("PROVENANCE_REVALIDATION_FAILED".into());
    }
    Ok(())
}

fn prepare_logic_mod_uninstall<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareLogicModUninstallRequest,
) -> Result<LogicModUninstallResponse, String> {
    let rename_state = transaction_state_directory(app)?;
    prepare_logic_mod_uninstall_at_state(state, request, rename_state)
}

pub(crate) fn prepare_logic_mod_uninstall_at_state(
    state: &ManualPakWriteState,
    request: PrepareLogicModUninstallRequest,
    rename_state: PathBuf,
) -> Result<LogicModUninstallResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_root_locator(&request.candidate_root) || !valid_text(&request.selected_item_id, 512) {
        return Err("INVALID_REQUEST".into());
    }
    if crate::manual_pak_write::has_pending_operation(state)? {
        return Ok(response(
            "blocked",
            None,
            None,
            false,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    if let Some(blocker) = uninstall_process_blocker() {
        return Ok(response("blocked", None, None, false, vec![blocker]));
    }
    if peer_recovery_blocked(&rename_state)? {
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
            .logic_mod_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingLogicModUninstall {
            operation_id: recovery.operation_id.clone(),
            state_directory,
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
    let selected = match resolve_inventory_item(&request.candidate_root, &request.selected_item_id)
    {
        Ok(value) => value,
        Err(error) => return Ok(response("blocked", None, None, false, vec![error])),
    };
    let target_ref = source_ref_from_item(&selected)?;
    let root = PathBuf::from(&request.candidate_root);
    let fresh = match capture_target(&root, &target_ref).and_then(|value| {
        ensure_exact_pair(&root, &target_ref)?;
        Ok(value)
    }) {
        Ok(value) => value,
        Err(error) => return Ok(response("blocked", None, None, false, vec![error])),
    };
    let provenance = match resolve_committed_install(&rename_state, &fresh) {
        Ok(value) => value,
        Err(error) => {
            let mut blocked = response(
                "blocked",
                None,
                None,
                false,
                vec![error, "DELETE_AUTHORITY_NOT_GRANTED".into()],
            );
            blocked.target_ref = Some(fresh.target_ref.clone());
            blocked.current_state = Some(
                if fresh
                    .target_ref
                    .to_ascii_lowercase()
                    .ends_with(".pak.disabled")
                {
                    "disabled suffix observed"
                } else {
                    "active"
                },
            );
            blocked.target_size = Some(fresh.target_size);
            blocked.target_sha256 = Some(fresh.target_sha256.clone());
            return Ok(blocked);
        }
    };
    let operation_id = next_operation_id();
    let directory = create_operation_directory(&state_directory, &operation_id)?;
    let (_, backup_root_identity) = transaction::open_verified_directory(&directory)?;
    let record = record_from_evidence(
        operation_id.clone(),
        request.candidate_root,
        provenance,
        fresh,
        transaction::identity_string(&backup_root_identity),
    );
    append_record(&directory, &record, true)?;
    *state
        .logic_mod_uninstall_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingLogicModUninstall {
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

fn open_current_target(record: &UninstallRecord) -> Result<(File, File), String> {
    let root = PathBuf::from(&record.candidate_root);
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods_path = paks.join("LogicMods");
    let (_, root_identity) = transaction::open_verified_directory(&root)
        .map_err(|_| "ROOT_IDENTITY_CHANGED".to_string())?;
    if transaction::identity_string(&root_identity) != record.root_identity {
        return Err("ROOT_IDENTITY_CHANGED".into());
    }
    transaction::open_verified_directory(&pal).map_err(|_| "ROOT_IDENTITY_CHANGED")?;
    transaction::open_verified_directory(&content).map_err(|_| "ROOT_IDENTITY_CHANGED")?;
    transaction::open_verified_directory(&paks).map_err(|_| "ROOT_IDENTITY_CHANGED")?;
    let (logicmods, logicmods_identity) = transaction::open_verified_directory(&logicmods_path)
        .map_err(|_| "LOGICMODS_IDENTITY_CHANGED".to_string())?;
    if transaction::identity_string(&logicmods_identity) != record.logicmods_identity {
        return Err("LOGICMODS_IDENTITY_CHANGED".into());
    }
    let target_path = logicmods_path.join(target_leaf(&record.target_ref)?);
    let mut target = transaction::open_exclusive_regular(&target_path)
        .map_err(|_| "TARGET_IDENTITY_CHANGED".to_string())?;
    validate_target_handle(record, &logicmods, &mut target)?;
    Ok((logicmods, target))
}

fn validate_target_handle(
    record: &UninstallRecord,
    logicmods: &File,
    target: &mut File,
) -> Result<(), String> {
    let directory_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(logicmods)
            .map_err(|_| "LOGICMODS_IDENTITY_CHANGED".to_string())?,
    );
    if directory_identity != record.logicmods_identity {
        return Err("LOGICMODS_IDENTITY_CHANGED".into());
    }
    let target_identity = transaction::identity_string(
        &transaction::query_ntfs_identity(target)
            .map_err(|_| "TARGET_IDENTITY_CHANGED".to_string())?,
    );
    let digest = transaction::digest_handle(target).map_err(|_| "TARGET_CONTENT_CHANGED")?;
    if target_identity != record.target_identity {
        return Err("TARGET_IDENTITY_CHANGED".into());
    }
    if target
        .metadata()
        .map_err(|_| "TARGET_CONTENT_CHANGED")?
        .len()
        != record.target_size
        || digest_hex(&digest).eq_ignore_ascii_case(&record.target_sha256) == false
    {
        return Err("TARGET_CONTENT_CHANGED".into());
    }
    Ok(())
}

#[cfg(windows)]
fn validate_candidate_directories(record: &UninstallRecord) -> Result<(), String> {
    let root = PathBuf::from(&record.candidate_root);
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods = paks.join("LogicMods");
    let (_, root_identity) = transaction::open_verified_directory(&root)
        .map_err(|_| "ROOT_IDENTITY_CHANGED".to_string())?;
    if transaction::identity_string(&root_identity) != record.root_identity {
        return Err("ROOT_IDENTITY_CHANGED".into());
    }
    transaction::open_verified_directory(&pal).map_err(|_| "ROOT_IDENTITY_CHANGED")?;
    transaction::open_verified_directory(&content).map_err(|_| "ROOT_IDENTITY_CHANGED")?;
    transaction::open_verified_directory(&paks).map_err(|_| "ROOT_IDENTITY_CHANGED")?;
    let (_, logicmods_identity) = transaction::open_verified_directory(&logicmods)
        .map_err(|_| "LOGICMODS_IDENTITY_CHANGED".to_string())?;
    if transaction::identity_string(&logicmods_identity) != record.logicmods_identity {
        return Err("LOGICMODS_IDENTITY_CHANGED".into());
    }
    Ok(())
}

#[cfg(not(windows))]
fn verify_persisted_backup(_directory: &Path, _record: &UninstallRecord) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn verify_persisted_backup(directory: &Path, record: &UninstallRecord) -> Result<(), String> {
    let (parent, parent_identity) = transaction::open_verified_directory(directory)?;
    if transaction::identity_string(&parent_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = transaction::open_relative_regular(&parent, "backup.bin", false, false)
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
fn restore_from_verified_backup(
    _directory: &Path,
    _record: &UninstallRecord,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn restore_from_verified_backup(directory: &Path, record: &UninstallRecord) -> Result<(), String> {
    verify_persisted_backup(directory, record)?;
    let root = PathBuf::from(&record.candidate_root);
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods_path = paks.join("LogicMods");
    let _boundary =
        transaction::lock_directories(&[&root, &pal, &content, &paks, &logicmods_path, directory])?;
    let (_, root_identity) = transaction::open_verified_directory(&root)?;
    if transaction::identity_string(&root_identity) != record.root_identity {
        return Err("ROOT_IDENTITY_CHANGED".into());
    }
    let (logicmods, logicmods_identity) = transaction::open_verified_directory(&logicmods_path)?;
    if transaction::identity_string(&logicmods_identity) != record.logicmods_identity {
        return Err("LOGICMODS_IDENTITY_CHANGED".into());
    }
    let leaf = target_leaf(&record.target_ref)?;
    let target_path = logicmods_path.join(leaf);
    match fs::symlink_metadata(&target_path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Ok(_) => return Err("RESTORE_COLLISION".into()),
        Err(_) => return Err("RESTORE_DESTINATION_UNVERIFIED".into()),
    }
    let (tx_parent, tx_identity) = transaction::open_verified_directory(directory)?;
    if transaction::identity_string(&tx_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = transaction::open_relative_regular(&tx_parent, "backup.bin", false, false)
        .map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?;
    let staging_name = format!(".{leaf}.palguard-{}.restore", record.operation_id);
    let mut staging = transaction::open_relative_regular(&logicmods, &staging_name, true, true)
        .map_err(|_| "RESTORE_STAGING_COLLISION".to_string())?;
    let copied = transaction::copy_handle(&mut backup, &mut staging)
        .map_err(|_| "RESTORE_STAGING_COPY_FAILED".to_string())?;
    staging
        .sync_all()
        .map_err(|_| "RESTORE_STAGING_COPY_FAILED")?;
    if copied.bytes_copied != record.target_size {
        return Err("RESTORE_STAGING_VERIFY_FAILED".into());
    }
    let staging_digest = copied.digest;
    if staging
        .metadata()
        .map_err(|_| "RESTORE_STAGING_VERIFY_FAILED")?
        .len()
        != record.target_size
        || staging_digest != parse_digest(&record.target_sha256)?
    {
        return Err("RESTORE_STAGING_VERIFY_FAILED".into());
    }
    transaction::rename_held_source_no_replace(&staging, &logicmods, leaf)
        .map_err(|_| "RESTORE_COLLISION".to_string())?;
    drop(staging);
    let mut restored = transaction::open_exclusive_regular(&target_path)
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    validate_restored_target(record, &mut restored)
}

#[cfg(windows)]
fn validate_restored_target(record: &UninstallRecord, restored: &mut File) -> Result<(), String> {
    let metadata = restored
        .metadata()
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    let digest = transaction::digest_handle(restored)
        .map_err(|_| "RESTORE_POST_VERIFY_FAILED".to_string())?;
    if !metadata.is_file()
        || metadata.len() != record.target_size
        || digest != parse_digest(&record.target_sha256)?
    {
        return Err("RESTORE_POST_VERIFY_FAILED".into());
    }
    Ok(())
}

#[cfg(not(windows))]
fn recover_windows(
    _directory: &Path,
    _record: UninstallRecord,
) -> Result<LogicModUninstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn recover_windows(
    directory: &Path,
    mut record: UninstallRecord,
) -> Result<LogicModUninstallResponse, String> {
    let root = PathBuf::from(&record.candidate_root);
    match record.phase.as_str() {
        "prepared" | "approval-consumed" | "backup-verified" => {
            if open_current_target(&record).is_ok() {
                mark_phase(directory, &mut record, "rolled-back")?;
                Ok(response(
                    "recovery-completed",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec!["RECOVERY_COMPLETED_RESCAN_REQUIRED".into()],
                ))
            } else {
                Ok(response(
                    "recovery-required",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec!["TARGET_STATE_AMBIGUOUS".into(), "RECOVERY_REQUIRED".into()],
                ))
            }
        }
        "delete-intent" => match open_current_target(&record) {
            Ok(_) => {
                mark_phase(directory, &mut record, "rolled-back")?;
                Ok(response(
                    "recovery-completed",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec!["RECOVERY_COMPLETED_RESCAN_REQUIRED".into()],
                ))
            }
            Err(_) => {
                let target_path = root
                    .join(r"Pal\Content\Paks\LogicMods")
                    .join(target_leaf(&record.target_ref)?);
                match fs::symlink_metadata(&target_path) {
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        match restore_from_verified_backup(directory, &record) {
                            Ok(()) => {
                                mark_phase(directory, &mut record, "rolled-back")?;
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
                    Ok(_) => Ok(response(
                        "recovery-required",
                        Some(record.operation_id.clone()),
                        Some(&record),
                        false,
                        vec![
                            "FOREIGN_RESTORE_DESTINATION".into(),
                            "RECOVERY_REQUIRED".into(),
                        ],
                    )),
                    Err(_) => Ok(response(
                        "recovery-required",
                        Some(record.operation_id.clone()),
                        Some(&record),
                        false,
                        vec!["TARGET_STATE_AMBIGUOUS".into(), "RECOVERY_REQUIRED".into()],
                    )),
                }
            }
        },
        "delete-verified" => {
            if let Err(error) = validate_candidate_directories(&record) {
                return Ok(response(
                    "recovery-required",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec![error, "RECOVERY_REQUIRED".into()],
                ));
            }
            if let Err(error) = verify_persisted_backup(directory, &record) {
                return Ok(response(
                    "recovery-required",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec![error, "RECOVERY_REQUIRED".into()],
                ));
            }
            let target_path = root
                .join(r"Pal\Content\Paks\LogicMods")
                .join(target_leaf(&record.target_ref)?);
            match fs::symlink_metadata(target_path) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    mark_phase(directory, &mut record, "committed")?;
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
fn execute_windows(
    _rename_state: &Path,
    _directory: &Path,
    _record: UninstallRecord,
) -> Result<LogicModUninstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn execute_windows(
    rename_state: &Path,
    directory: &Path,
    record: UninstallRecord,
) -> Result<LogicModUninstallResponse, String> {
    execute_windows_with_final_gate(directory, record, || {
        if peer_recovery_blocked(rename_state).map_err(|_| "RECOVERY_BLOCKED".to_string())? {
            return Err("RECOVERY_BLOCKED".into());
        }
        uninstall_process_blocker().map_or(Ok(()), Err)
    })
}

#[cfg(windows)]
fn execute_windows_with_final_gate<F>(
    directory: &Path,
    mut record: UninstallRecord,
    final_process_gate: F,
) -> Result<LogicModUninstallResponse, String>
where
    F: FnOnce() -> Result<(), String>,
{
    let root = PathBuf::from(&record.candidate_root);
    let pal = root.join("Pal");
    let content = pal.join("Content");
    let paks = content.join("Paks");
    let logicmods_path = paks.join("LogicMods");
    let _boundary =
        transaction::lock_directories(&[&root, &pal, &content, &paks, &logicmods_path, directory])?;
    let (logicmods, mut target) = match open_current_target(&record) {
        Ok(value) => value,
        Err(error) => {
            return Ok(response(
                "blocked",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec![error, "FAIL_CLOSED_NO_DELETE".into()],
            ))
        }
    };
    let (tx_parent, tx_identity) = transaction::open_verified_directory(directory)?;
    if transaction::identity_string(&tx_identity) != record.backup_root_identity {
        return Err("BACKUP_ROOT_IDENTITY_CHANGED".into());
    }
    let mut backup = match transaction::open_relative_regular(&tx_parent, "backup.bin", true, true)
    {
        Ok(file) => file,
        Err(_) => {
            mark_phase(directory, &mut record, "rolled-back")?;
            return Ok(response(
                "rolled-back",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec!["BACKUP_CREATE_FAILED".into(), "NO_DELETE_PERFORMED".into()],
            ));
        }
    };
    let copied = transaction::copy_handle(&mut target, &mut backup)
        .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    backup.sync_all().map_err(|_| "BACKUP_CREATE_FAILED")?;
    let digest = transaction::digest_handle(&mut backup).map_err(|_| "BACKUP_VERIFY_FAILED")?;
    if copied.bytes_copied != record.target_size
        || backup.metadata().map_err(|_| "BACKUP_VERIFY_FAILED")?.len() != record.target_size
        || digest_hex(&digest).eq_ignore_ascii_case(&record.target_sha256) == false
    {
        mark_phase(directory, &mut record, "rolled-back")?;
        return Ok(response(
            "rolled-back",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["BACKUP_VERIFY_FAILED".into(), "NO_DELETE_PERFORMED".into()],
        ));
    }
    record.backup_identity = Some(transaction::identity_string(
        &transaction::query_ntfs_identity(&backup).map_err(|_| "BACKUP_VERIFY_FAILED")?,
    ));
    mark_phase(directory, &mut record, "backup-verified")?;
    drop(backup);
    if let Err(blocker) = final_process_gate() {
        mark_phase(directory, &mut record, "rolled-back")?;
        return Ok(response(
            "rolled-back",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![blocker, "NO_DELETE_PERFORMED".into()],
        ));
    }
    if let Err(error) = verify_persisted_backup(directory, &record) {
        return Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![
                error,
                "NO_DELETE_PERFORMED".into(),
                "RECOVERY_REQUIRED".into(),
            ],
        ));
    }
    if let Err(error) = validate_target_handle(&record, &logicmods, &mut target) {
        return Ok(response(
            "recovery-required",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![error, "RECOVERY_REQUIRED".into()],
        ));
    }
    mark_phase(directory, &mut record, "delete-intent")?;
    let expected_identity = transaction::identity_from_string(&record.target_identity)?;
    let expected_digest = parse_digest(&record.target_sha256)?;
    if transaction::delete_held_file_if_identity(
        &target,
        &logicmods,
        target_leaf(&record.target_ref)?,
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
    let target_path = logicmods_path.join(target_leaf(&record.target_ref)?);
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
    if let Err(error) = mark_phase(directory, &mut record, "delete-verified") {
        return match restore_from_verified_backup(directory, &record) {
            Ok(()) => {
                mark_phase(directory, &mut record, "rolled-back")?;
                Ok(response(
                    "rolled-back",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec![error, "RESTORED_FROM_VERIFIED_BACKUP".into()],
                ))
            }
            Err(restore_error) => Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec![error, restore_error, "RECOVERY_REQUIRED".into()],
            )),
        };
    }
    if let Err(error) = mark_phase(directory, &mut record, "committed") {
        return match restore_from_verified_backup(directory, &record) {
            Ok(()) => {
                mark_phase(directory, &mut record, "rolled-back")?;
                Ok(response(
                    "rolled-back",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    vec![error, "RESTORED_FROM_VERIFIED_BACKUP".into()],
                ))
            }
            Err(restore_error) => Ok(response(
                "recovery-required",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                vec![error, restore_error, "RECOVERY_REQUIRED".into()],
            )),
        };
    }
    Ok(response(
        "committed",
        Some(record.operation_id.clone()),
        Some(&record),
        false,
        vec!["RESCAN_REQUIRED".into()],
    ))
}

pub(crate) fn execute_logic_mod_uninstall(
    state: &ManualPakWriteState,
    request: ExecuteLogicModUninstallRequest,
) -> Result<LogicModUninstallResponse, String> {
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
        let pending = state
            .logic_mod_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
        let pending = pending
            .as_ref()
            .ok_or_else(|| "NO_PENDING_LOGIC_MOD_UNINSTALL".to_string())?;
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
        .logic_mod_uninstall_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?
        .take()
        .ok_or_else(|| "NO_PENDING_LOGIC_MOD_UNINSTALL".to_string())?;
    let directory = operation_directory(&pending.state_directory, &pending.operation_id)?;
    let mut record = current_record(&directory)?;
    let rename_state = pending
        .state_directory
        .parent()
        .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
    if let Err(error) = validate_pm33_provenance(rename_state, &record) {
        return Ok(response(
            "blocked",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec![error, "DELETE_AUTHORITY_NOT_GRANTED".into()],
        ));
    }
    if peer_recovery_blocked(rename_state)? {
        return Ok(response(
            "blocked",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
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
    if pending.recovery {
        return recover_windows(&directory, record);
    }
    mark_phase(&directory, &mut record, "approval-consumed")?;
    execute_windows(rename_state, &directory, record)
}

#[tauri::command(rename = "prepare_logic_mod_uninstall")]
pub(crate) fn prepare_logic_mod_uninstall_command<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, ManualPakWriteState>,
    request: PrepareLogicModUninstallRequest,
) -> Result<LogicModUninstallResponse, String> {
    prepare_logic_mod_uninstall(&app, &state, request)
}

#[tauri::command(rename = "execute_logic_mod_uninstall")]
pub(crate) fn execute_logic_mod_uninstall_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteLogicModUninstallRequest,
) -> Result<LogicModUninstallResponse, String> {
    execute_logic_mod_uninstall(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic_mod_install::{ExecuteLogicModInstallRequest, PrepareLogicModInstallRequest};
    use crate::logic_mod_toggle::{
        ExecuteLogicModToggleRequest, LogicModToggleAction, PrepareLogicModToggleRequest,
    };
    use std::io::Write;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(label: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("palguard-pm35-{label}-{timestamp}"))
    }

    fn logic_mod_item_id(target_ref: &str) -> String {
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
        let prepared = logic_mod_install::prepare_logic_mod_install_at_state(
            &state,
            PrepareLogicModInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            rename_state.to_path_buf(),
        )
        .unwrap();
        assert_eq!(prepared.status, "prepared");
        let operation_id = prepared.operation_id.unwrap();
        let committed = logic_mod_install::execute_logic_mod_install(
            &state,
            ExecuteLogicModInstallRequest {
                operation_id: operation_id.clone(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(committed.status, "committed");
        operation_id
    }

    #[cfg(windows)]
    fn prepare(
        root: &Path,
        rename_state: &Path,
        target_ref: &str,
    ) -> (ManualPakWriteState, LogicModUninstallResponse) {
        let state = ManualPakWriteState::default();
        let response = prepare_logic_mod_uninstall_at_state(
            &state,
            PrepareLogicModUninstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: logic_mod_item_id(target_ref),
            },
            rename_state.to_path_buf(),
        )
        .unwrap();
        (state, response)
    }

    #[cfg(windows)]
    fn make_delete_intent(
        state_directory: &Path,
        mut record: UninstallRecord,
    ) -> (PathBuf, UninstallRecord) {
        let operation = operation_directory(state_directory, &record.operation_id).unwrap();
        mark_phase(&operation, &mut record, "approval-consumed").unwrap();
        let (logicmods, mut target) = open_current_target(&record).unwrap();
        let (backup_parent, backup_root_identity) =
            transaction::open_verified_directory(&operation).unwrap();
        assert_eq!(
            transaction::identity_string(&backup_root_identity),
            record.backup_root_identity
        );
        let mut backup =
            transaction::open_relative_regular(&backup_parent, "backup.bin", true, true).unwrap();
        let copied = transaction::copy_handle(&mut target, &mut backup).unwrap();
        backup.sync_all().unwrap();
        assert_eq!(copied.bytes_copied, record.target_size);
        record.backup_identity = Some(transaction::identity_string(
            &transaction::query_ntfs_identity(&backup).unwrap(),
        ));
        drop(backup);
        validate_target_handle(&record, &logicmods, &mut target).unwrap();
        mark_phase(&operation, &mut record, "backup-verified").unwrap();
        mark_phase(&operation, &mut record, "delete-intent").unwrap();
        drop(target);
        drop(logicmods);
        (operation, record)
    }

    #[cfg(windows)]
    fn pm33_journal(rename_state: &Path, operation_id: &str) -> PathBuf {
        rename_state
            .join("logic-mod-install-v1")
            .join(operation_id)
            .join("journal.jsonl")
    }

    #[cfg(windows)]
    fn read_json_lines(path: &Path) -> Vec<serde_json::Value> {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[cfg(windows)]
    fn write_json_lines(path: &Path, records: &[serde_json::Value]) {
        let body = records
            .iter()
            .map(|record| serde_json::to_string(record).unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(path, format!("{body}\n")).unwrap();
    }

    #[test]
    fn process_gate_blocks_running_and_unknown_and_allows_only_stopped() {
        use crate::manual_pak_write::RuntimeSafetyState;
        assert_eq!(
            process_blocker_for_state(RuntimeSafetyState::Running).as_deref(),
            Some("WRITE_BLOCKED_GAME_RUNNING")
        );
        assert_eq!(
            process_blocker_for_state(RuntimeSafetyState::Unknown).as_deref(),
            Some("WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED")
        );
        assert!(process_blocker_for_state(RuntimeSafetyState::Stopped).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn committed_active_pak_is_backed_up_then_exactly_deleted() {
        let (base, root, source, rename_state) = create_fixture("active-success");
        let install_operation_id = commit_pm33(&root, &source, &rename_state);
        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let target = root.join(target_ref);
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        assert_eq!(
            preview.status, "prepared",
            "blockers={:?}",
            preview.blockers
        );
        assert_eq!(
            preview.install_operation_id.as_deref(),
            Some(install_operation_id.as_str())
        );
        assert_eq!(preview.target_ref.as_deref(), Some(target_ref));
        assert_eq!(preview.current_state, Some("active"));
        assert_eq!(
            preview.delete_authority,
            "PalGuard-managed exact install provenance"
        );
        assert!(preview.backup_planned && preview.approval_required);
        let result = execute_logic_mod_uninstall(
            &state,
            ExecuteLogicModUninstallRequest {
                operation_id: preview.operation_id.clone().unwrap(),
                approved: true,
                approval_digest: preview.approval_digest.clone().unwrap(),
            },
        )
        .unwrap();
        assert_eq!(result.status, "committed");
        assert!(!target.exists());
        let namespace = uninstall_state_path(&rename_state);
        let directory =
            operation_directory(&namespace, result.operation_id.as_deref().unwrap()).unwrap();
        let record = current_record(&directory).unwrap();
        assert_eq!(record.phase, "committed");
        verify_persisted_backup(&directory, &record).unwrap();
        assert!(!has_unfinished_logic_mod_uninstall(&rename_state).unwrap());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn committed_pm34_disabled_identity_remains_eligible_and_is_deleted_at_disabled_ref() {
        let (base, root, source, rename_state) = create_fixture("disabled-success");
        let install_operation_id = commit_pm33(&root, &source, &rename_state);
        let active_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let toggle_state = ManualPakWriteState::default();
        let toggle = crate::logic_mod_toggle::prepare_logic_mod_toggle_at_state(
            &toggle_state,
            PrepareLogicModToggleRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: logic_mod_item_id(active_ref),
                requested_action: LogicModToggleAction::Disable,
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(toggle.status, "prepared");
        let disabled = crate::logic_mod_toggle::execute_logic_mod_toggle(
            &toggle_state,
            ExecuteLogicModToggleRequest {
                operation_id: toggle.operation_id.unwrap(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(disabled.status, "committed");
        let disabled_ref = r"Pal\Content\Paks\LogicMods\Example.pak.disabled";
        let disabled_path = root.join(disabled_ref);
        assert!(disabled_path.is_file());

        let (state, preview) = prepare(&root, &rename_state, disabled_ref);
        assert_eq!(preview.status, "prepared");
        assert_eq!(
            preview.install_operation_id.as_deref(),
            Some(install_operation_id.as_str())
        );
        assert_eq!(preview.target_ref.as_deref(), Some(disabled_ref));
        assert_eq!(preview.current_state, Some("disabled suffix observed"));
        let result = execute_logic_mod_uninstall(
            &state,
            ExecuteLogicModUninstallRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
                approval_digest: preview.approval_digest.unwrap(),
            },
        )
        .unwrap();
        assert_eq!(result.status, "committed");
        assert!(!disabled_path.exists());
        let directory = operation_directory(
            &uninstall_state_path(&rename_state),
            result.operation_id.as_deref().unwrap(),
        )
        .unwrap();
        let record = current_record(&directory).unwrap();
        assert_eq!(record.target_ref, disabled_ref);
        assert_eq!(record.phase, "committed");
        verify_persisted_backup(&directory, &record).unwrap();
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn unmanaged_active_and_disabled_paks_have_no_delete_authority() {
        for (label, target_ref) in [
            (
                "unmanaged-active",
                r"Pal\Content\Paks\LogicMods\Example.pak",
            ),
            (
                "unmanaged-disabled",
                r"Pal\Content\Paks\LogicMods\Example.pak.disabled",
            ),
        ] {
            let (base, root, _source, rename_state) = create_fixture(label);
            let target = root.join(target_ref);
            fs::write(&target, b"unmanaged-pak").unwrap();
            let (_state, preview) = prepare(&root, &rename_state, target_ref);
            assert_eq!(preview.status, "blocked");
            assert!(!preview.approval_required);
            assert_eq!(preview.delete_authority, "not granted");
            assert!(preview.operation_id.is_none());
            assert!(preview.blockers.iter().any(|value| {
                value == "PALGUARD_MANAGED_PROVENANCE_NOT_FOUND"
                    || value == "DELETE_AUTHORITY_NOT_GRANTED"
            }));
            assert!(target.is_file());
            assert_eq!(fs::read(&target).unwrap(), b"unmanaged-pak");
            assert!(!has_unfinished_logic_mod_uninstall(&rename_state).unwrap());
            fs::remove_dir_all(base).unwrap();
        }
    }

    #[cfg(windows)]
    #[test]
    fn rolled_back_incomplete_malformed_and_duplicate_pm33_history_never_authorize_delete() {
        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";

        let (base, root, source, rename_state) = create_fixture("incomplete-pm33");
        let install_state = ManualPakWriteState::default();
        let install = logic_mod_install::prepare_logic_mod_install_at_state(
            &install_state,
            PrepareLogicModInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(install.status, "prepared");
        let unmanaged_target = root.join(target_ref);
        fs::write(&unmanaged_target, b"unmanaged-before-pm33-commit").unwrap();
        let (_state, blocked) = prepare(&root, &rename_state, target_ref);
        assert_eq!(blocked.status, "blocked");
        assert!(!blocked.approval_required);
        assert_eq!(
            fs::read(&unmanaged_target).unwrap(),
            b"unmanaged-before-pm33-commit"
        );
        fs::remove_dir_all(base).unwrap();

        let (base, root, source, rename_state) = create_fixture("rolled-back-pm33");
        let install_state = ManualPakWriteState::default();
        let install = logic_mod_install::prepare_logic_mod_install_at_state(
            &install_state,
            PrepareLogicModInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            rename_state.clone(),
        )
        .unwrap();
        let install_operation = install.operation_id.unwrap();
        let foreign_staging = root
            .join(r"Pal\Content\Paks\LogicMods")
            .join(format!(".palguard-{install_operation}.staging"));
        fs::write(&foreign_staging, b"foreign-staging-object").unwrap();
        let rolled_back_install = logic_mod_install::execute_logic_mod_install(
            &install_state,
            logic_mod_install::ExecuteLogicModInstallRequest {
                operation_id: install_operation.clone(),
                approved: true,
            },
        )
        .unwrap();
        assert_eq!(rolled_back_install.status, "rolled-back");
        fs::remove_file(foreign_staging).unwrap();
        assert!(
            logic_mod_install::committed_logic_mod_installs(&rename_state)
                .unwrap()
                .is_empty()
        );
        let target = root.join(target_ref);
        fs::write(&target, b"unmanaged-after-rolled-back-install").unwrap();
        let (_state, rolled_back) = prepare(&root, &rename_state, target_ref);
        assert_eq!(rolled_back.status, "blocked");
        assert!(!rolled_back.approval_required);
        assert!(
            rolled_back
                .blockers
                .contains(&"PALGUARD_MANAGED_PROVENANCE_NOT_FOUND".into()),
            "blockers={:?}",
            rolled_back.blockers
        );
        assert!(target.is_file());
        fs::remove_dir_all(base).unwrap();

        let (base, root, source, rename_state) = create_fixture("malformed-pm33");
        let install_operation = commit_pm33(&root, &source, &rename_state);
        fs::write(
            pm33_journal(&rename_state, &install_operation),
            b"malformed\n",
        )
        .unwrap();
        let target = root.join(target_ref);
        let malformed = prepare_logic_mod_uninstall_at_state(
            &ManualPakWriteState::default(),
            PrepareLogicModUninstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: logic_mod_item_id(target_ref),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(malformed.status, "blocked");
        assert!(!malformed.approval_required);
        assert!(malformed.blockers.contains(&"RECOVERY_BLOCKED".into()));
        assert!(target.is_file());
        assert!(!has_unfinished_logic_mod_uninstall(&rename_state).unwrap());
        fs::remove_dir_all(base).unwrap();

        let (base, root, source, rename_state) = create_fixture("duplicate-pm33");
        let install_operation = commit_pm33(&root, &source, &rename_state);
        let original_journal = pm33_journal(&rename_state, &install_operation);
        let duplicate_operation = "pm33-duplicate-proof";
        let duplicate_directory = rename_state
            .join("logic-mod-install-v1")
            .join(duplicate_operation);
        fs::create_dir(&duplicate_directory).unwrap();
        let mut records = read_json_lines(&original_journal);
        for record in &mut records {
            let staging_name = record["stagingName"].as_str().unwrap().to_owned();
            record["operationId"] = serde_json::Value::String(duplicate_operation.into());
            record["stagingName"] = serde_json::Value::String(
                staging_name.replace(&install_operation, duplicate_operation),
            );
        }
        write_json_lines(&duplicate_directory.join("journal.jsonl"), &records);
        let target = root.join(target_ref);
        let (_state, duplicate) = prepare(&root, &rename_state, target_ref);
        assert_eq!(duplicate.status, "blocked");
        assert!(!duplicate.approval_required);
        assert!(duplicate
            .blockers
            .contains(&"AMBIGUOUS_MANAGED_TARGET".into()));
        assert!(target.is_file());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn changed_identity_content_size_and_both_suffix_slots_fail_closed() {
        for case in ["identity", "digest", "size", "both-slots"] {
            let (base, root, source, rename_state) = create_fixture(case);
            commit_pm33(&root, &source, &rename_state);
            let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
            let target = root.join(target_ref);
            match case {
                "identity" => {
                    let bytes = fs::read(&target).unwrap();
                    fs::remove_file(&target).unwrap();
                    fs::write(&target, bytes).unwrap();
                }
                "digest" => {
                    let mut file = fs::OpenOptions::new().write(true).open(&target).unwrap();
                    file.write_all(b"synthetic-logic-mod-bak").unwrap();
                    file.sync_all().unwrap();
                }
                "size" => {
                    let mut file = fs::OpenOptions::new().append(true).open(&target).unwrap();
                    file.write_all(b"x").unwrap();
                }
                "both-slots" => {
                    fs::write(
                        root.join(r"Pal\Content\Paks\LogicMods\Example.pak.disabled"),
                        b"synthetic-logic-mod-pak",
                    )
                    .unwrap();
                }
                _ => unreachable!(),
            }
            let (_state, preview) = prepare(&root, &rename_state, target_ref);
            assert_eq!(preview.status, "blocked", "case={case}");
            assert!(!preview.approval_required, "case={case}");
            assert!(target.exists(), "case={case}");
            assert!(
                !has_unfinished_logic_mod_uninstall(&rename_state).unwrap(),
                "case={case}"
            );
            fs::remove_dir_all(base).unwrap();
        }
    }

    #[cfg(windows)]
    #[test]
    fn nested_logicmods_and_unapproved_or_mismatched_operations_are_rejected() {
        let (base, root, source, rename_state) = create_fixture("nested");
        commit_pm33(&root, &source, &rename_state);
        let nested_ref = r"Pal\Content\Paks\LogicMods\Nested\Nested.pak";
        fs::create_dir_all(root.join(r"Pal\Content\Paks\LogicMods\Nested")).unwrap();
        fs::write(root.join(nested_ref), b"nested-pak").unwrap();
        let (_state, nested) = prepare(&root, &rename_state, nested_ref);
        assert_eq!(nested.status, "blocked");
        assert!(!nested.approval_required);
        fs::remove_file(root.join(nested_ref)).unwrap();
        fs::remove_dir(root.join(r"Pal\Content\Paks\LogicMods\Nested")).unwrap();

        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let operation_id = preview.operation_id.clone().unwrap();
        let approval_digest = preview.approval_digest.clone().unwrap();
        assert_eq!(
            execute_logic_mod_uninstall(
                &state,
                ExecuteLogicModUninstallRequest {
                    operation_id: operation_id.clone(),
                    approved: false,
                    approval_digest: approval_digest.clone(),
                },
            )
            .unwrap_err(),
            "APPROVAL_REQUIRED"
        );
        assert_eq!(
            execute_logic_mod_uninstall(
                &state,
                ExecuteLogicModUninstallRequest {
                    operation_id: "pm35-other-operation".into(),
                    approved: true,
                    approval_digest,
                },
            )
            .unwrap_err(),
            "APPROVAL_BINDING_MISMATCH"
        );
        assert!(root.join(target_ref).is_file());
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn backup_failure_or_digest_mismatch_never_deletes_the_target() {
        let (base, root, source, rename_state) = create_fixture("backup-failure");
        commit_pm33(&root, &source, &rename_state);
        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let target = root.join(target_ref);
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let operation = operation_directory(
            &uninstall_state_path(&rename_state),
            preview.operation_id.as_deref().unwrap(),
        )
        .unwrap();
        fs::write(operation.join("backup.bin"), b"foreign-backup").unwrap();
        let result = execute_logic_mod_uninstall(
            &state,
            ExecuteLogicModUninstallRequest {
                operation_id: preview.operation_id.unwrap(),
                approved: true,
                approval_digest: preview.approval_digest.unwrap(),
            },
        )
        .unwrap();
        assert_eq!(result.status, "rolled-back");
        assert!(target.is_file());
        assert_eq!(fs::read(&target).unwrap(), b"synthetic-logic-mod-pak");
        assert_eq!(
            fs::read(operation.join("backup.bin")).unwrap(),
            b"foreign-backup"
        );
        fs::remove_dir_all(base).unwrap();

        let (base, root, source, rename_state) = create_fixture("backup-digest");
        commit_pm33(&root, &source, &rename_state);
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let operation = operation_directory(
            &uninstall_state_path(&rename_state),
            preview.operation_id.as_deref().unwrap(),
        )
        .unwrap();
        let mut record = current_record(&operation).unwrap();
        mark_phase(&operation, &mut record, "approval-consumed").unwrap();
        let result = execute_windows_with_final_gate(&operation, record, || {
            fs::write(operation.join("backup.bin"), b"tampered-backup")
                .map_err(|_| "TEST_BACKUP_TAMPER_FAILED".to_string())?;
            Ok(())
        })
        .unwrap();
        assert_eq!(result.status, "recovery-required");
        assert!(root.join(target_ref).is_file());
        assert!(result.blockers.contains(&"NO_DELETE_PERFORMED".into()));
        drop(state);
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn process_gate_and_predelete_identity_change_preserve_target() {
        let (base, root, source, rename_state) = create_fixture("final-gate");
        commit_pm33(&root, &source, &rename_state);
        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let target = root.join(target_ref);
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let operation = operation_directory(
            &uninstall_state_path(&rename_state),
            preview.operation_id.as_deref().unwrap(),
        )
        .unwrap();
        let mut record = current_record(&operation).unwrap();
        mark_phase(&operation, &mut record, "approval-consumed").unwrap();
        let result = execute_windows_with_final_gate(&operation, record, || {
            Err("WRITE_BLOCKED_GAME_RUNNING".into())
        })
        .unwrap();
        assert_eq!(result.status, "rolled-back");
        assert!(target.is_file());

        let (base2, root2, source2, rename_state2) = create_fixture("identity-replacement");
        commit_pm33(&root2, &source2, &rename_state2);
        let (state2, preview2) = prepare(&root2, &rename_state2, target_ref);
        let target2 = root2.join(target_ref);
        let bytes = fs::read(&target2).unwrap();
        fs::remove_file(&target2).unwrap();
        fs::write(&target2, bytes).unwrap();
        let result = execute_logic_mod_uninstall(
            &state2,
            ExecuteLogicModUninstallRequest {
                operation_id: preview2.operation_id.unwrap(),
                approved: true,
                approval_digest: preview2.approval_digest.unwrap(),
            },
        )
        .unwrap();
        assert_eq!(result.status, "blocked");
        assert!(target2.is_file());
        drop(state);
        drop(state2);
        fs::remove_dir_all(base).unwrap();
        fs::remove_dir_all(base2).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn recovery_rolls_back_before_delete_restores_after_delete_and_commits_verified_absence() {
        let (base, root, source, rename_state) = create_fixture("crash-before-delete");
        commit_pm33(&root, &source, &rename_state);
        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let target = root.join(target_ref);
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let operation = operation_directory(
            &uninstall_state_path(&rename_state),
            preview.operation_id.as_deref().unwrap(),
        )
        .unwrap();
        let recovery = recover_windows(&operation, current_record(&operation).unwrap()).unwrap();
        assert_eq!(recovery.status, "recovery-completed");
        assert!(target.is_file());
        assert_eq!(current_record(&operation).unwrap().phase, "rolled-back");
        drop(state);
        fs::remove_dir_all(base).unwrap();

        let (base, root, source, rename_state) = create_fixture("crash-after-delete");
        commit_pm33(&root, &source, &rename_state);
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let namespace = uninstall_state_path(&rename_state);
        let (operation, record) = make_delete_intent(
            &namespace,
            current_record(
                &operation_directory(&namespace, preview.operation_id.as_deref().unwrap()).unwrap(),
            )
            .unwrap(),
        );
        fs::remove_file(root.join(target_ref)).unwrap();
        let recovery = recover_windows(&operation, record).unwrap();
        assert_eq!(recovery.status, "recovery-completed");
        assert_eq!(
            fs::read(root.join(target_ref)).unwrap(),
            b"synthetic-logic-mod-pak"
        );
        assert_eq!(current_record(&operation).unwrap().phase, "rolled-back");
        drop(state);
        fs::remove_dir_all(base).unwrap();

        let (base, root, source, rename_state) = create_fixture("delete-verified-before-commit");
        commit_pm33(&root, &source, &rename_state);
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let namespace = uninstall_state_path(&rename_state);
        let (operation, mut record) = make_delete_intent(
            &namespace,
            current_record(
                &operation_directory(&namespace, preview.operation_id.as_deref().unwrap()).unwrap(),
            )
            .unwrap(),
        );
        fs::remove_file(root.join(target_ref)).unwrap();
        mark_phase(&operation, &mut record, "delete-verified").unwrap();
        let recovery = recover_windows(&operation, record).unwrap();
        assert_eq!(recovery.status, "committed");
        assert!(!root.join(target_ref).exists());
        drop(state);
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn foreign_rollback_destination_is_preserved_and_requires_recovery() {
        let (base, root, source, rename_state) = create_fixture("foreign-rollback");
        commit_pm33(&root, &source, &rename_state);
        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let namespace = uninstall_state_path(&rename_state);
        let (operation, record) = make_delete_intent(
            &namespace,
            current_record(
                &operation_directory(&namespace, preview.operation_id.as_deref().unwrap()).unwrap(),
            )
            .unwrap(),
        );
        let target = root.join(target_ref);
        fs::remove_file(&target).unwrap();
        fs::write(&target, b"foreign-file").unwrap();
        let recovery = recover_windows(&operation, record).unwrap();
        assert_eq!(recovery.status, "recovery-required");
        assert_eq!(fs::read(&target).unwrap(), b"foreign-file");
        assert!(has_unfinished_logic_mod_uninstall(&rename_state).unwrap());
        drop(state);
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn foreign_restore_staging_file_is_preserved_and_requires_recovery() {
        let (base, root, source, rename_state) = create_fixture("foreign-restore-staging");
        commit_pm33(&root, &source, &rename_state);
        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        let namespace = uninstall_state_path(&rename_state);
        let (operation, record) = make_delete_intent(
            &namespace,
            current_record(
                &operation_directory(&namespace, preview.operation_id.as_deref().unwrap()).unwrap(),
            )
            .unwrap(),
        );
        let target = root.join(target_ref);
        fs::remove_file(&target).unwrap();
        let staging = root.join(r"Pal\Content\Paks\LogicMods").join(format!(
            ".Example.pak.palguard-{}.restore",
            record.operation_id
        ));
        fs::write(&staging, b"foreign-restore-staging").unwrap();

        let recovery = recover_windows(&operation, record).unwrap();
        assert_eq!(recovery.status, "recovery-required");
        assert!(recovery
            .blockers
            .contains(&"RESTORE_STAGING_COLLISION".into()));
        assert!(!target.exists());
        assert_eq!(fs::read(&staging).unwrap(), b"foreign-restore-staging");
        assert!(has_unfinished_logic_mod_uninstall(&rename_state).unwrap());
        drop(state);
        fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn unfinished_pm35_blocks_logicmod_toggle_install_and_shared_writes() {
        let (base, root, source, rename_state) = create_fixture("interlock");
        commit_pm33(&root, &source, &rename_state);
        let target_ref = r"Pal\Content\Paks\LogicMods\Example.pak";
        let (state, preview) = prepare(&root, &rename_state, target_ref);
        assert!(has_unfinished_logic_mod_uninstall(&rename_state).unwrap());
        assert!(crate::manual_pak_write::real_recovery_blocks_new_operation(
            &rename_state
        ));
        assert!(crate::manual_pak_write::has_unfinished_write_recovery(&rename_state).unwrap());

        let install = logic_mod_install::prepare_logic_mod_install_at_state(
            &ManualPakWriteState::default(),
            PrepareLogicModInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(install.status, "blocked");

        let toggle = crate::logic_mod_toggle::prepare_logic_mod_toggle_at_state(
            &ManualPakWriteState::default(),
            PrepareLogicModToggleRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_id: logic_mod_item_id(target_ref),
                requested_action: LogicModToggleAction::Disable,
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(toggle.status, "blocked");

        let manual_uninstall = crate::manual_pak_uninstall::prepare_manual_pak_uninstall_at_state(
            &ManualPakWriteState::default(),
            crate::manual_pak_uninstall::PrepareManualPakUninstallRequest {
                install_operation_id: "pm12-test-install".into(),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(manual_uninstall.status, "blocked");

        let manual_install = crate::manual_pak_install::prepare_manual_pak_install_at_state(
            &ManualPakWriteState::default(),
            crate::manual_pak_install::PrepareManualPakInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_path: source.to_string_lossy().into_owned(),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(manual_install.status, "blocked");

        let manual_batch = crate::manual_pak_batch::prepare_manual_pak_batch_at_state(
            &ManualPakWriteState::default(),
            crate::manual_pak_batch::PrepareManualPakBatchRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                selected_item_ids: Vec::new(),
                requested_action: "disable".into(),
                selection_mode: "selected".into(),
            },
            rename_state.clone(),
        )
        .unwrap();
        assert_eq!(manual_batch.status, "blocked");

        let manual_batch_install =
            crate::manual_pak_batch_install::prepare_manual_pak_batch_install_at_state(
                &ManualPakWriteState::default(),
                crate::manual_pak_batch_install::PrepareManualPakBatchInstallRequest {
                    candidate_root: root.to_string_lossy().into_owned(),
                    source_paths: vec!["source-a.pak".into(), "source-b.pak".into()],
                },
                rename_state.clone(),
            )
            .unwrap();
        assert_eq!(manual_batch_install.status, "blocked");

        let manual_batch_uninstall =
            crate::manual_pak_batch_uninstall::prepare_manual_pak_batch_uninstall_at_state(
                &ManualPakWriteState::default(),
                crate::manual_pak_batch_uninstall::PrepareManualPakBatchUninstallRequest {
                    managed_install_refs: vec!["install-a".into(), "install-b".into()],
                },
                rename_state.clone(),
            )
            .unwrap();
        assert_eq!(manual_batch_uninstall.status, "blocked");

        assert!(root.join(target_ref).is_file());
        drop(state);
        let _ = preview;
        fs::remove_dir_all(base).unwrap();
    }
}
