//! PM-11: the one supported real write operation.
//!
//! This module intentionally owns one operation, one pending approval, and no
//! generic filesystem or transaction API.  The renderer supplies only an
//! untrusted root locator and inventory id during preparation; all write paths
//! are derived and revalidated here.

use crate::transaction::{self, RecoveryCandidate, RenameTransaction, TransactionResult};
use crate::{observe_manual_pak_candidate, scan_steam_client, ManualPakFreshEvidence, ScanRequest};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};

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
pub(crate) struct ExecuteManualPakDisableRequest {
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
    Recovery,
}

impl ActionKind {
    fn wire(self) -> &'static str {
        match self {
            Self::Rename => "rename",
            Self::Recovery => "recovery",
        }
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

fn transaction_state_directory(app: &AppHandle) -> Result<PathBuf, String> {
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
    Unverified,
}

fn process_state() -> ProcessState {
    #[cfg(windows)]
    {
        use std::io::Read;
        use std::process::Command;
        use std::thread;
        use std::time::{Duration, Instant};
        let child = Command::new("tasklist")
            .args(["/FO", "CSV", "/NH"])
            .stdout(std::process::Stdio::piped())
            .spawn();
        let Ok(mut child) = child else {
            return ProcessState::Unverified;
        };
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    if !status.success() {
                        return ProcessState::Unverified;
                    }
                    break;
                }
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                Ok(None) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return ProcessState::Unverified;
                }
                Err(_) => return ProcessState::Unverified,
            }
        }
        let Some(mut stdout) = child.stdout.take() else {
            return ProcessState::Unverified;
        };
        let mut bytes = Vec::new();
        if stdout
            .by_ref()
            .take(256 * 1024 + 1)
            .read_to_end(&mut bytes)
            .is_err()
            || bytes.len() > 256 * 1024
        {
            return ProcessState::Unverified;
        }
        let listing = String::from_utf8_lossy(&bytes);
        let names = [
            "palworld-win64-shipping.exe",
            "palworld.exe",
            "palserver-win64-shipping.exe",
            "palserver.exe",
        ];
        if listing.lines().any(|line| {
            let image_name = line.split(',').next().unwrap_or_default().trim_matches('"');
            names
                .iter()
                .any(|name| image_name.eq_ignore_ascii_case(name))
        }) {
            ProcessState::Running
        } else {
            ProcessState::Stopped
        }
    }
    #[cfg(not(windows))]
    {
        ProcessState::Unverified
    }
}

fn process_blocker() -> Option<String> {
    match process_state() {
        ProcessState::Stopped => None,
        ProcessState::Running => Some("WRITE_BLOCKED_GAME_RUNNING".into()),
        ProcessState::Unverified => Some("WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED".into()),
    }
}

fn recovery_response(
    candidate: &RecoveryCandidate,
    operation_id: String,
) -> ManualPakWriteResponse {
    response(
        "recovery-required",
        ActionKind::Recovery.wire(),
        Some(operation_id),
        Some(candidate.source_ref.clone()),
        Some(candidate.destination_ref.clone()),
        true,
        vec!["RECOVERY_REQUIRED".into()],
    )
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

pub(crate) fn prepare_manual_pak_disable(
    app: &AppHandle,
    state: &ManualPakWriteState,
    request: PrepareManualPakDisableRequest,
) -> Result<ManualPakWriteResponse, String> {
    if !valid_bounded_text(&request.candidate_root, 32_768)
        || !valid_bounded_text(&request.selected_item_id, 512)
    {
        return Err("INVALID_REQUEST".into());
    }
    let candidate_root = PathBuf::from(&request.candidate_root);
    let state_directory = transaction_state_directory(app)?;
    let mut pending = state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if pending.is_some() {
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
    if let Some(candidate) = transaction::discover_real_recovery(&state_directory)? {
        if !recovery_matches_root(&candidate, &candidate_root) {
            return Ok(response(
                "blocked",
                ActionKind::Recovery.wire(),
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
                ActionKind::Recovery.wire(),
                None,
                Some(candidate.source_ref),
                Some(candidate.destination_ref),
                false,
                vec![blocker],
            ));
        }
        let operation_id = next_operation_id();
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
            action_kind: ActionKind::Recovery,
        });
        return Ok(recovery_response(&candidate, operation_id));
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
    let fresh = observe_manual_pak_candidate(&request.candidate_root, &request.selected_item_id)?;
    let operation_id = next_operation_id();
    RenameTransaction::prepare_real(
        &candidate_root,
        &state_directory,
        operation_id.clone(),
        fresh.source_ref.clone(),
    )?;
    *pending = Some(PendingManualPakAction {
        operation_id: operation_id.clone(),
        transaction_id: operation_id.clone(),
        candidate_root,
        state_directory,
        selected_item_id: request.selected_item_id,
        source_ref: fresh.source_ref.clone(),
        destination_ref: fresh.destination_ref.clone(),
        root_identity: fresh.root_identity,
        source_identity: fresh.source_identity,
        source_byte_size: fresh.source_byte_size,
        source_last_write_time: fresh.source_last_write_time,
        action_kind: ActionKind::Rename,
    });
    Ok(response(
        "prepared",
        ActionKind::Rename.wire(),
        Some(operation_id),
        Some(fresh.source_ref),
        Some(fresh.destination_ref),
        true,
        Vec::new(),
    ))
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

pub(crate) fn execute_manual_pak_disable(
    state: &ManualPakWriteState,
    request: ExecuteManualPakDisableRequest,
) -> Result<ManualPakWriteResponse, String> {
    if !valid_bounded_text(&request.operation_id, 96) || !request.approved {
        return Err("APPROVAL_REQUIRED".into());
    }
    let pending = state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?
        .take()
        .ok_or_else(|| "NO_PENDING_ACTION".to_string())?;
    if pending.operation_id != request.operation_id {
        return Err("APPROVAL_BINDING_MISMATCH".into());
    }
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
    if pending.action_kind == ActionKind::Recovery {
        let result = RenameTransaction::recover_existing_real(
            &pending.candidate_root,
            &pending.state_directory,
            &pending.transaction_id,
        );
        return Ok(map_transaction_result(
            result,
            pending.operation_id,
            pending.action_kind,
        ));
    }
    let fresh = observe_manual_pak_candidate(
        &pending.candidate_root.to_string_lossy(),
        &pending.selected_item_id,
    )?;
    compare_fresh_evidence(&pending, &fresh)?;
    let mut transaction = RenameTransaction::open_existing_real(
        &pending.candidate_root,
        &pending.state_directory,
        &pending.transaction_id,
    )?;
    let mut approval = transaction.approval();
    transaction.consume_approval(&mut approval)?;
    transaction.backup()?;
    let final_fresh = observe_manual_pak_candidate(
        &pending.candidate_root.to_string_lossy(),
        &pending.selected_item_id,
    )?;
    compare_fresh_evidence(&pending, &final_fresh)?;
    // Refresh the process gate after backup and immediately before entering
    // the transaction's final revalidation/apply boundary.
    if let Some(blocker) = process_blocker() {
        return Ok(response(
            "blocked",
            ActionKind::Rename.wire(),
            Some(pending.operation_id.clone()),
            Some(pending.source_ref.clone()),
            Some(pending.destination_ref.clone()),
            false,
            vec![blocker],
        ));
    }
    if let Err(result) = transaction.apply() {
        return Ok(map_transaction_result(
            result,
            pending.operation_id,
            pending.action_kind,
        ));
    }
    let result = transaction.finalize();
    if result == TransactionResult::Committed
        && !post_scan_contains_expected_state(
            &pending.candidate_root.to_string_lossy(),
            &pending.source_ref,
            &pending.destination_ref,
        )
    {
        return Ok(response(
            "committed",
            ActionKind::Rename.wire(),
            Some(pending.operation_id.clone()),
            None,
            None,
            false,
            vec!["FRESH_RESCAN_FAILED".into()],
        ));
    }
    Ok(map_transaction_result(
        result,
        pending.operation_id,
        pending.action_kind,
    ))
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
        assert_eq!(ActionKind::Recovery.wire(), "recovery");
    }
}
