//! UE4SS `Mods\mods.txt` as a transactional control surface.
//!
//! Official basis (RE-UE4SS docs + upstream `UE4SSProgram::start_mods`):
//! - `<ModFolder> : 1|0` enables/disables a Lua or C++ mod; mods.txt order is
//!   the load order; `Keybinds` must stay below other entries ("do not move up").
//! - Lines containing `;` and lines of length <= 4 are ignored; spaces are
//!   stripped; any enabled line for a name starts the mod.
//! - `enabled.txt` in a mod folder bypasses mods.txt entirely.
//! - `ControllingModsTxt`, `ModsFolderPaths`, and `UE4SS_MODS_PATHS` redirect
//!   or multiply the authoritative file.
//!
//! PalGuard only edits when exactly one mods.txt is provably authoritative;
//! every redirect, duplicate, malformed line, or bypass fails closed.

use crate::app_metadata::sha256_hex;
use crate::inventory::InventoryResult;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const BUILT_IN_MODS: &[&str] = &[
    "CheatManagerEnablerMod",
    "ActorDumperMod",
    "ConsoleCommandsMod",
    "ConsoleEnablerMod",
    "SplitScreenMod",
    "LineTraceMod",
    "BPModLoaderMod",
    "BPML_GenericFunctions",
    "jsbLuaProfilerMod",
    "Keybinds",
];
const MAX_MOD_DIRS: usize = 512;
const MAX_REORDER: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LineKind {
    Ignored,
    Comment,
    Entry { name: String, enabled: bool },
    Malformed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Line {
    pub(crate) raw: String,
    pub(crate) eol: String,
    pub(crate) kind: LineKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModsTxt {
    bom: bool,
    pub(crate) lines: Vec<Line>,
}

fn classify(raw: &str) -> LineKind {
    if raw.contains(';') {
        return LineKind::Comment;
    }
    if raw.chars().count() <= 4 {
        return LineKind::Ignored;
    }
    if raw.contains('\t') || raw.contains('\r') {
        return LineKind::Malformed;
    }
    let stripped: String = raw.chars().filter(|c| *c != ' ').collect();
    if stripped.is_empty() {
        // Upstream strips spaces; an empty name never matches a mod.
        return LineKind::Ignored;
    }
    if stripped.matches(':').count() != 1 {
        return LineKind::Malformed;
    }
    let (name, value) = stripped.split_once(':').unwrap_or_default();
    if name.is_empty() || !matches!(value, "0" | "1") {
        return LineKind::Malformed;
    }
    LineKind::Entry {
        name: name.to_owned(),
        enabled: value == "1",
    }
}

pub(crate) fn parse(bytes: &[u8]) -> Result<ModsTxt, String> {
    let (bom, body) = match bytes.strip_prefix(b"\xEF\xBB\xBF") {
        Some(rest) => (true, rest),
        None => (false, bytes),
    };
    if body.contains(&0) {
        return Err("MODS_TXT_ENCODING_UNSUPPORTED".into());
    }
    let text =
        std::str::from_utf8(body).map_err(|_| "MODS_TXT_ENCODING_UNSUPPORTED".to_string())?;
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
        lines.push(Line {
            raw: line.to_owned(),
            eol: eol.to_owned(),
            kind: classify(line),
        });
        rest = next;
    }
    Ok(ModsTxt { bom, lines })
}

impl ModsTxt {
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

    /// Structural problems that make the file non-authoritative for edits.
    pub(crate) fn issues(&self) -> Vec<String> {
        let mut issues = Vec::new();
        let mut seen = HashMap::new();
        for (index, line) in self.lines.iter().enumerate() {
            match &line.kind {
                LineKind::Malformed => {
                    issues.push(format!("MODS_TXT_MALFORMED_LINE:{}", index + 1))
                }
                LineKind::Entry { name, .. } => {
                    if seen.insert(name.to_ascii_lowercase(), index).is_some() {
                        issues.push(format!("MODS_TXT_DUPLICATE_ENTRY:{name}"));
                    }
                }
                _ => {}
            }
        }
        issues.sort();
        issues.dedup();
        issues
    }

    pub(crate) fn entry_index(&self, name: &str) -> Vec<usize> {
        self.lines
            .iter()
            .enumerate()
            .filter(|(_, line)| matches!(&line.kind, LineKind::Entry { name: n, .. } if n.eq_ignore_ascii_case(name)))
            .map(|(index, _)| index)
            .collect()
    }

    pub(crate) fn enabled(&self, name: &str) -> Option<bool> {
        let indexes = self.entry_index(name);
        match indexes.as_slice() {
            [index] => match &self.lines[*index].kind {
                LineKind::Entry { enabled, .. } => Some(*enabled),
                _ => None,
            },
            _ => None,
        }
    }

    fn dominant_eol(&self) -> String {
        self.lines
            .iter()
            .map(|line| line.eol.as_str())
            .find(|eol| !eol.is_empty())
            .unwrap_or("\r\n")
            .to_owned()
    }

    /// Set exactly one mod entry. Absent + enable inserts `<name> : 1` directly
    /// above `Keybinds` (official instruction), otherwise after the last entry.
    pub(crate) fn set_enabled(&mut self, name: &str, enabled: bool) -> Result<bool, String> {
        let value = if enabled { "1" } else { "0" };
        match self.entry_index(name).as_slice() {
            [index] => {
                let line = &mut self.lines[*index];
                let LineKind::Entry {
                    name: written,
                    enabled: current,
                } = line.kind.clone()
                else {
                    return Err("MODS_TXT_MALFORMED".into());
                };
                if current == enabled {
                    return Ok(false);
                }
                line.raw = format!("{written} : {value}");
                line.kind = LineKind::Entry {
                    name: written,
                    enabled,
                };
                Ok(true)
            }
            [] if !enabled => Ok(false),
            [] => {
                let eol = self.dominant_eol();
                let keybinds = self.entry_index("Keybinds").first().copied();
                let position = keybinds.unwrap_or_else(|| {
                    self.lines
                        .iter()
                        .rposition(|line| matches!(line.kind, LineKind::Entry { .. }))
                        .map_or(self.lines.len(), |index| index + 1)
                });
                if position > 0 && self.lines[position - 1].eol.is_empty() {
                    self.lines[position - 1].eol = eol.clone();
                }
                let new_eol = if position == self.lines.len() {
                    eol.clone()
                } else {
                    eol
                };
                self.lines.insert(
                    position,
                    Line {
                        raw: format!("{name} : {value}"),
                        eol: new_eol,
                        kind: LineKind::Entry {
                            name: name.to_owned(),
                            enabled,
                        },
                    },
                );
                Ok(true)
            }
            _ => Err(format!("MODS_TXT_DUPLICATE_ENTRY:{name}")),
        }
    }

    /// Permute only the selected entries among the positions they already
    /// occupy. Every other line keeps its exact position and bytes.
    pub(crate) fn reorder(&mut self, desired: &[String]) -> Result<(), String> {
        let mut positions = Vec::new();
        for name in desired {
            match self.entry_index(name).as_slice() {
                [index] => positions.push(*index),
                [] => return Err(format!("MODS_TXT_ENTRY_MISSING:{name}")),
                _ => return Err(format!("MODS_TXT_DUPLICATE_ENTRY:{name}")),
            }
        }
        let mut slots = positions.clone();
        slots.sort_unstable();
        let moved = positions
            .iter()
            .map(|index| self.lines[*index].clone())
            .collect::<Vec<_>>();
        for (slot, mut line) in slots.iter().zip(moved) {
            // Keep the slot's original line ending so the file layout is stable.
            line.eol = self.lines[*slot].eol.clone();
            self.lines[*slot] = line;
        }
        Ok(())
    }

    pub(crate) fn entry_order(&self) -> Vec<(usize, String, bool)> {
        self.lines
            .iter()
            .enumerate()
            .filter_map(|(index, line)| match &line.kind {
                LineKind::Entry { name, enabled } => Some((index + 1, name.clone(), *enabled)),
                _ => None,
            })
            .collect()
    }
}

pub(crate) fn is_built_in(name: &str) -> bool {
    BUILT_IN_MODS
        .iter()
        .any(|built_in| built_in.eq_ignore_ascii_case(name))
}

pub(crate) fn valid_mod_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        && !name.starts_with('.')
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModDirectory {
    pub(crate) name: String,
    pub(crate) enabled_txt: bool,
    pub(crate) lua: bool,
    pub(crate) dlls: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Authority {
    pub(crate) ue4ss_root_ref: String,
    pub(crate) mods_txt_ref: String,
    pub(crate) mod_dirs: BTreeMap<String, ModDirectory>,
    pub(crate) bytes: Vec<u8>,
    pub(crate) parsed: ModsTxt,
}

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

fn exists_no_follow(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// `[Overrides]` redirects (`ControllingModsTxt`, `ModsFolderPaths`) make the
/// single-file authority unprovable.
pub(crate) fn settings_blockers(settings: &str) -> Vec<String> {
    let mut blockers = Vec::new();
    let mut section = String::new();
    for raw in settings.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key
            .trim()
            .trim_start_matches(['+', '-'])
            .trim()
            .to_ascii_lowercase();
        if key == "controllingmodstxt" && !value.trim().is_empty() {
            blockers.push("CONTROLLING_MODS_TXT_REDIRECT".to_owned());
        }
        if key == "modsfolderpaths" {
            blockers.push("MULTIPLE_MODS_DIRECTORIES".to_owned());
        }
        // Upstream `Overrides.ModsFolderPath` replaces the default Mods folder.
        if key == "modsfolderpath" && !value.trim().is_empty() {
            blockers.push("MODS_FOLDER_PATH_REDIRECT".to_owned());
        }
        let _ = &section;
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

const MAX_LOG_BYTES: u64 = 16 * 1024 * 1024;

fn normalize_logged_path(path: &str) -> String {
    let trimmed = path.trim();
    let without_prefix = trimmed.strip_prefix("\\\\?\\").unwrap_or(trimmed);
    let mut normalized = without_prefix.replace('/', "\\").to_ascii_lowercase();
    while normalized.contains("\\\\") {
        normalized = normalized.replace("\\\\", "\\");
    }
    normalized.trim_end_matches('\\').to_owned()
}

/// Strip an optional leading `[timestamp] ` that UE4SS output devices add.
fn strip_timestamp(line: &str) -> &str {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix('[') {
        if let Some((stamp, tail)) = rest.split_once("] ") {
            if !stamp.is_empty()
                && stamp.bytes().all(|b| {
                    b.is_ascii_digit() || matches!(b, b':' | b'.' | b'-' | b' ' | b'/' | b'T')
                })
                && stamp.contains(':')
            {
                return tail;
            }
        }
    }
    trimmed
}

/// Positive runtime evidence from the most recent UE4SS run (UE4SS.log is
/// recreated on every launch). Upstream logs the `UE4SS_MODS_PATHS` override
/// (read with getenv inside the game process), every configured mods
/// directory, a controlling mods.txt, and each parsed mods.txt path. PalGuard
/// only treats a mods.txt as authoritative when that run used exactly it.
pub(crate) fn runtime_log_blockers(
    log: &str,
    expected_mods_dir: &str,
    expected_mods_txt: &str,
) -> Vec<String> {
    let expected_dir = normalize_logged_path(expected_mods_dir);
    let expected_txt = normalize_logged_path(expected_mods_txt);
    let mut blockers = Vec::new();
    let mut directories = Vec::new();
    let mut parsed = Vec::new();
    let mut saw_directory_header = false;
    let mut in_directories = false;
    for raw in log.lines() {
        let line = strip_timestamp(raw);
        if line.contains("Environment variable 'UE4SS_MODS_PATHS' present") {
            blockers.push("UE4SS_MODS_PATHS_ACTIVE_IN_LAST_RUN".to_owned());
        }
        if line.contains("Using controlling mods.txt from:") {
            blockers.push("CONTROLLING_MODS_TXT_REDIRECT".to_owned());
        }
        if line.trim() == "mods directories:" {
            saw_directory_header = true;
            in_directories = true;
            continue;
        }
        if in_directories {
            let entry = line.trim();
            match entry
                .strip_prefix('[')
                .and_then(|rest| rest.split_once("] "))
            {
                Some((index, path))
                    if !index.is_empty() && index.bytes().all(|b| b.is_ascii_digit()) =>
                {
                    directories.push(normalize_logged_path(path));
                    continue;
                }
                _ => in_directories = false,
            }
        }
        if let Some(rest) = line
            .split_once("Starting mods (from mods.txt (")
            .map(|(_, rest)| rest)
        {
            match rest.rsplit_once(") load order)") {
                Some((path, _)) => parsed.push(normalize_logged_path(path)),
                None => blockers.push("UE4SS_LOG_EVIDENCE_INCOMPLETE".to_owned()),
            }
        }
    }
    if !saw_directory_header || parsed.is_empty() {
        blockers.push("UE4SS_LOG_EVIDENCE_INCOMPLETE".to_owned());
    }
    if saw_directory_header && directories.len() != 1 {
        blockers.push("MULTIPLE_MODS_DIRECTORIES_IN_LAST_RUN".to_owned());
    } else if directories.first().is_some_and(|dir| dir != &expected_dir) {
        blockers.push("LAST_RUN_MODS_DIRECTORY_MISMATCH".to_owned());
    }
    if parsed.iter().any(|path| path != &expected_txt) {
        blockers.push("LAST_RUN_MODS_TXT_MISMATCH".to_owned());
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

fn read_log_text(path: &Path) -> Result<String, String> {
    let parent = path
        .parent()
        .ok_or_else(|| "UE4SS_LOG_UNREADABLE".to_string())?;
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !is_link(&metadata) => {}
        Ok(_) => return Err("UE4SS_LOG_UNREADABLE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err("UE4SS_LOG_MISSING".into())
        }
        Err(_) => return Err("UE4SS_LOG_UNREADABLE".into()),
    }
    let _lock = crate::transaction::lock_directories(&[parent])
        .map_err(|_| "UE4SS_LOG_UNREADABLE".to_string())?;
    let bytes = crate::transaction::read_only_bounded(path, MAX_LOG_BYTES)
        .map_err(|_| "UE4SS_LOG_UNREADABLE".to_string())?;
    Ok(match bytes.strip_prefix(b"\xFF\xFE") {
        Some(utf16) => {
            let units = utf16
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect::<Vec<_>>();
            String::from_utf16_lossy(&units)
        }
        None => String::from_utf8_lossy(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes))
            .into_owned(),
    })
}

fn list_mod_dirs(mods_dir: &Path) -> Result<BTreeMap<String, ModDirectory>, String> {
    let _lock = crate::transaction::lock_directories(&[mods_dir])
        .map_err(|_| "UE4SS_MODS_DIRECTORY_UNSAFE".to_string())?;
    let mut dirs = BTreeMap::new();
    for (index, entry) in fs::read_dir(mods_dir)
        .map_err(|_| "UE4SS_MODS_DIRECTORY_UNREADABLE".to_string())?
        .enumerate()
    {
        if index >= MAX_MOD_DIRS {
            return Err("UE4SS_MODS_DIRECTORY_LIMIT".into());
        }
        let entry = entry.map_err(|_| "UE4SS_MODS_DIRECTORY_UNREADABLE".to_string())?;
        let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if !metadata.is_dir() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if is_link(&metadata) {
            // A linked mod folder cannot be treated as local, managed content.
            dirs.insert(
                name.to_ascii_lowercase(),
                ModDirectory {
                    name,
                    enabled_txt: true,
                    lua: false,
                    dlls: false,
                },
            );
            continue;
        }
        let path = entry.path();
        dirs.insert(
            name.to_ascii_lowercase(),
            ModDirectory {
                enabled_txt: exists_no_follow(&path.join("enabled.txt")),
                lua: exists_no_follow(&path.join("Scripts").join("main.lua")),
                dlls: exists_no_follow(&path.join("dlls")),
                name,
            },
        );
    }
    Ok(dirs)
}

/// Resolve the single authoritative mods.txt for the selected Steam-client
/// root, or explain why none can be proven.
pub(crate) fn resolve(
    root: &Path,
    inventory: &InventoryResult,
    env_mods_paths_set: bool,
) -> Result<Authority, Vec<String>> {
    let mut blockers = Vec::new();
    let roots = inventory
        .items
        .iter()
        .filter(|item| item.technology_candidate == "ue4ss")
        .collect::<Vec<_>>();
    let duplicate = inventory.detectors.iter().any(|detector| {
        detector.detector == "ue4ss"
            && detector
                .diagnostics
                .iter()
                .any(|code| code.contains("DUPLICATE"))
    });
    if roots.len() != 1 || duplicate {
        blockers.push("UE4SS_ROOT_NOT_UNIQUE".to_owned());
    }
    if !inventory.complete {
        blockers.push("INVENTORY_INCOMPLETE".to_owned());
    }
    if env_mods_paths_set {
        blockers.push("UE4SS_MODS_PATHS_ENVIRONMENT_SET".to_owned());
    }
    for official in [
        "Mods\\NativeMods\\UE4SS",
        "Pal\\Binaries\\Win64\\Mods\\NativeMods\\UE4SS",
    ] {
        if let Ok(relative) = crate::app_metadata::safe_relative(official) {
            if exists_no_follow(&root.join(relative)) {
                blockers.push("OFFICIAL_LOADER_UE4SS_PRESENT".to_owned());
            }
        }
    }
    if !blockers.is_empty() {
        blockers.sort();
        blockers.dedup();
        return Err(blockers);
    }
    let ue4ss_root_ref = roots[0].relative_path.replace('/', "\\");
    if !["Pal\\Binaries\\Win64\\ue4ss", "Pal\\Binaries\\Win64"]
        .iter()
        .any(|known| known.eq_ignore_ascii_case(&ue4ss_root_ref))
    {
        return Err(vec!["UE4SS_ROOT_LAYOUT_UNSUPPORTED".into()]);
    }
    let ue4ss_root =
        root.join(crate::app_metadata::safe_relative(&ue4ss_root_ref).map_err(|e| vec![e])?);
    // Upstream may load settings from the root or the legacy game-executable
    // directory; every candidate that exists must be free of redirects.
    let legacy_root = root.join("Pal").join("Binaries").join("Win64");
    let mut settings_candidates = vec![ue4ss_root.join("UE4SS-settings.ini")];
    if legacy_root != ue4ss_root {
        settings_candidates.push(legacy_root.join("UE4SS-settings.ini"));
    }
    for settings in settings_candidates {
        match crate::config_edit::read_config(&settings) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                blockers.extend(settings_blockers(&text));
            }
            Err(code) if code == "CONFIG_MISSING" => {}
            Err(code) => blockers.push(format!("UE4SS_SETTINGS_{code}")),
        }
    }
    // A `<UE4SS root>\<game root folder name>` directory becomes the upstream
    // working directory (and therefore the Mods and log location).
    if let Some(game_folder) = root.file_name() {
        if exists_no_follow(&ue4ss_root.join(game_folder)) {
            blockers.push("UE4SS_WORKING_DIRECTORY_REDIRECT".to_owned());
        }
    }
    let mods_txt_ref = format!("{ue4ss_root_ref}\\Mods\\mods.txt");
    let mods_dir: PathBuf = ue4ss_root.join("Mods");
    // The game's own environment (UE4SS_MODS_PATHS) and launch setup cannot be
    // observed from PalGuard's process, so authority requires positive evidence
    // that the most recent actual run parsed exactly this mods.txt.
    match read_log_text(&ue4ss_root.join("UE4SS.log")) {
        Ok(log) => blockers.extend(runtime_log_blockers(
            &log,
            &mods_dir.display().to_string(),
            &mods_dir.join("mods.txt").display().to_string(),
        )),
        Err(code) => blockers.push(code),
    }
    let bytes = match crate::config_edit::read_config(&mods_dir.join("mods.txt")) {
        Ok(bytes) => Some(bytes),
        Err(code) => {
            blockers.push(if code == "CONFIG_MISSING" {
                "MODS_TXT_MISSING".to_owned()
            } else {
                format!("MODS_TXT_{code}")
            });
            None
        }
    };
    let mod_dirs = match list_mod_dirs(&mods_dir) {
        Ok(dirs) => dirs,
        Err(code) => {
            blockers.push(code);
            BTreeMap::new()
        }
    };
    let parsed = match bytes.as_deref().map(parse) {
        Some(Ok(parsed)) => Some(parsed),
        Some(Err(code)) => {
            blockers.push(code);
            None
        }
        None => None,
    };
    if let Some(parsed) = &parsed {
        blockers.extend(parsed.issues());
    }
    if !blockers.is_empty() {
        blockers.sort();
        blockers.dedup();
        return Err(blockers);
    }
    Ok(Authority {
        ue4ss_root_ref,
        mods_txt_ref,
        mod_dirs,
        bytes: bytes.unwrap_or_default(),
        parsed: parsed.expect("parsed when no blockers"),
    })
}

/// Mod folder name for a Whole-MOD companion under this authority's Mods dir.
pub(crate) fn companion_mod_name(
    authority: &Authority,
    relative_path: &str,
) -> Result<String, String> {
    let prefix = format!("{}\\Mods\\", authority.ue4ss_root_ref).to_ascii_lowercase();
    let normalized = relative_path.replace('/', "\\");
    let lower = normalized.to_ascii_lowercase();
    let suffix = lower
        .strip_prefix(&prefix)
        .map(|_| &normalized[prefix.len()..])
        .ok_or_else(|| "COMPANION_OUTSIDE_AUTHORITY_ROOT".to_string())?;
    let parts = suffix.split('\\').collect::<Vec<_>>();
    let shaped = match parts.as_slice() {
        [_, folder, leaf] => {
            (folder.eq_ignore_ascii_case("Scripts") && leaf.eq_ignore_ascii_case("main.lua"))
                || (folder.eq_ignore_ascii_case("dlls")
                    && leaf.to_ascii_lowercase().ends_with(".dll"))
        }
        _ => false,
    };
    let name = parts[0];
    if !shaped || !valid_mod_name(name) || is_built_in(name) {
        return Err("COMPANION_LAYOUT_UNSUPPORTED".into());
    }
    let directory = authority
        .mod_dirs
        .get(&name.to_ascii_lowercase())
        .ok_or_else(|| "COMPANION_MOD_FOLDER_NOT_OBSERVED".to_string())?;
    if directory.enabled_txt {
        return Err(format!("ENABLED_TXT_BYPASSES_MODS_TXT:{name}"));
    }
    Ok(directory.name.clone())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EntryView {
    line_number: usize,
    name: String,
    enabled: bool,
    kind: &'static str,
    installed: bool,
    enabled_txt: bool,
    reorderable: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModsTxtView {
    status: String,
    blockers: Vec<String>,
    mods_txt_ref: Option<String>,
    entries: Vec<EntryView>,
    load_order_authority: &'static str,
}

pub(crate) fn view(result: &Result<Authority, Vec<String>>) -> ModsTxtView {
    match result {
        Err(blockers) => ModsTxtView {
            status: "BLOCKED".into(),
            blockers: blockers.clone(),
            mods_txt_ref: None,
            entries: Vec::new(),
            load_order_authority: "UE4SS_MODS_TXT_ORDER",
        },
        Ok(authority) => ModsTxtView {
            status: "AUTHORITATIVE".into(),
            blockers: Vec::new(),
            mods_txt_ref: Some(authority.mods_txt_ref.clone()),
            entries: authority
                .parsed
                .entry_order()
                .into_iter()
                .map(|(line_number, name, enabled)| {
                    let directory = authority.mod_dirs.get(&name.to_ascii_lowercase());
                    let installed = directory.is_some();
                    let enabled_txt = directory.is_some_and(|d| d.enabled_txt);
                    let kind = if name.eq_ignore_ascii_case("Keybinds") {
                        "keybinds"
                    } else if is_built_in(&name) {
                        "builtin"
                    } else {
                        "mod"
                    };
                    EntryView {
                        reorderable: kind == "mod"
                            && installed
                            && !enabled_txt
                            && valid_mod_name(&name),
                        line_number,
                        name,
                        enabled,
                        kind,
                        installed,
                        enabled_txt,
                    }
                })
                .collect(),
            load_order_authority: "UE4SS_MODS_TXT_ORDER",
        },
    }
}

/// Hard ordering constraints (before, after) that a desired order must keep.
pub(crate) fn constraint_violations(
    order: &[String],
    constraints: &[(String, String)],
) -> Vec<String> {
    let position = order
        .iter()
        .enumerate()
        .map(|(index, name)| (name.to_ascii_lowercase(), index))
        .collect::<HashMap<_, _>>();
    let mut violations = Vec::new();
    for (before, after) in constraints {
        if let (Some(b), Some(a)) = (
            position.get(&before.to_ascii_lowercase()),
            position.get(&after.to_ascii_lowercase()),
        ) {
            if b > a {
                violations.push(format!("HARD_ORDER_VIOLATION:{before}>{after}"));
            }
        }
    }
    // Cycle detection over the constraint graph.
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    for (before, after) in constraints {
        graph
            .entry(before.to_ascii_lowercase())
            .or_default()
            .push(after.to_ascii_lowercase());
    }
    fn visit(
        node: &str,
        graph: &HashMap<String, Vec<String>>,
        stack: &mut HashSet<String>,
        done: &mut HashSet<String>,
    ) -> bool {
        if stack.contains(node) {
            return true;
        }
        if done.contains(node) {
            return false;
        }
        stack.insert(node.to_owned());
        let cyclic = graph
            .get(node)
            .is_some_and(|next| next.iter().any(|n| visit(n, graph, stack, done)));
        stack.remove(node);
        done.insert(node.to_owned());
        cyclic
    }
    let mut done = HashSet::new();
    if graph
        .keys()
        .any(|node| visit(node, &graph, &mut HashSet::new(), &mut done))
    {
        violations.push("ORDER_CONSTRAINT_CYCLE".into());
    }
    violations.sort();
    violations.dedup();
    violations
}

/// Validate and apply a user-selected order to a copy of mods.txt.
pub(crate) fn plan_reorder(
    authority: &Authority,
    desired: &[String],
    constraints: &[(String, String)],
) -> Result<Vec<u8>, Vec<String>> {
    let mut blockers = Vec::new();
    if desired.len() < 2 || desired.len() > MAX_REORDER {
        blockers.push("REORDER_SELECTION_SIZE_INVALID".to_owned());
    }
    let mut seen = HashSet::new();
    for name in desired {
        if !seen.insert(name.to_ascii_lowercase()) {
            blockers.push(format!("REORDER_DUPLICATE_SELECTION:{name}"));
            continue;
        }
        if !valid_mod_name(name) || is_built_in(name) {
            blockers.push(format!("REORDER_ENTRY_NOT_REORDERABLE:{name}"));
            continue;
        }
        match authority.mod_dirs.get(&name.to_ascii_lowercase()) {
            None => blockers.push(format!("REORDER_MOD_FOLDER_NOT_OBSERVED:{name}")),
            Some(directory) if directory.enabled_txt => {
                blockers.push(format!("ENABLED_TXT_BYPASSES_MODS_TXT:{name}"))
            }
            Some(_) => {}
        }
        if authority.parsed.entry_index(name).len() != 1 {
            blockers.push(format!("MODS_TXT_ENTRY_MISSING:{name}"));
        }
    }
    blockers.extend(constraint_violations(desired, constraints));
    if !blockers.is_empty() {
        blockers.sort();
        blockers.dedup();
        return Err(blockers);
    }
    let mut next = authority.parsed.clone();
    next.reorder(desired).map_err(|code| vec![code])?;
    Ok(next.serialize())
}

pub(crate) fn digest(parts: &[&str]) -> String {
    sha256_hex(parts.join("\u{1f}").as_bytes())
}

// ---------------------------------------------------------------------------
// Commands: read view, load-order preview/apply, config-edit recovery.

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ModsTxtRequest {
    candidate_root: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct LoadOrderRequest {
    candidate_root: String,
    desired_order: Vec<String>,
    #[serde(default)]
    approval_digest: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LoadOrderPreview {
    status: String,
    blockers: Vec<String>,
    mods_txt_ref: Option<String>,
    before_order: Vec<String>,
    after_order: Vec<String>,
    backup_targets: Vec<String>,
    approval_digest: Option<String>,
    restart_required: bool,
}

pub(crate) fn fresh_authority(
    candidate_root: &str,
) -> Result<(Result<Authority, Vec<String>>, Option<String>), String> {
    let scan = crate::scan_steam_client(crate::ScanRequest {
        candidate_root: candidate_root.to_owned(),
    })?;
    let root_identity = crate::transaction::open_verified_directory(Path::new(candidate_root))
        .ok()
        .map(|(_, identity)| crate::transaction::identity_string(&identity));
    let env_set = std::env::var_os("UE4SS_MODS_PATHS").is_some_and(|value| !value.is_empty());
    let mut authority = resolve(Path::new(candidate_root), &scan.inventory, env_set);
    if !scan.complete {
        authority = Err(match authority {
            Ok(_) => vec!["INVENTORY_INCOMPLETE".into()],
            Err(mut blockers) => {
                blockers.push("INVENTORY_INCOMPLETE".into());
                blockers
            }
        });
    }
    Ok((authority, root_identity))
}

#[tauri::command(rename = "read_ue4ss_mods_txt")]
pub(crate) fn read_ue4ss_mods_txt_command(request: ModsTxtRequest) -> Result<ModsTxtView, String> {
    let (authority, _) = fresh_authority(&request.candidate_root)?;
    Ok(view(&authority))
}

fn names(parsed: &ModsTxt) -> Vec<String> {
    parsed
        .entry_order()
        .into_iter()
        .map(|(_, name, _)| name)
        .collect()
}

fn build_load_order_preview(
    candidate_root: &str,
    authority: &Result<Authority, Vec<String>>,
    root_identity: Option<&str>,
    desired: &[String],
) -> LoadOrderPreview {
    let blocked = |blockers: Vec<String>| LoadOrderPreview {
        status: "BLOCKED".into(),
        blockers,
        mods_txt_ref: None,
        before_order: Vec::new(),
        after_order: Vec::new(),
        backup_targets: Vec::new(),
        approval_digest: None,
        restart_required: false,
    };
    let authority = match authority {
        Ok(authority) => authority,
        Err(blockers) => return blocked(blockers.clone()),
    };
    let Some(root_identity) = root_identity else {
        return blocked(vec!["ROOT_IDENTITY_UNVERIFIED".into()]);
    };
    // No backend evidence currently yields hard mod-to-mod ordering; the
    // constraint check stays in place for when such evidence exists.
    let after = match plan_reorder(authority, desired, &[]) {
        Ok(after) => after,
        Err(blockers) => return blocked(blockers),
    };
    let after_parsed = parse(&after).expect("serialized mods.txt parses");
    let before_order = names(&authority.parsed);
    let after_order = names(&after_parsed);
    if after == authority.bytes {
        let mut preview = blocked(vec!["NO_CHANGE".into()]);
        preview.status = "NO_CHANGE".into();
        return preview;
    }
    LoadOrderPreview {
        status: "READY".into(),
        blockers: Vec::new(),
        mods_txt_ref: Some(authority.mods_txt_ref.clone()),
        before_order,
        after_order,
        backup_targets: vec![authority.mods_txt_ref.clone()],
        approval_digest: Some(digest(&[
            "ue4ss-load-order",
            candidate_root,
            root_identity,
            &authority.mods_txt_ref,
            &sha256_hex(&authority.bytes),
            &sha256_hex(&after),
        ])),
        restart_required: true,
    }
}

#[tauri::command(rename = "prepare_ue4ss_load_order")]
pub(crate) fn prepare_ue4ss_load_order_command(
    request: LoadOrderRequest,
) -> Result<LoadOrderPreview, String> {
    let (authority, identity) = fresh_authority(&request.candidate_root)?;
    Ok(build_load_order_preview(
        &request.candidate_root,
        &authority,
        identity.as_deref(),
        &request.desired_order,
    ))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfigEditResult {
    pub(crate) status: String,
    pub(crate) operation_id: Option<String>,
    pub(crate) blockers: Vec<String>,
    pub(crate) restart_required: bool,
}

pub(crate) fn blocked_result(blockers: Vec<String>) -> ConfigEditResult {
    ConfigEditResult {
        status: "BLOCKED".into(),
        operation_id: None,
        blockers,
        restart_required: false,
    }
}

/// Shared write gates: game/server stopped, no unfinished PalGuard transaction.
pub(crate) fn write_gates(state: &Path) -> Vec<String> {
    let mut blockers = Vec::new();
    if let Some(blocker) = crate::manual_pak_write::process_blocker() {
        blockers.push(blocker);
    }
    if crate::manual_pak_write::real_recovery_blocks_new_operation(state) {
        blockers.push("UNFINISHED_TRANSACTION_RECOVERY_REQUIRED".into());
    }
    blockers
}

#[tauri::command(rename = "execute_ue4ss_load_order")]
pub(crate) fn execute_ue4ss_load_order_command<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    request: LoadOrderRequest,
) -> Result<ConfigEditResult, String> {
    let (authority, identity) = fresh_authority(&request.candidate_root)?;
    let preview = build_load_order_preview(
        &request.candidate_root,
        &authority,
        identity.as_deref(),
        &request.desired_order,
    );
    if preview.status != "READY" {
        return Ok(blocked_result(preview.blockers));
    }
    if request.approval_digest.is_none() || request.approval_digest != preview.approval_digest {
        return Ok(blocked_result(vec!["APPROVAL_STALE_OR_MISSING".into()]));
    }
    let state = crate::manual_pak_write::transaction_state_directory(&app)?;
    let gates = write_gates(&state);
    if !gates.is_empty() {
        return Ok(blocked_result(gates));
    }
    let Ok(authority) = authority else {
        return Ok(blocked_result(vec!["UE4SS_AUTHORITY_UNAVAILABLE".into()]));
    };
    let after = plan_reorder(&authority, &request.desired_order, &[]).map_err(|b| b.join(","))?;
    match crate::config_edit::apply(
        &state,
        "ue4ss-load-order",
        &request.candidate_root,
        &authority.mods_txt_ref,
        &authority.bytes,
        &after,
        None,
    ) {
        Ok(record) => {
            crate::config_edit::commit(&state, &record.operation_id)?;
            Ok(ConfigEditResult {
                status: "COMMITTED".into(),
                operation_id: Some(record.operation_id),
                blockers: Vec::new(),
                restart_required: true,
            })
        }
        Err(code) => Ok(blocked_result(vec![code])),
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecoveryEntry {
    operation_id: String,
    kind: String,
    target_ref: String,
    phase: String,
    linked_pak: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecoveryList {
    status: String,
    entries: Vec<RecoveryEntry>,
}

#[tauri::command(rename = "discover_config_edit_recovery")]
pub(crate) fn discover_config_edit_recovery_command<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<RecoveryList, String> {
    let Some(state) = crate::manual_pak_write::existing_transaction_state_directory(&app)? else {
        return Ok(RecoveryList {
            status: "NONE".into(),
            entries: Vec::new(),
        });
    };
    Ok(match crate::config_edit::unfinished(&state) {
        Ok(records) => RecoveryList {
            status: if records.is_empty() {
                "NONE"
            } else {
                "RECOVERY_REQUIRED"
            }
            .into(),
            entries: records
                .into_iter()
                .map(|record| RecoveryEntry {
                    linked_pak: record.linked_pak.is_some(),
                    operation_id: record.operation_id,
                    kind: record.kind,
                    target_ref: record.target_ref,
                    phase: record.phase,
                })
                .collect(),
        },
        Err(code) => RecoveryList {
            status: code,
            entries: Vec::new(),
        },
    })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct RecoverRequest {
    operation_id: String,
    approved: bool,
}

#[tauri::command(rename = "recover_config_edit")]
pub(crate) fn recover_config_edit_command<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    request: RecoverRequest,
) -> Result<ConfigEditResult, String> {
    if !request.approved {
        return Ok(blocked_result(vec!["APPROVAL_REQUIRED".into()]));
    }
    if let Some(blocker) = crate::manual_pak_write::process_blocker() {
        return Ok(blocked_result(vec![blocker]));
    }
    let state = crate::manual_pak_write::transaction_state_directory(&app)?;
    match crate::config_edit::recover(&state, &request.operation_id) {
        Ok(phase) => Ok(ConfigEditResult {
            status: phase.to_ascii_uppercase().replace('-', "_"),
            operation_id: Some(request.operation_id),
            blockers: Vec::new(),
            restart_required: true,
        }),
        Err(code) => Ok(blocked_result(vec![code])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{DetectorResult, DetectorStatus, InventoryItem};

    const DEFAULT: &str = "CheatManagerEnablerMod : 1\r\nActorDumperMod : 0\r\nConsoleCommandsMod : 1\r\nBPModLoaderMod : 1\r\nAlpha : 1\r\nBeta : 0\r\nGamma : 1\r\n\r\n\r\n; Built-in keybinds, do not move up!\r\nKeybinds : 1\r\n";

    #[test]
    fn parser_mirrors_upstream_rules_and_round_trips_exactly() {
        let parsed = parse(DEFAULT.as_bytes()).unwrap();
        assert_eq!(parsed.serialize(), DEFAULT.as_bytes());
        assert!(parsed.issues().is_empty());
        assert_eq!(parsed.enabled("beta"), Some(false));
        assert_eq!(
            parse(b"A:1\n").unwrap().lines[0].kind,
            LineKind::Ignored,
            "length <= 4 ignored"
        );
        assert_eq!(
            parse(b"; X : 1\n").unwrap().lines[0].kind,
            LineKind::Comment
        );
        let bom = b"\xEF\xBB\xBFAlpha : 1\n";
        assert_eq!(parse(bom).unwrap().serialize(), bom);
        assert!(parse(b"\xFF\xFE").is_err());
        assert_eq!(
            parse(b"        \n").unwrap().lines[0].kind,
            LineKind::Ignored
        );
    }

    #[test]
    fn duplicates_and_malformed_lines_are_reported() {
        let parsed =
            parse(b"Alpha : 1\nalpha : 0\nBroken line\nTabbed\t: 1\nMulti : 1 : 0\nOdd : yes\n")
                .unwrap();
        let issues = parsed.issues();
        assert!(issues
            .iter()
            .any(|i| i.starts_with("MODS_TXT_DUPLICATE_ENTRY")));
        assert_eq!(
            issues
                .iter()
                .filter(|i| i.starts_with("MODS_TXT_MALFORMED_LINE"))
                .count(),
            4
        );
    }

    #[test]
    fn set_enabled_edits_one_line_and_inserts_above_keybinds() {
        let mut parsed = parse(DEFAULT.as_bytes()).unwrap();
        assert!(parsed.set_enabled("Alpha", false).unwrap());
        assert!(!parsed.set_enabled("Alpha", false).unwrap(), "idempotent");
        assert!(parsed.set_enabled("Delta", true).unwrap());
        assert!(
            !parsed.set_enabled("Absent", false).unwrap(),
            "absent + disable is a no-op"
        );
        let text = String::from_utf8(parsed.serialize()).unwrap();
        assert!(text.contains("Alpha : 0\r\n"));
        let delta = text.find("Delta : 1\r\n").unwrap();
        assert!(delta < text.find("Keybinds : 1").unwrap());
        assert!(text.contains("; Built-in keybinds, do not move up!"));
        assert_eq!(text.lines().count(), DEFAULT.lines().count() + 1);
        let mut no_trailing = parse(b"Alpha : 1").unwrap();
        no_trailing.set_enabled("Beta", true).unwrap();
        assert_eq!(no_trailing.serialize(), b"Alpha : 1\r\nBeta : 1\r\n");
    }

    #[test]
    fn reorder_permutes_only_selected_slots() {
        let mut parsed = parse(DEFAULT.as_bytes()).unwrap();
        parsed.reorder(&["Gamma".into(), "Alpha".into()]).unwrap();
        let order = parsed
            .entry_order()
            .into_iter()
            .map(|(_, n, _)| n)
            .collect::<Vec<_>>();
        assert_eq!(
            order,
            vec![
                "CheatManagerEnablerMod",
                "ActorDumperMod",
                "ConsoleCommandsMod",
                "BPModLoaderMod",
                "Gamma",
                "Beta",
                "Alpha",
                "Keybinds"
            ]
        );
        assert!(String::from_utf8(parsed.serialize())
            .unwrap()
            .ends_with("; Built-in keybinds, do not move up!\r\nKeybinds : 1\r\n"));
    }

    fn authority(text: &str, dirs: &[(&str, bool)]) -> Authority {
        Authority {
            ue4ss_root_ref: "Pal\\Binaries\\Win64\\ue4ss".into(),
            mods_txt_ref: "Pal\\Binaries\\Win64\\ue4ss\\Mods\\mods.txt".into(),
            mod_dirs: dirs
                .iter()
                .map(|(name, enabled_txt)| {
                    (
                        name.to_ascii_lowercase(),
                        ModDirectory {
                            name: (*name).into(),
                            enabled_txt: *enabled_txt,
                            lua: true,
                            dlls: false,
                        },
                    )
                })
                .collect(),
            bytes: text.as_bytes().to_vec(),
            parsed: parse(text.as_bytes()).unwrap(),
        }
    }

    #[test]
    fn reorder_plan_blocks_builtins_unknown_bypass_and_cycles() {
        let auth = authority(
            DEFAULT,
            &[("Alpha", false), ("Beta", false), ("Gamma", true)],
        );
        assert!(plan_reorder(&auth, &["Beta".into(), "Alpha".into()], &[]).is_ok());
        let blocked = plan_reorder(&auth, &["Keybinds".into(), "Alpha".into()], &[]).unwrap_err();
        assert!(blocked
            .iter()
            .any(|b| b.starts_with("REORDER_ENTRY_NOT_REORDERABLE")));
        let bypass = plan_reorder(&auth, &["Gamma".into(), "Alpha".into()], &[]).unwrap_err();
        assert!(bypass
            .iter()
            .any(|b| b.starts_with("ENABLED_TXT_BYPASSES_MODS_TXT")));
        let unknown = plan_reorder(&auth, &["Zeta".into(), "Alpha".into()], &[]).unwrap_err();
        assert!(unknown
            .iter()
            .any(|b| b.starts_with("REORDER_MOD_FOLDER_NOT_OBSERVED")));
        let hard = plan_reorder(
            &auth,
            &["Beta".into(), "Alpha".into()],
            &[("Alpha".into(), "Beta".into())],
        )
        .unwrap_err();
        assert!(hard.iter().any(|b| b.starts_with("HARD_ORDER_VIOLATION")));
        let cycle = constraint_violations(
            &["A".into(), "B".into()],
            &[("A".into(), "B".into()), ("B".into(), "A".into())],
        );
        assert!(cycle.contains(&"ORDER_CONSTRAINT_CYCLE".to_owned()));
    }

    #[test]
    fn runtime_log_is_required_positive_evidence() {
        let dir = "C:\\P\\Pal\\Binaries\\Win64\\ue4ss\\Mods";
        let txt = "C:\\P\\Pal\\Binaries\\Win64\\ue4ss\\Mods\\mods.txt";
        let good = format!("mods directories: \n[0] {dir}\n\nStarting mods (from mods.txt ({txt}) load order)...\n");
        assert!(runtime_log_blockers(&good, dir, txt).is_empty());
        // Case, separators, and the long-path prefix are normalized.
        let variant = "[09:00:00] mods directories: \n[09:00:00] [0] \\\\?\\c:/p/pal/binaries/win64/ue4ss/mods/\n[09:00:01] Starting mods (from mods.txt (c:/P/Pal/Binaries/Win64/ue4ss/Mods/mods.txt) load order)...\n";
        assert!(
            runtime_log_blockers(variant, dir, txt).is_empty(),
            "{:?}",
            runtime_log_blockers(variant, dir, txt)
        );
        let env = format!("Environment variable 'UE4SS_MODS_PATHS' present, adding 'Mods' path overrides: D:\\X\n{good}");
        assert!(runtime_log_blockers(&env, dir, txt)
            .contains(&"UE4SS_MODS_PATHS_ACTIVE_IN_LAST_RUN".to_owned()));
        let two = format!("mods directories: \n[0] {dir}\n[1] D:\\Shared\\Mods\n\nStarting mods (from mods.txt ({txt}) load order)...\n");
        assert!(runtime_log_blockers(&two, dir, txt)
            .contains(&"MULTIPLE_MODS_DIRECTORIES_IN_LAST_RUN".to_owned()));
        let other = "mods directories: \n[0] D:\\Other\\Mods\n\nStarting mods (from mods.txt (D:\\Other\\Mods\\mods.txt) load order)...\n";
        let blockers = runtime_log_blockers(other, dir, txt);
        assert!(blockers.contains(&"LAST_RUN_MODS_DIRECTORY_MISMATCH".to_owned()));
        assert!(blockers.contains(&"LAST_RUN_MODS_TXT_MISMATCH".to_owned()));
        let controlling = format!("{good}Using controlling mods.txt from: D:\\List\\mods.txt\n");
        assert!(runtime_log_blockers(&controlling, dir, txt)
            .contains(&"CONTROLLING_MODS_TXT_REDIRECT".to_owned()));
        // Builds that do not log the parsed path give no proof.
        let old_format = format!(
            "mods directories: \n[0] {dir}\n\nStarting mods (from mods.txt load order)...\n"
        );
        assert!(runtime_log_blockers(&old_format, dir, txt)
            .contains(&"UE4SS_LOG_EVIDENCE_INCOMPLETE".to_owned()));
        assert!(runtime_log_blockers("", dir, txt)
            .contains(&"UE4SS_LOG_EVIDENCE_INCOMPLETE".to_owned()));
    }

    #[test]
    fn settings_redirects_block_single_file_authority() {
        assert_eq!(
            settings_blockers("[Overrides]\nModsFolderPath = D:/Elsewhere\n"),
            vec!["MODS_FOLDER_PATH_REDIRECT"]
        );
        assert!(settings_blockers("[Overrides]\nModsFolderPath =\n").is_empty());
        assert!(settings_blockers("[Overrides]\nControllingModsTxt =\n").is_empty());
        assert_eq!(
            settings_blockers("[Overrides]\nControllingModsTxt = ../x/mods.txt\n"),
            vec!["CONTROLLING_MODS_TXT_REDIRECT"]
        );
        assert_eq!(
            settings_blockers("[Overrides]\n+ModsFolderPaths = ../Shared\n"),
            vec!["MULTIPLE_MODS_DIRECTORIES"]
        );
        assert!(settings_blockers("; +ModsFolderPaths = x\n").is_empty());
    }

    fn fixture_root(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!(
            "palguard-modstxt-{name}-{}",
            crate::config_edit::new_operation_id("t")
        ));
        fs::create_dir_all(base.join("Pal/Binaries/Win64/ue4ss/Mods/Alpha/Scripts")).unwrap();
        fs::write(
            base.join("Pal/Binaries/Win64/ue4ss/Mods/Alpha/Scripts/main.lua"),
            b"--",
        )
        .unwrap();
        fs::create_dir_all(base.join("Pal/Binaries/Win64/ue4ss/Mods/Beta/dlls")).unwrap();
        fs::write(base.join("Pal/Binaries/Win64/ue4ss/Mods/mods.txt"), DEFAULT).unwrap();
        fs::write(
            base.join("Pal/Binaries/Win64/ue4ss/UE4SS.log"),
            last_run_log(&base),
        )
        .unwrap();
        base
    }

    fn last_run_log(base: &Path) -> String {
        let mods = base.join("Pal/Binaries/Win64/ue4ss/Mods");
        format!(
            "[12:00:00.001] mods directories: \n[12:00:00.002] [0] {}\n\n[12:00:01.000] Starting mods (from mods.txt ({}) load order)...\n[12:00:02.000] Starting mods (from mods.txt ({}) load order)...\n",
            mods.display(),
            mods.join("mods.txt").display(),
            mods.join("mods.txt").display()
        )
    }

    fn ue4ss_inventory() -> InventoryResult {
        InventoryResult {
            complete: true,
            items: vec![InventoryItem {
                id: "ue4ss:root".into(),
                technology_candidate: "ue4ss".into(),
                relative_path: "Pal\\Binaries\\Win64\\ue4ss".into(),
                kind: "directory".into(),
                validation_state: "observed".into(),
                evidence_summary: "x".into(),
                diagnostics: vec![],
            }],
            diagnostics: vec![],
            detectors: vec![DetectorResult {
                detector: "ue4ss".into(),
                status: DetectorStatus::Complete,
                items: vec![],
                diagnostics: vec![],
            }],
            relationships: vec![],
        }
    }

    #[test]
    fn resolve_requires_single_local_authority() {
        let root = fixture_root("resolve");
        let auth = resolve(&root, &ue4ss_inventory(), false).unwrap();
        assert!(auth.mod_dirs.contains_key("alpha") && auth.mod_dirs["beta"].dlls);
        assert_eq!(
            companion_mod_name(
                &auth,
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Alpha\\Scripts\\main.lua"
            )
            .unwrap(),
            "Alpha"
        );
        assert_eq!(
            companion_mod_name(
                &auth,
                "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Beta\\dlls\\main.dll"
            )
            .unwrap(),
            "Beta"
        );
        assert!(companion_mod_name(
            &auth,
            "Pal\\Binaries\\Win64\\Mods\\Alpha\\Scripts\\main.lua"
        )
        .is_err());

        let log = root.join("Pal/Binaries/Win64/ue4ss/UE4SS.log");
        fs::remove_file(&log).unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false)
            .unwrap_err()
            .contains(&"UE4SS_LOG_MISSING".to_owned()));
        fs::write(&log, "mods directories: \n[0] D:\\Other\\Mods\n\nStarting mods (from mods.txt (D:\\Other\\Mods\\mods.txt) load order)...\n").unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false)
            .unwrap_err()
            .contains(&"LAST_RUN_MODS_TXT_MISMATCH".to_owned()));
        fs::write(&log, last_run_log(&root)).unwrap();
        let game_dir = root
            .join("Pal/Binaries/Win64/ue4ss")
            .join(root.file_name().unwrap());
        fs::create_dir_all(&game_dir).unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false)
            .unwrap_err()
            .contains(&"UE4SS_WORKING_DIRECTORY_REDIRECT".to_owned()));
        fs::remove_dir_all(&game_dir).unwrap();
        fs::write(
            root.join("Pal/Binaries/Win64/UE4SS-settings.ini"),
            "[Overrides]\nModsFolderPath = D:/X\n",
        )
        .unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false)
            .unwrap_err()
            .contains(&"MODS_FOLDER_PATH_REDIRECT".to_owned()));
        fs::remove_file(root.join("Pal/Binaries/Win64/UE4SS-settings.ini")).unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false).is_ok());
        assert!(resolve(&root, &ue4ss_inventory(), true)
            .unwrap_err()
            .contains(&"UE4SS_MODS_PATHS_ENVIRONMENT_SET".to_owned()));
        fs::write(
            root.join("Pal/Binaries/Win64/ue4ss/UE4SS-settings.ini"),
            "[Overrides]\nControllingModsTxt = C:/x/mods.txt\n",
        )
        .unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false)
            .unwrap_err()
            .contains(&"CONTROLLING_MODS_TXT_REDIRECT".to_owned()));
        fs::remove_file(root.join("Pal/Binaries/Win64/ue4ss/UE4SS-settings.ini")).unwrap();
        fs::write(
            root.join("Pal/Binaries/Win64/ue4ss/Mods/Alpha/enabled.txt"),
            b"",
        )
        .unwrap();
        let auth = resolve(&root, &ue4ss_inventory(), false).unwrap();
        assert!(companion_mod_name(
            &auth,
            "Pal\\Binaries\\Win64\\ue4ss\\Mods\\Alpha\\Scripts\\main.lua"
        )
        .unwrap_err()
        .starts_with("ENABLED_TXT_BYPASSES_MODS_TXT"));
        fs::create_dir_all(root.join("Mods/NativeMods/UE4SS")).unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false)
            .unwrap_err()
            .contains(&"OFFICIAL_LOADER_UE4SS_PRESENT".to_owned()));
        fs::remove_dir_all(root.join("Mods")).unwrap();
        fs::write(
            root.join("Pal/Binaries/Win64/ue4ss/Mods/mods.txt"),
            "Alpha : 1\nAlpha : 0\n",
        )
        .unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false)
            .unwrap_err()
            .iter()
            .any(|b| b.starts_with("MODS_TXT_DUPLICATE_ENTRY")));
        fs::remove_file(root.join("Pal/Binaries/Win64/ue4ss/Mods/mods.txt")).unwrap();
        assert!(resolve(&root, &ue4ss_inventory(), false)
            .unwrap_err()
            .contains(&"MODS_TXT_MISSING".to_owned()));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn load_order_preview_is_digest_bound_and_requires_identity() {
        let auth = Ok(authority(DEFAULT, &[("Alpha", false), ("Gamma", false)]));
        let ready = build_load_order_preview(
            "C:\\P",
            &auth,
            Some("id"),
            &["Gamma".into(), "Alpha".into()],
        );
        assert_eq!(ready.status, "READY");
        assert!(ready.approval_digest.is_some() && ready.restart_required);
        let same = build_load_order_preview(
            "C:\\P",
            &auth,
            Some("id"),
            &["Alpha".into(), "Gamma".into()],
        );
        assert_eq!(same.status, "NO_CHANGE");
        assert_eq!(
            build_load_order_preview("C:\\P", &auth, None, &["Gamma".into(), "Alpha".into()])
                .blockers,
            vec!["ROOT_IDENTITY_UNVERIFIED".to_owned()]
        );
        let other = build_load_order_preview(
            "C:\\P",
            &auth,
            Some("other"),
            &["Gamma".into(), "Alpha".into()],
        );
        assert_ne!(
            ready.approval_digest, other.approval_digest,
            "root switch changes the digest"
        );
    }
}
