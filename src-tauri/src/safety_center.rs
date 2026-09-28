//! Read-only Safety Center views: Backup Browser and Safe Cleanup Preview.
//!
//! Both views only read PalGuard-owned transaction state under the app-data
//! directory and a fresh bounded scan. They never restore, delete, move,
//! rename, or quarantine anything. Unknown or malformed state is reported and
//! fails closed; it is never presumed to be PalGuard-owned.

use crate::config_edit;
use crate::inventory::InventoryResult;
use crate::manual_pak_batch_uninstall::{
    list_committed_manual_pak_installs_at_state, CommittedManualPakInstallCandidate,
};
use crate::manual_pak_write::existing_transaction_state_directory;
use crate::{scan_steam_client, transaction, ScanRequest};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tauri::{AppHandle, Runtime};

const MAX_STATE_ENTRIES: usize = 128;
const MAX_NAMESPACE_ENTRIES: usize = 256;
const MAX_CLEANUP_CANDIDATES: usize = 512;

/// Operation-specific namespaces whose own discovery code owns their format.
/// The Backup Browser reports their presence and the shared
/// recovery-required interlock, but does not re-parse their records.
const OPAQUE_NAMESPACES: &[(&str, &str)] = &[
    ("manual-pak-batch-v1", "MANUAL_PAK_BATCH"),
    ("manual-pak-install-v1", "MANUAL_PAK_INSTALL"),
    ("manual-pak-batch-install-v1", "MANUAL_PAK_BATCH_INSTALL"),
    ("manual-pak-batch-uninstall-v1", "MANUAL_PAK_BATCH_UNINSTALL"),
    ("manual-pak-uninstall-v1", "MANUAL_PAK_UNINSTALL"),
    ("logic-mod-install-v1", "LOGIC_MOD_INSTALL"),
    ("logic-mod-toggle-v1", "LOGIC_MOD_TOGGLE"),
    ("logic-mod-uninstall-v1", "LOGIC_MOD_UNINSTALL"),
    ("logic-mod-update-v1", "LOGIC_MOD_UPDATE"),
    ("ue4ss-update-v1", "UE4SS_UPDATE"),
];

#[cfg(windows)]
fn is_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn is_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct SafetyCenterRequest {
    candidate_root: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BackupRecordView {
    /// `record` (fully parsed), `namespace` (presence only), `malformed`, `unknown`.
    record_kind: &'static str,
    namespace: String,
    operation: String,
    record_id: String,
    timestamp_unix: Option<u64>,
    /// `THIS_TARGET`, `OTHER_TARGET`, or `NOT_RECORDED`. Absolute paths are
    /// compared in the backend and never returned.
    target_match: &'static str,
    target_refs: Vec<String>,
    backup_size: Option<u64>,
    backup_sha256: Option<String>,
    phase: String,
    recovery_required: bool,
    entry_count: Option<usize>,
    reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BackupBrowserView {
    /// `NO_STATE`, `OK`, `ATTENTION` (malformed/unknown/recovery), `BLOCKED`.
    status: String,
    blockers: Vec<String>,
    recovery_required: bool,
    records: Vec<BackupRecordView>,
    restore_authority: &'static str,
    delete_authority: &'static str,
}

fn record_view(namespace: &str, operation: &str, record_id: &str) -> BackupRecordView {
    BackupRecordView {
        record_kind: "record",
        namespace: namespace.to_owned(),
        operation: operation.to_owned(),
        record_id: record_id.to_owned(),
        timestamp_unix: None,
        target_match: "NOT_RECORDED",
        target_refs: Vec::new(),
        backup_size: None,
        backup_sha256: None,
        phase: "UNKNOWN".into(),
        recovery_required: false,
        entry_count: None,
        reasons: Vec::new(),
    }
}

fn target_match(recorded: Option<&str>, candidate_root: &str) -> &'static str {
    match recorded {
        None => "NOT_RECORDED",
        Some(root) if root.eq_ignore_ascii_case(candidate_root) => "THIS_TARGET",
        Some(_) => "OTHER_TARGET",
    }
}

fn modified_unix(metadata: &fs::Metadata) -> Option<u64> {
    metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|value| value.as_secs())
}

/// Rename transaction ids carry a hex nanosecond timestamp (`pm11-<hex>-..`).
fn id_timestamp(id: &str) -> Option<u64> {
    let hex = id.split('-').nth(1)?;
    u128::from_str_radix(hex, 16)
        .ok()
        .map(|nanos| (nanos / 1_000_000_000) as u64)
        .filter(|seconds| *seconds > 1_000_000_000)
}

fn rename_operation(source: &str, destination: &str) -> &'static str {
    let source = source.to_ascii_lowercase();
    let destination = destination.to_ascii_lowercase();
    if destination.ends_with(".pak.disabled") && source.ends_with(".pak") {
        "PAK_DISABLE"
    } else if source.ends_with(".pak.disabled") && destination.ends_with(".pak") {
        "PAK_ENABLE"
    } else {
        "RENAME"
    }
}

fn browse_config_edits(
    namespace: &Path,
    candidate_root: &str,
    records: &mut Vec<BackupRecordView>,
) -> Result<(), String> {
    for (index, entry) in fs::read_dir(namespace)
        .map_err(|_| "BACKUP_STATE_UNREADABLE".to_string())?
        .enumerate()
    {
        if index >= MAX_NAMESPACE_ENTRIES {
            return Err("BACKUP_STATE_LIMIT".into());
        }
        let entry = entry.map_err(|_| "BACKUP_STATE_UNREADABLE".to_string())?;
        let id = entry.file_name().to_string_lossy().into_owned();
        let mut view = record_view(config_edit::STATE_NAMESPACE, "CONFIG_EDIT", &id);
        let metadata = fs::symlink_metadata(entry.path()).ok();
        view.timestamp_unix = metadata.as_ref().and_then(modified_unix);
        match load_contained_config_record(namespace, &entry.path(), metadata.as_ref()) {
            Ok(record) => {
                view.operation = format!("CONFIG_EDIT:{}", record.kind);
                view.target_match = target_match(Some(&record.root), candidate_root);
                view.target_refs.push(record.target_ref.clone());
                if let Some(linked) = &record.linked_pak {
                    view.target_refs.push(linked.source_ref.clone());
                    view.target_refs.push(linked.destination_ref.clone());
                }
                view.backup_sha256 = Some(record.before_sha256.clone());
                view.recovery_required = !matches!(record.phase.as_str(), "committed" | "rolled-back");
                view.phase = record.phase;
            }
            Err(code) => {
                view.record_kind = "malformed";
                view.recovery_required = true;
                view.reasons.push(code);
            }
        }
        records.push(view);
    }
    Ok(())
}

/// Read one config-edit journal only from a real, non-reparse operation
/// directory directly inside the (already validated) namespace. The whole
/// directory chain is held through the transaction boundary lock (no-follow
/// handles; on Windows without delete sharing, so a held directory cannot be
/// renamed or replaced by a junction) for the duration of the read, and the
/// journal leaf itself is opened no-follow by `load_record`.
fn load_contained_config_record(
    namespace: &Path,
    operation_dir: &Path,
    metadata: Option<&fs::Metadata>,
) -> Result<config_edit::ConfigEditRecord, String> {
    let Some(metadata) = metadata else {
        return Err("OPERATION_DIRECTORY_UNREADABLE".into());
    };
    if !metadata.is_dir() || is_reparse(metadata) || operation_dir.parent() != Some(namespace) {
        return Err("OPERATION_DIRECTORY_UNSAFE".into());
    }
    let _held = transaction::lock_directories(&[operation_dir])
        .map_err(|_| "OPERATION_DIRECTORY_UNSAFE".to_string())?;
    config_edit::load_record(operation_dir)
}

fn count_entries(path: &Path) -> Result<usize, String> {
    let mut count = 0;
    for entry in fs::read_dir(path).map_err(|_| "BACKUP_STATE_UNREADABLE".to_string())? {
        entry.map_err(|_| "BACKUP_STATE_UNREADABLE".to_string())?;
        count += 1;
        if count > MAX_NAMESPACE_ENTRIES {
            return Err("BACKUP_STATE_LIMIT".into());
        }
    }
    Ok(count)
}

/// Pure browser over one transaction state directory.
pub(crate) fn browse_state(state: &Path, candidate_root: &str) -> BackupBrowserView {
    let blocked = |code: String| BackupBrowserView {
        status: "BLOCKED".into(),
        blockers: vec![code],
        recovery_required: true,
        records: Vec::new(),
        restore_authority: "NONE",
        delete_authority: "NONE",
    };
    let mut records = Vec::new();
    let entries = match fs::read_dir(state) {
        Ok(entries) => entries,
        Err(_) => return blocked("BACKUP_STATE_UNREADABLE".into()),
    };
    for (index, entry) in entries.enumerate() {
        if index >= MAX_STATE_ENTRIES {
            return blocked("BACKUP_STATE_LIMIT".into());
        }
        let Ok(entry) = entry else {
            return blocked("BACKUP_STATE_UNREADABLE".into());
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        let metadata = match fs::symlink_metadata(entry.path()) {
            Ok(metadata) => metadata,
            Err(_) => return blocked("BACKUP_STATE_UNREADABLE".into()),
        };
        if !metadata.is_dir() || is_reparse(&metadata) {
            let mut view = record_view("", "UNKNOWN", &name);
            view.record_kind = "unknown";
            view.reasons.push("NOT_A_PALGUARD_RECORD_DIRECTORY".into());
            records.push(view);
            continue;
        }
        if name == config_edit::STATE_NAMESPACE {
            if let Err(code) = browse_config_edits(&entry.path(), candidate_root, &mut records) {
                return blocked(code);
            }
            continue;
        }
        if let Some((namespace, operation)) =
            OPAQUE_NAMESPACES.iter().find(|(namespace, _)| *namespace == name)
        {
            let mut view = record_view(namespace, operation, namespace);
            view.record_kind = "namespace";
            view.timestamp_unix = modified_unix(&metadata);
            match count_entries(&entry.path()) {
                Ok(count) => view.entry_count = Some(count),
                Err(code) => view.reasons.push(code),
            }
            view.phase = "SEE_OPERATION_RECOVERY".into();
            view.reasons.push("DETAIL_FORMAT_OWNED_BY_OPERATION".into());
            records.push(view);
            continue;
        }
        match transaction::inspect_rename_transaction(state, &name) {
            Ok(transaction) => {
                let mut view = record_view(
                    "rename-transaction",
                    rename_operation(&transaction.source_ref, &transaction.destination_ref),
                    &transaction.transaction_id,
                );
                view.timestamp_unix = id_timestamp(&name).or_else(|| modified_unix(&metadata));
                view.target_match = target_match(transaction.root_ref.as_deref(), candidate_root);
                view.target_refs = vec![transaction.source_ref, transaction.destination_ref];
                view.backup_size = transaction.backup_size;
                view.backup_sha256 = transaction.backup_sha256;
                view.phase = transaction.last_event;
                view.recovery_required = !transaction.terminal;
                view.entry_count = Some(transaction.event_count);
                records.push(view);
            }
            Err(code) => {
                let mut view = record_view("rename-transaction", "UNKNOWN", &name);
                view.record_kind = "malformed";
                view.recovery_required = true;
                view.reasons.push(code);
                records.push(view);
            }
        }
    }
    // The shared write interlock is the authority for "recovery required".
    let interlock = match crate::manual_pak_write::has_unfinished_write_recovery(state) {
        Ok(value) => value,
        Err(_) => true,
    } || config_edit::blocks_new_operation(state);
    records.sort_by(|left, right| {
        right
            .timestamp_unix
            .cmp(&left.timestamp_unix)
            .then_with(|| left.record_id.cmp(&right.record_id))
    });
    let attention = interlock
        || records
            .iter()
            .any(|record| matches!(record.record_kind, "malformed" | "unknown") || record.recovery_required);
    BackupBrowserView {
        status: if attention { "ATTENTION" } else { "OK" }.into(),
        blockers: Vec::new(),
        recovery_required: interlock
            || records.iter().any(|record| record.recovery_required),
        records,
        restore_authority: "NONE",
        delete_authority: "NONE",
    }
}

#[tauri::command(rename = "browse_palguard_backups")]
pub(crate) fn browse_palguard_backups_command<R: Runtime>(
    app: AppHandle<R>,
    request: SafetyCenterRequest,
) -> Result<BackupBrowserView, String> {
    let state = match existing_transaction_state_directory(&app) {
        Ok(Some(state)) => state,
        Ok(None) => {
            return Ok(BackupBrowserView {
                status: "NO_STATE".into(),
                blockers: Vec::new(),
                recovery_required: false,
                records: Vec::new(),
                restore_authority: "NONE",
                delete_authority: "NONE",
            })
        }
        Err(code) => {
            return Ok(BackupBrowserView {
                status: "BLOCKED".into(),
                blockers: vec![code],
                recovery_required: true,
                records: Vec::new(),
                restore_authority: "NONE",
                delete_authority: "NONE",
            })
        }
    };
    Ok(browse_state(&state, &request.candidate_root))
}

// ---------------------------------------------------------------------------
// Safe Cleanup Preview

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CleanupCandidate {
    item_ref: String,
    relative_path: String,
    /// `PALGUARD_MANAGED`, `EXTERNAL_OR_UNKNOWN`, `UNSUPPORTED`, `AMBIGUOUS`.
    classification: &'static str,
    reasons: Vec<String>,
    provenance_ref: Option<String>,
    /// Always false: this Stage adds no cleanup Apply.
    cleanup_recommended: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CleanupPreview {
    status: String,
    blockers: Vec<String>,
    candidates: Vec<CleanupCandidate>,
    apply_authority: &'static str,
}

fn lower(path: &str) -> String {
    path.replace('/', "\\").to_ascii_lowercase()
}

/// Pure classifier. Only committed PalGuard install provenance whose target
/// ref matches the observed file exactly may be called PALGUARD_MANAGED.
pub(crate) fn classify_cleanup(
    inventory: &InventoryResult,
    scan_complete: bool,
    provenance: Result<&[CommittedManualPakInstallCandidate], &str>,
) -> CleanupPreview {
    let mut blockers = Vec::new();
    if !scan_complete || !inventory.complete {
        blockers.push("INVENTORY_INCOMPLETE".to_owned());
    }
    let provenance = match provenance {
        Ok(values) => values,
        Err(code) => {
            blockers.push(format!("PROVENANCE_UNAVAILABLE:{code}"));
            &[]
        }
    };
    let ambiguous_ids = inventory
        .relationships
        .iter()
        .filter(|relationship| relationship.relation == "OVERLAP_CANDIDATE")
        .flat_map(|relationship| [relationship.source_ref.clone(), relationship.target_ref.clone()])
        .collect::<std::collections::HashSet<_>>();
    let mut candidates = Vec::new();
    for item in &inventory.items {
        let path = lower(&item.relative_path);
        let disabled = path.ends_with(".pak.disabled");
        let managed = provenance
            .iter()
            .find(|value| lower(&value.target_ref) == path);
        let unknown = item.technology_candidate == "unknown";
        if !(disabled || managed.is_some() || unknown || ambiguous_ids.contains(&item.id)) {
            continue;
        }
        let (classification, reasons) = if ambiguous_ids.contains(&item.id) {
            (
                "AMBIGUOUS",
                vec!["STATE_COLLISION_OR_OVERLAP_CANDIDATE".to_owned()],
            )
        } else if let Some(value) = managed {
            (
                "PALGUARD_MANAGED",
                vec![
                    format!("COMMITTED_INSTALL_PROVENANCE:{}", value.provenance_source),
                    "REMOVAL_ONLY_VIA_EXISTING_UNINSTALL_PREVIEW".to_owned(),
                ],
            )
        } else if unknown {
            ("UNSUPPORTED", vec!["TECHNOLOGY_NOT_CLASSIFIED".to_owned()])
        } else {
            (
                "EXTERNAL_OR_UNKNOWN",
                vec![
                    "DISABLED_FILE_WITHOUT_PALGUARD_PROVENANCE".to_owned(),
                    "NO_CLEANUP_AUTHORITY".to_owned(),
                ],
            )
        };
        candidates.push(CleanupCandidate {
            item_ref: item.id.clone(),
            relative_path: item.relative_path.clone(),
            classification,
            reasons,
            provenance_ref: managed.map(|value| value.provenance_ref.clone()),
            cleanup_recommended: false,
        });
        if candidates.len() >= MAX_CLEANUP_CANDIDATES {
            blockers.push("CLEANUP_CANDIDATE_LIMIT".into());
            break;
        }
    }
    CleanupPreview {
        status: if blockers.is_empty() { "PREVIEW" } else { "INCOMPLETE" }.into(),
        blockers,
        candidates,
        apply_authority: "NONE_PREVIEW_ONLY",
    }
}

#[tauri::command(rename = "preview_cleanup_candidates")]
pub(crate) fn preview_cleanup_candidates_command<R: Runtime>(
    app: AppHandle<R>,
    request: SafetyCenterRequest,
) -> Result<CleanupPreview, String> {
    let scan = scan_steam_client(ScanRequest {
        candidate_root: request.candidate_root.clone(),
    })?;
    let provenance = match existing_transaction_state_directory(&app) {
        Ok(Some(state)) => {
            list_committed_manual_pak_installs_at_state(&state, &request.candidate_root)
        }
        Ok(None) => Ok(Vec::new()),
        Err(code) => Err(code),
    };
    Ok(classify_cleanup(
        &scan.inventory,
        scan.complete,
        provenance.as_deref().map_err(String::as_str),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{InventoryItem, RelationshipEvidence};

    fn item(technology: &str, path: &str) -> InventoryItem {
        InventoryItem {
            id: format!("{technology}:{}", path.to_ascii_lowercase()),
            technology_candidate: technology.into(),
            relative_path: path.into(),
            kind: "pak".into(),
            validation_state: "observed".into(),
            evidence_summary: "observed".into(),
            diagnostics: vec![],
        }
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "palguard-safety-{name}-{}-{}",
            std::process::id(),
            crate::app_metadata::unix_now()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn cleanup_never_recommends_and_only_provenance_is_managed() {
        let inventory = InventoryResult {
            complete: true,
            items: vec![
                item("manual-pak", "Pal\\Content\\Paks\\A_P.pak.disabled"),
                item("manual-pak", "Pal\\Content\\Paks\\B_P.pak"),
                item("manual-pak", "Pal\\Content\\Paks\\C_P.pak"),
                item("unknown", "Pal\\Content\\Paks\\x.bin"),
            ],
            diagnostics: vec![],
            detectors: vec![],
            relationships: vec![],
        };
        let provenance = vec![CommittedManualPakInstallCandidate {
            provenance_ref: "op-1".into(),
            operation_id: "op-1".into(),
            provenance_source: "pm12a".into(),
            target_ref: "Pal\\Content\\Paks\\B_P.pak".into(),
            target_basename: "B_P.pak".into(),
            committed_status: "committed".into(),
            root_identity: String::new(),
            paks_identity: String::new(),
            target_identity: String::new(),
            target_size: 1,
            target_sha256: String::new(),
        }];
        let preview = classify_cleanup(&inventory, true, Ok(&provenance));
        assert_eq!(preview.status, "PREVIEW");
        assert!(preview.candidates.iter().all(|c| !c.cleanup_recommended));
        let by_path = |p: &str| {
            preview
                .candidates
                .iter()
                .find(|c| c.relative_path == p)
                .map(|c| c.classification)
        };
        assert_eq!(by_path("Pal\\Content\\Paks\\A_P.pak.disabled"), Some("EXTERNAL_OR_UNKNOWN"));
        assert_eq!(by_path("Pal\\Content\\Paks\\B_P.pak"), Some("PALGUARD_MANAGED"));
        // A name similar to a managed file is not a candidate at all.
        assert_eq!(by_path("Pal\\Content\\Paks\\C_P.pak"), None);
        assert_eq!(by_path("Pal\\Content\\Paks\\x.bin"), Some("UNSUPPORTED"));
    }

    #[test]
    fn cleanup_marks_collisions_ambiguous_and_incomplete_scan() {
        let enabled = item("manual-pak", "Pal\\Content\\Paks\\A.pak");
        let disabled = item("manual-pak", "Pal\\Content\\Paks\\A.pak.disabled");
        let inventory = InventoryResult {
            complete: true,
            relationships: vec![RelationshipEvidence {
                id: "overlap".into(),
                relation: "OVERLAP_CANDIDATE".into(),
                source_ref: enabled.id.clone(),
                target_ref: disabled.id.clone(),
                status: "unresolved".into(),
                evidence_summary: String::new(),
                diagnostics: vec![],
            }],
            items: vec![enabled, disabled],
            diagnostics: vec![],
            detectors: vec![],
        };
        let preview = classify_cleanup(&inventory, false, Err("X"));
        assert_eq!(preview.status, "INCOMPLETE");
        assert!(preview.candidates.iter().all(|c| c.classification == "AMBIGUOUS"));
        assert!(preview.blockers.contains(&"INVENTORY_INCOMPLETE".to_owned()));
    }

    #[test]
    fn backup_browser_reports_unknown_and_malformed_fail_closed() {
        let state = temp("browser");
        fs::write(state.join("stray.txt"), b"x").unwrap();
        fs::create_dir_all(state.join("pm11-bad")).unwrap();
        fs::create_dir_all(state.join("manual-pak-batch-v1")).unwrap();
        let view = browse_state(&state, "C:\\Palworld");
        assert_eq!(view.status, "ATTENTION");
        assert!(view.recovery_required);
        assert_eq!(view.restore_authority, "NONE");
        let kinds = view
            .records
            .iter()
            .map(|record| (record.record_id.as_str(), record.record_kind))
            .collect::<Vec<_>>();
        assert!(kinds.contains(&("stray.txt", "unknown")));
        assert!(kinds.contains(&("pm11-bad", "malformed")));
        assert!(kinds.contains(&("manual-pak-batch-v1", "namespace")));
        // Browsing is read-only: nothing was created, removed or renamed.
        let mut names = fs::read_dir(&state)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        names.sort();
        assert_eq!(names, vec!["manual-pak-batch-v1", "pm11-bad", "stray.txt"]);
        let _ = fs::remove_dir_all(state);
    }

    #[cfg(unix)]
    #[test]
    fn linked_config_edit_directory_is_not_followed() {
        let state = temp("config-link");
        let outside = temp("config-link-outside");
        let namespace = state.join(config_edit::STATE_NAMESPACE);
        fs::create_dir_all(&namespace).unwrap();
        // A well-formed journal placed outside the PalGuard state boundary.
        let id = "ue4ss-load-order-1a-0";
        let journal = serde_json::json!({
            "version": "palguard-config-edit-v1",
            "operationId": id,
            "kind": "ue4ss-load-order",
            "root": "C:\\Palworld",
            "targetRef": "Mods\\mods.txt",
            "beforeSha256": crate::app_metadata::sha256_hex(b"a"),
            "afterSha256": crate::app_metadata::sha256_hex(b"b"),
            "linkedPak": null,
            "phase": "committed"
        });
        fs::create_dir_all(outside.join(id)).unwrap();
        fs::write(outside.join(id).join("journal.json"), journal.to_string()).unwrap();
        // Directory link (junction equivalent) and a linked journal leaf.
        std::os::unix::fs::symlink(outside.join(id), namespace.join(id)).unwrap();
        let leaf = "ue4ss-load-order-1b-0";
        fs::create_dir_all(namespace.join(leaf)).unwrap();
        std::os::unix::fs::symlink(outside.join(id).join("journal.json"), namespace.join(leaf).join("journal.json")).unwrap();
        let view = browse_state(&state, "C:\\Palworld");
        for name in [id, leaf] {
            let record = view.records.iter().find(|r| r.record_id == name).unwrap();
            assert_eq!(record.record_kind, "malformed", "{name}");
            assert!(record.recovery_required);
            assert!(record.target_refs.is_empty(), "external journal must not be read");
        }
        assert_eq!(view.status, "ATTENTION");
        // The real in-boundary record is still accepted.
        fs::remove_file(namespace.join(id)).unwrap();
        fs::create_dir_all(namespace.join(id)).unwrap();
        fs::write(namespace.join(id).join("journal.json"), journal.to_string()).unwrap();
        let view = browse_state(&state, "C:\\Palworld");
        let record = view.records.iter().find(|r| r.record_id == id).unwrap();
        assert_eq!(record.record_kind, "record");
        assert_eq!(record.operation, "CONFIG_EDIT:ue4ss-load-order");
        // A malformed record in-boundary is shown as malformed, not CONFIG_EDIT.
        let bad = "ue4ss-load-order-1c-0";
        fs::create_dir_all(namespace.join(bad)).unwrap();
        let mut tampered = journal.clone();
        tampered["operationId"] = serde_json::json!(bad);
        tampered["targetRef"] = serde_json::json!("..\\..\\x");
        fs::write(namespace.join(bad).join("journal.json"), tampered.to_string()).unwrap();
        let view = browse_state(&state, "C:\\Palworld");
        let record = view.records.iter().find(|r| r.record_id == bad).unwrap();
        assert_eq!(record.record_kind, "malformed");
        assert!(record.recovery_required);
        let _ = fs::remove_dir_all(state);
        let _ = fs::remove_dir_all(outside);
    }

    #[test]
    fn empty_state_is_ok_without_records() {
        let state = temp("empty");
        let view = browse_state(&state, "C:\\Palworld");
        assert_eq!(view.status, "OK");
        assert!(!view.recovery_required);
        let _ = fs::remove_dir_all(state);
    }
}
