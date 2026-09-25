//! PM-38: read-only, evidence-bounded LogicMod bundle planning.

use crate::inventory::{DetectorStatus, InventoryItem, InventoryResult};
use crate::{logic_mod_update, manual_pak_write, scan_steam_client, transaction, ScanRequest};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::{AppHandle, Runtime};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct AssessLogicModBundleRequest {
    candidate_root: String,
    selected_item_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BundleComponent {
    pub(crate) item_id: String,
    pub(crate) relative_path: String,
    pub(crate) component_kind: String,
    pub(crate) enabled_state: String,
    pub(crate) managed_authority: String,
    pub(crate) mutation_authority: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BundleCandidate {
    pub(crate) component: BundleComponent,
    pub(crate) relationship: String,
    pub(crate) evidence: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WholeModPlan {
    pub(crate) status: String,
    pub(crate) anchor: Option<BundleComponent>,
    pub(crate) lua_candidates: Vec<BundleCandidate>,
    pub(crate) native_candidates: Vec<BundleCandidate>,
    pub(crate) unresolved_reasons: Vec<String>,
    pub(crate) affected_candidate_refs: Vec<String>,
    pub(crate) apply_available: bool,
}

pub(crate) fn logical_key(path: &str) -> Option<String> {
    let filename = path.rsplit(['\\', '/']).next()?;
    let lower = filename.to_ascii_lowercase();
    let stem = lower
        .strip_suffix(".pak.disabled")
        .or_else(|| lower.strip_suffix(".pak"))?;
    (!stem.is_empty()).then(|| stem.to_owned())
}

fn lua_key(path: &str) -> Option<String> {
    let normalized = path.replace('/', "\\");
    for root in [
        "Pal\\Binaries\\Win64\\ue4ss\\Mods\\",
        "Pal\\Binaries\\Win64\\Mods\\",
    ] {
        if let Some(suffix) = normalized.get(root.len()..).filter(|_| {
            normalized
                .get(..root.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(root))
        }) {
            let parts = suffix.split('\\').collect::<Vec<_>>();
            if parts.len() == 3
                && !parts[0].is_empty()
                && parts[1].eq_ignore_ascii_case("Scripts")
                && parts[2].eq_ignore_ascii_case("main.lua")
            {
                return Some(parts[0].to_ascii_lowercase());
            }
        }
    }
    None
}

fn native_key(path: &str) -> Option<String> {
    let normalized = path.replace('/', "\\");
    let lower = normalized.to_ascii_lowercase();
    if !lower.ends_with(".dll") {
        return None;
    }
    for root in [
        "Pal\\Binaries\\Win64\\ue4ss\\Mods\\",
        "Pal\\Binaries\\Win64\\Mods\\",
    ] {
        if lower.starts_with(&root.to_ascii_lowercase()) {
            if let Some(suffix) = normalized.get(root.len()..) {
                let directory = suffix.split('\\').next()?;
                if !directory.is_empty() {
                    return Some(directory.to_ascii_lowercase());
                }
            }
        }
    }
    None
}

fn component(item: &InventoryItem, managed_anchor: bool) -> BundleComponent {
    let filename = item
        .relative_path
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(&item.relative_path);
    let disabled = filename.to_ascii_lowercase().ends_with(".pak.disabled");
    BundleComponent {
        item_id: item.id.clone(),
        relative_path: item.relative_path.clone(),
        component_kind: item.technology_candidate.clone(),
        enabled_state: if item.technology_candidate == "logic-mod" {
            if disabled { "disabled" } else { "enabled" }.into()
        } else {
            "not-applicable".into()
        },
        managed_authority: if managed_anchor {
            "PALGUARD_MANAGED_EXACT_PROVENANCE"
        } else {
            "NOT_GRANTED"
        }
        .into(),
        mutation_authority: if managed_anchor {
            "PAK_COMPONENT_ONLY"
        } else {
            "NOT_GRANTED"
        }
        .into(),
    }
}

fn known_mods_tree_for_path<'a>(
    path: &str,
    roots: &'a [&InventoryItem],
) -> Option<&'a InventoryItem> {
    let lower = path.replace('/', "\\").to_ascii_lowercase();
    roots.iter().copied().find(|root| {
        let root = root.relative_path.replace('/', "\\").to_ascii_lowercase();
        let prefix = format!("{root}\\mods\\");
        lower.starts_with(&prefix)
    })
}

pub(crate) fn managed_target_refs_for_root(
    managed: &[logic_mod_update::ManagedLogicModProvenance],
    candidate_root: &str,
    root_identity: &str,
) -> Vec<String> {
    managed
        .iter()
        .filter(|entry| {
            entry
                .install
                .candidate_root
                .eq_ignore_ascii_case(candidate_root)
                && entry.install.root_identity == root_identity
        })
        .map(|entry| entry.install.destination_ref.clone())
        .collect()
}

pub(crate) fn build_plan(
    inventory: &InventoryResult,
    selected_item_id: &str,
    managed_target_refs: &[String],
    root_complete: bool,
    provenance_complete: bool,
) -> WholeModPlan {
    let anchor = inventory.items.iter().find(|item| {
        let prefix = "Pal\\Content\\Paks\\LogicMods\\";
        let direct_child = item
            .relative_path
            .get(..prefix.len())
            .is_some_and(|value| value.eq_ignore_ascii_case(prefix))
            && !item.relative_path[prefix.len()..].contains('\\')
            && !item.relative_path[prefix.len()..].contains('/');
        item.id == selected_item_id
            && item.technology_candidate == "logic-mod"
            && item.kind.to_ascii_lowercase() != "directory"
            && direct_child
    });
    let Some(anchor) = anchor else {
        return WholeModPlan {
            status: "BLOCKED".into(),
            anchor: None,
            lua_candidates: vec![],
            native_candidates: vec![],
            unresolved_reasons: vec!["ANCHOR_NOT_FOUND_OR_NOT_DIRECT_CHILD".into()],
            affected_candidate_refs: vec![],
            apply_available: false,
        };
    };
    let managed = managed_target_refs
        .iter()
        .filter(|path| path.eq_ignore_ascii_case(&anchor.relative_path))
        .count()
        == 1;
    let anchor_component = component(anchor, managed);
    let anchor_key = logical_key(&anchor.relative_path);
    let ue4ss_roots = inventory
        .items
        .iter()
        .filter(|item| {
            item.technology_candidate == "ue4ss"
                && (item
                    .relative_path
                    .eq_ignore_ascii_case("Pal\\Binaries\\Win64\\ue4ss")
                    || item
                        .relative_path
                        .eq_ignore_ascii_case("Pal\\Binaries\\Win64"))
        })
        .collect::<Vec<_>>();
    let mut lua_candidates = Vec::new();
    let mut native_candidates = Vec::new();
    for item in &inventory.items {
        let lua = item.technology_candidate == "lua";
        let native_root = known_mods_tree_for_path(&item.relative_path, &ue4ss_roots);
        let native = item.technology_candidate == "unknown"
            && native_root.is_some()
            && item.relative_path.to_ascii_lowercase().ends_with(".dll");
        if !lua && !native {
            continue;
        }
        let Some(key) = (if lua {
            lua_key(&item.relative_path)
        } else {
            native_key(&item.relative_path)
        }) else {
            continue;
        };
        if anchor_key.as_deref() != Some(key.as_str()) {
            continue;
        }
        let ambiguous_root = ue4ss_roots.len() > 1;
        let supported = lua && item.validation_state == "structurally-observed";
        let candidate = BundleCandidate {
            component: component(item, false),
            relationship: if ambiguous_root || !supported {
                "UNRESOLVED"
            } else {
                "SAME_NAME_BUNDLE_CANDIDATE"
            }
            .into(),
            evidence: if ambiguous_root {
                "同名候補はありますが、UE4SS root が複数観測されているため所属関係を絞れません。"
                    .into()
            } else if supported {
                "既知UE4SS配置のmain.luaとPAK論理名が一致しました。名前・配置による候補であり、同一MODの確定ではありません。".into()
            } else {
                "DLL-shaped UNKNOWN artifact の名前と配置だけが一致しました。native MODや所属関係は確認されていません。".into()
            },
        };
        if lua {
            lua_candidates.push(candidate);
        } else {
            native_candidates.push(candidate);
        }
    }
    lua_candidates.sort_by(|a, b| {
        a.component
            .relative_path
            .to_ascii_lowercase()
            .cmp(&b.component.relative_path.to_ascii_lowercase())
    });
    native_candidates.sort_by(|a, b| {
        a.component
            .relative_path
            .to_ascii_lowercase()
            .cmp(&b.component.relative_path.to_ascii_lowercase())
    });
    let mut unresolved = Vec::new();
    if !managed {
        unresolved.push("PAK_MANAGED_PROVENANCE_NOT_FOUND".into());
    }
    if !provenance_complete {
        unresolved.push("PROVENANCE_DISCOVERY_BLOCKED".into());
    }
    if !root_complete || !inventory.complete {
        unresolved.push("INCOMPLETE_COMPANION_EVIDENCE".into());
    }
    for detector_name in ["lua", "ue4ss", "unknown"] {
        if !inventory
            .detectors
            .iter()
            .any(|d| d.detector == detector_name && matches!(d.status, DetectorStatus::Complete))
        {
            unresolved.push("INCOMPLETE_COMPANION_EVIDENCE".into());
        }
    }
    if ue4ss_roots.len() > 1 {
        unresolved.push("AMBIGUOUS_UE4SS_ROOT".into());
    }
    // Only competing candidates for the same role are ambiguous. One Lua and
    // one native candidate are two distinct roles, not a competing pair.
    if lua_candidates.len() > 1 || native_candidates.len() > 1 {
        unresolved.push("AMBIGUOUS_COMPANION_CANDIDATE".into());
    }
    if lua_candidates
        .iter()
        .chain(native_candidates.iter())
        .any(|c| c.relationship == "UNRESOLVED")
    {
        unresolved.push("WHOLE_MOD_RELATIONSHIP_UNRESOLVED".into());
    }
    // PM-38 never grants companion authority, even when no candidate is observed.
    unresolved.push("COMPANION_AUTHORITY_NOT_GRANTED".into());
    // Filename and placement evidence cannot prove same-MOD ownership. A missing
    // candidate is only an observation boundary, not evidence of absence.
    unresolved.push("WHOLE_MOD_RELATIONSHIP_UNRESOLVED".into());
    let mut refs = vec![anchor.relative_path.clone()];
    refs.extend(
        lua_candidates
            .iter()
            .map(|c| c.component.relative_path.clone()),
    );
    refs.extend(
        native_candidates
            .iter()
            .map(|c| c.component.relative_path.clone()),
    );
    unresolved.sort();
    unresolved.dedup();
    WholeModPlan {
        status: if unresolved.is_empty() {
            "PREVIEW_ONLY".into()
        } else {
            "BLOCKED".into()
        },
        anchor: Some(anchor_component),
        lua_candidates,
        native_candidates,
        unresolved_reasons: unresolved,
        affected_candidate_refs: refs,
        apply_available: false,
    }
}

/// Managed PAK provenance bound to the current root identity. Shared by the
/// PM-38 assessment and Whole-MOD registration so both use one authority path.
pub(crate) struct ManagedAnchorEvidence {
    pub(crate) managed_refs: Vec<String>,
    pub(crate) provenance_complete: bool,
    pub(crate) root_identity: Option<String>,
}

pub(crate) fn managed_anchor_evidence<R: Runtime>(
    app: &AppHandle<R>,
    candidate_root: &str,
) -> ManagedAnchorEvidence {
    // PM-33/PM-36 journals bind roots with transaction::NtfsFileIdentity.
    // Reacquire that exact identity through the same helper; B5's FILE_ID_INFO
    // scan identity is separate evidence and is not interchangeable here.
    let root_identity = transaction::open_verified_directory(Path::new(candidate_root))
        .ok()
        .map(|(_, identity)| transaction::identity_string(&identity));
    let mut managed_refs = Vec::new();
    let provenance_complete = match manual_pak_write::existing_transaction_state_directory(app) {
        Ok(Some(state_dir)) => {
            match logic_mod_update::committed_managed_logic_mod_installs(&state_dir) {
                Ok(managed) => {
                    if let Some(identity) = root_identity.as_deref() {
                        managed_refs.extend(managed_target_refs_for_root(
                            &managed,
                            candidate_root,
                            identity,
                        ));
                        true
                    } else {
                        false
                    }
                }
                Err(_) => false,
            }
        }
        Ok(None) => root_identity.is_some(),
        Err(_) => false,
    };
    ManagedAnchorEvidence {
        managed_refs,
        provenance_complete,
        root_identity,
    }
}

#[tauri::command(rename = "assess_logic_mod_bundle")]
pub(crate) fn assess_logic_mod_bundle_command<R: Runtime>(
    app: AppHandle<R>,
    request: AssessLogicModBundleRequest,
) -> Result<impl Serialize, String> {
    let scan = scan_steam_client(ScanRequest {
        candidate_root: request.candidate_root.clone(),
    })?;
    let evidence = managed_anchor_evidence(&app, &request.candidate_root);
    Ok(build_plan(
        &scan.inventory,
        &request.selected_item_id,
        &evidence.managed_refs,
        scan.complete,
        evidence.provenance_complete,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{DetectorResult, RelationshipEvidence};
    use crate::logic_mod_install::CommittedLogicModInstall;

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
    fn inventory(items: Vec<InventoryItem>, roots: Vec<DetectorStatus>) -> InventoryResult {
        let detectors = roots
            .into_iter()
            .enumerate()
            .map(|(i, status)| DetectorResult {
                detector: ["lua", "ue4ss", "unknown"][i].into(),
                status,
                items: vec![],
                diagnostics: vec![],
            })
            .collect();
        InventoryResult {
            complete: true,
            items,
            diagnostics: vec![],
            detectors,
            relationships: Vec::<RelationshipEvidence>::new(),
        }
    }
    const ANCHOR: &str = "Pal\\Content\\Paks\\LogicMods\\Example.pak";
    const ROOT: &str = r"C:\Synthetic\steamapps\common\Palworld";
    const ROOT_IDENTITY: &str = r#"{"volumeSerial":1,"fileId":2,"creationTime":3}"#;

    fn managed_provenance(
        candidate_root: &str,
        root_identity: &str,
        destination_ref: &str,
        current_update_operation_id: Option<&str>,
    ) -> logic_mod_update::ManagedLogicModProvenance {
        logic_mod_update::ManagedLogicModProvenance {
            install: CommittedLogicModInstall {
                operation_id: "pm33-install".into(),
                candidate_root: candidate_root.into(),
                root_identity: root_identity.into(),
                logicmods_identity: "logicmods-identity".into(),
                destination_ref: destination_ref.into(),
                published_identity: "published-identity".into(),
                source_size: 1,
                source_sha256: "00".repeat(32),
            },
            current_update_operation_id: current_update_operation_id.map(str::to_owned),
        }
    }

    #[test]
    fn committed_provenance_with_exact_current_root_identity_grants_pak_only_authority() {
        let inv = inventory(
            vec![
                item("pak", "logic-mod", ANCHOR, "observed"),
                item(
                    "lua",
                    "lua",
                    "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua",
                    "structurally-observed",
                ),
            ],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Complete,
            ],
        );
        let provenance = [managed_provenance(ROOT, ROOT_IDENTITY, ANCHOR, None)];
        let refs = managed_target_refs_for_root(&provenance, ROOT, ROOT_IDENTITY);
        let plan = build_plan(&inv, "pak", &refs, true, true);

        assert_eq!(
            plan.anchor.as_ref().unwrap().managed_authority,
            "PALGUARD_MANAGED_EXACT_PROVENANCE"
        );
        assert_eq!(
            plan.anchor.as_ref().unwrap().mutation_authority,
            "PAK_COMPONENT_ONLY"
        );
        assert_eq!(
            plan.lua_candidates[0].component.managed_authority,
            "NOT_GRANTED"
        );
        assert!(plan
            .unresolved_reasons
            .contains(&"COMPANION_AUTHORITY_NOT_GRANTED".into()));
        assert!(!plan.apply_available);
    }

    #[test]
    fn same_path_with_stale_root_identity_does_not_grant_managed_authority() {
        let inv = inventory(
            vec![item("pak", "logic-mod", ANCHOR, "observed")],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Complete,
            ],
        );
        let provenance = [managed_provenance(
            ROOT,
            r#"{"volumeSerial":1,"fileId":9,"creationTime":3}"#,
            ANCHOR,
            None,
        )];
        let refs = managed_target_refs_for_root(&provenance, ROOT, ROOT_IDENTITY);
        assert!(refs.is_empty());
        let plan = build_plan(&inv, "pak", &refs, true, true);
        assert_eq!(
            plan.anchor.as_ref().unwrap().managed_authority,
            "NOT_GRANTED"
        );
        assert!(plan
            .unresolved_reasons
            .contains(&"PAK_MANAGED_PROVENANCE_NOT_FOUND".into()));
    }

    #[test]
    fn foreign_root_provenance_does_not_grant_managed_authority() {
        let provenance = [managed_provenance(
            r"C:\OtherSynthetic\steamapps\common\Palworld",
            ROOT_IDENTITY,
            ANCHOR,
            None,
        )];
        assert!(managed_target_refs_for_root(&provenance, ROOT, ROOT_IDENTITY).is_empty());
    }

    #[test]
    fn committed_pm36_update_chain_keeps_exact_root_identity_binding() {
        let provenance = [managed_provenance(
            ROOT,
            ROOT_IDENTITY,
            ANCHOR,
            Some("pm36-update"),
        )];
        assert_eq!(
            managed_target_refs_for_root(&provenance, ROOT, ROOT_IDENTITY),
            vec![ANCHOR]
        );
    }

    #[test]
    fn same_name_lua_is_candidate_not_ownership_and_disabled_keeps_key() {
        let inv = inventory(
            vec![
                item(
                    "pak",
                    "logic-mod",
                    "Pal\\Content\\Paks\\LogicMods\\Example.pak.disabled",
                    "observed",
                ),
                item(
                    "lua",
                    "lua",
                    "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua",
                    "structurally-observed",
                ),
            ],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Complete,
            ],
        );
        let plan = build_plan(
            &inv,
            "pak",
            &["Pal\\Content\\Paks\\LogicMods\\Example.pak.disabled".into()],
            true,
            true,
        );
        assert_eq!(plan.anchor.as_ref().unwrap().enabled_state, "disabled");
        assert_eq!(
            plan.lua_candidates[0].relationship,
            "SAME_NAME_BUNDLE_CANDIDATE"
        );
        assert_eq!(
            plan.lua_candidates[0].component.managed_authority,
            "NOT_GRANTED"
        );
        assert!(!plan.apply_available);
    }
    #[test]
    fn mismatch_no_observation_and_unmanaged_anchor_fail_closed() {
        let inv = inventory(
            vec![
                item("pak", "logic-mod", ANCHOR, "observed"),
                item(
                    "lua",
                    "lua",
                    "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Different\\Scripts\\main.lua",
                    "structurally-observed",
                ),
            ],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Complete,
            ],
        );
        let plan = build_plan(&inv, "pak", &[], true, true);
        assert!(plan.lua_candidates.is_empty());
        assert!(plan
            .unresolved_reasons
            .contains(&"WHOLE_MOD_RELATIONSHIP_UNRESOLVED".into()));
        assert!(plan
            .unresolved_reasons
            .contains(&"PAK_MANAGED_PROVENANCE_NOT_FOUND".into()));
        assert_eq!(plan.affected_candidate_refs, vec![ANCHOR]);
        assert!(!plan.apply_available);
    }

    #[test]
    fn unmanaged_same_name_lua_stays_unmanaged_candidate() {
        let inv = inventory(
            vec![
                item("pak", "logic-mod", ANCHOR, "observed"),
                item(
                    "lua",
                    "lua",
                    "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua",
                    "structurally-observed",
                ),
            ],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Complete,
            ],
        );
        let plan = build_plan(&inv, "pak", &[], true, true);
        assert_eq!(
            plan.lua_candidates[0].relationship,
            "SAME_NAME_BUNDLE_CANDIDATE"
        );
        assert_eq!(
            plan.lua_candidates[0].component.managed_authority,
            "NOT_GRANTED"
        );
        assert_eq!(
            plan.anchor.as_ref().unwrap().managed_authority,
            "NOT_GRANTED"
        );
        assert!(plan
            .unresolved_reasons
            .contains(&"PAK_MANAGED_PROVENANCE_NOT_FOUND".into()));
    }

    #[test]
    fn managed_pak_with_no_observed_companion_does_not_claim_absence() {
        let inv = inventory(
            vec![item("pak", "logic-mod", ANCHOR, "observed")],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Complete,
            ],
        );
        let plan = build_plan(&inv, "pak", &[ANCHOR.into()], true, true);
        assert!(plan.lua_candidates.is_empty());
        assert!(plan.native_candidates.is_empty());
        assert!(plan
            .unresolved_reasons
            .contains(&"WHOLE_MOD_RELATIONSHIP_UNRESOLVED".into()));
        assert_eq!(plan.affected_candidate_refs, vec![ANCHOR]);
    }
    #[test]
    fn competing_same_name_candidates_are_ambiguous() {
        let inv = inventory(
            vec![
                item("pak", "logic-mod", ANCHOR, "observed"),
                item(
                    "lua1",
                    "lua",
                    "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua",
                    "structurally-observed",
                ),
                item(
                    "lua2",
                    "lua",
                    "Pal\\Binaries\\Win64\\Mods\\Example\\Scripts\\main.lua",
                    "structurally-observed",
                ),
            ],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Complete,
            ],
        );
        let plan = build_plan(&inv, "pak", &[], true, true);
        assert!(plan
            .unresolved_reasons
            .contains(&"AMBIGUOUS_COMPANION_CANDIDATE".into()));
        assert_eq!(plan.lua_candidates.len(), 2);
    }

    #[test]
    fn ambiguous_ue4ss_roots_keep_lua_relationship_unresolved() {
        let inv = inventory(
            vec![
                item("pak", "logic-mod", ANCHOR, "observed"),
                item(
                    "ue4ss-current",
                    "ue4ss",
                    "Pal\\Binaries\\Win64\\ue4ss",
                    "structurally-observed",
                ),
                item(
                    "ue4ss-legacy",
                    "ue4ss",
                    "Pal\\Binaries\\Win64",
                    "structurally-observed",
                ),
                item(
                    "lua",
                    "lua",
                    "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua",
                    "structurally-observed",
                ),
            ],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Complete,
            ],
        );
        let plan = build_plan(&inv, "pak", &[ANCHOR.into()], true, true);
        assert_eq!(plan.lua_candidates[0].relationship, "UNRESOLVED");
        assert!(plan
            .unresolved_reasons
            .contains(&"AMBIGUOUS_UE4SS_ROOT".into()));
    }
    #[test]
    fn dll_unknown_is_shape_candidate_only_and_incomplete_evidence_blocks() {
        let inv = inventory(
            vec![
                item("pak", "logic-mod", ANCHOR, "observed"),
                item(
                    "ue4ss",
                    "ue4ss",
                    "Pal\\Binaries\\Win64\\ue4ss",
                    "structurally-observed",
                ),
                item(
                    "dll",
                    "unknown",
                    "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\native.dll",
                    "unknown",
                ),
            ],
            vec![
                DetectorStatus::Complete,
                DetectorStatus::Complete,
                DetectorStatus::Incomplete,
            ],
        );
        let plan = build_plan(&inv, "pak", &[], false, true);
        assert_eq!(plan.native_candidates.len(), 1);
        assert_eq!(
            plan.native_candidates[0].component.component_kind,
            "unknown"
        );
        assert!(plan
            .unresolved_reasons
            .contains(&"INCOMPLETE_COMPANION_EVIDENCE".into()));
        assert!(!plan.apply_available);
    }
}
