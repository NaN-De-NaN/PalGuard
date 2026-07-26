# Stage 2-CN — Windows Native Observation Primitive Decision Audit

Status: complete; native route evidence insufficient

Repository: `NaN-De-NaN/PalGuard`

Base commit: `5190e92459e22ceaa6a3c1bbed7b1ea964f32e0c`

Audit branch: `audit/stage2cn-windows-native-primitive-decision`

Confirmation date: 2026-07-26 (Asia/Tokyo)

Requested model: GPT-5.6 Sol mid

Actual model: not exposed by the Codex App task metadata; not inferred

Execution environment: Codex App / Windows PowerShell

Fact labels used below are:

`REPOSITORY_CONFIRMED`, `OFFICIAL_DOCUMENTED`, `EXPERIMENTALLY_OBSERVED`,
`INFERRED`, `PROPOSED`, `UNKNOWN`, and `CONTRADICTORY`.

Classification convention:

- repository versions, files, configuration, and source behavior are
  `REPOSITORY_CONFIRMED`;
- behavior attributed to a linked Microsoft, Node.js, Electron, or
  electron-builder specification is `OFFICIAL_DOCUMENTED`;
- local command results are `EXPERIMENTALLY_OBSERVED`;
- policy, API, build, test, and rollback designs are `PROPOSED`;
- the end-to-end security effect composed from documented primitives is
  `INFERRED`; and
- unbuilt, untested, unsigned, or unavailable evidence is `UNKNOWN`.

## 1. Executive Decision

**Gate: `NO_GO_EVIDENCE_INSUFFICIENT`**

PalGuard requires a Windows-native primitive before it can safely promote an
untrusted Windows path into a read-only observation root. The Stage 2-C finding
is revalidated: Node's documented standard-library surface does not expose the
required reparse-tag classification, explicit Win32 share/open policy,
handle-relative no-follow traversal, or `FILE_ID_INFO` identity contract.

The required primitive set is bounded but not yet selected. A defensible design
would:

1. lexically classify a restricted drive-absolute candidate into one drive
   identifier and bounded single components;
2. classify the drive/DOS-device/volume mapping and establish a trusted local
   drive/volume root handle through a separately proved security step;
3. inspect root volume, filesystem, type, tag, and identity;
4. open every candidate component relative to its validated parent handle with
   no-follow semantics, rejecting every reparse component;
5. enumerate directories from retained directory handles and treat entries only
   as names/observations to be reopened and validated relative to the parent;
6. retain and compare volume plus 128-bit file identity;
7. classify filesystem and per-directory case sensitivity;
8. read only through validated handles under fixed bounds; and
9. fail closed on unsupported/unknown mapping, filesystem, identity, race, or
   native conditions.

An absolute final `CreateFileW` open with
`FILE_FLAG_OPEN_REPARSE_POINT` does not validate intermediate ancestors and
cannot replace component-wise bootstrap. The drive/volume root establishment
primitive, handle-bound directory enumeration primitive, and complete support
classification primitive remain evidence-closure decisions. Until synthetic
validation proves the composed bootstrap, its end-to-end guarantee is
`INFERRED` or `UNKNOWN`, never implementation-ready.

That requirement does not by itself prove that a route is ready for adoption.
No candidate currently satisfies every New System Gate criterion with
repository-specific evidence:

- no candidate has been built or loaded under packaged Electron `39.6.0`;
- the active `electron-builder.yml` disables native dependency rebuilds with
  `npmRebuild: false`;
- native ASAR placement and packaged loading are unverified;
- signing is not required by the current configuration;
- the current Windows build configuration is internally inconsistent;
- no controlled synthetic reparse, identity, cancellation, or race validation
  has been run; and
- no route has both an approved crash-isolation model and an approved
  build/signing/update chain.

`CUSTOM_CPP_NODE_API` is the narrowest in-process candidate. A separate signed
helper executable has the stronger crash-isolation property and avoids
Electron's native-addon ABI/load boundary, but adds a new process, protocol,
executable-location, authentication, update, and handle-lifetime boundary.
Neither is selected in this Stage.

Static Containment remains in force. Root-validator implementation, real
filesystem observation, native code, dependency changes, IPC, preload, and
Renderer work remain prohibited.

## 2. Scope and Non-Scope

### Scope

This audit decides whether the Windows native observation primitive is ready
for adoption and evaluates:

- the Stage 2-C native gap;
- required Win32 operations and their documented limits;
- handle-relative traversal, reparse classification, identity, share, and race
  semantics;
- C++ Node-API, Rust N-API, third-party module, generic FFI, separate helper,
  and PowerShell routes;
- Electron/Node-API ABI, build, packaging, signing, update, and supply-chain
  constraints;
- a Main-only capability boundary;
- Windows/filesystem support policy;
- synthetic validation and rollback requirements; and
- the New System Gate and smallest lawful follow-up.

### Non-scope

No C, C++, Rust, Node addon, N-API binding, FFI, helper executable, PowerShell
bridge, native build, dependency, lockfile, filesystem adapter, fixture, real
scan, IPC, preload, Renderer, parser, discovery, or mutation is created.

No Palworld, Steam, Workshop, server, MOD, `Saved`, save-data, or user
configuration path is read or written.

## 3. Repository and Runtime Facts

| Fact | Result | Classification |
| --- | --- | --- |
| start branch | `main` | `REPOSITORY_CONFIRMED` |
| start working tree | clean | `REPOSITORY_CONFIRMED` |
| `HEAD` after fetch | `5190e92459e22ceaa6a3c1bbed7b1ea964f32e0c` | `REPOSITORY_CONFIRMED` |
| `origin/main` after fetch | same base | `REPOSITORY_CONFIRMED` |
| audit branch | `audit/stage2cn-windows-native-primitive-decision` | `REPOSITORY_CONFIRMED` |
| installed Electron | `39.6.0` | `REPOSITORY_CONFIRMED` |
| Electron embedded Node | `22.22.0` | `OFFICIAL_DOCUMENTED` |
| shell Node | `v24.13.1` | `EXPERIMENTALLY_OBSERVED` |
| npm | `11.8.0` | `EXPERIMENTALLY_OBSERVED` |
| installed TypeScript | `5.9.3` | `REPOSITORY_CONFIRMED` |
| installed `@types/node` | `22.19.11` | `REPOSITORY_CONFIRMED` |
| installed electron-builder | `26.7.0` | `REPOSITORY_CONFIRMED` |
| package manager | npm with `package-lock.json` | `REPOSITORY_CONFIRMED` |
| Windows package target | NSIS x64 in `package.json` | `REPOSITORY_CONFIRMED` |
| `cl`, `cmake`, `msbuild`, `rustc`, `cargo` on `PATH` | not found | `EXPERIMENTALLY_OBSERVED` |
| native dependency/addon | none declared | `REPOSITORY_CONFIRMED` |
| application IPC | none | `REPOSITORY_CONFIRMED` |
| preload API | none; files are `export {}` | `REPOSITORY_CONFIRMED` |

Electron `39.6.0` embeds Node `22.22.0`; the shell Node version is not the
native target. The Electron release record is authoritative for the embedded
runtime ([Electron 39.6.0](https://releases.electronjs.org/release/v39.6.0)).

The current `src/main/index.ts` keeps `nodeIntegration: false`,
`contextIsolation: true`, `sandbox: true`, `webSecurity: true`, and
`webviewTag: false`, denies new windows/navigation/webviews/permissions, and
registers no application IPC. These are containment facts, not filesystem
validation evidence.

The repository has two materially different build configurations.
`package.json#build` names PalGuard and an x64 NSIS target.
`electron-builder.yml` names a default-looking application (`com.electron.app`,
product and executable `y`), unpacks only `resources/**`, points publishing at
`example.com`, and sets `npmRebuild: false`. The effective packaged native
configuration has not been observed. This is `CONTRADICTORY` build metadata and
a blocker, not an invitation to change either file in this Stage.

All files required by the Stage request were present. No missing file was
created.

## 4. Stage 2-C Findings Revalidated

Stage 2-C selected `NO_GO_NATIVE_PRIMITIVE_REVIEW_REQUIRED`. That decision is
revalidated.

| Required guarantee | Node documented surface | Result |
| --- | --- | --- |
| reparse attribute and tag | `lstat`/`Dirent` expose basic kinds, not complete Windows tags | insufficient |
| junction/mount/symlink/unknown distinction | no stable standard Node tag contract | insufficient |
| open final object without following reparse | no documented `FILE_FLAG_OPEN_REPARSE_POINT` equivalent | insufficient |
| explicit share policy | `fs.open` does not expose Win32 `FILE_SHARE_*` | insufficient |
| volume plus 128-bit identity | generic `Stats` is not documented as `FILE_ID_INFO` | insufficient |
| child open relative to validated directory handle | no standard Node equivalent | insufficient |
| bind classification and read to one object | path operations reopen/re-resolve | insufficient |

`path.normalize`, `path.resolve`, `realpath`, prefix comparison, `lstat`, and
`stat` remain useful observations. They do not establish this security
boundary.

## 5. Required Native Capability Matrix

| Capability | Requirement | Failure policy | Classification |
| --- | --- | --- | --- |
| lexical root classification | restricted drive-absolute form; split drive identifier and bounded single components without traversing | reject UNC, device, relative, empty/dot, alternate-stream, or otherwise unsupported forms | `PROPOSED` |
| drive/volume root bootstrap | classify drive, DOS-device mapping, network/subst/mount state, then establish a trusted local drive/volume root handle without trusting the candidate path | reject if the mapping or root-establishment primitive is unavailable or ambiguous | `INFERRED`, `UNKNOWN` |
| root inspection | inspect opened root volume, filesystem, type, tag, and identity before descent | reject reparse, unsupported, or incomplete evidence | `PROPOSED` |
| no-follow inspection | open final component as reparse object | reject if unavailable | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| reparse classification | attributes plus tag from open handle | reject every reparse root/child initially | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| relative child open | one component relative to validated parent handle | reject if unavailable | `OFFICIAL_DOCUMENTED`, `INFERRED` |
| handle-bound directory enumeration | enumerate from a retained directory handle; use each entry only as a bounded single-component name/observation | reject unavailable/unbounded enumeration; reopen and validate every child | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| directory/file kind | inspect open handle | reject mismatch | `PROPOSED` |
| identity | volume serial plus `FILE_ID_128` | reject absent/partial identity | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| final path | evidence from open handle | diagnostic only; never sole authority | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| drive/DOS-device/volume classification | combine path-based drive/mount observations with handle-derived volume evidence | reject network, `subst`, mount ambiguity, mismatch, or unavailable classification | `OFFICIAL_DOCUMENTED`, `PROPOSED`, `UNKNOWN` |
| filesystem capability | filesystem name/flags from handle | no filesystem is accepted until evidence closure; reject unsupported/unknown | `OFFICIAL_DOCUMENTED`, `REQUIRES_EVIDENCE_CLOSURE` |
| case sensitivity | query the retained directory handle with `FileCaseSensitiveInfo` | reject enabled, unavailable, unsupported, or unknown | `OFFICIAL_DOCUMENTED`, `REQUIRES_EVIDENCE_CLOSURE` |
| bounded read | read from validated handle with byte cap | stop on size/type/identity change | `PROPOSED` |
| cleanup | deterministic close, cancellation, shutdown cleanup | disable observation on failure | `PROPOSED` |

## 6. Win32 Primitive Matrix

| Primitive | Documented role | Stage treatment |
| --- | --- | --- |
| `CreateFileW` | opens file/directory; exposes access, share, disposition, and flags | may participate in a separately proved drive/volume-root bootstrap; an absolute candidate-path open is not trusted-root establishment |
| `FILE_FLAG_BACKUP_SEMANTICS` | permits opening a directory handle; may interact with backup privileges | directory-open mechanism, not safety proof |
| `FILE_FLAG_OPEN_REPARSE_POINT` | opens the final reparse point rather than normal target processing | no-follow evidence for that final open only; does not validate intermediate ancestors |
| `NtCreateFile` | opens file/directory and accepts a `RootDirectory` handle | required candidate for relative child open |
| `OBJECT_ATTRIBUTES.RootDirectory` | scopes relative `ObjectName` to an existing directory handle | required for component-wise traversal |
| `FILE_OPEN_REPARSE_POINT` | bypasses normal reparse processing for the opened object | required for relative component inspection |
| `FILE_OPEN_FOR_BACKUP_INTENT` | changes backup-intent access checking | not required by default; never a no-follow guarantee |
| `GetFileInformationByHandleEx` | retrieves information classes for an open handle | required metadata primitive |
| `FileIdBothDirectoryInfo` / `FileIdBothDirectoryRestartInfo` | enumerates entries from a directory handle and supports continuation/restart | handle-bound enumeration candidate; returned 64-bit ID is observation only |
| `FileIdExtdDirectoryInfo` / `FileIdExtdDirectoryRestartInfo` | enumerates entries from a directory handle with reparse tag and `FILE_ID_128` fields | handle-bound enumeration candidate; entry metadata/ID is not final authority |
| `NtQueryDirectoryFile` | enumerates a directory represented by a handle with explicit buffer, entry, filter, and restart controls | lower-level candidate; filesystem-specific statuses and user-mode binding/support require evidence |
| `FILE_ATTRIBUTE_TAG_INFO` | attributes plus reparse tag | required classification evidence |
| `FILE_ID_INFO` | volume serial plus 128-bit file identifier | required point-in-time identity |
| `BY_HANDLE_FILE_INFORMATION` | legacy attributes, link count, volume and 64-bit index | compatibility/diagnostic only; not ReFS identity authority |
| `GetFinalPathNameByHandleW` | final/opened path form from a handle | evidence and redacted diagnostics only |
| `GetDriveTypeW` | path-based drive classification including fixed, removable, and remote | preliminary classification only; race/namespace-sensitive and insufficient to detect `subst` alone |
| `QueryDosDeviceW` | path-based query of the DOS-device mapping for a drive identifier | required candidate for mapped DOS-device/`subst` evidence; namespace/context and mapping races remain |
| `GetVolumePathNameW` | path-based lookup of the volume mount point for a path | mount observation only; may resolve through namespace components and is not root authority |
| `GetVolumeNameForVolumeMountPointW` | path-based conversion of a drive/mounted-folder root to a volume GUID path | volume-mapping evidence only; unsupported cases and mapping races fail closed |
| `GetVolumeInformationByHandleW` | handle-based filesystem name, serial, component length, and capability flags | root-handle support evidence; SMB volume management unsupported |
| `GetFileInformationByHandleEx(FileCaseSensitiveInfo)` | queries case-sensitive-directory state from a retained directory handle | required case-sensitivity candidate; unsupported/unavailable result fails closed |

Microsoft documents directory opening, share modes, and reparse behavior in
[`CreateFileW`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew).
Microsoft documents `RootDirectory`, relative `ObjectName`, and
`FILE_OPEN_REPARSE_POINT` in
[`NtCreateFile`](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile).
The handle information classes and their continuation/restart behavior are
documented in
[`FILE_INFO_BY_HANDLE_CLASS`](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class),
with entry layouts in
[`FILE_ID_BOTH_DIR_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_both_dir_info)
and
[`FILE_ID_EXTD_DIR_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_extd_dir_info).
The lower-level handle, buffer, restart, filesystem-specific status, and
concurrent-change semantics are documented for
[`NtQueryDirectoryFile`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-ntquerydirectoryfile);
its exact user-mode integration remains unselected.
These API descriptions are `OFFICIAL_DOCUMENTED`; their selection as the
PalGuard policy is `PROPOSED`.

The directory-enumeration choice remains `PROPOSED`. Both
`GetFileInformationByHandleEx` information-class families and
`NtQueryDirectoryFile` start from a directory handle, but they differ in
metadata shape, restart behavior, supported Windows/filesystem surface, status
mapping, and binding complexity. Regardless of selection, enumeration entries
are names and observations, not capabilities: the entry name must be validated
as one bounded component, opened with `NtCreateFile` relative to the retained
parent using `FILE_OPEN_REPARSE_POINT`, and the resulting child handle must be
checked for type, tag, and identity. Enumeration IDs never replace
`FILE_ID_INFO` from the actually opened child handle.

Enumeration must bound buffer size, decoded entry count, total entries,
restart attempts, cancellation latency, and error/status mapping. Directory
changes concurrent with enumeration can make the view incomplete; replacement
or rename between enumeration and child open is an unstable observation, not a
safe match or a complete scan.

`NtCreateFile` is not rejected merely because it is lower level. It is an
officially documented user-mode Native API in `winternl.h`
(`OFFICIAL_DOCUMENTED`). Documentation/header availability is not a promise
that PalGuard's composed traversal works identically across every supported
Windows release, filesystem, redirector, or filter (`UNKNOWN`). Its costs are
specialized NTSTATUS/error mapping, careful structure/buffer ownership,
smaller reviewer familiarity, and a narrower application-compatibility review
surface than ordinary Win32 file APIs (`INFERRED`). A route using it must pin
and test supported Windows versions and map native failures deliberately
(`PROPOSED`).

## 7. Handle-relative Traversal Analysis

### Candidate sequence

```text
lexically classify restricted drive-absolute candidate
  -> split into drive identifier and bounded single components
  -> classify drive/DOS-device/volume mapping
  -> establish a trusted local drive/volume root handle
  -> inspect root volume/filesystem/type/tag/identity
  -> reject root if reparse, unsupported, unknown, or mapping-mismatched
  -> NtCreateFile(each single component,
       RootDirectory = validated parent handle,
       FILE_OPEN_REPARSE_POINT)
  -> inspect every opened component's attributes/tag/type/identity
  -> reject every reparse component
  -> enumerate only through a retained validated directory handle
  -> treat each entry as a bounded single-component name/observation
  -> NtCreateFile(single child name,
       RootDirectory = validated parent handle,
       FILE_OPEN_REPARSE_POINT)
  -> inspect the actually opened child handle before using it
  -> retain/read that handle
  -> verify identity and close
  -> promote only the final retained handle to NativeObservationSession
```

`RootDirectory` makes the child name relative to the already opened directory.
Opening exactly one component at a time and rejecting every reparse attribute
before descending is the narrowest documented building block found.

The exact security primitive for establishing the initial trusted local
drive/volume root handle is a separate evidence-closure step. It must reconcile
the drive root's DOS-device mapping, network status, `subst` possibility,
volume mount/GUID identity, and the identity/filesystem observed from the
opened root handle. `CreateFileW` on the complete absolute candidate path is
not that proof.

The composed bootstrap guarantee remains `INFERRED` where the documented
pieces are clear and `UNKNOWN` end to end until synthetic validation. If a
sufficient trusted drive/volume starting handle cannot be established, the
candidate is rejected fail closed. An absolute final open with
`FILE_FLAG_OPEN_REPARSE_POINT` validates only the final object reached by that
open; it does not replace component-wise validation of the intermediate
ancestor chain.

The design reduces the absolute-path re-resolution window and binds subsequent
work to handles. It does not eliminate concurrent compatible opens,
filesystem-filter behavior, identity reuse over long periods, incomplete
enumeration during concurrent tree changes, or every namespace mutation.

Repeated absolute-path `CreateFileW` is rejected as the complete traversal
strategy. It can inspect the final component, but every repeated path open
re-resolves ancestors and cannot prove that the ancestor chain is the validated
chain. Absolute-path repeated traversal remains rejected after bootstrap.

Directory enumeration and child open must be joined by name plus opened-handle
metadata. An enumeration record is not a capability. If an entry is replaced
between enumeration and open, the opened object must be inspected as the actual
subject; mismatching identity/type/tag yields an unstable result. This joining
and failure policy is `PROPOSED`. Enumeration does not guarantee a complete
snapshot while the tree changes; bounded restart may retry, but exhaustion,
cancellation, overflow, malformed entry layout, or ambiguous status fails
closed.

## 8. Reparse Point Classification Analysis

`FILE_ATTRIBUTE_REPARSE_POINT` is the primary fail-closed signal.
`FILE_ATTRIBUTE_TAG_INFO.ReparseTag` supplies classification evidence.

Microsoft documents reparse points as tag-directed objects interpreted by
filesystems or filters and documents many Microsoft tags, including symbolic
links, mount points, cloud/provider placeholders, and application execution
links ([Reparse Points](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-points),
[Reparse Point Tags](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-point-tags)).

Initial policy:

| Object/tag class | Policy | Reason |
| --- | --- | --- |
| symbolic link | reject | target redirection |
| junction / mount point | reject | directory/volume redirection |
| cloud placeholder | reject | recall/provider/filter behavior |
| AppExecLink | reject | execution-oriented reparse behavior |
| unknown third-party tag | reject | no safe semantics |
| filter-driver reparse object | reject | handler-defined behavior |
| any other reparse attribute | reject | initial allowlist is empty |

The tag is recorded internally for diagnostics and test evidence. It is not
used to allow a “known-safe” reparse point. Unknown tags are never ordinary
directories. Microsoft tag/attribute behavior is `OFFICIAL_DOCUMENTED`; the
empty initial allowlist and diagnostics are `PROPOSED`.

## 9. Filesystem Identity Analysis

`FILE_ID_INFO` contains `VolumeSerialNumber` and a 128-bit `FileId`. Microsoft
documents their combination as identifying an open file on one computer
([FILE_ID_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info)).

Identity is:

- handle-derived, not path-derived;
- valid for point-in-time comparisons, not eternal ownership;
- compared before/after bounded work where meaningful;
- never exposed as a Renderer capability; and
- insufficient by itself to prove root membership, ownership, or safety.

`BY_HANDLE_FILE_INFORMATION` can expose link count and legacy identity, but
Microsoft notes that file IDs are filesystem-specific, may be reused or change,
and the legacy 64-bit identifier is not guaranteed unique on ReFS
([BY_HANDLE_FILE_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information)).

Hard links share an object identity. A file with multiple links can be read as
an observed file only if the validated handle and root policy permit it; link
count does not prove every link is inside the root and never establishes
ownership or mutation authority.

`GetFinalPathNameByHandleW` is secondary evidence. SMB normalized-name lookup
can fail and network shares lack volume GUID paths
([GetFinalPathNameByHandleW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew)).
Final-path prefix comparison is not a substitute for handle-relative opens.
The structure and filesystem caveats above are `OFFICIAL_DOCUMENTED`; the
PalGuard comparison/lifetime/DTO rules are `PROPOSED`.

## 10. Share Mode and Race Analysis

`CreateFileW` and `NtCreateFile` make share mode explicit. A future contract
must choose, not inherit an opaque Node default.

### Proposed observation policy

- desired access: the least rights required for attributes, directory listing,
  and bounded read; never write/delete/ownership/ACL mutation rights;
- disposition: open existing only;
- share: `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`;
- identity/type/tag checks: before use and after bounded work where applicable;
- any sharing violation: fail closed or return unstable/access diagnostic;
- no retry loop that silently changes policy.

Allowing write/delete sharing minimizes interference with Palworld, Steam, and
other actors but permits concurrent replacement/rename attempts. That is an
availability/non-interference choice, not a consistency guarantee. Handles,
relative opens, and identity verification reduce consequences; residual
instability must still abort.

Removing delete sharing could block rename/delete while handles are open, but
would impose stronger operational interference and can fail when compatible
existing handles are absent. No such policy is approved without synthetic
measurement.

Residual races include:

- root or child rename while a validated handle remains open;
- entry replacement between enumeration and relative open;
- content/size change during read;
- provider/filter behavior after an open;
- identity reuse after close;
- removable/network volume replacement; and
- cleanup/shutdown races.

Read-only does not mean race-free or zero-side-effect. Access metadata behavior
remains filesystem/configuration dependent.

Share compatibility behavior is `OFFICIAL_DOCUMENTED`. The three-share-flag
policy and revalidation response are `PROPOSED`; their availability and
interference behavior in PalGuard's supported environment are `UNKNOWN` until
synthetic measurement.

## 11. Candidate Integration Routes

| Route | Exact primitive coverage | Isolation | Build/supply-chain | Decision |
| --- | --- | --- | --- | --- |
| A. custom C++ Node-API addon | possible through custom code | Main in-process; crash stops Main | smallest binding graph; Electron rebuild/ASAR/signing unresolved | not selected |
| B. Rust N-API addon | possible through custom unsafe Win32 FFI | Main in-process; crash/panic boundary remains | Rust/Cargo plus binding graph and prebuild provenance | not selected |
| C. third-party native module | no vetted fixed-policy module found | usually Main in-process | generic API and binary provenance exceed need | rejected |
| D. JavaScript FFI | arbitrary calls/pointers can reach primitives | Main in-process, broad crash surface | lifecycle/prebuilt and pointer/lifetime risk | rejected |
| E. separate signed helper executable | possible through custom code | process crash isolation | new process/protocol/path/sign/update boundary | not selected |
| F. PowerShell bridge | no equivalent retained-handle contract proven | external shell/process | resolution, policy, quoting, tampering, parsing variance | rejected |

### Route A — custom C++ Node-API

This is the narrowest in-process candidate because it can compile only the
fixed PalGuard operations and call documented Windows APIs directly. Raw
Node-API or the official `node-addon-api` wrapper can avoid V8/libuv/Node C++
ABI coupling. C++ still requires explicit RAII for `HANDLE`s, checked buffer
sizing, UTF-16 validation, exception containment, and async/shutdown lifetime
rules.

It is not selected because packaged Electron loading, toolchain, rebuild,
ASAR, architecture, signing, and crash behavior have not been demonstrated.

### Route B — Rust N-API

An active `napi-rs` toolchain could expose the same fixed surface. Rust reduces
some memory-safety risks in ordinary code but does not remove unsafe Win32 FFI,
raw handle, buffer, cancellation, or N-API boundary risk. It also adds a Rust
toolchain, Cargo graph, N-API build CLI, prebuilt provenance, and contributor
burden without reducing the required Win32 design.

### Route C — third-party module

No reviewed package provides the exact fixed observation primitive.
`win32-api`, Koffi, and `ffi-napi` expose broad FFI/wrapper surfaces rather than
a fail-closed root/session contract. Partial convenience is not exact coverage.

### Route D — generic FFI

Generic function names, access masks, share flags, pointers, structures,
callbacks, and lifetimes violate the fixed-operation and least-authority
requirements. A JavaScript mistake could widen the native call surface without
changing the boundary contract. This route is rejected.

### Route E — separate signed helper

A helper avoids Electron addon ABI and can contain a native crash. It must keep
all live handles internally and expose a versioned, bounded, authenticated,
fixed-operation protocol. Main must resolve a packaged allowlisted executable,
avoid shell invocation, disable ambient handle inheritance, validate every
message, and treat helper exit/corruption as observation failure.

This route is not selected because the process/protocol, executable integrity,
signing, atomic update, cancellation, and handle/session model are unproven.
Process creation would use a fixed packaged executable with no shell, bounded
arguments, fixed working directory, and no inherited ambient handles
(`PROPOSED`). Cross-process raw `HANDLE` passing should be absent: the helper
would own handles and return bounded facts. If later evidence requires handle
passing, that is a new gate covering explicit handle-list/duplication,
inheritance, lifetime, and confused-deputy risks (`UNKNOWN`). A separate
process is crash isolation, not a security sandbox; AppContainer, restricted
token, job-object, integrity-level, and filesystem ACL policy are unselected
(`UNKNOWN`). Startup/protocol latency and long-lived-helper resource cost are
also unmeasured (`UNKNOWN`).

### Route F — PowerShell

PowerShell execution policy is not a security boundary, and a bridge adds shell
resolution, profile/version, quoting, script-tampering, output-parsing,
process-lifetime, and race variance
([about_Execution_Policies](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_execution_policies)).
It is not equivalent to a retained native handle and is rejected. Per-call
process startup and text serialization add unmeasured performance cost
(`UNKNOWN`). Script signing would not sign the selected host/runtime or remove
execution-policy/profile/version variance (`INFERRED`). Windows PowerShell
versus PowerShell 7 presence, execution policy, constrained-language state,
profile loading, antivirus rules, and deployment path vary by machine
(`UNKNOWN`).

## 12. Node-API and Electron ABI Analysis

Node-API is ABI-stable across Node versions when the addon uses Node-API only.
Direct Node C++, V8, libuv, and external native libraries are outside that
guarantee
([Node-API for Node 22.22.0](https://nodejs.org/download/release/v22.22.0/docs/api/n-api.html)).

Node-API stability does not prove Electron loading. Electron documents that
native modules must target Electron's ABI/runtime and architecture, recommends
Electron-specific rebuilding, and requires the Windows delay-load hook and
Electron `node.lib`
([Electron native modules](https://www.electronjs.org/docs/latest/tutorial/using-native-node-modules/)).

Required future checks:

- pin the tested Electron version and Node-API version;
- build against Electron headers, not shell Node;
- x64 first; arm64 is a separate artifact/test gate;
- verify `win_delay_load_hook`;
- ban direct V8/libuv/Node C++ APIs unless separately approved;
- load the native artifact from a packaged Electron Main process;
- rebuild and rerun validation for every Electron upgrade; and
- define response when the supported Electron line reaches end of support.

Electron 39 is end-of-support as of this audit
([Electron 42 release](https://www.electronjs.org/blog/electron-42-0)). A new
security boundary must not make indefinite Electron 39 pinning its
compatibility strategy.

Node-API/Electron behavior in this section is `OFFICIAL_DOCUMENTED`.
PalGuard-specific target, rebuild, upgrade, and rejection rules are `PROPOSED`;
packaged behavior is `UNKNOWN`.

## 13. Build and Packaging Analysis

| Concern | Current evidence | Gate status |
| --- | --- | --- |
| compiler/SDK | no MSVC/CMake on `PATH` | unverified |
| native rebuild | `electron-builder.yml` says `npmRebuild: false` | blocked |
| Electron target | installed `39.6.0`, embedded Node `22.22.0` | known |
| architecture | x64 appears in `package.json`; effective YAML packaging not verified | contradictory/unverified |
| ASAR | current unpack pattern is `resources/**`; native artifact placement untested | blocked |
| development load | no addon exists | unknown |
| packaged load | no addon exists | unknown |
| CI | no approved native Windows build lane identified | unknown |
| signing | no forced signing; credentials/pipeline unverified | blocked |
| update | generic example URL only; no validated updater | blocked |
| antivirus/SmartScreen | no signed artifact tested | unknown |

electron-builder documents native rebuild controls and automatic/native ASAR
handling, but repository-specific behavior still requires artifact inspection
([electron-builder configuration](https://www.electron.build/docs/configuration/),
[application contents](https://www.electron.build/docs/contents/)).

A future build strategy must:

1. use a pinned Windows CI image, MSVC workload, Windows SDK, Node tooling, and
   Electron headers;
2. generate an x64 artifact deterministically from locked source;
3. record compiler, SDK, Electron, Node-API, and source revisions;
4. unpack the `.node`/helper and dependent DLLs as required;
5. verify hashes and packaged file inventory;
6. load and test from the packaged application;
7. sign the final native payload, executable, and installer;
8. fail release when signing is absent; and
9. replace signed artifacts atomically with a rollback-compatible release.

This is a `PROPOSED` build contract, not a demonstrated capability.

## 14. Supply-chain and Update Risk

Candidate metadata below was checked on 2026-07-26. Package/repository metadata
is `OFFICIAL_DOCUMENTED`; repository lockfile presence is
`REPOSITORY_CONFIRMED`; missing provenance or unperformed builds are `UNKNOWN`.

| Candidate | Publisher / license / release | Security and dependency evidence | Binary, Electron, architecture, removal |
| --- | --- | --- | --- |
| `node-addon-api` | Node.js project; MIT; `8.9.0`, 2026-06-26 | project security process; no known issue in reviewed latest; header-only with no runtime transitive dependency or install script | no supplied Win32 binary; Electron-compatible only through Node-API plus target build; Windows architecture follows custom build; remove header/dependency, build files, addon, adapter |
| `napi-rs` / `@napi-rs/cli` | napi-rs project; MIT; CLI `3.7.4`, 2026-07-21 | project security policy; no direct known advisory in reviewed CLI; CLI brings `@napi-rs/cross-toolchain`, wasm tools, Octokit, prompts, YAML, semver, and other build dependencies; Cargo graph remains route-specific | publisher/prebuild checksums and signatures not established; documents Windows x86/x64/arm64 but Electron `39.6.0` package load is unverified; remove npm/Cargo graph, artifacts, adapter |
| Koffi | Koromix project; MIT; `3.1.2`, 2026-07-23 | generic FFI; zero normal runtime dependencies understates an install lifecycle script and 14 optional platform-binary packages; security policy/advisory disposition not independently established | custom publisher prebuild process; per-artifact checksum/signature and Electron 39 certification unknown; documents Windows x86/x64/arm64; remove package, optional binaries, loader code |
| `ffi-napi` | node-ffi-napi maintainers; MIT; `4.0.3`, published 2021 | security policy unknown; no known advisory found for reviewed latest but maintenance is stale; depends on `debug`, event-loop header helper, `node-addon-api`, `node-gyp-build`, `ref-napi`, and `ref-struct-di`; install runs `node-gyp-build` | prebuilt provenance/checksum/signature and Electron 39 support unknown; architecture coverage unapproved; remove package, transitive native/ref graph, loader code |
| `win32-api` | waitingsong project; MIT; `26.1.2`, 2025-02-26 | security policy and known-advisory status unknown; broad wrappers depend on/peer with generic FFI/ref layers; exact transitive and install-script audit incomplete | inherits FFI binary provenance; Electron 39 and exact architecture artifacts unverified; remove wrapper plus FFI/ref dependencies |
| custom signed helper | PalGuard-owned source; license/release not yet defined | no npm runtime dependency is inherently required; compiler, SDK, third-party native libraries, security policy, advisory process, and reproducibility are unselected | binary must be produced by controlled CI, checksummed, Authenticode-signed/timestamped, x64-first, and atomically packaged; Electron ABI independent but launch integration unverified; remove executable, launcher/protocol, signing/update config |

No candidate has a demonstrated reproducible build in this repository. No
reviewed prebuilt artifact has an approved source-to-binary chain, checksum,
signature, or packaged Electron/helper execution result. These are explicit
`UNKNOWN` gate failures, not implied support.

Reference evidence:

- [`node-addon-api`](https://github.com/nodejs/node-addon-api)
- [`napi-rs`](https://github.com/napi-rs/napi-rs)
- [Koffi](https://koffi.dev/)
- [`ffi-napi`](https://github.com/node-ffi-napi/node-ffi-napi)
- [`win32-api`](https://github.com/waitingsong/node-win32-api)

No candidate dependency was added.

Any future prebuilt binary must identify source commit, builder, compiler/SDK,
target architecture, Node-API/Electron target, checksum, Authenticode
signature/timestamp, and verification procedure. An npm version alone is not
binary provenance.

Windows signing should be mandatory for release; electron-builder documents
that missing signing otherwise permits warnings or silently unsigned output
([electron-builder code signing](https://www.electron.build/docs/features/code-signing/)).
Certificate material must remain outside the repository and be injected by the
release system.

Update must treat the native artifact, application code, and protocol/contract
version as one compatible release unit. Partial replacement is prohibited.
The candidate inventory is evidence; route selection, signing, update, and
removal policy are `PROPOSED`.

## 15. Main-only Isolation Model

The intended boundary is:

```text
Renderer
  -> no native API, token, handle, path authority, or generic IPC
Preload
  -> no native API and no generic ipcRenderer exposure
Main application service
  -> fixed read-only observation operation
Main-only adapter or separately launched fixed helper
  -> native session/handles
Windows filesystem
```

Required invariants:

- native code is imported/launched only by Main-owned code;
- no native operation is exported from preload;
- Renderer cannot provide flags, handles, function names, or raw native tokens;
- no absolute path or live token enters Shared DTO;
- native unavailability yields an explicit failure and no Node-only fallback;
- native corruption/exception/helper exit disables observation;
- `PalGuardOperationAuthority` remains `none`; and
- Main/Renderer Electron security settings remain unchanged.

The current isolation facts are `REPOSITORY_CONFIRMED`; the future native
boundary is `PROPOSED` and its enforcement is `UNKNOWN`.

## 16. Minimal Native API Proposal

This is a proposal for a later contract Stage, not an implementation:

```text
openObservationRoot(candidate)
  -> Result<NativeObservationSession, NativeObservationError>

inspectOpenObject(session, objectToken)
  -> Result<NativeObjectFacts, NativeObservationError>

openChildRelative(session, parentToken, singleComponentName)
  -> Result<NativeObjectHandleToken, NativeObservationError>

readOpenFileBounded(session, fileToken, maximumBytes)
  -> Result<BoundedReadResult, NativeObservationError>

verifyOpenObjectIdentity(session, objectToken, expectedIdentity)
  -> Result<IdentityVerification, NativeObservationError>

closeObservationSession(session)
  -> CloseResult
```

All policy-relevant access, share, disposition, and reparse flags are compiled
into the native implementation. JavaScript cannot choose them.

Forbidden surface:

- arbitrary Win32 function, flags, access mask, share mode, or disposition;
- arbitrary absolute-path open after root establishment;
- raw `HANDLE` import/export;
- generic read/write, create, truncate, append, delete, rename, move, chmod;
- process execution, Registry, network, or device operations; and
- any operation that returns mutation authority.

The entire API surface in this section is `PROPOSED`.

## 17. Capability and Token Separation

| Concept | Purpose | Authority |
| --- | --- | --- |
| `ObservationRootId` | opaque correlation/display reference | none |
| `NativeObservationSession` | Main/helper-internal lifetime owner | fixed read-only session only |
| `NativeObjectHandleToken` | internal reference to a live handle | no independent authority |
| `DisplayPath` | redacted presentation | none |
| `OperationAuthority` | PalGuard mutation authority | always `none` |

`ObservationRootId` must not be redeemable from Renderer, must not initiate a
new filesystem read, and must not alias a native token.

Native tokens:

- remain Main/helper-internal;
- are unforgeable session-scoped values, not externally predictable integers;
- never enter JSON DTOs, Renderer, or preload;
- expire on close/process end;
- cannot outlive their session;
- reject reuse, cross-session use, and use-after-close; and
- never imply write/delete/management authority.

Current `PalGuardOperationAuthority = 'none'` is `REPOSITORY_CONFIRMED`; native
session/token separation is `PROPOSED`.

## 18. Windows and Filesystem Support Policy

No Windows/filesystem support scope is implementation-ready. If a later gate
approves evidence closure, its acceptance scope must be intentionally narrow:

| Environment | Policy | Classification |
| --- | --- | --- |
| supported Windows client version | not yet selected; must be in supported Microsoft/Electron line | `UNKNOWN` |
| x64 | first candidate architecture | `PROPOSED` |
| arm64 | separate artifact and validation | `REQUIRES_SYNTHETIC_VALIDATION` |
| local fixed NTFS | only initial filesystem candidate, contingent on drive/DOS-device/volume and case-sensitivity classification | `REQUIRES_EVIDENCE_CLOSURE` |
| ReFS | reject initially; identity semantics need dedicated proof | `REJECTED` |
| FAT32 | reject initially | `REJECTED` |
| exFAT | reject initially | `REJECTED` |
| removable drive | reject initially | `REJECTED` |
| UNC / SMB | reject initially | `REJECTED` |
| mapped network drive | reject only after a proved classifier identifies it; otherwise fail closed | `REJECTED_BECAUSE_CLASSIFICATION_UNAVAILABLE` |
| `subst` drive | reject only after DOS-device mapping is proved; otherwise fail closed | `REJECTED_BECAUSE_CLASSIFICATION_UNAVAILABLE` |
| volume mount point | reject after component/root mapping classification; ambiguity fails closed | `REQUIRES_EVIDENCE_CLOSURE` |
| cloud-synced/reparse folder | reject on reparse evidence; non-reparse provider behavior remains unsupported | `REJECTED` |
| case-sensitive directory | reject after handle-bound classification; unavailable/unknown classification fails closed | `REQUIRES_EVIDENCE_CLOSURE` |
| unknown filesystem | reject | `REJECTED` |

Microsoft's filesystem comparison documents material feature differences among
NTFS, exFAT, and FAT32
([File System Functionality Comparison](https://learn.microsoft.com/en-us/windows/win32/fileio/filesystem-functionality-comparison)).
`GetVolumeInformationByHandleW` is not supported for SMB volume management.
The evaluated drive, DOS-device, mount, volume, and case information surfaces
are documented in
[`GetDriveTypeW`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdrivetypew),
[`QueryDosDeviceW`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-querydosdevicew),
[`GetVolumePathNameW`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumepathnamew),
[`GetVolumeNameForVolumeMountPointW`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumenameforvolumemountpointw),
[`GetVolumeInformationByHandleW`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumeinformationbyhandlew),
and
[`FILE_INFO_BY_HANDLE_CLASS`](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class).

Primitive evaluation:

| Primitive | Binding and classification value | Race/namespace limits and fail-closed use |
| --- | --- | --- |
| `GetDriveTypeW` | path-based; can distinguish fixed/removable/remote root types and is a candidate local-fixed/network signal | does not bind the answer to the retained root handle and does not by itself distinguish a fixed-looking `subst` mapping; `DRIVE_UNKNOWN`, invalid root, disagreement, or later identity mismatch rejects |
| `QueryDosDeviceW` | drive-identifier/path-namespace based; exposes the DOS-device junction target and is the candidate for identifying non-volume mappings such as `subst` | namespace is context-sensitive and can change between query and open; unexpected, multiple, changing, or unrecognized target forms reject |
| `GetVolumePathNameW` | path-based; identifies the volume mount point associated with a path and can reveal mounted-folder/drive-root resolution | it resolves a supplied path through the namespace and is observation, not capability; failure, unexpected mount root, or mismatch with retained-handle evidence rejects |
| `GetVolumeNameForVolumeMountPointW` | path-based; maps a drive or mounted-folder root to a volume GUID path and can correlate mount/volume identity | not supported for every filesystem/remote case and mapping can race; failure, missing GUID identity, or mismatch rejects |
| `GetVolumeInformationByHandleW` | handle-based; reports filesystem name, serial, component limit, and filesystem flags for the retained root | does not alone prove drive-letter origin, local-fixed status, absence of `subst`, or absence of an ancestor mount; unsupported call, unapproved filesystem, or disagreement rejects |
| `GetFileInformationByHandleEx(FileCaseSensitiveInfo)` | handle-based; candidate for per-directory case-sensitive state on every retained directory handle | filesystem/Windows support and composed policy are unproved; enabled, unavailable, unsupported, inconsistent, or unknown state rejects |

No one path-based call is root authority. A future classifier must correlate
the lexical drive identifier, `GetDriveTypeW`, `QueryDosDeviceW`,
`GetVolumePathNameW`, `GetVolumeNameForVolumeMountPointW`, and
handle-derived `GetVolumeInformationByHandleW`/identity observations. It must
recheck material relationships at the bounded points defined by the eventual
contract. Local fixed drive, mapped network drive, `subst`, mounted volume,
filesystem, and case-sensitive-directory decisions remain
`REQUIRES_EVIDENCE_CLOSURE`; when classification is unavailable or
contradictory, the result is `REJECTED_BECAUSE_CLASSIFICATION_UNAVAILABLE`.

## 19. Synthetic Validation Requirements

Every filesystem test must use a dedicated temporary synthetic workspace and
must never point at Palworld, Steam, Workshop, MOD, `Saved`, save data, or user
configuration.

Required cases:

- ordinary local fixed NTFS directory;
- restricted drive-absolute lexical split and rejection of UNC, device,
  relative, alternate-stream, empty/dot, and over-limit components;
- trusted drive/volume root-handle establishment, including mapping changes
  between classification and open;
- local fixed, removable, mapped network, `subst`, mounted-folder, volume-GUID,
  filesystem-name/flag, and case-sensitive-directory classification;
- symlink root, junction root, mount point, cloud placeholder where feasible,
  and unknown reparse tag;
- reparse components at every ancestor depth, proving that an absolute final
  no-follow open is not accepted as ancestor-chain validation;
- child junction/reparse replacement;
- root and child rename/replacement;
- both `GetFileInformationByHandleEx` directory-information families and
  `NtQueryDirectoryFile` candidates, including continuation/restart behavior;
- enumeration buffer/entry/total/restart bounds, malformed offsets/names,
  cancellation, error mapping, and concurrent-tree incompleteness;
- enumeration-entry replacement before relative open, with the actually opened
  child handle treated as authority;
- volume and 128-bit file-ID comparison;
- hard link and alternate data stream rejection/handling;
- trailing dot/space, reserved device name, long path, case variant;
- concurrent delete, rename, size/content change;
- access denied, sharing violation, locked file;
- bounded entry/byte/handle behavior;
- handle leak and shutdown cleanup;
- cancellation during open/enumeration/read;
- native error/exception/corrupted return;
- invalid token, cross-session token, reuse after close, and double close; and
- packaged Electron native load or signed helper launch.

Admin/Developer Mode may be required for some symlink/reparse fixtures.
Unknown-tag/filter-driver, mount-point, removable, and SMB cases may require a
separate manual Windows lane. CI must record skipped capability-dependent cases
as unsupported, never as pass.

No synthetic fixture was created or executed in this Stage.
The matrix is `PROPOSED`; root-bootstrap, enumeration-selection, and support
classification results are `UNKNOWN`. Until these cases pass, no drive,
volume, filesystem, or case-sensitivity policy is implementation-ready.

## 20. Rollback and Removal Plan

Any future route must be removable without user-data migration:

- isolate it behind a Main-only adapter/interface;
- persist no native token, handle, identity cache, or helper state;
- make absence/load failure fail closed;
- do not run a weaker Node validator as fallback;
- expose no native token in Renderer/preload/DTO contracts;
- remove dependency/build config/native artifact/adapter together;
- disable observation when native loading or verification fails;
- leave mutation disabled; and
- return to Static Containment without touching user data.

For a helper route, rollback also removes the packaged executable, protocol
launcher, signature policy, and update entry as one release unit.

Rollback result:

```text
observation disabled
mutation remains disabled
user data unchanged
```

The unchanged current containment state is `REPOSITORY_CONFIRMED`; future
removal behavior is `PROPOSED` and unexercised.

## 21. New System Gate Evaluation

| Adoption criterion | Result | Evidence |
| --- | --- | --- |
| required by current boundary | pass | Stage 2-C and this audit |
| Node standard API insufficient | pass | specific primitive gaps |
| missing primitives concrete | pass | Sections 5–10 |
| trusted drive/volume root bootstrap selected | fail | candidate sequence exists; starting-handle primitive and mapping proof are unselected |
| handle-bound directory enumeration selected | fail | candidate APIs compared; exact API and bounded error/restart contract are unselected |
| drive/DOS-device/volume classification selected | fail | required correlation exists only as a proposal |
| case-sensitivity classification validated | fail | handle-bound candidate identified; support and policy untested |
| Main-only isolation possible | conditional | proposed, not implemented |
| fixed operation surface possible | conditional | proposed |
| no arbitrary FFI/Win32 exposure | pass only for custom routes | generic routes rejected |
| no raw handle/path DTO exposure | conditional | proposed |
| fail closed | conditional | proposed |
| unit/synthetic integration testable | conditional | matrix exists; not executed |
| reproducible build | fail | no native build/CI proof |
| packaged Electron/helper load | fail | not observed |
| signing strategy operational | fail | no forced signing/pipeline proof |
| Windows/filesystem support validated | fail | policy proposed; no experiments |
| dependency provenance auditable | partial | candidates reviewed; final route absent |
| removable | conditional | plan exists; not exercised |
| loss if not adopted | pass | arbitrary filesystem observation remains disabled |

The gate requires every major criterion. Conditional design feasibility is not
evidence of an operational build, packaging, signing, or filesystem guarantee.
The correct result is `NO_GO_EVIDENCE_INSUFFICIENT`.

## 22. Rejected Alternatives

| Alternative | Reason at this boundary |
| --- | --- |
| Node-only full validator | cannot express the required open/share/reparse/relative/identity policy |
| `path.normalize` / `realpath` only | string/resolution observations; no retained object binding |
| PowerShell bridge | shell/process/tampering/parsing variance; execution policy is not a security boundary |
| generic FFI | arbitrary pointer/function/flag surface violates least authority |
| repeated absolute-path `CreateFileW` | re-resolves ancestor paths and leaves intermediate replacement window |
| Renderer-managed root token | Renderer must not redeem or authorize filesystem reads |
| broad third-party package | exact primitive contract absent; surface and provenance exceed need |
| silent fallback without native module | converts a blocked boundary into an unproved weaker validator |
| `BY_HANDLE_FILE_INFORMATION` as universal identity | legacy 64-bit ID is insufficient for ReFS and filesystem-specific |
| “known” reparse-tag allowlist | initial observation policy has no accepted reparse object |

## 23. Required Follow-up Contract Corrections

No existing contract is changed in this Stage. A later approved contract Stage
must consider:

1. rename or clarify `approvedRootId`; it currently sounds validated while it
   is only an unconstrained string;
2. introduce a non-redeemable `ObservationRootId` distinct from live native
   session/object tokens;
3. add explicit native-unavailable, unsupported-filesystem, reparse-rejected,
   identity-unavailable/changed, sharing-conflict, cancellation, and native
   failure diagnostics;
4. define a Main-only root-validation result union with no absolute-path
   authority;
5. define token/session lifetime, cleanup, cancellation, invalid-token, and
   double-close behavior; and
6. preserve `PalGuardOperationAuthority = 'none'`.

## 24. Next Stage Scope

No Stage 2-D root validator and no Stage 2-CN2 helper contract are authorized
under this decision.

Allowed choices are:

1. continue synthetic/domain-only development under Static Containment;
2. approve a separate evidence-closure Stage limited to selecting one route and
   proving its Windows build, packaged load/launch, signing, removal, and
   synthetic primitive behavior; or
3. defer native adoption.

If evidence closure is chosen, it must remain separate from Palworld paths and
must not add Renderer/preload access or mutation. The route choice between a
custom C++ Node-API addon and a separate signed helper requires an independent
crash-isolation/protocol review before implementation.

## 25. Unknowns and Blockers

- supported Windows client baseline is not selected;
- Electron 39 is end-of-support and the upgrade target is not selected;
- effective electron-builder configuration is not artifact-verified;
- native rebuild is disabled in current YAML;
- compiler/Windows SDK/CI image and reproducibility are unproved;
- ASAR/native file placement and packaged loading are unproved;
- signing identity, timestamping, certificate rotation, and release failure
  policy are unproved;
- x64 is not artifact-verified and arm64 is not planned;
- no route-specific crash/corruption/cancellation implementation exists;
- no trusted drive/volume starting-handle establishment method is selected or
  synthetically validated;
- no exact handle-bound directory enumeration API, bounded restart/cancellation
  contract, or concurrent-tree completeness behavior is selected;
- no correlated drive/DOS-device/volume classifier has proved local fixed,
  mapped network, `subst`, or mounted-volume outcomes;
- no handle-bound case-sensitivity classification policy is synthetically
  validated;
- no synthetic reparse/identity/race evidence exists;
- SMB, ReFS, FAT/exFAT, filters, cloud providers, case-sensitive directories,
  `subst`, mount points, and removable media remain unsupported/unverified;
- real access-time or provider side effects are unmeasured; and
- real Palworld path behavior was intentionally not observed.

## 26. Gate Decision

**`NO_GO_EVIDENCE_INSUFFICIENT`**

Selected Route: `NONE`

Required Win32 primitives, if the gate is revisited:

- component-wise root bootstrap primitive, including a separately proved
  trusted drive/volume root-handle establishment step;
- `CreateFileW` only where that bootstrap design proves its use; never as a
  complete absolute candidate-path validation;
- `NtCreateFile` with `OBJECT_ATTRIBUTES.RootDirectory`;
- `FILE_FLAG_OPEN_REPARSE_POINT` / `FILE_OPEN_REPARSE_POINT`;
- directory-open semantics without mutation;
- `GetFileInformationByHandleEx` with `FileAttributeTagInfo` and `FileIdInfo`;
- handle-bound directory enumeration primitive selected from
  `GetFileInformationByHandleEx` with `FileIdBothDirectoryInfo` /
  `FileIdBothDirectoryRestartInfo`, `FileIdExtdDirectoryInfo` /
  `FileIdExtdDirectoryRestartInfo`, or `NtQueryDirectoryFile`;
- drive/DOS-device/volume classification primitive using the evidence-closure
  candidates `GetDriveTypeW`, `QueryDosDeviceW`, `GetVolumePathNameW`,
  `GetVolumeNameForVolumeMountPointW`, and retained-handle identity;
- case-sensitivity classification primitive using
  `GetFileInformationByHandleEx(FileCaseSensitiveInfo)`;
- `GetFinalPathNameByHandleW` as evidence only;
- `GetVolumeInformationByHandleW` for support-policy evidence; and
- explicit access/share/disposition policy.

Rejected routes:

- generic FFI;
- PowerShell;
- Node-only full validation;
- repeated absolute-path-only native traversal;
- unvetted broad third-party modules; and
- silent fallback.

Supported Windows scope: `NONE` for runtime observation in the current Stage.

Supported filesystem scope: `NONE` for runtime observation in the current Stage.

Main-only isolation: required but not implemented.

Build strategy: proposed, not verified.

Packaging strategy: proposed, blocked by current configuration evidence.

Signing strategy: mandatory proposal, not operationally verified.

Rollback: Static Containment; no native state or user-data migration.

Residual risk: races, native memory/process failure, filter/provider behavior,
identity lifetime, filesystem variance, packaging/update failure, and supply
chain remain unresolved.

Static Containment remains the only approved runtime state.
