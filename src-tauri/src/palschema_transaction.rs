//! PM-12D: the PalSchema-only managed version transition boundary.
//!
//! This module deliberately is not a generic package manager.  It accepts
//! only the fixed Okaetsu/PalSchema release catalog, validates the stable
//! PalSchema package layout, and exposes transaction execution only to the
//! synthetic proof harness.  Real Palworld targets remain external/unknown
//! until a separately authorized stage supplies an ownership proof.

use crate::prerequisite::{self, PalSchemaAssetEvidence, PalSchemaReleaseEvidence};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Cursor, Read, Write};
use std::path::{Component as PathComponent, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const COMPONENT: &str = "PalSchema";
const REPOSITORY: &str = "Okaetsu/PalSchema";
const MANAGED_MANIFEST: &str = ".palguard-palschema-managed.json";
const CACHE_DIRECTORY: &str = "palschema-cache-v1";
const MAX_ARCHIVE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_ARCHIVE_ENTRIES: usize = 128;
const MAX_ENTRY_FILE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_TARGET_FILE_BYTES: u64 = 8 * 1024 * 1024;
const MAX_EXPANDED_BYTES: u64 = 32 * 1024 * 1024;
const MAX_EXPANSION_RATIO: u64 = 100;
const MAX_PATH_LENGTH: usize = 512;
const MAX_REDIRECT_HOPS: usize = 4;
const MANIFEST_SCHEMA: &str = "palguard.pm12d.managed-manifest.v1";
const TRANSACTION_SCHEMA: &str = "palguard.pm12d.version-transition.v1";
static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum ManagementSource {
    #[serde(rename = "PALGUARD_MANAGED")]
    PalGuardManaged,
    #[serde(rename = "STEAM_WORKSHOP")]
    SteamWorkshop,
    #[serde(rename = "EXTERNAL_OR_UNKNOWN")]
    ExternalOrUnknown,
    #[serde(rename = "MANAGED_STATE_INVALID")]
    ManagedStateInvalid,
    #[serde(rename = "NOT_DETECTED")]
    NotDetected,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PackageEntry {
    pub relative_path: String,
    pub entry_type: String,
    pub uncompressed_size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PackageManifest {
    pub package_root: String,
    pub entries: Vec<PackageEntry>,
    pub user_content_prefixes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManagedFile {
    pub relative_path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ManagedManifest {
    pub schema: String,
    pub component: String,
    pub repository: String,
    pub release_id: u64,
    pub tag: String,
    pub asset_id: u64,
    pub asset_name: String,
    pub asset_sha256: String,
    pub files: Vec<ManagedFile>,
}

/// The only target-side paths PalGuard may classify as user/runtime content.
/// These prefixes are evidence-backed exclusions from package ownership; they
/// never become delete, replace, or rename authority.
const PROTECTED_USER_PREFIXES: &[&str] = &[
    "PalSchema/mods/",
    "PalSchema/config/",
    "PalSchema/generated/",
    "PalSchema/cache/",
    "PalSchema/logs/",
];
const PROTECTED_USER_FILES: &[&str] = &["PalSchema/config.json"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum AdoptionAssessmentStatus {
    AdoptableExactMatch,
    NoExactReleaseMatch,
    AmbiguousReleaseMatch,
    UnsupportedEdition,
    WorkshopManaged,
    UnsafeTarget,
    ManagedStateInvalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum PalSchemaEdition {
    Regular,
    Dev,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AdoptionReleaseIdentity {
    pub release_id: u64,
    pub tag: String,
    pub asset_id: u64,
    pub asset_name: String,
    pub asset_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PalSchemaAdoptionRecord {
    pub schema: String,
    pub operation_id: String,
    pub installation_root_identity: String,
    pub palschema_root_identity: String,
    pub repository: String,
    pub release: AdoptionReleaseIdentity,
    pub managed_manifest_sha256: String,
    pub managed_files: Vec<ManagedFile>,
    pub protected_prefixes: Vec<String>,
    pub baseline_backup_identity: String,
    pub baseline_backup_manifest_sha256: String,
    pub baseline_backup_files: Vec<ManagedFile>,
    pub committed_state: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PalSchemaAdoptionPlan {
    pub schema: String,
    pub operation_id: String,
    pub installation_root_identity: Option<String>,
    pub palschema_root_identity: Option<String>,
    pub current_management_source: String,
    pub post_adoption_management_source: String,
    pub status: AdoptionAssessmentStatus,
    pub edition: PalSchemaEdition,
    pub matched_release: Option<AdoptionReleaseIdentity>,
    pub managed_files: Vec<ManagedFile>,
    pub protected_prefixes: Vec<String>,
    pub protected_files: Vec<String>,
    pub unknown_blocking_files: Vec<String>,
    pub baseline_backup_targets: Vec<String>,
    pub runtime_state: String,
    pub required_ue4ss: Option<String>,
    pub installed_ue4ss: prerequisite::InstalledVersionEvidence,
    pub ue4ss_prerequisite: String,
    pub adoption_readiness: String,
    pub approval_required: bool,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PalSchemaReleasePackage {
    pub release: PalSchemaReleaseEvidence,
    pub package: PackageManifest,
    pub archive_sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuntimeSafetyState {
    Stopped,
    Running,
    Unknown,
}

const ADOPTION_SCHEMA: &str = "palguard.pm12e.adoption.v1";
const ADOPTION_RECORD_NAME: &str = "palschema-adoption-record.json";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TransitionOperation {
    pub action: String,
    pub relative_path: String,
    pub previous_sha256: Option<String>,
    pub selected_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VersionTransitionPlan {
    pub schema: String,
    pub current_release: String,
    pub selected_release: String,
    pub direction: String,
    pub operations: Vec<TransitionOperation>,
    pub preserve_paths: Vec<String>,
    pub blocked_collisions: Vec<String>,
    pub backup_paths: Vec<String>,
    pub expected_post_state: Vec<ManagedFile>,
    pub approval_required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcquisitionIdentity {
    pub repository: String,
    pub release_id: u64,
    pub tag: String,
    pub asset_id: u64,
    pub asset_name: String,
    pub declared_size: u64,
    pub actual_size: u64,
    pub sha256: String,
    pub upstream_digest_status: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SyntheticTransactionResult {
    pub status: String,
    pub direction: String,
    pub current_release: String,
    pub selected_release: String,
    pub rollback: String,
    pub plan: VersionTransitionPlan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SyntheticFailurePoint {
    None,
    BeforeApply,
    MidApply,
    AfterOldRemoval,
    AfterNewPublication,
    BeforeCommit,
    RollbackCollision,
}

#[derive(Debug, Clone)]
struct ArchivePackage {
    manifest: PackageManifest,
    files: BTreeMap<String, Vec<u8>>,
}

#[derive(Debug, Clone)]
struct TreeSnapshot {
    files: BTreeMap<String, Vec<u8>>,
    directories: BTreeSet<String>,
}

pub(crate) fn cache_directory_name() -> &'static str {
    CACHE_DIRECTORY
}

pub(crate) fn managed_manifest_path(root: &Path) -> PathBuf {
    root.join(MANAGED_MANIFEST)
}

pub(crate) fn classify_management_source(root: &Path) -> ManagementSource {
    let marker = managed_manifest_path(root);
    match fs::symlink_metadata(&marker) {
        Ok(metadata) if metadata.is_file() && !is_reparse(&metadata) => {
            // The target marker is correlation evidence only.  It is
            // forgeable/copyable and therefore cannot publish management
            // authority without the app-data adoption record.
            let _ = read_managed_manifest(&marker);
            return ManagementSource::ExternalOrUnknown;
        }
        Ok(_) => return ManagementSource::ExternalOrUnknown,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return ManagementSource::ExternalOrUnknown,
    }
    if root.join("PalSchema").exists() {
        ManagementSource::ExternalOrUnknown
    } else {
        ManagementSource::NotDetected
    }
}

pub(crate) fn manifest_for_package(
    identity: &PalSchemaAssetEvidence,
    tag: &str,
    package: &PackageManifest,
) -> ManagedManifest {
    ManagedManifest {
        schema: MANIFEST_SCHEMA.to_owned(),
        component: COMPONENT.to_owned(),
        repository: REPOSITORY.to_owned(),
        release_id: 0,
        tag: tag.to_owned(),
        asset_id: identity.asset_id,
        asset_name: identity.name.clone(),
        asset_sha256: identity
            .digest
            .as_deref()
            .and_then(|digest| digest.strip_prefix("sha256:"))
            .unwrap_or_default()
            .to_owned(),
        files: package
            .entries
            .iter()
            .filter(|entry| entry.entry_type == "FILE" && !is_protected_path(&entry.relative_path))
            .map(|entry| ManagedFile {
                relative_path: entry.relative_path.clone(),
                size: entry.uncompressed_size,
                sha256: entry.sha256.clone(),
            })
            .collect(),
    }
}

fn is_protected_path(path: &str) -> bool {
    let folded = path.to_ascii_lowercase();
    PROTECTED_USER_FILES
        .iter()
        .any(|file| folded == file.to_ascii_lowercase())
        || PROTECTED_USER_PREFIXES.iter().any(|prefix| {
            folded == prefix.trim_end_matches('/').to_ascii_lowercase()
                || folded.starts_with(&prefix.to_ascii_lowercase())
        })
}

fn protected_prefixes() -> Vec<String> {
    PROTECTED_USER_PREFIXES
        .iter()
        .map(|prefix| (*prefix).to_owned())
        .collect()
}

pub(crate) fn inspect_palschema_zip(bytes: &[u8]) -> Result<PackageManifest, String> {
    inspect_archive(bytes).map(|package| package.manifest)
}

/// Inspect an untrusted archive with the same bounded member/path/reparse
/// checks used by the PM-12D PalSchema package validator.  This deliberately
/// does not assign a package layout or any mutation authority.
pub(crate) fn inspect_bounded_archive_entries(bytes: &[u8]) -> Result<Vec<PackageEntry>, String> {
    Ok(inspect_archive_members(bytes)?.manifest.entries)
}

/// Return the already-validated archive manifest together with the exact
/// bytes read by the bounded member parser.  Callers still decide which
/// component-specific members, if any, are eligible for staging.
pub(crate) fn inspect_bounded_archive_files(
    bytes: &[u8],
) -> Result<Vec<(PackageEntry, Vec<u8>)>, String> {
    let package = inspect_archive_members(bytes)?;
    let files = package.files;
    Ok(package
        .manifest
        .entries
        .into_iter()
        .map(|entry| {
            let bytes = files.get(&entry.relative_path).cloned().unwrap_or_default();
            (entry, bytes)
        })
        .collect())
}

fn inspect_archive(bytes: &[u8]) -> Result<ArchivePackage, String> {
    let package = inspect_archive_members(bytes)?;
    validate_package_layout(&package.manifest.entries)?;
    Ok(package)
}

fn inspect_archive_members(bytes: &[u8]) -> Result<ArchivePackage, String> {
    if bytes.len() as u64 > MAX_ARCHIVE_BYTES {
        return Err("ARCHIVE_SIZE_LIMIT".to_owned());
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| format!("ARCHIVE_REJECTED:{error}"))?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err("ENTRY_COUNT_LIMIT".to_owned());
    }
    let mut entries = Vec::with_capacity(archive.len());
    let mut files = BTreeMap::new();
    let mut seen = HashSet::new();
    let mut expanded = 0_u64;
    for index in 0..archive.len() {
        let mut file = archive
            .by_index(index)
            .map_err(|error| format!("ARCHIVE_REJECTED:{error}"))?;
        if file.encrypted() {
            return Err("ENCRYPTED_ENTRY".to_owned());
        }
        if !matches!(
            file.compression(),
            zip::CompressionMethod::Stored | zip::CompressionMethod::Deflated
        ) {
            return Err("UNSUPPORTED_COMPRESSION".to_owned());
        }
        if file.is_symlink()
            || file
                .unix_mode()
                .is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
            return Err("SYMLINK_ENTRY".to_owned());
        }
        let relative_path = validate_archive_path(file.name())?;
        let folded = relative_path.to_lowercase();
        if !seen.insert(folded) {
            return Err("DUPLICATE_ENTRY".to_owned());
        }
        let directory = file.is_dir() || file.name().ends_with('/') || file.name().ends_with('\\');
        let declared = file.size();
        if declared > MAX_ENTRY_FILE_BYTES {
            return Err("ENTRY_SIZE_LIMIT".to_owned());
        }
        if declared > 0 && file.compressed_size().saturating_mul(MAX_EXPANSION_RATIO) < declared {
            return Err("EXPANSION_RATIO_LIMIT".to_owned());
        }
        expanded = expanded
            .checked_add(declared)
            .ok_or_else(|| "EXPANSION_SIZE_OVERFLOW".to_owned())?;
        if expanded > MAX_EXPANDED_BYTES {
            return Err("EXPANDED_SIZE_LIMIT".to_owned());
        }
        let sha256 = if directory {
            String::new()
        } else {
            let mut content = Vec::new();
            file.read_to_end(&mut content)
                .map_err(|error| format!("ARCHIVE_READ_FAILED:{error}"))?;
            if content.len() as u64 != declared {
                return Err("TRUNCATED_ENTRY".to_owned());
            }
            let digest = digest_hex(&Sha256::digest(&content));
            files.insert(relative_path.clone(), content);
            digest
        };
        entries.push(PackageEntry {
            relative_path,
            entry_type: if directory { "DIRECTORY" } else { "FILE" }.to_owned(),
            uncompressed_size: declared,
            sha256,
        });
    }
    Ok(ArchivePackage {
        manifest: PackageManifest {
            package_root: "PalSchema".to_owned(),
            entries,
            user_content_prefixes: vec!["PalSchema/mods/".to_owned()],
        },
        files,
    })
}

fn validate_archive_path(value: &str) -> Result<String, String> {
    if value.is_empty() || value.len() > MAX_PATH_LENGTH || value.contains('\0') {
        return Err("INVALID_ARCHIVE_PATH".to_owned());
    }
    let normalized = value.replace('\\', "/");
    if normalized.starts_with('/')
        || normalized.starts_with("//")
        || (normalized.len() >= 2 && normalized.as_bytes()[1] == b':')
    {
        return Err("ABSOLUTE_ARCHIVE_PATH".to_owned());
    }
    let mut parts = Vec::new();
    for part in normalized.split('/') {
        if part.is_empty() {
            continue;
        }
        if part == "." || part == ".." {
            return Err("TRAVERSAL_ARCHIVE_PATH".to_owned());
        }
        parts.push(part);
    }
    if parts.is_empty() {
        return Err("INVALID_ARCHIVE_PATH".to_owned());
    }
    Ok(parts.join("/"))
}

fn validate_package_layout(entries: &[PackageEntry]) -> Result<(), String> {
    let mut root = false;
    let mut main_dll = false;
    let mut enabled = false;
    let mut mods = false;
    for entry in entries {
        if entry.relative_path == "PalSchema" {
            root = entry.entry_type == "DIRECTORY";
            continue;
        }
        if entry.relative_path == "PalSchema/dlls" {
            if entry.entry_type != "DIRECTORY" {
                return Err("UNEXPECTED_PACKAGE_LAYOUT".to_owned());
            }
            continue;
        }
        if entry.relative_path == "PalSchema/dlls/main.dll" {
            main_dll = entry.entry_type == "FILE";
            continue;
        }
        if entry.relative_path == "PalSchema/enabled.txt" {
            enabled = entry.entry_type == "FILE";
            continue;
        }
        if entry.relative_path == "PalSchema/mods" {
            mods = entry.entry_type == "DIRECTORY";
            continue;
        }
        if entry.relative_path == "PalSchema/LICENSE"
            || entry.relative_path.starts_with("PalSchema/mods/")
        {
            if entry.entry_type != "FILE" && !entry.relative_path.starts_with("PalSchema/mods/") {
                return Err("UNEXPECTED_PACKAGE_LAYOUT".to_owned());
            }
            continue;
        }
        return Err("UNEXPECTED_PACKAGE_LAYOUT".to_owned());
    }
    if !root || !main_dll || !enabled || !mods {
        return Err("AMBIGUOUS_PACKAGE_ROOT_OR_REQUIRED_ANCHOR_MISSING".to_owned());
    }
    Ok(())
}

pub(crate) fn resolve_exact_asset(
    releases: &[PalSchemaReleaseEvidence],
    release_id: u64,
    asset_id: u64,
) -> Result<(PalSchemaReleaseEvidence, PalSchemaAssetEvidence), String> {
    let release = releases
        .iter()
        .find(|release| release.release_id == release_id)
        .ok_or_else(|| "UNKNOWN_RELEASE_ID".to_owned())?;
    if release.draft || release.prerelease {
        return Err("UNRELEASED_VERSION_NOT_SELECTABLE".to_owned());
    }
    let asset = release
        .asset
        .as_ref()
        .filter(|asset| asset.asset_id == asset_id)
        .ok_or_else(|| "UNKNOWN_ASSET_ID".to_owned())?
        .clone();
    if release.repository != REPOSITORY || asset.name != format!("PalSchema_{}.zip", release.tag) {
        return Err("NON_RUNTIME_ASSET".to_owned());
    }
    prerequisite::validate_palschema_asset_url(&asset.download_url, &release.tag, &asset.name)?;
    Ok((release.clone(), asset))
}

pub(crate) async fn acquire_palschema_asset(
    identity: &PalSchemaAssetEvidence,
    release: &PalSchemaReleaseEvidence,
    cache_root: &Path,
) -> Result<AcquisitionIdentity, String> {
    if release.repository != REPOSITORY
        || release.release_id == 0
        || release.draft
        || release.prerelease
        || release.asset.as_ref() != Some(identity)
        || identity.asset_id == 0
        || identity.size == 0
        || identity.size as u64 > MAX_ARCHIVE_BYTES
        || identity.name != format!("PalSchema_{}.zip", release.tag)
    {
        return Err("INVALID_ACQUISITION_IDENTITY".to_owned());
    }
    if let Some(digest) = identity.digest.as_deref() {
        let Some(hex) = digest.strip_prefix("sha256:") else {
            return Err("ASSET_DIGEST_INVALID".to_owned());
        };
        if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("ASSET_DIGEST_INVALID".to_owned());
        }
    }
    prerequisite::validate_palschema_asset_url(
        &identity.download_url,
        &release.tag,
        &identity.name,
    )?;
    ensure_owned_cache(cache_root)?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| format!("DOWNLOAD_CLIENT_FAILED:{error}"))?;
    let mut url = reqwest::Url::parse(&identity.download_url)
        .map_err(|_| "DOWNLOAD_URL_INVALID".to_owned())?;
    let mut redirect_hops = 0;
    let response = loop {
        let response = client
            .get(url.clone())
            .header(reqwest::header::ACCEPT, "application/octet-stream")
            .header(reqwest::header::USER_AGENT, "PalGuard-PM12D/1")
            .send()
            .await
            .map_err(|error| format!("DOWNLOAD_FAILED:{error}"))?;
        if response.status().is_redirection() {
            redirect_hops += 1;
            if redirect_hops > MAX_REDIRECT_HOPS {
                return Err("REDIRECT_LIMIT".to_owned());
            }
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or_else(|| "REDIRECT_REJECTED".to_owned())?;
            let next = response
                .url()
                .join(location)
                .map_err(|_| "REDIRECT_REJECTED".to_owned())?;
            validate_redirect_url(&next)?;
            url = next;
            continue;
        }
        if !response.status().is_success() {
            return Err(format!("DOWNLOAD_HTTP_{}", response.status().as_u16()));
        }
        break response;
    };
    if response
        .content_length()
        .is_some_and(|size| size > identity.size as u64 || size > MAX_ARCHIVE_BYTES)
    {
        return Err("DOWNLOAD_SIZE_LIMIT".to_owned());
    }
    let temp = cache_root.join(format!(
        ".partial-{}-{}",
        release.release_id, identity.asset_id
    ));
    let final_path = cache_root.join(format!("{}-{}.zip", release.release_id, identity.asset_id));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|error| format!("CACHE_TEMP_CREATE_FAILED:{error}"))?;
    let mut response = response;
    let mut hasher = Sha256::new();
    let mut actual_size = 0_u64;
    loop {
        let chunk = match response.chunk().await {
            Ok(Some(chunk)) => chunk,
            Ok(None) => break,
            Err(error) => {
                drop(file);
                let _ = fs::remove_file(&temp);
                return Err(format!("DOWNLOAD_READ_FAILED:{error}"));
            }
        };
        let Some(next_size) = actual_size.checked_add(chunk.len() as u64) else {
            drop(file);
            let _ = fs::remove_file(&temp);
            return Err("DOWNLOAD_SIZE_OVERFLOW".to_owned());
        };
        actual_size = next_size;
        if actual_size > identity.size as u64 || actual_size > MAX_ARCHIVE_BYTES {
            drop(file);
            let _ = fs::remove_file(&temp);
            return Err("DOWNLOAD_SIZE_LIMIT".to_owned());
        }
        hasher.update(&chunk);
        if let Err(error) = file.write_all(&chunk) {
            drop(file);
            let _ = fs::remove_file(&temp);
            return Err(format!("DOWNLOAD_WRITE_FAILED:{error}"));
        }
    }
    if let Err(error) = file.flush().and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&temp);
        return Err(format!("DOWNLOAD_FINALIZE_FAILED:{error}"));
    }
    if actual_size != identity.size as u64 {
        drop(file);
        let _ = fs::remove_file(&temp);
        return Err("DOWNLOAD_DECLARED_SIZE_MISMATCH".to_owned());
    }
    let sha256 = digest_hex(&hasher.finalize());
    let upstream_digest_status = match identity.digest.as_deref() {
        Some(value)
            if value
                .strip_prefix("sha256:")
                .is_some_and(|expected| expected.eq_ignore_ascii_case(&sha256)) =>
        {
            "MATCH"
        }
        Some(_) => {
            drop(file);
            let _ = fs::remove_file(&temp);
            return Err("DOWNLOAD_DIGEST_MISMATCH".to_owned());
        }
        None => "UNAVAILABLE",
    };
    drop(file);
    match fs::symlink_metadata(&final_path) {
        Ok(_) => {
            let _ = fs::remove_file(&temp);
            return Err("CACHE_COLLISION".to_owned());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => {
            let _ = fs::remove_file(&temp);
            return Err("CACHE_COLLISION".to_owned());
        }
    }
    fs::rename(&temp, &final_path).map_err(|error| {
        let _ = fs::remove_file(&temp);
        format!("CACHE_PUBLISH_FAILED:{error}")
    })?;
    let result = AcquisitionIdentity {
        repository: REPOSITORY.to_owned(),
        release_id: release.release_id,
        tag: release.tag.clone(),
        asset_id: identity.asset_id,
        asset_name: identity.name.clone(),
        declared_size: identity.size as u64,
        actual_size,
        sha256,
        upstream_digest_status: upstream_digest_status.to_owned(),
    };
    let sidecar = final_path.with_extension("json");
    if let Err(error) = write_create_new_json(&sidecar, &result) {
        let _ = fs::remove_file(&final_path);
        return Err(error);
    }
    Ok(result)
}

fn validate_redirect_url(url: &reqwest::Url) -> Result<(), String> {
    let signed_release_host = matches!(
        url.host_str(),
        Some("objects.githubusercontent.com")
            | Some("release-assets.githubusercontent.com")
            | Some("github-releases.githubusercontent.com")
    );
    if url.scheme() != "https"
        || url.username().len() != 0
        || url.password().is_some()
        || (url.query().is_some() && !signed_release_host)
        || url.fragment().is_some()
        || !matches!(
            url.host_str(),
            Some("github.com")
                | Some("objects.githubusercontent.com")
                | Some("release-assets.githubusercontent.com")
                | Some("github-releases.githubusercontent.com")
        )
    {
        return Err("REDIRECT_REJECTED".to_owned());
    }
    Ok(())
}

fn ensure_owned_cache(path: &Path) -> Result<(), String> {
    if path.file_name().and_then(|value| value.to_str()) != Some(CACHE_DIRECTORY) {
        return Err("CACHE_BOUNDARY_REJECTED".to_owned());
    }
    fs::create_dir_all(path).map_err(|error| format!("CACHE_CREATE_FAILED:{error}"))?;
    let metadata = fs::symlink_metadata(path).map_err(|_| "CACHE_BOUNDARY_REJECTED".to_owned())?;
    if !metadata.is_dir() || is_reparse(&metadata) {
        return Err("CACHE_BOUNDARY_REJECTED".to_owned());
    }
    Ok(())
}

fn write_create_new_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let bytes =
        serde_json::to_vec(value).map_err(|_| "CACHE_IDENTITY_SERIALIZE_FAILED".to_owned())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("CACHE_IDENTITY_WRITE_FAILED:{error}"))?;
    file.write_all(&bytes)
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.flush())
        .and_then(|_| file.sync_all())
        .map_err(|error| format!("CACHE_IDENTITY_WRITE_FAILED:{error}"))
}

pub(crate) fn build_transition_plan(
    root: &Path,
    current: &ManagedManifest,
    selected_release: &PalSchemaReleaseEvidence,
    package: &PackageManifest,
) -> Result<VersionTransitionPlan, String> {
    if current.schema != MANIFEST_SCHEMA
        || current.component != COMPONENT
        || current.repository != REPOSITORY
        || current.release_id == 0
        || current.asset_id == 0
        || current.asset_name != format!("PalSchema_{}.zip", current.tag)
        || (!current.asset_sha256.is_empty()
            && (current.asset_sha256.len() != 64
                || !current
                    .asset_sha256
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit())))
        || selected_release.repository != REPOSITORY
        || selected_release.release_id == 0
        || selected_release
            .asset
            .as_ref()
            .is_some_and(|asset| asset.asset_id == 0)
        || selected_release.asset.is_none()
    {
        return Err("MANAGED_MANIFEST_INVALID".to_owned());
    }
    validate_manifest_file_set(&current.files)?;
    let selected_asset = selected_release
        .asset
        .as_ref()
        .expect("selected asset checked above");
    if selected_asset.name != format!("PalSchema_{}.zip", selected_release.tag)
        || selected_asset.size == 0
        || selected_asset.size as u64 > MAX_ARCHIVE_BYTES
    {
        return Err("ASSET_UNRESOLVED".to_owned());
    }
    prerequisite::validate_palschema_asset_url(
        &selected_asset.download_url,
        &selected_release.tag,
        &selected_asset.name,
    )?;
    if let Some(digest) = selected_asset.digest.as_deref() {
        let Some(hex) = digest.strip_prefix("sha256:") else {
            return Err("ASSET_DIGEST_INVALID".to_owned());
        };
        if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("ASSET_DIGEST_INVALID".to_owned());
        }
    }
    // PM-12D synthetic transitions use an in-fixture manifest as their
    // explicit pre-state.  This is not the real-target authority classifier;
    // production authority is checked only through trusted app-data
    // provenance by `classify_management_source_with_provenance`.
    read_managed_manifest(&managed_manifest_path(root))
        .map_err(|_| "EXTERNAL_OR_UNKNOWN_MANAGEMENT_SOURCE".to_owned())?;
    validate_current_files(root, current)?;
    let current_files = current
        .files
        .iter()
        .map(|file| (file.relative_path.clone(), file))
        .collect::<HashMap<_, _>>();
    let existing = list_files(root)?;
    let selected_files = package_owned_files(package)?
        .into_iter()
        .map(|file| (file.relative_path.clone(), file))
        .collect::<HashMap<_, _>>();
    let mut operations = Vec::new();
    let mut preserve_paths = Vec::new();
    let mut blocked_collisions = Vec::new();
    for (path, selected) in &selected_files {
        match (current_files.get(path), existing.get(path)) {
            (Some(previous), Some(actual)) if previous.sha256 == actual.1 => {
                if previous.sha256 == selected.sha256 {
                    preserve_paths.push(path.clone());
                } else {
                    operations.push(TransitionOperation {
                        action: "REPLACE".to_owned(),
                        relative_path: path.clone(),
                        previous_sha256: Some(previous.sha256.clone()),
                        selected_sha256: Some(selected.sha256.clone()),
                    });
                }
            }
            (Some(_), Some(_)) => blocked_collisions.push(path.clone()),
            (None, Some(_)) => blocked_collisions.push(path.clone()),
            (Some(_), None) => blocked_collisions.push(path.clone()),
            (None, None) => operations.push(TransitionOperation {
                action: "CREATE".to_owned(),
                relative_path: path.clone(),
                previous_sha256: None,
                selected_sha256: Some(selected.sha256.clone()),
            }),
        }
    }
    for (path, previous) in &current_files {
        if selected_files.contains_key(path) {
            continue;
        }
        match existing.get(path) {
            Some((_, digest)) if digest == &previous.sha256 => {
                operations.push(TransitionOperation {
                    action: "REMOVE".to_owned(),
                    relative_path: path.clone(),
                    previous_sha256: Some(previous.sha256.clone()),
                    selected_sha256: None,
                })
            }
            Some(_) => blocked_collisions.push(path.clone()),
            None => blocked_collisions.push(path.clone()),
        }
    }
    for path in existing.keys() {
        if !current_files.contains_key(path) && !selected_files.contains_key(path) {
            preserve_paths.push(path.clone());
        }
    }
    operations.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    preserve_paths.sort();
    blocked_collisions.sort();
    let direction = if current.tag == selected_release.tag {
        "REINSTALL"
    } else if version_tuple(&current.tag) < version_tuple(&selected_release.tag) {
        "UPGRADE"
    } else {
        "DOWNGRADE"
    };
    Ok(VersionTransitionPlan {
        schema: TRANSACTION_SCHEMA.to_owned(),
        current_release: current.tag.clone(),
        selected_release: selected_release.tag.clone(),
        direction: direction.to_owned(),
        backup_paths: operations
            .iter()
            .filter(|operation| operation.previous_sha256.is_some())
            .map(|operation| operation.relative_path.clone())
            .collect(),
        expected_post_state: selected_files
            .values()
            .map(|entry| ManagedFile {
                relative_path: entry.relative_path.clone(),
                size: entry.size,
                sha256: entry.sha256.clone(),
            })
            .collect(),
        operations,
        preserve_paths,
        blocked_collisions,
        approval_required: true,
    })
}

fn version_tuple(value: &str) -> (u64, u64, u64) {
    let mut parts = value.trim_start_matches('v').split('.');
    (
        parts.next().and_then(|part| part.parse().ok()).unwrap_or(0),
        parts.next().and_then(|part| part.parse().ok()).unwrap_or(0),
        parts.next().and_then(|part| part.parse().ok()).unwrap_or(0),
    )
}

fn validate_current_files(root: &Path, manifest: &ManagedManifest) -> Result<(), String> {
    for file in &manifest.files {
        let path = safe_join(root, &file.relative_path)?;
        let metadata = fs::symlink_metadata(&path).map_err(|_| "STALE_TARGET".to_owned())?;
        if !metadata.is_file() || is_reparse(&metadata) {
            return Err("STALE_TARGET".to_owned());
        }
        let actual = digest_file(&path).map_err(|_| "STALE_TARGET".to_owned())?;
        if actual != file.sha256 || metadata.len() != file.size {
            return Err("STALE_TARGET".to_owned());
        }
    }
    Ok(())
}

fn validate_manifest_file_set(files: &[ManagedFile]) -> Result<(), String> {
    let mut seen = HashSet::new();
    for file in files {
        if file.relative_path.contains('\0')
            || !file.relative_path.starts_with("PalSchema/")
            || file.relative_path.len() > MAX_PATH_LENGTH
            || file.sha256.len() != 64
            || !file.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
            || !seen.insert(file.relative_path.to_lowercase())
        {
            return Err("MANAGED_MANIFEST_INVALID".to_owned());
        }
    }
    Ok(())
}

fn list_files(root: &Path) -> Result<BTreeMap<String, (u64, String)>, String> {
    let mut output = BTreeMap::new();
    walk_files(root, root, &mut output)?;
    output.remove(MANAGED_MANIFEST);
    Ok(output)
}

fn walk_files(
    root: &Path,
    directory: &Path,
    output: &mut BTreeMap<String, (u64, String)>,
) -> Result<(), String> {
    let entries = fs::read_dir(directory).map_err(|_| "TARGET_READ_FAILED".to_owned())?;
    for entry in entries {
        let entry = entry.map_err(|_| "TARGET_READ_FAILED".to_owned())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|_| "TARGET_READ_FAILED".to_owned())?;
        if is_reparse(&metadata) {
            return Err("REPARSE_TARGET".to_owned());
        }
        if metadata.is_dir() {
            walk_files(root, &path, output)?;
        } else if metadata.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| "TARGET_PATH_INVALID".to_owned())?
                .to_string_lossy()
                .replace('\\', "/");
            if relative.len() > MAX_PATH_LENGTH {
                return Err("TARGET_PATH_LIMIT".to_owned());
            }
            output.insert(
                relative,
                (
                    metadata.len(),
                    digest_file(&path).map_err(|_| "TARGET_READ_FAILED".to_owned())?,
                ),
            );
        }
    }
    Ok(())
}

pub(crate) fn read_managed_manifest(path: &Path) -> Result<ManagedManifest, String> {
    let bytes = fs::read(path).map_err(|_| "MANAGED_MANIFEST_UNAVAILABLE".to_owned())?;
    let manifest: ManagedManifest =
        serde_json::from_slice(&bytes).map_err(|_| "MANAGED_MANIFEST_INVALID".to_owned())?;
    if manifest.schema != MANIFEST_SCHEMA
        || manifest.component != COMPONENT
        || manifest.repository != REPOSITORY
        || manifest.release_id == 0
        || manifest.asset_id == 0
    {
        return Err("MANAGED_MANIFEST_INVALID".to_owned());
    }
    if manifest.asset_name != format!("PalSchema_{}.zip", manifest.tag)
        || (!manifest.asset_sha256.is_empty()
            && (manifest.asset_sha256.len() != 64
                || !manifest
                    .asset_sha256
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit())))
    {
        return Err("MANAGED_MANIFEST_INVALID".to_owned());
    }
    validate_manifest_file_set(&manifest.files)?;
    Ok(manifest)
}

fn management_source_name(source: ManagementSource) -> String {
    match source {
        ManagementSource::PalGuardManaged => "PALGUARD_MANAGED",
        ManagementSource::SteamWorkshop => "STEAM_WORKSHOP",
        ManagementSource::ExternalOrUnknown => "EXTERNAL_OR_UNKNOWN",
        ManagementSource::ManagedStateInvalid => "MANAGED_STATE_INVALID",
        ManagementSource::NotDetected => "NOT_DETECTED",
    }
    .to_owned()
}

fn adoption_record_path(app_data: &Path) -> PathBuf {
    app_data
        .join("palschema-adoption-v1")
        .join(ADOPTION_RECORD_NAME)
}

fn adoption_backup_directory(app_data: &Path, operation_id: &str) -> Result<PathBuf, String> {
    if operation_id.is_empty()
        || operation_id.len() > 96
        || !operation_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err("INVALID_ADOPTION_OPERATION_ID".to_owned());
    }
    Ok(app_data
        .join("palschema-adoption-v1")
        .join(operation_id)
        .join("backup"))
}

fn managed_files_digest(files: &[ManagedFile]) -> Result<String, String> {
    let bytes = serde_json::to_vec(files).map_err(|_| "MANAGED_MANIFEST_HASH_FAILED".to_owned())?;
    Ok(digest_hex(&Sha256::digest(bytes)))
}

fn verified_directory_identity(path: &Path) -> Result<String, String> {
    let (handle, _) = crate::transaction::open_verified_directory(path)?;
    crate::transaction::file_id_info_identity(&handle)
        .map_err(|_| "UNSUPPORTED_FILESYSTEM".to_owned())
}

fn validate_release_identity(
    release: &PalSchemaReleaseEvidence,
) -> Result<AdoptionReleaseIdentity, String> {
    let asset = release
        .asset
        .as_ref()
        .ok_or_else(|| "UNSUPPORTED_EDITION".to_owned())?;
    if release.repository != REPOSITORY
        || release.release_id == 0
        || release.draft
        || release.prerelease
        || asset.asset_id == 0
        || asset.name != format!("PalSchema_{}.zip", release.tag)
    {
        return Err("UNSUPPORTED_EDITION".to_owned());
    }
    let digest = asset
        .digest
        .as_deref()
        .and_then(|value| value.strip_prefix("sha256:"))
        .filter(|value| value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or_else(|| "ASSET_DIGEST_UNAVAILABLE".to_owned())?;
    Ok(AdoptionReleaseIdentity {
        release_id: release.release_id,
        tag: release.tag.clone(),
        asset_id: asset.asset_id,
        asset_name: asset.name.clone(),
        asset_sha256: digest.to_ascii_lowercase(),
    })
}

fn package_owned_files(package: &PackageManifest) -> Result<Vec<ManagedFile>, String> {
    validate_package_layout(&package.entries)?;
    let mut files = package
        .entries
        .iter()
        .filter(|entry| entry.entry_type == "FILE" && !is_protected_path(&entry.relative_path))
        .map(|entry| ManagedFile {
            relative_path: entry.relative_path.clone(),
            size: entry.uncompressed_size,
            sha256: entry.sha256.clone(),
        })
        .collect::<Vec<_>>();
    validate_manifest_file_set(&files)?;
    files.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(files)
}

fn list_installed_palschema_files(
    palschema_root: &Path,
) -> Result<(Vec<ManagedFile>, Vec<String>, Vec<String>), String> {
    const MAX_ENTRIES: usize = 512;
    const MAX_DEPTH: usize = 32;
    const MAX_BYTES: u64 = 32 * 1024 * 1024;
    let mut all_paths = HashSet::new();
    let mut owned = Vec::new();
    let mut protected = Vec::new();
    let mut unknown = Vec::new();
    let mut bytes = 0_u64;

    fn walk(
        root: &Path,
        directory: &Path,
        all_paths: &mut HashSet<String>,
        owned: &mut Vec<ManagedFile>,
        protected: &mut Vec<String>,
        unknown: &mut Vec<String>,
        bytes: &mut u64,
        depth: usize,
    ) -> Result<(), String> {
        if depth > MAX_DEPTH {
            return Err("TARGET_DEPTH_LIMIT".to_owned());
        }
        for entry in fs::read_dir(directory).map_err(|_| "TARGET_READ_FAILED".to_owned())? {
            let entry = entry.map_err(|_| "TARGET_READ_FAILED".to_owned())?;
            let path = entry.path();
            let metadata =
                fs::symlink_metadata(&path).map_err(|_| "TARGET_READ_FAILED".to_owned())?;
            if is_reparse(&metadata) {
                return Err("REPARSE_TARGET".to_owned());
            }
            let suffix = path
                .strip_prefix(root)
                .map_err(|_| "TARGET_PATH_INVALID".to_owned())?
                .to_string_lossy()
                .replace('\\', "/");
            let relative = format!("PalSchema/{suffix}");
            if relative.len() > MAX_PATH_LENGTH || !all_paths.insert(relative.to_ascii_lowercase())
            {
                return Err("CASE_COLLISION".to_owned());
            }
            if all_paths.len() > MAX_ENTRIES {
                return Err("TARGET_ENTRY_LIMIT".to_owned());
            }
            if metadata.is_dir() {
                walk(
                    root,
                    &path,
                    all_paths,
                    owned,
                    protected,
                    unknown,
                    bytes,
                    depth + 1,
                )?;
                continue;
            }
            if !metadata.is_file() {
                return Err("UNKNOWN_TARGET_ENTRY".to_owned());
            }
            if metadata.len() > MAX_TARGET_FILE_BYTES
                || (*bytes)
                    .checked_add(metadata.len())
                    .is_none_or(|value| value > MAX_BYTES)
            {
                return Err("TARGET_SIZE_LIMIT".to_owned());
            }
            *bytes += metadata.len();
            let digest = digest_file(&path).map_err(|_| "TARGET_READ_FAILED".to_owned())?;
            if is_protected_path(&relative) {
                protected.push(relative);
            } else if relative.eq_ignore_ascii_case(&format!("PalSchema/{MANAGED_MANIFEST}")) {
                // A target marker is correlation evidence, not package content.
            } else {
                owned.push(ManagedFile {
                    relative_path: relative,
                    size: metadata.len(),
                    sha256: digest,
                });
            }
        }
        Ok(())
    }

    walk(
        palschema_root,
        palschema_root,
        &mut all_paths,
        &mut owned,
        &mut protected,
        &mut unknown,
        &mut bytes,
        0,
    )?;
    // The installed tree has no package manifest to distinguish an unknown
    // path.  The caller supplies the exact package-owned set and fills this
    // list by set subtraction, while protected content is always preserved.
    owned.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    protected.sort();
    unknown.sort();
    Ok((owned, protected, unknown))
}

fn match_exact_release(
    installed: &[ManagedFile],
    candidates: &[PalSchemaReleasePackage],
) -> Result<(AdoptionReleaseIdentity, Vec<ManagedFile>), AdoptionAssessmentStatus> {
    let mut matches = Vec::new();
    for candidate in candidates {
        let is_dev_asset = candidate
            .release
            .asset
            .as_ref()
            .is_some_and(|asset| asset.name.ends_with("_Dev.zip"));
        let identity = match validate_release_identity(&candidate.release) {
            Ok(identity) => identity,
            Err(_) => {
                if is_dev_asset
                    && package_owned_files(&candidate.package)
                        .ok()
                        .is_some_and(|expected| expected == installed)
                {
                    return Err(AdoptionAssessmentStatus::UnsupportedEdition);
                }
                continue;
            }
        };
        let expected = match package_owned_files(&candidate.package) {
            Ok(files) => files,
            Err(_) => continue,
        };
        if candidate
            .archive_sha256
            .eq_ignore_ascii_case(&identity.asset_sha256)
            && expected_files_are_present(installed, &expected)
        {
            matches.push((identity, expected));
        }
    }
    if matches.len() == 1 {
        return Ok(matches.remove(0));
    }
    if matches.len() > 1 {
        return Err(AdoptionAssessmentStatus::AmbiguousReleaseMatch);
    }
    Err(AdoptionAssessmentStatus::NoExactReleaseMatch)
}

fn expected_files_are_present(installed: &[ManagedFile], expected: &[ManagedFile]) -> bool {
    expected.iter().all(|expected_file| {
        installed.iter().any(|installed_file| {
            installed_file.relative_path == expected_file.relative_path
                && installed_file.size == expected_file.size
                && installed_file.sha256 == expected_file.sha256
        })
    })
}

/// Assessment is deliberately pure with respect to the PalSchema target. It
/// only opens and hashes bounded entries, then returns a plan whose approval
/// bit is informational. No target marker, backup, or provenance is written.
pub(crate) fn assess_palschema_adoption(
    installation_root: &Path,
    app_data: Option<&Path>,
    candidates: &[PalSchemaReleasePackage],
    workshop_managed: bool,
    runtime_running: bool,
) -> PalSchemaAdoptionPlan {
    assess_palschema_adoption_bound_with_runtime(
        installation_root,
        app_data,
        candidates,
        workshop_managed,
        if runtime_running {
            RuntimeSafetyState::Running
        } else {
            RuntimeSafetyState::Stopped
        },
        None,
    )
}

pub(crate) fn assess_palschema_adoption_bound(
    installation_root: &Path,
    app_data: Option<&Path>,
    candidates: &[PalSchemaReleasePackage],
    workshop_managed: bool,
    runtime_running: bool,
    validated_root_identity: Option<&str>,
) -> PalSchemaAdoptionPlan {
    assess_palschema_adoption_bound_with_runtime(
        installation_root,
        app_data,
        candidates,
        workshop_managed,
        if runtime_running {
            RuntimeSafetyState::Running
        } else {
            RuntimeSafetyState::Stopped
        },
        validated_root_identity,
    )
}

pub(crate) fn assess_palschema_adoption_bound_with_runtime(
    installation_root: &Path,
    app_data: Option<&Path>,
    candidates: &[PalSchemaReleasePackage],
    workshop_managed: bool,
    runtime_state: RuntimeSafetyState,
    validated_root_identity: Option<&str>,
) -> PalSchemaAdoptionPlan {
    assess_palschema_adoption_bound_with_runtime_optional_ue4ss(
        installation_root,
        app_data,
        candidates,
        workshop_managed,
        runtime_state,
        validated_root_identity,
        None,
    )
}

/// PM-12F production assessment entrypoint. The installed evidence is already
/// produced by the fresh bounded Palworld-root scan; this function only
/// compares it with the requirement carried by the exact official release.
pub(crate) fn assess_palschema_adoption_bound_with_runtime_and_ue4ss(
    installation_root: &Path,
    app_data: Option<&Path>,
    candidates: &[PalSchemaReleasePackage],
    workshop_managed: bool,
    runtime_state: RuntimeSafetyState,
    validated_root_identity: Option<&str>,
    installed_ue4ss: prerequisite::InstalledVersionEvidence,
) -> PalSchemaAdoptionPlan {
    assess_palschema_adoption_bound_with_runtime_optional_ue4ss(
        installation_root,
        app_data,
        candidates,
        workshop_managed,
        runtime_state,
        validated_root_identity,
        Some(installed_ue4ss),
    )
}

fn assess_palschema_adoption_bound_with_runtime_optional_ue4ss(
    installation_root: &Path,
    app_data: Option<&Path>,
    candidates: &[PalSchemaReleasePackage],
    workshop_managed: bool,
    runtime_state: RuntimeSafetyState,
    validated_root_identity: Option<&str>,
    ue4ss_input: Option<prerequisite::InstalledVersionEvidence>,
) -> PalSchemaAdoptionPlan {
    let operation_id = format!(
        "pm12e-assess-{}",
        STAGING_COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    let ue4ss_input_supplied = ue4ss_input.is_some();
    let installed_ue4ss = ue4ss_input.unwrap_or_else(|| prerequisite::InstalledVersionEvidence {
        state: "DETECTED_VERSION_UNKNOWN".to_owned(),
        version: None,
        evidence: vec![
            "UE4SS prerequisite evidence was not supplied by this legacy PM-12E helper.".to_owned(),
        ],
    });
    let mut required_ue4ss = None;
    let mut ue4ss_prerequisite = "UE4SS_PREREQUISITE_UNKNOWN".to_owned();
    let mut adoption_readiness = "PALSCHEMA_ADOPTION_BLOCKED".to_owned();
    let palschema_root = installation_root
        .join("Pal")
        .join("Binaries")
        .join("Win64")
        .join("ue4ss")
        .join("Mods")
        .join("PalSchema");
    let identities = verified_directory_identity(installation_root).and_then(|root_identity| {
        if validated_root_identity.is_some_and(|expected| expected != root_identity.as_str()) {
            return Err("ROOT_IDENTITY_CHANGED".to_owned());
        }
        verified_directory_identity(&palschema_root)
            .map(|palschema_identity| (root_identity, palschema_identity))
    });
    let (installation_root_identity, palschema_root_identity) = match identities {
        Ok(value) => (Some(value.0), Some(value.1)),
        Err(_) => {
            return PalSchemaAdoptionPlan {
                schema: ADOPTION_SCHEMA.to_owned(),
                operation_id,
                installation_root_identity: None,
                palschema_root_identity: None,
                current_management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
                post_adoption_management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
                status: AdoptionAssessmentStatus::UnsafeTarget,
                edition: PalSchemaEdition::Unknown,
                matched_release: None,
                managed_files: Vec::new(),
                protected_prefixes: protected_prefixes(),
                protected_files: Vec::new(),
                unknown_blocking_files: Vec::new(),
                baseline_backup_targets: Vec::new(),
                runtime_state: runtime_state_name(runtime_state).to_owned(),
                required_ue4ss: None,
                installed_ue4ss: installed_ue4ss.clone(),
                ue4ss_prerequisite: ue4ss_prerequisite.clone(),
                adoption_readiness: adoption_readiness.clone(),
                approval_required: true,
                blockers: adoption_runtime_blockers(
                    runtime_state,
                    vec!["ROOT_OR_PALSCHEMA_IDENTITY_UNVERIFIED".to_owned()],
                ),
            };
        }
    };
    let (installed, protected, _) = match list_installed_palschema_files(&palschema_root) {
        Ok(value) => value,
        Err(error) => {
            return PalSchemaAdoptionPlan {
                schema: ADOPTION_SCHEMA.to_owned(),
                operation_id,
                installation_root_identity,
                palschema_root_identity,
                current_management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
                post_adoption_management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
                status: AdoptionAssessmentStatus::UnsafeTarget,
                edition: PalSchemaEdition::Unknown,
                matched_release: None,
                managed_files: Vec::new(),
                protected_prefixes: protected_prefixes(),
                protected_files: Vec::new(),
                unknown_blocking_files: Vec::new(),
                baseline_backup_targets: Vec::new(),
                runtime_state: runtime_state_name(runtime_state).to_owned(),
                required_ue4ss: None,
                installed_ue4ss: installed_ue4ss.clone(),
                ue4ss_prerequisite: ue4ss_prerequisite.clone(),
                adoption_readiness: adoption_readiness.clone(),
                approval_required: true,
                blockers: adoption_runtime_blockers(runtime_state, vec![error]),
            };
        }
    };
    let current_source = app_data
        .map(|data| classify_management_source_with_provenance(installation_root, data))
        .unwrap_or(ManagementSource::ExternalOrUnknown);
    let mut blockers = Vec::new();
    if workshop_managed {
        blockers.push("ADOPTION_BLOCKED_STEAM_WORKSHOP".to_owned());
    }
    let mut status = if workshop_managed {
        AdoptionAssessmentStatus::WorkshopManaged
    } else {
        AdoptionAssessmentStatus::NoExactReleaseMatch
    };
    let mut edition = PalSchemaEdition::Unknown;
    let mut matched_release = None;
    let mut managed_files = Vec::new();
    if !workshop_managed {
        match match_exact_release(&installed, candidates) {
            Ok((identity, files)) => {
                edition = PalSchemaEdition::Regular;
                matched_release = Some(identity);
                managed_files = files;
                required_ue4ss = candidates
                    .iter()
                    .find(|candidate| {
                        candidate.release.release_id
                            == matched_release
                                .as_ref()
                                .map(|value| value.release_id)
                                .unwrap_or(0)
                            && candidate.release.asset.as_ref().map(|asset| asset.asset_id)
                                == matched_release.as_ref().map(|value| value.asset_id)
                    })
                    .and_then(|candidate| candidate.release.required_ue4ss.clone());
                if ue4ss_input_supplied {
                    let assessment = prerequisite::assess_ue4ss_prerequisite(
                        required_ue4ss.as_deref(),
                        installed_ue4ss.clone(),
                    );
                    ue4ss_prerequisite = assessment.status;
                    if required_ue4ss.is_none() {
                        blockers.push("PALSCHEMA_REQUIRED_UE4SS_UNKNOWN".to_owned());
                    }
                    if ue4ss_prerequisite != "UE4SS_PREREQUISITE_MATCH" {
                        blockers.push(ue4ss_prerequisite.clone());
                    }
                }
                status = AdoptionAssessmentStatus::AdoptableExactMatch;
            }
            Err(value) => status = value,
        }
    }
    blockers = adoption_runtime_blockers(runtime_state, blockers);
    if status == AdoptionAssessmentStatus::AdoptableExactMatch && !blockers.is_empty() {
        status = AdoptionAssessmentStatus::UnsafeTarget;
    }
    let mut unknown_blocking_files = if matched_release.is_some() {
        installed
            .iter()
            .filter(|file| {
                !managed_files
                    .iter()
                    .any(|managed| managed.relative_path == file.relative_path)
            })
            .map(|file| file.relative_path.clone())
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    unknown_blocking_files.sort();
    if !unknown_blocking_files.is_empty() {
        blockers.push("UNKNOWN_PACKAGE_NAMESPACE_COLLISION".to_owned());
        if status == AdoptionAssessmentStatus::AdoptableExactMatch {
            status = AdoptionAssessmentStatus::NoExactReleaseMatch;
        }
    }
    if ue4ss_input_supplied {
        if !workshop_managed
            && matched_release.is_none()
            && status == AdoptionAssessmentStatus::NoExactReleaseMatch
        {
            blockers.push("PALSCHEMA_EXACT_OFFICIAL_RELEASE_UNKNOWN".to_owned());
        }
        if status == AdoptionAssessmentStatus::AdoptableExactMatch
            && ue4ss_prerequisite == "UE4SS_PREREQUISITE_MATCH"
            && blockers.is_empty()
        {
            adoption_readiness = "PALSCHEMA_ADOPTION_PREREQUISITES_READY".to_owned();
        } else if status == AdoptionAssessmentStatus::AdoptableExactMatch {
            status = AdoptionAssessmentStatus::UnsafeTarget;
        }
    }
    if status == AdoptionAssessmentStatus::UnsupportedEdition {
        edition = PalSchemaEdition::Dev;
    }
    let current_name = management_source_name(current_source);
    PalSchemaAdoptionPlan {
        schema: ADOPTION_SCHEMA.to_owned(),
        operation_id,
        installation_root_identity,
        palschema_root_identity,
        current_management_source: current_name,
        post_adoption_management_source: if status == AdoptionAssessmentStatus::AdoptableExactMatch
        {
            "PALGUARD_MANAGED".to_owned()
        } else {
            "EXTERNAL_OR_UNKNOWN".to_owned()
        },
        status,
        edition,
        matched_release,
        baseline_backup_targets: managed_files
            .iter()
            .map(|file| file.relative_path.clone())
            .collect(),
        managed_files,
        protected_prefixes: protected_prefixes(),
        protected_files: protected,
        unknown_blocking_files,
        runtime_state: runtime_state_name(runtime_state).to_owned(),
        required_ue4ss,
        installed_ue4ss,
        ue4ss_prerequisite,
        adoption_readiness,
        approval_required: true,
        blockers,
    }
}

fn runtime_state_name(state: RuntimeSafetyState) -> &'static str {
    match state {
        RuntimeSafetyState::Stopped => "STOPPED",
        RuntimeSafetyState::Running => "RUNTIME_RUNNING",
        RuntimeSafetyState::Unknown => "UNKNOWN",
    }
}

fn adoption_runtime_blockers(state: RuntimeSafetyState, mut blockers: Vec<String>) -> Vec<String> {
    match state {
        RuntimeSafetyState::Stopped => {}
        RuntimeSafetyState::Running => blockers.push("RUNTIME_RUNNING".to_owned()),
        RuntimeSafetyState::Unknown => blockers.push("RUNTIME_STATE_UNKNOWN".to_owned()),
    }
    blockers
}

pub(crate) fn read_adoption_record(app_data: &Path) -> Result<PalSchemaAdoptionRecord, String> {
    let app_data_metadata =
        fs::symlink_metadata(app_data).map_err(|_| "ADOPTION_RECORD_UNAVAILABLE".to_owned())?;
    if !app_data_metadata.is_dir() || is_reparse(&app_data_metadata) {
        return Err("ADOPTION_RECORD_INVALID".to_owned());
    }
    let bytes = fs::read(adoption_record_path(app_data))
        .map_err(|_| "ADOPTION_RECORD_UNAVAILABLE".to_owned())?;
    if bytes.len() > 256 * 1024 {
        return Err("ADOPTION_RECORD_INVALID".to_owned());
    }
    let record: PalSchemaAdoptionRecord =
        serde_json::from_slice(&bytes).map_err(|_| "ADOPTION_RECORD_INVALID".to_owned())?;
    if record.schema != ADOPTION_SCHEMA
        || record.repository != REPOSITORY
        || record.committed_state != "COMMITTED"
        || record.release.asset_name != format!("PalSchema_{}.zip", record.release.tag)
        || record.release.asset_sha256.len() != 64
        || !record
            .release
            .asset_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
        || managed_files_digest(&record.managed_files)? != record.managed_manifest_sha256
        || record.baseline_backup_files != record.managed_files
        || managed_files_digest(&record.baseline_backup_files)?
            != record.baseline_backup_manifest_sha256
    {
        return Err("ADOPTION_RECORD_INVALID".to_owned());
    }
    validate_manifest_file_set(&record.managed_files)?;
    validate_manifest_file_set(&record.baseline_backup_files)?;
    Ok(record)
}

pub(crate) fn classify_management_source_with_provenance(
    installation_root: &Path,
    app_data: &Path,
) -> ManagementSource {
    let record = match read_adoption_record(app_data) {
        Ok(record) => record,
        Err(error) if error == "ADOPTION_RECORD_UNAVAILABLE" => {
            return ManagementSource::ExternalOrUnknown
        }
        Err(_) => return ManagementSource::ManagedStateInvalid,
    };
    let palschema_root = installation_root
        .join("Pal")
        .join("Binaries")
        .join("Win64")
        .join("ue4ss")
        .join("Mods")
        .join("PalSchema");
    let Ok(root_identity) = verified_directory_identity(installation_root) else {
        return ManagementSource::ManagedStateInvalid;
    };
    let Ok(palschema_identity) = verified_directory_identity(&palschema_root) else {
        return ManagementSource::ManagedStateInvalid;
    };
    if root_identity != record.installation_root_identity
        || palschema_identity != record.palschema_root_identity
    {
        return ManagementSource::ManagedStateInvalid;
    }
    let Ok((installed, _, _)) = list_installed_palschema_files(&palschema_root) else {
        return ManagementSource::ManagedStateInvalid;
    };
    if installed != record.managed_files {
        return ManagementSource::ManagedStateInvalid;
    }
    match fs::symlink_metadata(managed_manifest_path(&palschema_root)) {
        Ok(metadata) if metadata.is_file() && !is_reparse(&metadata) => {
            let Ok(marker) = read_managed_manifest(&managed_manifest_path(&palschema_root)) else {
                return ManagementSource::ManagedStateInvalid;
            };
            let marker_files = marker.files;
            if marker_files != record.managed_files
                || marker.release_id != record.release.release_id
                || marker.asset_id != record.release.asset_id
                || marker.tag != record.release.tag
            {
                return ManagementSource::ManagedStateInvalid;
            }
        }
        Ok(_) => return ManagementSource::ManagedStateInvalid,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return ManagementSource::ManagedStateInvalid,
    }
    let backup = match adoption_backup_directory(app_data, &record.operation_id) {
        Ok(path) => path,
        Err(_) => return ManagementSource::ManagedStateInvalid,
    };
    if verified_directory_identity(&backup).ok().as_deref()
        != Some(record.baseline_backup_identity.as_str())
    {
        return ManagementSource::ManagedStateInvalid;
    }
    let Ok(backup_files) = list_files(&backup) else {
        return ManagementSource::ManagedStateInvalid;
    };
    let backup_manifest = backup_files
        .into_iter()
        .map(|(relative_path, (size, sha256))| ManagedFile {
            relative_path,
            size,
            sha256,
        })
        .collect::<Vec<_>>();
    if backup_manifest != record.baseline_backup_files {
        return ManagementSource::ManagedStateInvalid;
    }
    ManagementSource::PalGuardManaged
}

pub(crate) fn cached_release_packages(
    app_data: &Path,
    official_releases: &[PalSchemaReleaseEvidence],
) -> Result<Vec<PalSchemaReleasePackage>, String> {
    const MAX_CACHED_PACKAGES: usize = 30;
    let cache = app_data.join(CACHE_DIRECTORY);
    let metadata =
        fs::symlink_metadata(&cache).map_err(|_| "RELEASE_CACHE_UNAVAILABLE".to_owned())?;
    if !metadata.is_dir() || is_reparse(&metadata) {
        return Err("RELEASE_CACHE_UNSAFE".to_owned());
    }
    let mut packages = Vec::new();
    for entry in fs::read_dir(cache).map_err(|_| "RELEASE_CACHE_UNAVAILABLE".to_owned())? {
        let entry = entry.map_err(|_| "RELEASE_CACHE_UNAVAILABLE".to_owned())?;
        let path = entry.path();
        let metadata =
            fs::symlink_metadata(&path).map_err(|_| "RELEASE_CACHE_UNSAFE".to_owned())?;
        if is_reparse(&metadata) || !metadata.is_file() {
            return Err("RELEASE_CACHE_UNSAFE".to_owned());
        }
        if path.extension().and_then(|value| value.to_str()) != Some("zip") {
            continue;
        }
        if packages.len() >= MAX_CACHED_PACKAGES || metadata.len() > MAX_ARCHIVE_BYTES {
            return Err("RELEASE_CACHE_LIMIT".to_owned());
        }
        let sidecar = path.with_extension("json");
        let sidecar_metadata = fs::symlink_metadata(&sidecar)
            .map_err(|_| "RELEASE_CACHE_IDENTITY_MISSING".to_owned())?;
        if is_reparse(&sidecar_metadata)
            || !sidecar_metadata.is_file()
            || sidecar_metadata.len() > 8 * 1024
        {
            return Err("RELEASE_CACHE_IDENTITY_INVALID".to_owned());
        }
        let identity: AcquisitionIdentity = serde_json::from_slice(
            &fs::read(&sidecar).map_err(|_| "RELEASE_CACHE_IDENTITY_MISSING".to_owned())?,
        )
        .map_err(|_| "RELEASE_CACHE_IDENTITY_INVALID".to_owned())?;
        let bytes = fs::read(&path).map_err(|_| "RELEASE_CACHE_READ_FAILED".to_owned())?;
        if digest_hex(&Sha256::digest(&bytes)) != identity.sha256
            || bytes.len() as u64 != identity.actual_size
        {
            return Err("RELEASE_CACHE_DIGEST_MISMATCH".to_owned());
        }
        if identity.repository != REPOSITORY {
            return Err("RELEASE_CACHE_NOT_OFFICIAL".to_owned());
        }
        let (release, asset) =
            resolve_exact_asset(official_releases, identity.release_id, identity.asset_id)
                .map_err(|_| "RELEASE_CACHE_NOT_OFFICIAL".to_owned())?;
        let expected_digest = format!("sha256:{}", identity.sha256);
        if !asset
            .digest
            .as_deref()
            .is_some_and(|digest| digest.eq_ignore_ascii_case(&expected_digest))
        {
            return Err("RELEASE_CACHE_OFFICIAL_DIGEST_MISMATCH".to_owned());
        }
        let package = inspect_archive(&bytes)?;
        packages.push(PalSchemaReleasePackage {
            release,
            package: package.manifest,
            archive_sha256: identity.sha256,
        });
    }
    Ok(packages)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(test)]
pub(crate) enum SyntheticAdoptionFailurePoint {
    None,
    BackupFailure,
    StaleFile,
    StaleRoot,
    PublicationFailure,
    ReadBackFailure,
}

#[cfg(test)]
fn write_adoption_record(app_data: &Path, record: &PalSchemaAdoptionRecord) -> Result<(), String> {
    let app_data_metadata =
        fs::symlink_metadata(app_data).map_err(|_| "ADOPTION_RECORD_WRITE_FAILED".to_owned())?;
    if !app_data_metadata.is_dir() || is_reparse(&app_data_metadata) {
        return Err("ADOPTION_RECORD_WRITE_FAILED".to_owned());
    }
    let directory = app_data.join("palschema-adoption-v1");
    fs::create_dir_all(&directory).map_err(|_| "ADOPTION_RECORD_WRITE_FAILED".to_owned())?;
    let directory_metadata =
        fs::symlink_metadata(&directory).map_err(|_| "ADOPTION_RECORD_WRITE_FAILED".to_owned())?;
    if !directory_metadata.is_dir() || is_reparse(&directory_metadata) {
        return Err("ADOPTION_RECORD_WRITE_FAILED".to_owned());
    }
    let path = adoption_record_path(app_data);
    let bytes =
        serde_json::to_vec(record).map_err(|_| "ADOPTION_RECORD_WRITE_FAILED".to_owned())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| "ADOPTION_RECORD_WRITE_FAILED".to_owned())?;
    file.write_all(&bytes)
        .and_then(|_| file.flush())
        .and_then(|_| file.sync_all())
        .map_err(|_| "ADOPTION_RECORD_WRITE_FAILED".to_owned())
}

/// Synthetic proof of adoption.  It writes only an app-data backup and the
/// trusted provenance record; the PalSchema target is never changed.
#[cfg(test)]
pub(crate) fn run_synthetic_adoption(
    installation_root: &Path,
    app_data: &Path,
    candidate: &PalSchemaReleasePackage,
    package_bytes: &[u8],
    failure: SyntheticAdoptionFailurePoint,
) -> Result<PalSchemaAdoptionPlan, String> {
    let before = list_installed_palschema_files(
        &installation_root
            .join("Pal")
            .join("Binaries")
            .join("Win64")
            .join("ue4ss")
            .join("Mods")
            .join("PalSchema"),
    )?
    .0;
    let package = inspect_archive(package_bytes)?;
    let identity = validate_release_identity(&candidate.release)
        .map_err(|_| "UNSUPPORTED_EDITION".to_owned())?;
    if package.manifest != candidate.package
        || !digest_hex(&Sha256::digest(package_bytes))
            .eq_ignore_ascii_case(&candidate.archive_sha256)
    {
        return Err("PACKAGE_MANIFEST_MISMATCH".to_owned());
    }
    let plan = assess_palschema_adoption(
        installation_root,
        Some(app_data),
        std::slice::from_ref(candidate),
        false,
        false,
    );
    if plan.status != AdoptionAssessmentStatus::AdoptableExactMatch {
        return Err("ADOPTION_NOT_ELIGIBLE".to_owned());
    }
    if matches!(failure, SyntheticAdoptionFailurePoint::StaleRoot) {
        return Err("STALE_ROOT".to_owned());
    }
    let backup = adoption_backup_directory(app_data, &plan.operation_id)?;
    fs::create_dir_all(&backup).map_err(|_| "BACKUP_CREATE_FAILED".to_owned())?;
    let backup_root_identity = verified_directory_identity(&backup)
        .map_err(|_| "BACKUP_IDENTITY_UNVERIFIED".to_owned())?;
    if failure == SyntheticAdoptionFailurePoint::BackupFailure {
        return Err("BACKUP_FAILED".to_owned());
    }
    for file in &plan.managed_files {
        let source = safe_join(
            &installation_root
                .join("Pal")
                .join("Binaries")
                .join("Win64")
                .join("ue4ss")
                .join("Mods"),
            &file.relative_path,
        )?;
        let destination = safe_join(&backup, &file.relative_path)?;
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|_| "BACKUP_FAILED".to_owned())?;
        }
        fs::copy(&source, &destination).map_err(|_| "BACKUP_FAILED".to_owned())?;
        if digest_file(&destination).map_err(|_| "BACKUP_VERIFY_FAILED".to_owned())? != file.sha256
        {
            return Err("BACKUP_VERIFY_FAILED".to_owned());
        }
    }
    if failure == SyntheticAdoptionFailurePoint::StaleFile {
        return Err("STALE_FILE".to_owned());
    }
    let after = list_installed_palschema_files(
        &installation_root
            .join("Pal")
            .join("Binaries")
            .join("Win64")
            .join("ue4ss")
            .join("Mods")
            .join("PalSchema"),
    )?
    .0;
    if before != after {
        return Err("STALE_TARGET".to_owned());
    }
    let backup_files = list_files(&backup)?
        .into_iter()
        .map(|(relative_path, (size, sha256))| ManagedFile {
            relative_path,
            size,
            sha256,
        })
        .collect::<Vec<_>>();
    if backup_files != plan.managed_files {
        return Err("BACKUP_MANIFEST_MISMATCH".to_owned());
    }
    let record = PalSchemaAdoptionRecord {
        schema: ADOPTION_SCHEMA.to_owned(),
        operation_id: plan.operation_id.clone(),
        installation_root_identity: plan.installation_root_identity.clone().unwrap_or_default(),
        palschema_root_identity: plan.palschema_root_identity.clone().unwrap_or_default(),
        repository: REPOSITORY.to_owned(),
        release: identity,
        managed_manifest_sha256: managed_files_digest(&plan.managed_files)?,
        managed_files: plan.managed_files.clone(),
        protected_prefixes: plan.protected_prefixes.clone(),
        baseline_backup_identity: backup_root_identity,
        baseline_backup_manifest_sha256: managed_files_digest(&backup_files)?,
        baseline_backup_files: backup_files,
        committed_state: "COMMITTED".to_owned(),
    };
    if failure == SyntheticAdoptionFailurePoint::PublicationFailure {
        return Err("ADOPTION_RECORD_WRITE_FAILED".to_owned());
    }
    write_adoption_record(app_data, &record)?;
    let read_back_ok = failure != SyntheticAdoptionFailurePoint::ReadBackFailure
        && read_adoption_record(app_data).is_ok()
        && classify_management_source_with_provenance(installation_root, app_data)
            == ManagementSource::PalGuardManaged;
    if !read_back_ok {
        let _ = fs::remove_file(adoption_record_path(app_data));
        return Err("ADOPTION_AUTHORITY_NOT_GRANTED".to_owned());
    }
    Ok(plan)
}

pub(crate) fn run_synthetic_transition(
    root: &Path,
    current: &ManagedManifest,
    selected_release: &PalSchemaReleaseEvidence,
    package_bytes: &[u8],
    failure: SyntheticFailurePoint,
) -> Result<SyntheticTransactionResult, String> {
    let package = inspect_archive(package_bytes)?;
    let plan = build_transition_plan(root, current, selected_release, &package.manifest)?;
    if !plan.blocked_collisions.is_empty() {
        return Err("BLOCKED_COLLISION".to_owned());
    }
    if failure == SyntheticFailurePoint::BeforeApply {
        return Err("TRANSACTION_ABORTED_BEFORE_APPLY".to_owned());
    }
    let snapshot = snapshot_tree(root)?;
    let mut authorized_paths = plan
        .operations
        .iter()
        .map(|operation| operation.relative_path.clone())
        .collect::<HashSet<_>>();
    // The managed marker is part of the transaction's owned state.  A commit
    // failure must be able to restore the prior marker without broadening
    // authority to unrelated files.
    authorized_paths.insert(MANAGED_MANIFEST.to_owned());
    let staging = fresh_staging_directory()?;
    let result = apply_staged(root, &staging, &package, &plan, failure);
    let _ = fs::remove_dir_all(&staging);
    match result {
        Ok(()) => {
            let selected_identity = selected_release
                .asset
                .as_ref()
                .ok_or_else(|| "ASSET_UNRESOLVED".to_owned())?;
            let mut next = current.clone();
            next.release_id = selected_release.release_id;
            next.tag = selected_release.tag.clone();
            next.asset_id = selected_identity.asset_id;
            next.asset_name = selected_identity.name.clone();
            next.asset_sha256 = selected_identity
                .digest
                .as_deref()
                .and_then(|digest| digest.strip_prefix("sha256:"))
                .unwrap_or_default()
                .to_owned();
            next.files = plan.expected_post_state.clone();
            let commit_result = (|| {
                write_manifest(root, &next)?;
                if failure == SyntheticFailurePoint::BeforeCommit {
                    return Err("TRANSACTION_ABORTED_BEFORE_COMMIT".to_owned());
                }
                verify_post_state(root, &next)
            })();
            match commit_result {
                Ok(()) => Ok(SyntheticTransactionResult {
                    status: "COMMITTED".to_owned(),
                    direction: plan.direction.clone(),
                    current_release: current.tag.clone(),
                    selected_release: selected_release.tag.clone(),
                    rollback: "NOT_REQUIRED".to_owned(),
                    plan,
                }),
                Err(error) => {
                    if failure == SyntheticFailurePoint::RollbackCollision {
                        return Err("RECOVERY_REQUIRED".to_owned());
                    }
                    restore_snapshot(root, &snapshot, &authorized_paths)?;
                    Ok(SyntheticTransactionResult {
                        status: "ROLLED_BACK".to_owned(),
                        direction: plan.direction.clone(),
                        current_release: current.tag.clone(),
                        selected_release: selected_release.tag.clone(),
                        rollback: format!("EXACT_PRE_STATE:{error}"),
                        plan,
                    })
                }
            }
        }
        Err(error) => {
            if failure == SyntheticFailurePoint::RollbackCollision {
                return Err("RECOVERY_REQUIRED".to_owned());
            }
            restore_snapshot(root, &snapshot, &authorized_paths)?;
            Ok(SyntheticTransactionResult {
                status: "ROLLED_BACK".to_owned(),
                direction: plan.direction.clone(),
                current_release: current.tag.clone(),
                selected_release: selected_release.tag.clone(),
                rollback: format!("EXACT_PRE_STATE:{error}"),
                plan,
            })
        }
    }
}

fn apply_staged(
    root: &Path,
    staging: &Path,
    package: &ArchivePackage,
    plan: &VersionTransitionPlan,
    failure: SyntheticFailurePoint,
) -> Result<(), String> {
    for (relative, bytes) in &package.files {
        let staged = safe_join(staging, relative)?;
        if let Some(parent) = staged.parent() {
            fs::create_dir_all(parent).map_err(|_| "STAGE_WRITE_FAILED".to_owned())?;
        }
        fs::write(staged, bytes).map_err(|_| "STAGE_WRITE_FAILED".to_owned())?;
    }
    let mut applied = 0;
    for operation in &plan.operations {
        let destination = safe_join(root, &operation.relative_path)?;
        match operation.action.as_str() {
            "REMOVE" => {
                fs::remove_file(&destination).map_err(|_| "APPLY_FAILED".to_owned())?;
                if failure == SyntheticFailurePoint::AfterOldRemoval {
                    return Err("FAILURE_AFTER_OLD_REMOVAL".to_owned());
                }
            }
            "CREATE" | "REPLACE" => {
                if operation.action == "REPLACE" {
                    fs::remove_file(&destination).map_err(|_| "APPLY_FAILED".to_owned())?;
                    if failure == SyntheticFailurePoint::AfterOldRemoval {
                        return Err("FAILURE_AFTER_OLD_REMOVAL".to_owned());
                    }
                }
                let staged = safe_join(staging, &operation.relative_path)?;
                let bytes = fs::read(staged).map_err(|_| "STAGE_READ_FAILED".to_owned())?;
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent).map_err(|_| "APPLY_FAILED".to_owned())?;
                }
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&destination)
                    .map_err(|_| "APPLY_COLLISION".to_owned())?;
                file.write_all(&bytes)
                    .map_err(|_| "APPLY_FAILED".to_owned())?;
                file.sync_all().map_err(|_| "APPLY_FAILED".to_owned())?;
                if failure == SyntheticFailurePoint::AfterNewPublication {
                    return Err("FAILURE_AFTER_NEW_PUBLICATION".to_owned());
                }
            }
            _ => return Err("PLAN_ACTION_INVALID".to_owned()),
        }
        applied += 1;
        if failure == SyntheticFailurePoint::MidApply && applied >= 1 {
            return Err("FAILURE_MID_APPLY".to_owned());
        }
        if failure == SyntheticFailurePoint::RollbackCollision && applied >= 1 {
            return Err("FAILURE_ROLLBACK_COLLISION".to_owned());
        }
    }
    Ok(())
}

fn snapshot_tree(root: &Path) -> Result<TreeSnapshot, String> {
    let mut files = BTreeMap::new();
    let mut directories = BTreeSet::new();
    snapshot_directory(root, root, &mut files, &mut directories)?;
    Ok(TreeSnapshot { files, directories })
}

fn snapshot_directory(
    root: &Path,
    directory: &Path,
    files: &mut BTreeMap<String, Vec<u8>>,
    directories: &mut BTreeSet<String>,
) -> Result<(), String> {
    for entry in fs::read_dir(directory).map_err(|_| "SNAPSHOT_FAILED".to_owned())? {
        let entry = entry.map_err(|_| "SNAPSHOT_FAILED".to_owned())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|_| "SNAPSHOT_FAILED".to_owned())?;
        if is_reparse(&metadata) {
            return Err("SNAPSHOT_REPARSE".to_owned());
        }
        let relative = path
            .strip_prefix(root)
            .map_err(|_| "SNAPSHOT_FAILED".to_owned())?
            .to_string_lossy()
            .replace('\\', "/");
        if metadata.is_dir() {
            directories.insert(relative.clone());
            snapshot_directory(root, &path, files, directories)?;
        } else if metadata.is_file() {
            files.insert(
                relative,
                fs::read(&path).map_err(|_| "SNAPSHOT_FAILED".to_owned())?,
            );
        } else {
            return Err("SNAPSHOT_UNKNOWN_ENTRY".to_owned());
        }
    }
    Ok(())
}

fn restore_snapshot(
    root: &Path,
    snapshot: &TreeSnapshot,
    authorized_paths: &HashSet<String>,
) -> Result<(), String> {
    let current = snapshot_tree(root)?;
    for path in current.files.keys() {
        if !snapshot.files.contains_key(path) {
            if !authorized_paths.contains(path) {
                return Err("ROLLBACK_COLLISION".to_owned());
            }
            fs::remove_file(safe_join(root, path)?).map_err(|_| "ROLLBACK_COLLISION".to_owned())?;
        }
    }
    for path in current.directories.iter().rev() {
        if !snapshot.directories.contains(path) {
            let is_authorized_parent = authorized_paths.iter().any(|authorized| {
                authorized
                    .strip_prefix(path)
                    .is_some_and(|suffix| suffix.starts_with('/'))
            });
            if !is_authorized_parent {
                return Err("ROLLBACK_COLLISION".to_owned());
            }
            fs::remove_dir(safe_join(root, path)?).map_err(|_| "ROLLBACK_COLLISION".to_owned())?;
        }
    }
    for path in &snapshot.directories {
        fs::create_dir_all(safe_join(root, path)?).map_err(|_| "ROLLBACK_COLLISION".to_owned())?;
    }
    for (path, bytes) in &snapshot.files {
        let destination = safe_join(root, path)?;
        match fs::read(&destination) {
            Ok(current) if current == *bytes => {}
            Ok(_) if !authorized_paths.contains(path) => {
                return Err("ROLLBACK_COLLISION".to_owned())
            }
            Ok(_) => fs::write(&destination, bytes).map_err(|_| "ROLLBACK_COLLISION".to_owned())?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(destination)
                    .map_err(|_| "ROLLBACK_COLLISION".to_owned())?;
                file.write_all(bytes)
                    .map_err(|_| "ROLLBACK_COLLISION".to_owned())?;
            }
            Err(_) => return Err("ROLLBACK_COLLISION".to_owned()),
        }
    }
    Ok(())
}

fn verify_post_state(root: &Path, manifest: &ManagedManifest) -> Result<(), String> {
    validate_current_files(root, manifest)
}

fn write_manifest(root: &Path, manifest: &ManagedManifest) -> Result<(), String> {
    let path = managed_manifest_path(root);
    let temp = root.join(format!("{MANAGED_MANIFEST}.pending"));
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_file() && !is_reparse(&metadata) => {}
        Ok(_) => return Err("MANIFEST_PUBLISH_FAILED".to_owned()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err("MANIFEST_PUBLISH_FAILED".to_owned()),
    }
    let bytes = serde_json::to_vec(manifest).map_err(|_| "MANIFEST_SERIALIZE_FAILED".to_owned())?;
    let write_result = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|_| "MANIFEST_WRITE_FAILED".to_owned())?;
        file.write_all(&bytes)
            .and_then(|_| file.flush())
            .and_then(|_| file.sync_all())
            .map_err(|_| "MANIFEST_WRITE_FAILED".to_owned())
    })();
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    fs::rename(temp, path).map_err(|_| "MANIFEST_PUBLISH_FAILED".to_owned())
}

fn fresh_staging_directory() -> Result<PathBuf, String> {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let counter = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("palguard-pm12d-{suffix:x}-{counter:x}"));
    fs::create_dir(&path).map_err(|_| "STAGE_CREATE_FAILED".to_owned())?;
    Ok(path)
}

fn safe_join(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let path = Path::new(relative);
    if path.is_absolute()
        || relative.contains('\0')
        || path
            .components()
            .any(|component| !matches!(component, PathComponent::Normal(_)))
    {
        return Err("UNSAFE_RELATIVE_PATH".to_owned());
    }
    Ok(root.join(path))
}

fn digest_file(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(digest_hex(&hasher.finalize()))
}

fn digest_hex(digest: &[u8]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn is_reparse(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temporary_root(label: &str) -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("palguard-pm12d-{label}-{suffix}"));
        fs::create_dir_all(&root).expect("root");
        root
    }

    fn identity(tag: &str, asset_id: u64) -> PalSchemaAssetEvidence {
        PalSchemaAssetEvidence {
            asset_id,
            name: format!("PalSchema_{tag}.zip"),
            size: 1,
            digest: None,
            download_url: format!(
                "https://github.com/Okaetsu/PalSchema/releases/download/{tag}/PalSchema_{tag}.zip"
            ),
        }
    }

    fn release(id: u64, tag: &str, asset_id: u64) -> PalSchemaReleaseEvidence {
        PalSchemaReleaseEvidence {
            repository: REPOSITORY.to_owned(),
            release_id: id,
            tag: tag.to_owned(),
            required_ue4ss: Some("2281fa31".to_owned()),
            published_at: None,
            draft: false,
            prerelease: false,
            asset: Some(identity(tag, asset_id)),
        }
    }

    fn archive(tag: &str, dll: &[u8], extra: Option<(&str, &[u8])>) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(&mut bytes);
        let options = zip::write::SimpleFileOptions::default();
        writer.add_directory("PalSchema/", options).expect("root");
        writer
            .add_directory("PalSchema/dlls/", options)
            .expect("dll dir");
        writer
            .start_file("PalSchema/dlls/main.dll", options)
            .expect("dll");
        writer.write_all(dll).expect("dll bytes");
        writer
            .start_file("PalSchema/enabled.txt", options)
            .expect("enabled");
        writer.write_all(b"1").expect("enabled bytes");
        writer
            .start_file("PalSchema/LICENSE", options)
            .expect("license");
        writer.write_all(b"license").expect("license bytes");
        writer
            .add_directory("PalSchema/mods/", options)
            .expect("mods");
        if let Some((name, content)) = extra {
            writer.start_file(name, options).expect("extra");
            writer.write_all(content).expect("extra bytes");
        }
        writer.finish().expect("finish");
        let _ = tag;
        bytes.into_inner()
    }

    fn initial_manifest(root: &Path, tag: &str, bytes: &[u8]) -> ManagedManifest {
        let package = inspect_archive(bytes).expect("package");
        let asset = identity(tag, 1);
        let mut manifest = manifest_for_package(&asset, tag, &package.manifest);
        manifest.release_id = 1;
        write_manifest(root, &manifest).expect("marker");
        for entry in &package.manifest.entries {
            if entry.entry_type == "DIRECTORY" {
                fs::create_dir_all(safe_join(root, &entry.relative_path).expect("directory path"))
                    .expect("directory");
            }
        }
        for (relative, content) in package.files {
            let path = safe_join(root, &relative).expect("path");
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("parent");
            }
            fs::write(path, content).expect("content");
        }
        manifest
    }

    #[test]
    fn official_layout_requires_anchors_and_rejects_unsafe_paths() {
        let bytes = archive("0.6.71", b"dll", None);
        let manifest = inspect_palschema_zip(&bytes).expect("official shape");
        assert_eq!(manifest.package_root, "PalSchema");
        assert!(manifest
            .entries
            .iter()
            .any(|entry| entry.relative_path == "PalSchema/dlls/main.dll"));
        assert_eq!(
            validate_archive_path("C:\\escape"),
            Err("ABSOLUTE_ARCHIVE_PATH".into())
        );
        assert_eq!(
            validate_archive_path("PalSchema/../escape"),
            Err("TRAVERSAL_ARCHIVE_PATH".into())
        );
    }

    #[test]
    fn official_ue4ss_entry_size_is_within_the_bounded_archive_limit() {
        let mut bytes = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(&mut bytes);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        writer
            .start_file("ue4ss/UE4SS.dll", options)
            .expect("UE4SS entry");
        writer
            .write_all(&vec![0xA5; 20_079_104])
            .expect("UE4SS bytes");
        writer.finish().expect("archive finish");

        let entries =
            inspect_bounded_archive_entries(&bytes.into_inner()).expect("bounded archive");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].relative_path, "ue4ss/UE4SS.dll");
        assert_eq!(entries[0].uncompressed_size, 20_079_104);
    }

    #[test]
    fn archive_entry_over_32_mib_is_rejected_before_other_expansion_checks() {
        let mut bytes = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(&mut bytes);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer
            .start_file("ue4ss/oversized.dll", options)
            .expect("oversized entry");
        writer
            .write_all(&vec![0_u8; (MAX_ENTRY_FILE_BYTES + 1) as usize])
            .expect("oversized bytes");
        writer.finish().expect("archive finish");

        assert_eq!(
            inspect_bounded_archive_entries(&bytes.into_inner()).unwrap_err(),
            "ENTRY_SIZE_LIMIT"
        );
    }

    #[test]
    fn exact_release_and_asset_binding_rejects_unknown_or_dev_assets() {
        let releases = vec![release(10, "0.6.71", 99)];
        assert_eq!(
            resolve_exact_asset(&releases, 11, 99).unwrap_err(),
            "UNKNOWN_RELEASE_ID"
        );
        assert_eq!(
            resolve_exact_asset(&releases, 10, 100).unwrap_err(),
            "UNKNOWN_ASSET_ID"
        );
        let mut dev = releases[0].clone();
        dev.asset.as_mut().expect("asset").name = "PalSchema_0.6.71_Dev.zip".to_owned();
        assert_eq!(
            resolve_exact_asset(&[dev], 10, 99).unwrap_err(),
            "NON_RUNTIME_ASSET"
        );
    }

    #[test]
    fn managed_upgrade_and_downgrade_share_transition_plan_and_preserve_unknown_files() {
        let root = temporary_root("transition");
        let old = archive("0.6.7", b"old", None);
        let current = initial_manifest(&root, "0.6.7", &old);
        let unknown = root.join("PalSchema/mods/user.json");
        fs::write(&unknown, b"user").expect("unknown");
        let new = archive("0.6.71", b"new", None);
        let selected = release(2, "0.6.71", 2);
        let result = run_synthetic_transition(
            &root,
            &current,
            &selected,
            &new,
            SyntheticFailurePoint::None,
        )
        .expect("upgrade");
        assert_eq!(result.status, "COMMITTED");
        assert_eq!(result.direction, "UPGRADE");
        assert_eq!(fs::read(&unknown).expect("unknown remains"), b"user");
        let next: ManagedManifest =
            read_managed_manifest(&managed_manifest_path(&root)).expect("next marker");
        let downgraded = run_synthetic_transition(
            &root,
            &next,
            &release(1, "0.6.7", 1),
            &old,
            SyntheticFailurePoint::None,
        )
        .expect("downgrade");
        assert_eq!(downgraded.status, "COMMITTED");
        assert_eq!(downgraded.direction, "DOWNGRADE");
        assert_eq!(
            fs::read(root.join("PalSchema/dlls/main.dll")).expect("old dll"),
            b"old"
        );
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn synthetic_failures_rollback_exact_pre_state_and_external_is_blocked() {
        let root = temporary_root("rollback");
        let old = archive("0.6.7", b"old", None);
        let current = initial_manifest(&root, "0.6.7", &old);
        let selected = release(2, "0.6.71", 2);
        let result = run_synthetic_transition(
            &root,
            &current,
            &selected,
            &archive("0.6.71", b"new", None),
            SyntheticFailurePoint::MidApply,
        )
        .expect("rollback result");
        assert_eq!(result.status, "ROLLED_BACK");
        assert_eq!(
            fs::read(root.join("PalSchema/dlls/main.dll")).expect("old dll"),
            b"old"
        );
        let current_after_apply =
            read_managed_manifest(&managed_manifest_path(&root)).expect("old marker");
        let commit_failure = run_synthetic_transition(
            &root,
            &current_after_apply,
            &selected,
            &archive("0.6.71", b"new", None),
            SyntheticFailurePoint::BeforeCommit,
        )
        .expect("commit rollback result");
        assert_eq!(commit_failure.status, "ROLLED_BACK");
        assert_eq!(
            read_managed_manifest(&managed_manifest_path(&root))
                .expect("restored marker")
                .tag,
            "0.6.7"
        );
        fs::remove_file(managed_manifest_path(&root)).expect("remove marker");
        assert_eq!(
            classify_management_source(&root),
            ManagementSource::ExternalOrUnknown
        );
        assert!(build_transition_plan(
            &root,
            &current,
            &selected,
            &inspect_palschema_zip(&archive("0.6.71", b"new", None)).expect("manifest")
        )
        .is_err());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn target_marker_alone_never_grants_management_authority() {
        let root = temporary_root("marker-only");
        let package_bytes = archive("0.6.71", b"dll", None);
        let manifest = initial_manifest(&root, "0.6.71", &package_bytes);
        assert_eq!(
            classify_management_source(&root),
            ManagementSource::ExternalOrUnknown
        );
        assert!(read_managed_manifest(&managed_manifest_path(&root)).is_ok());
        assert_eq!(manifest.tag, "0.6.71");
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn package_ownership_excludes_mods_and_config_content() {
        let package_bytes = archive(
            "0.6.71",
            b"dll",
            Some(("PalSchema/mods/user.json", b"user")),
        );
        let package = inspect_archive(&package_bytes).expect("package");
        let owned = package_owned_files(&package.manifest).expect("owned files");
        assert_eq!(owned.len(), 3);
        assert!(!owned
            .iter()
            .any(|file| file.relative_path == "PalSchema/mods/user.json"));
        assert!(owned
            .iter()
            .any(|file| file.relative_path == "PalSchema/dlls/main.dll"));
    }

    #[test]
    fn exact_match_rejects_missing_asset_digest_and_blocks_ambiguity() {
        let package_bytes = archive("0.6.71", b"dll", None);
        let package = inspect_archive(&package_bytes).expect("package");
        let mut first = release(10, "0.6.71", 99);
        first.asset.as_mut().expect("asset").digest = Some(format!(
            "sha256:{}",
            digest_hex(&Sha256::digest(&package_bytes))
        ));
        let expected = package_owned_files(&package.manifest).expect("owned");
        let candidate = PalSchemaReleasePackage {
            release: first.clone(),
            package: package.manifest.clone(),
            archive_sha256: digest_hex(&Sha256::digest(&package_bytes)),
        };
        assert_eq!(
            match_exact_release(&expected, &[candidate.clone()])
                .expect("exact match")
                .0
                .tag,
            "0.6.71"
        );
        assert_eq!(
            match_exact_release(&expected, &[candidate.clone(), candidate]),
            Err(AdoptionAssessmentStatus::AmbiguousReleaseMatch)
        );
        let mut no_digest = first;
        no_digest.asset.as_mut().expect("asset").digest = None;
        assert_eq!(
            match_exact_release(
                &expected,
                &[PalSchemaReleasePackage {
                    release: no_digest,
                    package: package.manifest,
                    archive_sha256: digest_hex(&Sha256::digest(&package_bytes)),
                }]
            ),
            Err(AdoptionAssessmentStatus::NoExactReleaseMatch)
        );
    }

    #[cfg(windows)]
    #[test]
    fn adoption_gates_runtime_states_and_reports_only_genuine_collisions() {
        let root = temporary_root("adoption-gates");
        let bytes = archive("0.6.71", b"dll", None);
        materialize_synthetic_install(&root, &bytes);
        let package = inspect_archive(&bytes).expect("package");
        let mut selected = release(2, "0.6.71", 2);
        selected.asset.as_mut().expect("asset").digest =
            Some(format!("sha256:{}", digest_hex(&Sha256::digest(&bytes))));
        let candidate = PalSchemaReleasePackage {
            release: selected,
            package: package.manifest,
            archive_sha256: digest_hex(&Sha256::digest(&bytes)),
        };
        let stopped = assess_palschema_adoption_bound_with_runtime(
            &root,
            None,
            std::slice::from_ref(&candidate),
            false,
            RuntimeSafetyState::Stopped,
            None,
        );
        assert_eq!(
            stopped.status,
            AdoptionAssessmentStatus::AdoptableExactMatch
        );
        assert_eq!(stopped.runtime_state, "STOPPED");
        assert!(!stopped.blockers.iter().any(|b| b == "RUNTIME_RUNNING"));

        let workshop = assess_palschema_adoption_bound_with_runtime(
            &root,
            None,
            std::slice::from_ref(&candidate),
            true,
            RuntimeSafetyState::Stopped,
            None,
        );
        assert_eq!(workshop.status, AdoptionAssessmentStatus::WorkshopManaged);
        assert!(workshop
            .blockers
            .iter()
            .any(|b| b == "ADOPTION_BLOCKED_STEAM_WORKSHOP"));

        let running = assess_palschema_adoption_bound_with_runtime(
            &root,
            None,
            std::slice::from_ref(&candidate),
            false,
            RuntimeSafetyState::Running,
            None,
        );
        assert_eq!(running.status, AdoptionAssessmentStatus::UnsafeTarget);
        assert_eq!(running.runtime_state, "RUNTIME_RUNNING");
        assert!(running.blockers.iter().any(|b| b == "RUNTIME_RUNNING"));

        let unknown = assess_palschema_adoption_bound_with_runtime(
            &root,
            None,
            std::slice::from_ref(&candidate),
            false,
            RuntimeSafetyState::Unknown,
            None,
        );
        assert_eq!(unknown.status, AdoptionAssessmentStatus::UnsafeTarget);
        assert_eq!(unknown.runtime_state, "UNKNOWN");
        assert!(unknown
            .blockers
            .iter()
            .any(|b| b == "RUNTIME_STATE_UNKNOWN"));

        let palschema = root.join("Pal/Binaries/Win64/ue4ss/Mods/PalSchema");
        fs::write(palschema.join("third-party.bin"), b"external").expect("extra file");
        let collision = assess_palschema_adoption_bound_with_runtime(
            &root,
            None,
            std::slice::from_ref(&candidate),
            false,
            RuntimeSafetyState::Stopped,
            None,
        );
        assert!(collision
            .blockers
            .iter()
            .any(|b| b == "UNKNOWN_PACKAGE_NAMESPACE_COLLISION"));
        assert_eq!(
            collision.unknown_blocking_files,
            vec!["PalSchema/third-party.bin".to_owned()]
        );

        fs::write(palschema.join("dlls/main.dll"), b"not-release").expect("drift file");
        let no_match = assess_palschema_adoption_bound_with_runtime(
            &root,
            None,
            std::slice::from_ref(&candidate),
            false,
            RuntimeSafetyState::Stopped,
            None,
        );
        assert_eq!(
            no_match.status,
            AdoptionAssessmentStatus::NoExactReleaseMatch
        );
        assert!(!no_match
            .blockers
            .iter()
            .any(|b| b == "UNKNOWN_PACKAGE_NAMESPACE_COLLISION"));
        assert!(no_match.unknown_blocking_files.is_empty());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[cfg(windows)]
    #[test]
    fn pm12f_readiness_requires_exact_required_and_installed_ue4ss_identity() {
        let root = temporary_root("pm12f-readiness");
        let bytes = archive("0.6.71", b"dll", None);
        materialize_synthetic_install(&root, &bytes);
        let package = inspect_archive(&bytes).expect("package");
        let mut selected = release(2, "0.6.71", 2);
        selected.asset.as_mut().expect("asset").digest =
            Some(format!("sha256:{}", digest_hex(&Sha256::digest(&bytes))));
        let candidate = PalSchemaReleasePackage {
            release: selected,
            package: package.manifest,
            archive_sha256: digest_hex(&Sha256::digest(&bytes)),
        };
        let root_identity = verified_directory_identity(&root).expect("root identity");
        let evidence =
            |state: &str, version: Option<&str>| prerequisite::InstalledVersionEvidence {
                state: state.to_owned(),
                version: version.map(str::to_owned),
                evidence: vec!["fresh bounded UE4SS evidence".to_owned()],
            };
        let ready = assess_palschema_adoption_bound_with_runtime_and_ue4ss(
            &root,
            None,
            std::slice::from_ref(&candidate),
            false,
            RuntimeSafetyState::Stopped,
            Some(&root_identity),
            evidence("VERSION_KNOWN", Some("2281fa31")),
        );
        assert_eq!(ready.ue4ss_prerequisite, "UE4SS_PREREQUISITE_MATCH");
        assert_eq!(
            ready.adoption_readiness,
            "PALSCHEMA_ADOPTION_PREREQUISITES_READY"
        );
        assert_eq!(ready.required_ue4ss.as_deref(), Some("2281fa31"));
        assert_eq!(ready.installed_ue4ss.version.as_deref(), Some("2281fa31"));

        for (state, version, expected) in [
            (
                "VERSION_KNOWN",
                Some("deadbeef"),
                "UE4SS_PREREQUISITE_MISMATCH",
            ),
            (
                "DETECTED_VERSION_UNKNOWN",
                None,
                "UE4SS_PREREQUISITE_UNKNOWN",
            ),
            ("NOT_DETECTED", None, "UE4SS_NOT_DETECTED"),
        ] {
            let blocked = assess_palschema_adoption_bound_with_runtime_and_ue4ss(
                &root,
                None,
                std::slice::from_ref(&candidate),
                false,
                RuntimeSafetyState::Stopped,
                Some(&root_identity),
                evidence(state, version),
            );
            assert_eq!(blocked.ue4ss_prerequisite, expected);
            assert_eq!(blocked.adoption_readiness, "PALSCHEMA_ADOPTION_BLOCKED");
            assert_eq!(blocked.status, AdoptionAssessmentStatus::UnsafeTarget);
        }
        let mut unknown_requirement = candidate.clone();
        unknown_requirement.release.required_ue4ss = None;
        let blocked = assess_palschema_adoption_bound_with_runtime_and_ue4ss(
            &root,
            None,
            std::slice::from_ref(&unknown_requirement),
            false,
            RuntimeSafetyState::Stopped,
            Some(&root_identity),
            evidence("VERSION_KNOWN", Some("2281fa31")),
        );
        assert_eq!(blocked.ue4ss_prerequisite, "UE4SS_PREREQUISITE_UNKNOWN");
        assert!(blocked
            .blockers
            .contains(&"PALSCHEMA_REQUIRED_UE4SS_UNKNOWN".to_owned()));
        assert_eq!(blocked.status, AdoptionAssessmentStatus::UnsafeTarget);

        let no_release = assess_palschema_adoption_bound_with_runtime_and_ue4ss(
            &root,
            None,
            &[],
            false,
            RuntimeSafetyState::Stopped,
            Some(&root_identity),
            evidence("VERSION_KNOWN", Some("2281fa31")),
        );
        assert!(no_release
            .blockers
            .contains(&"PALSCHEMA_EXACT_OFFICIAL_RELEASE_UNKNOWN".to_owned()));
        assert_eq!(no_release.adoption_readiness, "PALSCHEMA_ADOPTION_BLOCKED");
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[cfg(windows)]
    fn materialize_synthetic_install(root: &Path, package_bytes: &[u8]) {
        let package = inspect_archive(package_bytes).expect("package");
        let package_root = root.join("Pal/Binaries/Win64/ue4ss/Mods");
        for entry in &package.manifest.entries {
            let path = safe_join(&package_root, &entry.relative_path).expect("entry path");
            if entry.entry_type == "DIRECTORY" {
                fs::create_dir_all(path).expect("directory");
            }
        }
        for (relative, bytes) in package.files {
            let path = safe_join(&package_root, &relative).expect("file path");
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("parent");
            }
            fs::write(path, bytes).expect("file");
        }
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_adoption_backs_up_and_publishes_trusted_provenance_without_target_mutation() {
        let root = temporary_root("adoption");
        let app_data = temporary_root("adoption-app-data");
        let bytes = archive(
            "0.6.71",
            b"dll",
            Some(("PalSchema/mods/user.json", b"user")),
        );
        materialize_synthetic_install(&root, &bytes);
        let palschema = root.join("Pal/Binaries/Win64/ue4ss/Mods/PalSchema");
        fs::write(palschema.join("config.json"), b"{\"user\":true}").expect("config");
        let before = list_installed_palschema_files(&palschema)
            .expect("before")
            .0;
        let package = inspect_archive(&bytes).expect("package");
        let mut selected = release(2, "0.6.71", 2);
        selected.asset.as_mut().expect("asset").digest =
            Some(format!("sha256:{}", digest_hex(&Sha256::digest(&bytes))));
        let candidate = PalSchemaReleasePackage {
            release: selected,
            package: package.manifest,
            archive_sha256: digest_hex(&Sha256::digest(&bytes)),
        };
        let root_identity = verified_directory_identity(&root).expect("root identity");
        let bound_plan = assess_palschema_adoption_bound(
            &root,
            None,
            std::slice::from_ref(&candidate),
            false,
            false,
            Some(&root_identity),
        );
        assert_eq!(
            bound_plan.status,
            AdoptionAssessmentStatus::AdoptableExactMatch
        );
        let mut mismatched_root_identity = root_identity.clone();
        mismatched_root_identity.push('x');
        let mismatched_plan = assess_palschema_adoption_bound(
            &root,
            None,
            std::slice::from_ref(&candidate),
            false,
            false,
            Some(&mismatched_root_identity),
        );
        assert_eq!(
            mismatched_plan.status,
            AdoptionAssessmentStatus::UnsafeTarget
        );
        assert!(mismatched_plan
            .blockers
            .contains(&"ROOT_OR_PALSCHEMA_IDENTITY_UNVERIFIED".to_owned()));
        let plan = run_synthetic_adoption(
            &root,
            &app_data,
            &candidate,
            &bytes,
            SyntheticAdoptionFailurePoint::None,
        )
        .expect("adoption");
        assert_eq!(plan.status, AdoptionAssessmentStatus::AdoptableExactMatch);
        assert_eq!(
            classify_management_source_with_provenance(&root, &app_data),
            ManagementSource::PalGuardManaged
        );
        assert_eq!(
            before,
            list_installed_palschema_files(&palschema).expect("after").0
        );
        assert_eq!(
            fs::read(palschema.join("config.json")).expect("config"),
            b"{\"user\":true}"
        );
        let backup = adoption_backup_directory(&app_data, &plan.operation_id).expect("backup path");
        assert!(backup.join("PalSchema/dlls/main.dll").is_file());
        assert!(!managed_manifest_path(&palschema).exists());
        let record_path = adoption_record_path(&app_data);
        let record_bytes = fs::read(&record_path).expect("record");
        let mut forged_record: PalSchemaAdoptionRecord =
            serde_json::from_slice(&record_bytes).expect("record json");
        forged_record.palschema_root_identity.push('x');
        fs::write(
            &record_path,
            serde_json::to_vec(&forged_record).expect("forged record"),
        )
        .expect("write forged record");
        assert_eq!(
            classify_management_source_with_provenance(&root, &app_data),
            ManagementSource::ManagedStateInvalid
        );
        fs::write(&record_path, record_bytes).expect("restore record");
        assert_eq!(
            classify_management_source_with_provenance(&root, &app_data),
            ManagementSource::PalGuardManaged
        );
        fs::write(palschema.join("dlls/main.dll"), b"drifted").expect("drift target");
        assert_eq!(
            classify_management_source_with_provenance(&root, &app_data),
            ManagementSource::ManagedStateInvalid
        );
        fs::write(palschema.join("dlls/main.dll"), b"dll").expect("restore target");
        fs::write(backup.join("PalSchema/dlls/main.dll"), b"tampered").expect("tamper backup");
        assert_eq!(
            classify_management_source_with_provenance(&root, &app_data),
            ManagementSource::ManagedStateInvalid
        );
        fs::remove_dir_all(root).expect("cleanup root");
        fs::remove_dir_all(app_data).expect("cleanup app data");
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_adoption_publication_failure_grants_no_authority_and_keeps_target_unchanged() {
        let root = temporary_root("adoption-failure");
        let app_data = temporary_root("adoption-failure-app-data");
        let bytes = archive("0.6.71", b"dll", None);
        materialize_synthetic_install(&root, &bytes);
        let package = inspect_archive(&bytes).expect("package");
        let mut selected = release(2, "0.6.71", 2);
        selected.asset.as_mut().expect("asset").digest =
            Some(format!("sha256:{}", digest_hex(&Sha256::digest(&bytes))));
        let candidate = PalSchemaReleasePackage {
            release: selected,
            package: package.manifest,
            archive_sha256: digest_hex(&Sha256::digest(&bytes)),
        };
        let result = run_synthetic_adoption(
            &root,
            &app_data,
            &candidate,
            &bytes,
            SyntheticAdoptionFailurePoint::PublicationFailure,
        );
        assert_eq!(result.unwrap_err(), "ADOPTION_RECORD_WRITE_FAILED");
        assert_eq!(
            classify_management_source_with_provenance(&root, &app_data),
            ManagementSource::ExternalOrUnknown
        );
        assert!(!adoption_record_path(&app_data).exists());
        fs::remove_dir_all(root).expect("cleanup root");
        fs::remove_dir_all(app_data).expect("cleanup app data");
    }
}
