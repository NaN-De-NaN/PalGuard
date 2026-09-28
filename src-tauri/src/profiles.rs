//! Macro Phase 3: profiles / desired state -> difference -> change plan.
//!
//! A profile is a PalGuard-owned record of desired enabled/disabled states for
//! PAK slots. Planning is read-only: every proposed change is mapped to an
//! existing preview -> approval -> backup -> apply -> verify transaction, and
//! this module never mutates the Palworld installation. Load-order mutation is
//! explicitly unsupported in 1.0; conflict winners are never chosen.

use crate::app_metadata;
use crate::inventory::{InventoryItem, InventoryResult};
use crate::{scan_steam_client, whole_mod, ScanRequest};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use tauri::{AppHandle, Runtime};

const PROFILE_DIRECTORY: &str = "profiles-v1";
const RECORD_VERSION: &str = "palguard-profile-v1";
const TOMBSTONE_VERSION: &str = "palguard-profile-delete-v1";
const MAX_ENTRIES: usize = 512;
const MAX_NAME_CHARS: usize = 64;
const PAKS_PREFIX: &str = "pal\\content\\paks\\";
const LOGIC_MODS_PREFIX: &str = "pal\\content\\paks\\logicmods\\";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ProfileEntry {
    slot_ref: String,
    technology: String,
    desired: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ProfileRecord {
    version: String,
    profile_id: String,
    name: String,
    candidate_root: String,
    entries: Vec<ProfileEntry>,
    created_at_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Tombstone {
    version: String,
    profile_id: String,
    deleted_at_unix: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct SaveProfileRequest {
    candidate_root: String,
    name: String,
    entries: Vec<ProfileEntry>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ProfileRootRequest {
    candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ProfileRequest {
    candidate_root: String,
    profile_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProfileSummary {
    profile_id: String,
    name: String,
    entry_count: usize,
    created_at_unix: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProfileListResponse {
    status: String,
    blockers: Vec<String>,
    profiles: Vec<ProfileSummary>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProfileWriteResponse {
    status: String,
    profile_id: Option<String>,
    blockers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlannedChange {
    slot_ref: String,
    technology: String,
    item_id: Option<String>,
    current_state: String,
    desired_state: String,
    operation: String,
    current_ref: Option<String>,
    result_ref: Option<String>,
    backup_target: Option<String>,
    blockers: Vec<String>,
    warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Handoff {
    manual_pak_batch_enable: Vec<String>,
    manual_pak_batch_disable: Vec<String>,
    logic_mod_toggles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiagnosticsSummary {
    dependency_observed: usize,
    missing_prerequisites: Vec<String>,
    conflict_candidates: Vec<String>,
    unresolved_relations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LoadOrderPlan {
    current_order: &'static str,
    mutation: &'static str,
    recommendation: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProfilePlan {
    status: String,
    profile_id: String,
    profile_name: String,
    blockers: Vec<String>,
    changes: Vec<PlannedChange>,
    unchanged_count: usize,
    unlisted_refs: Vec<String>,
    backup_targets: Vec<String>,
    diagnostics: DiagnosticsSummary,
    load_order: LoadOrderPlan,
    handoff: Handoff,
    apply_authority: &'static str,
}

fn lower(path: &str) -> String {
    path.replace('/', "\\").to_ascii_lowercase()
}

/// Slot = enabled-form reference. Returns (slot, disabled).
fn slot_of(path: &str) -> Option<(String, bool)> {
    let normalized = path.replace('/', "\\");
    let lowered = normalized.to_ascii_lowercase();
    if lowered.ends_with(".pak.disabled") {
        let slot = normalized[..normalized.len() - ".disabled".len()].to_owned();
        (!slot.to_ascii_lowercase().ends_with(".disabled.pak")).then_some((slot, true))
    } else if lowered.ends_with(".pak") {
        Some((normalized, false))
    } else {
        None
    }
}

fn direct_child(path_lower: &str, prefix: &str) -> bool {
    path_lower
        .strip_prefix(prefix)
        .is_some_and(|leaf| !leaf.is_empty() && !leaf.contains('\\'))
}

fn operation_for(technology: &str, slot_lower: &str, desired: &str) -> Option<&'static str> {
    let protected = slot_lower.ends_with("\\pal-windows.pak");
    match technology {
        "manual-pak" if direct_child(slot_lower, PAKS_PREFIX) && !protected => {
            Some(if desired == "enabled" {
                "MANUAL_PAK_ENABLE"
            } else {
                "MANUAL_PAK_DISABLE"
            })
        }
        "logic-mod" if direct_child(slot_lower, LOGIC_MODS_PREFIX) => {
            Some(if desired == "enabled" {
                "LOGIC_MOD_PAK_ENABLE"
            } else {
                "LOGIC_MOD_PAK_DISABLE"
            })
        }
        _ => None,
    }
}

pub(crate) fn validate_entries(
    name: &str,
    entries: &[ProfileEntry],
) -> Result<Vec<ProfileEntry>, String> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > MAX_NAME_CHARS
        || trimmed.chars().any(char::is_control)
    {
        return Err("PROFILE_NAME_INVALID".into());
    }
    if entries.is_empty() || entries.len() > MAX_ENTRIES {
        return Err("PROFILE_ENTRY_COUNT_INVALID".into());
    }
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for entry in entries {
        app_metadata::safe_relative(&entry.slot_ref)
            .map_err(|_| "PROFILE_ENTRY_INVALID".to_string())?;
        let slot = entry.slot_ref.replace('/', "\\");
        let slot_lower = slot.to_ascii_lowercase();
        if !slot_lower.ends_with(".pak")
            || !slot_lower.starts_with(PAKS_PREFIX)
            || !matches!(entry.technology.as_str(), "manual-pak" | "logic-mod")
            || !matches!(entry.desired.as_str(), "enabled" | "disabled")
        {
            return Err("PROFILE_ENTRY_INVALID".into());
        }
        if !seen.insert(slot_lower) {
            return Err("PROFILE_ENTRY_DUPLICATE".into());
        }
        normalized.push(ProfileEntry {
            slot_ref: slot,
            technology: entry.technology.clone(),
            desired: entry.desired.clone(),
        });
    }
    normalized.sort_by_key(|entry| entry.slot_ref.to_ascii_lowercase());
    Ok(normalized)
}

fn profile_id(candidate_root: &str, name: &str, entries: &[ProfileEntry], created: u64) -> String {
    let canonical = serde_json::json!({
        "version": RECORD_VERSION,
        "candidateRoot": candidate_root,
        "name": name,
        "entries": entries,
        "createdAtUnix": created,
    });
    format!(
        "profile-{}",
        &app_metadata::sha256_hex(canonical.to_string().as_bytes())[..24]
    )
}

fn active_profiles(directory: Option<&Path>) -> Result<Vec<ProfileRecord>, String> {
    let Some(directory) = directory else {
        return Ok(Vec::new());
    };
    let mut records = Vec::new();
    let mut deleted = HashSet::new();
    for name in app_metadata::list_records(directory)? {
        let bytes = app_metadata::read_record(&directory.join(&name))?;
        if let Some(id) = name.strip_suffix(".deleted.json") {
            let tombstone: Tombstone =
                serde_json::from_slice(&bytes).map_err(|_| "PROFILE_RECORD_CORRUPT".to_string())?;
            if tombstone.version != TOMBSTONE_VERSION || tombstone.profile_id != id {
                return Err("PROFILE_RECORD_CORRUPT".into());
            }
            deleted.insert(id.to_owned());
        } else if let Some(id) = name.strip_suffix(".json") {
            let record: ProfileRecord =
                serde_json::from_slice(&bytes).map_err(|_| "PROFILE_RECORD_CORRUPT".to_string())?;
            let valid = record.version == RECORD_VERSION
                && record.profile_id == id
                && validate_entries(&record.name, &record.entries).as_ref() == Ok(&record.entries)
                && profile_id(
                    &record.candidate_root,
                    &record.name,
                    &record.entries,
                    record.created_at_unix,
                ) == id;
            if !valid {
                return Err("PROFILE_RECORD_CORRUPT".into());
            }
            records.push(record);
        }
    }
    records.retain(|record| !deleted.contains(&record.profile_id));
    Ok(records)
}

struct CurrentSlot<'a> {
    item: &'a InventoryItem,
    disabled: bool,
}

/// Pure planner over a fresh inventory. `whole_mod_blocked` lists lowercase
/// slot refs that are anchors of registered bundles with companions.
fn build_plan(
    record: &ProfileRecord,
    inventory: &InventoryResult,
    scan_complete: bool,
    whole_mod_blocked: &HashSet<String>,
) -> ProfilePlan {
    let mut slots: BTreeMap<String, Vec<CurrentSlot<'_>>> = BTreeMap::new();
    for item in inventory.items.iter().filter(|item| {
        matches!(
            item.technology_candidate.as_str(),
            "manual-pak" | "logic-mod"
        ) && item.kind.to_ascii_lowercase() != "directory"
    }) {
        if let Some((slot, disabled)) = slot_of(&item.relative_path) {
            slots
                .entry(slot.to_ascii_lowercase())
                .or_default()
                .push(CurrentSlot { item, disabled });
        }
    }
    let mut blockers = Vec::new();
    if !scan_complete || !inventory.complete {
        blockers.push("INVENTORY_INCOMPLETE".to_owned());
    }
    let mut changes = Vec::new();
    let mut unchanged_count = 0;
    let mut listed = HashSet::new();
    for entry in &record.entries {
        let slot_lower = lower(&entry.slot_ref);
        listed.insert(slot_lower.clone());
        let current = slots.get(&slot_lower).map(Vec::as_slice).unwrap_or(&[]);
        let mut change = PlannedChange {
            slot_ref: entry.slot_ref.clone(),
            technology: entry.technology.clone(),
            item_id: None,
            current_state: "not-installed".into(),
            desired_state: entry.desired.clone(),
            operation: "NONE".into(),
            current_ref: None,
            result_ref: None,
            backup_target: None,
            blockers: Vec::new(),
            warnings: Vec::new(),
        };
        match current {
            [] => {
                change.operation = "UNSUPPORTED".into();
                change.blockers.push("NOT_INSTALLED".into());
            }
            [one] => {
                let state = if one.disabled { "disabled" } else { "enabled" };
                change.current_state = state.into();
                change.item_id = Some(one.item.id.clone());
                change.current_ref = Some(one.item.relative_path.clone());
                if one.item.technology_candidate != entry.technology {
                    change.blockers.push("TECHNOLOGY_MISMATCH".into());
                }
                if state == entry.desired && change.blockers.is_empty() {
                    unchanged_count += 1;
                    continue;
                }
                match operation_for(&entry.technology, &slot_lower, &entry.desired) {
                    Some(operation) => {
                        change.operation = operation.into();
                        change.result_ref = Some(if entry.desired == "enabled" {
                            entry.slot_ref.clone()
                        } else {
                            format!("{}.disabled", entry.slot_ref)
                        });
                        // Existing rename transactions back up the source
                        // before applying and verify the result.
                        change.backup_target = Some(one.item.relative_path.clone());
                    }
                    None => {
                        change.operation = "UNSUPPORTED".into();
                        change.blockers.push("UNSUPPORTED_LOCATION".into());
                    }
                }
                if whole_mod_blocked.contains(&slot_lower) {
                    change
                        .blockers
                        .push("WHOLE_MOD_COMPANION_UNSUPPORTED".into());
                }
                for relationship in inventory.relationships.iter().filter(|relationship| {
                    relationship.source_ref == one.item.id || relationship.target_ref == one.item.id
                }) {
                    if relationship.relation == "OVERLAP_CANDIDATE" {
                        change
                            .warnings
                            .push(format!("CONFLICT_CANDIDATE_UNRESOLVED:{}", relationship.id));
                    } else if relationship.relation == "REQUIRES"
                        && relationship.target_ref == one.item.id
                        && entry.desired == "disabled"
                    {
                        change
                            .warnings
                            .push(format!("REQUIRED_BY:{}", relationship.source_ref));
                    }
                }
            }
            _ => {
                change.current_state = "collision".into();
                change.operation = "UNSUPPORTED".into();
                change.blockers.push("STATE_COLLISION".into());
            }
        }
        if !change.blockers.is_empty() {
            change.operation = "UNSUPPORTED".into();
            change.result_ref = None;
            change.backup_target = None;
        }
        changes.push(change);
    }
    let unlisted_refs = slots
        .iter()
        .filter(|(slot, _)| !listed.contains(*slot))
        .flat_map(|(_, current)| current.iter().map(|value| value.item.relative_path.clone()))
        .collect::<Vec<_>>();
    let mut handoff = Handoff {
        manual_pak_batch_enable: Vec::new(),
        manual_pak_batch_disable: Vec::new(),
        logic_mod_toggles: Vec::new(),
    };
    let mut backup_targets = Vec::new();
    for change in changes.iter().filter(|change| change.blockers.is_empty()) {
        let Some(item_id) = change.item_id.clone() else {
            continue;
        };
        if let Some(target) = &change.backup_target {
            backup_targets.push(target.clone());
        }
        match change.operation.as_str() {
            "MANUAL_PAK_ENABLE" => handoff.manual_pak_batch_enable.push(item_id),
            "MANUAL_PAK_DISABLE" => handoff.manual_pak_batch_disable.push(item_id),
            "LOGIC_MOD_PAK_ENABLE" | "LOGIC_MOD_PAK_DISABLE" => {
                handoff.logic_mod_toggles.push(item_id)
            }
            _ => {}
        }
    }
    let diagnostics = DiagnosticsSummary {
        dependency_observed: inventory
            .relationships
            .iter()
            .filter(|r| r.relation == "REQUIRES" && r.status == "observed")
            .count(),
        missing_prerequisites: inventory
            .relationships
            .iter()
            .filter(|r| r.relation == "REQUIRES" && r.status == "missing")
            .map(|r| format!("{} -> {}", r.source_ref, r.target_ref))
            .collect(),
        conflict_candidates: inventory
            .relationships
            .iter()
            .filter(|r| r.relation == "OVERLAP_CANDIDATE")
            .map(|r| r.id.clone())
            .collect(),
        unresolved_relations: inventory
            .relationships
            .iter()
            .filter(|r| r.status == "unresolved" && r.relation != "OVERLAP_CANDIDATE")
            .map(|r| r.id.clone())
            .collect(),
    };
    if !blockers.is_empty() {
        // A plan with a global blocker hands nothing to the operation UI.
        handoff = Handoff {
            manual_pak_batch_enable: Vec::new(),
            manual_pak_batch_disable: Vec::new(),
            logic_mod_toggles: Vec::new(),
        };
        backup_targets.clear();
    }
    let actionable = changes.iter().any(|change| change.blockers.is_empty());
    let status = if !blockers.is_empty() {
        "BLOCKED"
    } else if actionable {
        "READY_FOR_PREVIEW"
    } else if changes.is_empty() {
        "NO_CHANGES"
    } else {
        "BLOCKED"
    };
    ProfilePlan {
        status: status.into(),
        profile_id: record.profile_id.clone(),
        profile_name: record.name.clone(),
        blockers,
        changes,
        unchanged_count,
        unlisted_refs,
        backup_targets,
        diagnostics,
        load_order: LoadOrderPlan {
            current_order: "NOT_OBSERVED",
            mutation: "UNSUPPORTED_IN_1_0",
            recommendation: "HARD_CONSTRAINTS_ONLY",
        },
        handoff,
        apply_authority: "NONE_USE_EXISTING_PREVIEW_AND_APPROVAL",
    }
}

impl ProfilePlan {
    /// Add a global blocker after planning; removes every hand-off.
    fn block(&mut self, code: String) {
        self.blockers.push(code);
        self.status = "BLOCKED".into();
        self.handoff = Handoff {
            manual_pak_batch_enable: Vec::new(),
            manual_pak_batch_disable: Vec::new(),
            logic_mod_toggles: Vec::new(),
        };
        self.backup_targets.clear();
    }
}

fn validated_root(candidate_root: &str) -> Result<crate::ScanResult, String> {
    scan_steam_client(ScanRequest {
        candidate_root: candidate_root.to_owned(),
    })
}

#[tauri::command(rename = "list_profiles")]
pub(crate) fn list_profiles_command<R: Runtime>(
    app: AppHandle<R>,
    request: ProfileRootRequest,
) -> Result<ProfileListResponse, String> {
    let directory = app_metadata::metadata_subdirectory(&app, PROFILE_DIRECTORY, false)?;
    Ok(match active_profiles(directory.as_deref()) {
        Ok(records) => ProfileListResponse {
            status: "OK".into(),
            blockers: Vec::new(),
            profiles: records
                .into_iter()
                .filter(|record| {
                    record
                        .candidate_root
                        .eq_ignore_ascii_case(&request.candidate_root)
                })
                .map(|record| ProfileSummary {
                    profile_id: record.profile_id,
                    name: record.name,
                    entry_count: record.entries.len(),
                    created_at_unix: record.created_at_unix,
                })
                .collect(),
        },
        Err(code) => ProfileListResponse {
            status: "BLOCKED".into(),
            blockers: vec![code],
            profiles: Vec::new(),
        },
    })
}

fn save_into(directory: &Path, request: &SaveProfileRequest, created: u64) -> ProfileWriteResponse {
    let blocked = |code: String| ProfileWriteResponse {
        status: "BLOCKED".into(),
        profile_id: None,
        blockers: vec![code],
    };
    let entries = match validate_entries(&request.name, &request.entries) {
        Ok(entries) => entries,
        Err(code) => return blocked(code),
    };
    let name = request.name.trim().to_owned();
    let id = profile_id(&request.candidate_root, &name, &entries, created);
    let record = ProfileRecord {
        version: RECORD_VERSION.into(),
        profile_id: id.clone(),
        name,
        candidate_root: request.candidate_root.clone(),
        entries,
        created_at_unix: created,
    };
    let result = serde_json::to_vec_pretty(&record)
        .map_err(|_| "METADATA_RECORD_INVALID".to_string())
        .and_then(|bytes| app_metadata::write_new_record(directory, &format!("{id}.json"), &bytes));
    match result {
        Ok(()) => ProfileWriteResponse {
            status: "SAVED".into(),
            profile_id: Some(id),
            blockers: Vec::new(),
        },
        Err(code) => blocked(code),
    }
}

/// Saving writes only a PalGuard metadata record; it changes no MOD file.
#[tauri::command(rename = "save_profile")]
pub(crate) fn save_profile_command<R: Runtime>(
    app: AppHandle<R>,
    request: SaveProfileRequest,
) -> Result<ProfileWriteResponse, String> {
    validated_root(&request.candidate_root)?;
    let directory = app_metadata::metadata_subdirectory(&app, PROFILE_DIRECTORY, true)?
        .ok_or_else(|| "METADATA_STATE_UNSAFE".to_string())?;
    active_profiles(Some(&directory))?;
    Ok(save_into(&directory, &request, app_metadata::unix_now()))
}

fn delete_from(
    directory: &Path,
    records: &[ProfileRecord],
    request: &ProfileRequest,
) -> ProfileWriteResponse {
    if !records.iter().any(|record| {
        record.profile_id == request.profile_id
            && record
                .candidate_root
                .eq_ignore_ascii_case(&request.candidate_root)
    }) {
        return ProfileWriteResponse {
            status: "BLOCKED".into(),
            profile_id: None,
            blockers: vec!["PROFILE_NOT_FOUND".into()],
        };
    }
    let tombstone = Tombstone {
        version: TOMBSTONE_VERSION.into(),
        profile_id: request.profile_id.clone(),
        deleted_at_unix: app_metadata::unix_now(),
    };
    let result = serde_json::to_vec_pretty(&tombstone)
        .map_err(|_| "METADATA_RECORD_INVALID".to_string())
        .and_then(|bytes| {
            app_metadata::write_new_record(
                directory,
                &format!("{}.deleted.json", request.profile_id),
                &bytes,
            )
        });
    match result {
        Ok(()) => ProfileWriteResponse {
            status: "DELETED".into(),
            profile_id: Some(request.profile_id.clone()),
            blockers: Vec::new(),
        },
        Err(code) => ProfileWriteResponse {
            status: "BLOCKED".into(),
            profile_id: None,
            blockers: vec![code],
        },
    }
}

#[tauri::command(rename = "delete_profile")]
pub(crate) fn delete_profile_command<R: Runtime>(
    app: AppHandle<R>,
    request: ProfileRequest,
) -> Result<ProfileWriteResponse, String> {
    let Some(directory) = app_metadata::metadata_subdirectory(&app, PROFILE_DIRECTORY, false)?
    else {
        return Ok(ProfileWriteResponse {
            status: "BLOCKED".into(),
            profile_id: None,
            blockers: vec!["PROFILE_NOT_FOUND".into()],
        });
    };
    let records = active_profiles(Some(&directory))?;
    Ok(delete_from(&directory, &records, &request))
}

#[tauri::command(rename = "plan_profile")]
pub(crate) fn plan_profile_command<R: Runtime>(
    app: AppHandle<R>,
    request: ProfileRequest,
) -> Result<ProfilePlan, String> {
    let scan = validated_root(&request.candidate_root)?;
    let directory = app_metadata::metadata_subdirectory(&app, PROFILE_DIRECTORY, false)?;
    let record = active_profiles(directory.as_deref())?
        .into_iter()
        .find(|record| {
            record.profile_id == request.profile_id
                && record
                    .candidate_root
                    .eq_ignore_ascii_case(&request.candidate_root)
        })
        .ok_or_else(|| "PROFILE_NOT_FOUND".to_string())?;
    // Corrupt or unreadable Whole-MOD state must not look like "no bundles":
    // it blocks the whole plan instead of silently allowing PAK changes.
    let bundle_state = whole_mod::bundle_views(&app, &request.candidate_root).map(|views| {
        views
            .into_iter()
            .filter(|bundle| bundle.has_companions())
            .flat_map(|bundle| bundle.member_paths())
            .filter_map(|path| slot_of(&path).map(|(slot, _)| slot.to_ascii_lowercase()))
            .collect::<HashSet<_>>()
    });
    let (blocked, bundle_error) = match bundle_state {
        Ok(blocked) => (blocked, None),
        Err(code) => (HashSet::new(), Some(code)),
    };
    let mut plan = build_plan(&record, &scan.inventory, scan.complete, &blocked);
    if let Some(code) = bundle_error {
        plan.block(format!("WHOLE_MOD_STATE_UNAVAILABLE:{code}"));
    }
    Ok(plan)
}

// ---------------------------------------------------------------------------
// Profile Compare (read-only). Current state and saved profiles share one
// comparison vocabulary; nothing here starts or authorizes a mutation.

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct CompareProfilesRequest {
    candidate_root: String,
    /// `None` compares the current (freshly scanned) state.
    #[serde(default)]
    left_profile_id: Option<String>,
    right_profile_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ComparisonRow {
    slot_ref: String,
    left_state: String,
    right_state: String,
    left_technology: Option<String>,
    right_technology: Option<String>,
    /// `UNCHANGED`, `DESIRED_STATE_DIFFERS`, `ONLY_IN_LEFT`, `ONLY_IN_RIGHT`, `BLOCKED`.
    classification: &'static str,
    installed: bool,
    conflict_candidates: Vec<String>,
    blockers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProfileComparison {
    status: String,
    blockers: Vec<String>,
    left_kind: &'static str,
    left_name: String,
    right_name: String,
    rows: Vec<ComparisonRow>,
    mutation_authority: &'static str,
}

struct SideEntry {
    display: String,
    technology: String,
    state: String,
}

fn current_side(inventory: &InventoryResult) -> BTreeMap<String, SideEntry> {
    let mut side: BTreeMap<String, SideEntry> = BTreeMap::new();
    for item in inventory.items.iter().filter(|item| {
        matches!(item.technology_candidate.as_str(), "manual-pak" | "logic-mod")
            && item.kind.to_ascii_lowercase() != "directory"
    }) {
        if let Some((slot, disabled)) = slot_of(&item.relative_path) {
            let state = if disabled { "disabled" } else { "enabled" };
            side.entry(slot.to_ascii_lowercase())
                .and_modify(|entry| entry.state = "collision".into())
                .or_insert(SideEntry {
                    display: slot,
                    technology: item.technology_candidate.clone(),
                    state: state.into(),
                });
        }
    }
    side
}

fn profile_side(record: &ProfileRecord) -> BTreeMap<String, SideEntry> {
    record
        .entries
        .iter()
        .map(|entry| {
            (
                lower(&entry.slot_ref),
                SideEntry {
                    display: entry.slot_ref.clone(),
                    technology: entry.technology.clone(),
                    state: entry.desired.clone(),
                },
            )
        })
        .collect()
}

fn compare_sides(
    left: &BTreeMap<String, SideEntry>,
    right: &BTreeMap<String, SideEntry>,
    inventory: &InventoryResult,
    left_is_current: bool,
) -> Vec<ComparisonRow> {
    let current = current_side(inventory);
    let mut keys = left.keys().chain(right.keys()).cloned().collect::<Vec<_>>();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .map(|key| {
            let (l, r) = (left.get(&key), right.get(&key));
            let absent = |is_current: bool| {
                if is_current {
                    "not-installed"
                } else {
                    "not-listed"
                }
            };
            let mut blockers = Vec::new();
            if l.is_some_and(|e| e.state == "collision") || r.is_some_and(|e| e.state == "collision")
            {
                blockers.push("STATE_COLLISION".to_owned());
            }
            if let (Some(l), Some(r)) = (l, r) {
                if l.technology != r.technology {
                    blockers.push("TECHNOLOGY_MISMATCH".to_owned());
                }
            }
            let classification = match (l, r) {
                _ if !blockers.is_empty() => "BLOCKED",
                (Some(l), Some(r)) if l.state == r.state => "UNCHANGED",
                (Some(_), Some(_)) => "DESIRED_STATE_DIFFERS",
                (Some(_), None) => "ONLY_IN_LEFT",
                _ => "ONLY_IN_RIGHT",
            };
            let slot_items = inventory
                .items
                .iter()
                .filter(|item| {
                    slot_of(&item.relative_path)
                        .is_some_and(|(slot, _)| slot.to_ascii_lowercase() == key)
                })
                .map(|item| item.id.as_str())
                .collect::<HashSet<_>>();
            let conflict_candidates = inventory
                .relationships
                .iter()
                .filter(|relationship| {
                    (relationship.relation == "OVERLAP_CANDIDATE"
                        || relationship.status != "observed")
                        && (slot_items.contains(relationship.source_ref.as_str())
                            || slot_items.contains(relationship.target_ref.as_str()))
                })
                .map(|relationship| relationship.id.clone())
                .collect();
            ComparisonRow {
                slot_ref: r.or(l).map(|e| e.display.clone()).unwrap_or(key.clone()),
                left_state: l
                    .map(|e| e.state.clone())
                    .unwrap_or_else(|| absent(left_is_current).into()),
                right_state: r
                    .map(|e| e.state.clone())
                    .unwrap_or_else(|| absent(false).into()),
                left_technology: l.map(|e| e.technology.clone()),
                right_technology: r.map(|e| e.technology.clone()),
                classification,
                installed: current.contains_key(&key),
                conflict_candidates,
                blockers,
            }
        })
        .collect()
}

#[tauri::command(rename = "compare_profiles")]
pub(crate) fn compare_profiles_command<R: Runtime>(
    app: AppHandle<R>,
    request: CompareProfilesRequest,
) -> Result<ProfileComparison, String> {
    let scan = validated_root(&request.candidate_root)?;
    let directory = app_metadata::metadata_subdirectory(&app, PROFILE_DIRECTORY, false)?;
    let records = active_profiles(directory.as_deref())?;
    let find = |id: &str| {
        records
            .iter()
            .find(|record| {
                record.profile_id == id
                    && record
                        .candidate_root
                        .eq_ignore_ascii_case(&request.candidate_root)
            })
            .ok_or_else(|| "PROFILE_NOT_FOUND".to_string())
    };
    let right = find(&request.right_profile_id)?;
    let (left_side, left_kind, left_name) = match &request.left_profile_id {
        None => (current_side(&scan.inventory), "current", "現在の状態".to_owned()),
        Some(id) => {
            let left = find(id)?;
            (profile_side(left), "profile", left.name.clone())
        }
    };
    let rows = compare_sides(
        &left_side,
        &profile_side(right),
        &scan.inventory,
        left_kind == "current",
    );
    let complete = scan.complete && scan.inventory.complete;
    Ok(ProfileComparison {
        status: if complete { "COMPARED" } else { "INCOMPLETE" }.into(),
        blockers: if complete {
            Vec::new()
        } else {
            vec!["INVENTORY_INCOMPLETE".into()]
        },
        left_kind,
        left_name,
        right_name: right.name.clone(),
        rows,
        mutation_authority: "NONE_READ_ONLY",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::RelationshipEvidence;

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

    fn inventory(
        items: Vec<InventoryItem>,
        relationships: Vec<RelationshipEvidence>,
    ) -> InventoryResult {
        InventoryResult {
            complete: true,
            items,
            diagnostics: vec![],
            detectors: vec![],
            relationships,
        }
    }

    fn entry(slot: &str, technology: &str, desired: &str) -> ProfileEntry {
        ProfileEntry {
            slot_ref: slot.into(),
            technology: technology.into(),
            desired: desired.into(),
        }
    }

    fn record(entries: Vec<ProfileEntry>) -> ProfileRecord {
        ProfileRecord {
            version: RECORD_VERSION.into(),
            profile_id: "profile-x".into(),
            name: "Test".into(),
            candidate_root: "C:\\Palworld".into(),
            entries,
            created_at_unix: 1,
        }
    }

    #[test]
    fn comparison_uses_one_vocabulary_for_current_and_profiles() {
        let inv = inventory(
            vec![
                item("manual-pak", "Pal\\Content\\Paks\\A_P.pak"),
                item("manual-pak", "Pal\\Content\\Paks\\B_P.pak.disabled"),
                item("manual-pak", "Pal\\Content\\Paks\\C_P.pak"),
                item("manual-pak", "Pal\\Content\\Paks\\C_P.pak.disabled"),
                item("manual-pak", "Pal\\Content\\Paks\\U_P.pak"),
            ],
            vec![],
        );
        let profile = record(vec![
            entry("Pal\\Content\\Paks\\A_P.pak", "manual-pak", "enabled"),
            entry("Pal\\Content\\Paks\\B_P.pak", "manual-pak", "enabled"),
            entry("Pal\\Content\\Paks\\C_P.pak", "manual-pak", "enabled"),
            entry("Pal\\Content\\Paks\\M_P.pak", "manual-pak", "disabled"),
        ]);
        let rows = compare_sides(&current_side(&inv), &profile_side(&profile), &inv, true);
        let class = |slot: &str| {
            rows.iter()
                .find(|row| row.slot_ref.eq_ignore_ascii_case(slot))
                .map(|row| (row.classification, row.left_state.clone()))
                .unwrap()
        };
        assert_eq!(class("Pal\\Content\\Paks\\A_P.pak").0, "UNCHANGED");
        assert_eq!(class("Pal\\Content\\Paks\\B_P.pak").0, "DESIRED_STATE_DIFFERS");
        assert_eq!(class("Pal\\Content\\Paks\\C_P.pak").0, "BLOCKED");
        assert_eq!(
            class("Pal\\Content\\Paks\\M_P.pak"),
            ("ONLY_IN_RIGHT", "not-installed".to_owned())
        );
        assert_eq!(class("Pal\\Content\\Paks\\U_P.pak").0, "ONLY_IN_LEFT");
        // Profile <-> profile uses the same classifications.
        let other = record(vec![entry("Pal\\Content\\Paks\\A_P.pak", "manual-pak", "disabled")]);
        let rows = compare_sides(&profile_side(&other), &profile_side(&profile), &inv, false);
        assert_eq!(rows[0].classification, "DESIRED_STATE_DIFFERS");
        assert!(rows.iter().any(|row| row.classification == "ONLY_IN_RIGHT"
            && row.left_state == "not-listed"
            && !row.installed));
    }

    #[test]
    fn difference_maps_to_existing_operations_with_backup_targets() {
        let inv = inventory(
            vec![
                item("manual-pak", "Pal\\Content\\Paks\\A_P.pak"),
                item("manual-pak", "Pal\\Content\\Paks\\B_P.pak.disabled"),
                item("logic-mod", "Pal\\Content\\Paks\\LogicMods\\L.pak"),
                item("manual-pak", "Pal\\Content\\Paks\\Other_P.pak"),
            ],
            vec![],
        );
        let plan = build_plan(
            &record(vec![
                entry("Pal\\Content\\Paks\\A_P.pak", "manual-pak", "disabled"),
                entry("Pal\\Content\\Paks\\B_P.pak", "manual-pak", "enabled"),
                entry(
                    "Pal\\Content\\Paks\\LogicMods\\L.pak",
                    "logic-mod",
                    "disabled",
                ),
                entry("Pal\\Content\\Paks\\Gone_P.pak", "manual-pak", "enabled"),
            ]),
            &inv,
            true,
            &HashSet::new(),
        );
        assert_eq!(plan.status, "READY_FOR_PREVIEW");
        let ops = plan
            .changes
            .iter()
            .map(|c| c.operation.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            ops,
            vec![
                "MANUAL_PAK_DISABLE",
                "MANUAL_PAK_ENABLE",
                "LOGIC_MOD_PAK_DISABLE",
                "UNSUPPORTED"
            ]
        );
        assert_eq!(plan.changes[3].blockers, vec!["NOT_INSTALLED".to_string()]);
        assert_eq!(plan.backup_targets.len(), 3);
        assert_eq!(plan.handoff.manual_pak_batch_disable.len(), 1);
        assert_eq!(plan.handoff.manual_pak_batch_enable.len(), 1);
        assert_eq!(plan.handoff.logic_mod_toggles.len(), 1);
        assert_eq!(
            plan.unlisted_refs,
            vec!["Pal\\Content\\Paks\\Other_P.pak".to_string()]
        );
        assert_eq!(plan.load_order.mutation, "UNSUPPORTED_IN_1_0");
        assert_eq!(
            plan.apply_authority,
            "NONE_USE_EXISTING_PREVIEW_AND_APPROVAL"
        );
    }

    #[test]
    fn collisions_protected_locations_bundles_and_incomplete_scans_fail_closed() {
        let collision = item("manual-pak", "Pal\\Content\\Paks\\C_P.pak");
        let collision_disabled = item("manual-pak", "Pal\\Content\\Paks\\C_P.pak.disabled");
        let relationship = RelationshipEvidence {
            id: "overlap:c".into(),
            relation: "OVERLAP_CANDIDATE".into(),
            source_ref: collision.id.clone(),
            target_ref: collision_disabled.id.clone(),
            status: "unresolved".into(),
            evidence_summary: "x".into(),
            diagnostics: vec![],
        };
        let inv = inventory(
            vec![
                collision,
                collision_disabled,
                item("manual-pak", "Pal\\Content\\Paks\\Pal-Windows.pak"),
                item("manual-pak", "Pal\\Content\\Paks\\~mods\\Deep_P.pak"),
                item("logic-mod", "Pal\\Content\\Paks\\LogicMods\\Bundle.pak"),
            ],
            vec![relationship],
        );
        let mut bundles = HashSet::new();
        bundles.insert("pal\\content\\paks\\logicmods\\bundle.pak".to_owned());
        let plan = build_plan(
            &record(vec![
                entry("Pal\\Content\\Paks\\C_P.pak", "manual-pak", "disabled"),
                entry(
                    "Pal\\Content\\Paks\\Pal-Windows.pak",
                    "manual-pak",
                    "disabled",
                ),
                entry(
                    "Pal\\Content\\Paks\\~mods\\Deep_P.pak",
                    "manual-pak",
                    "disabled",
                ),
                entry(
                    "Pal\\Content\\Paks\\LogicMods\\Bundle.pak",
                    "logic-mod",
                    "disabled",
                ),
            ]),
            &inv,
            true,
            &bundles,
        );
        let blockers = plan
            .changes
            .iter()
            .map(|c| c.blockers.clone())
            .collect::<Vec<_>>();
        assert_eq!(blockers[0], vec!["STATE_COLLISION".to_string()]);
        assert_eq!(blockers[1], vec!["UNSUPPORTED_LOCATION".to_string()]);
        assert_eq!(blockers[2], vec!["UNSUPPORTED_LOCATION".to_string()]);
        assert_eq!(
            blockers[3],
            vec!["WHOLE_MOD_COMPANION_UNSUPPORTED".to_string()]
        );
        assert_eq!(plan.status, "BLOCKED");
        assert!(plan.backup_targets.is_empty());
        assert_eq!(
            plan.diagnostics.conflict_candidates,
            vec!["overlap:c".to_string()]
        );

        let incomplete = build_plan(
            &record(vec![entry(
                "Pal\\Content\\Paks\\X.pak",
                "manual-pak",
                "enabled",
            )]),
            &inv,
            false,
            &HashSet::new(),
        );
        assert!(incomplete
            .blockers
            .contains(&"INVENTORY_INCOMPLETE".to_owned()));
        let inv_ok = inventory(
            vec![item("manual-pak", "Pal\\Content\\Paks\\A_P.pak")],
            vec![],
        );
        let stale_scan = build_plan(
            &record(vec![entry(
                "Pal\\Content\\Paks\\A_P.pak",
                "manual-pak",
                "disabled",
            )]),
            &inv_ok,
            false,
            &HashSet::new(),
        );
        assert_eq!(stale_scan.status, "BLOCKED");
        assert!(stale_scan.handoff.manual_pak_batch_disable.is_empty());
        assert!(stale_scan.backup_targets.is_empty());
        let mut unavailable = build_plan(
            &record(vec![entry(
                "Pal\\Content\\Paks\\A_P.pak",
                "manual-pak",
                "disabled",
            )]),
            &inv_ok,
            true,
            &HashSet::new(),
        );
        assert_eq!(unavailable.handoff.manual_pak_batch_disable.len(), 1);
        unavailable.block("WHOLE_MOD_STATE_UNAVAILABLE:BUNDLE_RECORD_CORRUPT".into());
        assert_eq!(unavailable.status, "BLOCKED");
        assert!(unavailable.handoff.manual_pak_batch_disable.is_empty());
        assert!(unavailable.backup_targets.is_empty());
    }

    #[test]
    fn matching_state_is_no_change() {
        let inv = inventory(
            vec![item("manual-pak", "Pal\\Content\\Paks\\A_P.pak")],
            vec![],
        );
        let plan = build_plan(
            &record(vec![entry(
                "Pal\\Content\\Paks\\A_P.pak",
                "manual-pak",
                "enabled",
            )]),
            &inv,
            true,
            &HashSet::new(),
        );
        assert_eq!(plan.status, "NO_CHANGES");
        assert_eq!(plan.unchanged_count, 1);
    }

    #[test]
    fn entries_are_validated_and_records_are_tamper_evident() {
        assert!(validate_entries(
            "",
            &[entry("Pal\\Content\\Paks\\A.pak", "manual-pak", "enabled")]
        )
        .is_err());
        for bad in [
            entry("..\\A.pak", "manual-pak", "enabled"),
            entry(
                "Pal\\Content\\Paks\\A.pak.disabled",
                "manual-pak",
                "enabled",
            ),
            entry("Pal\\Binaries\\Win64\\x.pak", "manual-pak", "enabled"),
            entry("Pal\\Content\\Paks\\A.pak", "lua", "enabled"),
            entry("Pal\\Content\\Paks\\A.pak", "manual-pak", "maybe"),
        ] {
            assert!(validate_entries("n", &[bad]).is_err());
        }
        assert_eq!(
            validate_entries(
                "n",
                &[
                    entry("Pal\\Content\\Paks\\A.pak", "manual-pak", "enabled"),
                    entry("pal\\content\\paks\\a.pak", "manual-pak", "disabled")
                ]
            )
            .unwrap_err(),
            "PROFILE_ENTRY_DUPLICATE"
        );

        let dir = std::env::temp_dir().join(format!(
            "palguard-profile-{}-{}",
            std::process::id(),
            app_metadata::unix_now()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let request = SaveProfileRequest {
            candidate_root: "C:\\Palworld".into(),
            name: " 通常プレイ ".into(),
            entries: vec![entry("Pal\\Content\\Paks\\A.pak", "manual-pak", "enabled")],
        };
        let saved = save_into(&dir, &request, 7);
        assert_eq!(saved.status, "SAVED");
        let records = active_profiles(Some(&dir)).unwrap();
        assert_eq!(records[0].name, "通常プレイ");
        let delete = ProfileRequest {
            candidate_root: "C:\\Palworld".into(),
            profile_id: records[0].profile_id.clone(),
        };
        let path = dir.join(format!("{}.json", records[0].profile_id));
        let tampered = std::fs::read_to_string(&path)
            .unwrap()
            .replace("\"enabled\"", "\"disabled\"");
        std::fs::remove_file(&path).unwrap();
        std::fs::write(&path, tampered).unwrap();
        assert_eq!(
            active_profiles(Some(&dir)).unwrap_err(),
            "PROFILE_RECORD_CORRUPT"
        );
        std::fs::remove_file(&path).unwrap();
        let _ = save_into(&dir, &request, 7);
        assert_eq!(
            delete_from(&dir, &active_profiles(Some(&dir)).unwrap(), &delete).status,
            "DELETED"
        );
        assert!(active_profiles(Some(&dir)).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
