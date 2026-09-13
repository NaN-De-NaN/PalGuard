//! Read-only version intelligence for the two PM-12C supported prerequisites.
//!
//! The upstream catalog is intentionally fixed in this module.  Callers cannot
//! provide an owner, repository, URL, token, or asset download target.  GitHub
//! release JSON is treated as untrusted input and is validated before it enters
//! the report DTO.

use crate::inventory::InventoryResult;
use reqwest::header::{ACCEPT, LOCATION, USER_AGENT};
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::collections::HashSet;
use std::time::Duration;

const PALSCHEMA_ENDPOINT: &str = "https://api.github.com/repos/Okaetsu/PalSchema/releases/latest";
const PALSCHEMA_RELEASES_ENDPOINT: &str =
    "https://api.github.com/repos/Okaetsu/PalSchema/releases?per_page=30";
const UE4SS_ENDPOINT: &str = "https://api.github.com/repos/Okaetsu/RE-UE4SS/releases/latest";
const MAX_RELEASE_RESPONSE_BYTES: usize = 512 * 1024;
const MAX_RELEASE_BODY_BYTES: usize = 64 * 1024;
const MAX_RELEASE_URL_LENGTH: usize = 512;
const MAX_TAG_LENGTH: usize = 128;
const MAX_RELEASE_NAME_LENGTH: usize = 256;
const MAX_ASSETS: usize = 32;
const MAX_RELEASES: usize = 30;
const MAX_ASSET_NAME_LENGTH: usize = 256;
const MAX_ASSET_SIZE: i64 = 2 * 1024 * 1024 * 1024;
const MAX_ERROR_LENGTH: usize = 256;
const MAX_EVIDENCE_ITEMS: usize = 8;
const MAX_EVIDENCE_LENGTH: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Component {
    PalSchema,
    Ue4ssPalworld,
}

impl Component {
    fn id(self) -> &'static str {
        match self {
            Self::PalSchema => "palschema",
            Self::Ue4ssPalworld => "ue4ss-palworld",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::PalSchema => "PalSchema",
            Self::Ue4ssPalworld => "UE4SS for Palworld",
        }
    }

    fn technology_candidate(self) -> &'static str {
        match self {
            Self::PalSchema => "palschema",
            Self::Ue4ssPalworld => "ue4ss",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct CatalogEntry {
    component: Component,
    owner: &'static str,
    repository: &'static str,
    endpoint: &'static str,
}

const CATALOG: [CatalogEntry; 2] = [
    CatalogEntry {
        component: Component::PalSchema,
        owner: "Okaetsu",
        repository: "PalSchema",
        endpoint: PALSCHEMA_ENDPOINT,
    },
    CatalogEntry {
        component: Component::Ue4ssPalworld,
        owner: "Okaetsu",
        repository: "RE-UE4SS",
        endpoint: UE4SS_ENDPOINT,
    },
];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrerequisiteVersionReport {
    pub status: String,
    pub write_capability: String,
    pub checked_at_utc: String,
    pub items: Vec<PrerequisiteVersionStatus>,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrerequisiteVersionStatus {
    pub component: String,
    pub management_source: String,
    pub installed: InstalledVersionEvidence,
    pub upstream: UpstreamReleaseEvidence,
    pub comparison_status: String,
    pub compatibility_status: String,
    pub required_ue4ss: Option<String>,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InstalledVersionEvidence {
    pub state: String,
    pub version: Option<String>,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Ue4ssPrerequisiteAssessment {
    pub status: String,
    pub required_identity: Option<String>,
    pub installed: InstalledVersionEvidence,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpstreamReleaseEvidence {
    pub status: String,
    pub release_id: Option<u64>,
    pub tag: Option<String>,
    pub name: Option<String>,
    pub published_at: Option<String>,
    pub runtime_asset: Option<RuntimeAssetEvidence>,
    pub release_catalog: Vec<PalSchemaReleaseEvidence>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeAssetEvidence {
    pub name: String,
    pub size: i64,
    pub asset_id: u64,
    pub digest: Option<String>,
    pub download_url: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PalSchemaReleaseEvidence {
    pub repository: String,
    pub release_id: u64,
    pub tag: String,
    pub required_ue4ss: Option<String>,
    pub published_at: Option<String>,
    pub draft: bool,
    pub prerelease: bool,
    pub asset: Option<PalSchemaAssetEvidence>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PalSchemaAssetEvidence {
    pub asset_id: u64,
    pub name: String,
    pub size: u64,
    pub digest: Option<String>,
    pub download_url: String,
}

#[derive(Debug, Clone)]
struct ReleaseMetadata {
    release_id: u64,
    tag: String,
    name: Option<String>,
    published_at: Option<String>,
    body: String,
    runtime_asset: Option<RuntimeAssetEvidence>,
}

#[derive(Debug, Clone)]
struct InstalledEvidence {
    state: &'static str,
    version: Option<String>,
    evidence: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    id: u64,
    url: String,
    draft: bool,
    prerelease: bool,
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    published_at: Option<String>,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    id: u64,
    name: String,
    size: i64,
    digest: Option<String>,
    browser_download_url: String,
}

pub async fn check_prerequisites(inventory: &InventoryResult) -> PrerequisiteVersionReport {
    let client = build_http_client();

    let installed = installed_evidence(inventory);
    let mut reports = Vec::with_capacity(CATALOG.len());
    let mut diagnostics = Vec::new();

    for entry in CATALOG {
        let upstream = match &client {
            Ok(client) => fetch_latest_release(client, entry).await,
            Err(error) => Err(format!("HTTP client unavailable: {error}")),
        };
        let mut report = build_component_status(
            entry.component,
            installed_for(entry.component, &installed),
            upstream,
        );
        if matches!(entry.component, Component::PalSchema) {
            match &client {
                Ok(client) => match fetch_palschema_release_catalog(client).await {
                    Ok(catalog) => report.upstream.release_catalog = catalog,
                    Err(error) => diagnostics.push(format!("RELEASE_CATALOG_UNKNOWN:{error}")),
                },
                Err(error) => diagnostics.push(format!("RELEASE_CATALOG_UNKNOWN:{error}")),
            }
        }
        if let Some(error) = report.upstream.error.as_deref() {
            diagnostics.push(format!("UPSTREAM_UNKNOWN:{}:{error}", entry.component.id()));
        }
        reports.push(report);
    }

    apply_compatibility(&mut reports, &installed);

    if has_duplicate_management_source_candidate(inventory) {
        diagnostics.push("DUPLICATE_MANAGEMENT_SOURCE_CANDIDATE".to_owned());
    }

    PrerequisiteVersionReport {
        status: "PM12C_PREREQUISITE_VERSION_INTELLIGENCE_PASS".to_owned(),
        write_capability: "WRITE_CAPABILITY_NOT_AUTHORIZED".to_owned(),
        checked_at_utc: current_timestamp(),
        items: reports,
        diagnostics,
    }
}

/// Returns the bounded, backend-owned PalSchema release catalog.  The caller
/// never supplies an owner, repository, URL, or asset locator.
pub async fn list_palschema_releases() -> Result<Vec<PalSchemaReleaseEvidence>, String> {
    let client = build_http_client()?;
    fetch_palschema_release_catalog(&client).await
}

fn build_http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| error.to_string())
}

fn current_timestamp() -> String {
    // A stable, bounded marker is preferable to claiming a wall-clock value when
    // the host clock is unavailable.  The UI only uses this as freshness context.
    chrono_like_timestamp()
}

fn chrono_like_timestamp() -> String {
    // RFC3339 formatting without another dependency.  The timestamp is only
    // informational; release metadata remains the authority for upstream state.
    format!(
        "unix:{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0)
    )
}

fn installed_evidence(inventory: &InventoryResult) -> [(Component, InstalledEvidence); 2] {
    [
        (
            Component::PalSchema,
            installed_evidence_for(inventory, Component::PalSchema),
        ),
        (
            Component::Ue4ssPalworld,
            installed_evidence_for(inventory, Component::Ue4ssPalworld),
        ),
    ]
}

fn installed_for(
    component: Component,
    evidence: &[(Component, InstalledEvidence); 2],
) -> InstalledEvidence {
    evidence
        .iter()
        .find(|(candidate, _)| *candidate == component)
        .map(|(_, value)| value.clone())
        .unwrap_or(InstalledEvidence {
            state: "NOT_DETECTED",
            version: None,
            evidence: vec!["No supported installed evidence was observed.".to_owned()],
        })
}

fn installed_evidence_for(inventory: &InventoryResult, component: Component) -> InstalledEvidence {
    let detector_uncertain = matches!(component, Component::Ue4ssPalworld)
        && (!inventory.complete
            || inventory
                .detectors
                .iter()
                .find(|detector| detector.detector == "ue4ss")
                .is_some_and(|detector| {
                    detector.status != crate::inventory::DetectorStatus::Complete
                        || detector
                            .diagnostics
                            .iter()
                            .any(|diagnostic| diagnostic == "AMBIGUOUS")
                }));
    let matches = inventory
        .items
        .iter()
        .filter(|item| item.technology_candidate == component.technology_candidate())
        .take(MAX_EVIDENCE_ITEMS)
        .collect::<Vec<_>>();
    if matches.is_empty() {
        return InstalledEvidence {
            state: if detector_uncertain {
                "DETECTED_VERSION_UNKNOWN"
            } else {
                "NOT_DETECTED"
            },
            version: None,
            evidence: vec![if detector_uncertain {
                format!(
                    "{} identity is unknown because the bounded detector observation was incomplete or ambiguous.",
                    component.label()
                )
            } else {
                format!(
                    "{} was not observed by the bounded detector.",
                    component.label()
                )
            }],
        };
    }
    let mut evidence = matches
        .iter()
        .map(|item| bounded_evidence(&item.evidence_summary))
        .collect::<Vec<_>>();
    if matches!(component, Component::Ue4ssPalworld) && !detector_uncertain {
        let identities = matches
            .iter()
            .flat_map(|item| {
                item.diagnostics
                    .iter()
                    .chain(std::iter::once(&item.evidence_summary))
            })
            .filter_map(|value| parse_ue4ss_identity(value))
            .collect::<HashSet<_>>();
        if identities.len() == 1 {
            return InstalledEvidence {
                state: "VERSION_KNOWN",
                version: identities.into_iter().next(),
                evidence: {
                    evidence
                        .push("Explicit bounded UE4SS build/release identity observed.".to_owned());
                    evidence
                },
            };
        }
        if identities.len() > 1 {
            evidence.push(
                "Conflicting explicit UE4SS build/release identities were observed.".to_owned(),
            );
            evidence
                .push("UE4SS identity is ambiguous and is not used for compatibility.".to_owned());
        }
    }
    if detector_uncertain {
        evidence.push(
            "UE4SS identity is not authoritative because the fresh detector evidence is incomplete or ambiguous."
                .to_owned(),
        );
    }
    evidence.push("Path and filename evidence is not treated as a version.".to_owned());
    InstalledEvidence {
        state: "DETECTED_VERSION_UNKNOWN",
        version: None,
        evidence,
    }
}

/// Extract only an explicitly labelled identity from already-bounded detector
/// evidence. Layout, filenames, and arbitrary hexadecimal strings are never
/// promoted to a UE4SS version/build authority.
fn parse_ue4ss_identity(value: &str) -> Option<String> {
    const MARKERS: [&str; 4] = [
        "UE4SS_IDENTITY:",
        "UE4SS_BUILD:",
        "UE4SS_VERSION:",
        "UE4SS_BUILD_RELEASE:",
    ];
    value.lines().find_map(|line| {
        let line = line.trim();
        let marker = MARKERS.iter().find(|marker| {
            line.get(..marker.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(marker))
                && line.len() > marker.len()
        })?;
        let identity = line[marker.len()..].trim();
        if identity.len() > MAX_TAG_LENGTH
            || identity.is_empty()
            || !identity
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
        {
            return None;
        }
        Some(identity.to_ascii_lowercase())
    })
}

pub(crate) fn installed_ue4ss_evidence(inventory: &InventoryResult) -> InstalledVersionEvidence {
    let evidence = installed_evidence_for(inventory, Component::Ue4ssPalworld);
    InstalledVersionEvidence {
        state: evidence.state.to_owned(),
        version: evidence.version,
        evidence: evidence.evidence,
    }
}

pub(crate) fn installed_palschema_evidence(
    inventory: &InventoryResult,
) -> InstalledVersionEvidence {
    let evidence = installed_evidence_for(inventory, Component::PalSchema);
    InstalledVersionEvidence {
        state: evidence.state.to_owned(),
        version: evidence.version,
        evidence: evidence.evidence,
    }
}

pub(crate) fn assess_ue4ss_prerequisite(
    required_identity: Option<&str>,
    installed: InstalledVersionEvidence,
) -> Ue4ssPrerequisiteAssessment {
    let required_identity = required_identity.map(|value| value.to_ascii_lowercase());
    let status = match (
        required_identity.as_deref(),
        installed.state.as_str(),
        installed.version.as_deref(),
    ) {
        (_, "NOT_DETECTED", _) => "UE4SS_NOT_DETECTED",
        (None, _, _) => "UE4SS_PREREQUISITE_UNKNOWN",
        (_, "DETECTED_VERSION_UNKNOWN", _) => "UE4SS_PREREQUISITE_UNKNOWN",
        (Some(required), "VERSION_KNOWN", Some(installed)) if required == installed => {
            "UE4SS_PREREQUISITE_MATCH"
        }
        (Some(_), "VERSION_KNOWN", Some(_)) => "UE4SS_PREREQUISITE_MISMATCH",
        _ => "UE4SS_PREREQUISITE_UNKNOWN",
    };
    let mut evidence = installed.evidence.clone();
    if required_identity.is_some() {
        evidence.push(
            "Required identity is sourced only from the identified official PalSchema release."
                .to_owned(),
        );
    } else {
        evidence.push(
            "The identified PalSchema release did not provide one unambiguous UE4SS identity."
                .to_owned(),
        );
    }
    Ue4ssPrerequisiteAssessment {
        status: status.to_owned(),
        required_identity,
        installed,
        evidence,
    }
}

fn bounded_evidence(value: &str) -> String {
    value.chars().take(MAX_EVIDENCE_LENGTH).collect()
}

fn build_component_status(
    component: Component,
    installed: InstalledEvidence,
    upstream: Result<ReleaseMetadata, String>,
) -> PrerequisiteVersionStatus {
    let (upstream_dto, metadata) = match upstream {
        Ok(release) => (
            UpstreamReleaseEvidence {
                status: "AVAILABLE".to_owned(),
                release_id: Some(release.release_id),
                tag: Some(release.tag.clone()),
                name: release.name.clone(),
                published_at: release.published_at.clone(),
                runtime_asset: release.runtime_asset.clone(),
                release_catalog: Vec::new(),
                error: None,
            },
            Some(release),
        ),
        Err(error) => (
            UpstreamReleaseEvidence {
                status: "UNKNOWN".to_owned(),
                release_id: None,
                tag: None,
                name: None,
                published_at: None,
                runtime_asset: None,
                release_catalog: Vec::new(),
                error: Some(bounded_error(&error)),
            },
            None,
        ),
    };

    let comparison_status =
        compare_component(component, installed.version.as_deref(), metadata.as_ref());
    let required_ue4ss = metadata
        .as_ref()
        .and_then(|release| {
            (matches!(component, Component::PalSchema))
                .then(|| resolve_required_ue4ss(&release.body))
        })
        .flatten();
    let compatibility_status = "COMPATIBILITY_UNKNOWN".to_owned();

    PrerequisiteVersionStatus {
        component: component.label().to_owned(),
        management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
        installed: InstalledVersionEvidence {
            state: installed.state.to_owned(),
            version: installed.version,
            evidence: installed.evidence,
        },
        upstream: upstream_dto,
        comparison_status,
        compatibility_status,
        required_ue4ss,
        evidence: vec![
            "Only the fixed Okaetsu upstream release endpoint is consulted.".to_owned(),
            "No download or install action is available in PM-12C.".to_owned(),
        ],
    }
}

fn apply_compatibility(
    reports: &mut [PrerequisiteVersionStatus],
    installed: &[(Component, InstalledEvidence); 2],
) {
    let pal_schema = reports
        .iter()
        .find(|report| report.component == Component::PalSchema.label())
        .cloned();
    let installed_pal_schema = installed
        .iter()
        .find(|(component, _)| *component == Component::PalSchema)
        .and_then(|(_, evidence)| evidence.version.as_deref());
    let required = pal_schema.as_ref().and_then(|report| {
        (installed_pal_schema == report.upstream.tag.as_deref())
            .then(|| report.required_ue4ss.clone())
            .flatten()
    });
    let installed_ue4ss = installed
        .iter()
        .find(|(component, _)| *component == Component::Ue4ssPalworld)
        .and_then(|(_, evidence)| evidence.version.as_deref());
    let status = match (required.as_deref(), installed_ue4ss) {
        (Some(required), Some(installed)) if required == installed => "COMPATIBLE",
        (Some(_), Some(_)) => "COMPATIBILITY_MISMATCH",
        _ => "COMPATIBILITY_UNKNOWN",
    };
    for report in reports {
        report.compatibility_status = status.to_owned();
    }
}

fn bounded_error(value: &str) -> String {
    value.chars().take(MAX_ERROR_LENGTH).collect()
}

fn compare_component(
    component: Component,
    installed: Option<&str>,
    upstream: Option<&ReleaseMetadata>,
) -> String {
    let Some(release) = upstream else {
        return "LATEST_UNKNOWN".to_owned();
    };
    let Some(installed) = installed else {
        return "VERSION_UNKNOWN".to_owned();
    };
    match component {
        Component::PalSchema => match (parse_semver(installed), parse_semver(&release.tag)) {
            (Some(left), Some(right)) if left == right => "CURRENT".to_owned(),
            (Some(left), Some(right)) if left < right => "UPDATE_AVAILABLE".to_owned(),
            (Some(_), Some(_)) => "VERSION_UNKNOWN".to_owned(),
            _ => "VERSION_UNKNOWN".to_owned(),
        },
        Component::Ue4ssPalworld => {
            if installed == release.tag {
                "CURRENT".to_owned()
            } else {
                "UPDATE_AVAILABLE".to_owned()
            }
        }
    }
}

fn parse_semver(value: &str) -> Option<(u64, u64, u64)> {
    let value = value.strip_prefix('v').unwrap_or(value);
    let mut parts = value.split('.');
    let result = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    if parts.next().is_some() || value.len() > MAX_TAG_LENGTH {
        return None;
    }
    Some(result)
}

fn resolve_required_ue4ss(body: &str) -> Option<String> {
    let lower = body.to_ascii_lowercase();
    let mut candidates = HashSet::new();
    for (index, _) in lower.match_indices("ue4ss") {
        let start = index.saturating_add("ue4ss".len());
        let end = (start + 96).min(lower.len());
        for token in lower[start..end].split(|character: char| !character.is_ascii_alphanumeric()) {
            if (7..=40).contains(&token.len())
                && token.bytes().all(|byte| byte.is_ascii_hexdigit())
                && token.bytes().any(|byte| byte.is_ascii_alphabetic())
            {
                candidates.insert(token.to_owned());
            }
        }
    }
    if candidates.len() != 1 {
        return None;
    }
    candidates.into_iter().next()
}

async fn fetch_latest_release(
    client: &reqwest::Client,
    entry: CatalogEntry,
) -> Result<ReleaseMetadata, String> {
    if !entry.endpoint.starts_with("https://api.github.com/repos/")
        || !entry.endpoint.ends_with("/releases/latest")
    {
        return Err("fixed endpoint validation failed".to_owned());
    }
    let response = client
        .get(entry.endpoint)
        .header(ACCEPT, "application/vnd.github+json")
        .header(USER_AGENT, "PalGuard-PM12C/1")
        .send()
        .await
        .map_err(|error| format!("network failure: {error}"))?;
    if response.url().as_str() != entry.endpoint {
        return Err("redirected metadata endpoint rejected".to_owned());
    }
    if !response.status().is_success() {
        return Err(format!(
            "upstream HTTP status {}",
            response.status().as_u16()
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RELEASE_RESPONSE_BYTES as u64)
    {
        return Err("release response exceeds the bounded size".to_owned());
    }
    let mut body = Vec::new();
    let mut response = response;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("response read failure: {error}"))?
    {
        if body.len().saturating_add(chunk.len()) > MAX_RELEASE_RESPONSE_BYTES {
            return Err("release response exceeds the bounded size".to_owned());
        }
        body.extend_from_slice(&chunk);
    }
    parse_release_payload(&body, entry)
}

async fn fetch_release_endpoint(
    client: &reqwest::Client,
    endpoint: &str,
    entry: CatalogEntry,
    user_agent: &str,
) -> Result<ReleaseMetadata, String> {
    let expected_prefix = format!(
        "https://api.github.com/repos/{}/{}/releases/tags/",
        entry.owner, entry.repository
    );
    if !endpoint.starts_with(&expected_prefix)
        || endpoint.len() <= expected_prefix.len()
        || !valid_ue4ss_identity(&endpoint[expected_prefix.len()..])
    {
        return Err("exact release endpoint validation failed".to_owned());
    }
    let response = client
        .get(endpoint)
        .header(ACCEPT, "application/vnd.github+json")
        .header(USER_AGENT, user_agent)
        .send()
        .await
        .map_err(|error| format!("network failure: {error}"))?;
    if response.url().as_str() != endpoint {
        return Err("redirected exact release endpoint rejected".to_owned());
    }
    if !response.status().is_success() {
        return Err(format!(
            "upstream HTTP status {}",
            response.status().as_u16()
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RELEASE_RESPONSE_BYTES as u64)
    {
        return Err("release response exceeds the bounded size".to_owned());
    }
    let mut body = Vec::new();
    let mut response = response;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("response read failure: {error}"))?
    {
        if body.len().saturating_add(chunk.len()) > MAX_RELEASE_RESPONSE_BYTES {
            return Err("release response exceeds the bounded size".to_owned());
        }
        body.extend_from_slice(&chunk);
    }
    parse_release_payload(&body, entry)
}

async fn fetch_palschema_release_catalog(
    client: &reqwest::Client,
) -> Result<Vec<PalSchemaReleaseEvidence>, String> {
    let response = client
        .get(PALSCHEMA_RELEASES_ENDPOINT)
        .header(ACCEPT, "application/vnd.github+json")
        .header(USER_AGENT, "PalGuard-PM12D/1")
        .send()
        .await
        .map_err(|error| format!("network failure: {error}"))?;
    if response.url().as_str() != PALSCHEMA_RELEASES_ENDPOINT {
        return Err("redirected release catalog endpoint rejected".to_owned());
    }
    if !response.status().is_success() {
        return Err(format!(
            "upstream HTTP status {}",
            response.status().as_u16()
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RELEASE_RESPONSE_BYTES as u64)
    {
        return Err("release catalog exceeds the bounded size".to_owned());
    }
    let mut body = Vec::new();
    let mut response = response;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("response read failure: {error}"))?
    {
        if body.len().saturating_add(chunk.len()) > MAX_RELEASE_RESPONSE_BYTES {
            return Err("release catalog exceeds the bounded size".to_owned());
        }
        body.extend_from_slice(&chunk);
    }
    let releases: Vec<GithubRelease> = serde_json::from_slice(&body)
        .map_err(|error| format!("malformed release catalog JSON: {error}"))?;
    if releases.len() > MAX_RELEASES {
        return Err("release catalog exceeds the bounded release count".to_owned());
    }
    releases
        .iter()
        .filter(|release| !release.draft && !release.prerelease)
        .map(|release| {
            let metadata = validate_release(release, CATALOG[0])?;
            let asset = select_palschema_asset(release)?;
            Ok(PalSchemaReleaseEvidence {
                repository: format!("{}/{}", CATALOG[0].owner, CATALOG[0].repository),
                release_id: metadata.release_id,
                tag: metadata.tag,
                required_ue4ss: resolve_required_ue4ss(&metadata.body),
                published_at: metadata.published_at,
                draft: release.draft,
                prerelease: release.prerelease,
                asset: Some(asset),
            })
        })
        .collect()
}

fn select_palschema_asset(release: &GithubRelease) -> Result<PalSchemaAssetEvidence, String> {
    let expected_name = format!("PalSchema_{}.zip", release.tag_name);
    let matches = release
        .assets
        .iter()
        .filter(|asset| asset.name == expected_name)
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err("PalSchema stable runtime asset is missing or ambiguous".to_owned());
    }
    let asset = matches[0];
    if asset.id == 0 || asset.size <= 0 {
        return Err("PalSchema runtime asset identity is invalid".to_owned());
    }
    validate_palschema_asset_url(&asset.browser_download_url, &release.tag_name, &asset.name)?;
    Ok(PalSchemaAssetEvidence {
        asset_id: asset.id,
        name: asset.name.clone(),
        size: asset.size as u64,
        digest: asset.digest.clone(),
        download_url: asset.browser_download_url.clone(),
    })
}

pub(crate) fn validate_palschema_asset_url(
    value: &str,
    tag: &str,
    asset_name: &str,
) -> Result<(), String> {
    let url = reqwest::Url::parse(value).map_err(|_| "asset URL is malformed".to_owned())?;
    let segments = url
        .path_segments()
        .ok_or_else(|| "asset URL has no path".to_owned())?
        .collect::<Vec<_>>();
    if url.scheme() != "https"
        || url.host_str() != Some("github.com")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || segments.as_slice()
            != [
                "Okaetsu",
                "PalSchema",
                "releases",
                "download",
                tag,
                asset_name,
            ]
    {
        return Err("asset URL is outside the approved GitHub release path".to_owned());
    }
    Ok(())
}

fn validate_release(
    release: &GithubRelease,
    entry: CatalogEntry,
) -> Result<ReleaseMetadata, String> {
    let expected_release_url_prefix = format!(
        "https://api.github.com/repos/{}/{}/releases/",
        entry.owner, entry.repository
    );
    if release.url.len() > MAX_RELEASE_URL_LENGTH
        || !release.url.starts_with(&expected_release_url_prefix)
        || release.id == 0
        || release.id > i64::MAX as u64
        || release.draft
        || release.prerelease
        || release.tag_name.is_empty()
        || release.tag_name.len() > MAX_TAG_LENGTH
        || release.assets.len() > MAX_ASSETS
    {
        return Err("release metadata failed repository, release, or bound validation".to_owned());
    }
    if let Some(name) = release.name.as_deref() {
        if name.len() > MAX_RELEASE_NAME_LENGTH {
            return Err("release name exceeds the bounded length".to_owned());
        }
    }
    let body = release.body.clone().unwrap_or_default();
    if body.len() > MAX_RELEASE_BODY_BYTES {
        return Err("release body exceeds the bounded length".to_owned());
    }
    let mut runtime_asset = None;
    for asset in &release.assets {
        if asset.name.is_empty()
            || asset.name.len() > MAX_ASSET_NAME_LENGTH
            || asset.id == 0
            || asset.id > i64::MAX as u64
            || asset.size < 0
            || asset.size > MAX_ASSET_SIZE
        {
            return Err("release asset failed bounded metadata validation".to_owned());
        }
        let url = reqwest::Url::parse(&asset.browser_download_url)
            .map_err(|_| "release asset URL is malformed".to_owned())?;
        if url.scheme() != "https"
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err("release asset URL is not bounded HTTPS".to_owned());
        }
        if let Some(digest) = asset.digest.as_deref() {
            let Some(hex) = digest.strip_prefix("sha256:") else {
                return Err("release asset digest is invalid".to_owned());
            };
            if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("release asset digest is invalid".to_owned());
            }
        }
        if entry.component == Component::PalSchema
            && asset.name == format!("PalSchema_{}.zip", release.tag_name)
        {
            validate_palschema_asset_url(
                &asset.browser_download_url,
                &release.tag_name,
                &asset.name,
            )?;
            runtime_asset = Some(RuntimeAssetEvidence {
                name: asset.name.clone(),
                size: asset.size,
                asset_id: asset.id,
                digest: asset.digest.clone(),
                download_url: asset.browser_download_url.clone(),
            });
        } else if entry.component == Component::Ue4ssPalworld
            && is_ue4ss_runtime_asset_name(&asset.name)
        {
            if runtime_asset.is_some() {
                return Err("multiple official UE4SS runtime assets are ambiguous".to_owned());
            }
            validate_ue4ss_asset_url(&asset.browser_download_url, &release.tag_name, &asset.name)?;
            runtime_asset = Some(RuntimeAssetEvidence {
                name: asset.name.clone(),
                size: asset.size,
                asset_id: asset.id,
                digest: asset.digest.clone(),
                download_url: asset.browser_download_url.clone(),
            });
        }
    }
    Ok(ReleaseMetadata {
        release_id: release.id,
        tag: release.tag_name.clone(),
        name: release.name.clone(),
        published_at: release.published_at.clone(),
        body,
        runtime_asset,
    })
}

fn is_ue4ss_runtime_asset_name(name: &str) -> bool {
    let suffix = name
        .strip_prefix("UE4SS-Palworld-")
        .and_then(|value| value.strip_suffix(".zip"));
    let versioned = suffix.is_some_and(|value| {
        !value.is_empty()
            && !value.to_ascii_lowercase().contains("zdev")
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
    });
    name == "UE4SS-Palworld.zip" || versioned
}

fn parse_release_payload(body: &[u8], entry: CatalogEntry) -> Result<ReleaseMetadata, String> {
    if body.len() > MAX_RELEASE_RESPONSE_BYTES {
        return Err("release response exceeds the bounded size".to_owned());
    }
    let release: GithubRelease =
        serde_json::from_slice(body).map_err(|error| format!("malformed release JSON: {error}"))?;
    validate_release(&release, entry)
}

#[derive(Debug, Clone)]
pub(crate) struct Ue4ssRuntimeAcquisition {
    pub release_id: u64,
    pub tag: String,
    pub asset: RuntimeAssetEvidence,
    pub archive_sha256: String,
    pub bytes: Vec<u8>,
}

/// Read the fixed official runtime archive into bounded memory for manifest
/// inspection.  Nothing is written to the target or to an installation cache.
pub(crate) async fn fetch_ue4ss_runtime_asset() -> Result<Ue4ssRuntimeAcquisition, String> {
    let client = build_http_client()?;
    let release = fetch_latest_release(&client, CATALOG[1]).await?;
    download_ue4ss_runtime_asset(&client, release).await
}

/// Fetch the exact official Okaetsu runtime release selected by a validated
/// PalSchema prerequisite.  The caller cannot provide an owner, repository,
/// filename, or "latest" selector.
pub(crate) async fn fetch_ue4ss_runtime_asset_for_target(
    target: &str,
) -> Result<Ue4ssRuntimeAcquisition, String> {
    if !valid_ue4ss_identity(target) {
        return Err("target UE4SS identity is invalid".to_owned());
    }
    let client = build_http_client()?;
    let endpoint = format!("https://api.github.com/repos/Okaetsu/RE-UE4SS/releases/tags/{target}");
    let release =
        fetch_release_endpoint(&client, &endpoint, CATALOG[1], "PalGuard-PM12H/1").await?;
    if !release.tag.eq_ignore_ascii_case(target) {
        return Err("exact UE4SS release tag mismatch".to_owned());
    }
    download_ue4ss_runtime_asset(&client, release).await
}

async fn download_ue4ss_runtime_asset(
    client: &reqwest::Client,
    release: ReleaseMetadata,
) -> Result<Ue4ssRuntimeAcquisition, String> {
    let asset = release
        .runtime_asset
        .clone()
        .ok_or_else(|| "official UE4SS runtime asset is unavailable".to_owned())?;
    validate_ue4ss_asset_url(&asset.download_url, &release.tag, &asset.name)?;
    if asset.size <= 0 || asset.size as usize > MAX_ARCHIVE_RESPONSE_BYTES {
        return Err("official UE4SS runtime archive exceeds the bounded size".to_owned());
    }
    let mut url = reqwest::Url::parse(&asset.download_url)
        .map_err(|_| "runtime archive URL invalid".to_owned())?;
    let mut redirect_hops = 0;
    let response = loop {
        let response = client
            .get(url.clone())
            .header(ACCEPT, "application/octet-stream")
            .header(USER_AGENT, "PalGuard-PM12G/1")
            .send()
            .await
            .map_err(|error| format!("runtime archive network failure: {error}"))?;
        if response.status().is_redirection() {
            redirect_hops += 1;
            if redirect_hops > 4 {
                return Err("runtime archive redirect limit exceeded".to_owned());
            }
            let location = response
                .headers()
                .get(LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or_else(|| "runtime archive redirect rejected".to_owned())?;
            let next = response
                .url()
                .join(location)
                .map_err(|_| "runtime archive redirect rejected".to_owned())?;
            validate_ue4ss_redirect_url(&next)?;
            url = next;
            continue;
        }
        break response;
    };
    if !response.status().is_success() {
        return Err(format!(
            "runtime archive HTTP status {}",
            response.status().as_u16()
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_ARCHIVE_RESPONSE_BYTES as u64)
    {
        return Err("runtime archive exceeds the bounded size".to_owned());
    }
    let mut bytes = Vec::new();
    let mut response = response;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("runtime archive read failure: {error}"))?
    {
        if bytes.len().saturating_add(chunk.len()) > MAX_ARCHIVE_RESPONSE_BYTES {
            return Err("runtime archive exceeds the bounded size".to_owned());
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() != asset.size as usize {
        return Err("runtime archive declared size mismatch".to_owned());
    }
    let archive_sha256 = format!("{:x}", sha2::Sha256::digest(&bytes));
    if let Some(digest) = asset.digest.as_deref() {
        let Some(expected) = digest.strip_prefix("sha256:") else {
            return Err("runtime asset digest is invalid".to_owned());
        };
        if !expected.eq_ignore_ascii_case(&archive_sha256) {
            return Err("runtime archive digest mismatch".to_owned());
        }
    }
    Ok(Ue4ssRuntimeAcquisition {
        release_id: release.release_id,
        tag: release.tag,
        asset,
        archive_sha256,
        bytes,
    })
}

const MAX_ARCHIVE_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

fn valid_ue4ss_identity(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

fn validate_ue4ss_asset_url(value: &str, tag: &str, asset_name: &str) -> Result<(), String> {
    let url = reqwest::Url::parse(value).map_err(|_| "UE4SS asset URL is malformed".to_owned())?;
    let segments = url
        .path_segments()
        .ok_or_else(|| "UE4SS asset URL has no path".to_owned())?
        .collect::<Vec<_>>();
    if url.scheme() != "https"
        || url.host_str() != Some("github.com")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || segments.as_slice()
            != [
                "Okaetsu", "RE-UE4SS", "releases", "download", tag, asset_name,
            ]
    {
        return Err("UE4SS asset URL is outside the approved GitHub release path".to_owned());
    }
    Ok(())
}

fn validate_ue4ss_redirect_url(url: &reqwest::Url) -> Result<(), String> {
    let signed_host = matches!(
        url.host_str(),
        Some("objects.githubusercontent.com")
            | Some("release-assets.githubusercontent.com")
            | Some("github-releases.githubusercontent.com")
    );
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || (url.query().is_some() && !signed_host)
        || url.fragment().is_some()
        || !matches!(
            url.host_str(),
            Some("github.com")
                | Some("objects.githubusercontent.com")
                | Some("release-assets.githubusercontent.com")
                | Some("github-releases.githubusercontent.com")
        )
    {
        return Err("runtime archive redirect rejected".to_owned());
    }
    Ok(())
}

fn has_duplicate_management_source_candidate(inventory: &InventoryResult) -> bool {
    let has_ue4ss = inventory
        .items
        .iter()
        .any(|item| item.technology_candidate == "ue4ss");
    let has_loader_duplicate = inventory
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic == "DUPLICATE_LOADER_CANDIDATE");
    has_ue4ss && has_loader_duplicate
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{DetectorResult, DetectorStatus, InventoryItem};

    fn release(component: Component, tag: &str, body: &str) -> ReleaseMetadata {
        ReleaseMetadata {
            release_id: 1,
            tag: tag.to_owned(),
            name: Some(tag.to_owned()),
            published_at: None,
            body: body.to_owned(),
            runtime_asset: (matches!(component, Component::Ue4ssPalworld)).then(|| {
                RuntimeAssetEvidence {
                    name: "UE4SS-Palworld.zip".to_owned(),
                    size: 12,
                    asset_id: 1,
                    digest: None,
                    download_url: "https://github.com/Okaetsu/RE-UE4SS/releases/download/2281fa31/UE4SS-Palworld.zip".to_owned(),
                }
            }),
        }
    }

    fn known_installed(state: &'static str, version: &str) -> InstalledEvidence {
        InstalledEvidence {
            state,
            version: Some(version.to_owned()),
            evidence: vec!["bounded fixture evidence".to_owned()],
        }
    }

    #[test]
    fn catalog_is_exactly_the_two_supported_upstreams() {
        assert_eq!(CATALOG.len(), 2);
        assert_eq!(CATALOG[0].owner, "Okaetsu");
        assert_eq!(CATALOG[0].repository, "PalSchema");
        assert_eq!(CATALOG[1].owner, "Okaetsu");
        assert_eq!(CATALOG[1].repository, "RE-UE4SS");
        assert!(CATALOG
            .iter()
            .all(|entry| entry.endpoint.starts_with("https://api.github.com/repos/")));
    }

    #[test]
    fn http_client_builds_with_production_rustls_provider() {
        build_http_client().expect("production reqwest rustls client should build");
    }

    #[test]
    fn semver_comparison_reports_update_and_current() {
        let latest = release(Component::PalSchema, "0.6.7", "");
        assert_eq!(
            compare_component(Component::PalSchema, Some("0.6.4"), Some(&latest)),
            "UPDATE_AVAILABLE"
        );
        assert_eq!(
            compare_component(Component::PalSchema, Some("0.6.7"), Some(&latest)),
            "CURRENT"
        );
    }

    #[test]
    fn ue4ss_uses_exact_release_identity_not_semver() {
        let latest = release(Component::Ue4ssPalworld, "2281fa31", "");
        assert_eq!(
            compare_component(Component::Ue4ssPalworld, Some("2281fa31"), Some(&latest)),
            "CURRENT"
        );
        assert_eq!(
            compare_component(Component::Ue4ssPalworld, Some("deadbeef"), Some(&latest)),
            "UPDATE_AVAILABLE"
        );
    }

    #[test]
    fn unknown_installed_or_upstream_fails_safe() {
        let latest = release(Component::PalSchema, "0.6.7", "");
        assert_eq!(
            compare_component(Component::PalSchema, None, Some(&latest)),
            "VERSION_UNKNOWN"
        );
        assert_eq!(
            compare_component(Component::PalSchema, Some("0.6.7"), None),
            "LATEST_UNKNOWN"
        );
    }

    #[test]
    fn requirement_resolver_accepts_one_unambiguous_commit() {
        assert_eq!(
            resolve_required_ue4ss("Requires UE4SS 2281fa31"),
            Some("2281fa31".to_owned())
        );
        assert_eq!(
            resolve_required_ue4ss("Requires UE4SS 2281fa31 or UE4SS deadbeef"),
            None
        );
        assert_eq!(
            resolve_required_ue4ss("UE4SS requirement is not stated"),
            None
        );
    }

    #[test]
    fn release_validation_rejects_wrong_repository_and_dev_asset_is_not_runtime_asset() {
        let wrong = GithubRelease {
            id: 1,
            url: "https://api.github.com/repos/Okaetsu/RE-UE4SS/releases/1".to_owned(),
            draft: false,
            prerelease: false,
            tag_name: "0.6.7".to_owned(),
            name: None,
            body: None,
            published_at: None,
            assets: Vec::new(),
        };
        assert!(validate_release(&wrong, CATALOG[0]).is_err());

        let mut dev = GithubRelease {
            id: 1,
            url: "https://api.github.com/repos/Okaetsu/RE-UE4SS/releases/1".to_owned(),
            draft: false,
            prerelease: false,
            tag_name: "2281fa31".to_owned(),
            name: None,
            body: None,
            published_at: None,
            assets: Vec::new(),
        };
        dev.assets.push(GithubAsset {
            id: 1,
            name: "UE4SS-Palworld_zDev.zip".to_owned(),
            size: 10,
            digest: None,
            browser_download_url: "https://github.com/Okaetsu/RE-UE4SS/releases/download/2281fa31/UE4SS-Palworld_zDev.zip".to_owned(),
        });
        assert!(validate_release(&dev, CATALOG[1])
            .unwrap()
            .runtime_asset
            .is_none());

        dev.assets.push(GithubAsset {
            id: 2,
            name: "UE4SS-Palworld-g2281fa31.zip".to_owned(),
            size: 10,
            digest: Some(format!("sha256:{}", "a".repeat(64))),
            browser_download_url: "https://github.com/Okaetsu/RE-UE4SS/releases/download/2281fa31/UE4SS-Palworld-g2281fa31.zip".to_owned(),
        });
        let runtime = validate_release(&dev, CATALOG[1])
            .expect("versioned official runtime asset")
            .runtime_asset
            .expect("runtime asset");
        assert_eq!(runtime.asset_id, 2);
        assert_eq!(runtime.name, "UE4SS-Palworld-g2281fa31.zip");
    }

    #[test]
    fn malformed_and_oversized_payloads_are_unknown_inputs() {
        assert!(parse_release_payload(b"{", CATALOG[0])
            .unwrap_err()
            .contains("malformed"));
        assert!(
            parse_release_payload(&vec![b' '; MAX_RELEASE_RESPONSE_BYTES + 1], CATALOG[0])
                .unwrap_err()
                .contains("bounded size")
        );
    }

    #[test]
    fn detector_only_evidence_never_invents_installed_version() {
        let inventory = InventoryResult {
            complete: true,
            items: vec![InventoryItem {
                id: "palschema:x".to_owned(),
                technology_candidate: "palschema".to_owned(),
                relative_path: "Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema".to_owned(),
                kind: "directory".to_owned(),
                validation_state: "structurally-observed".to_owned(),
                evidence_summary: "layout observed".to_owned(),
                diagnostics: Vec::new(),
            }],
            diagnostics: Vec::new(),
            detectors: vec![DetectorResult {
                detector: "palSchema".to_owned(),
                status: DetectorStatus::Complete,
                items: Vec::new(),
                diagnostics: Vec::new(),
            }],
            relationships: Vec::new(),
        };
        let evidence = installed_evidence_for(&inventory, Component::PalSchema);
        assert_eq!(evidence.state, "DETECTED_VERSION_UNKNOWN");
        assert_eq!(evidence.version, None);
    }

    #[test]
    fn build_status_keeps_write_capability_unavailable() {
        let status = build_component_status(
            Component::Ue4ssPalworld,
            known_installed("VERSION_KNOWN", "2281fa31"),
            Ok(release(Component::Ue4ssPalworld, "2281fa31", "")),
        );
        assert_eq!(status.comparison_status, "CURRENT");
        assert_eq!(status.management_source, "EXTERNAL_OR_UNKNOWN");
        assert_eq!(
            status
                .upstream
                .runtime_asset
                .as_ref()
                .map(|asset| asset.name.as_str()),
            Some("UE4SS-Palworld.zip")
        );
    }

    #[test]
    fn compatibility_requires_one_exact_requirement_and_known_ue4ss_version() {
        let mut reports = vec![
            build_component_status(
                Component::PalSchema,
                known_installed("VERSION_KNOWN", "0.6.7"),
                Ok(release(
                    Component::PalSchema,
                    "0.6.7",
                    "Requires UE4SS 2281fa31",
                )),
            ),
            build_component_status(
                Component::Ue4ssPalworld,
                known_installed("VERSION_KNOWN", "2281fa31"),
                Ok(release(Component::Ue4ssPalworld, "2281fa31", "")),
            ),
        ];
        let installed = [
            (
                Component::PalSchema,
                known_installed("VERSION_KNOWN", "0.6.7"),
            ),
            (
                Component::Ue4ssPalworld,
                known_installed("VERSION_KNOWN", "2281fa31"),
            ),
        ];
        reports[0].required_ue4ss = Some("2281fa31".to_owned());
        apply_compatibility(&mut reports, &installed);
        assert!(reports
            .iter()
            .all(|report| report.compatibility_status == "COMPATIBLE"));

        let mismatched = [
            (
                Component::PalSchema,
                known_installed("VERSION_KNOWN", "0.6.7"),
            ),
            (
                Component::Ue4ssPalworld,
                known_installed("VERSION_KNOWN", "deadbeef"),
            ),
        ];
        apply_compatibility(&mut reports, &mismatched);
        assert!(reports
            .iter()
            .all(|report| report.compatibility_status == "COMPATIBILITY_MISMATCH"));
    }

    #[test]
    fn rate_limit_failure_is_latest_unknown() {
        let report = build_component_status(
            Component::PalSchema,
            known_installed("VERSION_KNOWN", "0.6.7"),
            Err("upstream HTTP status 429".to_owned()),
        );
        assert_eq!(report.upstream.status, "UNKNOWN");
        assert_eq!(report.comparison_status, "LATEST_UNKNOWN");
        assert_eq!(report.upstream.tag, None);
    }

    #[test]
    fn client_builder_failure_is_terminal_latest_unknown() {
        let report = build_component_status(
            Component::PalSchema,
            known_installed("VERSION_KNOWN", "0.6.7"),
            Err("HTTP client unavailable: client builder failure".to_owned()),
        );
        assert_eq!(report.upstream.status, "UNKNOWN");
        assert_eq!(report.comparison_status, "LATEST_UNKNOWN");
        assert!(report
            .upstream
            .error
            .as_deref()
            .is_some_and(|error| error.contains("client builder failure")));
    }

    #[test]
    fn ue4ss_prerequisite_is_exact_and_fail_closed_for_all_identity_states() {
        let known = |version: Option<&str>| InstalledVersionEvidence {
            state: if version.is_some() {
                "VERSION_KNOWN"
            } else {
                "DETECTED_VERSION_UNKNOWN"
            }
            .to_owned(),
            version: version.map(str::to_owned),
            evidence: vec!["bounded UE4SS evidence".to_owned()],
        };
        assert_eq!(
            assess_ue4ss_prerequisite(Some("2281FA31"), known(Some("2281fa31"))).status,
            "UE4SS_PREREQUISITE_MATCH"
        );
        assert_eq!(
            assess_ue4ss_prerequisite(Some("2281fa31"), known(Some("deadbeef"))).status,
            "UE4SS_PREREQUISITE_MISMATCH"
        );
        assert_eq!(
            assess_ue4ss_prerequisite(Some("2281fa31"), known(None)).status,
            "UE4SS_PREREQUISITE_UNKNOWN"
        );
        assert_eq!(
            assess_ue4ss_prerequisite(
                Some("2281fa31"),
                InstalledVersionEvidence {
                    state: "NOT_DETECTED".to_owned(),
                    version: None,
                    evidence: Vec::new(),
                }
            )
            .status,
            "UE4SS_NOT_DETECTED"
        );
        assert_eq!(
            assess_ue4ss_prerequisite(None, known(Some("2281fa31"))).status,
            "UE4SS_PREREQUISITE_UNKNOWN"
        );
    }

    #[test]
    fn installed_ue4ss_identity_requires_an_explicit_bounded_marker() {
        let base = |summary: &str, diagnostics: Vec<String>| InventoryResult {
            complete: true,
            items: vec![InventoryItem {
                id: "ue4ss:test".to_owned(),
                technology_candidate: "ue4ss".to_owned(),
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".to_owned(),
                kind: "directory".to_owned(),
                validation_state: "structurally-observed".to_owned(),
                evidence_summary: summary.to_owned(),
                diagnostics,
            }],
            diagnostics: Vec::new(),
            detectors: Vec::new(),
            relationships: Vec::new(),
        };
        let known =
            installed_ue4ss_evidence(&base("layout observed\nUE4SS_BUILD: 2281fa31", Vec::new()));
        assert_eq!(known.state, "VERSION_KNOWN");
        assert_eq!(known.version.as_deref(), Some("2281fa31"));

        let layout_only =
            installed_ue4ss_evidence(&base("UE4SS.dll and layout observed", Vec::new()));
        assert_eq!(layout_only.state, "DETECTED_VERSION_UNKNOWN");
        assert_eq!(layout_only.version, None);

        let ambiguous = installed_ue4ss_evidence(&base(
            "layout observed\nUE4SS_BUILD: 2281fa31",
            vec!["UE4SS_IDENTITY: deadbeef".to_owned()],
        ));
        assert_eq!(ambiguous.state, "DETECTED_VERSION_UNKNOWN");
        assert_eq!(ambiguous.version, None);
        assert!(ambiguous
            .evidence
            .iter()
            .any(|item| item.contains("ambiguous")));

        let mut ambiguous_layout = base("layout observed\nUE4SS_BUILD: 2281fa31", Vec::new());
        ambiguous_layout.detectors = vec![DetectorResult {
            detector: "ue4ss".to_owned(),
            status: DetectorStatus::Complete,
            items: Vec::new(),
            diagnostics: vec!["AMBIGUOUS".to_owned()],
        }];
        let ambiguous_layout = installed_ue4ss_evidence(&ambiguous_layout);
        assert_eq!(ambiguous_layout.state, "DETECTED_VERSION_UNKNOWN");
        assert_eq!(ambiguous_layout.version, None);

        let absent = installed_ue4ss_evidence(&InventoryResult {
            complete: true,
            items: Vec::new(),
            diagnostics: Vec::new(),
            detectors: Vec::new(),
            relationships: Vec::new(),
        });
        assert_eq!(absent.state, "NOT_DETECTED");
    }
}
