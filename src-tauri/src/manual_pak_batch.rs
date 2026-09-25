//! PM-13: the deliberately narrow, Manual PAK-only batch transaction.
//!
//! This is not a general transaction or filesystem abstraction.  It accepts
//! only bounded inventory identifiers, derives every path from fresh native
//! evidence, and journals only this operation's ordered target set.

use crate::manual_pak_write::{process_blocker, transaction_state_directory, ManualPakWriteState};
use crate::transaction;
use crate::{
    observe_manual_pak_candidate, observe_manual_pak_enable_candidate, scan_steam_client,
    ScanRequest,
};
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

const BATCH_DIRECTORY: &str = "manual-pak-batch-v1";
const MAX_SELECTED_ITEMS: usize = 64;
const MAX_JOURNAL_BYTES: u64 = 2 * 1024 * 1024;
const RESIDUAL_PROCESS_START_MICRORACE: &str = "RESIDUAL_PROCESS_START_MICRORACE";
const JOURNAL_SCHEMA_VERSION: u32 = 1;
const IDENTITY_SCHEMA_VERSION: u32 = 1;
const THREAT_MODEL_VERSION: &str = "pm13-ntfs-batch-v1";
const LEGACY_CLOSE_SCHEMA_VERSION: u32 = 1;
const LEGACY_CLOSE_CLASSIFICATION: &str = "LEGACY_PREPARED_NO_MUTATION";
const LEGACY_CLOSE_THREAT_MODEL_VERSION: &str = "pm13-legacy-close-v1";
const LEGACY_CLOSE_SUFFIX: &str = ".legacy-close.json";
static BATCH_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct PrepareManualPakBatchRequest {
    pub candidate_root: String,
    pub selected_item_ids: Vec<String>,
    pub requested_action: String,
    pub selection_mode: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ExecuteManualPakBatchRequest {
    pub operation_id: String,
    pub approved: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchTargetPreview {
    pub source_ref: String,
    pub destination_ref: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualPakBatchResponse {
    pub status: String,
    pub action_kind: String,
    pub operation_id: Option<String>,
    pub direction: String,
    pub selected_count: usize,
    pub backup_verified_count: usize,
    pub applied_count: usize,
    pub targets: Vec<BatchTargetPreview>,
    pub approval_required: bool,
    pub approval_digest: Option<String>,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingManualPakBatch {
    pub operation_id: String,
    pub state_directory: PathBuf,
    pub recovery: bool,
    pub legacy_close: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BatchRecord {
    version: String,
    operation_id: String,
    root_ref: String,
    direction: String,
    root_identity: String,
    paks_identity: String,
    state_identity: String,
    backup_directory_identity: String,
    journal_identity: String,
    ancestor_identities: Vec<String>,
    targets: Vec<BatchTarget>,
    phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BatchTarget {
    source_ref: String,
    destination_ref: String,
    source_identity: String,
    source_byte_size: u64,
    source_last_write_time: u64,
    #[serde(default)]
    source_digest: String,
    #[serde(default)]
    backup_digest: String,
    backup_verified: bool,
    applied: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct JournalEvent {
    journal_schema_version: u32,
    identity_schema_version: u32,
    threat_model_version: String,
    seq: u64,
    operation_id: String,
    kind: String,
    #[serde(default)]
    index: Option<usize>,
    prev_hash: String,
    hash: String,
    state: BatchRecord,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BatchState {
    record: BatchRecord,
    next_index: usize,
}

/// The only unwrapped journal shape accepted from the pre-event-envelope
/// implementation.  This DTO deliberately contains only fields emitted by
/// the old prepared artifact.  It is never promoted to current journal
/// authority or upgraded into a current BatchRecord.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct LegacyBatchRecordV1 {
    version: String,
    operation_id: String,
    root_ref: String,
    direction: String,
    root_identity: String,
    targets: Vec<LegacyBatchTargetV1>,
    phase: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct LegacyBatchTargetV1 {
    source_ref: String,
    destination_ref: String,
    source_identity: String,
    source_byte_size: u64,
    source_last_write_time: u64,
    backup_verified: bool,
    applied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct LegacyCloseMarker {
    schema_version: u32,
    operation_id: String,
    classification: String,
    legacy_journal_sha256: String,
    legacy_journal_filesystem_identity: String,
    legacy_journal_size: u64,
    root_identity: String,
    target_evidence_digest: String,
    identity_schema_version: u32,
    threat_model_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LegacyArtifact {
    record: LegacyBatchRecordV1,
    path: PathBuf,
    sha256: String,
    filesystem_identity: String,
    size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LegacyCloseCandidate {
    artifact: LegacyArtifact,
    target_evidence_digest: String,
    approval_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParsedBatchJournal {
    Current(BatchRecord),
    LegacyPreparedV1(LegacyBatchRecordV1),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum JournalError {
    Invalid(String),
    RecoveryRequired,
}

impl std::fmt::Display for JournalError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(code) => formatter.write_str(code),
            Self::RecoveryRequired => formatter.write_str("RECOVERY_REQUIRED"),
        }
    }
}

fn valid_text(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && !value.contains('\0')
}

fn valid_operation_id(value: &str) -> bool {
    valid_text(value, 96)
        && value.starts_with("pm13-batch-")
        && value["pm13-batch-".len()..]
            .chars()
            .all(|character| character.is_ascii_hexdigit() || character == '-')
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|character| character.is_ascii_hexdigit())
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct LegacyFileIdentityV1 {
    volume_serial_number: String,
    file_id_128: String,
}

fn legacy_file_id64(value: &str) -> Option<u64> {
    if value.len() != 32
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        return None;
    }
    let mut low_bytes = [0u8; 8];
    for (index, byte) in low_bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(u64::from_le_bytes(low_bytes))
}

// Legacy volumeSerialNumber is the 64-bit FILE_ID_INFO volume identity,
// whereas NtfsFileIdentity::volume_serial is the Win32 32-bit volume serial.
// Bind the former exactly to the fresh native observation and bind the
// verified handle separately by its compatible low 64-bit file ID.
fn legacy_source_identity_matches_observation_and_handle(
    legacy_identity: &str,
    observed_identity: &str,
    handle_identity: &transaction::NtfsFileIdentity,
) -> bool {
    if legacy_identity != observed_identity {
        return false;
    }
    let Ok(identity) = serde_json::from_str::<LegacyFileIdentityV1>(legacy_identity) else {
        return false;
    };
    identity.volume_serial_number.len() == 16
        && identity
            .volume_serial_number
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        && identity
            .volume_serial_number
            .bytes()
            .any(|byte| byte != b'0')
        && legacy_file_id64(&identity.file_id_128) == Some(handle_identity.file_id)
}

fn same_windows_ref(left: &str, right: &str) -> bool {
    normalize_ref(left).eq_ignore_ascii_case(&normalize_ref(right))
}

fn is_windows_absolute_path(value: &str) -> bool {
    Path::new(value).is_absolute()
        || (value.len() >= 3
            && value.as_bytes()[0].is_ascii_alphabetic()
            && value.as_bytes()[1] == b':'
            && matches!(value.as_bytes()[2], b'\\' | b'/'))
}

fn legacy_marker_path(directory: &Path, operation_id: &str) -> PathBuf {
    directory.join(format!("{operation_id}{LEGACY_CLOSE_SUFFIX}"))
}

fn legacy_marker_name(operation_id: &str) -> String {
    format!("{operation_id}{LEGACY_CLOSE_SUFFIX}")
}

fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn read_bounded_regular_file(path: &Path, max_bytes: u64, code: &str) -> Result<Vec<u8>, String> {
    #[cfg(windows)]
    let mut file = transaction::open_verified_regular(path)
        .map_err(|_| code.to_string())?
        .0;
    #[cfg(not(windows))]
    let mut file = {
        let metadata = fs::symlink_metadata(path).map_err(|_| code.to_string())?;
        if metadata.file_type().is_symlink() {
            return Err(code.into());
        }
        File::open(path).map_err(|_| code.to_string())?
    };
    let metadata = file.metadata().map_err(|_| code.to_string())?;
    if !metadata.is_file() || metadata.len() > max_bytes {
        return Err(code.into());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut bytes).map_err(|_| code.to_string())?;
    Ok(bytes)
}

fn has_exact_fields(value: &serde_json::Value, fields: &[&str]) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    object.len() == fields.len() && fields.iter().all(|field| object.contains_key(*field))
}

fn has_exact_legacy_signature(value: &serde_json::Value) -> bool {
    if !has_exact_fields(
        value,
        &[
            "version",
            "operationId",
            "rootRef",
            "direction",
            "rootIdentity",
            "targets",
            "phase",
        ],
    ) {
        return false;
    }
    let Some(targets) = value.get("targets").and_then(serde_json::Value::as_array) else {
        return false;
    };
    targets.iter().all(|target| {
        has_exact_fields(
            target,
            &[
                "sourceRef",
                "destinationRef",
                "sourceIdentity",
                "sourceByteSize",
                "sourceLastWriteTime",
                "backupVerified",
                "applied",
            ],
        )
    })
}

fn parse_exact_legacy_record(path: &Path) -> Result<LegacyBatchRecordV1, String> {
    let bytes = read_bounded_regular_file(path, MAX_JOURNAL_BYTES, "BATCH_JOURNAL_CORRUPT")?;
    let mut lines = bytes.split(|byte| *byte == b'\n');
    let first = lines
        .next()
        .ok_or_else(|| "BATCH_JOURNAL_CORRUPT".to_string())?;
    if lines.next().is_some_and(|line| !line.is_empty())
        || lines.next().is_some()
        || first.is_empty()
    {
        return Err("BATCH_JOURNAL_CORRUPT".into());
    }
    let value: serde_json::Value =
        serde_json::from_slice(first).map_err(|_| "BATCH_JOURNAL_CORRUPT".to_string())?;
    if !has_exact_legacy_signature(&value) {
        return Err("BATCH_JOURNAL_CORRUPT".into());
    }
    let record: LegacyBatchRecordV1 =
        serde_json::from_value(value).map_err(|_| "BATCH_JOURNAL_CORRUPT".to_string())?;
    let filename_operation = path
        .file_stem()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "BATCH_JOURNAL_CORRUPT".to_string())?;
    if record.operation_id != filename_operation || !valid_legacy_record(&record) {
        return Err("BATCH_JOURNAL_CORRUPT".into());
    }
    Ok(record)
}

fn valid_legacy_record(record: &LegacyBatchRecordV1) -> bool {
    if record.version != "palguard.manual-pak-batch.v1"
        || !valid_operation_id(&record.operation_id)
        || !is_windows_absolute_path(&record.root_ref)
        || !valid_text(&record.root_ref, 32_768)
        || !valid_text(&record.root_identity, 4096)
        || (record.direction != "disable" && record.direction != "enable")
        || record.targets.is_empty()
        || record.targets.len() > MAX_SELECTED_ITEMS
        || record.phase != "prepared"
    {
        return false;
    }
    let mut sources = HashSet::new();
    let mut destinations = HashSet::new();
    record.targets.iter().all(|target| {
        let source = normalize_ref(&target.source_ref);
        let destination = normalize_ref(&target.destination_ref);
        is_direct_manual_pak_ref(&source, &record.direction)
            && destination_for(&source, &record.direction)
                .is_some_and(|expected| same_windows_ref(&expected, &destination))
            && sources.insert(source.to_ascii_lowercase())
            && destinations.insert(destination.to_ascii_lowercase())
            && valid_text(&target.source_identity, 2048)
    })
}

fn legacy_artifact(path: &Path, record: LegacyBatchRecordV1) -> Result<LegacyArtifact, String> {
    #[cfg(windows)]
    let (mut file, identity) =
        transaction::open_verified_regular(path).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    #[cfg(not(windows))]
    let (mut file, identity) = {
        let metadata = fs::symlink_metadata(path).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        if metadata.file_type().is_symlink() {
            return Err("RECOVERY_BLOCKED".into());
        }
        let file = File::open(path).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        (file, "".to_string())
    };
    let metadata = file
        .metadata()
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if metadata.len() > MAX_JOURNAL_BYTES {
        return Err("RECOVERY_BLOCKED".into());
    }
    let digest =
        transaction::digest_handle(&mut file).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    Ok(LegacyArtifact {
        record,
        path: path.to_path_buf(),
        sha256: hex_digest(&digest),
        #[cfg(windows)]
        filesystem_identity: transaction::identity_string(&identity),
        #[cfg(not(windows))]
        filesystem_identity: identity,
        size: metadata.len(),
    })
}

#[derive(Debug, Serialize)]
struct LegacyTargetEvidence<'a> {
    source_ref: &'a str,
    destination_ref: &'a str,
    source_identity: String,
    source_byte_size: u64,
    source_last_write_time: u64,
    source_digest: String,
    destination_absent: bool,
}

#[derive(Debug, Serialize)]
struct LegacyEvidenceBinding<'a> {
    root_identity: &'a str,
    paks_identity: String,
    ancestor_identities: Vec<String>,
    targets: Vec<LegacyTargetEvidence<'a>>,
}

fn fresh_legacy_target_evidence(record: &LegacyBatchRecordV1) -> Result<String, String> {
    let root = PathBuf::from(&record.root_ref);
    transaction::open_verified_directory(&root)?;
    let paks = root.join("Pal").join("Content").join("Paks");
    let (_, paks_identity) = transaction::open_verified_directory(&paks)?;
    let paks_identity = transaction::identity_string(&paks_identity);
    let ancestor_identities = root
        .ancestors()
        .map(transaction::open_verified_directory)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|(_, identity)| transaction::identity_string(&identity))
        .collect::<Vec<_>>();
    let mut targets = Vec::with_capacity(record.targets.len());
    for target in &record.targets {
        let source = normalize_ref(&target.source_ref);
        let destination = normalize_ref(&target.destination_ref);
        let selected_id = format!("manual-pak:{}", source.to_ascii_lowercase());
        let observed = if record.direction == "enable" {
            observe_manual_pak_enable_candidate(&record.root_ref, &selected_id)?
        } else {
            observe_manual_pak_candidate(&record.root_ref, &selected_id)?
        };
        if !same_windows_ref(&observed.source_ref, &source)
            || !same_windows_ref(&observed.destination_ref, &destination)
            || observed.root_identity != record.root_identity
            || observed.source_identity != target.source_identity
            || observed.source_byte_size != target.source_byte_size
            || observed.source_last_write_time != target.source_last_write_time
        {
            return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
        }
        let source_path = target_path(&root, &source)?;
        let (source_file, source_identity) = transaction::open_verified_regular(&source_path)?;
        let metadata = source_file
            .metadata()
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        if !legacy_source_identity_matches_observation_and_handle(
            &target.source_identity,
            &observed.source_identity,
            &source_identity,
        ) {
            return Err("SOURCE_IDENTITY_CHANGED".into());
        }
        let mut digest_file = source_file
            .try_clone()
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        let source_digest = transaction::digest_handle(&mut digest_file)
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        if metadata.len() != target.source_byte_size {
            return Err("SOURCE_IDENTITY_CHANGED".into());
        }
        let destination_path = target_path(&root, &destination)?;
        match fs::symlink_metadata(&destination_path) {
            Ok(_) => return Err("DESTINATION_ALREADY_EXISTS".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("DESTINATION_STATE_UNVERIFIED".into()),
        }
        targets.push(LegacyTargetEvidence {
            source_ref: &target.source_ref,
            destination_ref: &target.destination_ref,
            source_identity: target.source_identity.clone(),
            source_byte_size: target.source_byte_size,
            source_last_write_time: target.source_last_write_time,
            source_digest: hex_digest(&source_digest),
            destination_absent: true,
        });
    }
    let canonical = serde_json::to_vec(&LegacyEvidenceBinding {
        root_identity: &record.root_identity,
        paks_identity,
        ancestor_identities,
        targets,
    })
    .map_err(|_| "EVIDENCE_DIGEST_FAILED".to_string())?;
    Ok(sha256_bytes(&canonical))
}

fn legacy_approval_digest(
    artifact: &LegacyArtifact,
    target_evidence_digest: &str,
) -> Result<String, String> {
    #[derive(Serialize)]
    struct Approval<'a> {
        operation_id: &'a str,
        classification: &'a str,
        legacy_journal_sha256: &'a str,
        legacy_journal_filesystem_identity: &'a str,
        legacy_journal_size: u64,
        targets: Vec<(&'a str, &'a str)>,
        target_evidence_digest: &'a str,
    }
    let targets = artifact
        .record
        .targets
        .iter()
        .map(|target| (target.source_ref.as_str(), target.destination_ref.as_str()))
        .collect();
    let bytes = serde_json::to_vec(&Approval {
        operation_id: &artifact.record.operation_id,
        classification: LEGACY_CLOSE_CLASSIFICATION,
        legacy_journal_sha256: &artifact.sha256,
        legacy_journal_filesystem_identity: &artifact.filesystem_identity,
        legacy_journal_size: artifact.size,
        targets,
        target_evidence_digest,
    })
    .map_err(|_| "APPROVAL_DIGEST_FAILED".to_string())?;
    Ok(sha256_bytes(&bytes))
}

fn classify_legacy_prepared_no_mutation(
    record: &LegacyBatchRecordV1,
    directory: &Path,
    matching_legacy_journals: usize,
    conflicting_incomplete_journal: bool,
) -> Result<&'static str, String> {
    if matching_legacy_journals != 1 || conflicting_incomplete_journal {
        return Err("RECOVERY_BLOCKED".into());
    }
    if record.phase != "prepared"
        || record
            .targets
            .iter()
            .any(|target| target.applied || target.backup_verified)
    {
        return Err("RECOVERY_BLOCKED".into());
    }
    let backup_name = format!("{}-backup", record.operation_id);
    for entry in fs::read_dir(directory).map_err(|_| "RECOVERY_BLOCKED".to_string())? {
        let entry = entry.map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == backup_name
            || name.eq_ignore_ascii_case("backup")
            || name.to_ascii_lowercase().contains("backup")
        {
            return Err("RECOVERY_BLOCKED".into());
        }
    }
    Ok(LEGACY_CLOSE_CLASSIFICATION)
}

fn valid_phase(value: &str) -> bool {
    matches!(
        value,
        "prepared"
            | "backup-verified"
            | "applying"
            | "verify-all"
            | "committed"
            | "rolling-back"
            | "rolled-back"
    ) || [
        "apply-intent-",
        "applied-",
        "verified-",
        "rollback-intent-",
        "rollback-applied-",
    ]
    .iter()
    .any(|prefix| {
        value
            .strip_prefix(prefix)
            .is_some_and(|suffix| !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()))
    })
}

fn immutable_digest(record: &BatchRecord) -> Result<String, String> {
    #[derive(Serialize)]
    struct Approval<'a> {
        version: &'a str,
        operation_id: &'a str,
        root_ref: &'a str,
        direction: &'a str,
        root_identity: &'a str,
        targets: Vec<ApprovalTarget<'a>>,
    }
    #[derive(Serialize)]
    struct ApprovalTarget<'a> {
        source_ref: &'a str,
        destination_ref: &'a str,
        source_identity: &'a str,
        source_byte_size: u64,
        source_last_write_time: u64,
        source_digest: &'a str,
    }
    let canonical = serde_json::to_vec(&Approval {
        version: &record.version,
        operation_id: &record.operation_id,
        root_ref: &record.root_ref,
        direction: &record.direction,
        root_identity: &record.root_identity,
        targets: record
            .targets
            .iter()
            .map(|target| ApprovalTarget {
                source_ref: &target.source_ref,
                destination_ref: &target.destination_ref,
                source_identity: &target.source_identity,
                source_byte_size: target.source_byte_size,
                source_last_write_time: target.source_last_write_time,
                source_digest: &target.source_digest,
            })
            .collect(),
    })
    .map_err(|_| "APPROVAL_DIGEST_FAILED".to_string())?;
    let mut hasher = Sha256::new();
    hasher.update(canonical);
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn valid_record(record: &BatchRecord) -> bool {
    if record.version != "palguard.manual-pak-batch.v1"
        || !valid_operation_id(&record.operation_id)
        || !valid_text(&record.root_ref, 32_768)
        || !valid_text(&record.root_identity, 4096)
        || !valid_text(&record.paks_identity, 4096)
        || !valid_text(&record.state_identity, 4096)
        || (!record.backup_directory_identity.is_empty()
            && !valid_text(&record.backup_directory_identity, 4096))
        || (!record.journal_identity.is_empty() && !valid_text(&record.journal_identity, 4096))
        || record.ancestor_identities.len() > 64
        || (record.direction != "disable" && record.direction != "enable")
        || record.targets.is_empty()
        || record.targets.len() > MAX_SELECTED_ITEMS
        || !valid_phase(&record.phase)
    {
        return false;
    }
    let mut sources = HashSet::new();
    let mut destinations = HashSet::new();
    record.targets.iter().all(|target| {
        let source = normalize_ref(&target.source_ref);
        let destination = normalize_ref(&target.destination_ref);
        is_direct_manual_pak_ref(&source, &record.direction)
            && destination_for(&source, &record.direction)
                .is_some_and(|expected| normalize_ref(&expected) == destination)
            && sources.insert(source.to_ascii_lowercase())
            && destinations.insert(destination.to_ascii_lowercase())
            && valid_text(&target.source_identity, 2048)
            && (!target.backup_verified || valid_digest(&target.backup_digest))
            && (!target.applied || target.backup_verified)
    })
}

fn applied_is_prefix(record: &BatchRecord) -> bool {
    let mut gap = false;
    record.targets.iter().all(|target| {
        if target.applied {
            !gap
        } else {
            gap = true;
            true
        }
    })
}

fn validate_record_semantics(previous: Option<&BatchRecord>, current: &BatchRecord) -> bool {
    if !valid_record(current) {
        return false;
    }
    let Some(previous) = previous else {
        return current.phase == "prepared"
            && current
                .targets
                .iter()
                .all(|target| !target.applied && !target.backup_verified);
    };
    if immutable_digest(previous).ok() != immutable_digest(current).ok() {
        return false;
    }
    match (previous.phase.as_str(), current.phase.as_str()) {
        ("prepared", "backup-verified") => current
            .targets
            .iter()
            .all(|target| target.backup_verified && !target.applied),
        ("backup-verified", "applying") => current
            .targets
            .iter()
            .all(|target| target.backup_verified && !target.applied),
        ("applying", phase) if phase.starts_with("apply-intent-") => {
            let index = phase
                .strip_prefix("apply-intent-")
                .and_then(|value| value.parse().ok());
            index.is_some_and(|index| {
                index < current.targets.len()
                    && current
                        .targets
                        .iter()
                        .enumerate()
                        .all(|(i, target)| target.applied == (i < index))
            })
        }
        (phase, next) if phase.starts_with("apply-intent-") && next.starts_with("applied-") => {
            phase
                .strip_prefix("apply-intent-")
                .and_then(|value| value.parse::<usize>().ok())
                == next
                    .strip_prefix("applied-")
                    .and_then(|value| value.parse::<usize>().ok())
                && current.targets.iter().all(|target| target.backup_verified)
                && next
                    .strip_prefix("applied-")
                    .and_then(|value| value.parse::<usize>().ok())
                    .is_some_and(|index| {
                        index < current.targets.len() && current.targets[index].applied
                    })
        }
        (phase, next) if phase.starts_with("applied-") && next.starts_with("apply-intent-") => {
            let applied = phase[8..].parse::<usize>().ok();
            let next_index = next
                .strip_prefix("apply-intent-")
                .and_then(|value| value.parse::<usize>().ok());
            applied
                .zip(next_index)
                .is_some_and(|(applied, next_index)| {
                    next_index == applied + 1
                        && current
                            .targets
                            .iter()
                            .enumerate()
                            .all(|(i, target)| target.applied == (i <= applied))
                })
        }
        (phase, next) if phase.starts_with("applied-") && next.starts_with("verified-") => {
            phase[8..].parse::<usize>().ok() == next[9..].parse::<usize>().ok()
                && next[9..].parse::<usize>().ok().is_some_and(|index| {
                    index < current.targets.len() && current.targets[index].applied
                })
        }
        (phase, next) if phase.starts_with("verified-") && next.starts_with("apply-intent-") => {
            phase
                .strip_prefix("verified-")
                .and_then(|value| value.parse::<usize>().ok())
                .zip(
                    next.strip_prefix("apply-intent-")
                        .and_then(|value| value.parse::<usize>().ok()),
                )
                .is_some_and(|(verified, next_index)| {
                    next_index == verified + 1
                        && current
                            .targets
                            .iter()
                            .enumerate()
                            .all(|(i, target)| target.applied == (i <= verified))
                })
        }
        (phase, "verify-all")
            if phase.starts_with("applied-") || phase.starts_with("verified-") =>
        {
            current
                .targets
                .iter()
                .all(|target| target.applied && target.backup_verified)
        }
        ("verify-all", "committed") => current
            .targets
            .iter()
            .all(|target| target.applied && target.backup_verified),
        (_, "rolling-back") => applied_is_prefix(current),
        ("rolling-back", "rolled-back") => current.targets.iter().all(|target| !target.applied),
        ("rolling-back", next) if next.starts_with("rollback-intent-") => {
            let expected = current.targets.iter().rposition(|target| target.applied);
            expected
                == next
                    .strip_prefix("rollback-intent-")
                    .and_then(|value| value.parse().ok())
                && applied_is_prefix(current)
        }
        (phase, next)
            if phase.starts_with("rollback-intent-") && next.starts_with("rollback-applied-") =>
        {
            phase
                .strip_prefix("rollback-intent-")
                .and_then(|value| value.parse::<usize>().ok())
                == next
                    .strip_prefix("rollback-applied-")
                    .and_then(|value| value.parse::<usize>().ok())
                && next
                    .strip_prefix("rollback-applied-")
                    .and_then(|value| value.parse::<usize>().ok())
                    .is_some_and(|index| {
                        index < current.targets.len() && !current.targets[index].applied
                    })
                && applied_is_prefix(current)
        }
        (phase, next) if phase.starts_with("rollback-applied-") => {
            let remaining = current.targets.iter().rposition(|target| target.applied);
            if let Some(index) = remaining {
                next.strip_prefix("rollback-intent-")
                    .and_then(|value| value.parse().ok())
                    == Some(index)
            } else {
                next == "rolled-back" && current.targets.iter().all(|target| !target.applied)
            }
        }
        ("apply-intent-", _) => false,
        _ => false,
    }
}

fn next_operation_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let counter = BATCH_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm13-batch-{timestamp:x}-{counter:x}")
}

fn response(
    status: &str,
    action_kind: &str,
    operation_id: Option<String>,
    direction: &str,
    record: Option<&BatchRecord>,
    approval_required: bool,
    blockers: Vec<String>,
) -> ManualPakBatchResponse {
    let (selected_count, backup_verified_count, applied_count, targets) =
        record.map_or((0, 0, 0, Vec::new()), |record| {
            (
                record.targets.len(),
                record
                    .targets
                    .iter()
                    .filter(|target| target.backup_verified)
                    .count(),
                record
                    .targets
                    .iter()
                    .filter(|target| target.applied)
                    .count(),
                record
                    .targets
                    .iter()
                    .map(|target| BatchTargetPreview {
                        source_ref: target.source_ref.clone(),
                        destination_ref: target.destination_ref.clone(),
                    })
                    .collect(),
            )
        });
    ManualPakBatchResponse {
        status: status.into(),
        action_kind: action_kind.into(),
        operation_id,
        direction: direction.into(),
        selected_count,
        backup_verified_count,
        applied_count,
        targets,
        approval_required,
        approval_digest: record.and_then(|value| immutable_digest(value).ok()),
        blockers,
    }
}

fn legacy_response(
    status: &str,
    operation_id: Option<String>,
    record: &LegacyBatchRecordV1,
    approval_required: bool,
    approval_digest: Option<String>,
    blockers: Vec<String>,
) -> ManualPakBatchResponse {
    ManualPakBatchResponse {
        status: status.into(),
        action_kind: "legacy-close".into(),
        operation_id,
        direction: record.direction.clone(),
        selected_count: record.targets.len(),
        backup_verified_count: record
            .targets
            .iter()
            .filter(|target| target.backup_verified)
            .count(),
        applied_count: record
            .targets
            .iter()
            .filter(|target| target.applied)
            .count(),
        targets: record
            .targets
            .iter()
            .map(|target| BatchTargetPreview {
                source_ref: target.source_ref.clone(),
                destination_ref: target.destination_ref.clone(),
            })
            .collect(),
        approval_required,
        approval_digest,
        blockers,
    }
}

fn batch_directory(state_directory: &Path) -> Result<PathBuf, String> {
    let directory = state_directory.join(BATCH_DIRECTORY);
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() && !is_reparse(&metadata) => Ok(directory),
        Ok(_) => Err("BATCH_STATE_UNSAFE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&directory).map_err(|_| "BATCH_STATE_UNSAFE".to_string())?;
            Ok(directory)
        }
        Err(_) => Err("BATCH_STATE_UNSAFE".into()),
    }
}

/// Cross-operation gate used by the install operation.  A valid committed or
/// rolled-back batch is historical; every other journal, including legacy
/// prepared state, blocks a new mutation until the batch is resolved.
pub(crate) fn has_unfinished_batch(state_directory: &Path) -> Result<bool, String> {
    let directory = batch_directory(state_directory)?;
    if discover_recovery(&directory)?.is_some() {
        return Ok(true);
    }
    // A legacy prepared journal remains a blocker until its exact close
    // marker is validated.  A valid historical marker is not a blocker.
    Ok(discover_legacy_close_candidate(&directory, false)?.is_some())
}

fn is_reparse(metadata: &std::fs::Metadata) -> bool {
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

fn journal_path(directory: &Path, operation_id: &str) -> PathBuf {
    directory.join(format!("{operation_id}.jsonl"))
}

fn event_kind(
    previous: Option<&BatchRecord>,
    current: &BatchRecord,
) -> Option<(String, Option<usize>)> {
    let kind = match previous.map(|value| value.phase.as_str()) {
        None if current.phase == "prepared" => ("Prepared", None),
        Some("prepared") if current.phase == "backup-verified" => ("BackupVerified", None),
        Some("backup-verified") if current.phase == "applying" => ("Applying", None),
        Some("applying") => (
            "Intent",
            current.phase.strip_prefix("apply-intent-")?.parse().ok(),
        ),
        Some(previous)
            if previous.starts_with("apply-intent-") && current.phase.starts_with("applied-") =>
        {
            (
                "Applied",
                current.phase.strip_prefix("applied-")?.parse().ok(),
            )
        }
        Some(previous)
            if previous.starts_with("applied-") && current.phase.starts_with("apply-intent-") =>
        {
            (
                "Intent",
                current.phase.strip_prefix("apply-intent-")?.parse().ok(),
            )
        }
        Some(previous)
            if previous.starts_with("applied-") && current.phase.starts_with("verified-") =>
        {
            (
                "Verified",
                current.phase.strip_prefix("verified-")?.parse().ok(),
            )
        }
        Some(previous)
            if previous.starts_with("verified-") && current.phase.starts_with("apply-intent-") =>
        {
            (
                "Intent",
                current.phase.strip_prefix("apply-intent-")?.parse().ok(),
            )
        }
        Some(previous)
            if (previous.starts_with("applied-") || previous.starts_with("verified-"))
                && current.phase == "verify-all" =>
        {
            ("Verified", None)
        }
        Some("verify-all") if current.phase == "committed" => ("Committed", None),
        Some(previous)
            if current.phase == "rolling-back"
                && previous != "committed"
                && previous != "rolled-back" =>
        {
            ("RollingBack", None)
        }
        Some("rolling-back") if current.phase == "rolled-back" => ("RolledBack", None),
        Some("rolling-back") => (
            "RollbackIntent",
            current.phase.strip_prefix("rollback-intent-")?.parse().ok(),
        ),
        Some(previous) if previous.starts_with("rollback-intent-") => (
            "RollbackApplied",
            current
                .phase
                .strip_prefix("rollback-applied-")?
                .parse()
                .ok(),
        ),
        Some(previous) if previous.starts_with("rollback-applied-") => {
            if current.phase == "rolled-back" {
                ("RolledBack", None)
            } else {
                (
                    "RollbackIntent",
                    current.phase.strip_prefix("rollback-intent-")?.parse().ok(),
                )
            }
        }
        _ => return None,
    };
    Some((kind.0.to_owned(), kind.1))
}

fn event_hash(event: &JournalEvent) -> Result<String, JournalError> {
    #[derive(Serialize)]
    struct HashInput<'a> {
        journal_schema_version: u32,
        identity_schema_version: u32,
        threat_model_version: &'a str,
        seq: u64,
        operation_id: &'a str,
        kind: &'a str,
        index: Option<usize>,
        prev_hash: &'a str,
        state: &'a BatchRecord,
    }
    let bytes = serde_json::to_vec(&HashInput {
        journal_schema_version: event.journal_schema_version,
        identity_schema_version: event.identity_schema_version,
        threat_model_version: &event.threat_model_version,
        seq: event.seq,
        operation_id: &event.operation_id,
        kind: &event.kind,
        index: event.index,
        prev_hash: &event.prev_hash,
        state: &event.state,
    })
    .map_err(|_| JournalError::Invalid("BATCH_JOURNAL_CORRUPT".into()))?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// The only journal reconstruction authority. Callers must use this folded
/// state rather than trusting a raw event or snapshot field.
fn fold(events: &[JournalEvent]) -> Result<BatchState, JournalError> {
    if events.is_empty() {
        return Err(JournalError::Invalid("BATCH_JOURNAL_CORRUPT".into()));
    }
    let mut previous: Option<&BatchRecord> = None;
    let mut next_index = 0usize;
    let mut last_hash = String::new();
    for (position, event) in events.iter().enumerate() {
        if event.journal_schema_version != JOURNAL_SCHEMA_VERSION
            || event.identity_schema_version != IDENTITY_SCHEMA_VERSION
            || event.threat_model_version != THREAT_MODEL_VERSION
            || event.seq != position as u64
            || !valid_operation_id(&event.operation_id)
            || !valid_record(&event.state)
            || event.state.operation_id != event.operation_id
            || event.prev_hash != last_hash
            || event_hash(event).map_err(|_| JournalError::RecoveryRequired)? != event.hash
        {
            return Err(JournalError::Invalid("RECOVERY_BLOCKED".into()));
        }
        let (expected_kind, expected_index) = event_kind(previous, &event.state)
            .ok_or_else(|| JournalError::Invalid("RECOVERY_BLOCKED".into()))?;
        if event.kind != expected_kind || event.index != expected_index {
            return Err(JournalError::Invalid("RECOVERY_BLOCKED".into()));
        }
        if let Some(previous) = previous {
            if !validate_record_semantics(Some(previous), &event.state) {
                return Err(JournalError::Invalid("RECOVERY_BLOCKED".into()));
            }
        } else if !validate_record_semantics(None, &event.state) {
            return Err(JournalError::Invalid("RECOVERY_BLOCKED".into()));
        }
        if event.kind == "Intent" {
            next_index = event.index.unwrap_or(next_index);
        } else if event.kind == "Applied" {
            next_index = event.index.unwrap_or(next_index) + 1;
        }
        last_hash = event.hash.clone();
        previous = Some(&event.state);
    }
    let record = previous
        .cloned()
        .ok_or_else(|| JournalError::Invalid("BATCH_JOURNAL_CORRUPT".into()))?;
    Ok(BatchState { record, next_index })
}

fn read_events(path: &Path) -> Result<Vec<JournalEvent>, String> {
    #[cfg(windows)]
    let mut file = {
        let directory = path
            .parent()
            .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
        let (directory_handle, _) = transaction::open_verified_directory(directory)
            .map_err(|_| "BATCH_JOURNAL_CORRUPT".to_string())?;
        transaction::open_relative_regular(&directory_handle, name, false, false)
            .map_err(|_| "BATCH_JOURNAL_CORRUPT".to_string())?
    };
    #[cfg(not(windows))]
    let mut file = File::open(path).map_err(|_| "BATCH_JOURNAL_CORRUPT".to_string())?;
    let metadata = file
        .metadata()
        .map_err(|_| "BATCH_JOURNAL_CORRUPT".to_string())?;
    if !metadata.is_file() || metadata.len() > MAX_JOURNAL_BYTES {
        return Err("BATCH_JOURNAL_CORRUPT".into());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| "BATCH_JOURNAL_CORRUPT".to_string())?;
    let filename_operation = path
        .file_stem()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
    let mut events = Vec::new();
    let mut lines = bytes.split(|byte| *byte == b'\n').peekable();
    while let Some(line) = lines.next() {
        if line.is_empty() {
            if lines.peek().is_some() {
                return Err(if events.is_empty() {
                    "BATCH_JOURNAL_CORRUPT"
                } else {
                    "RECOVERY_REQUIRED"
                }
                .into());
            }
            continue;
        }
        match serde_json::from_slice::<JournalEvent>(line) {
            Ok(event) if event.operation_id == filename_operation => events.push(event),
            Ok(_) => return Err("RECOVERY_BLOCKED".into()),
            Err(_) if lines.peek().is_none() && !events.is_empty() => {
                return Err("RECOVERY_REQUIRED".into())
            }
            Err(_) => return Err("BATCH_JOURNAL_CORRUPT".into()),
        }
    }
    let folded = match fold(&events) {
        Ok(state) => state,
        Err(error) => {
            return Err(if events.is_empty() {
                error.to_string()
            } else {
                "RECOVERY_REQUIRED".into()
            });
        }
    };
    if !folded.record.journal_identity.is_empty() {
        if let Ok(identity) = transaction::query_ntfs_identity(&file) {
            if transaction::identity_string(&identity) != folded.record.journal_identity {
                return Err("RECOVERY_REQUIRED".into());
            }
        }
    }
    Ok(events)
}

fn append_record(directory: &Path, record: &BatchRecord, create: bool) -> Result<(), String> {
    if !valid_record(record) {
        return Err("BATCH_JOURNAL_WRITE_FAILED".into());
    }
    let path = journal_path(directory, &record.operation_id);
    let existing = if create {
        Vec::new()
    } else {
        read_events(&path)?
    };
    let previous = existing.last().map(|event| &event.state);
    let (kind, index) =
        event_kind(previous, record).ok_or_else(|| "BATCH_JOURNAL_WRITE_FAILED".to_string())?;
    let mut event = JournalEvent {
        journal_schema_version: JOURNAL_SCHEMA_VERSION,
        identity_schema_version: IDENTITY_SCHEMA_VERSION,
        threat_model_version: THREAT_MODEL_VERSION.into(),
        seq: existing.len() as u64,
        operation_id: record.operation_id.clone(),
        kind,
        index,
        prev_hash: existing
            .last()
            .map(|event| event.hash.clone())
            .unwrap_or_default(),
        hash: String::new(),
        state: record.clone(),
    };
    #[cfg(windows)]
    let mut file = {
        let (journal_directory, _) = transaction::open_verified_directory(directory)?;
        let file = transaction::open_relative_regular(
            &journal_directory,
            &format!("{}.jsonl", record.operation_id),
            true,
            create,
        )
        .map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())?;
        if !create {
            let mut file = file;
            file.seek(SeekFrom::End(0))
                .map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())?;
            file
        } else {
            file
        }
    };
    #[cfg(not(windows))]
    let mut file = {
        let mut options = OpenOptions::new();
        options.write(true).append(true).create(!create);
        if create {
            options.create_new(true);
        }
        options
            .open(&path)
            .map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())?
    };
    if let Ok(identity) = transaction::query_ntfs_identity(&file) {
        event.state.journal_identity = transaction::identity_string(&identity);
    }
    event.hash = event_hash(&event).map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())?;
    let bytes = serde_json::to_vec(&event).map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())?;
    if file
        .metadata()
        .map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())?
        .len()
        + bytes.len() as u64
        + 1
        > MAX_JOURNAL_BYTES
    {
        return Err("BATCH_JOURNAL_LIMIT".into());
    }
    file.write_all(&bytes)
        .map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())?;
    file.write_all(b"\n")
        .map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())?;
    file.sync_all()
        .map_err(|_| "BATCH_JOURNAL_WRITE_FAILED".to_string())
}

fn read_record(path: &Path) -> Result<BatchRecord, String> {
    let events = read_events(path)?;
    fold(&events)
        .map(|state| state.record)
        .map_err(|error| error.to_string())
}

fn parse_batch_journal(path: &Path) -> Result<ParsedBatchJournal, String> {
    if let Ok(record) = read_record(path) {
        return Ok(ParsedBatchJournal::Current(record));
    }
    match parse_exact_legacy_record(path) {
        Ok(record) => Ok(ParsedBatchJournal::LegacyPreparedV1(record)),
        Err(_) => Err("BATCH_JOURNAL_CORRUPT".into()),
    }
}

fn read_marker(path: &Path) -> Result<LegacyCloseMarker, String> {
    #[cfg(windows)]
    let mut file = transaction::open_verified_regular(path)
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?
        .0;
    #[cfg(not(windows))]
    let mut file = {
        let metadata = fs::symlink_metadata(path).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        if metadata.file_type().is_symlink() {
            return Err("RECOVERY_BLOCKED".into());
        }
        File::open(path).map_err(|_| "RECOVERY_BLOCKED".to_string())?
    };
    let metadata = file
        .metadata()
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if !metadata.is_file() || !metadata.permissions().readonly() || metadata.len() > 16 * 1024 {
        return Err("RECOVERY_BLOCKED".into());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut bytes)
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    serde_json::from_slice(&bytes).map_err(|_| "RECOVERY_BLOCKED".into())
}

fn marker_matches_artifact(
    marker: &LegacyCloseMarker,
    artifact: &LegacyArtifact,
    target_evidence_digest: &str,
) -> bool {
    marker.schema_version == LEGACY_CLOSE_SCHEMA_VERSION
        && marker.operation_id == artifact.record.operation_id
        && marker.classification == LEGACY_CLOSE_CLASSIFICATION
        && marker.legacy_journal_sha256 == artifact.sha256
        && marker.legacy_journal_filesystem_identity == artifact.filesystem_identity
        && marker.legacy_journal_size == artifact.size
        && marker.root_identity == artifact.record.root_identity
        && marker.target_evidence_digest == target_evidence_digest
        && marker.identity_schema_version == IDENTITY_SCHEMA_VERSION
        && marker.threat_model_version == LEGACY_CLOSE_THREAT_MODEL_VERSION
        && valid_digest(&marker.legacy_journal_sha256)
        && valid_digest(&marker.target_evidence_digest)
        && valid_text(&marker.legacy_journal_filesystem_identity, 4096)
}

fn write_legacy_close_marker(
    directory: &Path,
    artifact: &LegacyArtifact,
    target_evidence_digest: &str,
) -> Result<LegacyCloseMarker, String> {
    if !valid_digest(&artifact.sha256)
        || !valid_digest(target_evidence_digest)
        || artifact.filesystem_identity.is_empty()
    {
        return Err("RECOVERY_BLOCKED".into());
    }
    let marker = LegacyCloseMarker {
        schema_version: LEGACY_CLOSE_SCHEMA_VERSION,
        operation_id: artifact.record.operation_id.clone(),
        classification: LEGACY_CLOSE_CLASSIFICATION.into(),
        legacy_journal_sha256: artifact.sha256.clone(),
        legacy_journal_filesystem_identity: artifact.filesystem_identity.clone(),
        legacy_journal_size: artifact.size,
        root_identity: artifact.record.root_identity.clone(),
        target_evidence_digest: target_evidence_digest.into(),
        identity_schema_version: IDENTITY_SCHEMA_VERSION,
        threat_model_version: LEGACY_CLOSE_THREAT_MODEL_VERSION.into(),
    };
    let bytes = serde_json::to_vec(&marker).map_err(|_| "LEGACY_CLOSE_WRITE_FAILED".to_string())?;
    let name = legacy_marker_name(&artifact.record.operation_id);
    let (directory_handle, _) = transaction::open_verified_directory(directory)
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    let mut file = transaction::open_relative_regular(&directory_handle, &name, true, true)
        .map_err(|_| "LEGACY_CLOSE_ALREADY_EXISTS_OR_WRITE_FAILED".to_string())?;
    file.write_all(&bytes)
        .and_then(|_| file.flush())
        .and_then(|_| file.sync_all())
        .map_err(|_| "LEGACY_CLOSE_WRITE_FAILED".to_string())?;
    file.seek(SeekFrom::Start(0))
        .map_err(|_| "LEGACY_CLOSE_READBACK_FAILED".to_string())?;
    let mut readback = Vec::with_capacity(bytes.len());
    file.read_to_end(&mut readback)
        .map_err(|_| "LEGACY_CLOSE_READBACK_FAILED".to_string())?;
    if readback != bytes {
        return Err("LEGACY_CLOSE_READBACK_FAILED".into());
    }
    let mut permissions = file
        .metadata()
        .map_err(|_| "LEGACY_CLOSE_WRITE_FAILED".to_string())?
        .permissions();
    permissions.set_readonly(true);
    file.set_permissions(permissions)
        .and_then(|_| file.sync_all())
        .map_err(|_| "LEGACY_CLOSE_WRITE_FAILED".to_string())?;
    if !marker_matches_artifact(&marker, artifact, target_evidence_digest) {
        return Err("LEGACY_CLOSE_WRITE_VERIFICATION_FAILED".into());
    }
    Ok(marker)
}

fn discover_legacy_close_candidate(
    directory: &Path,
    conflicting_incomplete_journal: bool,
) -> Result<Option<LegacyCloseCandidate>, String> {
    let mut legacy = Vec::new();
    let mut marker_names = HashSet::new();
    let entries = fs::read_dir(directory).map_err(|_| "BATCH_STATE_UNSAFE".to_string())?;
    for (index, entry) in entries.enumerate() {
        if index >= 64 {
            return Err("BATCH_JOURNAL_LIMIT".into());
        }
        let entry = entry.map_err(|_| "BATCH_STATE_UNSAFE".to_string())?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name
            .to_ascii_lowercase()
            .ends_with(&LEGACY_CLOSE_SUFFIX.to_ascii_lowercase())
        {
            marker_names.insert(name);
            continue;
        }
        if path.extension().and_then(|value| value.to_str()) != Some("jsonl") {
            continue;
        }
        match parse_batch_journal(&path)? {
            ParsedBatchJournal::Current(_) => {
                // Current event-envelope journals are not legacy artifacts.
            }
            ParsedBatchJournal::LegacyPreparedV1(record) => {
                legacy.push(legacy_artifact(&path, record)?);
            }
        }
    }
    for marker_name in marker_names {
        let operation_id = marker_name
            .strip_suffix(LEGACY_CLOSE_SUFFIX)
            .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
        if !valid_operation_id(operation_id)
            || !legacy
                .iter()
                .any(|artifact| artifact.record.operation_id == operation_id)
        {
            return Err("RECOVERY_BLOCKED".into());
        }
    }
    if legacy.len() > 1 {
        return Err("RECOVERY_BLOCKED".into());
    }
    let Some(artifact) = legacy.pop() else {
        return Ok(None);
    };
    let marker_path = legacy_marker_path(directory, &artifact.record.operation_id);
    match fs::symlink_metadata(&marker_path) {
        Ok(_) => {
            let marker = read_marker(&marker_path)?;
            // A valid close is historical and must not be reopened. Its
            // target evidence is intentionally not recomputed after close.
            if marker.schema_version != LEGACY_CLOSE_SCHEMA_VERSION
                || marker.operation_id != artifact.record.operation_id
                || marker.classification != LEGACY_CLOSE_CLASSIFICATION
                || marker.legacy_journal_sha256 != artifact.sha256
                || marker.legacy_journal_filesystem_identity != artifact.filesystem_identity
                || marker.legacy_journal_size != artifact.size
                || marker.root_identity != artifact.record.root_identity
                || marker.identity_schema_version != IDENTITY_SCHEMA_VERSION
                || marker.threat_model_version != LEGACY_CLOSE_THREAT_MODEL_VERSION
                || !valid_digest(&marker.target_evidence_digest)
            {
                return Err("RECOVERY_BLOCKED".into());
            }
            return Ok(None);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err("RECOVERY_BLOCKED".into()),
    }
    classify_legacy_prepared_no_mutation(
        &artifact.record,
        directory,
        1,
        conflicting_incomplete_journal,
    )?;
    let target_evidence_digest = fresh_legacy_target_evidence(&artifact.record)?;
    let approval_digest = legacy_approval_digest(&artifact, &target_evidence_digest)?;
    Ok(Some(LegacyCloseCandidate {
        artifact,
        target_evidence_digest,
        approval_digest,
    }))
}

fn incomplete_records(directory: &Path) -> Result<Vec<BatchRecord>, String> {
    let mut records = Vec::new();
    let entries = fs::read_dir(directory).map_err(|_| "BATCH_STATE_UNSAFE".to_string())?;
    for (index, entry) in entries.enumerate() {
        if index >= 64 {
            return Err("BATCH_JOURNAL_LIMIT".into());
        }
        let entry = entry.map_err(|_| "BATCH_STATE_UNSAFE".to_string())?;
        if entry.path().extension().and_then(|value| value.to_str()) != Some("jsonl") {
            continue;
        }
        let record = match parse_batch_journal(&entry.path())? {
            ParsedBatchJournal::Current(record) => record,
            ParsedBatchJournal::LegacyPreparedV1(_) => continue,
        };
        if record.phase != "rolled-back"
            && (record.phase != "committed"
                || record
                    .targets
                    .iter()
                    .any(|target| !target.applied || !target.backup_verified))
        {
            records.push(record);
        }
    }
    if records.len() > 1 {
        return Err("MULTIPLE_INCOMPLETE_BATCHES".into());
    }
    Ok(records)
}

fn normalize_ref(value: &str) -> String {
    value.replace('/', "\\")
}

fn is_direct_manual_pak_ref(value: &str, direction: &str) -> bool {
    let normalized = normalize_ref(value);
    let prefix = "Pal\\Content\\Paks\\";
    if normalized.len() < prefix.len() {
        return false;
    }
    let Some(head) = normalized.get(..prefix.len()) else {
        return false;
    };
    if !head.eq_ignore_ascii_case(prefix) {
        return false;
    }
    let Some(name) = normalized.get(prefix.len()..) else {
        return false;
    };
    if name.is_empty()
        || name.contains('\\')
        || name.contains('/')
        || name.eq_ignore_ascii_case("Pal-Windows.pak")
        || name.eq_ignore_ascii_case("Pal-Windows.pak.disabled")
    {
        return false;
    }
    match direction {
        "disable" => {
            name.to_ascii_lowercase().ends_with(".pak")
                && !name.to_ascii_lowercase().ends_with(".pak.disabled")
        }
        "enable" => {
            name.to_ascii_lowercase().ends_with(".pak.disabled")
                && !name
                    .to_ascii_lowercase()
                    .ends_with(".pak.disabled.disabled")
        }
        _ => false,
    }
}

fn destination_for(source: &str, direction: &str) -> Option<String> {
    if !is_direct_manual_pak_ref(source, direction) {
        return None;
    }
    Some(if direction == "disable" {
        format!("{source}.disabled")
    } else {
        source[..source.len() - ".disabled".len()].to_owned()
    })
}

fn candidate_ids(
    result: &crate::ScanResult,
    request: &PrepareManualPakBatchRequest,
) -> Result<Vec<String>, String> {
    if request.selection_mode == "allEligible" {
        if !request.selected_item_ids.is_empty() {
            return Err("SELECTION_MODE_MISMATCH".into());
        }
        return Ok(result
            .inventory
            .items
            .iter()
            .filter(|item| {
                item.technology_candidate == "manual-pak"
                    && is_direct_manual_pak_ref(&item.relative_path, &request.requested_action)
            })
            .map(|item| item.id.clone())
            .collect());
    }
    if request.selection_mode != "selected"
        || request.selected_item_ids.is_empty()
        || request.selected_item_ids.len() > MAX_SELECTED_ITEMS
    {
        return Err("INVALID_SELECTION".into());
    }
    let mut unique = HashSet::new();
    for id in &request.selected_item_ids {
        if !valid_text(id, 512) || !unique.insert(id) {
            return Err("DUPLICATE_OR_INVALID_SELECTION".into());
        }
    }
    Ok(request.selected_item_ids.clone())
}

fn fresh_targets(
    root: &str,
    request: &PrepareManualPakBatchRequest,
) -> Result<BatchRecord, String> {
    if request.requested_action != "disable" && request.requested_action != "enable" {
        return Err("INVALID_ACTION".into());
    }
    if !valid_text(root, 32_768) {
        return Err("INVALID_REQUEST".into());
    }
    let root_path = PathBuf::from(root);
    let (_, root_identity) = transaction::open_verified_directory(&root_path)?;
    let paks_path = root_path.join("Pal").join("Content").join("Paks");
    let (_, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    let mut ancestor_identities = Vec::new();
    for ancestor in root_path.ancestors() {
        let (_, identity) = transaction::open_verified_directory(ancestor)?;
        ancestor_identities.push(transaction::identity_string(&identity));
    }
    let result = scan_steam_client(ScanRequest {
        candidate_root: root.into(),
    })?;
    if !result.complete || !result.inventory.complete {
        return Err("BATCH_SCAN_INCOMPLETE".into());
    }
    let ids = candidate_ids(&result, request)?;
    if ids.is_empty() || ids.len() > MAX_SELECTED_ITEMS {
        return Err("INVALID_SELECTION".into());
    }
    let mut targets = Vec::with_capacity(ids.len());
    let mut sources = HashSet::new();
    let mut destinations = HashSet::new();
    let mut observed_root_identity = None;
    for id in ids {
        let evidence = if request.requested_action == "enable" {
            observe_manual_pak_enable_candidate(root, &id)?
        } else {
            observe_manual_pak_candidate(root, &id)?
        };
        let source = normalize_ref(&evidence.source_ref);
        let destination = normalize_ref(&evidence.destination_ref);
        if !is_direct_manual_pak_ref(&source, &request.requested_action)
            || !sources.insert(source.to_ascii_lowercase())
            || !destinations.insert(destination.to_ascii_lowercase())
            || source.eq_ignore_ascii_case(&destination)
        {
            return Err("AMBIGUOUS_OR_COLLIDING_TARGET".into());
        }
        if let Some(identity) = &observed_root_identity {
            if identity != &evidence.root_identity {
                return Err("ROOT_IDENTITY_CHANGED".into());
            }
        } else {
            observed_root_identity = Some(evidence.root_identity.clone());
        }
        let source_path = target_path(&root_path, &source)?;
        let (source_handle, source_identity) = transaction::open_verified_regular(&source_path)?;
        let mut source_for_digest = source_handle
            .try_clone()
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        let source_digest = transaction::digest_handle(&mut source_for_digest)
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        targets.push(BatchTarget {
            source_ref: source,
            destination_ref: normalize_ref(
                &destination_for(&evidence.source_ref, &request.requested_action)
                    .ok_or_else(|| "UNSUPPORTED_SOURCE".to_string())?,
            ),
            source_identity: transaction::identity_string(&source_identity),
            source_byte_size: evidence.source_byte_size,
            source_last_write_time: evidence.source_last_write_time,
            source_digest: hex_digest(&source_digest),
            backup_digest: String::new(),
            backup_verified: false,
            applied: false,
        });
    }
    Ok(BatchRecord {
        version: "palguard.manual-pak-batch.v1".into(),
        operation_id: next_operation_id(),
        root_ref: root.into(),
        direction: request.requested_action.clone(),
        root_identity: transaction::identity_string(&root_identity),
        paks_identity: transaction::identity_string(&paks_identity),
        state_identity: String::new(),
        backup_directory_identity: String::new(),
        journal_identity: String::new(),
        ancestor_identities,
        targets,
        phase: "prepared".into(),
    })
}

fn target_path(root: &Path, reference: &str) -> Result<PathBuf, String> {
    if !root.is_absolute()
        || !is_direct_manual_pak_ref(reference, "disable")
            && !is_direct_manual_pak_ref(reference, "enable")
    {
        return Err("PATH_UNSAFE".into());
    }
    let prefix = "Pal\\Content\\Paks\\";
    if reference.len() < prefix.len() {
        return Err("PATH_UNSAFE".into());
    }
    let head = reference
        .get(..prefix.len())
        .ok_or_else(|| "PATH_UNSAFE".to_string())?;
    if !head.eq_ignore_ascii_case(prefix) {
        return Err("PATH_UNSAFE".into());
    }
    let suffix = reference
        .get(prefix.len()..)
        .ok_or_else(|| "PATH_UNSAFE".to_string())?;
    if suffix.contains(['\\', '/', ':']) || suffix.is_empty() {
        return Err("PATH_UNSAFE".into());
    }
    let path = root.join("Pal").join("Content").join("Paks").join(suffix);
    let parent = path.parent().ok_or_else(|| "PATH_UNSAFE".to_string())?;
    if let Ok(metadata) = fs::symlink_metadata(parent) {
        if is_reparse(&metadata) || !metadata.is_dir() {
            return Err("PATH_UNSAFE".into());
        }
    }
    Ok(path)
}

#[cfg(test)]
fn digest(path: &Path) -> Result<[u8; 32], String> {
    let mut file = File::open(path).map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(hasher.finalize().into())
}

#[cfg(windows)]
struct HeldBatchTarget {
    source: File,
    backup: File,
    source_name: String,
    destination_name: String,
    identity: transaction::NtfsFileIdentity,
}

#[cfg(windows)]
struct HeldBatch {
    paks_directory: File,
    backup_directory: File,
    targets: Vec<HeldBatchTarget>,
}

#[cfg(windows)]
fn leaf_name(reference: &str) -> Result<&str, String> {
    reference
        .rsplit_once('\\')
        .map(|(_, name)| name)
        .filter(|name| !name.is_empty() && !name.contains(['\\', '/', ':']))
        .ok_or_else(|| "PATH_UNSAFE".to_string())
}

#[cfg(windows)]
fn acquire_held_batch(record: &BatchRecord, directory: &Path) -> Result<HeldBatch, String> {
    let root = PathBuf::from(&record.root_ref);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let (paks_directory, paks_identity) = transaction::open_verified_directory(&paks_path)?;
    if transaction::identity_string(&paks_identity) != record.paks_identity {
        return Err("PAKS_IDENTITY_CHANGED".into());
    }
    let (root_handle, root_identity) = transaction::open_verified_directory(&root)?;
    if transaction::identity_string(&root_identity) != record.root_identity {
        return Err("ROOT_IDENTITY_CHANGED".into());
    }
    drop(root_handle);

    // This loop is intentionally completed before the backup directory is
    // created or any target is written. One busy target therefore stops the
    // complete batch before apply.
    let mut targets = Vec::with_capacity(record.targets.len());
    for target in &record.targets {
        let source_name = leaf_name(&target.source_ref)?.to_owned();
        let destination_name = leaf_name(&target.destination_ref)?.to_owned();
        let source =
            transaction::open_relative_regular(&paks_directory, &source_name, false, false)
                .map_err(|_| format!("FILE_BUSY_OR_IN_USE:{}", target.source_ref))?;
        let identity = transaction::query_ntfs_identity(&source)
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        let metadata = source
            .metadata()
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        if transaction::identity_string(&identity) != target.source_identity
            || metadata.len() != target.source_byte_size
        {
            return Err(format!(
                "TARGET_CHANGED_SINCE_PREVIEW:{}",
                target.source_ref
            ));
        }
        let mut digest_source = source
            .try_clone()
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        let digest = transaction::digest_handle(&mut digest_source)
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        if hex_digest(&digest) != target.source_digest {
            return Err(format!(
                "TARGET_CHANGED_SINCE_PREVIEW:{}",
                target.source_ref
            ));
        }
        targets.push((source, source_name, destination_name, identity));
    }
    let backup_directory_path = directory.join(format!("{}-backup", record.operation_id));
    fs::create_dir(&backup_directory_path).map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
    let (backup_directory, backup_identity) =
        transaction::open_verified_directory(&backup_directory_path)?;
    if !record.backup_directory_identity.is_empty()
        && transaction::identity_string(&backup_identity) != record.backup_directory_identity
    {
        return Err("BACKUP_IDENTITY_CHANGED".into());
    }
    let mut held = Vec::with_capacity(targets.len());
    for (index, (source, source_name, destination_name, identity)) in
        targets.into_iter().enumerate()
    {
        let backup = transaction::open_relative_regular(
            &backup_directory,
            &format!("{index}.bin"),
            true,
            true,
        )
        .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
        held.push(HeldBatchTarget {
            source,
            backup,
            source_name,
            destination_name,
            identity,
        });
    }
    Ok(HeldBatch {
        paks_directory,
        backup_directory,
        targets: held,
    })
}

#[cfg(windows)]
fn backup_verification_matches(
    target: &BatchTarget,
    copied: &transaction::CopyStats,
    backup_size: u64,
    backup_digest: &[u8; 32],
    backup_identity: &transaction::NtfsFileIdentity,
    backup_directory_identity: &transaction::NtfsFileIdentity,
) -> bool {
    copied.bytes_copied == target.source_byte_size
        && backup_size == target.source_byte_size
        && copied.digest == *backup_digest
        && hex_digest(backup_digest) == target.source_digest
        && backup_identity.volume_serial == backup_directory_identity.volume_serial
}

#[cfg(windows)]
fn backup_all(
    record: &mut BatchRecord,
    directory: &Path,
    held: &mut HeldBatch,
) -> Result<(), String> {
    let _backup_directory_authority = &held.backup_directory;
    let backup_directory_identity = transaction::query_ntfs_identity(&held.backup_directory)
        .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
    for (index, (target, held_target)) in
        record.targets.iter_mut().zip(&mut held.targets).enumerate()
    {
        let copied = transaction::copy_handle(&mut held_target.source, &mut held_target.backup)
            .map_err(|_| "BACKUP_CREATE_FAILED".to_string())?;
        held_target
            .backup
            .sync_all()
            .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
        let backup_size = held_target
            .backup
            .metadata()
            .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?
            .len();
        let backup_digest = transaction::digest_handle(&mut held_target.backup)
            .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
        let backup_identity = transaction::query_ntfs_identity(&held_target.backup)
            .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
        if !backup_verification_matches(
            target,
            &copied,
            backup_size,
            &backup_digest,
            &backup_identity,
            &backup_directory_identity,
        ) {
            return Err("BACKUP_VERIFY_FAILED".into());
        }
        target.backup_digest = hex_digest(&backup_digest);
        target.backup_verified = true;
        let _ = index;
    }
    let backup_path = directory.join(format!("{}-backup", record.operation_id));
    let (_, identity) = transaction::open_verified_directory(&backup_path)?;
    record.backup_directory_identity = transaction::identity_string(&identity);
    record.phase = "backup-verified".into();
    append_record(directory, record, false)
}

#[cfg(not(windows))]
struct HeldBatch;

#[cfg(not(windows))]
fn acquire_held_batch(_record: &BatchRecord, _directory: &Path) -> Result<HeldBatch, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(not(windows))]
fn backup_all(
    _record: &mut BatchRecord,
    _directory: &Path,
    _held: &mut HeldBatch,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn rollback_held(
    record: &mut BatchRecord,
    directory: &Path,
    held: &mut HeldBatch,
) -> Result<(), String> {
    record.phase = "rolling-back".into();
    append_record(directory, record, false)?;
    for index in (0..record.targets.len()).rev() {
        if !record.targets[index].applied {
            continue;
        }
        record.phase = format!("rollback-intent-{index}");
        append_record(directory, record, false)?;
        if let Some(blocker) = process_blocker() {
            return Err(blocker);
        }
        let target = &record.targets[index];
        let held_target = &held.targets[index];
        let identity = transaction::query_ntfs_identity(&held_target.source)
            .map_err(|_| "ROLLBACK_AUTHORITY_MISMATCH".to_string())?;
        if identity != held_target.identity
            || transaction::identity_string(&identity) != target.source_identity
        {
            return Err("ROLLBACK_AUTHORITY_MISMATCH".into());
        }
        if let Some(blocker) = process_blocker() {
            return Err(blocker);
        }
        transaction::rename_held_source_no_replace(
            &held_target.source,
            &held.paks_directory,
            &held_target.source_name,
        )
        .map_err(|_| "ROLLBACK_FAILED".to_string())?;
        if transaction::query_ntfs_identity(&held_target.source)
            .map_err(|_| "ROLLBACK_FAILED".to_string())?
            != held_target.identity
        {
            return Err("ROLLBACK_FAILED".into());
        }
        let post_name = transaction::file_name_info(&held_target.source)
            .map_err(|_| "ROLLBACK_FAILED".to_string())?;
        if !post_name
            .rsplit_once('\\')
            .map(|(_, name)| name.eq_ignore_ascii_case(&held_target.source_name))
            .unwrap_or(false)
        {
            return Err("ROLLBACK_FAILED".into());
        }
        record.targets[index].applied = false;
        record.phase = format!("rollback-applied-{index}");
        append_record(directory, record, false)?;
    }
    record.phase = "rolled-back".into();
    #[cfg(test)]
    if !journal_path(directory, &record.operation_id).exists() {
        return Ok(());
    }
    append_record(directory, record, false)
}

#[cfg(not(windows))]
fn rollback_held(
    _record: &mut BatchRecord,
    _directory: &Path,
    _held: &mut HeldBatch,
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn rollback_recovery_by_id(record: &mut BatchRecord, directory: &Path) -> Result<(), String> {
    let root = PathBuf::from(&record.root_ref);
    let paks_path = root.join("Pal").join("Content").join("Paks");
    let (paks_directory, paks_identity) = transaction::open_verified_directory(&paks_path)
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if transaction::identity_string(&paks_identity) != record.paks_identity {
        return Err("RECOVERY_BLOCKED".into());
    }
    let (_, root_identity) =
        transaction::open_verified_directory(&root).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if transaction::identity_string(&root_identity) != record.root_identity {
        return Err("RECOVERY_BLOCKED".into());
    }
    let actual_ancestors = root
        .ancestors()
        .map(transaction::open_verified_directory)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if actual_ancestors.len() != record.ancestor_identities.len()
        || actual_ancestors
            .iter()
            .zip(&record.ancestor_identities)
            .any(|((_, identity), expected)| transaction::identity_string(identity) != *expected)
    {
        return Err("RECOVERY_BLOCKED".into());
    }
    let state_directory = directory
        .parent()
        .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
    let (_, state_identity) = transaction::open_verified_directory(state_directory)
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if transaction::identity_string(&state_identity) != record.state_identity {
        return Err("RECOVERY_BLOCKED".into());
    }
    let backup_path = directory.join(format!("{}-backup", record.operation_id));
    if !record.backup_directory_identity.is_empty() {
        let (_, backup_identity) = transaction::open_verified_directory(&backup_path)
            .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        if transaction::identity_string(&backup_identity) != record.backup_directory_identity {
            return Err("RECOVERY_BLOCKED".into());
        }
    }
    if !record.journal_identity.is_empty() {
        let journal_path = journal_path(directory, &record.operation_id);
        let journal_name = journal_path
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
        let (journal_directory, _) = transaction::open_verified_directory(directory)
            .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let journal_file =
            transaction::open_relative_regular(&journal_directory, journal_name, false, false)
                .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let journal_identity = transaction::query_ntfs_identity(&journal_file)
            .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        if transaction::identity_string(&journal_identity) != record.journal_identity {
            return Err("RECOVERY_BLOCKED".into());
        }
    }

    let pending_intent = record
        .phase
        .strip_prefix("apply-intent-")
        .and_then(|value| value.parse::<usize>().ok());
    let rollback_started = record.phase == "rolling-back"
        || record.phase.starts_with("rollback-intent-")
        || record.phase.starts_with("rollback-applied-");
    if record.phase != "rolling-back"
        && !record.phase.starts_with("rollback-")
        && record.phase != "rolled-back"
    {
        record.phase = "rolling-back".into();
        append_record(directory, record, false)?;
    }

    // Reacquire every applied object by its persisted identity before any
    // rollback rename. A missing/reused FileId or wrong current name blocks
    // the complete recovery batch without touching the filesystem.
    let paks_directory_name =
        transaction::file_name_info(&paks_directory).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if paks_directory_name.is_empty() {
        return Err("RECOVERY_BLOCKED".into());
    }
    let paks_directory_name = paks_directory_name.trim_end_matches('\\');
    let mut held = Vec::new();
    for (index, target) in record.targets.iter().enumerate() {
        if !target.applied && pending_intent != Some(index) {
            continue;
        }
        let identity = transaction::identity_from_string(&target.source_identity)
            .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let file = transaction::open_file_by_id(&root, &identity)
            .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let metadata = file
            .metadata()
            .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let mut digest_file = file
            .try_clone()
            .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let digest = transaction::digest_handle(&mut digest_file)
            .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        if !valid_digest(&target.source_digest)
            || metadata.len() != target.source_byte_size
            || hex_digest(&digest) != target.source_digest
        {
            return Err("RECOVERY_BLOCKED".into());
        }
        let name =
            transaction::file_name_info(&file).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let expected_destination = format!(
            r"{}\{}",
            paks_directory_name,
            leaf_name(&target.destination_ref)?
        );
        let expected_source = format!(
            r"{}\{}",
            paks_directory_name,
            leaf_name(&target.source_ref)?
        );
        let is_destination = name.eq_ignore_ascii_case(&expected_destination);
        let is_source = name.eq_ignore_ascii_case(&expected_source);
        if !is_destination && !is_source {
            return Err("RECOVERY_BLOCKED".into());
        }
        let needs_rename = if target.applied && is_source {
            // A crash can occur after the held-handle reverse rename but
            // before rollback-applied-{index} is durable. The identity,
            // creation time, size, digest, and current source name still
            // prove the same object; only this interrupted rollback state may
            // close without another rename.
            if !rollback_started {
                return Err("RECOVERY_BLOCKED".into());
            }
            let destination = target_path(&root, &target.destination_ref)?;
            match fs::symlink_metadata(destination) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err("RECOVERY_BLOCKED".into()),
            }
            false
        } else if is_destination {
            true
        } else {
            continue;
        };
        held.push((
            index,
            file,
            leaf_name(&target.source_ref)?.to_owned(),
            identity,
            needs_rename,
        ));
    }
    held.sort_by(|left, right| right.0.cmp(&left.0));
    for (index, file, source_name, expected_identity, needs_rename) in held {
        if record.phase == "rolling-back" || record.phase.starts_with("rollback-applied-") {
            record.phase = format!("rollback-intent-{index}");
            append_record(directory, record, false)?;
        }
        if let Some(blocker) = process_blocker() {
            return Err(blocker);
        }
        if needs_rename {
            transaction::rename_held_source_no_replace(&file, &paks_directory, &source_name)
                .map_err(|_| "ROLLBACK_FAILED".to_string())?;
        }
        if transaction::query_ntfs_identity(&file).map_err(|_| "ROLLBACK_FAILED".to_string())?
            != expected_identity
        {
            return Err("ROLLBACK_FAILED".into());
        }
        let post_name =
            transaction::file_name_info(&file).map_err(|_| "ROLLBACK_FAILED".to_string())?;
        if !post_name
            .rsplit_once('\\')
            .map(|(_, actual)| actual.eq_ignore_ascii_case(&source_name))
            .unwrap_or(false)
        {
            return Err("ROLLBACK_FAILED".into());
        }
        record.targets[index].applied = false;
        record.phase = format!("rollback-applied-{index}");
        append_record(directory, record, false)?;
    }
    record.phase = "rolled-back".into();
    #[cfg(test)]
    if !journal_path(directory, &record.operation_id).exists() {
        return Ok(());
    }
    append_record(directory, record, false)
}

#[cfg(not(windows))]
fn rollback_recovery_by_id(_record: &mut BatchRecord, _directory: &Path) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

fn mark_empty_rollback(record: &mut BatchRecord, directory: &Path) -> Result<(), String> {
    record.phase = "rolling-back".into();
    append_record(directory, record, false)?;
    record.phase = "rolled-back".into();
    append_record(directory, record, false)
}

#[cfg(test)]
fn compare_target(
    root: &str,
    expected_root_identity: &str,
    target: &BatchTarget,
    direction: &str,
) -> Result<(), String> {
    let evidence = if direction == "enable" {
        observe_manual_pak_enable_candidate(
            root,
            &format!("manual-pak:{}", target.source_ref.to_ascii_lowercase()),
        )?
    } else {
        observe_manual_pak_candidate(
            root,
            &format!("manual-pak:{}", target.source_ref.to_ascii_lowercase()),
        )?
    };
    if !same_windows_ref(&evidence.source_ref, &target.source_ref)
        || !same_windows_ref(&evidence.destination_ref, &target.destination_ref)
        || evidence.root_identity != expected_root_identity
        || evidence.source_identity != target.source_identity
        || evidence.source_byte_size != target.source_byte_size
        || evidence.source_last_write_time != target.source_last_write_time
    {
        return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
    }
    Ok(())
}

fn hex_digest(value: &[u8; 32]) -> String {
    value.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
fn rollback(root: &Path, record: &mut BatchRecord, directory: &Path) -> Result<(), String> {
    for index in (0..record.targets.len()).rev() {
        let target = &record.targets[index];
        if !cfg!(test) {
            if let Some(blocker) = process_blocker() {
                return Err(blocker);
            }
        }
        let source = target_path(root, &target.source_ref)?;
        let destination = target_path(root, &target.destination_ref)?;
        let source_present = fs::symlink_metadata(&source).is_ok();
        let destination_present = fs::symlink_metadata(&destination).is_ok();
        if !target.applied {
            compare_target(
                &record.root_ref,
                &record.root_identity,
                target,
                &record.direction,
            )?;
        }
        if target.applied && !source_present && destination_present {
            let backup = directory
                .join(format!("{}-backup", record.operation_id))
                .join(format!("{index}.bin"));
            if !target.backup_verified
                || target.backup_digest.is_empty()
                || hex_digest(&digest(&backup)?) != target.backup_digest
                || hex_digest(&digest(&destination)?) != target.backup_digest
            {
                return Err("BACKUP_INTEGRITY_FAILED".into());
            }
            transaction::rename_bound_no_replace(
                root,
                &destination,
                &source,
                &backup,
                &target.backup_digest,
            )?;
        } else if target.applied && (!source_present || destination_present) {
            return Err("ROLLBACK_FAILED".into());
        }
        record.targets[index].applied = false;
    }
    record.phase = "rolled-back".into();
    #[cfg(test)]
    if !journal_path(directory, &record.operation_id).exists() {
        return Ok(());
    }
    append_record(directory, record, false)
}

fn discover_recovery(directory: &Path) -> Result<Option<BatchRecord>, String> {
    Ok(incomplete_records(directory)?.pop())
}

#[cfg(test)]
pub(crate) fn write_test_unfinished_batch_for_interlock(
    state_directory: &Path,
) -> Result<(), String> {
    let directory = batch_directory(state_directory)?;
    let record = BatchRecord {
        version: "palguard.manual-pak-batch.v1".into(),
        operation_id: next_operation_id(),
        root_ref: "C:\\Pal".into(),
        direction: "disable".into(),
        root_identity: "root".into(),
        paks_identity: "paks".into(),
        state_identity: "state".into(),
        backup_directory_identity: String::new(),
        journal_identity: String::new(),
        ancestor_identities: Vec::new(),
        targets: vec![BatchTarget {
            source_ref: "Pal\\Content\\Paks\\A.pak".into(),
            destination_ref: "Pal\\Content\\Paks\\A.pak.disabled".into(),
            source_identity: "source".into(),
            source_byte_size: 1,
            source_last_write_time: 1,
            source_digest: String::new(),
            backup_digest: String::new(),
            backup_verified: false,
            applied: false,
        }],
        phase: "prepared".into(),
    };
    append_record(&directory, &record, true)
}

pub(crate) fn prepare_manual_pak_batch<R: Runtime>(
    app: &AppHandle<R>,
    state: &ManualPakWriteState,
    request: PrepareManualPakBatchRequest,
) -> Result<ManualPakBatchResponse, String> {
    let state_directory = transaction_state_directory(app)?;
    prepare_manual_pak_batch_at_state(state, request, state_directory)
}

pub(crate) fn prepare_manual_pak_batch_at_state(
    state: &ManualPakWriteState,
    request: PrepareManualPakBatchRequest,
    state_directory: PathBuf,
) -> Result<ManualPakBatchResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if state.single_pending()?
        || state
            .batch_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .batch_install_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .batch_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
        || state
            .logic_mod_uninstall_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())?
            .is_some()
    {
        return Ok(response(
            "blocked",
            "none",
            None,
            &request.requested_action,
            None,
            false,
            vec!["PENDING_ACTION_EXISTS".into()],
        ));
    }
    let _state_boundary = transaction::lock_directories(&[&state_directory])?;
    let directory = batch_directory(&state_directory)?;
    if crate::manual_pak_write::real_recovery_blocks_new_operation(&state_directory)
        || crate::manual_pak_install::has_unfinished_install(&state_directory)?
    {
        return Ok(response(
            "blocked",
            "none",
            None,
            &request.requested_action,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if crate::manual_pak_uninstall::has_unfinished_uninstall(&state_directory)? {
        return Ok(response(
            "blocked",
            "none",
            None,
            &request.requested_action,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if crate::manual_pak_batch_install::has_unfinished_batch_install(&state_directory)? {
        return Ok(response(
            "blocked",
            "none",
            None,
            &request.requested_action,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if crate::manual_pak_batch_uninstall::has_unfinished_batch_uninstall(&state_directory)? {
        return Ok(response(
            "blocked",
            "none",
            None,
            &request.requested_action,
            None,
            false,
            vec!["RECOVERY_BLOCKED".into()],
        ));
    }
    if let Some(blocker) = process_blocker() {
        return Ok(response(
            "blocked",
            "none",
            None,
            &request.requested_action,
            None,
            false,
            vec![blocker],
        ));
    }
    let recovery_candidate = match discover_recovery(&directory) {
        Ok(candidate) => candidate,
        Err(error) => {
            return Ok(response(
                "recovery-required",
                "batch-recovery",
                None,
                &request.requested_action,
                None,
                false,
                vec![error, "RECOVERY_REQUIRED".into()],
            ));
        }
    };
    let legacy_candidate =
        match discover_legacy_close_candidate(&directory, recovery_candidate.is_some()) {
            Ok(candidate) => candidate,
            Err(error) => {
                return Ok(response(
                    "blocked",
                    "none",
                    None,
                    &request.requested_action,
                    None,
                    false,
                    vec![error],
                ));
            }
        };
    if let Some(legacy) = legacy_candidate {
        let operation_id = legacy.artifact.record.operation_id.clone();
        *state
            .batch_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingManualPakBatch {
            operation_id: operation_id.clone(),
            state_directory,
            recovery: false,
            legacy_close: true,
            approval_digest: legacy.approval_digest.clone(),
        });
        return Ok(legacy_response(
            "legacy-close-plan",
            Some(operation_id),
            &legacy.artifact.record,
            true,
            Some(legacy.approval_digest),
            Vec::new(),
        ));
    }
    if let Some(recovery) = recovery_candidate {
        let operation_id = next_operation_id();
        *state
            .batch_pending
            .lock()
            .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingManualPakBatch {
            operation_id: operation_id.clone(),
            state_directory,
            recovery: true,
            legacy_close: false,
            approval_digest: immutable_digest(&recovery)?,
        });
        return Ok(response(
            "recovery-required",
            "batch-recovery",
            Some(operation_id),
            &recovery.direction,
            Some(&recovery),
            true,
            vec!["RECOVERY_REQUIRED".into()],
        ));
    }
    let mut record = fresh_targets(&request.candidate_root, &request)?;
    let (_, state_identity) = transaction::open_verified_directory(&state_directory)?;
    record.state_identity = transaction::identity_string(&state_identity);
    record.operation_id = next_operation_id();
    append_record(&directory, &record, true)?;
    let operation_id = record.operation_id.clone();
    *state
        .batch_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())? = Some(PendingManualPakBatch {
        operation_id: operation_id.clone(),
        state_directory,
        recovery: false,
        legacy_close: false,
        approval_digest: immutable_digest(&record)?,
    });
    Ok(response(
        "prepared",
        "batch",
        Some(operation_id),
        &record.direction,
        Some(&record),
        true,
        Vec::new(),
    ))
}

pub(crate) fn execute_manual_pak_batch(
    state: &ManualPakWriteState,
    request: ExecuteManualPakBatchRequest,
) -> Result<ManualPakBatchResponse, String> {
    let _operation_gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    if !valid_text(&request.operation_id, 96) || !request.approved {
        return Err("APPROVAL_REQUIRED".into());
    }
    let mut batch_pending = state
        .batch_pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_string())?;
    let pending = batch_pending
        .as_ref()
        .ok_or_else(|| "NO_PENDING_BATCH".to_string())?;
    if pending.operation_id != request.operation_id {
        return Err("APPROVAL_BINDING_MISMATCH".into());
    }
    let pending = pending.clone();
    let _state_boundary = transaction::lock_directories(&[&pending.state_directory])?;
    let directory = batch_directory(&pending.state_directory)?;
    if pending.legacy_close {
        let candidate = discover_legacy_close_candidate(&directory, false)?
            .ok_or_else(|| "LEGACY_CLOSE_REPLAY".to_string())?;
        let record = candidate.artifact.record.clone();
        let fresh_digest = fresh_legacy_target_evidence(&record)?;
        let current_artifact = legacy_artifact(
            &candidate.artifact.path,
            parse_exact_legacy_record(&candidate.artifact.path)?,
        )?;
        let approval_digest = legacy_approval_digest(&current_artifact, &fresh_digest)?;
        if current_artifact.sha256 != candidate.artifact.sha256
            || current_artifact.filesystem_identity != candidate.artifact.filesystem_identity
            || current_artifact.size != candidate.artifact.size
            || fresh_digest != candidate.target_evidence_digest
            || approval_digest != request.approval_digest
            || pending.approval_digest != request.approval_digest
        {
            return Err("APPROVAL_BINDING_MISMATCH".into());
        }
        write_legacy_close_marker(&directory, &current_artifact, &fresh_digest)?;
        batch_pending.take();
        return Ok(legacy_response(
            "legacy-closed",
            Some(current_artifact.record.operation_id.clone()),
            &current_artifact.record,
            false,
            None,
            Vec::new(),
        ));
    }
    let path = if pending.recovery {
        None
    } else {
        Some(journal_path(&directory, &pending.operation_id))
    };
    let mut record = if let Some(path) = path {
        read_record(&path)?
    } else {
        discover_recovery(&directory)?.ok_or_else(|| "RECOVERY_JOURNAL_MISSING".to_string())?
    };
    if immutable_digest(&record)? != request.approval_digest
        || pending.approval_digest != request.approval_digest
    {
        return Err("APPROVAL_BINDING_MISMATCH".into());
    }
    batch_pending.take();
    if pending.recovery {
        if let Some(blocker) = process_blocker() {
            return Ok(response(
                "recovery-required",
                "batch-recovery",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                true,
                vec![blocker],
            ));
        }
        return match rollback_recovery_by_id(&mut record, &directory) {
            Ok(()) => Ok(response(
                "recovery-completed",
                "batch-recovery",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                false,
                vec!["RECOVERY_COMPLETED_RESCAN_REQUIRED".into()],
            )),
            Err(error) => Ok(response(
                "recovery-required",
                "batch-recovery",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                false,
                vec![error, "RECOVERY_REQUIRED".into()],
            )),
        };
    }
    if let Some(blocker) = process_blocker() {
        return Ok(response(
            "blocked",
            "batch",
            Some(pending.operation_id),
            &record.direction,
            Some(&record),
            false,
            vec![blocker],
        ));
    }
    let mut held = match acquire_held_batch(&record, &directory) {
        Ok(held) => held,
        Err(error) => {
            let blockers = if error.starts_with("FILE_BUSY_OR_IN_USE:") {
                vec!["FILE_BUSY_OR_IN_USE".to_string(), error]
            } else {
                vec![error]
            };
            return Ok(response(
                "blocked",
                "batch",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                false,
                blockers,
            ));
        }
    };
    if let Err(error) = backup_all(&mut record, &directory, &mut held) {
        let _ = mark_empty_rollback(&mut record, &directory);
        return Ok(response(
            "rolled-back",
            "batch",
            Some(pending.operation_id),
            &record.direction,
            Some(&record),
            false,
            vec![error, "ROLLED_BACK".into()],
        ));
    }
    if let Some(blocker) = process_blocker() {
        let _ = mark_empty_rollback(&mut record, &directory);
        return Ok(response(
            "rolled-back",
            "batch",
            Some(pending.operation_id),
            &record.direction,
            Some(&record),
            false,
            vec![blocker, "ROLLED_BACK".into()],
        ));
    }
    record.phase = "applying".into();
    append_record(&directory, &record, false)?;
    for index in 0..record.targets.len() {
        if let Some(blocker) = process_blocker() {
            let rollback_result = rollback_held(&mut record, &directory, &mut held);
            return Ok(if rollback_result.is_ok() {
                response(
                    "rolled-back",
                    "batch",
                    Some(pending.operation_id),
                    &record.direction,
                    Some(&record),
                    false,
                    vec![blocker, "ROLLED_BACK".into()],
                )
            } else {
                response(
                    "recovery-required",
                    "batch",
                    Some(pending.operation_id),
                    &record.direction,
                    Some(&record),
                    false,
                    vec![blocker, "RECOVERY_REQUIRED".into()],
                )
            });
        }
        let target = &record.targets[index];
        #[cfg(windows)]
        let held_target = &held.targets[index];
        #[cfg(windows)]
        {
            let identity = transaction::query_ntfs_identity(&held_target.source)
                .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
            if identity != held_target.identity
                || transaction::identity_string(&identity) != target.source_identity
            {
                let rollback_result = rollback_held(&mut record, &directory, &mut held);
                return Ok(if rollback_result.is_ok() {
                    response(
                        "rolled-back",
                        "batch",
                        Some(pending.operation_id),
                        &record.direction,
                        Some(&record),
                        false,
                        vec!["TARGET_CHANGED_SINCE_PREVIEW".into(), "ROLLED_BACK".into()],
                    )
                } else {
                    response(
                        "recovery-required",
                        "batch",
                        Some(pending.operation_id),
                        &record.direction,
                        Some(&record),
                        false,
                        vec![
                            "TARGET_CHANGED_SINCE_PREVIEW".into(),
                            "RECOVERY_REQUIRED".into(),
                        ],
                    )
                });
            }
        }
        record.phase = format!("apply-intent-{index}");
        if append_record(&directory, &record, false).is_err() {
            return Ok(response(
                "recovery-required",
                "batch",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                false,
                vec![
                    "BATCH_JOURNAL_WRITE_FAILED".into(),
                    "RECOVERY_REQUIRED".into(),
                ],
            ));
        }
        if let Some(blocker) = process_blocker() {
            let rollback_result = rollback_held(&mut record, &directory, &mut held);
            return Ok(if rollback_result.is_ok() {
                response(
                    "rolled-back",
                    "batch",
                    Some(pending.operation_id),
                    &record.direction,
                    Some(&record),
                    false,
                    vec![blocker, "ROLLED_BACK".into()],
                )
            } else {
                response(
                    "recovery-required",
                    "batch",
                    Some(pending.operation_id),
                    &record.direction,
                    Some(&record),
                    false,
                    vec![blocker, "RECOVERY_REQUIRED".into()],
                )
            });
        }
        #[cfg(windows)]
        let rename_result = transaction::rename_held_source_no_replace(
            &held_target.source,
            &held.paks_directory,
            &held_target.destination_name,
        );
        #[cfg(not(windows))]
        let rename_result: Result<(), std::io::Error> = Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Windows-only",
        ));
        if rename_result.is_err() {
            let rollback_result = rollback_held(&mut record, &directory, &mut held);
            return Ok(if rollback_result.is_ok() {
                response(
                    "rolled-back",
                    "batch",
                    Some(pending.operation_id),
                    &record.direction,
                    Some(&record),
                    false,
                    vec!["APPLY_FAILED".into(), "ROLLED_BACK".into()],
                )
            } else {
                response(
                    "recovery-required",
                    "batch",
                    Some(pending.operation_id),
                    &record.direction,
                    Some(&record),
                    false,
                    vec!["APPLY_FAILED".into(), "RECOVERY_REQUIRED".into()],
                )
            });
        }
        #[cfg(windows)]
        {
            let post_identity = transaction::query_ntfs_identity(&held_target.source)
                .map_err(|_| "APPLY_IDENTITY_VERIFICATION_FAILED".to_string())?;
            let post_name = transaction::file_name_info(&held_target.source)
                .map_err(|_| "APPLY_NAME_VERIFICATION_FAILED".to_string())?;
            if post_identity != held_target.identity
                || !post_name
                    .rsplit_once('\\')
                    .map(|(_, name)| name.eq_ignore_ascii_case(&held_target.destination_name))
                    .unwrap_or(false)
            {
                let rollback_result = rollback_held(&mut record, &directory, &mut held);
                return Ok(if rollback_result.is_ok() {
                    response(
                        "rolled-back",
                        "batch",
                        Some(pending.operation_id),
                        &record.direction,
                        Some(&record),
                        false,
                        vec!["POST_RENAME_IDENTITY_MISMATCH".into(), "ROLLED_BACK".into()],
                    )
                } else {
                    response(
                        "recovery-required",
                        "batch",
                        Some(pending.operation_id),
                        &record.direction,
                        Some(&record),
                        false,
                        vec![
                            "POST_RENAME_IDENTITY_MISMATCH".into(),
                            "RECOVERY_REQUIRED".into(),
                        ],
                    )
                });
            }
        }
        record.targets[index].applied = true;
        record.phase = format!("applied-{index}");
        if append_record(&directory, &record, false).is_err() {
            return Ok(response(
                "recovery-required",
                "batch",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                false,
                vec![
                    "BATCH_JOURNAL_WRITE_FAILED".into(),
                    "RECOVERY_REQUIRED".into(),
                ],
            ));
        }
        record.phase = format!("verified-{index}");
        if append_record(&directory, &record, false).is_err() {
            return Ok(response(
                "recovery-required",
                "batch",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                false,
                vec![
                    "BATCH_JOURNAL_WRITE_FAILED".into(),
                    "RECOVERY_REQUIRED".into(),
                ],
            ));
        }
    }
    record.phase = "verify-all".into();
    append_record(&directory, &record, false)?;
    let post = scan_steam_client(ScanRequest {
        candidate_root: record.root_ref.clone(),
    });
    let verified = post
        .map(|result| {
            result.complete
                && result.inventory.complete
                && record.targets.iter().all(|target| {
                    !result.observations.iter().any(|observation| {
                        observation
                            .relative_path
                            .eq_ignore_ascii_case(&target.source_ref)
                    }) && result.observations.iter().any(|observation| {
                        observation
                            .relative_path
                            .eq_ignore_ascii_case(&target.destination_ref)
                    })
                })
        })
        .unwrap_or(false);
    if !verified {
        let rollback_result = rollback_held(&mut record, &directory, &mut held);
        return Ok(if rollback_result.is_ok() {
            response(
                "rolled-back",
                "batch",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                false,
                vec!["POST_SCAN_MISMATCH".into(), "ROLLED_BACK".into()],
            )
        } else {
            response(
                "recovery-required",
                "batch",
                Some(pending.operation_id),
                &record.direction,
                Some(&record),
                false,
                vec!["POST_SCAN_MISMATCH".into(), "RECOVERY_REQUIRED".into()],
            )
        });
    }
    record.phase = "committed".into();
    append_record(&directory, &record, false)?;
    Ok(response(
        "committed",
        "batch",
        Some(pending.operation_id),
        &record.direction,
        Some(&record),
        false,
        vec![RESIDUAL_PROCESS_START_MICRORACE.into()],
    ))
}

#[tauri::command(rename = "prepare_manual_pak_batch")]
pub(crate) fn prepare_manual_pak_batch_command(
    app: AppHandle,
    state: State<'_, ManualPakWriteState>,
    request: PrepareManualPakBatchRequest,
) -> Result<ManualPakBatchResponse, String> {
    prepare_manual_pak_batch(&app, &state, request)
}

#[tauri::command(rename = "execute_manual_pak_batch")]
pub(crate) fn execute_manual_pak_batch_command(
    state: State<'_, ManualPakWriteState>,
    request: ExecuteManualPakBatchRequest,
) -> Result<ManualPakBatchResponse, String> {
    execute_manual_pak_batch(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_result() -> crate::ScanResult {
        crate::ScanResult {
            version: "test",
            target: "test",
            root_identity: None,
            complete: true,
            observations: Vec::new(),
            diagnostics: Vec::new(),
            limits: crate::ScanLimits {
                max_observations: 0,
                observations_returned: 0,
            },
            inventory: crate::inventory::InventoryResult {
                complete: true,
                items: Vec::new(),
                diagnostics: Vec::new(),
                detectors: Vec::new(),
                relationships: Vec::new(),
            },
        }
    }

    #[cfg(windows)]
    fn backup_fixture() -> (PathBuf, PathBuf, BatchRecord, Vec<Vec<u8>>) {
        let base =
            std::env::temp_dir().join(format!("palguard-pm13-backup-{}", next_operation_id()));
        let root = base.join("root");
        let paks = root.join("Pal").join("Content").join("Paks");
        let state = base.join("state");
        fs::create_dir_all(&paks).expect("fixture paks");
        fs::create_dir_all(&state).expect("fixture state");
        let contents = vec![vec![b'A'; 128 * 1024], b"small-second-target".to_vec()];
        let names = ["A.pak", "B.pak"];
        let mut targets = Vec::new();
        for (name, bytes) in names.iter().zip(&contents) {
            let path = paks.join(name);
            fs::write(&path, bytes).expect("fixture source");
            let (source, identity) =
                transaction::open_verified_regular(&path).expect("fixture source handle");
            let mut digest_source = source.try_clone().expect("fixture digest handle");
            let source_digest =
                transaction::digest_handle(&mut digest_source).expect("fixture source digest");
            targets.push(BatchTarget {
                source_ref: format!("Pal\\Content\\Paks\\{name}"),
                destination_ref: format!("Pal\\Content\\Paks\\{name}.disabled"),
                source_identity: transaction::identity_string(&identity),
                source_byte_size: bytes.len() as u64,
                source_last_write_time: 1,
                source_digest: hex_digest(&source_digest),
                backup_digest: String::new(),
                backup_verified: false,
                applied: false,
            });
        }
        let (_, root_identity) =
            transaction::open_verified_directory(&root).expect("fixture root handle");
        let (_, paks_identity) =
            transaction::open_verified_directory(&paks).expect("fixture paks handle");
        let (_, state_identity) =
            transaction::open_verified_directory(&state).expect("fixture state handle");
        let ancestor_identities = root
            .ancestors()
            .map(|ancestor| {
                transaction::open_verified_directory(ancestor).expect("fixture ancestor")
            })
            .map(|(_, identity)| transaction::identity_string(&identity))
            .collect();
        let record = BatchRecord {
            version: "palguard.manual-pak-batch.v1".into(),
            operation_id: next_operation_id(),
            root_ref: root.to_string_lossy().into_owned(),
            direction: "disable".into(),
            root_identity: transaction::identity_string(&root_identity),
            paks_identity: transaction::identity_string(&paks_identity),
            state_identity: transaction::identity_string(&state_identity),
            backup_directory_identity: String::new(),
            journal_identity: String::new(),
            ancestor_identities,
            targets,
            phase: "prepared".into(),
        };
        (base, state, record, contents)
    }

    fn fold_fixture() -> BatchRecord {
        BatchRecord {
            version: "palguard.manual-pak-batch.v1".into(),
            operation_id: "pm13-batch-deadbeef".into(),
            root_ref: "C:\\Pal".into(),
            direction: "disable".into(),
            root_identity: "root".into(),
            paks_identity: "paks".into(),
            state_identity: "state".into(),
            backup_directory_identity: String::new(),
            journal_identity: String::new(),
            ancestor_identities: Vec::new(),
            targets: vec![BatchTarget {
                source_ref: "Pal\\Content\\Paks\\A.pak".into(),
                destination_ref: "Pal\\Content\\Paks\\A.pak.disabled".into(),
                source_identity: "source".into(),
                source_byte_size: 1,
                source_last_write_time: 1,
                source_digest: String::new(),
                backup_digest: String::new(),
                backup_verified: false,
                applied: false,
            }],
            phase: "prepared".into(),
        }
    }

    #[test]
    fn fold_is_the_only_valid_journal_state_reconstruction() {
        let directory =
            std::env::temp_dir().join(format!("palguard-pm13-fold-{}", next_operation_id()));
        fs::create_dir(&directory).expect("temporary fold directory");
        let mut record = fold_fixture();
        append_record(&directory, &record, true).expect("prepared event");
        record.targets[0].backup_verified = true;
        record.targets[0].backup_digest = "a".repeat(64);
        record.phase = "backup-verified".into();
        append_record(&directory, &record, false).expect("backup event");
        record.phase = "applying".into();
        append_record(&directory, &record, false).expect("applying event");
        record.phase = "apply-intent-0".into();
        append_record(&directory, &record, false).expect("intent event");
        record.targets[0].applied = true;
        record.phase = "applied-0".into();
        append_record(&directory, &record, false).expect("applied event");
        record.phase = "verified-0".into();
        append_record(&directory, &record, false).expect("verified event");
        record.phase = "verify-all".into();
        append_record(&directory, &record, false).expect("verify-all event");
        record.phase = "committed".into();
        append_record(&directory, &record, false).expect("commit event");
        let path = journal_path(&directory, &record.operation_id);
        let events = read_events(&path).expect("valid event stream");
        assert_eq!(
            fold(&events).expect("folded state").record.phase,
            "committed"
        );

        let mut index_skip = events.clone();
        index_skip[3].index = Some(1);
        assert!(fold(&index_skip).is_err());
        let mut duplicate_terminal = events.clone();
        duplicate_terminal.push(duplicate_terminal.last().expect("terminal").clone());
        assert!(fold(&duplicate_terminal).is_err());
        let mut hash_mismatch = events;
        hash_mismatch[4].hash = "0".repeat(64);
        assert!(fold(&hash_mismatch).is_err());
        fs::remove_dir_all(directory).expect("remove fold directory");
    }

    #[test]
    fn fold_accepts_pending_intent_to_rollback_without_marking_target_applied() {
        let directory =
            std::env::temp_dir().join(format!("palguard-pm13-rollback-{}", next_operation_id()));
        fs::create_dir(&directory).expect("temporary rollback directory");
        let mut record = fold_fixture();
        append_record(&directory, &record, true).expect("prepared event");
        record.targets[0].backup_verified = true;
        record.targets[0].backup_digest = "a".repeat(64);
        record.phase = "backup-verified".into();
        append_record(&directory, &record, false).expect("backup event");
        record.phase = "applying".into();
        append_record(&directory, &record, false).expect("applying event");
        record.phase = "apply-intent-0".into();
        append_record(&directory, &record, false).expect("intent event");
        record.phase = "rolling-back".into();
        append_record(&directory, &record, false).expect("rollback event");
        record.phase = "rolled-back".into();
        append_record(&directory, &record, false).expect("rolled-back event");
        let folded = read_record(&journal_path(&directory, &record.operation_id))
            .expect("pending intent rollback folds");
        assert_eq!(folded.phase, "rolled-back");
        assert!(!folded.targets[0].applied);
        fs::remove_dir_all(directory).expect("remove temporary rollback directory");
    }

    #[test]
    fn direct_manual_pak_contract_is_closed() {
        assert!(is_direct_manual_pak_ref(
            "Pal\\Content\\Paks\\A.pak",
            "disable"
        ));
        assert!(is_direct_manual_pak_ref(
            "Pal\\Content\\Paks\\A.pak.disabled",
            "enable"
        ));
        assert!(!is_direct_manual_pak_ref(
            "Pal\\Content\\Paks\\Pal-Windows.pak",
            "disable"
        ));
        assert!(!is_direct_manual_pak_ref(
            "Pal\\Content\\Paks\\Nested\\A.pak",
            "disable"
        ));
        assert!(!is_direct_manual_pak_ref("éééééééééééé.pak", "disable"));
        assert_eq!(
            destination_for("Pal\\Content\\Paks\\A.pak", "disable").as_deref(),
            Some("Pal\\Content\\Paks\\A.pak.disabled")
        );
        assert_eq!(
            destination_for("Pal\\Content\\Paks\\A.pak.disabled", "enable").as_deref(),
            Some("Pal\\Content\\Paks\\A.pak")
        );
    }

    #[test]
    fn duplicate_and_empty_selection_are_rejected() {
        let request = PrepareManualPakBatchRequest {
            candidate_root: "C:\\Pal".into(),
            selected_item_ids: Vec::new(),
            requested_action: "disable".into(),
            selection_mode: "selected".into(),
        };
        assert_eq!(
            candidate_ids(&empty_result(), &request).unwrap_err(),
            "INVALID_SELECTION"
        );
        let duplicate = PrepareManualPakBatchRequest {
            selected_item_ids: vec!["same".into(), "same".into()],
            ..request.clone()
        };
        assert_eq!(
            candidate_ids(&empty_result(), &duplicate).unwrap_err(),
            "DUPLICATE_OR_INVALID_SELECTION"
        );
        let too_many = PrepareManualPakBatchRequest {
            selected_item_ids: (0..65).map(|index| format!("id-{index}")).collect(),
            ..request
        };
        assert_eq!(
            candidate_ids(&empty_result(), &too_many).unwrap_err(),
            "INVALID_SELECTION"
        );
    }

    #[test]
    fn corrupt_and_multiple_incomplete_journals_fail_closed() {
        let directory = std::env::temp_dir().join(format!("palguard-pm13-{}", next_operation_id()));
        fs::create_dir(&directory).expect("temporary journal directory");
        fs::write(directory.join("bad.jsonl"), b"not-json\n").expect("corrupt journal");
        assert_eq!(
            incomplete_records(&directory).unwrap_err(),
            "BATCH_JOURNAL_CORRUPT"
        );
        fs::remove_file(directory.join("bad.jsonl")).expect("remove test journal");
        let record = BatchRecord {
            version: "palguard.manual-pak-batch.v1".into(),
            operation_id: "pm13-batch-deadbeef".into(),
            root_ref: "C:\\Pal".into(),
            direction: "disable".into(),
            root_identity: "root".into(),
            paks_identity: "paks".into(),
            state_identity: "state".into(),
            backup_directory_identity: String::new(),
            journal_identity: String::new(),
            ancestor_identities: Vec::new(),
            targets: vec![BatchTarget {
                source_ref: "Pal\\Content\\Paks\\A.pak".into(),
                destination_ref: "Pal\\Content\\Paks\\A.pak.disabled".into(),
                source_identity: "source".into(),
                source_byte_size: 1,
                source_last_write_time: 1,
                source_digest: String::new(),
                backup_digest: String::new(),
                backup_verified: false,
                applied: false,
            }],
            phase: "prepared".into(),
        };
        let blank_operation = directory.join("pm13-batch-deadbeef.jsonl");
        append_record(&directory, &record, true).expect("write prepared journal record");
        let mut blank_bytes = fs::read(&blank_operation).expect("read journal fixture");
        blank_bytes.extend_from_slice(b"\n");
        fs::write(&blank_operation, blank_bytes).expect("write torn journal tail");
        assert_eq!(
            read_record(&blank_operation).unwrap_err(),
            "RECOVERY_REQUIRED"
        );
        fs::remove_file(blank_operation).expect("remove blank-line journal");
        for id in ["a1", "b2"] {
            let mut copy = record.clone();
            copy.operation_id = format!("pm13-batch-{id}");
            append_record(&directory, &copy, true).expect("incomplete journal");
        }
        assert_eq!(
            incomplete_records(&directory).unwrap_err(),
            "MULTIPLE_INCOMPLETE_BATCHES"
        );
        fs::remove_dir_all(directory).expect("remove temporary journal directory");
    }

    #[test]
    fn corrupt_batch_namespace_is_not_ignored_by_cross_operation_gate() {
        let state =
            std::env::temp_dir().join(format!("palguard-pm13-gate-{}", next_operation_id()));
        let directory = state.join(BATCH_DIRECTORY);
        fs::create_dir_all(&directory).expect("batch namespace");
        fs::write(directory.join("corrupt.jsonl"), b"not-json\n").expect("corrupt journal");

        assert_eq!(transaction::discover_real_recovery(&state).unwrap(), None);
        assert_eq!(
            has_unfinished_batch(&state).unwrap_err(),
            "BATCH_JOURNAL_CORRUPT"
        );
        fs::remove_dir_all(state).expect("remove cross-operation fixture");
    }

    #[test]
    fn terminal_batch_journals_are_historical_for_cross_operation_gate() {
        for terminal_phase in ["committed", "rolled-back"] {
            let state = std::env::temp_dir()
                .join(format!("palguard-pm13-terminal-{}", next_operation_id()));
            let directory = state.join(BATCH_DIRECTORY);
            fs::create_dir_all(&directory).expect("batch namespace");
            let mut record = fold_fixture();
            append_record(&directory, &record, true).expect("prepared event");
            record.targets[0].backup_verified = true;
            record.targets[0].backup_digest = "a".repeat(64);
            record.phase = "backup-verified".into();
            append_record(&directory, &record, false).expect("backup event");
            record.phase = "applying".into();
            append_record(&directory, &record, false).expect("applying event");
            record.phase = "apply-intent-0".into();
            append_record(&directory, &record, false).expect("intent event");
            if terminal_phase == "committed" {
                record.targets[0].applied = true;
                record.phase = "applied-0".into();
                append_record(&directory, &record, false).expect("applied event");
                record.phase = "verified-0".into();
                append_record(&directory, &record, false).expect("verified event");
                record.phase = "verify-all".into();
            } else {
                record.phase = "rolling-back".into();
            }
            append_record(&directory, &record, false).expect("pre-terminal event");
            if terminal_phase == "rolled-back" {
                record.targets[0].applied = false;
            }
            record.phase = terminal_phase.into();
            append_record(&directory, &record, false).expect("terminal event");

            assert!(!has_unfinished_batch(&state).expect("historical batch discovery"));
            fs::remove_dir_all(state).expect("remove terminal fixture");
        }
    }

    #[test]
    fn valid_legacy_close_is_ignored_but_marker_tampering_blocks() {
        let state_root =
            std::env::temp_dir().join(format!("palguard-pm13-close-{}", next_operation_id()));
        let state = state_root.join(BATCH_DIRECTORY);
        fs::create_dir_all(&state).expect("legacy state");
        let record = legacy_fixture();
        let journal = state.join(format!("{}.jsonl", record.operation_id));
        fs::write(
            &journal,
            serde_json::to_vec(&record).expect("legacy record"),
        )
        .expect("write legacy record");
        let artifact = legacy_artifact(&journal, record.clone()).expect("legacy artifact");
        let marker = LegacyCloseMarker {
            schema_version: LEGACY_CLOSE_SCHEMA_VERSION,
            operation_id: record.operation_id.clone(),
            classification: LEGACY_CLOSE_CLASSIFICATION.into(),
            legacy_journal_sha256: artifact.sha256.clone(),
            legacy_journal_filesystem_identity: artifact.filesystem_identity.clone(),
            legacy_journal_size: artifact.size,
            root_identity: record.root_identity.clone(),
            target_evidence_digest: "b".repeat(64),
            identity_schema_version: IDENTITY_SCHEMA_VERSION,
            threat_model_version: LEGACY_CLOSE_THREAT_MODEL_VERSION.into(),
        };
        let marker_path = legacy_marker_path(&state, &record.operation_id);
        fs::write(
            &marker_path,
            serde_json::to_vec(&marker).expect("legacy close marker"),
        )
        .expect("write legacy close marker");
        let mut permissions = fs::metadata(&marker_path)
            .expect("marker metadata")
            .permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&marker_path, permissions).expect("protect marker");

        assert!(!has_unfinished_batch(&state_root).expect("valid historical close"));

        let mut tampered = marker;
        tampered.legacy_journal_sha256 = "c".repeat(64);
        let mut permissions = fs::metadata(&marker_path)
            .expect("marker metadata")
            .permissions();
        permissions.set_readonly(false);
        fs::set_permissions(&marker_path, permissions).expect("unprotect marker");
        fs::write(
            &marker_path,
            serde_json::to_vec(&tampered).expect("tampered marker"),
        )
        .expect("tamper marker");
        permissions = fs::metadata(&marker_path)
            .expect("marker metadata")
            .permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&marker_path, permissions).expect("reprotect marker");
        assert_eq!(
            has_unfinished_batch(&state_root).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        fs::remove_dir_all(state_root).expect("remove legacy close fixture");
    }

    #[test]
    fn synthetic_rollback_is_reverse_safe_and_never_overwrites() {
        let root = std::env::temp_dir().join(format!("palguard-pm13-{}", next_operation_id()));
        let paks = root.join("Pal").join("Content").join("Paks");
        let journal = root.join("journal");
        fs::create_dir_all(&paks).expect("synthetic paks");
        fs::create_dir(&journal).expect("synthetic journal");
        let mut record = BatchRecord {
            version: "palguard.manual-pak-batch.v1".into(),
            operation_id: "pm13-batch-deadbeef".into(),
            root_ref: root.to_string_lossy().into_owned(),
            direction: "disable".into(),
            root_identity: "root".into(),
            paks_identity: "paks".into(),
            state_identity: "state".into(),
            backup_directory_identity: String::new(),
            journal_identity: String::new(),
            ancestor_identities: Vec::new(),
            targets: vec![BatchTarget {
                source_ref: "Pal\\Content\\Paks\\A.pak".into(),
                destination_ref: "Pal\\Content\\Paks\\A.pak.disabled".into(),
                source_identity: "source".into(),
                source_byte_size: 1,
                source_last_write_time: 1,
                source_digest: String::new(),
                backup_digest: "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb"
                    .into(),
                backup_verified: true,
                applied: true,
            }],
            phase: "apply-intent-0".into(),
        };
        fs::write(paks.join("A.pak.disabled"), b"a").expect("applied destination");
        let backup_directory = journal.join("pm13-batch-deadbeef-backup");
        fs::create_dir(&backup_directory).expect("backup directory");
        fs::write(backup_directory.join("0.bin"), b"a").expect("backup content");
        assert!(rollback(&root, &mut record, &journal).is_ok());
        assert!(paks.join("A.pak").is_file());
        assert!(!paks.join("A.pak.disabled").exists());

        record.phase = "apply-intent-0".into();
        record.targets[0].applied = true;
        fs::write(paks.join("A.pak.disabled"), b"new").expect("collision destination");
        assert_eq!(
            rollback(&root, &mut record, &journal).unwrap_err(),
            "ROLLBACK_FAILED"
        );
        assert!(paks.join("A.pak").is_file());
        assert!(paks.join("A.pak.disabled").is_file());
        fs::remove_dir_all(root).expect("remove synthetic rollback root");
    }

    #[test]
    fn verified_backup_closes_source_swap_and_backup_tamper_window() {
        let root = std::env::temp_dir().join(format!("palguard-pm13-{}", next_operation_id()));
        let paks = root.join("Pal").join("Content").join("Paks");
        let journal = root.join("journal");
        fs::create_dir_all(&paks).expect("synthetic paks");
        fs::create_dir(&journal).expect("synthetic journal");
        let source = paks.join("A.pak");
        let destination = paks.join("A.pak.disabled");
        let backup = journal.join("0.bin");
        fs::write(&source, b"swapped").expect("swapped source");
        fs::write(&backup, b"a").expect("verified backup");
        assert_eq!(
            transaction::rename_bound_no_replace(
                &root,
                &source,
                &destination,
                &backup,
                "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",
            )
            .unwrap_err(),
            "SOURCE_CHANGED_BEFORE_APPLY"
        );
        assert!(source.is_file());
        assert!(!destination.exists());

        fs::write(&source, b"a").expect("original source");
        fs::write(&backup, b"tampered").expect("tampered backup");
        assert_eq!(
            transaction::rename_bound_no_replace(
                &root,
                &source,
                &destination,
                &backup,
                "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",
            )
            .unwrap_err(),
            "BACKUP_INTEGRITY_FAILED"
        );
        assert!(source.is_file());
        assert!(!destination.exists());
        fs::remove_dir_all(root).expect("remove synthetic source swap root");
    }

    #[cfg(windows)]
    #[test]
    fn multi_target_backup_copies_each_held_source_exactly() {
        let (base, state, mut record, contents) = backup_fixture();
        append_record(&state, &record, true).expect("prepared journal");
        let mut held = acquire_held_batch(&record, &state).expect("acquire held batch");
        backup_all(&mut record, &state, &mut held).expect("verify both backups");
        drop(held);

        let backup_directory = state.join(format!("{}-backup", record.operation_id));
        for (index, (target, expected)) in record.targets.iter().zip(&contents).enumerate() {
            let backup = backup_directory.join(format!("{index}.bin"));
            assert_eq!(
                fs::metadata(&backup).expect("backup metadata").len(),
                expected.len() as u64
            );
            assert_eq!(fs::read(&backup).expect("backup bytes"), *expected);
            assert!(target.backup_verified);
            assert_eq!(target.backup_digest, sha256_bytes(expected));
        }
        assert_eq!(
            read_record(&journal_path(&state, &record.operation_id))
                .expect("backup journal")
                .phase,
            "backup-verified"
        );
        fs::remove_dir_all(base).expect("remove backup fixture");
    }

    #[cfg(windows)]
    #[test]
    fn backup_verification_accepts_backup_volume_different_from_source_volume() {
        let bytes = b"cross-volume backup proof";
        let digest: [u8; 32] = Sha256::digest(bytes).into();
        let target = BatchTarget {
            source_ref: "Pal\\Content\\Paks\\A.pak".into(),
            destination_ref: "Pal\\Content\\Paks\\A.pak.disabled".into(),
            source_identity: transaction::identity_string(&transaction::NtfsFileIdentity {
                volume_serial: 0xD001,
                file_id: 1,
                creation_time: 1,
            }),
            source_byte_size: bytes.len() as u64,
            source_last_write_time: 1,
            source_digest: hex_digest(&digest),
            backup_digest: String::new(),
            backup_verified: false,
            applied: false,
        };
        let source_identity = transaction::NtfsFileIdentity {
            volume_serial: 0xD001,
            file_id: 1,
            creation_time: 1,
        };
        let backup_directory_identity = transaction::NtfsFileIdentity {
            volume_serial: 0xC001,
            file_id: 2,
            creation_time: 2,
        };
        let backup_identity = transaction::NtfsFileIdentity {
            volume_serial: 0xC001,
            file_id: 3,
            creation_time: 3,
        };
        assert_ne!(source_identity.volume_serial, backup_identity.volume_serial);
        assert!(backup_verification_matches(
            &target,
            &transaction::CopyStats {
                digest,
                bytes_copied: bytes.len() as u64,
            },
            bytes.len() as u64,
            &digest,
            &backup_identity,
            &backup_directory_identity,
        ));
    }

    #[cfg(windows)]
    #[test]
    fn backup_verification_failure_rolls_back_before_any_apply() {
        let (base, state, mut record, contents) = backup_fixture();
        let paks = PathBuf::from(&record.root_ref)
            .join("Pal")
            .join("Content")
            .join("Paks");
        append_record(&state, &record, true).expect("prepared journal");
        let mut held = acquire_held_batch(&record, &state).expect("acquire held batch");
        let second_size = record.targets[1].source_byte_size;
        record.targets[1].source_byte_size += 1;
        assert_eq!(
            backup_all(&mut record, &state, &mut held).unwrap_err(),
            "BACKUP_VERIFY_FAILED"
        );
        assert!(paks.join("A.pak").is_file());
        assert!(paks.join("B.pak").is_file());
        assert!(!paks.join("A.pak.disabled").exists());
        assert!(!paks.join("B.pak.disabled").exists());
        record.targets[1].source_byte_size = second_size;
        mark_empty_rollback(&mut record, &state).expect("rollback journal");
        drop(held);

        let folded =
            read_record(&journal_path(&state, &record.operation_id)).expect("rolled-back journal");
        assert_eq!(folded.phase, "rolled-back");
        assert!(folded.targets.iter().all(|target| !target.applied));
        assert_eq!(
            fs::read(
                state
                    .join(format!("{}-backup", record.operation_id))
                    .join("0.bin")
            )
            .expect("partial first backup"),
            contents[0]
        );
        assert_eq!(
            fs::read(
                state
                    .join(format!("{}-backup", record.operation_id))
                    .join("1.bin")
            )
            .expect("partial second backup"),
            contents[1]
        );
        fs::remove_dir_all(base).expect("remove backup failure fixture");
    }

    #[cfg(windows)]
    #[test]
    fn backup_digest_mismatch_fails_before_any_apply() {
        let (base, state, mut record, contents) = backup_fixture();
        let paks = PathBuf::from(&record.root_ref)
            .join("Pal")
            .join("Content")
            .join("Paks");
        append_record(&state, &record, true).expect("prepared journal");
        let mut held = acquire_held_batch(&record, &state).expect("acquire held batch");
        let second_digest = record.targets[1].source_digest.clone();
        record.targets[1].source_digest = "00".repeat(32);
        assert_eq!(
            backup_all(&mut record, &state, &mut held).unwrap_err(),
            "BACKUP_VERIFY_FAILED"
        );
        assert!(paks.join("A.pak").is_file());
        assert!(paks.join("B.pak").is_file());
        assert!(!paks.join("A.pak.disabled").exists());
        assert!(!paks.join("B.pak.disabled").exists());
        record.targets[1].source_digest = second_digest;
        mark_empty_rollback(&mut record, &state).expect("rollback journal");
        drop(held);

        let folded =
            read_record(&journal_path(&state, &record.operation_id)).expect("rolled-back journal");
        assert_eq!(folded.phase, "rolled-back");
        assert!(folded.targets.iter().all(|target| !target.applied));
        assert_eq!(
            fs::read(
                state
                    .join(format!("{}-backup", record.operation_id))
                    .join("0.bin")
            )
            .expect("partial first backup"),
            contents[0]
        );
        fs::remove_dir_all(base).expect("remove digest mismatch fixture");
    }

    #[cfg(windows)]
    #[test]
    fn partial_apply_failure_rolls_back_through_held_authority() {
        let (base, state, mut record, contents) = backup_fixture();
        let paks = PathBuf::from(&record.root_ref)
            .join("Pal")
            .join("Content")
            .join("Paks");
        append_record(&state, &record, true).expect("prepared journal");
        let mut held = acquire_held_batch(&record, &state).expect("acquire held batch");
        backup_all(&mut record, &state, &mut held).expect("verify backups");
        record.phase = "applying".into();
        append_record(&state, &record, false).expect("applying journal");
        record.phase = "apply-intent-0".into();
        append_record(&state, &record, false).expect("first apply intent");
        transaction::rename_held_source_no_replace(
            &held.targets[0].source,
            &held.paks_directory,
            &held.targets[0].destination_name,
        )
        .expect("first apply rename");
        record.targets[0].applied = true;
        record.phase = "applied-0".into();
        append_record(&state, &record, false).expect("first applied journal");
        record.phase = "verified-0".into();
        append_record(&state, &record, false).expect("first verified journal");
        record.phase = "apply-intent-1".into();
        append_record(&state, &record, false).expect("second apply intent");
        let persisted = read_events(&journal_path(&state, &record.operation_id))
            .expect("events before rollback");
        let previous = &persisted.last().expect("last event").state;
        let mut rollback_record = record.clone();
        rollback_record.phase = "rolling-back".into();
        assert!(validate_record_semantics(Some(previous), &rollback_record));

        rollback_held(&mut record, &state, &mut held).expect("held rollback");
        drop(held);

        let folded =
            read_record(&journal_path(&state, &record.operation_id)).expect("rolled-back journal");
        assert_eq!(folded.phase, "rolled-back");
        assert!(folded.targets.iter().all(|target| !target.applied));
        assert_eq!(
            fs::read(paks.join("A.pak")).expect("first source"),
            contents[0]
        );
        assert_eq!(
            fs::read(paks.join("B.pak")).expect("second source"),
            contents[1]
        );
        assert!(!paks.join("A.pak.disabled").exists());
        assert!(!paks.join("B.pak.disabled").exists());
        let events = read_events(&journal_path(&state, &record.operation_id)).expect("events");
        assert_eq!(events.last().expect("terminal event").kind, "RolledBack");
        assert!(events.iter().any(|event| event.kind == "RollbackIntent"));
        assert!(events.iter().any(|event| event.kind == "RollbackApplied"));
        fs::remove_dir_all(base).expect("remove held rollback fixture");
    }

    #[cfg(windows)]
    #[test]
    fn recovery_reopens_renamed_target_and_closes_interrupted_rollback() {
        let (base, state_root, mut record, contents) = backup_fixture();
        let directory = state_root.join(BATCH_DIRECTORY);
        fs::create_dir(&directory).expect("batch directory");
        let paks = PathBuf::from(&record.root_ref)
            .join("Pal")
            .join("Content")
            .join("Paks");
        append_record(&directory, &record, true).expect("prepared journal");
        let mut held = acquire_held_batch(&record, &directory).expect("acquire held batch");
        backup_all(&mut record, &directory, &mut held).expect("verify backups");
        record.phase = "applying".into();
        append_record(&directory, &record, false).expect("applying journal");
        record.phase = "apply-intent-0".into();
        append_record(&directory, &record, false).expect("first apply intent");
        transaction::rename_held_source_no_replace(
            &held.targets[0].source,
            &held.paks_directory,
            &held.targets[0].destination_name,
        )
        .expect("first apply rename");
        record.targets[0].applied = true;
        record.phase = "applied-0".into();
        append_record(&directory, &record, false).expect("first applied journal");
        record.phase = "verified-0".into();
        append_record(&directory, &record, false).expect("first verified journal");
        record.phase = "apply-intent-1".into();
        append_record(&directory, &record, false).expect("second apply intent");
        record.phase = "rolling-back".into();
        append_record(&directory, &record, false)
            .unwrap_or_else(|error| panic!("rollback journal: {error}"));

        // Simulate the crash window after the identity-bound reverse rename
        // but before rollback-applied-0 was persisted.
        transaction::rename_held_source_no_replace(
            &held.targets[0].source,
            &held.paks_directory,
            &held.targets[0].source_name,
        )
        .unwrap_or_else(|error| panic!("interrupted reverse rename: {error:?}"));
        drop(held);

        let mut recovered = read_record(&journal_path(&directory, &record.operation_id))
            .expect("persisted rolling-back journal");
        assert_eq!(recovered.phase, "rolling-back");
        assert!(recovered.targets[0].applied);
        let recovery_identity =
            transaction::identity_from_string(&recovered.targets[0].source_identity)
                .expect("recovery identity");
        let recovery_file =
            transaction::open_file_by_id(&PathBuf::from(&recovered.root_ref), &recovery_identity)
                .unwrap_or_else(|error| panic!("OpenFileById fixture reopen: {error:?}"));
        assert!(transaction::file_name_info(&recovery_file)
            .expect("reopened name")
            .ends_with(r"\root\Pal\Content\Paks\A.pak"));
        drop(recovery_file);
        rollback_recovery_by_id(&mut recovered, &directory).expect("identity recovery");

        assert_eq!(recovered.phase, "rolled-back");
        assert!(recovered.targets.iter().all(|target| !target.applied));
        assert_eq!(
            fs::read(paks.join("A.pak")).expect("first source"),
            contents[0]
        );
        assert_eq!(
            fs::read(paks.join("B.pak")).expect("second source"),
            contents[1]
        );
        assert!(!paks.join("A.pak.disabled").exists());
        let folded = read_record(&journal_path(&directory, &record.operation_id))
            .expect("closed recovery journal");
        assert_eq!(folded.phase, "rolled-back");
        assert!(folded.targets.iter().all(|target| !target.applied));
        fs::remove_dir_all(base).expect("remove recovery fixture");
    }

    #[cfg(windows)]
    #[test]
    fn recovery_blocks_identity_in_wrong_parent_even_with_same_leaf() {
        let (base, state_root, mut record, _contents) = backup_fixture();
        let directory = state_root.join(BATCH_DIRECTORY);
        fs::create_dir(&directory).expect("batch directory");
        let root = PathBuf::from(&record.root_ref);
        let paks = root.join("Pal").join("Content").join("Paks");
        let other = root.join("Other");
        fs::create_dir(&other).expect("wrong parent");
        append_record(&directory, &record, true).expect("prepared journal");
        let mut held = acquire_held_batch(&record, &directory).expect("acquire held batch");
        backup_all(&mut record, &directory, &mut held).expect("verify backups");
        record.phase = "applying".into();
        append_record(&directory, &record, false).expect("applying journal");
        record.phase = "apply-intent-0".into();
        append_record(&directory, &record, false).expect("first apply intent");
        transaction::rename_held_source_no_replace(
            &held.targets[0].source,
            &held.paks_directory,
            &held.targets[0].destination_name,
        )
        .expect("first apply rename");
        record.targets[0].applied = true;
        record.phase = "applied-0".into();
        append_record(&directory, &record, false).expect("first applied journal");
        record.phase = "verified-0".into();
        append_record(&directory, &record, false).expect("first verified journal");
        record.phase = "apply-intent-1".into();
        append_record(&directory, &record, false).expect("second apply intent");
        record.phase = "rolling-back".into();
        append_record(&directory, &record, false).expect("rollback journal");
        transaction::rename_held_source_no_replace(
            &held.targets[0].source,
            &held.paks_directory,
            &held.targets[0].source_name,
        )
        .expect("interrupted reverse rename");
        drop(held);

        fs::rename(paks.join("A.pak"), other.join("A.pak")).expect("move to wrong parent");
        let mut recovered = read_record(&journal_path(&directory, &record.operation_id))
            .expect("persisted rolling-back journal");
        assert_eq!(
            rollback_recovery_by_id(&mut recovered, &directory).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        assert_eq!(recovered.phase, "rolling-back");
        assert!(other.join("A.pak").is_file());
        assert!(!paks.join("A.pak").exists());
        assert!(!paks.join("A.pak.disabled").exists());
        fs::remove_dir_all(base).expect("remove wrong parent fixture");
    }

    #[test]
    fn journal_record_rejects_protected_nested_and_wrong_pair_targets() {
        let mut record = BatchRecord {
            version: "palguard.manual-pak-batch.v1".into(),
            operation_id: "pm13-batch-record".into(),
            root_ref: "C:\\Pal".into(),
            direction: "disable".into(),
            root_identity: "root".into(),
            paks_identity: "paks".into(),
            state_identity: "state".into(),
            backup_directory_identity: String::new(),
            journal_identity: String::new(),
            ancestor_identities: Vec::new(),
            targets: vec![BatchTarget {
                source_ref: "Pal\\Content\\Paks\\Pal-Windows.pak".into(),
                destination_ref: "Pal\\Content\\Paks\\Pal-Windows.pak.disabled".into(),
                source_identity: "source".into(),
                source_byte_size: 1,
                source_last_write_time: 1,
                source_digest: String::new(),
                backup_digest: String::new(),
                backup_verified: false,
                applied: false,
            }],
            phase: "prepared".into(),
        };
        assert!(!valid_record(&record));
        record.targets[0].source_ref = "Pal\\Content\\Paks\\Nested\\A.pak".into();
        record.targets[0].destination_ref = "Pal\\Content\\Paks\\Nested\\A.pak.disabled".into();
        assert!(!valid_record(&record));
        record.targets[0].source_ref = "Pal\\Content\\Paks\\A.pak".into();
        record.targets[0].destination_ref = "Pal\\Content\\Paks\\Other.pak.disabled".into();
        assert!(!valid_record(&record));
    }

    #[test]
    fn cross_operation_id_does_not_consume_pending_batch() {
        let state = ManualPakWriteState::default();
        *state.batch_pending.lock().expect("batch state lock") = Some(PendingManualPakBatch {
            operation_id: "expected-operation".into(),
            state_directory: std::env::temp_dir(),
            recovery: false,
            legacy_close: false,
            approval_digest: "digest".into(),
        });
        let error = execute_manual_pak_batch(
            &state,
            ExecuteManualPakBatchRequest {
                operation_id: "different-operation".into(),
                approved: true,
                approval_digest: "digest".into(),
            },
        )
        .expect_err("cross-operation approval must be rejected");
        assert_eq!(error, "APPROVAL_BINDING_MISMATCH");
        assert!(state
            .batch_pending
            .lock()
            .expect("batch state lock")
            .is_some());
    }

    fn legacy_fixture() -> LegacyBatchRecordV1 {
        LegacyBatchRecordV1 {
            version: "palguard.manual-pak-batch.v1".into(),
            operation_id: "pm13-batch-18d13653aa433ca8-1".into(),
            root_ref: r"C:\Palworld".into(),
            direction: "disable".into(),
            root_identity: "root-identity".into(),
            targets: vec![
                LegacyBatchTargetV1 {
                    source_ref: r"Pal\Content\Paks\Example.pak".into(),
                    destination_ref: r"Pal\Content\Paks\Example.pak.disabled".into(),
                    source_identity: "source-identity".into(),
                    source_byte_size: 4,
                    source_last_write_time: 123,
                    backup_verified: false,
                    applied: false,
                },
                LegacyBatchTargetV1 {
                    source_ref: r"Pal\Content\Paks\Second.pak".into(),
                    destination_ref: r"Pal\Content\Paks\Second.pak.disabled".into(),
                    source_identity: "second-source-identity".into(),
                    source_byte_size: 5,
                    source_last_write_time: 456,
                    backup_verified: false,
                    applied: false,
                },
            ],
            phase: "prepared".into(),
        }
    }

    #[test]
    fn exact_legacy_parser_accepts_one_unwrapped_prepared_record_only() {
        let directory =
            std::env::temp_dir().join(format!("palguard-legacy-parser-{}", next_operation_id()));
        fs::create_dir(&directory).expect("legacy parser directory");
        let path = directory.join(format!("{}.jsonl", legacy_fixture().operation_id));
        let known = serde_json::to_value(legacy_fixture()).expect("legacy value");
        fs::write(&path, serde_json::to_vec(&known).expect("legacy json")).expect("legacy record");
        assert_eq!(
            parse_exact_legacy_record(&path)
                .expect("known legacy record")
                .phase,
            "prepared"
        );
        assert!(matches!(
            parse_batch_journal(&path).expect("legacy parser result"),
            ParsedBatchJournal::LegacyPreparedV1(_)
        ));
        fs::write(
            &path,
            format!(
                "{}\n{}\n",
                serde_json::to_string(&legacy_fixture()).expect("legacy json"),
                serde_json::to_string(&legacy_fixture()).expect("legacy json")
            ),
        )
        .expect("multi-line legacy record");
        assert_eq!(
            parse_exact_legacy_record(&path).unwrap_err(),
            "BATCH_JOURNAL_CORRUPT"
        );
        let mut unknown = serde_json::to_value(legacy_fixture()).expect("legacy value");
        unknown
            .as_object_mut()
            .expect("legacy object")
            .insert("unknown".into(), serde_json::Value::Bool(true));
        fs::write(&path, serde_json::to_vec(&unknown).expect("unknown json"))
            .expect("unknown record");
        assert_eq!(
            parse_exact_legacy_record(&path).unwrap_err(),
            "BATCH_JOURNAL_CORRUPT"
        );
        fs::remove_dir_all(directory).expect("remove parser directory");
    }

    #[test]
    fn legacy_source_identity_binds_to_verified_handle_file_id() {
        let handle_identity = transaction::NtfsFileIdentity {
            volume_serial: 1,
            file_id: 0x0003000000047c1e,
            creation_time: 1,
        };
        let legacy_identity = r#"{"volumeSerialNumber":"01dafe0bbf176dd0","fileId128":"1e7c0400000003000000000000000000"}"#;
        assert!(legacy_source_identity_matches_observation_and_handle(
            legacy_identity,
            legacy_identity,
            &handle_identity
        ));
        assert!(!legacy_source_identity_matches_observation_and_handle(
            legacy_identity,
            r#"{"volumeSerialNumber":"01dafe0bbf176dd1","fileId128":"1e7c0400000003000000000000000000"}"#,
            &handle_identity
        ));
        assert!(!legacy_source_identity_matches_observation_and_handle(
            r#"{"volumeSerialNumber":"01dafe0bbf176dd0","fileId128":"6599020000001e000000000000000000"}"#,
            legacy_identity,
            &handle_identity
        ));
        assert!(!legacy_source_identity_matches_observation_and_handle(
            r#"{"volumeSerialNumber":"01dafe0bbf176dd0","fileId128":"1E7C0400000003000000000000000000"}"#,
            legacy_identity,
            &handle_identity
        ));
    }

    #[test]
    fn legacy_parser_rejects_missing_unknown_mixed_and_unsupported_shapes() {
        let directory = std::env::temp_dir().join(format!(
            "palguard-legacy-adversarial-{}",
            next_operation_id()
        ));
        fs::create_dir(&directory).expect("legacy adversarial directory");
        let fixture = legacy_fixture();
        let path = directory.join(format!("{}.jsonl", fixture.operation_id));
        let base = serde_json::to_value(fixture).expect("legacy value");

        let mut missing = base.clone();
        missing
            .as_object_mut()
            .expect("legacy object")
            .remove("rootIdentity");
        let mut unknown = base.clone();
        unknown.as_object_mut().expect("legacy object").insert(
            "paksIdentity".into(),
            serde_json::Value::String("paks".into()),
        );
        let mut mixed_target = base.clone();
        mixed_target
            .get_mut("targets")
            .and_then(serde_json::Value::as_array_mut)
            .expect("legacy targets")[0]
            .as_object_mut()
            .expect("legacy target")
            .insert(
                "sourceDigest".into(),
                serde_json::Value::String("a".repeat(64)),
            );
        let mut wrong_version = base.clone();
        wrong_version
            .as_object_mut()
            .expect("legacy object")
            .insert("version".into(), serde_json::Value::String("other".into()));
        let mut unsupported_phase = base.clone();
        unsupported_phase
            .as_object_mut()
            .expect("legacy object")
            .insert(
                "phase".into(),
                serde_json::Value::String("committed".into()),
            );

        for value in [
            missing,
            unknown,
            mixed_target,
            wrong_version,
            unsupported_phase,
        ] {
            fs::write(
                &path,
                serde_json::to_vec(&value).expect("adversarial legacy json"),
            )
            .expect("write adversarial legacy json");
            assert_eq!(
                parse_batch_journal(&path).unwrap_err(),
                "BATCH_JOURNAL_CORRUPT"
            );
        }
        fs::write(
            &path,
            format!(
                "{}\n{}\n",
                serde_json::to_string(&base).expect("legacy json"),
                serde_json::to_string(&base).expect("legacy json")
            ),
        )
        .expect("write second legacy line");
        assert_eq!(
            parse_batch_journal(&path).unwrap_err(),
            "BATCH_JOURNAL_CORRUPT"
        );
        fs::remove_dir_all(directory).expect("remove legacy adversarial directory");
    }

    #[test]
    fn current_journal_wins_before_legacy_fallback() {
        let directory =
            std::env::temp_dir().join(format!("palguard-current-first-{}", next_operation_id()));
        fs::create_dir(&directory).expect("current-first directory");
        let record = fold_fixture();
        let path = journal_path(&directory, &record.operation_id);
        append_record(&directory, &record, true).expect("current journal");
        assert!(matches!(
            parse_batch_journal(&path).expect("current parser result"),
            ParsedBatchJournal::Current(_)
        ));

        let line = fs::read_to_string(&path)
            .expect("read current journal text")
            .trim_end()
            .to_owned();
        let mut event = serde_json::from_str::<serde_json::Value>(&line).expect("current event");
        event
            .as_object_mut()
            .expect("current event object")
            .insert("hash".into(), serde_json::Value::String("0".repeat(64)));
        fs::write(
            &path,
            serde_json::to_vec(&event).expect("malformed current event"),
        )
        .expect("write malformed current event");
        assert_eq!(
            parse_batch_journal(&path).unwrap_err(),
            "BATCH_JOURNAL_CORRUPT"
        );
        fs::remove_dir_all(directory).expect("remove current-first directory");
    }

    #[test]
    #[ignore = "requires explicit PALGUARD_PM13_REAL_JOURNAL and PALGUARD_PM13_REAL_SHA256"]
    fn real_legacy_read_only_preview_reaches_classifier_when_requested() {
        let path =
            PathBuf::from(std::env::var("PALGUARD_PM13_REAL_JOURNAL").expect("real journal path"));
        let directory = path.parent().expect("real journal directory");
        let parsed = parse_batch_journal(&path).expect("real legacy parser result");
        let ParsedBatchJournal::LegacyPreparedV1(record) = parsed else {
            panic!("real artifact did not parse as LegacyPreparedV1");
        };
        let artifact_before = legacy_artifact(&path, record.clone()).expect("real legacy artifact");
        let evidence_before = fresh_legacy_target_evidence(&record).expect("real target evidence");
        assert!(!legacy_marker_path(directory, &record.operation_id)
            .try_exists()
            .expect("marker existence check"));
        let candidate = discover_legacy_close_candidate(directory, false)
            .expect("real read-only discovery")
            .expect("real legacy candidate");
        let artifact_after =
            legacy_artifact(&path, record.clone()).expect("real artifact readback");
        let evidence_after = fresh_legacy_target_evidence(&record).expect("real evidence readback");
        assert_eq!(candidate.artifact, artifact_before);
        assert_eq!(artifact_after, artifact_before);
        assert_eq!(evidence_after, evidence_before);
        assert_eq!(
            candidate.artifact.sha256,
            std::env::var("PALGUARD_PM13_REAL_SHA256").expect("real digest")
        );
        assert_eq!(
            candidate.artifact.record.operation_id,
            "pm13-batch-18d13653aa433ca8-1"
        );
        assert_eq!(candidate.artifact.record.phase, "prepared");
        assert_eq!(candidate.artifact.record.targets.len(), 2);
        assert_eq!(
            legacy_marker_path(directory, &candidate.artifact.record.operation_id)
                .try_exists()
                .expect("marker existence check"),
            false
        );
        println!(
            "REAL_PREVIEW parser=LegacyPreparedV1 classifier={} operationId={} journalSha256={} marker=ABSENT markerSchema={} identitySchema={} threatModel={}",
            LEGACY_CLOSE_CLASSIFICATION,
            candidate.artifact.record.operation_id,
            candidate.artifact.sha256,
            LEGACY_CLOSE_SCHEMA_VERSION,
            IDENTITY_SCHEMA_VERSION,
            LEGACY_CLOSE_THREAT_MODEL_VERSION
        );
    }

    #[test]
    fn legacy_classifier_is_strictly_zero_mutation() {
        let directory = std::env::temp_dir().join(format!(
            "palguard-legacy-classifier-{}",
            next_operation_id()
        ));
        fs::create_dir(&directory).expect("classifier directory");
        let record = legacy_fixture();
        assert_eq!(
            classify_legacy_prepared_no_mutation(&record, &directory, 1, false)
                .expect("zero mutation classification"),
            LEGACY_CLOSE_CLASSIFICATION
        );

        let mut applied = record.clone();
        applied.targets[0].applied = true;
        assert_eq!(
            classify_legacy_prepared_no_mutation(&applied, &directory, 1, false).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        let mut backup = record.clone();
        backup.targets[0].backup_verified = true;
        assert_eq!(
            classify_legacy_prepared_no_mutation(&backup, &directory, 1, false).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        let mut phase = record.clone();
        phase.phase = "committed".into();
        assert_eq!(
            classify_legacy_prepared_no_mutation(&phase, &directory, 1, false).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        fs::create_dir(directory.join(format!("{}-backup", record.operation_id)))
            .expect("backup directory");
        assert_eq!(
            classify_legacy_prepared_no_mutation(&record, &directory, 1, false).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        fs::remove_dir_all(directory).expect("remove classifier directory");
    }

    #[test]
    fn legacy_marker_binding_rejects_replaced_or_mutated_artifacts() {
        let record = legacy_fixture();
        let artifact = LegacyArtifact {
            record: record.clone(),
            path: std::env::temp_dir().join("legacy.jsonl"),
            sha256: "a".repeat(64),
            filesystem_identity: "legacy-file-identity".into(),
            size: 100,
        };
        let marker = LegacyCloseMarker {
            schema_version: LEGACY_CLOSE_SCHEMA_VERSION,
            operation_id: record.operation_id.clone(),
            classification: LEGACY_CLOSE_CLASSIFICATION.into(),
            legacy_journal_sha256: artifact.sha256.clone(),
            legacy_journal_filesystem_identity: artifact.filesystem_identity.clone(),
            legacy_journal_size: artifact.size,
            root_identity: record.root_identity.clone(),
            target_evidence_digest: "b".repeat(64),
            identity_schema_version: IDENTITY_SCHEMA_VERSION,
            threat_model_version: LEGACY_CLOSE_THREAT_MODEL_VERSION.into(),
        };
        assert!(marker_matches_artifact(&marker, &artifact, &"b".repeat(64)));
        assert!(marker_matches_artifact(&marker, &artifact, &"b".repeat(64)));

        let mut replaced = artifact.clone();
        replaced.sha256 = "c".repeat(64);
        assert!(!marker_matches_artifact(
            &marker,
            &replaced,
            &"b".repeat(64)
        ));
        let mut wrong_operation = marker.clone();
        wrong_operation.operation_id = "pm13-batch-other".into();
        assert!(!marker_matches_artifact(
            &wrong_operation,
            &artifact,
            &"b".repeat(64)
        ));
        let mut corrupt = marker;
        corrupt.target_evidence_digest = "not-a-digest".into();
        assert!(!marker_matches_artifact(
            &corrupt,
            &artifact,
            &"b".repeat(64)
        ));
    }
}
