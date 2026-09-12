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
use std::collections::HashSet;

const SCHEMA: &str = "palguard.pm12g.ue4ss-management-assessment.v1";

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{DetectorResult, DetectorStatus, InventoryItem};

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
}
