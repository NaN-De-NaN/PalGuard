//! Macro Phase 1/2: user-declared Whole-MOD bundle management.
//!
//! Observation -> candidate (PM-38) -> explicit adoption preview -> approval
//! bound registration -> durable PalGuard-owned provenance -> revalidation.
//!
//! Registration records *user-declared* exact membership. It never proves that
//! the components are the same MOD, never grants companion mutation authority,
//! and never writes to the Palworld installation. Records live only in the
//! PalGuard app-data metadata directory.

use crate::app_metadata::{self, fingerprint};
use crate::inventory::InventoryResult;
use crate::logic_mod_bundle::{self, BundleComponent, WholeModPlan};
use crate::{scan_steam_client, ScanRequest};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::{AppHandle, Runtime, State};

const BUNDLE_DIRECTORY: &str = "whole-mod-bundles-v1";
const RECORD_VERSION: &str = "palguard-whole-mod-bundle-v1";
const TOMBSTONE_VERSION: &str = "palguard-whole-mod-unregister-v1";
const MAX_COMPANIONS: usize = 8;
const MANAGED: &str = "PALGUARD_MANAGED_EXACT_PROVENANCE";
const LOGIC_MODS_PREFIX: &str = "pal\\content\\paks\\logicmods\\";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ComponentFingerprint {
    pub(crate) role: String,
    pub(crate) relative_path: String,
    pub(crate) byte_size: u64,
    pub(crate) sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct BundleRecord {
    version: String,
    bundle_id: String,
    candidate_root: String,
    root_identity: String,
    anchor: ComponentFingerprint,
    companions: Vec<ComponentFingerprint>,
    registered_at_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Tombstone {
    version: String,
    bundle_id: String,
    unregistered_at_unix: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct RegistrationRequest {
    candidate_root: String,
    anchor_item_id: String,
    companion_item_ids: Vec<String>,
    #[serde(default)]
    approval_digest: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct BundleListRequest {
    candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct UnregisterRequest {
    candidate_root: String,
    bundle_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegistrationPreview {
    status: String,
    blockers: Vec<String>,
    anchor: Option<ComponentFingerprint>,
    companions: Vec<ComponentFingerprint>,
    membership: &'static str,
    companion_mutation_authority: &'static str,
    approval_digest: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegistrationResult {
    status: String,
    bundle_id: Option<String>,
    blockers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OperationAvailability {
    operation: &'static str,
    availability: &'static str,
    reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BundleView {
    bundle_id: String,
    status: String,
    reasons: Vec<String>,
    anchor: ComponentFingerprint,
    current_anchor_path: Option<String>,
    anchor_state: String,
    companions: Vec<ComponentFingerprint>,
    membership: &'static str,
    companion_mutation_authority: &'static str,
    operations: Vec<OperationAvailability>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BundleList {
    status: String,
    blockers: Vec<String>,
    bundles: Vec<BundleView>,
}

fn role_for(component: &BundleComponent) -> &'static str {
    match component.component_kind.as_str() {
        "logic-mod" => "logic-mod-pak",
        "lua" => "lua",
        _ => "native",
    }
}

fn toggled_counterpart(path: &str) -> Option<String> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".pak.disabled") {
        Some(path[..path.len() - ".disabled".len()].to_owned())
    } else if lower.ends_with(".pak") {
        Some(format!("{path}.disabled"))
    } else {
        None
    }
}

fn anchor_managed_by_key(managed_refs: &[String], anchor_path: &str) -> bool {
    let key = logic_mod_bundle::logical_key(anchor_path);
    key.is_some()
        && managed_refs.iter().any(|reference| {
            reference
                .replace('/', "\\")
                .to_ascii_lowercase()
                .starts_with(LOGIC_MODS_PREFIX)
                && logic_mod_bundle::logical_key(reference) == key
        })
}

/// Pure selection check over the fresh PM-38 plan. Returns blockers and the
/// exact selected components (anchor first) in a deterministic order.
fn select_components(
    plan: &WholeModPlan,
    companion_ids: &[String],
) -> (Vec<String>, Vec<BundleComponent>) {
    let mut blockers = Vec::new();
    let Some(anchor) = plan.anchor.clone() else {
        return (
            vec!["ANCHOR_NOT_FOUND_OR_NOT_DIRECT_CHILD".into()],
            Vec::new(),
        );
    };
    if anchor.managed_authority != MANAGED {
        blockers.push("PAK_MANAGED_PROVENANCE_NOT_FOUND".into());
    }
    for carried in [
        "PROVENANCE_DISCOVERY_BLOCKED",
        "INCOMPLETE_COMPANION_EVIDENCE",
        "AMBIGUOUS_UE4SS_ROOT",
        "AMBIGUOUS_COMPANION_CANDIDATE",
    ] {
        if plan
            .unresolved_reasons
            .iter()
            .any(|reason| reason == carried)
        {
            blockers.push(carried.into());
        }
    }
    if companion_ids.len() > MAX_COMPANIONS {
        blockers.push("TOO_MANY_COMPANIONS".into());
    }
    let mut selected = vec![anchor];
    let mut seen = std::collections::HashSet::new();
    for id in companion_ids {
        if !seen.insert(id.as_str()) {
            blockers.push("DUPLICATE_COMPANION_SELECTION".into());
            continue;
        }
        match plan
            .lua_candidates
            .iter()
            .chain(plan.native_candidates.iter())
            .find(|candidate| &candidate.component.item_id == id)
        {
            Some(candidate) => selected.push(candidate.component.clone()),
            None => blockers.push("COMPANION_NOT_A_CANDIDATE".into()),
        }
    }
    selected[1..].sort_by(|a, b| {
        a.relative_path
            .to_ascii_lowercase()
            .cmp(&b.relative_path.to_ascii_lowercase())
    });
    blockers.sort();
    blockers.dedup();
    (blockers, selected)
}

fn approval_digest(
    candidate_root: &str,
    root_identity: &str,
    anchor: &ComponentFingerprint,
    companions: &[ComponentFingerprint],
) -> String {
    let canonical = serde_json::json!({
        "version": RECORD_VERSION,
        "candidateRoot": candidate_root,
        "rootIdentity": root_identity,
        "anchor": anchor,
        "companions": companions,
    });
    app_metadata::sha256_hex(canonical.to_string().as_bytes())
}

fn active_records(directory: Option<&Path>) -> Result<Vec<BundleRecord>, String> {
    let Some(directory) = directory else {
        return Ok(Vec::new());
    };
    let mut records = Vec::new();
    let mut tombstones = std::collections::HashSet::new();
    for name in app_metadata::list_records(directory)? {
        let bytes = app_metadata::read_record(&directory.join(&name))?;
        if let Some(id) = name.strip_suffix(".unregistered.json") {
            let tombstone: Tombstone =
                serde_json::from_slice(&bytes).map_err(|_| "BUNDLE_RECORD_CORRUPT".to_string())?;
            if tombstone.version != TOMBSTONE_VERSION || tombstone.bundle_id != id {
                return Err("BUNDLE_RECORD_CORRUPT".into());
            }
            tombstones.insert(id.to_owned());
        } else if let Some(id) = name.strip_suffix(".json") {
            let record: BundleRecord =
                serde_json::from_slice(&bytes).map_err(|_| "BUNDLE_RECORD_CORRUPT".to_string())?;
            let expected = record_id(&record);
            if record.version != RECORD_VERSION || record.bundle_id != id || expected != id {
                return Err("BUNDLE_RECORD_CORRUPT".into());
            }
            records.push(record);
        }
    }
    if tombstones
        .iter()
        .any(|id| !records.iter().any(|record| &record.bundle_id == id))
    {
        return Err("BUNDLE_RECORD_CORRUPT".into());
    }
    records.retain(|record| !tombstones.contains(&record.bundle_id));
    Ok(records)
}

/// Record identity binds the exact approved set and the registration time, so
/// the same set can be registered again after an append-only unregister.
fn record_id(record: &BundleRecord) -> String {
    let digest = approval_digest(
        &record.candidate_root,
        &record.root_identity,
        &record.anchor,
        &record.companions,
    );
    let bound =
        app_metadata::sha256_hex(format!("{digest}:{}", record.registered_at_unix).as_bytes());
    format!("bundle-{}", &bound[..24])
}

fn same_root(record: &BundleRecord, candidate_root: &str, root_identity: &str) -> bool {
    record.candidate_root.eq_ignore_ascii_case(candidate_root)
        && record.root_identity == root_identity
}

/// Build the registration preview from fresh evidence. `fingerprint_of` is the
/// read-only file evidence source (injected for synthetic tests).
fn build_preview(
    plan: &WholeModPlan,
    request: &RegistrationRequest,
    root_identity: Option<&str>,
    existing: &[BundleRecord],
    fingerprint_of: &dyn Fn(&str) -> Result<(u64, String), String>,
) -> RegistrationPreview {
    let (mut blockers, selected) = select_components(plan, &request.companion_item_ids);
    let blocked = |blockers: Vec<String>| RegistrationPreview {
        status: "BLOCKED".into(),
        blockers,
        anchor: None,
        companions: Vec::new(),
        membership: "NOT_REGISTERED",
        companion_mutation_authority: "NOT_GRANTED",
        approval_digest: None,
    };
    let Some(root_identity) = root_identity else {
        blockers.push("ROOT_IDENTITY_UNVERIFIED".into());
        return blocked(blockers);
    };
    if selected.is_empty() {
        return blocked(blockers);
    }
    let mut fingerprints = Vec::new();
    for component in &selected {
        match fingerprint_of(&component.relative_path) {
            Ok((byte_size, sha256)) => fingerprints.push(ComponentFingerprint {
                role: role_for(component).into(),
                relative_path: component.relative_path.clone(),
                byte_size,
                sha256,
            }),
            Err(code) => blockers.push(format!("COMPONENT_EVIDENCE_UNAVAILABLE:{code}")),
        }
    }
    for record in existing
        .iter()
        .filter(|record| same_root(record, &request.candidate_root, root_identity))
    {
        let anchor_key = logic_mod_bundle::logical_key(&selected[0].relative_path);
        if logic_mod_bundle::logical_key(&record.anchor.relative_path) == anchor_key {
            blockers.push("ANCHOR_ALREADY_REGISTERED".into());
        }
        if selected[1..].iter().any(|component| {
            record.companions.iter().any(|member| {
                member
                    .relative_path
                    .eq_ignore_ascii_case(&component.relative_path)
            })
        }) {
            blockers.push("COMPANION_ALREADY_REGISTERED".into());
        }
    }
    blockers.sort();
    blockers.dedup();
    if !blockers.is_empty() || fingerprints.len() != selected.len() {
        let mut preview = blocked(blockers);
        preview.anchor = fingerprints.first().cloned();
        preview.companions = fingerprints.iter().skip(1).cloned().collect();
        return preview;
    }
    let anchor = fingerprints[0].clone();
    let companions = fingerprints[1..].to_vec();
    let digest = approval_digest(&request.candidate_root, root_identity, &anchor, &companions);
    RegistrationPreview {
        status: "READY".into(),
        blockers,
        anchor: Some(anchor),
        companions,
        membership: "USER_DECLARED_EXACT_SET",
        companion_mutation_authority: "NOT_GRANTED",
        approval_digest: Some(digest),
    }
}

fn operations(
    status: &str,
    companions: &[ComponentFingerprint],
    anchor_state: &str,
) -> Vec<OperationAvailability> {
    let mut result = Vec::new();
    for operation in ["enable", "disable", "update", "uninstall"] {
        let mut reasons = Vec::new();
        if status != "REGISTERED" {
            reasons.push("BUNDLE_NOT_VALID".into());
        }
        let toggle = matches!(operation, "enable" | "disable");
        if !toggle && !companions.is_empty() {
            // Lua/native files have no established safe update or uninstall
            // semantics; only their UE4SS mods.txt enable state is managed.
            reasons.push("UNSUPPORTED_COMPANION_MUTATION".into());
        }
        let _ = anchor_state;
        result.push(OperationAvailability {
            operation,
            availability: if !reasons.is_empty() {
                "BLOCKED"
            } else if toggle {
                // PAK + UE4SS mods.txt as one logical operation; the preview
                // decides per component whether anything changes.
                "WHOLE_MOD_LIFECYCLE_PREVIEW"
            } else {
                "USE_PAK_COMPONENT_TRANSACTION"
            },
            reasons,
        });
    }
    result
}

/// Revalidate one durable record against current evidence. Any drift is
/// reported as STALE and removes all operation availability.
fn revalidate(
    record: &BundleRecord,
    root_identity: Option<&str>,
    managed_refs: &[String],
    provenance_complete: bool,
    fingerprint_of: &dyn Fn(&str) -> Result<(u64, String), String>,
) -> BundleView {
    let mut reasons = Vec::new();
    let mut current_anchor_path = None;
    let mut anchor_state = "unknown".to_owned();
    if root_identity != Some(record.root_identity.as_str()) {
        reasons.push("ROOT_IDENTITY_MISMATCH".into());
    } else {
        let mut paths = vec![record.anchor.relative_path.clone()];
        if let Some(other) = toggled_counterpart(&record.anchor.relative_path) {
            paths.push(other);
        }
        let mut present = Vec::new();
        for path in paths {
            match fingerprint_of(&path) {
                Ok(value) => present.push((path, value)),
                Err(code) if code == "COMPONENT_MISSING" => {}
                Err(code) => reasons.push(format!("ANCHOR_UNREADABLE:{code}")),
            }
        }
        match present.as_slice() {
            [] => reasons.push("ANCHOR_MISSING".into()),
            [(path, (size, digest))] => {
                if *size != record.anchor.byte_size || digest != &record.anchor.sha256 {
                    reasons.push("ANCHOR_CHANGED".into());
                }
                anchor_state = if path.to_ascii_lowercase().ends_with(".pak.disabled") {
                    "disabled"
                } else {
                    "enabled"
                }
                .into();
                current_anchor_path = Some(path.clone());
            }
            _ => reasons.push("ANCHOR_STATE_AMBIGUOUS".into()),
        }
        if !provenance_complete {
            reasons.push("PROVENANCE_DISCOVERY_BLOCKED".into());
        } else if !anchor_managed_by_key(managed_refs, &record.anchor.relative_path) {
            reasons.push("ANCHOR_PROVENANCE_NOT_FOUND".into());
        }
        for companion in &record.companions {
            match fingerprint_of(&companion.relative_path) {
                Ok((size, digest)) if size == companion.byte_size && digest == companion.sha256 => {
                }
                Ok(_) => reasons.push(format!("COMPANION_CHANGED:{}", companion.relative_path)),
                Err(code) if code == "COMPONENT_MISSING" => {
                    reasons.push(format!("COMPANION_MISSING:{}", companion.relative_path))
                }
                Err(code) => reasons.push(format!("COMPANION_UNREADABLE:{code}")),
            }
        }
    }
    reasons.sort();
    reasons.dedup();
    let status = if reasons.is_empty() {
        "REGISTERED"
    } else {
        "STALE"
    };
    BundleView {
        bundle_id: record.bundle_id.clone(),
        status: status.into(),
        operations: operations(status, &record.companions, &anchor_state),
        reasons,
        anchor: record.anchor.clone(),
        current_anchor_path,
        anchor_state,
        companions: record.companions.clone(),
        membership: "USER_DECLARED_EXACT_SET",
        companion_mutation_authority: "NOT_GRANTED",
    }
}

fn fresh_plan<R: Runtime>(
    app: &AppHandle<R>,
    request: &RegistrationRequest,
) -> Result<(WholeModPlan, Option<String>), String> {
    let scan = scan_steam_client(ScanRequest {
        candidate_root: request.candidate_root.clone(),
    })?;
    let evidence = logic_mod_bundle::managed_anchor_evidence(app, &request.candidate_root);
    let plan = plan_for(&scan.inventory, request, &evidence, scan.complete);
    Ok((plan, evidence.root_identity))
}

fn plan_for(
    inventory: &InventoryResult,
    request: &RegistrationRequest,
    evidence: &logic_mod_bundle::ManagedAnchorEvidence,
    complete: bool,
) -> WholeModPlan {
    logic_mod_bundle::build_plan(
        inventory,
        &request.anchor_item_id,
        &evidence.managed_refs,
        complete,
        evidence.provenance_complete,
    )
}

fn root_fingerprint(candidate_root: &str) -> impl Fn(&str) -> Result<(u64, String), String> + '_ {
    move |relative| fingerprint(Path::new(candidate_root), relative)
}

fn prepare<R: Runtime>(
    app: &AppHandle<R>,
    request: &RegistrationRequest,
) -> Result<RegistrationPreview, String> {
    let (plan, root_identity) = fresh_plan(app, request)?;
    let directory = app_metadata::metadata_subdirectory(app, BUNDLE_DIRECTORY, false)?;
    let existing = active_records(directory.as_deref())?;
    Ok(build_preview(
        &plan,
        request,
        root_identity.as_deref(),
        &existing,
        &root_fingerprint(&request.candidate_root),
    ))
}

#[tauri::command(rename = "prepare_whole_mod_registration")]
pub(crate) fn prepare_whole_mod_registration_command<R: Runtime>(
    app: AppHandle<R>,
    request: RegistrationRequest,
) -> Result<RegistrationPreview, String> {
    prepare(&app, &request)
}

fn commit_registration(
    directory: &Path,
    preview: &RegistrationPreview,
    request: &RegistrationRequest,
    root_identity: &str,
) -> RegistrationResult {
    let blocked = |blockers: Vec<String>| RegistrationResult {
        status: "BLOCKED".into(),
        bundle_id: None,
        blockers,
    };
    if preview.status != "READY" {
        return blocked(preview.blockers.clone());
    }
    match (&request.approval_digest, &preview.approval_digest) {
        (Some(approved), Some(fresh)) if approved == fresh => {}
        _ => return blocked(vec!["APPROVAL_STALE_OR_MISSING".into()]),
    }
    let Some(anchor) = preview.anchor.clone() else {
        return blocked(vec!["ANCHOR_NOT_FOUND_OR_NOT_DIRECT_CHILD".into()]);
    };
    let mut record = BundleRecord {
        version: RECORD_VERSION.into(),
        bundle_id: String::new(),
        candidate_root: request.candidate_root.clone(),
        root_identity: root_identity.to_owned(),
        anchor,
        companions: preview.companions.clone(),
        registered_at_unix: app_metadata::unix_now(),
    };
    record.bundle_id = record_id(&record);
    let bytes = match serde_json::to_vec_pretty(&record) {
        Ok(bytes) => bytes,
        Err(_) => return blocked(vec!["METADATA_RECORD_INVALID".into()]),
    };
    match app_metadata::write_new_record(directory, &format!("{}.json", record.bundle_id), &bytes) {
        Ok(()) => RegistrationResult {
            status: "REGISTERED".into(),
            bundle_id: Some(record.bundle_id),
            blockers: Vec::new(),
        },
        Err(code) => blocked(vec![code]),
    }
}

#[tauri::command(rename = "register_whole_mod_bundle")]
pub(crate) fn register_whole_mod_bundle_command<R: Runtime>(
    app: AppHandle<R>,
    request: RegistrationRequest,
) -> Result<RegistrationResult, String> {
    let (plan, root_identity) = fresh_plan(&app, &request)?;
    let directory = app_metadata::metadata_subdirectory(&app, BUNDLE_DIRECTORY, true)?
        .ok_or_else(|| "METADATA_STATE_UNSAFE".to_string())?;
    let existing = active_records(Some(&directory))?;
    let preview = build_preview(
        &plan,
        &request,
        root_identity.as_deref(),
        &existing,
        &root_fingerprint(&request.candidate_root),
    );
    let Some(root_identity) = root_identity else {
        return Ok(RegistrationResult {
            status: "BLOCKED".into(),
            bundle_id: None,
            blockers: vec!["ROOT_IDENTITY_UNVERIFIED".into()],
        });
    };
    Ok(commit_registration(
        &directory,
        &preview,
        &request,
        &root_identity,
    ))
}

pub(crate) fn list_for_root<R: Runtime>(
    app: &AppHandle<R>,
    candidate_root: &str,
) -> Result<BundleList, String> {
    // A fresh scan validates the root through the normal backend boundary.
    scan_steam_client(ScanRequest {
        candidate_root: candidate_root.to_owned(),
    })?;
    let evidence = logic_mod_bundle::managed_anchor_evidence(app, candidate_root);
    let directory = app_metadata::metadata_subdirectory(app, BUNDLE_DIRECTORY, false)?;
    let records = match active_records(directory.as_deref()) {
        Ok(records) => records,
        Err(code) => {
            return Ok(BundleList {
                status: "BLOCKED".into(),
                blockers: vec![code],
                bundles: Vec::new(),
            })
        }
    };
    let fingerprint_of = root_fingerprint(candidate_root);
    let bundles = records
        .iter()
        .filter(|record| record.candidate_root.eq_ignore_ascii_case(candidate_root))
        .map(|record| {
            revalidate(
                record,
                evidence.root_identity.as_deref(),
                &evidence.managed_refs,
                evidence.provenance_complete,
                &fingerprint_of,
            )
        })
        .collect();
    Ok(BundleList {
        status: "OK".into(),
        blockers: Vec::new(),
        bundles,
    })
}

#[tauri::command(rename = "list_whole_mod_bundles")]
pub(crate) fn list_whole_mod_bundles_command<R: Runtime>(
    app: AppHandle<R>,
    request: BundleListRequest,
) -> Result<BundleList, String> {
    list_for_root(&app, &request.candidate_root)
}

fn write_tombstone(
    directory: &Path,
    records: &[BundleRecord],
    request: &UnregisterRequest,
) -> RegistrationResult {
    let exists = records.iter().any(|record| {
        record.bundle_id == request.bundle_id
            && record
                .candidate_root
                .eq_ignore_ascii_case(&request.candidate_root)
    });
    if !exists || !app_metadata::valid_record_name(&request.bundle_id) {
        return RegistrationResult {
            status: "BLOCKED".into(),
            bundle_id: None,
            blockers: vec!["BUNDLE_NOT_FOUND".into()],
        };
    }
    let tombstone = Tombstone {
        version: TOMBSTONE_VERSION.into(),
        bundle_id: request.bundle_id.clone(),
        unregistered_at_unix: app_metadata::unix_now(),
    };
    let result = serde_json::to_vec_pretty(&tombstone)
        .map_err(|_| "METADATA_RECORD_INVALID".to_string())
        .and_then(|bytes| {
            app_metadata::write_new_record(
                directory,
                &format!("{}.unregistered.json", request.bundle_id),
                &bytes,
            )
        });
    match result {
        Ok(()) => RegistrationResult {
            status: "UNREGISTERED".into(),
            bundle_id: Some(request.bundle_id.clone()),
            blockers: Vec::new(),
        },
        Err(code) => RegistrationResult {
            status: "BLOCKED".into(),
            bundle_id: None,
            blockers: vec![code],
        },
    }
}

/// Unregistering only appends a PalGuard metadata tombstone. No MOD file is
/// changed; the components simply return to candidate/unmanaged status.
#[tauri::command(rename = "unregister_whole_mod_bundle")]
pub(crate) fn unregister_whole_mod_bundle_command<R: Runtime>(
    app: AppHandle<R>,
    request: UnregisterRequest,
) -> Result<RegistrationResult, String> {
    let Some(directory) = app_metadata::metadata_subdirectory(&app, BUNDLE_DIRECTORY, false)?
    else {
        return Ok(RegistrationResult {
            status: "BLOCKED".into(),
            bundle_id: None,
            blockers: vec!["BUNDLE_NOT_FOUND".into()],
        });
    };
    let records = active_records(Some(&directory))?;
    Ok(write_tombstone(&directory, &records, &request))
}

/// Registered bundles for a root (valid or stale), used by profile planning.
/// Unreadable or corrupt bundle state is an error, never an empty list, so
/// callers cannot mistake "unknown" for "no bundles".
pub(crate) fn bundle_views<R: Runtime>(
    app: &AppHandle<R>,
    candidate_root: &str,
) -> Result<Vec<BundleView>, String> {
    let list = list_for_root(app, candidate_root)?;
    if list.status != "OK" {
        return Err(list
            .blockers
            .first()
            .cloned()
            .unwrap_or_else(|| "WHOLE_MOD_STATE_UNAVAILABLE".into()));
    }
    Ok(list.bundles)
}

impl BundleView {
    pub(crate) fn member_paths(&self) -> Vec<String> {
        let mut paths = vec![self.anchor.relative_path.clone()];
        if let Some(other) = toggled_counterpart(&self.anchor.relative_path) {
            paths.push(other);
        }
        paths.extend(self.companions.iter().map(|c| c.relative_path.clone()));
        paths
    }
    pub(crate) fn has_companions(&self) -> bool {
        !self.companions.is_empty()
    }
    pub(crate) fn bundle_id(&self) -> &str {
        &self.bundle_id
    }
}

// ---------------------------------------------------------------------------
// Whole-MOD enable/disable lifecycle: PAK toggle + UE4SS mods.txt entries.

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct LifecycleRequest {
    candidate_root: String,
    bundle_id: String,
    action: String,
    #[serde(default)]
    approval_digest: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PakAction {
    kind: &'static str,
    source_ref: String,
    destination_ref: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CompanionAction {
    relative_path: String,
    role: String,
    mod_name: String,
    before: &'static str,
    after: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LifecyclePreview {
    status: String,
    blockers: Vec<String>,
    action: String,
    pak_action: Option<PakAction>,
    companion_actions: Vec<CompanionAction>,
    mods_txt_ref: Option<String>,
    backup_targets: Vec<String>,
    file_deletion: &'static str,
    approval_digest: Option<String>,
    restart_required: bool,
}

struct LifecyclePlan {
    preview: LifecyclePreview,
    anchor_sha256: String,
    mods_before: Vec<u8>,
    mods_after: Vec<u8>,
}

fn entry_state(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "enabled",
        Some(false) => "disabled",
        None => "absent",
    }
}

/// Pure planner: the bundle must be REGISTERED; Lua/native members change only
/// their UE4SS mods.txt entry; no file is renamed or deleted for them.
fn plan_lifecycle(
    bundle: &BundleView,
    action: &str,
    authority: Option<&Result<crate::ue4ss_mods_txt::Authority, Vec<String>>>,
    candidate_root: &str,
    root_identity: Option<&str>,
) -> LifecyclePlan {
    let enable = action == "enable";
    let mut preview = LifecyclePreview {
        status: "BLOCKED".into(),
        blockers: Vec::new(),
        action: action.into(),
        pak_action: None,
        companion_actions: Vec::new(),
        mods_txt_ref: None,
        backup_targets: Vec::new(),
        file_deletion: "NEVER",
        approval_digest: None,
        restart_required: false,
    };
    let mut plan = LifecyclePlan {
        preview: preview.clone(),
        anchor_sha256: bundle.anchor.sha256.clone(),
        mods_before: Vec::new(),
        mods_after: Vec::new(),
    };
    if !matches!(action, "enable" | "disable") {
        plan.preview.blockers.push("INVALID_ACTION".into());
        return plan;
    }
    if bundle.status != "REGISTERED" {
        plan.preview.blockers.push("BUNDLE_NOT_VALID".into());
        plan.preview.blockers.extend(bundle.reasons.clone());
        return plan;
    }
    let Some(root_identity) = root_identity else {
        plan.preview
            .blockers
            .push("ROOT_IDENTITY_UNVERIFIED".into());
        return plan;
    };
    if let Some(current) = &bundle.current_anchor_path {
        let pak_change = (enable && bundle.anchor_state == "disabled")
            || (!enable && bundle.anchor_state == "enabled");
        if pak_change {
            match toggled_counterpart(current) {
                Some(destination) => {
                    preview.backup_targets.push(current.clone());
                    preview.pak_action = Some(PakAction {
                        kind: if enable {
                            "LOGIC_MOD_PAK_ENABLE"
                        } else {
                            "LOGIC_MOD_PAK_DISABLE"
                        },
                        source_ref: current.clone(),
                        destination_ref: destination,
                    });
                }
                None => preview.blockers.push("ANCHOR_STATE_UNSUPPORTED".into()),
            }
        }
    } else {
        preview.blockers.push("ANCHOR_MISSING".into());
    }
    if !bundle.companions.is_empty() {
        match authority {
            Some(Ok(authority)) => {
                let mut next = authority.parsed.clone();
                let mut names = std::collections::BTreeSet::new();
                for companion in &bundle.companions {
                    match crate::ue4ss_mods_txt::companion_mod_name(
                        authority,
                        &companion.relative_path,
                    ) {
                        Ok(name) => {
                            let before = authority.parsed.enabled(&name);
                            if names.insert(name.to_ascii_lowercase()) {
                                if let Err(code) = next.set_enabled(&name, enable) {
                                    preview.blockers.push(code);
                                }
                            }
                            preview.companion_actions.push(CompanionAction {
                                relative_path: companion.relative_path.clone(),
                                role: companion.role.clone(),
                                mod_name: name,
                                before: entry_state(before),
                                after: if enable {
                                    "enabled"
                                } else if before.is_none() {
                                    "absent"
                                } else {
                                    "disabled"
                                },
                            });
                        }
                        Err(code) => preview.blockers.push(code),
                    }
                }
                let after = next.serialize();
                if after != authority.bytes {
                    preview.mods_txt_ref = Some(authority.mods_txt_ref.clone());
                    preview.backup_targets.push(authority.mods_txt_ref.clone());
                    plan.mods_before = authority.bytes.clone();
                    plan.mods_after = after;
                }
            }
            Some(Err(blockers)) => preview.blockers.extend(blockers.iter().cloned()),
            None => preview.blockers.push("UE4SS_AUTHORITY_UNAVAILABLE".into()),
        }
    }
    preview.blockers.sort();
    preview.blockers.dedup();
    if preview.blockers.is_empty() {
        if preview.pak_action.is_none() && plan.mods_after.is_empty() {
            preview.status = "NO_CHANGE".into();
        } else {
            preview.status = "READY".into();
            preview.restart_required = true;
            let pak = preview.pak_action.as_ref().map_or_else(String::new, |pak| {
                format!("{}>{}", pak.source_ref, pak.destination_ref)
            });
            preview.approval_digest = Some(crate::ue4ss_mods_txt::digest(&[
                "whole-mod-lifecycle",
                candidate_root,
                root_identity,
                &bundle.bundle_id,
                action,
                &pak,
                &bundle.anchor.sha256,
                preview.mods_txt_ref.as_deref().unwrap_or(""),
                &app_metadata::sha256_hex(&plan.mods_before),
                &app_metadata::sha256_hex(&plan.mods_after),
            ]));
        }
    }
    plan.preview = preview;
    plan
}

fn fresh_lifecycle<R: Runtime>(
    app: &AppHandle<R>,
    request: &LifecycleRequest,
) -> Result<(LifecyclePlan, Option<String>), String> {
    let list = list_for_root(app, &request.candidate_root)?;
    if list.status != "OK" {
        let mut plan = plan_lifecycle_missing(&request.action);
        plan.preview.blockers = list.blockers;
        return Ok((plan, None));
    }
    let Some(bundle) = list
        .bundles
        .iter()
        .find(|b| b.bundle_id == request.bundle_id)
    else {
        let mut plan = plan_lifecycle_missing(&request.action);
        plan.preview.blockers = vec!["BUNDLE_NOT_FOUND".into()];
        return Ok((plan, None));
    };
    let (authority, identity) = if bundle.companions.is_empty() {
        let identity =
            crate::transaction::open_verified_directory(Path::new(&request.candidate_root))
                .ok()
                .map(|(_, identity)| crate::transaction::identity_string(&identity));
        (None, identity)
    } else {
        let (authority, identity) =
            crate::ue4ss_mods_txt::fresh_authority(&request.candidate_root)?;
        (Some(authority), identity)
    };
    let plan = plan_lifecycle(
        bundle,
        &request.action,
        authority.as_ref(),
        &request.candidate_root,
        identity.as_deref(),
    );
    let anchor_item = bundle
        .current_anchor_path
        .as_ref()
        .map(|path| format!("logic-mod:{}", path.replace('/', "\\").to_ascii_lowercase()));
    Ok((plan, anchor_item))
}

fn plan_lifecycle_missing(action: &str) -> LifecyclePlan {
    LifecyclePlan {
        preview: LifecyclePreview {
            status: "BLOCKED".into(),
            blockers: Vec::new(),
            action: action.into(),
            pak_action: None,
            companion_actions: Vec::new(),
            mods_txt_ref: None,
            backup_targets: Vec::new(),
            file_deletion: "NEVER",
            approval_digest: None,
            restart_required: false,
        },
        anchor_sha256: String::new(),
        mods_before: Vec::new(),
        mods_after: Vec::new(),
    }
}

#[tauri::command(rename = "prepare_whole_mod_lifecycle")]
pub(crate) fn prepare_whole_mod_lifecycle_command<R: Runtime>(
    app: AppHandle<R>,
    request: LifecycleRequest,
) -> Result<LifecyclePreview, String> {
    Ok(fresh_lifecycle(&app, &request)?.0.preview)
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LifecycleResult {
    status: String,
    blockers: Vec<String>,
    config_operation_id: Option<String>,
    pak_status: Option<String>,
    restart_required: bool,
}

fn lifecycle_blocked(blockers: Vec<String>) -> LifecycleResult {
    LifecycleResult {
        status: "BLOCKED".into(),
        blockers,
        config_operation_id: None,
        pak_status: None,
        restart_required: false,
    }
}

/// One logical operation: mods.txt edit (journaled, linked to the PAK step)
/// then the existing LogicMod PAK toggle transaction. A failed PAK step rolls
/// the mods.txt edit back; an unprovable state stays `RECOVERY_REQUIRED`.
#[tauri::command(rename = "execute_whole_mod_lifecycle")]
pub(crate) fn execute_whole_mod_lifecycle_command<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, crate::manual_pak_write::ManualPakWriteState>,
    request: LifecycleRequest,
) -> Result<LifecycleResult, String> {
    let (plan, anchor_item) = fresh_lifecycle(&app, &request)?;
    if plan.preview.status != "READY" {
        return Ok(lifecycle_blocked(plan.preview.blockers));
    }
    if request.approval_digest.is_none() || request.approval_digest != plan.preview.approval_digest
    {
        return Ok(lifecycle_blocked(vec!["APPROVAL_STALE_OR_MISSING".into()]));
    }
    let transaction_state = crate::manual_pak_write::transaction_state_directory(&app)?;
    let gates = crate::ue4ss_mods_txt::write_gates(&transaction_state);
    if !gates.is_empty() {
        return Ok(lifecycle_blocked(gates));
    }
    // 1. Prepare the PAK step first (no write) so its own gates see a clean state.
    let pak_operation = match (&plan.preview.pak_action, anchor_item) {
        (Some(pak), Some(item)) => {
            let prepared = crate::logic_mod_toggle::prepare_logic_mod_toggle(
                &app,
                &state,
                crate::logic_mod_toggle::PrepareLogicModToggleRequest {
                    candidate_root: request.candidate_root.clone(),
                    selected_item_id: item,
                    requested_action: if pak.kind == "LOGIC_MOD_PAK_ENABLE" {
                        crate::logic_mod_toggle::LogicModToggleAction::Enable
                    } else {
                        crate::logic_mod_toggle::LogicModToggleAction::Disable
                    },
                },
            )?;
            if prepared.status != "prepared"
                || prepared.source_ref.as_deref() != Some(pak.source_ref.as_str())
                || !prepared
                    .source_sha256
                    .as_deref()
                    .is_some_and(|digest| digest.eq_ignore_ascii_case(&plan.anchor_sha256))
            {
                crate::manual_pak_write::clear_logic_mod_toggle_pending(&state);
                let mut blockers = vec!["PAK_STEP_NOT_PREPARED".to_owned()];
                blockers.extend(prepared.blockers);
                return Ok(lifecycle_blocked(blockers));
            }
            let Some(operation_id) = prepared.operation_id else {
                crate::manual_pak_write::clear_logic_mod_toggle_pending(&state);
                return Ok(lifecycle_blocked(vec!["PAK_STEP_NOT_PREPARED".into()]));
            };
            Some((pak.clone(), operation_id))
        }
        (Some(_), None) => return Ok(lifecycle_blocked(vec!["ANCHOR_MISSING".into()])),
        _ => None,
    };
    // 2. mods.txt edit, journaled and linked to the PAK step.
    let mut config_operation = None;
    if !plan.mods_after.is_empty() {
        let linked = pak_operation
            .as_ref()
            .map(|(pak, _)| crate::config_edit::LinkedPak {
                source_ref: pak.source_ref.clone(),
                destination_ref: pak.destination_ref.clone(),
                sha256: plan.anchor_sha256.clone(),
            });
        match crate::config_edit::apply(
            &transaction_state,
            "whole-mod-mods-txt",
            &request.candidate_root,
            match plan.preview.mods_txt_ref.as_deref() {
                Some(reference) => reference,
                None => {
                    return Ok(lifecycle_blocked(
                        vec!["UE4SS_AUTHORITY_UNAVAILABLE".into()],
                    ))
                }
            },
            &plan.mods_before,
            &plan.mods_after,
            linked,
        ) {
            Ok(record) => config_operation = Some(record.operation_id),
            Err(code) => {
                crate::manual_pak_write::clear_logic_mod_toggle_pending(&state);
                return Ok(lifecycle_blocked(vec![code]));
            }
        }
    }
    // 3. PAK step through the existing transaction.
    let mut pak_status = None;
    if let Some((_, operation_id)) = pak_operation {
        let outcome = crate::logic_mod_toggle::execute_logic_mod_toggle(
            &state,
            crate::logic_mod_toggle::ExecuteLogicModToggleRequest {
                operation_id,
                approved: true,
            },
        );
        let status = outcome
            .as_ref()
            .map(|r| r.status.clone())
            .unwrap_or_else(|e| e.clone());
        pak_status = Some(status.clone());
        if status != "committed" {
            if let Some(config) = &config_operation {
                return Ok(
                    match crate::config_edit::recover(&transaction_state, config) {
                        Ok(_) => LifecycleResult {
                            status: "ROLLED_BACK".into(),
                            blockers: vec![format!(
                                "PAK_STEP_{}",
                                status.to_ascii_uppercase().replace('-', "_")
                            )],
                            config_operation_id: config_operation,
                            pak_status,
                            restart_required: false,
                        },
                        Err(code) => {
                            let _ = crate::config_edit::mark_recovery_required(
                                &transaction_state,
                                config,
                            );
                            LifecycleResult {
                                status: "RECOVERY_REQUIRED".into(),
                                blockers: vec![code],
                                config_operation_id: config_operation,
                                pak_status,
                                restart_required: false,
                            }
                        }
                    },
                );
            }
            return Ok(LifecycleResult {
                status: if status == "rolled-back" {
                    "ROLLED_BACK"
                } else {
                    "RECOVERY_REQUIRED"
                }
                .into(),
                blockers: vec![format!(
                    "PAK_STEP_{}",
                    status.to_ascii_uppercase().replace('-', "_")
                )],
                config_operation_id: None,
                pak_status,
                restart_required: false,
            });
        }
    }
    if let Some(config) = &config_operation {
        crate::config_edit::commit(&transaction_state, config)?;
    }
    Ok(LifecycleResult {
        status: "COMMITTED".into(),
        blockers: Vec::new(),
        config_operation_id: config_operation,
        pak_status,
        restart_required: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{DetectorResult, DetectorStatus, InventoryItem};
    use std::collections::HashMap;

    const ANCHOR: &str = "Pal\\Content\\Paks\\LogicMods\\Example.pak";
    const LUA: &str = "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua";
    const NATIVE: &str = "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\dlls\\main.dll";

    fn item(id: &str, technology: &str, path: &str, state: &str) -> InventoryItem {
        InventoryItem {
            id: id.into(),
            technology_candidate: technology.into(),
            relative_path: path.into(),
            kind: "file".into(),
            validation_state: state.into(),
            evidence_summary: "observed".into(),
            diagnostics: vec![],
        }
    }

    fn inventory(items: Vec<InventoryItem>) -> InventoryResult {
        let mut all = items;
        all.push(InventoryItem {
            kind: "directory".into(),
            ..item("ue4ss", "ue4ss", "Pal\\Binaries\\Win64\\ue4ss", "observed")
        });
        InventoryResult {
            complete: true,
            detectors: ["lua", "ue4ss", "unknown"]
                .iter()
                .map(|name| DetectorResult {
                    detector: (*name).into(),
                    status: DetectorStatus::Complete,
                    items: vec![],
                    diagnostics: vec![],
                })
                .collect(),
            items: all,
            diagnostics: vec![],
            relationships: vec![],
        }
    }

    fn plan(managed: bool) -> WholeModPlan {
        let inv = inventory(vec![
            item("pak", "logic-mod", ANCHOR, "observed"),
            item("lua", "lua", LUA, "structurally-observed"),
            item("dll", "unknown", NATIVE, "unknown"),
        ]);
        let refs = if managed {
            vec![ANCHOR.to_owned()]
        } else {
            vec![]
        };
        logic_mod_bundle::build_plan(&inv, "pak", &refs, true, true)
    }

    fn request(companions: &[&str], digest: Option<String>) -> RegistrationRequest {
        RegistrationRequest {
            candidate_root: "C:\\Games\\Palworld".into(),
            anchor_item_id: "pak".into(),
            companion_item_ids: companions.iter().map(|value| (*value).into()).collect(),
            approval_digest: digest,
        }
    }

    fn files(entries: &[(&str, &str)]) -> impl Fn(&str) -> Result<(u64, String), String> {
        let map: HashMap<String, String> = entries
            .iter()
            .map(|(path, body)| {
                (
                    path.to_ascii_lowercase(),
                    app_metadata::sha256_hex(body.as_bytes()),
                )
            })
            .collect();
        let sizes: HashMap<String, u64> = entries
            .iter()
            .map(|(path, body)| (path.to_ascii_lowercase(), body.len() as u64))
            .collect();
        move |path: &str| {
            let key = path.to_ascii_lowercase();
            map.get(&key)
                .map(|digest| (sizes[&key], digest.clone()))
                .ok_or_else(|| "COMPONENT_MISSING".to_string())
        }
    }

    #[test]
    fn one_lua_plus_one_native_is_not_ambiguous_and_can_be_declared() {
        let plan = plan(true);
        assert!(!plan
            .unresolved_reasons
            .contains(&"AMBIGUOUS_COMPANION_CANDIDATE".into()));
        let fs = files(&[(ANCHOR, "pak"), (LUA, "lua"), (NATIVE, "dll")]);
        let preview = build_preview(
            &plan,
            &request(&["lua", "dll"], None),
            Some("root-1"),
            &[],
            &fs,
        );
        assert_eq!(preview.status, "READY", "{:?}", preview.blockers);
        assert_eq!(preview.membership, "USER_DECLARED_EXACT_SET");
        assert_eq!(preview.companion_mutation_authority, "NOT_GRANTED");
        assert_eq!(preview.companions.len(), 2);
        assert!(preview.approval_digest.is_some());
    }

    #[test]
    fn unmanaged_anchor_unknown_selection_and_missing_identity_fail_closed() {
        let fs = files(&[(ANCHOR, "pak"), (LUA, "lua")]);
        let unmanaged = build_preview(&plan(false), &request(&[], None), Some("root-1"), &[], &fs);
        assert!(unmanaged
            .blockers
            .contains(&"PAK_MANAGED_PROVENANCE_NOT_FOUND".into()));
        let foreign = build_preview(
            &plan(true),
            &request(&["other"], None),
            Some("root-1"),
            &[],
            &fs,
        );
        assert!(foreign
            .blockers
            .contains(&"COMPANION_NOT_A_CANDIDATE".into()));
        let duplicate = build_preview(
            &plan(true),
            &request(&["lua", "lua"], None),
            Some("root-1"),
            &[],
            &fs,
        );
        assert!(duplicate
            .blockers
            .contains(&"DUPLICATE_COMPANION_SELECTION".into()));
        let no_identity = build_preview(&plan(true), &request(&[], None), None, &[], &fs);
        assert!(no_identity
            .blockers
            .contains(&"ROOT_IDENTITY_UNVERIFIED".into()));
        assert!(no_identity.approval_digest.is_none());
    }

    #[test]
    fn competing_same_role_candidates_block_registration() {
        let inv = inventory(vec![
            item("pak", "logic-mod", ANCHOR, "observed"),
            item("lua", "lua", LUA, "structurally-observed"),
            item(
                "lua2",
                "lua",
                "Pal\\Binaries\\Win64\\Mods\\Example\\Scripts\\main.lua",
                "structurally-observed",
            ),
        ]);
        let plan = logic_mod_bundle::build_plan(&inv, "pak", &[ANCHOR.to_owned()], true, true);
        let fs = files(&[(ANCHOR, "pak"), (LUA, "lua")]);
        let preview = build_preview(&plan, &request(&["lua"], None), Some("root-1"), &[], &fs);
        assert!(preview
            .blockers
            .contains(&"AMBIGUOUS_COMPANION_CANDIDATE".into()));
    }

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "palguard-whole-mod-{name}-{}-{}",
            std::process::id(),
            app_metadata::unix_now()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn registration_is_approval_bound_durable_and_revalidated() {
        let dir = temp_dir("register");
        let fs = files(&[(ANCHOR, "pak"), (LUA, "lua")]);
        let preview = build_preview(
            &plan(true),
            &request(&["lua"], None),
            Some("root-1"),
            &[],
            &fs,
        );
        let stale = commit_registration(
            &dir,
            &preview,
            &request(&["lua"], Some("0".repeat(64))),
            "root-1",
        );
        assert_eq!(
            stale.blockers,
            vec!["APPROVAL_STALE_OR_MISSING".to_string()]
        );
        let approved = request(&["lua"], preview.approval_digest.clone());
        let result = commit_registration(&dir, &preview, &approved, "root-1");
        assert_eq!(result.status, "REGISTERED");
        let records = active_records(Some(&dir)).unwrap();
        assert_eq!(records.len(), 1);

        // Re-registering the same anchor is blocked.
        let again = build_preview(
            &plan(true),
            &request(&[], None),
            Some("root-1"),
            &records,
            &fs,
        );
        assert!(again.blockers.contains(&"ANCHOR_ALREADY_REGISTERED".into()));

        let refs = vec![ANCHOR.to_owned()];
        let valid = revalidate(&records[0], Some("root-1"), &refs, true, &fs);
        assert_eq!(valid.status, "REGISTERED", "{:?}", valid.reasons);
        assert_eq!(valid.anchor_state, "enabled");
        // A Lua companion allows only the mods.txt-backed enable/disable
        // lifecycle; update/uninstall of Lua/native files stays blocked.
        for op in &valid.operations {
            if matches!(op.operation, "enable" | "disable") {
                assert_eq!(op.availability, "WHOLE_MOD_LIFECYCLE_PREVIEW");
            } else {
                assert_eq!(op.availability, "BLOCKED");
                assert!(op
                    .reasons
                    .contains(&"UNSUPPORTED_COMPANION_MUTATION".into()));
            }
        }
        // Lifecycle planning: Lua member changes only its mods.txt entry.
        let text = "Example : 1\r\nOther : 1\r\n; do not move up!\r\nKeybinds : 1\r\n";
        let authority = crate::ue4ss_mods_txt::Authority {
            ue4ss_root_ref: "Pal\\Binaries\\Win64\\ue4ss".into(),
            mods_txt_ref: "Pal\\Binaries\\Win64\\ue4ss\\Mods\\mods.txt".into(),
            mod_dirs: [(
                "example".to_owned(),
                crate::ue4ss_mods_txt::ModDirectory {
                    name: "Example".into(),
                    enabled_txt: false,
                    lua: true,
                    dlls: false,
                },
            )]
            .into_iter()
            .collect(),
            bytes: text.as_bytes().to_vec(),
            parsed: crate::ue4ss_mods_txt::parse(text.as_bytes()).unwrap(),
        };
        let lifecycle = plan_lifecycle(
            &valid,
            "disable",
            Some(&Ok(authority.clone())),
            "C:\\Games\\Palworld",
            Some("root-1"),
        );
        assert_eq!(
            lifecycle.preview.status, "READY",
            "{:?}",
            lifecycle.preview.blockers
        );
        assert_eq!(
            lifecycle.preview.pak_action.as_ref().unwrap().kind,
            "LOGIC_MOD_PAK_DISABLE"
        );
        assert_eq!(lifecycle.preview.companion_actions[0].mod_name, "Example");
        assert_eq!(lifecycle.preview.companion_actions[0].after, "disabled");
        assert_eq!(lifecycle.preview.file_deletion, "NEVER");
        let after = String::from_utf8(lifecycle.mods_after.clone()).unwrap();
        assert_eq!(
            after,
            "Example : 0\r\nOther : 1\r\n; do not move up!\r\nKeybinds : 1\r\n"
        );
        assert_eq!(lifecycle.preview.backup_targets.len(), 2);
        // Authority blockers, missing identity, and bypass are fail-closed.
        let blocked = plan_lifecycle(
            &valid,
            "disable",
            Some(&Err(vec!["CONTROLLING_MODS_TXT_REDIRECT".into()])),
            "C:\\Games\\Palworld",
            Some("root-1"),
        );
        assert_eq!(blocked.preview.status, "BLOCKED");
        assert!(plan_lifecycle(
            &valid,
            "disable",
            Some(&Ok(authority.clone())),
            "C:\\Games\\Palworld",
            None
        )
        .preview
        .blockers
        .contains(&"ROOT_IDENTITY_UNVERIFIED".to_owned()));
        let mut bypass = authority.clone();
        bypass.mod_dirs.get_mut("example").unwrap().enabled_txt = true;
        let bypassed = plan_lifecycle(
            &valid,
            "disable",
            Some(&Ok(bypass)),
            "C:\\Games\\Palworld",
            Some("root-1"),
        );
        assert!(bypassed
            .preview
            .blockers
            .iter()
            .any(|b| b.starts_with("ENABLED_TXT_BYPASSES_MODS_TXT")));
        assert!(bypassed.preview.approval_digest.is_none());
        // Already-disabled members and enabled PAK: enable is a no-op for the PAK.
        let enable = plan_lifecycle(
            &valid,
            "enable",
            Some(&Ok(authority)),
            "C:\\Games\\Palworld",
            Some("root-1"),
        );
        assert_eq!(enable.preview.status, "NO_CHANGE");

        // Toggled PAK with identical content is still the same member.
        let disabled = format!("{ANCHOR}.disabled");
        let toggled = files(&[(&disabled, "pak"), (LUA, "lua")]);
        let view = revalidate(&records[0], Some("root-1"), &refs, true, &toggled);
        assert_eq!(view.status, "REGISTERED");
        assert_eq!(view.anchor_state, "disabled");

        // Drift, missing, foreign root and lost provenance are stale.
        let changed = files(&[(ANCHOR, "pak2"), (LUA, "lua")]);
        assert!(
            revalidate(&records[0], Some("root-1"), &refs, true, &changed)
                .reasons
                .contains(&"ANCHOR_CHANGED".into())
        );
        let missing = files(&[(ANCHOR, "pak")]);
        assert!(
            revalidate(&records[0], Some("root-1"), &refs, true, &missing)
                .reasons
                .iter()
                .any(|reason| reason.starts_with("COMPANION_MISSING"))
        );
        assert!(revalidate(&records[0], Some("root-2"), &refs, true, &fs)
            .reasons
            .contains(&"ROOT_IDENTITY_MISMATCH".into()));
        assert!(revalidate(&records[0], Some("root-1"), &[], true, &fs)
            .reasons
            .contains(&"ANCHOR_PROVENANCE_NOT_FOUND".into()));
        let both = files(&[(ANCHOR, "pak"), (&disabled, "pak"), (LUA, "lua")]);
        assert!(revalidate(&records[0], Some("root-1"), &refs, true, &both)
            .reasons
            .contains(&"ANCHOR_STATE_AMBIGUOUS".into()));

        // Unregister is an append-only tombstone.
        let unregister = UnregisterRequest {
            candidate_root: "C:\\Games\\Palworld".into(),
            bundle_id: records[0].bundle_id.clone(),
        };
        assert_eq!(
            write_tombstone(&dir, &records, &unregister).status,
            "UNREGISTERED"
        );
        assert!(active_records(Some(&dir)).unwrap().is_empty());
        // The identical set can be registered again after unregistering.
        let fresh = build_preview(
            &plan(true),
            &request(&["lua"], None),
            Some("root-1"),
            &[],
            &fs,
        );
        let again = request(&["lua"], fresh.approval_digest.clone());
        let mut later = commit_registration(&dir, &fresh, &again, "root-1");
        if later.status != "REGISTERED" {
            // Same second as the first registration: retry after the clock moves.
            std::thread::sleep(std::time::Duration::from_millis(1100));
            later = commit_registration(&dir, &fresh, &again, "root-1");
        }
        assert_eq!(later.status, "REGISTERED", "{:?}", later.blockers);
        assert_eq!(active_records(Some(&dir)).unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn pak_only_bundle_delegates_to_existing_pak_transactions() {
        let dir = temp_dir("pak-only");
        let fs = files(&[(ANCHOR, "pak")]);
        let preview = build_preview(&plan(true), &request(&[], None), Some("root-1"), &[], &fs);
        let approved = request(&[], preview.approval_digest.clone());
        assert_eq!(
            commit_registration(&dir, &preview, &approved, "root-1").status,
            "REGISTERED"
        );
        let records = active_records(Some(&dir)).unwrap();
        let view = revalidate(&records[0], Some("root-1"), &[ANCHOR.to_owned()], true, &fs);
        let available = view
            .operations
            .iter()
            .map(|op| (op.operation, op.availability))
            .collect::<Vec<_>>();
        assert_eq!(
            available,
            vec![
                ("enable", "WHOLE_MOD_LIFECYCLE_PREVIEW"),
                ("disable", "WHOLE_MOD_LIFECYCLE_PREVIEW"),
                ("update", "USE_PAK_COMPONENT_TRANSACTION"),
                ("uninstall", "USE_PAK_COMPONENT_TRANSACTION")
            ]
        );
        let stale = revalidate(&records[0], Some("root-2"), &[ANCHOR.to_owned()], true, &fs);
        let blocked = plan_lifecycle(
            &stale,
            "disable",
            None,
            "C:\\Games\\Palworld",
            Some("root-2"),
        );
        assert!(blocked
            .preview
            .blockers
            .contains(&"BUNDLE_NOT_VALID".to_owned()));
        let pak_only = plan_lifecycle(
            &view,
            "disable",
            None,
            "C:\\Games\\Palworld",
            Some("root-1"),
        );
        assert_eq!(pak_only.preview.status, "READY");
        assert!(
            pak_only.mods_after.is_empty(),
            "PAK-only bundles never touch mods.txt"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn tampered_records_fail_closed() {
        let dir = temp_dir("tamper");
        let fs = files(&[(ANCHOR, "pak")]);
        let preview = build_preview(&plan(true), &request(&[], None), Some("root-1"), &[], &fs);
        let approved = request(&[], preview.approval_digest.clone());
        let result = commit_registration(&dir, &preview, &approved, "root-1");
        let id = result.bundle_id.unwrap();
        let path = dir.join(format!("{id}.json"));
        let text = std::fs::read_to_string(&path)
            .unwrap()
            .replace("root-1", "root-9");
        std::fs::remove_file(&path).unwrap();
        std::fs::write(&path, text).unwrap();
        assert_eq!(
            active_records(Some(&dir)).unwrap_err(),
            "BUNDLE_RECORD_CORRUPT"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
