//! PM-11/PM-12: two explicitly supported, operation-specific real writes.
//!
//! This module intentionally owns one operation, one pending approval, and no
//! generic filesystem or transaction API.  The renderer supplies only an
//! untrusted root locator and inventory id during preparation; all write paths
//! are derived and revalidated here.

use crate::transaction::{self, RecoveryCandidate, RenameTransaction, TransactionResult};
use crate::{
    observe_manual_pak_candidate, observe_manual_pak_enable_candidate, scan_steam_client,
    ManualPakFreshEvidence, ScanRequest,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, Runtime, State};

const TRANSACTION_DIRECTORY: &str = "write-transactions";
const MANUAL_PAK_STATE_DIRECTORY: &str = "manual-pak-disable-v1";
static OPERATION_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareManualPakDisableRequest {
    pub candidate_root: String,
    pub selected_item_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareManualPakEnableRequest {
    pub candidate_root: String,
    pub selected_item_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteManualPakDisableRequest {
    pub operation_id: String,
    pub approved: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteManualPakEnableRequest {
    pub operation_id: String,
    pub approved: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualPakWriteResponse {
    pub status: &'static str,
    pub action_kind: &'static str,
    pub operation_id: Option<String>,
    pub source_ref: Option<String>,
    pub destination_ref: Option<String>,
    pub ownership: &'static str,
    pub runtime_effect: &'static str,
    pub approval_required: bool,
    pub blockers: Vec<String>,
}

#[derive(Debug, Default)]
pub(crate) struct ManualPakWriteState {
    pending: Mutex<Option<PendingManualPakAction>>,
    pub(crate) batch_pending: Mutex<Option<crate::manual_pak_batch::PendingManualPakBatch>>,
    pub(crate) install_pending: Mutex<Option<crate::manual_pak_install::PendingManualPakInstall>>,
    pub(crate) batch_install_pending:
        Mutex<Option<crate::manual_pak_batch_install::PendingManualPakBatchInstall>>,
    pub(crate) batch_uninstall_pending:
        Mutex<Option<crate::manual_pak_batch_uninstall::PendingManualPakBatchUninstall>>,
    pub(crate) uninstall_pending:
        Mutex<Option<crate::manual_pak_uninstall::PendingManualPakUninstall>>,
    pub(crate) logic_mod_pending: Mutex<Option<crate::logic_mod_install::PendingLogicModInstall>>,
    pub(crate) logic_mod_toggle_pending:
        Mutex<Option<crate::logic_mod_toggle::PendingLogicModToggle>>,
    pub(crate) logic_mod_uninstall_pending:
        Mutex<Option<crate::logic_mod_uninstall::PendingLogicModUninstall>>,
    pub(crate) logic_mod_update_pending:
        Mutex<Option<crate::logic_mod_update::PendingLogicModUpdate>>,
    pub(crate) operation_gate: Mutex<()>,
}

impl ManualPakWriteState {
    pub(crate) fn single_pending(&self) -> Result<bool, String> {
        Ok(self
            .pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some())
    }
}

#[derive(Debug, Clone)]
struct PendingManualPakAction {
    operation_id: String,
    transaction_id: String,
    candidate_root: PathBuf,
    state_directory: PathBuf,
    selected_item_id: String,
    source_ref: String,
    destination_ref: String,
    root_identity: String,
    source_identity: String,
    source_byte_size: u64,
    source_last_write_time: u64,
    action_kind: ActionKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActionKind {
    Rename,
    Enable,
    Recovery(transaction::RealOperation),
}

impl ActionKind {
    fn wire(self) -> &'static str {
        match self {
            Self::Rename => "rename",
            Self::Enable => "enable",
            Self::Recovery(_) => "recovery",
        }
    }

    fn matches_execute(self, enable: bool) -> bool {
        match self {
            Self::Rename => !enable,
            Self::Enable => enable,
            // The execute command is selected from the user's stale scan
            // view. Recovery itself is bound to the persisted transaction,
            // so either operation-specific endpoint may complete it.
            Self::Recovery(_) => true,
        }
    }

    fn is_recovery(self) -> bool {
        matches!(self, Self::Recovery(_))
    }
}

fn response(
    status: &'static str,
    action_kind: &'static str,
    operation_id: Option<String>,
    source_ref: Option<String>,
    destination_ref: Option<String>,
    approval_required: bool,
    blockers: Vec<String>,
) -> ManualPakWriteResponse {
    ManualPakWriteResponse {
        status,
        action_kind,
        operation_id,
        source_ref,
        destination_ref,
        ownership: "unverified",
        runtime_effect: "unverified",
        approval_required,
        blockers,
    }
}

fn valid_bounded_text(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && !value.contains('\0')
}

fn next_operation_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let counter = OPERATION_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm11-{timestamp:x}-{counter:x}")
}

pub(crate) fn transaction_state_directory<R: Runtime>(
    app: &AppHandle<R>,
) -> Result<PathBuf, String> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("APP_DATA_UNAVAILABLE: {error}"))?;
    for ancestor in app_data.ancestors() {
        match std::fs::symlink_metadata(ancestor) {
            Ok(metadata) if !metadata.is_dir() || metadata_is_reparse(&metadata) => {
                return Err("TRANSACTION_STATE_UNSAFE".into());
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("TRANSACTION_STATE_UNSAFE".into()),
        }
    }

    let transaction_directory = app_data.join(TRANSACTION_DIRECTORY);
    let state = transaction_directory.join(MANUAL_PAK_STATE_DIRECTORY);
    for component in [&app_data, &transaction_directory, &state] {
        match std::fs::symlink_metadata(component) {
            Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => {}
            Ok(_) => return Err("TRANSACTION_STATE_UNSAFE".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let parent = component
                    .parent()
                    .ok_or_else(|| "TRANSACTION_STATE_UNSAFE".to_string())?;
                let parent_metadata = std::fs::symlink_metadata(parent)
                    .map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
                if !parent_metadata.is_dir() || metadata_is_reparse(&parent_metadata) {
                    return Err("TRANSACTION_STATE_UNSAFE".into());
                }
                std::fs::create_dir(component)
                    .map_err(|error| format!("TRANSACTION_STATE_UNSAFE: {error}"))?;
                let created_metadata = std::fs::symlink_metadata(component)
                    .map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
                if !created_metadata.is_dir() || metadata_is_reparse(&created_metadata) {
                    return Err("TRANSACTION_STATE_UNSAFE".into());
                }
            }
            Err(_) => return Err("TRANSACTION_STATE_UNSAFE".into()),
        }
    }
    Ok(state)
}

/// Locate the existing transaction state without creating any directories.
///
/// Discovery commands use this boundary so a fresh read-only scan cannot
/// materialize transaction state merely because no PM-12/PM-14 journal exists.
pub(crate) fn existing_transaction_state_directory<R: Runtime>(
    app: &AppHandle<R>,
) -> Result<Option<PathBuf>, String> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("APP_DATA_UNAVAILABLE: {error}"))?;
    for ancestor in app_data.ancestors() {
        match std::fs::symlink_metadata(ancestor) {
            Ok(metadata) if !metadata.is_dir() || metadata_is_reparse(&metadata) => {
                return Err("TRANSACTION_STATE_UNSAFE".into())
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("TRANSACTION_STATE_UNSAFE".into()),
        }
    }

    let transaction_directory = app_data.join(TRANSACTION_DIRECTORY);
    let state = transaction_directory.join(MANUAL_PAK_STATE_DIRECTORY);
    for component in [&app_data, &transaction_directory, &state] {
        match std::fs::symlink_metadata(component) {
            Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => {}
            Ok(_) => return Err("TRANSACTION_STATE_UNSAFE".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("TRANSACTION_STATE_UNSAFE".into()),
        }
    }
    Ok(Some(state))
}

fn metadata_is_reparse(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        return metadata.file_attributes() & 0x400 != 0;
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProcessState {
    Stopped,
    Running,
    Unknown,
}

const BLOCKED_PROCESS_NAMES: [&str; 4] = [
    "palworld-win64-shipping.exe",
    "palworld.exe",
    "palserver-win64-shipping.exe",
    "palserver.exe",
];

fn is_blocked_process_name(process_name: &str) -> bool {
    BLOCKED_PROCESS_NAMES
        .iter()
        .any(|name| process_name.eq_ignore_ascii_case(name))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuntimeSafetyState {
    Stopped,
    Running,
    Unknown,
}

fn process_state() -> ProcessState {
    #[cfg(windows)]
    {
        use std::mem::size_of;
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
        use windows_sys::Win32::Foundation::{
            GetLastError, ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE,
        };
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };

        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot.is_null() || snapshot == INVALID_HANDLE_VALUE {
            return ProcessState::Unknown;
        }
        // OwnedHandle closes the snapshot on every return path below.
        let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot) };
        let snapshot_handle = snapshot.as_raw_handle();

        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        if unsafe { Process32FirstW(snapshot_handle, &mut entry) } == 0 {
            return ProcessState::Unknown;
        }

        let mut found_blocked_process = false;
        loop {
            let Some(name_length) = entry
                .szExeFile
                .iter()
                .position(|unit| *unit == 0)
                .filter(|length| *length > 0)
            else {
                return ProcessState::Unknown;
            };
            let Ok(process_name) = String::from_utf16(&entry.szExeFile[..name_length]) else {
                return ProcessState::Unknown;
            };
            found_blocked_process |= is_blocked_process_name(&process_name);

            if unsafe { Process32NextW(snapshot_handle, &mut entry) } == 0 {
                return if unsafe { GetLastError() } == ERROR_NO_MORE_FILES {
                    if found_blocked_process {
                        ProcessState::Running
                    } else {
                        ProcessState::Stopped
                    }
                } else {
                    ProcessState::Unknown
                };
            }
        }
    }
    #[cfg(not(windows))]
    {
        ProcessState::Unknown
    }
}

fn process_blocker_for_state(state: ProcessState) -> Option<String> {
    match state {
        ProcessState::Stopped => None,
        ProcessState::Running => Some("WRITE_BLOCKED_GAME_RUNNING".into()),
        ProcessState::Unknown => Some("WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED".into()),
    }
}

pub(crate) fn process_blocker() -> Option<String> {
    process_blocker_for_state(process_state())
}

/// A valid unfinished PM-11 transaction and any unreadable/ambiguous
/// transaction state block a new operation. PM-11 itself handles its own
/// recovery path separately; every other mutation boundary uses this gate.
pub(crate) fn real_recovery_blocks_new_operation(state: &Path) -> bool {
    matches!(
        transaction::discover_real_recovery(state),
        Ok(Some(_)) | Err(_)
    ) || crate::ue4ss_transaction::has_unfinished_recovery(state)
        || matches!(
            crate::logic_mod_uninstall::has_unfinished_logic_mod_uninstall(state),
            Ok(true) | Err(_)
        )
        || matches!(
            crate::logic_mod_update::has_unfinished_logic_mod_update(state),
            Ok(true) | Err(_)
        )
        || crate::config_edit::blocks_new_operation(state)
}

/// Drop a LogicMod toggle that was prepared as part of a Whole-MOD lifecycle
/// operation but will not be executed (no filesystem change was made).
pub(crate) fn clear_logic_mod_toggle_pending(state: &ManualPakWriteState) {
    if let Ok(mut pending) = state.logic_mod_toggle_pending.lock() {
        *pending = None;
    }
}

pub(crate) fn has_pending_operation(state: &ManualPakWriteState) -> Result<bool, String> {
    Ok(state.single_pending()?
        || state
            .batch_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some()
        || state
            .install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some()
        || state
            .batch_install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some()
        || state
            .uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some()
        || state
            .batch_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some()
        || state
            .logic_mod_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some()
        || state
            .logic_mod_toggle_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some()
        || state
            .logic_mod_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some()
        || state
            .logic_mod_update_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
            .is_some())
}

pub(crate) fn has_unfinished_write_recovery(state: &Path) -> Result<bool, String> {
    if has_unfinished_manual_pak_recovery(state)?
        || crate::ue4ss_transaction::has_unfinished_recovery(state)
    {
        return Ok(true);
    }
    Ok(false)
}

pub(crate) fn has_unfinished_manual_pak_recovery(state: &Path) -> Result<bool, String> {
    if matches!(
        transaction::discover_real_recovery(state),
        Ok(Some(_)) | Err(_)
    ) || crate::manual_pak_batch::has_unfinished_batch(state)?
        || crate::manual_pak_install::has_unfinished_install(state)?
        || crate::manual_pak_uninstall::has_unfinished_uninstall(state)?
        || crate::manual_pak_batch_install::has_unfinished_batch_install(state)?
        || crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(state)?
        || crate::logic_mod_install::has_unfinished_logic_mod_install(state)?
        || crate::logic_mod_toggle::has_unfinished_logic_mod_toggle(state)?
        || crate::logic_mod_uninstall::has_unfinished_logic_mod_uninstall(state)?
        || crate::logic_mod_update::has_unfinished_logic_mod_update(state)?
    {
        return Ok(true);
    }
    Ok(false)
}

pub(crate) fn runtime_safety_state() -> RuntimeSafetyState {
    match process_state() {
        ProcessState::Stopped => RuntimeSafetyState::Stopped,
        ProcessState::Running => RuntimeSafetyState::Running,
        ProcessState::Unknown => RuntimeSafetyState::Unknown,
    }
}

fn recovery_response(
    candidate: &RecoveryCandidate,
    operation_id: String,
    action_kind: ActionKind,
) -> ManualPakWriteResponse {
    response(
        "recovery-required",
        action_kind.wire(),
        Some(operation_id),
        Some(candidate.source_ref.clone()),
        Some(candidate.destination_ref.clone()),
        true,
        vec!["RECOVERY_REQUIRED".into()],
    )
}

fn recovery_action(candidate: &RecoveryCandidate) -> ActionKind {
    ActionKind::Recovery(candidate.operation)
}

fn recovery_matches_root(candidate: &RecoveryCandidate, root: &Path) -> bool {
    candidate.root_ref == root.to_string_lossy()
}

fn compare_fresh_evidence(
    pending: &PendingManualPakAction,
    fresh: &ManualPakFreshEvidence,
) -> Result<(), String> {
    if pending.source_ref != fresh.source_ref
        || pending.destination_ref != fresh.destination_ref
        || pending.root_identity != fresh.root_identity
        || pending.source_identity != fresh.source_identity
        || pending.source_byte_size != fresh.source_byte_size
        || pending.source_last_write_time != fresh.source_last_write_time
    {
        return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
    }
    Ok(())
}

fn map_transaction_result(
    result: TransactionResult,
    operation_id: String,
    action_kind: ActionKind,
) -> ManualPakWriteResponse {
    match result {
        TransactionResult::Committed => response(
            "committed",
            action_kind.wire(),
            Some(operation_id),
            None,
            None,
            false,
            Vec::new(),
        ),
        TransactionResult::RolledBack => response(
            "rolled-back",
            action_kind.wire(),
            Some(operation_id),
            None,
            None,
            false,
            vec!["ROLLED_BACK".into()],
        ),
        TransactionResult::Blocked(code)
        | TransactionResult::RecoveryBlocked(code)
        | TransactionResult::RollbackFailed(code)
        | TransactionResult::JournalFailed(code) => response(
            "blocked",
            action_kind.wire(),
            Some(operation_id),
            None,
            None,
            false,
            vec![code],
        ),
    }
}

fn map_recovery_result(
    result: TransactionResult,
    operation_id: String,
    action_kind: ActionKind,
    source_ref: String,
    destination_ref: String,
) -> ManualPakWriteResponse {
    match result {
        TransactionResult::RolledBack => response(
            "recovery-completed",
            action_kind.wire(),
            Some(operation_id),
            Some(source_ref),
            Some(destination_ref),
            false,
            vec![
                "RECOVERY_COMPLETED_RESCAN_REQUIRED".into(),
                "ROLLED_BACK".into(),
            ],
        ),
        other => map_transaction_result(other, operation_id, action_kind),
    }
}

fn clear_pending_on_terminal(
    state: &ManualPakWriteState,
    operation_id: &str,
    result: &TransactionResult,
) -> Result<(), String> {
    if !matches!(
        result,
        TransactionResult::Committed | TransactionResult::RolledBack
    ) {
        return Ok(());
    }
    let mut pending = state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if pending
        .as_ref()
        .is_some_and(|action| action.operation_id == operation_id)
    {
        pending.take();
    }
    Ok(())
}

fn prepare_manual_pak_action<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    candidate_root_text: String,
    selected_item_id: String,
    enable: bool,
) -> Result<ManualPakWriteResponse, String> {
    let state_directory = transaction_state_directory(app)?;
    prepare_manual_pak_action_at_state(
        state,
        candidate_root_text,
        selected_item_id,
        enable,
        state_directory,
    )
}

pub(crate) fn prepare_manual_pak_action_at_state(
    state: &ManualPakWriteState,
    candidate_root_text: String,
    selected_item_id: String,
    enable: bool,
    state_directory: PathBuf,
) -> Result<ManualPakWriteResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_bounded_text(&candidate_root_text, 32_768)
        || !valid_bounded_text(&selected_item_id, 512)
    {
        return Err("INVALID_REQUEST".into());
    }
    let candidate_root = PathBuf::from(&candidate_root_text);
    let mut pending = state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if pending.is_some()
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
    {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            None,
            false,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    if crate::manual_pak_install::has_unfinished_install(&state_directory)? {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if crate::manual_pak_uninstall::has_unfinished_uninstall(&state_directory)? {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if crate::manual_pak_batch_install::has_unfinished_batch_install(&state_directory)? {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(&state_directory)? {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if let Some(candidate) = transaction::discover_real_recovery(&state_directory)? {
        if !recovery_matches_root(&candidate, &candidate_root) {
            return Ok(response(
                "blocked",
                recovery_action(&candidate).wire(),
                None,
                Some(candidate.source_ref),
                Some(candidate.destination_ref),
                false,
                vec!["RECOVERY_BLOCKED".into()],
            ));
        }
        if let Some(blocker) = process_blocker() {
            return Ok(response(
                "blocked",
                recovery_action(&candidate).wire(),
                None,
                Some(candidate.source_ref),
                Some(candidate.destination_ref),
                false,
                vec![blocker],
            ));
        }
        let operation_id = next_operation_id();
        let action_kind = recovery_action(&candidate);
        *pending = Some(PendingManualPakAction {
            operation_id: operation_id.clone(),
            transaction_id: candidate.transaction_id.clone(),
            candidate_root,
            state_directory,
            selected_item_id: String::new(),
            source_ref: candidate.source_ref.clone(),
            destination_ref: candidate.destination_ref.clone(),
            root_identity: String::new(),
            source_identity: String::new(),
            source_byte_size: 0,
            source_last_write_time: 0,
            action_kind,
        });
        return Ok(recovery_response(&candidate, operation_id, action_kind));
    }
    if let Some(blocker) = process_blocker() {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            None,
            false,
            vec![blocker],
        ));
    }
    let fresh = if enable {
        observe_manual_pak_enable_candidate(&candidate_root_text, &selected_item_id)?
    } else {
        observe_manual_pak_candidate(&candidate_root_text, &selected_item_id)?
    };
    let operation_id = next_operation_id();
    if enable {
        RenameTransaction::prepare_real_enable(
            &candidate_root,
            &state_directory,
            operation_id.clone(),
            fresh.source_ref.clone(),
        )?;
    } else {
        RenameTransaction::prepare_real(
            &candidate_root,
            &state_directory,
            operation_id.clone(),
            fresh.source_ref.clone(),
        )?;
    }
    *pending = Some(PendingManualPakAction {
        operation_id: operation_id.clone(),
        transaction_id: operation_id.clone(),
        candidate_root,
        state_directory,
        selected_item_id,
        source_ref: fresh.source_ref.clone(),
        destination_ref: fresh.destination_ref.clone(),
        root_identity: fresh.root_identity,
        source_identity: fresh.source_identity,
        source_byte_size: fresh.source_byte_size,
        source_last_write_time: fresh.source_last_write_time,
        action_kind: if enable {
            ActionKind::Enable
        } else {
            ActionKind::Rename
        },
    });
    Ok(response(
        "prepared",
        if enable {
            ActionKind::Enable
        } else {
            ActionKind::Rename
        }
        .wire(),
        Some(operation_id),
        Some(fresh.source_ref),
        Some(fresh.destination_ref),
        true,
        Vec::new(),
    ))
}

pub(crate) fn prepare_manual_pak_disable<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareManualPakDisableRequest,
) -> Result<ManualPakWriteResponse, String> {
    prepare_manual_pak_action(
        app,
        state,
        request.candidate_root,
        request.selected_item_id,
        false,
    )
}

pub(crate) fn prepare_manual_pak_enable<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareManualPakEnableRequest,
) -> Result<ManualPakWriteResponse, String> {
    prepare_manual_pak_action(
        app,
        state,
        request.candidate_root,
        request.selected_item_id,
        true,
    )
}

fn post_scan_contains_expected_state(root: &str, source_ref: &str, destination_ref: &str) -> bool {
    let Ok(result) = scan_steam_client(ScanRequest {
        candidate_root: root.into(),
    }) else {
        return false;
    };
    result.complete
        && result.inventory.complete
        && !result
            .observations
            .iter()
            .any(|observation| observation.relative_path.eq_ignore_ascii_case(source_ref))
        && result.observations.iter().any(|observation| {
            observation
                .relative_path
                .eq_ignore_ascii_case(destination_ref)
        })
}

fn execute_manual_pak_action(
    state: &ManualPakWriteState,
    operation_id: String,
    approved: bool,
    enable: bool,
) -> Result<ManualPakWriteResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_bounded_text(&operation_id, 96) || !approved {
        return Err("APPROVAL_REQUIRED".into());
    }
    let pending = {
        let mut pending_guard = state
            .pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
        let pending_action = pending_guard
            .as_ref()
            .ok_or_else(|| "NO_PENDING_ACTION".to_string())?;
        if pending_action.operation_id != operation_id
            || !pending_action.action_kind.matches_execute(enable)
        {
            return Err("APPROVAL_BINDING_MISMATCH".into());
        }
        // Consume the operation binding before any gate, evidence, or
        // filesystem step. A failed execute must be retried through a fresh
        // prepare/recovery cycle and may not reuse this operation id.
        let pending = pending_action.clone();
        pending_guard.take();
        pending
    };
    if let Some(blocker) = process_blocker() {
        return Ok(response(
            "blocked",
            pending.action_kind.wire(),
            Some(pending.operation_id.clone()),
            Some(pending.source_ref.clone()),
            Some(pending.destination_ref.clone()),
            false,
            vec![blocker],
        ));
    }
    if pending.action_kind.is_recovery() {
        let result = RenameTransaction::recover_existing_real(
            &pending.candidate_root,
            &pending.state_directory,
            &pending.transaction_id,
        );
        let response = map_recovery_result(
            result.clone(),
            pending.operation_id.clone(),
            pending.action_kind,
            pending.source_ref.clone(),
            pending.destination_ref.clone(),
        );
        clear_pending_on_terminal(state, &pending.operation_id, &result)?;
        return Ok(response);
    }
    let fresh = if enable {
        observe_manual_pak_enable_candidate(
            &pending.candidate_root.to_string_lossy(),
            &pending.selected_item_id,
        )?
    } else {
        observe_manual_pak_candidate(
            &pending.candidate_root.to_string_lossy(),
            &pending.selected_item_id,
        )?
    };
    compare_fresh_evidence(&pending, &fresh)?;
    let mut transaction = RenameTransaction::open_existing_real(
        &pending.candidate_root,
        &pending.state_directory,
        &pending.transaction_id,
    )?;
    let mut approval = transaction.approval();
    transaction.consume_approval(&mut approval)?;
    transaction.backup()?;
    let final_fresh = if enable {
        observe_manual_pak_enable_candidate(
            &pending.candidate_root.to_string_lossy(),
            &pending.selected_item_id,
        )?
    } else {
        observe_manual_pak_candidate(
            &pending.candidate_root.to_string_lossy(),
            &pending.selected_item_id,
        )?
    };
    compare_fresh_evidence(&pending, &final_fresh)?;
    // Refresh the process gate after backup and immediately before entering
    // the transaction's final revalidation/apply boundary.
    if let Some(blocker) = process_blocker() {
        return Ok(response(
            "blocked",
            pending.action_kind.wire(),
            Some(pending.operation_id.clone()),
            Some(pending.source_ref.clone()),
            Some(pending.destination_ref.clone()),
            false,
            vec![blocker],
        ));
    }
    if let Err(result) = transaction.apply_with_final_gate(|| process_blocker().map_or(Ok(()), Err))
    {
        let response = map_transaction_result(
            result.clone(),
            pending.operation_id.clone(),
            pending.action_kind,
        );
        clear_pending_on_terminal(state, &pending.operation_id, &result)?;
        return Ok(response);
    }
    if !post_scan_contains_expected_state(
        &pending.candidate_root.to_string_lossy(),
        &pending.source_ref,
        &pending.destination_ref,
    ) {
        return match transaction.rollback() {
            Ok(()) => {
                let result = TransactionResult::RolledBack;
                let response = response(
                    "rolled-back",
                    pending.action_kind.wire(),
                    Some(pending.operation_id.clone()),
                    None,
                    None,
                    false,
                    vec!["FRESH_RESCAN_FAILED".into(), "ROLLED_BACK".into()],
                );
                clear_pending_on_terminal(state, &pending.operation_id, &result)?;
                Ok(response)
            }
            Err(error) => {
                let result = TransactionResult::RollbackFailed(error);
                let response = map_transaction_result(
                    result.clone(),
                    pending.operation_id.clone(),
                    pending.action_kind,
                );
                clear_pending_on_terminal(state, &pending.operation_id, &result)?;
                Ok(response)
            }
        };
    }
    let result = transaction.finalize();
    let response = map_transaction_result(
        result.clone(),
        pending.operation_id.clone(),
        pending.action_kind,
    );
    clear_pending_on_terminal(state, &pending.operation_id, &result)?;
    Ok(response)
}

pub(crate) fn execute_manual_pak_disable(
    state: &ManualPakWriteState,
    request: ExecuteManualPakDisableRequest,
) -> Result<ManualPakWriteResponse, String> {
    execute_manual_pak_action(state, request.operation_id, request.approved, false)
}

pub(crate) fn execute_manual_pak_enable(
    state: &ManualPakWriteState,
    request: ExecuteManualPakEnableRequest,
) -> Result<ManualPakWriteResponse, String> {
    execute_manual_pak_action(state, request.operation_id, request.approved, true)
}

#[tauri::command(rename = "prepare_manual_pak_disable")]
pub(crate) fn prepare_manual_pak_disable_command(
    app: AppHandle,
    state: State<'_, ManualPakWriteState>,
    request: PrepareManualPakDisableRequest,
) -> Result<ManualPakWriteResponse, String> {
    prepare_manual_pak_disable(&app, &state, request)
}

#[tauri::command(rename = "execute_manual_pak_disable")]
pub(crate) fn execute_manual_pak_disable_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteManualPakDisableRequest,
) -> Result<ManualPakWriteResponse, String> {
    execute_manual_pak_disable(&state, request)
}

#[tauri::command(rename = "prepare_manual_pak_enable")]
pub(crate) fn prepare_manual_pak_enable_command(
    app: AppHandle,
    state: State<'_, ManualPakWriteState>,
    request: PrepareManualPakEnableRequest,
) -> Result<ManualPakWriteResponse, String> {
    prepare_manual_pak_enable(&app, &state, request)
}

#[tauri::command(rename = "execute_manual_pak_enable")]
pub(crate) fn execute_manual_pak_enable_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteManualPakEnableRequest,
) -> Result<ManualPakWriteResponse, String> {
    execute_manual_pak_enable(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending() -> PendingManualPakAction {
        PendingManualPakAction {
            operation_id: "op1".into(),
            transaction_id: "tx1".into(),
            candidate_root: PathBuf::from("C:\\Palworld"),
            state_directory: PathBuf::from("C:\\AppData\\write-transactions"),
            selected_item_id: "manual-pak:pal\\content\\paks\\example.pak".into(),
            source_ref: "Pal\\Content\\Paks\\Example.pak".into(),
            destination_ref: "Pal\\Content\\Paks\\Example.pak.disabled".into(),
            root_identity: "root".into(),
            source_identity: "source".into(),
            source_byte_size: 4,
            source_last_write_time: 9,
            action_kind: ActionKind::Rename,
        }
    }

    fn evidence() -> ManualPakFreshEvidence {
        ManualPakFreshEvidence {
            source_ref: "Pal\\Content\\Paks\\Example.pak".into(),
            destination_ref: "Pal\\Content\\Paks\\Example.pak.disabled".into(),
            root_identity: "root".into(),
            source_identity: "source".into(),
            source_byte_size: 4,
            source_last_write_time: 9,
        }
    }

    fn recovery_candidate(operation: transaction::RealOperation) -> RecoveryCandidate {
        RecoveryCandidate {
            transaction_id: "tx1".into(),
            root_ref: "C:\\Palworld".into(),
            source_ref: match operation {
                transaction::RealOperation::Disable => "Pal\\Content\\Paks\\Example.pak".into(),
                transaction::RealOperation::Enable => {
                    "Pal\\Content\\Paks\\Example.pak.disabled".into()
                }
            },
            destination_ref: match operation {
                transaction::RealOperation::Disable => {
                    "Pal\\Content\\Paks\\Example.pak.disabled".into()
                }
                transaction::RealOperation::Enable => "Pal\\Content\\Paks\\Example.pak".into(),
            },
            operation,
        }
    }

    #[test]
    fn fresh_evidence_match_is_required_for_execute() {
        assert!(compare_fresh_evidence(&pending(), &evidence()).is_ok());
        let mut changed = evidence();
        changed.source_byte_size = 5;
        assert_eq!(
            compare_fresh_evidence(&pending(), &changed).unwrap_err(),
            "TARGET_CHANGED_SINCE_PREVIEW"
        );
    }

    #[test]
    fn action_kind_is_operation_specific() {
        assert_eq!(ActionKind::Rename.wire(), "rename");
        assert_eq!(ActionKind::Enable.wire(), "enable");
        assert_eq!(
            ActionKind::Recovery(transaction::RealOperation::Disable).wire(),
            "recovery"
        );
        assert!(!ActionKind::Rename.is_recovery());
        assert!(!ActionKind::Enable.is_recovery());
        assert!(ActionKind::Recovery(transaction::RealOperation::Disable).matches_execute(false));
        assert!(ActionKind::Recovery(transaction::RealOperation::Disable).matches_execute(true));
        assert!(ActionKind::Recovery(transaction::RealOperation::Enable).matches_execute(false));
        assert!(ActionKind::Recovery(transaction::RealOperation::Enable).matches_execute(true));
        assert!(!ActionKind::Rename.matches_execute(true));
        assert!(!ActionKind::Enable.matches_execute(false));
    }

    #[test]
    fn recovery_action_comes_from_persisted_pair() {
        let disable = recovery_candidate(transaction::RealOperation::Disable);
        let enable = recovery_candidate(transaction::RealOperation::Enable);
        assert_eq!(
            recovery_action(&disable),
            ActionKind::Recovery(transaction::RealOperation::Disable)
        );
        assert_eq!(
            recovery_action(&enable),
            ActionKind::Recovery(transaction::RealOperation::Enable)
        );
    }

    #[test]
    fn completed_recovery_is_terminal_and_requires_rescan() {
        let candidate = recovery_candidate(transaction::RealOperation::Enable);
        let result = map_recovery_result(
            TransactionResult::RolledBack,
            "op1".into(),
            recovery_action(&candidate),
            candidate.source_ref.clone(),
            candidate.destination_ref.clone(),
        );
        assert_eq!(result.status, "recovery-completed");
        assert_eq!(result.action_kind, "recovery");
        assert!(!result.approval_required);
        assert_eq!(
            result.blockers,
            vec![
                "RECOVERY_COMPLETED_RESCAN_REQUIRED".to_string(),
                "ROLLED_BACK".to_string()
            ]
        );
    }

    #[test]
    fn runtime_running_and_unknown_are_fail_closed_mutation_blockers() {
        assert_eq!(
            process_blocker_for_state(ProcessState::Running).as_deref(),
            Some("WRITE_BLOCKED_GAME_RUNNING")
        );
        assert_eq!(
            process_blocker_for_state(ProcessState::Unknown).as_deref(),
            Some("WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED")
        );
        assert!(process_blocker_for_state(ProcessState::Stopped).is_none());
    }

    #[test]
    fn process_name_match_is_case_insensitive_and_exact() {
        for name in [
            "palworld-win64-shipping.exe",
            "PALWORLD-WIN64-SHIPPING.EXE",
            "palworld.exe",
            "PALWORLD.EXE",
            "palserver-win64-shipping.exe",
            "PALSERVER-WIN64-SHIPPING.EXE",
            "palserver.exe",
            "PALSERVER.EXE",
        ] {
            assert!(is_blocked_process_name(name), "expected match: {name}");
        }

        for name in [
            "xpalworld.exe",
            "palworld.exe.bak",
            "palserver",
            "some-palserver.exe",
        ] {
            assert!(!is_blocked_process_name(name), "unexpected match: {name}");
        }
    }
}
