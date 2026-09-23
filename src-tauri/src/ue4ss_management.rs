//! PM-12G read-only UE4SS package and management assessment.
//!
//! This module intentionally stops at evidence and planning readiness.  It
//! does not create ownership, adoption, update, delete, replace, or rename
//! authority for any UE4SS path.

use crate::inventory::{BoundedObservation, DetectorStatus, InventoryResult};
use crate::palschema_transaction::{self, PackageEntry};
use crate::prerequisite::{
    InstalledVersionEvidence, PalSchemaReleaseEvidence, Ue4ssRuntimeAcquisition,
};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

const SCHEMA: &str = "palguard.pm12g.ue4ss-management-assessment.v1";
const UPDATE_PLAN_SCHEMA: &str = "palguard.pm12h.ue4ss-update-plan.v1";
const CURRENT_UE4SS_ROOT: &str = "pal\\binaries\\win64\\ue4ss";
const LEGACY_UE4SS_ROOT: &str = "pal\\binaries\\win64";
const SUPPORTED_PROXY_PATH: &str = "pal\\binaries\\win64\\dwmapi.dll";
const NATIVEMODS_UE4SS_ROOT: &str = "pal\\binaries\\win64\\mods\\nativemods\\ue4ss";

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
pub(crate) struct Ue4ssAmbiguousCandidate {
    pub root_ref: String,
    pub classification: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssCompositeLayoutCorrelation {
    pub status: String,
    pub release_tag: Option<String>,
    pub legacy_core_qualification: Ue4ssCoreCandidateQualification,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssCoreCandidateQualification {
    pub relative_path: String,
    pub status: String,
    pub comparison_target_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssManagementAssessment {
    pub schema: String,
    pub installed: InstalledVersionEvidence,
    pub target_required_ue4ss: Option<String>,
    pub target_status: String,
    pub official_package: Ue4ssOfficialPackageEvidence,
    pub package_identity: Ue4ssPackageIdentityAssessment,
    pub management_source: String,
    pub files: Vec<Ue4ssFileClassification>,
    pub ambiguous_candidates: Vec<Ue4ssAmbiguousCandidate>,
    pub composite_layout_correlation: Ue4ssCompositeLayoutCorrelation,
    pub protected_content_count: usize,
    pub unknown_content_count: usize,
    pub assessment: String,
    pub blockers: Vec<String>,
    pub apply_authority: String,
    pub ownership: String,
    pub real_environment_writes: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssPackageIdentityAssessment {
    pub status: String,
    pub members: Vec<Ue4ssPackageIdentityMemberAssessment>,
    pub manifest_issues: Vec<Ue4ssPackageIdentityManifestIssue>,
    pub evidence_issues: Vec<String>,
    pub placement_qualification: Option<Ue4ssMemberPlacementQualification>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssMemberPlacementQualification {
    pub relative_path: String,
    pub current_placement: String,
    pub legacy_placement: String,
    pub functional_role: String,
    pub sdk_generator_meaning: String,
    pub loader_runtime_impact: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssPackageIdentityMemberAssessment {
    pub relative_path: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssPackageIdentityManifestIssue {
    pub relative_path: String,
    pub status: String,
}

fn composite_not_applicable() -> Ue4ssCompositeLayoutCorrelation {
    Ue4ssCompositeLayoutCorrelation {
        status: "NOT_APPLICABLE".to_owned(),
        release_tag: None,
        legacy_core_qualification: unverifiable_legacy_core(),
        evidence: Vec::new(),
    }
}

fn composite_unresolved(reason: impl Into<String>) -> Ue4ssCompositeLayoutCorrelation {
    Ue4ssCompositeLayoutCorrelation {
        status: "UNRESOLVED".to_owned(),
        release_tag: None,
        legacy_core_qualification: unverifiable_legacy_core(),
        evidence: vec![reason.into()],
    }
}

fn unverifiable_legacy_core() -> Ue4ssCoreCandidateQualification {
    Ue4ssCoreCandidateQualification {
        relative_path: "Pal\\Binaries\\Win64\\UE4SS.dll".to_owned(),
        status: "UNVERIFIABLE".to_owned(),
        comparison_target_tag: None,
    }
}

fn qualify_legacy_core_candidate(
    package_install_base: &Path,
    observations: &[BoundedObservation],
    official_package: &Ue4ssOfficialPackageEvidence,
    core_member: &Ue4ssPackageMember,
    tag: &str,
) -> Ue4ssCoreCandidateQualification {
    let mut qualification = unverifiable_legacy_core();
    let legacy_path = normalize(&format!("{LEGACY_UE4SS_ROOT}\\UE4SS.dll"));
    let mut candidates = observations
        .iter()
        .filter(|observation| normalize(&observation.relative_path) == legacy_path);
    let Some(observation) = candidates.next() else {
        return qualification;
    };
    if candidates.next().is_some()
        || observation.status != "observed"
        || !matches!(observation.kind.as_str(), "file" | "native-loader")
        || official_package.status != "VERIFIED"
        || verified_official_package_tag(official_package) != Some(tag)
    {
        return qualification;
    }

    qualification.comparison_target_tag = Some(tag.to_owned());
    let path = package_install_base.join("UE4SS.dll");
    match crate::transaction::read_only_file_digest(&path) {
        Err(_) => qualification.status = "READ_FAILED".to_owned(),
        Ok((size, _)) if size != core_member.uncompressed_size => {
            qualification.status = "SIZE_MISMATCH_OFFICIAL_CORE".to_owned();
        }
        Ok((_, digest)) if !digest.eq_ignore_ascii_case(&core_member.sha256) => {
            qualification.status = "DIGEST_MISMATCH_OFFICIAL_CORE".to_owned();
        }
        Ok(_) => qualification.status = "MATCH_OFFICIAL_CORE".to_owned(),
    }
    qualification
}

fn ambiguous_candidate_classification(root: &str) -> String {
    match normalize(root).as_str() {
        CURRENT_UE4SS_ROOT => "current UE4SS layout candidate".to_owned(),
        LEGACY_UE4SS_ROOT => "legacy UE4SS layout candidate".to_owned(),
        NATIVEMODS_UE4SS_ROOT => "NativeMods UE4SS path candidate".to_owned(),
        _ => "UE4SS detector candidate".to_owned(),
    }
}

fn ambiguous_candidates(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    duplicate: bool,
) -> Vec<Ue4ssAmbiguousCandidate> {
    if !duplicate {
        return Vec::new();
    }

    let mut candidates = inventory
        .items
        .iter()
        .filter(|item| item.technology_candidate == "ue4ss")
        .map(|item| {
            let root_ref = item.relative_path.replace('/', "\\");
            Ue4ssAmbiguousCandidate {
                classification: ambiguous_candidate_classification(&root_ref),
                evidence: crate::inventory::ue4ss_candidate_evidence(observations, &root_ref),
                root_ref,
            }
        })
        .collect::<Vec<_>>();

    let native_mods_evidence =
        crate::inventory::ue4ss_candidate_evidence(observations, NATIVEMODS_UE4SS_ROOT);
    if !native_mods_evidence.is_empty()
        && !candidates
            .iter()
            .any(|candidate| normalize(&candidate.root_ref) == NATIVEMODS_UE4SS_ROOT)
    {
        candidates.push(Ue4ssAmbiguousCandidate {
            root_ref: NATIVEMODS_UE4SS_ROOT.replace('/', "\\"),
            classification: ambiguous_candidate_classification(NATIVEMODS_UE4SS_ROOT),
            evidence: native_mods_evidence,
        });
    }

    candidates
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

/// Refine detector-derived UE4SS identity only from a fresh exact comparison
/// with the verified official runtime package.  This remains evidence-only:
/// the returned identity never grants ownership or mutation authority.
pub(crate) fn refine_installed_version_evidence(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    scan_complete: bool,
    package_install_base: Option<&Path>,
    installed: InstalledVersionEvidence,
    official_package: &Ue4ssOfficialPackageEvidence,
) -> InstalledVersionEvidence {
    if installed.state == "NOT_DETECTED" {
        return installed;
    }

    let unknown = || InstalledVersionEvidence {
        state: "DETECTED_VERSION_UNKNOWN".to_owned(),
        version: None,
        evidence: {
            let mut evidence = installed.evidence.clone();
            evidence.push(
                "Exact verified official runtime package identity was not proven; installed UE4SS version remains unknown."
                    .to_owned(),
            );
            evidence
        },
    };

    let Some(package_install_base) = package_install_base else {
        return unknown();
    };
    if !scan_complete || !inventory.complete {
        return unknown();
    }
    let composite = composite_layout_correlation(
        inventory,
        observations,
        scan_complete,
        Some(package_install_base),
        official_package,
    );
    if !single_unambiguous_ue4ss_root(inventory) && composite.status != "CORRELATED_SAME_BUILD" {
        return unknown();
    }
    let Some(tag) = verified_official_package_tag(official_package) else {
        return unknown();
    };

    if !exact_current_package_identity(package_install_base, observations, official_package) {
        return unknown();
    }

    InstalledVersionEvidence {
        state: "VERSION_KNOWN".to_owned(),
        version: Some(tag.to_owned()),
        evidence: vec![
            "Exact official runtime package match.".to_owned(),
            format!("Official package: Okaetsu/RE-UE4SS release tag {tag}."),
            "Matched verified identity file set.".to_owned(),
            "Protected mutable/user content and runtime evidence were excluded from identity."
                .to_owned(),
            "Installed build evidence does not grant ownership or mutation authority.".to_owned(),
        ],
    }
}

fn exact_current_package_identity(
    package_install_base: &Path,
    observations: &[BoundedObservation],
    official_package: &Ue4ssOfficialPackageEvidence,
) -> bool {
    package_identity_assessment(package_install_base, observations, official_package).status
        == "MATCH"
}

fn package_identity_assessment(
    package_install_base: &Path,
    observations: &[BoundedObservation],
    official_package: &Ue4ssOfficialPackageEvidence,
) -> Ue4ssPackageIdentityAssessment {
    let mut identity_members = Vec::new();
    let mut seen_members = HashSet::new();
    let mut manifest_issues = Vec::new();
    for member in &official_package.members {
        let Some(relative) = safe_member_path(&member.relative_path) else {
            manifest_issues.push(Ue4ssPackageIdentityManifestIssue {
                relative_path: member.relative_path.clone(),
                status: "UNSAFE_PACKAGE_MEMBER".to_owned(),
            });
            continue;
        };
        let unique = seen_members.insert(relative.clone());
        if !unique {
            manifest_issues.push(Ue4ssPackageIdentityManifestIssue {
                relative_path: member.relative_path.clone(),
                status: "DUPLICATE_PACKAGE_MEMBER".to_owned(),
            });
        }
        if !matches!(member.entry_type.as_str(), "FILE" | "DIRECTORY") {
            manifest_issues.push(Ue4ssPackageIdentityManifestIssue {
                relative_path: member.relative_path.clone(),
                status: "INVALID_PACKAGE_MEMBER_TYPE".to_owned(),
            });
            continue;
        }
        if member.entry_type == "FILE" {
            if !valid_digest(&member.sha256) {
                manifest_issues.push(Ue4ssPackageIdentityManifestIssue {
                    relative_path: member.relative_path.clone(),
                    status: "INVALID_OFFICIAL_DIGEST".to_owned(),
                });
            }
            if !is_protected(&relative) && !is_current_runtime_relative("", &relative) {
                identity_members.push((relative, member, unique));
            }
        }
    }

    let mut observed_counts = BTreeMap::<String, usize>::new();
    for observation in observations
        .iter()
        .filter(|observation| observation.status == "observed" && observation.kind != "directory")
    {
        *observed_counts
            .entry(normalize(&observation.relative_path))
            .or_default() += 1;
    }

    let mut member_assessments = Vec::with_capacity(identity_members.len());
    for (relative, member, unique) in &identity_members {
        let expected_observation = normalize(&format!("{LEGACY_UE4SS_ROOT}\\{relative}"));
        let count = observed_counts
            .get(&expected_observation)
            .copied()
            .unwrap_or_default();
        let status = if !unique {
            "DUPLICATE_PACKAGE_MEMBER"
        } else if count == 0 {
            "MISSING"
        } else if count > 1 {
            "DUPLICATE_OBSERVATION"
        } else if !valid_digest(&member.sha256) {
            "INVALID_OFFICIAL_DIGEST"
        } else {
            match observations.iter().find(|observation| {
                observation.status == "observed"
                    && observation.kind != "directory"
                    && normalize(&observation.relative_path) == expected_observation
            }) {
                None => "MISSING",
                Some(observation) if observation.byte_size != member.uncompressed_size => {
                    "SIZE_MISMATCH"
                }
                Some(observation) => {
                    let path = package_install_base.join(path_from_member(relative));
                    match crate::transaction::read_only_file_digest(&path) {
                        Err(_) => "READ_FAILED",
                        Ok((size, _))
                            if size != observation.byte_size
                                || size != member.uncompressed_size =>
                        {
                            "SIZE_MISMATCH"
                        }
                        Ok((_, digest)) if !digest.eq_ignore_ascii_case(&member.sha256) => {
                            "DIGEST_MISMATCH"
                        }
                        Ok(_) => "MATCH",
                    }
                }
            }
        };
        member_assessments.push(Ue4ssPackageIdentityMemberAssessment {
            relative_path: member.relative_path.replace('/', "\\"),
            status: status.to_owned(),
        });
    }
    let exact_match = !identity_members.is_empty()
        && manifest_issues.is_empty()
        && member_assessments
            .iter()
            .all(|member| member.status == "MATCH");
    Ue4ssPackageIdentityAssessment {
        status: if exact_match { "MATCH" } else { "MISMATCH" }.to_owned(),
        members: member_assessments,
        manifest_issues,
        evidence_issues: Vec::new(),
        placement_qualification: None,
    }
}

fn sdk_backend_placement_qualification(
    package_install_base: &Path,
    observations: &[BoundedObservation],
    scan_complete: bool,
    official_package: &Ue4ssOfficialPackageEvidence,
    current_member_status: Option<&str>,
) -> Ue4ssMemberPlacementQualification {
    const MEMBER: &str = "ue4ss\\UE4SS_SDK_Backends\\UE4SS.json";
    const LEGACY_PATH: &str = "Pal\\Binaries\\Win64\\UE4SS_SDK_Backends\\UE4SS.json";
    let official_member = official_package.members.iter().find(|member| {
        normalize(&member.relative_path) == normalize(MEMBER) && member.entry_type == "FILE"
    });
    let current_path_status = current_member_status.unwrap_or("UNVERIFIABLE");
    let legacy_status = if !scan_complete || official_package.status != "VERIFIED" {
        "UNVERIFIABLE"
    } else if current_path_status != "MISSING" {
        "UNVERIFIABLE"
    } else if let Some(member) = official_member {
        let expected_path = normalize(LEGACY_PATH);
        let mut matches = observations
            .iter()
            .filter(|observation| normalize(&observation.relative_path) == expected_path);
        match (matches.next(), matches.next()) {
            (None, _) => "LEGACY_MISSING",
            (Some(_), Some(_)) => "UNVERIFIABLE",
            (Some(observation), None)
                if observation.status != "observed" || observation.kind != "file" =>
            {
                "LEGACY_READ_FAILED"
            }
            (Some(observation), None) if observation.byte_size != member.uncompressed_size => {
                "LEGACY_SIZE_MISMATCH"
            }
            (Some(_), None) if !valid_digest(&member.sha256) => "UNVERIFIABLE",
            (Some(_), None) => {
                let path = package_install_base
                    .join("UE4SS_SDK_Backends")
                    .join("UE4SS.json");
                match crate::transaction::read_only_file_digest(&path) {
                    Err(_) => "LEGACY_READ_FAILED",
                    Ok((size, _)) if size != member.uncompressed_size => "LEGACY_SIZE_MISMATCH",
                    Ok((_, digest)) if !digest.eq_ignore_ascii_case(&member.sha256) => {
                        "LEGACY_DIGEST_MISMATCH"
                    }
                    Ok(_) => "LEGACY_MATCH",
                }
            }
        }
    } else {
        "UNVERIFIABLE"
    };
    let current_placement = if !scan_complete || official_package.status != "VERIFIED" {
        "UNVERIFIABLE"
    } else if current_path_status == "MISSING" {
        "CURRENT_MISSING"
    } else {
        current_path_status
    };
    Ue4ssMemberPlacementQualification {
        relative_path: MEMBER.to_owned(),
        current_placement: current_placement.to_owned(),
        legacy_placement: legacy_status.to_owned(),
        functional_role: "SDK_GENERATOR_BACKEND_DESCRIPTION".to_owned(),
        sdk_generator_meaning: "BUILTIN_BACKEND_AVAILABLE_WITHOUT_FILE".to_owned(),
        loader_runtime_impact: "NOT_PROVEN".to_owned(),
    }
}

pub(crate) fn composite_layout_correlation(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    scan_complete: bool,
    package_install_base: Option<&Path>,
    official_package: &Ue4ssOfficialPackageEvidence,
) -> Ue4ssCompositeLayoutCorrelation {
    let roots = inventory
        .items
        .iter()
        .filter(|item| item.technology_candidate == "ue4ss")
        .map(|item| normalize(&item.relative_path))
        .collect::<Vec<_>>();
    let looks_composite = roots
        .iter()
        .any(|root| matches!(root.as_str(), LEGACY_UE4SS_ROOT | CURRENT_UE4SS_ROOT))
        && (roots.len() > 1
            || inventory.diagnostics.iter().any(|diagnostic| {
                matches!(
                    diagnostic.as_str(),
                    "AMBIGUOUS" | "DUPLICATE_LOADER_CANDIDATE"
                )
            }));
    if !looks_composite {
        return composite_not_applicable();
    }
    if !scan_complete || !inventory.complete {
        return composite_unresolved("Fresh bounded scan is incomplete.");
    }
    if !exact_legacy_current_composite_topology(inventory, observations, &roots, scan_complete) {
        return composite_unresolved(
            "The observed candidates do not satisfy the exact legacy/current bounded topology.",
        );
    }
    let Some(package_install_base) = package_install_base else {
        return composite_unresolved("The bounded package install base is unavailable.");
    };
    let Some(tag) = verified_official_package_tag(official_package) else {
        return composite_unresolved("The official UE4SS package is not verified.");
    };
    let Some(core_member) = unique_official_core_member(official_package) else {
        return composite_unresolved(
            "The verified official package does not contain exactly one safe UE4SS.dll core member.",
        );
    };
    let legacy_core_qualification = qualify_legacy_core_candidate(
        package_install_base,
        observations,
        official_package,
        core_member,
        tag,
    );
    if legacy_core_qualification.status != "MATCH_OFFICIAL_CORE" {
        return Ue4ssCompositeLayoutCorrelation {
            status: "UNRESOLVED".to_owned(),
            release_tag: None,
            evidence: vec![format!(
                "Legacy UE4SS core candidate comparison: {}.",
                legacy_core_qualification.status
            )],
            legacy_core_qualification,
        };
    }
    if !exact_current_package_identity(package_install_base, observations, official_package) {
        let mut unresolved = composite_unresolved(
            "The current candidate does not exactly match the verified official package identity.",
        );
        unresolved.legacy_core_qualification = legacy_core_qualification;
        return unresolved;
    }
    let current_relative = format!("{CURRENT_UE4SS_ROOT}\\UE4SS.dll");
    {
        let path = package_install_base.join("ue4ss").join("UE4SS.dll");
        let Ok((_size, digest)) = crate::transaction::read_only_file_digest(&path) else {
            let mut unresolved = composite_unresolved(format!(
                "Could not hash candidate loader {current_relative}."
            ));
            unresolved.legacy_core_qualification = legacy_core_qualification;
            return unresolved;
        };
        if !digest.eq_ignore_ascii_case(&core_member.sha256) {
            let mut unresolved = composite_unresolved(format!(
                "Candidate loader {current_relative} does not match the official UE4SS.dll SHA-256."
            ));
            unresolved.legacy_core_qualification = legacy_core_qualification;
            return unresolved;
        }
    }
    Ue4ssCompositeLayoutCorrelation {
        status: "CORRELATED_SAME_BUILD".to_owned(),
        release_tag: Some(tag.to_owned()),
        legacy_core_qualification,
        evidence: vec![
            "Legacy and current UE4SS.dll candidates both match the same verified official core SHA-256.".to_owned(),
            "The current candidate matches the verified official package identity set exactly.".to_owned(),
            "Active UE4SS root remains unproven; correlation does not select a winner or grant mutation authority.".to_owned(),
        ],
    }
}

fn unique_official_core_member(
    package: &Ue4ssOfficialPackageEvidence,
) -> Option<&Ue4ssPackageMember> {
    let mut members = package.members.iter().filter(|member| {
        member.entry_type == "FILE"
            && valid_digest(&member.sha256)
            && safe_member_path(&member.relative_path).is_some()
            && matches!(
                normalize(&member.relative_path).as_str(),
                "ue4ss.dll" | "ue4ss\\ue4ss.dll"
            )
    });
    let member = members.next()?;
    members.next().is_none().then_some(member)
}

fn exact_legacy_current_composite_topology(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    roots: &[String],
    scan_complete: bool,
) -> bool {
    if !scan_complete {
        return false;
    }
    let Some(detector) = inventory
        .detectors
        .iter()
        .find(|detector| detector.detector == "ue4ss")
    else {
        return false;
    };
    if detector.status != DetectorStatus::Complete {
        return false;
    }
    let mut distinct_roots = roots.to_vec();
    distinct_roots.sort();
    distinct_roots.dedup();
    let mut expected_roots = vec![CURRENT_UE4SS_ROOT.to_owned(), LEGACY_UE4SS_ROOT.to_owned()];
    expected_roots.sort();
    if distinct_roots != expected_roots || roots.len() != 2 {
        return false;
    }
    if !observed_file_at(observations, &format!("{LEGACY_UE4SS_ROOT}\\UE4SS.dll"))
        || !observed_directory_at(observations, CURRENT_UE4SS_ROOT)
        || !observed_file_at(observations, &format!("{CURRENT_UE4SS_ROOT}\\UE4SS.dll"))
        || !observed_file_at(observations, SUPPORTED_PROXY_PATH)
    {
        return false;
    }
    let supported_proxy_count = observations
        .iter()
        .filter(|observation| {
            observation.status == "observed"
                && observation.kind != "directory"
                && normalize(&observation.relative_path) == SUPPORTED_PROXY_PATH
        })
        .count();
    if supported_proxy_count != 1 {
        return false;
    }
    if observations.iter().any(|observation| {
        observation.status == "observed" && {
            let path = normalize(&observation.relative_path);
            path.starts_with(&(LEGACY_UE4SS_ROOT.to_owned() + "\\"))
                && path.rsplit('\\').next() == Some("override.txt")
        }
    }) {
        return false;
    }
    !has_alternate_or_workshop_loader_evidence(inventory, observations)
}

fn single_unambiguous_ue4ss_root(inventory: &InventoryResult) -> bool {
    let roots = inventory
        .items
        .iter()
        .filter(|item| item.technology_candidate == "ue4ss")
        .map(|item| normalize(&item.relative_path))
        .collect::<Vec<_>>();
    let Some(detector) = inventory
        .detectors
        .iter()
        .find(|detector| detector.detector == "ue4ss")
    else {
        return false;
    };
    roots.len() == 1
        && matches!(roots[0].as_str(), CURRENT_UE4SS_ROOT | LEGACY_UE4SS_ROOT)
        && safe_member_path(&roots[0]).is_some()
        && detector.status == DetectorStatus::Complete
        && detector.diagnostics.iter().all(|diagnostic| {
            diagnostic != "AMBIGUOUS" && diagnostic != "DUPLICATE_LOADER_CANDIDATE"
        })
        && !inventory.diagnostics.iter().any(|diagnostic| {
            diagnostic == "AMBIGUOUS" || diagnostic == "DUPLICATE_LOADER_CANDIDATE"
        })
}

fn verified_official_package_tag(package: &Ue4ssOfficialPackageEvidence) -> Option<&str> {
    (package.status == "VERIFIED"
        && package.repository == "Okaetsu/RE-UE4SS"
        && package.release_id.is_some_and(|value| value != 0)
        && package.asset_id.is_some_and(|value| value != 0)
        && package
            .asset_name
            .as_deref()
            .is_some_and(|value| !value.is_empty())
        && package.error.is_none()
        && package.archive_sha256.as_deref().is_some_and(valid_digest))
    .then_some(())
    .and_then(|_| package.tag.as_deref())
    .filter(|tag| valid_identity(tag))
}

fn path_from_member(relative: &str) -> PathBuf {
    relative
        .split('\\')
        .fold(PathBuf::new(), |mut path, component| {
            path.push(component);
            path
        })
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

#[cfg(test)]
pub(crate) fn assess(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    installed: InstalledVersionEvidence,
    target_required_ue4ss: Option<String>,
    official_package: Ue4ssOfficialPackageEvidence,
) -> Ue4ssManagementAssessment {
    assess_with_correlation(
        inventory,
        observations,
        None,
        inventory.complete,
        installed,
        target_required_ue4ss,
        official_package,
        composite_not_applicable(),
    )
}

pub(crate) fn assess_with_correlation(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    package_install_base: Option<&Path>,
    scan_complete: bool,
    installed: InstalledVersionEvidence,
    target_required_ue4ss: Option<String>,
    official_package: Ue4ssOfficialPackageEvidence,
    composite_layout_correlation: Ue4ssCompositeLayoutCorrelation,
) -> Ue4ssManagementAssessment {
    let mut package_identity = package_install_base.map_or_else(
        || Ue4ssPackageIdentityAssessment {
            status: "UNVERIFIABLE".to_owned(),
            members: Vec::new(),
            manifest_issues: Vec::new(),
            evidence_issues: vec!["PACKAGE_INSTALL_BASE_UNAVAILABLE".to_owned()],
            placement_qualification: None,
        },
        |base| {
            let mut details = package_identity_assessment(base, observations, &official_package);
            details.evidence_issues = Vec::new();
            details
        },
    );
    if official_package.status != "VERIFIED" {
        package_identity.status = "UNVERIFIABLE".to_owned();
        package_identity
            .evidence_issues
            .push("OFFICIAL_PACKAGE_NOT_VERIFIED".to_owned());
    } else if !scan_complete || !inventory.complete {
        package_identity.status = "MISMATCH".to_owned();
        package_identity
            .evidence_issues
            .push("SCAN_INCOMPLETE".to_owned());
    }
    let current_member_status = package_identity
        .members
        .iter()
        .find(|member| {
            normalize(&member.relative_path) == normalize("ue4ss\\UE4SS_SDK_Backends\\UE4SS.json")
        })
        .map(|member| member.status.as_str());
    if let Some(base) = package_install_base {
        if official_package.members.iter().any(|member| {
            normalize(&member.relative_path) == normalize("ue4ss\\UE4SS_SDK_Backends\\UE4SS.json")
                && member.entry_type == "FILE"
        }) {
            package_identity.placement_qualification = Some(sdk_backend_placement_qualification(
                base,
                observations,
                scan_complete && inventory.complete,
                &official_package,
                current_member_status,
            ));
        }
    }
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
    let ambiguous_candidates = ambiguous_candidates(inventory, observations, duplicate);
    let management_source = if ue4ss_items.is_empty() {
        "NOT_DETECTED"
    } else {
        // No target-side marker or package member can grant PalGuard ownership.
        "EXTERNAL_OR_UNKNOWN"
    };

    let bounded_fallback = bounded_legacy_fallback_coexistence(
        inventory,
        observations,
        &roots,
        inventory.complete,
        target_required_ue4ss.as_deref(),
        &official_package,
    );
    let bounded_pretransition = bounded_pretransition_state(
        inventory,
        observations,
        &roots,
        inventory.complete,
        target_required_ue4ss.as_deref(),
        &official_package,
    );
    let bounded_transition = bounded_fallback || bounded_pretransition;
    let management_root = management_root(&roots, bounded_transition);
    let package_paths = package_paths_for_root(&official_package, management_root);
    let mut files = Vec::new();
    let mut seen = HashSet::new();
    for observation in observations
        .iter()
        .filter(|observation| observation.status == "observed")
    {
        let path = normalize(&observation.relative_path);
        let Some(root) = management_root else {
            continue;
        };
        let management_relative = relative_to_root(&path, root);
        let Some(package_relative) = package_coordinate(&path) else {
            continue;
        };
        if package_relative.is_empty() || !seen.insert(package_relative.clone()) {
            continue;
        }
        if package_relative == "ue4ss" && observation.kind == "directory" {
            continue;
        }
        if management_relative.as_deref() == Some("") {
            continue;
        }
        if !is_management_namespace_path(
            root,
            management_relative.as_deref(),
            &package_relative,
            observation,
            &package_paths,
        ) {
            continue;
        }
        if official_package.status == "VERIFIED"
            && observation.kind == "directory"
            && package_relative == "ue4ss\\ue4ss_sdk_backends"
            && package_paths.contains("ue4ss\\ue4ss_sdk_backends\\ue4ss.json")
        {
            files.push(Ue4ssFileClassification {
                relative_path: observation.relative_path.replace('/', "\\"),
                classification: "official-package evidence".to_owned(),
                package_member: Some("ue4ss\\UE4SS_SDK_Backends\\UE4SS.json".to_owned()),
                evidence: "This bounded directory is the structural parent of the verified UE4SS.json package member; it does not change that member's placement, size, digest, package identity, or authority result.".to_owned(),
            });
        } else if is_current_runtime_evidence(&package_relative, observation) {
            files.push(Ue4ssFileClassification {
                relative_path: observation.relative_path.replace('/', "\\"),
                classification: "current-root/runtime evidence".to_owned(),
                package_member: None,
                evidence: "UE4SS.log is retained as bounded current-root runtime evidence; the filename does not establish successful loading, compatibility, ownership, or mutation authority.".to_owned(),
            });
        } else if is_protected(&package_relative) {
            files.push(Ue4ssFileClassification {
                relative_path: observation.relative_path.replace('/', "\\"),
                classification: "protected mutable/user content".to_owned(),
                package_member: package_member_for(&package_relative, &package_paths),
                evidence: "UE4SS settings, loader lists, or Mods namespace is preserved as protected content; package membership does not grant mutation authority.".to_owned(),
            });
        } else if let Some(member) = package_member_for(&package_relative, &package_paths) {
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
    if bounded_transition {
        append_preserved_fallback_evidence(&mut files, observations);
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
    if !bounded_transition && (roots.len() != 1 || duplicate) {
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
        package_identity,
        management_source: management_source.to_owned(),
        files,
        ambiguous_candidates,
        composite_layout_correlation,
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

fn relative_to_root(path: &str, root: &str) -> Option<String> {
    if path == root {
        return Some(String::new());
    }
    path.strip_prefix(&(root.to_owned() + "\\"))
        .map(str::to_owned)
}

fn management_root<'a>(roots: &'a [String], bounded_fallback: bool) -> Option<&'a str> {
    if bounded_fallback {
        Some(CURRENT_UE4SS_ROOT)
    } else if roots.len() == 1 {
        roots.first().map(String::as_str)
    } else {
        None
    }
}

fn bounded_legacy_fallback_coexistence(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    roots: &[String],
    scan_complete: bool,
    target_required_ue4ss: Option<&str>,
    official_package: &Ue4ssOfficialPackageEvidence,
) -> bool {
    if !scan_complete || !exact_verified_target_package(official_package, target_required_ue4ss) {
        return false;
    }
    exact_legacy_current_composite_topology(inventory, observations, roots, scan_complete)
}

/// Recognize the narrow update-before-install state. This remains separate
/// from the post-install coexistence fallback: the current core DLL must be
/// absent, while the exact verified archive must provide the DLL that the
/// plan will add.
fn bounded_pretransition_state(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
    roots: &[String],
    scan_complete: bool,
    target_required_ue4ss: Option<&str>,
    official_package: &Ue4ssOfficialPackageEvidence,
) -> bool {
    if !scan_complete || !exact_verified_target_package(official_package, target_required_ue4ss) {
        return false;
    }

    let mut distinct_roots = roots.to_vec();
    distinct_roots.sort();
    distinct_roots.dedup();
    let mut expected_legacy_only = vec![LEGACY_UE4SS_ROOT.to_owned()];
    expected_legacy_only.sort();
    let mut expected_with_current =
        vec![CURRENT_UE4SS_ROOT.to_owned(), LEGACY_UE4SS_ROOT.to_owned()];
    expected_with_current.sort();
    if (distinct_roots != expected_legacy_only && distinct_roots != expected_with_current)
        || roots.len() != distinct_roots.len()
    {
        return false;
    }

    if !observed_file_at(observations, &format!("{LEGACY_UE4SS_ROOT}\\UE4SS.dll"))
        || !observed_directory_at(observations, CURRENT_UE4SS_ROOT)
        || observed_file_at(observations, &format!("{CURRENT_UE4SS_ROOT}\\UE4SS.dll"))
        || !observed_file_at(observations, SUPPORTED_PROXY_PATH)
    {
        return false;
    }

    let supported_proxy_count = observations
        .iter()
        .filter(|observation| {
            observation.status == "observed"
                && observation.kind != "directory"
                && normalize(&observation.relative_path) == SUPPORTED_PROXY_PATH
        })
        .count();
    if supported_proxy_count != 1 {
        return false;
    }

    if observations.iter().any(|observation| {
        observation.status == "observed" && {
            let path = normalize(&observation.relative_path);
            path.starts_with(&(LEGACY_UE4SS_ROOT.to_owned() + "\\"))
                && path.rsplit('\\').next() == Some("override.txt")
        }
    }) {
        return false;
    }

    !has_alternate_or_workshop_loader_evidence(inventory, observations)
}

fn exact_verified_target_package(
    package: &Ue4ssOfficialPackageEvidence,
    target: Option<&str>,
) -> bool {
    let Some(target) = target else {
        return false;
    };
    if !valid_identity(target)
        || package.status != "VERIFIED"
        || package.repository != "Okaetsu/RE-UE4SS"
        || package.release_id.is_none_or(|value| value == 0)
        || package.asset_id.is_none_or(|value| value == 0)
        || package.asset_name.as_deref().is_none_or(str::is_empty)
        || package.error.is_some()
        || package
            .archive_sha256
            .as_deref()
            .is_none_or(|value| !valid_digest(value))
        || package
            .tag
            .as_deref()
            .is_none_or(|value| !value.eq_ignore_ascii_case(target))
    {
        return false;
    }
    package
        .members
        .iter()
        .filter(|member| {
            member.entry_type == "FILE"
                && valid_digest(&member.sha256)
                && matches!(
                    normalize(&member.relative_path).as_str(),
                    "ue4ss.dll" | "ue4ss\\ue4ss.dll"
                )
        })
        .count()
        == 1
}

fn observed_file_at(observations: &[BoundedObservation], expected: &str) -> bool {
    observations.iter().any(|observation| {
        observation.status == "observed"
            && observation.kind != "directory"
            && normalize(&observation.relative_path) == normalize(expected)
    })
}

fn observed_directory_at(observations: &[BoundedObservation], expected: &str) -> bool {
    observations.iter().any(|observation| {
        observation.status == "observed"
            && observation.kind == "directory"
            && normalize(&observation.relative_path) == normalize(expected)
    })
}

fn has_alternate_or_workshop_loader_evidence(
    inventory: &InventoryResult,
    observations: &[BoundedObservation],
) -> bool {
    observations.iter().any(|observation| {
        normalize(&observation.relative_path) == NATIVEMODS_UE4SS_ROOT
            || normalize(&observation.relative_path)
                .starts_with(&(NATIVEMODS_UE4SS_ROOT.to_owned() + "\\"))
    }) || inventory.items.iter().any(|item| {
        item.technology_candidate.eq_ignore_ascii_case("workshop")
            && normalize(&item.relative_path).contains("ue4ss")
    }) || inventory.relationships.iter().any(|relationship| {
        relationship.relation == "UNRESOLVED_RELATION"
            && normalize(&relationship.target_ref).starts_with(NATIVEMODS_UE4SS_ROOT)
    })
}

fn is_current_runtime_evidence(relative: &str, observation: &BoundedObservation) -> bool {
    normalize(relative) == "ue4ss\\ue4ss.log"
        && observation.status == "observed"
        && observation.kind != "directory"
}

fn is_current_runtime_relative(_root: &str, relative: &str) -> bool {
    normalize(relative) == "ue4ss\\ue4ss.log"
}

fn package_paths_for_root(
    package: &Ue4ssOfficialPackageEvidence,
    root: Option<&str>,
) -> HashSet<String> {
    package
        .members
        .iter()
        .filter_map(|member| package_member_relative_for_root(&member.relative_path, root))
        .collect()
}

fn package_member_relative_for_root(path: &str, _root: Option<&str>) -> Option<String> {
    safe_member_path(path)
}

fn package_member_display_path_for_root(path: &str, _root: Option<&str>) -> String {
    path.replace('/', "\\")
}

fn package_coordinate(path: &str) -> Option<String> {
    let relative = relative_to_root(path, LEGACY_UE4SS_ROOT)?;
    safe_member_path(&relative)
}

fn append_preserved_fallback_evidence(
    files: &mut Vec<Ue4ssFileClassification>,
    observations: &[BoundedObservation],
) {
    if let Some(observation) = observations.iter().find(|observation| {
        observation.status == "observed"
            && normalize(&observation.relative_path) == format!("{LEGACY_UE4SS_ROOT}\\ue4ss.dll")
    }) {
        files.push(Ue4ssFileClassification {
            relative_path: observation.relative_path.replace('/', "\\"),
            classification: "preserved legacy fallback evidence".to_owned(),
            package_member: None,
            evidence: "The legacy Win64\\UE4SS.dll is retained as fallback evidence for the bounded current-layout coexistence. It is not a package target, ownership proof, cleanup candidate, backup-for-mutation, or DELETE/MOVE/RENAME/REPLACE target.".to_owned(),
        });
    }
    if let Some(observation) = observations.iter().find(|observation| {
        observation.status == "observed"
            && observation.kind != "directory"
            && normalize(&observation.relative_path) == SUPPORTED_PROXY_PATH
    }) {
        files.push(Ue4ssFileClassification {
            relative_path: observation.relative_path.replace('/', "\\"),
            classification: "preserved loader proxy evidence".to_owned(),
            package_member: None,
            evidence: "The single supported Win64\\dwmapi.dll proxy is retained as loader evidence only; proxy presence does not prove runtime loading, ownership, or mutation authority.".to_owned(),
        });
    }
}

/// Limit update assessment to paths that have UE4SS management evidence.
///
/// The inventory detector intentionally keeps the legacy-flat candidate root
/// at `Pal\\Binaries\\Win64` so it can report loader overlap. That root is
/// not itself an authorization boundary: sibling game content must not become
/// UE4SS unknown content merely because it shares the directory. The current
/// `ue4ss` subtree, exact package members, and the detector's established
/// legacy/loader-shaped paths remain in scope.
fn is_management_namespace_path(
    root: &str,
    management_relative: Option<&str>,
    package_relative: &str,
    observation: &BoundedObservation,
    package_paths: &HashSet<String>,
) -> bool {
    if package_member_for(package_relative, package_paths).is_some() {
        return true;
    }
    let Some(relative) = management_relative else {
        return false;
    };
    if root.ends_with("\\ue4ss") || relative == "ue4ss" || relative.starts_with("ue4ss\\") {
        return true;
    }
    if root != "pal\\binaries\\win64" {
        return false;
    }

    // These are the existing inventory detector's legacy markers. The Mods
    // tree is retained as legacy UE4SS content; it is not a safe-to-mutate
    // classification and remains subject to is_protected().
    if relative == "mods" || relative.starts_with("mods\\") {
        return true;
    }
    let is_direct_file = !relative.contains('\\') && observation.kind != "directory";
    is_direct_file
        && matches!(
            relative,
            "dwmapi.dll" | "ue4ss.dll" | "ue4ss-settings.ini" | "membervariablelayout.ini"
        )
}

fn is_protected(relative: &str) -> bool {
    let folded = relative.to_ascii_lowercase();
    let folded = folded.strip_prefix("ue4ss\\").unwrap_or(&folded);
    folded == "ue4ss-settings.ini"
        || folded == "mods.txt"
        || folded == "mods.json"
        || folded == "mods"
        || folded.starts_with("mods\\")
}

fn package_member_for(relative: &str, package_paths: &HashSet<String>) -> Option<String> {
    package_paths
        .contains(relative)
        .then(|| relative.to_owned())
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
    #[serde(skip)]
    pub bounded_pretransition: bool,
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
    package_install_base: &Path,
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
    let bounded_fallback = bounded_legacy_fallback_coexistence(
        inventory,
        observations,
        &roots,
        scan_complete && inventory.complete,
        Some(&selected.required_ue4ss),
        &official_package,
    );
    let bounded_pretransition = bounded_pretransition_state(
        inventory,
        observations,
        &roots,
        scan_complete && inventory.complete,
        Some(&selected.required_ue4ss),
        &official_package,
    );
    let bounded_transition = bounded_fallback || bounded_pretransition;
    let management_root = management_root(&roots, bounded_transition);
    let root_locator = management_root
        .map(str::to_owned)
        .unwrap_or_else(|| root_ref.to_owned());
    let mut blockers = Vec::new();
    if roots.iter().any(|root| safe_member_path(root).is_none()) {
        blockers.push("UNSAFE_UE4SS_ROOT_MAPPING".to_owned());
    }
    if !scan_complete {
        blockers.push("FRESH_SCAN_INCOMPLETE".to_owned());
    }
    if !bounded_transition && (roots.len() != 1 || duplicate) {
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

    let package_paths = package_paths_for_root(&official_package, management_root);
    let mut current = BTreeMap::<String, CurrentObservedFile<'_>>::new();
    for observation in observations
        .iter()
        .filter(|observation| observation.status == "observed")
    {
        let Some(root) = management_root else {
            continue;
        };
        let observation_path = normalize(&observation.relative_path);
        let management_relative = relative_to_root(&observation_path, root);
        let Some(package_relative) = package_coordinate(&observation_path) else {
            continue;
        };
        if package_relative.is_empty() {
            continue;
        }
        if management_relative.as_deref() == Some("") {
            continue;
        }
        if package_relative == "ue4ss" && observation.kind == "directory" {
            continue;
        }
        if !is_management_namespace_path(
            root,
            management_relative.as_deref(),
            &package_relative,
            observation,
            &package_paths,
        ) {
            continue;
        }
        let display_path = package_relative.clone();
        if current
            .insert(
                package_relative.clone(),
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
    let target_root = management_root;
    for member in &official_package.members {
        if member.entry_type == "FILE" && !valid_digest(&member.sha256) {
            blockers.push("OFFICIAL_UE4SS_TARGET_UNKNOWN".to_owned());
            continue;
        }
        let Some(relative) = package_member_relative_for_root(&member.relative_path, target_root)
        else {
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
        } else if is_current_runtime_relative(management_root.unwrap_or_default(), relative) {
            continue;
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
        let display = package_member_display_path_for_root(&member.relative_path, target_root);
        if is_current_runtime_relative(root_locator.as_str(), relative) || is_protected(relative) {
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
                    &package_install_base.join(relative),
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
            relative_path: package_member_display_path_for_root(&member.relative_path, target_root),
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
        bounded_pretransition,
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
        bounded_pretransition: false,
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
        inventory_with_roots(&[path], diagnostics)
    }

    fn inventory_with_roots(paths: &[&str], diagnostics: Vec<String>) -> InventoryResult {
        InventoryResult {
            complete: true,
            items: paths
                .iter()
                .enumerate()
                .map(|(index, path)| InventoryItem {
                    id: format!("ue4ss:test:{index}"),
                    technology_candidate: "ue4ss".to_owned(),
                    relative_path: (*path).to_owned(),
                    kind: "directory".to_owned(),
                    validation_state: "candidate".to_owned(),
                    evidence_summary: "layout".to_owned(),
                    diagnostics: Vec::new(),
                })
                .collect(),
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
                relative_path: "ue4ss\\UE4SS.dll".to_owned(),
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

    fn bounded_coexistence_observations() -> Vec<BoundedObservation> {
        vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\UE4SS.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 7,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\dwmapi.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 5,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll".to_owned(),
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
                byte_size: 8,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS.log".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 4,
            },
        ]
    }

    fn bounded_coexistence_inventory(observations: &[BoundedObservation]) -> InventoryResult {
        crate::inventory::detect_all(observations)
    }

    fn bounded_coexistence_package() -> Ue4ssOfficialPackageEvidence {
        package_with_members(vec![
            member("ue4ss\\UE4SS.dll", b"new core"),
            member("ue4ss\\runtime.dll", b"runtime"),
            member("ue4ss\\UE4SS-settings.ini", b"settings"),
        ])
    }

    fn bounded_coexistence_assessment(
        inventory: &InventoryResult,
        observations: &[BoundedObservation],
        package: Ue4ssOfficialPackageEvidence,
    ) -> Ue4ssManagementAssessment {
        assess(
            inventory,
            observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            Some("2281fa31".to_owned()),
            package,
        )
    }

    fn bounded_pretransition_observations() -> Vec<BoundedObservation> {
        bounded_coexistence_observations()
            .into_iter()
            .filter(|observation| {
                normalize(&observation.relative_path) != format!("{CURRENT_UE4SS_ROOT}\\ue4ss.dll")
            })
            .collect()
    }

    fn bounded_pretransition_inventory() -> InventoryResult {
        crate::inventory::detect_all(&bounded_pretransition_observations())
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

    fn exact_identity_fixture() -> (
        std::path::PathBuf,
        InventoryResult,
        Vec<BoundedObservation>,
        Ue4ssOfficialPackageEvidence,
    ) {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm24-exact-identity-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));
        let install_base = root.join("Pal/Binaries/Win64/ue4ss");
        fs::create_dir_all(&install_base).expect("synthetic UE4SS install root");
        write_test_file(&install_base.join("UE4SS.dll"), b"core");
        write_test_file(&install_base.join("runtime.dll"), b"runtime");
        write_test_file(&install_base.join("UE4SS-settings.ini"), b"user override");
        write_test_file(&install_base.join("UE4SS.log"), b"runtime log");

        let observations = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 4,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\runtime.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 7,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 12,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS.log".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 11,
            },
        ];
        let package = package_with_members(vec![
            member("ue4ss\\UE4SS.dll", b"core"),
            member("ue4ss\\runtime.dll", b"runtime"),
            member("ue4ss\\UE4SS-settings.ini", b"official default"),
            member("ue4ss\\UE4SS.log", b"official log"),
        ]);
        let inventory = inventory("Pal\\Binaries\\Win64\\ue4ss", Vec::new());
        (root, inventory, observations, package)
    }

    fn refine_fixture(
        root: &std::path::Path,
        inventory: &InventoryResult,
        observations: &[BoundedObservation],
        package: &Ue4ssOfficialPackageEvidence,
    ) -> InstalledVersionEvidence {
        refine_installed_version_evidence(
            inventory,
            observations,
            true,
            Some(&root.join("Pal/Binaries/Win64")),
            installed("DETECTED_VERSION_UNKNOWN", None),
            package,
        )
    }

    #[test]
    fn exact_package_match_proves_version_and_excludes_mutable_runtime_content() {
        let (root, inventory, observations, package) = exact_identity_fixture();
        let evidence = refine_fixture(&root, &inventory, &observations, &package);
        assert_eq!(evidence.state, "VERSION_KNOWN");
        assert_eq!(evidence.version.as_deref(), Some("2281fa31"));

        assert!(evidence
            .evidence
            .iter()
            .any(|value| value.contains("Exact official runtime package match")));
        assert!(evidence
            .evidence
            .iter()
            .any(|value| value.contains("Protected mutable/user content")));

        let details =
            package_identity_assessment(&root.join("Pal/Binaries/Win64"), &observations, &package);
        assert_eq!(details.status, "MATCH");
        assert_eq!(
            details
                .members
                .iter()
                .map(|member| member.relative_path.as_str())
                .collect::<Vec<_>>(),
            ["ue4ss\\UE4SS.dll", "ue4ss\\runtime.dll"]
        );
        assert!(details
            .members
            .iter()
            .all(|member| member.status == "MATCH"));
        assert!(details.manifest_issues.is_empty());
    }

    #[test]
    fn exact_identity_mismatch_missing_or_read_failure_fails_closed() {
        let cases = ["mismatch", "missing", "read-failure"];
        for case in cases {
            let (root, inventory, mut observations, mut package) = exact_identity_fixture();
            let file = root.join("Pal/Binaries/Win64/ue4ss/UE4SS.dll");
            match case {
                "mismatch" => write_test_file(&file, b"changed"),
                "missing" => {
                    package
                        .members
                        .push(member("ue4ss\\missing.dll", b"missing"));
                }
                "read-failure" => {
                    let broken = root.join("Pal/Binaries/Win64/ue4ss/broken.dll");
                    fs::create_dir(&broken).expect("synthetic unreadable identity directory");
                    package.members.push(member("ue4ss\\broken.dll", b""));
                    observations.push(BoundedObservation {
                        relative_path: "Pal\\Binaries\\Win64\\ue4ss\\broken.dll".to_owned(),
                        kind: "file".to_owned(),
                        status: "observed".to_owned(),
                        area: "binaries-win64".to_owned(),
                        byte_size: 0,
                    });
                }
                _ => unreachable!(),
            }
            let evidence = refine_fixture(&root, &inventory, &observations, &package);
            assert_eq!(evidence.state, "DETECTED_VERSION_UNKNOWN", "case={case}");
            assert_eq!(evidence.version, None, "case={case}");
        }
    }

    #[test]
    fn package_identity_explains_bounded_member_failures_without_promoting_authority() {
        for failure in [
            "missing",
            "duplicate-observation",
            "size-mismatch",
            "digest-mismatch",
            "read-failure",
        ] {
            let (root, inventory, mut observations, package) = exact_identity_fixture();
            let file = root.join("Pal/Binaries/Win64/ue4ss/UE4SS.dll");
            match failure {
                "missing" => {
                    observations.retain(|observation| {
                        normalize(&observation.relative_path)
                            != format!("{CURRENT_UE4SS_ROOT}\\ue4ss.dll")
                    });
                }
                "duplicate-observation" => observations.push(
                    observations
                        .iter()
                        .find(|observation| {
                            normalize(&observation.relative_path)
                                == format!("{CURRENT_UE4SS_ROOT}\\ue4ss.dll")
                        })
                        .expect("UE4SS core observation")
                        .clone(),
                ),
                "size-mismatch" => {
                    observations
                        .iter_mut()
                        .find(|observation| {
                            normalize(&observation.relative_path)
                                == format!("{CURRENT_UE4SS_ROOT}\\ue4ss.dll")
                        })
                        .expect("UE4SS core observation")
                        .byte_size += 1;
                }
                "digest-mismatch" => write_test_file(&file, b"evil"),
                "read-failure" => {
                    fs::remove_file(&file).expect("remove synthetic core");
                    fs::create_dir(&file).expect("replace core with directory");
                }
                _ => unreachable!(),
            }
            let details = package_identity_assessment(
                &root.join("Pal/Binaries/Win64"),
                &observations,
                &package,
            );
            let core = details
                .members
                .iter()
                .find(|member| {
                    member
                        .relative_path
                        .eq_ignore_ascii_case("ue4ss\\ue4ss.dll")
                })
                .expect("core identity member");
            let expected = match failure {
                "missing" => "MISSING",
                "duplicate-observation" => "DUPLICATE_OBSERVATION",
                "size-mismatch" => "SIZE_MISMATCH",
                "digest-mismatch" => "DIGEST_MISMATCH",
                "read-failure" => "READ_FAILED",
                _ => unreachable!(),
            };
            assert_eq!(core.status, expected, "failure={failure}");
            assert_eq!(details.status, "MISMATCH", "failure={failure}");
            assert!(!exact_current_package_identity(
                &root.join("Pal/Binaries/Win64"),
                &observations,
                &package,
            ));
            let installed = refine_fixture(&root, &inventory, &observations, &package);
            assert_eq!(
                installed.state, "DETECTED_VERSION_UNKNOWN",
                "failure={failure}"
            );
            assert_eq!(installed.version, None, "failure={failure}");
            let assessment = assess_with_correlation(
                &inventory,
                &observations,
                Some(&root.join("Pal/Binaries/Win64")),
                true,
                installed,
                None,
                package.clone(),
                composite_not_applicable(),
            );
            assert_eq!(assessment.package_identity.status, "MISMATCH");
            assert_eq!(assessment.installed.state, "DETECTED_VERSION_UNKNOWN");
            assert_eq!(assessment.management_source, "EXTERNAL_OR_UNKNOWN");
            assert_eq!(assessment.ownership, "NOT_GRANTED");
            assert_eq!(assessment.apply_authority, "NOT_GRANTED");
        }

        let (root, _, observations, mut package) = exact_identity_fixture();
        package.members.push(member("../unsafe.dll", b"unsafe"));
        let unsafe_details =
            package_identity_assessment(&root.join("Pal/Binaries/Win64"), &observations, &package);
        assert!(unsafe_details
            .manifest_issues
            .iter()
            .any(|issue| issue.status == "UNSAFE_PACKAGE_MEMBER"));
        assert_eq!(unsafe_details.status, "MISMATCH");

        package
            .members
            .push(member("UE4SS\\RUNTIME.DLL", b"runtime"));
        let duplicate_details =
            package_identity_assessment(&root.join("Pal/Binaries/Win64"), &observations, &package);
        assert!(duplicate_details
            .manifest_issues
            .iter()
            .any(|issue| issue.status == "DUPLICATE_PACKAGE_MEMBER"));
        assert_eq!(duplicate_details.status, "MISMATCH");
        assert!(!exact_current_package_identity(
            &root.join("Pal/Binaries/Win64"),
            &observations,
            &package,
        ));
    }

    #[test]
    fn package_identity_does_not_report_match_without_complete_verified_evidence() {
        let (root, inventory, observations, package) = exact_identity_fixture();
        let incomplete = assess_with_correlation(
            &inventory,
            &observations,
            Some(&root.join("Pal/Binaries/Win64")),
            false,
            installed("DETECTED_VERSION_UNKNOWN", None),
            None,
            package.clone(),
            composite_not_applicable(),
        );
        assert_eq!(incomplete.package_identity.status, "MISMATCH");
        assert!(incomplete
            .package_identity
            .evidence_issues
            .contains(&"SCAN_INCOMPLETE".to_owned()));
        assert!(incomplete
            .package_identity
            .members
            .iter()
            .all(|member| member.status == "MATCH"));
        assert_eq!(incomplete.installed.state, "DETECTED_VERSION_UNKNOWN");
        assert_eq!(incomplete.ownership, "NOT_GRANTED");
        assert_eq!(incomplete.apply_authority, "NOT_GRANTED");

        let mut unverified_package = package;
        unverified_package.status = "UNKNOWN".to_owned();
        let unverified = assess_with_correlation(
            &inventory,
            &observations,
            Some(&root.join("Pal/Binaries/Win64")),
            true,
            installed("DETECTED_VERSION_UNKNOWN", None),
            None,
            unverified_package,
            composite_not_applicable(),
        );
        assert_eq!(unverified.package_identity.status, "UNVERIFIABLE");
        assert!(unverified
            .package_identity
            .evidence_issues
            .contains(&"OFFICIAL_PACKAGE_NOT_VERIFIED".to_owned()));
    }

    #[test]
    fn sdk_backend_legacy_placement_is_qualified_without_identity_or_authority_promotion() {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm29-sdk-backend-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));
        let install_base = root.join("Pal/Binaries/Win64");
        let legacy_file = install_base.join("UE4SS_SDK_Backends/UE4SS.json");
        fs::create_dir_all(legacy_file.parent().expect("legacy parent"))
            .expect("synthetic legacy backend directory");
        let official_bytes = b"official backend description";
        let package = package_with_members(vec![member(
            "ue4ss\\UE4SS_SDK_Backends\\UE4SS.json",
            official_bytes,
        )]);
        let inventory = inventory("Pal\\Binaries\\Win64\\ue4ss", Vec::new());

        for (case, bytes, observed_size, expected) in [
            (
                "match",
                Some(&official_bytes[..]),
                official_bytes.len() as u64,
                "LEGACY_MATCH",
            ),
            ("size", Some(&b"short"[..]), 5, "LEGACY_SIZE_MISMATCH"),
            (
                "digest",
                Some(&b"Official backend description"[..]),
                official_bytes.len() as u64,
                "LEGACY_DIGEST_MISMATCH",
            ),
            (
                "read",
                None,
                official_bytes.len() as u64,
                "LEGACY_READ_FAILED",
            ),
        ] {
            let observations = vec![BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\UE4SS_SDK_Backends\\UE4SS.json".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: observed_size,
            }];
            if let Some(bytes) = bytes {
                write_test_file(&legacy_file, bytes);
            } else {
                let _ = fs::remove_file(&legacy_file);
            }
            let qualification = sdk_backend_placement_qualification(
                &install_base,
                &observations,
                true,
                &package,
                Some("MISSING"),
            );
            assert_eq!(
                qualification.current_placement, "CURRENT_MISSING",
                "case={case}"
            );
            assert_eq!(qualification.legacy_placement, expected, "case={case}");
            assert_eq!(
                qualification.functional_role,
                "SDK_GENERATOR_BACKEND_DESCRIPTION"
            );
            assert_eq!(
                qualification.sdk_generator_meaning,
                "BUILTIN_BACKEND_AVAILABLE_WITHOUT_FILE"
            );
            assert_eq!(qualification.loader_runtime_impact, "NOT_PROVEN");
        }

        write_test_file(&legacy_file, official_bytes);
        let legacy_observation = BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\UE4SS_SDK_Backends\\UE4SS.json".to_owned(),
            kind: "file".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: official_bytes.len() as u64,
        };
        let current_parent = BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS_SDK_Backends".to_owned(),
            kind: "directory".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: 0,
        };
        let observations = [legacy_observation, current_parent];
        let refined = refine_installed_version_evidence(
            &inventory,
            &observations,
            true,
            Some(&install_base),
            installed("DETECTED_VERSION_UNKNOWN", None),
            &package,
        );
        assert_eq!(refined.state, "DETECTED_VERSION_UNKNOWN");
        assert_eq!(refined.version, None);
        let assessed = assess_with_correlation(
            &inventory,
            &observations,
            Some(&install_base),
            true,
            installed("DETECTED_VERSION_UNKNOWN", None),
            None,
            package.clone(),
            composite_not_applicable(),
        );
        assert_eq!(assessed.package_identity.status, "MISMATCH");
        assert_eq!(assessed.package_identity.members[0].status, "MISSING");
        assert_eq!(assessed.installed.state, "DETECTED_VERSION_UNKNOWN");
        assert_eq!(assessed.ownership, "NOT_GRANTED");
        assert_eq!(assessed.apply_authority, "NOT_GRANTED");
        assert_eq!(assessed.unknown_content_count, 0);
        assert_eq!(assessed.real_environment_writes, 0);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sdk_backend_legacy_missing_requires_complete_scan_and_unique_member_evidence() {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm29-sdk-backend-missing-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));
        fs::create_dir_all(&root).expect("synthetic package base");
        let package = package_with_members(vec![member(
            "ue4ss\\UE4SS_SDK_Backends\\UE4SS.json",
            b"official backend description",
        )]);
        let complete =
            sdk_backend_placement_qualification(&root, &[], true, &package, Some("MISSING"));
        assert_eq!(complete.legacy_placement, "LEGACY_MISSING");
        let incomplete =
            sdk_backend_placement_qualification(&root, &[], false, &package, Some("MISSING"));
        assert_eq!(incomplete.current_placement, "UNVERIFIABLE");
        assert_eq!(incomplete.legacy_placement, "UNVERIFIABLE");
        let duplicate = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\UE4SS_SDK_Backends\\UE4SS.json".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 28,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\UE4SS_SDK_Backends\\UE4SS.json".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 28,
            },
        ];
        let ambiguous =
            sdk_backend_placement_qualification(&root, &duplicate, true, &package, Some("MISSING"));
        assert_eq!(ambiguous.legacy_placement, "UNVERIFIABLE");
        let _ = fs::remove_dir_all(root);
    }

    fn composite_identity_fixture() -> (
        std::path::PathBuf,
        InventoryResult,
        Vec<BoundedObservation>,
        Ue4ssOfficialPackageEvidence,
    ) {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm26-composite-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));
        let win64 = root.join("Pal/Binaries/Win64");
        let current = win64.join("ue4ss");
        fs::create_dir_all(&current).expect("synthetic composite roots");
        write_test_file(&win64.join("UE4SS.dll"), b"core");
        write_test_file(&win64.join("dwmapi.dll"), b"proxy");
        write_test_file(&current.join("UE4SS.dll"), b"core");
        write_test_file(&current.join("runtime.dll"), b"runtime");
        let observations = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\UE4SS.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 4,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\dwmapi.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 5,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 4,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\runtime.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 7,
            },
        ];
        let package = package_with_members(vec![
            member("ue4ss\\UE4SS.dll", b"core"),
            member("ue4ss\\runtime.dll", b"runtime"),
        ]);
        let inventory = crate::inventory::detect_all(&observations);
        (root, inventory, observations, package)
    }

    #[test]
    fn composite_same_build_requires_both_core_digests_and_current_identity() {
        let (root, inventory, observations, package) = composite_identity_fixture();
        let install_base = root.join("Pal/Binaries/Win64");
        let correlation = composite_layout_correlation(
            &inventory,
            &observations,
            true,
            Some(&install_base),
            &package,
        );
        assert_eq!(correlation.status, "CORRELATED_SAME_BUILD");
        assert_eq!(correlation.release_tag.as_deref(), Some("2281fa31"));
        let evidence = refine_installed_version_evidence(
            &inventory,
            &observations,
            true,
            Some(&install_base),
            installed("DETECTED_VERSION_UNKNOWN", None),
            &package,
        );
        assert_eq!(evidence.state, "VERSION_KNOWN");
        assert_eq!(evidence.version.as_deref(), Some("2281fa31"));

        let mut duplicate_core = package.clone();
        duplicate_core.members.push(member("UE4SS.dll", b"core"));
        assert_eq!(
            composite_layout_correlation(
                &inventory,
                &observations,
                true,
                Some(&install_base),
                &duplicate_core,
            )
            .status,
            "UNRESOLVED"
        );
    }

    #[test]
    fn unknown_ue4ss_mod_files_do_not_block_composite_correlation() {
        for (relative_path, kind) in [
            (
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Mystery\\mystery.dll",
                "file",
            ),
            ("Pal\\Binaries\\Win64\\Mods\\Mystery\\mystery.dll", "file"),
            ("Pal\\Binaries\\Win64\\Mods\\Mystery\\mystery.lua", "file"),
            (
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Mystery\\mystery.lua",
                "file",
            ),
        ] {
            let (root, _inventory, mut observations, package) = composite_identity_fixture();
            observations.push(BoundedObservation {
                relative_path: relative_path.to_owned(),
                kind: kind.to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 1,
            });
            let inventory = crate::inventory::detect_all(&observations);
            let unknown = inventory
                .items
                .iter()
                .find(|item| item.relative_path == relative_path)
                .expect("unknown UE4SS MOD remains in inventory");
            assert_eq!(unknown.technology_candidate, "unknown");
            assert_eq!(unknown.validation_state, "unknown");
            assert!(unknown.diagnostics.iter().any(|value| value == "UNKNOWN"));

            let install_base = root.join("Pal/Binaries/Win64");
            let correlation = composite_layout_correlation(
                &inventory,
                &observations,
                true,
                Some(&install_base),
                &package,
            );
            assert_eq!(correlation.status, "CORRELATED_SAME_BUILD");
            assert!(correlation
                .evidence
                .iter()
                .all(|evidence| { !evidence.contains("unknown loader-shaped") }));

            let installed = refine_installed_version_evidence(
                &inventory,
                &observations,
                true,
                Some(&install_base),
                installed("DETECTED_VERSION_UNKNOWN", None),
                &package,
            );
            assert_eq!(installed.state, "VERSION_KNOWN");
            assert_eq!(installed.version.as_deref(), Some("2281fa31"));
        }
    }

    #[test]
    fn composite_digest_mismatch_and_read_failure_remain_unknown() {
        for failure in ["legacy", "current", "read"] {
            let (root, inventory, observations, package) = composite_identity_fixture();
            let install_base = root.join("Pal/Binaries/Win64");
            let actual_install_base = match failure {
                "legacy" => {
                    write_test_file(&install_base.join("UE4SS.dll"), b"different");
                    install_base.clone()
                }
                "current" => {
                    write_test_file(&install_base.join("ue4ss/UE4SS.dll"), b"different");
                    install_base.clone()
                }
                "read" => root.join("missing-install-base"),
                _ => unreachable!(),
            };
            let correlation = composite_layout_correlation(
                &inventory,
                &observations,
                true,
                Some(&actual_install_base),
                &package,
            );
            assert_eq!(correlation.status, "UNRESOLVED", "failure={failure}");
            let expected_legacy_status = match failure {
                "legacy" => "SIZE_MISMATCH_OFFICIAL_CORE",
                "read" => "READ_FAILED",
                _ => "MATCH_OFFICIAL_CORE",
            };
            assert_eq!(
                correlation.legacy_core_qualification.status, expected_legacy_status,
                "failure={failure}"
            );
            let evidence = refine_installed_version_evidence(
                &inventory,
                &observations,
                true,
                Some(&actual_install_base),
                installed("DETECTED_VERSION_UNKNOWN", None),
                &package,
            );
            assert_eq!(
                evidence.state, "DETECTED_VERSION_UNKNOWN",
                "failure={failure}"
            );
        }
    }

    #[test]
    fn composite_legacy_core_qualification_is_bounded_and_does_not_promote_authority() {
        for (bytes, expected) in [
            (b"core".as_slice(), "MATCH_OFFICIAL_CORE"),
            (b"evil".as_slice(), "DIGEST_MISMATCH_OFFICIAL_CORE"),
            (b"larger".as_slice(), "SIZE_MISMATCH_OFFICIAL_CORE"),
        ] {
            let (root, inventory, observations, package) = composite_identity_fixture();
            let install_base = root.join("Pal/Binaries/Win64");
            write_test_file(&install_base.join("UE4SS.dll"), bytes);
            let correlation = composite_layout_correlation(
                &inventory,
                &observations,
                true,
                Some(&install_base),
                &package,
            );
            assert_eq!(correlation.legacy_core_qualification.status, expected);
            assert_eq!(
                correlation.status,
                if expected == "MATCH_OFFICIAL_CORE" {
                    "CORRELATED_SAME_BUILD"
                } else {
                    "UNRESOLVED"
                }
            );
            assert_eq!(
                correlation.legacy_core_qualification.relative_path,
                "Pal\\Binaries\\Win64\\UE4SS.dll"
            );
            assert_eq!(
                correlation
                    .legacy_core_qualification
                    .comparison_target_tag
                    .as_deref(),
                Some("2281fa31")
            );
            if expected != "MATCH_OFFICIAL_CORE" {
                assert_eq!(correlation.status, "UNRESOLVED");
                let assessment = assess_with_correlation(
                    &inventory,
                    &observations,
                    Some(&install_base),
                    true,
                    installed("DETECTED_VERSION_UNKNOWN", None),
                    None,
                    package.clone(),
                    correlation,
                );
                assert_eq!(assessment.package_identity.status, "MATCH");
                assert_eq!(assessment.installed.state, "DETECTED_VERSION_UNKNOWN");
                assert_eq!(assessment.ownership, "NOT_GRANTED");
                assert_eq!(assessment.apply_authority, "NOT_GRANTED");
                assert_eq!(assessment.real_environment_writes, 0);
            }
        }

        let (root, _inventory, observations, mut package) = composite_identity_fixture();
        package.status = "UNKNOWN".to_owned();
        let qualification = qualify_legacy_core_candidate(
            &root.join("Pal/Binaries/Win64"),
            &observations,
            &package,
            &member("ue4ss\\UE4SS.dll", b"core"),
            "2281fa31",
        );
        assert_eq!(qualification.status, "UNVERIFIABLE");
    }

    #[test]
    fn composite_incomplete_scan_remains_unresolved() {
        let (root, inventory, observations, package) = composite_identity_fixture();
        let correlation = composite_layout_correlation(
            &inventory,
            &observations,
            false,
            Some(&root.join("Pal/Binaries/Win64")),
            &package,
        );
        assert_eq!(correlation.status, "UNRESOLVED");
        assert!(correlation.evidence[0].contains("scan is incomplete"));
    }

    #[test]
    fn composite_rejects_alternate_or_third_loader_evidence() {
        let (root, mut inventory, mut observations, package) = composite_identity_fixture();
        let install_base = root.join("Pal/Binaries/Win64");
        observations.push(BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\mods\\nativemods\\ue4ss".to_owned(),
            kind: "directory".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: 0,
        });
        let alternate_inventory = crate::inventory::detect_all(&observations);
        assert_eq!(
            composite_layout_correlation(
                &alternate_inventory,
                &observations,
                true,
                Some(&install_base),
                &package,
            )
            .status,
            "UNRESOLVED"
        );

        inventory.items.push(InventoryItem {
            id: "ue4ss:third-candidate".to_owned(),
            technology_candidate: "ue4ss".to_owned(),
            relative_path: "Pal\\Binaries\\Win64\\alternate".to_owned(),
            kind: "directory".to_owned(),
            validation_state: "candidate".to_owned(),
            evidence_summary: "unknown loader candidate".to_owned(),
            diagnostics: Vec::new(),
        });
        let base_observations = composite_identity_fixture().2;
        assert_eq!(
            composite_layout_correlation(
                &inventory,
                &base_observations,
                true,
                Some(&install_base),
                &package,
            )
            .status,
            "UNRESOLVED"
        );

        let mut workshop_inventory = crate::inventory::detect_all(&base_observations);
        workshop_inventory.items.push(InventoryItem {
            id: "workshop:ue4ss".to_owned(),
            technology_candidate: "workshop".to_owned(),
            relative_path: "SteamWorkshop\\1623730\\UE4SS-loader".to_owned(),
            kind: "directory".to_owned(),
            validation_state: "candidate".to_owned(),
            evidence_summary: "Workshop UE4SS package-shaped candidate".to_owned(),
            diagnostics: Vec::new(),
        });
        assert_eq!(
            composite_layout_correlation(
                &workshop_inventory,
                &base_observations,
                true,
                Some(&install_base),
                &package,
            )
            .status,
            "UNRESOLVED"
        );
    }

    #[test]
    fn composite_assessment_keeps_ambiguity_and_authority_boundaries() {
        let (root, inventory, observations, package) = composite_identity_fixture();
        let install_base = root.join("Pal/Binaries/Win64");
        let correlation = composite_layout_correlation(
            &inventory,
            &observations,
            true,
            Some(&install_base),
            &package,
        );
        let assessment = assess_with_correlation(
            &inventory,
            &observations,
            Some(&root.join("Pal/Binaries/Win64")),
            true,
            installed("VERSION_KNOWN", Some("2281fa31")),
            None,
            package,
            correlation,
        );
        assert_eq!(
            assessment.composite_layout_correlation.status,
            "CORRELATED_SAME_BUILD"
        );
        assert_eq!(assessment.ambiguous_candidates.len(), 2);
        assert!(assessment
            .blockers
            .contains(&"DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned()));
        assert_eq!(assessment.ownership, "NOT_GRANTED");
        assert_eq!(assessment.apply_authority, "NOT_GRANTED");
        assert_eq!(assessment.real_environment_writes, 0);
    }

    #[test]
    fn incomplete_or_ambiguous_ue4ss_detection_fails_closed() {
        let (root, mut inventory, observations, package) = exact_identity_fixture();
        inventory.complete = false;
        assert_eq!(
            refine_fixture(&root, &inventory, &observations, &package).state,
            "DETECTED_VERSION_UNKNOWN"
        );

        inventory.complete = true;
        inventory.items.push(InventoryItem {
            id: "ue4ss:ambiguous".to_owned(),
            technology_candidate: "ue4ss".to_owned(),
            relative_path: "Pal\\Binaries\\Win64".to_owned(),
            kind: "directory".to_owned(),
            validation_state: "candidate".to_owned(),
            evidence_summary: "layout".to_owned(),
            diagnostics: Vec::new(),
        });
        assert_eq!(
            refine_fixture(&root, &inventory, &observations, &package).state,
            "DETECTED_VERSION_UNKNOWN"
        );

        let unavailable = unknown_package("official package unavailable");
        assert_eq!(
            refine_fixture(&root, &inventory, &observations, &unavailable).state,
            "DETECTED_VERSION_UNKNOWN"
        );
        let mut unsafe_package = package.clone();
        unsafe_package.members[0].relative_path = "..\\UE4SS.dll".to_owned();
        assert_eq!(
            refine_fixture(&root, &inventory, &observations, &unsafe_package).state,
            "DETECTED_VERSION_UNKNOWN"
        );
    }

    #[test]
    fn known_version_preserves_authority_ceiling_and_target_comparison_semantics() {
        let (root, inventory, observations, package) = exact_identity_fixture();
        let known = refine_fixture(&root, &inventory, &observations, &package);
        let assessment = assess(
            &inventory,
            &observations,
            known.clone(),
            Some("2281fa31".to_owned()),
            package,
        );
        assert_eq!(assessment.target_status, "MATCH");
        assert_eq!(assessment.ownership, "NOT_GRANTED");
        assert_eq!(assessment.apply_authority, "NOT_GRANTED");
        assert_eq!(assessment.real_environment_writes, 0);
        assert_eq!(
            target_status(
                &Some("2281fa31".to_owned()),
                &installed("VERSION_KNOWN", Some("2281fa31"))
            ),
            "MATCH"
        );
        assert_eq!(
            target_status(
                &Some("2281fa31".to_owned()),
                &installed("VERSION_KNOWN", Some("other"))
            ),
            "CHANGE_REQUIRED"
        );
        assert_eq!(
            target_status(
                &Some("2281fa31".to_owned()),
                &installed("DETECTED_VERSION_UNKNOWN", None)
            ),
            "UNKNOWN"
        );
    }

    #[test]
    fn package_coordinates_are_root_independent_and_preserve_nested_members() {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm20-package-coordinate-{}",
            std::process::id()
        ));
        let win64 = root.join("Pal/Binaries/Win64");
        let ue4ss = win64.join("ue4ss");
        fs::create_dir_all(&ue4ss).expect("synthetic Win64 install base");
        write_test_file(&win64.join("dwmapi.dll"), b"old proxy");
        write_test_file(&ue4ss.join("UE4SS.dll"), b"old core");

        let observations = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\dwmapi.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: b"old proxy".len() as u64,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: b"old core".len() as u64,
            },
        ];
        let package = package_with_members(vec![
            member("dwmapi.dll", b"new proxy"),
            member("ue4ss\\UE4SS.dll", b"new core"),
            member("ue4ss\\UE4SS_SDK_Backends\\UE4SS.json", b"backend manifest"),
        ]);

        let build = |management_root: &str| {
            let inventory = inventory(management_root, Vec::new());
            let assessment =
                bounded_coexistence_assessment(&inventory, &observations, package.clone());
            build_update_plan(
                &win64,
                "C:\\Palworld",
                None,
                true,
                &inventory,
                &observations,
                installed("VERSION_KNOWN", Some("2281fa31")),
                selected(),
                package.clone(),
                assessment,
            )
        };

        let legacy_plan = build("Pal\\Binaries\\Win64");
        let current_plan = build("Pal\\Binaries\\Win64\\ue4ss");
        for plan in [&legacy_plan, &current_plan] {
            assert_eq!(plan.plan_status, "UE4SS_UPDATE_PLAN_READY", "{plan:?}");
            assert_eq!(
                plan.affected_targets,
                vec![
                    "dwmapi.dll",
                    "ue4ss\\UE4SS.dll",
                    "ue4ss\\UE4SS_SDK_Backends\\UE4SS.json"
                ]
            );
            assert_eq!(
                plan.backup_candidate_refs,
                vec!["dwmapi.dll", "ue4ss\\UE4SS.dll"]
            );
            assert!(plan.operations.iter().any(|operation| {
                operation.action == "REPLACE" && operation.relative_path == "dwmapi.dll"
            }));
            assert!(plan.operations.iter().any(|operation| {
                operation.action == "REPLACE" && operation.relative_path == "ue4ss\\UE4SS.dll"
            }));
            assert!(plan.operations.iter().any(|operation| {
                operation.action == "ADD"
                    && operation.relative_path == "ue4ss\\UE4SS_SDK_Backends\\UE4SS.json"
            }));
            assert!(!plan.operations.iter().any(|operation| operation
                .relative_path
                .eq_ignore_ascii_case("ue4ss\\dwmapi.dll")));
            assert_eq!(plan.ownership, "NOT_GRANTED");
            assert_eq!(plan.apply_authority, "NOT_GRANTED");
            assert_eq!(plan.real_environment_writes, 0);
        }
        assert_eq!(legacy_plan.operations, current_plan.operations);
        assert_eq!(legacy_plan.affected_targets, current_plan.affected_targets);
        assert_eq!(
            legacy_plan.backup_candidate_refs,
            current_plan.backup_candidate_refs
        );

        write_test_file(&win64.join("dwmapi.dll"), b"new proxy");
        let keep_plan = build("Pal\\Binaries\\Win64\\ue4ss");
        assert!(keep_plan.operations.iter().any(|operation| {
            operation.action == "KEEP" && operation.relative_path == "dwmapi.dll"
        }));
        assert!(!keep_plan
            .backup_candidate_refs
            .iter()
            .any(|path| path.eq_ignore_ascii_case("dwmapi.dll")));

        let absent_observations = observations
            .iter()
            .filter(|observation| !observation.relative_path.ends_with("dwmapi.dll"))
            .cloned()
            .collect::<Vec<_>>();
        let absent_win64 = root.join("absent/Pal/Binaries/Win64");
        fs::create_dir_all(absent_win64.join("ue4ss"))
            .expect("synthetic absent-proxy install root");
        write_test_file(&absent_win64.join("ue4ss/UE4SS.dll"), b"old core");
        let inventory = inventory("Pal\\Binaries\\Win64\\ue4ss", Vec::new());
        let assessment =
            bounded_coexistence_assessment(&inventory, &absent_observations, package.clone());
        let add_plan = build_update_plan(
            &absent_win64,
            "C:\\Palworld",
            None,
            true,
            &inventory,
            &absent_observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            selected(),
            package,
            assessment,
        );
        assert!(add_plan.operations.iter().any(|operation| {
            operation.action == "ADD" && operation.relative_path == "dwmapi.dll"
        }));
        assert!(!add_plan.operations.iter().any(|operation| operation
            .relative_path
            .eq_ignore_ascii_case("ue4ss\\dwmapi.dll")));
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
    fn bounded_coexistence_selects_current_root_and_preserves_legacy_fallback() {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm20-bounded-coexistence-{}",
            std::process::id()
        ));
        let current_file = root.join("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll");
        fs::create_dir_all(current_file.parent().expect("current parent"))
            .expect("synthetic current root");
        write_test_file(&current_file, b"old");
        let observations = bounded_coexistence_observations();
        let inventory = bounded_coexistence_inventory(&observations);
        let package = bounded_coexistence_package();
        let assessment = bounded_coexistence_assessment(&inventory, &observations, package.clone());

        assert_eq!(assessment.assessment, "UE4SS_MANAGEMENT_ASSESSMENT_READY");
        assert!(!assessment
            .blockers
            .contains(&"DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned()));
        assert_eq!(assessment.unknown_content_count, 0);
        assert!(assessment.files.iter().any(|file| {
            file.relative_path == "Pal\\Binaries\\Win64\\UE4SS.dll"
                && file.classification == "preserved legacy fallback evidence"
        }));
        assert!(assessment.files.iter().any(|file| {
            file.relative_path == "Pal\\Binaries\\Win64\\dwmapi.dll"
                && file.classification == "preserved loader proxy evidence"
        }));
        assert!(assessment.files.iter().any(|file| {
            file.relative_path.ends_with("UE4SS.log")
                && file.classification == "current-root/runtime evidence"
        }));
        assert_eq!(assessment.management_source, "EXTERNAL_OR_UNKNOWN");
        assert_eq!(assessment.ownership, "NOT_GRANTED");
        assert_eq!(assessment.apply_authority, "NOT_GRANTED");

        let plan = build_update_plan(
            &root.join("Pal/Binaries/Win64"),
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
        assert_eq!(plan.current_ue4ss.root_ref, CURRENT_UE4SS_ROOT);
        assert!(!plan.bounded_pretransition);
        assert!(plan.unknown_refs.is_empty());
        assert!(!plan
            .operations
            .iter()
            .any(|operation| { operation.relative_path == "Pal\\Binaries\\Win64\\UE4SS.dll" }));
        assert!(plan.operations.iter().any(|operation| {
            operation.action == "REPLACE" && operation.relative_path == "ue4ss\\UE4SS.dll"
        }));
        assert_eq!(plan.ownership, "NOT_GRANTED");
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
        assert_eq!(plan.real_environment_writes, 0);
    }

    #[test]
    fn bounded_pretransition_adds_only_the_missing_current_core() {
        let observations = bounded_pretransition_observations();
        let inventory = bounded_pretransition_inventory();
        let package = bounded_coexistence_package();
        let assessment = bounded_coexistence_assessment(&inventory, &observations, package.clone());

        assert_eq!(assessment.assessment, "UE4SS_MANAGEMENT_ASSESSMENT_READY");
        assert_eq!(assessment.unknown_content_count, 0);
        assert!(assessment.files.iter().any(|file| {
            file.relative_path == "Pal\\Binaries\\Win64\\UE4SS.dll"
                && file.classification == "preserved legacy fallback evidence"
        }));
        assert!(assessment.files.iter().any(|file| {
            file.relative_path.ends_with("ue4ss\\UE4SS.log")
                && file.classification == "current-root/runtime evidence"
        }));
        assert_eq!(assessment.management_source, "EXTERNAL_OR_UNKNOWN");
        assert_eq!(assessment.ownership, "NOT_GRANTED");
        assert_eq!(assessment.apply_authority, "NOT_GRANTED");

        let plan = build_update_plan(
            Path::new("C:\\missing-palworld\\Pal\\Binaries\\Win64"),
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
        assert!(plan.operations.iter().any(|operation| {
            operation.action == "ADD" && operation.relative_path == "ue4ss\\UE4SS.dll"
        }));
        assert!(!plan.operations.iter().any(|operation| operation
            .relative_path
            .eq_ignore_ascii_case("Pal\\Binaries\\Win64\\UE4SS.dll")));
        assert!(plan
            .backup_candidate_refs
            .iter()
            .all(|path| !path.eq_ignore_ascii_case("UE4SS.dll")));
        assert!(!plan
            .unknown_refs
            .iter()
            .any(|path| path.eq_ignore_ascii_case("UE4SS.log")));
        assert_eq!(plan.current_ue4ss.root_ref, CURRENT_UE4SS_ROOT);
        assert!(plan.bounded_pretransition);
        assert_eq!(
            plan.fresh_assessment.management_source,
            "EXTERNAL_OR_UNKNOWN"
        );
        assert_eq!(plan.ownership, "NOT_GRANTED");
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
        assert_eq!(plan.real_environment_writes, 0);
    }

    #[test]
    fn pretransition_preserves_genuine_current_unknowns() {
        let mut observations = bounded_pretransition_observations();
        observations.push(BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\ue4ss\\extra.dll".to_owned(),
            kind: "native-loader".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: 1,
        });
        let inventory = bounded_pretransition_inventory();
        let assessment = bounded_coexistence_assessment(
            &inventory,
            &observations,
            bounded_coexistence_package(),
        );

        assert_eq!(assessment.assessment, "BLOCKED");
        assert_eq!(assessment.unknown_content_count, 1);
        assert!(assessment.files.iter().any(|file| {
            file.relative_path.ends_with("ue4ss\\extra.dll")
                && file.classification == "unknown/external content"
        }));
        assert!(assessment
            .blockers
            .contains(&"UNKNOWN_UE4SS_CONTENT".to_owned()));
    }

    #[test]
    fn pretransition_gates_remain_fail_closed() {
        let base_observations = bounded_pretransition_observations();
        let base_inventory = bounded_pretransition_inventory();
        let package = bounded_coexistence_package();

        let mut override_observations = base_observations.clone();
        override_observations.push(BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\ue4ss\\override.txt".to_owned(),
            kind: "file".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: 1,
        });
        let override_assessment = bounded_coexistence_assessment(
            &base_inventory,
            &override_observations,
            package.clone(),
        );
        assert_ne!(
            override_assessment.assessment,
            "UE4SS_MANAGEMENT_ASSESSMENT_READY"
        );

        let mut proxy_observations = base_observations.clone();
        proxy_observations.push(BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\dwmapi.dll".to_owned(),
            kind: "native-loader".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: 5,
        });
        let proxy_assessment =
            bounded_coexistence_assessment(&base_inventory, &proxy_observations, package.clone());
        assert_ne!(
            proxy_assessment.assessment,
            "UE4SS_MANAGEMENT_ASSESSMENT_READY"
        );

        let mut alternate_inventory = base_inventory.clone();
        alternate_inventory.items.push(InventoryItem {
            id: "workshop:ue4ss".to_owned(),
            technology_candidate: "workshop".to_owned(),
            relative_path: "SteamWorkshop\\1623730\\UE4SS-loader".to_owned(),
            kind: "directory".to_owned(),
            validation_state: "candidate".to_owned(),
            evidence_summary: "workshop loader".to_owned(),
            diagnostics: Vec::new(),
        });
        let alternate_assessment = bounded_coexistence_assessment(
            &alternate_inventory,
            &base_observations,
            package.clone(),
        );
        assert_ne!(
            alternate_assessment.assessment,
            "UE4SS_MANAGEMENT_ASSESSMENT_READY"
        );

        let mut no_add_package = package;
        no_add_package
            .members
            .retain(|member| !normalize(&member.relative_path).ends_with("ue4ss.dll"));
        let no_add_assessment =
            bounded_coexistence_assessment(&base_inventory, &base_observations, no_add_package);
        assert_ne!(
            no_add_assessment.assessment,
            "UE4SS_MANAGEMENT_ASSESSMENT_READY"
        );
    }

    #[test]
    fn current_runtime_log_is_known_but_extra_current_content_stays_unknown() {
        let mut observations = bounded_coexistence_observations();
        observations.push(BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\ue4ss\\extra.dll".to_owned(),
            kind: "native-loader".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: 1,
        });
        let inventory = bounded_coexistence_inventory(&observations);
        let assessment = bounded_coexistence_assessment(
            &inventory,
            &observations,
            bounded_coexistence_package(),
        );

        assert_eq!(assessment.assessment, "BLOCKED");
        assert_eq!(assessment.unknown_content_count, 1);
        assert!(assessment.files.iter().any(|file| {
            file.relative_path.ends_with("UE4SS.log")
                && file.classification == "current-root/runtime evidence"
        }));
        assert!(assessment.files.iter().any(|file| {
            file.relative_path.ends_with("extra.dll")
                && file.classification == "unknown/external content"
        }));
        assert!(assessment
            .blockers
            .contains(&"UNKNOWN_UE4SS_CONTENT".to_owned()));
        assert!(!assessment
            .blockers
            .contains(&"DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned()));
    }

    #[test]
    fn override_or_alternate_loader_keeps_coexistence_fail_closed() {
        let mut override_observations = bounded_coexistence_observations();
        override_observations.push(BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\ue4ss\\override.txt".to_owned(),
            kind: "file".to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size: 1,
        });
        let override_inventory = bounded_coexistence_inventory(&override_observations);
        let override_assessment = bounded_coexistence_assessment(
            &override_inventory,
            &override_observations,
            bounded_coexistence_package(),
        );
        assert!(override_assessment
            .blockers
            .contains(&"DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned()));

        let mut alternate_observations = bounded_coexistence_observations();
        alternate_observations.push(BoundedObservation {
            relative_path: "Pal\\Binaries\\Win64\\Mods\\NativeMods\\UE4SS\\UE4SS.dll".to_owned(),
            kind: "native-loader".to_owned(),
            status: "observed".to_owned(),
            area: "legacy-ue4ss-mods".to_owned(),
            byte_size: 1,
        });
        let alternate_inventory = bounded_coexistence_inventory(&alternate_observations);
        let alternate_assessment = bounded_coexistence_assessment(
            &alternate_inventory,
            &alternate_observations,
            bounded_coexistence_package(),
        );
        assert!(alternate_assessment
            .blockers
            .contains(&"DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned()));
        assert_eq!(alternate_assessment.ownership, "NOT_GRANTED");
        assert_eq!(alternate_assessment.apply_authority, "NOT_GRANTED");
    }

    #[test]
    fn single_legacy_and_current_layouts_keep_existing_root_selection() {
        let legacy_observations = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\UE4SS.dll".to_owned(),
                kind: "native-loader".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 1,
            },
        ];
        let legacy_inventory = bounded_coexistence_inventory(&legacy_observations);
        let legacy_assessment = bounded_coexistence_assessment(
            &legacy_inventory,
            &legacy_observations,
            package_with_members(vec![member("UE4SS.dll", b"legacy core")]),
        );
        assert_eq!(
            legacy_assessment.assessment,
            "UE4SS_MANAGEMENT_ASSESSMENT_READY"
        );
        assert!(legacy_assessment.files.iter().any(|file| {
            file.relative_path.ends_with("UE4SS.dll")
                && file.classification == "official-package evidence"
        }));

        let current_observations = bounded_coexistence_observations()
            .into_iter()
            .filter(|observation| {
                normalize(&observation.relative_path) != format!("{LEGACY_UE4SS_ROOT}")
                    && normalize(&observation.relative_path)
                        != format!("{LEGACY_UE4SS_ROOT}\\ue4ss.dll")
            })
            .collect::<Vec<_>>();
        let current_inventory = bounded_coexistence_inventory(&current_observations);
        let current_assessment = bounded_coexistence_assessment(
            &current_inventory,
            &current_observations,
            bounded_coexistence_package(),
        );
        assert_eq!(
            current_assessment.assessment,
            "UE4SS_MANAGEMENT_ASSESSMENT_READY"
        );
        assert!(!current_assessment
            .blockers
            .contains(&"DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned()));
    }

    #[test]
    fn bounded_coexistence_preserves_protected_content_without_authority() {
        let mut observations = bounded_coexistence_observations();
        observations.extend([
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\Mods".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss-mods".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\Mods\\mods.json".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss-mods".to_owned(),
                byte_size: 4,
            },
        ]);
        let inventory = bounded_coexistence_inventory(&observations);
        let package = package_with_members(vec![
            member("ue4ss\\UE4SS.dll", b"new core"),
            member("ue4ss\\UE4SS-settings.ini", b"settings"),
            member("ue4ss\\Mods\\mods.json", b"package"),
        ]);
        let assessment = bounded_coexistence_assessment(&inventory, &observations, package.clone());
        assert!(assessment.protected_content_count >= 2);
        assert_eq!(assessment.unknown_content_count, 0);
        assert_eq!(assessment.ownership, "NOT_GRANTED");
        assert_eq!(assessment.apply_authority, "NOT_GRANTED");

        let root = std::env::temp_dir().join(format!(
            "palguard-pm20-protected-coexistence-{}",
            std::process::id()
        ));
        let current_file = root.join("Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll");
        fs::create_dir_all(current_file.parent().expect("current parent"))
            .expect("synthetic protected root");
        write_test_file(&current_file, b"old");
        let plan = build_update_plan(
            &root.join("Pal/Binaries/Win64"),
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
        assert!(plan
            .protected_refs
            .iter()
            .any(|path| path.eq_ignore_ascii_case("ue4ss\\ue4ss-settings.ini")));
        assert!(plan
            .protected_refs
            .iter()
            .any(|path| path.eq_ignore_ascii_case("ue4ss\\mods\\mods.json")));
        assert!(!plan.operations.iter().any(|operation| {
            matches!(operation.action.as_str(), "ADD" | "REPLACE")
                && (operation.relative_path.ends_with("UE4SS-settings.ini")
                    || operation.relative_path.ends_with("Mods\\mods.json"))
        }));
        assert_eq!(plan.ownership, "NOT_GRANTED");
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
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
    fn ambiguous_candidates_keep_marker_evidence_bound_to_each_root() {
        let observations = bounded_coexistence_observations();
        let inventory = bounded_coexistence_inventory(&observations);
        let result = assess(
            &inventory,
            &observations,
            installed("DETECTED_VERSION_UNKNOWN", None),
            None,
            unknown_package("test package"),
        );

        assert_eq!(result.installed.state, "DETECTED_VERSION_UNKNOWN");
        assert_eq!(result.ownership, "NOT_GRANTED");
        assert_eq!(result.apply_authority, "NOT_GRANTED");
        assert_eq!(result.real_environment_writes, 0);
        assert!(result
            .blockers
            .contains(&"DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE".to_owned()));
        assert_eq!(result.ambiguous_candidates.len(), 2);

        let legacy = result
            .ambiguous_candidates
            .iter()
            .find(|candidate| candidate.root_ref.eq_ignore_ascii_case(LEGACY_UE4SS_ROOT))
            .expect("legacy candidate");
        assert_eq!(legacy.classification, "legacy UE4SS layout candidate");
        assert!(legacy
            .evidence
            .contains(&"Pal\\Binaries\\Win64\\UE4SS.dll".to_owned()));
        assert!(!legacy
            .evidence
            .contains(&"Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll".to_owned()));

        let current = result
            .ambiguous_candidates
            .iter()
            .find(|candidate| candidate.root_ref.eq_ignore_ascii_case(CURRENT_UE4SS_ROOT))
            .expect("current candidate");
        assert_eq!(current.classification, "current UE4SS layout candidate");
        assert!(current
            .evidence
            .contains(&"Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll".to_owned()));
        assert!(current
            .evidence
            .contains(&"Pal\\Binaries\\Win64\\ue4ss\\UE4SS-settings.ini".to_owned()));
        assert!(!current
            .evidence
            .contains(&"Pal\\Binaries\\Win64\\UE4SS.dll".to_owned()));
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
            member("ue4ss\\ue4ss.dll", b"new"),
            member("new.dll", b"new target"),
            member("ue4ss\\UE4SS-settings.ini", b"official default"),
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
            &root.join("Pal/Binaries/Win64"),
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
        assert_eq!(plan.backup_candidate_refs, vec!["ue4ss\\ue4ss.dll"]);
        assert_eq!(plan.affected_targets, vec!["new.dll", "ue4ss\\ue4ss.dll"]);
        assert!(plan
            .operations
            .iter()
            .any(|operation| operation.action == "REPLACE"
                && operation.relative_path == "ue4ss\\ue4ss.dll"));
        assert!(plan
            .operations
            .iter()
            .any(|operation| operation.action == "ADD" && operation.relative_path == "new.dll"));
        assert!(plan.operations.iter().any(|operation| {
            operation.action == "PRESERVE_PROTECTED"
                && operation.relative_path == "ue4ss\\ue4ss-settings.ini"
        }));
        assert!(plan.operations.iter().any(|operation| {
            operation.action == "PRESERVE_UNKNOWN" && operation.relative_path == "ue4ss\\extra.dll"
        }));
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
        assert_eq!(plan.real_environment_writes, 0);
        assert!(plan
            .expected_post_state
            .iter()
            .any(|entry| entry.relative_path == "ue4ss\\extra.dll"
                && entry.state == "PRESERVED_UNKNOWN"));
    }

    #[test]
    fn legacy_flat_root_filters_game_content_but_preserves_ue4ss_and_runtime_evidence() {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm20-namespace-boundary-{}",
            std::process::id()
        ));
        let win64_root = root.join("Pal\\Binaries\\Win64");
        fs::create_dir_all(&win64_root).expect("synthetic legacy root");
        write_test_file(&win64_root.join("boost_1_83.dll"), b"boost");
        write_test_file(&win64_root.join("tbb.dll"), b"tbb");
        write_test_file(&win64_root.join("tbb12.dll"), b"tbb12");

        let observed = |path: &str, kind: &str, byte_size: u64| BoundedObservation {
            relative_path: path.to_owned(),
            kind: kind.to_owned(),
            status: "observed".to_owned(),
            area: "binaries-win64".to_owned(),
            byte_size,
        };
        let observations = vec![
            observed("Pal\\Binaries\\Win64", "directory", 0),
            observed("Pal\\Binaries\\Win64\\UE4SS.dll", "native-loader", 0),
            observed("Pal\\Binaries\\Win64\\dwmapi.dll", "native-loader", 0),
            observed("Pal\\Binaries\\Win64\\boost_1_83.dll", "native-loader", 5),
            observed("Pal\\Binaries\\Win64\\tbb.dll", "native-loader", 3),
            observed("Pal\\Binaries\\Win64\\tbb12.dll", "native-loader", 4),
            observed("Pal\\Binaries\\Win64\\D3D12", "directory", 0),
            observed(
                "Pal\\Binaries\\Win64\\OpenImageDenoise.dll",
                "native-loader",
                0,
            ),
            observed(
                "Pal\\Binaries\\Win64\\Palworld-Win64-Shipping.exe",
                "file",
                0,
            ),
            observed("Pal\\Binaries\\Win64\\ue4ss\\extra.dll", "native-loader", 0),
        ];
        let package = package_with_members(vec![
            member("boost_1_83.dll", b"boost"),
            member("tbb.dll", b"tbb"),
            member("tbb12.dll", b"tbb12"),
            member("runtime.dll", b"runtime"),
        ]);
        let inventory = inventory("Pal\\Binaries\\Win64", Vec::new());
        let assessment = assess(
            &inventory,
            &observations,
            installed("VERSION_UNKNOWN", None),
            None,
            package.clone(),
        );
        let plan = build_update_plan(
            &root.join("Pal/Binaries/Win64"),
            "C:\\Palworld",
            None,
            true,
            &inventory,
            &observations,
            installed("VERSION_UNKNOWN", None),
            selected(),
            package,
            assessment.clone(),
        );

        assert_eq!(
            assessment.unknown_content_count, 3,
            "only legacy UE4SS evidence and current-root unknown content remain"
        );
        assert!(assessment
            .files
            .iter()
            .any(|file| file.relative_path.ends_with("UE4SS.dll")));
        assert!(assessment
            .files
            .iter()
            .any(|file| file.relative_path.ends_with("dwmapi.dll")));
        for path in [
            "Pal\\Binaries\\Win64\\D3D12",
            "Pal\\Binaries\\Win64\\OpenImageDenoise.dll",
            "Pal\\Binaries\\Win64\\Palworld-Win64-Shipping.exe",
        ] {
            assert!(!assessment
                .files
                .iter()
                .any(|file| file.relative_path == path));
            assert!(!plan.unknown_refs.iter().any(|ref_path| ref_path == path));
            assert!(!plan
                .operations
                .iter()
                .any(|operation| operation.relative_path == path));
        }
        for path in ["boost_1_83.dll", "tbb.dll", "tbb12.dll"] {
            assert!(assessment.files.iter().any(|file| {
                file.relative_path.ends_with(path)
                    && file.classification == "official-package evidence"
            }));
        }
        assert!(plan.unknown_refs.iter().any(|path| path == "ue4ss.dll"));
        assert!(plan.unknown_refs.iter().any(|path| path == "dwmapi.dll"));
        assert!(plan
            .unknown_refs
            .iter()
            .any(|path| path == "ue4ss\\extra.dll"));
        assert_eq!(assessment.management_source, "EXTERNAL_OR_UNKNOWN");
        assert_eq!(assessment.apply_authority, "NOT_GRANTED");
        assert_eq!(assessment.ownership, "NOT_GRANTED");
        assert_eq!(assessment.installed.state, "VERSION_UNKNOWN");
        assert_eq!(assessment.target_status, "UNKNOWN");
        assert!(assessment
            .blockers
            .contains(&"INSTALLED_UE4SS_VERSION_UNKNOWN".to_owned()));
        assert!(assessment
            .blockers
            .contains(&"UE4SS_TARGET_COMPARISON_UNKNOWN".to_owned()));
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
        assert_eq!(plan.ownership, "NOT_GRANTED");
        assert_eq!(plan.real_environment_writes, 0);
    }

    #[test]
    fn update_plan_excludes_prefixed_protected_package_members_but_keeps_runtime_mutations() {
        let root = std::env::temp_dir().join(format!(
            "palguard-pm20-protected-members-{}",
            std::process::id()
        ));
        let ue4ss_root = root.join("Pal\\Binaries\\Win64\\ue4ss");
        fs::create_dir_all(&ue4ss_root).expect("synthetic protected-member root");
        fs::create_dir_all(ue4ss_root.join("Mods")).expect("synthetic Mods directory");
        write_test_file(&ue4ss_root.join("Mods\\mods.json"), b"user mods json");
        let observations = vec![
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64".to_owned(),
                kind: "directory".to_owned(),
                status: "observed".to_owned(),
                area: "ue4ss".to_owned(),
                byte_size: 0,
            },
            BoundedObservation {
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\Mods\\mods.json".to_owned(),
                kind: "file".to_owned(),
                status: "observed".to_owned(),
                area: "binaries-win64".to_owned(),
                byte_size: 14,
            },
        ];
        let package = package_with_members(vec![
            member("ue4ss\\UE4SS-settings.ini", b"official settings"),
            member("ue4ss\\Mods\\mods.json", b"official mods json"),
            member("ue4ss\\Mods\\mods.txt", b"official mods txt"),
            member("ue4ss\\runtime.dll", b"runtime"),
        ]);
        let inventory = inventory("Pal\\Binaries\\Win64", Vec::new());
        let assessment = assess(
            &inventory,
            &observations,
            installed("VERSION_UNKNOWN", None),
            None,
            package.clone(),
        );
        let plan = build_update_plan(
            &root.join("Pal/Binaries/Win64"),
            "C:\\Palworld",
            None,
            true,
            &inventory,
            &observations,
            installed("VERSION_UNKNOWN", None),
            selected(),
            package,
            assessment,
        );

        assert!(!plan.operations.iter().any(|operation| {
            matches!(operation.action.as_str(), "ADD" | "REPLACE")
                && [
                    "ue4ss\\UE4SS-settings.ini",
                    "ue4ss\\Mods\\mods.json",
                    "ue4ss\\Mods\\mods.txt",
                ]
                .contains(&operation.relative_path.as_str())
        }));
        assert!(!plan
            .backup_candidate_refs
            .iter()
            .any(|path| path.eq_ignore_ascii_case("ue4ss\\Mods\\mods.json")));
        assert!(plan
            .protected_refs
            .iter()
            .any(|path| path.eq_ignore_ascii_case("ue4ss\\Mods\\mods.json")));
        assert!(plan.operations.iter().any(|operation| {
            operation.action == "ADD" && operation.relative_path == "ue4ss\\runtime.dll"
        }));
        assert!(plan.unknown_refs.is_empty());
        assert_eq!(
            plan.fresh_assessment.management_source,
            "EXTERNAL_OR_UNKNOWN"
        );
        assert_eq!(plan.fresh_assessment.assessment, "UNKNOWN");
        assert_eq!(plan.apply_authority, "NOT_GRANTED");
        assert_eq!(plan.ownership, "NOT_GRANTED");
        assert_eq!(plan.real_environment_writes, 0);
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
            Path::new("C:\\missing-palworld\\Pal\\Binaries\\Win64"),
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
        let package = package_with_members(vec![member("ue4ss\\ue4ss.dll", b"same")]);
        let inventory = inventory("Pal\\Binaries\\Win64\\ue4ss", Vec::new());
        let assessment = assess(
            &inventory,
            &observations,
            installed("VERSION_KNOWN", Some("2281fa31")),
            Some("2281fa31".to_owned()),
            package.clone(),
        );
        let plan = build_update_plan(
            &root.join("Pal/Binaries/Win64"),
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
