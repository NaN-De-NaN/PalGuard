//! Journaled, verified replacement of one small text configuration file
//! (UE4SS `Mods\mods.txt`, dedicated-server `Mods\PalModSettings.ini`).
//!
//! Contract: compare-before-write -> verified backup -> verified temp file ->
//! drift re-check -> replace -> verify -> commit, or restore from the verified
//! backup. An unprovable restore leaves the journal `recovery-required`, which
//! blocks every other PalGuard write through the shared interlock.

use crate::app_metadata::sha256_hex;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub(crate) const STATE_NAMESPACE: &str = "config-edit-v1";
pub(crate) const MAX_CONFIG_BYTES: u64 = 256 * 1024;
const RECORD_VERSION: &str = "palguard-config-edit-v1";
const MAX_RECORDS: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct LinkedPak {
    pub(crate) source_ref: String,
    pub(crate) destination_ref: String,
    pub(crate) sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ConfigEditRecord {
    pub(crate) version: String,
    pub(crate) operation_id: String,
    pub(crate) kind: String,
    pub(crate) root: String,
    pub(crate) target_ref: String,
    pub(crate) before_sha256: String,
    pub(crate) after_sha256: String,
    pub(crate) linked_pak: Option<LinkedPak>,
    pub(crate) phase: String,
}

fn valid_operation_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

pub(crate) fn new_operation_id(kind: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    format!(
        "{kind}-{nanos:x}-{}",
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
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

/// Bounded, no-follow read of the target config with its ancestor chain held.
pub(crate) fn read_config(path: &Path) -> Result<Vec<u8>, String> {
    let parent = path
        .parent()
        .ok_or_else(|| "CONFIG_PATH_UNSAFE".to_string())?;
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !is_link(&metadata) => {}
        Ok(_) => return Err("CONFIG_PATH_UNSAFE".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err("CONFIG_MISSING".into())
        }
        Err(_) => return Err("CONFIG_UNREADABLE".into()),
    }
    let _lock = crate::transaction::lock_directories(&[parent])
        .map_err(|_| "CONFIG_PATH_UNSAFE".to_string())?;
    crate::transaction::read_only_bounded(path, MAX_CONFIG_BYTES)
        .map_err(|_| "CONFIG_UNREADABLE".to_string())
}

fn write_new_verified(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| "CONFIG_TEMP_WRITE_FAILED".to_string())?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| "CONFIG_TEMP_WRITE_FAILED".to_string())?;
    drop(file);
    let written = crate::transaction::read_only_bounded(path, MAX_CONFIG_BYTES)
        .map_err(|_| "CONFIG_TEMP_VERIFY_FAILED".to_string())?;
    if written != bytes {
        return Err("CONFIG_TEMP_VERIFY_FAILED".into());
    }
    Ok(())
}

fn operation_dir(state: &Path, operation_id: &str) -> PathBuf {
    state.join(STATE_NAMESPACE).join(operation_id)
}

fn save_record(dir: &Path, record: &ConfigEditRecord) -> Result<(), String> {
    let bytes =
        serde_json::to_vec_pretty(record).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    let next = dir.join("journal.json.next");
    let _ = fs::remove_file(&next);
    let mut file = File::create(&next).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    drop(file);
    fs::rename(&next, dir.join("journal.json")).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())
}

pub(crate) fn load_record(dir: &Path) -> Result<ConfigEditRecord, String> {
    let bytes = crate::transaction::read_only_bounded(&dir.join("journal.json"), 64 * 1024)
        .map_err(|_| "JOURNAL_CORRUPT".to_string())?;
    let record: ConfigEditRecord =
        serde_json::from_slice(&bytes).map_err(|_| "JOURNAL_CORRUPT".to_string())?;
    let valid_phase = matches!(
        record.phase.as_str(),
        "prepared"
            | "backed-up"
            | "applied"
            | "verified"
            | "committed"
            | "rolled-back"
            | "recovery-required"
    );
    if record.version != RECORD_VERSION
        || !valid_operation_id(&record.operation_id)
        || dir.file_name().and_then(|name| name.to_str()) != Some(record.operation_id.as_str())
        || !valid_phase
    {
        return Err("JOURNAL_CORRUPT".into());
    }
    Ok(record)
}

fn target_path(record: &ConfigEditRecord) -> Result<PathBuf, String> {
    Ok(Path::new(&record.root).join(crate::app_metadata::safe_relative(&record.target_ref)?))
}

fn replace_with(target: &Path, bytes: &[u8], operation_id: &str) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| "CONFIG_PATH_UNSAFE".to_string())?;
    let name = target
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "CONFIG_PATH_UNSAFE".to_string())?;
    let temp = parent.join(format!("{name}.palguard-{operation_id}.tmp"));
    write_new_verified(&temp, bytes).inspect_err(|_| {
        // Only the temp file this operation created is ever removed.
        let _ = fs::remove_file(&temp);
    })?;
    fs::rename(&temp, target).map_err(|_| {
        let _ = fs::remove_file(&temp);
        "CONFIG_REPLACE_FAILED".to_string()
    })
}

/// Apply a prepared edit. `before` must be the exact bytes the plan was
/// computed from; any drift aborts before the target is touched.
pub(crate) fn apply(
    state: &Path,
    kind: &str,
    root: &str,
    target_ref: &str,
    before: &[u8],
    after: &[u8],
    linked_pak: Option<LinkedPak>,
) -> Result<ConfigEditRecord, String> {
    if after.len() as u64 > MAX_CONFIG_BYTES {
        return Err("CONFIG_TOO_LARGE".into());
    }
    let target = Path::new(root).join(crate::app_metadata::safe_relative(target_ref)?);
    // Hold the target's directory chain for the whole apply so it cannot be
    // swapped for a link between the drift check, replace, and verify.
    let parent = target
        .parent()
        .ok_or_else(|| "CONFIG_PATH_UNSAFE".to_string())?;
    let _held = crate::transaction::lock_directories(&[parent])
        .map_err(|_| "CONFIG_PATH_UNSAFE".to_string())?;
    let current = read_config(&target)?;
    if current != before {
        return Err("CONFIG_CHANGED_SINCE_PREVIEW".into());
    }
    let namespace = state.join(STATE_NAMESPACE);
    if !namespace.exists() {
        fs::create_dir(&namespace).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    }
    let operation_id = new_operation_id(kind);
    let dir = operation_dir(state, &operation_id);
    fs::create_dir(&dir).map_err(|_| "JOURNAL_WRITE_FAILED".to_string())?;
    let mut record = ConfigEditRecord {
        version: RECORD_VERSION.into(),
        operation_id: operation_id.clone(),
        kind: kind.into(),
        root: root.into(),
        target_ref: target_ref.into(),
        before_sha256: sha256_hex(before),
        after_sha256: sha256_hex(after),
        linked_pak,
        phase: "prepared".into(),
    };
    save_record(&dir, &record)?;
    write_new_verified(&dir.join("backup.bin"), before)?;
    write_new_verified(&dir.join("after.bin"), after)?;
    record.phase = "backed-up".into();
    save_record(&dir, &record)?;
    // Drift re-check immediately before replacement.
    if read_config(&target)? != before {
        record.phase = "rolled-back".into();
        save_record(&dir, &record)?;
        return Err("CONFIG_CHANGED_SINCE_PREVIEW".into());
    }
    record.phase = "applied".into();
    save_record(&dir, &record)?;
    let applied = replace_with(&target, after, &operation_id)
        .and_then(|_| read_config(&target))
        .map(|bytes| bytes == after);
    if applied == Ok(true) {
        record.phase = "verified".into();
        save_record(&dir, &record)?;
        return Ok(record);
    }
    rollback(state, &record.operation_id)?;
    Err("CONFIG_APPLY_FAILED_ROLLED_BACK".into())
}

/// Mark a verified edit committed (after any linked PAK step succeeded).
pub(crate) fn commit(state: &Path, operation_id: &str) -> Result<(), String> {
    let dir = operation_dir(state, operation_id);
    let mut record = load_record(&dir)?;
    if record.phase != "verified" {
        return Err("JOURNAL_PHASE_INVALID".into());
    }
    record.phase = "committed".into();
    save_record(&dir, &record)
}

/// Restore the verified backup. The target is only restored when it holds
/// exactly the bytes this operation wrote (or already holds the original).
pub(crate) fn rollback(state: &Path, operation_id: &str) -> Result<(), String> {
    let dir = operation_dir(state, operation_id);
    let mut record = load_record(&dir)?;
    let target = target_path(&record)?;
    let parent = target
        .parent()
        .ok_or_else(|| "CONFIG_PATH_UNSAFE".to_string())?;
    let _held = crate::transaction::lock_directories(&[parent])
        .map_err(|_| "CONFIG_PATH_UNSAFE".to_string())?;
    let backup = crate::transaction::read_only_bounded(&dir.join("backup.bin"), MAX_CONFIG_BYTES)
        .map_err(|_| "BACKUP_UNREADABLE".to_string())?;
    if sha256_hex(&backup) != record.before_sha256 {
        record.phase = "recovery-required".into();
        save_record(&dir, &record)?;
        return Err("BACKUP_VERIFY_FAILED".into());
    }
    let current = read_config(&target)?;
    let current_sha = sha256_hex(&current);
    if current_sha == record.after_sha256 {
        replace_with(&target, &backup, &format!("{operation_id}-restore"))?;
    } else if current_sha != record.before_sha256 {
        record.phase = "recovery-required".into();
        save_record(&dir, &record)?;
        return Err("CONFIG_DRIFT_REQUIRES_REVIEW".into());
    }
    if sha256_hex(&read_config(&target)?) != record.before_sha256 {
        record.phase = "recovery-required".into();
        save_record(&dir, &record)?;
        return Err("RESTORE_VERIFY_FAILED".into());
    }
    record.phase = "rolled-back".into();
    save_record(&dir, &record)
}

pub(crate) fn mark_recovery_required(state: &Path, operation_id: &str) -> Result<(), String> {
    let dir = operation_dir(state, operation_id);
    let mut record = load_record(&dir)?;
    record.phase = "recovery-required".into();
    save_record(&dir, &record)
}

/// Unfinished (non-terminal) edits. Unreadable journal state is an error so
/// callers fail closed.
pub(crate) fn unfinished(state: &Path) -> Result<Vec<ConfigEditRecord>, String> {
    let namespace = state.join(STATE_NAMESPACE);
    let metadata = match fs::symlink_metadata(&namespace) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err("JOURNAL_CORRUPT".into()),
    };
    if !metadata.is_dir() || is_link(&metadata) {
        return Err("JOURNAL_CORRUPT".into());
    }
    let mut found = Vec::new();
    for (index, entry) in fs::read_dir(&namespace)
        .map_err(|_| "JOURNAL_CORRUPT".to_string())?
        .enumerate()
    {
        if index >= MAX_RECORDS {
            return Err("JOURNAL_LIMIT".into());
        }
        let entry = entry.map_err(|_| "JOURNAL_CORRUPT".to_string())?;
        let record = load_record(&entry.path())?;
        if !matches!(record.phase.as_str(), "committed" | "rolled-back") {
            found.push(record);
        }
    }
    Ok(found)
}

pub(crate) fn blocks_new_operation(state: &Path) -> bool {
    !matches!(unfinished(state), Ok(records) if records.is_empty())
}

/// Recover one unfinished edit. With a linked PAK step, the final PAK state
/// decides: PAK at its destination -> commit, PAK at its source -> roll back
/// the config, anything else -> stay blocked for human review.
pub(crate) fn recover(state: &Path, operation_id: &str) -> Result<String, String> {
    if !valid_operation_id(operation_id) {
        return Err("INVALID_REQUEST".into());
    }
    let dir = operation_dir(state, operation_id);
    let mut record = load_record(&dir)?;
    if matches!(record.phase.as_str(), "committed" | "rolled-back") {
        return Ok(record.phase);
    }
    if let Some(pak) = record.linked_pak.clone() {
        let root = Path::new(&record.root);
        let at = |relative: &str| crate::app_metadata::fingerprint(root, relative);
        let destination = at(&pak.destination_ref);
        let source = at(&pak.source_ref);
        let target = target_path(&record)?;
        let config_after = sha256_hex(&read_config(&target)?) == record.after_sha256;
        match (destination, source) {
            (Ok((_, digest)), Err(missing))
                if digest == pak.sha256 && missing == "COMPONENT_MISSING" && config_after =>
            {
                record.phase = "committed".into();
                save_record(&dir, &record)?;
                return Ok(record.phase);
            }
            (Err(missing), Ok((_, digest)))
                if digest == pak.sha256 && missing == "COMPONENT_MISSING" => {}
            _ => return Err("LINKED_PAK_STATE_REQUIRES_REVIEW".into()),
        }
    }
    rollback(state, operation_id)?;
    Ok("rolled-back".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> (PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!(
            "palguard-config-{name}-{}-{}",
            std::process::id(),
            new_operation_id("t")
        ));
        let root = base.join("root");
        let state = base.join("state");
        fs::create_dir_all(root.join("Mods")).unwrap();
        fs::create_dir_all(&state).unwrap();
        (root, state)
    }

    #[test]
    fn apply_verifies_commits_and_preserves_backup() {
        let (root, state) = temp("apply");
        fs::write(root.join("Mods/mods.txt"), b"A : 1\r\n").unwrap();
        let record = apply(
            &state,
            "t",
            root.to_str().unwrap(),
            "Mods\\mods.txt",
            b"A : 1\r\n",
            b"A : 0\r\n",
            None,
        )
        .unwrap();
        assert_eq!(fs::read(root.join("Mods/mods.txt")).unwrap(), b"A : 0\r\n");
        assert!(
            blocks_new_operation(&state),
            "verified but uncommitted blocks"
        );
        commit(&state, &record.operation_id).unwrap();
        assert!(!blocks_new_operation(&state));
        assert_eq!(
            fs::read(operation_dir(&state, &record.operation_id).join("backup.bin")).unwrap(),
            b"A : 1\r\n"
        );
        assert!(
            fs::read_dir(root.join("Mods")).unwrap().count() == 1,
            "no temp residue"
        );
    }

    #[test]
    fn stale_preview_and_drift_are_rejected_without_touching_target() {
        let (root, state) = temp("stale");
        fs::write(root.join("Mods/mods.txt"), b"B : 1\n").unwrap();
        let error = apply(
            &state,
            "t",
            root.to_str().unwrap(),
            "Mods\\mods.txt",
            b"A : 1\n",
            b"A : 0\n",
            None,
        )
        .unwrap_err();
        assert_eq!(error, "CONFIG_CHANGED_SINCE_PREVIEW");
        assert_eq!(fs::read(root.join("Mods/mods.txt")).unwrap(), b"B : 1\n");
        assert!(apply(&state, "t", root.to_str().unwrap(), "..\\x", b"", b"", None).is_err());
    }

    #[test]
    fn rollback_restores_and_foreign_drift_requires_review() {
        let (root, state) = temp("rollback");
        let target = root.join("Mods/mods.txt");
        fs::write(&target, b"A : 1\n").unwrap();
        let record = apply(
            &state,
            "t",
            root.to_str().unwrap(),
            "Mods\\mods.txt",
            b"A : 1\n",
            b"A : 0\n",
            None,
        )
        .unwrap();
        rollback(&state, &record.operation_id).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"A : 1\n");
        assert!(!blocks_new_operation(&state));

        let second = apply(
            &state,
            "t",
            root.to_str().unwrap(),
            "Mods\\mods.txt",
            b"A : 1\n",
            b"A : 0\n",
            None,
        )
        .unwrap();
        fs::write(&target, b"someone else\n").unwrap();
        assert_eq!(
            rollback(&state, &second.operation_id).unwrap_err(),
            "CONFIG_DRIFT_REQUIRES_REVIEW"
        );
        assert_eq!(
            fs::read(&target).unwrap(),
            b"someone else\n",
            "foreign content preserved"
        );
        assert!(blocks_new_operation(&state));
    }

    #[test]
    fn linked_pak_recovery_commits_or_rolls_back_by_observed_pak_state() {
        let (root, state) = temp("linked");
        fs::create_dir_all(root.join("Pal/Content/Paks/LogicMods")).unwrap();
        let pak_src = "Pal\\Content\\Paks\\LogicMods\\X.pak";
        let pak_dst = "Pal\\Content\\Paks\\LogicMods\\X.pak.disabled";
        fs::write(root.join("Pal/Content/Paks/LogicMods/X.pak"), b"pak").unwrap();
        fs::write(root.join("Mods/mods.txt"), b"X : 1\n").unwrap();
        let linked = LinkedPak {
            source_ref: pak_src.into(),
            destination_ref: pak_dst.into(),
            sha256: sha256_hex(b"pak"),
        };
        let record = apply(
            &state,
            "t",
            root.to_str().unwrap(),
            "Mods\\mods.txt",
            b"X : 1\n",
            b"X : 0\n",
            Some(linked.clone()),
        )
        .unwrap();
        // PAK step never happened -> config rolled back.
        assert_eq!(
            recover(&state, &record.operation_id).unwrap(),
            "rolled-back"
        );
        assert_eq!(fs::read(root.join("Mods/mods.txt")).unwrap(), b"X : 1\n");

        let record = apply(
            &state,
            "t",
            root.to_str().unwrap(),
            "Mods\\mods.txt",
            b"X : 1\n",
            b"X : 0\n",
            Some(linked),
        )
        .unwrap();
        fs::rename(
            root.join("Pal/Content/Paks/LogicMods/X.pak"),
            root.join("Pal/Content/Paks/LogicMods/X.pak.disabled"),
        )
        .unwrap();
        // PAK step completed -> the whole operation is committed.
        assert_eq!(recover(&state, &record.operation_id).unwrap(), "committed");
        assert!(!blocks_new_operation(&state));
    }

    #[test]
    fn corrupt_journal_blocks() {
        let (_root, state) = temp("corrupt");
        fs::create_dir_all(state.join(STATE_NAMESPACE).join("bad-1")).unwrap();
        fs::write(
            state
                .join(STATE_NAMESPACE)
                .join("bad-1")
                .join("journal.json"),
            b"{",
        )
        .unwrap();
        assert!(blocks_new_operation(&state));
    }
}
