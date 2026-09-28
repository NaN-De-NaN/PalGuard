//! Windows Dedicated Server target (official Palworld Server Guide / Pocketpair
//! PalworldModUploader `04-Tech.md`).
//!
//! Official facts used:
//! - Server layout: `PalServer.exe`, `Mods\PalModSettings.ini`,
//!   `Mods\Workshop\<any folder>\Info.json`; operators edit the INI directly.
//! - `[PalModSettings]`: `bGlobalEnableMod`, `WorkshopRootDir`, repeated
//!   `ActiveModList=<PackageName>` (a membership set; order has no documented
//!   meaning). Removing an entry disables the mod after restart.
//! - Mods apply on server restart; the loader deploys by InstallRule and writes
//!   `Mods\ManagedMods\<PackageName>\InstallManifest.json`.
//! - Only packages with an `IsServer: true` InstallRule are built for servers.
//!
//! PalGuard edits only ActiveModList membership, never InstallRule targets,
//! Workshop sources, deployed files, launch options, or save data, and never
//! starts or stops the server.

use crate::app_metadata::sha256_hex;
use crate::workshop::{self, PackageEvidence};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const SETTINGS_REF: &str = "Mods\\PalModSettings.ini";
const SECTION: &str = "PalModSettings";

// ---------------------------------------------------------------------------
// PalModSettings.ini

#[derive(Debug, Clone, PartialEq, Eq)]
struct IniLine {
    raw: String,
    eol: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModSettings {
    bom: bool,
    lines: Vec<IniLine>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SettingsSummary {
    global_enable: Option<String>,
    workshop_root_dir: Option<String>,
    active_mod_list: Vec<String>,
    issues: Vec<String>,
}

pub(crate) fn parse_settings(bytes: &[u8]) -> Result<ModSettings, String> {
    let (bom, body) = match bytes.strip_prefix(b"\xEF\xBB\xBF") {
        Some(rest) => (true, rest),
        None => (false, bytes),
    };
    if body.contains(&0) {
        return Err("SETTINGS_ENCODING_UNSUPPORTED".into());
    }
    let text =
        std::str::from_utf8(body).map_err(|_| "SETTINGS_ENCODING_UNSUPPORTED".to_string())?;
    let mut lines = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (line, eol, next) = match rest.find('\n') {
            Some(index) if index > 0 && rest.as_bytes()[index - 1] == b'\r' => {
                (&rest[..index - 1], "\r\n", &rest[index + 1..])
            }
            Some(index) => (&rest[..index], "\n", &rest[index + 1..]),
            None => (rest, "", ""),
        };
        lines.push(IniLine {
            raw: line.to_owned(),
            eol: eol.to_owned(),
        });
        rest = next;
    }
    Ok(ModSettings { bom, lines })
}

fn section_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    (trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() >= 2)
        .then(|| trimmed[1..trimmed.len() - 1].trim().to_owned())
}

fn key_value(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
        return None;
    }
    let (key, value) = trimmed.split_once('=')?;
    Some((key.trim().to_owned(), value.trim().to_owned()))
}

impl ModSettings {
    pub(crate) fn serialize(&self) -> Vec<u8> {
        let mut out = Vec::new();
        if self.bom {
            out.extend_from_slice(b"\xEF\xBB\xBF");
        }
        for line in &self.lines {
            out.extend_from_slice(line.raw.as_bytes());
            out.extend_from_slice(line.eol.as_bytes());
        }
        out
    }

    /// Line range (header, end-exclusive) of the single `[PalModSettings]`.
    fn section(&self) -> Result<(usize, usize), String> {
        let headers = self
            .lines
            .iter()
            .enumerate()
            .filter_map(|(index, line)| section_name(&line.raw).map(|name| (index, name)))
            .collect::<Vec<_>>();
        let matching = headers
            .iter()
            .filter(|(_, name)| name.eq_ignore_ascii_case(SECTION))
            .collect::<Vec<_>>();
        let [(start, _)] = matching.as_slice() else {
            return Err(if matching.is_empty() {
                "SETTINGS_SECTION_MISSING".into()
            } else {
                "SETTINGS_SECTION_DUPLICATE".into()
            });
        };
        let end = headers
            .iter()
            .find(|(index, _)| index > start)
            .map_or(self.lines.len(), |(index, _)| *index);
        Ok((*start, end))
    }

    fn keys(&self) -> Result<Vec<(usize, String, String)>, String> {
        let (start, end) = self.section()?;
        Ok((start + 1..end)
            .filter_map(|index| key_value(&self.lines[index].raw).map(|(k, v)| (index, k, v)))
            .collect())
    }

    pub(crate) fn summary(&self) -> SettingsSummary {
        let mut summary = SettingsSummary {
            global_enable: None,
            workshop_root_dir: None,
            active_mod_list: Vec::new(),
            issues: Vec::new(),
        };
        let keys = match self.keys() {
            Ok(keys) => keys,
            Err(code) => {
                summary.issues.push(code);
                return summary;
            }
        };
        let mut counts: HashMap<String, usize> = HashMap::new();
        let mut active_seen = HashMap::new();
        for (_, key, value) in &keys {
            let lower = key.to_ascii_lowercase();
            *counts.entry(lower.clone()).or_default() += 1;
            match lower.as_str() {
                "bglobalenablemod" => summary.global_enable = Some(value.clone()),
                "workshoprootdir" => summary.workshop_root_dir = Some(value.clone()),
                "activemodlist" => {
                    if active_seen.insert(value.to_ascii_lowercase(), ()).is_some() {
                        summary
                            .issues
                            .push(format!("ACTIVE_MOD_LIST_DUPLICATE:{value}"));
                    }
                    summary.active_mod_list.push(value.clone());
                }
                _ => {}
            }
        }
        for key in ["bglobalenablemod", "workshoprootdir"] {
            if counts.get(key).copied().unwrap_or(0) > 1 {
                summary.issues.push(format!("SETTING_DUPLICATE:{key}"));
            }
        }
        summary.issues.sort();
        summary.issues.dedup();
        summary
    }

    fn dominant_eol(&self) -> String {
        self.lines
            .iter()
            .map(|line| line.eol.as_str())
            .find(|eol| !eol.is_empty())
            .unwrap_or("\r\n")
            .to_owned()
    }

    /// Add or remove exactly one `ActiveModList=<name>` line; every other
    /// byte (comments, unknown keys, other sections, line endings) is kept.
    pub(crate) fn set_active(&mut self, package: &str, active: bool) -> Result<bool, String> {
        let summary = self.summary();
        if !summary.issues.is_empty() {
            return Err(summary.issues.join(","));
        }
        let keys = self.keys()?;
        let entries = keys
            .iter()
            .filter(|(_, key, value)| {
                key.eq_ignore_ascii_case("ActiveModList") && value.eq_ignore_ascii_case(package)
            })
            .map(|(index, _, _)| *index)
            .collect::<Vec<_>>();
        match (entries.as_slice(), active) {
            ([_], true) | ([], false) => Ok(false),
            ([index], false) => {
                let removed = self.lines.remove(*index);
                if removed.eol.is_empty() && *index > 0 {
                    // Removed the unterminated last line: keep the file's
                    // previous final-newline state.
                    self.lines[*index - 1].eol.clear();
                }
                Ok(true)
            }
            ([], true) => {
                let (start, end) = self.section()?;
                let anchor = keys
                    .iter()
                    .filter(|(_, key, _)| key.eq_ignore_ascii_case("ActiveModList"))
                    .map(|(index, _, _)| *index)
                    .last()
                    .or_else(|| keys.last().map(|(index, _, _)| *index))
                    .unwrap_or(start);
                let position = (anchor + 1).min(end);
                let eol = self.dominant_eol();
                // Keep the file's final-newline state: inserting after an
                // unterminated last line terminates it and leaves the new
                // last line unterminated instead.
                let new_eol = if self.lines[position - 1].eol.is_empty() {
                    self.lines[position - 1].eol = eol;
                    String::new()
                } else {
                    eol
                };
                self.lines.insert(
                    position,
                    IniLine {
                        raw: format!("ActiveModList={package}"),
                        eol: new_eol,
                    },
                );
                Ok(true)
            }
            _ => Err(format!("ACTIVE_MOD_LIST_DUPLICATE:{package}")),
        }
    }
}

// ---------------------------------------------------------------------------
// Server root and bounded observation

fn is_link(metadata: &fs::Metadata) -> bool {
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

fn regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && !is_link(&m))
}

fn directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !is_link(&m))
}

/// Validate an explicitly selected server root. Steam-client roots and roots
/// containing both executables are rejected (wrong target mode).
pub(crate) fn validate_root(server_root: &str) -> Result<PathBuf, String> {
    if server_root.is_empty() || server_root.len() > 32_768 || server_root.contains('\0') {
        return Err("SERVER_ROOT_INVALID".into());
    }
    let root = PathBuf::from(server_root);
    if !root.is_absolute()
        || root.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::CurDir
            )
        })
    {
        return Err("SERVER_ROOT_INVALID".into());
    }
    if !directory(&root) {
        return Err("SERVER_ROOT_UNSAFE_OR_MISSING".into());
    }
    crate::transaction::lock_directories(&[root.as_path()])
        .map_err(|_| "SERVER_ROOT_UNSAFE_OR_MISSING".to_string())?;
    let server = regular_file(&root.join("PalServer.exe"));
    let client = regular_file(&root.join("Palworld.exe"));
    match (server, client) {
        (true, false) => Ok(root),
        (true, true) => Err("AMBIGUOUS_TARGET_ROOT".into()),
        (false, true) => Err("STEAM_CLIENT_ROOT_SELECTED".into()),
        (false, false) => Err("NOT_A_DEDICATED_SERVER_ROOT".into()),
    }
}

fn list_names(dir: &Path, limit: usize) -> Result<Vec<String>, String> {
    if !directory(dir) {
        return Ok(Vec::new());
    }
    let _lock =
        crate::transaction::lock_directories(&[dir]).map_err(|_| "DIRECTORY_UNSAFE".to_string())?;
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(|_| "DIRECTORY_UNREADABLE".to_string())? {
        let entry = entry.map_err(|_| "DIRECTORY_UNREADABLE".to_string())?;
        if let Some(name) = entry.file_name().to_str() {
            names.push(name.to_owned());
        }
        if names.len() > limit {
            return Err("DIRECTORY_LIMIT".into());
        }
    }
    names.sort();
    Ok(names)
}

fn normal_components(path: &Path) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::Prefix(prefix) => {
                parts.push(prefix.as_os_str().to_string_lossy().to_ascii_lowercase())
            }
            std::path::Component::RootDir => {}
            std::path::Component::Normal(part) => {
                parts.push(part.to_string_lossy().to_ascii_lowercase())
            }
            std::path::Component::CurDir | std::path::Component::ParentDir => return None,
        }
    }
    Some(parts)
}

/// The config string is untrusted and never an authority by itself. A
/// configured `WorkshopRootDir` is readable only when it is inside the
/// explicitly selected server root, or exactly the Workshop scope of the Steam
/// library that contains that root (`steamapps\workshop\content\1623730`).
/// Anything else needs a separately approved root and is blocked here.
fn workshop_source(
    root: &Path,
    summary: &SettingsSummary,
) -> Result<(PathBuf, &'static str), String> {
    let Some(configured) = summary
        .workshop_root_dir
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok((root.join("Mods").join("Workshop"), "DEFAULT_MODS_WORKSHOP"));
    };
    let path = PathBuf::from(configured);
    let lowered = configured.to_ascii_lowercase().replace('/', "\\");
    if !path.is_absolute() || lowered.contains("\\pal\\saved") {
        return Err("WORKSHOP_ROOT_DIR_UNSUPPORTED".into());
    }
    let (Some(target), Some(server)) = (normal_components(&path), normal_components(root)) else {
        return Err("WORKSHOP_ROOT_DIR_UNSUPPORTED".into());
    };
    if target.len() > server.len() && target.starts_with(&server) {
        return Ok((path, "CONFIGURED_WORKSHOP_ROOT_DIR_IN_SERVER_ROOT"));
    }
    let library_scope =
        crate::workshop::workshop_scope(root).and_then(|scope| normal_components(&scope));
    if library_scope.as_ref() == Some(&target) {
        return Ok((path, "CONFIGURED_WORKSHOP_ROOT_DIR_STEAM_LIBRARY"));
    }
    Err("EXTERNAL_WORKSHOP_ROOT_REQUIRES_EXPLICIT_APPROVAL".into())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ServerPackage {
    folder_name: String,
    package_name: Option<String>,
    mod_name: Option<String>,
    version: Option<String>,
    rule_types: Vec<String>,
    server_rule: bool,
    active: bool,
    install_manifest_present: bool,
    states: Vec<String>,
    toggle: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ServerReport {
    status: String,
    target_mode: &'static str,
    blockers: Vec<String>,
    settings_present: bool,
    settings: Option<SettingsSummary>,
    workshop_source: Option<String>,
    workshop_source_kind: Option<&'static str>,
    packages: Vec<ServerPackage>,
    active_without_package: Vec<String>,
    official_ue4ss_present: bool,
    logic_mod_files: usize,
    workshop_pak_entries: usize,
    diagnostics: Vec<String>,
    unsupported: Vec<&'static str>,
}

const UNSUPPORTED: &[&str] = &[
    "SERVER_START_STOP_RESTART",
    "LAUNCH_OPTIONS_WORKSHOPDIR_NOMODS_NOT_OBSERVED",
    "WORKSHOP_SOURCE_DELETE",
    "DEPLOYED_FILE_CLEANUP",
    "INSTALL_RULE_EXECUTION",
    "ACTIVE_MOD_LIST_ORDER",
    "SAVE_DATA",
];

/// Pure package classification over bounded evidence.
fn classify(
    packages: &[PackageEvidence],
    summary: &SettingsSummary,
    manifests: &[String],
) -> (Vec<ServerPackage>, Vec<String>) {
    let active = summary
        .active_mod_list
        .iter()
        .map(|name| name.to_ascii_lowercase())
        .collect::<Vec<_>>();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for package in packages {
        if let Ok(info) = &package.info {
            *counts
                .entry(info.package_name.to_ascii_lowercase())
                .or_default() += 1;
        }
    }
    let manifest_set = manifests
        .iter()
        .map(|n| n.to_ascii_lowercase())
        .collect::<Vec<_>>();
    let global_on = summary
        .global_enable
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    let views = packages
        .iter()
        .map(|package| {
            let mut states = Vec::new();
            let Ok(info) = &package.info else {
                states.push(
                    package
                        .info
                        .clone()
                        .err()
                        .unwrap_or_else(|| "METADATA_INVALID".into()),
                );
                return ServerPackage {
                    folder_name: package.workshop_id.clone(),
                    package_name: None,
                    mod_name: None,
                    version: None,
                    rule_types: Vec::new(),
                    server_rule: false,
                    active: false,
                    install_manifest_present: false,
                    states,
                    toggle: "BLOCKED",
                };
            };
            let key = info.package_name.to_ascii_lowercase();
            let is_active = active.contains(&key);
            let manifest = manifest_set.contains(&key);
            let server_rule = info.server_rules > 0;
            let ambiguous = counts.get(&key).copied().unwrap_or(0) > 1;
            if ambiguous {
                states.push("AMBIGUOUS_PACKAGE_NAME".into());
            }
            if !server_rule {
                states.push("NO_SERVER_INSTALL_RULE".into());
            }
            if is_active && !global_on {
                states.push("GLOBAL_MODS_DISABLED".into());
            }
            if is_active && !manifest {
                states.push("RESTART_REQUIRED_TO_DEPLOY".into());
            }
            if !is_active && manifest {
                states.push("DISABLED_PENDING_RESTART_OR_RESIDUE".into());
            }
            if is_active && manifest {
                states.push("ACTIVE_DEPLOYED".into());
            }
            ServerPackage {
                folder_name: package.workshop_id.clone(),
                package_name: Some(info.package_name.clone()),
                mod_name: info.mod_name.clone(),
                version: info.version.clone(),
                rule_types: info.rule_types.clone(),
                server_rule,
                active: is_active,
                install_manifest_present: manifest,
                toggle: if ambiguous || (!is_active && !server_rule) {
                    "BLOCKED"
                } else {
                    "ACTIVE_MOD_LIST_PREVIEW"
                },
                states,
            }
        })
        .collect::<Vec<_>>();
    let known = packages
        .iter()
        .filter_map(|p| p.info.as_ref().ok())
        .map(|info| info.package_name.to_ascii_lowercase())
        .collect::<Vec<_>>();
    let missing = summary
        .active_mod_list
        .iter()
        .filter(|name| !known.contains(&name.to_ascii_lowercase()))
        .cloned()
        .collect();
    (views, missing)
}

fn report(root: &Path) -> ServerReport {
    let mut report = ServerReport {
        status: "OBSERVED".into(),
        target_mode: "DEDICATED_SERVER",
        blockers: Vec::new(),
        settings_present: false,
        settings: None,
        workshop_source: None,
        workshop_source_kind: None,
        packages: Vec::new(),
        active_without_package: Vec::new(),
        official_ue4ss_present: directory(&root.join("Mods").join("NativeMods").join("UE4SS")),
        logic_mod_files: 0,
        workshop_pak_entries: 0,
        diagnostics: vec!["LAUNCH_OPTIONS_NOT_OBSERVED".into()],
        unsupported: UNSUPPORTED.to_vec(),
    };
    let summary =
        match crate::config_edit::read_config(&root.join("Mods").join("PalModSettings.ini")) {
            Ok(bytes) => {
                report.settings_present = true;
                match parse_settings(&bytes) {
                    Ok(settings) => settings.summary(),
                    Err(code) => {
                        report.blockers.push(code);
                        return report;
                    }
                }
            }
            Err(code) => {
                report.diagnostics.push(if code == "CONFIG_MISSING" {
                    "SETTINGS_NOT_GENERATED_YET".into()
                } else {
                    format!("SETTINGS_{code}")
                });
                SettingsSummary {
                    global_enable: None,
                    workshop_root_dir: None,
                    active_mod_list: Vec::new(),
                    issues: Vec::new(),
                }
            }
        };
    report.diagnostics.extend(summary.issues.iter().cloned());
    let manifest_names = match list_names(&root.join("Mods").join("ManagedMods"), 512) {
        Ok(names) => names,
        Err(code) => {
            // Deployment evidence unreadable: states stay unknown, not "absent".
            report.blockers.push(format!("MANAGED_MODS_{code}"));
            Vec::new()
        }
    };
    let manifests = manifest_names
        .into_iter()
        .filter(|name| {
            regular_file(
                &root
                    .join("Mods")
                    .join("ManagedMods")
                    .join(name)
                    .join("InstallManifest.json"),
            )
        })
        .collect::<Vec<_>>();
    report.logic_mod_files = list_names(
        &root
            .join("Pal")
            .join("Content")
            .join("Paks")
            .join("LogicMods"),
        1024,
    )
    .map(|names| {
        names
            .iter()
            .filter(|n| n.to_ascii_lowercase().ends_with(".pak"))
            .count()
    })
    .unwrap_or(0);
    report.workshop_pak_entries = list_names(
        &root
            .join("Pal")
            .join("Content")
            .join("Paks")
            .join("~WorkshopMods"),
        1024,
    )
    .map(|names| names.len())
    .unwrap_or(0);
    match workshop_source(root, &summary) {
        Ok((source, kind)) => {
            report.workshop_source = Some(source.display().to_string());
            report.workshop_source_kind = Some(kind);
            match workshop::observe_package_dirs(&source, false) {
                Ok(Some(packages)) => {
                    let (views, missing) = classify(&packages, &summary, &manifests);
                    report.packages = views;
                    report.active_without_package = missing;
                }
                Ok(None) => report.diagnostics.push("WORKSHOP_SOURCE_NOT_FOUND".into()),
                Err(code) => report.blockers.push(code),
            }
        }
        Err(code) => report.blockers.push(code),
    }
    if report.settings_present {
        report.settings = Some(summary);
    }
    if !report.blockers.is_empty() {
        report.status = "BLOCKED".into();
    }
    report
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ServerRequest {
    server_root: String,
}

#[tauri::command(rename = "scan_dedicated_server")]
pub(crate) fn scan_dedicated_server_command(
    request: ServerRequest,
) -> Result<ServerReport, String> {
    let root = validate_root(&request.server_root)?;
    Ok(report(&root))
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ServerToggleRequest {
    server_root: String,
    package_name: String,
    action: String,
    #[serde(default)]
    approval_digest: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ServerTogglePreview {
    status: String,
    blockers: Vec<String>,
    package_name: String,
    action: String,
    settings_ref: &'static str,
    line_change: Option<String>,
    backup_targets: Vec<String>,
    approval_digest: Option<String>,
    restart_required: bool,
    source_removal: &'static str,
}

struct TogglePlan {
    preview: ServerTogglePreview,
    before: Vec<u8>,
    after: Vec<u8>,
}

fn valid_package_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn plan_toggle(
    root: &Path,
    request: &ServerToggleRequest,
    root_identity: Option<&str>,
) -> TogglePlan {
    let mut plan = TogglePlan {
        preview: ServerTogglePreview {
            status: "BLOCKED".into(),
            blockers: Vec::new(),
            package_name: request.package_name.clone(),
            action: request.action.clone(),
            settings_ref: SETTINGS_REF,
            line_change: None,
            backup_targets: Vec::new(),
            approval_digest: None,
            restart_required: false,
            source_removal: "NOT_PERFORMED",
        },
        before: Vec::new(),
        after: Vec::new(),
    };
    let blockers = &mut plan.preview.blockers;
    let enable = request.action == "enable";
    if !matches!(request.action.as_str(), "enable" | "disable")
        || !valid_package_name(&request.package_name)
    {
        blockers.push("INVALID_REQUEST".into());
        return plan;
    }
    let Some(root_identity) = root_identity else {
        blockers.push("ROOT_IDENTITY_UNVERIFIED".into());
        return plan;
    };
    let current = report(root);
    blockers.extend(current.blockers.iter().cloned());
    if !current.settings_present {
        blockers.push("SETTINGS_NOT_GENERATED_YET".into());
    }
    if enable {
        let matches = current
            .packages
            .iter()
            .filter(|p| {
                p.package_name
                    .as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(&request.package_name))
            })
            .collect::<Vec<_>>();
        match matches.as_slice() {
            [] => blockers.push("PACKAGE_NOT_FOUND".into()),
            [package] if !package.server_rule => blockers.push("NO_SERVER_INSTALL_RULE".into()),
            [_] => {}
            _ => blockers.push("AMBIGUOUS_PACKAGE_NAME".into()),
        }
    }
    if !blockers.is_empty() {
        blockers.sort();
        blockers.dedup();
        return plan;
    }
    let bytes = match crate::config_edit::read_config(&root.join("Mods").join("PalModSettings.ini"))
    {
        Ok(bytes) => bytes,
        Err(code) => {
            blockers.push(code);
            return plan;
        }
    };
    let mut settings = match parse_settings(&bytes) {
        Ok(settings) => settings,
        Err(code) => {
            blockers.push(code);
            return plan;
        }
    };
    match settings.set_active(&request.package_name, enable) {
        Ok(false) => {
            plan.preview.status = "NO_CHANGE".into();
            return plan;
        }
        Ok(true) => {}
        Err(codes) => {
            blockers.extend(codes.split(',').map(str::to_owned));
            return plan;
        }
    }
    let after = settings.serialize();
    plan.preview.line_change = Some(if enable {
        format!("+ ActiveModList={}", request.package_name)
    } else {
        format!("- ActiveModList={}", request.package_name)
    });
    plan.preview.backup_targets = vec![SETTINGS_REF.into()];
    plan.preview.status = "READY".into();
    plan.preview.restart_required = true;
    plan.preview.approval_digest = Some(crate::ue4ss_mods_txt::digest(&[
        "server-active-mod-list",
        &root.display().to_string(),
        root_identity,
        &request.package_name,
        &request.action,
        &sha256_hex(&bytes),
        &sha256_hex(&after),
    ]));
    plan.before = bytes;
    plan.after = after;
    plan
}

fn root_identity(root: &Path) -> Option<String> {
    crate::transaction::open_verified_directory(root)
        .ok()
        .map(|(_, identity)| crate::transaction::identity_string(&identity))
}

#[tauri::command(rename = "prepare_server_mod_toggle")]
pub(crate) fn prepare_server_mod_toggle_command(
    request: ServerToggleRequest,
) -> Result<ServerTogglePreview, String> {
    let root = validate_root(&request.server_root)?;
    Ok(plan_toggle(&root, &request, root_identity(&root).as_deref()).preview)
}

#[tauri::command(rename = "execute_server_mod_toggle")]
pub(crate) fn execute_server_mod_toggle_command<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    request: ServerToggleRequest,
) -> Result<crate::ue4ss_mods_txt::ConfigEditResult, String> {
    let root = validate_root(&request.server_root)?;
    let plan = plan_toggle(&root, &request, root_identity(&root).as_deref());
    if plan.preview.status != "READY" {
        return Ok(crate::ue4ss_mods_txt::blocked_result(plan.preview.blockers));
    }
    if request.approval_digest.is_none() || request.approval_digest != plan.preview.approval_digest
    {
        return Ok(crate::ue4ss_mods_txt::blocked_result(vec![
            "APPROVAL_STALE_OR_MISSING".into(),
        ]));
    }
    let state = crate::manual_pak_write::transaction_state_directory(&app)?;
    // The shared process gate includes PalServer.exe / PalServer-Win64-Shipping.exe.
    let gates = crate::ue4ss_mods_txt::write_gates(&state);
    if !gates.is_empty() {
        return Ok(crate::ue4ss_mods_txt::blocked_result(gates));
    }
    match crate::config_edit::apply(
        &state,
        "server-palmodsettings",
        &root.display().to_string(),
        SETTINGS_REF,
        &plan.before,
        &plan.after,
        None,
    ) {
        Ok(record) => {
            crate::config_edit::commit(&state, &record.operation_id)?;
            Ok(crate::ue4ss_mods_txt::ConfigEditResult {
                status: "COMMITTED".into(),
                operation_id: Some(record.operation_id),
                blockers: Vec::new(),
                restart_required: true,
            })
        }
        Err(code) => Ok(crate::ue4ss_mods_txt::blocked_result(vec![code])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INI: &str = "; operator note\r\n[PalModSettings]\r\nbGlobalEnableMod=True\r\nWorkshopRootDir=\r\nActiveModList=Alpha\r\nActiveModList=UE4SS\r\nUnknownKey=keep\r\n\r\n[Other]\r\nX=1\r\n";

    #[test]
    fn settings_round_trip_and_minimal_membership_edits() {
        let settings = parse_settings(INI.as_bytes()).unwrap();
        assert_eq!(settings.serialize(), INI.as_bytes());
        let summary = settings.summary();
        assert_eq!(summary.active_mod_list, vec!["Alpha", "UE4SS"]);
        assert_eq!(summary.global_enable.as_deref(), Some("True"));
        assert!(summary.issues.is_empty());

        let mut disabled = settings.clone();
        assert!(disabled.set_active("alpha", false).unwrap());
        assert_eq!(
            String::from_utf8(disabled.serialize()).unwrap(),
            INI.replace("ActiveModList=Alpha\r\n", "")
        );
        let mut enabled = settings.clone();
        assert!(enabled.set_active("Beta", true).unwrap());
        assert_eq!(
            String::from_utf8(enabled.serialize()).unwrap(),
            INI.replace(
                "ActiveModList=UE4SS\r\n",
                "ActiveModList=UE4SS\r\nActiveModList=Beta\r\n"
            )
        );
        assert!(
            !settings.clone().set_active("Alpha", true).unwrap(),
            "already active"
        );
        assert!(
            !settings.clone().set_active("Nope", false).unwrap(),
            "already absent"
        );
    }

    #[test]
    fn duplicates_and_missing_sections_fail_closed() {
        let dup = parse_settings(b"[PalModSettings]\nActiveModList=A\nActiveModList=a\n").unwrap();
        assert!(dup.clone().set_active("B", true).is_err());
        let dup_key =
            parse_settings(b"[PalModSettings]\nbGlobalEnableMod=True\nbGlobalEnableMod=False\n")
                .unwrap();
        assert!(dup_key
            .summary()
            .issues
            .iter()
            .any(|i| i.starts_with("SETTING_DUPLICATE")));
        let two_sections = parse_settings(b"[PalModSettings]\n[PalModSettings]\n").unwrap();
        assert_eq!(
            two_sections.summary().issues,
            vec!["SETTINGS_SECTION_DUPLICATE"]
        );
        assert!(parse_settings(b"[PalModSettings]\n\xFF").is_err());
        let first = parse_settings(b"[PalModSettings]").unwrap();
        let mut added = first.clone();
        added.set_active("A", true).unwrap();
        assert_eq!(added.serialize(), b"[PalModSettings]\r\nActiveModList=A");
    }

    fn server_fixture(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!(
            "palguard-server-{name}-{}",
            crate::config_edit::new_operation_id("t")
        ));
        fs::create_dir_all(base.join("Mods/Workshop/AnyName")).unwrap();
        fs::write(base.join("PalServer.exe"), b"exe").unwrap();
        fs::write(base.join("Mods/PalModSettings.ini"), INI).unwrap();
        fs::write(
            base.join("Mods/Workshop/AnyName/Info.json"),
            br#"{"PackageName":"Alpha","InstallRule":[{"Type":"Lua","IsServer":true,"Targets":["./Scripts"]}]}"#,
        )
        .unwrap();
        fs::create_dir_all(base.join("Mods/Workshop/ClientOnly")).unwrap();
        fs::write(
            base.join("Mods/Workshop/ClientOnly/Info.json"),
            br#"{"PackageName":"Beta","InstallRule":[{"Type":"Paks","Targets":["./Paks"]}]}"#,
        )
        .unwrap();
        fs::create_dir_all(base.join("Mods/ManagedMods/Alpha")).unwrap();
        fs::write(
            base.join("Mods/ManagedMods/Alpha/InstallManifest.json"),
            b"{}",
        )
        .unwrap();
        fs::create_dir_all(base.join("Pal/Saved/SaveGames")).unwrap();
        base
    }

    #[test]
    fn root_validation_separates_target_modes() {
        let root = server_fixture("root");
        assert!(validate_root(root.to_str().unwrap()).is_ok());
        fs::write(root.join("Palworld.exe"), b"exe").unwrap();
        assert_eq!(
            validate_root(root.to_str().unwrap()).unwrap_err(),
            "AMBIGUOUS_TARGET_ROOT"
        );
        fs::remove_file(root.join("PalServer.exe")).unwrap();
        assert_eq!(
            validate_root(root.to_str().unwrap()).unwrap_err(),
            "STEAM_CLIENT_ROOT_SELECTED"
        );
        assert!(validate_root("relative/path").is_err());
        assert!(validate_root(&format!("{}/../x", root.display())).is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn report_classifies_packages_and_never_reads_saves() {
        let root = server_fixture("report");
        let report = report(&root);
        assert_eq!(report.status, "OBSERVED", "{:?}", report.blockers);
        assert_eq!(report.target_mode, "DEDICATED_SERVER");
        let alpha = report
            .packages
            .iter()
            .find(|p| p.package_name.as_deref() == Some("Alpha"))
            .unwrap();
        assert!(alpha.active && alpha.server_rule && alpha.install_manifest_present);
        assert!(alpha.states.contains(&"ACTIVE_DEPLOYED".to_owned()));
        let beta = report
            .packages
            .iter()
            .find(|p| p.package_name.as_deref() == Some("Beta"))
            .unwrap();
        assert_eq!(beta.toggle, "BLOCKED");
        assert!(beta.states.contains(&"NO_SERVER_INSTALL_RULE".to_owned()));
        assert_eq!(report.active_without_package, vec!["UE4SS".to_owned()]);
        assert!(report.unsupported.contains(&"SAVE_DATA"));
        let drive_root = SettingsSummary {
            global_enable: None,
            workshop_root_dir: Some(if cfg!(windows) {
                "C:\\".into()
            } else {
                "/".into()
            }),
            active_mod_list: Vec::new(),
            issues: Vec::new(),
        };
        assert_eq!(
            workshop_source(&root, &drive_root).unwrap_err(),
            "EXTERNAL_WORKSHOP_ROOT_REQUIRES_EXPLICIT_APPROVAL"
        );
        let saved = SettingsSummary {
            workshop_root_dir: Some(if cfg!(windows) {
                "C:\\Server\\Pal\\Saved\\x".into()
            } else {
                "/srv/Pal/Saved/x".into()
            }),
            ..drive_root
        };
        assert!(workshop_source(&root, &saved).is_err());
        let _ = fs::remove_dir_all(root);
    }

    fn with_dir(value: &str) -> SettingsSummary {
        SettingsSummary {
            global_enable: None,
            workshop_root_dir: Some(value.into()),
            active_mod_list: Vec::new(),
            issues: Vec::new(),
        }
    }

    #[test]
    fn workshop_root_dir_is_limited_to_approved_roots() {
        let base = std::env::temp_dir().join(format!(
            "palguard-server-wsroot-{}",
            crate::config_edit::new_operation_id("t")
        ));
        let root = base.join("steamapps").join("common").join("PalServer");
        fs::create_dir_all(root.join("Mods").join("Custom")).unwrap();
        fs::write(root.join("PalServer.exe"), b"exe").unwrap();
        // Inside the selected server root.
        let inside = root.join("Mods").join("Custom");
        assert_eq!(
            workshop_source(&root, &with_dir(&inside.display().to_string()))
                .unwrap()
                .1,
            "CONFIGURED_WORKSHOP_ROOT_DIR_IN_SERVER_ROOT"
        );
        // Exactly the Workshop scope of the containing Steam library.
        let library = base
            .join("steamapps")
            .join("workshop")
            .join("content")
            .join("1623730");
        assert_eq!(
            workshop_source(&root, &with_dir(&library.display().to_string()))
                .unwrap()
                .1,
            "CONFIGURED_WORKSHOP_ROOT_DIR_STEAM_LIBRARY"
        );
        // Anything else is not readable from a config string alone.
        for outside in [
            base.join("steamapps").join("workshop").join("content"),
            base.join("steamapps")
                .join("common")
                .join("PalServer2")
                .join("x"),
            base.join("elsewhere"),
            root.clone(),
        ] {
            assert_eq!(
                workshop_source(&root, &with_dir(&outside.display().to_string())).unwrap_err(),
                "EXTERNAL_WORKSHOP_ROOT_REQUIRES_EXPLICIT_APPROVAL",
                "{}",
                outside.display()
            );
        }
        let traversal = format!("{}/Mods/../../../elsewhere", root.display());
        assert!(workshop_source(&root, &with_dir(&traversal)).is_err());
        assert!(workshop_source(&root, &with_dir("relative/dir")).is_err());
        // A link inside the server root that escapes it is not followed.
        #[cfg(unix)]
        {
            let outside = base.join("outside");
            fs::create_dir_all(outside.join("Pkg")).unwrap();
            fs::write(
                outside.join("Pkg").join("Info.json"),
                br#"{"PackageName":"Leak","InstallRule":[{"Type":"Lua","IsServer":true}]}"#,
            )
            .unwrap();
            std::os::unix::fs::symlink(&outside, root.join("Mods").join("Linked")).unwrap();
            fs::write(
                root.join("Mods").join("PalModSettings.ini"),
                format!(
                    "[PalModSettings]\nWorkshopRootDir={}\n",
                    root.join("Mods").join("Linked").display()
                ),
            )
            .unwrap();
            let report = report(&root);
            assert_eq!(report.status, "BLOCKED", "{:?}", report.blockers);
            assert!(report.packages.is_empty(), "nothing read through the link");
        }
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn toggle_plan_is_digest_bound_and_blocks_client_only_or_unverified_roots() {
        let root = server_fixture("toggle");
        let request = |name: &str, action: &str| ServerToggleRequest {
            server_root: root.display().to_string(),
            package_name: name.into(),
            action: action.into(),
            approval_digest: None,
        };
        let disable = plan_toggle(&root, &request("Alpha", "disable"), Some("id"));
        assert_eq!(
            disable.preview.status, "READY",
            "{:?}",
            disable.preview.blockers
        );
        assert_eq!(
            disable.preview.line_change.as_deref(),
            Some("- ActiveModList=Alpha")
        );
        assert_eq!(disable.preview.source_removal, "NOT_PERFORMED");
        let client_only = plan_toggle(&root, &request("Beta", "enable"), Some("id"));
        assert!(client_only
            .preview
            .blockers
            .contains(&"NO_SERVER_INSTALL_RULE".to_owned()));
        assert!(plan_toggle(&root, &request("Alpha", "disable"), None)
            .preview
            .blockers
            .contains(&"ROOT_IDENTITY_UNVERIFIED".to_owned()));
        assert!(plan_toggle(&root, &request("../x", "enable"), Some("id"))
            .preview
            .blockers
            .contains(&"INVALID_REQUEST".to_owned()));
        // Disabling an active entry without a package is allowed (stale entry).
        assert_eq!(
            plan_toggle(&root, &request("UE4SS", "disable"), Some("id"))
                .preview
                .status,
            "READY"
        );

        // Apply through the shared config-edit transaction; saves untouched.
        let state = root.join("state");
        fs::create_dir_all(&state).unwrap();
        let record = crate::config_edit::apply(
            &state,
            "server-palmodsettings",
            root.to_str().unwrap(),
            SETTINGS_REF,
            &disable.before,
            &disable.after,
            None,
        )
        .unwrap();
        crate::config_edit::commit(&state, &record.operation_id).unwrap();
        assert!(!fs::read_to_string(root.join("Mods/PalModSettings.ini"))
            .unwrap()
            .contains("ActiveModList=Alpha"));
        assert!(
            root.join("Mods/Workshop/AnyName/Info.json").exists(),
            "Workshop source is never removed"
        );
        assert_eq!(
            fs::read_dir(root.join("Pal/Saved/SaveGames"))
                .unwrap()
                .count(),
            0
        );
        // Stale approval: the digest changes once the file changes.
        let again = plan_toggle(&root, &request("UE4SS", "disable"), Some("id"));
        let old = plan_toggle(&root, &request("UE4SS", "disable"), Some("id2"));
        assert_ne!(again.preview.approval_digest, old.preview.approval_digest);
        let _ = fs::remove_dir_all(root);
    }
}
