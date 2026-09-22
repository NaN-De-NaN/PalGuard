//! Bounded, read-only MOD inventory classification.
//!
//! This module deliberately accepts observations rather than filesystem paths or
//! handles.  The caller owns the observation boundary; these functions only map
//! already-bounded evidence into candidate DTOs.  No result grants ownership,
//! compatibility, enablement, conflict-winner, or mutation authority.

use serde::Serialize;
use std::collections::HashSet;

const PAKS_ROOT: &str = "pal\\content\\paks";
const MANUAL_MODS_ROOT: &str = "pal\\content\\paks\\mods";
const LOGIC_MODS_ROOT: &str = "pal\\content\\paks\\logicmods";
const CURRENT_UE4SS_ROOT: &str = "pal\\binaries\\win64\\ue4ss";
const LEGACY_UE4SS_ROOT: &str = "pal\\binaries\\win64";
const NATIVEMODS_UE4SS_ROOT: &str = "pal\\binaries\\win64\\mods\\nativemods\\ue4ss";
const PALSCHEMA_ROOT: &str = "pal\\binaries\\win64\\ue4ss\\mods\\palschema";
const MEMBER_VARIABLE_LAYOUT: &str = "pal\\binaries\\win64\\ue4ss\\membervariablelayout.ini";
const MEMBER_VARIABLE_LAYOUT_LOCATOR: &str =
    "Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini";
const IN_ROOT_WORKSHOP: &str = "pal\\content\\paks\\~workshopmods";
const EXTERNAL_WORKSHOP_ROOT: &str = "steamworkshop\\1623730";

const PALSCHEMA_CATEGORIES: &[&str] = &[
    "appearance",
    "blueprints",
    "buildings",
    "enums",
    "helpguide",
    "items",
    "pals",
    "raw",
    "skins",
    "spawns",
    "translations",
];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BoundedObservation {
    pub relative_path: String,
    pub kind: String,
    pub status: String,
    pub area: String,
    pub byte_size: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InventoryItem {
    pub id: String,
    pub technology_candidate: String,
    pub relative_path: String,
    pub kind: String,
    pub validation_state: String,
    pub evidence_summary: String,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipEvidence {
    pub id: String,
    pub relation: String,
    pub source_ref: String,
    pub target_ref: String,
    pub status: String,
    pub evidence_summary: String,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DetectorStatus {
    Complete,
    Incomplete,
    Failed,
    Unsupported,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DetectorResult {
    pub detector: String,
    pub status: DetectorStatus,
    pub items: Vec<InventoryItem>,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InventoryResult {
    pub complete: bool,
    pub items: Vec<InventoryItem>,
    pub diagnostics: Vec<String>,
    pub detectors: Vec<DetectorResult>,
    pub relationships: Vec<RelationshipEvidence>,
}

/// State supplied by the backend after its purpose-limited external Workshop
/// observation.  `NotObserved` retains the pre-PM-2B detector behavior for
/// fixture-only callers; the product path always supplies an explicit state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkshopScopeStatus {
    NotObserved,
    Observed,
    Unavailable,
    Failed(String),
}

fn normalized(path: &str) -> String {
    path.replace('/', "\\").to_ascii_lowercase()
}

fn basename(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

fn is_under(path: &str, root: &str) -> bool {
    path == root
        || path
            .strip_prefix(root)
            .is_some_and(|suffix| suffix.starts_with('\\'))
}

fn is_direct_child(path: &str, root: &str) -> bool {
    let Some(suffix) = path.strip_prefix(root) else {
        return false;
    };
    let Some(child) = suffix.strip_prefix('\\') else {
        return false;
    };
    !child.is_empty() && !child.contains('\\')
}

fn is_pak_name(name: &str) -> bool {
    name.ends_with(".pak") || name.ends_with(".pak.disabled")
}

fn is_observed(observation: &BoundedObservation) -> bool {
    observation.status == "observed"
}

fn is_directory_observation(observation: &BoundedObservation) -> bool {
    is_observed(observation) && observation.kind == "directory"
}

fn is_file_observation(observation: &BoundedObservation) -> bool {
    is_observed(observation) && observation.kind != "directory"
}

fn is_pal_windows_pak(path: &str) -> bool {
    matches!(
        basename(path),
        "pal-windows.pak" | "pal-windows.pak.disabled"
    )
}

fn id_for(technology: &str, path: &str) -> String {
    format!("{technology}:{path}")
}

fn item(
    technology: &str,
    observation: &BoundedObservation,
    validation_state: &str,
    evidence_summary: &str,
    diagnostics: Vec<String>,
) -> InventoryItem {
    let path = observation.relative_path.replace('/', "\\");
    InventoryItem {
        id: id_for(technology, &normalized(&path)),
        technology_candidate: technology.to_owned(),
        relative_path: path,
        kind: observation.kind.clone(),
        validation_state: validation_state.to_owned(),
        evidence_summary: evidence_summary.to_owned(),
        diagnostics,
    }
}

fn directory_item(
    technology: &str,
    path: &str,
    validation_state: &str,
    evidence_summary: &str,
    diagnostics: Vec<String>,
) -> InventoryItem {
    let display_path = path.replace('/', "\\");
    InventoryItem {
        id: id_for(technology, &normalized(&display_path)),
        technology_candidate: technology.to_owned(),
        relative_path: display_path,
        kind: "directory".to_owned(),
        validation_state: validation_state.to_owned(),
        evidence_summary: evidence_summary.to_owned(),
        diagnostics,
    }
}

fn complete(detector: &str, items: Vec<InventoryItem>, diagnostics: Vec<String>) -> DetectorResult {
    DetectorResult {
        detector: detector.to_owned(),
        status: DetectorStatus::Complete,
        items,
        diagnostics,
    }
}

/// Classify direct `.pak` and `.pak.disabled` children of the approved Paks root.
/// `Pal-Windows.pak` is intentionally excluded because its name is a known game
/// artifact, not evidence of a MOD.
pub fn detect_manual_paks(observations: &[BoundedObservation]) -> DetectorResult {
    let items = observations
        .iter()
        .filter(|observation| {
            let path = normalized(&observation.relative_path);
            is_file_observation(observation)
                && (is_direct_child(&path, PAKS_ROOT)
                || (is_under(&path, MANUAL_MODS_ROOT) && path != MANUAL_MODS_ROOT))
                && is_pak_name(basename(&path))
                && !is_pal_windows_pak(&path)
        })
        .map(|observation| {
            item(
                "manual-pak",
                observation,
                "candidate",
                "Approved Pal/Content/Paks direct-child PAK-shaped artifact observed; format, ownership, and runtime state remain unverified.",
                Vec::new(),
            )
        })
        .collect();
    complete("manualPak", items, Vec::new())
}

/// Classify PAK-shaped artifacts under the known LogicMods layout.  This is a
/// candidate-level layout claim; no PAK parser or runtime loader is used.
pub fn detect_logic_mods(observations: &[BoundedObservation]) -> DetectorResult {
    let items = observations
        .iter()
        .filter(|observation| {
            let path = normalized(&observation.relative_path);
            is_file_observation(observation)
                && is_under(&path, LOGIC_MODS_ROOT)
                && path != LOGIC_MODS_ROOT
                && is_pak_name(basename(&path))
                && !is_pal_windows_pak(&path)
        })
        .map(|observation| {
            item(
                "logic-mod",
                observation,
                "candidate",
                "PAK-shaped artifact observed under the known Pal/Content/Paks/LogicMods layout; internal mount semantics and runtime loading remain unverified.",
                Vec::new(),
            )
        })
        .collect();
    complete("logicMods", items, Vec::new())
}

fn has_directory_path(observations: &[BoundedObservation], expected: &str) -> bool {
    let expected = normalized(expected);
    observations.iter().any(|observation| {
        is_directory_observation(observation) && normalized(&observation.relative_path) == expected
    })
}

fn has_file_path(observations: &[BoundedObservation], expected: &str) -> bool {
    let expected = normalized(expected);
    observations.iter().any(|observation| {
        is_file_observation(observation) && normalized(&observation.relative_path) == expected
    })
}

fn has_observed_path(observations: &[BoundedObservation], expected: &str) -> bool {
    let expected = normalized(expected);
    observations.iter().any(|observation| {
        is_observed(observation) && normalized(&observation.relative_path) == expected
    })
}

fn palschema_observed_categories(
    observations: &[BoundedObservation],
    mods_root: &str,
) -> Vec<&'static str> {
    let mods_root = normalized(mods_root);
    PALSCHEMA_CATEGORIES
        .iter()
        .copied()
        .filter(|category| {
            let category_root = format!("{mods_root}\\{category}");
            observations.iter().any(|observation| {
                is_directory_observation(observation)
                    && is_under(&normalized(&observation.relative_path), &category_root)
            })
        })
        .collect()
}

fn palschema_member_layout_state(
    observations: &[BoundedObservation],
    prerequisite: bool,
) -> &'static str {
    if prerequisite {
        "observed as a file"
    } else if has_observed_path(observations, MEMBER_VARIABLE_LAYOUT) {
        "observed, but not as a file"
    } else {
        "not observed"
    }
}

fn has_marker_in_root(observations: &[BoundedObservation], root: &str) -> bool {
    let root = normalized(root);
    observations.iter().any(|observation| {
        let path = normalized(&observation.relative_path);
        is_ue4ss_marker(observation, &path, &root)
    })
}

fn is_ue4ss_marker(observation: &BoundedObservation, path: &str, root: &str) -> bool {
    let marker_kind = if basename(path) == "mods" {
        is_directory_observation(observation)
    } else {
        is_file_observation(observation)
    };
    is_direct_child(path, root)
        && marker_kind
        && matches!(
            basename(path),
            "dwmapi.dll" | "ue4ss.dll" | "ue4ss-settings.ini" | "membervariablelayout.ini" | "mods"
        )
}

fn has_legacy_core_evidence(observations: &[BoundedObservation], root: &str) -> bool {
    let root = normalized(root);
    observations.iter().any(|observation| {
        let path = normalized(&observation.relative_path);
        is_direct_child(&path, &root)
            && is_file_observation(observation)
            && matches!(
                basename(&path),
                "ue4ss.dll" | "ue4ss-settings.ini" | "membervariablelayout.ini"
            )
    })
}

fn has_current_core_evidence(observations: &[BoundedObservation], root: &str) -> bool {
    let root = normalized(root);
    observations.iter().any(|observation| {
        let path = normalized(&observation.relative_path);
        is_direct_child(&path, &root)
            && is_file_observation(observation)
            && basename(&path) == "ue4ss.dll"
    })
}

pub(crate) fn ue4ss_candidate_evidence(
    observations: &[BoundedObservation],
    root: &str,
) -> Vec<String> {
    let root = normalized(root);
    if root == NATIVEMODS_UE4SS_ROOT {
        return observations
            .iter()
            .filter(|observation| {
                is_observed(observation) && is_under(&normalized(&observation.relative_path), &root)
            })
            .map(|observation| observation.relative_path.replace('/', "\\"))
            .collect();
    }
    observations
        .iter()
        .filter_map(|observation| {
            let path = normalized(&observation.relative_path);
            if is_ue4ss_marker(observation, &path, &root) {
                Some(observation.relative_path.replace('/', "\\"))
            } else {
                None
            }
        })
        .collect()
}

fn nativemods_ue4ss_evidence(observations: &[BoundedObservation]) -> Vec<String> {
    let root = NATIVEMODS_UE4SS_ROOT;
    observations
        .iter()
        .filter(|observation| is_under(&normalized(&observation.relative_path), root))
        .map(|observation| {
            let path = observation.relative_path.replace('/', "\\");
            if is_observed(observation) {
                path
            } else {
                format!("{path} (status: {})", observation.status)
            }
        })
        .collect()
}

fn append_duplicate_loader_explanation(
    item: &mut InventoryItem,
    ambiguous_layout: bool,
    manual_candidate_roots: &[String],
    legacy_marker_evidence: &[String],
    current_marker_evidence: &[String],
    nativemods_evidence: &[String],
) {
    let format_evidence = |evidence: &[String]| {
        if evidence.is_empty() {
            "none observed".to_owned()
        } else {
            evidence.join(", ")
        }
    };
    let mut context = Vec::new();
    if ambiguous_layout {
        context.push(format!(
            "Legacy-flat UE4SS-shaped candidate root: {LEGACY_UE4SS_ROOT}; marker evidence: {}. Current UE4SS-shaped candidate root: {CURRENT_UE4SS_ROOT}; marker evidence: {}.",
            format_evidence(legacy_marker_evidence),
            format_evidence(current_marker_evidence),
        ));
    }
    if !nativemods_evidence.is_empty() {
        context.push(format!(
            "Manual UE4SS candidate root(s): {}; NativeMods/UE4SS path evidence matched by the duplicate predicate: {}.",
            manual_candidate_roots.join(", "),
            format_evidence(nativemods_evidence),
        ));
    }
    if !context.is_empty() {
        item.evidence_summary.push_str(&format!(
            " Duplicate-loader context: {} Multiple loader-shaped candidate evidence matched the existing predicates, so DUPLICATE_LOADER_CANDIDATE was reported. Runtime loading remains unverified; conflict is not established; no winner is selected; no repair/removal is recommended.",
            context.join(" ")
        ));
    }
}

fn ue4ss_item(observations: &[BoundedObservation], root: &str) -> Option<InventoryItem> {
    let legacy = normalized(root) == normalized(LEGACY_UE4SS_ROOT);
    let marker = if legacy {
        has_legacy_core_evidence(observations, root)
    } else {
        has_current_core_evidence(observations, root)
    };
    if !marker {
        return None;
    }
    let fork_shaped = has_file_path(observations, MEMBER_VARIABLE_LAYOUT);
    let (state, evidence) = if marker {
        (
            "structurally-observed",
            if fork_shaped {
                "Known UE4SS layout markers and MemberVariableLayout.ini observed; Palworld-fork-shaped lineage is only a candidate and runtime compatibility remains unverified."
            } else {
                "Known UE4SS layout markers observed; canonical-shaped lineage is only a candidate and runtime compatibility remains unverified."
            },
        )
    } else {
        (
            "candidate",
            "Known UE4SS layout directory observed without sufficient companion markers; loader lineage and runtime compatibility remain unknown.",
        )
    };
    Some(directory_item("ue4ss", root, state, evidence, Vec::new()))
}

/// Recognize both legacy-flat and current `ue4ss/` working-directory layouts.
pub fn detect_ue4ss(observations: &[BoundedObservation]) -> DetectorResult {
    let mut items = Vec::new();
    if let Some(item) = ue4ss_item(observations, LEGACY_UE4SS_ROOT) {
        items.push(item);
    }
    if let Some(item) = ue4ss_item(observations, CURRENT_UE4SS_ROOT) {
        items.push(item);
    }

    let mut diagnostics = Vec::new();
    let ambiguous_layout = items.len() > 1;
    if ambiguous_layout {
        diagnostics.push("AMBIGUOUS".to_owned());
        diagnostics.push("DUPLICATE_LOADER_CANDIDATE".to_owned());
        for candidate in &mut items {
            candidate.diagnostics.push("AMBIGUOUS".to_owned());
        }
    }
    let manual = items.iter().any(|candidate| {
        normalized(&candidate.relative_path) == normalized(LEGACY_UE4SS_ROOT)
            || normalized(&candidate.relative_path) == normalized(CURRENT_UE4SS_ROOT)
    });
    let manual_candidate_roots = items
        .iter()
        .map(|candidate| candidate.relative_path.clone())
        .collect::<Vec<_>>();
    let nativemods_evidence = nativemods_ue4ss_evidence(observations);
    let official = !nativemods_evidence.is_empty();
    if manual && official {
        diagnostics.push("DUPLICATE_LOADER_CANDIDATE".to_owned());
    }
    if ambiguous_layout || (manual && official) {
        let legacy_marker_evidence = ue4ss_candidate_evidence(observations, LEGACY_UE4SS_ROOT);
        let current_marker_evidence = ue4ss_candidate_evidence(observations, CURRENT_UE4SS_ROOT);
        for candidate in &mut items {
            append_duplicate_loader_explanation(
                candidate,
                ambiguous_layout,
                &manual_candidate_roots,
                &legacy_marker_evidence,
                &current_marker_evidence,
                &nativemods_evidence,
            );
        }
    }
    complete("ue4ss", items, diagnostics)
}

fn lua_main_path(path: &str) -> Option<(&str, String)> {
    let path = normalized(path);
    for root in [CURRENT_UE4SS_ROOT, LEGACY_UE4SS_ROOT] {
        let prefix = format!("{root}\\mods\\");
        let Some(suffix) = path.strip_prefix(&prefix) else {
            continue;
        };
        let parts: Vec<&str> = suffix.split('\\').collect();
        if parts.len() == 3
            && !parts[0].is_empty()
            && parts[1] == "scripts"
            && parts[2] == "main.lua"
        {
            return Some((root, parts[0].to_owned()));
        }
    }
    None
}

/// Lua is a candidate only when its canonical `Mods/<name>/Scripts/main.lua`
/// shape is correlated with a known UE4SS layout marker.
pub fn detect_lua(observations: &[BoundedObservation]) -> DetectorResult {
    let items = observations
        .iter()
        .filter_map(|observation| {
            let path = normalized(&observation.relative_path);
            let (root, mod_name) = lua_main_path(&path)?;
            if !is_file_observation(observation)
                || (!has_directory_path(observations, root)
                    && !has_marker_in_root(observations, root))
            {
                return None;
            }
            Some(item(
                "lua",
                observation,
                "structurally-observed",
                &format!(
                    "UE4SS Mods/{mod_name}/Scripts/main.lua layout correlated with a known UE4SS candidate; script execution and enablement remain unverified."
                ),
                Vec::new(),
            ))
        })
        .collect();
    complete("lua", items, Vec::new())
}

pub fn detect_palschema(observations: &[BoundedObservation]) -> DetectorResult {
    let schema_observation = observations.iter().find(|observation| {
        is_directory_observation(observation)
            && normalized(&observation.relative_path) == PALSCHEMA_ROOT
    });
    let Some(schema_observation) = schema_observation else {
        return complete("palSchema", Vec::new(), Vec::new());
    };
    let mods_root = format!("{PALSCHEMA_ROOT}\\mods");
    let has_mods = observations.iter().any(|observation| {
        is_directory_observation(observation) && normalized(&observation.relative_path) == mods_root
    });
    let observed_categories = palschema_observed_categories(observations, &mods_root);
    let has_category = !observed_categories.is_empty();
    let prerequisite = has_file_path(observations, MEMBER_VARIABLE_LAYOUT);
    let category_state = if observed_categories.is_empty() {
        "not observed".to_owned()
    } else {
        format!("observed ({})", observed_categories.join(", "))
    };
    let member_layout_state = palschema_member_layout_state(observations, prerequisite);
    let mut diagnostics = Vec::new();
    if !prerequisite {
        diagnostics.push("MISSING_PREREQUISITE_CANDIDATE".to_owned());
    }
    if !has_mods || !has_category {
        diagnostics.push("MALFORMED_LAYOUT".to_owned());
    }
    let state = if has_mods && has_category {
        "structurally-observed"
    } else {
        "malformed"
    };
    let layout_result = if has_mods && has_category {
        "MALFORMED_LAYOUT was not emitted because the required mods directory and recognized category evidence were observed"
    } else if !has_mods && !has_category {
        "MALFORMED_LAYOUT because the mods directory and recognized category evidence were not observed"
    } else if !has_mods {
        "MALFORMED_LAYOUT because the mods directory was not observed"
    } else {
        "MALFORMED_LAYOUT because recognized category evidence was not observed"
    };
    let evidence = format!(
        "Evidence: PalSchema root: observed as a directory; PalSchema/mods: {}; recognized category: {}; MemberVariableLayout.ini: {}. Result: {}. Not observed means only that the bounded scan did not observe the evidence; it does not prove the path is absent. Runtime loading, compatibility, and repair status are not determined.",
        if has_mods { "observed as a directory" } else { "not observed" },
        category_state,
        member_layout_state,
        layout_result,
    );
    let mut result = complete(
        "palSchema",
        vec![item(
            "palschema",
            schema_observation,
            state,
            &evidence,
            diagnostics.clone(),
        )],
        diagnostics,
    );
    // Keep the input evidence path in the DTO even when the caller used `/`.
    result.items[0].relative_path = schema_observation.relative_path.replace('/', "\\");
    result
}

fn is_workshop_package_shaped_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 32 && name.bytes().all(|byte| byte.is_ascii_digit())
}

fn workshop_in_root_item_summary(scope: &WorkshopScopeStatus) -> String {
    match scope {
        WorkshopScopeStatus::NotObserved => "Known in-root ~WorkshopMods layout observed; package ownership, Workshop source identity, and runtime loading remain unverified.".to_owned(),
        WorkshopScopeStatus::Observed => "Known in-root ~WorkshopMods layout and the same-library external Palworld Workshop scope were observed. Environment-level correlation only; per-package correlation, ownership, subscription, and runtime state remain unverified.".to_owned(),
        WorkshopScopeStatus::Unavailable => "Known in-root ~WorkshopMods layout observed; the same-library external Palworld Workshop scope was unavailable. Package ownership, subscription, and runtime state remain unverified.".to_owned(),
        WorkshopScopeStatus::Failed(_) => "Known in-root ~WorkshopMods layout observed; the same-library external Palworld Workshop observation was incomplete. Package ownership, subscription, and runtime state remain unverified.".to_owned(),
    }
}

/// Classify the existing in-root Workshop-shaped layout and safe, bounded
/// candidates from the separately observed same-library external scope.
pub fn detect_workshop_with_scope(
    observations: &[BoundedObservation],
    scope: WorkshopScopeStatus,
) -> DetectorResult {
    let in_root = observations.iter().filter(|observation| {
        is_directory_observation(observation)
            && normalized(&observation.relative_path) == IN_ROOT_WORKSHOP
    });
    let in_root_present = in_root.clone().next().is_some();
    let mut items = in_root
        .map(|observation| {
            let summary = workshop_in_root_item_summary(&scope);
            item("workshop", observation, "candidate", &summary, Vec::new())
        })
        .collect::<Vec<_>>();

    if matches!(scope, WorkshopScopeStatus::Observed) {
        for observation in observations.iter().filter(|observation| {
            let path = normalized(&observation.relative_path);
            is_directory_observation(observation)
                && is_direct_child(&path, EXTERNAL_WORKSHOP_ROOT)
                && is_workshop_package_shaped_name(basename(&path))
        }) {
            let summary = if in_root_present {
                "External SteamWorkshop\\1623730 scope observed at this safe relative locator. This is a Workshop package-shaped directory candidate; environment-level correlation with the in-root ~WorkshopMods layout was observed. Per-package correlation, PublishedFileId confirmation, ownership, subscription, and runtime state remain unverified."
            } else {
                "External SteamWorkshop\\1623730 scope observed at this safe relative locator. This is a Workshop package-shaped directory candidate. The in-root ~WorkshopMods layout was not observed in the bounded selected-root evidence; per-package correlation, PublishedFileId confirmation, ownership, subscription, and runtime state remain unverified."
            };
            items.push(item(
                "workshop",
                observation,
                "candidate",
                summary,
                Vec::new(),
            ));
        }
    }

    match scope {
        WorkshopScopeStatus::NotObserved if items.is_empty() => DetectorResult {
            detector: "workshop".to_owned(),
            status: DetectorStatus::Unsupported,
            items,
            diagnostics: vec!["WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE".to_owned()],
        },
        WorkshopScopeStatus::Unavailable => DetectorResult {
            detector: "workshop".to_owned(),
            status: DetectorStatus::Complete,
            items,
            diagnostics: vec!["WORKSHOP_EXTERNAL_SCOPE_UNAVAILABLE".to_owned()],
        },
        WorkshopScopeStatus::Failed(code) => DetectorResult {
            detector: "workshop".to_owned(),
            status: DetectorStatus::Incomplete,
            items,
            diagnostics: vec![format!(
                "DETECTOR_AREA_INCOMPLETE:SteamWorkshop\\1623730:{code}"
            )],
        },
        _ => complete("workshop", items, Vec::new()),
    }
}

/// Preserve the fixture-only behavior used before the product had a separate
/// Workshop read scope.
pub fn detect_workshop(observations: &[BoundedObservation]) -> DetectorResult {
    detect_workshop_with_scope(observations, WorkshopScopeStatus::NotObserved)
}

fn unknown_mod_shape(
    observation: &BoundedObservation,
    claimed: &HashSet<String>,
) -> Option<&'static str> {
    if !is_file_observation(observation) {
        return None;
    }
    let path = normalized(&observation.relative_path);
    let legacy_marker = is_direct_child(&path, LEGACY_UE4SS_ROOT)
        && matches!(
            basename(&path),
            "dwmapi.dll" | "ue4ss.dll" | "ue4ss-settings.ini" | "membervariablelayout.ini"
        );
    let current_marker = is_under(&path, CURRENT_UE4SS_ROOT)
        && matches!(
            basename(&path),
            "ue4ss.dll" | "ue4ss-settings.ini" | "membervariablelayout.ini"
        );
    if claimed.contains(&path) || legacy_marker || current_marker || is_pal_windows_pak(&path) {
        return None;
    }
    let name = basename(&path);
    let paks_candidate = is_under(&path, PAKS_ROOT) && is_pak_name(name);
    let ue4ss_mod_tree = is_under(&path, &format!("{LEGACY_UE4SS_ROOT}\\mods"))
        || is_under(&path, &format!("{CURRENT_UE4SS_ROOT}\\mods"));
    if paks_candidate {
        Some("PAK-shaped artifact observed under the known Pal/Content/Paks tree")
    } else if ue4ss_mod_tree && name.ends_with(".dll") {
        Some("DLL-shaped artifact observed under a known UE4SS Mods tree")
    } else if ue4ss_mod_tree && name.ends_with(".lua") {
        Some("Lua-shaped artifact observed under a known UE4SS Mods tree")
    } else {
        None
    }
}

fn is_unknown_mod_shaped(observation: &BoundedObservation, claimed: &HashSet<String>) -> bool {
    unknown_mod_shape(observation, claimed).is_some()
}

fn unknown_evidence_summary(observation: &BoundedObservation, shape: &str) -> String {
    let path = observation.relative_path.replace('/', "\\");
    format!(
        "Observed artifact: {path}. Reason retained: {shape}; this is MOD-shaped evidence, but no supported detector claimed this path, so a supported technology shape was not established. Result: UNKNOWN candidate. Runtime loading, package ownership, compatibility, and whether the artifact should be modified remain unverified; UNKNOWN does not establish that the artifact is broken, unused, incompatible, or safe to delete."
    )
}

fn detect_unknown(
    observations: &[BoundedObservation],
    claimed: &HashSet<String>,
) -> DetectorResult {
    let items = observations
        .iter()
        .filter(|observation| is_unknown_mod_shaped(observation, claimed))
        .filter_map(|observation| {
            let shape = unknown_mod_shape(observation, claimed)?;
            Some(item(
                "unknown",
                observation,
                "unknown",
                &unknown_evidence_summary(observation, shape),
                vec!["UNKNOWN".to_owned()],
            ))
        })
        .collect();
    complete("unknown", items, Vec::new())
}

fn relationship(
    id: String,
    relation: &str,
    source_ref: String,
    target_ref: String,
    status: &str,
    evidence_summary: &str,
    diagnostics: Vec<String>,
) -> RelationshipEvidence {
    RelationshipEvidence {
        id,
        relation: relation.to_owned(),
        source_ref,
        target_ref,
        status: status.to_owned(),
        evidence_summary: evidence_summary.to_owned(),
        diagnostics,
    }
}

fn detector_with_diagnostic<'a>(
    detectors: &'a [DetectorResult],
    detector_name: &str,
    diagnostic: &str,
) -> Option<&'a DetectorResult> {
    detectors.iter().find(|detector| {
        detector.detector == detector_name
            && detector.diagnostics.iter().any(|value| value == diagnostic)
    })
}

fn bounded_nativemods_locator(observations: &[BoundedObservation]) -> Option<String> {
    let root = normalized("pal\\binaries\\win64\\mods\\nativemods\\ue4ss");
    observations.iter().find_map(|observation| {
        let path = normalized(&observation.relative_path);
        let safe_relative = !path.starts_with("\\")
            && !path.starts_with("/")
            && !path.contains(':')
            && !path
                .split('\\')
                .any(|segment| segment.is_empty() || segment == "." || segment == "..");
        if safe_relative && is_under(&path, &root) {
            Some(observation.relative_path.replace('/', "\\"))
        } else {
            None
        }
    })
}

fn manual_pak_slot(item: &InventoryItem) -> Option<(String, String, bool)> {
    if item.technology_candidate != "manual-pak" {
        return None;
    }
    let path = normalized(&item.relative_path);
    let name = basename(&path);
    let (base, disabled) = if let Some(base) = name.strip_suffix(".pak.disabled") {
        (base, true)
    } else if let Some(base) = name.strip_suffix(".pak") {
        (base, false)
    } else {
        return None;
    };
    if base.is_empty() {
        return None;
    }
    let directory = path
        .rsplit_once('\\')
        .map_or_else(String::new, |(parent, _)| parent.to_owned());
    Some((directory, base.to_owned(), disabled))
}

fn append_dependency_relationships(
    items: &[InventoryItem],
    relationships: &mut Vec<RelationshipEvidence>,
) {
    let ue4ss_by_root = items
        .iter()
        .filter(|candidate| candidate.technology_candidate == "ue4ss")
        .collect::<Vec<_>>();

    for lua in items
        .iter()
        .filter(|candidate| candidate.technology_candidate == "lua")
    {
        let Some((root, mod_name)) = lua_main_path(&lua.relative_path) else {
            continue;
        };
        let Some(ue4ss) = ue4ss_by_root
            .iter()
            .find(|candidate| normalized(&candidate.relative_path) == normalized(root))
        else {
            continue;
        };
        relationships.push(relationship(
            format!("requires:{}:{}", lua.id, ue4ss.id),
            "REQUIRES",
            lua.id.clone(),
            ue4ss.id.clone(),
            "observed",
            &format!(
                "Lua Mods/{mod_name}/Scripts/main.lua and the corresponding UE4SS candidate root were both observed within the same bounded root. This is structural prerequisite evidence only; runtime loading, script execution, compatibility, and load-order direction remain unverified."
            ),
            Vec::new(),
        ));
    }

    let schema = items
        .iter()
        .find(|candidate| candidate.technology_candidate == "palschema");
    if let Some(schema) = schema {
        let current_ue4ss = ue4ss_by_root.iter().find(|candidate| {
            normalized(&candidate.relative_path) == normalized(CURRENT_UE4SS_ROOT)
        });
        relationships.push(relationship(
            format!(
                "requires:{}:{}",
                schema.id,
                current_ue4ss
                    .map_or_else(|| CURRENT_UE4SS_ROOT.to_owned(), |candidate| candidate.id.clone())
            ),
            "REQUIRES",
            schema.id.clone(),
            current_ue4ss.map_or_else(|| CURRENT_UE4SS_ROOT.to_owned(), |candidate| candidate.id.clone()),
            if current_ue4ss.is_some() { "observed" } else { "missing" },
            if current_ue4ss.is_some() {
                "PalSchema candidate and the current UE4SS candidate were both observed in the bounded UE4SS root. This establishes structural prerequisite evidence only; runtime loading, compatibility, version compatibility, and load-order direction remain unverified."
            } else {
                "PalSchema candidate was observed, but a current UE4SS candidate was not observed in the bounded root. This is missing prerequisite evidence only; it does not establish that PalSchema is broken or incompatible. Runtime loading, compatibility, version compatibility, and load-order direction remain unverified."
            },
            if current_ue4ss.is_some() {
                Vec::new()
            } else {
                vec!["MISSING_PREREQUISITE_CANDIDATE".to_owned()]
            },
        ));
    }
}

fn append_manual_pak_collision_relationships(
    items: &[InventoryItem],
    relationships: &mut Vec<RelationshipEvidence>,
) {
    let candidates = items
        .iter()
        .filter_map(|item| manual_pak_slot(item).map(|slot| (item, slot)))
        .collect::<Vec<_>>();
    for (index, (left, (left_directory, left_base, left_disabled))) in candidates.iter().enumerate()
    {
        for (right, (right_directory, right_base, right_disabled)) in
            candidates.iter().skip(index + 1)
        {
            if left_directory != right_directory
                || left_base != right_base
                || left_disabled == right_disabled
            {
                continue;
            }
            let (enabled, disabled) = if *left_disabled {
                (*right, *left)
            } else {
                (*left, *right)
            };
            relationships.push(relationship(
                format!("overlap:manual-pak:{}:{}", enabled.id, disabled.id),
                "OVERLAP_CANDIDATE",
                enabled.id.clone(),
                disabled.id.clone(),
                "unresolved",
                &format!(
                    "The same manual PAK logical slot was observed in one directory in two states: {} and {}. This is a state-collision candidate only; PalGuard does not determine which is correct, which is runtime-active, or whether either should be removed. No conflict winner, ownership, compatibility, or repair authority is inferred.",
                    enabled.relative_path, disabled.relative_path
                ),
                vec!["MANUAL_PAK_STATE_COLLISION_CANDIDATE".to_owned()],
            ));
        }
    }
}

fn derive_relationships(
    observations: &[BoundedObservation],
    detectors: &[DetectorResult],
    items: &[InventoryItem],
) -> Vec<RelationshipEvidence> {
    let mut relationships = Vec::new();

    append_dependency_relationships(items, &mut relationships);

    if let Some(schema) = items
        .iter()
        .find(|candidate| candidate.technology_candidate == "palschema")
    {
        let prerequisite_observed = has_file_path(observations, MEMBER_VARIABLE_LAYOUT);
        relationships.push(relationship(
            format!("requires:{}:{MEMBER_VARIABLE_LAYOUT}", schema.id),
            "REQUIRES",
            schema.id.clone(),
            MEMBER_VARIABLE_LAYOUT_LOCATOR.to_owned(),
            if prerequisite_observed {
                "observed"
            } else {
                "missing"
            },
            if prerequisite_observed {
                "PalSchema candidate and the existing prerequisite MemberVariableLayout.ini were both observed inside the bounded UE4SS layout. This establishes prerequisite evidence only. Runtime loading and compatibility remain unverified."
            } else {
                "PalSchema candidate was observed, but the existing prerequisite MemberVariableLayout.ini was not observed inside the bounded UE4SS layout. This is missing prerequisite evidence only; it does not establish that the candidate is broken or incompatible. Runtime loading and compatibility remain unverified."
            },
            if prerequisite_observed {
                Vec::new()
            } else {
                vec!["MISSING_PREREQUISITE_CANDIDATE".to_owned()]
            },
        ));
    }

    let ue4ss_candidates = items
        .iter()
        .filter(|candidate| candidate.technology_candidate == "ue4ss")
        .collect::<Vec<_>>();
    if let Some(duplicate_loader) =
        detector_with_diagnostic(detectors, "ue4ss", "DUPLICATE_LOADER_CANDIDATE")
    {
        if ue4ss_candidates.len() >= 2 {
            let first = ue4ss_candidates[0];
            let second = ue4ss_candidates[1];
            relationships.push(relationship(
                format!("overlap:{}:{}", first.id, second.id),
                "OVERLAP_CANDIDATE",
                first.id.clone(),
                second.id.clone(),
                "unresolved",
                "Both candidates matched the existing loader-shaped predicates. This is loader-role/layout overlap evidence only. Conflict or incompatibility is not established. No winner is selected. No removal or repair is recommended.",
                duplicate_loader.diagnostics.clone(),
            ));
        }

        if let Some(target_ref) = bounded_nativemods_locator(observations) {
            for candidate in ue4ss_candidates {
                relationships.push(relationship(
                    format!("unresolved:{}:{target_ref}", candidate.id),
                    "UNRESOLVED_RELATION",
                    candidate.id.clone(),
                    target_ref.clone(),
                    "unresolved",
                    "A manual UE4SS candidate and bounded NativeMods/UE4SS path evidence matched the existing duplicate predicate. The relationship remains unresolved; conflict or incompatibility is not established. No winner is selected. No removal or repair is recommended.",
                    duplicate_loader.diagnostics.clone(),
                ));
            }
        }
    }

    append_manual_pak_collision_relationships(items, &mut relationships);

    relationships
}

/// Compose independently obtained detector outputs.  Successful results are
/// preserved if another detector failed or was incomplete.  Unsupported
/// Workshop scope is explicit but does not make the selected-root inventory
/// incomplete by itself.
pub fn compose_inventory(
    observations: &[BoundedObservation],
    mut detector_results: Vec<DetectorResult>,
) -> InventoryResult {
    let mut claimed = HashSet::new();
    for detector in &detector_results {
        for item in &detector.items {
            claimed.insert(normalized(&item.relative_path));
        }
    }
    detector_results.push(detect_unknown(observations, &claimed));

    let complete = detector_results.iter().all(|detector| {
        matches!(
            detector.status,
            DetectorStatus::Complete | DetectorStatus::Unsupported
        )
    });
    let mut items = Vec::new();
    let mut diagnostics = Vec::new();
    let mut seen_ids = HashSet::new();
    for detector in &detector_results {
        diagnostics.extend(detector.diagnostics.iter().cloned());
        for item in &detector.items {
            diagnostics.extend(item.diagnostics.iter().cloned());
            if seen_ids.insert(item.id.clone()) {
                items.push(item.clone());
            }
        }
    }
    let relationships = derive_relationships(observations, &detector_results, &items);
    InventoryResult {
        complete,
        items,
        diagnostics,
        detectors: detector_results,
        relationships,
    }
}

/// Run the small production detector set over an already-bounded observation
/// vector.  The caller remains responsible for producing that vector safely.
pub fn detect_all(observations: &[BoundedObservation]) -> InventoryResult {
    compose_inventory(
        observations,
        vec![
            detect_manual_paks(observations),
            detect_logic_mods(observations),
            detect_ue4ss(observations),
            detect_lua(observations),
            detect_palschema(observations),
            detect_workshop(observations),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observation(path: &str, kind: &str) -> BoundedObservation {
        BoundedObservation {
            relative_path: path.to_owned(),
            kind: kind.to_owned(),
            status: "observed".to_owned(),
            area: "test".to_owned(),
            byte_size: 1,
        }
    }

    #[test]
    fn manual_pak_includes_disabled_and_excludes_game_pak() {
        let result = detect_manual_paks(&[
            observation("Pal\\Content\\Paks\\MyMod.pak", "pak"),
            observation("Pal/Content/Paks/MyMod.pak.disabled", "file"),
            observation("Pal/Content/Paks/mods/ManagedMod.pak.disabled", "file"),
            observation("Pal\\Content\\Paks\\Pal-Windows.pak", "pak"),
            observation("Pal\\Content\\Paks\\Pal-Windows.pak.disabled", "file"),
        ]);
        assert_eq!(result.items.len(), 3);
        assert!(result
            .items
            .iter()
            .all(|item| item.technology_candidate == "manual-pak"));

        let wrong_kind = detect_manual_paks(&[observation(
            "Pal\\Content\\Paks\\DirectoryNamed.pak",
            "directory",
        )]);
        assert!(wrong_kind.items.is_empty());
    }

    #[test]
    fn logic_mods_are_classified_separately() {
        let result = detect_logic_mods(&[
            observation("Pal\\Content\\Paks\\LogicMods\\Blueprint.pak", "pak"),
            observation(
                "Pal\\Content\\Paks\\LogicMods\\Blueprint.pak.disabled",
                "file",
            ),
        ]);
        assert_eq!(result.items.len(), 2);
        assert!(result
            .items
            .iter()
            .all(|item| item.technology_candidate == "logic-mod"));
    }

    #[test]
    fn ue4ss_detects_legacy_current_and_ambiguous_layouts() {
        let result = detect_ue4ss(&[
            observation("Pal\\Binaries\\Win64\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini", "file"),
        ]);
        assert_eq!(result.items.len(), 2);
        assert!(result.diagnostics.contains(&"AMBIGUOUS".to_owned()));
        assert!(result
            .diagnostics
            .contains(&"DUPLICATE_LOADER_CANDIDATE".to_owned()));
        assert!(result
            .items
            .iter()
            .all(|item| item.validation_state == "structurally-observed"));
        let legacy = result
            .items
            .iter()
            .find(|item| item.relative_path == r"pal\binaries\win64")
            .expect("legacy UE4SS candidate");
        let current = result
            .items
            .iter()
            .find(|item| item.relative_path == r"pal\binaries\win64\ue4ss")
            .expect("current UE4SS candidate");
        for evidence in [&legacy.evidence_summary, &current.evidence_summary] {
            for expected in [
                "Legacy-flat UE4SS-shaped candidate root: pal\\binaries\\win64",
                "marker evidence: Pal\\Binaries\\Win64\\UE4SS.dll",
                "Current UE4SS-shaped candidate root: pal\\binaries\\win64\\ue4ss",
                "marker evidence: Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll",
                "Multiple loader-shaped candidate evidence matched the existing predicates",
                "Runtime loading remains unverified",
                "conflict is not established",
                "no winner is selected",
                "no repair/removal is recommended",
            ] {
                assert!(
                    evidence.contains(expected),
                    "missing `{expected}` in: {evidence}"
                );
            }
        }
    }

    #[test]
    fn ue4ss_win64_directory_alone_is_not_legacy_evidence() {
        let result = detect_ue4ss(&[observation("Pal\\Binaries\\Win64", "directory")]);
        assert!(result.items.is_empty());
        assert!(!result.diagnostics.contains(&"AMBIGUOUS".to_owned()));
    }

    #[test]
    fn ue4ss_current_layout_with_parent_shim_is_single_current_candidate() {
        let result = detect_ue4ss(&[
            observation("Pal\\Binaries\\Win64", "directory"),
            observation("Pal\\Binaries\\Win64\\dwmapi.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini", "file"),
        ]);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].relative_path, r"pal\binaries\win64\ue4ss");
        assert!(!result.diagnostics.contains(&"AMBIGUOUS".to_owned()));
        assert!(!result
            .diagnostics
            .contains(&"DUPLICATE_LOADER_CANDIDATE".to_owned()));
    }

    #[test]
    fn ue4ss_legacy_core_evidence_is_single_legacy_candidate() {
        let result = detect_ue4ss(&[
            observation("Pal\\Binaries\\Win64", "directory"),
            observation("Pal\\Binaries\\Win64\\UE4SS.dll", "native-loader"),
        ]);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].relative_path, r"pal\binaries\win64");
        assert!(!result.diagnostics.contains(&"AMBIGUOUS".to_owned()));
    }

    #[test]
    fn ue4ss_parent_dwmapi_shim_alone_does_not_create_legacy_candidate() {
        let result = detect_ue4ss(&[
            observation("Pal\\Binaries\\Win64", "directory"),
            observation("Pal\\Binaries\\Win64\\dwmapi.dll", "native-loader"),
        ]);
        assert!(result.items.is_empty());
    }

    #[test]
    fn ue4ss_explains_manual_and_nativemods_duplicate_evidence() {
        let result = detect_ue4ss(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini", "file"),
            observation(
                "Pal\\Binaries\\Win64\\Mods\\NativeMods\\UE4SS\\UE4SS.dll",
                "native-loader",
            ),
        ]);
        assert_eq!(result.items.len(), 1);
        assert!(result
            .diagnostics
            .contains(&"DUPLICATE_LOADER_CANDIDATE".to_owned()));
        let evidence = &result.items[0].evidence_summary;
        for expected in [
            "Manual UE4SS candidate root(s): pal\\binaries\\win64\\ue4ss",
            "NativeMods/UE4SS path evidence matched by the duplicate predicate: Pal\\Binaries\\Win64\\Mods\\NativeMods\\UE4SS\\UE4SS.dll",
            "Multiple loader-shaped candidate evidence matched the existing predicates",
            "Runtime loading remains unverified",
            "conflict is not established",
            "no winner is selected",
            "no repair/removal is recommended",
        ] {
            assert!(evidence.contains(expected), "missing `{expected}` in: {evidence}");
        }
    }

    #[test]
    fn ue4ss_current_layout_metadata_without_core_is_not_a_loader_candidate() {
        let result = detect_ue4ss(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini",
                "file",
            ),
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\LICENSE", "file"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.log", "file"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini", "file"),
        ]);
        assert!(result.items.is_empty());
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn ue4ss_legacy_core_with_current_metadata_is_single_legacy_candidate() {
        let result = detect_ue4ss(&[
            observation("Pal\\Binaries\\Win64", "directory"),
            observation("Pal\\Binaries\\Win64\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\UE4SS-settings.ini", "file"),
            observation("Pal\\Binaries\\Win64\\Mods", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini",
                "file",
            ),
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\LICENSE", "file"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.log", "file"),
        ]);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].relative_path, r"pal\binaries\win64");
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn relationship_requires_marks_observed_palschema_prerequisite() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods",
                "directory",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods\\items",
                "directory",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini",
                "file",
            ),
        ]);
        let relationship = result
            .relationships
            .iter()
            .find(|relationship| {
                relationship.relation == "REQUIRES"
                    && relationship.target_ref == MEMBER_VARIABLE_LAYOUT_LOCATOR
            })
            .expect("PalSchema prerequisite relationship");
        assert_eq!(relationship.status, "observed");
        assert!(relationship.source_ref.starts_with("palschema:"));
        assert_eq!(
            relationship.target_ref,
            "Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini"
        );
        assert!(relationship.diagnostics.is_empty());
    }

    #[test]
    fn relationship_requires_marks_missing_prerequisite_without_incompatibility_claim() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods",
                "directory",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods\\items",
                "directory",
            ),
        ]);
        let relationship = result
            .relationships
            .iter()
            .find(|relationship| relationship.relation == "REQUIRES")
            .expect("PalSchema prerequisite relationship");
        assert_eq!(relationship.status, "missing");
        assert!(relationship
            .diagnostics
            .contains(&"MISSING_PREREQUISITE_CANDIDATE".to_owned()));
        assert!(relationship
            .evidence_summary
            .contains("missing prerequisite evidence only"));
        assert!(!relationship.evidence_summary.contains("will crash"));
    }

    #[test]
    fn relationship_overlap_keeps_two_ue4ss_candidates_unresolved() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini", "file"),
        ]);
        assert!(result
            .diagnostics
            .contains(&"DUPLICATE_LOADER_CANDIDATE".to_owned()));
        let overlaps = result
            .relationships
            .iter()
            .filter(|relationship| relationship.relation == "OVERLAP_CANDIDATE")
            .collect::<Vec<_>>();
        assert_eq!(overlaps.len(), 1);
        assert_eq!(overlaps[0].status, "unresolved");
        assert!(!result
            .relationships
            .iter()
            .any(|relationship| relationship.relation == "CONFLICT_CANDIDATE"));
        assert!(overlaps[0]
            .evidence_summary
            .contains("No winner is selected"));
    }

    #[test]
    fn relationship_nativemods_evidence_stays_unresolved_and_bounded() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini", "file"),
            observation(
                "Pal\\Binaries\\Win64\\Mods\\NativeMods\\UE4SS\\UE4SS.dll",
                "native-loader",
            ),
        ]);
        let relationship = result
            .relationships
            .iter()
            .find(|relationship| relationship.relation == "UNRESOLVED_RELATION")
            .expect("NativeMods relationship");
        assert_eq!(relationship.status, "unresolved");
        assert!(relationship
            .target_ref
            .starts_with("Pal\\Binaries\\Win64\\Mods\\NativeMods\\UE4SS"));
        assert!(!relationship.target_ref.contains(":"));
        assert!(!relationship.evidence_summary.contains("CONFLICT_CANDIDATE"));
    }

    #[test]
    fn relationship_list_stays_empty_without_relationship_evidence() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini", "file"),
        ]);
        assert!(result.relationships.is_empty());
        assert!(!result.diagnostics.contains(&"NO_CONFLICT".to_owned()));
    }

    #[test]
    fn lua_requires_correlated_ue4ss_marker() {
        let lua = observation(
            "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua",
            "file",
        );
        assert!(detect_lua(std::slice::from_ref(&lua)).items.is_empty());
        let result = detect_lua(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua",
                "file",
            ),
        ]);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].technology_candidate, "lua");
    }

    #[test]
    fn relationship_lua_requires_exact_matching_ue4ss_root() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll", "native-loader"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua",
                "file",
            ),
        ]);
        let relationship = result
            .relationships
            .iter()
            .find(|relationship| {
                relationship.relation == "REQUIRES" && relationship.source_ref.starts_with("lua:")
            })
            .expect("Lua to UE4SS relationship");
        assert_eq!(relationship.status, "observed");
        assert!(relationship.target_ref.starts_with("ue4ss:"));
        assert!(relationship
            .evidence_summary
            .contains("structural prerequisite evidence only"));
        assert!(!relationship
            .evidence_summary
            .contains("compatibility is established"));
    }

    #[test]
    fn relationship_lua_does_not_use_an_unrelated_ue4ss_root() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\Mods", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\Mods\\Example\\Scripts\\main.lua",
                "file",
            ),
        ]);
        assert!(!result.relationships.iter().any(|relationship| {
            relationship.relation == "REQUIRES" && relationship.source_ref.starts_with("lua:")
        }));
    }

    #[test]
    fn relationship_palschema_requires_current_ue4ss_candidate_when_observed() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll", "native-loader"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods",
                "directory",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods\\items",
                "directory",
            ),
        ]);
        let relationship = result
            .relationships
            .iter()
            .find(|relationship| {
                relationship.relation == "REQUIRES"
                    && relationship.source_ref.starts_with("palschema:")
                    && relationship.target_ref.starts_with("ue4ss:")
            })
            .expect("PalSchema to current UE4SS relationship");
        assert_eq!(relationship.status, "observed");
        assert!(relationship.diagnostics.is_empty());
    }

    #[test]
    fn relationship_palschema_current_ue4ss_missing_is_not_incompatibility() {
        let result = detect_all(&[
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods",
                "directory",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods\\items",
                "directory",
            ),
        ]);
        let relationship = result
            .relationships
            .iter()
            .find(|relationship| {
                relationship.relation == "REQUIRES"
                    && relationship.source_ref.starts_with("palschema:")
                    && relationship.target_ref == CURRENT_UE4SS_ROOT
            })
            .expect("missing current UE4SS relationship");
        assert_eq!(relationship.status, "missing");
        assert!(relationship
            .diagnostics
            .contains(&"MISSING_PREREQUISITE_CANDIDATE".to_owned()));
        assert!(relationship.evidence_summary.contains("does not establish"));
        assert!(!relationship.evidence_summary.contains("is incompatible"));
    }

    #[test]
    fn relationship_manual_pak_states_in_one_directory_are_collision_candidates() {
        let result = detect_all(&[
            observation("Pal\\Content\\Paks\\Example.pak", "pak"),
            observation("Pal\\Content\\Paks\\eXaMpLe.pak.disabled", "pak"),
        ]);
        let relationship = result
            .relationships
            .iter()
            .find(|relationship| relationship.relation == "OVERLAP_CANDIDATE")
            .expect("manual PAK state collision relationship");
        assert_eq!(relationship.status, "unresolved");
        assert_eq!(
            relationship.diagnostics,
            vec!["MANUAL_PAK_STATE_COLLISION_CANDIDATE".to_owned()]
        );
        assert!(relationship
            .evidence_summary
            .contains("same manual PAK logical slot"));
        assert!(relationship.evidence_summary.contains("No conflict winner"));
    }

    #[test]
    fn relationship_manual_pak_collision_requires_same_directory_and_two_states() {
        for observations in [
            vec![observation("Pal\\Content\\Paks\\Example.pak", "pak")],
            vec![
                observation("Pal\\Content\\Paks\\Mods\\Example.pak", "pak"),
                observation("Pal\\Content\\Paks\\Mods\\Sub\\Example.pak.disabled", "pak"),
            ],
        ] {
            let result = detect_all(&observations);
            assert!(!result.relationships.iter().any(|relationship| {
                relationship
                    .diagnostics
                    .contains(&"MANUAL_PAK_STATE_COLLISION_CANDIDATE".to_owned())
            }));
        }
    }

    #[test]
    fn palschema_reports_prerequisite_and_malformed_layout() {
        let result = detect_palschema(&[
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods",
                "directory",
            ),
        ]);
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].validation_state, "malformed");
        assert!(result
            .diagnostics
            .contains(&"MISSING_PREREQUISITE_CANDIDATE".to_owned()));
        assert!(result.diagnostics.contains(&"MALFORMED_LAYOUT".to_owned()));
        let evidence = &result.items[0].evidence_summary;
        for expected in [
            "PalSchema root: observed as a directory",
            "PalSchema/mods: observed as a directory",
            "recognized category: not observed",
            "MemberVariableLayout.ini: not observed",
            "MALFORMED_LAYOUT because recognized category evidence was not observed",
            "Not observed means only that the bounded scan did not observe the evidence",
            "Runtime loading, compatibility, and repair status are not determined",
        ] {
            assert!(
                evidence.contains(expected),
                "missing `{expected}` in: {evidence}"
            );
        }

        let complete = detect_palschema(&[
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods",
                "directory",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods\\items",
                "directory",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini",
                "file",
            ),
        ]);
        assert_eq!(complete.items[0].validation_state, "structurally-observed");
        assert!(complete.diagnostics.is_empty());
        assert!(complete.items[0]
            .evidence_summary
            .contains("PalSchema/mods: observed as a directory"));
        assert!(complete.items[0]
            .evidence_summary
            .contains("recognized category: observed (items)"));
        assert!(complete.items[0]
            .evidence_summary
            .contains("MemberVariableLayout.ini: observed as a file"));
        assert!(complete.items[0]
            .evidence_summary
            .contains("MALFORMED_LAYOUT was not emitted"));

        let category_without_mods = detect_palschema(&[
            observation(r"Pal\Binaries\Win64\ue4ss\Mods\PalSchema", "directory"),
            observation(
                r"Pal\Binaries\Win64\ue4ss\Mods\PalSchema\mods\items",
                "directory",
            ),
            observation(r"Pal\Binaries\Win64\ue4ss\MemberVariableLayout.ini", "file"),
        ]);
        assert_eq!(category_without_mods.items[0].validation_state, "malformed");
        assert!(category_without_mods.items[0]
            .evidence_summary
            .contains("PalSchema/mods: not observed"));
        assert!(category_without_mods.items[0]
            .evidence_summary
            .contains("recognized category: observed (items)"));
        assert!(category_without_mods.items[0]
            .evidence_summary
            .contains("MALFORMED_LAYOUT because the mods directory was not observed"));
    }

    #[test]
    fn workshop_is_explicitly_unsupported_without_path_expansion() {
        let result = detect_workshop(&[]);
        assert_eq!(result.status, DetectorStatus::Unsupported);
        assert!(result
            .diagnostics
            .contains(&"WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE".to_owned()));

        let in_root = detect_workshop(&[observation(
            "Pal\\Content\\Paks\\~WorkshopMods",
            "directory",
        )]);
        assert_eq!(in_root.status, DetectorStatus::Complete);
        assert_eq!(in_root.items.len(), 1);
        assert_eq!(in_root.items[0].technology_candidate, "workshop");
    }

    #[test]
    fn observed_external_workshop_candidates_are_safe_and_environment_correlated() {
        let result = detect_workshop_with_scope(
            &[
                observation("Pal\\Content\\Paks\\~WorkshopMods", "directory"),
                observation("SteamWorkshop\\1623730\\1234567890", "directory"),
                observation("SteamWorkshop\\1623730\\README.txt", "file"),
            ],
            WorkshopScopeStatus::Observed,
        );
        assert_eq!(result.status, DetectorStatus::Complete);
        assert_eq!(result.items.len(), 2);
        let external = result
            .items
            .iter()
            .find(|item| item.relative_path.starts_with("SteamWorkshop\\"))
            .expect("numeric external package-shaped candidate");
        assert_eq!(external.technology_candidate, "workshop");
        assert_eq!(external.relative_path, "SteamWorkshop\\1623730\\1234567890");
        assert!(external
            .evidence_summary
            .contains("environment-level correlation"));
        assert!(external
            .evidence_summary
            .contains("Per-package correlation"));
        assert!(!external
            .evidence_summary
            .contains("PublishedFileId confirmed"));
        assert!(!result
            .diagnostics
            .contains(&"WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE".to_owned()));
    }

    #[test]
    fn unavailable_external_workshop_scope_preserves_base_state_without_old_diagnostic() {
        let result = detect_workshop_with_scope(
            &[observation("Pal\\Content\\Paks\\base.pak", "file")],
            WorkshopScopeStatus::Unavailable,
        );
        assert_eq!(result.status, DetectorStatus::Complete);
        assert!(result.items.is_empty());
        assert!(result
            .diagnostics
            .contains(&"WORKSHOP_EXTERNAL_SCOPE_UNAVAILABLE".to_owned()));
        assert!(!result
            .diagnostics
            .contains(&"WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE".to_owned()));
    }

    #[test]
    fn failed_external_workshop_scope_marks_only_workshop_incomplete() {
        let result = compose_inventory(
            &[observation("Pal\\Content\\Paks\\base.pak", "file")],
            vec![detect_workshop_with_scope(
                &[],
                WorkshopScopeStatus::Failed("REPARSE_REJECTED".to_owned()),
            )],
        );
        assert!(!result.complete);
        assert!(result
            .items
            .iter()
            .any(|item| item.relative_path.ends_with("base.pak")));
        assert!(result.diagnostics.iter().any(|diagnostic| diagnostic
            == "DETECTOR_AREA_INCOMPLETE:SteamWorkshop\\1623730:REPARSE_REJECTED"));
    }

    #[test]
    fn wrong_object_kinds_do_not_become_structurally_valid() {
        let result = detect_palschema(&[
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema", "directory"),
            observation("Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods", "file"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods\\items",
                "file",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini",
                "directory",
            ),
        ]);
        assert_eq!(result.items[0].validation_state, "malformed");
        assert!(result.diagnostics.contains(&"MALFORMED_LAYOUT".to_owned()));
        assert!(result
            .diagnostics
            .contains(&"MISSING_PREREQUISITE_CANDIDATE".to_owned()));
        assert!(result.items[0]
            .evidence_summary
            .contains("PalSchema/mods: not observed"));
        assert!(result.items[0]
            .evidence_summary
            .contains("recognized category: not observed"));
        assert!(result.items[0]
            .evidence_summary
            .contains("MemberVariableLayout.ini: observed, but not as a file"));
        assert!(result.items[0]
            .evidence_summary
            .contains("MALFORMED_LAYOUT because the mods directory and recognized category evidence were not observed"));

        let nested_marker = detect_ue4ss(&[
            observation("Pal\\Binaries\\Win64\\ue4ss", "directory"),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\MemberVariableLayout.ini",
                "file",
            ),
        ]);
        assert!(nested_marker.items.is_empty());
        assert!(nested_marker.diagnostics.is_empty());
    }

    #[test]
    fn composition_preserves_success_when_another_detector_fails() {
        let good = detect_manual_paks(&[observation("Pal\\Content\\Paks\\One.pak", "pak")]);
        let failed = DetectorResult {
            detector: "ue4ss".to_owned(),
            status: DetectorStatus::Failed,
            items: Vec::new(),
            diagnostics: vec!["UE4SS_DETECTOR_FAILED".to_owned()],
        };
        let result = compose_inventory(&[], vec![good, failed]);
        assert!(!result.complete);
        assert!(result
            .items
            .iter()
            .any(|item| item.relative_path.ends_with("One.pak")));
        assert!(result
            .diagnostics
            .contains(&"UE4SS_DETECTOR_FAILED".to_owned()));
    }

    #[test]
    fn failed_empty_composition_is_not_a_success() {
        let result = compose_inventory(
            &[],
            vec![DetectorResult {
                detector: "manualPak".to_owned(),
                status: DetectorStatus::Incomplete,
                items: Vec::new(),
                diagnostics: vec!["LIMIT_EXCEEDED".to_owned()],
            }],
        );
        assert!(!result.complete);
        assert!(result.items.is_empty());
    }

    #[test]
    fn unknown_mod_shaped_observation_is_retained() {
        let result = detect_all(&[
            observation(
                "Pal\\Content\\Paks\\Unrecognized\\Thing.pak.disabled",
                "file",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Mystery\\dlls\\mystery.dll",
                "file",
            ),
            observation(
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Mystery\\scripts\\mystery.lua",
                "file",
            ),
        ]);
        let pak = result
            .items
            .iter()
            .find(|item| item.relative_path.ends_with("Thing.pak.disabled"))
            .expect("PAK-shaped unknown candidate");
        assert_eq!(pak.technology_candidate, "unknown");
        for expected in [
            r"Observed artifact: Pal\Content\Paks\Unrecognized\Thing.pak.disabled",
            "PAK-shaped artifact observed under the known Pal/Content/Paks tree",
            "no supported detector claimed this path",
            "supported technology shape was not established",
            "Runtime loading, package ownership, compatibility, and whether the artifact should be modified remain unverified",
        ] {
            assert!(
                pak.evidence_summary.contains(expected),
                "missing `{expected}` in: {}",
                pak.evidence_summary
            );
        }

        for (path, shape) in [
            (
                "mystery.dll",
                "DLL-shaped artifact observed under a known UE4SS Mods tree",
            ),
            (
                "mystery.lua",
                "Lua-shaped artifact observed under a known UE4SS Mods tree",
            ),
        ] {
            let item = result
                .items
                .iter()
                .find(|item| item.relative_path.ends_with(path))
                .expect("UE4SS-shaped unknown candidate");
            assert_eq!(item.technology_candidate, "unknown");
            for expected in [
                shape,
                "no supported detector claimed this path",
                "supported technology shape was not established",
                "UNKNOWN candidate",
            ] {
                assert!(
                    item.evidence_summary.contains(expected),
                    "missing `{expected}` in: {}",
                    item.evidence_summary
                );
            }
        }

        let dll = result
            .items
            .iter()
            .find(|item| item.relative_path.ends_with("mystery.dll"))
            .expect("UE4SS-shaped unknown candidate");
        assert!(dll.diagnostics.contains(&"UNKNOWN".to_owned()));
        assert!(result
            .detectors
            .iter()
            .any(|detector| detector.detector == "workshop"
                && detector.status == DetectorStatus::Unsupported));
        assert!(result.complete);
    }

    #[test]
    fn claimed_and_excluded_artifacts_do_not_get_unknown_explanations() {
        let result = detect_all(&[
            observation(r"Pal\Content\Paks\Claimed.pak", "pak"),
            observation(r"Pal\Content\Paks\Pal-Windows.pak", "pak"),
            observation(r"Pal\Binaries\Win64\UE4SS.dll", "native-loader"),
            observation(r"Pal\Content\Paks\Ignored.pak", "directory"),
        ]);

        assert!(result.items.iter().any(|item| {
            item.technology_candidate == "manual-pak" && item.relative_path.ends_with("Claimed.pak")
        }));
        assert!(!result.items.iter().any(|item| {
            item.technology_candidate == "unknown"
                && (item.relative_path.ends_with("Claimed.pak")
                    || item.relative_path.ends_with("Pal-Windows.pak")
                    || item.relative_path.ends_with("UE4SS.dll")
                    || item.relative_path.ends_with("Ignored.pak"))
        }));
    }
}
