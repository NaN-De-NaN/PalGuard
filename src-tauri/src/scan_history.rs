//! Scan History / Known-good Snapshot / Post-Game-Update comparison.
//!
//! One snapshot model backs all three features. A snapshot is a bounded,
//! PalGuard-owned summary of one complete backend scan. It stores no absolute
//! path (the target lineage is a digest), no file content, and no authority
//! token. It is not a backup, not rollback authority, and not ownership
//! evidence; it is only a baseline for read-only differences. Nothing here
//! writes to the Palworld target, and history is never pruned automatically.

use crate::app_metadata;
use crate::{scan_steam_client, ScanRequest, ScanResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use tauri::{AppHandle, Runtime};

const SNAPSHOT_DIRECTORY: &str = "scan-snapshots-v1";
const RECORD_VERSION: &str = "palguard-scan-snapshot-v1";
const TARGET_KIND: &str = "steam-client";
const MAX_SNAPSHOT_ITEMS: usize = 384;
const MAX_SNAPSHOT_RELATIONS: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct SnapshotItem {
    id: String,
    technology: String,
    validation_state: String,
    diagnostics: Vec<String>,
    fingerprint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct SnapshotRelation {
    id: String,
    relation: String,
    status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct SnapshotRecord {
    version: String,
    snapshot_id: String,
    kind: String,
    target: String,
    lineage: String,
    root_identity_digest: Option<String>,
    palguard_version: String,
    scan_version: String,
    created_at_unix: u64,
    scan_complete: bool,
    diagnostics: Vec<String>,
    items: Vec<SnapshotItem>,
    relationships: Vec<SnapshotRelation>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct RecordSnapshotRequest {
    candidate_root: String,
    kind: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ListSnapshotsRequest {
    candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct CompareSnapshotRequest {
    candidate_root: String,
    /// `latest-history`, `latest-known-good`, or `snapshot`.
    baseline: String,
    #[serde(default)]
    snapshot_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnapshotSummary {
    snapshot_id: String,
    kind: String,
    palguard_version: String,
    created_at_unix: u64,
    item_count: usize,
    relationship_count: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnapshotWriteResponse {
    status: String,
    snapshot: Option<SnapshotSummary>,
    blockers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnapshotListResponse {
    status: String,
    blockers: Vec<String>,
    snapshots: Vec<SnapshotSummary>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemDifference {
    item_ref: String,
    technology: String,
    /// `ADDED`, `REMOVED`, `CHANGED`, `UNCHANGED`.
    change: &'static str,
    before_state: Option<String>,
    after_state: Option<String>,
    loader_or_prerequisite: bool,
    newly_ambiguous: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RelationshipDifference {
    relationship_ref: String,
    relation: String,
    change: &'static str,
    before_status: Option<String>,
    after_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnapshotComparison {
    /// `COMPARED`, `CURRENT_SCAN_INCOMPLETE`, `NO_BASELINE`, `BLOCKED`.
    status: String,
    blockers: Vec<String>,
    baseline: Option<SnapshotSummary>,
    current_complete: bool,
    root_identity_changed: bool,
    palguard_version_changed: bool,
    items: Vec<ItemDifference>,
    relationships: Vec<RelationshipDifference>,
    added: usize,
    removed: usize,
    changed: usize,
    unchanged: usize,
    /// Differences never establish a cause (e.g. a Palworld update).
    cause_determined: bool,
}

pub(crate) fn lineage(candidate_root: &str) -> String {
    let normalized = candidate_root
        .trim_end_matches(['\\', '/'])
        .replace('/', "\\")
        .to_ascii_lowercase();
    app_metadata::sha256_hex(format!("{TARGET_KIND}|{normalized}").as_bytes())[..32].to_owned()
}

fn bounded(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

/// Build a record from a backend scan. Incomplete scans are refused so they
/// cannot be presented as successful history or as a Known-good state.
pub(crate) fn snapshot_from_scan(
    scan: &ScanResult,
    candidate_root: &str,
    kind: &str,
    created_at_unix: u64,
) -> Result<SnapshotRecord, String> {
    if !matches!(kind, "history" | "known-good") {
        return Err("SNAPSHOT_KIND_INVALID".into());
    }
    if !scan.complete || !scan.inventory.complete {
        return Err("SCAN_INCOMPLETE".into());
    }
    if scan.inventory.items.len() > MAX_SNAPSHOT_ITEMS
        || scan.inventory.relationships.len() > MAX_SNAPSHOT_RELATIONS
    {
        return Err("SNAPSHOT_TOO_LARGE".into());
    }
    // Records must never persist an absolute path or a credential/authority
    // shaped value. The support pack's broader word list is deliberately not
    // applied: ordinary MOD names such as "SecretBase" stay recordable.
    let unsafe_text = |text: &str| {
        crate::support_pack::absolute_path_pattern(text).is_some()
            || crate::support_pack::credential_shape_pattern(text).is_some()
    };
    if scan
        .inventory
        .items
        .iter()
        .any(|item| unsafe_text(&item.id) || unsafe_text(&item.relative_path))
        || scan
            .inventory
            .relationships
            .iter()
            .any(|relationship| unsafe_text(&relationship.id))
    {
        return Err("SNAPSHOT_UNSAFE_CONTENT".into());
    }
    let sizes = scan
        .observations
        .iter()
        .map(|observation| {
            (
                observation.relative_path.to_ascii_lowercase(),
                observation.byte_size,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut items = scan
        .inventory
        .items
        .iter()
        .map(|item| {
            let mut diagnostics = item
                .diagnostics
                .iter()
                .map(|value| bounded(value, 96))
                .collect::<Vec<_>>();
            diagnostics.sort();
            diagnostics.dedup();
            diagnostics.truncate(16);
            let size = sizes.get(&item.relative_path.to_ascii_lowercase());
            let fingerprint = app_metadata::sha256_hex(
                serde_json::json!([
                    item.kind,
                    item.validation_state,
                    item.evidence_summary,
                    diagnostics,
                    size
                ])
                .to_string()
                .as_bytes(),
            )[..24]
                .to_owned();
            SnapshotItem {
                id: bounded(&item.id, 320),
                technology: bounded(&item.technology_candidate, 32),
                validation_state: bounded(&item.validation_state, 32),
                diagnostics,
                fingerprint,
            }
        })
        .collect::<Vec<_>>();
    items.sort_by(|left, right| left.id.cmp(&right.id));
    let mut relationships = scan
        .inventory
        .relationships
        .iter()
        .map(|relationship| SnapshotRelation {
            id: bounded(&relationship.id, 400),
            relation: bounded(&relationship.relation, 40),
            status: bounded(&relationship.status, 32),
        })
        .collect::<Vec<_>>();
    relationships.sort_by(|left, right| left.id.cmp(&right.id));
    let mut diagnostics = scan
        .diagnostics
        .iter()
        .map(|value| bounded(value, 96))
        .collect::<Vec<_>>();
    diagnostics.truncate(32);
    let lineage = lineage(candidate_root);
    let root_identity_digest = scan
        .root_identity
        .as_deref()
        .map(|identity| app_metadata::sha256_hex(identity.as_bytes())[..24].to_owned());
    let mut record = SnapshotRecord {
        version: RECORD_VERSION.into(),
        snapshot_id: String::new(),
        kind: kind.into(),
        target: TARGET_KIND.into(),
        lineage,
        root_identity_digest,
        palguard_version: env!("CARGO_PKG_VERSION").into(),
        scan_version: scan.version.into(),
        created_at_unix,
        scan_complete: true,
        diagnostics,
        items,
        relationships,
    };
    record.snapshot_id = snapshot_id(&record);
    Ok(record)
}

fn snapshot_id(record: &SnapshotRecord) -> String {
    let mut canonical = record.clone();
    canonical.snapshot_id = String::new();
    let digest = app_metadata::sha256_hex(
        serde_json::to_string(&canonical)
            .unwrap_or_default()
            .as_bytes(),
    );
    let prefix = if record.kind == "known-good" { "kg" } else { "h" };
    format!("snap-{prefix}-{}-{}", record.created_at_unix, &digest[..16])
}

fn summary(record: &SnapshotRecord) -> SnapshotSummary {
    SnapshotSummary {
        snapshot_id: record.snapshot_id.clone(),
        kind: record.kind.clone(),
        palguard_version: record.palguard_version.clone(),
        created_at_unix: record.created_at_unix,
        item_count: record.items.len(),
        relationship_count: record.relationships.len(),
    }
}

fn valid_record(record: &SnapshotRecord, file_id: &str) -> bool {
    record.version == RECORD_VERSION
        && record.snapshot_id == file_id
        && matches!(record.kind.as_str(), "history" | "known-good")
        && record.target == TARGET_KIND
        && record.scan_complete
        && record.lineage.len() == 32
        && record.lineage.bytes().all(|byte| byte.is_ascii_hexdigit())
        && record.items.len() <= MAX_SNAPSHOT_ITEMS
        && record.relationships.len() <= MAX_SNAPSHOT_RELATIONS
        && snapshot_id(record) == file_id
}

/// Every record is validated; one corrupt record blocks the whole namespace.
pub(crate) fn read_snapshots(directory: Option<&Path>) -> Result<Vec<SnapshotRecord>, String> {
    let Some(directory) = directory else {
        return Ok(Vec::new());
    };
    let mut records = Vec::new();
    for name in app_metadata::list_records(directory)? {
        let id = name
            .strip_suffix(".json")
            .ok_or_else(|| "SNAPSHOT_RECORD_CORRUPT".to_string())?;
        let bytes = app_metadata::read_record(&directory.join(&name))?;
        let record: SnapshotRecord =
            serde_json::from_slice(&bytes).map_err(|_| "SNAPSHOT_RECORD_CORRUPT".to_string())?;
        if !valid_record(&record, id) {
            return Err("SNAPSHOT_RECORD_CORRUPT".into());
        }
        records.push(record);
    }
    records.sort_by(|left, right| {
        right
            .created_at_unix
            .cmp(&left.created_at_unix)
            .then_with(|| right.snapshot_id.cmp(&left.snapshot_id))
    });
    Ok(records)
}

pub(crate) fn write_snapshot(directory: &Path, record: &SnapshotRecord) -> Result<(), String> {
    let existing = read_snapshots(Some(directory))?;
    if existing.len() + 1 >= app_metadata::MAX_RECORDS {
        // No automatic pruning: the user is told the history is full.
        return Err("SNAPSHOT_HISTORY_FULL".into());
    }
    let bytes = serde_json::to_vec(record).map_err(|_| "METADATA_RECORD_INVALID".to_string())?;
    if bytes.len() as u64 > app_metadata::MAX_RECORD_BYTES {
        return Err("SNAPSHOT_TOO_LARGE".into());
    }
    app_metadata::write_new_record(directory, &format!("{}.json", record.snapshot_id), &bytes)
}

fn newly_ambiguous(item: &SnapshotItem) -> bool {
    item.technology == "unknown"
        || matches!(
            item.validation_state.as_str(),
            "ambiguous" | "unknown" | "malformed" | "unsupported"
        )
        || item
            .diagnostics
            .iter()
            .any(|code| code.contains("AMBIGUOUS") || code.contains("UNKNOWN"))
}

fn loader_or_prerequisite(technology: &str) -> bool {
    matches!(technology, "ue4ss" | "palschema" | "palSchema")
}

/// Pure difference. It reports observations only and never a cause.
pub(crate) fn compare(
    baseline: &SnapshotRecord,
    current: &SnapshotRecord,
    current_complete: bool,
) -> SnapshotComparison {
    let before = baseline
        .items
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    let after = current
        .items
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    let keys = before
        .keys()
        .chain(after.keys())
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    let mut items = Vec::new();
    for key in keys {
        let (left, right) = (before.get(key), after.get(key));
        let change = match (left, right) {
            (None, Some(_)) => "ADDED",
            (Some(_), None) => "REMOVED",
            (Some(l), Some(r)) if l.fingerprint == r.fingerprint => "UNCHANGED",
            _ => "CHANGED",
        };
        let technology = right.or(left).map(|item| item.technology.clone()).unwrap_or_default();
        items.push(ItemDifference {
            item_ref: key.to_owned(),
            loader_or_prerequisite: loader_or_prerequisite(&technology),
            technology,
            change,
            before_state: left.map(|item| item.validation_state.clone()),
            after_state: right.map(|item| item.validation_state.clone()),
            newly_ambiguous: right.is_some_and(|r| newly_ambiguous(r))
                && !left.is_some_and(|l| newly_ambiguous(l)),
        });
    }
    let rel_before = baseline
        .relationships
        .iter()
        .map(|relation| (relation.id.as_str(), relation))
        .collect::<BTreeMap<_, _>>();
    let rel_after = current
        .relationships
        .iter()
        .map(|relation| (relation.id.as_str(), relation))
        .collect::<BTreeMap<_, _>>();
    let rel_keys = rel_before
        .keys()
        .chain(rel_after.keys())
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    let relationships = rel_keys
        .into_iter()
        .map(|key| {
            let (left, right) = (rel_before.get(key), rel_after.get(key));
            RelationshipDifference {
                relationship_ref: key.to_owned(),
                relation: right.or(left).map(|r| r.relation.clone()).unwrap_or_default(),
                change: match (left, right) {
                    (None, Some(_)) => "ADDED",
                    (Some(_), None) => "REMOVED",
                    (Some(l), Some(r)) if l.status == r.status => "UNCHANGED",
                    _ => "CHANGED",
                },
                before_status: left.map(|r| r.status.clone()),
                after_status: right.map(|r| r.status.clone()),
            }
        })
        .collect::<Vec<_>>();
    let count = |change: &str| items.iter().filter(|item| item.change == change).count();
    SnapshotComparison {
        status: if current_complete {
            "COMPARED"
        } else {
            "CURRENT_SCAN_INCOMPLETE"
        }
        .into(),
        blockers: if current_complete {
            Vec::new()
        } else {
            vec!["SCAN_INCOMPLETE".into()]
        },
        baseline: Some(summary(baseline)),
        current_complete,
        root_identity_changed: baseline.root_identity_digest.is_some()
            && current.root_identity_digest.is_some()
            && baseline.root_identity_digest != current.root_identity_digest,
        palguard_version_changed: baseline.palguard_version != current.palguard_version,
        added: count("ADDED"),
        removed: count("REMOVED"),
        changed: count("CHANGED"),
        unchanged: count("UNCHANGED"),
        items,
        relationships,
        cause_determined: false,
    }
}

fn no_comparison(status: &str, blockers: Vec<String>) -> SnapshotComparison {
    SnapshotComparison {
        status: status.into(),
        blockers,
        baseline: None,
        current_complete: false,
        root_identity_changed: false,
        palguard_version_changed: false,
        items: Vec::new(),
        relationships: Vec::new(),
        added: 0,
        removed: 0,
        changed: 0,
        unchanged: 0,
        cause_determined: false,
    }
}

fn select_baseline<'a>(
    records: &'a [SnapshotRecord],
    lineage: &str,
    request: &CompareSnapshotRequest,
) -> Result<Option<&'a SnapshotRecord>, String> {
    let same = |record: &&SnapshotRecord| record.lineage == lineage;
    Ok(match request.baseline.as_str() {
        "latest-history" => records.iter().filter(same).find(|r| r.kind == "history"),
        "latest-known-good" => records.iter().filter(same).find(|r| r.kind == "known-good"),
        "snapshot" => {
            let id = request
                .snapshot_id
                .as_deref()
                .ok_or_else(|| "SNAPSHOT_ID_REQUIRED".to_string())?;
            let found = records.iter().find(|record| record.snapshot_id == id);
            match found {
                Some(record) if record.lineage != lineage => {
                    return Err("SNAPSHOT_TARGET_MISMATCH".into())
                }
                other => other,
            }
        }
        _ => return Err("BASELINE_INVALID".into()),
    })
}

#[tauri::command(rename = "record_scan_snapshot")]
pub(crate) fn record_scan_snapshot_command<R: Runtime>(
    app: AppHandle<R>,
    request: RecordSnapshotRequest,
) -> Result<SnapshotWriteResponse, String> {
    let blocked = |code: String| SnapshotWriteResponse {
        status: "NOT_RECORDED".into(),
        snapshot: None,
        blockers: vec![code],
    };
    // Always a fresh backend scan: the renderer cannot supply scan content.
    let scan = scan_steam_client(ScanRequest {
        candidate_root: request.candidate_root.clone(),
    })?;
    let record = match snapshot_from_scan(
        &scan,
        &request.candidate_root,
        &request.kind,
        app_metadata::unix_now(),
    ) {
        Ok(record) => record,
        Err(code) => return Ok(blocked(code)),
    };
    let directory = match app_metadata::metadata_subdirectory(&app, SNAPSHOT_DIRECTORY, true) {
        Ok(Some(directory)) => directory,
        Ok(None) => return Ok(blocked("METADATA_STATE_UNSAFE".into())),
        Err(code) => return Ok(blocked(code)),
    };
    Ok(match write_snapshot(&directory, &record) {
        Ok(()) => SnapshotWriteResponse {
            status: "RECORDED".into(),
            snapshot: Some(summary(&record)),
            blockers: Vec::new(),
        },
        Err(code) => blocked(code),
    })
}

#[tauri::command(rename = "list_scan_snapshots")]
pub(crate) fn list_scan_snapshots_command<R: Runtime>(
    app: AppHandle<R>,
    request: ListSnapshotsRequest,
) -> Result<SnapshotListResponse, String> {
    let lineage = lineage(&request.candidate_root);
    let result = app_metadata::metadata_subdirectory(&app, SNAPSHOT_DIRECTORY, false)
        .and_then(|directory| read_snapshots(directory.as_deref()));
    Ok(match result {
        Ok(records) => SnapshotListResponse {
            status: "OK".into(),
            blockers: Vec::new(),
            snapshots: records
                .iter()
                .filter(|record| record.lineage == lineage)
                .map(summary)
                .collect(),
        },
        Err(code) => SnapshotListResponse {
            status: "BLOCKED".into(),
            blockers: vec![code],
            snapshots: Vec::new(),
        },
    })
}

#[tauri::command(rename = "compare_scan_snapshot")]
pub(crate) fn compare_scan_snapshot_command<R: Runtime>(
    app: AppHandle<R>,
    request: CompareSnapshotRequest,
) -> Result<SnapshotComparison, String> {
    let lineage = lineage(&request.candidate_root);
    let records = match app_metadata::metadata_subdirectory(&app, SNAPSHOT_DIRECTORY, false)
        .and_then(|directory| read_snapshots(directory.as_deref()))
    {
        Ok(records) => records,
        Err(code) => return Ok(no_comparison("BLOCKED", vec![code])),
    };
    let baseline = match select_baseline(&records, &lineage, &request) {
        Ok(Some(baseline)) => baseline,
        Ok(None) => return Ok(no_comparison("NO_BASELINE", vec!["NO_BASELINE".into()])),
        Err(code) => return Ok(no_comparison("BLOCKED", vec![code])),
    };
    // Post-update / previous-diff checks always use a fresh backend scan.
    let scan = scan_steam_client(ScanRequest {
        candidate_root: request.candidate_root.clone(),
    })?;
    let complete = scan.complete && scan.inventory.complete;
    let current = if complete {
        snapshot_from_scan(&scan, &request.candidate_root, "history", app_metadata::unix_now())
    } else {
        // An incomplete scan is compared for display only; it is never saved.
        let mut forced = scan.clone();
        forced.complete = true;
        forced.inventory.complete = true;
        snapshot_from_scan(&forced, &request.candidate_root, "history", app_metadata::unix_now())
    };
    Ok(match current {
        Ok(current) => compare(baseline, &current, complete),
        Err(code) => no_comparison("BLOCKED", vec![code]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{InventoryItem, InventoryResult, RelationshipEvidence};
    use crate::{Observation, ScanLimits};

    fn scan(items: Vec<(&str, &str, u64)>, complete: bool) -> ScanResult {
        ScanResult {
            version: "mvp3.scan-result.v1",
            target: "steam-client",
            root_identity: Some("vol:1".into()),
            complete,
            observations: items
                .iter()
                .map(|(_, path, size)| Observation {
                    id: path.to_string(),
                    relative_path: path.to_string(),
                    kind: "file",
                    status: "observed",
                    area: "paks",
                    byte_size: *size,
                })
                .collect(),
            diagnostics: vec![],
            limits: ScanLimits {
                max_observations: 128,
                observations_returned: items.len(),
            },
            inventory: InventoryResult {
                complete,
                items: items
                    .iter()
                    .map(|(technology, path, _)| InventoryItem {
                        id: format!("{technology}:{}", path.to_ascii_lowercase()),
                        technology_candidate: technology.to_string(),
                        relative_path: path.to_string(),
                        kind: "pak".into(),
                        validation_state: "observed".into(),
                        evidence_summary: "observed".into(),
                        diagnostics: vec![],
                    })
                    .collect(),
                diagnostics: vec![],
                detectors: vec![],
                relationships: vec![RelationshipEvidence {
                    id: "requires:x".into(),
                    relation: "REQUIRES".into(),
                    source_ref: "a".into(),
                    target_ref: "b".into(),
                    status: "observed".into(),
                    evidence_summary: String::new(),
                    diagnostics: vec![],
                }],
            },
        }
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "palguard-snap-{name}-{}-{}",
            std::process::id(),
            app_metadata::unix_now()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn incomplete_scan_is_never_recorded() {
        let result = snapshot_from_scan(&scan(vec![], false), "C:\\Palworld", "history", 1);
        assert_eq!(result.unwrap_err(), "SCAN_INCOMPLETE");
        let result = snapshot_from_scan(&scan(vec![], false), "C:\\Palworld", "known-good", 1);
        assert_eq!(result.unwrap_err(), "SCAN_INCOMPLETE");
        let result = snapshot_from_scan(
            &scan(vec![("manual-pak", "C:\\Users\\x\\A.pak", 1)], true),
            "C:\\Palworld",
            "history",
            1,
        );
        assert_eq!(result.unwrap_err(), "SNAPSHOT_UNSAFE_CONTENT");
        for path in [
            "Pal\\Content\\Paks\\token: abc123.pak",
            "Pal\\Content\\Paks\\authorization: Bearer x.pak",
            "Pal\\Content\\Paks\\approvalDigest-1.pak",
            "Pal\\Content\\Paks\\API key: abc.pak",
            "/tmp/x/A.pak",
        ] {
            let result = snapshot_from_scan(
                &scan(vec![("manual-pak", path, 1)], true),
                "C:\\Palworld",
                "history",
                1,
            );
            assert_eq!(result.unwrap_err(), "SNAPSHOT_UNSAFE_CONTENT", "{path}");
        }
        // Ordinary relative MOD paths, including sensitive-sounding names, stay recordable.
        let ok = snapshot_from_scan(
            &scan(
                vec![
                    ("manual-pak", "Pal\\Content\\Paks\\SecretBase_P.pak", 1),
                    ("manual-pak", "Pal\\Content\\Paks\\TokenMod_P.pak", 1),
                    ("manual-pak", "Pal\\Content\\Paks\\PasswordDoor_P.pak", 1),
                ],
                true,
            ),
            "C:\\Palworld",
            "history",
            1,
        );
        assert!(ok.is_ok());
    }

    #[test]
    fn record_has_no_absolute_path_and_round_trips() {
        let root = "C:\\Users\\Someone\\Palworld";
        let record =
            snapshot_from_scan(&scan(vec![("manual-pak", "Pal\\A.pak", 3)], true), root, "known-good", 7)
                .unwrap();
        let text = serde_json::to_string(&record).unwrap();
        assert!(!text.to_ascii_lowercase().contains("someone"));
        assert!(!text.contains("C:\\"));
        let dir = temp("roundtrip");
        write_snapshot(&dir, &record).unwrap();
        let records = read_snapshots(Some(&dir)).unwrap();
        assert_eq!(records, vec![record.clone()]);
        assert_eq!(lineage(root), lineage("c:/users/someone/palworld/"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_record_fails_closed() {
        let dir = temp("corrupt");
        let record = snapshot_from_scan(&scan(vec![], true), "C:\\P", "history", 9).unwrap();
        let mut tampered = serde_json::to_value(&record).unwrap();
        tampered["kind"] = serde_json::json!("known-good");
        app_metadata::write_new_record(
            &dir,
            &format!("{}.json", record.snapshot_id),
            tampered.to_string().as_bytes(),
        )
        .unwrap();
        assert_eq!(read_snapshots(Some(&dir)).unwrap_err(), "SNAPSHOT_RECORD_CORRUPT");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn difference_reports_added_removed_changed_unchanged_without_cause() {
        let before = snapshot_from_scan(
            &scan(
                vec![
                    ("manual-pak", "Pal\\A.pak", 1),
                    ("manual-pak", "Pal\\B.pak", 1),
                    ("ue4ss", "Pal\\Binaries\\Win64\\ue4ss", 0),
                ],
                true,
            ),
            "C:\\P",
            "known-good",
            1,
        )
        .unwrap();
        let after = snapshot_from_scan(
            &scan(
                vec![
                    ("manual-pak", "Pal\\A.pak", 1),
                    ("unknown", "Pal\\C.bin", 1),
                    ("ue4ss", "Pal\\Binaries\\Win64\\ue4ss", 5),
                ],
                true,
            ),
            "C:\\P",
            "history",
            2,
        )
        .unwrap();
        let diff = compare(&before, &after, true);
        assert_eq!((diff.added, diff.removed, diff.changed, diff.unchanged), (1, 1, 1, 1));
        assert!(!diff.cause_determined);
        let find = |id: &str| diff.items.iter().find(|item| item.item_ref == id).unwrap();
        assert!(find("unknown:pal\\c.bin").newly_ambiguous);
        assert!(find("ue4ss:pal\\binaries\\win64\\ue4ss").loader_or_prerequisite);
        assert_eq!(find("ue4ss:pal\\binaries\\win64\\ue4ss").change, "CHANGED");
        let incomplete = compare(&before, &after, false);
        assert_eq!(incomplete.status, "CURRENT_SCAN_INCOMPLETE");
    }

    #[test]
    fn baselines_are_selected_only_within_the_same_lineage() {
        let a = snapshot_from_scan(&scan(vec![], true), "C:\\A", "known-good", 1).unwrap();
        let b = snapshot_from_scan(&scan(vec![], true), "C:\\B", "history", 2).unwrap();
        let records = vec![b.clone(), a.clone()];
        let request = |baseline: &str, id: Option<&str>| CompareSnapshotRequest {
            candidate_root: "C:\\A".into(),
            baseline: baseline.into(),
            snapshot_id: id.map(str::to_owned),
        };
        let lineage_a = lineage("C:\\A");
        assert!(select_baseline(&records, &lineage_a, &request("latest-history", None))
            .unwrap()
            .is_none());
        assert_eq!(
            select_baseline(&records, &lineage_a, &request("latest-known-good", None))
                .unwrap()
                .map(|r| r.snapshot_id.clone()),
            Some(a.snapshot_id.clone())
        );
        assert_eq!(
            select_baseline(&records, &lineage_a, &request("snapshot", Some(&b.snapshot_id)))
                .unwrap_err(),
            "SNAPSHOT_TARGET_MISMATCH"
        );
    }
}
