//! PalGuard-owned application metadata (Whole-MOD bundles, profiles).
//!
//! These records live only under the PalGuard app-data directory. They never
//! describe or grant filesystem authority by themselves; every consumer must
//! revalidate them against a fresh backend scan before use.

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, Runtime};

const METADATA_DIRECTORY: &str = "palguard-metadata-v1";
pub(crate) const MAX_RECORD_BYTES: u64 = 64 * 1024;
pub(crate) const MAX_RECORDS: usize = 256;

#[cfg(windows)]
fn is_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn is_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

/// Validate `base` and each child directory in `parts`, optionally creating
/// missing children one level at a time. Links/reparse points fail closed.
pub(crate) fn directory_chain(
    base: &Path,
    parts: &[&str],
    create: bool,
) -> Result<Option<PathBuf>, String> {
    for ancestor in base.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) if !metadata.is_dir() || is_reparse(&metadata) => {
                return Err("METADATA_STATE_UNSAFE".into())
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("METADATA_STATE_UNSAFE".into()),
        }
    }
    let mut current = base.to_path_buf();
    let mut chain = vec![current.clone()];
    for part in parts {
        current = current.join(part);
        chain.push(current.clone());
    }
    for component in chain {
        match fs::symlink_metadata(&component) {
            Ok(metadata) if metadata.is_dir() && !is_reparse(&metadata) => {}
            Ok(_) => return Err("METADATA_STATE_UNSAFE".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if !create {
                    return Ok(None);
                }
                fs::create_dir(&component).map_err(|_| "METADATA_STATE_UNSAFE".to_string())?;
                let metadata = fs::symlink_metadata(&component)
                    .map_err(|_| "METADATA_STATE_UNSAFE".to_string())?;
                if !metadata.is_dir() || is_reparse(&metadata) {
                    return Err("METADATA_STATE_UNSAFE".into());
                }
            }
            Err(_) => return Err("METADATA_STATE_UNSAFE".into()),
        }
    }
    Ok(Some(current))
}

pub(crate) fn metadata_subdirectory<R: Runtime>(
    app: &AppHandle<R>,
    name: &str,
    create: bool,
) -> Result<Option<PathBuf>, String> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|_| "APP_DATA_UNAVAILABLE".to_string())?;
    directory_chain(&app_data, &[METADATA_DIRECTORY, name], create)
}

pub(crate) fn valid_record_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 96
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_'))
        && !name.starts_with('.')
}

/// Write a new record without replacement and verify the bytes read back.
pub(crate) fn write_new_record(directory: &Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    if !valid_record_name(name) || bytes.len() as u64 > MAX_RECORD_BYTES {
        return Err("METADATA_RECORD_INVALID".into());
    }
    let path = directory.join(name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                "METADATA_RECORD_EXISTS".to_string()
            } else {
                "METADATA_WRITE_FAILED".to_string()
            }
        })?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| "METADATA_WRITE_FAILED".to_string())?;
    drop(file);
    let written = read_record(&path)?;
    if written != bytes {
        return Err("METADATA_VERIFY_FAILED".into());
    }
    Ok(())
}

pub(crate) fn read_record(path: &Path) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path).map_err(|_| "METADATA_READ_FAILED".to_string())?;
    if !metadata.is_file() || is_reparse(&metadata) || metadata.len() > MAX_RECORD_BYTES {
        return Err("METADATA_RECORD_UNSAFE".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|_| "METADATA_READ_FAILED".to_string())?
        .take(MAX_RECORD_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "METADATA_READ_FAILED".to_string())?;
    if bytes.len() as u64 > MAX_RECORD_BYTES {
        return Err("METADATA_RECORD_UNSAFE".into());
    }
    Ok(bytes)
}

/// Bounded list of record file names. Unexpected entries fail closed.
pub(crate) fn list_records(directory: &Path) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(directory).map_err(|_| "METADATA_READ_FAILED".to_string())? {
        let entry = entry.map_err(|_| "METADATA_READ_FAILED".to_string())?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "METADATA_RECORD_UNSAFE".to_string())?;
        if !valid_record_name(&name) || !name.ends_with(".json") {
            return Err("METADATA_RECORD_UNSAFE".into());
        }
        names.push(name);
        if names.len() > MAX_RECORDS {
            return Err("METADATA_RECORD_LIMIT".into());
        }
    }
    names.sort();
    Ok(names)
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(crate) fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_secs())
        .unwrap_or(0)
}

/// Convert a scan-relative Windows locator into a path below `root`. Absolute,
/// drive, UNC, empty, `.` and `..` components are rejected.
pub(crate) fn safe_relative(relative: &str) -> Result<PathBuf, String> {
    if relative.is_empty()
        || relative.len() > 1024
        || relative.starts_with(['\\', '/'])
        || relative.contains(':')
        || relative.contains('\0')
    {
        return Err("RELATIVE_PATH_UNSAFE".into());
    }
    let mut path = PathBuf::new();
    for part in relative.split(['\\', '/']) {
        if part.is_empty() || part == "." || part == ".." {
            return Err("RELATIVE_PATH_UNSAFE".into());
        }
        path.push(part);
    }
    Ok(path)
}

/// Read-only size + SHA-256 of one regular file below `root`. The ancestor
/// chain is held and reparse-checked; the leaf is opened without following.
pub(crate) fn fingerprint(root: &Path, relative: &str) -> Result<(u64, String), String> {
    let path = root.join(safe_relative(relative)?);
    let parent = path
        .parent()
        .ok_or_else(|| "RELATIVE_PATH_UNSAFE".to_string())?;
    match fs::symlink_metadata(&path) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err("COMPONENT_MISSING".into())
        }
        Err(_) => return Err("COMPONENT_UNREADABLE".into()),
    }
    let _lock = crate::transaction::lock_directories(&[parent])
        .map_err(|_| "COMPONENT_PATH_UNSAFE".to_string())?;
    crate::transaction::read_only_file_digest(&path).map_err(|_| "COMPONENT_UNREADABLE".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "palguard-metadata-{name}-{}-{}",
            std::process::id(),
            unix_now()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temp");
        path
    }

    #[test]
    fn relative_locators_reject_escape_shapes() {
        for bad in [
            "", "\\abs", "/abs", "C:\\x", "a\\..\\b", "a\\.\\b", "a\\\\b", "a/../b",
        ] {
            assert!(safe_relative(bad).is_err(), "{bad}");
        }
        assert!(safe_relative("Pal\\Content\\Paks\\LogicMods\\A.pak").is_ok());
    }

    #[test]
    fn records_are_create_new_and_bounded() {
        let base = temp("records");
        let dir = directory_chain(&base, &["m", "bundles"], true)
            .expect("chain")
            .expect("created");
        write_new_record(&dir, "a.json", b"{}").expect("write");
        assert_eq!(
            write_new_record(&dir, "a.json", b"{}").unwrap_err(),
            "METADATA_RECORD_EXISTS"
        );
        assert!(write_new_record(&dir, "../x.json", b"{}").is_err());
        assert_eq!(list_records(&dir).unwrap(), vec!["a.json".to_string()]);
        fs::write(dir.join("stray.txt"), b"x").unwrap();
        assert!(list_records(&dir).is_err());
        assert_eq!(directory_chain(&base, &["missing"], false).unwrap(), None);
        let _ = fs::remove_dir_all(base);
    }

    #[cfg(unix)]
    #[test]
    fn linked_metadata_directory_fails_closed() {
        let base = temp("link");
        let target = temp("link-target");
        std::os::unix::fs::symlink(&target, base.join("m")).unwrap();
        assert!(directory_chain(&base, &["m"], true).is_err());
        let _ = fs::remove_dir_all(base);
        let _ = fs::remove_dir_all(target);
    }

    #[test]
    fn fingerprint_reports_missing_and_digest() {
        let base = temp("fp");
        fs::create_dir_all(base.join("Pal")).unwrap();
        fs::write(base.join("Pal").join("a.pak"), b"abc").unwrap();
        let (size, digest) = fingerprint(&base, "Pal\\a.pak").expect("fingerprint");
        assert_eq!(size, 3);
        assert_eq!(digest, sha256_hex(b"abc"));
        assert_eq!(
            fingerprint(&base, "Pal\\b.pak").unwrap_err(),
            "COMPONENT_MISSING"
        );
        let _ = fs::remove_dir_all(base);
    }
}
