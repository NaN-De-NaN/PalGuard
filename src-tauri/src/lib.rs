mod app_metadata;
mod config_edit;
mod dedicated_server;
mod inventory;
mod logic_mod_bundle;
mod logic_mod_install;
mod logic_mod_toggle;
mod logic_mod_uninstall;
mod logic_mod_update;
mod manual_pak_batch;
mod manual_pak_batch_install;
mod manual_pak_batch_uninstall;
mod manual_pak_install;
mod manual_pak_uninstall;
mod manual_pak_write;
// PM-12D's transaction engine is intentionally proof-only until a separately
// authorized stage supplies real-target ownership and write gates.
#[allow(dead_code)]
mod palschema_transaction;
mod prerequisite;
mod profiles;
mod safety_center;
mod scan_history;
mod support_pack;
mod transaction;
mod ue4ss_management;
mod ue4ss_mods_txt;
mod update_check;
mod whole_mod;
mod workshop;

use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::collections::HashSet;
use std::fs;
use std::fs::OpenOptions;
#[cfg(windows)]
use std::io::Read;
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::{Command, Stdio};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
#[cfg(windows)]
use std::thread;
#[cfg(windows)]
use std::time::{Duration, Instant};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::Manager;

pub const MVP1_FIXTURE_LOCATOR: &str = "repo://fixtures/mvp1-steam-client";
const SCAN_RESULT_VERSION: &str = "mvp3.scan-result.v1";
const DEFAULT_MAX_OBSERVATIONS: usize = 128;
const MAX_DIRECTORY_ENTRIES_PER_AREA: usize = 64;
const MAX_HELPER_OUTPUT_BYTES: usize = 1024 * 1024;
const MAX_REPORT_CONTENT_BYTES: usize = 2 * 1024 * 1024;
const REPORT_DIRECTORY: &str = "reports";
const UE4SS_PACKAGE_INSTALL_BASE: &str = "Pal/Binaries/Win64";
const PM20_REAL_UE4SS_APPLY_AUTHORIZATION: &str = "GO_PM20_REAL_UE4SS_APPLY_PROOF";
const PM20_REAL_UE4SS_APPLY_ROOT: &str = r"D:\steam\steamapps\common\Palworld";
const PM20_REAL_UE4SS_REQUIRED: &str = "2281fa31";
const PM20_REAL_UE4SS_ARCHIVE_SHA256: &str =
    "f7543d57f8fdf5eab3731ac52121e6e7ff142fb3bfa17156e931037d0e44875b";
const PM20_REAL_UE4SS_ADD_TARGETS: &[&str] =
    &[r"ue4ss\UE4SS.dll", r"ue4ss\UE4SS_SDK_Backends\UE4SS.json"];
const PM20_REAL_UE4SS_REPLACE_TARGETS: &[&str] = &["dwmapi.dll", r"ue4ss\MemberVariableLayout.ini"];
const PM20_REAL_UE4SS_BACKUP_TARGETS: &[&str] = &["dwmapi.dll", r"ue4ss\MemberVariableLayout.ini"];
static REPORT_FILENAME_COUNTER: AtomicU64 = AtomicU64::new(0);
static UE4SS_OPERATION_COUNTER: AtomicU64 = AtomicU64::new(0);
#[cfg(windows)]
const HELPER_TIMEOUT: Duration = Duration::from_secs(15);
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ScanRequest {
    pub candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PrerequisiteCheckRequest {
    pub candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PalSchemaAdoptionAssessmentRequest {
    pub candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Ue4ssUpdatePlanRequest {
    pub candidate_root: String,
    pub selected_pal_schema_release_id: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PrepareUe4ssUpdateRequest {
    pub candidate_root: String,
    pub selected_pal_schema_release_id: u64,
    pub approved: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ExecuteUe4ssUpdateRequest {
    pub operation_id: String,
    pub approved: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AuthorizePm20RealUe4ssApplyRequest {
    pub authorization: String,
    pub candidate_root: String,
    pub operation_id: String,
    pub approval_digest: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DiscoverUe4ssRecoveryRequest {
    pub candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RecoverUe4ssTransactionRequest {
    pub candidate_root: String,
    pub operation_id: String,
    pub approved: bool,
    pub approval_digest: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssApplyResponse {
    pub(crate) status: String,
    pub(crate) operation_id: Option<String>,
    pub(crate) approval_required: bool,
    pub(crate) approval_digest: Option<String>,
    pub(crate) root_identity: Option<String>,
    pub(crate) target_release: Option<String>,
    pub(crate) target_asset: Option<String>,
    pub(crate) target_archive_sha256: Option<String>,
    pub(crate) add_targets: Vec<String>,
    pub(crate) replace_targets: Vec<String>,
    pub(crate) backup_targets: Vec<String>,
    pub(crate) protected_refs: Vec<String>,
    pub(crate) unknown_refs: Vec<String>,
    pub(crate) expected_post_state: Vec<ue4ss_management::Ue4ssExpectedPostState>,
    pub(crate) plan: Option<ue4ss_management::Ue4ssUpdatePlan>,
    pub(crate) blockers: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ue4ssRecoveryResponse {
    pub(crate) status: String,
    pub(crate) operation_id: Option<String>,
    pub(crate) approval_required: bool,
    pub(crate) approval_digest: Option<String>,
    pub(crate) root_ref: Option<String>,
    pub(crate) root_identity: Option<String>,
    pub(crate) phase: Option<String>,
    pub(crate) target_count: usize,
    pub(crate) add_targets: Vec<String>,
    pub(crate) replace_targets: Vec<String>,
    pub(crate) backup_targets: Vec<String>,
    pub(crate) blockers: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Ue4ssApplyState {
    pending: Mutex<Option<PendingUe4ssUpdate>>,
    pm20_proof_authorization: Mutex<Option<Pm20RealUe4ssApplyProofAuthorization>>,
    operation_gate: Mutex<()>,
}

#[derive(Debug, Clone)]
struct PendingUe4ssUpdate {
    operation_id: String,
    approval_digest: String,
    root: PathBuf,
    root_ref: String,
    root_identity: String,
    plan: ue4ss_management::Ue4ssUpdatePlan,
    archive: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Pm20RealUe4ssApplyProofAuthorization {
    authorization: String,
    candidate_root: String,
    root_identity: String,
    required_ue4ss: String,
    archive_sha256: String,
    add_targets: Vec<String>,
    replace_targets: Vec<String>,
    backup_targets: Vec<String>,
    unknown_refs: usize,
    protected_mutations: usize,
    operation_id: String,
    approval_digest: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ExportDiagnosticReportRequest {
    pub format: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDiagnosticReportResponse {
    pub filename: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub version: &'static str,
    pub target: &'static str,
    pub root_identity: Option<String>,
    pub complete: bool,
    pub observations: Vec<Observation>,
    pub diagnostics: Vec<String>,
    pub limits: ScanLimits,
    pub inventory: inventory::InventoryResult,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ue4ssRuntimeModuleEvidence {
    pub status: &'static str,
    pub observed_process_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub id: String,
    pub relative_path: String,
    pub kind: &'static str,
    pub status: &'static str,
    pub area: &'static str,
    pub byte_size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ManualPakFreshEvidence {
    pub source_ref: String,
    pub destination_ref: String,
    pub root_identity: String,
    pub source_identity: String,
    pub source_byte_size: u64,
    pub source_last_write_time: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanLimits {
    pub max_observations: usize,
    pub observations_returned: usize,
}

fn bounded_observations(observations: &[Observation]) -> Vec<inventory::BoundedObservation> {
    observations
        .iter()
        .map(|observation| inventory::BoundedObservation {
            relative_path: observation.relative_path.clone(),
            kind: observation.kind.to_owned(),
            status: observation.status.to_owned(),
            area: observation.area.to_owned(),
            byte_size: observation.byte_size,
        })
        .collect()
}

fn detect_inventory(observations: &[Observation]) -> inventory::InventoryResult {
    inventory::detect_all(&bounded_observations(observations))
}

const PALSCHEMA_WORKSHOP_LOCATOR: &str = "pal\\binaries\\win64\\ue4ss\\mods\\palschema";

fn palschema_workshop_evidence(items: &[inventory::InventoryItem]) -> bool {
    items.iter().any(|item| {
        item.technology_candidate.eq_ignore_ascii_case("workshop")
            && item
                .relative_path
                .replace('/', "\\")
                .eq_ignore_ascii_case(PALSCHEMA_WORKSHOP_LOCATOR)
    })
}

#[cfg(windows)]
fn detect_inventory_with_workshop_scope(
    observations: &[Observation],
    failures: &[NativeAreaFailure],
    workshop_scope: inventory::WorkshopScopeStatus,
) -> inventory::InventoryResult {
    let bounded = bounded_observations(observations);
    let mut detectors = vec![
        inventory::detect_manual_paks(&bounded),
        inventory::detect_logic_mods(&bounded),
        inventory::detect_ue4ss(&bounded),
        inventory::detect_lua(&bounded),
        inventory::detect_palschema(&bounded),
        inventory::detect_workshop_with_scope(&bounded, workshop_scope),
    ];
    for failure in failures {
        let mut affected = match failure.detector.as_str() {
            "manual-pak" => vec!["manualPak"],
            "logic-mod" => vec!["logicMods"],
            "ue4ss" => vec!["ue4ss"],
            "lua" => vec!["lua"],
            "palschema" => vec!["palSchema"],
            _ => Vec::new(),
        };
        if failure.detector == "ue4ss"
            && matches!(
                failure.relative_path.as_str(),
                "Pal\\Binaries\\Win64\\Mods"
                    | "Pal\\Binaries\\Win64\\ue4ss"
                    | "Pal\\Binaries\\Win64\\ue4ss\\Mods"
            )
        {
            affected.push("lua");
            if failure
                .relative_path
                .starts_with("Pal\\Binaries\\Win64\\ue4ss")
            {
                affected.push("palSchema");
            }
        }
        for detector_name in affected {
            if let Some(detector) = detectors
                .iter_mut()
                .find(|detector| detector.detector == detector_name)
            {
                detector.status = inventory::DetectorStatus::Incomplete;
                detector.diagnostics.push(format!(
                    "DETECTOR_AREA_INCOMPLETE:{}:{}",
                    failure.relative_path, failure.code
                ));
            }
        }
    }
    inventory::compose_inventory(&bounded, detectors)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanError {
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for ScanError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ScanError {}

impl From<ScanError> for String {
    fn from(error: ScanError) -> Self {
        error.to_string()
    }
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeRootResponse {
    #[serde(rename = "protocolVersion")]
    protocol_version: u32,
    #[serde(rename = "requestId")]
    request_id: String,
    operation: String,
    status: String,
    complete: bool,
    host: serde_json::Value,
    #[serde(rename = "rootLocator")]
    root_locator: String,
    environment: serde_json::Value,
    #[serde(rename = "pathEvidence")]
    path_evidence: serde_json::Value,
    root: serde_json::Value,
    ancestors: serde_json::Value,
    #[serde(rename = "requiredChains")]
    required_chains: serde_json::Value,
    #[serde(rename = "contradictionProbes")]
    contradiction_probes: serde_json::Value,
    #[serde(rename = "initialSnapshot")]
    initial_snapshot: serde_json::Value,
    #[serde(rename = "confirmationSnapshot")]
    confirmation_snapshot: serde_json::Value,
    #[serde(rename = "initialEntries")]
    initial_entries: NativeEntries,
    #[serde(rename = "confirmationEntries")]
    confirmation_entries: NativeEntries,
    #[serde(rename = "evidenceLevel")]
    evidence_level: String,
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeWorkshopResponse {
    #[serde(rename = "protocolVersion")]
    protocol_version: u32,
    #[serde(rename = "requestId")]
    request_id: String,
    operation: String,
    status: String,
    complete: bool,
    #[serde(rename = "rootLocator")]
    root_locator: String,
    scope: NativeWorkshopScope,
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct NativeUe4ssRuntimeResponse {
    protocol_version: u32,
    request_id: String,
    operation: String,
    status: String,
    complete: bool,
    root_locator: String,
    observed_process_count: u32,
    module_paths: Vec<String>,
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeWorkshopScope {
    #[serde(rename = "relativePath")]
    relative_path: String,
    #[serde(rename = "appId")]
    app_id: String,
    status: String,
    entries: Vec<NativeWorkshopEntry>,
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeWorkshopEntry {
    name: String,
    #[serde(rename = "objectKind")]
    object_kind: String,
    #[serde(rename = "fileAttributes")]
    file_attributes: u32,
    #[serde(rename = "reparseTag")]
    reparse_tag: u32,
    #[serde(rename = "candidateFileId128")]
    candidate_file_id128: String,
    #[serde(rename = "parentHandleValid")]
    parent_handle_valid: bool,
    #[serde(rename = "reopenAttempted")]
    reopen_attempted: bool,
    #[serde(rename = "reopenSucceeded")]
    reopen_succeeded: bool,
    #[serde(rename = "candidateMatchesHandle")]
    candidate_matches_handle: bool,
    #[serde(rename = "childClosed")]
    child_closed: bool,
    #[serde(rename = "pathFallback")]
    path_fallback: bool,
}

#[cfg(windows)]
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct NativeEntries {
    #[serde(rename = "contentPaks")]
    content_paks: Vec<NativeEntry>,
    #[serde(rename = "binariesWin64")]
    binaries_win64: Vec<NativeEntry>,
    #[serde(rename = "modPaths")]
    mod_paths: Vec<NativeEntry>,
    #[serde(rename = "areaFailures")]
    area_failures: Vec<NativeAreaFailure>,
}

#[cfg(windows)]
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct NativeAreaFailure {
    detector: String,
    #[serde(rename = "relativePath")]
    relative_path: String,
    code: String,
}

#[cfg(windows)]
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct NativeEntry {
    #[serde(rename = "relativePath")]
    relative_path: String,
    #[serde(rename = "objectKind")]
    object_kind: String,
    #[serde(rename = "byteSize")]
    byte_size: u64,
    #[serde(rename = "lastWriteTimeUtcFileTime")]
    last_write_time_utc_file_time: u64,
    identity: serde_json::Value,
}

#[cfg(windows)]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeRequest<'a> {
    protocol_version: u32,
    request_id: &'a str,
    operation: &'a str,
    candidate_root: &'a str,
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeErrorResponse {
    #[serde(rename = "protocolVersion")]
    protocol_version: u32,
    #[serde(rename = "requestId")]
    request_id: String,
    operation: String,
    status: String,
    complete: bool,
    error: NativeErrorBody,
}

#[cfg(windows)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeErrorBody {
    code: String,
}

pub(crate) struct NoDuplicateJsonKeys;

impl<'de> Deserialize<'de> for NoDuplicateJsonKeys {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(NoDuplicateJsonKeysVisitor)
    }
}

struct NoDuplicateJsonKeysVisitor;

impl<'de> Visitor<'de> for NoDuplicateJsonKeysVisitor {
    type Value = NoDuplicateJsonKeys;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("JSON without duplicate object keys")
    }

    fn visit_bool<E>(self, _value: bool) -> Result<Self::Value, E> {
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_i64<E>(self, _value: i64) -> Result<Self::Value, E> {
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_u64<E>(self, _value: u64) -> Result<Self::Value, E> {
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_f64<E>(self, _value: f64) -> Result<Self::Value, E> {
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_str<E>(self, _value: &str) -> Result<Self::Value, E> {
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_string<E>(self, _value: String) -> Result<Self::Value, E> {
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        while sequence.next_element::<NoDuplicateJsonKeys>()?.is_some() {}
        Ok(NoDuplicateJsonKeys)
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut keys = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !keys.insert(key) {
                return Err(serde::de::Error::custom("duplicate JSON object key"));
            }
            map.next_value::<NoDuplicateJsonKeys>()?;
        }
        Ok(NoDuplicateJsonKeys)
    }
}

#[cfg(windows)]
fn native_error(code: &str) -> ScanError {
    let stable_code = match code {
        "TARGET_CHANGED_DURING_SCAN" => "TARGET_CHANGED_DURING_SCAN",
        "REPARSE_REJECTED" => "REPARSE_REJECTED",
        "UNSUPPORTED_FILESYSTEM" => "UNSUPPORTED_FILESYSTEM",
        "UNSUPPORTED_VOLUME_TYPE" => "UNSUPPORTED_VOLUME_TYPE",
        "HOST_TUPLE_UNSUPPORTED" => "HOST_TUPLE_UNSUPPORTED",
        "REQUIRED_OBJECT_MISSING" => "REQUIRED_OBJECT_MISSING",
        "ENUMERATION_LIMIT_EXCEEDED" => "LIMIT_EXCEEDED",
        _ => "NATIVE_OBSERVATION_FAILED",
    };
    ScanError {
        code: stable_code,
        message: format!("native helper rejected the bounded observation ({code})"),
    }
}

#[cfg(windows)]
fn resolve_native_helper() -> Result<PathBuf, ScanError> {
    let current_exe = std::env::current_exe().map_err(|error| ScanError {
        code: "HELPER_UNAVAILABLE",
        message: format!("cannot resolve PalGuard executable boundary: {error}"),
    })?;
    let colocated_helper = current_exe
        .parent()
        .ok_or_else(|| ScanError {
            code: "HELPER_UNAVAILABLE",
            message: "PalGuard executable has no parent directory".into(),
        })?
        .join("b1_helper.exe");
    let dev_helper = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tmp/windows-primitive-p0-build/b1/Release/b1_helper.exe");
    // Release builds only use the bundled sidecar next to PalGuard.exe; the
    // repository build output is a development convenience for debug builds.
    let helper = if cfg!(debug_assertions) && dev_helper.exists() {
        dev_helper
    } else {
        colocated_helper
    };
    Ok(helper)
}

#[cfg(windows)]
fn run_native_helper(
    helper: &Path,
    request: &NativeRequest<'_>,
) -> Result<serde_json::Value, ScanError> {
    let input = serde_json::to_vec(request).map_err(|error| ScanError {
        code: "NATIVE_OBSERVATION_FAILED",
        message: format!("cannot encode bounded helper request: {error}"),
    })?;
    let mut child = Command::new(&helper)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| ScanError {
            code: "HELPER_UNAVAILABLE",
            message: format!("backend-owned native helper is unavailable: {error}"),
        })?;
    child
        .stdin
        .take()
        .ok_or_else(|| ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: "native helper stdin was unavailable".into(),
        })?
        .write_all(&input)
        .map_err(|error| ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: format!("cannot send bounded helper request: {error}"),
        })?;
    let stdout = child.stdout.take().ok_or_else(|| ScanError {
        code: "NATIVE_OBSERVATION_FAILED",
        message: "native helper stdout was unavailable".into(),
    })?;
    let reader = thread::spawn(move || {
        let mut response_bytes = Vec::new();
        stdout
            .take((MAX_HELPER_OUTPUT_BYTES + 1) as u64)
            .read_to_end(&mut response_bytes)
            .map(|_| response_bytes)
    });
    let deadline = Instant::now() + HELPER_TIMEOUT;
    let exit_status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err(ScanError {
                    code: "HELPER_TIMEOUT",
                    message: "native helper exceeded the bounded execution deadline".into(),
                });
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err(ScanError {
                    code: "NATIVE_OBSERVATION_FAILED",
                    message: format!("cannot observe native helper completion: {error}"),
                });
            }
        }
    };
    let response_bytes = reader
        .join()
        .map_err(|_| ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: "native helper response reader failed".into(),
        })?
        .map_err(|error| ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: format!("cannot read bounded helper response: {error}"),
        })?;
    if response_bytes.len() > MAX_HELPER_OUTPUT_BYTES {
        return Err(ScanError {
            code: "LIMIT_EXCEEDED",
            message: "native helper exceeded the bounded response limit".into(),
        });
    }
    if !exit_status.success() {
        return Err(ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: format!("native helper exited unsuccessfully ({exit_status})"),
        });
    }
    serde_json::from_slice::<NoDuplicateJsonKeys>(&response_bytes).map_err(|error| ScanError {
        code: "NATIVE_OBSERVATION_FAILED",
        message: format!("native helper returned ambiguous JSON: {error}"),
    })?;
    let value: serde_json::Value =
        serde_json::from_slice(&response_bytes).map_err(|error| ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: format!("native helper returned malformed JSON: {error}"),
        })?;
    if value.get("status").and_then(serde_json::Value::as_str) != Some("ok") {
        let response: NativeErrorResponse =
            serde_json::from_slice(&response_bytes).map_err(|error| ScanError {
                code: "NATIVE_OBSERVATION_FAILED",
                message: format!("native helper returned a malformed error envelope: {error}"),
            })?;
        if response.protocol_version != request.protocol_version
            || response.request_id != request.request_id
            || response.operation != request.operation
            || response.status != "error"
            || response.complete
            || !is_known_native_error_code(&response.error.code)
        {
            return Err(ScanError {
                code: "NATIVE_OBSERVATION_FAILED",
                message: "native helper error response failed correlation checks".into(),
            });
        }
        return Err(native_error(&response.error.code));
    }
    Ok(value)
}

#[cfg(windows)]
fn scan_real_root(candidate_root: &str) -> Result<ScanResult, ScanError> {
    let helper = resolve_native_helper()?;
    let request = NativeRequest {
        protocol_version: 1,
        request_id: "palguard-mvp3-scan",
        operation: "observe-palworld-root",
        candidate_root,
    };
    let value = run_native_helper(&helper, &request)?;
    let response: NativeRootResponse =
        serde_json::from_value(value).map_err(|error| ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: format!("native helper returned an unexpected bounded DTO: {error}"),
        })?;
    validate_native_root(&response, candidate_root)?;
    if response.initial_entries != response.confirmation_entries {
        return Err(ScanError {
            code: "TARGET_CHANGED_DURING_SCAN",
            message: "approved Palworld scan areas changed during the bounded scan".into(),
        });
    }
    let all_entries = response
        .initial_entries
        .content_paks
        .iter()
        .chain(response.initial_entries.binaries_win64.iter())
        .chain(response.initial_entries.mod_paths.iter());
    let mut observations = Vec::new();
    for (index, entry) in all_entries.enumerate() {
        if index >= DEFAULT_MAX_OBSERVATIONS {
            return Err(ScanError {
                code: "LIMIT_EXCEEDED",
                message: "scan exceeded the bounded observation limit".into(),
            });
        }
        let kind = if entry.object_kind == "directory" {
            "directory"
        } else if entry.relative_path.to_ascii_lowercase().ends_with(".pak") {
            "pak"
        } else if entry.relative_path.to_ascii_lowercase().ends_with(".dll") {
            "native-loader"
        } else {
            "file"
        };
        let area = if entry.relative_path.starts_with("Pal\\Content\\Paks\\") {
            "content-paks"
        } else if entry
            .relative_path
            .starts_with("Pal\\Binaries\\Win64\\ue4ss\\Mods\\")
        {
            "ue4ss-mods"
        } else if entry
            .relative_path
            .starts_with("Pal\\Binaries\\Win64\\Mods\\")
        {
            "legacy-ue4ss-mods"
        } else {
            "binaries-win64"
        };
        observations.push(Observation {
            id: format!("obs-{area}-{index}"),
            relative_path: entry.relative_path.clone(),
            kind,
            status: "observed",
            area,
            byte_size: entry.byte_size,
        });
    }
    let workshop_scope = observe_workshop_scope(&helper, candidate_root, &mut observations);
    let observations_returned = observations.len();
    let inventory = detect_inventory_with_workshop_scope(
        &observations,
        &response.initial_entries.area_failures,
        workshop_scope,
    );
    let complete = inventory.complete;
    let diagnostics = inventory.diagnostics.clone();
    Ok(ScanResult {
        version: SCAN_RESULT_VERSION,
        target: "steam-client",
        root_identity: Some(
            serde_json::to_string(response.root.get("identity").ok_or_else(|| ScanError {
                code: "NATIVE_OBSERVATION_FAILED",
                message: "native root identity was not returned".into(),
            })?)
            .map_err(|_| ScanError {
                code: "NATIVE_OBSERVATION_FAILED",
                message: "native root identity could not be serialized".into(),
            })?,
        ),
        complete,
        observations,
        diagnostics,
        limits: ScanLimits {
            max_observations: DEFAULT_MAX_OBSERVATIONS,
            observations_returned,
        },
        inventory,
    })
}

#[cfg(windows)]
fn valid_lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value.bytes().any(|byte| byte != b'0')
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

#[cfg(windows)]
fn validate_native_workshop(
    response: &NativeWorkshopResponse,
    candidate_root: &str,
) -> Result<(), ScanError> {
    if response.protocol_version != 1
        || response.request_id != "palguard-mvp3-workshop"
        || response.operation != "observe-palworld-workshop"
        || response.status != "ok"
        || !response.complete
        || response.root_locator != candidate_root
        || response.scope.relative_path != "steamapps\\workshop\\content\\1623730"
        || response.scope.app_id != "1623730"
        || !matches!(response.scope.status.as_str(), "observed" | "unavailable")
        || response.scope.status == "unavailable" && !response.scope.entries.is_empty()
        || response.scope.entries.len() > DEFAULT_MAX_OBSERVATIONS
    {
        return Err(ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: "native Workshop evidence failed operation, locator, scope, or bound checks"
                .into(),
        });
    }
    for entry in &response.scope.entries {
        if !valid_native_component(&entry.name)
            || !matches!(entry.object_kind.as_str(), "file" | "directory")
            || (entry.object_kind == "directory") != (entry.file_attributes & 0x10 != 0)
            || entry.file_attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || entry.reparse_tag != 0
            || !valid_lower_hex(&entry.candidate_file_id128, 32)
            || !entry.parent_handle_valid
            || !entry.reopen_attempted
            || !entry.reopen_succeeded
            || !entry.candidate_matches_handle
            || !entry.child_closed
            || entry.path_fallback
        {
            return Err(ScanError {
                code: "NATIVE_OBSERVATION_FAILED",
                message: "native Workshop entry failed bounded handle evidence validation".into(),
            });
        }
    }
    Ok(())
}

#[cfg(windows)]
fn observe_workshop_scope(
    helper: &Path,
    candidate_root: &str,
    observations: &mut Vec<Observation>,
) -> inventory::WorkshopScopeStatus {
    let request = NativeRequest {
        protocol_version: 1,
        request_id: "palguard-mvp3-workshop",
        operation: "observe-palworld-workshop",
        candidate_root,
    };
    let response = run_native_helper(helper, &request)
        .and_then(|value| {
            serde_json::from_value::<NativeWorkshopResponse>(value).map_err(|error| ScanError {
                code: "NATIVE_OBSERVATION_FAILED",
                message: format!("native helper returned an unexpected Workshop DTO: {error}"),
            })
        })
        .and_then(|response| {
            validate_native_workshop(&response, candidate_root)?;
            Ok(response)
        });

    let response = match response {
        Ok(response) => response,
        Err(error) => return inventory::WorkshopScopeStatus::Failed(error.code.to_owned()),
    };
    if response.scope.status == "unavailable" {
        return inventory::WorkshopScopeStatus::Unavailable;
    }

    for entry in response.scope.entries.iter().filter(|entry| {
        entry.object_kind == "directory"
            && entry.name.len() <= 32
            && entry.name.bytes().all(|byte| byte.is_ascii_digit())
            && !entry.name.is_empty()
    }) {
        if observations.len() >= DEFAULT_MAX_OBSERVATIONS {
            return inventory::WorkshopScopeStatus::Failed("LIMIT_EXCEEDED".to_owned());
        }
        let index = observations.len();
        observations.push(Observation {
            id: format!("obs-external-workshop-{index}"),
            relative_path: format!("SteamWorkshop\\1623730\\{}", entry.name),
            kind: "directory",
            status: "observed",
            area: "external-workshop",
            byte_size: 0,
        });
    }
    inventory::WorkshopScopeStatus::Observed
}

#[cfg(not(windows))]
fn scan_real_root(_candidate_root: &str) -> Result<ScanResult, ScanError> {
    Err(ScanError {
        code: "UNSUPPORTED_HOST",
        message: "real Palworld roots require the supported Windows host tuple".into(),
    })
}

#[cfg(windows)]
pub(crate) fn observe_manual_pak_candidate(
    candidate_root: &str,
    selected_item_id: &str,
) -> Result<ManualPakFreshEvidence, String> {
    observe_manual_pak_candidate_for_action(candidate_root, selected_item_id, false)
}

#[cfg(windows)]
pub(crate) fn observe_manual_pak_enable_candidate(
    candidate_root: &str,
    selected_item_id: &str,
) -> Result<ManualPakFreshEvidence, String> {
    observe_manual_pak_candidate_for_action(candidate_root, selected_item_id, true)
}

#[cfg(windows)]
fn observe_manual_pak_candidate_for_action(
    candidate_root: &str,
    selected_item_id: &str,
    enable: bool,
) -> Result<ManualPakFreshEvidence, String> {
    let helper = resolve_native_helper().map_err(|error| error.to_string())?;
    let request = NativeRequest {
        protocol_version: 1,
        request_id: "palguard-mvp3-scan",
        operation: "observe-palworld-root",
        candidate_root,
    };
    let value = run_native_helper(&helper, &request).map_err(|error| error.to_string())?;
    let response: NativeRootResponse = serde_json::from_value(value)
        .map_err(|error| format!("NATIVE_OBSERVATION_FAILED: {error}"))?;
    validate_native_root(&response, candidate_root).map_err(|error| error.to_string())?;
    if response.initial_entries != response.confirmation_entries {
        return Err("TARGET_CHANGED_SINCE_PREVIEW".into());
    }
    if response
        .initial_entries
        .area_failures
        .iter()
        .any(|failure| failure.detector == "manual-pak")
    {
        return Err("DETECTOR_INCOMPLETE".into());
    }
    let selected = response
        .initial_entries
        .content_paks
        .iter()
        .find(|entry| {
            let normalized = entry.relative_path.replace('/', "\\").to_ascii_lowercase();
            format!("manual-pak:{normalized}") == selected_item_id
        })
        .ok_or_else(|| "SELECTED_ITEM_NOT_FOUND".to_string())?;
    let source_ref = selected.relative_path.replace('/', "\\");
    let source_name = source_ref
        .strip_prefix("Pal\\Content\\Paks\\")
        .filter(|suffix| !suffix.is_empty() && !suffix.contains('\\'))
        .ok_or_else(|| "UNSUPPORTED_SOURCE_LAYOUT".to_string())?;
    let source_name_lower = source_name.to_ascii_lowercase();
    let valid_source = if enable {
        source_name_lower.ends_with(".pak.disabled")
            && !source_name_lower[..source_name_lower.len() - ".disabled".len()]
                .ends_with(".disabled")
            && !source_name.eq_ignore_ascii_case("Pal-Windows.pak.disabled")
    } else {
        source_name_lower.ends_with(".pak")
            && !source_name_lower.ends_with(".pak.disabled")
            && !source_name.eq_ignore_ascii_case("Pal-Windows.pak")
    };
    if selected.object_kind != "file" || !valid_source {
        return Err("UNSUPPORTED_SOURCE".into());
    }
    let destination_ref = if enable {
        source_ref[..source_ref.len() - ".disabled".len()].to_owned()
    } else {
        format!("{source_ref}.disabled")
    };
    let destination_present = response
        .initial_entries
        .content_paks
        .iter()
        .any(|entry| entry.relative_path.eq_ignore_ascii_case(&destination_ref));
    if destination_present {
        return Err("DESTINATION_ALREADY_EXISTS".into());
    }
    Ok(ManualPakFreshEvidence {
        source_ref,
        destination_ref,
        root_identity: serde_json::to_string(
            response
                .root
                .get("identity")
                .ok_or_else(|| "ROOT_IDENTITY_UNVERIFIED".to_string())?,
        )
        .map_err(|_| "ROOT_IDENTITY_UNVERIFIED".to_string())?,
        source_identity: serde_json::to_string(&selected.identity)
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?,
        source_byte_size: selected.byte_size,
        source_last_write_time: selected.last_write_time_utc_file_time,
    })
}

#[cfg(not(windows))]
pub(crate) fn observe_manual_pak_candidate(
    _candidate_root: &str,
    _selected_item_id: &str,
) -> Result<ManualPakFreshEvidence, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(not(windows))]
pub(crate) fn observe_manual_pak_enable_candidate(
    _candidate_root: &str,
    _selected_item_id: &str,
) -> Result<ManualPakFreshEvidence, String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
fn validate_native_root(
    response: &NativeRootResponse,
    candidate_root: &str,
) -> Result<(), ScanError> {
    if response.protocol_version != 1
        || response.request_id != "palguard-mvp3-scan"
        || response.operation != "observe-palworld-root"
        || response.status != "ok"
        || !response.complete
        || response.root_locator != candidate_root
        || response.evidence_level != "E1"
    {
        return Err(ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: "native root evidence failed the operation, locator, or completeness checks"
                .into(),
        });
    }
    let host_ok = has_exact_fields(
        &response.host,
        &[
            "majorVersion",
            "minorVersion",
            "buildNumber",
            "productType",
            "nativeMachine",
        ],
    ) && response
        .host
        .get("majorVersion")
        .and_then(serde_json::Value::as_u64)
        == Some(10)
        && response
            .host
            .get("minorVersion")
            .and_then(serde_json::Value::as_u64)
            == Some(0)
        && response
            .host
            .get("buildNumber")
            .and_then(serde_json::Value::as_u64)
            == Some(26200)
        && response
            .host
            .get("productType")
            .and_then(serde_json::Value::as_str)
            == Some("workstation")
        && response
            .host
            .get("nativeMachine")
            .and_then(serde_json::Value::as_str)
            == Some("amd64");
    let environment_ok = has_exact_fields(
        &response.environment,
        &[
            "windowsVersion",
            "architecture",
            "driveType",
            "filesystem",
            "namespace",
            "network",
            "caseSensitive",
        ],
    ) && response
        .environment
        .get("windowsVersion")
        .and_then(serde_json::Value::as_str)
        == Some("Windows 11")
        && response
            .environment
            .get("architecture")
            .and_then(serde_json::Value::as_str)
            == Some("x64")
        && response
            .environment
            .get("driveType")
            .and_then(serde_json::Value::as_str)
            == Some("local-fixed")
        && response
            .environment
            .get("filesystem")
            .and_then(serde_json::Value::as_str)
            == Some("NTFS")
        && response
            .environment
            .get("namespace")
            .and_then(serde_json::Value::as_str)
            == Some("DOS")
        && response
            .environment
            .get("network")
            .and_then(serde_json::Value::as_bool)
            == Some(false)
        && response
            .environment
            .get("caseSensitive")
            .and_then(serde_json::Value::as_bool)
            == Some(false);
    let case_sensitive = response
        .environment
        .get("caseSensitive")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    let path_ok = valid_path_evidence(&response.path_evidence, candidate_root, case_sensitive);
    if !host_ok
        || !environment_ok
        || !path_ok
        || response.initial_entries.content_paks.len() > 128
        || response.initial_entries.binaries_win64.len() > 128
        || response.initial_entries.mod_paths.len() > 128
        || response.initial_entries.area_failures.len() > 16
        || !validate_native_structure(response, candidate_root)
    {
        return Err(ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: "native root evidence failed host, volume, path, or entry bounds".into(),
        });
    }
    for (entries, prefix) in [
        (
            &response.initial_entries.content_paks,
            "Pal\\Content\\Paks\\",
        ),
        (
            &response.initial_entries.binaries_win64,
            "Pal\\Binaries\\Win64\\",
        ),
    ] {
        for entry in entries {
            let child = entry.relative_path.strip_prefix(prefix);
            let approved = child.map(valid_native_component).unwrap_or(false);
            let root_volume = response.root.get("identity").and_then(identity_volume);
            if !approved
                || (entry.object_kind != "file" && entry.object_kind != "directory")
                || !valid_identity(&entry.identity)
                || entry
                    .identity
                    .get("volumeSerialNumber")
                    .and_then(serde_json::Value::as_str)
                    != root_volume
            {
                return Err(ScanError {
                    code: "NATIVE_OBSERVATION_FAILED",
                    message:
                        "native helper returned an entry outside the approved direct-child areas"
                            .into(),
                });
            }
        }
    }
    let root_volume = response.root.get("identity").and_then(identity_volume);
    for entry in &response.initial_entries.mod_paths {
        if !valid_native_mod_path(&entry.relative_path)
            || (entry.object_kind != "file" && entry.object_kind != "directory")
            || !valid_identity(&entry.identity)
            || entry
                .identity
                .get("volumeSerialNumber")
                .and_then(serde_json::Value::as_str)
                != root_volume
        {
            return Err(ScanError {
                code: "NATIVE_OBSERVATION_FAILED",
                message: "native helper returned an entry outside the finite approved MOD paths"
                    .into(),
            });
        }
    }
    if !response
        .initial_entries
        .area_failures
        .iter()
        .all(valid_native_area_failure)
    {
        return Err(ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: "native helper returned an invalid detector area failure".into(),
        });
    }
    Ok(())
}

#[cfg(windows)]
fn has_exact_fields(value: &serde_json::Value, fields: &[&str]) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    object.len() == fields.len() && fields.iter().all(|field| object.contains_key(*field))
}

#[cfg(windows)]
fn valid_path_evidence(
    value: &serde_json::Value,
    candidate_root: &str,
    case_sensitive: bool,
) -> bool {
    if !has_exact_fields(
        value,
        &[
            "namespace",
            "drive",
            "components",
            "finalNameComponents",
            "finalNameAvailable",
            "finalNameMatches",
            "aliasSubstitution",
            "unicodeAmbiguity",
        ],
    ) || value.get("namespace").and_then(serde_json::Value::as_str) != Some("DOS")
        || value
            .get("finalNameAvailable")
            .and_then(serde_json::Value::as_bool)
            != Some(true)
        || value
            .get("finalNameMatches")
            .and_then(serde_json::Value::as_bool)
            != Some(true)
        || value
            .get("aliasSubstitution")
            .and_then(serde_json::Value::as_bool)
            != Some(false)
        || value
            .get("unicodeAmbiguity")
            .and_then(serde_json::Value::as_bool)
            != Some(false)
    {
        return false;
    }
    let Some(drive) = value.get("drive").and_then(serde_json::Value::as_str) else {
        return false;
    };
    let Some(components) = value
        .get("components")
        .and_then(serde_json::Value::as_array)
    else {
        return false;
    };
    let Some(final_components) = value
        .get("finalNameComponents")
        .and_then(serde_json::Value::as_array)
    else {
        return false;
    };
    if components.is_empty()
        || components.len() > 64
        || final_components.is_empty()
        || final_components.len() > 64
        || drive.len() != 2
        || !drive.ends_with(':')
        || !drive.as_bytes()[0].is_ascii_alphabetic()
    {
        return false;
    }
    let mut names = Vec::with_capacity(components.len());
    for component in components {
        let Some(component) = component.as_str() else {
            return false;
        };
        if !valid_path_component(component) {
            return false;
        }
        names.push(component);
    }
    for component in final_components {
        let Some(component) = component.as_str() else {
            return false;
        };
        if !valid_path_component(component) {
            return false;
        }
    }
    if !path_components_match(components, final_components, case_sensitive) {
        return false;
    }
    format!("{drive}\\{}", names.join("\\")) == candidate_root
}

#[cfg(windows)]
fn path_components_match(
    components: &[serde_json::Value],
    final_components: &[serde_json::Value],
    case_sensitive: bool,
) -> bool {
    components.len() == final_components.len()
        && components
            .iter()
            .zip(final_components)
            .all(|(component, final_component)| {
                let (Some(component), Some(final_component)) =
                    (component.as_str(), final_component.as_str())
                else {
                    return false;
                };
                if case_sensitive {
                    component == final_component
                } else {
                    component.eq_ignore_ascii_case(final_component)
                }
            })
}

#[cfg(windows)]
fn valid_path_component(component: &str) -> bool {
    !component.is_empty()
        && component.len() <= 255
        && component.is_ascii()
        && !component.contains(['\\', '/', '"', ':'])
        && component.bytes().all(|byte| byte >= 0x20)
}

#[cfg(windows)]
fn valid_identity(value: &serde_json::Value) -> bool {
    has_exact_fields(value, &["volumeSerialNumber", "fileId128"])
        && value
            .get("volumeSerialNumber")
            .and_then(serde_json::Value::as_str)
            .map(|id| {
                id.len() == 16
                    && id.bytes().any(|byte| byte != b'0')
                    && id
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            })
            .unwrap_or(false)
        && value
            .get("fileId128")
            .and_then(serde_json::Value::as_str)
            .map(|id| {
                id.len() == 32
                    && id.bytes().any(|byte| byte != b'0')
                    && id
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            })
            .unwrap_or(false)
}

#[cfg(windows)]
fn identity_volume(value: &serde_json::Value) -> Option<&str> {
    value
        .get("volumeSerialNumber")
        .and_then(serde_json::Value::as_str)
}

#[cfg(windows)]
fn valid_native_component(component: &str) -> bool {
    if component.is_empty()
        || component.len() > 255
        || !component.is_ascii()
        || component == "."
        || component == ".."
        || component.starts_with('.')
        || component.ends_with('.')
        || component.ends_with(' ')
        || component.bytes().any(|byte| byte < 0x20)
        || component.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
    {
        return false;
    }
    let base = component
        .split_once('.')
        .map(|(base, _)| base)
        .unwrap_or(component)
        .to_ascii_uppercase();
    !matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        && !(base.len() == 4
            && (base.starts_with("COM") || base.starts_with("LPT"))
            && matches!(base.as_bytes()[3], b'1'..=b'9'))
}

#[cfg(windows)]
fn valid_mods_suffix(path: &str, prefix: &str) -> bool {
    let Some(suffix) = path.strip_prefix(prefix) else {
        return false;
    };
    let components: Vec<&str> = suffix.split('\\').collect();
    (1..=3).contains(&components.len())
        && components
            .iter()
            .all(|component| valid_native_component(component))
        && (components.len() < 3
            || matches!(
                components[1].to_ascii_lowercase().as_str(),
                "scripts" | "dlls" | "mods"
            ))
}

#[cfg(windows)]
fn valid_native_mod_path(path: &str) -> bool {
    if matches!(
        path,
        "Pal\\Binaries\\Win64\\UE4SS_SDK_Backends\\UE4SS.json"
            | "Pal\\Binaries\\Win64\\ue4ss\\UE4SS_SDK_Backends\\UE4SS.json"
    ) {
        return true;
    }
    for prefix in [
        "Pal\\Content\\Paks\\LogicMods\\",
        "Pal\\Content\\Paks\\mods\\",
        "Pal\\Binaries\\Win64\\ue4ss\\",
    ] {
        if let Some(component) = path.strip_prefix(prefix) {
            if valid_native_component(component) {
                return true;
            }
        }
    }
    valid_mods_suffix(path, "Pal\\Binaries\\Win64\\Mods\\")
        || valid_mods_suffix(path, "Pal\\Binaries\\Win64\\ue4ss\\Mods\\")
}

#[cfg(windows)]
fn valid_native_area_failure(failure: &NativeAreaFailure) -> bool {
    let detector_ok = matches!(
        failure.detector.as_str(),
        "manual-pak" | "logic-mod" | "ue4ss" | "lua" | "palschema"
    );
    let code_ok = matches!(
        failure.code.as_str(),
        "REQUIRED_OBJECT_MISSING"
            | "WRONG_OBJECT_KIND"
            | "REPARSE_REJECTED"
            | "CASE_SENSITIVE_STATE_REJECTED"
            | "CASE_SENSITIVE_STATE_UNKNOWN"
            | "IDENTITY_MISMATCH"
            | "VOLUME_MISMATCH"
            | "ENUMERATION_LIMIT_EXCEEDED"
            | "NATIVE_API_FAILURE"
    );
    let known_root = matches!(
        failure.relative_path.as_str(),
        "Pal\\Content\\Paks"
            | "Pal\\Content\\Paks\\LogicMods"
            | "Pal\\Content\\Paks\\mods"
            | "Pal\\Binaries\\Win64"
            | "Pal\\Binaries\\Win64\\Mods"
            | "Pal\\Binaries\\Win64\\ue4ss"
            | "Pal\\Binaries\\Win64\\ue4ss\\Mods"
    );
    detector_ok && code_ok && (known_root || valid_native_mod_path(&failure.relative_path))
}

#[cfg(windows)]
fn is_known_native_error_code(code: &str) -> bool {
    matches!(
        code,
        "INVALID_REQUEST"
            | "REQUEST_TOO_LARGE"
            | "UNSUPPORTED_PROTOCOL"
            | "UNSUPPORTED_OPERATION"
            | "NATIVE_OBSERVATION_FAILED"
            | "NATIVE_API_FAILURE"
            | "RESPONSE_LIMIT_EXCEEDED"
            | "INTERNAL_PROTOCOL_ERROR"
            | "NATIVE_VERSION_API_FAILED"
            | "NATIVE_ARCHITECTURE_API_FAILED"
            | "HOST_TUPLE_UNSUPPORTED"
            | "REQUIRED_OBJECT_MISSING"
            | "WRONG_OBJECT_KIND"
            | "REPARSE_REJECTED"
            | "UNSUPPORTED_FILESYSTEM"
            | "UNSUPPORTED_VOLUME_TYPE"
            | "CASE_SENSITIVE_STATE_REJECTED"
            | "CASE_SENSITIVE_STATE_UNKNOWN"
            | "IDENTITY_MISMATCH"
            | "VOLUME_MISMATCH"
            | "FINAL_NAME_CORRELATION_FAILED"
            | "CONTRADICTION_PRESENT"
            | "CONTRADICTION_QUERY_FAILED"
            | "INITIAL_CONFIRMATION_DRIFT"
            | "TARGET_CHANGED_DURING_SCAN"
            | "ENUMERATION_LIMIT_EXCEEDED"
            | "FIXTURE_CONTEXT_INVALID"
    )
}

#[cfg(windows)]
fn valid_b5_object(value: &serde_json::Value) -> bool {
    has_exact_fields(
        value,
        &[
            "locator",
            "objectKind",
            "reparse",
            "fileAttributes",
            "reparseTag",
            "identity",
            "volumeSerialNumber",
            "epoch",
        ],
    ) && value
        .get("locator")
        .and_then(serde_json::Value::as_str)
        .map(|locator| !locator.is_empty() && locator.len() <= 32_768)
        .unwrap_or(false)
        && value.get("objectKind").and_then(serde_json::Value::as_str) == Some("directory")
        && value.get("reparse").and_then(serde_json::Value::as_str) == Some("absent")
        && value
            .get("fileAttributes")
            .and_then(serde_json::Value::as_u64)
            .map(|attributes| {
                attributes & 0x10 != 0 && attributes & FILE_ATTRIBUTE_REPARSE_POINT as u64 == 0
            })
            .unwrap_or(false)
        && value.get("reparseTag").and_then(serde_json::Value::as_u64) == Some(0)
        && value.get("epoch").and_then(serde_json::Value::as_str) == Some("b5-pass-epoch-1")
        && value.get("identity").map(valid_identity).unwrap_or(false)
        && value.get("volumeSerialNumber")
            == value
                .get("identity")
                .and_then(|identity| identity.get("volumeSerialNumber"))
}

#[cfg(windows)]
fn validate_native_structure(response: &NativeRootResponse, candidate_root: &str) -> bool {
    let chains = response.required_chains.as_object();
    let Some(chains) = chains else {
        return false;
    };
    let Some(root_identity) = response.root.get("identity") else {
        return false;
    };
    let Some(root_volume) = root_identity.get("volumeSerialNumber") else {
        return false;
    };
    let Some(ancestors) = response.ancestors.as_array() else {
        return false;
    };
    if chains.len() != 2
        || !chains.contains_key("palContentPaks")
        || !chains.contains_key("palBinariesWin64")
        || !valid_b5_object(&response.root)
        || response
            .root
            .get("locator")
            .and_then(serde_json::Value::as_str)
            != candidate_root.rsplit('\\').next()
        || ancestors.is_empty()
        || ancestors.len() > 64
        || !ancestors.iter().all(valid_b5_object)
        || !ancestors.iter().all(|ancestor| {
            ancestor
                .get("identity")
                .and_then(|identity| identity.get("volumeSerialNumber"))
                == Some(root_volume)
        })
        || response
            .contradiction_probes
            .as_array()
            .map(|items| items.is_empty())
            .unwrap_or(false)
            != true
    {
        return false;
    }
    let mut expected_markers: Vec<(String, serde_json::Value)> = Vec::new();
    for (name, expected, locators) in [
        (
            "palContentPaks",
            "Pal\\Content\\Paks",
            ["Pal", "Pal\\Content", "Pal\\Content\\Paks"],
        ),
        (
            "palBinariesWin64",
            "Pal\\Binaries\\Win64",
            ["Pal", "Pal\\Binaries", "Pal\\Binaries\\Win64"],
        ),
    ] {
        let Some(chain) = chains.get(name).and_then(serde_json::Value::as_object) else {
            return false;
        };
        let Some(components) = chain
            .get("components")
            .and_then(serde_json::Value::as_array)
        else {
            return false;
        };
        if chain.len() != 4
            || chain
                .get("relativePath")
                .and_then(serde_json::Value::as_str)
                != Some(expected)
            || chain.get("sameRoot").and_then(serde_json::Value::as_bool) != Some(true)
            || chain.get("rootIdentity") != Some(root_identity)
            || components.len() != 3
            || !components.iter().all(valid_b5_object)
        {
            return false;
        }
        for (component, locator) in components.iter().zip(locators) {
            if component.get("locator").and_then(serde_json::Value::as_str) != Some(locator)
                || component
                    .get("identity")
                    .and_then(|identity| identity.get("volumeSerialNumber"))
                    != root_identity.get("volumeSerialNumber")
            {
                return false;
            }
        }
        expected_markers.extend(components.iter().map(|component| {
            (
                component
                    .get("locator")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                component.get("identity").cloned().unwrap_or_default(),
            )
        }));
    }
    for snapshot in [&response.initial_snapshot, &response.confirmation_snapshot] {
        let Some(markers) = snapshot
            .get("markers")
            .and_then(serde_json::Value::as_object)
        else {
            return false;
        };
        if !has_exact_fields(snapshot, &["epoch", "root", "markers"])
            || snapshot.get("epoch").and_then(serde_json::Value::as_str) != Some("b5-pass-epoch-1")
            || snapshot.get("root") != Some(root_identity)
            || markers.len() != 5
            || !expected_markers.iter().all(|(locator, identity)| {
                markers
                    .get(locator)
                    .map(|marker| marker == identity)
                    .unwrap_or(false)
            })
        {
            return false;
        }
    }
    if response.initial_snapshot != response.confirmation_snapshot {
        return false;
    }
    true
}

pub fn scan_steam_client(request: ScanRequest) -> Result<ScanResult, String> {
    validate_request(&request)?;
    if request.candidate_root == MVP1_FIXTURE_LOCATOR {
        let root = resolve_repository_fixture()?;
        return scan_fixture(&root, DEFAULT_MAX_OBSERVATIONS).map_err(Into::into);
    }
    scan_real_root(&request.candidate_root).map_err(Into::into)
}

fn adoption_root_identity_from_scan(scan: &ScanResult) -> Result<String, String> {
    let identity = scan
        .root_identity
        .as_deref()
        .ok_or_else(|| "ROOT_OR_PALSCHEMA_IDENTITY_UNVERIFIED".to_owned())?;
    transaction::canonical_file_id_info_identity(identity)
        .map_err(|_| "ROOT_OR_PALSCHEMA_IDENTITY_UNVERIFIED".to_owned())
}

#[tauri::command(rename = "scan_steam_client")]
fn scan_steam_client_command(request: ScanRequest) -> Result<ScanResult, String> {
    scan_steam_client(request)
}

fn unverifiable_ue4ss_runtime_evidence(process_count: Option<u32>) -> Ue4ssRuntimeModuleEvidence {
    Ue4ssRuntimeModuleEvidence {
        status: "UNVERIFIABLE",
        observed_process_count: process_count,
    }
}

fn windows_path_matches(left: &str, right: &str) -> bool {
    left.replace('/', "\\")
        .eq_ignore_ascii_case(&right.replace('/', "\\"))
}

fn ue4ss_runtime_evidence_from_paths(
    candidate_root: &str,
    process_count: u32,
    module_paths: &[String],
) -> Ue4ssRuntimeModuleEvidence {
    if process_count > 8 || module_paths.len() > 16 {
        return unverifiable_ue4ss_runtime_evidence(Some(process_count));
    }
    if process_count == 0 {
        return if module_paths.is_empty() {
            Ue4ssRuntimeModuleEvidence {
                status: "PROCESS_NOT_RUNNING",
                observed_process_count: Some(0),
            }
        } else {
            unverifiable_ue4ss_runtime_evidence(Some(process_count))
        };
    }
    if module_paths.is_empty() {
        return Ue4ssRuntimeModuleEvidence {
            status: "UE4SS_MODULE_NOT_OBSERVED",
            observed_process_count: Some(process_count),
        };
    }

    let root = candidate_root.trim_end_matches(|character| character == '\\' || character == '/');
    if root.is_empty() {
        return unverifiable_ue4ss_runtime_evidence(Some(process_count));
    }
    let legacy_path = format!("{root}\\Pal\\Binaries\\Win64\\UE4SS.dll");
    let current_path = format!("{root}\\Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll");
    let mut current_observed = false;
    let mut legacy_observed = false;
    let mut other_observed = false;
    for path in module_paths {
        let character_count = path.chars().count();
        let drive_absolute = path.as_bytes().get(1) == Some(&b':')
            && path
                .as_bytes()
                .get(2)
                .is_some_and(|separator| *separator == b'\\' || *separator == b'/');
        let network_absolute = path.starts_with("\\\\") || path.starts_with("//");
        if path.is_empty()
            || path.contains('\0')
            || character_count > 258
            || (!drive_absolute && !network_absolute)
        {
            return unverifiable_ue4ss_runtime_evidence(Some(process_count));
        }
        if windows_path_matches(path, &current_path) {
            current_observed = true;
        } else if windows_path_matches(path, &legacy_path) {
            legacy_observed = true;
        } else {
            other_observed = true;
        }
    }
    if other_observed && (current_observed || legacy_observed) {
        return unverifiable_ue4ss_runtime_evidence(Some(process_count));
    }
    let status = match (current_observed, legacy_observed, other_observed) {
        (true, true, false) => "BOTH_CANDIDATES_OBSERVED",
        (true, false, false) => "CURRENT_CANDIDATE_OBSERVED",
        (false, true, false) => "LEGACY_CANDIDATE_OBSERVED",
        (false, false, true) => "OTHER_UE4SS_PATH_OBSERVED",
        _ => return unverifiable_ue4ss_runtime_evidence(Some(process_count)),
    };
    Ue4ssRuntimeModuleEvidence {
        status,
        observed_process_count: Some(process_count),
    }
}

#[cfg(windows)]
fn observe_ue4ss_runtime_modules(candidate_root: &str) -> Ue4ssRuntimeModuleEvidence {
    let helper = match resolve_native_helper() {
        Ok(helper) => helper,
        Err(_) => return unverifiable_ue4ss_runtime_evidence(None),
    };
    let request = NativeRequest {
        protocol_version: 1,
        request_id: "palguard-ue4ss-runtime",
        operation: "observe-palworld-ue4ss-runtime",
        candidate_root,
    };
    let response = run_native_helper(&helper, &request).and_then(|value| {
        serde_json::from_value::<NativeUe4ssRuntimeResponse>(value).map_err(|_| ScanError {
            code: "NATIVE_OBSERVATION_FAILED",
            message: "native helper returned an unexpected runtime evidence DTO".into(),
        })
    });
    let Ok(response) = response else {
        return unverifiable_ue4ss_runtime_evidence(None);
    };
    if response.protocol_version != 1
        || response.request_id != "palguard-ue4ss-runtime"
        || response.operation != "observe-palworld-ue4ss-runtime"
        || response.status != "ok"
        || !response.complete
        || response.root_locator != candidate_root
        || response.observed_process_count > 8
        || response.module_paths.len() > 16
        || response
            .module_paths
            .iter()
            .any(|path| path.is_empty() || path.chars().count() > 258 || path.contains('\0'))
    {
        let bounded_process_count =
            (response.observed_process_count <= 8).then_some(response.observed_process_count);
        return unverifiable_ue4ss_runtime_evidence(bounded_process_count);
    }
    ue4ss_runtime_evidence_from_paths(
        candidate_root,
        response.observed_process_count,
        &response.module_paths,
    )
}

#[tauri::command(rename = "observe_ue4ss_runtime_evidence")]
fn observe_ue4ss_runtime_evidence_command(request: ScanRequest) -> Ue4ssRuntimeModuleEvidence {
    let candidate_root = request.candidate_root.clone();
    if candidate_root == MVP1_FIXTURE_LOCATOR || validate_request(&request).is_err() {
        return unverifiable_ue4ss_runtime_evidence(None);
    }
    if scan_steam_client(request).is_err() {
        return unverifiable_ue4ss_runtime_evidence(None);
    }
    #[cfg(windows)]
    {
        observe_ue4ss_runtime_modules(&candidate_root)
    }
    #[cfg(not(windows))]
    {
        unverifiable_ue4ss_runtime_evidence(None)
    }
}

#[tauri::command(rename = "check_prerequisite_versions")]
async fn check_prerequisite_versions_command(
    request: PrerequisiteCheckRequest,
) -> Result<prerequisite::PrerequisiteVersionReport, String> {
    let scan = scan_steam_client(ScanRequest {
        candidate_root: request.candidate_root,
    })?;
    Ok(prerequisite::check_prerequisites(&scan.inventory).await)
}

/// PM-12G production surface: fresh bounded UE4SS evidence and official
/// runtime-package manifest assessment only.  Archive bytes are held in
/// memory for inspection and are never expanded into the Palworld target.
#[tauri::command(rename = "assess_ue4ss_management")]
async fn assess_ue4ss_management_command(
    request: PrerequisiteCheckRequest,
) -> Result<ue4ss_management::Ue4ssManagementAssessment, String> {
    let scan = scan_steam_client(ScanRequest {
        candidate_root: request.candidate_root.clone(),
    })?;
    let installed_palschema = prerequisite::installed_palschema_evidence(&scan.inventory);
    let installed_ue4ss = prerequisite::installed_ue4ss_evidence(&scan.inventory);
    let package_install_base = resolve_ue4ss_package_install_base(&request.candidate_root)?;
    let releases = prerequisite::list_palschema_releases()
        .await
        .unwrap_or_default();
    let target =
        ue4ss_management::target_from_exact_palschema_release(&releases, &installed_palschema);
    let package_result = match prerequisite::fetch_ue4ss_runtime_asset().await {
        Ok(acquisition) => ue4ss_management::inspect_official_package(acquisition)
            .map_err(|error| format!("ARCHIVE_MANIFEST_UNKNOWN:{error}")),
        Err(error) => Err(format!("OFFICIAL_RUNTIME_PACKAGE_UNKNOWN:{error}")),
    };
    let package = package_result.unwrap_or_else(|error| ue4ss_management::unknown_package(error));
    let bounded_scan_observations = bounded_observations(&scan.observations);
    let composite_layout_correlation = ue4ss_management::composite_layout_correlation(
        &scan.inventory,
        &bounded_scan_observations,
        scan.complete,
        Some(&package_install_base),
        &package,
    );
    let installed_ue4ss = ue4ss_management::refine_installed_version_evidence(
        &scan.inventory,
        &bounded_scan_observations,
        scan.complete,
        Some(&package_install_base),
        installed_ue4ss,
        &package,
    );
    Ok(ue4ss_management::assess_with_correlation(
        &scan.inventory,
        &bounded_scan_observations,
        Some(&package_install_base),
        scan.complete,
        installed_ue4ss,
        target,
        package,
        composite_layout_correlation,
    ))
}

/// PM-12H production surface: produce a backend-authoritative, read-only
/// UE4SS update Preview from a fresh scan and an exact PalSchema release.
/// Downloaded archive bytes are inspected in memory only; this command never
/// creates an approval token, transaction, backup, or target mutation.
async fn build_ue4ss_update_plan(
    request: &Ue4ssUpdatePlanRequest,
) -> Result<ue4ss_management::Ue4ssUpdatePlan, String> {
    let scan_request = ScanRequest {
        candidate_root: request.candidate_root.clone(),
    };
    validate_request(&scan_request)?;
    let scan = scan_steam_client(scan_request)?;
    let installed_ue4ss_raw = prerequisite::installed_ue4ss_evidence(&scan.inventory);
    let package_install_base = resolve_ue4ss_package_install_base(&request.candidate_root)?;
    let package_unknown = ue4ss_management::unknown_package(
        "OFFICIAL_UE4SS_TARGET_UNKNOWN: exact target package has not been inspected",
    );
    let bounded_scan_observations = bounded_observations(&scan.observations);
    let unknown_correlation = ue4ss_management::composite_layout_correlation(
        &scan.inventory,
        &bounded_scan_observations,
        scan.complete,
        Some(&package_install_base),
        &package_unknown,
    );
    let installed_ue4ss_unknown = ue4ss_management::refine_installed_version_evidence(
        &scan.inventory,
        &bounded_scan_observations,
        scan.complete,
        Some(&package_install_base),
        installed_ue4ss_raw.clone(),
        &package_unknown,
    );
    let releases = match prerequisite::list_palschema_releases().await {
        Ok(releases) => releases,
        Err(_) => {
            let assessment = ue4ss_management::assess_with_correlation(
                &scan.inventory,
                &bounded_scan_observations,
                Some(&package_install_base),
                scan.complete,
                installed_ue4ss_unknown.clone(),
                None,
                package_unknown,
                unknown_correlation,
            );
            return Ok(ue4ss_management::blocked_update_plan(
                &request.candidate_root,
                installed_ue4ss_unknown,
                assessment,
                "TARGET_PALSCHEMA_RELEASE_UNKNOWN",
            ));
        }
    };
    let selected = match ue4ss_management::select_exact_palschema_release(
        &releases,
        request.selected_pal_schema_release_id,
    ) {
        Ok(selected) => selected,
        Err(blocker) => {
            let assessment = ue4ss_management::assess_with_correlation(
                &scan.inventory,
                &bounded_scan_observations,
                Some(&package_install_base),
                scan.complete,
                installed_ue4ss_unknown.clone(),
                None,
                package_unknown,
                unknown_correlation,
            );
            return Ok(ue4ss_management::blocked_update_plan(
                &request.candidate_root,
                installed_ue4ss_unknown,
                assessment,
                blocker,
            ));
        }
    };
    let package =
        match prerequisite::fetch_ue4ss_runtime_asset_for_target(&selected.required_ue4ss).await {
            Ok(acquisition) => match ue4ss_management::inspect_official_package(acquisition) {
                Ok(package) => package,
                Err(error) => ue4ss_management::unknown_package(format!(
                    "OFFICIAL_UE4SS_TARGET_UNKNOWN:{error}"
                )),
            },
            Err(error) => {
                ue4ss_management::unknown_package(format!("OFFICIAL_UE4SS_TARGET_UNKNOWN:{error}"))
            }
        };
    let composite_layout_correlation = ue4ss_management::composite_layout_correlation(
        &scan.inventory,
        &bounded_scan_observations,
        scan.complete,
        Some(&package_install_base),
        &package,
    );
    let installed_ue4ss = ue4ss_management::refine_installed_version_evidence(
        &scan.inventory,
        &bounded_scan_observations,
        scan.complete,
        Some(&package_install_base),
        installed_ue4ss_raw,
        &package,
    );
    let assessment = ue4ss_management::assess_with_correlation(
        &scan.inventory,
        &bounded_scan_observations,
        Some(&package_install_base),
        scan.complete,
        installed_ue4ss.clone(),
        Some(selected.required_ue4ss.clone()),
        package.clone(),
        composite_layout_correlation,
    );
    let root = if request.candidate_root == MVP1_FIXTURE_LOCATOR {
        resolve_repository_fixture().map_err(|error| error.to_string())?
    } else {
        PathBuf::from(&request.candidate_root)
    };
    let root_identity = if request.candidate_root == MVP1_FIXTURE_LOCATOR {
        Some(format!("synthetic-root:{}", root.display()))
    } else {
        scan.root_identity.clone()
    };
    Ok(ue4ss_management::build_update_plan(
        &package_install_base,
        &request.candidate_root,
        root_identity,
        scan.complete,
        &scan.inventory,
        &bounded_scan_observations,
        installed_ue4ss,
        selected,
        package,
        assessment,
    ))
}

#[tauri::command(rename = "preview_ue4ss_update_plan")]
async fn preview_ue4ss_update_plan_command(
    request: Ue4ssUpdatePlanRequest,
) -> Result<ue4ss_management::Ue4ssUpdatePlan, String> {
    build_ue4ss_update_plan(&request).await
}

fn ue4ss_plan_digest(
    operation_id: &str,
    root_identity: &str,
    plan: &ue4ss_management::Ue4ssUpdatePlan,
) -> Result<String, String> {
    let binding = serde_json::json!({
        "operationId": operation_id,
        "rootIdentity": root_identity,
        "targetRelease": plan.selected_pal_schema_release,
        "targetUe4ss": plan.target_ue4ss,
        "operations": plan.operations,
        "backupTargets": plan.backup_candidate_refs,
        "planDigest": serde_json::to_vec(plan).map_err(|_| "PLAN_SERIALIZE_FAILED")?,
    });
    Ok(format!(
        "{:x}",
        sha2::Sha256::digest(serde_json::to_vec(&binding).map_err(|_| "APPROVAL_BINDING_FAILED")?)
    ))
}

fn normalized_pm20_paths<I>(paths: I) -> Vec<String>
where
    I: IntoIterator<Item = String>,
{
    let mut normalized = paths
        .into_iter()
        .map(|path| path.replace('/', "\\").to_ascii_lowercase())
        .collect::<Vec<_>>();
    normalized.sort();
    normalized
}

fn pm20_operation_paths(plan: &ue4ss_management::Ue4ssUpdatePlan, action: &str) -> Vec<String> {
    normalized_pm20_paths(
        plan.operations
            .iter()
            .filter(|operation| operation.action == action)
            .map(|operation| operation.relative_path.clone()),
    )
}

fn pm20_expected_paths(paths: &[&str]) -> Vec<String> {
    normalized_pm20_paths(paths.iter().map(|path| (*path).to_owned()))
}

fn pm20_proof_assessment_is_eligible(plan: &ue4ss_management::Ue4ssUpdatePlan) -> bool {
    const PRETRANSITION_BLOCKERS: [&str; 2] = [
        "INSTALLED_UE4SS_VERSION_UNKNOWN",
        "UE4SS_TARGET_COMPARISON_UNKNOWN",
    ];

    let normal_ready = plan.fresh_assessment.assessment == "UE4SS_MANAGEMENT_ASSESSMENT_READY"
        && plan.fresh_assessment.blockers.is_empty();
    let pretransition_ready = plan.bounded_pretransition
        && plan.fresh_assessment.installed.state == "DETECTED_VERSION_UNKNOWN"
        && plan.fresh_assessment.target_status == "UNKNOWN"
        && plan.fresh_assessment.assessment == "UNKNOWN"
        && plan.fresh_assessment.blockers.len() == PRETRANSITION_BLOCKERS.len()
        && PRETRANSITION_BLOCKERS.iter().all(|allowed| {
            plan.fresh_assessment
                .blockers
                .iter()
                .any(|actual| actual == allowed)
        });

    (normal_ready || pretransition_ready)
        && plan.fresh_assessment.unknown_content_count == 0
        && plan
            .fresh_assessment
            .files
            .iter()
            .all(|file| file.classification != "unknown/external content")
}

fn pm20_real_ue4ss_proof_authorization(
    pending: &PendingUe4ssUpdate,
    request: &AuthorizePm20RealUe4ssApplyRequest,
) -> Result<Pm20RealUe4ssApplyProofAuthorization, String> {
    if request.authorization != PM20_REAL_UE4SS_APPLY_AUTHORIZATION {
        return Err("PM20_PROOF_AUTHORIZATION_MISMATCH".to_owned());
    }
    if request.candidate_root != PM20_REAL_UE4SS_APPLY_ROOT
        || pending.root_ref != PM20_REAL_UE4SS_APPLY_ROOT
        || pending.plan.root_ref != PM20_REAL_UE4SS_APPLY_ROOT
        || request.operation_id != pending.operation_id
        || request.approval_digest != pending.approval_digest
    {
        return Err("PM20_PROOF_BINDING_MISMATCH".to_owned());
    }

    let root_identity = pending
        .plan
        .root_identity
        .as_deref()
        .filter(|identity| !identity.is_empty())
        .ok_or_else(|| "ROOT_IDENTITY_UNVERIFIED".to_owned())?;
    if root_identity != pending.root_identity {
        return Err("PM20_PROOF_ROOT_IDENTITY_MISMATCH".to_owned());
    }

    if pending.plan.plan_status != "UE4SS_UPDATE_PLAN_READY"
        || !pending.plan.blockers.is_empty()
        || !pm20_proof_assessment_is_eligible(&pending.plan)
        || pending.plan.unknown_refs.len() != 0
        || pending.plan.apply_authority != "NOT_GRANTED"
        || pending.plan.ownership != "NOT_GRANTED"
        || pending.plan.approval_token_generated
        || pending.plan.transaction_started
        || pending.plan.real_environment_writes != 0
        || pending.plan.fresh_assessment.apply_authority != "NOT_GRANTED"
        || pending.plan.fresh_assessment.ownership != "NOT_GRANTED"
    {
        return Err("PM20_PROOF_PLAN_NOT_EXACT".to_owned());
    }

    let selected = pending
        .plan
        .selected_pal_schema_release
        .as_ref()
        .ok_or_else(|| "PM20_PROOF_PLAN_NOT_EXACT".to_owned())?;
    let target = &pending.plan.target_ue4ss;
    let official = &pending.plan.fresh_assessment.official_package;
    if selected.required_ue4ss != PM20_REAL_UE4SS_REQUIRED
        || target.tag.as_deref() != Some(PM20_REAL_UE4SS_REQUIRED)
        || target.archive_sha256.as_deref() != Some(PM20_REAL_UE4SS_ARCHIVE_SHA256)
        || official.status != "VERIFIED"
        || official.archive_sha256.as_deref() != Some(PM20_REAL_UE4SS_ARCHIVE_SHA256)
    {
        return Err("PM20_PROOF_PACKAGE_NOT_EXACT".to_owned());
    }

    let protected_mutations = pending
        .plan
        .operations
        .iter()
        .filter(|operation| {
            matches!(operation.action.as_str(), "ADD" | "REPLACE")
                && ue4ss_transaction::is_protected_path(&operation.relative_path)
        })
        .count();
    if protected_mutations != 0 {
        return Err("PM20_PROOF_PROTECTED_MUTATION".to_owned());
    }

    let add_targets = pm20_operation_paths(&pending.plan, "ADD");
    let replace_targets = pm20_operation_paths(&pending.plan, "REPLACE");
    let backup_targets = normalized_pm20_paths(pending.plan.backup_candidate_refs.clone());
    if add_targets != pm20_expected_paths(PM20_REAL_UE4SS_ADD_TARGETS)
        || replace_targets != pm20_expected_paths(PM20_REAL_UE4SS_REPLACE_TARGETS)
        || backup_targets != pm20_expected_paths(PM20_REAL_UE4SS_BACKUP_TARGETS)
    {
        return Err("PM20_PROOF_MUTATION_SET_MISMATCH".to_owned());
    }

    Ok(Pm20RealUe4ssApplyProofAuthorization {
        authorization: request.authorization.clone(),
        candidate_root: pending.root_ref.clone(),
        root_identity: pending.root_identity.clone(),
        required_ue4ss: selected.required_ue4ss.clone(),
        archive_sha256: target
            .archive_sha256
            .clone()
            .ok_or_else(|| "PM20_PROOF_PACKAGE_NOT_EXACT".to_owned())?,
        add_targets,
        replace_targets,
        backup_targets,
        unknown_refs: pending.plan.unknown_refs.len(),
        protected_mutations,
        operation_id: pending.operation_id.clone(),
        approval_digest: pending.approval_digest.clone(),
    })
}

impl Pm20RealUe4ssApplyProofAuthorization {
    fn matches_pending(&self, pending: &PendingUe4ssUpdate) -> bool {
        self.authorization == PM20_REAL_UE4SS_APPLY_AUTHORIZATION
            && self.candidate_root == pending.root_ref
            && self.root_identity == pending.root_identity
            && self.required_ue4ss
                == pending
                    .plan
                    .selected_pal_schema_release
                    .as_ref()
                    .map(|release| release.required_ue4ss.as_str())
                    .unwrap_or_default()
            && self.archive_sha256
                == pending
                    .plan
                    .target_ue4ss
                    .archive_sha256
                    .as_deref()
                    .unwrap_or_default()
            && self.add_targets == pm20_operation_paths(&pending.plan, "ADD")
            && self.replace_targets == pm20_operation_paths(&pending.plan, "REPLACE")
            && self.backup_targets
                == normalized_pm20_paths(pending.plan.backup_candidate_refs.clone())
            && self.unknown_refs == pending.plan.unknown_refs.len()
            && self.protected_mutations
                == pending
                    .plan
                    .operations
                    .iter()
                    .filter(|operation| {
                        matches!(operation.action.as_str(), "ADD" | "REPLACE")
                            && ue4ss_transaction::is_protected_path(&operation.relative_path)
                    })
                    .count()
            && self.operation_id == pending.operation_id
            && self.approval_digest == pending.approval_digest
    }
}

fn real_ue4ss_apply_is_authorized(
    pending: &PendingUe4ssUpdate,
    proof_authorization: Option<&Pm20RealUe4ssApplyProofAuthorization>,
) -> bool {
    pending.root_ref == MVP1_FIXTURE_LOCATOR
        || proof_authorization.is_some_and(|authorization| authorization.matches_pending(pending))
}

fn take_pm20_proof_for_execute(
    proof_authorization: &mut Option<Pm20RealUe4ssApplyProofAuthorization>,
    pending: &PendingUe4ssUpdate,
    request: &ExecuteUe4ssUpdateRequest,
) -> Result<bool, String> {
    if !request.approved {
        return Err("APPROVAL_REQUIRED".to_owned());
    }
    if pending.operation_id != request.operation_id
        || pending.approval_digest != request.approval_digest
    {
        return Err("APPROVAL_BINDING_MISMATCH".to_owned());
    }

    if pending.root_ref == MVP1_FIXTURE_LOCATOR {
        return Ok(true);
    }

    if proof_authorization.is_none() {
        return Ok(false);
    }

    if !real_ue4ss_apply_is_authorized(pending, proof_authorization.as_ref()) {
        return Err("PM20_PROOF_AUTHORIZATION_MISMATCH".to_owned());
    }

    let _ = proof_authorization.take();
    Ok(true)
}

fn ue4ss_apply_response(
    status: &str,
    pending: Option<&PendingUe4ssUpdate>,
    approval_required: bool,
    blockers: Vec<String>,
) -> Ue4ssApplyResponse {
    let Some(pending) = pending else {
        return Ue4ssApplyResponse {
            status: status.to_owned(),
            operation_id: None,
            approval_required,
            approval_digest: None,
            root_identity: None,
            target_release: None,
            target_asset: None,
            target_archive_sha256: None,
            add_targets: Vec::new(),
            replace_targets: Vec::new(),
            backup_targets: Vec::new(),
            protected_refs: Vec::new(),
            unknown_refs: Vec::new(),
            expected_post_state: Vec::new(),
            plan: None,
            blockers,
        };
    };
    Ue4ssApplyResponse {
        status: status.to_owned(),
        operation_id: Some(pending.operation_id.clone()),
        approval_required,
        approval_digest: Some(pending.approval_digest.clone()),
        root_identity: Some(pending.root_identity.clone()),
        target_release: pending.plan.target_ue4ss.tag.clone(),
        target_asset: pending.plan.target_ue4ss.asset_name.clone(),
        target_archive_sha256: pending.plan.target_ue4ss.archive_sha256.clone(),
        add_targets: pending
            .plan
            .operations
            .iter()
            .filter(|operation| operation.action == "ADD")
            .map(|operation| operation.relative_path.clone())
            .collect(),
        replace_targets: pending
            .plan
            .operations
            .iter()
            .filter(|operation| operation.action == "REPLACE")
            .map(|operation| operation.relative_path.clone())
            .collect(),
        backup_targets: pending.plan.backup_candidate_refs.clone(),
        protected_refs: pending.plan.protected_refs.clone(),
        unknown_refs: pending.plan.unknown_refs.clone(),
        expected_post_state: pending.plan.expected_post_state.clone(),
        plan: Some(pending.plan.clone()),
        blockers,
    }
}

fn ue4ss_recovery_response(
    status: &str,
    candidate: Option<&ue4ss_transaction::Ue4ssRecoveryCandidate>,
    approval_required: bool,
    blockers: Vec<String>,
) -> Ue4ssRecoveryResponse {
    let Some(candidate) = candidate else {
        return Ue4ssRecoveryResponse {
            status: status.to_owned(),
            operation_id: None,
            approval_required,
            approval_digest: None,
            root_ref: None,
            root_identity: None,
            phase: None,
            target_count: 0,
            add_targets: Vec::new(),
            replace_targets: Vec::new(),
            backup_targets: Vec::new(),
            blockers,
        };
    };
    Ue4ssRecoveryResponse {
        status: status.to_owned(),
        operation_id: Some(candidate.operation_id.clone()),
        approval_required,
        approval_digest: Some(candidate.approval_digest.clone()),
        root_ref: Some(candidate.root_ref.clone()),
        root_identity: Some(candidate.root_identity.clone()),
        phase: Some(candidate.phase.clone()),
        target_count: candidate.target_count,
        add_targets: candidate.add_targets.clone(),
        replace_targets: candidate.replace_targets.clone(),
        backup_targets: candidate.backup_targets.clone(),
        blockers,
    }
}

fn resolve_ue4ss_package_install_base(candidate_root: &str) -> Result<PathBuf, String> {
    let root = if candidate_root == MVP1_FIXTURE_LOCATOR {
        resolve_repository_fixture().map_err(|error| error.to_string())?
    } else {
        PathBuf::from(candidate_root)
    };
    validate_directory_chain(&root, Path::new(UE4SS_PACKAGE_INSTALL_BASE))
        .map_err(|error| error.to_string())
}

fn resolve_recovery_root(candidate_root: &str) -> Result<(PathBuf, String), String> {
    if candidate_root == MVP1_FIXTURE_LOCATOR {
        let root = resolve_repository_fixture().map_err(|error| error.to_string())?;
        let package_install_base =
            validate_directory_chain(&root, Path::new(UE4SS_PACKAGE_INSTALL_BASE))
                .map_err(|error| error.to_string())?;
        return Ok((
            package_install_base,
            format!("synthetic-root:{}", root.display()),
        ));
    }
    let scan = scan_steam_client(ScanRequest {
        candidate_root: candidate_root.to_owned(),
    })?;
    let root_identity = scan
        .root_identity
        .ok_or_else(|| "ROOT_IDENTITY_UNVERIFIED".to_owned())?;
    Ok((
        resolve_ue4ss_package_install_base(candidate_root)?,
        root_identity,
    ))
}

fn next_ue4ss_operation_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let counter = UE4SS_OPERATION_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pm18-ue4ss-{timestamp:x}-{counter:x}")
}

#[tauri::command(rename = "authorize_pm20_real_ue4ss_apply_proof")]
fn authorize_pm20_real_ue4ss_apply_proof_command(
    state: tauri::State<'_, Ue4ssApplyState>,
    request: AuthorizePm20RealUe4ssApplyRequest,
) -> Result<Ue4ssApplyResponse, String> {
    let _gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?;
    let mut authorization = state
        .pm20_proof_authorization
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?;
    if authorization.is_some() {
        return Err("PM20_PROOF_AUTHORIZATION_ALREADY_PRESENT".to_owned());
    }
    let pending_guard = state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?;
    let pending = pending_guard
        .as_ref()
        .ok_or_else(|| "NO_PENDING_UE4SS_UPDATE".to_owned())?;
    ue4ss_transaction::validate_transaction_candidate(&pending.plan, true, &pending.archive)
        .map_err(|_| "PM20_PROOF_PLAN_NOT_EXACT".to_owned())?;
    let proof = pm20_real_ue4ss_proof_authorization(pending, &request)?;
    authorization.replace(proof);
    Ok(ue4ss_apply_response(
        "pm20-proof-authorized",
        Some(pending),
        false,
        Vec::new(),
    ))
}

#[tauri::command(rename = "prepare_ue4ss_update")]
async fn prepare_ue4ss_update_command(
    app: tauri::AppHandle,
    state: tauri::State<'_, Ue4ssApplyState>,
    pak_state: tauri::State<'_, manual_pak_write::ManualPakWriteState>,
    request: PrepareUe4ssUpdateRequest,
) -> Result<Ue4ssApplyResponse, String> {
    if !request.approved {
        return Err("APPROVAL_REQUIRED".to_owned());
    }
    if state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
        .is_some()
    {
        return Err("UE4SS_UPDATE_ALREADY_PENDING".to_owned());
    }
    let state_directory = manual_pak_write::transaction_state_directory(&app)?;
    if manual_pak_write::has_pending_operation(&pak_state)?
        || manual_pak_write::has_unfinished_write_recovery(&state_directory)?
    {
        return Err("RECOVERY_BLOCKED".to_owned());
    }
    let plan = build_ue4ss_update_plan(&Ue4ssUpdatePlanRequest {
        candidate_root: request.candidate_root.clone(),
        selected_pal_schema_release_id: request.selected_pal_schema_release_id,
    })
    .await?;
    let root_identity = plan
        .root_identity
        .clone()
        .ok_or_else(|| "ROOT_IDENTITY_UNVERIFIED".to_owned())?;
    if plan.plan_status != "UE4SS_UPDATE_PLAN_READY" || plan.affected_targets.is_empty() {
        return Err(format!("{}:{}", plan.plan_status, plan.blockers.join(",")));
    }
    if let Some(blocker) = manual_pak_write::process_blocker() {
        return Err(blocker);
    }
    // The archive is acquired only after the backend has selected the exact
    // PalSchema-required release; renderer input cannot choose an archive.
    let target = plan
        .selected_pal_schema_release
        .as_ref()
        .ok_or_else(|| "TARGET_PALSCHEMA_RELEASE_UNKNOWN".to_owned())?;
    let acquisition = prerequisite::fetch_ue4ss_runtime_asset_for_target(&target.required_ue4ss)
        .await
        .map_err(|error| format!("OFFICIAL_RUNTIME_PACKAGE_UNKNOWN:{error}"))?;
    ue4ss_transaction::validate_transaction_candidate(&plan, true, &acquisition.bytes)?;
    let operation_id = next_ue4ss_operation_id();
    let approval_digest = ue4ss_plan_digest(&operation_id, &root_identity, &plan)?;
    let pending = PendingUe4ssUpdate {
        operation_id,
        approval_digest,
        root: resolve_ue4ss_package_install_base(&request.candidate_root)?,
        root_ref: request.candidate_root,
        root_identity,
        plan,
        archive: acquisition.bytes,
    };
    let response = ue4ss_apply_response("prepared", Some(&pending), true, Vec::new());
    let _gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?;
    if state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
        .is_some()
    {
        return Err("UE4SS_UPDATE_ALREADY_PENDING".to_owned());
    }
    state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?
        .replace(pending);
    Ok(response)
}

#[tauri::command(rename = "execute_ue4ss_update")]
fn execute_ue4ss_update_command(
    app: tauri::AppHandle,
    state: tauri::State<'_, Ue4ssApplyState>,
    pak_state: tauri::State<'_, manual_pak_write::ManualPakWriteState>,
    request: ExecuteUe4ssUpdateRequest,
) -> Result<Ue4ssApplyResponse, String> {
    let _gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?;
    if !request.approved {
        return Err("APPROVAL_REQUIRED".to_owned());
    }
    let mut proof_authorization = state
        .pm20_proof_authorization
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?;
    let mut pending_guard = state
        .pending
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?;
    let pending = pending_guard
        .as_ref()
        .ok_or_else(|| "NO_PENDING_UE4SS_UPDATE".to_owned())?;
    let authorized =
        take_pm20_proof_for_execute(&mut proof_authorization, pending, &request)?;
    if !authorized {
        return Ok(ue4ss_apply_response(
            "blocked",
            Some(pending),
            false,
            vec!["REAL_UE4SS_APPLY_NOT_AUTHORIZED".to_owned()],
        ));
    }
    let pending = pending_guard
        .take()
        .ok_or_else(|| "NO_PENDING_UE4SS_UPDATE".to_owned())?;
    drop(pending_guard);
    drop(proof_authorization);
    let state_directory = manual_pak_write::transaction_state_directory(&app)?;
    if manual_pak_write::has_pending_operation(&pak_state)?
        || manual_pak_write::has_unfinished_write_recovery(&state_directory)?
    {
        return Ok(ue4ss_apply_response(
            "blocked",
            Some(&pending),
            false,
            vec!["RECOVERY_BLOCKED".to_owned()],
        ));
    }
    if let Some(blocker) = manual_pak_write::process_blocker() {
        return Ok(ue4ss_apply_response(
            "blocked",
            Some(&pending),
            false,
            vec![blocker],
        ));
    }
    let fresh = scan_steam_client(ScanRequest {
        candidate_root: pending.root_ref.clone(),
    })?;
    let fresh_root_identity_matches = pending.root_ref == MVP1_FIXTURE_LOCATOR
        || fresh.root_identity.as_deref() == Some(pending.root_identity.as_str());
    if !fresh.complete || !fresh.inventory.complete || !fresh_root_identity_matches {
        return Ok(ue4ss_apply_response(
            "blocked",
            Some(&pending),
            false,
            vec!["TARGET_CHANGED_SINCE_PREVIEW".to_owned()],
        ));
    }
    if let Some(blocker) = manual_pak_write::process_blocker() {
        return Ok(ue4ss_apply_response(
            "blocked",
            Some(&pending),
            false,
            vec![blocker],
        ));
    }
    let result = ue4ss_transaction::run_durable_transaction(
        &pending.plan,
        &pending.root,
        &pending.root_ref,
        &pending.root_identity,
        &state_directory,
        &pending.operation_id,
        &pending.archive,
        ue4ss_transaction::FailurePoint::None,
    );
    match result {
        Ok(proof) if proof.status == "COMMITTED" => Ok(ue4ss_apply_response(
            "committed",
            Some(&pending),
            false,
            Vec::new(),
        )),
        Ok(proof) => Ok(ue4ss_apply_response(
            proof.status.to_ascii_lowercase().as_str(),
            Some(&pending),
            false,
            vec![proof.rollback],
        )),
        Err(error) => Ok(ue4ss_apply_response(
            if error == "RECOVERY_REQUIRED" {
                "recovery-required"
            } else {
                "blocked"
            },
            Some(&pending),
            false,
            vec![error],
        )),
    }
}

#[tauri::command(rename = "discover_ue4ss_recovery")]
fn discover_ue4ss_recovery_command(
    app: tauri::AppHandle,
    request: DiscoverUe4ssRecoveryRequest,
) -> Result<Ue4ssRecoveryResponse, String> {
    validate_request(&ScanRequest {
        candidate_root: request.candidate_root.clone(),
    })
    .map_err(|error| error.to_string())?;
    let Some(state_directory) = manual_pak_write::existing_transaction_state_directory(&app)?
    else {
        return Ok(ue4ss_recovery_response("none", None, false, Vec::new()));
    };
    let (_, root_identity) = resolve_recovery_root(&request.candidate_root)?;
    let candidate = ue4ss_transaction::discover_recovery_at_state(
        &state_directory,
        &request.candidate_root,
        &root_identity,
    )?;
    Ok(ue4ss_recovery_response(
        if candidate.is_some() {
            "recovery-required"
        } else {
            "none"
        },
        candidate.as_ref(),
        candidate.is_some(),
        if candidate.is_some() {
            vec!["RECOVERY_REQUIRED".to_owned()]
        } else {
            Vec::new()
        },
    ))
}

#[tauri::command(rename = "recover_ue4ss_transaction")]
fn recover_ue4ss_transaction_command(
    app: tauri::AppHandle,
    state: tauri::State<'_, Ue4ssApplyState>,
    pak_state: tauri::State<'_, manual_pak_write::ManualPakWriteState>,
    request: RecoverUe4ssTransactionRequest,
) -> Result<Ue4ssRecoveryResponse, String> {
    if !request.approved {
        return Err("APPROVAL_REQUIRED".to_owned());
    }
    let _gate = state
        .operation_gate
        .lock()
        .map_err(|_| "STATE_LOCK_FAILED".to_owned())?;
    let Some(state_directory) = manual_pak_write::existing_transaction_state_directory(&app)?
    else {
        return Ok(ue4ss_recovery_response(
            "blocked",
            None,
            false,
            vec!["NO_RECOVERY_FOUND".to_owned()],
        ));
    };
    if manual_pak_write::has_pending_operation(&pak_state)?
        || manual_pak_write::has_unfinished_manual_pak_recovery(&state_directory)?
    {
        return Ok(ue4ss_recovery_response(
            "blocked",
            None,
            false,
            vec!["RECOVERY_BLOCKED".to_owned()],
        ));
    }
    if let Some(blocker) = manual_pak_write::process_blocker() {
        return Ok(ue4ss_recovery_response(
            "blocked",
            None,
            false,
            vec![blocker],
        ));
    }
    let (root, root_identity) = resolve_recovery_root(&request.candidate_root)?;
    let candidate = ue4ss_transaction::discover_recovery_at_state(
        &state_directory,
        &request.candidate_root,
        &root_identity,
    )?
    .ok_or_else(|| "NO_RECOVERY_FOUND".to_owned())?;
    if candidate.operation_id != request.operation_id
        || candidate.approval_digest != request.approval_digest
    {
        return Ok(ue4ss_recovery_response(
            "recovery-required",
            Some(&candidate),
            true,
            vec!["APPROVAL_BINDING_MISMATCH".to_owned()],
        ));
    }
    match ue4ss_transaction::recover_transaction(
        &state_directory,
        &root,
        &request.candidate_root,
        &root_identity,
        &request.operation_id,
        &request.approval_digest,
    ) {
        Ok(_) => {
            let mut completed = candidate;
            completed.phase = "ROLLED_BACK".to_owned();
            Ok(ue4ss_recovery_response(
                "recovery-completed",
                Some(&completed),
                false,
                vec!["ROLLED_BACK".to_owned()],
            ))
        }
        Err(error) => Ok(ue4ss_recovery_response(
            "recovery-required",
            Some(&candidate),
            true,
            vec![error],
        )),
    }
}

/// PM-12E production surface: bounded, read-only assessment only.  Cached
/// package bytes are read from PalGuard app-data when available; no download,
/// target backup, marker, provenance, or PalSchema mutation is performed.
#[tauri::command(rename = "assess_palschema_adoption")]
async fn assess_palschema_adoption_command(
    app: tauri::AppHandle,
    request: PalSchemaAdoptionAssessmentRequest,
) -> Result<palschema_transaction::PalSchemaAdoptionPlan, String> {
    let scan_request = ScanRequest {
        candidate_root: request.candidate_root.clone(),
    };
    validate_request(&scan_request)?;
    // Reuse the existing backend-owned B5/native root validation and bounded
    // observation before any PalSchema-specific assessment is attempted.
    let scan = scan_steam_client(scan_request)?;
    let validated_root_identity = adoption_root_identity_from_scan(&scan)?;
    let app_data = app.path().app_data_dir().ok();
    let official_releases = prerequisite::list_palschema_releases()
        .await
        .unwrap_or_default();
    let candidates = app_data
        .as_deref()
        .and_then(|path| {
            palschema_transaction::cached_release_packages(path, &official_releases).ok()
        })
        .unwrap_or_default();
    let root = PathBuf::from(request.candidate_root);
    let workshop_managed = palschema_workshop_evidence(&scan.inventory.items);
    let runtime_state = match manual_pak_write::runtime_safety_state() {
        manual_pak_write::RuntimeSafetyState::Stopped => {
            palschema_transaction::RuntimeSafetyState::Stopped
        }
        manual_pak_write::RuntimeSafetyState::Running => {
            palschema_transaction::RuntimeSafetyState::Running
        }
        manual_pak_write::RuntimeSafetyState::Unknown => {
            palschema_transaction::RuntimeSafetyState::Unknown
        }
    };
    Ok(
        palschema_transaction::assess_palschema_adoption_bound_with_runtime_and_ue4ss(
            &root,
            app_data.as_deref(),
            &candidates,
            workshop_managed,
            runtime_state,
            Some(&validated_root_identity),
            prerequisite::installed_ue4ss_evidence(&scan.inventory),
        ),
    )
}

#[tauri::command(rename = "list_palschema_releases")]
async fn list_palschema_releases_command(
) -> Result<Vec<prerequisite::PalSchemaReleaseEvidence>, String> {
    prerequisite::list_palschema_releases().await
}

#[tauri::command(rename = "export_diagnostic_report")]
fn export_diagnostic_report_command(
    app: tauri::AppHandle,
    request: ExportDiagnosticReportRequest,
) -> Result<ExportDiagnosticReportResponse, String> {
    validate_export_request(&request)?;
    let reports_directory = app
        .path()
        .app_data_dir()
        .map_err(|error| ScanError {
            code: "REPORT_EXPORT_FAILED",
            message: format!("cannot resolve PalGuard app data directory: {error}"),
        })?
        .join(REPORT_DIRECTORY);
    let filename = write_report_file(&reports_directory, &request)?;
    Ok(ExportDiagnosticReportResponse { filename })
}

fn validate_export_request(request: &ExportDiagnosticReportRequest) -> Result<(), ScanError> {
    if !matches!(request.format.as_str(), "markdown" | "json") {
        return Err(ScanError {
            code: "INVALID_REPORT_REQUEST",
            message: "format must be markdown or json".into(),
        });
    }
    if request.content.trim().is_empty() {
        return Err(ScanError {
            code: "INVALID_REPORT_REQUEST",
            message: "content must be non-empty".into(),
        });
    }
    if request.content.len() > MAX_REPORT_CONTENT_BYTES {
        return Err(ScanError {
            code: "INVALID_REPORT_REQUEST",
            message: format!("content exceeds the {MAX_REPORT_CONTENT_BYTES}-byte limit"),
        });
    }
    Ok(())
}

fn write_report_file(
    reports_directory: &Path,
    request: &ExportDiagnosticReportRequest,
) -> Result<String, ScanError> {
    validate_export_request(request)?;
    fs::create_dir_all(reports_directory).map_err(|error| ScanError {
        code: "REPORT_EXPORT_FAILED",
        message: format!("cannot create report directory: {error}"),
    })?;
    reject_reparse_directory(reports_directory, "report directory").map_err(|error| ScanError {
        code: "REPORT_EXPORT_FAILED",
        message: error.message,
    })?;

    let extension = if request.format == "markdown" {
        "md"
    } else {
        "json"
    };
    for attempt in 0..8_u8 {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let counter = REPORT_FILENAME_COUNTER.fetch_add(1, Ordering::Relaxed);
        let filename = format!("palguard-diagnostic-{timestamp}-{counter}-{attempt}.{extension}");
        let path = reports_directory.join(&filename);
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(ScanError {
                    code: "REPORT_EXPORT_FAILED",
                    message: format!("cannot create report file: {error}"),
                })
            }
        };
        file.write_all(request.content.as_bytes())
            .and_then(|_| file.flush())
            .and_then(|_| file.sync_all())
            .map_err(|error| ScanError {
                code: "REPORT_EXPORT_FAILED",
                message: format!("cannot finish report file: {error}"),
            })?;
        return Ok(filename);
    }

    Err(ScanError {
        code: "REPORT_EXPORT_FAILED",
        message: "could not allocate a unique report filename".into(),
    })
}

fn validate_request(request: &ScanRequest) -> Result<(), ScanError> {
    if request.candidate_root.is_empty()
        || request.candidate_root.len() > 32_768
        || request.candidate_root.contains('\0')
    {
        return Err(ScanError {
            code: "INVALID_REQUEST",
            message: "candidateRoot must be a bounded non-empty locator without NUL bytes".into(),
        });
    }
    Ok(())
}

fn resolve_repository_fixture() -> Result<PathBuf, ScanError> {
    let manifest_directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    validate_directory_chain(manifest_directory, Path::new("fixtures/mvp1-steam-client"))
}

fn validate_directory_chain(root: &Path, relative: &Path) -> Result<PathBuf, ScanError> {
    let canonical_root = fs::canonicalize(root).map_err(|error| ScanError {
        code: "UNSAFE_FIXTURE",
        message: format!("cannot resolve approved fixture boundary: {error}"),
    })?;
    reject_reparse_directory(root, "approved fixture boundary")?;

    let mut candidate = root.to_path_buf();
    for component in relative.components() {
        let std::path::Component::Normal(segment) = component else {
            return Err(ScanError {
                code: "UNSAFE_FIXTURE",
                message: "fixture paths must contain only normal relative components".into(),
            });
        };
        candidate.push(segment);
        reject_reparse_directory(&candidate, "fixture path component")?;
    }

    let canonical_candidate = fs::canonicalize(&candidate).map_err(|error| ScanError {
        code: "OBSERVATION_FAILED",
        message: format!("cannot resolve approved fixture path: {error}"),
    })?;
    if !canonical_candidate.starts_with(&canonical_root) {
        return Err(ScanError {
            code: "UNSAFE_FIXTURE",
            message: "fixture path escaped the repository-owned boundary".into(),
        });
    }
    Ok(canonical_candidate)
}

fn reject_reparse_directory(path: &Path, label: &str) -> Result<(), ScanError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| ScanError {
        code: "OBSERVATION_FAILED",
        message: format!("cannot inspect {label}: {error}"),
    })?;
    if !metadata.is_dir() {
        return Err(ScanError {
            code: "OBSERVATION_FAILED",
            message: format!("{label} is not a directory"),
        });
    }
    if metadata_is_reparse(&metadata) {
        return Err(ScanError {
            code: "UNSAFE_FIXTURE",
            message: format!("{label} is a reparse link"),
        });
    }
    Ok(())
}

#[cfg(windows)]
fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn metadata_is_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn scan_fixture(root: &Path, max_observations: usize) -> Result<ScanResult, ScanError> {
    if max_observations == 0 {
        return Err(ScanError {
            code: "LIMIT_EXCEEDED",
            message: "max observations must be greater than zero".into(),
        });
    }

    let mut observations = Vec::new();
    observe_directory(
        root,
        "Pal/Content/Paks",
        "content-paks",
        max_observations,
        &mut observations,
    )?;
    observe_directory(
        root,
        "Pal/Binaries/Win64",
        "binaries-win64",
        max_observations,
        &mut observations,
    )?;

    let inventory = detect_inventory(&observations);
    let complete = inventory.complete;
    let diagnostics = inventory.diagnostics.clone();
    Ok(ScanResult {
        version: SCAN_RESULT_VERSION,
        target: "steam-client",
        root_identity: None,
        complete,
        diagnostics,
        limits: ScanLimits {
            max_observations,
            observations_returned: observations.len(),
        },
        observations,
        inventory,
    })
}

fn observe_directory(
    root: &Path,
    relative_directory: &str,
    area: &'static str,
    max_observations: usize,
    observations: &mut Vec<Observation>,
) -> Result<(), ScanError> {
    let relative_path = Path::new(relative_directory);
    let directory = validate_directory_chain(root, relative_path)?;
    let entries = fs::read_dir(&directory).map_err(|error| ScanError {
        code: "OBSERVATION_FAILED",
        message: format!("cannot observe {relative_directory}: {error}"),
    })?;

    for (entry_index, entry) in entries.enumerate() {
        if entry_index >= MAX_DIRECTORY_ENTRIES_PER_AREA {
            return Err(ScanError {
                code: "LIMIT_EXCEEDED",
                message: format!(
                    "{relative_directory} exceeded the {MAX_DIRECTORY_ENTRIES_PER_AREA} directory entry limit"
                ),
            });
        }
        let entry = entry.map_err(|error| ScanError {
            code: "OBSERVATION_FAILED",
            message: format!("cannot enumerate {relative_directory}: {error}"),
        })?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(|error| ScanError {
            code: "OBSERVATION_FAILED",
            message: format!("cannot inspect {relative_directory}: {error}"),
        })?;
        if metadata_is_reparse(&metadata) {
            return Err(ScanError {
                code: "UNSAFE_FIXTURE",
                message: format!("{relative_directory} contains a reparse entry"),
            });
        }
        if !metadata.is_file() {
            continue;
        }
        if observations.len() >= max_observations {
            return Err(ScanError {
                code: "LIMIT_EXCEEDED",
                message: format!("scan exceeded the {max_observations} observation limit"),
            });
        }

        let file_name = entry.file_name().to_string_lossy().into_owned();
        let relative_path = format!("{relative_directory}/{file_name}");
        let kind = if file_name.to_ascii_lowercase().ends_with(".pak") {
            "pak"
        } else if file_name.to_ascii_lowercase().ends_with(".dll") {
            "native-loader"
        } else {
            "file"
        };
        observations.push(Observation {
            id: format!("obs-{}-{}", area, observations.len()),
            relative_path,
            kind,
            status: "observed",
            area,
            byte_size: metadata.len(),
        });
    }

    let confirmed_directory = validate_directory_chain(root, relative_path)?;
    if confirmed_directory != directory {
        return Err(ScanError {
            code: "UNSAFE_FIXTURE",
            message: format!("{relative_directory} changed identity during observation"),
        });
    }
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .manage(manual_pak_write::ManualPakWriteState::default())
        .manage(Ue4ssApplyState::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_steam_client_command,
            logic_mod_bundle::assess_logic_mod_bundle_command,
            whole_mod::prepare_whole_mod_registration_command,
            whole_mod::register_whole_mod_bundle_command,
            whole_mod::list_whole_mod_bundles_command,
            whole_mod::unregister_whole_mod_bundle_command,
            whole_mod::prepare_whole_mod_lifecycle_command,
            whole_mod::execute_whole_mod_lifecycle_command,
            profiles::list_profiles_command,
            profiles::save_profile_command,
            profiles::delete_profile_command,
            profiles::plan_profile_command,
            profiles::compare_profiles_command,
            scan_history::record_scan_snapshot_command,
            scan_history::list_scan_snapshots_command,
            scan_history::compare_scan_snapshot_command,
            safety_center::browse_palguard_backups_command,
            safety_center::preview_cleanup_candidates_command,
            support_pack::export_support_pack_command,
            update_check::check_palguard_update_command,
            update_check::open_palguard_release_page_command,
            workshop::correlate_workshop_command,
            workshop::open_workshop_item_page_command,
            ue4ss_mods_txt::read_ue4ss_mods_txt_command,
            ue4ss_mods_txt::prepare_ue4ss_load_order_command,
            ue4ss_mods_txt::execute_ue4ss_load_order_command,
            ue4ss_mods_txt::discover_config_edit_recovery_command,
            ue4ss_mods_txt::recover_config_edit_command,
            dedicated_server::scan_dedicated_server_command,
            dedicated_server::prepare_server_mod_toggle_command,
            dedicated_server::execute_server_mod_toggle_command,
            observe_ue4ss_runtime_evidence_command,
            check_prerequisite_versions_command,
            assess_ue4ss_management_command,
            preview_ue4ss_update_plan_command,
            prepare_ue4ss_update_command,
            authorize_pm20_real_ue4ss_apply_proof_command,
            execute_ue4ss_update_command,
            discover_ue4ss_recovery_command,
            recover_ue4ss_transaction_command,
            assess_palschema_adoption_command,
            list_palschema_releases_command,
            export_diagnostic_report_command,
            manual_pak_write::prepare_manual_pak_disable_command,
            manual_pak_write::execute_manual_pak_disable_command,
            manual_pak_write::prepare_manual_pak_enable_command,
            manual_pak_write::execute_manual_pak_enable_command,
            manual_pak_batch::prepare_manual_pak_batch_command,
            manual_pak_batch::execute_manual_pak_batch_command,
            manual_pak_install::prepare_manual_pak_install_command,
            manual_pak_install::execute_manual_pak_install_command,
            logic_mod_install::prepare_logic_mod_install_command,
            logic_mod_install::execute_logic_mod_install_command,
            logic_mod_toggle::prepare_logic_mod_toggle_command,
            logic_mod_toggle::execute_logic_mod_toggle_command,
            logic_mod_uninstall::prepare_logic_mod_uninstall_command,
            logic_mod_uninstall::execute_logic_mod_uninstall_command,
            logic_mod_update::discover_logic_mod_update_recovery_command,
            logic_mod_update::prepare_logic_mod_update_command,
            logic_mod_update::prepare_logic_mod_update_recovery_command,
            logic_mod_update::execute_logic_mod_update_command,
            manual_pak_batch_install::prepare_manual_pak_batch_install_command,
            manual_pak_batch_install::execute_manual_pak_batch_install_command,
            manual_pak_batch_uninstall::list_committed_manual_pak_installs_command,
            manual_pak_batch_uninstall::discover_manual_pak_batch_uninstall_recovery_command,
            manual_pak_batch_uninstall::prepare_manual_pak_batch_uninstall_command,
            manual_pak_batch_uninstall::execute_manual_pak_batch_uninstall_command,
            manual_pak_uninstall::prepare_manual_pak_uninstall_command,
            manual_pak_uninstall::execute_manual_pak_uninstall_command
        ])
        .run(tauri::generate_context!())
        .expect("error while running PalGuard Tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn ue4ss_runtime_evidence_classifies_only_the_two_fixed_candidates() {
        let root = r"C:\Games\Palworld";
        let evidence = |process_count, paths: &[&str]| {
            let paths = paths
                .iter()
                .map(|path| (*path).to_owned())
                .collect::<Vec<_>>();
            ue4ss_runtime_evidence_from_paths(root, process_count, &paths)
        };

        assert_eq!(evidence(0, &[]).status, "PROCESS_NOT_RUNNING");
        assert_eq!(
            evidence(
                1,
                &[r"c:/games/palworld/pal/binaries/win64/ue4ss/ue4ss.dll"]
            )
            .status,
            "CURRENT_CANDIDATE_OBSERVED"
        );
        assert_eq!(
            evidence(1, &[r"C:\Games\Palworld\Pal\Binaries\Win64\UE4SS.dll"]).status,
            "LEGACY_CANDIDATE_OBSERVED"
        );
        assert_eq!(
            evidence(
                1,
                &[
                    r"C:\Games\Palworld\Pal\Binaries\Win64\UE4SS.dll",
                    r"C:\Games\Palworld\Pal\Binaries\Win64\ue4ss\UE4SS.dll"
                ]
            )
            .status,
            "BOTH_CANDIDATES_OBSERVED"
        );
        assert_eq!(
            evidence(1, &[r"C:\Other\UE4SS.dll"]).status,
            "OTHER_UE4SS_PATH_OBSERVED"
        );
        assert_eq!(evidence(2, &[]).status, "UE4SS_MODULE_NOT_OBSERVED");
    }

    #[test]
    fn ue4ss_runtime_evidence_fails_closed_on_mixed_or_inconsistent_observations() {
        let root = r"C:\Games\Palworld";
        let current = r"C:\Games\Palworld\Pal\Binaries\Win64\ue4ss\UE4SS.dll".to_owned();
        let foreign = r"C:\Other\UE4SS.dll".to_owned();

        assert_eq!(
            ue4ss_runtime_evidence_from_paths(root, 1, &[current.clone(), foreign]).status,
            "UNVERIFIABLE"
        );
        assert_eq!(
            ue4ss_runtime_evidence_from_paths(root, 0, &[current]).status,
            "UNVERIFIABLE"
        );
        assert_eq!(
            ue4ss_runtime_evidence_from_paths(root, 9, &[]).status,
            "UNVERIFIABLE"
        );
    }

    #[test]
    fn ue4ss_runtime_evidence_dto_contains_no_root_or_authority_fields() {
        let evidence = Ue4ssRuntimeModuleEvidence {
            status: "CURRENT_CANDIDATE_OBSERVED",
            observed_process_count: Some(1),
        };
        let value = serde_json::to_value(evidence).expect("runtime evidence serializes");
        let fields = value
            .as_object()
            .expect("runtime evidence is an object")
            .keys()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>();

        assert_eq!(fields, ["observedProcessCount", "status"].into());
        assert_eq!(value["status"], "CURRENT_CANDIDATE_OBSERVED");
        assert_eq!(value["observedProcessCount"], 1);
    }

    fn temporary_fixture() -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("palguard-mvp1-{suffix}"));
        fs::create_dir_all(root.join("Pal/Content/Paks")).expect("create paks");
        fs::create_dir_all(root.join("Pal/Binaries/Win64")).expect("create binaries");
        root
    }

    #[test]
    fn accepts_fixture_and_bounded_user_locator() {
        assert!(validate_request(&ScanRequest {
            candidate_root: MVP1_FIXTURE_LOCATOR.into(),
        })
        .is_ok());
        assert!(validate_request(&ScanRequest {
            candidate_root: r"C:\Palworld".into()
        })
        .is_ok());
        let error = validate_request(&ScanRequest {
            candidate_root: String::new(),
        })
        .expect_err("empty locators fail closed");
        assert_eq!(error.code, "INVALID_REQUEST");

        let fixture_scan = scan_steam_client(ScanRequest {
            candidate_root: MVP1_FIXTURE_LOCATOR.into(),
        })
        .expect("approved fixture scan");
        assert_eq!(
            adoption_root_identity_from_scan(&fixture_scan).unwrap_err(),
            "ROOT_OR_PALSCHEMA_IDENTITY_UNVERIFIED"
        );
    }

    #[test]
    fn palschema_workshop_gate_ignores_unrelated_workshop_candidates() {
        let unrelated = inventory::InventoryItem {
            id: "workshop-unrelated".into(),
            technology_candidate: "workshop".into(),
            relative_path: "SteamWorkshop\\1623730\\1234567890".into(),
            kind: "directory".into(),
            validation_state: "candidate".into(),
            evidence_summary: String::new(),
            diagnostics: Vec::new(),
        };
        assert!(!palschema_workshop_evidence(&[unrelated]));

        let palschema_workshop = inventory::InventoryItem {
            id: "workshop-palschema".into(),
            technology_candidate: "WORKSHOP".into(),
            relative_path: "Pal/Binaries/Win64/ue4ss/Mods/PalSchema".into(),
            kind: "directory".into(),
            validation_state: "candidate".into(),
            evidence_summary: String::new(),
            diagnostics: Vec::new(),
        };
        assert!(palschema_workshop_evidence(&[palschema_workshop]));
    }

    #[cfg(windows)]
    #[test]
    fn real_root_helper_round_trip_is_bounded_and_strict() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        let library = std::env::temp_dir().join(format!("palguard-mvp3-{suffix}-SteamLibrary"));
        let root = library.join("steamapps").join("common").join("Palworld");
        fs::create_dir_all(root.join("Pal/Content/Paks")).expect("create paks");
        fs::create_dir_all(root.join("Pal/Binaries/Win64")).expect("create binaries");
        File::create(root.join("Pal/Content/Paks/actual.pak")).expect("pak");
        File::create(root.join("Pal/Binaries/Win64/loader.dll")).expect("dll");
        let result =
            scan_real_root(root.to_str().expect("ASCII test root")).expect("real-root scan");
        assert!(result.complete);
        let root_identity = adoption_root_identity_from_scan(&result).expect("B5 root identity");
        let observed_root_identity: serde_json::Value =
            serde_json::from_str(result.root_identity.as_deref().unwrap()).expect("observed B5 identity");
        let canonical_root_identity: serde_json::Value =
            serde_json::from_str(&root_identity).expect("canonical B5 identity");
        assert_eq!(canonical_root_identity, observed_root_identity);
        assert_eq!(result.observations.len(), 2);
        assert!(result
            .observations
            .iter()
            .any(|item| item.relative_path.ends_with("actual.pak")));
        fs::remove_dir_all(library).expect("remove temporary Steam library");
    }

    #[cfg(windows)]
    #[test]
    fn production_adoption_wires_b5_identity_into_fresh_bound_assessment() {
        let root = temporary_fixture();
        File::create(root.join("Pal/Content/Paks/actual.pak")).expect("pak");
        File::create(root.join("Pal/Binaries/Win64/loader.dll")).expect("dll");
        fs::create_dir_all(root.join("Pal/Binaries/Win64/ue4ss/Mods/PalSchema/dlls"))
            .expect("PalSchema root");
        File::create(root.join("Pal/Binaries/Win64/ue4ss/Mods/PalSchema/dlls/main.dll"))
            .expect("PalSchema file");

        let scan = scan_steam_client(ScanRequest {
            candidate_root: root.to_str().expect("ASCII synthetic root").to_owned(),
        })
        .expect("production scan");
        let b5_identity = adoption_root_identity_from_scan(&scan).expect("B5 identity");
        let plan = palschema_transaction::assess_palschema_adoption_bound(
            &root,
            None,
            &[],
            false,
            false,
            Some(&b5_identity),
        );
        assert!(!plan
            .blockers
            .contains(&"ROOT_OR_PALSCHEMA_IDENTITY_UNVERIFIED".to_owned()));
        assert_eq!(
            plan.status,
            palschema_transaction::AdoptionAssessmentStatus::NoExactReleaseMatch
        );
        fs::remove_dir_all(root).expect("remove temporary fixture");
    }

    #[cfg(windows)]
    fn temporary_steam_fixture() -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        let library = std::env::temp_dir().join(format!("palguard-pm2b-{suffix}-SteamLibrary"));
        let palworld = library.join("steamapps/common/Palworld");
        fs::create_dir_all(palworld.join("Pal/Content/Paks/~WorkshopMods"))
            .expect("create Workshop-shaped root");
        fs::create_dir_all(palworld.join("Pal/Binaries/Win64")).expect("create binaries");
        fs::create_dir_all(library.join("steamapps/workshop/content/1623730/1234567890"))
            .expect("create external Workshop package-shaped directory");
        File::create(palworld.join("Pal/Content/Paks/base.pak")).expect("create base PAK");
        File::create(palworld.join("Pal/Binaries/Win64/placeholder.txt"))
            .expect("create bounded binary-area marker");
        library
    }

    #[cfg(windows)]
    #[test]
    fn product_scan_preserves_base_inventory_and_exposes_safe_workshop_candidate() {
        let library = temporary_steam_fixture();
        let candidate_root = library.join("steamapps").join("common").join("Palworld");
        let result = scan_steam_client(ScanRequest {
            candidate_root: candidate_root
                .to_str()
                .expect("ASCII synthetic fixture path")
                .to_owned(),
        })
        .expect("PM-2B product scan");
        assert!(result.complete);
        assert!(result
            .inventory
            .items
            .iter()
            .any(|item| item.relative_path.ends_with("base.pak")));
        let external = result
            .inventory
            .items
            .iter()
            .find(|item| item.relative_path == "SteamWorkshop\\1623730\\1234567890")
            .expect("external Workshop candidate");
        assert_eq!(external.technology_candidate, "workshop");
        assert!(external
            .evidence_summary
            .contains("environment-level correlation"));
        assert!(!external.relative_path.contains(":\\"));
        assert!(!result
            .inventory
            .diagnostics
            .contains(&"WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE".to_owned()));
        assert!(!external
            .evidence_summary
            .contains("PublishedFileId confirmed"));
        fs::remove_dir_all(library).expect("remove temporary fixture");
    }

    #[cfg(windows)]
    #[test]
    fn native_workshop_response_validation_rejects_entry_evidence_drift() {
        let valid = serde_json::json!({
            "protocolVersion": 1,
            "requestId": "palguard-mvp3-workshop",
            "operation": "observe-palworld-workshop",
            "status": "ok",
            "complete": true,
            "rootLocator": "C:\\SteamLibrary\\steamapps\\common\\Palworld",
            "scope": {
                "relativePath": "steamapps\\workshop\\content\\1623730",
                "appId": "1623730",
                "status": "observed",
                "entries": [{
                    "name": "1234567890",
                    "objectKind": "directory",
                    "fileAttributes": 16,
                    "reparseTag": 0,
                    "candidateFileId128": "1234567890abcdef1234567890abcdef",
                    "parentHandleValid": true,
                    "reopenAttempted": true,
                    "reopenSucceeded": true,
                    "candidateMatchesHandle": true,
                    "childClosed": true,
                    "pathFallback": false
                }]
            }
        });
        let mut response: NativeWorkshopResponse =
            serde_json::from_value(valid.clone()).expect("valid Workshop response");
        assert!(validate_native_workshop(
            &response,
            "C:\\SteamLibrary\\steamapps\\common\\Palworld"
        )
        .is_ok());

        response.scope.entries[0].path_fallback = true;
        assert!(validate_native_workshop(
            &response,
            "C:\\SteamLibrary\\steamapps\\common\\Palworld"
        )
        .is_err());

        let mut extra = valid;
        extra["scope"]["entries"][0]["unexpected"] = serde_json::json!(true);
        assert!(serde_json::from_value::<NativeWorkshopResponse>(extra).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn product_scan_keeps_base_result_when_external_workshop_scope_is_unavailable() {
        let library = temporary_steam_fixture();
        fs::remove_dir_all(library.join("steamapps/workshop")).expect("remove Workshop scope");
        let candidate_root = library.join("steamapps").join("common").join("Palworld");
        let result = scan_steam_client(ScanRequest {
            candidate_root: candidate_root
                .to_str()
                .expect("ASCII synthetic fixture path")
                .to_owned(),
        })
        .expect("PM-2B unavailable product scan");
        assert!(result.complete);
        assert!(result
            .inventory
            .items
            .iter()
            .any(|item| item.relative_path.ends_with("base.pak")));
        assert!(!result
            .inventory
            .items
            .iter()
            .any(|item| { item.relative_path.starts_with("SteamWorkshop\\1623730\\") }));
        assert!(result
            .inventory
            .diagnostics
            .contains(&"WORKSHOP_EXTERNAL_SCOPE_UNAVAILABLE".to_owned()));
        assert!(!result
            .inventory
            .diagnostics
            .contains(&"WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE".to_owned()));
        fs::remove_dir_all(library).expect("remove temporary fixture");
    }

    #[cfg(windows)]
    #[test]
    fn duplicate_helper_json_keys_are_rejected() {
        assert!(serde_json::from_slice::<NoDuplicateJsonKeys>(
            br#"{"protocolVersion":1,"protocolVersion":1}"#
        )
        .is_err());
    }

    #[cfg(windows)]
    #[test]
    fn native_identities_and_components_reject_ambiguous_values() {
        assert!(!valid_identity(&serde_json::json!({
            "volumeSerialNumber": "0000000000000000",
            "fileId128": "00000000000000000000000000000000"
        })));
        assert!(!valid_native_component(".."));
        assert!(!valid_native_component("CON.txt"));
        assert!(!valid_native_component("trailing."));
        assert!(valid_native_component("actual.pak"));
        assert!(valid_native_mod_path(
            r"Pal\Binaries\Win64\ue4ss\Mods\PalSchema\mods\items"
        ));
        assert!(!valid_native_mod_path(r"Pal\Saved\SaveGames\user.sav"));
        assert!(!valid_native_mod_path(
            r"Pal\Binaries\Win64\ue4ss\Mods\Example\arbitrary\deep\file.lua"
        ));
    }

    #[cfg(windows)]
    fn path_evidence_for_test(final_components: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "namespace": "DOS",
            "drive": "D:",
            "components": ["Steam", "steamapps", "common", "Palworld"],
            "finalNameComponents": final_components,
            "finalNameAvailable": true,
            "finalNameMatches": true,
            "aliasSubstitution": false,
            "unicodeAmbiguity": false
        })
    }

    #[cfg(windows)]
    #[test]
    fn valid_path_evidence_allows_only_ascii_case_differences_on_case_insensitive_hosts() {
        let candidate = r"D:\Steam\steamapps\common\Palworld";
        assert!(valid_path_evidence(
            &path_evidence_for_test(serde_json::json!([
                "steam",
                "steamapps",
                "common",
                "Palworld"
            ])),
            candidate,
            false
        ));
        assert!(valid_path_evidence(
            &path_evidence_for_test(serde_json::json!([
                "STEAM",
                "STEAMAPPS",
                "COMMON",
                "PALWORLD"
            ])),
            candidate,
            false
        ));
        assert!(!valid_path_evidence(
            &path_evidence_for_test(serde_json::json!([
                "Steam2",
                "steamapps",
                "common",
                "Palworld"
            ])),
            candidate,
            false
        ));
        assert!(!valid_path_evidence(
            &path_evidence_for_test(serde_json::json!([
                "Steam",
                "steam-apps",
                "common",
                "Palworld"
            ])),
            candidate,
            false
        ));
        assert!(!valid_path_evidence(
            &path_evidence_for_test(serde_json::json!(["Steam", "steamapps", "common"])),
            candidate,
            false
        ));
        assert!(!valid_path_evidence(
            &path_evidence_for_test(serde_json::json!([
                "steam",
                "steamapps",
                "common",
                "bad\\name"
            ])),
            candidate,
            false
        ));
        assert!(!valid_path_evidence(
            &path_evidence_for_test(serde_json::json!([
                "steam",
                "steamapps",
                "common",
                "Palwörld"
            ])),
            candidate,
            false
        ));
        assert!(!valid_path_evidence(
            &path_evidence_for_test(serde_json::json!([
                "steam",
                "steamapps",
                "common",
                "palworld"
            ])),
            candidate,
            true
        ));
    }

    #[cfg(windows)]
    #[test]
    fn detector_area_failure_preserves_unrelated_inventory_and_marks_incomplete() {
        let observations = vec![Observation {
            id: "obs-content-paks-0".into(),
            relative_path: r"Pal\Content\Paks\working.pak".into(),
            kind: "pak",
            status: "observed",
            area: "content-paks",
            byte_size: 1,
        }];
        let inventory = detect_inventory_with_workshop_scope(
            &observations,
            &[NativeAreaFailure {
                detector: "ue4ss".into(),
                relative_path: r"Pal\Binaries\Win64\ue4ss".into(),
                code: "NATIVE_API_FAILURE".into(),
            }],
            inventory::WorkshopScopeStatus::NotObserved,
        );
        assert!(!inventory.complete);
        assert!(inventory
            .items
            .iter()
            .any(|item| item.relative_path.ends_with("working.pak")));
        assert!(inventory.detectors.iter().any(|detector| {
            detector.detector == "ue4ss" && detector.status == inventory::DetectorStatus::Incomplete
        }));
        for dependent in ["lua", "palSchema"] {
            assert!(inventory.detectors.iter().any(|detector| {
                detector.detector == dependent
                    && detector.status == inventory::DetectorStatus::Incomplete
            }));
        }
    }

    #[test]
    fn repository_fixture_resolves_inside_the_manifest_boundary() {
        let fixture = resolve_repository_fixture().expect("approved fixture");
        let manifest = fs::canonicalize(env!("CARGO_MANIFEST_DIR")).expect("manifest directory");
        assert!(fixture.starts_with(manifest));
    }

    #[test]
    fn rejects_parent_components_before_observation() {
        let root = temporary_fixture();
        let error = validate_directory_chain(&root, Path::new("../outside"))
            .expect_err("parent path must fail closed");
        assert_eq!(error.code, "UNSAFE_FIXTURE");
        fs::remove_dir_all(root).expect("remove temporary fixture");
    }

    #[test]
    fn returns_bounded_versioned_observations() {
        let root = temporary_fixture();
        File::create(root.join("Pal/Content/Paks/example.pak")).expect("pak");
        File::create(root.join("Pal/Binaries/Win64/loader.dll")).expect("dll");
        let result = scan_fixture(&root, 4).expect("fixture scan");
        assert_eq!(result.version, SCAN_RESULT_VERSION);
        assert_eq!(result.target, "steam-client");
        assert!(result.complete);
        assert_eq!(result.observations.len(), 2);
        assert!(result
            .observations
            .iter()
            .any(|item| item.relative_path == "Pal/Content/Paks/example.pak"));
        assert!(result
            .inventory
            .items
            .iter()
            .any(|item| item.technology_candidate == "manual-pak"));
        fs::remove_dir_all(root).expect("remove temporary fixture");
    }

    #[test]
    fn missing_required_area_is_an_explicit_failure() {
        let root = temporary_fixture();
        fs::remove_dir_all(root.join("Pal/Binaries/Win64")).expect("remove binaries");
        let error = scan_fixture(&root, 4).expect_err("missing area must fail");
        assert_eq!(error.code, "OBSERVATION_FAILED");
        fs::remove_dir_all(root).expect("remove temporary fixture");
    }

    #[test]
    fn observation_limit_is_an_explicit_failure() {
        let root = temporary_fixture();
        File::create(root.join("Pal/Content/Paks/one.pak")).expect("one");
        File::create(root.join("Pal/Binaries/Win64/two.dll")).expect("two");
        let error = scan_fixture(&root, 1).expect_err("limit must fail");
        assert_eq!(error.code, "LIMIT_EXCEEDED");
        fs::remove_dir_all(root).expect("remove temporary fixture");
    }

    #[test]
    fn directory_entry_limit_counts_non_file_entries() {
        let root = temporary_fixture();
        for index in 0..=MAX_DIRECTORY_ENTRIES_PER_AREA {
            fs::create_dir(root.join(format!("Pal/Content/Paks/directory-{index}")))
                .expect("directory entry");
        }
        let error = scan_fixture(&root, DEFAULT_MAX_OBSERVATIONS)
            .expect_err("directory entry limit must fail");
        assert_eq!(error.code, "LIMIT_EXCEEDED");
        fs::remove_dir_all(root).expect("remove temporary fixture");
    }

    fn temporary_report_directory() -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("palguard-pm3-report-{suffix}"))
    }

    #[test]
    fn report_request_boundary_rejects_unknown_format_empty_and_oversized_content() {
        let unknown_format = ExportDiagnosticReportRequest {
            format: "html".into(),
            content: "report".into(),
        };
        assert_eq!(
            validate_export_request(&unknown_format)
                .expect_err("unknown format must fail")
                .code,
            "INVALID_REPORT_REQUEST"
        );

        let empty = ExportDiagnosticReportRequest {
            format: "json".into(),
            content: " \n".into(),
        };
        assert!(validate_export_request(&empty).is_err());

        let oversized = ExportDiagnosticReportRequest {
            format: "markdown".into(),
            content: "x".repeat(MAX_REPORT_CONTENT_BYTES + 1),
        };
        assert!(validate_export_request(&oversized).is_err());

        assert!(serde_json::from_str::<ExportDiagnosticReportRequest>(
            r#"{"format":"json","content":"report","outputPath":"C:\\unsafe"}"#
        )
        .is_err());
    }

    #[test]
    fn report_writer_creates_bounded_new_files_with_expected_extensions_and_bytes() {
        let reports_directory = temporary_report_directory();
        let markdown_request = ExportDiagnosticReportRequest {
            format: "markdown".into(),
            content: "# report\nunknown".into(),
        };
        let json_request = ExportDiagnosticReportRequest {
            format: "json".into(),
            content: "{\"reportVersion\":\"palguard.diagnostic-report.v1\"}\n".into(),
        };

        let markdown_filename =
            write_report_file(&reports_directory, &markdown_request).expect("markdown export");
        let json_filename =
            write_report_file(&reports_directory, &json_request).expect("json export");
        assert!(markdown_filename.ends_with(".md"));
        assert!(json_filename.ends_with(".json"));
        assert_ne!(markdown_filename, json_filename);
        assert_eq!(
            fs::read(reports_directory.join(&markdown_filename)).expect("markdown bytes"),
            markdown_request.content.as_bytes()
        );
        assert_eq!(
            fs::read(reports_directory.join(&json_filename)).expect("json bytes"),
            json_request.content.as_bytes()
        );
        assert_eq!(
            fs::read_dir(&reports_directory)
                .expect("report directory")
                .count(),
            2
        );

        fs::remove_dir_all(reports_directory).expect("remove temporary report directory");
    }

    fn pm20_test_pending() -> PendingUe4ssUpdate {
        let operation_id = "pm20-proof-operation".to_owned();
        let approval_digest = "pm20-proof-approval".to_owned();
        let root_identity = "fresh-root-identity".to_owned();
        let selected = ue4ss_management::Ue4ssSelectedPalSchemaRelease {
            release_id: 1,
            tag: "0.6.71".to_owned(),
            required_ue4ss: PM20_REAL_UE4SS_REQUIRED.to_owned(),
            asset_id: 2,
            asset_name: "PalSchema_0.6.71.zip".to_owned(),
        };
        let target = ue4ss_management::Ue4ssTargetPackage {
            release_id: Some(3),
            tag: Some(PM20_REAL_UE4SS_REQUIRED.to_owned()),
            asset_id: Some(4),
            asset_name: Some("UE4SS-Palworld.zip".to_owned()),
            archive_sha256: Some(PM20_REAL_UE4SS_ARCHIVE_SHA256.to_owned()),
            members: Vec::new(),
        };
        let official_package = ue4ss_management::Ue4ssOfficialPackageEvidence {
            status: "VERIFIED".to_owned(),
            repository: "Okaetsu/RE-UE4SS".to_owned(),
            release_id: target.release_id,
            tag: target.tag.clone(),
            asset_id: target.asset_id,
            asset_name: target.asset_name.clone(),
            official_digest: None,
            archive_sha256: target.archive_sha256.clone(),
            namespace: "UE4SS runtime archive".to_owned(),
            members: Vec::new(),
            error: None,
        };
        let fresh_assessment = ue4ss_management::Ue4ssManagementAssessment {
            schema: "palguard.pm12g.ue4ss-management-assessment.v1".to_owned(),
            installed: prerequisite::InstalledVersionEvidence {
                state: "VERSION_KNOWN".to_owned(),
                version: Some(PM20_REAL_UE4SS_REQUIRED.to_owned()),
                evidence: Vec::new(),
            },
            target_required_ue4ss: Some(PM20_REAL_UE4SS_REQUIRED.to_owned()),
            target_status: "CURRENT".to_owned(),
            official_package,
            package_identity: ue4ss_management::Ue4ssPackageIdentityAssessment {
                status: "MISMATCH".to_owned(),
                members: Vec::new(),
                manifest_issues: Vec::new(),
                evidence_issues: Vec::new(),
                placement_qualification: None,
            },
            management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
            files: Vec::new(),
            ambiguous_candidates: Vec::new(),
            composite_layout_correlation: ue4ss_management::Ue4ssCompositeLayoutCorrelation {
                status: "NOT_APPLICABLE".to_owned(),
                release_tag: None,
                legacy_core_qualification: ue4ss_management::Ue4ssCoreCandidateQualification {
                    relative_path: "Pal\\Binaries\\Win64\\UE4SS.dll".to_owned(),
                    status: "UNVERIFIABLE".to_owned(),
                    comparison_target_tag: None,
                },
                evidence: Vec::new(),
            },
            protected_content_count: 0,
            unknown_content_count: 0,
            assessment: "UE4SS_MANAGEMENT_ASSESSMENT_READY".to_owned(),
            blockers: Vec::new(),
            apply_authority: "NOT_GRANTED".to_owned(),
            ownership: "NOT_GRANTED".to_owned(),
            real_environment_writes: 0,
        };
        let operations = vec![
            ue4ss_management::Ue4ssUpdateOperation {
                action: "REPLACE".to_owned(),
                relative_path: "dwmapi.dll".to_owned(),
                current_sha256: Some("1".repeat(64)),
                target_sha256: Some("2".repeat(64)),
            },
            ue4ss_management::Ue4ssUpdateOperation {
                action: "REPLACE".to_owned(),
                relative_path: r"ue4ss\MemberVariableLayout.ini".to_owned(),
                current_sha256: Some("3".repeat(64)),
                target_sha256: Some("4".repeat(64)),
            },
            ue4ss_management::Ue4ssUpdateOperation {
                action: "ADD".to_owned(),
                relative_path: r"ue4ss\UE4SS.dll".to_owned(),
                current_sha256: None,
                target_sha256: Some("5".repeat(64)),
            },
            ue4ss_management::Ue4ssUpdateOperation {
                action: "ADD".to_owned(),
                relative_path: r"ue4ss\UE4SS_SDK_Backends\UE4SS.json".to_owned(),
                current_sha256: None,
                target_sha256: Some("6".repeat(64)),
            },
        ];
        let plan = ue4ss_management::Ue4ssUpdatePlan {
            schema: "palguard.pm12h.ue4ss-update-plan.v1".to_owned(),
            selected_pal_schema_release: Some(selected),
            target_ue4ss: target,
            current_ue4ss: ue4ss_management::Ue4ssCurrentState {
                root_ref: r"pal\binaries\win64\ue4ss".to_owned(),
                installed: fresh_assessment.installed.clone(),
                management_source: "EXTERNAL_OR_UNKNOWN".to_owned(),
                observed_file_count: 4,
            },
            root_ref: PM20_REAL_UE4SS_APPLY_ROOT.to_owned(),
            root_identity: Some(root_identity.clone()),
            plan_status: "UE4SS_UPDATE_PLAN_READY".to_owned(),
            operations: operations.clone(),
            affected_targets: operations
                .iter()
                .map(|operation| operation.relative_path.clone())
                .collect(),
            backup_candidate_refs: vec![
                "dwmapi.dll".to_owned(),
                r"ue4ss\MemberVariableLayout.ini".to_owned(),
            ],
            protected_refs: Vec::new(),
            unknown_refs: Vec::new(),
            expected_post_state: Vec::new(),
            blockers: Vec::new(),
            fresh_assessment,
            apply_authority: "NOT_GRANTED".to_owned(),
            ownership: "NOT_GRANTED".to_owned(),
            approval_token_generated: false,
            transaction_started: false,
            real_environment_writes: 0,
            bounded_pretransition: false,
        };
        PendingUe4ssUpdate {
            operation_id,
            approval_digest,
            root: PathBuf::from(r"D:\steam\steamapps\common\Palworld\Pal\Binaries\Win64"),
            root_ref: PM20_REAL_UE4SS_APPLY_ROOT.to_owned(),
            root_identity,
            plan,
            archive: Vec::new(),
        }
    }

    #[test]
    fn pm20_real_apply_proof_is_exact_and_single_use() {
        let pending = pm20_test_pending();
        let request = AuthorizePm20RealUe4ssApplyRequest {
            authorization: PM20_REAL_UE4SS_APPLY_AUTHORIZATION.to_owned(),
            candidate_root: PM20_REAL_UE4SS_APPLY_ROOT.to_owned(),
            operation_id: pending.operation_id.clone(),
            approval_digest: pending.approval_digest.clone(),
        };
        let proof = pm20_real_ue4ss_proof_authorization(&pending, &request)
            .expect("exact PM-20 proof authorization");
        assert_eq!(proof.required_ue4ss, PM20_REAL_UE4SS_REQUIRED);
        assert_eq!(proof.archive_sha256, PM20_REAL_UE4SS_ARCHIVE_SHA256);
        assert_eq!(proof.unknown_refs, 0);
        assert_eq!(proof.protected_mutations, 0);
        assert_eq!(
            proof.add_targets,
            pm20_expected_paths(PM20_REAL_UE4SS_ADD_TARGETS)
        );
        assert_eq!(
            proof.replace_targets,
            pm20_expected_paths(PM20_REAL_UE4SS_REPLACE_TARGETS)
        );
        assert_eq!(
            proof.backup_targets,
            pm20_expected_paths(PM20_REAL_UE4SS_BACKUP_TARGETS)
        );

        let state = Ue4ssApplyState::default();
        state
            .pm20_proof_authorization
            .lock()
            .expect("proof state lock")
            .replace(proof.clone());
        assert_eq!(
            state
                .pm20_proof_authorization
                .lock()
                .expect("proof state lock")
                .take(),
            Some(proof)
        );
        assert!(state
            .pm20_proof_authorization
            .lock()
            .expect("proof state lock")
            .take()
            .is_none());

        let mut wrong_root = request.clone();
        wrong_root.candidate_root = r"D:\steam\other\Palworld".to_owned();
        assert_eq!(
            pm20_real_ue4ss_proof_authorization(&pending, &wrong_root).unwrap_err(),
            "PM20_PROOF_BINDING_MISMATCH"
        );

        let mut wrong_set = pending.clone();
        wrong_set
            .plan
            .unknown_refs
            .push(r"ue4ss\unknown.dll".to_owned());
        assert_eq!(
            pm20_real_ue4ss_proof_authorization(&wrong_set, &request).unwrap_err(),
            "PM20_PROOF_PLAN_NOT_EXACT"
        );
    }

    #[test]
    fn pm20_proof_handoff_preserves_invalid_requests_and_consumes_valid_execute() {
        let pending = pm20_test_pending();
        let authorization_request = AuthorizePm20RealUe4ssApplyRequest {
            authorization: PM20_REAL_UE4SS_APPLY_AUTHORIZATION.to_owned(),
            candidate_root: PM20_REAL_UE4SS_APPLY_ROOT.to_owned(),
            operation_id: pending.operation_id.clone(),
            approval_digest: pending.approval_digest.clone(),
        };
        let proof = pm20_real_ue4ss_proof_authorization(&pending, &authorization_request)
            .expect("exact PM-20 proof authorization");

        assert!(real_ue4ss_apply_is_authorized(&pending, Some(&proof)));
        assert!(!real_ue4ss_apply_is_authorized(&pending, None));
        let mut stale_pending = pending.clone();
        stale_pending.operation_id = "stale-operation".to_owned();
        assert!(!real_ue4ss_apply_is_authorized(&stale_pending, Some(&proof)));

        let mut stored = Some(proof);
        let mismatched_request = ExecuteUe4ssUpdateRequest {
            operation_id: "wrong-operation".to_owned(),
            approved: true,
            approval_digest: pending.approval_digest.clone(),
        };
        assert_eq!(
            take_pm20_proof_for_execute(&mut stored, &pending, &mismatched_request)
                .unwrap_err(),
            "APPROVAL_BINDING_MISMATCH"
        );
        assert!(stored.is_some(), "binding failure must not consume proof");

        let mismatched_digest_request = ExecuteUe4ssUpdateRequest {
            operation_id: pending.operation_id.clone(),
            approved: true,
            approval_digest: "wrong-digest".to_owned(),
        };
        assert_eq!(
            take_pm20_proof_for_execute(&mut stored, &pending, &mismatched_digest_request)
                .unwrap_err(),
            "APPROVAL_BINDING_MISMATCH"
        );
        assert!(stored.is_some(), "digest failure must not consume proof");

        let not_approved_request = ExecuteUe4ssUpdateRequest {
            operation_id: pending.operation_id.clone(),
            approved: false,
            approval_digest: pending.approval_digest.clone(),
        };
        assert_eq!(
            take_pm20_proof_for_execute(&mut stored, &pending, &not_approved_request)
                .unwrap_err(),
            "APPROVAL_REQUIRED"
        );
        assert!(stored.is_some(), "approval failure must not consume proof");

        let valid_request = ExecuteUe4ssUpdateRequest {
            operation_id: pending.operation_id.clone(),
            approved: true,
            approval_digest: pending.approval_digest.clone(),
        };
        assert!(take_pm20_proof_for_execute(&mut stored, &pending, &valid_request).unwrap());
        assert!(stored.is_none(), "valid execute consumes proof exactly once");
    }

    #[test]
    fn pm20_proof_consumption_distinguishes_none_and_mismatch() {
        let pending = pm20_test_pending();
        let authorization_request = AuthorizePm20RealUe4ssApplyRequest {
            authorization: PM20_REAL_UE4SS_APPLY_AUTHORIZATION.to_owned(),
            candidate_root: PM20_REAL_UE4SS_APPLY_ROOT.to_owned(),
            operation_id: pending.operation_id.clone(),
            approval_digest: pending.approval_digest.clone(),
        };
        let proof = pm20_real_ue4ss_proof_authorization(&pending, &authorization_request)
            .expect("exact PM-20 proof authorization");
        let execute_request = ExecuteUe4ssUpdateRequest {
            operation_id: pending.operation_id.clone(),
            approved: true,
            approval_digest: pending.approval_digest.clone(),
        };

        let mut no_proof = None;
        assert!(!take_pm20_proof_for_execute(
            &mut no_proof,
            &pending,
            &execute_request
        )
        .expect("missing proof is a blocked authorization result"));
        assert!(no_proof.is_none(), "missing proof must remain absent");

        let mut exact = Some(proof.clone());
        assert!(take_pm20_proof_for_execute(
            &mut exact,
            &pending,
            &execute_request
        )
        .expect("exact proof authorizes execute"));
        assert!(exact.is_none(), "exact proof is single-use");
        assert!(!take_pm20_proof_for_execute(
            &mut exact,
            &pending,
            &execute_request
        )
        .expect("a consumed proof becomes unauthorized"));

        let mut wrong_root = pending.clone();
        wrong_root.root_ref = r"D:\steam\other\Palworld".to_owned();
        let mut stored = Some(proof.clone());
        assert_eq!(
            take_pm20_proof_for_execute(&mut stored, &wrong_root, &execute_request)
                .unwrap_err(),
            "PM20_PROOF_AUTHORIZATION_MISMATCH"
        );
        assert!(stored.is_some(), "root mismatch must preserve proof");

        let mut wrong_operation = pending.clone();
        wrong_operation.operation_id = "pm20-proof-other-operation".to_owned();
        let wrong_operation_request = ExecuteUe4ssUpdateRequest {
            operation_id: wrong_operation.operation_id.clone(),
            approved: true,
            approval_digest: wrong_operation.approval_digest.clone(),
        };
        let mut stored = Some(proof.clone());
        assert_eq!(
            take_pm20_proof_for_execute(
                &mut stored,
                &wrong_operation,
                &wrong_operation_request
            )
            .unwrap_err(),
            "PM20_PROOF_AUTHORIZATION_MISMATCH"
        );
        assert!(stored.is_some(), "operation mismatch must preserve proof");

        let mut wrong_digest = pending.clone();
        wrong_digest.approval_digest = "pm20-proof-other-approval".to_owned();
        let wrong_digest_request = ExecuteUe4ssUpdateRequest {
            operation_id: wrong_digest.operation_id.clone(),
            approved: true,
            approval_digest: wrong_digest.approval_digest.clone(),
        };
        let mut stored = Some(proof.clone());
        assert_eq!(
            take_pm20_proof_for_execute(&mut stored, &wrong_digest, &wrong_digest_request)
                .unwrap_err(),
            "PM20_PROOF_AUTHORIZATION_MISMATCH"
        );
        assert!(stored.is_some(), "digest mismatch must preserve proof");

        let mut wrong_archive = pending.clone();
        wrong_archive.plan.target_ue4ss.archive_sha256 = Some("0".repeat(64));
        let mut stored = Some(proof.clone());
        assert_eq!(
            take_pm20_proof_for_execute(&mut stored, &wrong_archive, &execute_request)
                .unwrap_err(),
            "PM20_PROOF_AUTHORIZATION_MISMATCH"
        );
        assert!(stored.is_some(), "archive mismatch must preserve proof");

        let mut wrong_mutation = pending.clone();
        wrong_mutation.plan.operations[0].relative_path = "different.dll".to_owned();
        let mut stored = Some(proof.clone());
        assert_eq!(
            take_pm20_proof_for_execute(&mut stored, &wrong_mutation, &execute_request)
                .unwrap_err(),
            "PM20_PROOF_AUTHORIZATION_MISMATCH"
        );
        assert!(stored.is_some(), "mutation mismatch must preserve proof");

        let mut wrong_backup = pending.clone();
        wrong_backup
            .plan
            .backup_candidate_refs
            .push("different-backup.dll".to_owned());
        let mut stored = Some(proof);
        assert_eq!(
            take_pm20_proof_for_execute(&mut stored, &wrong_backup, &execute_request)
                .unwrap_err(),
            "PM20_PROOF_AUTHORIZATION_MISMATCH"
        );
        assert!(stored.is_some(), "backup mismatch must preserve proof");
    }

    #[test]
    fn pm20_real_apply_proof_accepts_only_exact_pretransition_assessment() {
        let pending = pm20_test_pending();
        let request = AuthorizePm20RealUe4ssApplyRequest {
            authorization: PM20_REAL_UE4SS_APPLY_AUTHORIZATION.to_owned(),
            candidate_root: PM20_REAL_UE4SS_APPLY_ROOT.to_owned(),
            operation_id: pending.operation_id.clone(),
            approval_digest: pending.approval_digest.clone(),
        };

        let mut pretransition = pending.clone();
        pretransition.plan.bounded_pretransition = true;
        pretransition.plan.fresh_assessment.installed = prerequisite::InstalledVersionEvidence {
            state: "DETECTED_VERSION_UNKNOWN".to_owned(),
            version: None,
            evidence: vec!["bounded pre-transition evidence".to_owned()],
        };
        pretransition.plan.fresh_assessment.target_status = "UNKNOWN".to_owned();
        pretransition.plan.fresh_assessment.assessment = "UNKNOWN".to_owned();
        pretransition.plan.fresh_assessment.blockers = vec![
            "INSTALLED_UE4SS_VERSION_UNKNOWN".to_owned(),
            "UE4SS_TARGET_COMPARISON_UNKNOWN".to_owned(),
        ];
        assert!(
            pm20_real_ue4ss_proof_authorization(&pretransition, &request).is_ok(),
            "exact bounded pre-transition assessment must be proof-eligible"
        );

        let mut unbounded = pretransition.clone();
        unbounded.plan.bounded_pretransition = false;
        assert_eq!(
            pm20_real_ue4ss_proof_authorization(&unbounded, &request).unwrap_err(),
            "PM20_PROOF_PLAN_NOT_EXACT"
        );

        let mut extra_blocker = pretransition.clone();
        extra_blocker
            .plan
            .fresh_assessment
            .blockers
            .push("UNKNOWN_UE4SS_CONTENT".to_owned());
        assert_eq!(
            pm20_real_ue4ss_proof_authorization(&extra_blocker, &request).unwrap_err(),
            "PM20_PROOF_PLAN_NOT_EXACT"
        );

        let mut unknown_file = pretransition;
        unknown_file
            .plan
            .fresh_assessment
            .files
            .push(ue4ss_management::Ue4ssFileClassification {
                relative_path: r"ue4ss\external.dll".to_owned(),
                classification: "unknown/external content".to_owned(),
                package_member: None,
                evidence: "untrusted".to_owned(),
            });
        assert_eq!(
            pm20_real_ue4ss_proof_authorization(&unknown_file, &request).unwrap_err(),
            "PM20_PROOF_PLAN_NOT_EXACT"
        );
    }
}

mod ue4ss_transaction;
