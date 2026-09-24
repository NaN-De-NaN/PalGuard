//! PM-14: bounded, operation-specific batch installation of external Manual PAKs.
//!
//! This module deliberately does not generalize the existing PM-12A or PM-13
//! journals.  Sources are read through verified handles, destinations are
//! derived from the source leaf, and every file created by this operation is
//! bound to an identity recorded in this module's durable journal.

use crate::manual_pak_write::{process_blocker, transaction_state_directory, ManualPakWriteState};
use crate::transaction;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
#[cfg(not(windows))]
use std::fs::OpenOptions;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Runtime, State};

const NAMESPACE: &str = "manual-pak-batch-install-v1";
const JOURNAL_NAME: &str = "journal.jsonl";
const VERSION: &str = "palguard.manual-pak-batch-install.v1";
const MAX_TARGETS: usize = 64;
const MAX_JOURNAL_BYTES: u64 = 4 * 1024 * 1024;
static COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareManualPakBatchInstallRequest {
    pub candidate_root: String,
    pub source_paths: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteManualPakBatchInstallRequest {
    pub operation_id: String,
    pub approved: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualPakBatchInstallTarget {
    pub source_ref: String,
    pub destination_ref: String,
    pub source_identity: String,
    pub source_size: u64,
    pub source_sha256: String,
    pub staging_identity: Option<String>,
    pub published_identity: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualPakBatchInstallResponse {
    pub status: String,
    pub action_kind: String,
    pub operation_id: Option<String>,
    pub root_identity: Option<String>,
    pub paks_identity: Option<String>,
    pub selected_count: usize,
    pub backup_verified_count: usize,
    pub published_count: usize,
    pub targets: Vec<ManualPakBatchInstallTarget>,
    pub approval_required: bool,
    pub approval_digest: Option<String>,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingManualPakBatchInstall {
    pub operation_id: String,
    pub state_directory: PathBuf,
    pub recovery: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct InstallRecord {
    version: String,
    operation_id: String,
    candidate_root: String,
    root_identity: String,
    paks_identity: String,
    state_identity: String,
    ancestor_identities: Vec<String>,
    targets: Vec<InstallTarget>,
    phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct InstallTarget {
    source_ref: String,
    destination_ref: String,
    source_identity: String,
    source_size: u64,
    source_sha256: String,
    staging_name: String,
    staging_identity: Option<String>,
    published_identity: Option<String>,
    backup_identity: Option<String>,
    backup_sha256: Option<String>,
    applied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FreshSource {
    identity: String,
    size: u64,
    sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FreshBatch {
    root_identity: String,
    paks_identity: String,
    ancestor_identities: Vec<String>,
    sources: Vec<FreshSource>,
}

fn valid_text(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && !value.contains('\0')
}

fn valid_operation_id(value: &str) -> bool {
    valid_text(value, 96)
        && value.starts_with("pm14-batch-install-")
        && value["pm14-batch-install-".len()..]
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|c| c.is_ascii_hexdigit())
}

fn digest_hex(value: &[u8; 32]) -> String {
    value.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn next_operation_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm14-batch-install-{timestamp:x}-{counter:x}")
}

fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        return metadata.file_attributes() & 0x400 != 0;
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

fn valid_absolute_locator(value: &str, require_pak_leaf: bool) -> bool {
    if !valid_text(value, 32_768) {
        return false;
    }
    let bytes = value.as_bytes();
    if bytes.len() < 3
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1] != b':'
        || !matches!(bytes[2], b'\\' | b'/')
        || value[3..].contains(':')
    {
        return false;
    }
    let tail = &value[3..];
    if tail.is_empty() || tail.ends_with(['\\', '/']) {
        return !require_pak_leaf;
    }
    if tail.split(['\\', '/']).any(|part| {
        part.is_empty()
            || part == "."
            || part == ".."
            || part
                .chars()
                .any(|c| matches!(c, '*' | '?' | '"' | '<' | '>' | '|'))
    }) {
        return false;
    }
    if require_pak_leaf {
        let leaf = tail.rsplit(['\\', '/']).next().unwrap_or_default();
        valid_pak_leaf(leaf)
    } else {
        true
    }
}

fn valid_pak_leaf(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !name.is_empty()
        && name.len() <= 240
        && !name.contains(['\\', '/', ':'])
        && lower.ends_with(".pak")
        && !lower.ends_with(".pak.disabled")
        && !name.eq_ignore_ascii_case("Pal-Windows.pak")
}

fn source_leaf(path: &Path) -> Result<String, String> {
    let leaf = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "SOURCE_LOCATOR_UNSUPPORTED".to_string())?;
    if !valid_pak_leaf(leaf) {
        if leaf.eq_ignore_ascii_case("Pal-Windows.pak") {
            return Err("PROTECTED_SOURCE".into());
        }
        return Err("SOURCE_MUST_BE_SINGLE_PAK".into());
    }
    Ok(leaf.to_owned())
}

fn destination_ref(name: &str) -> String {
    format!(r"Pal\Content\Paks\{name}")
}

fn normalized_source_locator(value: &str) -> String {
    value.replace('/', "\\").to_ascii_lowercase()
}

fn source_is_inside_root(source: &str, root: &str) -> bool {
    let source = normalized_source_locator(source);
    let root = normalized_source_locator(root)
        .trim_end_matches('\\')
        .to_owned();
    source == root || source.starts_with(&(root + "\\"))
}

fn staging_name(name: &str, operation_id: &str) -> String {
    format!(".{name}.palguard-{operation_id}.staging")
}

fn namespace_path(state: &Path) -> Result<PathBuf, String> {
    let path = state.join(NAMESPACE);
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(path),
        Ok(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&path).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
            Ok(path)
        }
        Err(_) => Err("TRANSACTION_STATE_UNSAFE".into()),
    }
}

fn existing_namespace_path(state: &Path) -> Result<Option<PathBuf>, String> {
    let path = state.join(NAMESPACE);
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_dir() && !metadata_is_reparse(&metadata) => Ok(Some(path)),
        Ok(_) => Err("PROVENANCE_DISCOVERY_BLOCKED".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("PROVENANCE_DISCOVERY_BLOCKED".into()),
    }
}

fn operation_path(namespace: &Path, operation_id: &str) -> Result<PathBuf, String> {
    if !valid_operation_id(operation_id) {
        return Err("INVALID_OPERATION_ID".into());
    }
    Ok(namespace.join(operation_id))
}

fn create_operation_path(namespace: &Path, operation_id: &str) -> Result<PathBuf, String> {
    let path = operation_path(namespace, operation_id)?;
    if fs::symlink_metadata(&path).is_ok() {
        return Err("TRANSACTION_ALREADY_EXISTS".into());
    }
    fs::create_dir(&path).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
    let metadata = fs::symlink_metadata(&path).map_err(|_| "TRANSACTION_STATE_UNSAFE")?;
    if !metadata.is_dir() || metadata_is_reparse(&metadata) {
        return Err("TRANSACTION_STATE_UNSAFE".into());
    }
    Ok(path)
}

#[cfg(not(windows))]
fn journal_path(directory: &Path) -> PathBuf {
    directory.join(JOURNAL_NAME)
}

fn append_record(directory: &Path, record: &InstallRecord, create: bool) -> Result<(), String> {
    if !valid_record(record) {
        return Err("JOURNAL_WRITE_FAILED".into());
    }
    let bytes = serde_json::to_vec(record).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    #[cfg(windows)]
    let mut file = {
        let (parent, _) = transaction::open_verified_directory(directory)?;
        let mut file = transaction::open_relative_regular(&parent, JOURNAL_NAME, true, create)
            .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
        if !create {
            file.seek(SeekFrom::End(0))
                .map_err(|_| "JOURNAL_WRITE_FAILED")?;
        }
        file
    };
    #[cfg(not(windows))]
    let mut file = {
        let mut options = OpenOptions::new();
        options.write(true).append(true);
        if create {
            options.create_new(true);
        }
        options
            .open(journal_path(directory))
            .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?
    };
    let current = file.metadata().map_err(|_| "JOURNAL_WRITE_FAILED")?.len();
    if current + bytes.len() as u64 + 1 > MAX_JOURNAL_BYTES {
        return Err("JOURNAL_LIMIT".into());
    }
    file.write_all(&bytes)
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.sync_all())
        .map_err(|_| "JOURNAL_WRITE_FAILED".into())
}

fn read_history(directory: &Path) -> Result<Vec<InstallRecord>, String> {
    #[cfg(windows)]
    let mut file = {
        let (parent, _) = transaction::open_verified_directory(directory)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
        transaction::open_relative_regular(&parent, JOURNAL_NAME, false, false)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?
    };
    #[cfg(not(windows))]
    let mut file = File::open(journal_path(directory)).map_err(|_| "RECOVERY_REQUIRED")?;
    let metadata = file.metadata().map_err(|_| "RECOVERY_REQUIRED")?;
    if !metadata.is_file() || metadata_is_reparse(&metadata) || metadata.len() > MAX_JOURNAL_BYTES {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| "RECOVERY_REQUIRED")?;
    let mut records = Vec::new();
    for line in bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
    {
        let record: InstallRecord =
            serde_json::from_slice(line).map_err(|_| "RECOVERY_REQUIRED")?;
        if !valid_record(&record) {
            return Err("RECOVERY_REQUIRED".into());
        }
        records.push(record);
    }
    if records.is_empty() {
        return Err("RECOVERY_REQUIRED".into());
    }
    let first = records
        .first()
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    if first.phase != "prepared"
        || records.iter().any(|record| !immutable_match(first, record))
        || records
            .windows(2)
            .any(|pair| !history_transition(&pair[0], &pair[1]))
    {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(records)
}

fn valid_record(record: &InstallRecord) -> bool {
    let mut sources = HashSet::new();
    let mut destinations = HashSet::new();
    record.version == VERSION
        && valid_operation_id(&record.operation_id)
        && valid_absolute_locator(&record.candidate_root, false)
        && transaction::identity_from_string(&record.root_identity).is_ok()
        && transaction::identity_from_string(&record.paks_identity).is_ok()
        && transaction::identity_from_string(&record.state_identity).is_ok()
        && record.ancestor_identities.len() > 0
        && record.ancestor_identities.len() <= 64
        && record.targets.len() >= 2
        && record.targets.len() <= MAX_TARGETS
        && record.targets.iter().all(|target| {
            valid_target(target)
                && !source_is_inside_root(&target.source_ref, &record.candidate_root)
                && sources.insert(normalized_source_locator(&target.source_ref))
                && destinations.insert(target.destination_ref.to_ascii_lowercase())
                && target
                    .destination_ref
                    .eq_ignore_ascii_case(&destination_ref(
                        target
                            .source_ref
                            .rsplit(['\\', '/'])
                            .next()
                            .unwrap_or_default(),
                    ))
        })
        && valid_progress(record)
        && valid_phase(&record.phase)
}

fn valid_progress(record: &InstallRecord) -> bool {
    let backups_are_paired = record
        .targets
        .iter()
        .all(|target| target.backup_identity.is_some() == target.backup_sha256.is_some());
    let no_publication = record
        .targets
        .iter()
        .all(|target| target.published_identity.is_none() && !target.applied);
    let backups_verified = backups_are_paired
        && record
            .targets
            .iter()
            .all(|target| target.backup_identity.is_some() && target.backup_sha256.is_some());
    let staging_verified = backups_verified
        && record
            .targets
            .iter()
            .all(|target| target.staging_identity.is_some());
    match record.phase.as_str() {
        "prepared" => {
            no_publication
                && backups_are_paired
                && record.targets.iter().all(|target| {
                    target.backup_identity.is_none()
                        && target.backup_sha256.is_none()
                        && target.staging_identity.is_none()
                })
        }
        "backup-verified" => {
            no_publication
                && backups_verified
                && record
                    .targets
                    .iter()
                    .all(|target| target.staging_identity.is_none())
        }
        "staging-verified" => {
            record
                .targets
                .iter()
                .all(|target| target.published_identity.is_none() && !target.applied)
                && staging_verified
        }
        "committed" => {
            staging_verified
                && record
                    .targets
                    .iter()
                    .all(|target| target.published_identity.is_some() && target.applied)
        }
        "rolled-back" => {
            backups_are_paired
                && record.targets.iter().all(|target| {
                    target.staging_identity.is_none()
                        && target.published_identity.is_none()
                        && !target.applied
                })
        }
        phase if phase.starts_with("publishing-") || phase.starts_with("published-") => {
            let (prefix, index_text) = if let Some(index) = phase.strip_prefix("publishing-") {
                ("publishing", index)
            } else {
                (
                    "published",
                    phase.strip_prefix("published-").unwrap_or_default(),
                )
            };
            let Some(index) = index_text.parse::<usize>().ok() else {
                return false;
            };
            if index >= record.targets.len() || !staging_verified {
                return false;
            }
            let published_count = if prefix == "published" {
                index + 1
            } else {
                index
            };
            record
                .targets
                .iter()
                .enumerate()
                .all(|(target_index, target)| {
                    let should_be_published = target_index < published_count;
                    (target.published_identity.is_some() == should_be_published)
                        && (target.applied == should_be_published)
                })
        }
        _ => false,
    }
}

fn valid_phase(value: &str) -> bool {
    matches!(
        value,
        "prepared" | "backup-verified" | "staging-verified" | "committed" | "rolled-back"
    ) || ["publishing-", "published-"].iter().any(|prefix| {
        value
            .strip_prefix(prefix)
            .is_some_and(|suffix| !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()))
    })
}

fn valid_target(target: &InstallTarget) -> bool {
    valid_absolute_locator(&target.source_ref, true)
        && valid_pak_leaf(
            target
                .source_ref
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or_default(),
        )
        && target.destination_ref.starts_with(r"Pal\Content\Paks\")
        && valid_pak_leaf(
            target
                .destination_ref
                .rsplit_once('\\')
                .map(|(_, v)| v)
                .unwrap_or_default(),
        )
        && target.source_size > 0
        && valid_digest(&target.source_sha256)
        && valid_text(&target.staging_name, 512)
        && target.staging_name.starts_with('.')
        && target.staging_name.contains(
            &target
                .source_ref
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or_default(),
        )
        && !target.staging_name.contains(['\\', '/', ':'])
        && target
            .backup_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && target
            .staging_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && target
            .published_identity
            .as_deref()
            .is_none_or(|value| transaction::identity_from_string(value).is_ok())
        && target.backup_sha256.as_deref().is_none_or(valid_digest)
}

fn immutable_match(first: &InstallRecord, current: &InstallRecord) -> bool {
    first.version == current.version
        && first.operation_id == current.operation_id
        && first.candidate_root == current.candidate_root
        && first.root_identity == current.root_identity
        && first.paks_identity == current.paks_identity
        && first.state_identity == current.state_identity
        && first.ancestor_identities == current.ancestor_identities
        && first
            .targets
            .iter()
            .zip(&current.targets)
            .all(|(left, right)| {
                left.source_ref == right.source_ref
                    && left.destination_ref == right.destination_ref
                    && left.source_identity == right.source_identity
                    && left.source_size == right.source_size
                    && left.source_sha256 == right.source_sha256
                    && left.staging_name == right.staging_name
            })
}

fn history_transition(previous: &InstallRecord, current: &InstallRecord) -> bool {
    if current.phase == "committed" {
        return (previous.phase == "staging-verified" || previous.phase.starts_with("published-"))
            && current
                .targets
                .iter()
                .all(|target| target.published_identity.is_some() && target.applied);
    }
    if current.phase == "rolled-back" {
        return previous.phase != "committed"
            && current.targets.iter().all(|target| {
                !target.applied
                    && target.staging_identity.is_none()
                    && target.published_identity.is_none()
            });
    }
    if let Some(index) = current.phase.strip_prefix("publishing-") {
        return index.parse::<usize>().ok().is_some_and(|index| {
            previous.phase == "staging-verified"
                || previous.phase == format!("published-{}", index.saturating_sub(1))
        });
    }
    if let Some(index) = current.phase.strip_prefix("published-") {
        return index.parse::<usize>().ok().is_some_and(|index| {
            previous.phase == format!("publishing-{index}")
                && current
                    .targets
                    .get(index)
                    .is_some_and(|target| target.published_identity.is_some() && target.applied)
        });
    }
    match (previous.phase.as_str(), current.phase.as_str()) {
        ("prepared", "prepared")
        | ("prepared", "backup-verified")
        | ("backup-verified", "backup-verified")
        | ("backup-verified", "staging-verified")
        | ("staging-verified", "staging-verified") => true,
        _ => false,
    }
}

fn approval_digest(record: &InstallRecord) -> Result<String, String> {
    #[derive(Serialize)]
    struct Approval<'a> {
        version: &'a str,
        operation_id: &'a str,
        candidate_root: &'a str,
        root_identity: &'a str,
        paks_identity: &'a str,
        ancestor_identities: &'a [String],
        targets: Vec<ApprovalTarget<'a>>,
    }
    #[derive(Serialize)]
    struct ApprovalTarget<'a> {
        source_ref: &'a str,
        destination_ref: &'a str,
        source_identity: &'a str,
        source_size: u64,
        source_sha256: &'a str,
    }
    let canonical = serde_json::to_vec(&Approval {
        version: &record.version,
        operation_id: &record.operation_id,
        candidate_root: &record.candidate_root,
        root_identity: &record.root_identity,
        paks_identity: &record.paks_identity,
        ancestor_identities: &record.ancestor_identities,
        targets: record
            .targets
            .iter()
            .map(|target| ApprovalTarget {
                source_ref: &target.source_ref,
                destination_ref: &target.destination_ref,
                source_identity: &target.source_identity,
                source_size: target.source_size,
                source_sha256: &target.source_sha256,
            })
            .collect(),
    })
    .map_err(|_| "APPROVAL_DIGEST_FAILED".to_string())?;
    let mut hasher = Sha256::new();
    hasher.update(canonical);
    Ok(digest_hex(&hasher.finalize().into()))
}

fn target_preview(target: &InstallTarget) -> ManualPakBatchInstallTarget {
    ManualPakBatchInstallTarget {
        source_ref: target.source_ref.clone(),
        destination_ref: target.destination_ref.clone(),
        source_identity: target.source_identity.clone(),
        source_size: target.source_size,
        source_sha256: target.source_sha256.clone(),
        staging_identity: target.staging_identity.clone(),
        published_identity: target.published_identity.clone(),
    }
}

fn response(
    status: &str,
    action_kind: &str,
    operation_id: Option<String>,
    record: Option<&InstallRecord>,
    approval_required: bool,
    approval: Option<String>,
    blockers: Vec<String>,
) -> ManualPakBatchInstallResponse {
    ManualPakBatchInstallResponse {
        status: status.into(),
        action_kind: action_kind.into(),
        operation_id,
        root_identity: record.map(|value| value.root_identity.clone()),
        paks_identity: record.map(|value| value.paks_identity.clone()),
        selected_count: record.map_or(0, |value| value.targets.len()),
        backup_verified_count: record.map_or(0, |value| {
            value
                .targets
                .iter()
                .filter(|target| target.backup_identity.is_some())
                .count()
        }),
        published_count: record.map_or(0, |value| {
            value
                .targets
                .iter()
                .filter(|target| target.published_identity.is_some())
                .count()
        }),
        targets: record.map_or_else(Vec::new, |value| {
            value.targets.iter().map(target_preview).collect()
        }),
        approval_required,
        approval_digest: approval,
        blockers,
    }
}

#[cfg(windows)]
fn fresh_batch(root: &Path, source_paths: &[String]) -> Result<(FreshBatch, Vec<String>), String> {
    if !root.is_absolute() || source_paths.len() < 2 || source_paths.len() > MAX_TARGETS {
        return Err(if source_paths.len() > MAX_TARGETS {
            "BATCH_LIMIT"
        } else {
            "INVALID_SELECTION"
        }
        .into());
    }
    let (root_handle, root_identity) = transaction::open_verified_directory(root)?;
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let (paks_handle, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    let mut ancestors = Vec::new();
    for ancestor in root.ancestors() {
        let (_, identity) =
            transaction::open_verified_directory(ancestor).map_err(|_| "ROOT_ANCESTRY_UNSAFE")?;
        ancestors.push(transaction::identity_string(&identity));
    }
    let mut seen_sources = HashSet::new();
    let mut seen_destinations = HashSet::new();
    let mut sources = Vec::with_capacity(source_paths.len());
    let mut names = Vec::with_capacity(source_paths.len());
    let mut source_parents = Vec::with_capacity(source_paths.len());
    for source_ref in source_paths {
        if !valid_absolute_locator(source_ref, true) {
            return Err("SOURCE_LOCATOR_UNSUPPORTED".into());
        }
        let source = PathBuf::from(source_ref);
        let name = source_leaf(&source)?;
        let destination = destination_ref(&name);
        if !seen_sources.insert(normalized_source_locator(source_ref)) {
            return Err("DUPLICATE_SOURCE".into());
        }
        if !seen_destinations.insert(destination.to_ascii_lowercase()) {
            return Err("DESTINATION_COLLISION_IN_BATCH".into());
        }
        let parent = source
            .parent()
            .ok_or_else(|| "SOURCE_ANCESTRY_UNSAFE".to_string())?;
        source_parents.push(parent.to_path_buf());
    }
    let boundary_paths = std::iter::once(root)
        .chain(std::iter::once(paks_path.as_path()))
        .chain(source_parents.iter().map(PathBuf::as_path))
        .collect::<Vec<_>>();
    let _boundary_lock =
        transaction::lock_directories(&boundary_paths).map_err(|_| "PATH_UNSAFE".to_string())?;
    for source_ref in source_paths {
        let source = PathBuf::from(source_ref);
        let name = source_leaf(&source)?;
        let parent = source
            .parent()
            .ok_or_else(|| "SOURCE_ANCESTRY_UNSAFE".to_string())?;
        for ancestor in parent.ancestors() {
            let (_, identity) = transaction::open_verified_directory(ancestor)
                .map_err(|_| "SOURCE_ANCESTRY_UNSAFE")?;
            if identity == root_identity {
                return Err("SOURCE_INSIDE_TARGET_ROOT".into());
            }
        }
        let (mut file, identity) = transaction::open_verified_regular(&source)?;
        let metadata = file.metadata().map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?;
        if metadata.len() == 0 {
            return Err("SOURCE_EMPTY".into());
        }
        let digest =
            transaction::digest_handle(&mut file).map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?;
        for entry in fs::read_dir(&paks_path).map_err(|_| "PAKS_STATE_UNSAFE")? {
            let entry = entry.map_err(|_| "PAKS_STATE_UNSAFE")?;
            let entry_metadata =
                fs::symlink_metadata(entry.path()).map_err(|_| "PAKS_STATE_UNSAFE")?;
            if metadata_is_reparse(&entry_metadata) {
                return Err("PAKS_REPARSE_CHILD".into());
            }
            let actual = entry.file_name().to_string_lossy().into_owned();
            if actual.eq_ignore_ascii_case(&name)
                || actual.eq_ignore_ascii_case(&format!("{name}.disabled"))
            {
                return Err("DESTINATION_COLLISION".into());
            }
        }
        sources.push(FreshSource {
            identity: transaction::identity_string(&identity),
            size: metadata.len(),
            sha256: digest_hex(&digest),
        });
        names.push(name);
    }
    let _ = (&root_handle, &paks_handle);
    Ok((
        FreshBatch {
            root_identity: transaction::identity_string(&root_identity),
            paks_identity: transaction::identity_string(&paks_identity),
            ancestor_identities: ancestors,
            sources,
        },
        names,
    ))
}

#[cfg(not(windows))]
fn fresh_batch(
    _root: &Path,
    _source_paths: &[String],
) -> Result<(FreshBatch, Vec<String>), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn fresh_matches(record: &InstallRecord) -> Result<(), String> {
    let root = PathBuf::from(&record.candidate_root);
    let (fresh, _) = fresh_batch(
        &root,
        &record
            .targets
            .iter()
            .map(|target| target.source_ref.clone())
            .collect::<Vec<_>>(),
    )
    .map_err(|_| "TARGET_CHANGED_SINCE_PREVIEW".to_string())?;
    if fresh.root_identity != record.root_identity
        || fresh.paks_identity != record.paks_identity
        || fresh.ancestor_identities != record.ancestor_identities
        || fresh.sources.len() != record.targets.len()
        || fresh
            .sources
            .iter()
            .zip(&record.targets)
            .any(|(fresh, target)| {
                fresh.identity != target.source_identity
                    || fresh.size != target.source_size
                    || !fresh.sha256.eq_ignore_ascii_case(&target.source_sha256)
            })
    {
        return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
    }
    Ok(())
}

#[cfg(not(windows))]
fn fresh_matches(_record: &InstallRecord) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
struct HeldTarget {
    source: File,
    backup: File,
    staging: Option<File>,
}

#[cfg(windows)]
struct HeldBatch {
    _boundary: transaction::BoundaryLock,
    paks: File,
    targets: Vec<HeldTarget>,
}

#[cfg(windows)]
fn acquire_held(record: &InstallRecord, directory: &Path) -> Result<HeldBatch, String> {
    let root = PathBuf::from(&record.candidate_root);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let source_parents = record
        .targets
        .iter()
        .map(|target| {
            PathBuf::from(&target.source_ref)
                .parent()
                .map(Path::to_path_buf)
                .ok_or_else(|| "SOURCE_ANCESTRY_UNSAFE".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let boundary_paths = std::iter::once(root.as_path())
        .chain(std::iter::once(paks_path.as_path()))
        .chain(std::iter::once(directory))
        .chain(source_parents.iter().map(PathBuf::as_path))
        .collect::<Vec<_>>();
    let boundary = transaction::lock_directories(&boundary_paths)
        .map_err(|_| "PATH_LOCK_FAILED".to_string())?;
    fresh_matches(record)?;
    let (paks, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    if transaction::identity_string(&paks_identity) != record.paks_identity {
        return Err("PAKS_IDENTITY_CHANGED".into());
    }
    let backup_path = directory.join("backup");
    fs::create_dir(&backup_path).map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    let (backup_dir, backup_identity) = transaction::open_verified_directory(&backup_path)?;
    let mut targets = Vec::with_capacity(record.targets.len());
    for (index, target) in record.targets.iter().enumerate() {
        let source_path = PathBuf::from(&target.source_ref);
        let (source, identity) = transaction::open_verified_regular(&source_path)
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?;
        let metadata = source
            .metadata()
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?;
        if transaction::identity_string(&identity) != target.source_identity
            || metadata.len() != target.source_size
        {
            return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
        }
        let digest = transaction::digest_handle(
            &mut source
                .try_clone()
                .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?,
        )
        .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED")?;
        if !digest_hex(&digest).eq_ignore_ascii_case(&target.source_sha256) {
            return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
        }
        let backup =
            transaction::open_relative_regular(&backup_dir, &format!("{index}.bin"), true, true)
                .map_err(|_| "BACKUP_CREATE_FAILED")?;
        targets.push(HeldTarget {
            source,
            backup,
            staging: None,
        });
    }
    let _ = backup_identity;
    Ok(HeldBatch {
        _boundary: boundary,
        paks,
        targets,
    })
}

#[cfg(not(windows))]
struct HeldBatch;
#[cfg(not(windows))]
fn acquire_held(_record: &InstallRecord, _directory: &Path) -> Result<HeldBatch, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn remove_exact(
    file: &File,
    paks: &File,
    name: &str,
    identity: &str,
    size: u64,
    digest: &str,
) -> Result<(), String> {
    let expected = transaction::identity_from_string(identity)?;
    transaction::delete_held_file_if_identity(
        file,
        paks,
        name,
        &expected,
        size,
        &parse_digest(digest)?,
    )
}

fn parse_digest(value: &str) -> Result<[u8; 32], String> {
    if !valid_digest(value) {
        return Err("RECOVERY_REQUIRED".into());
    }
    let mut output = [0u8; 32];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        output[index] = u8::from_str_radix(std::str::from_utf8(pair).unwrap_or_default(), 16)
            .map_err(|_| "RECOVERY_REQUIRED")?;
    }
    Ok(output)
}

#[cfg(windows)]
fn rollback_held(
    record: &mut InstallRecord,
    directory: &Path,
    held: &mut HeldBatch,
) -> Result<(), String> {
    for index in (0..record.targets.len()).rev() {
        let target = &mut record.targets[index];
        let Some(staging) = held.targets[index].staging.as_ref() else {
            continue;
        };
        if let Some(identity) = target.published_identity.clone() {
            remove_exact(
                staging,
                &held.paks,
                &leaf(&target.destination_ref)?,
                &identity,
                target.source_size,
                &target.source_sha256,
            )?;
        } else if let Some(identity) = target.staging_identity.clone() {
            remove_exact(
                staging,
                &held.paks,
                &target.staging_name,
                &identity,
                target.source_size,
                &target.source_sha256,
            )?;
        } else if target.staging_identity.is_none() {
            return Err("RECOVERY_REQUIRED".into());
        }
        target.applied = false;
        target.staging_identity = None;
        target.published_identity = None;
    }
    record.phase = "rolled-back".into();
    append_record(directory, record, false)
}

#[cfg(windows)]
fn rollback_response(
    record: &mut InstallRecord,
    directory: &Path,
    held: &mut HeldBatch,
    reason: &str,
) -> ManualPakBatchInstallResponse {
    match rollback_held(record, directory, held) {
        Ok(()) => response(
            "rolled-back",
            "batch-install",
            Some(record.operation_id.clone()),
            Some(record),
            false,
            None,
            vec![reason.into(), "ROLLED_BACK".into()],
        ),
        Err(error) => response(
            "recovery-required",
            "batch-install",
            Some(record.operation_id.clone()),
            Some(record),
            false,
            None,
            vec![reason.into(), error, "RECOVERY_REQUIRED".into()],
        ),
    }
}

#[cfg(not(windows))]
fn rollback_held(
    _record: &mut InstallRecord,
    _directory: &Path,
    _held: &mut HeldBatch,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn execute_windows(
    directory: &Path,
    mut record: InstallRecord,
) -> Result<ManualPakBatchInstallResponse, String> {
    if let Err(error) = fresh_matches(&record) {
        return Ok(response(
            "blocked",
            "batch-install",
            Some(record.operation_id.clone()),
            Some(&record),
            false,
            None,
            vec![error],
        ));
    }
    let mut held = match acquire_held(&record, directory) {
        Ok(held) => held,
        Err(error) => {
            record.phase = "rolled-back".into();
            if append_record(directory, &record, false).is_err() {
                return Ok(response(
                    "recovery-required",
                    "batch-install",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    None,
                    vec![error, "RECOVERY_REQUIRED".into()],
                ));
            }
            return Ok(response(
                "rolled-back",
                "batch-install",
                Some(record.operation_id.clone()),
                Some(&record),
                false,
                None,
                vec![error, "ROLLED_BACK".into()],
            ));
        }
    };
    for (index, (target, held_target)) in
        record.targets.iter_mut().zip(&mut held.targets).enumerate()
    {
        let copied =
            match transaction::copy_handle(&mut held_target.source, &mut held_target.backup) {
                Ok(value) => value,
                Err(_) => {
                    return Ok(rollback_response(
                        &mut record,
                        directory,
                        &mut held,
                        "BACKUP_CREATE_FAILED",
                    ))
                }
            };
        let size = match held_target.backup.metadata() {
            Ok(metadata) => metadata.len(),
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "BACKUP_VERIFY_FAILED",
                ))
            }
        };
        let digest = match transaction::digest_handle(&mut held_target.backup) {
            Ok(value) => value,
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "BACKUP_VERIFY_FAILED",
                ))
            }
        };
        let identity = match transaction::query_ntfs_identity(&held_target.backup) {
            Ok(value) => value,
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "BACKUP_VERIFY_FAILED",
                ))
            }
        };
        if copied.bytes_copied != target.source_size
            || size != target.source_size
            || !digest_hex(&digest).eq_ignore_ascii_case(&target.source_sha256)
        {
            return Ok(rollback_response(
                &mut record,
                directory,
                &mut held,
                "BACKUP_VERIFY_FAILED",
            ));
        }
        target.backup_identity = Some(transaction::identity_string(&identity));
        target.backup_sha256 = Some(digest_hex(&digest));
        let _ = index;
    }
    record.phase = "backup-verified".into();
    append_record(directory, &record, false)?;
    if let Some(blocker) = process_blocker() {
        return Ok(rollback_response(
            &mut record,
            directory,
            &mut held,
            &blocker,
        ));
    }
    for index in 0..record.targets.len() {
        let staging_name = record.targets[index].staging_name.clone();
        let source_size = record.targets[index].source_size;
        let source_sha256 = record.targets[index].source_sha256.clone();
        let stage = match transaction::open_relative_regular(&held.paks, &staging_name, true, true)
        {
            Ok(value) => value,
            Err(_) => {
                return Ok(response(
                    "recovery-required",
                    "batch-install",
                    Some(record.operation_id.clone()),
                    Some(&record),
                    false,
                    None,
                    vec!["STAGING_CREATE_FAILED".into(), "RECOVERY_REQUIRED".into()],
                ))
            }
        };
        held.targets[index].staging = Some(stage);
        let stage_identity = match transaction::query_ntfs_identity(
            held.targets[index]
                .staging
                .as_ref()
                .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?,
        ) {
            Ok(value) => value,
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "STAGING_CREATE_FAILED",
                ))
            }
        };
        record.targets[index].staging_identity =
            Some(transaction::identity_string(&stage_identity));
        let held_target = &mut held.targets[index];
        let mut stage = held_target
            .staging
            .as_mut()
            .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
        let copied = match transaction::copy_handle(&mut held_target.source, stage) {
            Ok(value) => value,
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "STAGING_COPY_FAILED",
                ))
            }
        };
        let size = match stage.metadata() {
            Ok(value) => value.len(),
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "STAGING_VERIFY_FAILED",
                ))
            }
        };
        let digest = match transaction::digest_handle(&mut stage) {
            Ok(value) => value,
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "STAGING_VERIFY_FAILED",
                ))
            }
        };
        if copied.bytes_copied != source_size
            || size != source_size
            || !digest_hex(&digest).eq_ignore_ascii_case(&source_sha256)
        {
            return Ok(rollback_response(
                &mut record,
                directory,
                &mut held,
                "STAGING_VERIFY_FAILED",
            ));
        }
    }
    record.phase = "staging-verified".into();
    append_record(directory, &record, false)?;
    for index in 0..record.targets.len() {
        if let Some(blocker) = process_blocker() {
            return Ok(rollback_response(
                &mut record,
                directory,
                &mut held,
                &blocker,
            ));
        }
        record.phase = format!("publishing-{index}");
        if append_record(directory, &record, false).is_err() {
            return Ok(rollback_response(
                &mut record,
                directory,
                &mut held,
                "JOURNAL_WRITE_FAILED",
            ));
        }
        let target = &mut record.targets[index];
        let stage = held.targets[index]
            .staging
            .as_ref()
            .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
        if transaction::rename_held_source_no_replace(
            stage,
            &held.paks,
            &leaf(&target.destination_ref)?,
        )
        .is_err()
        {
            return Ok(rollback_response(
                &mut record,
                directory,
                &mut held,
                "DESTINATION_COLLISION",
            ));
        }
        let identity = match transaction::query_ntfs_identity(stage) {
            Ok(value) => value,
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "PUBLICATION_VERIFY_FAILED",
                ))
            }
        };
        let digest = match stage
            .try_clone()
            .and_then(|mut value| transaction::digest_handle(&mut value))
        {
            Ok(value) => value,
            Err(_) => {
                return Ok(rollback_response(
                    &mut record,
                    directory,
                    &mut held,
                    "PUBLICATION_VERIFY_FAILED",
                ))
            }
        };
        if transaction::identity_string(&identity)
            != target.staging_identity.clone().unwrap_or_default()
            || digest_hex(&digest) != target.source_sha256
        {
            return Ok(rollback_response(
                &mut record,
                directory,
                &mut held,
                "PUBLICATION_VERIFY_FAILED",
            ));
        }
        target.published_identity = Some(transaction::identity_string(&identity));
        target.applied = true;
        record.phase = format!("published-{index}");
        if append_record(directory, &record, false).is_err() {
            return Ok(rollback_response(
                &mut record,
                directory,
                &mut held,
                "JOURNAL_WRITE_FAILED",
            ));
        }
    }
    record.phase = "committed".into();
    append_record(directory, &record, false)?;
    Ok(response(
        "committed",
        "batch-install",
        Some(record.operation_id.clone()),
        Some(&record),
        false,
        None,
        Vec::new(),
    ))
}

#[cfg(not(windows))]
fn execute_windows(
    _directory: &Path,
    _record: InstallRecord,
) -> Result<ManualPakBatchInstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn recover_windows(
    directory: &Path,
    mut record: InstallRecord,
) -> Result<ManualPakBatchInstallResponse, String> {
    let root = PathBuf::from(&record.candidate_root);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let state_directory = directory
        .parent()
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    let _boundary = transaction::lock_directories(&[
        root.as_path(),
        paks_path.as_path(),
        state_directory,
        directory,
    ])
    .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    fresh_root_matches(&record)?;
    let (paks, _) =
        transaction::open_verified_directory(&paks_path).map_err(|_| "RECOVERY_REQUIRED")?;
    let (_, state_identity) = transaction::open_verified_directory(state_directory)
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if transaction::identity_string(&state_identity) != record.state_identity {
        return Err("RECOVERY_REQUIRED".into());
    }
    if record.phase == "prepared" && fs::symlink_metadata(directory.join("backup")).is_ok() {
        return Err("RECOVERY_REQUIRED".into());
    }
    for target in &mut record.targets {
        let destination_name = leaf(&target.destination_ref)?;
        let destination_path = paks_path.join(&destination_name);
        let staging_path = paks_path.join(&target.staging_name);
        let identity = target
            .published_identity
            .clone()
            .or(target.staging_identity.clone());
        let (file, name, identity) = if let Some(identity) = identity {
            let published_name = target.published_identity.is_some();
            let preferred = if published_name {
                &destination_name
            } else {
                &target.staging_name
            };
            let file = transaction::open_relative_regular(&paks, preferred, false, false)
                .or_else(|_| {
                    if record.phase.starts_with("publishing-") && !published_name {
                        transaction::open_relative_regular(&paks, &destination_name, false, false)
                    } else {
                        Err(std::io::Error::from(std::io::ErrorKind::NotFound))
                    }
                })
                .map_err(|_| "RECOVERY_REQUIRED")?;
            let actual_name =
                transaction::file_name_info(&file).map_err(|_| "RECOVERY_REQUIRED")?;
            let leaf_name = if actual_name
                .rsplit_once('\\')
                .map(|(_, value)| value.eq_ignore_ascii_case(&destination_name))
                .unwrap_or(false)
            {
                destination_name.clone()
            } else {
                target.staging_name.clone()
            };
            (file, leaf_name, identity)
        } else {
            if fs::symlink_metadata(&destination_path).is_ok()
                || fs::symlink_metadata(&staging_path).is_ok()
            {
                return Err("RECOVERY_REQUIRED".into());
            }
            continue;
        };
        remove_exact(
            &file,
            &paks,
            &name,
            &identity,
            target.source_size,
            &target.source_sha256,
        )?;
        target.staging_identity = None;
        target.published_identity = None;
        target.applied = false;
    }
    record.phase = "rolled-back".into();
    append_record(directory, &record, false)?;
    Ok(response(
        "recovery-completed",
        "batch-install-recovery",
        Some(record.operation_id.clone()),
        Some(&record),
        false,
        None,
        vec!["RECOVERY_COMPLETED_RESCAN_REQUIRED".into()],
    ))
}

#[cfg(not(windows))]
fn recover_windows(
    _directory: &Path,
    _record: InstallRecord,
) -> Result<ManualPakBatchInstallResponse, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn fresh_root_matches(record: &InstallRecord) -> Result<(), String> {
    let root = PathBuf::from(&record.candidate_root);
    let (_, root_identity) =
        transaction::open_verified_directory(&root).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let paks = root.join("Pal").join("Content").join("Paks");
    let (_, paks_identity) =
        transaction::open_verified_directory(&paks).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let ancestors = root
        .ancestors()
        .map(|ancestor| transaction::open_verified_directory(ancestor))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|(_, identity)| transaction::identity_string(&identity))
        .collect::<Vec<_>>();
    if transaction::identity_string(&root_identity) != record.root_identity
        || transaction::identity_string(&paks_identity) != record.paks_identity
        || ancestors != record.ancestor_identities
    {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(())
}

#[cfg(not(windows))]
fn fresh_root_matches(_record: &InstallRecord) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn leaf(reference: &str) -> Result<String, String> {
    reference
        .rsplit(['\\', '/'])
        .next()
        .filter(|value| !value.is_empty() && !value.contains(['\\', '/', ':']))
        .map(str::to_owned)
        .ok_or_else(|| "PATH_UNSAFE".into())
}

#[cfg(not(windows))]
fn leaf(_reference: &str) -> Result<String, String> {
    Err("UNSUPPORTED_HOST".into())
}

fn discover_recovery(namespace: &Path) -> Result<Option<InstallRecord>, String> {
    let mut found = None;
    for (index, entry) in fs::read_dir(namespace)
        .map_err(|_| "RECOVERY_REQUIRED")?
        .enumerate()
    {
        if index >= MAX_TARGETS {
            return Err("RECOVERY_REQUIRED".into());
        }
        let entry = entry.map_err(|_| "RECOVERY_REQUIRED")?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_REQUIRED")?;
        if !metadata.is_dir() || metadata_is_reparse(&metadata) {
            return Err("RECOVERY_REQUIRED".into());
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        if !valid_operation_id(&id) {
            return Err("RECOVERY_REQUIRED".into());
        }
        let history = read_history(&entry.path())?;
        let record = history
            .last()
            .cloned()
            .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
        if record.operation_id != id {
            return Err("RECOVERY_REQUIRED".into());
        }
        if record.phase == "committed" || record.phase == "rolled-back" {
            continue;
        }
        if found.is_some() {
            return Err("MULTIPLE_CONFLICTING_UNFINISHED_OPERATIONS".into());
        }
        found = Some(record);
    }
    Ok(found)
}

pub(crate) fn has_unfinished_batch_install(state: &Path) -> Result<bool, String> {
    let namespace = match namespace_path(state) {
        Ok(path) => path,
        Err(error) => return Err(error),
    };
    Ok(discover_recovery(&namespace)?.is_some())
}

/// The only PM-14 uninstall authority exposed to another operation is a
/// complete, committed target tuple read from the durable PM-14 journal.
/// Callers must still revalidate the returned tuple against the live target
/// before applying a delete.  In particular, this is not an inventory or
/// filename lookup and it does not grant authority to any `.pak.disabled`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommittedManualPakBatchInstallTarget {
    pub(crate) provenance_ref: String,
    pub(crate) candidate_root: String,
    pub(crate) root_identity: String,
    pub(crate) paks_identity: String,
    pub(crate) destination_ref: String,
    pub(crate) published_identity: String,
    pub(crate) source_size: u64,
    pub(crate) source_sha256: String,
}

pub(crate) fn committed_batch_install_provenance(
    state: &Path,
    operation_id: &str,
) -> Result<Vec<CommittedManualPakBatchInstallTarget>, String> {
    let namespace = namespace_path(state)?;
    committed_batch_install_provenance_at_namespace(&namespace, operation_id)
}

fn committed_batch_install_provenance_at_namespace(
    namespace: &Path,
    operation_id: &str,
) -> Result<Vec<CommittedManualPakBatchInstallTarget>, String> {
    if !valid_operation_id(operation_id) {
        return Err("PROVENANCE_INVALID".into());
    }
    let directory = operation_path(&namespace, operation_id)?;
    let records = read_history(&directory)?;
    let record = records
        .last()
        .ok_or_else(|| "PROVENANCE_INVALID".to_string())?;
    if record.operation_id != operation_id
        || record.phase != "committed"
        || !valid_record(record)
        || records.iter().any(|value| value.phase == "rolled-back")
    {
        return Err("PROVENANCE_INVALID".into());
    }
    record
        .targets
        .iter()
        .enumerate()
        .map(|(index, target)| {
            let published_identity = target
                .published_identity
                .clone()
                .ok_or_else(|| "PROVENANCE_INVALID".to_string())?;
            if transaction::identity_from_string(&published_identity).is_err()
                || !valid_digest(&target.source_sha256)
            {
                return Err("PROVENANCE_INVALID".into());
            }
            Ok(CommittedManualPakBatchInstallTarget {
                provenance_ref: format!("{operation_id}#{index}"),
                candidate_root: record.candidate_root.clone(),
                root_identity: record.root_identity.clone(),
                paks_identity: record.paks_identity.clone(),
                destination_ref: target.destination_ref.clone(),
                published_identity,
                source_size: target.source_size,
                source_sha256: target.source_sha256.clone(),
            })
        })
        .collect()
}

/// Enumerate only valid, terminal PM-14 install provenance records.
///
/// The existing journal validator remains the authority.  Valid prepared,
/// applying, rolled-back, or other non-terminal histories are ignored; any
/// malformed namespace or journal fails closed instead of being promoted.
pub(crate) fn list_committed_batch_install_provenance(
    state: &Path,
    candidate_root: &str,
) -> Result<Vec<CommittedManualPakBatchInstallTarget>, String> {
    let Some(namespace) = existing_namespace_path(state)? else {
        return Ok(Vec::new());
    };
    let mut candidates = Vec::new();
    for (index, entry) in fs::read_dir(&namespace)
        .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?
        .enumerate()
    {
        if index >= MAX_TARGETS {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let entry = entry.map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        let metadata = fs::symlink_metadata(entry.path())
            .map_err(|_| "PROVENANCE_DISCOVERY_BLOCKED".to_string())?;
        if !metadata.is_dir() || metadata_is_reparse(&metadata) {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let operation_id = entry.file_name().to_string_lossy().into_owned();
        if !valid_operation_id(&operation_id) {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let records = read_history(&entry.path())?;
        if records.first().map(|record| record.operation_id.as_str()) != Some(operation_id.as_str())
        {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        }
        let Some(last) = records.last() else {
            return Err("PROVENANCE_DISCOVERY_BLOCKED".into());
        };
        if last.phase != "committed" {
            continue;
        }
        for provenance in
            committed_batch_install_provenance_at_namespace(&namespace, &operation_id)?
        {
            if candidate_root_matches(&provenance.candidate_root, candidate_root) {
                candidates.push(provenance);
            }
        }
    }
    candidates.sort_by(|left, right| left.provenance_ref.cmp(&right.provenance_ref));
    Ok(candidates)
}

fn candidate_root_matches(record_root: &str, requested_root: &str) -> bool {
    #[cfg(windows)]
    {
        record_root.eq_ignore_ascii_case(requested_root)
    }
    #[cfg(not(windows))]
    {
        record_root == requested_root
    }
}

pub(crate) fn prepare_manual_pak_batch_install<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareManualPakBatchInstallRequest,
) -> Result<ManualPakBatchInstallResponse, String> {
    let state_directory = transaction_state_directory(app)?;
    prepare_manual_pak_batch_install_at_state(state, request, state_directory)
}

pub(crate) fn prepare_manual_pak_batch_install_at_state(
    state: &ManualPakWriteState,
    request: PrepareManualPakBatchInstallRequest,
    state_directory: PathBuf,
) -> Result<ManualPakBatchInstallResponse, String> {
    let _gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED")?;
    if request.source_paths.len() < 2 {
        return Err("SINGLE_TARGET_REJECTED".into());
    }
    if request.source_paths.len() > MAX_TARGETS {
        return Err("BATCH_LIMIT".into());
    }
    if state.single_pending()?
        || state
            .batch_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .batch_install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .batch_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
        || state
            .logic_mod_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")?
            .is_some()
    {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            false,
            None,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    let namespace = namespace_path(&state_directory)?;
    if crate::manual_pak_write::real_recovery_blocks_new_operation(&state_directory)
        || crate::manual_pak_batch::has_unfinished_batch(&state_directory)?
        || crate::manual_pak_install::has_unfinished_install(&state_directory)?
        || crate::manual_pak_uninstall::has_unfinished_uninstall(&state_directory)?
        || crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(&state_directory)?
    {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            false,
            None,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if let Some(blocker) = process_blocker() {
        return Ok(response(
            "blocked",
            "none",
            None,
            None,
            false,
            None,
            vec![blocker],
        ));
    }
    if let Some(recovery) = discover_recovery(&namespace)? {
        let approval = approval_digest(&recovery)?;
        *state
            .batch_install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED")? = Some(PendingManualPakBatchInstall {
            operation_id: recovery.operation_id.clone(),
            state_directory,
            recovery: true,
            approval_digest: approval.clone(),
        });
        return Ok(response(
            "recovery-required",
            "batch-install-recovery",
            Some(recovery.operation_id.clone()),
            Some(&recovery),
            true,
            Some(approval),
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    let root = PathBuf::from(&request.candidate_root);
    if !valid_absolute_locator(&request.candidate_root, false) {
        return Err("INVALID_REQUEST".into());
    }
    let (fresh, names) = fresh_batch(&root, &request.source_paths)?;
    let operation_id = next_operation_id();
    let namespace = namespace_path(&state_directory)?;
    let directory = create_operation_path(&namespace, &operation_id)?;
    let (_, state_identity) = transaction::open_verified_directory(&state_directory)?;
    let record = InstallRecord {
        version: VERSION.into(),
        operation_id: operation_id.clone(),
        candidate_root: request.candidate_root,
        root_identity: fresh.root_identity,
        paks_identity: fresh.paks_identity,
        state_identity: transaction::identity_string(&state_identity),
        ancestor_identities: fresh.ancestor_identities,
        targets: request
            .source_paths
            .into_iter()
            .zip(names)
            .zip(fresh.sources)
            .map(|((source, name), evidence)| InstallTarget {
                source_ref: source,
                destination_ref: destination_ref(&name),
                source_identity: evidence.identity,
                source_size: evidence.size,
                source_sha256: evidence.sha256,
                staging_name: staging_name(&name, &operation_id),
                staging_identity: None,
                published_identity: None,
                backup_identity: None,
                backup_sha256: None,
                applied: false,
            })
            .collect(),
        phase: "prepared".into(),
    };
    append_record(&directory, &record, true)?;
    let approval = approval_digest(&record)?;
    *state
        .batch_install_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED")? = Some(PendingManualPakBatchInstall {
        operation_id: operation_id.clone(),
        state_directory,
        recovery: false,
        approval_digest: approval.clone(),
    });
    Ok(response(
        "prepared",
        "batch-install",
        Some(operation_id),
        Some(&record),
        true,
        Some(approval),
        Vec::new(),
    ))
}

pub(crate) fn execute_manual_pak_batch_install(
    state: &ManualPakWriteState,
    request: ExecuteManualPakBatchInstallRequest,
) -> Result<ManualPakBatchInstallResponse, String> {
    let _gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED")?;
    if !valid_operation_id(&request.operation_id) || !request.approved {
        return Err("APPROVAL_REQUIRED".into());
    }
    let mut pending_lock = state
        .batch_install_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED")?;
    let pending = pending_lock
        .take()
        .ok_or_else(|| "NO_PENDING_BATCH_INSTALL".to_string())?;
    if pending.operation_id != request.operation_id
        || pending.approval_digest != request.approval_digest
    {
        return Err("APPROVAL_BINDING_MISMATCH".into());
    }
    let namespace = namespace_path(&pending.state_directory)?;
    let directory = operation_path(&namespace, &pending.operation_id)?;
    let history = read_history(&directory)?;
    let record = history
        .last()
        .cloned()
        .ok_or_else(|| "RECOVERY_REQUIRED".to_string())?;
    if approval_digest(&record)? != request.approval_digest {
        return Err("APPROVAL_BINDING_MISMATCH".into());
    }
    if pending.recovery {
        return recover_windows(&directory, record);
    }
    execute_windows(&directory, record)
}

#[tauri::command(rename = "prepare_manual_pak_batch_install")]
pub(crate) fn prepare_manual_pak_batch_install_command(
    app: AppHandle,
    state: State<'_, ManualPakWriteState>,
    request: PrepareManualPakBatchInstallRequest,
) -> Result<ManualPakBatchInstallResponse, String> {
    prepare_manual_pak_batch_install(&app, &state, request)
}

#[tauri::command(rename = "execute_manual_pak_batch_install")]
pub(crate) fn execute_manual_pak_batch_install_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteManualPakBatchInstallRequest,
) -> Result<ManualPakBatchInstallResponse, String> {
    execute_manual_pak_batch_install(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(seed: u64) -> String {
        transaction::identity_string(&transaction::NtfsFileIdentity {
            volume_serial: 1,
            file_id: seed,
            creation_time: seed,
        })
    }

    fn prepared_record(target_count: usize) -> InstallRecord {
        let operation_id = "pm14-batch-install-a-0";
        let targets = (0..target_count)
            .map(|index| {
                let name = format!("m{index}");
                InstallTarget {
                    source_ref: format!(r"D:\mods\{name}.pak"),
                    destination_ref: destination_ref(&format!("{name}.pak")),
                    source_identity: identity(index as u64 + 10),
                    source_size: 1,
                    source_sha256: format!("{index:064x}"),
                    staging_name: staging_name(&format!("{name}.pak"), operation_id),
                    staging_identity: None,
                    published_identity: None,
                    backup_identity: None,
                    backup_sha256: None,
                    applied: false,
                }
            })
            .collect();
        InstallRecord {
            version: VERSION.into(),
            operation_id: operation_id.into(),
            candidate_root: r"C:\Palworld".into(),
            root_identity: identity(1),
            paks_identity: identity(2),
            state_identity: identity(3),
            ancestor_identities: vec![identity(4)],
            targets,
            phase: "prepared".into(),
        }
    }

    #[cfg(windows)]
    fn synthetic_fixture() -> (PathBuf, PathBuf, PathBuf, PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!("pm14-ac7-{}", next_operation_id()));
        let root = base.join("target");
        let paks = root.join("Pal").join("Content").join("Paks");
        let sources = base.join("sources");
        let source_a = sources.join("A.pak");
        let source_b = sources.join("B.pak");
        fs::create_dir_all(&paks).expect("synthetic paks");
        fs::create_dir_all(&sources).expect("synthetic source directory");
        fs::write(&source_a, b"a").expect("synthetic source A");
        fs::write(&source_b, b"b").expect("synthetic source B");
        (base, root, paks, source_a, source_b)
    }

    #[cfg(windows)]
    fn write_unfinished_pm14(state: &Path) {
        let namespace = state.join(NAMESPACE);
        let operation = namespace.join("pm14-batch-install-a-0");
        fs::create_dir_all(&operation).expect("PM-14 unfinished operation");
        append_record(&operation, &prepared_record(2), true).expect("PM-14 prepared journal");
    }

    #[cfg(windows)]
    fn write_unfinished_pm11(root: &Path, state: &Path) {
        fs::create_dir_all(root.join(r"Pal\Content\Paks")).expect("PM-11 synthetic root");
        fs::write(
            root.join(r"Pal\Content\Paks\Cool.pak"),
            b"synthetic-pm11-source",
        )
        .expect("PM-11 synthetic source");
        transaction::RenameTransaction::prepare_real(
            root,
            state,
            "pm11-ac7-0".into(),
            r"Pal\Content\Paks\Cool.pak".into(),
        )
        .expect("PM-11 unfinished journal");
    }

    #[cfg(windows)]
    fn create_junction(link: &Path, target: &Path) {
        let result = std::process::Command::new("cmd.exe")
            .args([
                "/C",
                "mklink",
                "/J",
                &link.to_string_lossy(),
                &target.to_string_lossy(),
            ])
            .output()
            .expect("mklink junction command");
        assert!(
            result.status.success(),
            "mklink failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    #[cfg(windows)]
    fn record_from_preview(
        root: &Path,
        state: &Path,
        source_refs: &[String],
        fresh: FreshBatch,
        names: Vec<String>,
    ) -> InstallRecord {
        let (_, state_identity) = transaction::open_verified_directory(state).expect("state");
        InstallRecord {
            version: VERSION.into(),
            operation_id: "pm14-batch-install-a-0".into(),
            candidate_root: root.to_string_lossy().into_owned(),
            root_identity: fresh.root_identity,
            paks_identity: fresh.paks_identity,
            state_identity: transaction::identity_string(&state_identity),
            ancestor_identities: fresh.ancestor_identities,
            targets: source_refs
                .iter()
                .zip(names)
                .zip(fresh.sources)
                .map(|((source, name), evidence)| InstallTarget {
                    source_ref: source.clone(),
                    destination_ref: destination_ref(&name),
                    source_identity: evidence.identity,
                    source_size: evidence.size,
                    source_sha256: evidence.sha256,
                    staging_name: staging_name(&name, "pm14-batch-install-a-0"),
                    staging_identity: None,
                    published_identity: None,
                    backup_identity: None,
                    backup_sha256: None,
                    applied: false,
                })
                .collect(),
            phase: "prepared".into(),
        }
    }

    #[test]
    fn bounds_and_locator_rules_are_fail_closed() {
        assert!(valid_absolute_locator(r"C:\mods\a.pak", true));
        assert!(!valid_absolute_locator(r"mods\a.pak", true));
        assert!(!valid_absolute_locator(r"C:\mods\..\a.pak", true));
        assert!(!valid_absolute_locator(r"C:\mods\a.pak.disabled", true));
        assert!(!valid_pak_leaf("Pal-Windows.pak"));
    }

    #[test]
    fn approval_digest_binds_order_identity_size_and_digest() {
        let target = |name: &str, id: u64| InstallTarget {
            source_ref: format!(r"D:\mods\{name}.pak"),
            destination_ref: destination_ref(&format!("{name}.pak")),
            source_identity: identity(id),
            source_size: 4,
            source_sha256: "aa".repeat(32),
            staging_name: format!(".{name}.pak.stage"),
            staging_identity: None,
            published_identity: None,
            backup_identity: None,
            backup_sha256: None,
            applied: false,
        };
        let mut record = InstallRecord {
            version: VERSION.into(),
            operation_id: "pm14-batch-install-a-0".into(),
            candidate_root: r"C:\Palworld".into(),
            root_identity: identity(1),
            paks_identity: identity(2),
            state_identity: identity(3),
            ancestor_identities: vec![identity(4)],
            targets: vec![target("a", 5), target("b", 6)],
            phase: "prepared".into(),
        };
        let first = approval_digest(&record).unwrap();
        record.targets.swap(0, 1);
        assert_ne!(first, approval_digest(&record).unwrap());
        record.targets.swap(0, 1);
        record.targets[0].source_identity = identity(99);
        assert_ne!(first, approval_digest(&record).unwrap());
        record.targets[0].source_identity = identity(5);
        record.targets[0].source_size = 5;
        assert_ne!(first, approval_digest(&record).unwrap());
        record.targets[0].source_size = 4;
        record.targets[0].source_sha256 = "bb".repeat(32);
        assert_ne!(first, approval_digest(&record).unwrap());
        record.targets[0].source_sha256 = "aa".repeat(32);
        record.targets[0].destination_ref = destination_ref("other.pak");
        assert_ne!(first, approval_digest(&record).unwrap());
    }

    #[test]
    fn valid_record_requires_two_targets_and_identity_evidence() {
        let target = InstallTarget {
            source_ref: r"D:\mods\a.pak".into(),
            destination_ref: destination_ref("a.pak"),
            source_identity: identity(1),
            source_size: 1,
            source_sha256: "aa".repeat(32),
            staging_name: ".a.pak.palguard-pm14-batch-install-a-0.staging".into(),
            staging_identity: None,
            published_identity: None,
            backup_identity: None,
            backup_sha256: None,
            applied: false,
        };
        let record = InstallRecord {
            version: VERSION.into(),
            operation_id: "pm14-batch-install-a-0".into(),
            candidate_root: r"C:\Palworld".into(),
            root_identity: identity(2),
            paks_identity: identity(3),
            state_identity: identity(4),
            ancestor_identities: vec![identity(5)],
            targets: vec![
                target,
                InstallTarget {
                    source_ref: r"D:\mods\b.pak".into(),
                    destination_ref: destination_ref("b.pak"),
                    source_identity: identity(6),
                    source_size: 1,
                    source_sha256: "bb".repeat(32),
                    staging_name: ".b.pak.palguard-pm14-batch-install-a-0.staging".into(),
                    staging_identity: None,
                    published_identity: None,
                    backup_identity: None,
                    backup_sha256: None,
                    applied: false,
                },
            ],
            phase: "prepared".into(),
        };
        assert!(valid_record(&record));
        let mut forged = record.clone();
        forged.targets[0].staging_identity = Some(identity(7));
        assert!(!valid_record(&forged));
        assert!(!valid_record(&InstallRecord {
            targets: record.targets[..1].to_vec(),
            ..record
        }));
    }

    #[test]
    fn persisted_record_rejects_source_inside_root_and_duplicate_destination() {
        let make_target = |source: &str, name: &str, id: u64| InstallTarget {
            source_ref: source.into(),
            destination_ref: destination_ref(name),
            source_identity: identity(id),
            source_size: 1,
            source_sha256: "aa".repeat(32),
            staging_name: format!(".{name}.palguard-pm14-batch-install-a-0.staging"),
            staging_identity: None,
            published_identity: None,
            backup_identity: None,
            backup_sha256: None,
            applied: false,
        };
        let base = InstallRecord {
            version: VERSION.into(),
            operation_id: "pm14-batch-install-a-0".into(),
            candidate_root: r"C:\Palworld".into(),
            root_identity: identity(2),
            paks_identity: identity(3),
            state_identity: identity(4),
            ancestor_identities: vec![identity(5)],
            targets: vec![
                make_target(r"C:\Palworld\nested\a.pak", "a.pak", 6),
                make_target(r"D:\mods\b.pak", "b.pak", 7),
            ],
            phase: "prepared".into(),
        };
        assert!(!valid_record(&base));
        let duplicate = InstallRecord {
            targets: vec![
                make_target(r"D:\mods\a.pak", "a.pak", 6),
                make_target(r"D:\other\a.pak", "a.pak", 7),
            ],
            ..base.clone()
        };
        assert!(!valid_record(&duplicate));
        let duplicate_source = InstallRecord {
            targets: vec![
                make_target(r"D:\mods\a.pak", "a.pak", 6),
                make_target(r"D:\mods\a.pak", "b.pak", 7),
            ],
            ..base.clone()
        };
        assert!(!valid_record(&duplicate_source));
        let case_collision = InstallRecord {
            targets: vec![
                make_target(r"D:\mods\A.pak", "A.pak", 6),
                make_target(r"D:\other\a.pak", "a.pak", 7),
            ],
            ..base
        };
        assert!(!valid_record(&case_collision));
    }

    #[test]
    fn bounded_batch_and_commit_rollback_history_are_fail_closed() {
        let record = prepared_record(2);
        assert!(valid_record(&record));

        let mut bounded = prepared_record(64);
        assert!(valid_record(&bounded));
        bounded.targets.push(prepared_record(1).targets[0].clone());
        assert!(!valid_record(&bounded));

        let mut backups = record.clone();
        backups.phase = "backup-verified".into();
        for (index, target) in backups.targets.iter_mut().enumerate() {
            target.backup_identity = Some(identity(index as u64 + 30));
            target.backup_sha256 = Some(target.source_sha256.clone());
        }
        assert!(valid_record(&backups));
        assert!(history_transition(&record, &backups));

        let mut staging = backups.clone();
        staging.phase = "staging-verified".into();
        for (index, target) in staging.targets.iter_mut().enumerate() {
            target.staging_identity = Some(identity(index as u64 + 40));
        }
        assert!(valid_record(&staging));
        assert!(history_transition(&backups, &staging));

        let mut partial_commit = staging.clone();
        partial_commit.phase = "committed".into();
        partial_commit.targets[0].published_identity = Some(identity(50));
        partial_commit.targets[0].applied = true;
        assert!(!valid_record(&partial_commit));

        let mut publishing_first = staging.clone();
        publishing_first.phase = "publishing-0".into();
        assert!(valid_record(&publishing_first));
        assert!(history_transition(&staging, &publishing_first));

        let mut published_first = publishing_first.clone();
        published_first.phase = "published-0".into();
        published_first.targets[0].published_identity = Some(identity(50));
        published_first.targets[0].applied = true;
        assert!(valid_record(&published_first));
        assert!(history_transition(&publishing_first, &published_first));

        let mut publishing_second = published_first.clone();
        publishing_second.phase = "publishing-1".into();
        assert!(valid_record(&publishing_second));
        assert!(history_transition(&published_first, &publishing_second));

        let mut published_second = publishing_second.clone();
        published_second.phase = "published-1".into();
        published_second.targets[1].published_identity = Some(identity(51));
        published_second.targets[1].applied = true;
        assert!(valid_record(&published_second));
        assert!(history_transition(&publishing_second, &published_second));

        let mut committed = published_second.clone();
        committed.phase = "committed".into();
        assert!(valid_record(&committed));
        assert!(history_transition(&published_second, &committed));

        let mut rolled_back = published_first.clone();
        rolled_back.phase = "rolled-back".into();
        for target in &mut rolled_back.targets {
            target.staging_identity = None;
            target.published_identity = None;
            target.applied = false;
        }
        assert!(valid_record(&rolled_back));
        assert!(history_transition(&published_first, &rolled_back));
    }

    #[cfg(windows)]
    #[test]
    fn fresh_batch_rejects_destination_protected_inside_and_unsupported_sources() {
        let (base, root, paks, source_a, source_b) = synthetic_fixture();
        let source_refs = || {
            vec![
                source_a.to_string_lossy().into_owned(),
                source_b.to_string_lossy().into_owned(),
            ]
        };
        fs::write(paks.join("A.pak"), b"existing").expect("existing pak collision");
        assert_eq!(
            fresh_batch(&root, &source_refs()).unwrap_err(),
            "DESTINATION_COLLISION"
        );
        fs::remove_file(paks.join("A.pak")).expect("remove synthetic collision");
        fs::write(paks.join("B.pak.disabled"), b"existing").expect("existing disabled collision");
        assert_eq!(
            fresh_batch(&root, &source_refs()).unwrap_err(),
            "DESTINATION_COLLISION"
        );
        fs::remove_file(paks.join("B.pak.disabled")).expect("remove synthetic collision");

        let protected = base.join("sources").join("Pal-Windows.pak");
        assert_eq!(
            fresh_batch(
                &root,
                &[
                    protected.to_string_lossy().into_owned(),
                    source_b.to_string_lossy().into_owned()
                ]
            )
            .unwrap_err(),
            "SOURCE_LOCATOR_UNSUPPORTED"
        );
        let inside = root.join("inside.pak");
        fs::write(&inside, b"inside").expect("source inside root");
        assert_eq!(
            fresh_batch(
                &root,
                &[
                    inside.to_string_lossy().into_owned(),
                    source_b.to_string_lossy().into_owned()
                ]
            )
            .unwrap_err(),
            "SOURCE_INSIDE_TARGET_ROOT"
        );
        assert_eq!(
            fresh_batch(
                &root,
                &[
                    r"relative\A.pak".into(),
                    source_b.to_string_lossy().into_owned()
                ]
            )
            .unwrap_err(),
            "SOURCE_LOCATOR_UNSUPPORTED"
        );
        assert_eq!(
            fresh_batch(
                &root,
                &[
                    r"C:\mods\..\A.pak".into(),
                    source_b.to_string_lossy().into_owned()
                ]
            )
            .unwrap_err(),
            "SOURCE_LOCATOR_UNSUPPORTED"
        );
        fs::remove_dir_all(base).expect("remove synthetic PM-14 fixture");
    }

    #[cfg(windows)]
    #[test]
    fn fresh_batch_revalidation_rejects_source_and_root_identity_drift() {
        let (base, root, _paks, source_a, source_b) = synthetic_fixture();
        let source_refs = vec![
            source_a.to_string_lossy().into_owned(),
            source_b.to_string_lossy().into_owned(),
        ];
        let (fresh, names) = fresh_batch(&root, &source_refs).expect("fresh preview");
        let state = base.join("state");
        fs::create_dir(&state).expect("synthetic state");
        let record = record_from_preview(&root, &state, &source_refs, fresh, names);
        assert!(fresh_matches(&record).is_ok());
        fs::write(&source_a, b"changed").expect("change synthetic source");
        assert_eq!(
            fresh_matches(&record).unwrap_err(),
            "TARGET_CHANGED_SINCE_PREVIEW"
        );

        fs::remove_dir_all(&root).expect("replace synthetic target root");
        fs::create_dir_all(root.join("Pal").join("Content").join("Paks"))
            .expect("recreate synthetic target root");
        assert_eq!(
            fresh_matches(&record).unwrap_err(),
            "TARGET_CHANGED_SINCE_PREVIEW"
        );
        fs::remove_dir_all(base).expect("remove synthetic PM-14 drift fixture");
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_mid_batch_rollback_and_restart_recovery_are_identity_bound() {
        let (base, root, paks, source_a, source_b) = synthetic_fixture();
        let state = base.join("state");
        fs::create_dir(&state).expect("synthetic state");
        let source_refs = vec![
            source_a.to_string_lossy().into_owned(),
            source_b.to_string_lossy().into_owned(),
        ];
        let (fresh, names) = fresh_batch(&root, &source_refs).expect("fresh preview");
        let mut record = record_from_preview(&root, &state, &source_refs, fresh, names);
        let operation = state.join(&record.operation_id);
        fs::create_dir(&operation).expect("operation directory");
        append_record(&operation, &record, true).expect("prepared journal");

        let backup_directory = operation.join("backup");
        fs::create_dir(&backup_directory).expect("backup directory");
        fs::write(backup_directory.join("0.bin"), b"a").expect("backup A");
        fs::write(backup_directory.join("1.bin"), b"b").expect("backup B");
        let destination_name = leaf(&record.targets[0].destination_ref).expect("destination");
        fs::write(paks.join(&destination_name), b"a").expect("published A");
        fs::write(paks.join(&record.targets[1].staging_name), b"b").expect("staged B");
        fs::write(paks.join("unrelated.pak"), b"keep").expect("unrelated artifact");

        let boundary = transaction::lock_directories(&[
            root.as_path(),
            paks.as_path(),
            state.as_path(),
            operation.as_path(),
            backup_directory.as_path(),
            source_a.parent().expect("source parent"),
        ])
        .expect("synthetic boundaries");
        let (paks_handle, _) = transaction::open_verified_directory(&paks).expect("paks handle");
        let (backup_handle, _) =
            transaction::open_verified_directory(&backup_directory).expect("backup handle");
        let (source_a_handle, _) =
            transaction::open_verified_regular(&source_a).expect("source A handle");
        let (source_b_handle, _) =
            transaction::open_verified_regular(&source_b).expect("source B handle");
        let backup_a = transaction::open_relative_regular(&backup_handle, "0.bin", true, false)
            .expect("backup A handle");
        let backup_b = transaction::open_relative_regular(&backup_handle, "1.bin", true, false)
            .expect("backup B handle");
        let published_a =
            transaction::open_relative_regular(&paks_handle, &destination_name, true, false)
                .expect("published A handle");
        let staged_b = transaction::open_relative_regular(
            &paks_handle,
            &record.targets[1].staging_name,
            true,
            false,
        )
        .expect("staged B handle");
        let published_a_identity = transaction::identity_string(
            &transaction::query_ntfs_identity(&published_a).expect("published A identity"),
        );
        let staged_b_identity = transaction::identity_string(
            &transaction::query_ntfs_identity(&staged_b).expect("staged B identity"),
        );
        for (index, target) in record.targets.iter_mut().enumerate() {
            target.backup_identity = Some(identity(index as u64 + 70));
            target.backup_sha256 = Some(target.source_sha256.clone());
        }
        record.targets[0].staging_identity = Some(published_a_identity.clone());
        record.targets[0].published_identity = Some(published_a_identity);
        record.targets[0].applied = true;
        record.targets[1].staging_identity = Some(staged_b_identity);
        record.phase = "published-0".into();
        append_record(&operation, &record, false).expect("partial journal");
        let mut held = HeldBatch {
            _boundary: boundary,
            paks: paks_handle,
            targets: vec![
                HeldTarget {
                    source: source_a_handle,
                    backup: backup_a,
                    staging: Some(published_a),
                },
                HeldTarget {
                    source: source_b_handle,
                    backup: backup_b,
                    staging: Some(staged_b),
                },
            ],
        };
        rollback_held(&mut record, &operation, &mut held).expect("synthetic rollback");
        drop(held);
        assert!(!paks.join(&destination_name).exists());
        assert!(!paks.join(&record.targets[1].staging_name).exists());
        assert_eq!(
            fs::read(paks.join("unrelated.pak")).expect("unrelated retained"),
            b"keep"
        );

        let recovery_operation = state.join("pm14-batch-install-b-0");
        fs::create_dir(&recovery_operation).expect("recovery operation");
        let (fresh, names) = fresh_batch(&root, &source_refs).expect("fresh recovery preview");
        let mut recovery_record = record_from_preview(&root, &state, &source_refs, fresh, names);
        recovery_record.operation_id = "pm14-batch-install-b-0".into();
        let recovery_operation_id = recovery_record.operation_id.clone();
        for target in &mut recovery_record.targets {
            let name = target
                .source_ref
                .rsplit(['\\', '/'])
                .next()
                .expect("recovery source leaf");
            target.staging_name = staging_name(name, &recovery_operation_id);
        }
        let recovery_staging_name = recovery_record.targets[1].staging_name.clone();
        fs::write(paks.join(&destination_name), b"a").expect("recovery published A");
        fs::write(paks.join(&recovery_staging_name), b"b").expect("recovery staged B");
        let (paks_handle, _) = transaction::open_verified_directory(&paks).expect("recovery paks");
        let published_a =
            transaction::open_relative_regular(&paks_handle, &destination_name, true, false)
                .expect("recovery published handle");
        let staged_b =
            transaction::open_relative_regular(&paks_handle, &recovery_staging_name, true, false)
                .expect("recovery staged handle");
        let published_a_identity = transaction::identity_string(
            &transaction::query_ntfs_identity(&published_a).expect("recovery published identity"),
        );
        let staged_b_identity = transaction::identity_string(
            &transaction::query_ntfs_identity(&staged_b).expect("recovery staged identity"),
        );
        for (index, target) in recovery_record.targets.iter_mut().enumerate() {
            target.backup_identity = Some(identity(index as u64 + 80));
            target.backup_sha256 = Some(target.source_sha256.clone());
        }
        recovery_record.targets[0].staging_identity = Some(published_a_identity.clone());
        recovery_record.targets[0].published_identity = Some(published_a_identity);
        recovery_record.targets[0].applied = true;
        recovery_record.targets[1].staging_identity = Some(staged_b_identity);
        recovery_record.phase = "published-0".into();
        append_record(&recovery_operation, &recovery_record, true).expect("recovery journal");
        drop(staged_b);
        drop(published_a);
        drop(paks_handle);
        let response =
            recover_windows(&recovery_operation, recovery_record).expect("restart recovery");
        assert_eq!(response.status, "recovery-completed");
        assert!(!paks.join(&destination_name).exists());
        assert!(!paks.join(&recovery_staging_name).exists());
        fs::remove_dir_all(base).expect("remove synthetic rollback/recovery fixture");
    }

    #[cfg(windows)]
    #[test]
    fn synthetic_two_target_prepare_exact_approval_execute_commits_and_leaves_sources() {
        let (base, root, paks, source_a, source_b) = synthetic_fixture();
        let state_directory = base.join("state");
        fs::create_dir_all(&state_directory).expect("PM-14 state directory");
        let state = ManualPakWriteState::default();
        let sources = vec![
            source_a.to_string_lossy().into_owned(),
            source_b.to_string_lossy().into_owned(),
        ];

        let prepared = prepare_manual_pak_batch_install_at_state(
            &state,
            PrepareManualPakBatchInstallRequest {
                candidate_root: root.to_string_lossy().into_owned(),
                source_paths: sources.clone(),
            },
            state_directory.clone(),
        )
        .expect("PM-14 prepare");
        assert_eq!(prepared.status, "prepared");
        assert_eq!(prepared.selected_count, 2);
        assert_eq!(prepared.backup_verified_count, 0);
        assert_eq!(prepared.published_count, 0);
        let operation_id = prepared.operation_id.clone().expect("operation id");
        let approval_digest = prepared.approval_digest.clone().expect("approval digest");

        let executed = execute_manual_pak_batch_install(
            &state,
            ExecuteManualPakBatchInstallRequest {
                operation_id,
                approved: true,
                approval_digest,
            },
        )
        .expect("PM-14 execute");
        assert_eq!(executed.status, "committed");
        assert_eq!(executed.backup_verified_count, 2);
        assert_eq!(executed.published_count, 2);
        assert_eq!(executed.targets.len(), 2);
        assert!(
            executed
                .targets
                .iter()
                .all(|target| target.staging_identity.is_some()
                    && target.published_identity.is_some())
        );
        assert!(source_a.is_file());
        assert!(source_b.is_file());
        assert_eq!(fs::read(&source_a).expect("source A"), b"a");
        assert_eq!(fs::read(&source_b).expect("source B"), b"b");
        assert_eq!(fs::read(paks.join("A.pak")).expect("destination A"), b"a");
        assert_eq!(fs::read(paks.join("B.pak")).expect("destination B"), b"b");
        assert!(!paks
            .read_dir()
            .expect("PM-14 paks directory")
            .any(|entry| entry
                .expect("PM-14 paks entry")
                .file_name()
                .to_string_lossy()
                .contains("palguard-pm14-batch-install")));
        assert!(!has_unfinished_batch_install(&state_directory).expect("recovery discovery"));
        let namespace = state_directory.join(NAMESPACE);
        let operation = namespace.join(executed.operation_id.clone().expect("committed id"));
        assert_eq!(
            read_history(&operation)
                .expect("committed record history")
                .last()
                .expect("committed record")
                .phase,
            "committed"
        );

        fs::remove_dir_all(base).expect("remove synthetic PM-14 execute fixture");
    }

    #[cfg(windows)]
    #[test]
    fn operation_prepare_boundaries_interlock_unfinished_pm14_and_pm11() {
        let base = std::env::temp_dir().join(format!("pm14-ac7-interlock-{}", next_operation_id()));
        let state_directory = base.join("state");
        fs::create_dir_all(&state_directory).expect("interlock state directory");
        write_unfinished_pm14(&state_directory);

        let disable = crate::manual_pak_write::prepare_manual_pak_action_at_state(
            &ManualPakWriteState::default(),
            r"C:\synthetic\Palworld".into(),
            "synthetic-item".into(),
            false,
            state_directory.clone(),
        )
        .expect("PM-11 disable boundary");
        assert_eq!(disable.status, "blocked");
        assert!(disable
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        let enable = crate::manual_pak_write::prepare_manual_pak_action_at_state(
            &ManualPakWriteState::default(),
            r"C:\synthetic\Palworld".into(),
            "synthetic-item".into(),
            true,
            state_directory.clone(),
        )
        .expect("PM-11 enable boundary");
        assert_eq!(enable.status, "blocked");
        assert!(enable
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        let install = crate::manual_pak_install::prepare_manual_pak_install_at_state(
            &ManualPakWriteState::default(),
            crate::manual_pak_install::PrepareManualPakInstallRequest {
                candidate_root: r"C:\synthetic\Palworld".into(),
                source_path: r"D:\synthetic\Cool.pak".into(),
            },
            state_directory.clone(),
        )
        .expect("PM-12A boundary");
        assert_eq!(install.status, "blocked");
        assert!(install
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        let uninstall = crate::manual_pak_uninstall::prepare_manual_pak_uninstall_at_state(
            &ManualPakWriteState::default(),
            crate::manual_pak_uninstall::PrepareManualPakUninstallRequest {
                install_operation_id: "pm12-install-ac7".into(),
            },
            state_directory.clone(),
        )
        .expect("PM-12B boundary");
        assert_eq!(uninstall.status, "blocked");
        assert!(uninstall
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        let batch = crate::manual_pak_batch::prepare_manual_pak_batch_at_state(
            &ManualPakWriteState::default(),
            crate::manual_pak_batch::PrepareManualPakBatchRequest {
                candidate_root: r"C:\synthetic\Palworld".into(),
                selected_item_ids: vec!["synthetic-item".into()],
                requested_action: "disable".into(),
                selection_mode: "selected".into(),
            },
            state_directory.clone(),
        )
        .expect("PM-13 boundary");
        assert_eq!(batch.status, "blocked");
        assert!(batch
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));

        fs::remove_dir_all(&base).expect("remove PM-14 interlock fixture");

        let (pm11_base, root, _, _, _) = synthetic_fixture();
        let state_directory = pm11_base.join("state");
        fs::create_dir_all(&state_directory).expect("PM-11 state directory");
        write_unfinished_pm11(&root, &state_directory);
        let state = ManualPakWriteState::default();
        let pm14 = prepare_manual_pak_batch_install_at_state(
            &state,
            PrepareManualPakBatchInstallRequest {
                candidate_root: r"C:\synthetic\Palworld".into(),
                source_paths: vec![r"D:\synthetic\A.pak".into(), r"D:\synthetic\B.pak".into()],
            },
            state_directory,
        )
        .expect("PM-14 reverse interlock boundary");
        assert_eq!(pm14.status, "blocked");
        assert!(pm14
            .blockers
            .iter()
            .any(|value| value == "RECOVERY_BLOCKED"));
        fs::remove_dir_all(pm11_base).expect("remove PM-11 interlock fixture");
    }

    #[cfg(windows)]
    #[test]
    fn source_boundary_and_target_ancestry_reparse_points_are_rejected() {
        let (base, root, _paks, source_a, source_b) = synthetic_fixture();
        let source_link = base.join("source-link");
        create_junction(&source_link, source_a.parent().expect("source parent"));
        let source_link_a = source_link.join("A.pak");
        assert!(matches!(
            fresh_batch(
                &root,
                &[
                    source_link_a.to_string_lossy().into_owned(),
                    source_b.to_string_lossy().into_owned(),
                ],
            ),
            Err(error) if error == "PATH_UNSAFE" || error == "SOURCE_ANCESTRY_UNSAFE"
        ));
        fs::remove_dir(&source_link).expect("remove source junction");

        let root_link = base.join("target-link");
        create_junction(&root_link, &root);
        assert_eq!(
            fresh_batch(
                &root_link,
                &[
                    source_a.to_string_lossy().into_owned(),
                    source_b.to_string_lossy().into_owned(),
                ],
            )
            .unwrap_err(),
            "REPARSE_REJECTED"
        );
        fs::remove_dir(&root_link).expect("remove target junction");
        fs::remove_dir_all(base).expect("remove reparse fixture");
    }

    #[test]
    fn unfinished_restart_recovery_and_ambiguous_journal_are_fail_closed() {
        let state = std::env::temp_dir().join(format!("pm14-recovery-{}", next_operation_id()));
        let namespace = state.join(NAMESPACE);
        fs::create_dir_all(&namespace).expect("synthetic recovery namespace");
        let record = prepared_record(2);
        let first = namespace.join(&record.operation_id);
        fs::create_dir(&first).expect("first operation");
        let mut bytes = serde_json::to_vec(&record).expect("record json");
        bytes.push(b'\n');
        fs::write(first.join(JOURNAL_NAME), &bytes).expect("first journal");
        assert!(has_unfinished_batch_install(&state).expect("PM-14 interlock discovery"));
        assert!(discover_recovery(&namespace)
            .expect("restart discovery")
            .is_some());

        let mut second_record = record.clone();
        second_record.operation_id = "pm14-batch-install-b-0".into();
        let second = namespace.join(&second_record.operation_id);
        fs::create_dir(&second).expect("second operation");
        let mut second_bytes = serde_json::to_vec(&second_record).expect("second record json");
        second_bytes.push(b'\n');
        fs::write(second.join(JOURNAL_NAME), second_bytes).expect("second journal");
        assert_eq!(
            discover_recovery(&namespace).unwrap_err(),
            "MULTIPLE_CONFLICTING_UNFINISHED_OPERATIONS"
        );
        fs::remove_dir_all(state).expect("remove synthetic recovery namespace");
    }

    #[test]
    fn corrupt_or_unfinished_journal_is_never_treated_as_absent() {
        let namespace = std::env::temp_dir().join(format!("pm14-journal-{}", next_operation_id()));
        fs::create_dir_all(&namespace).unwrap();
        let operation = namespace.join("pm14-batch-install-a-0");
        fs::create_dir(&operation).unwrap();
        fs::write(operation.join(JOURNAL_NAME), b"not-json\n").unwrap();
        assert_eq!(
            discover_recovery(&namespace).unwrap_err(),
            "RECOVERY_REQUIRED"
        );
        fs::remove_dir_all(namespace).unwrap();
    }

}
