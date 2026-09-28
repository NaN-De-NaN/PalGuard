//! Macro Phase 4: read-only Steam Workshop package correlation.
//!
//! Scope is fixed to the same Steam library as the selected Palworld root:
//! `<library>\steamapps\workshop\content\1623730`. No drive-wide search, no
//! arbitrary library traversal, no Steam API calls, and no writes. Info.json
//! and InstallRule are untrusted data: they are summarized, never executed.
//! Correlations are evidence only; Workshop IDs never grant ownership.

use crate::inventory::InventoryResult;
use crate::{scan_steam_client, Observation, ScanRequest};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const APP_ID: &str = "1623730";
const SCOPE_LOCATOR: &str = "steamapps\\workshop\\content\\1623730";
const MAX_PACKAGES: usize = 128;
const MAX_INFO_BYTES: u64 = 64 * 1024;
const MAX_ENTRIES_PER_PACKAGE: usize = 256;
const MAX_DEPTH: usize = 3;
const MAX_RULES: usize = 16;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct WorkshopRequest {
    candidate_root: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InfoMetadata {
    pub(crate) package_name: String,
    pub(crate) mod_name: Option<String>,
    pub(crate) version: Option<String>,
    pub(crate) rule_types: Vec<String>,
    pub(crate) server_rules: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PackageFile {
    pub(crate) relative_path: String,
    pub(crate) byte_size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PackageEvidence {
    pub(crate) workshop_id: String,
    pub(crate) info: Result<InfoMetadata, String>,
    pub(crate) files: Vec<PackageFile>,
    pub(crate) listing_complete: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Correlation {
    relative_path: String,
    item_id: Option<String>,
    evidence: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkshopPackageView {
    workshop_id: String,
    status: String,
    package_name: Option<String>,
    mod_name: Option<String>,
    version: Option<String>,
    rule_types: Vec<String>,
    server_rules: usize,
    package_pak_files: usize,
    correlations: Vec<Correlation>,
    notes: Vec<String>,
    ownership: &'static str,
    page_url: String,
    management: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkshopReport {
    status: String,
    scope: &'static str,
    packages: Vec<WorkshopPackageView>,
    diagnostics: Vec<String>,
    mutation: &'static str,
    management: WorkshopManagement,
}

/// The Steamworks ISteamUGC subscribe / unsubscribe / subscribed-items calls
/// take no AppID and act for the calling process's app, which the Steam API
/// establishes only for a process launched as that app (or via a development
/// app-ID file). PalGuard is not Palworld, so it must not call them for
/// AppID 1623730; the only legitimate path is the user acting in Steam.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkshopManagement {
    mode: &'static str,
    reason: &'static str,
    subscription_state: &'static str,
    user_action: &'static str,
}

pub(crate) const MANAGEMENT: WorkshopManagement = WorkshopManagement {
    mode: "USER_MEDIATED_ONLY",
    reason: "STEAMWORKS_UGC_REQUIRES_OWNING_APP_CONTEXT",
    subscription_state: "NOT_OBSERVABLE_WITHOUT_APP_CONTEXT",
    user_action: "OPEN_OFFICIAL_ITEM_PAGE",
};

/// Official Steam Community Workshop item page for a validated item ID.
pub(crate) fn item_page_url(workshop_id: &str) -> Option<String> {
    (!workshop_id.is_empty()
        && workshop_id.len() <= 20
        && workshop_id.bytes().all(|b| b.is_ascii_digit())
        && workshop_id.bytes().any(|b| b != b'0'))
    .then(|| format!("https://steamcommunity.com/sharedfiles/filedetails/?id={workshop_id}"))
}

fn clean_text(value: &str, max: usize) -> Option<String> {
    let cleaned: String = value
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect();
    (!cleaned.trim().is_empty()).then(|| cleaned.trim().to_owned())
}

pub(crate) fn parse_info(bytes: &[u8]) -> Result<InfoMetadata, String> {
    if bytes.len() as u64 > MAX_INFO_BYTES {
        return Err("INFO_JSON_TOO_LARGE".into());
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    serde_json::from_slice::<crate::NoDuplicateJsonKeys>(bytes)
        .map_err(|_| "INFO_JSON_INVALID".to_string())?;
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "INFO_JSON_INVALID".to_string())?;
    let object = value
        .as_object()
        .ok_or_else(|| "INFO_JSON_INVALID".to_string())?;
    let package_name = object
        .get("PackageName")
        .and_then(|value| value.as_str())
        .filter(|name| {
            !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric())
        })
        .ok_or_else(|| "PACKAGE_NAME_INVALID".to_string())?
        .to_owned();
    let rules = object
        .get("InstallRule")
        .and_then(|value| value.as_array())
        .filter(|rules| !rules.is_empty() && rules.len() <= MAX_RULES)
        .ok_or_else(|| "INSTALL_RULE_INVALID".to_string())?;
    let mut rule_types = Vec::new();
    let mut server_rules = 0;
    for rule in rules {
        let rule = rule
            .as_object()
            .ok_or_else(|| "INSTALL_RULE_INVALID".to_string())?;
        let kind = rule
            .get("Type")
            .and_then(|value| value.as_str())
            .ok_or_else(|| "INSTALL_RULE_INVALID".to_string())?;
        let known = ["UE4SS", "Lua", "PalSchema", "LogicMods", "Paks"]
            .iter()
            .find(|known| known.eq_ignore_ascii_case(kind));
        rule_types.push(known.map_or("UNKNOWN", |known| *known).to_owned());
        if rule.get("IsServer").and_then(|value| value.as_bool()) == Some(true) {
            server_rules += 1;
        }
    }
    rule_types.sort();
    rule_types.dedup();
    let version = match object.get("Version") {
        Some(serde_json::Value::String(text)) => clean_text(text, 32),
        Some(serde_json::Value::Number(number)) => clean_text(&number.to_string(), 32),
        _ => None,
    };
    Ok(InfoMetadata {
        package_name,
        mod_name: object
            .get("ModName")
            .and_then(|value| value.as_str())
            .and_then(|name| clean_text(name, 128)),
        version,
        rule_types,
        server_rules,
    })
}

fn basename_key(path: &str) -> String {
    let leaf = path
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_ascii_lowercase();
    leaf.strip_suffix(".disabled")
        .map(str::to_owned)
        .unwrap_or(leaf)
}

fn is_container_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".pak") || lower.ends_with(".utoc") || lower.ends_with(".ucas")
}

/// Pure correlation over bounded evidence.
fn correlate(
    packages: &[PackageEvidence],
    inventory: &InventoryResult,
    observations: &[(String, u64)],
) -> Vec<WorkshopPackageView> {
    let mut name_counts: HashMap<String, usize> = HashMap::new();
    for package in packages {
        if let Ok(info) = &package.info {
            *name_counts
                .entry(info.package_name.to_ascii_lowercase())
                .or_default() += 1;
        }
    }
    let item_for = |path: &str| {
        inventory
            .items
            .iter()
            .find(|item| item.relative_path.eq_ignore_ascii_case(path))
            .map(|item| item.id.clone())
    };
    packages
        .iter()
        .map(|package| {
            let mut notes = Vec::new();
            if !package.listing_complete {
                notes.push("PACKAGE_LISTING_INCOMPLETE".to_owned());
            }
            let pak_files = package
                .files
                .iter()
                .filter(|file| file.relative_path.to_ascii_lowercase().ends_with(".pak"))
                .collect::<Vec<_>>();
            let base = WorkshopPackageView {
                workshop_id: package.workshop_id.clone(),
                status: String::new(),
                package_name: None,
                mod_name: None,
                version: None,
                rule_types: Vec::new(),
                server_rules: 0,
                package_pak_files: pak_files.len(),
                correlations: Vec::new(),
                notes: Vec::new(),
                ownership: "NOT_GRANTED",
                page_url: item_page_url(&package.workshop_id).unwrap_or_else(String::new),
                management: "USER_MEDIATED_ONLY",
            };
            let info = match &package.info {
                Ok(info) => info,
                Err(code) => {
                    notes.push(code.clone());
                    let status = if code == "INFO_JSON_MISSING" {
                        "NOT_A_PACKAGE"
                    } else if code == "INFO_JSON_UNREADABLE" {
                        "UNREADABLE"
                    } else {
                        "METADATA_INVALID"
                    };
                    return WorkshopPackageView {
                        status: status.into(),
                        notes,
                        ..base
                    };
                }
            };
            let mut correlations = Vec::new();
            for file in &pak_files {
                let key = basename_key(&file.relative_path);
                for (path, size) in observations {
                    if basename_key(path) == key && *size == file.byte_size {
                        correlations.push(Correlation {
                            relative_path: path.clone(),
                            item_id: item_for(path),
                            evidence: "PAK_NAME_AND_SIZE_MATCH",
                        });
                    }
                }
            }
            let package_lower = info.package_name.to_ascii_lowercase();
            if info
                .rule_types
                .iter()
                .any(|kind| kind == "Lua" || kind == "PalSchema")
            {
                let mut seen = std::collections::HashSet::new();
                for (path, _) in observations {
                    let lower = path.replace('/', "\\").to_ascii_lowercase();
                    let segments = lower.split('\\').collect::<Vec<_>>();
                    let matched = lower.starts_with("pal\\binaries\\win64\\")
                        && segments
                            .windows(2)
                            .any(|pair| pair[0] == "mods" && pair[1] == package_lower);
                    if matched {
                        let index = segments
                            .windows(2)
                            .position(|pair| pair[0] == "mods" && pair[1] == package_lower)
                            .unwrap_or(0);
                        let directory = path
                            .replace('/', "\\")
                            .split('\\')
                            .take(index + 2)
                            .collect::<Vec<_>>()
                            .join("\\");
                        if seen.insert(directory.to_ascii_lowercase()) {
                            correlations.push(Correlation {
                                item_id: None,
                                relative_path: directory,
                                evidence: "PACKAGE_NAME_DIRECTORY_MATCH",
                            });
                        }
                    }
                }
            }
            correlations.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
            correlations.dedup();
            if info.rule_types.iter().any(|kind| kind == "UNKNOWN") {
                notes.push("UNKNOWN_INSTALL_RULE_TYPE".into());
            }
            if info.rule_types.iter().any(|kind| kind == "UE4SS") {
                notes.push("UE4SS_CORE_PACKAGE".into());
            }
            let ambiguous = name_counts.get(&package_lower).copied().unwrap_or(0) > 1;
            if ambiguous {
                notes.push("DUPLICATE_PACKAGE_NAME".into());
            }
            let status = if ambiguous {
                "AMBIGUOUS_PACKAGE_NAME"
            } else if correlations.is_empty() {
                "NOT_DEPLOYED_OR_NOT_OBSERVED"
            } else {
                "CORRELATED_CANDIDATE"
            };
            WorkshopPackageView {
                status: status.into(),
                package_name: Some(info.package_name.clone()),
                mod_name: info.mod_name.clone(),
                version: info.version.clone(),
                rule_types: info.rule_types.clone(),
                server_rules: info.server_rules,
                correlations,
                notes,
                ..base
            }
        })
        .collect()
}

fn is_link_or_reparse(metadata: &fs::Metadata) -> bool {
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

/// `<library>\steamapps\common\Palworld` -> `<library>\steamapps\workshop\content\1623730`.
pub(crate) fn workshop_scope(candidate_root: &Path) -> Option<PathBuf> {
    let common = candidate_root.parent()?;
    let steamapps = common.parent()?;
    let named = |path: &Path, expected: &str| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case(expected))
    };
    (named(common, "common") && named(steamapps, "steamapps"))
        .then(|| steamapps.join("workshop").join("content").join(APP_ID))
}

fn list_package(directory: &Path) -> (Vec<PackageFile>, bool) {
    let mut files = Vec::new();
    let mut complete = true;
    let mut seen = 0usize;
    let mut pending = vec![(directory.to_path_buf(), String::new(), 0usize)];
    while let Some((path, prefix, depth)) = pending.pop() {
        // Hold (and reparse-check) this directory and its ancestors while it is
        // enumerated so it cannot be swapped for a link mid-read.
        let Ok(_held) = crate::transaction::lock_directories(&[path.as_path()]) else {
            complete = false;
            continue;
        };
        let Ok(entries) = fs::read_dir(&path) else {
            complete = false;
            continue;
        };
        for entry in entries {
            seen += 1;
            if seen > MAX_ENTRIES_PER_PACKAGE {
                return (files, false);
            }
            let Ok(entry) = entry else {
                complete = false;
                continue;
            };
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                complete = false;
                continue;
            };
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                complete = false;
                continue;
            };
            if is_link_or_reparse(&metadata) {
                // Links are never followed; the listing is marked incomplete.
                complete = false;
                continue;
            }
            let relative = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}\\{name}")
            };
            if metadata.is_dir() {
                if depth + 1 < MAX_DEPTH {
                    pending.push((entry.path(), relative, depth + 1));
                } else {
                    complete = false;
                }
            } else if metadata.is_file() && is_container_file(&name) {
                files.push(PackageFile {
                    relative_path: relative,
                    byte_size: metadata.len(),
                });
            }
        }
    }
    files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    (files, complete)
}

/// Client scope: Steam item-ID folder names only.
fn observe_packages(scope: &Path) -> Result<Option<Vec<PackageEvidence>>, String> {
    observe_package_dirs(scope, true)
}

/// Bounded read-only observation of package folders (`<folder>\Info.json`).
/// `item_id_names` restricts folders to Steam item IDs (client layout); the
/// dedicated-server `Mods\Workshop` layout allows any folder name.
pub(crate) fn observe_package_dirs(
    scope: &Path,
    item_id_names: bool,
) -> Result<Option<Vec<PackageEvidence>>, String> {
    match fs::symlink_metadata(scope) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("WORKSHOP_SCOPE_UNREADABLE".into()),
        Ok(metadata) if is_link_or_reparse(&metadata) || !metadata.is_dir() => {
            return Err("WORKSHOP_SCOPE_UNSAFE".into())
        }
        Ok(_) => {}
    }
    // Hold and reparse-check the whole ancestor chain while reading.
    let _lock = crate::transaction::lock_directories(&[scope])
        .map_err(|_| "WORKSHOP_SCOPE_UNSAFE".to_string())?;
    let mut packages = Vec::new();
    for entry in fs::read_dir(scope).map_err(|_| "WORKSHOP_SCOPE_UNREADABLE".to_string())? {
        let entry = entry.map_err(|_| "WORKSHOP_SCOPE_UNREADABLE".to_string())?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let item_id =
            !name.is_empty() && name.len() <= 32 && name.bytes().all(|b| b.is_ascii_digit());
        let safe_name = !name.is_empty() && name.len() <= 128 && !name.starts_with('.');
        if (item_id_names && !item_id) || !safe_name {
            continue;
        }
        let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if is_link_or_reparse(&metadata) || !metadata.is_dir() {
            continue;
        }
        if packages.len() >= MAX_PACKAGES {
            return Err("WORKSHOP_LIMIT_EXCEEDED".into());
        }
        // Hold the package directory while Info.json is read; a package that
        // cannot be held link-free is skipped rather than followed.
        let package_path = entry.path();
        let Ok(_package_lock) = crate::transaction::lock_directories(&[package_path.as_path()])
        else {
            continue;
        };
        let info_path = entry.path().join("Info.json");
        let info = match fs::symlink_metadata(&info_path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Err("INFO_JSON_MISSING".to_owned())
            }
            _ => crate::transaction::read_only_bounded(&info_path, MAX_INFO_BYTES)
                .map_err(|_| "INFO_JSON_UNREADABLE".to_owned())
                .and_then(|bytes| parse_info(&bytes)),
        };
        let (files, listing_complete) = list_package(&entry.path());
        packages.push(PackageEvidence {
            workshop_id: name,
            info,
            files,
            listing_complete,
        });
    }
    packages.sort_by(|a, b| a.workshop_id.cmp(&b.workshop_id));
    Ok(Some(packages))
}

fn report_for(
    candidate_root: &Path,
    inventory: &InventoryResult,
    observations: &[Observation],
) -> WorkshopReport {
    let report = |status: &str, packages, diagnostics| WorkshopReport {
        status: status.into(),
        scope: SCOPE_LOCATOR,
        packages,
        diagnostics,
        mutation: "NONE_STEAM_MANAGED_READ_ONLY",
        management: MANAGEMENT,
    };
    let Some(scope) = workshop_scope(candidate_root) else {
        return report(
            "UNSUPPORTED_LAYOUT",
            Vec::new(),
            vec!["ROOT_NOT_IN_STEAMAPPS_COMMON".into()],
        );
    };
    let observed = observations
        .iter()
        .filter(|observation| observation.status == "observed")
        .map(|observation| (observation.relative_path.clone(), observation.byte_size))
        .collect::<Vec<_>>();
    match observe_packages(&scope) {
        Ok(None) => report(
            "UNAVAILABLE",
            Vec::new(),
            vec!["WORKSHOP_SCOPE_NOT_FOUND".into()],
        ),
        Ok(Some(packages)) => {
            let mut diagnostics = Vec::new();
            if !inventory.complete {
                diagnostics.push("INVENTORY_INCOMPLETE".into());
            }
            report(
                "OBSERVED",
                correlate(&packages, inventory, &observed),
                diagnostics,
            )
        }
        Err(code) => report("FAILED", Vec::new(), vec![code]),
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct OpenItemPageRequest {
    workshop_id: String,
}

/// User-mediated action: open the official item page in the default browser so
/// the user subscribes/unsubscribes in Steam's own UI. PalGuard never performs
/// or simulates the subscription change. The URL is built in the backend from
/// a digits-only item ID; the renderer cannot supply a URL.
#[tauri::command(rename = "open_workshop_item_page")]
pub(crate) fn open_workshop_item_page_command(
    request: OpenItemPageRequest,
) -> Result<String, String> {
    let url =
        item_page_url(&request.workshop_id).ok_or_else(|| "WORKSHOP_ID_INVALID".to_string())?;
    open_url(&url)?;
    Ok(url)
}

#[cfg(windows)]
pub(crate) fn open_url(url: &str) -> Result<(), String> {
    // explorer.exe hands an https URL to the user's default browser.
    std::process::Command::new("explorer.exe")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|_| "OPEN_BROWSER_FAILED".to_string())
}

#[cfg(not(windows))]
pub(crate) fn open_url(_url: &str) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[tauri::command(rename = "correlate_workshop")]
pub(crate) fn correlate_workshop_command(
    request: WorkshopRequest,
) -> Result<WorkshopReport, String> {
    let scan = scan_steam_client(ScanRequest {
        candidate_root: request.candidate_root.clone(),
    })?;
    Ok(report_for(
        Path::new(&request.candidate_root),
        &scan.inventory,
        &scan.observations,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::InventoryItem;

    fn info(name: &str, rules: &str) -> Vec<u8> {
        format!(r#"{{"ModName":"Cool Mod","PackageName":"{name}","Version":"1.2","InstallRule":[{rules}]}}"#)
            .into_bytes()
    }

    #[test]
    fn info_json_is_bounded_untrusted_metadata() {
        let parsed = parse_info(&info(
            "CoolMod",
            r#"{"Type":"LogicMods","Targets":["./x"]},{"Type":"Lua","IsServer":true}"#,
        ))
        .unwrap();
        assert_eq!(parsed.package_name, "CoolMod");
        assert_eq!(
            parsed.rule_types,
            vec!["LogicMods".to_string(), "Lua".to_string()]
        );
        assert_eq!(parsed.server_rules, 1);
        assert_eq!(
            parse_info(br#"{"PackageName":"a","PackageName":"b","InstallRule":[{"Type":"Paks"}]}"#)
                .unwrap_err(),
            "INFO_JSON_INVALID"
        );
        assert_eq!(
            parse_info(&info("bad name", r#"{"Type":"Paks"}"#)).unwrap_err(),
            "PACKAGE_NAME_INVALID"
        );
        assert_eq!(
            parse_info(br#"{"PackageName":"A","InstallRules":[{"Type":"Paks"}]}"#).unwrap_err(),
            "INSTALL_RULE_INVALID"
        );
        assert_eq!(
            parse_info(&info("A", r#"{"Type":"Exec"}"#))
                .unwrap()
                .rule_types,
            vec!["UNKNOWN".to_string()]
        );
        assert!(parse_info(&vec![b' '; 70 * 1024]).is_err());
    }

    fn inventory() -> InventoryResult {
        InventoryResult {
            complete: true,
            items: vec![InventoryItem {
                id: "logic-mod:x".into(),
                technology_candidate: "logic-mod".into(),
                relative_path: "Pal\\Content\\Paks\\LogicMods\\Cool.pak".into(),
                kind: "pak".into(),
                validation_state: "observed".into(),
                evidence_summary: "x".into(),
                diagnostics: vec![],
            }],
            diagnostics: vec![],
            detectors: vec![],
            relationships: vec![],
        }
    }

    fn package(id: &str, name: &str, rules: &str, files: Vec<(&str, u64)>) -> PackageEvidence {
        PackageEvidence {
            workshop_id: id.into(),
            info: parse_info(&info(name, rules)),
            files: files
                .into_iter()
                .map(|(path, size)| PackageFile {
                    relative_path: path.into(),
                    byte_size: size,
                })
                .collect(),
            listing_complete: true,
        }
    }

    #[test]
    fn correlation_is_candidate_evidence_and_duplicates_are_ambiguous() {
        let observations = vec![
            ("Pal\\Content\\Paks\\LogicMods\\Cool.pak".to_owned(), 10u64),
            (
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\LuaThing\\Scripts\\main.lua".to_owned(),
                5u64,
            ),
        ];
        let views = correlate(
            &[
                package(
                    "1",
                    "CoolMod",
                    r#"{"Type":"LogicMods"}"#,
                    vec![("LogicMods\\Cool.pak", 10)],
                ),
                package("2", "Other", r#"{"Type":"Paks"}"#, vec![("Cool.pak", 11)]),
                package("3", "LuaThing", r#"{"Type":"Lua"}"#, vec![]),
                package("4", "Dup", r#"{"Type":"Paks"}"#, vec![]),
                package("5", "dup", r#"{"Type":"Paks"}"#, vec![]),
                PackageEvidence {
                    workshop_id: "6".into(),
                    info: Err("INFO_JSON_MISSING".into()),
                    files: vec![],
                    listing_complete: true,
                },
            ],
            &inventory(),
            &observations,
        );
        assert_eq!(views[0].status, "CORRELATED_CANDIDATE");
        assert_eq!(
            views[0].correlations[0].item_id.as_deref(),
            Some("logic-mod:x")
        );
        assert_eq!(
            views[1].status, "NOT_DEPLOYED_OR_NOT_OBSERVED",
            "size mismatch is not a match"
        );
        assert_eq!(views[2].status, "CORRELATED_CANDIDATE");
        assert_eq!(
            views[2].correlations[0].relative_path,
            "Pal\\Binaries\\Win64\\ue4ss\\Mods\\LuaThing"
        );
        assert_eq!(views[3].status, "AMBIGUOUS_PACKAGE_NAME");
        assert_eq!(views[4].status, "AMBIGUOUS_PACKAGE_NAME");
        assert_eq!(views[5].status, "NOT_A_PACKAGE");
        assert!(views.iter().all(|view| view.ownership == "NOT_GRANTED"));
        assert!(views
            .iter()
            .all(|view| view.management == "USER_MEDIATED_ONLY"));
        assert_eq!(
            views[0].page_url,
            "https://steamcommunity.com/sharedfiles/filedetails/?id=1"
        );
    }

    #[test]
    fn management_is_user_mediated_and_urls_are_backend_built() {
        assert_eq!(MANAGEMENT.mode, "USER_MEDIATED_ONLY");
        assert_eq!(
            item_page_url("2345678901").as_deref(),
            Some("https://steamcommunity.com/sharedfiles/filedetails/?id=2345678901")
        );
        for bad in [
            "",
            "0",
            "12a",
            "1/../x",
            "https://evil",
            "123456789012345678901",
        ] {
            assert!(item_page_url(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn scope_is_fixed_to_same_library_and_links_are_not_followed() {
        assert!(workshop_scope(Path::new("/games/Palworld")).is_none());
        let base = std::env::temp_dir().join(format!(
            "palguard-workshop-{}-{}",
            std::process::id(),
            crate::app_metadata::unix_now()
        ));
        let root = base.join("steamapps").join("common").join("Palworld");
        fs::create_dir_all(&root).unwrap();
        let empty = InventoryResult {
            complete: true,
            items: vec![],
            diagnostics: vec![],
            detectors: vec![],
            relationships: vec![],
        };
        assert_eq!(report_for(&root, &empty, &[]).status, "UNAVAILABLE");
        let scope = workshop_scope(&root).unwrap();
        let pkg = scope.join("123");
        fs::create_dir_all(pkg.join("LogicMods")).unwrap();
        fs::write(
            pkg.join("Info.json"),
            info("CoolMod", r#"{"Type":"LogicMods"}"#),
        )
        .unwrap();
        fs::write(pkg.join("LogicMods").join("Cool.pak"), b"0123456789").unwrap();
        fs::create_dir_all(scope.join("not-an-id")).unwrap();
        #[cfg(unix)]
        {
            let outside = base.join("outside");
            fs::create_dir_all(&outside).unwrap();
            std::os::unix::fs::symlink(&outside, scope.join("999")).unwrap();
            std::os::unix::fs::symlink(&outside, pkg.join("linked")).unwrap();
        }
        let report = report_for(&root, &inventory(), &[]);
        assert_eq!(report.status, "OBSERVED");
        assert_eq!(
            report.packages.len(),
            1,
            "non-id and linked packages are skipped"
        );
        assert_eq!(report.packages[0].package_name.as_deref(), Some("CoolMod"));
        assert_eq!(report.packages[0].package_pak_files, 1);
        #[cfg(unix)]
        assert!(report.packages[0]
            .notes
            .contains(&"PACKAGE_LISTING_INCOMPLETE".to_owned()));
        assert_eq!(report.mutation, "NONE_STEAM_MANAGED_READ_ONLY");
        let _ = fs::remove_dir_all(base);
    }
}
