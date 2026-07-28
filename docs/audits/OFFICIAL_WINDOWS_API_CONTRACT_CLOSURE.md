# Stage 2-CNE-A — Official Windows API Contract Closure

Status: complete; synthetic-lab specification eligible

Repository: `NaN-De-NaN/PalGuard`
Branch: `audit/stage2cne-a-official-windows-api-contract`
Base commit: `dabd7ef11c62a7fef8673d5a85a6b242da89308d`
Confirmation date: 2026-07-28 (Asia/Tokyo)
Requested model: GPT-5.6 Sol mid
Actual model: not exposed by the Codex App task metadata; not inferred
Execution environment: Codex App / Windows PowerShell

## 1. Executive Decision

```text
Stage: Stage 2-CNE-A — Official Windows API Contract Closure
Research Authorization: OFFICIAL_DOCUMENTATION_ONLY
Stage Decision: GO_SYNTHETIC_LAB_SPECIFICATION
Native Route Decision: NONE
Overall Decision: NO_GO_EVIDENCE_INSUFFICIENT
Implementation Authorization: NOT GRANTED
Static Containment: ACTIVE
```

`GO_SYNTHETIC_LAB_SPECIFICATION` means only that the official contracts are
sufficient to specify the next isolated laboratory Stage. It does not authorize
fixtures, a native prototype, filesystem operations, route selection, or any
Palworld access.

The official contract supports a proposed design based on retained handles,
parent-relative opens, candidate no-follow/reparse rejection, handle-bound enumeration,
and handle identity. It does **not** prove runtime feasibility, a race-free
snapshot, packaged Electron behavior, or uniform behavior across filesystems.
The exact open-option profile, error corpus, case-sensitivity query, mapping
correlation, and concurrency behavior still require synthetic validation.

## 2. Scope, Method, and Evidence Language

This Stage reviewed Microsoft official documentation, Microsoft Open
Specifications, and the installed Windows SDK 10.0.26100.0 headers.
No intentional changes were made to repository-tracked source, tests,
dependencies, or build configuration. The only intentionally changed tracked
documents in Stage 2-CNE-A were this audit document and PALGUARD_CURRENT_STATE.md.

Validation commands generated or replaced ordinary disposable build/test
outputs as defined by the existing repository scripts. Installed Windows SDK
headers were referenced read-only for official-contract research and were not
changed. No synthetic Windows filesystem fixture, junction, symlink, mount point,
SUBST mapping, native prototype, or helper was created. No real Palworld
environment, MOD, setting, or save data was read or written.

Contract status values in this document are limited to:

- `CONFIRMED_OFFICIAL`
- `PARTIALLY_CONFIRMED`
- `NOT_DOCUMENTED`
- `CONTRADICTORY`
- `NOT_APPLICABLE`

Official documentation proves an API contract only to the extent explicitly
stated by Microsoft. PalGuard restrictions and composed security properties are
proposals until separately implemented and validated.

## 3. Source Register

All web sources were confirmed on 2026-07-28. Publisher is Microsoft for every
row.

| Source ID | API / Structure | Official URL | Publisher | Confirmation Date | Applicable Platform / Minimum Version | Header / Library / DLL | Documentation Status | Relevant Contract | Limitations |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `MS-NTCREATE-UM` | `NtCreateFile` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile) | Microsoft | 2026-07-28 | Windows; no client floor stated | `winternl.h` / `ntdll.lib` / `ntdll.dll` | Win32 apps page | User-mode native open; `RootDirectory`; `Attributes` is documented as zero or `OBJ_CASE_INSENSITIVE`; access, share, disposition, options, `NTSTATUS` | Does not list `OBJ_DONT_REPARSE` as an allowed user-mode attribute; exact option combinations need validation |
| `MS-NTOPEN-UM` | `NtOpenFile` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntopenfile) | Microsoft | 2026-07-28 | Windows; no client floor stated | `winternl.h` / `ntdll.lib` / `ntdll.dll` | Win32 apps page | Open-existing subset of native create/open | Page retains driver-oriented wording |
| `MS-OBJATTR` | `OBJECT_ATTRIBUTES` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes) | Microsoft | 2026-07-28 | Windows; no client floor stated | `ntdef.h` | Win32 structure page | Non-null `RootDirectory` makes `ObjectName` relative; generic `OBJ_DONT_REPARSE` rejects reparse encounters with `STATUS_REPARSE_POINT_ENCOUNTERED` | Generic object contract does not establish `OBJ_DONT_REPARSE` as allowed by user-mode `NtCreateFile` |
| `MS-OBJATTR-CASE` | `OBJECT_ATTRIBUTES.Attributes` / `OBJ_CASE_INSENSITIVE` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes) | Microsoft | 2026-07-28 | Windows; no client floor stated | `ntdef.h` | Win32 structure page | When specified, matching `ObjectName` against existing names ignores case | Interaction with per-directory case-sensitive state, filesystems, OS versions, and case-only duplicate entries is not documented |
| `MS-UNICODE` | `UNICODE_STRING` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_unicode_string) | Microsoft | 2026-07-28 | Windows; no client floor stated | `ntdef.h` | Win32 structure page | Counted UTF-16 string; byte lengths; terminator excluded from `Length` | Does not validate PalGuard component grammar |
| `MS-NTCREATE-DDI` | `NtCreateFile` option/access detail | [Learn](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-ntcreatefile) | Microsoft | 2026-07-28 | Windows 2000; Universal | `ntifs.h` / `NtosKrnl.lib` / `NtosKrnl.exe` | WDK DDI page | Relative path, share compatibility, directory rights, `FILE_OPEN_REPARSE_POINT` | Requirements are kernel DDI values; use as semantic reference, not user-mode linkage |
| `MS-RTLSTATUS` | `RtlNtStatusToDosError` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-rtlntstatustodoserror) | Microsoft | 2026-07-28 | Windows XP / Server 2003 | `winternl.h` / `ntdll.lib` / `ntdll.dll` | Win32 apps page | `NTSTATUS` to system error conversion | Lossy; unmapped status becomes `ERROR_MR_MID_NOT_FOUND`; no inverse |
| `MS-GFIBHE` | `GetFileInformationByHandleEx` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex) | Microsoft | 2026-07-28 | Vista / Server 2008 | `winbase.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | Handle-bound information and directory classes | Information can vary by OS/driver; valid-class table omits `FileCaseSensitiveInfo` |
| `MS-FILECLASS` | `FILE_INFO_BY_HANDLE_CLASS` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class) | Microsoft | 2026-07-28 | Vista / Server 2008 | `minwinbase.h` | Win32 enum page | Continuation/restart classes; `FileIdInfo`; enum includes `FileCaseSensitiveInfo` | Per-value support floors differ; case-sensitive payload/behavior not described |
| `MS-TAGINFO` | `FILE_ATTRIBUTE_TAG_INFO` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_attribute_tag_info) | Microsoft | 2026-07-28 | Vista / Server 2008 | `winbase.h` | Win32 structure page | Handle-bound attributes and reparse tag | Tag alone does not define arbitrary payload semantics |
| `MS-FSCTL-REPARSE` | `FSCTL_GET_REPARSE_POINT` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-fsctl_get_reparse_point) | Microsoft | 2026-07-28 | XP / Server 2003 | `winioctl.h`; called through `Kernel32.dll` `DeviceIoControl` | Win32 IOCTL page | Retrieves reparse data from the supplied handle | CsvFS unsupported; filesystem/control-code failures remain possible |
| `MS-DEVICEIO` | `DeviceIoControl` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-deviceiocontrol) | Microsoft | 2026-07-28 | XP / Server 2003 | `ioapiset.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | IOCTL invocation and Win32 error model | Overlapped and synchronous completion differ |
| `MS-RDB` | `REPARSE_DATA_BUFFER` | [Learn](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_reparse_data_buffer) | Microsoft | 2026-07-28 | Windows; no floor stated | `ntifs.h` | WDK structure page | Microsoft-tag payload and bounded offsets/lengths | WDK header; third-party tags require GUID form |
| `MS-RGDB` | `REPARSE_GUID_DATA_BUFFER` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-reparse_guid_data_buffer) | Microsoft | 2026-07-28 | XP / Server 2003 | `winnt.h` | Win32 structure page | Third-party tag/GUID/payload format | Payload semantics belong to the owner |
| `MS-REPARSE-TAGS` | Reparse tag definitions | [Learn](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-point-tags) | Microsoft | 2026-07-28 | Windows | `winnt.h` | Win32 conceptual page | Microsoft/name-surrogate bits and predefined tags | A known tag is classification evidence, not containment proof |
| `MS-MS-FSA-RP` | `FSCTL_GET_REPARSE_POINT` processing | [Open Specifications](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/a4942f57-dfa2-4852-a971-db1b8ad37150) | Microsoft | 2026-07-28 | Object-store/filesystem dependent | Protocol contract | Microsoft Open Specification | Optional support and bounded failure states | Implementations can return unsupported/device-specific errors |
| `MS-FILEIDEXTD` | `FILE_ID_EXTD_DIR_INFO` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_extd_dir_info) | Microsoft | 2026-07-28 | Client listed as none; Server 2012 desktop | `winbase.h` | Win32 structure page | Name, attributes, tag, 128-bit file ID per entry | `FileIndex` can be undefined; requirements table is restrictive |
| `MS-FILEIDBOTH` | `FILE_ID_BOTH_DIR_INFO` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_both_dir_info) | Microsoft | 2026-07-28 | Vista / Server 2008 | `winbase.h` | Win32 structure page | Batched enumeration and legacy ID | 64-bit ID has filesystem/time limitations |
| `MS-NTQUERYDIR` | `NtQueryDirectoryFile` | [Learn](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-ntquerydirectoryfile) | Microsoft | 2026-07-28 | Windows XP | `ntifs.h` / `NtosKrnl.lib` / `NtosKrnl.exe` | WDK DDI page | Cursor, restart, partial buffer, end, concurrent mutation | Error set and mutation visibility are filesystem dependent |
| `MS-NTQUERYDIREX` | `NtQueryDirectoryFileEx` | [Learn](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-ntquerydirectoryfileex) | Microsoft | 2026-07-28 | Windows 10 1709 | `ntifs.h` / `NtosKrnl.lib` / `NtosKrnl.exe` | WDK DDI page | Query flags, continuation, buffer/errors, concurrent mutation | Not a documented Win32 application import surface |
| `MS-FILEIDINFO` | `FILE_ID_INFO` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info) | Microsoft | 2026-07-28 | Client listed as none; Server 2012 desktop | `winbase.h` | Win32 structure page | `ULONGLONG VolumeSerialNumber` + `FILE_ID_128` compares two open handles | Requirements table requires capability probing; no temporal guarantee or equality contract with another API serial |
| `MS-BHFI` | `BY_HANDLE_FILE_INFORMATION` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information) | Microsoft | 2026-07-28 | XP / Server 2003 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 structure page | Legacy volume serial + file index | IDs can change or be reused; 64-bit ReFS ID not guaranteed unique |
| `MS-GFPH` | `GetFinalPathNameByHandleW` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew) | Microsoft | 2026-07-28 | Vista / Server 2008 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | Final/opened path representations for a handle | Path is not identity; SMB and Mount Manager limitations |
| `MS-DRIVETYPE` | `GetDriveTypeW` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdrivetypew) | Microsoft | 2026-07-28 | XP / Server 2003 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | Fixed/removable/remote/unknown classification | Fixed does not mean trusted; SMB volume management unsupported |
| `MS-QDD` | `QueryDosDeviceW` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-querydosdevicew) | Microsoft | 2026-07-28 | XP / Server 2003 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | Current DOS-device mapping and prior undeleted mappings | Namespace depends on caller context; mapping is not stable identity |
| `MS-GVPN` | `GetVolumePathNameW` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumepathnamew) | Microsoft | 2026-07-28 | XP / Server 2003 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | Path to containing volume mount point | Follows junctions; invalid trailing elements can still succeed |
| `MS-GVNMP` | `GetVolumeNameForVolumeMountPointW` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumenameforvolumemountpointw) | Microsoft | 2026-07-28 | XP / Server 2003 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | Mount point to volume GUID path | First cached GUID only; SMB unsupported; ReFS mount points unsupported |
| `MS-GVPNVN` | `GetVolumePathNamesForVolumeNameW` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumepathnamesforvolumenamew) | Microsoft | 2026-07-28 | XP / Server 2003 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | GUID volume to drive letters/mounted folders | SMB unsupported; variable multi-string buffer |
| `MS-GVIBH` | `GetVolumeInformationByHandleW` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew) | Microsoft | 2026-07-28 | Vista / Server 2008 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | Handle-bound filesystem name, capabilities, and format-assigned `DWORD` volume serial | SMB volume management unsupported; no documented equality with `FILE_ID_INFO.VolumeSerialNumber` |
| `MS-GVI` | `GetVolumeInformationW` | [Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationw) | Microsoft | 2026-07-28 | XP / Server 2003 | `fileapi.h` / `Kernel32.lib` / `Kernel32.dll` | Win32 apps page | Path-bound filesystem/volume information | Symbolic links return target volume; not authority |
| `MS-CASE-CONCEPT` | Per-directory case sensitivity | [Learn](https://learn.microsoft.com/en-us/windows/wsl/case-sensitivity) | Microsoft | 2026-07-28 | Windows 10 build 17107+; NTFS | Windows feature contract | Microsoft conceptual page | Per-directory flag and inheritance behavior | WSL 1 inheritance exception; conceptual page is not API call contract |
| `MS-SDK-26100` | `FILE_CASE_SENSITIVE_INFO`, `FILE_CS_FLAG_CASE_SENSITIVE_DIR` | [Windows SDK](https://developer.microsoft.com/en-us/windows/downloads/windows-sdk/) | Microsoft | 2026-07-28 | Installed SDK 10.0.26100.0 | `WinBase.h`, `winnt.h`, `minwinbase.h` | Official SDK headers | Structure/flag and enum exist | Headers do not supply runtime/error/support semantics |

Installed SDK evidence record:

- `WinBase.h:9099-9101` — `FILE_CASE_SENSITIVE_INFO`; SHA-256 `EC538199F5EBE8CEC2DFD4F1BA48316EF776C82D37277AED3A677965E494F192`
- `winnt.h:15557-15564` — `FILE_CS_FLAG_CASE_SENSITIVE_DIR` and `FILE_CASE_SENSITIVE_INFORMATION`; SHA-256 `8693F0AD4ADA355C912D40CA41CE929B480E92291BDA2F9227ACF56736BFFBFF`
- `minwinbase.h:207` — `FileCaseSensitiveInfo`; SHA-256 `7D1408F4B8EEBA96AE45892209132258CDE80CAB6DAB192B4CCEEA591972C78B`

All three files are under `C:\Program Files (x86)\Windows Kits\10\Include\10.0.26100.0\um`. The hashes bind this audit to the inspected local SDK copy; they do not establish runtime support.

## 4. API Contract Matrix

| Contract ID | Evidence ID | Primitive | Input / Precondition | Returned Evidence | Official Guarantee | Explicit Limitation | Not Proven | Failure / Error Model | Filesystem / OS Dependency | Privilege Requirement | PalGuard Security Use | Fail-Closed Rule | Contract Status | Source IDs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `C-ROOT-REL` | `WIN-ROOT-01`, `WIN-OPEN-01` | `NtCreateFile` / `NtOpenFile`, `OBJECT_ATTRIBUTES.RootDirectory` | Existing directory handle; relative `UNICODE_STRING` | Handle to named object relative to root handle | Non-null `RootDirectory` makes `ObjectName` relative to that directory | API accepts relative paths, not only one component | Single-component containment and safe root bootstrap | `NTSTATUS` + `IO_STATUS_BLOCK` | Native API and filesystem behavior | Ordinary access checks | Retain parent authority and open one PalGuard-validated component | Reject separators, dot names, absolute/device syntax, ADS, empty/oversized components | `CONFIRMED_OFFICIAL` | `MS-NTCREATE-UM`, `MS-NTOPEN-UM`, `MS-OBJATTR`, `MS-UNICODE` |
| `C-ROOT-BOOT` | `WIN-ROOT-01` | Absolute native open + drive/volume correlation | Lexically restricted drive root; separately correlated mapping | Initial directory handle and mapping evidence | Absolute open can return a directory/volume handle | Absolute open can traverse existing name reparses; mapping can change | A universally safe one-call root bootstrap | Bounded native/Win32 failures | DOS namespace, mount manager, filesystem | No backup privilege required by contract | Treat bootstrap as provisional until mapping and handle evidence agree | Any reparse encounter, mapping disagreement, unsupported result, or unknown error rejects | `PARTIALLY_CONFIRMED` | `MS-NTCREATE-UM`, `MS-OBJATTR`, `MS-DRIVETYPE`, `MS-QDD`, `MS-GVIBH` |
| `C-NOFOLLOW` | `WIN-OPEN-01`, `WIN-REPARSE-01` | `FILE_OPEN_REPARSE_POINT`; generic `OBJECT_ATTRIBUTES.OBJ_DONT_REPARSE` | Existing object name; no-follow option/security attribute | Handle to reparse node or reparse-encounter status | `FILE_OPEN_REPARSE_POINT` bypasses normal processing for the target; generic `OBJECT_ATTRIBUTES` documents `OBJ_DONT_REPARSE` returning `STATUS_REPARSE_POINT_ENCOUNTERED` on a reparse encounter | User-mode `NtCreateFile` documents `Attributes` as zero or `OBJ_CASE_INSENSITIVE` and does not document `OBJ_DONT_REPARSE`; `FILE_OPEN_REPARSE_POINT` alone does not protect intermediate ancestors; the documented `FILE_DIRECTORY_FILE` compatibility list omits `FILE_OPEN_REPARSE_POINT` | Runtime support `REQUIRES_SYNTHETIC_VALIDATION`: whether user-mode `NtCreateFile + OBJ_DONT_REPARSE` is supported, plus a separate no-follow directory-open strategy and exact profile across target OS/filesystems | `NTSTATUS`; preserve original code; unknown, unsupported, or unexpected status is failure | Filesystem/filter/OS dependent | None stated; normal ACL still applies | Treat `OBJ_DONT_REPARSE` as an unvalidated lab candidate, not an available production primitive | Reject every encountered reparse and every unsupported, unknown, ambiguous, or unexpected result | `PARTIALLY_CONFIRMED` | `MS-NTCREATE-UM`, `MS-NTCREATE-DDI`, `MS-OBJATTR` |
| `C-OBJ-CASE` | `WIN-OPEN-01`, `WIN-CASE-01` | `OBJECT_ATTRIBUTES.Attributes` / `OBJ_CASE_INSENSITIVE` | Valid `ObjectName`; `Attributes = 0` or `OBJ_CASE_INSENSITIVE`; parent case state separately observed | Open result/status for the requested spelling | When `OBJ_CASE_INSENSITIVE` is specified, comparison of `ObjectName` against existing names ignores case | Per-directory case-sensitive state is documented separately; combined precedence and exact behavior are not | Runtime support `REQUIRES_SYNTHETIC_VALIDATION`: exact interaction on each filesystem/Windows version and safe selection when case-only duplicate entries exist | Preserve `NTSTATUS`; unknown case state, query failure, ambiguity, unsupported, or unexpected status is failure | Directory state, filesystem, and Windows version dependent | None stated; normal ACL still applies | Lab both attribute values under case-insensitive and case-sensitive parents, including case-only duplicate children | Never treat unknown/unqueryable case state or case-only ambiguity as successful containment | `PARTIALLY_CONFIRMED` | `MS-NTCREATE-UM`, `MS-OBJATTR-CASE`, `MS-CASE-CONCEPT`, `MS-SDK-26100` |
| `C-OPEN-POLICY` | `WIN-OPEN-01` | Desired access/share/disposition/options | `FILE_OPEN`; metadata/list/traverse-only rights; explicit share flags | Read-only handle | `FILE_OPEN` cannot create; share compatibility is checked; directory-specific rights are documented | Sharing permits concurrent mutation; zero desired access is invalid | Minimal exact rights for all later queries/FSCTLs | Access denied, sharing violation, name/path/status errors | ACL/filesystem dependent | `FILE_OPEN_FOR_BACKUP_INTENT` can alter access checking | Omit mutation rights and backup intent; close on every failure | Any access expansion, create/replace disposition, or unexpected status rejects | `CONFIRMED_OFFICIAL` | `MS-NTCREATE-UM`, `MS-NTCREATE-DDI`, `MS-NTOPEN-UM` |
| `C-TAG` | `WIN-REPARSE-01` | `GetFileInformationByHandleEx(FileAttributeTagInfo)` | Open handle; output buffer | Attributes and tag bound to that handle | Returns `FILE_ATTRIBUTE_TAG_INFO` for the handle | Tag payload semantics can be third-party/unknown | All reparse behavior from tag alone | Zero + `GetLastError` | OS/driver information-class support | None documented beyond handle access | Detect attribute/tag and refuse descent | Attribute/tag contradiction, unknown tag, query failure, or unsupported class rejects | `CONFIRMED_OFFICIAL` | `MS-GFIBHE`, `MS-TAGINFO`, `MS-REPARSE-TAGS` |
| `C-REPARSE-DATA` | `WIN-REPARSE-01` | `DeviceIoControl(FSCTL_GET_REPARSE_POINT)` | Handle to reparse node; bounded output buffer | Microsoft or GUID reparse buffer | Retrieves associated reparse data for handle | Optional/unsupported on some stores; CsvFS unsupported; payload owner-defined | Universal tag decoding or safe target | Win32 error; Open Specs include too-small/overflow/not-a-reparse/invalid-device | Filesystem/control-code dependent | Minimum access not explicitly documented | Diagnostic classification only; current PalGuard policy rejects all reparses | Malformed length/offset, unknown form, unsupported control, or inconsistent tag rejects | `PARTIALLY_CONFIRMED` | `MS-FSCTL-REPARSE`, `MS-DEVICEIO`, `MS-RDB`, `MS-RGDB`, `MS-MS-FSA-RP` |
| `C-ENUM-WIN32` | `WIN-ENUM-01` | `GetFileInformationByHandleEx(FileIdExtdDirectoryInfo)` | Retained directory handle; bounded buffer | Batched names, attributes, tags, IDs | Enumerates from the specified directory handle; same-handle calls continue; restart class restarts | Exact end/error details and concurrent mutation guarantees are limited; structure client requirement is restrictive | Snapshot completeness, absence, or entry authority | Zero + `GetLastError`; capability probe required | OS/driver/filesystem dependent | Directory handle must permit listing | Candidate primitive for simple retained-handle enumeration | Malformed entry, zero/unsupported fields, failure, or suspected mutation makes scan incomplete | `PARTIALLY_CONFIRMED` | `MS-GFIBHE`, `MS-FILECLASS`, `MS-FILEIDEXTD` |
| `C-ENUM-NT` | `WIN-ENUM-01` | `NtQueryDirectoryFile` / `Ex` | Retained directory handle; correct class/buffer/query flags | Packed directory records, byte count, continuation state | Documents restart, continuation, buffer overflow/too-small, empty success, and `STATUS_NO_MORE_FILES` | WDK/native DDI linkage; errors and mutation visibility filesystem-specific | Stable Win32 application import/support contract | `NTSTATUS` + `IO_STATUS_BLOCK.Information` | `Ex` Windows 10 1709+; filesystem-specific statuses | No special privilege stated; directory list access required | Reference contract and alternative lab candidate | Partial names never accepted; success+zero is not EOF; only explicit end is complete | `PARTIALLY_CONFIRMED` | `MS-NTQUERYDIR`, `MS-NTQUERYDIREX` |
| `C-ENUM-AUTH` | `WIN-ENUM-01`, `WIN-ID-01` | Enumeration record then parent-relative reopen | Validated bounded entry name | Candidate metadata followed by authoritative child handle evidence | Enumeration supplies a name and metadata, not a retained child handle | Entry can be stale under concurrent mutation | Same-object binding without reopen/recheck | Reopen/status/identity mismatch | Filesystem and timing dependent | None additional | Treat name as untrusted input; reopen from parent; inspect handle | Never use entry ID/tag/type as authority; reject reopen or comparison mismatch | `PARTIALLY_CONFIRMED` | `MS-FILEIDEXTD`, `MS-NTQUERYDIREX`, `MS-FILEIDINFO` |
| `C-ID-128` | `WIN-ID-01` | `GetFileInformationByHandleEx(FileIdInfo)` | Open handle; supported class | `ULONGLONG VolumeSerialNumber` + `FILE_ID_128` | The `FILE_ID_INFO` pair identifies a file on one computer and compares two open handles | Requirements table lists no supported client; IDs have no documented eternal uniqueness | Persistence across deletion/reuse and total race closure | Zero + `GetLastError`; unsupported is unknown | Filesystem/OS dependent | None documented | Compare the complete `FILE_ID_INFO` pair from each retained/reopened handle only with the complete `FILE_ID_INFO` pair from another handle | Missing/zero/unsupported pair or same-contract pair mismatch rejects | `PARTIALLY_CONFIRMED` | `MS-GFIBHE`, `MS-FILEIDINFO` |
| `C-ID-LEGACY` | `WIN-ID-01` | `GetFileInformationByHandle` | Open non-pipe handle | Volume serial + 64-bit file index | Pair can compare two handles on a computer | Remote partial/failure; ReFS 64-bit value not guaranteed unique; IDs may change/reuse | Equivalent strength to 128-bit identity | Zero + `GetLastError` | Filesystem/network dependent | None documented | Diagnostic fallback only, never silent downgrade | If 128-bit identity is required but unavailable, classify unsupported | `CONFIRMED_OFFICIAL` | `MS-BHFI` |
| `C-FINAL-PATH` | `WIN-ID-01`, `WIN-VOLUME-01` | `GetFinalPathNameByHandleW` | Open file/directory handle and valid flags | Opened/final DOS/GUID/NT path representation | Returns a path representation for the handle | SMB normalized queries and GUID forms can fail; path aliases exist | Identity, root membership, or temporal stability | Zero/size result + `GetLastError` | SMB/Mount Manager/provider dependent | None documented | Display/provenance diagnostic only | Never authorize from path equality; query failure does not erase handle evidence | `CONFIRMED_OFFICIAL` | `MS-GFPH` |
| `C-TOCTOU` | `WIN-TOCTOU-01` | Retained handles + reopen + identity/type recheck | All earlier contracts and deterministic concurrent actor | Evidence that observed handles match at comparison points | Handles bind queries to opened objects; identity can compare open handles | Directory enumeration is not a snapshot; changes may or may not appear | Race-free traversal, absence, or whole-operation atomicity | Any mismatch/suspected mutation must be bounded failure | Timing/filesystem/filter dependent | None | Proposed detection protocol, not proof | No retry-to-success loop; mismatch/inconclusive/duplicate/missing evidence rejects | `PARTIALLY_CONFIRMED` | `MS-NTQUERYDIR`, `MS-NTQUERYDIREX`, `MS-FILEIDINFO`, `MS-BHFI` |
| `C-DRIVE` | `WIN-DRIVE-01` | `GetDriveTypeW` | Root path with trailing slash | Fixed/removable/remote/other/unknown class | Returns documented drive class | Fixed includes flash; not USB identity; class is path/mapping-time evidence | Local trusted volume or stable mapping | `DRIVE_UNKNOWN` / `DRIVE_NO_ROOT_DIR` are non-success classifications | SMB/volume-management limits | None | Reject non-fixed and unknown in proposed initial scope | Anything other than agreed fixed/local evidence rejects | `CONFIRMED_OFFICIAL` | `MS-DRIVETYPE` |
| `C-DOSMAP` | `WIN-DRIVE-01` | `QueryDosDeviceW` | DOS device name without trailing slash; bounded multi-string | Current mapping first, historical undeleted mappings later | Exposes DOS-device namespace junction mapping | Local/global namespace and caller context affect result; mapping can change | Stable canonical identity or automatic `SUBST` verdict | Zero + `GetLastError`; `ERROR_INSUFFICIENT_BUFFER` retry | Session/context dependent | None | Correlate drive letter with native target at bounded times | Multiple/changed/unexpected target or namespace uncertainty rejects | `PARTIALLY_CONFIRMED` | `MS-QDD` |
| `C-VOLUME-PATH` | `WIN-VOLUME-01` | `GetVolumePathNameW`, `GetVolumeNameForVolumeMountPointW`, `GetVolumePathNamesForVolumeNameW` | Valid Win32 path/mount/GUID forms and bounded buffers | Mount point, first GUID path, and associated path list | Documents path/GUID/mount relationships | Follows junctions; invalid trailing elements may still succeed; SMB unsupported; ReFS mount limits | Whole candidate validation or identity of opened object | Win32 errors; `ERROR_MORE_DATA` for path list | Mount Manager, filesystem, network dependent | None | Mapping evidence only, correlated with retained handle | Path-only success never authorizes; missing/mismatch/unsupported rejects | `PARTIALLY_CONFIRMED` | `MS-GVPN`, `MS-GVNMP`, `MS-GVPNVN` |
| `C-VOLUME-HANDLE` | `WIN-VOLUME-01` | `GetVolumeInformationByHandleW` | Retained file/directory handle | FS name, format-assigned `DWORD` serial, component limit, capability flags | Information is associated with the supplied handle | SMB volume-management unsupported; capability flag is not per-object state | GUID mapping equality, filesystem safety, or identity equivalence with `FILE_ID_INFO` | Zero + `GetLastError` | Filesystem/provider dependent | None | Use filesystem name, capabilities, and auxiliary volume information; do not use its serial as a file-identity field | Unsupported FS or unknown capability rejects; no rejection from cross-API serial inequality | `CONFIRMED_OFFICIAL` | `MS-GVIBH` |
| `C-VOLUME-SERIAL-CROSS` | `WIN-ID-01`, `WIN-VOLUME-01` | `GetVolumeInformationByHandleW.lpVolumeSerialNumber` versus `FILE_ID_INFO.VolumeSerialNumber` | Values obtained from their respective documented APIs | `DWORD` format-assigned serial versus `ULONGLONG` serial paired with `FILE_ID_128` | Each API documents its own returned field and use | Microsoft does not document equality, truncation, extension, or another mapping between the two serial forms | Any direct cross-API serial equality invariant | No comparison is authorized; query failures remain in their owning API contract | API, filesystem, provider, and OS dependent | None | Keep the fields typed and scoped to their own contracts | Never reject, accept, or derive identity from direct cross-API serial comparison | `NOT_DOCUMENTED` | `MS-GVIBH`, `MS-FILEIDINFO` |
| `C-CASE` | `WIN-CASE-01` | `GetFileInformationByHandleEx(FileCaseSensitiveInfo)` / `FILE_CASE_SENSITIVE_INFO` | Retained directory handle; supported OS/FS | Per-directory flags intended by enum/header | Enum and SDK structure/flag exist; per-directory feature is official from Windows 10 build 17107 | `GetFileInformationByHandleEx` valid-class table omits the class; no Learn call/error/support contract; inheritance has exceptions | That this exact Win32 call is supported on each target tuple | Treat invalid class/not supported/unknown flags as unknown | Windows build and filesystem dependent; NTFS feature | Query should need only appropriate read/query access, but exact right not documented | Query every retained directory; do not infer from parent/volume | Enabled, unknown flag, unsupported class, or query failure rejects | `CONTRADICTORY` | `MS-GFIBHE`, `MS-FILECLASS`, `MS-CASE-CONCEPT`, `MS-SDK-26100` |

## 5. Contract Conclusions by Area

### 5.1 Root and parent-relative open

Microsoft officially documents user-mode `NtCreateFile` and `NtOpenFile` in
`winternl.h`/`ntdll.dll`. A non-null `OBJECT_ATTRIBUTES.RootDirectory` makes
the supplied name relative to the retained directory handle. This is the
primitive PalGuard needs, but Microsoft does not restrict that relative name to
one component. PalGuard must impose and validate the single-component rule.

`FILE_OPEN_REPARSE_POINT` bypasses normal reparse processing for the target
object. It does not retroactively make an absolute multi-component open safe and
does not alone protect intermediate ancestors. The generic `OBJECT_ATTRIBUTES`
documentation defines `OBJ_DONT_REPARSE` and
`STATUS_REPARSE_POINT_ENCOUNTERED`, but the user-mode `NtCreateFile`
documentation permits only zero or `OBJ_CASE_INSENSITIVE` for `Attributes` and
does not list `OBJ_DONT_REPARSE`. PalGuard therefore must not assume that
`NtCreateFile + OBJ_DONT_REPARSE` is supported. Unknown, unsupported, or
unexpected statuses fail closed. The omitted
`FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT` compatibility also must not be
assumed; the next specification must define separate no-follow directory-open
candidate profiles for later synthetic validation.

Directory observation should request only required metadata/list/traverse
rights, use `FILE_OPEN`, declare share access explicitly, and omit
`FILE_OPEN_FOR_BACKUP_INTENT`. Backup intent changes access-check behavior and
must not be treated as an ordinary directory-open requirement.

### 5.2 Reparse observation

`FileAttributeTagInfo` is handle-bound and sufficient to observe attributes and
a tag. A set `FILE_ATTRIBUTE_REPARSE_POINT` with a known tag can classify common
forms such as mount points and symbolic links, but tags do not define arbitrary
third-party payload semantics.

`FSCTL_GET_REPARSE_POINT` retrieves payload from the supplied handle. Microsoft
and third-party buffers differ, and every byte count, offset, tag, and GUID must
be bounded before interpretation. PalGuard's proposed initial policy has an
empty allowlist: every reparse point, unknown tag, unsupported filesystem,
attribute/tag contradiction, malformed payload, or query failure rejects.

### 5.3 Directory enumeration

`GetFileInformationByHandleEx` can enumerate from a retained directory handle.
`FileIdBothDirectoryInfo` and `FileIdExtdDirectoryInfo` continue on subsequent
same-handle calls; their `RestartInfo` variants restart. The extended structure
provides name, attributes, reparse tag, and a 128-bit entry ID.

The native query documentation supplies the clearest bounded buffer and end
contract:

- `STATUS_BUFFER_OVERFLOW` can contain a partial first filename;
- `STATUS_BUFFER_TOO_SMALL` cannot contain the base structure;
- a later `STATUS_SUCCESS` with zero returned bytes means increase the buffer,
  not end of enumeration;
- the final call produces an empty buffer with a status such as
  `STATUS_NO_MORE_FILES`;
- unsupported members can be zero; and
- concurrent changes may or may not appear depending on timing and filesystem.

An enumeration entry is therefore a candidate, never authority. PalGuard must
validate its bounded name, reopen it relative to the retained parent, query the
opened handle, compare identity/type, and keep the handle through observation.
This Stage does not select between the Win32 and native enumeration candidates.

### 5.4 Handle identity and time

`FILE_ID_INFO` returns `VolumeSerialNumber` plus `FILE_ID_128`; Microsoft states
that the pair identifies a file on one computer and can compare two open
handles. That is useful at explicit comparison points. It does not prove eternal
identity or close all races. Official documentation for legacy IDs explicitly
allows reuse or change, and warns that the ReFS 64-bit ID is not guaranteed
unique.

The `FILE_ID_INFO.VolumeSerialNumber` field is an `ULONGLONG` used together with
`FILE_ID_128` for open-handle identity comparison. It is a different documented
contract from the format-assigned `DWORD` serial returned by
`GetVolumeInformationByHandleW`. Microsoft does not document that these fields
are equal or define a conversion between them. PalGuard may compare complete
`FILE_ID_INFO` pairs from two handles, but must not directly compare the two
API serial values.

`GetFinalPathNameByHandleW` is diagnostic path evidence, not authority. Aliases,
mounts, provider behavior, SMB restrictions, and namespace presentation prevent
path-string equality from replacing handle identity.

### 5.5 Drive, DOS device, and volume

`GetDriveTypeW` distinguishes fixed, removable, remote, and unknown classes, but
`DRIVE_FIXED` alone is not a trusted-local-volume proof. `QueryDosDeviceW`
reveals current DOS-device mapping and may also return undeleted prior mappings;
its namespace depends on caller context.

The volume-path APIs describe mount point, GUID path, and associated drive/folder
paths. They are path- and Mount-Manager-based evidence, follow some junctions,
and have explicit SMB/ReFS restrictions. `GetVolumeInformationByHandleW` is
stronger for the actually opened object and supplies filesystem name,
capabilities, and auxiliary volume information. Its `DWORD` serial is not an
identity-comparison substitute for `FILE_ID_INFO` and must not be directly
compared with `FILE_ID_INFO.VolumeSerialNumber`. Unknown, remote, unsupported,
changed, or disagreeing same-contract mapping classifications reject.

### 5.6 Case sensitivity

Microsoft documents per-directory case-sensitive state and the SDK defines
`FILE_CASE_SENSITIVE_INFO` and `FILE_CS_FLAG_CASE_SENSITIVE_DIR`. However,
`FILE_INFO_BY_HANDLE_CLASS` includes `FileCaseSensitiveInfo` while the official
`GetFileInformationByHandleEx` valid-class table omits it and no dedicated Learn
page defines the call/error/support contract. The exact Win32 query is therefore
not closed by official documentation.

`OBJECT_ATTRIBUTES.OBJ_CASE_INSENSITIVE` is separately documented to ignore case
when matching `ObjectName` against existing names. Microsoft does not document
its exact interaction or precedence with per-directory case-sensitive state,
nor safe selection behavior when a directory contains entries whose names differ
only by case.

The future lab specification must query each retained directory independently,
include unsupported/unknown-flag cases, and evaluate a documented native
alternative if needed. It must not infer a child's state from a parent or from
the volume capability `FILE_CASE_SENSITIVE_SEARCH`. Its minimum matrix is:

- `Attributes = 0`;
- `Attributes = OBJ_CASE_INSENSITIVE`;
- case-insensitive parent;
- case-sensitive parent;
- multiple child entries whose names differ only by case; and
- case-state unknown or query failure.

PalGuard must not treat an open as successful containment when the relevant
directory case state cannot be confirmed or case-only selection is ambiguous.

## 6. Composed Security Contract

This is a proposed contract, not an implementation or verified algorithm.

| Step | Proposed operation | Classification | Remaining proof |
| --- | --- | --- | --- |
| 1 | Lexically restrict a drive-absolute candidate | PalGuard-imposed precondition | Component grammar and boundary cases |
| 2 | Classify drive, DOS-device, mount, GUID, filesystem, and volume mapping | Officially supported primitives + PalGuard correlation policy | Mapping races, `SUBST`, remote/removable and unsupported lanes |
| 3 | Establish a trusted root directory handle | Official open primitive; unresolved composition | Exact no-reparse bootstrap profile |
| 4 | Split the remainder into bounded single components | PalGuard-imposed precondition | Limits and reserved-name corpus |
| 5 | Open each component relative to retained parent with candidate no-follow and explicit case-comparison semantics | Official open primitive; `OBJ_DONT_REPARSE` user-mode applicability and case-state interaction unresolved | Exact option/access/share/attribute matrix |
| 6 | Inspect attribute, tag, type, `FILE_ID_INFO`, auxiliary volume information, and case state on handle | Officially supported primitives, except case query remains contradictory | OS/filesystem capability and error corpus |
| 7 | Reject every reparse, unsupported, inconsistent, or unknown component | PalGuard fail-closed policy | Synthetic negative fixtures |
| 8 | Enumerate only through retained directory handle | Officially supported primitive | Candidate selection and end/error bounds |
| 9 | Treat every entry name as bounded untrusted input | PalGuard-imposed precondition | Malformed/duplicate/mutation corpus |
| 10 | Reopen child relative to retained parent | Officially supported primitive | Replacement schedules |
| 11 | Compare opened child type and complete `FILE_ID_INFO` pair; correlate volume/mapping evidence without cross-API serial equality | Officially supported evidence + PalGuard policy | ID support/reuse and same-contract mismatch behavior |
| 12 | Retain handle through observation | Proposed capability discipline | Lifetime, cancellation, resource bounds, race results |

```text
lexically restrict drive-absolute candidate
→ classify drive / DOS-device / volume mapping
→ establish trusted root handle
→ split into bounded single components
→ open each component parent-relative with candidate no-follow semantics
→ inspect attribute / reparse tag / type / identity
→ reject every reparse or unsupported component
→ enumerate only through retained directory handle
→ treat entry name as untrusted bounded input
→ reopen child parent-relative
→ compare opened child identity and type
→ retain handle through observation
```

The sequence reduces namespace re-resolution but does not create a filesystem
snapshot. A future observer must stop with an incomplete/unstable result when
concurrency evidence is ambiguous; it must not retry until it obtains a desired
answer.

## 7. Error Contract

This Stage defines only future bounded result classes. It does not add error
codes or implementation.

| Condition | Official source class | Future bounded result | Required handling |
| --- | --- | --- | --- |
| access denied | `NTSTATUS` or Win32 error | `ACCESS_DENIED` | Reject; do not use backup intent or privilege escalation |
| sharing violation | native/Win32 sharing error | `SHARING_VIOLATION` | Reject or report incomplete; never weaken sharing silently |
| not found | object/name/path error | `NOT_FOUND` | Reject current component; distinguish from complete enumeration |
| path component invalid | name/path syntax/status error | `INVALID_COMPONENT` | Reject before or at relative open |
| buffer too small | `STATUS_BUFFER_TOO_SMALL`, `ERROR_INSUFFICIENT_BUFFER`, `ERROR_MORE_DATA` | `BUFFER_LIMIT` or bounded retry | Resize only within approved cap |
| partial buffer | `STATUS_BUFFER_OVERFLOW` or partial multi-string | `PARTIAL_RESULT` | Never parse partial filename/payload as complete |
| no more files | `STATUS_NO_MORE_FILES` or documented Win32 enumeration completion | `ENUMERATION_COMPLETE` | Only explicit completion ends scan |
| unsupported information class | invalid-info-class/not-supported error | `UNSUPPORTED_INFORMATION_CLASS` | Reject supported-environment claim |
| unsupported filesystem/control | invalid-device-request/not-supported/error | `UNSUPPORTED_FILESYSTEM` | Reject or classify environment unsupported |
| unknown reparse tag | tag not in reviewed set | `UNKNOWN_REPARSE_TAG` | Reject even if payload appears path-like |
| identity mismatch | PalGuard comparison result | `IDENTITY_MISMATCH` | Reject and report unstable observation |
| volume mismatch | Same-contract handle identity pair, GUID/mount mapping, filesystem, or other documented correlation result; never direct cross-API serial inequality | `VOLUME_MISMATCH` | Reject root/child observation |
| case-sensitivity unknown | unsupported/query failure/unknown flags | `CASE_SENSITIVITY_UNKNOWN` | Reject accepted scope |
| concurrent mutation suspected | duplicate/missing/change/mismatch evidence | `CONCURRENT_MUTATION_SUSPECTED` | Stop boundedly; no success conversion |
| unexpected `NTSTATUS` / Win32 error | any unrecognized code | `UNEXPECTED_OS_ERROR` | Fail closed; retain original API/code/context |

`RtlNtStatusToDosError` may add a Win32 presentation code but cannot replace the
original `NTSTATUS`. `ERROR_MR_MID_NOT_FOUND` means no mapping exists. Unknown
errors are never success and never normalized to not-found or end-of-directory.
Diagnostics must be bounded and redact user path content.

## 8. Official Evidence Closure

| Evidence ID | Decision | Officially closed portion | Remaining evidence |
| --- | --- | --- | --- |
| `WIN-ROOT-01` | `PARTIALLY_CLOSED` | Native directory/volume opens and root-relative naming exist | Safe bootstrap and drive/volume/mapping correlation |
| `WIN-OPEN-01` | `REQUIRES_SYNTHETIC_VALIDATION` | `RootDirectory`, `FILE_OPEN`, access/share/options, generic `OBJ_DONT_REPARSE`, and `OBJ_CASE_INSENSITIVE` building blocks | User-mode `OBJ_DONT_REPARSE` support and exact single-component option/access/attribute/error matrix |
| `WIN-REPARSE-01` | `REQUIRES_SYNTHETIC_VALIDATION` | Handle tag query, no-follow target open, reparse payload retrieval | All tag/filesystem/filter contradictions and unknowns |
| `WIN-ENUM-01` | `REQUIRES_SYNTHETIC_VALIDATION` | Retained-handle enumeration, restart/continuation and native buffer/end contract | Primitive choice, Win32 end/errors, mutation corpus |
| `WIN-ID-01` | `REQUIRES_SYNTHETIC_VALIDATION` | Complete `FILE_ID_INFO` pairs compare open handles | Availability, reuse/change, replace/rename schedules; no cross-API serial equality |
| `WIN-TOCTOU-01` | `REQUIRES_SYNTHETIC_VALIDATION` | Retained-handle and comparison building blocks | Deterministic concurrency results; no official snapshot guarantee |
| `WIN-DRIVE-01` | `REQUIRES_SYNTHETIC_VALIDATION` | Drive classes and DOS-device mapping query | `SUBST`, mapped drive, removable, namespace and mapping-change corpus |
| `WIN-VOLUME-01` | `REQUIRES_SYNTHETIC_VALIDATION` | Mount/GUID/path APIs and handle-bound filesystem/capability/auxiliary volume information | Same-contract correlation across NTFS/ReFS/SMB/unsupported providers; cross-API serial equality is `NOT_DOCUMENTED` |
| `WIN-CASE-01` | `PARTIALLY_CLOSED` | Per-directory feature, SDK enum/structure/flag, and generic `OBJ_CASE_INSENSITIVE` comparison contract exist | Exact supported handle query and interaction of both attribute values with case-insensitive/case-sensitive parents, case-only children, OS/FS/error/unknown states |

No evidence row is runtime `PASS`. In particular, `WIN-TOCTOU-01` cannot be
closed without a controlled concurrency lab. Official documentation explicitly
states that directory changes may or may not appear depending on filesystem and
timing.

## 9. Next Gate

The sole candidate next Stage is:

```text
Stage 2-CNE-B — Synthetic Windows Filesystem Lab Specification
```

That Stage may design only the lab root guard, case manifests, privilege lanes,
expected bounded results, deterministic actor schedules, evidence capture, and
cleanup proof. It may not create fixtures, links, mappings, mount points,
volumes, processes, a native prototype, or any real filesystem experiment.

Direct progression to a native prototype, Electron integration, route
selection, packaging, signing, or real Palworld observation is not authorized.

## 10. Completion and Safety Record

```text
Microsoft official source register: PRESENT
All requested WIN Evidence IDs evaluated: YES
Official guarantee vs limitation vs not-proven separated: YES
RootDirectory / no-follow contract recorded: YES
Handle-bound enumeration contract recorded: YES
Identity temporal limitation recorded: YES
Drive / volume / case classification recorded: YES
Error contract recorded: YES
Composed contract marked proposed: YES
Runtime verification performed: NO
Native route selected: NO
Native implementation performed: NO
Static Containment preserved: YES

Save data touched: NO
Real Palworld environment read: NO
Real Palworld environment write: NO
Synthetic filesystem objects created: NO
Junction / symlink / mount / SUBST created: NO
Native code or prototype implemented: NO
Dependency changed: NO
Build or Electron configuration changed: NO
IPC / Preload / Renderer changed: NO
Mutation added: NO
```
