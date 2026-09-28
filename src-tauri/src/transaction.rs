//! PM-10/PM-11: deliberately private, bounded rename transaction foundation.
#![allow(dead_code)]
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};

#[cfg(test)]
use std::cell::Cell;

const SENTINEL: &[u8] = b"PALGUARD_PM10_SYNTHETIC_V1";
const MAX_JOURNAL_BYTES: u64 = 64 * 1024;
const MAX_EVENTS: usize = 32;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
const PLAN_VERSION: &str = "PALGUARD_PM10_PLAN_V1";
const COMMIT_SEAL_VERSION: &str = "PALGUARD_PM10_COMMIT_V1";
const INSTALL_STATE_DIRECTORY: &str = "manual-pak-install-v1";
const LOGIC_MOD_INSTALL_STATE_DIRECTORY: &str = "logic-mod-install-v1";
const LOGIC_MOD_TOGGLE_STATE_DIRECTORY: &str = "logic-mod-toggle-v1";
const LOGIC_MOD_UNINSTALL_STATE_DIRECTORY: &str = "logic-mod-uninstall-v1";
const LOGIC_MOD_UPDATE_STATE_DIRECTORY: &str = "logic-mod-update-v1";

// These directories share the PM-11 state root but are owned by their own
// operation-specific discovery code. They are not rename transaction IDs and
// must not be parsed as though they contain plan.json. Their contents remain
// fail-closed through manual_pak_batch::has_unfinished_batch.
pub(crate) const NON_RENAME_STATE_DIRECTORIES: &[&str] = &[
    "manual-pak-batch-v1",
    "manual-pak-batch-install-v1",
    "manual-pak-batch-uninstall-v1",
    "manual-pak-uninstall-v1",
    "logic-mod-install-v1",
    "logic-mod-toggle-v1",
    LOGIC_MOD_UNINSTALL_STATE_DIRECTORY,
    LOGIC_MOD_UPDATE_STATE_DIRECTORY,
    "ue4ss-update-v1",
    crate::config_edit::STATE_NAMESPACE,
];

/// The live authority used by PM-13.  FileId64 is intentionally the
/// NTFS/Windows handle identity, not a path or a renderer-provided token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NtfsFileIdentity {
    pub(crate) volume_serial: u64,
    pub(crate) file_id: u64,
    pub(crate) creation_time: u64,
}

#[cfg(windows)]
#[repr(C)]
struct FileIdDescriptor {
    size: u32,
    id_type: u32,
    // FILE_ID_DESCRIPTOR.DUMMYUNIONNAME is 16 bytes because it also carries
    // FILE_ID_128. FileIdType selects the first eight bytes as LARGE_INTEGER
    // FileId; the existing journal stores that same NTFS low-64 value.
    file_id: u64,
    _extended_file_id_padding: [u8; 8],
}

#[cfg(windows)]
const _: () = assert!(std::mem::size_of::<FileIdDescriptor>() == 24);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SyntheticRenamePlan {
    transaction_id: String,
    source_ref: String,
    destination_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SyntheticApproval {
    transaction_id: String,
    source_ref: String,
    destination_ref: String,
    consumed: bool,
}

impl SyntheticApproval {
    #[cfg(test)]
    pub(crate) fn test_only(plan: &SyntheticRenamePlan) -> Self {
        Self {
            transaction_id: plan.transaction_id.clone(),
            source_ref: plan.source_ref.clone(),
            destination_ref: plan.destination_ref.clone(),
            consumed: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TransactionResult {
    Committed,
    Blocked(String),
    RolledBack,
    RecoveryBlocked(String),
    RollbackFailed(String),
    JournalFailed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Prepared,
    ApprovalConsumed,
    BackupVerified,
    PreApplyRevalidated,
    ApplyStarted,
    Applied,
    VerifySucceeded,
    Committed,
    Failure,
    RollbackStarted,
    RolledBack,
    Aborted,
    RecoveryBlocked,
}

fn phase(event: &str) -> Option<Phase> {
    Some(match event {
        "PREPARED" => Phase::Prepared,
        "APPROVAL_CONSUMED" => Phase::ApprovalConsumed,
        "BACKUP_VERIFIED" => Phase::BackupVerified,
        "PRE_APPLY_REVALIDATED" => Phase::PreApplyRevalidated,
        "APPLY_STARTED" => Phase::ApplyStarted,
        "APPLIED" => Phase::Applied,
        "VERIFY_SUCCEEDED" => Phase::VerifySucceeded,
        "COMMITTED" => Phase::Committed,
        "FAILURE" => Phase::Failure,
        "ROLLBACK_STARTED" => Phase::RollbackStarted,
        "ROLLED_BACK" => Phase::RolledBack,
        "ABORTED" => Phase::Aborted,
        "RECOVERY_BLOCKED" => Phase::RecoveryBlocked,
        _ => return None,
    })
}
fn next_allowed(prev: Phase, next: Phase) -> bool {
    matches!(
        (prev, next),
        (
            Phase::Prepared,
            Phase::ApprovalConsumed | Phase::Failure | Phase::Aborted
        ) | (
            Phase::ApprovalConsumed,
            Phase::BackupVerified | Phase::Failure | Phase::Aborted
        ) | (
            Phase::BackupVerified,
            Phase::PreApplyRevalidated | Phase::Failure | Phase::Aborted
        ) | (
            Phase::PreApplyRevalidated,
            Phase::ApplyStarted | Phase::Failure | Phase::Aborted
        ) | (
            Phase::ApplyStarted,
            Phase::Applied | Phase::Failure | Phase::RollbackStarted
        ) | (
            Phase::Applied,
            Phase::VerifySucceeded | Phase::Failure | Phase::RollbackStarted
        ) | (
            Phase::VerifySucceeded,
            Phase::Committed | Phase::Failure | Phase::RollbackStarted
        ) | (Phase::Committed, Phase::Failure | Phase::RollbackStarted)
            | (
                Phase::Failure,
                Phase::RollbackStarted | Phase::Aborted | Phase::RecoveryBlocked
            )
            | (
                Phase::RollbackStarted,
                Phase::RolledBack | Phase::Failure | Phase::RecoveryBlocked
            )
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct JournalEntry {
    event: String,
    #[serde(rename = "transactionId")]
    transaction_id: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(rename = "sourceRef", default)]
    source_ref: Option<String>,
    #[serde(rename = "destinationRef", default)]
    destination_ref: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PlanRecord {
    version: String,
    transaction_id: String,
    source_ref: String,
    destination_ref: String,
    #[serde(default)]
    root_ref: Option<String>,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 96
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

fn validate_relative_ref(value: &str) -> Result<(), &'static str> {
    if value.is_empty() || value.contains(':') || value.starts_with(['\\', '/']) {
        return Err("INVALID_SOURCE_REF");
    }
    if value
        .split(['\\', '/'])
        .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err("INVALID_SOURCE_REF");
    }
    let path = Path::new(value);
    for c in path.components() {
        match c {
            Component::Normal(_) => {}
            _ => return Err("INVALID_SOURCE_REF"),
        }
    }
    Ok(())
}

fn normalize_ref(value: &str) -> PathBuf {
    PathBuf::from(value.replace('\\', std::path::MAIN_SEPARATOR_STR))
}

fn derive_destination(source: &str) -> Result<String, &'static str> {
    validate_relative_ref(source)?;
    if !source.to_ascii_lowercase().ends_with(".pak")
        || source.to_ascii_lowercase().ends_with(".pak.disabled")
    {
        return Err("INVALID_SOURCE_REF");
    }
    if Path::new(source)
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("Pal-Windows.pak"))
    {
        return Err("PROTECTED_SOURCE");
    }
    Ok(format!("{source}.disabled"))
}

fn derive_enable_destination(source: &str) -> Result<String, &'static str> {
    validate_relative_ref(source)?;
    if !source.to_ascii_lowercase().ends_with(".pak.disabled") {
        return Err("INVALID_SOURCE_REF");
    }
    let destination = &source[..source.len() - ".disabled".len()];
    if Path::new(destination)
        .file_name()
        .and_then(|name| name.to_str())
        .is_none_or(|name| {
            name.eq_ignore_ascii_case("Pal-Windows.pak")
                || !name.to_ascii_lowercase().ends_with(".pak")
        })
    {
        return Err("INVALID_SOURCE_REF");
    }
    Ok(destination.to_owned())
}

fn validate_real_manual_pak_ref(source: &str) -> Result<(), &'static str> {
    let suffix = source
        .strip_prefix("Pal\\Content\\Paks\\")
        .ok_or("UNSUPPORTED_SOURCE_LAYOUT")?;
    if suffix.is_empty()
        || suffix.contains('\\')
        || suffix.contains('/')
        || !suffix.to_ascii_lowercase().ends_with(".pak")
        || suffix.eq_ignore_ascii_case("Pal-Windows.pak")
    {
        return Err("UNSUPPORTED_SOURCE");
    }
    Ok(())
}

fn validate_real_manual_pak_enable_ref(source: &str) -> Result<(), &'static str> {
    let suffix = source
        .strip_prefix("Pal\\Content\\Paks\\")
        .ok_or("UNSUPPORTED_SOURCE_LAYOUT")?;
    if suffix.is_empty()
        || suffix.contains('\\')
        || suffix.contains('/')
        || !suffix.to_ascii_lowercase().ends_with(".pak.disabled")
        || suffix.to_ascii_lowercase()[..suffix.len() - ".disabled".len()].ends_with(".disabled")
        || suffix.eq_ignore_ascii_case("Pal-Windows.pak.disabled")
    {
        return Err("UNSUPPORTED_SOURCE");
    }
    Ok(())
}

fn validate_real_logic_mod_toggle_ref(source: &str, enable: bool) -> Result<(), &'static str> {
    let suffix = source
        .strip_prefix(r"Pal\Content\Paks\LogicMods\")
        .ok_or("UNSUPPORTED_SOURCE_LAYOUT")?;
    let lower = suffix.to_ascii_lowercase();
    let valid = if enable {
        lower.ends_with(".pak.disabled")
            && !lower[..lower.len() - ".disabled".len()].ends_with(".disabled")
    } else {
        lower.ends_with(".pak") && !lower.ends_with(".pak.disabled")
    };
    if suffix.is_empty()
        || suffix.contains(['\\', '/', ':'])
        || !valid
        || suffix.eq_ignore_ascii_case("Pal-Windows.pak")
        || suffix.eq_ignore_ascii_case("Pal-Windows.pak.disabled")
    {
        return Err("UNSUPPORTED_SOURCE");
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RealOperation {
    Disable,
    Enable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LogicModToggleEvidence {
    pub(crate) root_identity: String,
    pub(crate) logicmods_identity: String,
    pub(crate) source_identity: String,
    pub(crate) source_size: u64,
    pub(crate) source_sha256: String,
}

fn validate_real_pair(source: &str, destination: &str) -> Result<RealOperation, &'static str> {
    if validate_real_manual_pak_ref(source).is_ok()
        && derive_destination(source).ok().as_deref() == Some(destination)
    {
        return Ok(RealOperation::Disable);
    }
    if validate_real_manual_pak_enable_ref(source).is_ok()
        && derive_enable_destination(source).ok().as_deref() == Some(destination)
    {
        return Ok(RealOperation::Enable);
    }
    Err("UNSUPPORTED_SOURCE")
}

fn validate_real_logic_mod_toggle_pair(
    source: &str,
    destination: &str,
) -> Result<RealOperation, &'static str> {
    if validate_real_logic_mod_toggle_ref(source, false).is_ok()
        && derive_destination(source).ok().as_deref() == Some(destination)
    {
        return Ok(RealOperation::Disable);
    }
    if validate_real_logic_mod_toggle_ref(source, true).is_ok()
        && derive_enable_destination(source).ok().as_deref() == Some(destination)
    {
        return Ok(RealOperation::Enable);
    }
    Err("UNSUPPORTED_SOURCE")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransactionScope {
    Synthetic,
    ManualPak,
    LogicModToggle,
}

fn validate_scoped_pair(
    source: &str,
    destination: &str,
    scope: TransactionScope,
) -> Result<(), &'static str> {
    match scope {
        TransactionScope::Synthetic => validate_transaction_pair(source, destination, true),
        TransactionScope::ManualPak => validate_real_pair(source, destination).map(|_| ()),
        TransactionScope::LogicModToggle => {
            validate_real_logic_mod_toggle_pair(source, destination).map(|_| ())
        }
    }
}

fn ensure_logic_mod_toggle_destination_absent(destination: &Path) -> Result<(), String> {
    let parent = destination
        .parent()
        .ok_or_else(|| "UNSUPPORTED_DESTINATION_LAYOUT".to_string())?;
    let expected = destination
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "UNSUPPORTED_DESTINATION_LAYOUT".to_string())?;
    for entry in fs::read_dir(parent).map_err(|_| "LOGICMODS_UNSAFE_OR_MISSING".to_string())? {
        let entry = entry.map_err(|_| "LOGICMODS_CHILD_UNSAFE".to_string())?;
        let metadata =
            fs::symlink_metadata(entry.path()).map_err(|_| "LOGICMODS_CHILD_UNSAFE".to_string())?;
        if metadata_reparse(&metadata) {
            return Err("LOGICMODS_REPARSE_CHILD".into());
        }
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(expected)
        {
            return Err("DESTINATION_ALREADY_EXISTS".into());
        }
    }
    Ok(())
}

fn validate_transaction_pair(
    source: &str,
    destination: &str,
    synthetic: bool,
) -> Result<(), &'static str> {
    if synthetic {
        if derive_destination(source).ok().as_deref() == Some(destination) {
            Ok(())
        } else {
            Err("INVALID_SOURCE_REF")
        }
    } else {
        validate_real_pair(source, destination).map(|_| ())
    }
}

fn validate_known_pair(source: &str, destination: &str) -> bool {
    derive_destination(source).ok().as_deref() == Some(destination)
        || derive_enable_destination(source).ok().as_deref() == Some(destination)
}

fn fixed_root(root: &Path) -> Result<(PathBuf, PathBuf), &'static str> {
    if !root.is_absolute()
        || root
            .components()
            .any(|component| matches!(component, Component::CurDir | Component::ParentDir))
    {
        return Err("INVALID_SYNTHETIC_ROOT");
    }
    for ancestor in root.ancestors() {
        if ancestor.exists()
            && metadata_reparse(
                &fs::symlink_metadata(ancestor).map_err(|_| "INVALID_SYNTHETIC_ROOT")?,
            )
        {
            return Err("REPARSE_REJECTED");
        }
    }
    let sentinel = root.join(".palguard-pm10-synthetic-root");
    if metadata_reparse(&fs::symlink_metadata(&sentinel).map_err(|_| "INVALID_SYNTHETIC_ROOT")?) {
        return Err("INVALID_SYNTHETIC_ROOT");
    }
    if fs::read(sentinel).map_err(|_| "INVALID_SYNTHETIC_ROOT")? != SENTINEL {
        return Err("INVALID_SYNTHETIC_ROOT");
    }
    let target = root.join("target");
    let state = root.join("state");
    if !target.is_dir()
        || !state.is_dir()
        || metadata_reparse(&fs::symlink_metadata(&target).map_err(|_| "INVALID_SYNTHETIC_ROOT")?)
        || metadata_reparse(&fs::symlink_metadata(&state).map_err(|_| "INVALID_SYNTHETIC_ROOT")?)
    {
        return Err("INVALID_SYNTHETIC_ROOT");
    }
    Ok((target, state))
}

fn real_root(root: &Path, state: &Path) -> Result<(PathBuf, PathBuf), &'static str> {
    if !root.is_absolute()
        || root
            .components()
            .any(|component| matches!(component, Component::CurDir | Component::ParentDir))
        || !state.is_absolute()
        || state
            .components()
            .any(|component| matches!(component, Component::CurDir | Component::ParentDir))
    {
        return Err("INVALID_REAL_ROOT");
    }
    for path in [root, state] {
        for ancestor in path.ancestors() {
            if ancestor.exists()
                && metadata_reparse(
                    &fs::symlink_metadata(ancestor).map_err(|_| "INVALID_REAL_ROOT")?,
                )
            {
                return Err("REPARSE_REJECTED");
            }
        }
    }
    let mut cursor = root.to_path_buf();
    for component in ["Pal", "Content", "Paks"] {
        cursor.push(component);
        let metadata = fs::symlink_metadata(&cursor).map_err(|_| "INVALID_REAL_ROOT")?;
        if metadata_reparse(&metadata) || !metadata.is_dir() {
            return Err("INVALID_REAL_ROOT");
        }
    }
    if !state.is_dir() {
        return Err("INVALID_REAL_ROOT");
    }
    // Real transaction references are rooted at the validated Palworld root;
    // eligibility restricts the source to the direct Paks child before this
    // transaction layer is called.
    Ok((root.to_path_buf(), state.to_path_buf()))
}

fn valid_real_root_ref(root_ref: &str) -> bool {
    !root_ref.contains('\0')
        && Path::new(root_ref).is_absolute()
        && !Path::new(root_ref)
            .components()
            .any(|component| matches!(component, Component::CurDir | Component::ParentDir))
}

fn has_reparse_attribute(attributes: u32) -> bool {
    attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn metadata_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        return has_reparse_attribute(meta.file_attributes());
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn optional_symlink_metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(windows)]
fn rename_no_replace(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileW(existing_file_name: *const u16, new_file_name: *const u16) -> i32;
    }

    let source_wide: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination_wide: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: both pointers reference NUL-terminated buffers that remain alive
    // for the duration of this call. MoveFileW has no replace-existing flag, so
    // a destination race fails instead of overwriting it.
    let moved = unsafe { MoveFileW(source_wide.as_ptr(), destination_wide.as_ptr()) };
    if moved == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn rename_locked_source_no_replace(source: &File, destination: &Path) -> io::Result<()> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    struct FileRenameInfo {
        replace_if_exists_or_flags: u32,
        replace_if_exists_legacy: u8,
        _padding: [u8; 3],
        root_directory: *mut c_void,
        file_name_length: u32,
        file_name: [u16; 1],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetFileInformationByHandle(
            file: *mut c_void,
            information_class: u32,
            information: *const c_void,
            buffer_size: u32,
        ) -> i32;
    }

    let file_name: Vec<u16> = destination.as_os_str().encode_wide().collect();
    let name_offset = std::mem::offset_of!(FileRenameInfo, file_name);
    let name_bytes = file_name
        .len()
        .checked_mul(std::mem::size_of::<u16>())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "rename path too long"))?;
    let buffer_size = name_offset
        .checked_add(name_bytes)
        .and_then(|size| size.checked_add(std::mem::size_of::<u16>()))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "rename path too long"))?;
    let buffer_size_u32 = u32::try_from(buffer_size)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "rename path too long"))?;
    let mut buffer = vec![0u8; buffer_size];
    let info = buffer.as_mut_ptr().cast::<FileRenameInfo>();
    // FileRenameInfo.ReplaceIfExists == FALSE is the required no-replace
    // contract. The handle is the already verified source object, so the
    // rename cannot be redirected by replacing the source pathname.
    unsafe {
        (*info).replace_if_exists_or_flags = 0;
        (*info).replace_if_exists_legacy = 0;
        (*info).root_directory = std::ptr::null_mut();
        (*info).file_name_length = u32::try_from(name_bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "rename path too long"))?;
        std::ptr::copy_nonoverlapping(
            file_name.as_ptr().cast::<u8>(),
            buffer.as_mut_ptr().add(name_offset),
            name_bytes,
        );
        if SetFileInformationByHandle(
            source.as_raw_handle().cast(),
            3, // FileRenameInfo
            buffer.as_ptr().cast(),
            buffer_size_u32,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

pub(crate) struct BoundaryLock {
    resources: Vec<File>,
}

#[cfg(windows)]
fn open_locked_directory(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;

    const FILE_READ_ATTRIBUTES: u32 = 0x80;
    const FILE_SHARE_READ: u32 = 0x1;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x02000000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x00200000;
    OpenOptions::new()
        .read(true)
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

#[cfg(not(windows))]
fn open_locked_directory(path: &Path) -> io::Result<File> {
    File::open(path)
}

pub(crate) fn lock_directories(paths: &[&Path]) -> Result<BoundaryLock, String> {
    let mut unique = Vec::<PathBuf>::new();
    for path in paths {
        for ancestor in path.ancestors() {
            if !unique.iter().any(|existing| existing == ancestor) {
                unique.push(ancestor.to_path_buf());
            }
        }
    }
    unique.reverse();
    let mut directories = Vec::with_capacity(unique.len());
    for path in unique {
        let metadata = fs::symlink_metadata(&path).map_err(|_| "PATH_UNSAFE".to_string())?;
        if metadata_reparse(&metadata) || !metadata.is_dir() {
            return Err("REPARSE_REJECTED".into());
        }
        let file = open_locked_directory(&path).map_err(|_| "PATH_LOCK_FAILED".to_string())?;
        let locked_metadata = file
            .metadata()
            .map_err(|_| "PATH_LOCK_FAILED".to_string())?;
        if metadata_reparse(&locked_metadata) || !locked_metadata.is_dir() {
            return Err("REPARSE_REJECTED".into());
        }
        directories.push(file);
    }
    Ok(BoundaryLock {
        resources: directories,
    })
}

fn same_open_files(left: &mut File, right: &mut File) -> io::Result<bool> {
    let mut left_buffer = [0u8; 8192];
    let mut right_buffer = [0u8; 8192];
    loop {
        let left_read = left.read(&mut left_buffer)?;
        let right_read = right.read(&mut right_buffer)?;
        if left_read != right_read || left_buffer[..left_read] != right_buffer[..right_read] {
            return Ok(false);
        }
        if left_read == 0 {
            return Ok(true);
        }
    }
}

#[cfg(windows)]
fn open_locked_regular(path: &Path, delete_access: bool) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;

    const GENERIC_READ: u32 = 0x80000000;
    const DELETE: u32 = 0x00010000;
    const FILE_SHARE_READ: u32 = 0x1;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x00200000;
    let access = GENERIC_READ | if delete_access { DELETE } else { 0 };
    let file = OpenOptions::new()
        .read(true)
        .access_mode(access)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let metadata = file.metadata()?;
    if metadata_reparse(&metadata) || !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "unsafe file"));
    }
    Ok(file)
}

#[cfg(not(windows))]
fn open_locked_regular(path: &Path, _delete_access: bool) -> io::Result<File> {
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    if metadata_reparse(&metadata) || !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "unsafe file"));
    }
    Ok(file)
}

#[cfg(windows)]
pub(crate) fn query_ntfs_identity(file: &File) -> io::Result<NtfsFileIdentity> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[repr(C)]
    struct ByHandleFileInformation {
        file_attributes: u32,
        creation_time: FileTime,
        last_access_time: FileTime,
        last_write_time: FileTime,
        volume_serial_number: u32,
        file_size_high: u32,
        file_size_low: u32,
        number_of_links: u32,
        file_index_high: u32,
        file_index_low: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(
            file: *mut c_void,
            information: *mut ByHandleFileInformation,
        ) -> i32;
        fn GetVolumeInformationByHandleW(
            file: *mut c_void,
            volume_name: *mut u16,
            volume_name_size: u32,
            volume_serial: *mut u32,
            maximum_component_length: *mut u32,
            file_system_flags: *mut u32,
            file_system_name: *mut u16,
            file_system_name_size: u32,
        ) -> i32;
    }

    let mut info = std::mem::MaybeUninit::<ByHandleFileInformation>::zeroed();
    let handle = file.as_raw_handle().cast();
    // SAFETY: the output buffer is correctly sized and the handle is owned by
    // `file` for the duration of this call.
    let ok = unsafe { GetFileInformationByHandle(handle, info.as_mut_ptr()) } != 0;
    if !ok {
        return Err(io::Error::last_os_error());
    }
    let info = unsafe { info.assume_init() };
    let mut fs_name = [0u16; 32];
    let mut volume_serial = 0u32;
    let mut maximum_component_length = 0u32;
    let mut file_system_flags = 0u32;
    // SAFETY: all buffers are writable and their lengths match the supplied
    // element counts; the handle remains valid for this call.
    let volume_ok = unsafe {
        GetVolumeInformationByHandleW(
            handle,
            std::ptr::null_mut(),
            0x1 | 0x2 | 0x4,
            &mut volume_serial,
            &mut maximum_component_length,
            &mut file_system_flags,
            fs_name.as_mut_ptr(),
            fs_name.len() as u32,
        )
    } != 0;
    if !volume_ok {
        return Err(io::Error::last_os_error());
    }
    let name_len = fs_name
        .iter()
        .position(|value| *value == 0)
        .unwrap_or(fs_name.len());
    if !String::from_utf16_lossy(&fs_name[..name_len]).eq_ignore_ascii_case("NTFS") {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "PM-13 requires NTFS",
        ));
    }
    if u64::from(info.volume_serial_number) != u64::from(volume_serial) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "volume identity mismatch",
        ));
    }
    let _ = (maximum_component_length, file_system_flags);
    let creation_time =
        (u64::from(info.creation_time.high) << 32) | u64::from(info.creation_time.low);
    let file_id = (u64::from(info.file_index_high) << 32) | u64::from(info.file_index_low);
    if volume_serial == 0 || file_id == 0 || creation_time == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incomplete NTFS identity",
        ));
    }
    Ok(NtfsFileIdentity {
        volume_serial: u64::from(volume_serial),
        file_id,
        creation_time,
    })
}

/// Return the same complete `FILE_ID_INFO` identity representation emitted by
/// the B5 native observer.  This deliberately does not derive identity from
/// the legacy `GetFileInformationByHandle` fields above: the assessment must
/// compare the complete volume-plus-128-bit pair under the same Windows API
/// contract as the scan proof.
fn format_file_id_info_identity(
    volume_serial_number: u64,
    identifier: &[u8; 16],
) -> io::Result<String> {
    if volume_serial_number == 0 || identifier.iter().all(|byte| *byte == 0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incomplete FILE_ID_INFO identity",
        ));
    }
    let file_id128 = identifier
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    Ok(format!(
        r#"{{"volumeSerialNumber":"{:016x}","fileId128":"{}"}}"#,
        volume_serial_number, file_id128
    ))
}

#[cfg(windows)]
pub(crate) fn file_id_info_identity(file: &File) -> io::Result<String> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    struct FileId128 {
        identifier: [u8; 16],
    }
    #[repr(C)]
    struct FileIdInfo {
        volume_serial_number: u64,
        file_id: FileId128,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandleEx(
            file: *mut c_void,
            information_class: u32,
            buffer: *mut c_void,
            buffer_size: u32,
        ) -> i32;
    }

    let mut first_identity = None;
    for _ in 0..2 {
        let mut info = std::mem::MaybeUninit::<FileIdInfo>::zeroed();
        // `FileIdInfo` is information class 18 in FILE_INFO_BY_HANDLE_CLASS.
        // SAFETY: `info` is writable and exactly sized for the requested
        // class; `file` owns the handle for the duration of this call.
        let ok = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle().cast(),
                18,
                info.as_mut_ptr().cast(),
                std::mem::size_of::<FileIdInfo>() as u32,
            )
        } != 0;
        if !ok {
            return Err(io::Error::last_os_error());
        }
        let info = unsafe { info.assume_init() };
        let identity =
            format_file_id_info_identity(info.volume_serial_number, &info.file_id.identifier)?;
        if first_identity
            .as_ref()
            .is_some_and(|first| first != &identity)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "FILE_ID_INFO identity changed",
            ));
        }
        first_identity = Some(identity);
    }
    first_identity.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing identity"))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct FileIdInfoIdentityEvidence {
    volume_serial_number: String,
    file_id128: String,
}

fn valid_lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value.bytes().any(|byte| byte != b'0')
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Normalize a B5 identity before it crosses into the fresh filesystem
/// observation.  B5 is already backend-validated, but comparing serialized
/// JSON text would make field ordering an accidental identity condition.
/// This parser keeps the complete volume-plus-128-bit pair and rejects every
/// malformed or incomplete representation instead of weakening the gate.
pub(crate) fn canonical_file_id_info_identity(value: &str) -> io::Result<String> {
    let evidence: FileIdInfoIdentityEvidence = serde_json::from_str(value)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid FILE_ID_INFO identity"))?;
    if !valid_lower_hex(&evidence.volume_serial_number, 16)
        || !valid_lower_hex(&evidence.file_id128, 32)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incomplete FILE_ID_INFO identity",
        ));
    }
    serde_json::to_string(&evidence).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "FILE_ID_INFO identity serialization failed",
        )
    })
}

#[cfg(not(windows))]
pub(crate) fn query_ntfs_identity(_file: &File) -> io::Result<NtfsFileIdentity> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "PM-13 requires Windows NTFS",
    ))
}

#[cfg(not(windows))]
pub(crate) fn file_id_info_identity(_file: &File) -> io::Result<String> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "B5 FILE_ID_INFO requires Windows",
    ))
}

pub(crate) fn identity_string(identity: &NtfsFileIdentity) -> String {
    serde_json::to_string(identity).unwrap_or_default()
}

pub(crate) fn identity_from_string(value: &str) -> Result<NtfsFileIdentity, String> {
    serde_json::from_str(value).map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())
}

pub(crate) fn open_verified_directory(path: &Path) -> Result<(File, NtfsFileIdentity), String> {
    let file = open_locked_directory(path).map_err(|_| "PATH_LOCK_FAILED".to_string())?;
    let metadata = file
        .metadata()
        .map_err(|_| "PATH_LOCK_FAILED".to_string())?;
    if metadata_reparse(&metadata) || !metadata.is_dir() {
        return Err("REPARSE_REJECTED".into());
    }
    let identity = query_ntfs_identity(&file).map_err(|_| "UNSUPPORTED_FILESYSTEM".to_string())?;
    Ok((file, identity))
}

pub(crate) fn open_verified_regular(path: &Path) -> Result<(File, NtfsFileIdentity), String> {
    let file =
        open_locked_regular(path, false).map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
    let identity = query_ntfs_identity(&file).map_err(|_| "UNSUPPORTED_FILESYSTEM".to_string())?;
    Ok((file, identity))
}

pub(crate) fn digest_handle(file: &mut File) -> io::Result<[u8; 32]> {
    file.seek(SeekFrom::Start(0))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            file.seek(SeekFrom::Start(0))?;
            return Ok(hasher.finalize().into());
        }
        hasher.update(&buffer[..count]);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CopyStats {
    pub(crate) digest: [u8; 32],
    pub(crate) bytes_copied: u64,
}

pub(crate) fn copy_handle(source: &mut File, destination: &mut File) -> io::Result<CopyStats> {
    source.seek(SeekFrom::Start(0))?;
    destination.seek(SeekFrom::Start(0))?;
    destination.set_len(0)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut bytes_copied = 0u64;
    loop {
        let count = source.read(&mut buffer)?;
        if count == 0 {
            destination.flush()?;
            destination.sync_all()?;
            source.seek(SeekFrom::Start(0))?;
            destination.seek(SeekFrom::Start(0))?;
            return Ok(CopyStats {
                digest: hasher.finalize().into(),
                bytes_copied,
            });
        }
        destination.write_all(&buffer[..count])?;
        hasher.update(&buffer[..count]);
        bytes_copied = bytes_copied
            .checked_add(count as u64)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "copy size overflow"))?;
    }
}

#[cfg(windows)]
pub(crate) fn open_exclusive_regular(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const GENERIC_READ: u32 = 0x8000_0000;
    const DELETE: u32 = 0x0001_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    let file = OpenOptions::new()
        .read(true)
        .access_mode(GENERIC_READ | DELETE)
        .share_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let metadata = file.metadata()?;
    if metadata_reparse(&metadata) || !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "unsafe file"));
    }
    let _ = query_ntfs_identity(&file)?;
    Ok(file)
}

#[cfg(not(windows))]
pub(crate) fn open_exclusive_regular(path: &Path) -> io::Result<File> {
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    if metadata_reparse(&metadata) || !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "unsafe file"));
    }
    Ok(file)
}

#[cfg(windows)]
pub(crate) fn open_relative_regular(
    directory: &File,
    relative_name: &str,
    write: bool,
    create_new: bool,
) -> io::Result<File> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::{AsRawHandle, FromRawHandle};

    #[repr(C)]
    struct UnicodeString {
        length: u16,
        maximum_length: u16,
        buffer: *mut u16,
    }
    #[repr(C)]
    struct ObjectAttributes {
        length: u32,
        root_directory: *mut c_void,
        object_name: *mut UnicodeString,
        attributes: u32,
        security_descriptor: *mut c_void,
        security_quality_of_service: *mut c_void,
    }
    #[repr(C)]
    struct IoStatusBlock {
        status: isize,
        information: usize,
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtCreateFile(
            file_handle: *mut *mut c_void,
            desired_access: u32,
            object_attributes: *mut ObjectAttributes,
            io_status_block: *mut IoStatusBlock,
            allocation_size: *mut i64,
            file_attributes: u32,
            share_access: u32,
            create_disposition: u32,
            create_options: u32,
            ea_buffer: *mut c_void,
            ea_length: u32,
        ) -> isize;
    }
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const DELETE: u32 = 0x0001_0000;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const FILE_NON_DIRECTORY_FILE: u32 = 0x0000_0040;
    const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x0000_0020;
    const FILE_SEQUENTIAL_ONLY: u32 = 0x0000_0004;
    const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const OBJ_CASE_INSENSITIVE: u32 = 0x40;
    const FILE_OPEN: u32 = 1;
    const FILE_CREATE: u32 = 2;
    if relative_name.is_empty()
        || relative_name.contains(['\\', '/', ':'])
        || relative_name.encode_utf16().any(|value| value == 0)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid relative name",
        ));
    }
    let mut name: Vec<u16> = std::ffi::OsStr::new(relative_name).encode_wide().collect();
    let length = name
        .len()
        .checked_mul(2)
        .and_then(|value| u16::try_from(value).ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "name too long"))?;
    let mut unicode = UnicodeString {
        length,
        maximum_length: length,
        buffer: name.as_mut_ptr(),
    };
    let mut attributes = ObjectAttributes {
        length: std::mem::size_of::<ObjectAttributes>() as u32,
        root_directory: directory.as_raw_handle().cast(),
        object_name: &mut unicode,
        attributes: OBJ_CASE_INSENSITIVE,
        security_descriptor: std::ptr::null_mut(),
        security_quality_of_service: std::ptr::null_mut(),
    };
    let mut handle = std::ptr::null_mut();
    let mut io_status = IoStatusBlock {
        status: 0,
        information: 0,
    };
    let mut allocation_size = 0i64;
    // A newly created staging file must retain DELETE access so rollback can
    // dispose of that exact held identity without reopening by pathname.
    let access = GENERIC_READ
        | SYNCHRONIZE
        | if write {
            GENERIC_WRITE | DELETE
        } else {
            DELETE
        };
    // SAFETY: all pointed-to structures and the UTF-16 name live through the
    // syscall; RootDirectory is the caller-owned verified directory handle.
    let status = unsafe {
        NtCreateFile(
            &mut handle,
            access,
            &mut attributes,
            &mut io_status,
            &mut allocation_size,
            0,
            0,
            if create_new { FILE_CREATE } else { FILE_OPEN },
            FILE_NON_DIRECTORY_FILE
                | FILE_SYNCHRONOUS_IO_NONALERT
                | FILE_SEQUENTIAL_ONLY
                | FILE_OPEN_REPARSE_POINT,
            std::ptr::null_mut(),
            0,
        )
    };
    if status < 0 || handle.is_null() {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    // SAFETY: NtCreateFile returned a new owned handle on success.
    let file = unsafe { File::from_raw_handle(handle) };
    let metadata = file.metadata()?;
    if metadata_reparse(&metadata) || !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "unsafe file"));
    }
    let _ = query_ntfs_identity(&file)?;
    Ok(file)
}

#[cfg(not(windows))]
pub(crate) fn open_relative_regular(
    directory: &File,
    relative_name: &str,
    write: bool,
    create_new: bool,
) -> io::Result<File> {
    let _ = (directory, write, create_new);
    if relative_name.contains(['\\', '/', ':']) || relative_name.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid relative name",
        ));
    }
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "relative NTFS open is Windows-only",
    ))
}

#[cfg(not(windows))]
pub(crate) fn rename_held_source_no_replace(
    source: &File,
    paks_directory: &File,
    destination_name: &str,
) -> io::Result<()> {
    // Handle-relative no-replace rename is a Windows-only primitive. Other
    // hosts fail closed so no path-based fallback can be used by accident.
    let _ = (source, paks_directory, destination_name);
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "handle-relative rename is Windows-only",
    ))
}

#[cfg(windows)]
pub(crate) fn rename_held_source_no_replace(
    source: &File,
    paks_directory: &File,
    destination_name: &str,
) -> io::Result<()> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    #[repr(C)]
    struct FileRenameInfo {
        replace_if_exists_or_flags: u32,
        replace_if_exists_legacy: u8,
        _padding: [u8; 3],
        root_directory: *mut c_void,
        file_name_length: u32,
        file_name: [u16; 1],
    }
    #[repr(C)]
    struct IoStatusBlock {
        status: isize,
        information: usize,
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtSetInformationFile(
            file: *mut c_void,
            io_status_block: *mut IoStatusBlock,
            information: *const c_void,
            length: u32,
            information_class: u32,
        ) -> isize;
    }
    if destination_name.is_empty()
        || destination_name.contains(['\\', '/', ':'])
        || destination_name.encode_utf16().any(|value| value == 0)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid destination name",
        ));
    }
    let name: Vec<u16> = std::ffi::OsStr::new(destination_name)
        .encode_wide()
        .collect();
    let offset = std::mem::offset_of!(FileRenameInfo, file_name);
    let byte_len = name
        .len()
        .checked_mul(std::mem::size_of::<u16>())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "name too long"))?;
    let size = offset
        .checked_add(byte_len)
        .and_then(|size| size.checked_add(std::mem::size_of::<u16>()))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "name too long"))?;
    let mut buffer = vec![0u8; size];
    let info = buffer.as_mut_ptr().cast::<FileRenameInfo>();
    // SAFETY: the buffer has the exact variable-length layout required by the
    // API and both handles remain valid for the syscall.
    unsafe {
        (*info).replace_if_exists_or_flags = 0;
        (*info).replace_if_exists_legacy = 0;
        // The retained verified PAKS directory is the NT relative-name
        // authority. This avoids reopening the parent by path during rollback.
        (*info).root_directory = paks_directory.as_raw_handle().cast();
        (*info).file_name_length = byte_len as u32;
        std::ptr::copy_nonoverlapping(
            name.as_ptr().cast::<u8>(),
            buffer.as_mut_ptr().add(offset),
            byte_len,
        );
        let mut io_status = IoStatusBlock {
            status: 0,
            information: 0,
        };
        let status = NtSetInformationFile(
            source.as_raw_handle().cast(),
            &mut io_status,
            buffer.as_ptr().cast(),
            u32::try_from(size)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "name too long"))?,
            10, // FileRenameInformation
        );
        if status < 0 {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
    }
    Ok(())
}

/// Delete authority for the install operation.  The caller must provide the
/// already persisted identity and the held verified parent.  A filename or
/// digest match by itself is intentionally insufficient.
#[cfg(windows)]
pub(crate) fn delete_held_file_if_identity(
    file: &File,
    parent: &File,
    expected_name: &str,
    expected_identity: &NtfsFileIdentity,
    expected_size: u64,
    expected_digest: &[u8; 32],
) -> Result<(), String> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    if expected_name.is_empty()
        || expected_name.contains(['\\', '/', ':'])
        || expected_name.encode_utf16().any(|value| value == 0)
    {
        return Err("RECOVERY_REQUIRED".into());
    }
    if query_ntfs_identity(file).map_err(|_| "RECOVERY_REQUIRED".to_string())? != *expected_identity
    {
        return Err("RECOVERY_REQUIRED".into());
    }
    let metadata = file
        .metadata()
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    if !metadata.is_file()
        || metadata.len() != expected_size
        || digest_handle(
            &mut file
                .try_clone()
                .map_err(|_| "RECOVERY_REQUIRED".to_string())?,
        )
        .map_err(|_| "RECOVERY_REQUIRED".to_string())?
            != *expected_digest
    {
        return Err("RECOVERY_REQUIRED".into());
    }
    let parent_name = file_name_info(parent).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let file_name = file_name_info(file).map_err(|_| "RECOVERY_REQUIRED".to_string())?;
    let expected_path = format!(r"{}\{}", parent_name.trim_end_matches('\\'), expected_name);
    if !file_name.eq_ignore_ascii_case(&expected_path)
        || query_ntfs_identity(parent)
            .map_err(|_| "RECOVERY_REQUIRED".to_string())?
            .volume_serial
            != expected_identity.volume_serial
    {
        return Err("RECOVERY_REQUIRED".into());
    }

    #[repr(C)]
    struct FileDispositionInfo {
        delete_file: i32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetFileInformationByHandle(
            file: *mut c_void,
            information_class: u32,
            information: *const c_void,
            buffer_size: u32,
        ) -> i32;
    }
    let disposition = FileDispositionInfo { delete_file: 1 };
    // SAFETY: `file` is a caller-owned verified handle and the disposition
    // buffer has the exact documented layout.
    let deleted = unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle().cast(),
            4,
            (&disposition as *const FileDispositionInfo).cast(),
            std::mem::size_of::<FileDispositionInfo>() as u32,
        )
    } != 0;
    if !deleted {
        return Err("RECOVERY_REQUIRED".into());
    }
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn delete_held_file_if_identity(
    _file: &File,
    _parent: &File,
    _expected_name: &str,
    _expected_identity: &NtfsFileIdentity,
    _expected_size: u64,
    _expected_digest: &[u8; 32],
) -> Result<(), String> {
    Err("UNSUPPORTED_HOST".into())
}

#[cfg(windows)]
pub(crate) fn file_name_info(file: &File) -> io::Result<String> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandleEx(
            file: *mut c_void,
            information_class: u32,
            buffer: *mut c_void,
            buffer_size: u32,
        ) -> i32;
    }
    let mut buffer = vec![0u8; 64 * 1024];
    // FILE_NAME_INFO: DWORD FileNameLength followed by WCHAR FileName[].
    // SAFETY: buffer is writable and large enough for the bounded query.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle().cast(),
            2, // FileNameInfo
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
        )
    } != 0;
    if !ok {
        return Err(io::Error::last_os_error());
    }
    let byte_len = u32::from_ne_bytes(buffer[..4].try_into().unwrap()) as usize;
    if byte_len == 0 || byte_len > buffer.len() - 4 || byte_len % 2 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid file name info",
        ));
    }
    let units =
        unsafe { std::slice::from_raw_parts(buffer[4..].as_ptr().cast::<u16>(), byte_len / 2) };
    Ok(String::from_utf16_lossy(units))
}

#[cfg(not(windows))]
pub(crate) fn file_name_info(file: &File) -> io::Result<String> {
    file.metadata().map(|_| String::new())
}

#[cfg(windows)]
pub(crate) fn open_file_by_id(root: &Path, identity: &NtfsFileIdentity) -> io::Result<File> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::{FromRawHandle, RawHandle};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateFileW(
            name: *const u16,
            desired_access: u32,
            share_mode: u32,
            security_attributes: *mut c_void,
            creation_disposition: u32,
            flags_and_attributes: u32,
            template: RawHandle,
        ) -> RawHandle;
        fn OpenFileById(
            volume: RawHandle,
            file_id: *const FileIdDescriptor,
            desired_access: u32,
            share_mode: u32,
            security_attributes: *mut c_void,
            flags_and_attributes: u32,
        ) -> RawHandle;
        fn GetLastError() -> u32;
    }
    const GENERIC_READ: u32 = 0x8000_0000;
    const DELETE: u32 = 0x0001_0000;
    const OPEN_EXISTING: u32 = 3;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const INVALID_HANDLE_VALUE: RawHandle = (-1isize) as RawHandle;
    let mut components = root.components();
    let drive = match components.next() {
        Some(Component::Prefix(prefix)) => prefix.as_os_str().to_string_lossy().to_string(),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "drive root required",
            ))
        }
    };
    let volume_path = format!(r"\\.\{}", drive);
    let mut volume_name: Vec<u16> = std::ffi::OsStr::new(&volume_path)
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: the volume path is NUL-terminated and all pointers remain alive
    // for each call; returned handles are owned below.
    let volume = unsafe {
        CreateFileW(
            volume_name.as_mut_ptr(),
            0,
            0x1 | 0x2,
            std::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    if volume == INVALID_HANDLE_VALUE {
        return Err(io::Error::from_raw_os_error(
            unsafe { GetLastError() } as i32
        ));
    }
    let descriptor = FileIdDescriptor {
        size: std::mem::size_of::<FileIdDescriptor>() as u32,
        id_type: 0,
        file_id: identity.file_id,
        _extended_file_id_padding: [0; 8],
    };
    let file = unsafe {
        OpenFileById(
            volume,
            &descriptor,
            GENERIC_READ | DELETE,
            0,
            std::ptr::null_mut(),
            FILE_FLAG_OPEN_REPARSE_POINT,
        )
    };
    // SAFETY: the volume handle is a temporary authority handle and can be
    // closed after OpenFileById returns.
    unsafe { CloseHandle(volume) };
    if file == INVALID_HANDLE_VALUE {
        return Err(io::Error::from_raw_os_error(
            unsafe { GetLastError() } as i32
        ));
    }
    // SAFETY: OpenFileById returned a new owned file handle.
    let file = unsafe { File::from_raw_handle(file) };
    let metadata = file.metadata()?;
    if metadata_reparse(&metadata) || !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "unsafe file"));
    }
    let actual = query_ntfs_identity(&file)?;
    if actual != *identity {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "identity mismatch",
        ));
    }
    Ok(file)
}

#[cfg(windows)]
unsafe extern "system" {
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
}

#[cfg(windows)]
fn delete_locked_file(
    path: &Path,
    expected: Option<&Path>,
    expected_identity: Option<&str>,
) -> Result<(), String> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    struct FileDispositionInfo {
        delete_file: i32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetFileInformationByHandle(
            file: *mut c_void,
            information_class: u32,
            information: *const c_void,
            buffer_size: u32,
        ) -> i32;
    }
    const FILE_DISPOSITION_INFO_CLASS: u32 = 4;

    let mut target = open_locked_regular(path, true).map_err(|_| "ROLLBACK_FAILED".to_string())?;
    if let Some(expected_identity) = expected_identity {
        let identity = query_ntfs_identity(&target).map_err(|_| "ROLLBACK_FAILED".to_string())?;
        if identity_string(&identity) != expected_identity {
            return Err("RECOVERY_DESTINATION_MISMATCH".into());
        }
    }
    let mut expected_file = match expected {
        Some(expected_path) => Some(
            open_locked_regular(expected_path, false).map_err(|_| "ROLLBACK_FAILED".to_string())?,
        ),
        None => None,
    };
    if let Some(expected_file) = expected_file.as_mut() {
        if !same_open_files(&mut target, expected_file)
            .map_err(|_| "ROLLBACK_FAILED".to_string())?
        {
            return Err("RECOVERY_DESTINATION_MISMATCH".into());
        }
    }
    let disposition = FileDispositionInfo { delete_file: 1 };
    // SAFETY: target is a live file handle opened with DELETE access and the
    // disposition buffer has the exact layout required by FileDispositionInfo.
    let deleted = unsafe {
        SetFileInformationByHandle(
            target.as_raw_handle(),
            FILE_DISPOSITION_INFO_CLASS,
            (&disposition as *const FileDispositionInfo).cast(),
            std::mem::size_of::<FileDispositionInfo>() as u32,
        )
    };
    if deleted == 0 {
        return Err("ROLLBACK_FAILED".into());
    }
    drop(target);
    if optional_symlink_metadata(path)
        .map_err(|_| "PATH_UNSAFE".to_string())?
        .is_some()
    {
        return Err("ROLLBACK_FAILED".into());
    }
    Ok(())
}

#[cfg(not(windows))]
fn delete_locked_file(
    path: &Path,
    expected: Option<&Path>,
    expected_identity: Option<&str>,
) -> Result<(), String> {
    if expected_identity.is_some() {
        return Err("ROLLBACK_IDENTITY_UNAVAILABLE".into());
    }
    if let Some(expected_path) = expected {
        if !same_bytes(path, expected_path).map_err(|_| "ROLLBACK_FAILED".to_string())? {
            return Err("RECOVERY_DESTINATION_MISMATCH".into());
        }
    }
    fs::remove_file(path).map_err(|_| "ROLLBACK_FAILED".to_string())
}

#[cfg(not(windows))]
fn rename_no_replace(source: &Path, destination: &Path) -> io::Result<()> {
    fs::hard_link(source, destination)?;
    if let Err(error) = fs::remove_file(source) {
        let _ = fs::remove_file(destination);
        return Err(error);
    }
    Ok(())
}

/// Narrow shared primitive for operation-specific callers.  The caller must
/// have independently validated the operation record and any authoritative
/// object identity.  This function owns the final lexical containment,
/// ancestor reparse checks, source regular-file check, and no-replace rename.
pub(crate) fn rename_bound_no_replace(
    root: &Path,
    source: &Path,
    destination: &Path,
    verified_backup: &Path,
    expected_backup_digest: &str,
) -> Result<(), String> {
    if !root.is_absolute()
        || !source.starts_with(root)
        || !destination.starts_with(root)
        || source == destination
    {
        return Err("PATH_UNSAFE".into());
    }
    if expected_backup_digest.len() != 64
        || !expected_backup_digest
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err("BACKUP_INTEGRITY_FAILED".into());
    }
    let source_parent = source.parent().ok_or_else(|| "PATH_UNSAFE".to_string())?;
    let destination_parent = destination
        .parent()
        .ok_or_else(|| "PATH_UNSAFE".to_string())?;
    let backup_parent = verified_backup
        .parent()
        .ok_or_else(|| "PATH_UNSAFE".to_string())?;
    let _boundary_lock =
        lock_directories(&[root, source_parent, destination_parent, backup_parent])?;
    let backup_lock = open_locked_regular(verified_backup, false)
        .map_err(|_| "BACKUP_INTEGRITY_FAILED".to_string())?;
    if digest_hex(&sha256_file(verified_backup).map_err(|_| "BACKUP_INTEGRITY_FAILED".to_string())?)
        != expected_backup_digest.to_ascii_lowercase()
    {
        return Err("BACKUP_INTEGRITY_FAILED".into());
    }
    if optional_symlink_metadata(destination)
        .map_err(|_| "PATH_UNSAFE".to_string())?
        .is_some()
    {
        return Err("DESTINATION_ALREADY_EXISTS".into());
    }
    #[cfg(windows)]
    {
        let source_lock = open_locked_regular(source, true)
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        let mut source_for_compare = source_lock
            .try_clone()
            .map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?;
        let mut backup_for_compare = backup_lock
            .try_clone()
            .map_err(|_| "BACKUP_INTEGRITY_FAILED".to_string())?;
        if !same_open_files(&mut source_for_compare, &mut backup_for_compare)
            .map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?
        {
            return Err("SOURCE_CHANGED_BEFORE_APPLY".into());
        }
        rename_locked_source_no_replace(&source_lock, destination)
            .map_err(|_| "APPLY_FAILED".to_string())?;
    }
    #[cfg(not(windows))]
    {
        let source_metadata =
            fs::symlink_metadata(source).map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        if metadata_reparse(&source_metadata) || !source_metadata.is_file() {
            return Err("SOURCE_IDENTITY_UNVERIFIED".into());
        }
        if !same_open_files(
            &mut File::open(source).map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?,
            &mut backup_lock
                .try_clone()
                .map_err(|_| "BACKUP_INTEGRITY_FAILED".to_string())?,
        )
        .map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?
        {
            return Err("SOURCE_CHANGED_BEFORE_APPLY".into());
        }
        rename_no_replace(source, destination).map_err(|_| "APPLY_FAILED".to_string())?;
    }
    Ok(())
}

fn contained(target: &Path, relative: &str) -> Result<PathBuf, &'static str> {
    validate_relative_ref(relative)?;
    let p = target.join(normalize_ref(relative));
    let mut cur = target.to_path_buf();
    for component in normalize_ref(relative).components() {
        cur.push(component);
        match optional_symlink_metadata(&cur).map_err(|_| "PATH_UNSAFE")? {
            Some(metadata) if metadata_reparse(&metadata) => return Err("REPARSE_REJECTED"),
            _ => {}
        }
    }
    Ok(p)
}

fn same_bytes(a: &Path, b: &Path) -> io::Result<bool> {
    let mut x = open_locked_regular(a, false)?;
    let mut y = open_locked_regular(b, false)?;
    let mut bx = [0u8; 8192];
    let mut by = [0u8; 8192];
    loop {
        let nx = x.read(&mut bx)?;
        let ny = y.read(&mut by)?;
        if nx != ny || bx[..nx] != by[..ny] {
            return Ok(false);
        }
        if nx == 0 {
            return Ok(true);
        }
    }
}

fn sha256_file(path: &Path) -> io::Result<[u8; 32]> {
    let mut file = open_locked_regular(path, false)?;
    sha256_open_file(&mut file)
}

fn sha256_open_file(file: &mut File) -> io::Result<[u8; 32]> {
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(hasher.finalize().into());
        }
        hasher.update(&buffer[..read]);
    }
}

/// Read and hash one already-authorized regular file without following a
/// reparse link.  This is intentionally a small read-only adapter around the
/// transaction file primitive; callers do not receive write authority.
/// Read at most `max_bytes` from one regular file opened without following a
/// final reparse point. Oversized files are rejected rather than truncated.
pub(crate) fn read_only_bounded(path: &Path, max_bytes: u64) -> io::Result<Vec<u8>> {
    let leaf = fs::symlink_metadata(path)?;
    if metadata_reparse(&leaf) || !leaf.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "unsafe file"));
    }
    let file = open_locked_regular(path, false)?;
    if file.metadata()?.len() > max_bytes {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "file too large"));
    }
    let mut bytes = Vec::new();
    file.take(max_bytes + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max_bytes {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "file too large"));
    }
    Ok(bytes)
}

pub(crate) fn read_only_file_digest(path: &Path) -> io::Result<(u64, String)> {
    let mut file = open_locked_regular(path, false)?;
    let size = file.metadata()?.len();
    let digest = sha256_open_file(&mut file)?;
    Ok((size, digest_hex(&digest)))
}

fn digest_hex(digest: &[u8; 32]) -> String {
    use std::fmt::Write as _;
    let mut output = String::with_capacity(64);
    for byte in digest {
        write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
    }
    output
}

fn write_new_read_only(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|error| error.to_string())?;
    drop(file);
    let mut permissions = fs::metadata(path)
        .map_err(|error| error.to_string())?
        .permissions();
    permissions.set_readonly(true);
    fs::set_permissions(path, permissions).map_err(|error| error.to_string())
}

fn read_plan(path: &Path) -> Result<PlanRecord, String> {
    let mut file = open_locked_regular(path, false).map_err(|_| "PLAN_INVALID".to_string())?;
    let metadata = file.metadata().map_err(|_| "PLAN_INVALID".to_string())?;
    if metadata_reparse(&metadata)
        || !metadata.is_file()
        || !metadata.permissions().readonly()
        || metadata.len() > 4096
    {
        return Err("PLAN_INVALID".into());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut bytes)
        .map_err(|_| "PLAN_INVALID".to_string())?;
    let record: PlanRecord =
        serde_json::from_slice(&bytes).map_err(|_| "PLAN_INVALID".to_string())?;
    if record.version != PLAN_VERSION
        || !valid_id(&record.transaction_id)
        || !validate_known_pair(&record.source_ref, &record.destination_ref)
    {
        return Err("PLAN_INVALID".into());
    }
    Ok(record)
}

fn read_digest(path: &Path) -> Result<[u8; 32], String> {
    let mut file =
        open_locked_regular(path, false).map_err(|_| "BACKUP_DIGEST_INVALID".to_string())?;
    let metadata = file
        .metadata()
        .map_err(|_| "BACKUP_DIGEST_INVALID".to_string())?;
    if metadata_reparse(&metadata)
        || !metadata.is_file()
        || !metadata.permissions().readonly()
        || metadata.len() != 65
    {
        return Err("BACKUP_DIGEST_INVALID".into());
    }
    let mut bytes = Vec::with_capacity(65);
    file.read_to_end(&mut bytes)
        .map_err(|_| "BACKUP_DIGEST_INVALID".to_string())?;
    if bytes.last() != Some(&b'\n') {
        return Err("BACKUP_DIGEST_INVALID".into());
    }
    let mut digest = [0u8; 32];
    for (index, pair) in bytes[..64].chunks_exact(2).enumerate() {
        let value = std::str::from_utf8(pair)
            .ok()
            .and_then(|text| u8::from_str_radix(text, 16).ok())
            .ok_or_else(|| "BACKUP_DIGEST_INVALID".to_string())?;
        digest[index] = value;
    }
    Ok(digest)
}

fn validate_entry_shape(entry: &JournalEntry) -> Result<(), String> {
    if !valid_id(&entry.transaction_id) {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    match entry.event.as_str() {
        "PREPARED" => {
            if entry.code.is_some() {
                return Err("RECOVERY_JOURNAL_INVALID".into());
            }
            let source = entry
                .source_ref
                .as_deref()
                .ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
            let destination = entry
                .destination_ref
                .as_deref()
                .ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
            if !validate_known_pair(source, destination) {
                return Err("RECOVERY_JOURNAL_INVALID".into());
            }
        }
        "FAILURE" => {
            if entry.code.as_deref().is_none_or(str::is_empty)
                || entry.source_ref.is_some()
                || entry.destination_ref.is_some()
            {
                return Err("RECOVERY_JOURNAL_INVALID".into());
            }
        }
        _ => {
            if phase(&entry.event).is_none()
                || entry.code.is_some()
                || entry.source_ref.is_some()
                || entry.destination_ref.is_some()
            {
                return Err("RECOVERY_JOURNAL_INVALID".into());
            }
        }
    }
    Ok(())
}

fn append_journal(path: &Path, entry: &JournalEntry) -> Result<(), String> {
    append_journal_inner(path, entry, false)
}

fn append_journal_inner(
    path: &Path,
    entry: &JournalEntry,
    fail_sync_after_write: bool,
) -> Result<(), String> {
    validate_entry_shape(entry)?;
    let bytes = serde_json::to_vec(entry).map_err(|e| e.to_string())?;
    let existing = match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if metadata_reparse(&metadata) || !metadata.is_file() {
                return Err("RECOVERY_JOURNAL_INVALID".into());
            }
            journal(path, &entry.transaction_id)?
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(_) => return Err("RECOVERY_JOURNAL_INVALID".into()),
    };
    if existing.is_empty() && entry.event != "PREPARED" {
        return Err("INVALID_STATE".into());
    }
    if let Some(last) = existing.last().and_then(|e| phase(&e.event)) {
        let n = phase(&entry.event).ok_or("INVALID_EVENT")?;
        if !next_allowed(last, n) {
            return Err("INVALID_EVENT_ORDER".into());
        }
    }
    let mut options = OpenOptions::new();
    options.write(true).append(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 0x1;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x00200000;
        options
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    if existing.is_empty() {
        options.create_new(true);
    }
    let mut f = options.open(path).map_err(|e| e.to_string())?;
    let opened_metadata = f.metadata().map_err(|e| e.to_string())?;
    if metadata_reparse(&opened_metadata) || !opened_metadata.is_file() {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    let current = opened_metadata.len();
    let count = fs::read(path)
        .map(|d| d.iter().filter(|b| **b == b'\n').count())
        .unwrap_or(0);
    if current + bytes.len() as u64 + 1 > MAX_JOURNAL_BYTES || count >= MAX_EVENTS {
        return Err("JOURNAL_LIMIT_EXCEEDED".into());
    }
    f.write_all(&bytes)
        .and_then(|_| f.write_all(b"\n"))
        .map_err(|e| e.to_string())?;
    if fail_sync_after_write {
        return Err("INJECTED_JOURNAL_SYNC_FAILURE".into());
    }
    f.sync_all().map_err(|e| e.to_string())
}

fn journal(path: &Path, id: &str) -> Result<Vec<JournalEntry>, String> {
    if !valid_id(id) {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    let mut file =
        open_locked_regular(path, false).map_err(|_| "RECOVERY_JOURNAL_INVALID".to_string())?;
    let metadata = file
        .metadata()
        .map_err(|_| "RECOVERY_JOURNAL_INVALID".to_string())?;
    if metadata_reparse(&metadata) || !metadata.is_file() {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    let mut data = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut data)
        .map_err(|_| "RECOVERY_JOURNAL_INVALID".to_string())?;
    if data.len() as u64 > MAX_JOURNAL_BYTES || data.last() != Some(&b'\n') {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    let body = &data[..data.len() - 1];
    if body.is_empty() {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    let mut out = Vec::new();
    for line in body.split(|b| *b == b'\n') {
        if line.is_empty() {
            return Err("RECOVERY_JOURNAL_INVALID".into());
        }
        if out.len() == MAX_EVENTS {
            return Err("RECOVERY_JOURNAL_INVALID".into());
        }
        let e: JournalEntry =
            serde_json::from_slice(line).map_err(|_| "RECOVERY_JOURNAL_INVALID".to_string())?;
        if e.transaction_id != id {
            return Err("RECOVERY_JOURNAL_INVALID".into());
        }
        validate_entry_shape(&e).map_err(|_| "RECOVERY_JOURNAL_INVALID".to_string())?;
        out.push(e);
    }
    if out.is_empty() {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    let allowed = [
        "PREPARED",
        "APPROVAL_CONSUMED",
        "BACKUP_VERIFIED",
        "PRE_APPLY_REVALIDATED",
        "APPLY_STARTED",
        "APPLIED",
        "VERIFY_SUCCEEDED",
        "COMMITTED",
        "FAILURE",
        "ROLLBACK_STARTED",
        "ROLLED_BACK",
        "RECOVERY_BLOCKED",
        "ABORTED",
    ];
    if out.iter().any(|e| !allowed.contains(&e.event.as_str())) {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    let mut previous = None;
    for e in &out {
        let p = phase(&e.event).ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
        if let Some(prev) = previous {
            if !next_allowed(prev, p) {
                return Err("RECOVERY_JOURNAL_INVALID".into());
            }
        }
        previous = Some(p);
    }
    if out.first().map(|e| e.event.as_str()) != Some("PREPARED") {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    let has_backup = out.iter().any(|e| e.event == "BACKUP_VERIFIED");
    let has_verify = out.iter().any(|e| e.event == "VERIFY_SUCCEEDED");
    if out.iter().any(|e| e.event == "APPLIED") && !has_backup {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    if out.iter().any(|e| e.event == "COMMITTED") && !has_verify {
        return Err("RECOVERY_JOURNAL_INVALID".into());
    }
    Ok(out)
}
fn current_phase(path: &Path, id: &str) -> Result<Phase, String> {
    journal(path, id)?
        .last()
        .and_then(|e| phase(&e.event))
        .ok_or_else(|| "INVALID_STATE".into())
}

fn restore_create_new(backup: &Path, destination: &Path) -> Result<(), String> {
    let mut input =
        open_locked_regular(backup, false).map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| e.to_string())?;
    io::copy(&mut input, &mut output).map_err(|e| e.to_string())?;
    output.sync_all().map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CommitSealState {
    Missing,
    Valid,
    Invalid,
}

pub(crate) struct RenameTransaction {
    plan: SyntheticRenamePlan,
    root: PathBuf,
    target: PathBuf,
    state: PathBuf,
    transaction_dir: PathBuf,
    source: PathBuf,
    destination: PathBuf,
    backup: PathBuf,
    plan_record: PathBuf,
    backup_digest: PathBuf,
    journal: PathBuf,
    commit_seal: PathBuf,
    commit_seal_pending: PathBuf,
    synthetic: bool,
    scope: TransactionScope,
    logic_mod_toggle_evidence: Option<LogicModToggleEvidence>,
    #[cfg(test)]
    fail_append_at: Cell<Option<Phase>>,
    #[cfg(test)]
    fail_sync_after_write_at: Cell<Option<Phase>>,
    #[cfg(test)]
    corrupt_destination_before_commit: Cell<bool>,
    #[cfg(test)]
    corrupt_commit_seal_after_promotion: Cell<bool>,
}

impl RenameTransaction {
    pub(crate) fn prepare(
        root: &Path,
        transaction_id: String,
        source_ref: String,
    ) -> Result<Self, String> {
        if !valid_id(&transaction_id) {
            return Err("INVALID_TRANSACTION_ID".into());
        }
        let (target, state) = fixed_root(root).map_err(str::to_string)?;
        let destination_ref = derive_destination(&source_ref).map_err(str::to_string)?;
        Self::prepare_with_boundary(
            root,
            target,
            state,
            true,
            TransactionScope::Synthetic,
            None,
            transaction_id,
            source_ref,
            destination_ref,
        )
    }

    pub(crate) fn prepare_real(
        root: &Path,
        state: &Path,
        transaction_id: String,
        source_ref: String,
    ) -> Result<Self, String> {
        validate_real_manual_pak_ref(&source_ref).map_err(str::to_string)?;
        let (target, state) = real_root(root, state).map_err(str::to_string)?;
        if discover_real_recovery(&state)?.is_some() {
            return Err("RECOVERY_BLOCKED".into());
        }
        let destination_ref = derive_destination(&source_ref).map_err(str::to_string)?;
        Self::prepare_with_boundary(
            root,
            target,
            state,
            false,
            TransactionScope::ManualPak,
            None,
            transaction_id,
            source_ref,
            destination_ref,
        )
    }

    pub(crate) fn prepare_real_enable(
        root: &Path,
        state: &Path,
        transaction_id: String,
        source_ref: String,
    ) -> Result<Self, String> {
        validate_real_manual_pak_enable_ref(&source_ref).map_err(str::to_string)?;
        let (target, state) = real_root(root, state).map_err(str::to_string)?;
        if discover_real_recovery(&state)?.is_some() {
            return Err("RECOVERY_BLOCKED".into());
        }
        let destination_ref = derive_enable_destination(&source_ref).map_err(str::to_string)?;
        Self::prepare_with_boundary(
            root,
            target,
            state,
            false,
            TransactionScope::ManualPak,
            None,
            transaction_id,
            source_ref,
            destination_ref,
        )
    }

    pub(crate) fn prepare_real_logic_mod_toggle(
        root: &Path,
        state: &Path,
        transaction_id: String,
        source_ref: String,
        enable: bool,
        evidence: LogicModToggleEvidence,
    ) -> Result<Self, String> {
        validate_real_logic_mod_toggle_ref(&source_ref, enable).map_err(str::to_string)?;
        let (target, state) = real_root(root, state).map_err(str::to_string)?;
        if discover_real_logic_mod_toggle_recovery(&state)?.is_some() {
            return Err("RECOVERY_BLOCKED".into());
        }
        let destination_ref = if enable {
            derive_enable_destination(&source_ref)
        } else {
            derive_destination(&source_ref)
        }
        .map_err(str::to_string)?;
        validate_real_logic_mod_toggle_pair(&source_ref, &destination_ref)
            .map_err(str::to_string)?;
        if evidence.source_size == 0
            || evidence.source_sha256.len() != 64
            || !evidence
                .source_sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
            || identity_from_string(&evidence.root_identity).is_err()
            || identity_from_string(&evidence.logicmods_identity).is_err()
            || identity_from_string(&evidence.source_identity).is_err()
        {
            return Err("LOGIC_MOD_EVIDENCE_INVALID".into());
        }
        Self::prepare_with_boundary(
            root,
            target,
            state,
            false,
            TransactionScope::LogicModToggle,
            Some(evidence),
            transaction_id,
            source_ref,
            destination_ref,
        )
    }

    fn prepare_with_boundary(
        root: &Path,
        target: PathBuf,
        state: PathBuf,
        synthetic: bool,
        scope: TransactionScope,
        logic_mod_toggle_evidence: Option<LogicModToggleEvidence>,
        transaction_id: String,
        source_ref: String,
        destination_ref: String,
    ) -> Result<Self, String> {
        let source = contained(&target, &source_ref).map_err(str::to_string)?;
        let destination = contained(&target, &destination_ref).map_err(str::to_string)?;
        let _boundary_lock = lock_directories(&[
            root,
            &target,
            &state,
            source.parent().ok_or_else(|| "PATH_UNSAFE".to_string())?,
        ])?;
        let boundary_matches = if synthetic {
            fixed_root(root).map(|(expected_target, expected_state)| {
                expected_target == target && expected_state == state
            })
        } else {
            real_root(root, &state).map(|(expected_target, expected_state)| {
                expected_target == target && expected_state == state
            })
        }
        .map_err(str::to_string)?;
        if !boundary_matches {
            return Err("PATH_UNSAFE".into());
        }
        if scope == TransactionScope::LogicModToggle {
            ensure_logic_mod_toggle_destination_absent(&destination)?;
        }
        let dir = state.join(&transaction_id);
        match fs::symlink_metadata(&dir) {
            Ok(_) => return Err("TRANSACTION_ALREADY_EXISTS".into()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
        fs::create_dir(&dir).map_err(|e| e.to_string())?;
        let dir_metadata = fs::symlink_metadata(&dir).map_err(|e| e.to_string())?;
        if metadata_reparse(&dir_metadata) || !dir_metadata.is_dir() {
            return Err("TRANSACTION_STATE_UNSAFE".into());
        }
        let journal = dir.join("journal.jsonl");
        let backup = dir.join("backup.bin");
        let plan_record = dir.join("plan.json");
        let backup_digest = dir.join("backup.sha256");
        let commit_seal = dir.join("commit.seal");
        let commit_seal_pending = dir.join("commit.seal.pending");
        let plan = SyntheticRenamePlan {
            transaction_id,
            source_ref,
            destination_ref,
        };
        let plan_bytes = serde_json::to_vec(&PlanRecord {
            version: PLAN_VERSION.into(),
            transaction_id: plan.transaction_id.clone(),
            source_ref: plan.source_ref.clone(),
            destination_ref: plan.destination_ref.clone(),
            root_ref: (!synthetic).then(|| root.to_string_lossy().into_owned()),
        })
        .map_err(|error| error.to_string())?;
        write_new_read_only(&plan_record, &plan_bytes)?;
        append_journal(
            &journal,
            &JournalEntry {
                event: "PREPARED".into(),
                transaction_id: plan.transaction_id.clone(),
                code: None,
                source_ref: Some(plan.source_ref.clone()),
                destination_ref: Some(plan.destination_ref.clone()),
            },
        )
        .map_err(|e| e.to_string())?;
        Ok(Self {
            plan,
            root: root.to_path_buf(),
            target,
            state,
            transaction_dir: dir,
            source,
            destination,
            backup,
            plan_record,
            backup_digest,
            journal,
            commit_seal,
            commit_seal_pending,
            synthetic,
            scope,
            logic_mod_toggle_evidence,
            #[cfg(test)]
            fail_append_at: Cell::new(None),
            #[cfg(test)]
            fail_sync_after_write_at: Cell::new(None),
            #[cfg(test)]
            corrupt_destination_before_commit: Cell::new(false),
            #[cfg(test)]
            corrupt_commit_seal_after_promotion: Cell::new(false),
        })
    }

    fn validate_boundary(&self) -> Result<(), String> {
        let (target, state) = if self.synthetic {
            fixed_root(&self.root).map_err(str::to_string)?
        } else {
            real_root(&self.root, &self.state).map_err(str::to_string)?
        };
        if target != self.target
            || state != self.state
            || self.transaction_dir != self.state.join(&self.plan.transaction_id)
            || self.plan_record != self.transaction_dir.join("plan.json")
            || self.backup_digest != self.transaction_dir.join("backup.sha256")
            || self.commit_seal != self.transaction_dir.join("commit.seal")
            || self.commit_seal_pending != self.transaction_dir.join("commit.seal.pending")
            || contained(&self.target, &self.plan.source_ref).map_err(str::to_string)?
                != self.source
            || contained(&self.target, &self.plan.destination_ref).map_err(str::to_string)?
                != self.destination
        {
            return Err("PATH_UNSAFE".into());
        }
        let dir_metadata = fs::symlink_metadata(&self.transaction_dir)
            .map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
        if metadata_reparse(&dir_metadata) || !dir_metadata.is_dir() {
            return Err("TRANSACTION_STATE_UNSAFE".into());
        }
        let journal_metadata = fs::symlink_metadata(&self.journal)
            .map_err(|_| "RECOVERY_JOURNAL_INVALID".to_string())?;
        if metadata_reparse(&journal_metadata) || !journal_metadata.is_file() {
            return Err("RECOVERY_JOURNAL_INVALID".into());
        }
        let persisted_plan = read_plan(&self.plan_record)?;
        if persisted_plan
            != (PlanRecord {
                version: PLAN_VERSION.into(),
                transaction_id: self.plan.transaction_id.clone(),
                source_ref: self.plan.source_ref.clone(),
                destination_ref: self.plan.destination_ref.clone(),
                root_ref: (!self.synthetic).then(|| self.root.to_string_lossy().into_owned()),
            })
        {
            return Err("PLAN_MISMATCH".into());
        }
        validate_scoped_pair(
            &self.plan.source_ref,
            &self.plan.destination_ref,
            self.scope,
        )
        .map_err(str::to_string)?;
        self.validate_logic_mod_toggle_directories()?;
        let persisted_journal = journal(&self.journal, &self.plan.transaction_id)?;
        let prepared = persisted_journal
            .first()
            .ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
        if prepared.source_ref.as_deref() != Some(self.plan.source_ref.as_str())
            || prepared.destination_ref.as_deref() != Some(self.plan.destination_ref.as_str())
        {
            return Err("PLAN_MISMATCH".into());
        }
        match optional_symlink_metadata(&self.backup) {
            Ok(Some(backup_metadata))
                if metadata_reparse(&backup_metadata) || !backup_metadata.is_file() =>
            {
                return Err("BACKUP_UNSAFE".into())
            }
            Ok(_) => {}
            Err(_) => return Err("BACKUP_UNSAFE".into()),
        }
        match optional_symlink_metadata(&self.backup_digest) {
            Ok(Some(metadata))
                if metadata_reparse(&metadata)
                    || !metadata.is_file()
                    || !metadata.permissions().readonly() =>
            {
                return Err("BACKUP_DIGEST_INVALID".into())
            }
            Ok(_) => {}
            Err(_) => return Err("BACKUP_DIGEST_INVALID".into()),
        }
        let current = persisted_journal
            .last()
            .and_then(|entry| phase(&entry.event))
            .ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
        if self.commit_seal_state()? == CommitSealState::Valid && current != Phase::Committed {
            return Err("COMMIT_SEAL_INVALID".into());
        }
        match optional_symlink_metadata(&self.commit_seal_pending) {
            Ok(Some(metadata)) if metadata_reparse(&metadata) || !metadata.is_file() => {
                return Err("COMMIT_SEAL_INVALID".into())
            }
            Ok(_) => {}
            Err(_) => return Err("COMMIT_SEAL_INVALID".into()),
        }
        Ok(())
    }

    fn validate_logic_mod_toggle_directories(&self) -> Result<(), String> {
        if self.scope != TransactionScope::LogicModToggle {
            return Ok(());
        }
        let evidence = self
            .logic_mod_toggle_evidence
            .as_ref()
            .ok_or_else(|| "LOGIC_MOD_EVIDENCE_MISSING".to_string())?;
        let logicmods = self
            .root
            .join("Pal")
            .join("Content")
            .join("Paks")
            .join("LogicMods");
        let (_, root_identity) = open_verified_directory(&self.root)?;
        let (_, logicmods_identity) = open_verified_directory(&logicmods)
            .map_err(|_| "LOGICMODS_IDENTITY_UNVERIFIED".to_string())?;
        if identity_string(&root_identity) != evidence.root_identity
            || identity_string(&logicmods_identity) != evidence.logicmods_identity
        {
            return Err("ROOT_OR_LOGICMODS_IDENTITY_CHANGED".into());
        }
        Ok(())
    }

    fn validate_logic_mod_toggle_file(
        &self,
        file: &mut File,
        identity_required: bool,
    ) -> Result<(), String> {
        if self.scope != TransactionScope::LogicModToggle {
            return Ok(());
        }
        let evidence = self
            .logic_mod_toggle_evidence
            .as_ref()
            .ok_or_else(|| "LOGIC_MOD_EVIDENCE_MISSING".to_string())?;
        let metadata = file
            .metadata()
            .map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        if metadata.len() != evidence.source_size {
            return Err("SOURCE_SIZE_CHANGED".into());
        }
        let identity =
            query_ntfs_identity(file).map_err(|_| "SOURCE_IDENTITY_UNVERIFIED".to_string())?;
        if identity_required && identity_string(&identity) != evidence.source_identity {
            return Err("SOURCE_IDENTITY_CHANGED".into());
        }
        let digest =
            digest_hex(&digest_handle(file).map_err(|_| "SOURCE_DIGEST_UNVERIFIED".to_string())?);
        if !digest.eq_ignore_ascii_case(&evidence.source_sha256) {
            return Err("SOURCE_DIGEST_CHANGED".into());
        }
        Ok(())
    }

    fn lock_boundary(&self) -> Result<BoundaryLock, String> {
        let mut lock = lock_directories(&[
            &self.root,
            &self.target,
            &self.state,
            &self.transaction_dir,
            self.source
                .parent()
                .ok_or_else(|| "PATH_UNSAFE".to_string())?,
        ])?;
        lock.resources.push(
            open_locked_regular(&self.plan_record, false)
                .map_err(|_| "PLAN_INVALID".to_string())?,
        );
        if optional_symlink_metadata(&self.backup_digest)
            .map_err(|_| "BACKUP_DIGEST_INVALID".to_string())?
            .is_some()
        {
            lock.resources.push(
                open_locked_regular(&self.backup_digest, false)
                    .map_err(|_| "BACKUP_DIGEST_INVALID".to_string())?,
            );
        }
        for seal_path in [&self.commit_seal, &self.commit_seal_pending] {
            if let Some(metadata) = optional_symlink_metadata(seal_path)
                .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?
            {
                if metadata_reparse(&metadata) || !metadata.is_file() {
                    return Err("COMMIT_SEAL_INVALID".into());
                }
                // A regular but unreadable seal is non-authoritative. When it
                // can be opened, retain the handle so its validity cannot race
                // the terminal/recovery decision.
                if let Ok(file) = open_locked_regular(seal_path, false) {
                    lock.resources.push(file);
                }
            }
        }
        self.validate_boundary()?;
        Ok(lock)
    }

    fn commit_seal_bytes(&self) -> Result<Vec<u8>, String> {
        let digest = read_digest(&self.backup_digest)?;
        Ok(format!(
            "{COMMIT_SEAL_VERSION}\n{}\n{}\n",
            self.plan.transaction_id,
            digest_hex(&digest)
        )
        .into_bytes())
    }

    fn commit_seal_state(&self) -> Result<CommitSealState, String> {
        let metadata = match optional_symlink_metadata(&self.commit_seal)
            .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?
        {
            Some(metadata) => metadata,
            None => return Ok(CommitSealState::Missing),
        };
        if metadata_reparse(&metadata) || !metadata.is_file() {
            return Err("COMMIT_SEAL_INVALID".into());
        }
        if !metadata.permissions().readonly() || metadata.len() > 256 {
            return Ok(CommitSealState::Invalid);
        }
        let mut file = match open_locked_regular(&self.commit_seal, false) {
            Ok(file) => file,
            Err(_) => return Ok(CommitSealState::Invalid),
        };
        let mut actual = Vec::with_capacity(metadata.len() as usize);
        if file.read_to_end(&mut actual).is_err() {
            return Ok(CommitSealState::Invalid);
        }
        if actual != self.commit_seal_bytes()? {
            return Ok(CommitSealState::Invalid);
        }
        Ok(CommitSealState::Valid)
    }

    fn commit_seal_valid(&self) -> Result<bool, String> {
        Ok(self.commit_seal_state()? == CommitSealState::Valid)
    }

    fn seal_commit(&self) -> Result<(), String> {
        if current_phase(&self.journal, &self.plan.transaction_id)? != Phase::Committed
            || optional_symlink_metadata(&self.commit_seal)
                .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?
                .is_some()
            || optional_symlink_metadata(&self.commit_seal_pending)
                .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?
                .is_some()
        {
            return Err("COMMIT_SEAL_INVALID".into());
        }
        write_new_read_only(&self.commit_seal_pending, &self.commit_seal_bytes()?)?;
        rename_no_replace(&self.commit_seal_pending, &self.commit_seal)
            .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?;
        #[cfg(test)]
        if self.corrupt_commit_seal_after_promotion.replace(false) {
            let mut permissions = fs::metadata(&self.commit_seal)
                .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?
                .permissions();
            permissions.set_readonly(false);
            fs::set_permissions(&self.commit_seal, permissions)
                .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?;
            fs::write(&self.commit_seal, b"torn-after-promotion\n")
                .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?;
            let mut permissions = fs::metadata(&self.commit_seal)
                .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?
                .permissions();
            permissions.set_readonly(true);
            fs::set_permissions(&self.commit_seal, permissions)
                .map_err(|_| "COMMIT_SEAL_INVALID".to_string())?;
        }
        if !self.commit_seal_valid()? {
            return Err("COMMIT_SEAL_INVALID".into());
        }
        Ok(())
    }

    fn validate_backup_integrity(&self) -> Result<(), String> {
        let metadata = fs::symlink_metadata(&self.backup)
            .map_err(|_| "BACKUP_INTEGRITY_FAILED".to_string())?;
        if metadata_reparse(&metadata) || !metadata.is_file() || !metadata.permissions().readonly()
        {
            return Err("BACKUP_INTEGRITY_FAILED".into());
        }
        let expected = read_digest(&self.backup_digest)?;
        let actual =
            sha256_file(&self.backup).map_err(|_| "BACKUP_INTEGRITY_FAILED".to_string())?;
        if actual != expected {
            return Err("BACKUP_INTEGRITY_FAILED".into());
        }
        Ok(())
    }

    fn append_event(&self, event: &str, code: Option<&str>) -> Result<(), String> {
        let _boundary_lock = self.lock_boundary()?;
        if current_phase(&self.journal, &self.plan.transaction_id)? == Phase::Committed
            && self.commit_seal_state()? == CommitSealState::Valid
        {
            return Err("TRANSACTION_ALREADY_COMMITTED".into());
        }
        let event_phase = phase(event).ok_or_else(|| "INVALID_EVENT".to_string())?;
        #[cfg(test)]
        if self.fail_append_at.get() == Some(event_phase) {
            self.fail_append_at.set(None);
            return Err("INJECTED_JOURNAL_FAILURE".into());
        }
        #[cfg(not(test))]
        let _ = event_phase;
        #[cfg(test)]
        let fail_sync_after_write = if self.fail_sync_after_write_at.get() == Some(event_phase) {
            self.fail_sync_after_write_at.set(None);
            true
        } else {
            false
        };
        #[cfg(not(test))]
        let fail_sync_after_write = false;
        append_journal_inner(
            &self.journal,
            &JournalEntry {
                event: event.into(),
                transaction_id: self.plan.transaction_id.clone(),
                code: code.map(str::to_owned),
                source_ref: None,
                destination_ref: None,
            },
            fail_sync_after_write,
        )
    }

    fn last_phase(&self) -> Result<Phase, String> {
        let _boundary_lock = self.lock_boundary()?;
        current_phase(&self.journal, &self.plan.transaction_id)
    }

    fn record_failure(&self, code: &str) -> Result<(), String> {
        match self.last_phase()? {
            Phase::Failure => Ok(()),
            Phase::Prepared
            | Phase::ApprovalConsumed
            | Phase::BackupVerified
            | Phase::PreApplyRevalidated
            | Phase::ApplyStarted
            | Phase::Applied
            | Phase::VerifySucceeded
            | Phase::Committed
            | Phase::RollbackStarted => self.append_event("FAILURE", Some(code)),
            _ => Err("INVALID_STATE".into()),
        }
    }

    fn abort_before_mutation(&self, code: &str) -> TransactionResult {
        if let Err(error) = self.record_failure(code) {
            return TransactionResult::JournalFailed(error);
        }
        if let Err(error) = self.append_event("ABORTED", None) {
            return TransactionResult::JournalFailed(error);
        }
        TransactionResult::Blocked(code.into())
    }

    fn rollback_after_failure(&self, code: &str) -> TransactionResult {
        let failure_record = self.record_failure(code);
        match self.rollback() {
            Ok(()) => match failure_record {
                Ok(()) => TransactionResult::RolledBack,
                Err(error) => TransactionResult::JournalFailed(error),
            },
            Err(error) => TransactionResult::RollbackFailed(error),
        }
    }

    pub(crate) fn consume_approval(
        &mut self,
        approval: &mut SyntheticApproval,
    ) -> Result<(), String> {
        if approval.consumed || self.last_phase()? != Phase::Prepared {
            return Err("APPROVAL_ALREADY_CONSUMED".into());
        }
        if approval.transaction_id != self.plan.transaction_id
            || approval.source_ref != self.plan.source_ref
            || approval.destination_ref != self.plan.destination_ref
        {
            return Err("APPROVAL_BINDING_MISMATCH".into());
        }
        self.append_event("APPROVAL_CONSUMED", None)?;
        approval.consumed = true;
        Ok(())
    }

    pub(crate) fn approval(&self) -> SyntheticApproval {
        SyntheticApproval {
            transaction_id: self.plan.transaction_id.clone(),
            source_ref: self.plan.source_ref.clone(),
            destination_ref: self.plan.destination_ref.clone(),
            consumed: false,
        }
    }
    pub(crate) fn backup(&self) -> Result<(), String> {
        if self.last_phase()? != Phase::ApprovalConsumed {
            return Err("APPROVAL_REQUIRED".into());
        }
        let _boundary_lock = self.lock_boundary()?;
        if fs::symlink_metadata(&self.source)
            .map(|m| metadata_reparse(&m) || !m.is_file())
            .unwrap_or(true)
        {
            return Err("SOURCE_NOT_REGULAR".into());
        }
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&self.backup)
            .map_err(|_| "BACKUP_ALREADY_EXISTS".to_string())?;
        let mut input = open_locked_regular(&self.source, false).map_err(|e| e.to_string())?;
        io::copy(&mut input, &mut out).map_err(|e| e.to_string())?;
        out.sync_all().map_err(|e| e.to_string())?;
        drop(input);
        drop(out);
        if fs::symlink_metadata(&self.backup)
            .map(|m| metadata_reparse(&m) || !m.is_file())
            .unwrap_or(true)
            || !same_bytes(&self.source, &self.backup)
                .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?
        {
            return Err("BACKUP_VERIFY_FAILED".into());
        }
        let digest = sha256_file(&self.backup).map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
        let digest_text = digest_hex(&digest) + "\n";
        write_new_read_only(&self.backup_digest, digest_text.as_bytes())?;
        let mut backup_permissions = fs::metadata(&self.backup)
            .map_err(|_| "BACKUP_UNSAFE".to_string())?
            .permissions();
        backup_permissions.set_readonly(true);
        fs::set_permissions(&self.backup, backup_permissions)
            .map_err(|_| "BACKUP_UNSAFE".to_string())?;
        let _backup_lock =
            open_locked_regular(&self.backup, false).map_err(|_| "BACKUP_UNSAFE".to_string())?;
        self.validate_backup_integrity()?;
        self.append_event("BACKUP_VERIFIED", None)
    }
    fn revalidate(&self) -> Result<(), String> {
        if self.last_phase()? != Phase::BackupVerified {
            return Err("INVALID_STATE".into());
        }
        let _boundary_lock = self.lock_boundary()?;
        let _backup_lock =
            open_locked_regular(&self.backup, false).map_err(|_| "BACKUP_UNSAFE".to_string())?;
        self.validate_backup_integrity()?;
        let source_metadata = fs::symlink_metadata(&self.source)
            .map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?;
        let backup_metadata =
            fs::symlink_metadata(&self.backup).map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
        if metadata_reparse(&source_metadata)
            || !source_metadata.is_file()
            || metadata_reparse(&backup_metadata)
            || !backup_metadata.is_file()
        {
            return Err("SOURCE_CHANGED_BEFORE_APPLY".into());
        }
        let mut source_handle = open_locked_regular(&self.source, false)
            .map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?;
        self.validate_logic_mod_toggle_file(&mut source_handle, true)?;
        if self.scope == TransactionScope::LogicModToggle {
            ensure_logic_mod_toggle_destination_absent(&self.destination)?;
        } else {
            match optional_symlink_metadata(&self.destination) {
                Ok(Some(_)) => return Err("DESTINATION_APPEARED_BEFORE_APPLY".into()),
                Ok(None) => {}
                Err(_) => return Err("PATH_UNSAFE".into()),
            }
        }
        let same = same_bytes(&self.source, &self.backup)
            .map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?;
        if !same {
            return Err("SOURCE_CHANGED_BEFORE_APPLY".into());
        }
        self.append_event("PRE_APPLY_REVALIDATED", None)
    }
    pub(crate) fn apply(&self) -> Result<(), TransactionResult> {
        self.apply_with_final_gate(|| Ok(()))
    }

    pub(crate) fn apply_with_final_gate<F>(&self, final_gate: F) -> Result<(), TransactionResult>
    where
        F: Fn() -> Result<(), String>,
    {
        match self.last_phase() {
            Ok(Phase::BackupVerified) => {}
            Ok(Phase::Prepared | Phase::ApprovalConsumed) => {
                return Err(TransactionResult::Blocked("BACKUP_REQUIRED".into()))
            }
            Ok(_) => return Err(TransactionResult::Blocked("INVALID_STATE".into())),
            Err(error) => return Err(TransactionResult::Blocked(error)),
        }
        if let Err(error) = self.revalidate() {
            return Err(self.abort_before_mutation(&error));
        }
        if let Err(error) = self.append_event("APPLY_STARTED", None) {
            return Err(self.abort_before_mutation(&error));
        }

        let _boundary_lock = match self.lock_boundary() {
            Ok(lock) => lock,
            Err(error) => return Err(self.abort_before_mutation(&error)),
        };
        let mut backup_lock = match open_locked_regular(&self.backup, false) {
            Ok(file) => file,
            Err(_) => return Err(self.abort_before_mutation("BACKUP_UNSAFE")),
        };
        // Keep the validated source handle open across the final guard and
        // no-replace rename so a competing delete/rename/write cannot swap the
        // path after the identity/content checks.
        let mut source_lock = match open_locked_regular(&self.source, true) {
            Ok(file) => file,
            Err(_) => return Err(self.abort_before_mutation("SOURCE_CHANGED_BEFORE_APPLY")),
        };

        let mut immediate_check = || -> Result<(), String> {
            self.validate_boundary()?;
            self.validate_backup_integrity()?;
            let source_metadata = fs::symlink_metadata(&self.source)
                .map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?;
            let backup_metadata = fs::symlink_metadata(&self.backup)
                .map_err(|_| "BACKUP_VERIFY_FAILED".to_string())?;
            let same = same_open_files(&mut source_lock, &mut backup_lock)
                .map_err(|_| "SOURCE_CHANGED_BEFORE_APPLY".to_string())?;
            self.validate_logic_mod_toggle_file(&mut source_lock, true)?;
            if metadata_reparse(&source_metadata)
                || !source_metadata.is_file()
                || metadata_reparse(&backup_metadata)
                || !backup_metadata.is_file()
                || !same
            {
                return Err("SOURCE_CHANGED_BEFORE_APPLY".into());
            }
            if self.scope == TransactionScope::LogicModToggle {
                ensure_logic_mod_toggle_destination_absent(&self.destination)?;
            } else {
                match optional_symlink_metadata(&self.destination) {
                    Ok(Some(_)) => Err(String::from("DESTINATION_APPEARED_BEFORE_APPLY")),
                    Ok(None) => Ok(()),
                    Err(_) => Err("PATH_UNSAFE".into()),
                }?;
            }
            final_gate()
        };
        if let Err(error) = immediate_check() {
            return Err(self.abort_before_mutation(&error));
        }
        #[cfg(windows)]
        let rename_result = rename_locked_source_no_replace(&source_lock, &self.destination);
        #[cfg(not(windows))]
        let rename_result = rename_no_replace(&self.source, &self.destination);
        if let Err(error) = rename_result {
            let code = match optional_symlink_metadata(&self.destination) {
                Ok(Some(_)) => "DESTINATION_APPEARED_BEFORE_APPLY",
                Ok(None) => "APPLY_RENAME_FAILED",
                Err(_) => "PATH_UNSAFE",
            };
            let _ = error;
            return Err(self.abort_before_mutation(code));
        }
        drop(source_lock);
        if self.append_event("APPLIED", None).is_err() {
            return Err(self.rollback_after_failure("APPLIED_JOURNAL_FAILED"));
        }
        Ok(())
    }
    pub(crate) fn finalize(&self) -> TransactionResult {
        match self.last_phase() {
            Ok(Phase::Applied) => {}
            Ok(_) => return TransactionResult::Blocked("APPLY_REQUIRED".into()),
            Err(error) => return TransactionResult::Blocked(error),
        }
        let commit_attempt = (|| -> Result<(), &'static str> {
            let _boundary_lock = self.lock_boundary().map_err(|_| "VERIFY_FAILED")?;
            let mut destination =
                open_locked_regular(&self.destination, false).map_err(|_| "VERIFY_FAILED")?;
            let mut backup =
                open_locked_regular(&self.backup, false).map_err(|_| "VERIFY_FAILED")?;
            if !self
                .verify_locked(&mut destination, &mut backup)
                .map_err(|_| "VERIFY_FAILED")?
            {
                return Err("VERIFY_FAILED");
            }
            self.append_event("VERIFY_SUCCEEDED", None)
                .map_err(|_| "VERIFY_JOURNAL_FAILED")?;
            #[cfg(test)]
            if self.corrupt_destination_before_commit.replace(false) {
                // A locked destination must reject a competing write. If the
                // platform ever permits it, the final verification below must
                // still prevent COMMITTED.
                let _ = fs::write(&self.destination, b"corrupted-before-commit");
            }
            if !self
                .verify_locked(&mut destination, &mut backup)
                .map_err(|_| "FINAL_VERIFY_FAILED")?
            {
                return Err("FINAL_VERIFY_FAILED");
            }
            self.append_event("COMMITTED", None)
                .map_err(|_| "COMMIT_JOURNAL_FAILED")?;
            self.seal_commit().map_err(|_| "COMMIT_SEAL_FAILED")?;
            Ok(())
        })();
        if let Err(code) = commit_attempt {
            return self.rollback_after_failure(code);
        }
        TransactionResult::Committed
    }

    fn verify_locked(&self, destination: &mut File, backup: &mut File) -> Result<bool, String> {
        self.validate_boundary()?;
        self.validate_backup_integrity()?;
        self.validate_logic_mod_toggle_file(destination, true)?;
        let source_absent = match optional_symlink_metadata(&self.source) {
            Ok(None) => true,
            Ok(Some(_)) => false,
            Err(_) => return Err("PATH_UNSAFE".into()),
        };
        destination
            .seek(SeekFrom::Start(0))
            .map_err(|_| "VERIFY_FAILED".to_string())?;
        backup
            .seek(SeekFrom::Start(0))
            .map_err(|_| "VERIFY_FAILED".to_string())?;
        Ok(source_absent
            && same_open_files(destination, backup).map_err(|_| "VERIFY_FAILED".to_string())?)
    }

    fn verify(&self) -> Result<bool, String> {
        self.validate_boundary()?;
        self.validate_backup_integrity()?;
        let source_absent = match optional_symlink_metadata(&self.source) {
            Ok(None) => true,
            Ok(Some(_)) => false,
            Err(_) => return Err("PATH_UNSAFE".into()),
        };
        let destination_safe = match optional_symlink_metadata(&self.destination) {
            Ok(Some(metadata)) => metadata.is_file() && !metadata_reparse(&metadata),
            Ok(None) => false,
            Err(_) => return Err("PATH_UNSAFE".into()),
        };
        let backup_safe = match optional_symlink_metadata(&self.backup) {
            Ok(Some(metadata)) => metadata.is_file() && !metadata_reparse(&metadata),
            Ok(None) => false,
            Err(_) => return Err("PATH_UNSAFE".into()),
        };
        Ok(source_absent
            && destination_safe
            && backup_safe
            && same_bytes(&self.destination, &self.backup).unwrap_or(false))
    }
    pub(crate) fn rollback(&self) -> Result<(), String> {
        self.rollback_with_expected_destination(self.scope == TransactionScope::LogicModToggle)
    }

    fn rollback_with_expected_destination(
        &self,
        require_destination_match: bool,
    ) -> Result<(), String> {
        let events = journal(&self.journal, &self.plan.transaction_id)
            .map_err(|_| "INVALID_STATE".to_string())?;
        let current = events
            .last()
            .and_then(|entry| phase(&entry.event))
            .ok_or_else(|| "INVALID_STATE".to_string())?;
        let apply_may_have_run = events.iter().any(|entry| entry.event == "APPLY_STARTED");
        if !apply_may_have_run
            || !matches!(
                current,
                Phase::ApplyStarted
                    | Phase::Applied
                    | Phase::VerifySucceeded
                    | Phase::Committed
                    | Phase::Failure
                    | Phase::RollbackStarted
            )
        {
            return Err("ROLLBACK_NOT_APPLIED".into());
        }
        if current != Phase::RollbackStarted {
            self.append_event("ROLLBACK_STARTED", None)?;
        }

        let rollback_result = (|| -> Result<(), String> {
            let _boundary_lock = self.lock_boundary()?;
            let _backup_lock = open_locked_regular(&self.backup, false)
                .map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?;
            self.validate_backup_integrity()?;
            let backup_metadata = fs::symlink_metadata(&self.backup)
                .map_err(|_| "RECOVERY_BACKUP_MISSING".to_string())?;
            if metadata_reparse(&backup_metadata) || !backup_metadata.is_file() {
                return Err("RECOVERY_BACKUP_MISSING".into());
            }
            let source_exists = optional_symlink_metadata(&self.source)
                .map_err(|_| "PATH_UNSAFE".to_string())?
                .is_some();
            let destination_exists = optional_symlink_metadata(&self.destination)
                .map_err(|_| "PATH_UNSAFE".to_string())?
                .is_some();
            if source_exists && destination_exists {
                return Err("ROLLBACK_AMBIGUOUS".into());
            }
            if destination_exists {
                let expected_identity = if self.scope == TransactionScope::LogicModToggle {
                    Some(
                        self.logic_mod_toggle_evidence
                            .as_ref()
                            .ok_or_else(|| "LOGIC_MOD_EVIDENCE_MISSING".to_string())?
                            .source_identity
                            .as_str(),
                    )
                } else {
                    None
                };
                delete_locked_file(
                    &self.destination,
                    require_destination_match.then_some(self.backup.as_path()),
                    expected_identity,
                )?;
            }
            if !source_exists {
                self.validate_boundary()?;
                restore_create_new(&self.backup, &self.source)?;
            }
            self.validate_boundary()?;
            let source_metadata =
                fs::symlink_metadata(&self.source).map_err(|_| "ROLLBACK_FAILED".to_string())?;
            if metadata_reparse(&source_metadata)
                || !source_metadata.is_file()
                || !same_bytes(&self.source, &self.backup).unwrap_or(false)
                || optional_symlink_metadata(&self.destination)
                    .map_err(|_| "PATH_UNSAFE".to_string())?
                    .is_some()
            {
                return Err("ROLLBACK_FAILED".into());
            }
            Ok(())
        })();

        if let Err(error) = rollback_result {
            let _ = self.record_failure("ROLLBACK_FAILED");
            return Err(error);
        }
        self.append_event("ROLLED_BACK", None)
    }
    fn recovery_block(&self, code: &str) -> TransactionResult {
        let result = (|| -> Result<(), String> {
            let current = self.last_phase()?;
            if !matches!(current, Phase::Failure | Phase::RollbackStarted) {
                self.record_failure(code)?;
            }
            self.append_event("RECOVERY_BLOCKED", None)
        })();
        if let Err(error) = result {
            return TransactionResult::JournalFailed(error);
        }
        TransactionResult::RecoveryBlocked(code.into())
    }

    fn recovery_abort(&self, code: &str) -> TransactionResult {
        let result = (|| -> Result<(), String> {
            if self.last_phase()? != Phase::Failure {
                self.record_failure(code)?;
            }
            self.append_event("ABORTED", None)
        })();
        match result {
            Ok(()) => TransactionResult::RolledBack,
            Err(error) => TransactionResult::JournalFailed(error),
        }
    }

    pub(crate) fn recover(&self) -> TransactionResult {
        let _recovery_boundary_lock = match self.lock_boundary() {
            Ok(lock) => lock,
            Err(error) => return TransactionResult::RecoveryBlocked(error),
        };
        let entries = match journal(&self.journal, &self.plan.transaction_id) {
            Ok(x) => x,
            Err(e) => return TransactionResult::RecoveryBlocked(e),
        };
        let current = match entries.last().and_then(|entry| phase(&entry.event)) {
            Some(value) => value,
            None => return TransactionResult::RecoveryBlocked("RECOVERY_JOURNAL_INVALID".into()),
        };
        let sealed_commit = match self.commit_seal_state() {
            Ok(state) => current == Phase::Committed && state == CommitSealState::Valid,
            Err(error) => return TransactionResult::RecoveryBlocked(error),
        };
        if (current == Phase::Committed && sealed_commit)
            || matches!(
                current,
                Phase::RolledBack | Phase::Aborted | Phase::RecoveryBlocked
            )
        {
            return TransactionResult::RecoveryBlocked("RECOVERY_ALREADY_TERMINAL".into());
        }
        if let Err(error) = self.validate_boundary() {
            return TransactionResult::RecoveryBlocked(error);
        }
        let has_verified_backup = entries.iter().any(|entry| entry.event == "BACKUP_VERIFIED");
        let apply_may_have_run = entries.iter().any(|entry| entry.event == "APPLY_STARTED");
        let source_exists = match optional_symlink_metadata(&self.source) {
            Ok(value) => value.is_some(),
            Err(_) => return self.recovery_block("PATH_UNSAFE"),
        };
        let destination_exists = match optional_symlink_metadata(&self.destination) {
            Ok(value) => value.is_some(),
            Err(_) => return self.recovery_block("PATH_UNSAFE"),
        };

        if !has_verified_backup {
            if source_exists && !destination_exists && !apply_may_have_run {
                return self.recovery_abort("ABORTED_BEFORE_BACKUP");
            }
            return self.recovery_block("RECOVERY_BACKUP_MISSING");
        }
        let _boundary_lock = match self.lock_boundary() {
            Ok(lock) => lock,
            Err(error) => return self.recovery_block(&error),
        };
        let _backup_lock = match open_locked_regular(&self.backup, false) {
            Ok(file) => file,
            Err(_) => return self.recovery_block("RECOVERY_BACKUP_MISSING"),
        };
        if self.validate_backup_integrity().is_err() {
            return self.recovery_block("BACKUP_INTEGRITY_FAILED");
        }
        let backup_metadata = match fs::symlink_metadata(&self.backup) {
            Ok(metadata) if metadata.is_file() && !metadata_reparse(&metadata) => metadata,
            _ => return self.recovery_block("RECOVERY_BACKUP_MISSING"),
        };
        let _ = backup_metadata;

        match (source_exists, destination_exists) {
            (true, true) => self.recovery_block("RECOVERY_BLOCKED"),
            (true, false) => {
                if !same_bytes(&self.source, &self.backup).unwrap_or(false) {
                    return self.recovery_block("RECOVERY_SOURCE_MISMATCH");
                }
                if !apply_may_have_run {
                    return self.recovery_abort("RECOVERY_ABORTED");
                }
                match self.rollback_with_expected_destination(false) {
                    Ok(()) => TransactionResult::RolledBack,
                    Err(error) => TransactionResult::RollbackFailed(error),
                }
            }
            (false, true) => {
                if !apply_may_have_run
                    || !same_bytes(&self.destination, &self.backup).unwrap_or(false)
                {
                    return self.recovery_block("RECOVERY_DESTINATION_MISMATCH");
                }
                match self.rollback_with_expected_destination(true) {
                    Ok(()) => TransactionResult::RolledBack,
                    Err(error) => TransactionResult::RollbackFailed(error),
                }
            }
            (false, false) => {
                if !apply_may_have_run {
                    return self.recovery_block("RECOVERY_BLOCKED");
                }
                match self.rollback() {
                    Ok(()) => TransactionResult::RolledBack,
                    Err(error) => TransactionResult::RollbackFailed(error),
                }
            }
        }
    }

    /// Restart entry point: source/destination are recovered only from the
    /// immutable PREPARED journal record, never from caller-supplied refs.
    pub(crate) fn recover_existing(root: &Path, transaction_id: &str) -> TransactionResult {
        Self::recover_existing_at(
            root,
            None,
            transaction_id,
            true,
            TransactionScope::Synthetic,
            None,
        )
    }

    pub(crate) fn recover_existing_real(
        root: &Path,
        state: &Path,
        transaction_id: &str,
    ) -> TransactionResult {
        Self::recover_existing_at(
            root,
            Some(state),
            transaction_id,
            false,
            TransactionScope::ManualPak,
            None,
        )
    }

    pub(crate) fn recover_existing_real_logic_mod_toggle(
        root: &Path,
        state: &Path,
        transaction_id: &str,
        evidence: LogicModToggleEvidence,
    ) -> TransactionResult {
        Self::recover_existing_at(
            root,
            Some(state),
            transaction_id,
            false,
            TransactionScope::LogicModToggle,
            Some(evidence),
        )
    }

    pub(crate) fn open_existing_real(
        root: &Path,
        state: &Path,
        transaction_id: &str,
    ) -> Result<Self, String> {
        Self::open_existing_at(
            root,
            state,
            transaction_id,
            false,
            TransactionScope::ManualPak,
            None,
        )
    }

    pub(crate) fn open_existing_real_logic_mod_toggle(
        root: &Path,
        state: &Path,
        transaction_id: &str,
        evidence: LogicModToggleEvidence,
    ) -> Result<Self, String> {
        Self::open_existing_at(
            root,
            state,
            transaction_id,
            false,
            TransactionScope::LogicModToggle,
            Some(evidence),
        )
    }

    fn open_existing_at(
        root: &Path,
        state: &Path,
        transaction_id: &str,
        synthetic: bool,
        scope: TransactionScope,
        logic_mod_toggle_evidence: Option<LogicModToggleEvidence>,
    ) -> Result<Self, String> {
        if !valid_id(transaction_id) {
            return Err("INVALID_TRANSACTION_ID".into());
        }
        let (target, resolved_state) = if synthetic {
            fixed_root(root).map_err(str::to_string)?
        } else {
            real_root(root, state).map_err(str::to_string)?
        };
        let transaction_dir = resolved_state.join(transaction_id);
        let dir_metadata = fs::symlink_metadata(&transaction_dir)
            .map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
        if metadata_reparse(&dir_metadata) || !dir_metadata.is_dir() {
            return Err("TRANSACTION_STATE_UNSAFE".into());
        }
        let _boundary_lock = lock_directories(&[root, &target, &resolved_state, &transaction_dir])?;
        let plan_record_path = transaction_dir.join("plan.json");
        let persisted_plan = read_plan(&plan_record_path)?;
        let root_text = root.to_string_lossy();
        if persisted_plan.transaction_id != transaction_id
            || (!synthetic && persisted_plan.root_ref.as_deref() != Some(root_text.as_ref()))
        {
            return Err("PLAN_MISMATCH".into());
        }
        let journal_path = transaction_dir.join("journal.jsonl");
        let entries = journal(&journal_path, transaction_id)?;
        let prepared = entries
            .first()
            .ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
        let source_ref = prepared
            .source_ref
            .clone()
            .ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
        let destination_ref = prepared
            .destination_ref
            .clone()
            .ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
        if persisted_plan.source_ref != source_ref
            || persisted_plan.destination_ref != destination_ref
            || validate_scoped_pair(&source_ref, &destination_ref, scope).is_err()
        {
            return Err("PLAN_MISMATCH".into());
        }
        let source = contained(&target, &source_ref).map_err(str::to_string)?;
        let destination = contained(&target, &destination_ref).map_err(str::to_string)?;
        Ok(Self {
            plan: SyntheticRenamePlan {
                transaction_id: transaction_id.into(),
                source_ref,
                destination_ref,
            },
            root: root.to_path_buf(),
            target,
            state: resolved_state,
            transaction_dir: transaction_dir.clone(),
            source,
            destination,
            backup: transaction_dir.join("backup.bin"),
            plan_record: plan_record_path,
            backup_digest: transaction_dir.join("backup.sha256"),
            journal: journal_path,
            commit_seal: transaction_dir.join("commit.seal"),
            commit_seal_pending: transaction_dir.join("commit.seal.pending"),
            synthetic,
            scope,
            logic_mod_toggle_evidence,
            #[cfg(test)]
            fail_append_at: Cell::new(None),
            #[cfg(test)]
            fail_sync_after_write_at: Cell::new(None),
            #[cfg(test)]
            corrupt_destination_before_commit: Cell::new(false),
            #[cfg(test)]
            corrupt_commit_seal_after_promotion: Cell::new(false),
        })
    }

    fn recover_existing_at(
        root: &Path,
        real_state: Option<&Path>,
        transaction_id: &str,
        synthetic: bool,
        scope: TransactionScope,
        logic_mod_toggle_evidence: Option<LogicModToggleEvidence>,
    ) -> TransactionResult {
        if !valid_id(transaction_id) {
            return TransactionResult::RecoveryBlocked("INVALID_TRANSACTION_ID".into());
        }
        let (_, state) = match if synthetic {
            fixed_root(root)
        } else {
            real_state
                .ok_or("INVALID_REAL_ROOT")
                .and_then(|state| real_root(root, state))
        } {
            Ok(v) => v,
            Err(e) => return TransactionResult::RecoveryBlocked(e.into()),
        };
        let transaction_dir = state.join(transaction_id);
        let transaction_metadata = match fs::symlink_metadata(&transaction_dir) {
            Ok(metadata) if metadata.is_dir() && !metadata_reparse(&metadata) => metadata,
            _ => return TransactionResult::RecoveryBlocked("TRANSACTION_STATE_UNSAFE".into()),
        };
        let _ = transaction_metadata;
        let _boundary_lock = match lock_directories(&[root, &state, &transaction_dir]) {
            Ok(lock) => lock,
            Err(error) => return TransactionResult::RecoveryBlocked(error),
        };
        let plan_record_path = transaction_dir.join("plan.json");
        let persisted_plan = match read_plan(&plan_record_path) {
            Ok(record) if record.transaction_id == transaction_id => record,
            _ => return TransactionResult::RecoveryBlocked("PLAN_INVALID".into()),
        };
        let path = transaction_dir.join("journal.jsonl");
        let entries = match journal(&path, transaction_id) {
            Ok(v) => v,
            Err(e) => return TransactionResult::RecoveryBlocked(e),
        };
        let prepared = &entries[0];
        let source_ref = match prepared.source_ref.clone() {
            Some(v) => v,
            None => return TransactionResult::RecoveryBlocked("RECOVERY_JOURNAL_INVALID".into()),
        };
        let destination_ref = match prepared.destination_ref.clone() {
            Some(v) => v,
            None => return TransactionResult::RecoveryBlocked("RECOVERY_JOURNAL_INVALID".into()),
        };
        if validate_scoped_pair(&source_ref, &destination_ref, scope).is_err() {
            return TransactionResult::RecoveryBlocked("RECOVERY_JOURNAL_INVALID".into());
        }
        if !synthetic {
            if persisted_plan.root_ref.as_deref() != Some(root.to_string_lossy().as_ref()) {
                return TransactionResult::RecoveryBlocked("PLAN_MISMATCH".into());
            }
        }
        if persisted_plan.source_ref != source_ref
            || persisted_plan.destination_ref != destination_ref
        {
            return TransactionResult::RecoveryBlocked("PLAN_MISMATCH".into());
        }
        let (target, _) = match if synthetic {
            fixed_root(root)
        } else {
            real_state
                .ok_or("INVALID_REAL_ROOT")
                .and_then(|state| real_root(root, state))
        } {
            Ok(v) => v,
            Err(e) => return TransactionResult::RecoveryBlocked(e.into()),
        };
        let source = match contained(&target, &source_ref) {
            Ok(v) => v,
            Err(e) => return TransactionResult::RecoveryBlocked(e.into()),
        };
        let destination = match contained(&target, &destination_ref) {
            Ok(v) => v,
            Err(e) => return TransactionResult::RecoveryBlocked(e.into()),
        };
        let tx = Self {
            plan: SyntheticRenamePlan {
                transaction_id: transaction_id.into(),
                source_ref,
                destination_ref,
            },
            root: root.to_path_buf(),
            target,
            state: state.clone(),
            transaction_dir: transaction_dir.clone(),
            source,
            destination,
            backup: transaction_dir.join("backup.bin"),
            plan_record: plan_record_path,
            backup_digest: transaction_dir.join("backup.sha256"),
            journal: path,
            commit_seal: transaction_dir.join("commit.seal"),
            commit_seal_pending: transaction_dir.join("commit.seal.pending"),
            synthetic,
            scope,
            logic_mod_toggle_evidence,
            #[cfg(test)]
            fail_append_at: Cell::new(None),
            #[cfg(test)]
            fail_sync_after_write_at: Cell::new(None),
            #[cfg(test)]
            corrupt_destination_before_commit: Cell::new(false),
            #[cfg(test)]
            corrupt_commit_seal_after_promotion: Cell::new(false),
        };
        tx.recover()
    }
}

/// Read-only summary of one rename transaction directory for the Backup
/// Browser. It parses the same plan/journal records that recovery uses and
/// never opens a lock that could block, repair, or mutate the transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RenameTransactionView {
    pub transaction_id: String,
    pub root_ref: Option<String>,
    pub source_ref: String,
    pub destination_ref: String,
    pub last_event: String,
    pub terminal: bool,
    pub backup_size: Option<u64>,
    pub backup_sha256: Option<String>,
    pub event_count: usize,
}

pub(crate) fn inspect_rename_transaction(
    state: &Path,
    transaction_id: &str,
) -> Result<RenameTransactionView, String> {
    if !valid_id(transaction_id) {
        return Err("INVALID_TRANSACTION_ID".into());
    }
    let dir = state.join(transaction_id);
    let metadata = fs::symlink_metadata(&dir).map_err(|_| "TRANSACTION_STATE_UNSAFE".to_string())?;
    if metadata_reparse(&metadata) || !metadata.is_dir() {
        return Err("TRANSACTION_STATE_UNSAFE".into());
    }
    // Hold the directory chain (no-follow) while its records are read.
    let _held = lock_directories(&[&dir])?;
    let plan = read_plan(&dir.join("plan.json"))?;
    if plan.transaction_id != transaction_id {
        return Err("PLAN_MISMATCH".into());
    }
    let entries = journal(&dir.join("journal.jsonl"), transaction_id)?;
    let last_event = entries
        .last()
        .map(|entry| entry.event.clone())
        .ok_or_else(|| "RECOVERY_JOURNAL_INVALID".to_string())?;
    let backup_sha256 = match fs::symlink_metadata(dir.join("backup.sha256")) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        _ => Some(
            read_digest(&dir.join("backup.sha256"))?
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
        ),
    };
    let backup_size = match fs::symlink_metadata(dir.join("backup.bin")) {
        Ok(metadata) if metadata.is_file() && !metadata_reparse(&metadata) => Some(metadata.len()),
        Ok(_) => return Err("BACKUP_STATE_UNSAFE".into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(_) => return Err("BACKUP_STATE_UNSAFE".into()),
    };
    Ok(RenameTransactionView {
        transaction_id: transaction_id.to_owned(),
        root_ref: plan.root_ref,
        source_ref: plan.source_ref,
        destination_ref: plan.destination_ref,
        terminal: matches!(last_event.as_str(), "COMMITTED" | "ROLLED_BACK" | "ABORTED"),
        last_event,
        backup_size,
        backup_sha256,
        event_count: entries.len(),
    })
}

/// Compatibility name retained for the PM-10 synthetic contract and tests.
pub(crate) type SyntheticTransaction = RenameTransaction;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecoveryCandidate {
    pub transaction_id: String,
    pub root_ref: String,
    pub source_ref: String,
    pub destination_ref: String,
    pub operation: RealOperation,
}

/// Discover, but never mutate, one bounded incomplete real transaction.
pub(crate) fn discover_real_recovery(state: &Path) -> Result<Option<RecoveryCandidate>, String> {
    discover_real_recovery_inner(state, false, false, TransactionScope::ManualPak)
}

/// Discover unrelated rename recovery while allowing the LogicMod operation
/// to inspect and recover its own operation-specific journal.
pub(crate) fn discover_real_recovery_for_logic_mod(
    state: &Path,
) -> Result<Option<RecoveryCandidate>, String> {
    discover_real_recovery_inner(state, true, false, TransactionScope::ManualPak)
}

/// Inspect shared write state while allowing LogicMod toggle to discover its
/// own namespace through the operation-specific recovery entry point.
pub(crate) fn discover_real_recovery_for_logic_mod_toggle(
    state: &Path,
) -> Result<Option<RecoveryCandidate>, String> {
    discover_real_recovery_inner(state, false, true, TransactionScope::ManualPak)
}

/// Inspect shared rename state while allowing PM-36 to inspect its own
/// operation-specific update namespace separately.
pub(crate) fn discover_real_recovery_for_logic_mod_update(
    state: &Path,
) -> Result<Option<RecoveryCandidate>, String> {
    discover_real_recovery_inner(state, true, true, TransactionScope::ManualPak)
}

/// Discover an unfinished LogicMod toggle transaction inside its private
/// namespace. Manual PAK recovery never calls this entry point.
pub(crate) fn discover_real_logic_mod_toggle_recovery(
    state: &Path,
) -> Result<Option<RecoveryCandidate>, String> {
    discover_real_recovery_inner(state, false, false, TransactionScope::LogicModToggle)
}

fn discover_real_recovery_inner(
    state: &Path,
    ignore_logic_mod_recovery: bool,
    ignore_logic_mod_toggle: bool,
    scope: TransactionScope,
) -> Result<Option<RecoveryCandidate>, String> {
    let metadata = fs::symlink_metadata(state).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if metadata_reparse(&metadata) || !metadata.is_dir() {
        return Err("RECOVERY_BLOCKED".into());
    }
    let mut found = None;
    for (index, entry) in fs::read_dir(state)
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?
        .enumerate()
    {
        if index >= 16 {
            return Err("RECOVERY_BLOCKED".into());
        }
        let entry = entry.map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let id = entry.file_name().to_string_lossy().into_owned();
        if id == INSTALL_STATE_DIRECTORY {
            if crate::manual_pak_install::has_unfinished_install(state)
                .map_err(|_| "RECOVERY_BLOCKED".to_string())?
            {
                return Err("RECOVERY_BLOCKED".into());
            }
            continue;
        }
        if id == LOGIC_MOD_INSTALL_STATE_DIRECTORY {
            let namespace_metadata =
                fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
            if metadata_reparse(&namespace_metadata) || !namespace_metadata.is_dir() {
                return Err("RECOVERY_BLOCKED".into());
            }
            if !ignore_logic_mod_recovery
                && crate::logic_mod_install::has_unfinished_logic_mod_install(state)
                    .map_err(|_| "RECOVERY_BLOCKED".to_string())?
            {
                return Err("RECOVERY_BLOCKED".into());
            }
            continue;
        }
        if id == LOGIC_MOD_TOGGLE_STATE_DIRECTORY {
            let namespace_metadata =
                fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
            if metadata_reparse(&namespace_metadata) || !namespace_metadata.is_dir() {
                return Err("RECOVERY_BLOCKED".into());
            }
            if !ignore_logic_mod_toggle
                && crate::logic_mod_toggle::has_unfinished_logic_mod_toggle(state)
                    .map_err(|_| "RECOVERY_BLOCKED".to_string())?
            {
                return Err("RECOVERY_BLOCKED".into());
            }
            continue;
        }
        if NON_RENAME_STATE_DIRECTORIES.contains(&id.as_str()) {
            let namespace_metadata =
                fs::symlink_metadata(entry.path()).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
            if metadata_reparse(&namespace_metadata) || !namespace_metadata.is_dir() {
                return Err("RECOVERY_BLOCKED".into());
            }
            continue;
        }
        if !valid_id(&id) {
            return Err("RECOVERY_BLOCKED".into());
        }
        let dir = entry.path();
        let dir_metadata =
            fs::symlink_metadata(&dir).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        if metadata_reparse(&dir_metadata) || !dir_metadata.is_dir() {
            return Err("RECOVERY_BLOCKED".into());
        }
        let plan = read_plan(&dir.join("plan.json"))?;
        if plan.transaction_id != id {
            return Err("RECOVERY_BLOCKED".into());
        }
        let entries = journal(&dir.join("journal.jsonl"), &id)?;
        let current = current_phase(&dir.join("journal.jsonl"), &id)?;
        let root_ref = plan
            .root_ref
            .clone()
            .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
        if !valid_real_root_ref(&root_ref) {
            return Err("RECOVERY_BLOCKED".into());
        }
        let prepared = entries
            .first()
            .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
        let source_ref = prepared
            .source_ref
            .clone()
            .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
        let destination_ref = prepared
            .destination_ref
            .clone()
            .ok_or_else(|| "RECOVERY_BLOCKED".to_string())?;
        if plan.source_ref != source_ref
            || plan.destination_ref != destination_ref
            || validate_scoped_pair(&source_ref, &destination_ref, scope).is_err()
        {
            return Err("RECOVERY_BLOCKED".into());
        }
        match current {
            // These are the only persisted states that can coexist with a
            // fresh real prepare. Aborted and recovery-blocked journals are
            // evidence that the prior transaction was not safely resolved.
            Phase::RolledBack => continue,
            Phase::Committed => {
                if !commit_seal_is_valid(
                    &dir,
                    &plan.transaction_id,
                    &plan.source_ref,
                    &plan.destination_ref,
                    scope,
                )? {
                    return Err("RECOVERY_BLOCKED".into());
                }
                continue;
            }
            Phase::Aborted if scope == TransactionScope::LogicModToggle => continue,
            Phase::Aborted | Phase::RecoveryBlocked => return Err("RECOVERY_BLOCKED".into()),
            _ => {
                real_root(Path::new(&root_ref), state)
                    .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
            }
        }
        let operation = match scope {
            TransactionScope::ManualPak => validate_real_pair(&source_ref, &destination_ref),
            TransactionScope::LogicModToggle => {
                validate_real_logic_mod_toggle_pair(&source_ref, &destination_ref)
            }
            TransactionScope::Synthetic => return Err("RECOVERY_BLOCKED".into()),
        }
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
        let candidate = RecoveryCandidate {
            transaction_id: id,
            root_ref,
            source_ref,
            destination_ref,
            operation,
        };
        if found.is_some() {
            return Err("RECOVERY_BLOCKED".into());
        }
        found = Some(candidate);
    }
    Ok(found)
}

fn commit_seal_is_valid(
    dir: &Path,
    transaction_id: &str,
    source_ref: &str,
    destination_ref: &str,
    scope: TransactionScope,
) -> Result<bool, String> {
    if validate_scoped_pair(source_ref, destination_ref, scope).is_err() {
        return Err("RECOVERY_BLOCKED".into());
    }
    let digest = read_digest(&dir.join("backup.sha256"))?;
    let seal = dir.join("commit.seal");
    let metadata = fs::symlink_metadata(&seal).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    if metadata_reparse(&metadata)
        || !metadata.is_file()
        || !metadata.permissions().readonly()
        || metadata.len() > 256
    {
        return Ok(false);
    }
    let mut file = open_locked_regular(&seal, false).map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut bytes)
        .map_err(|_| "RECOVERY_BLOCKED".to_string())?;
    Ok(bytes
        == format!(
            "{COMMIT_SEAL_VERSION}\n{transaction_id}\n{}\n",
            digest_hex(&digest)
        )
        .as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn b5_file_id_info_identity_uses_canonical_pair_format() {
        let identifier = [
            0x1e, 0x7c, 0x04, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(
            format_file_id_info_identity(0x01dafe0bbf176dd0, &identifier).unwrap(),
            r#"{"volumeSerialNumber":"01dafe0bbf176dd0","fileId128":"1e7c0400000003000000000000000000"}"#
        );
        assert!(format_file_id_info_identity(0, &identifier).is_err());
        assert!(format_file_id_info_identity(1, &[0; 16]).is_err());
    }

    #[test]
    fn b5_identity_normalization_compares_structure_not_json_field_order() {
        let reordered = r#"{"fileId128":"1e7c0400000003000000000000000000","volumeSerialNumber":"01dafe0bbf176dd0"}"#;
        assert_eq!(
            canonical_file_id_info_identity(reordered).unwrap(),
            r#"{"volumeSerialNumber":"01dafe0bbf176dd0","fileId128":"1e7c0400000003000000000000000000"}"#
        );
        assert!(canonical_file_id_info_identity(
            r#"{"volumeSerialNumber":"01dafe0bbf176dd0","fileId128":"1E7C0400000003000000000000000000"}"#
        )
        .is_err());
        assert!(canonical_file_id_info_identity(
            r#"{"volumeSerialNumber":"01dafe0bbf176dd0","fileId128":"1e7c0400000003000000000000000000","marker":true}"#
        )
        .is_err());
    }

    fn lab() -> PathBuf {
        let r = std::env::temp_dir().join(format!(
            "palguard-pm10-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(r.join("target/Pal/Content/Paks")).unwrap();
        fs::create_dir_all(r.join("state")).unwrap();
        fs::write(r.join(".palguard-pm10-synthetic-root"), SENTINEL).unwrap();
        r
    }
    fn tx(r: &Path) -> SyntheticTransaction {
        SyntheticTransaction::prepare(r, "tx1".into(), r"Pal\Content\Paks\Example.pak".into())
            .unwrap()
    }
    fn real_lab() -> (PathBuf, PathBuf) {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("palguard-pm11-recovery-{suffix}"));
        let state = root.join("app-data/write-transactions/manual-pak-disable-v1");
        fs::create_dir_all(root.join("Pal/Content/Paks")).unwrap();
        fs::create_dir_all(&state).unwrap();
        fs::write(root.join("Pal/Content/Paks/Example.pak"), b"real").unwrap();
        (root, state)
    }
    #[test]
    fn success_and_journal() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"abc").unwrap();
        let mut t = tx(&r);
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        assert_eq!(t.finalize(), TransactionResult::Committed);
        assert!(!t.source.exists());
        assert_eq!(fs::read(t.destination).unwrap(), b"abc");
        assert!(fs::read_to_string(t.journal).unwrap().contains("COMMITTED"));
    }
    #[test]
    fn paths_and_protected() {
        for p in [
            r"..\x.pak",
            r"C:\x.pak",
            r"\\server\x.pak",
            r"x.pak.disabled",
            r"Pal-Windows.pak",
        ] {
            assert!(derive_destination(p).is_err());
        }
    }
    #[test]
    fn approval_reuse_and_mismatch() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"x").unwrap();
        let mut t = tx(&r);
        let mut bad = SyntheticApproval {
            transaction_id: "other".into(),
            source_ref: t.plan.source_ref.clone(),
            destination_ref: t.plan.destination_ref.clone(),
            consumed: false,
        };
        assert_eq!(
            t.consume_approval(&mut bad).unwrap_err(),
            "APPROVAL_BINDING_MISMATCH"
        );
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        assert_eq!(
            t.consume_approval(&mut a).unwrap_err(),
            "APPROVAL_ALREADY_CONSUMED"
        );
    }
    #[test]
    fn source_change_blocks() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"x").unwrap();
        let mut t = tx(&r);
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        t.backup().unwrap();
        fs::write(&t.source, b"changed").unwrap();
        assert_eq!(t.revalidate().unwrap_err(), "SOURCE_CHANGED_BEFORE_APPLY");
    }
    #[test]
    fn corrupt_destination_rolls_back_from_backup() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"x").unwrap();
        let mut t = tx(&r);
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        fs::write(&t.destination, b"bad").unwrap();
        assert_eq!(t.finalize(), TransactionResult::RolledBack);
        assert_eq!(fs::read(&t.source).unwrap(), b"x");
        assert_eq!(fs::read(&t.backup).unwrap(), b"x");
        assert!(!t.destination.exists());
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::RolledBack);
    }
    #[test]
    fn recovery_ambiguous() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"x").unwrap();
        let mut t = tx(&r);
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        t.backup().unwrap();
        fs::write(&t.destination, b"x").unwrap();
        assert!(matches!(t.recover(), TransactionResult::RecoveryBlocked(_)));
    }
    #[test]
    fn invalid_journal_blocks() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"x").unwrap();
        let t = tx(&r);
        fs::write(&t.journal, b"{bad}\n").unwrap();
        assert!(matches!(t.recover(), TransactionResult::RecoveryBlocked(_)));
    }

    #[test]
    fn case_a_success_committed_with_verified_backup() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        assert_eq!(t.finalize(), TransactionResult::Committed);
        assert_eq!(fs::read(&t.backup).unwrap(), b"a");
        let journal_text = fs::read_to_string(&t.journal).unwrap();
        let last = journal_text.lines().last().unwrap();
        assert_eq!(
            serde_json::from_str::<JournalEntry>(last).unwrap().event,
            "COMMITTED"
        );
        assert!(t.commit_seal_valid().unwrap());
        assert!(!t.commit_seal_pending.exists());
    }
    #[test]
    fn case_b_destination_exists_blocks() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak.disabled"), b"b").unwrap();
        let mut t = tx(&r);
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        t.backup().unwrap();
        assert_eq!(
            t.apply().unwrap_err(),
            TransactionResult::Blocked("DESTINATION_APPEARED_BEFORE_APPLY".into())
        );
        assert_eq!(fs::read(t.source).unwrap(), b"a");
        assert_eq!(fs::read(t.destination).unwrap(), b"b");
    }

    #[test]
    fn recovery_blocked_state_blocks_new_real_prepare() {
        let (root, state) = real_lab();
        let transaction = RenameTransaction::prepare_real(
            &root,
            &state,
            "blocked-test".into(),
            r"Pal\Content\Paks\Example.pak".into(),
        )
        .unwrap();
        transaction
            .append_event("FAILURE", Some("synthetic-failure"))
            .unwrap();
        transaction.append_event("RECOVERY_BLOCKED", None).unwrap();

        assert_eq!(
            discover_real_recovery(&state).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn incomplete_real_transaction_blocks_direct_new_prepare() {
        let (root, state) = real_lab();
        RenameTransaction::prepare_real(
            &root,
            &state,
            "incomplete-test".into(),
            r"Pal\Content\Paks\Example.pak".into(),
        )
        .unwrap();

        let result = RenameTransaction::prepare_real(
            &root,
            &state,
            "second-test".into(),
            r"Pal\Content\Paks\Example.pak".into(),
        );
        assert_eq!(result.err().as_deref(), Some("RECOVERY_BLOCKED"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn aborted_state_blocks_new_real_prepare() {
        let (root, state) = real_lab();
        let transaction = RenameTransaction::prepare_real(
            &root,
            &state,
            "aborted-test".into(),
            r"Pal\Content\Paks\Example.pak".into(),
        )
        .unwrap();
        transaction.append_event("ABORTED", None).unwrap();

        assert_eq!(
            discover_real_recovery(&state).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn corrupt_terminal_plan_blocks_new_real_prepare() {
        let (root, state) = real_lab();
        let mut transaction = RenameTransaction::prepare_real(
            &root,
            &state,
            "corrupt-terminal-test".into(),
            r"Pal\Content\Paks\Example.pak".into(),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        transaction.apply().unwrap();
        assert_eq!(transaction.finalize(), TransactionResult::Committed);

        let mut plan = read_plan(&transaction.plan_record).unwrap();
        plan.root_ref = None;
        let mut permissions = fs::metadata(&transaction.plan_record)
            .unwrap()
            .permissions();
        permissions.set_readonly(false);
        fs::set_permissions(&transaction.plan_record, permissions).unwrap();
        fs::write(&transaction.plan_record, serde_json::to_vec(&plan).unwrap()).unwrap();
        let mut permissions = fs::metadata(&transaction.plan_record)
            .unwrap()
            .permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&transaction.plan_record, permissions).unwrap();

        assert_eq!(
            discover_real_recovery(&state).unwrap_err(),
            "RECOVERY_BLOCKED"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn operation_namespaces_are_not_parsed_as_rename_plans() {
        let (root, state) = real_lab();
        for namespace in NON_RENAME_STATE_DIRECTORIES {
            fs::create_dir(state.join(namespace)).unwrap();
        }

        assert_eq!(discover_real_recovery(&state).unwrap(), None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn unknown_planless_state_still_fails_closed() {
        let (root, state) = real_lab();
        fs::create_dir(state.join("unknown-state")).unwrap();

        assert_eq!(discover_real_recovery(&state).unwrap_err(), "PLAN_INVALID");
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(windows)]
    #[test]
    fn verified_source_handle_controls_rename_and_blocks_path_swap() {
        let r = lab();
        let source = r.join("target/Pal/Content/Paks/Example.pak");
        let destination = r.join("target/Pal/Content/Paks/Example.pak.disabled");
        fs::write(&source, b"source-object").unwrap();
        let source_lock = open_locked_regular(&source, true).unwrap();

        assert!(fs::rename(&source, r.join("target/Pal/Content/Paks/replacement.pak")).is_err());
        rename_locked_source_no_replace(&source_lock, &destination).unwrap();
        drop(source_lock);

        assert!(!source.exists());
        assert_eq!(fs::read(destination).unwrap(), b"source-object");
    }
    #[test]
    fn case_c_missing_sentinel_blocks() {
        let r = lab();
        fs::remove_file(r.join(".palguard-pm10-synthetic-root")).unwrap();
        assert!(SyntheticTransaction::prepare(&r, "x".into(), "x.pak".into()).is_err());
        assert_eq!(fs::read_dir(r.join("state")).unwrap().count(), 0);
        assert_eq!(
            fs::read_dir(r.join("target/Pal/Content/Paks"))
                .unwrap()
                .count(),
            0
        );
    }
    #[test]
    fn case_d_absolute_and_traversal_rejected() {
        assert!(derive_destination(r"C:\x.pak").is_err());
        assert!(derive_destination(r"..\x.pak").is_err());
    }
    #[test]
    fn case_e_disabled_source_rejected() {
        assert!(derive_destination("x.pak.disabled").is_err());
    }
    #[test]
    fn enable_transaction_uses_the_reverse_pair_and_commits() {
        let (root, state) = real_lab();
        let source = root.join("Pal/Content/Paks/Example.pak.disabled");
        fs::rename(root.join("Pal/Content/Paks/Example.pak"), &source).unwrap();
        let mut transaction = RenameTransaction::prepare_real_enable(
            &root,
            &state,
            "enable-test".into(),
            r"Pal\Content\Paks\Example.pak.disabled".into(),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        transaction.apply().unwrap();
        assert_eq!(transaction.finalize(), TransactionResult::Committed);
        assert!(!source.exists());
        assert_eq!(
            fs::read(root.join("Pal/Content/Paks/Example.pak")).unwrap(),
            b"real"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn enable_rejects_double_disabled_and_protected_sources() {
        assert!(derive_enable_destination("x.pak.disabled.disabled").is_err());
        assert!(derive_enable_destination("Pal\\Content\\Paks\\Pal-Windows.pak.disabled").is_err());
        assert!(
            validate_real_manual_pak_enable_ref("Pal\\Content\\Paks\\Nested/Foo.pak.disabled")
                .is_err()
        );
    }

    #[test]
    fn enable_recovery_is_classified_as_enable() {
        let (root, state) = real_lab();
        fs::rename(
            root.join("Pal/Content/Paks/Example.pak"),
            root.join("Pal/Content/Paks/Example.pak.disabled"),
        )
        .unwrap();
        RenameTransaction::prepare_real_enable(
            &root,
            &state,
            "enable-recovery-test".into(),
            r"Pal\Content\Paks\Example.pak.disabled".into(),
        )
        .unwrap();
        let candidate = discover_real_recovery(&state).unwrap().unwrap();
        assert_eq!(candidate.operation, RealOperation::Enable);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn real_disable_recovery_restores_the_persisted_disable_source() {
        let (root, state) = real_lab();
        let mut transaction = RenameTransaction::prepare_real(
            &root,
            &state,
            "disable-recovery-test".into(),
            r"Pal\Content\Paks\Example.pak".into(),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        transaction.apply().unwrap();

        assert_eq!(
            RenameTransaction::recover_existing_real(&root, &state, "disable-recovery-test"),
            TransactionResult::RolledBack
        );
        assert!(root.join("Pal/Content/Paks/Example.pak").exists());
        assert!(!root.join("Pal/Content/Paks/Example.pak.disabled").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn real_enable_recovery_restores_the_persisted_enable_source() {
        let (root, state) = real_lab();
        fs::rename(
            root.join("Pal/Content/Paks/Example.pak"),
            root.join("Pal/Content/Paks/Example.pak.disabled"),
        )
        .unwrap();
        let mut transaction = RenameTransaction::prepare_real_enable(
            &root,
            &state,
            "enable-recovery-round-trip".into(),
            r"Pal\Content\Paks\Example.pak.disabled".into(),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        transaction.apply().unwrap();

        assert_eq!(
            RenameTransaction::recover_existing_real(&root, &state, "enable-recovery-round-trip"),
            TransactionResult::RolledBack
        );
        assert!(!root.join("Pal/Content/Paks/Example.pak").exists());
        assert!(root.join("Pal/Content/Paks/Example.pak.disabled").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn case_f_pal_windows_rejected() {
        assert_eq!(
            derive_destination("Pal-Windows.pak"),
            Err("PROTECTED_SOURCE")
        );
    }
    #[test]
    fn case_g_apply_without_approval_or_backup_rejected() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let t = tx(&r);
        assert_eq!(
            t.apply().unwrap_err(),
            TransactionResult::Blocked("BACKUP_REQUIRED".into())
        );
        let mut mismatched = SyntheticApproval {
            transaction_id: t.plan.transaction_id.clone(),
            source_ref: r"Pal\Content\Paks\Other.pak".into(),
            destination_ref: r"Pal\Content\Paks\Other.pak.disabled".into(),
            consumed: false,
        };
        let mut t = t;
        assert_eq!(
            t.consume_approval(&mut mismatched).unwrap_err(),
            "APPROVAL_BINDING_MISMATCH"
        );
        assert!(!t.backup.exists());
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
    }

    #[test]
    fn final_apply_gate_blocks_before_mutation() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        assert_eq!(
            t.apply_with_final_gate(|| Err("PROCESS_RUNNING".into()))
                .unwrap_err(),
            TransactionResult::Blocked("PROCESS_RUNNING".into())
        );
        assert!(t.source.exists());
        assert!(!t.destination.exists());
    }

    #[test]
    fn case_h_approval_reuse_rejected() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        assert_eq!(
            t.consume_approval(&mut a).unwrap_err(),
            "APPROVAL_ALREADY_CONSUMED"
        );
    }
    #[test]
    fn case_i_changed_source_rejected() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        fs::write(&t.source, b"changed").unwrap();
        assert_eq!(t.revalidate().unwrap_err(), "SOURCE_CHANGED_BEFORE_APPLY");
        assert_eq!(fs::read(&t.source).unwrap(), b"changed");
        assert!(!t.destination.exists());
    }
    #[test]
    fn case_j_verify_failure_rolls_back() {
        corrupt_destination_rolls_back_from_backup();
    }
    #[test]
    fn case_k_interrupted_restart_case_three() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut a = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut a).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RolledBack
        );
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::RolledBack);
    }
    #[test]
    fn case_l_ambiguous_recovery_preserves_both() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        restore_create_new(&t.backup, &t.source).unwrap();
        let source_before = fs::read(&t.source).unwrap();
        let destination_before = fs::read(&t.destination).unwrap();
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RecoveryBlocked("RECOVERY_BLOCKED".into())
        );
        assert_eq!(fs::read(&t.source).unwrap(), source_before);
        assert_eq!(fs::read(&t.destination).unwrap(), destination_before);
    }
    #[test]
    fn case_m_invalid_journal_blocks() {
        invalid_journal_blocks();
    }
    #[test]
    fn case_n_reparse_attribute_classification() {
        assert!(has_reparse_attribute(FILE_ATTRIBUTE_REPARSE_POINT));
        assert!(!has_reparse_attribute(0));
    }

    #[test]
    fn recovery_case_one_aborts_without_target_mutation() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RolledBack
        );
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::Aborted);
    }

    #[test]
    fn recovery_case_three_restores_missing_source_from_backup() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        fs::remove_file(&t.destination).unwrap();
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RolledBack
        );
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
    }

    #[test]
    fn applied_journal_failure_automatically_rolls_back() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.fail_append_at.set(Some(Phase::Applied));
        assert_eq!(t.apply().unwrap_err(), TransactionResult::RolledBack);
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::RolledBack);
    }

    #[test]
    fn verify_journal_failure_cannot_commit_and_rolls_back() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        t.fail_append_at.set(Some(Phase::VerifySucceeded));
        assert_eq!(t.finalize(), TransactionResult::RolledBack);
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
    }

    #[test]
    fn commit_journal_failure_cannot_commit_and_rolls_back() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        t.fail_append_at.set(Some(Phase::Committed));
        assert_eq!(t.finalize(), TransactionResult::RolledBack);
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
    }

    #[test]
    fn commit_sync_failure_after_visible_write_rolls_back() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        t.fail_sync_after_write_at.set(Some(Phase::Committed));
        assert_eq!(t.finalize(), TransactionResult::RolledBack);
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
        assert!(!t.commit_seal.exists());
        let events = journal(&t.journal, "tx1").unwrap();
        assert!(events.iter().any(|entry| entry.event == "COMMITTED"));
        assert_eq!(events.last().unwrap().event, "ROLLED_BACK");
    }

    #[test]
    fn failure_append_fault_is_surfaced_after_successful_rollback() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        fs::write(&t.destination, b"corrupt").unwrap();
        t.fail_append_at.set(Some(Phase::Failure));
        assert_eq!(
            t.finalize(),
            TransactionResult::JournalFailed("INJECTED_JOURNAL_FAILURE".into())
        );
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::RolledBack);
    }

    #[test]
    fn blank_journal_line_blocks_recovery_without_target_mutation() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let t = tx(&r);
        let mut bytes = fs::read(&t.journal).unwrap();
        bytes.push(b'\n');
        fs::write(&t.journal, bytes).unwrap();
        assert!(matches!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RecoveryBlocked(_)
        ));
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
    }

    #[test]
    fn restart_rolls_back_unsealed_committed_record() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        t.append_event("VERIFY_SUCCEEDED", None).unwrap();
        t.append_event("COMMITTED", None).unwrap();
        assert!(!t.commit_seal.exists());
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RolledBack
        );
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::RolledBack);
    }

    #[test]
    fn restart_rolls_back_torn_commit_seal() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        t.append_event("VERIFY_SUCCEEDED", None).unwrap();
        t.append_event("COMMITTED", None).unwrap();
        write_new_read_only(&t.commit_seal, b"torn\n").unwrap();
        assert_eq!(t.commit_seal_state().unwrap(), CommitSealState::Invalid);
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RolledBack
        );
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::RolledBack);
    }

    #[test]
    fn seal_validation_failure_after_promotion_rolls_back() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        t.corrupt_commit_seal_after_promotion.set(true);
        assert_eq!(t.finalize(), TransactionResult::RolledBack);
        assert_eq!(t.commit_seal_state().unwrap(), CommitSealState::Invalid);
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::RolledBack);
    }

    #[test]
    fn valid_seal_is_terminal_on_restart() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        assert_eq!(t.finalize(), TransactionResult::Committed);
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RecoveryBlocked("RECOVERY_ALREADY_TERMINAL".into())
        );
        assert!(!t.source.exists());
        assert_eq!(fs::read(&t.destination).unwrap(), b"a");
        assert!(t.commit_seal_valid().unwrap());
    }

    #[test]
    fn valid_seal_rejects_direct_rollback_and_post_commit_event() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        assert_eq!(t.finalize(), TransactionResult::Committed);
        assert_eq!(t.rollback().unwrap_err(), "TRANSACTION_ALREADY_COMMITTED");
        assert_eq!(
            t.append_event("FAILURE", Some("LATE_FAILURE")).unwrap_err(),
            "TRANSACTION_ALREADY_COMMITTED"
        );
        assert!(!t.source.exists());
        assert_eq!(fs::read(&t.destination).unwrap(), b"a");
        assert_eq!(current_phase(&t.journal, "tx1").unwrap(), Phase::Committed);
    }

    #[test]
    fn valid_seal_with_appended_journal_event_blocks_without_rollback() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        assert_eq!(t.finalize(), TransactionResult::Committed);
        append_journal(
            &t.journal,
            &JournalEntry {
                event: "FAILURE".into(),
                transaction_id: "tx1".into(),
                code: Some("TAMPERED_POST_COMMIT".into()),
                source_ref: None,
                destination_ref: None,
            },
        )
        .unwrap();
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RecoveryBlocked("COMMIT_SEAL_INVALID".into())
        );
        assert!(!t.source.exists());
        assert_eq!(fs::read(&t.destination).unwrap(), b"a");
    }

    #[test]
    fn no_replace_rename_preserves_existing_destination() {
        let r = lab();
        let source = r.join("target/Pal/Content/Paks/source.pak");
        let destination = r.join("target/Pal/Content/Paks/source.pak.disabled");
        fs::write(&source, b"source").unwrap();
        fs::write(&destination, b"destination").unwrap();
        assert!(rename_no_replace(&source, &destination).is_err());
        assert_eq!(fs::read(source).unwrap(), b"source");
        assert_eq!(fs::read(destination).unwrap(), b"destination");
    }

    #[cfg(windows)]
    #[test]
    fn file_id_descriptor_matches_windows_abi_and_little_endian_file_id() {
        let file_id = 0x0003_0000_0004_7c1e_u64;
        let descriptor = FileIdDescriptor {
            size: std::mem::size_of::<FileIdDescriptor>() as u32,
            id_type: 0,
            file_id,
            _extended_file_id_padding: [0; 8],
        };
        assert_eq!(std::mem::size_of::<FileIdDescriptor>(), 24);
        assert_eq!(std::mem::offset_of!(FileIdDescriptor, file_id), 8);
        let bytes = unsafe {
            std::slice::from_raw_parts(
                (&descriptor as *const FileIdDescriptor).cast::<u8>(),
                std::mem::size_of::<FileIdDescriptor>(),
            )
        };
        assert_eq!(&bytes[8..16], &file_id.to_le_bytes());
        assert!(bytes[16..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn impossible_journal_order_blocks_recovery_without_target_mutation() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let t = tx(&r);
        let entries = [
            JournalEntry {
                event: "PREPARED".into(),
                transaction_id: "tx1".into(),
                code: None,
                source_ref: Some(t.plan.source_ref.clone()),
                destination_ref: Some(t.plan.destination_ref.clone()),
            },
            JournalEntry {
                event: "VERIFY_SUCCEEDED".into(),
                transaction_id: "tx1".into(),
                code: None,
                source_ref: None,
                destination_ref: None,
            },
        ];
        let bytes = entries
            .iter()
            .map(|entry| serde_json::to_string(entry).unwrap())
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        fs::write(&t.journal, bytes).unwrap();
        assert!(matches!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RecoveryBlocked(_)
        ));
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
    }

    #[test]
    fn sha256_streaming_matches_known_vector() {
        let mut hasher = Sha256::new();
        hasher.update(b"a");
        hasher.update(b"bc");
        let digest: [u8; 32] = hasher.finalize().into();
        assert_eq!(
            digest_hex(&digest),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn modified_backup_is_never_used_for_rollback_or_commit() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        let mut permissions = fs::metadata(&t.backup).unwrap().permissions();
        permissions.set_readonly(false);
        fs::set_permissions(&t.backup, permissions).unwrap();
        fs::write(&t.backup, b"tampered").unwrap();
        let mut permissions = fs::metadata(&t.backup).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&t.backup, permissions).unwrap();
        assert!(matches!(t.finalize(), TransactionResult::RollbackFailed(_)));
        assert!(!t.source.exists());
        assert_eq!(fs::read(&t.destination).unwrap(), b"a");
    }

    #[test]
    fn tampered_plan_record_blocks_restart_recovery() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let t = tx(&r);
        let mut permissions = fs::metadata(&t.plan_record).unwrap().permissions();
        permissions.set_readonly(false);
        fs::set_permissions(&t.plan_record, permissions).unwrap();
        let tampered = PlanRecord {
            version: PLAN_VERSION.into(),
            transaction_id: "tx1".into(),
            source_ref: r"Pal\Content\Paks\Other.pak".into(),
            destination_ref: r"Pal\Content\Paks\Other.pak.disabled".into(),
            root_ref: None,
        };
        fs::write(&t.plan_record, serde_json::to_vec(&tampered).unwrap()).unwrap();
        let mut permissions = fs::metadata(&t.plan_record).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&t.plan_record, permissions).unwrap();
        assert_eq!(
            SyntheticTransaction::recover_existing(&r, "tx1"),
            TransactionResult::RecoveryBlocked("PLAN_MISMATCH".into())
        );
        assert_eq!(fs::read(&t.source).unwrap(), b"a");
        assert!(!t.destination.exists());
    }

    #[test]
    fn competing_write_between_verify_and_commit_is_blocked_or_detected() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        t.corrupt_destination_before_commit.set(true);
        #[cfg(windows)]
        {
            assert_eq!(t.finalize(), TransactionResult::Committed);
            assert_eq!(fs::read(&t.destination).unwrap(), b"a");
        }
        #[cfg(not(windows))]
        {
            assert_eq!(t.finalize(), TransactionResult::RolledBack);
            assert_eq!(fs::read(&t.source).unwrap(), b"a");
        }
    }

    #[test]
    fn locked_delete_refuses_mismatched_destination() {
        let r = lab();
        let destination = r.join("target/Pal/Content/Paks/Example.pak.disabled");
        let expected = r.join("target/Pal/Content/Paks/expected.bin");
        fs::write(&destination, b"replacement").unwrap();
        fs::write(&expected, b"expected").unwrap();
        assert_eq!(
            delete_locked_file(&destination, Some(&expected), None).unwrap_err(),
            "RECOVERY_DESTINATION_MISMATCH"
        );
        assert_eq!(fs::read(destination).unwrap(), b"replacement");
    }

    #[test]
    fn rollback_failure_is_never_success() {
        let r = lab();
        fs::write(r.join("target/Pal/Content/Paks/Example.pak"), b"a").unwrap();
        let mut t = tx(&r);
        let mut approval = SyntheticApproval::test_only(&t.plan);
        t.consume_approval(&mut approval).unwrap();
        t.backup().unwrap();
        t.apply().unwrap();
        fs::create_dir(&t.source).unwrap();
        assert!(matches!(t.finalize(), TransactionResult::RollbackFailed(_)));
        assert!(t.source.is_dir());
        assert_eq!(fs::read(&t.destination).unwrap(), b"a");
    }

    #[test]
    fn real_boundary_uses_pm10_state_machine_without_synthetic_sentinel() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("palguard-pm11-real-{suffix}"));
        let state = root.join("app-data/write-transactions/manual-pak-disable-v1");
        fs::create_dir_all(root.join("Pal/Content/Paks")).unwrap();
        fs::create_dir_all(&state).unwrap();
        fs::write(root.join("Pal/Content/Paks/Example.pak"), b"pm11").unwrap();

        let mut transaction = RenameTransaction::prepare_real(
            &root,
            &state,
            "pm11-test".into(),
            r"Pal\Content\Paks\Example.pak".into(),
        )
        .unwrap();
        let mut approval = transaction.approval();
        transaction.consume_approval(&mut approval).unwrap();
        transaction.backup().unwrap();
        transaction.apply().unwrap();
        assert_eq!(transaction.finalize(), TransactionResult::Committed);
        assert!(!root.join("Pal/Content/Paks/Example.pak").exists());
        assert_eq!(
            fs::read(root.join("Pal/Content/Paks/Example.pak.disabled")).unwrap(),
            b"pm11"
        );
        assert!(!root.join(".palguard-pm10-synthetic-root").exists());
        let _ = fs::remove_dir_all(root);
    }
}
