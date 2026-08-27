mod inventory;

#[cfg(windows)]
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::collections::HashSet;
use std::fs;
#[cfg(windows)]
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::{Command, Stdio};
#[cfg(windows)]
use std::thread;
#[cfg(windows)]
use std::time::{Duration, Instant};

pub const MVP1_FIXTURE_LOCATOR: &str = "repo://fixtures/mvp1-steam-client";
const SCAN_RESULT_VERSION: &str = "mvp3.scan-result.v1";
const DEFAULT_MAX_OBSERVATIONS: usize = 128;
const MAX_DIRECTORY_ENTRIES_PER_AREA: usize = 64;
const MAX_HELPER_OUTPUT_BYTES: usize = 1024 * 1024;
#[cfg(windows)]
const HELPER_TIMEOUT: Duration = Duration::from_secs(15);
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ScanRequest {
    pub candidate_root: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub version: &'static str,
    pub target: &'static str,
    pub complete: bool,
    pub observations: Vec<Observation>,
    pub diagnostics: Vec<String>,
    pub limits: ScanLimits,
    pub inventory: inventory::InventoryResult,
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

#[cfg(windows)]
fn detect_inventory_with_failures(
    observations: &[Observation],
    failures: &[NativeAreaFailure],
) -> inventory::InventoryResult {
    let bounded = bounded_observations(observations);
    let mut detectors = vec![
        inventory::detect_manual_paks(&bounded),
        inventory::detect_logic_mods(&bounded),
        inventory::detect_ue4ss(&bounded),
        inventory::detect_lua(&bounded),
        inventory::detect_palschema(&bounded),
        inventory::detect_workshop(&bounded),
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

#[cfg(windows)]
struct NoDuplicateJsonKeys;

#[cfg(windows)]
impl<'de> Deserialize<'de> for NoDuplicateJsonKeys {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(NoDuplicateJsonKeysVisitor)
    }
}

#[cfg(windows)]
struct NoDuplicateJsonKeysVisitor;

#[cfg(windows)]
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
        message: format!("native helper rejected the selected root ({code})"),
    }
}

#[cfg(windows)]
fn scan_real_root(candidate_root: &str) -> Result<ScanResult, ScanError> {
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
    let helper = if dev_helper.exists() {
        dev_helper
    } else {
        colocated_helper
    };
    let request = NativeRequest {
        protocol_version: 1,
        request_id: "palguard-mvp3-scan",
        operation: "observe-palworld-root",
        candidate_root,
    };
    let input = serde_json::to_vec(&request).map_err(|error| ScanError {
        code: "NATIVE_OBSERVATION_FAILED",
        message: format!("cannot encode bounded helper request: {error}"),
    })?;
    let mut child = Command::new(&helper)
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
        if response.protocol_version != 1
            || response.request_id != "palguard-mvp3-scan"
            || response.operation != "observe-palworld-root"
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
    let response: NativeRootResponse =
        serde_json::from_slice(&response_bytes).map_err(|error| ScanError {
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
    let observations_returned = observations.len();
    let inventory =
        detect_inventory_with_failures(&observations, &response.initial_entries.area_failures);
    let complete = inventory.complete;
    let diagnostics = inventory.diagnostics.clone();
    Ok(ScanResult {
        version: SCAN_RESULT_VERSION,
        target: "steam-client",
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

#[cfg(not(windows))]
fn scan_real_root(_candidate_root: &str) -> Result<ScanResult, ScanError> {
    Err(ScanError {
        code: "UNSUPPORTED_HOST",
        message: "real Palworld roots require the supported Windows host tuple".into(),
    })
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
    let path_ok = valid_path_evidence(&response.path_evidence, candidate_root);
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
fn valid_path_evidence(value: &serde_json::Value, candidate_root: &str) -> bool {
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
        || components != final_components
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
        if component.is_empty()
            || component.len() > 255
            || !component.is_ascii()
            || component.contains(['\\', '/', '"', ':'])
            || component.bytes().any(|byte| byte < 0x20)
        {
            return false;
        }
        names.push(component);
    }
    format!("{drive}\\{}", names.join("\\")) == candidate_root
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

#[tauri::command(rename = "scan_steam_client")]
fn scan_steam_client_command(request: ScanRequest) -> Result<ScanResult, String> {
    scan_steam_client(request)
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
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![scan_steam_client_command])
        .run(tauri::generate_context!())
        .expect("error while running PalGuard Tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::time::{SystemTime, UNIX_EPOCH};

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
    }

    #[cfg(windows)]
    #[test]
    fn real_root_helper_round_trip_is_bounded_and_strict() {
        let root = temporary_fixture();
        File::create(root.join("Pal/Content/Paks/actual.pak")).expect("pak");
        File::create(root.join("Pal/Binaries/Win64/loader.dll")).expect("dll");
        let result =
            scan_real_root(root.to_str().expect("ASCII test root")).expect("real-root scan");
        assert!(result.complete);
        assert_eq!(result.observations.len(), 2);
        assert!(result
            .observations
            .iter()
            .any(|item| item.relative_path.ends_with("actual.pak")));
        fs::remove_dir_all(root).expect("remove temporary fixture");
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
        let inventory = detect_inventory_with_failures(
            &observations,
            &[NativeAreaFailure {
                detector: "ue4ss".into(),
                relative_path: r"Pal\Binaries\Win64\ue4ss".into(),
                code: "NATIVE_API_FAILURE".into(),
            }],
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
}
