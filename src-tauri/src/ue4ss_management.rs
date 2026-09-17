//! PM-12G read-only UE4SS package and management assessment.
//!
//! This module intentionally stops at evidence and planning readiness.  It
//! does not create ownership, adoption, update, delete, replace, or rename
//! authority for any UE4SS path.

use crate::inventory::{BoundedObservation, InventoryResult};
use crate::palschema_transaction::{self, PackageEntry};
use crate::prerequisite::{
    InstalledVersionEvidence, PalSchemaReleaseEvidence, Ue4ssRuntimeAcquisition,
};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

const SCHEMA: &str = "palguard.pm12g.ue4ss-management-assessment.v1";
const UPDATE_PLAN_SCHEMA: &str = "palguard.pm12h.ue4ss-update-plan.v1";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssPackageMember {
    pub relative_path: String,
    pub entry_type: String,
    pub uncompressed_size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssOfficialPackageEvidence {
    pub status: String,
    pub repository: String,
    pub release_id: Option<u64>,
    pub tag: Option<String>,
    pub asset_id: Option<u64>,
    pub asset_name: Option<String>,
    pub official_digest: Option<String>,
    pub archive_sha256: Option<String>,
    pub namespace: String,
    pub members: Vec<Ue4ssPackageMember>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssFileClassification {
    pub relative_path: String,
    pub classification: String,
    pub package_member: Option<String>,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssManagementAssessment {
    pub schema: String,
    pub installed: InstalledVersionEvidence,
    pub target_required_ue4ss: Option<String>,
    pub target_status: String,
    pub official_package: Ue4ssOfficialPackageEvidence,
    pub management_source: String,
    pub files: Vec<Ue4ssFileClassification>,
    pub protected_content_count: usize,
    pub unknown_content_count: usize,
    pub assessment: String,
    pub blockers: Vec<String>,
    pub apply_authority: String,
    pub ownership: String,
    pub real_environment_writes: u32,
}

pub(crate) fn inspect_official_package(
    acquisition: Ue4ssRuntimeAcquisition,
) -> Result<Ue4ssOfficialPackageEvidence, String> {
    let entries = palschema_transaction::inspect_bounded_archive_entries(&acquisition.bytes)?;
    let members = entries.into_iter().map(package_member).collect::<Vec<_>>();
    if members.is_empty() || !members.iter().any(|member| member.entry_type == "FILE") {
        return Err("UE4SS runtime archive has no file members".to_owned());
    }
    Ok(Ue4ssOfficialPackageEvidence {
        status: "VERIFIED".to_owned(),
        repository: "Okaetsu/RE-UE4SS".to_owned(),
        release_id: Some(acquisition.release_id),
        tag: Some(acquisition.tag),
        asset_id: Some(acquisition.asset.asset_id),
        asset_name: Some(acquisition.asset.name),
        official_digest: acquisition
            .asset
            .digest
            .and_then(|value| value.strip_prefix("sha256:").map(str::to_owned)),
        archive_sha256: Some(acquisition.archive_sha256),
        namespace: "UE4SS runtime archive".to_owned(),
        members,
        error: None,
    })
}

pub(crate) fn unknown_package(error: impl Into<String>) -> Ue4ssOfficialPackageEvidence {
    Ue4ssOfficialPackageEvidence {
        status: "UNKNOWN".to_owned(),
        repository: "Okaetsu/RE-UE4SS".to_owned(),
        release_id: None,
        tag: None,
        asset_id: None,
        asset_name: None,
        official_digest: None,
        archive_sha256: None,
        namespace: "UE4SS runtime archive".to_owned(),
        members: Vec::new(),
        error: Some(error.into()),
    }
}

/// Select a target only when the installed/identified PalSchema identity maps
/// to exactly one official release.  Latest UE4SS metadata is never used here.
pub(crate) fn target_from_exact_palschema_release(
    releases: &[PalSchemaReleaseEvidence],
    installed_palschema: &InstalledVersionEvidence,
) -> Option<String> {
    let installed = installed_palschema.version.as_deref()?;
    if installed_palschema.state != "VERSION_KNOWN" {
        return None;
    }
    let matches = releases
        .iter()
        .filter(|release| {
            !release.draft
                && !release.prerelease
                && release.repository == "Okaetsu/PalSchema"
                && release.release_id != 0
                && release.tag.eq_ignore_ascii_case(installed)
                && release.asset.as_ref().is_some_and(|asset| {
                    asset.asset_id != 0 && asset.name == format!("PalSchema_{}.zip", release.tag)
                })
                && release
                    .required_ue4ss
                    .as_deref()
                    .is_some_and(valid_identity)
        })
        .collect::<Vec<_>>();
    (matches.len() == 1)
        .then(|| matches[0].required_ue4ss.clone())
        .flatten()
}

fn valid_identity(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

pub(crate) fn assess(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    installed: InstalledVersionEvidence,
    target_required_ue4ss: Option<String>,
    official_package: Ue4ssOfficialPackageEvidence,
) -> Ue4ssManagementAssessment {
    let ue4ss_items = inventory
        .items
        .iter()
        .filter(|item| item.technology_candidate == "ue4ss")
        .collect::<Vec<_>>();
    let roots = ue4ss_items
        .iter()
        .map(|item| normalize(&item.relative_path))
        .collect::<Vec<_>>();
    let duplicate = inventory
        .diagnostics
        .iter()
        .chain(
            inventory
                .detectors
                .iter()
                .filter(|detector| detector.detector == "ue4ss")
                .flat_map(|detector| detector.diagnostics.iter()),
        )
        .any(|diagnostic| diagnostic == "DUPLICATE_LOADER_CANDIDATE" || diagnostic == "AMBIGUOUS");
    let management_source = if ue4ss_items.is_empty() {
        "NOT_DETECTED"
    } else {
        // No target-side marker or package member can grant PalGuard ownership.
        "EXTERNAL_OR_UNKNOWN"
    };

    let package_paths = official_package
        .members
        .iter()
        .map(|member| normalize(&member.relative_path))
        .collect::<HashSet<_>>();
    let mut files = Vec::new();
    let mut seen = HashSet::new();
    for observation in observations
        .iter()
        .filter(|observation| observation.status == "observed")
    {
        let path = normalize(&observation.relative_path);
        let Some(relative) = relative_to_single_root(&path, &roots) else {
            continue;
        };
        if relative.is_empty() || !seen.insert(relative.clone()) {
            continue;
        }
        if is_protected(&relative) {
            files.push(Ue4ssFileClassification {
                relative_path: observation.relative_path.replace('/', "\\"),
                classification: "protected mutable/user content".to_owned(),
                package_member: package_member_for(&relative, &package_paths),
                evidence: "UE4SS settings, loader lists, or Mods namespace is preserved as protected content; package membership does not grant mutation authority.".to_owned(),
            });
        } else if let Some(member) = package_member_for(&relative, &package_paths) {
            files.push(Ue4ssFileClassification {
                relative_path: observation.relative_path.replace('/', "\\"),
                classification: "official-package evidence".to_owned(),
                package_member: Some(member),
                evidence: "The installed relative path matches a member of the bounded official archive manifest; no write/delete/replace authority is inferred.".to_owned(),
            });
        } else {
            files.push(Ue4ssFileClassification {
                relative_path: observation.relative_path.replace('/', "\\"),
                classification: "unknown/external content".to_owned(),
                package_member: None,
                evidence: "The observed path is outside the bounded official package member set and remains untrusted.".to_owned(),
            });
        }
    }
    let protected_content_count = files
        .iter()
        .filter(|file| file.classification == "protected mutable/user content")
        .count();
    let unknown_content_count = files
        .iter()
        .filter(|file| file.classification == "unknown/external content")
        .count();
    let target_status = target_status(&target_required_ue4ss, &installed);
    let mut blockers = Vec::new();
    if target_required_ue4ss.is_none() {
        blockers.push("TARGET_UE4SS_UNKNOWN_FROM_EXACT_PALSCHEMA_RELEASE".to_owned());
    }
    if official_package.status != "VERIFIED" {
        blockers.push("OFFICIAL_RUNTIME_PACKAGE_UNKNOWN".to_owned());
    }
    if installed.state != "VERSION_KNOWN" {
        blockers.push("INSTALLED_UE4SS_VERSION_UNKNOWN".to_owned());
    }
    if roots.len() != 1 || duplicate {
        blockers.push("DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned());
    }
    if unknown_content_count > 0 {
        blockers.push("UNKNOWN_UE4SS_CONTENT".to_owned());
    }
    if target_required_ue4ss
        .as_deref()
        .is_some_and(|target| !official_package_matches_target(&official_package, target))
    {
        blockers.push("OFFICIAL_PACKAGE_TARGET_MISMATCH".to_owned());
    }
    if target_status == "UNKNOWN" {
        blockers.push("UE4SS_TARGET_COMPARISON_UNKNOWN".to_owned());
    }
    blockers.sort();
    blockers.dedup();
    let assessment = if blockers.is_empty() {
        "UE4SS_MANAGEMENT_ASSESSMENT_READY"
    } else if target_required_ue4ss.is_none() || installed.state == "DETECTED_VERSION_UNKNOWN" {
        "UNKNOWN"
    } else {
        "BLOCKED"
    };
    Ue4ssManagementAssessment {
        schema: SCHEMA.to_owned(),
        installed,
        target_required_ue4ss,
        target_status,
        official_package,
        management_source: management_source.to_owned(),
        files,
        protected_content_count,
        unknown_content_count,
        assessment: assessment.to_owned(),
        blockers,
        apply_authority: "NOT_GRANTED".to_owned(),
        ownership: "NOT_GRANTED".to_owned(),
        real_environment_writes: 0,
    }
}

fn package_member(entry: PackageEntry) -> Ue4ssPackageMember {
    Ue4ssPackageMember {
        relative_path: entry.relative_path,
        entry_type: entry.entry_type,
        uncompressed_size: entry.uncompressed_size,
        sha256: entry.sha256,
    }
}

fn target_status(target: &Option<String>, installed: &InstalledVersionEvidence) -> String {
    match (
        target.as_deref(),
        installed.state.as_str(),
        installed.version.as_deref(),
    ) {
        (Some(target), "VERSION_KNOWN", Some(installed))
            if target.eq_ignore_ascii_case(installed) =>
        {
            "MATCH".to_owned()
        }
        (Some(_), "VERSION_KNOWN", Some(_)) => "CHANGE_REQUIRED".to_owned(),
        _ => "UNKNOWN".to_owned(),
    }
}

fn official_package_matches_target(package: &Ue4ssOfficialPackageEvidence, target: &str) -> bool {
    let target = target.to_ascii_lowercase();
    package
        .tag
        .as_deref()
        .is_some_and(|tag| tag.eq_ignore_ascii_case(target.as_str()))
        || package
            .asset_name
            .as_deref()
            .is_some_and(|name| name.to_ascii_lowercase().contains(&target))
}

fn relative_to_single_root(path: &str, roots: &[String]) -> Option<String> {
    if roots.len() != 1 {
        return None;
    }
    let root = roots.first()?;
    if path == root {
        return Some(String::new());
    }
    path.strip_prefix(&(root.clone() + "\\")).map(str::to_owned)
}

fn is_protected(relative: &str) -> bool {
    let folded = relative.to_ascii_lowercase();
    folded == "ue4ss-settings.ini"
        || folded == "mods.txt"
        || folded == "mods.json"
        || folded == "mods"
        || folded.starts_with("mods\\")
}

fn package_member_for(relative: &str, package_paths: &HashSet<String>) -> Option<String> {
    if package_paths.contains(relative) {
        return Some(relative.to_owned());
    }
    let mut parts = relative.splitn(2, '\\');
    let _prefix = parts.next()?;
    let suffix = parts.next()?;
    package_paths.contains(suffix).then(|| suffix.to_owned())
}

fn normalize(value: &str) -> String {
    value
        .replace('/', "\\")
        .trim_matches('\\')
        .to_ascii_lowercase()
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssSelectedPalSchemaRelease {
    pub release_id: u64,
    pub tag: String,
    pub required_ue4ss: String,
    pub asset_id: u64,
    pub asset_name: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssTargetPackage {
    pub release_id: Option<u64>,
    pub tag: Option<String>,
    pub asset_id: Option<u64>,
    pub asset_name: Option<String>,
    pub archive_sha256: Option<String>,
    pub members: Vec<Ue4ssPackageMember>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssCurrentState {
    pub root_ref: String,
    pub installed: InstalledVersionEvidence,
    pub management_source: String,
    pub observed_file_count: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssUpdateOperation {
    pub action: String,
    pub relative_path: String,
    pub current_sha256: Option<String>,
    pub target_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssExpectedPostState {
    pub relative_path: String,
    pub state: String,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssUpdatePlan {
    pub schema: String,
    pub selected_pal_schema_release: Option<Ue4ssSelectedPalSchemaRelease>,
    pub target_ue4ss: Ue4ssTargetPackage,
    pub current_ue4ss: Ue4ssCurrentState,
    pub root_ref: String,
    pub root_identity: Option<String>,
    pub plan_status: String,
    pub operations: Vec<Ue4ssUpdateOperation>,
    pub affected_targets: Vec<String>,
    pub backup_candidate_refs: Vec<String>,
    pub protected_refs: Vec<String>,
    pub unknown_refs: Vec<String>,
    pub expected_post_state: Vec<Ue4ssExpectedPostState>,
    pub blockers: Vec<String>,
    pub fresh_assessment: Ue4ssManagementAssessment,
    pub apply_authority: String,
    pub ownership: String,
    pub approval_token_generated: bool,
    pub transaction_started: bool,
    pub real_environment_writes: u32,
}

pub(crate) fn select_exact_palschema_release(
    releases: &[PalSchemaReleaseEvidence],
    release_id: u64,
) -> Result<Ue4ssSelectedPalSchemaRelease, String> {
    let matches = releases
        .iter()
        .filter(|release| {
            !release.draft
                && !release.prerelease
                && release.repository == "Okaetsu/PalSchema"
                && release.release_id == release_id
                && release.asset.as_ref().is_some_and(|asset| {
                    asset.asset_id != 0 && asset.name == format!("PalSchema_{}.zip", release.tag)
                })
        })
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err("TARGET_PALSCHEMA_RELEASE_UNKNOWN".to_owned());
    }
    let release = matches[0];
    let required_ue4ss = release
        .required_ue4ss
        .as_deref()
        .filter(|value| valid_identity(value))
        .ok_or_else(|| "TARGET_REQUIRED_UE4SS_UNKNOWN".to_owned())?;
    let asset = release
        .asset
        .as_ref()
        .ok_or_else(|| "TARGET_PALSCHEMA_RELEASE_UNKNOWN".to_owned())?;
    Ok(Ue4ssSelectedPalSchemaRelease {
        release_id: release.release_id,
        tag: release.tag.clone(),
        required_ue4ss: required_ue4ss.to_owned(),
        asset_id: asset.asset_id,
        asset_name: asset.name.clone(),
    })
}

struct CurrentObservedFile<'a> {
    observation: &'a BoundedObservation,
    display_path: String,
}

pub(crate) fn build_update_plan(
    root: &Path,
    root_ref: &str,
    root_identity: Option<String>,
    scan_complete: bool,
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    installed: InstalledVersionEvidence,
    selected: Ue4ssSelectedPalSchemaRelease,
    official_package: Ue4ssOfficialPackageEvidence,
    fresh_assessment: Ue4ssManagementAssessment,
) -> Ue4ssUpdatePlan {
    let roots = inventory
        .items
        .iter()
        .filter(|item| item.technology_candidate == "ue4ss")
        .map(|item| normalize(&item.relative_path))
        .collect::<Vec<_>>();
    let duplicate = inventory
        .diagnostics
        .iter()
        .chain(
            inventory
                .detectors
                .iter()
                .filter(|detector| detector.detector == "ue4ss")
                .flat_map(|detector| detector.diagnostics.iter()),
        )
        .any(|diagnostic| diagnostic == "DUPLICATE_LOADER_CANDIDATE" || diagnostic == "AMBIGUOUS");
    let root_locator = roots
        .first()
        .cloned()
        .unwrap_or_else(|| root_ref.to_owned());
    let mut blockers = Vec::new();
    if roots.iter().any(|root| safe_member_path(root).is_none()) {
        blockers.push("UNSAFE_UE4SS_ROOT_MAPPING".to_owned());
    }
    if !scan_complete {
        blockers.push("FRESH_SCAN_INCOMPLETE".to_owned());
    }
    if roots.len() != 1 || duplicate {
        blockers.push("DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned());
    }
    if official_package.status != "VERIFIED"
        || official_package.release_id.is_none()
        || official_package.asset_id.is_none()
        || !official_package
            .tag
            .as_deref()
            .is_some_and(|tag| tag.eq_ignore_ascii_case(&selected.required_ue4ss))
    {
        blockers.push("OFFICIAL_UE4SS_TARGET_UNKNOWN".to_owned());
    }
    if official_package
        .members
        .iter()
        .all(|member| member.entry_type != "FILE")
    {
        blockers.push("OFFICIAL_UE4SS_TARGET_UNKNOWN".to_owned());
    }

    let mut current = BTreeMap::<String, CurrentObservedFile<'_>>::new();
    for observation in observations
        .iter()
        .filter(|observation| observation.status == "observed")
    {
        let Some(relative) =
            relative_to_single_root(&normalize(&observation.relative_path), &roots)
        else {
            continue;
        };
        if relative.is_empty() {
            continue;
        }
        let Some(relative) = safe_member_path(&relative) else {
            blockers.push("UNSAFE_UE4SS_CURRENT_MAPPING".to_owned());
            continue;
        };
        let raw_path = observation.relative_path.replace('/', "\\");
        let display_path = raw_path
            .get(roots.first().map_or(0, |root| root.len().saturating_add(1))..)
            .unwrap_or(&relative)
            .to_owned();
        if current
            .insert(
                relative.clone(),
                CurrentObservedFile {
                    observation,
                    display_path,
                },
            )
            .is_some()
        {
            blockers.push("DUPLICATE_NORMALIZED_UE4SS_TARGET".to_owned());
        }
    }

    let mut target_files = BTreeMap::<String, &Ue4ssPackageMember>::new();
    for member in &official_package.members {
        if member.entry_type == "FILE" && !valid_digest(&member.sha256) {
            blockers.push("OFFICIAL_UE4SS_TARGET_UNKNOWN".to_owned());
            continue;
        }
        let Some(relative) = safe_member_path(&member.relative_path) else {
            blockers.push("UNSAFE_UE4SS_TARGET_MEMBER".to_owned());
            continue;
        };
        if target_files.insert(relative, member).is_some() {
            blockers.push("DUPLICATE_NORMALIZED_UE4SS_TARGET".to_owned());
        }
    }

    let mut operations = Vec::new();
    let mut protected_refs = Vec::new();
    let mut unknown_refs = Vec::new();
    for (relative, observed) in &current {
        if is_protected(relative) {
            protected_refs.push(observed.display_path.clone());
            operations.push(Ue4ssUpdateOperation {
                action: "PRESERVE_PROTECTED".to_owned(),
                relative_path: observed.display_path.clone(),
                current_sha256: None,
                target_sha256: None,
            });
        } else if !target_files.contains_key(relative) {
            unknown_refs.push(observed.display_path.clone());
            operations.push(Ue4ssUpdateOperation {
                action: "PRESERVE_UNKNOWN".to_owned(),
                relative_path: observed.display_path.clone(),
                current_sha256: None,
                target_sha256: None,
            });
        }
    }

    for (relative, member) in &target_files {
        let display = member.relative_path.replace('/', "\\");
        if is_protected(relative) {
            continue;
        }
        if member.entry_type != "FILE" {
            if current
                .get(relative)
                .is_some_and(|observed| observed.observation.kind != "directory")
            {
                blockers.push("UNSAFE_UE4SS_TARGET_MEMBER".to_owned());
            }
            continue;
        }
        let current_digest = match current.get(relative) {
            None => {
                if !scan_complete {
                    blockers.push("FRESH_SCAN_INCOMPLETE".to_owned());
                    continue;
                }
                operations.push(Ue4ssUpdateOperation {
                    action: "ADD".to_owned(),
                    relative_path: display,
                    current_sha256: None,
                    target_sha256: Some(member.sha256.clone()),
                });
                continue;
            }
            Some(observed) if observed.observation.kind == "directory" => {
                blockers.push("UNSAFE_UE4SS_TARGET_MEMBER".to_owned());
                continue;
            }
            Some(observed) => {
                match crate::transaction::read_only_file_digest(
                    &root.join(&observed.observation.relative_path),
                ) {
                    Ok((size, digest)) if size == observed.observation.byte_size => digest,
                    Ok(_) => {
                        blockers.push("CURRENT_UE4SS_FILE_CHANGED_DURING_PREVIEW".to_owned());
                        continue;
                    }
                    Err(_) => {
                        blockers.push("CURRENT_UE4SS_FILE_HASH_UNKNOWN".to_owned());
                        continue;
                    }
                }
            }
        };
        let action = if current_digest.eq_ignore_ascii_case(&member.sha256) {
            "KEEP"
        } else {
            "REPLACE"
        };
        operations.push(Ue4ssUpdateOperation {
            action: action.to_owned(),
            relative_path: display,
            current_sha256: Some(current_digest),
            target_sha256: Some(member.sha256.clone()),
        });
    }

    protected_refs.sort();
    protected_refs.dedup();
    unknown_refs.sort();
    unknown_refs.dedup();
    operations.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    blockers.sort();
    blockers.dedup();
    let affected_targets = operations
        .iter()
        .filter(|operation| matches!(operation.action.as_str(), "ADD" | "REPLACE"))
        .map(|operation| operation.relative_path.clone())
        .collect::<Vec<_>>();
    let backup_candidate_refs = operations
        .iter()
        .filter(|operation| operation.action == "REPLACE")
        .map(|operation| operation.relative_path.clone())
        .collect::<Vec<_>>();
    let mut expected_post_state = target_files
        .values()
        .filter(|member| {
            member.entry_type == "FILE" && !is_protected(&normalize(&member.relative_path))
        })
        .map(|member| Ue4ssExpectedPostState {
            relative_path: member.relative_path.replace('/', "\\"),
            state: "TARGET_PACKAGE".to_owned(),
            sha256: Some(member.sha256.clone()),
        })
        .collect::<Vec<_>>();
    expected_post_state.extend(protected_refs.iter().map(|path| Ue4ssExpectedPostState {
        relative_path: path.clone(),
        state: "PRESERVED_PROTECTED".to_owned(),
        sha256: None,
    }));
    expected_post_state.extend(unknown_refs.iter().map(|path| Ue4ssExpectedPostState {
        relative_path: path.clone(),
        state: "PRESERVED_UNKNOWN".to_owned(),
        sha256: None,
    }));
    expected_post_state.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    let plan_status = if !blockers.is_empty() {
        "UE4SS_UPDATE_PLAN_BLOCKED"
    } else if affected_targets.is_empty() {
        "UE4SS_UPDATE_PLAN_NO_CHANGE"
    } else {
        "UE4SS_UPDATE_PLAN_READY"
    };
    Ue4ssUpdatePlan {
        schema: UPDATE_PLAN_SCHEMA.to_owned(),
        selected_pal_schema_release: Some(selected),
        target_ue4ss: Ue4ssTargetPackage {
            release_id: official_package.release_id,
            tag: official_package.tag,
            asset_id: official_package.asset_id,
            asset_name: official_package.asset_name,
            archive_sha256: official_package.archive_sha256,
            members: official_package.members,
        },
        current_ue4ss: Ue4ssCurrentState {
            root_ref: root_locator,
            installed,
            management_source: fresh_assessment.management_source.clone(),
            observed_file_count: current.len(),
        },
        root_ref: root_ref.to_owned(),
        root_identity,
        plan_status: plan_status.to_owned(),
        operations,
        affected_targets,
        backup_candidate_refs,
        protected_refs,
        unknown_refs,
        expected_post_state,
        blockers,
        fresh_assessment,
        apply_authority: "NOT_GRANTED".to_owned(),
        ownership: "NOT_GRANTED".to_owned(),
        approval_token_generated: false,
        transaction_started: false,
        real_environment_writes: 0,
    }
}

fn safe_member_path(value: &str) -> Option<String> {
    let normalized = value.replace('/', "\\");
    if normalized.is_empty()
        || normalized.contains('\0')
        || normalized.starts_with(['\\', '/'])
        || normalized.contains(':')
        || normalized
            .split('\\')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return None;
    }
    Some(normalized.to_ascii_lowercase())
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(crate) fn blocked_update_plan(
    root_ref: &str,
    installed: InstalledVersionEvidence,
    fresh_assessment: Ue4ssManagementAssessment,
    blocker: impl Into<String>,
) -> Ue4ssUpdatePlan {
    Ue4ssUpdatePlan {
        schema: UPDATE_PLAN_SCHEMA.to_owned(),
        selected_pal_schema_release: None,
        target_ue4ss: Ue4ssTargetPackage {
            release_id: None,
            tag: None,
            asset_id: None,
            asset_name: None,
            archive_sha256: None,
            members: Vec::new(),
        },
        current_ue4ss: Ue4ssCurrentState {
            root_ref: root_ref.to_owned(),
            installed,
            management_source: fresh_assessment.management_source.clone(),
            observed_file_count: 0,
        },
        root_ref: root_ref.to_owned(),
        root_identity: None,
        plan_status: "UE4SS_UPDATE_PLAN_BLOCKED".to_owned(),
        operations: Vec::new(),
        affected_targets: Vec::new(),
        backup_candidate_refs: Vec::new(),
        protected_refs: Vec::new(),
        unknown_refs: Vec::new(),
        expected_post_state: Vec::new(),
        blockers: vec![blocker.into()],
        fresh_assessment,
        apply_authority: "NOT_GRANTED".to_owned(),
        ownership: "NOT_GRANTED".to_owned(),
        approval_token_generated: false,
        transaction_started: false,
        real_environment_writes: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{DetectorResult, DetectorStatus, InventoryItem};
    use sha2::Digest;
    use std::fs::{self, OpenOptions};
    use std::io::Write;

    fn installed(state: &str, version: Option<&str>) -> InstalledVersionEvidence {
        InstalledVersionEvidence {
            state: state.to_owned(),
            version: version.map(str::to_owned),
            evidence: vec!["bounded evidence".to_owned()],
        }
    }

    fn inventory(path: &str, diagnostics: Vec<String>) -> InventoryResult {
        InventoryResult {
            complete: true,
            items: vec![InventoryItem {
                id: "ue4ss:test".to_owned(),
                technology_candidate: "ue4ss".to_owned(),
                relative_path: path.to_owned(),
                kind: "directory".to_owned(),
                validation_state: "candidate".to_owned(),
                evidence_summary: "layout".to_owned(),
                diagnostics: Vec::new(),
            }],
            diagnostics,
            detectors: vec![DetectorResult {
                detector: "ue4ss".to_owned(),
                status: DetectorStatus::Complete,
                items: Vec::new(),
                diagnostics: Vec::new(),
            }],
            relationships: Vec::new(),
        }
    }

    fn package() -> Ue4ssOfficialPackageEvidence {
        Ue4ssOfficialPackageEvidence {
            status: "VERIFIED".to_owned(),
            repository: "Okaetsu/RE-UE4SS".to_owned(),
            release_id: Some(1),
            tag: Some("2281fa31".to_owned()),
            asset_id: Some(2),
            asset_name: Some("UE4SS-Palworld-g2281fa31.zip".to_owned()),
            official_digest: None,
            archive_sha256: Some("a".repeat(64)),
            namespace: "UE4SS runtime archive".to_owned(),
            members: vec![Ue4ssPackageMember {
                relative_path: "ue4ss.dll".to_owned(),
                entry_type: "FILE".to_owned(),
                uncompressed_size: 1,
                sha256: "b".repeat(64),
            }],
            error: None,
        }
    }

    fn digest(bytes: &[u8]) -> String {
        format!("{:x}", sha2::Sha256::digest(bytes))
    }

    fn selected() -> Ue4ssSelectedPalSchemaRelease {
        Ue4ssSelectedPalSchemaRelease {
            release_id: 1,
            tag: "0.6.71".to_owned(),
            required_ue4ss: "2281fa31".to_owned(),
            asset_id: 2,
            asset_name: "PalSchema_0.6.71.zip".to_owned(),
        }
    }

    fn package_with_members(members: Vec<Ue4ssPackageMember>) -> Ue4ssOfficialPackageEvidence {
        Ue4ssOfficialPackageEvidence {
            status: "VERIFIED".to_owned(),
            repository: "Okaetsu/RE-UE4SS".to_owned(),
            release_id: Some(3),
            tag: Some("2281fa31".to_owned()),
            asset_id: Some(4),
            asset_name: Some("UE4SS-Palworld-g2281fa31.zip".to_owned()),
            official_digest: None,
            archive_sha256: Some("c".repeat(64)),
            namespace: "UE4SS runtime archive".to_owned(),
            members,
            error: None,
        }
    }

    fn member(path: &str, bytes: &[u8]) -> Ue4ssPackageMember {
        Ue4ssPackageMember {
            relative_path: path.to_owned(),
            entry_type: "FILE".to_owned(),
            uncompressed_size: bytes.len() as u64,
            sha256: digest(bytes),
        }
    }

    fn write_test_file(path: &std::path::Path, bytes: &[u8]) {
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(path)
            .expect("synthetic test file");
        file.write_all(bytes).expect("synthetic test bytes");
    }

    #[test]
    fn target_requires_exact_palschema_release_identity() {
        let releases = vec![PalSchemaReleaseEvidence {
            repository: "Okaetsu/PalSchema".to_owned(),
            release_id: 1,
            tag: "0.6.71".to_owned(),
            required_ue4ss: Some("2281fa31".to_owned()),
            published_at: None,
            draft: false,
            prerelease: false,
            asset: Some(crate::prerequisite::PalSchemaAssetEvidence {
                asset_id: 2,
                name: "PalSchema_0.6.71.zip".to_owned(),
                size: 1,
                digest: None,
                download_url: "https://github.com/Okaetsu/PalSchema/releases/download/0.6.71/PalSchema_0.6.71.zip".to_owned(),
            }),
        }];
        assert_eq!(
            target_from_exact_palschema_release(
                &releases,
                &installed("VERSION_KNOWN", Some("0.6.71"))
            ),
            Some("2281fa31".to_owned())
        );
        assert_eq!(
            target_from_exact_palschema_release(
                &releases,
                &installed("DETECTED_VERSION_UNKNOWN", None)
            ),
            None
        );
    }

    #[test]
    fn protected_content_wins_over_package_members_and_unknown_blocks_ready() {
        let observations = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss".to_owned(),
                byte_size: 1,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss".to_owned(),
                byte_size: 1,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\extra.dll".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss".to_owned(),
                byte_size: 1,
            },
        ];
        let result = assess(
            &inventory("Pal\\Binaries\\Win64\\ue4ss", Vec::new()),
            &observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            Some("2281fa31".to_owned()),
            package(),
        );
        assert_eq!(result.management_source, "EXTERNAL_OR_UNKNOWN");
        assert_eq!(result.assessment, "BLOCKED");
        assert_eq!(result.protected_content_count, 1);
        assert_eq!(result.unknown_content_count, 1);
        assert_eq!(
            result.files[0].classification,
            "protected mutable/user content"
        );
    }

    #[test]
    fn duplicate_loader_is_fail_closed_without_mutation_authority() {
        let result = assess(
            &inventory(
                "Pal\\Binaries\\Win64",
                vec!["DUPLICATE_LOADER_CANDIDATE".to_owned()],
            ),
            &[],
            installed("VERSION_KNOWN", Some("2281fa31")),
            Some("2281fa31".to_owned()),
            package(),
        );
        assert_eq!(result.assessment, "BLOCKED");
        assert_eq!(result.apply_authority, "NOT_GRANTED");
        assert_eq!(result.ownership, "NOT_GRANTED");
        assert_eq!(result.real_environment_writes, 0);
    }

    #[test]
    fn update_plan_is_exact_and_preserves_protected_and_unknown_content() {
        let root = std::env::temp_dir().join(format!("palguard-pm12h-{}", std::process::id()));
        let ue4ss_root = root.join("Pal\\Binaries\\Win64\\ue4ss");
        fs::create_dir_all(&ue4ss_root).expect("synthetic plan root");
        write_test_file(&ue4ss_root.join("ue4ss.dll"), b"old");
        write_test_file(&ue4ss_root.join("UE4SS-settings.ini"), b"user");
        write_test_file(&ue4ss_root.join("extra.dll"), b"external");
        let observations = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\ue4ss.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 3,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 4,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\extra.dll".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 8,
            },
        ];
        let package = package_with_members(vec![
            member("ue4ss.dll", b"new"),
            member("new.dll", b"new target"),
            member("UE4SS-settings.ini", b"official default"),
        ]);
        let inventory = inventory("Pal\\Binaries\\Win64\\ue4ss", Vec::new());
        let assessment = assess(
            &inventory,
            &observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            Some("2281fa31".to_owned()),
            package.clone(),
        );
        let plan = build_update_plan(
            &root,
            "C:\\Palworld",
            None,
            true,
            &inventory,
            &observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            selected(),
            package,
            assessment,
        );
        assert_eq!(
            plan.plan_status, "UE4SS_UPDATE_PLAN_READY",
            "{:?}",
            plan.blockers
        );
        assert_eq!(plan.backup_candidate_refs, vec!["ue4ss.dll"]);
        assert_eq!(plan.affected_targets, vec!["new.dll", "ue4ss.dll"]);
        assert!(plan.operations.iter().any(
            |operation| operation.action == "REPLACE" && operation.relative_path == "ue4ss.dll"
        ));
        assert!(plan
            .operations
            .iter()
            .any(|operation| operation.action == "ADD" && operation.relative_path == "new.dll"));
        assert!(plan.operations.iter().any(|operation| {
            operation.action == "PRESERVE_PROTECTED"
                && operation.relative_path == "UE4SS-settings.ini"
        }));
        assert!(plan.operations.iter().any(|operation| {
            operation.action == "PRESERVE_UNKNOWN" && operation.relative_path == "extra.dll"
        }));
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
        assert_eq!(plan.real_environment_writes, 0);
        assert!(plan
            .expected_post_state
            .iter()
            .any(|entry| entry.relative_path == "extra.dll" && entry.state == "PRESERVED_UNKNOWN"));
    }

    #[test]
    fn update_plan_blocks_duplicate_root_and_hash_failure_without_authority() {
        let inventory = inventory(
            "Pal\\Binaries\\Win64",
            vec!["DUPLICATE_LOADER_CANDIDATE".to_owned()],
        );
        let observations = vec![BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\ue4ss.dll".to_owned(),
            kind: "native-loader".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: 1,
        }];
        let package = package_with_members(vec![member("ue4ss.dll", b"target")]);
        let assessment = assess(
            &inventory,
            &observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            Some("2281fa31".to_owned()),
            package.clone(),
        );
        let plan = build_update_plan(
            Path::new("C:\\missing-palworld"),
            "C:\\missing-palworld",
            None,
            true,
            &inventory,
            &observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            selected(),
            package,
            assessment,
        );
        assert_eq!(plan.plan_status, "UE4SS_UPDATE_PLAN_BLOCKED");
        assert!(plan
            .blockers
            .contains(&"DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned()));
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
        assert_eq!(plan.real_environment_writes, 0);
    }

    #[test]
    fn update_plan_reports_no_change_when_all_unprotected_members_match() {
        let root =
            std::env::temp_dir().join(format!("palguard-pm12h-no-change-{}", std::process::id()));
        let ue4ss_root = root.join("Pal\\Binaries\\Win64\\ue4ss");
        fs::create_dir_all(&ue4ss_root).expect("synthetic no-change root");
        write_test_file(&ue4ss_root.join("ue4ss.dll"), b"same");
        let observations = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\ue4ss.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 4,
            },
        ];
        let package = package_with_members(vec![member("ue4ss.dll", b"same")]);
        let inventory = inventory("Pal\\Binaries\\Win64\\ue4ss", Vec::new());
        let assessment = assess(
            &inventory,
            &observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            Some("2281fa31".to_owned()),
            package.clone(),
        );
        let plan = build_update_plan(
            &root,
            "C:\\Palworld",
            None,
            true,
            &inventory,
            &observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            selected(),
            package,
            assessment,
        );
        assert_eq!(
            plan.plan_status, "UE4SS_UPDATE_PLAN_NO_CHANGE",
            "{:?}",
            plan.blockers
        );
        assert!(plan
            .operations
            .iter()
            .any(|operation| operation.action == "KEEP"));
        assert!(plan.affected_targets.is_empty());
        assert!(plan.backup_candidate_refs.is_empty());
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
        assert_eq!(plan.real_environment_writes, 0);
    }

    #[test]
    fn selected_release_binding_rejects_unknown_and_missing_required_identity() {
        let mut release = PalSchemaReleaseEvidence {
            repository: "Okaetsu/PalSchema".to_owned(),
            release_id: 1,
            tag: "0.6.71".to_owned(),
            required_ue4ss: None,
            published_at: None,
            draft: false,
            prerelease: false,
            asset: Some(crate::prerequisite::PalSchemaAssetEvidence {
                asset_id: 2,
                name: "PalSchema_0.6.71.zip".to_owned(),
                size: 1,
                digest: None,
                download_url: "https://github.com/Okaetsu/PalSchema/releases/download/0.6.71/PalSchema_0.6.71.zip".to_owned(),
            }),
        };
        assert_eq!(
            select_exact_palschema_release(&[release.clone()], 9).unwrap_err(),
            "TARGET_PALSCHEMA_RELEASE_UNKNOWN"
        );
        assert_eq!(
            select_exact_palschema_release(&[release.clone()], 1).unwrap_err(),
            "TARGET_REQUIRED_UE4SS_UNKNOWN"
        );
        release.required_ue4ss = Some("2281fa31".to_owned());
        assert_eq!(
            select_exact_palschema_release(&[release], 1)
                .expect("exact release")
                .required_ue4ss,
            "2281fa31"
        );
    }

    #[test]
    fn unsafe_archive_member_is_blocked_closed() {
        assert!(safe_member_path("..\\outside.dll").is_none());
        assert!(safe_member_path("C:\\outside.dll").is_none());
        assert!(safe_member_path("/outside.dll").is_none());
    }
}
