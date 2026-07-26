# Stage 2-C — Read-only Observation Root Boundary Audit

Status: complete with native-primitive review required

Repository: `NaN-De-NaN/PalGuard`
Base commit: `8ca037cfadef09f2b038aed616455768b840ef7e`
Audit branch: `audit/stage2c-readonly-observation-root-boundary`
Confirmation date: 2026-07-26 (Asia/Tokyo)
Requested model: GPT-5.6 Sol mid
Actual model: not exposed by the Codex App task metadata; not inferred
Execution environment: Codex App / Windows PowerShell

## 1. Executive Decision

**Gate: `NO_GO_NATIVE_PRIMITIVE_REVIEW_REQUIRED`**

The repository can define a safe boundary and a future validator contract, but the required Stage 2-D root validator cannot be approved as Node-standard-library-only on the evidence reviewed here.

Node's documented APIs are sufficient for:

- fail-closed lexical classification of a restricted Windows drive-absolute candidate;
- bounded string and resource checks;
- ordinary `lstat`, `stat`, `realpath`, read-only open, directory enumeration, and file-handle statistics;
- post-read size/time/digest consistency checks as residual-risk detection.

They are not sufficient, as a documented Windows guarantee, for all of the required boundary properties:

- inspecting the Windows reparse tag and distinguishing junctions, mount points, symbolic links, and unknown reparse objects through a stable standard Node API;
- requesting Windows handle-open semantics equivalent to `FILE_FLAG_OPEN_REPARSE_POINT`, explicit `FILE_SHARE_*`, or a handle-relative no-follow traversal policy;
- retrieving and comparing the Windows volume serial plus file identity from an opened handle as `FILE_ID_INFO`;
- binding every descendant open to a previously validated directory handle so a path replacement cannot redirect the read;
- proving that a path-based `open` uses the same object that was classified by an earlier `lstat`/`realpath` call.

The correct next action is a separately reviewed native-primitive decision. This audit does **not** add a native addon, Rust/C++ helper, PowerShell bridge, dependency, filesystem adapter, IPC method, or observation scan. Static Containment remains in force. This is a safety gate, not a failure of the audit.

## 2. Scope and Non-Scope

### 2.1 In scope

This audit answers one question:

> Can an untrusted path string be promoted by Main into a bounded, read-only observation root without giving Renderer or PalGuard an operation capability?

It covers:

- the current path-related contract;
- Windows path-form and namespace classification;
- filesystem object, link, reparse, hard-link, network, and removable-media risks;
- lexical versus filesystem validation;
- root membership and object identity;
- validation, enumeration, resource, diagnostic, privacy, and race contracts;
- Node/Electron feasibility;
- the native-primitive New System Gate;
- a future synthetic Windows test matrix;
- the smallest conditional Stage 2-D scope.

### 2.2 Explicitly out of scope

No implementation or access is authorized by this document. In particular, this Stage does not:

- add TypeScript types or validators;
- add a filesystem adapter or run a real scan;
- access a Palworld installation, Steam library, Workshop directory, dedicated-server directory, `Mods`, `Paks`, `Saved`, save data, user configuration, Registry, or user MOD files;
- perform Steam discovery, process detection, IPC publication, preload work, Renderer work, metadata parsing, duplicate-key parsing, PAK/IoStore parsing, hashing, archive extraction, deployment, mutation, backup, rollback, or external process execution;
- create synthetic symlink, junction, mount-point, reparse-point, hard-link, removable-drive, or network fixtures;
- modify existing architecture, source, test, package, lockfile, toolchain, README, state, or containment documents.

The only intended file change in this Stage is this audit document.

## 3. Current Repository Facts

Fact labels used in this document are:

`REPOSITORY_CONFIRMED`, `OFFICIAL_DOCUMENTED`, `EXPERIMENTALLY_OBSERVED`, `INFERRED`, `PROPOSED`, `UNKNOWN`, and `CONTRADICTORY`.

### 3.1 Start gate

| Check | Result | Classification |
| --- | --- | --- |
| branch before audit branch creation | `main` | `REPOSITORY_CONFIRMED` |
| working tree before branch creation | clean | `REPOSITORY_CONFIRMED` |
| `HEAD` | `8ca037cfadef09f2b038aed616455768b840ef7e` | `REPOSITORY_CONFIRMED` |
| `origin/main` after `git fetch origin --prune` | `8ca037cfadef09f2b038aed616455768b840ef7e` | `REPOSITORY_CONFIRMED` |
| diff from base before branch creation | none | `REPOSITORY_CONFIRMED` |
| pre-existing stash | `stash@{0}: On main: pre-containment local changes` | preserved and not read/applied/dropped/cleared |
| audit branch | `audit/stage2c-readonly-observation-root-boundary` | `REPOSITORY_CONFIRMED` |

No reset, rebase, stash operation, forced update, untracked-file deletion, or existing-change discard was performed.

### 3.2 Stage 2-B contract facts

`src/application/detectionContext.ts` defines:

- `UserSuppliedPathCandidate` as `{ displayValue: string; source: 'user-approved-root' }`;
- `DetectionRequest.approvedRoot` as that candidate;
- `DetectionContext.approvedRootId` as a string identifier.

There is no `ValidatedObservationRoot`, opaque root handle, filesystem identity, final-path evidence, or root validator in the current source. The name `approvedRootId` in the application/shared result is not evidence that a path has been approved by Main.

The Stage 2-A architecture explicitly says that a path candidate is not authority and that future validation must address drive casing, traversal, UNC paths, symlinks, junctions, reparse points, reserved names, alternate data streams, hardlinks, and race changes. It also forbids exposing arbitrary path capability through the Shared DTO. Stage 2-B implements pure domain contracts, bounded validators, mappers, diagnostics, and synthetic fixtures only.

The current diagnostic registry contains `PATH_CONTEXT_UNVALIDATED`, `OBSERVATION_LIMIT_EXCEEDED`, and `CONTRADICTORY_EVIDENCE`, but no path-form, root-membership, reparse, volume, identity, access, or race-specific codes. This audit proposes additions but does not add them to source.

### 3.3 Current Electron boundary

`src/main/index.ts` currently:

- imports Electron and `node:path`/`node:url` only for the local Renderer URL;
- creates a `BrowserWindow` with `nodeIntegration: false`, `contextIsolation: true`, `sandbox: true`, `webSecurity: true`, and `webviewTag: false`;
- denies new windows, disallowed navigation, webview attachment, and permission requests;
- registers no application IPC and imports no filesystem module.

`src/preload/index.ts` and `src/preload/index.d.ts` are `export {}`. `src/renderer/src/App.tsx` renders only `EmergencyContainment`. The containment test asserts the absence of legacy IPC, path-bearing UI, filesystem imports, and mutation channels. These facts keep the current build under Static Containment; they do not prove that a future arbitrary-root boundary exists.

### 3.4 Toolchain and runtime facts

| Item | Observed value | Classification |
| --- | --- | --- |
| package dependency declaration | `electron: ^39.2.6` | `REPOSITORY_CONFIRMED` |
| installed Electron package | `39.6.0` | `REPOSITORY_CONFIRMED` |
| installed shell Node runtime | `v24.13.1` | `EXPERIMENTALLY_OBSERVED` |
| installed npm | `11.8.0` | `EXPERIMENTALLY_OBSERVED` |
| installed TypeScript | package declaration `^5.9.3` | `REPOSITORY_CONFIRMED` |
| Node type package | package declaration `^22.19.1`; Electron package depends on `@types/node ^22.7.7` | `REPOSITORY_CONFIRMED` |
| Electron embedded Node runtime | not independently printed from an Electron Main process | `UNKNOWN` |
| synchronous Main filesystem scanning | absent from current Main source | `REPOSITORY_CONFIRMED` |
| real Palworld environment access during this audit | none | `REPOSITORY_CONFIRMED` |

The shell's Node version is not silently treated as Electron's embedded Node version. The exact Node API claims below are checked against the official Node `v24.13.1` documentation where available, while Electron package/runtime differences remain an explicit unknown.

### 3.5 Existing bounded limits

Stage 2-B already bounds response-level values, including `MAX_PACKAGES = 64`, `MAX_DIAGNOSTICS = 128`, `MAX_EVIDENCE_RECORDS = 256`, `MAX_JSON_DEPTH = 16`, and `MAX_RESPONSE_BYTES = 65536`. Those are contract/DTO limits, not filesystem traversal limits. They must not be mistaken for a safe bound on directory count, entry count, bytes read, path depth, or open handles.

## 4. Source Register

Confirmation date for all sources in this register: 2026-07-26.

### 4.1 Repository sources

| Source | Use | Classification |
| --- | --- | --- |
| `AGENTS.md` | Static Containment, trust, path, Main/Preload/Renderer, validation, and scope rules | `REPOSITORY_CONFIRMED` |
| `docs/architecture/READ_ONLY_DOMAIN_MODEL_AND_SHARED_CONTRACT.md` | Stage 2-A path contract, port, DTO, authority, diagnostics, open questions | `REPOSITORY_CONFIRMED` |
| `docs/architecture/READ_ONLY_DOMAIN_SYNTHETIC_FIXTURES.md` | Stage 2-B synthetic-only boundary and fixture policy | `REPOSITORY_CONFIRMED` |
| `docs/audits/PALWORLD_1_0_OFFICIAL_MOD_SPEC_AUDIT.md` | Palworld-specific official, unknown, inferred, and contradictory claims | `REPOSITORY_CONFIRMED` |
| `docs/audits/PALWORLD_1_0_OFFICIAL_MOD_SPEC_SOL_REVIEW.md` | Review of evidence separation and unknowns | `REPOSITORY_CONFIRMED` |
| `docs/audits/CURRENT_STATE_AUDIT.md` | Historical unsafe raw-path reachability; current source remains authoritative | `REPOSITORY_CONFIRMED` |
| `docs/audits/EMERGENCY_CONTAINMENT_DECISION.md` and review | Current containment rationale and future boundary requirements | `REPOSITORY_CONFIRMED` |
| `docs/EMERGENCY_SAFETY_NOTICE.md` | User-facing no-access/no-mutation state | `REPOSITORY_CONFIRMED` |
| `src/application/detectionContext.ts` | Current untrusted candidate contract | `REPOSITORY_CONFIRMED` |
| `src/application/readOnlyDetectionPort.ts`, `src/application/index.ts` | Read-only port and result boundary | `REPOSITORY_CONFIRMED` |
| `src/shared/target.ts`, `diagnostics.ts`, `snapshot.ts`, `dto.ts`, `dtoValidators.ts`, `validation.ts`, `contractConstants.ts` | Shared contract, diagnostics, DTO, and existing bounds | `REPOSITORY_CONFIRMED` |
| `src/main/index.ts`, `src/preload/*`, Renderer containment files | Current Main/Preload/Renderer boundary | `REPOSITORY_CONFIRMED` |
| `tests/contracts/**`, `tests/fixtures/synthetic/**`, `tests/containment/static-containment.test.mjs` | Regression and synthetic contract evidence | `REPOSITORY_CONFIRMED` |

### 4.2 Microsoft sources

| Source | Relevant fact | Classification |
| --- | --- | --- |
| [Naming Files, Paths, and Namespaces](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file) | drive-relative paths, UNC and namespace prefixes, reserved names, NUL/reserved characters, trailing dot/space, case and 8.3 alias caveats | `OFFICIAL_DOCUMENTED` |
| [Reparse Points](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-points) | reparse tags are application/filter-defined; reparse points can implement links and mounted folders; unknown tags must not be treated as ordinary directories | `OFFICIAL_DOCUMENTED` |
| [Symbolic Links](https://learn.microsoft.com/en-us/windows/win32/fileio/symbolic-links) | symbolic links are filesystem objects transparent to ordinary path operations | `OFFICIAL_DOCUMENTED` |
| [Hard Links and Junctions](https://learn.microsoft.com/en-us/windows/win32/fileio/hard-links-and-junctions) | hard links share one file object on one volume; junctions reference separate directories and are reparse points | `OFFICIAL_DOCUMENTED` |
| [File Attribute Constants](https://learn.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants) | `FILE_ATTRIBUTE_REPARSE_POINT` indicates an associated reparse point or symbolic link | `OFFICIAL_DOCUMENTED` |
| [CreateFile](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea) | access/share modes and their interaction; `FILE_SHARE_DELETE` also affects rename/delete compatibility | `OFFICIAL_DOCUMENTED` |
| [GetFinalPathNameByHandle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlea) | final path is resolved from an open file/directory handle; normalized SMB path can fail; output commonly uses `\\?\` | `OFFICIAL_DOCUMENTED` |
| [FILE_ID_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info) | volume serial plus 128-bit file ID can identify an open file on one computer | `OFFICIAL_DOCUMENTED` |
| [BY_HANDLE_FILE_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information) | handle identity comparison is filesystem-specific; IDs can be reused or change over time in some filesystems | `OFFICIAL_DOCUMENTED` |
| [File Streams](https://learn.microsoft.com/en-us/windows/win32/fileio/file-streams) | colon syntax can address an alternate data stream | `OFFICIAL_DOCUMENTED` |

### 4.3 Node and Electron sources

| Source | Relevant fact | Classification |
| --- | --- | --- |
| [Node.js v24.13.1 `fs`](https://nodejs.org/download/release/v24.13.1/docs/api/fs.html) | `lstat`, `stat`, `realpath`, `open`, `FileHandle.stat`, `opendir`, `Dirent`, `Stats`, flags and access-race guidance | `OFFICIAL_DOCUMENTED` |
| [Node.js `path`](https://nodejs.org/api/path.html) | `path.win32`, absolute/relative semantics, per-drive working directories, normalization is string processing | `OFFICIAL_DOCUMENTED` |
| [Electron WebPreferences](https://www.electronjs.org/docs/latest/api/structures/web-preferences) | explicit security settings and preload privilege boundary | `OFFICIAL_DOCUMENTED` |
| [Electron Security Tutorial](https://www.electronjs.org/docs/latest/tutorial/security) | restrict navigation and expose narrow APIs rather than generic Renderer privileges | `OFFICIAL_DOCUMENTED` |

Node and Electron documentation describe available APIs. They do not, by themselves, prove that a path-based JavaScript sequence is race-free or that a generic `fs.Stats` value has the semantics of every Win32 file-information class.

## 5. Trust Boundary

The intended boundary is:

```text
Renderer / caller string
    -> UserSuppliedPathCandidate
    -> Main lexical validator
    -> Main filesystem inspection
    -> Main root policy and identity validation
    -> opaque ValidatedObservationRoot
    -> bounded read-only observation
    -> classified domain result
    -> bounded DTO without absolute-path capability
```

### 5.1 Responsibility matrix

| Boundary | Owns | Must not do |
| --- | --- | --- |
| Renderer/caller | select/display a string; request a named operation after a later approved IPC Stage | validate a path, expand environment text, resolve links, choose a root, calculate authority, send arbitrary path operations |
| Main lexical layer | reject non-approved forms before filesystem access; classify syntax without claiming existence | use `normalize`, `resolve`, or prefix checks as filesystem proof |
| Main filesystem layer | open/inspect the root, observe object type/reparse/identity/final path, enforce bounds, close handles | expose handles/absolute paths to Renderer; mutate anything; treat a path string as authority |
| Main root policy | compare validated root/descendant evidence, reject unknown or unstable states, issue an opaque ID | grant delete, rename, write, deployment, or ownership authority |
| Domain/Application | consume a validated observation context and classify bounded observations | import Electron/React/filesystem or reclassify a string candidate |
| Shared DTO | carry bounded facts, IDs, display references, diagnostics, and evidence | carry absolute path capability, handles, raw bytes, operations, user secrets, or executable targets |
| Renderer View Model | format known facts and message keys | recompute root membership, ownership, identity, safety, or operation decisions |

### 5.2 Non-authority invariants

- `UserSuppliedPathCandidate` is untrusted input, even when the user selected it in a dialog.
- `ValidatedObservationRoot` is Main-internal and read-only; it is not a management object.
- A canonical/final path is observation evidence, not ownership proof.
- A root ID is opaque and non-redeemable by Renderer.
- `ObservedPath` is a bounded, root-membership-checked observation reference, not a path capability.
- `DisplayPath` is a redacted presentation value only.
- Package identity is composite and never a path or `PackageName` alone.
- `PalGuardOperationAuthority` remains `'none'`.

## 6. Threat Model

### 6.1 Attacker-controlled inputs and state

Treat all of the following as attacker-controlled or concurrently mutable: user-supplied root text, copied paths, environment-expanded text, relative locators, filenames, directory names, package names, external metadata, the complete filesystem tree, symlinks, junctions, mount points, unknown reparse points, hard links, alternate data streams, network shares, removable drives, case variants, 8.3 aliases, Unicode names, trailing dot/space names, reserved device names, locked files, inaccessible directories, oversized/deep trees, and processes that replace entries during validation or read.

### 6.2 Security objectives

The future boundary must fail closed against:

1. reading outside the explicitly approved root;
2. reading save data, credentials, system files, or a network/device namespace by path confusion;
3. escaping through a symlink, junction, mount point, or other reparse point;
4. confusing a path, link, hard-linked file, volume, or replacement object with the validated object;
5. unbounded recursion, entries, bytes, depth, open handles, or slow/inaccessible I/O;
6. treating a partial or unstable tree as complete and trustworthy;
7. leaking full paths, usernames, server/share names, private names, or content through diagnostics.

### 6.3 Non-goals

The boundary does not prove that a file is a PalGuard-owned MOD, that a package is safe to delete, that a path is a Steam path, or that a package is conflict-free. Detection and observation do not create management authority.

## 7. Windows Path Form Matrix

Default policy below is intentionally narrower than Windows accepts. `candidate` means syntactically eligible for later filesystem validation; it does not mean accepted.

| Form | Example shape | Lexical classification | Policy / reason | Evidence |
| --- | --- | --- | --- | --- |
| drive absolute | `C:\Root\Mods` | candidate | only initial form proposed for Stage 2-D | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| drive relative | `C:Root\Mods` | reject | per-drive current directory is ambient state | `OFFICIAL_DOCUMENTED` |
| current-drive rooted | `\Root\Mods` | reject | drive is ambient/implicit | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| relative | `Root\Mods` | reject | current process directory is ambient | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| parent traversal | `C:\Root\..\Secret` | reject before observation | do not normalize away attacker syntax; require no `.`/`..` components | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| mixed separator | `C:\Root/Mods` | reject in first implementation | Windows accepts both separators, but one canonical input grammar reduces ambiguity; policy can be revisited | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| UNC | `\\server\share\mods` | reject | network roots have different identity, availability, privacy, and normalization guarantees | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| extended drive | `\\?\C:\Root\Mods` | reject at candidate boundary | extended namespace disables normal parsing and may allow dot segments; no need to accept it initially | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| extended UNC | `\\?\UNC\server\share\mods` | reject | network plus extended namespace | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| device namespace | `\\.\...` | reject | can address devices, volumes, and non-file objects | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| NT namespace | `\??\...` or `\Device\...` | reject | outside approved Win32 file namespace | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| ADS | `file:stream` | reject | colon can address an alternate data stream on NTFS | `OFFICIAL_DOCUMENTED` |
| reserved device | `CON`, `NUL`, `COM1`, `LPT1` | reject | reserved names can resolve as devices even with extensions | `OFFICIAL_DOCUMENTED` |
| trailing dot/space | `Mods.`, `Mods ` | reject | shell/filesystem name equivalence and display ambiguity | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| empty/whitespace | `''`, `'   '` | reject | no object and unsafe defaulting | `PROPOSED` |
| NUL/control | embedded `\0` or control chars | reject | invalid or special input; do not pass to filesystem | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| URL | `file:///C:/Root` | reject | URL is not a path candidate; no implicit URL conversion | `PROPOSED` |
| shell/environment syntax | `%APPDATA%`, `~`, `$env:TEMP` | reject as text | no implicit expansion or shell interpretation | `PROPOSED` |
| path with 8.3 alias | `C:\PROGRA~1\...` | reject in first implementation unless observed as the final opened path | aliases may be absent, configurable, or ambiguous | `OFFICIAL_DOCUMENTED`, `PROPOSED` |
| Unicode/case variant | `c:\root\MODS` | candidate then compare filesystem evidence | drive letters are case-insensitive; filesystem case behavior must be observed, not guessed | `OFFICIAL_DOCUMENTED`, `PROPOSED` |

The first implementation should accept only a bounded, syntactically valid, single-drive absolute form and must reject the entire candidate if any component violates the policy. A later decision may widen the form set only with new tests and evidence.

## 8. Filesystem Object and Link Matrix

The policy is to reject or stop on any object that is not a known regular directory. An unknown reparse tag is never an ordinary directory.

| Object | Root accepted | Descendant accepted | Detection available in Node | Race resistance | Fail-closed diagnostic |
| --- | --- | --- | --- | --- | --- |
| regular directory | only after opened-handle type, final path, identity, volume, and policy checks | yes only after per-entry validation | `stat`/`lstat`/`Dirent.isDirectory`; handle identity/reparse details incomplete | path APIs: low; handle-bound: better | none |
| regular file | no | observation subject only, not a directory | `stat`/`Dirent.isFile` | read can race unless opened then inspected | `PATH_OBJECT_NOT_DIRECTORY` if root; otherwise file policy |
| symbolic link | no | no | `lstat`/`Dirent.isSymbolicLink` covers symbolic link itself | replacement remains possible | `PATH_SYMLINK_REJECTED` |
| junction | no | no | Node docs do not promise a junction/reparse-tag distinction | low without native handle inspection | `PATH_JUNCTION_REJECTED` or `PATH_REPARSE_POINT_REJECTED` |
| mount point | no | no | not distinguished by documented Node API | low | `PATH_REPARSE_POINT_REJECTED` |
| other reparse point | no | no | `Stats`/`Dirent` do not expose the tag | low | `PATH_REPARSE_TAG_UNKNOWN` |
| hard-linked file | not a root type; do not infer ownership | read only if file identity policy is satisfied; hardlink ownership remains unknown | `Stats.nlink` is observable, but not a complete link graph | path identity can be replaced | `PATH_HARDLINK_IDENTITY_UNKNOWN` or `OWNERSHIP_UNKNOWN` |
| network filesystem object | no in first policy | no in first policy | Node can access paths; network semantics vary | normalized final paths can fail; reconnect/replacement possible | `PATH_NETWORK_ROOT_UNSUPPORTED` |
| unknown filesystem object | no | no | no safe default | unknown | `PATH_FILESYSTEM_OBJECT_UNKNOWN` |
| inaccessible object | no | no | operation returns an error | no observation proof | `PATH_ACCESS_DENIED` |
| object changed during validation | no | no | repeated stat/open checks may detect some changes | residual race remains | `PATH_CHANGED_DURING_OBSERVATION` |

`lstat` is useful for a symbolic-link check because it reports the link itself, but that is not proof that it reports every Windows reparse kind. The proposed policy is therefore fail-closed on the reparse attribute/tag, not “accept if `isSymbolicLink()` is false.”

## 9. Validation Pipeline

The following is a design, not an implementation. Every transition is Main-only.

| Stage | Input | Output | Failure/block | Evidence retained | Bounds/race note | Renderer-visible data |
| --- | --- | --- | --- | --- | --- | --- |
| Receive Candidate | untrusted request and string | bounded candidate record | malformed request; `PATH_CONTEXT_UNVALIDATED` | request ID, target, redacted display token | reject non-string/oversized before path APIs | no absolute path |
| Lexical Validation | candidate string | restricted drive-absolute syntax | `PATH_FORM_UNSUPPORTED`, `PATH_INVALID_NAME`, `PATH_ALTERNATE_STREAM_REJECTED`, `PATH_DEVICE_NAMESPACE_REJECTED` | form enum, length, component count | no expansion; no filesystem access | message key only |
| Path Form Classification | lexical record | canonical input grammar | unsupported UNC/extended/device/relative/ADS | bounded form facts | `path.win32` is string-only | bounded display label |
| Absolute-form Restriction | classified candidate | eligible drive-absolute candidate | outside policy; `PATH_FORM_UNSUPPORTED` | drive letter class, component count | reject `.`/`..`, trailing dot/space, reserved names | no path |
| Open / Inspect Root | eligible candidate | read-only root handle candidate | missing, access denied, not directory | normalized error class | open directly; do not `access` then open | error key |
| Filesystem Object Validation | open root | known directory object record | file, device, link, unknown object | directory bit, read-only handle state | inspect opened object, not only prior path stat | no identity details |
| Reparse / Link Validation | opened root | non-reparse policy result | any reparse or unknown tag | attribute/tag if available | Node-only gap is a gate blocker | redacted diagnostic |
| Canonical / Final Path Observation | root handle | final path evidence | resolution failure, network ambiguity | redacted final path internally, namespace class | final path is evidence, not race proof | bounded root reference |
| Volume / Object Identity Observation | root handle | volume/object identity | unavailable or inconsistent | opaque identity digest/record | identity is handle-derived where possible | opaque root ID only |
| Root Policy Validation | all root evidence | policy-approved root candidate | root policy mismatch, volume/network rejection | policy version, evidence IDs | compare components, not string prefix | status/message key |
| Create Opaque Root ID | validated internal record | `ValidatedObservationRoot` | any incomplete evidence | random opaque ID mapped Main-side | ID must not encode path | opaque ID only |
| Return | Main-internal root | bounded result/context | no normal result on fatal ambiguity | diagnostics and evidence references | no operation authority | DTO-safe summary |

The validator must not be a type assertion. A structurally matching object constructed by Renderer or application code is not a `ValidatedObservationRoot`.

## 10. Type and Contract Proposal

These examples are documentation-only and must not be added to `src/` in Stage 2-C.

```ts
type UserSuppliedPathCandidate = {
  readonly displayValue: string
  readonly source: 'user-approved-root'
}

type DisplayPath = {
  readonly kind: 'redacted'
  readonly value: string
}

type RelativeObservationLocator = {
  readonly segments: readonly string[]
  // Contract invariant: no empty, '.', '..', separator, ADS, or device segment.
}

type FilesystemObjectIdentity = {
  readonly volumeKey: string
  readonly objectKey: string
  readonly kind: 'handle-observed'
}

type ValidationEvidence = {
  readonly policyVersion: string
  readonly inputForm: 'drive-absolute'
  readonly finalPathObserved: boolean
  readonly filesystemObject: 'regular-directory'
  readonly reparse: 'absent'
  readonly identity: FilesystemObjectIdentity
}

type ObservationRootId = string & { readonly __brand: 'ObservationRootId' }

type ValidatedObservationRoot = {
  readonly id: ObservationRootId
  readonly identity: FilesystemObjectIdentity
  readonly evidence: ValidationEvidence
  // canonical/final path and live handles remain Main-internal.
}

type ObservedPath = {
  readonly rootId: ObservationRootId
  readonly locator: RelativeObservationLocator
  readonly identity: FilesystemObjectIdentity
  readonly display: DisplayPath
}

type OperationAuthority = 'none'
```

The Main-only object may retain a live directory handle or an equivalent native boundary token internally, but neither is serializable or accepted as a mutation target. The Shared DTO may contain `ObservationRootId`, an opaque observation ID, bounded relative evidence, a redacted `DisplayPath`, and diagnostic/evidence IDs. It must not contain an absolute path, a native handle, a raw locator supplied by Renderer, or a command field.

Required follow-up contract correction: `DetectionContext.approvedRootId` and `DetectionContextSummary.approvedRootId` currently use an unconstrained `string`. They should be revisited in a later contract Stage so the type/name distinguishes an unvalidated request from a Main-issued opaque root ID. This audit records the correction only; it does not modify existing contracts.

## 11. Root Membership Model

String prefix comparison is prohibited. `C:\Mods` is not the parent of `C:\ModsBackup`, and equal-looking paths do not prove equal objects.

| Model | What it proves | Useful for | Not sufficient for |
| --- | --- | --- | --- |
| lexical descendant | component relationship in the input grammar | rejecting `..`, separators, ADS, and malformed locators | symlink/junction/reparse escape, case/alias equivalence, existence, identity |
| canonical-path descendant | relationship after resolving path names | detecting some link escapes and namespace differences | replacement after resolution; network normalization failure; object identity |
| same-volume object | two objects report one volume identity | rejecting cross-volume roots and comparing identities | parent/child relationship; hardlink ownership; races before open |
| handle-relative descendant | child opened relative to a validated directory handle under a safe no-follow policy | minimizing name-resolution race and root escape | unsupported filesystem providers; complete reparse safety without tag/handle evidence |
| validated object identity | opened handles match expected volume/object identity | replacement detection and same-object checks | authority/ownership; identity reuse over long periods; mutation safety |

### Proposed membership rule

1. Accept only the restricted lexical form.
2. Open and inspect the root with a read-only native-compatible policy.
3. Require a known regular directory, absent disallowed reparse state, known volume, and stable object identity.
4. For each descendant, construct a relative locator from directory entries, never from an arbitrary absolute path.
5. Open/inspect the child using a handle-relative no-follow strategy, or reject the observation if that strategy is unavailable.
6. Compare final path/volume/object evidence as additional checks, not as the sole guard.
7. Revalidate before returning a result; classify instability as blocked/partial, never as a clean result.

Node-only `path.relative`/`path.resolve` can implement the lexical portion but cannot establish all five levels above.

## 12. TOCTOU and Race Model

Read-only does not eliminate race risk. It only removes PalGuard's intentional writes. A concurrent actor can still change the object being read, and the file system may update access metadata as an implementation detail.

| Race | Possible consequence | Required response |
| --- | --- | --- |
| root replaced by junction after validation | read escapes to another tree | hold/inspect a root handle; use no-follow handle-relative opens; otherwise reject/mark unsupported |
| root replaced by another directory | root ID names the wrong tree | compare opened-handle identity and final evidence at use time; abort on change |
| child directory replaced by link after enumeration | descendant read escapes | enumerate from an open directory and open child without following disallowed reparse; abort if primitive unavailable |
| file replaced after `stat` | different bytes read | open first, inspect the open handle, read bounded bytes, verify handle identity/size before and after |
| file grows after size check | memory/CPU exhaustion or partial parse | cap bytes while reading and treat size/EOF mismatch as unstable/limit exceeded |
| entry removed after enumeration | false missing or partial result | classify entry-level disappearance; do not infer absence or clean state |
| file type changes | parser receives unexpected object | inspect opened handle and stop on type mismatch |
| volume disconnected/reconnected | path points to a different volume/object | compare volume identity; stop with `PATH_VOLUME_CHANGED` |
| removable drive swapped | same drive letter, new tree | require volume/object evidence; reject replacement |
| network share reconnects | final path/identity unavailable or changed | reject network roots in first policy; never downgrade unknown to safe |
| Steam/update process changes tree | unstable package snapshot | detect repeated identity/size/timestamp mismatch; return partial/fatal diagnostic |
| access time or metadata changes on open | filesystem side effect despite no write API | classify actual Windows behavior as `UNKNOWN` until synthetic measurement; do not promise zero metadata side effects |

The safe sequence is:

```text
validate-before-open
  -> open read-only
  -> inspect-open-handle
  -> bounded read/enumerate
  -> verify-after-read
  -> close handle
```

`realpath` is an observation point, not a lock. Node's own documentation warns that checking access before opening introduces a race; the same principle applies to `exists`, `stat`, and `realpath` followed by a separate path-based use.

## 13. Read-only Enumeration Model

### 13.1 First implementation policy

Stage 2-D must not recurse. It should validate the root only. A later observation Stage may enumerate with:

- asynchronous `fs/promises` or an approved worker/utility boundary;
- no synchronous recursive calls on the Main event loop;
- an explicit cancellation signal checked between entries and during reads;
- deterministic ordering only if the domain contract needs reproducible evidence; otherwise retain an explicit `ordering: unknown` fact;
- no automatic continuation after an unsupported object, identity mismatch, or root instability.

### 13.2 Result classes

| Condition | Result |
| --- | --- |
| all bounded observations completed and stable | `complete` |
| some entries were safely observed but others were inaccessible/changed/unsupported | `partial` with diagnostics |
| root validation failed or no trustworthy subject exists | `fatal`; packages remain empty |
| cancellation before safe completion | `partial` or dedicated cancelled result in a later contract; never clean `complete` |
| limit exceeded | `fatal` for root/request limits or `partial` for subject-level limits, with `OBSERVATION_LIMIT_EXCEEDED` |

“Not found” is not “empty success” when the tree was not stably and completely observed.

### 13.3 Read-only operation restrictions

The future adapter must not call or indirectly cause `create`, `truncate`, `append`, `rename`, `delete`, `chmod`, `chown`, intentional timestamp updates, lock-file creation, temporary-file creation, metadata sidecar creation, archive extraction, shell execution, or external process invocation. It must use existing-file read-only opens and close every handle in `finally`/equivalent cleanup.

Whether opening or reading updates access time on a given Windows filesystem/configuration is not established by this repository or this audit and remains `UNKNOWN`. No future contract may promise “zero filesystem metadata changes” without an independent synthetic measurement.

## 14. Limits and Resource Bounds

The following are proposed Stage 2-D/observation limits. Exact values require a later implementation decision and must be smaller than any host/resource exhaustion threshold.

| Limit | Proposed invariant | On breach |
| --- | --- | --- |
| candidate UTF-16/code-unit length | bounded before parsing; reject NUL/control/unsupported namespace | fatal request diagnostic |
| path component count | finite and bounded | reject candidate |
| path depth | finite and bounded during enumeration | partial/fatal by scope |
| max directory depth | hard cap; no unbounded recursion | stop with limit diagnostic |
| max directory count | hard cap | stop with limit diagnostic |
| max entry count | hard cap across root | stop with limit diagnostic |
| max file count | hard cap | stop with limit diagnostic |
| max single-file bytes | check before allocating; stream/cap reads | skip/stop with limit diagnostic |
| max aggregate bytes | hard cap across observation | partial/fatal with limit diagnostic |
| max open directory/file handles | bounded concurrency and explicit close | stop with limit diagnostic |
| per-operation timeout | cancellation/timeout is observable | partial/fatal, never hang |
| max diagnostics | reuse `MAX_DIAGNOSTICS` and preserve truncation marker | fatal/partial according to result scope |
| max response bytes | reuse `MAX_RESPONSE_BYTES` | reject DTO, no silent truncation |
| maximum technical-detail size | reuse `MAX_TECHNICAL_DETAIL_LENGTH` | redact/truncate with marker |

The existing Stage 2-B `maxInputBytes`, `maxJsonDepth`, `maxPackages`, and `maxDiagnostics` do not substitute for filesystem-specific limits. File size must be bounded before parsing and aggregate bytes must be accounted for while reading, not inferred from a prior stat.

## 15. Diagnostic and Failure Model

### 15.1 Reuse assessment

| Existing code | Reuse decision |
| --- | --- |
| `PATH_CONTEXT_UNVALIDATED` | reuse when a candidate has not passed Main validation; blocks observation classification |
| `OBSERVATION_LIMIT_EXCEEDED` | reuse for byte/count/depth/timeout/cancellation limits; blocks or makes result partial |
| `CONTRADICTORY_EVIDENCE` | reuse only when independent evidence actually conflicts; do not use as a generic filesystem error |
| `PROCESS_*`, `PACKAGE_STATE_UNSTABLE` | do not use for root path errors; their current scopes/semantics are different |

### 15.2 Proposed candidate codes

These are proposal-only; no source code is changed in this Stage.

| Code | Trigger | Severity/effect | User message key | Technical detail policy |
| --- | --- | --- | --- | --- |
| `PATH_FORM_UNSUPPORTED` | relative, UNC, extended, mixed, URL, or other rejected form | error / blocks detection | `diagnostic.pathFormUnsupported` | form enum only; no raw path |
| `PATH_INVALID_NAME` | NUL/control, reserved component, trailing dot/space, invalid separator | error / blocks detection | `diagnostic.pathInvalidName` | component index and category only |
| `PATH_OUTSIDE_APPROVED_ROOT` | descendant fails membership policy | error / blocks classification | `diagnostic.pathOutsideApprovedRoot` | root/locator IDs only |
| `PATH_OBJECT_NOT_DIRECTORY` | candidate/root is a file or other non-directory | error / blocks detection | `diagnostic.pathObjectNotDirectory` | object kind only |
| `PATH_MISSING` | root/entry absent at required stage | error or partial / blocks affected subject | `diagnostic.pathMissing` | no absolute path |
| `PATH_ACCESS_DENIED` | open/stat/read denied | error or partial | `diagnostic.pathAccessDenied` | OS error class, not username/path |
| `PATH_REPARSE_POINT_REJECTED` | known disallowed reparse object | error / blocks detection | `diagnostic.pathReparsePointRejected` | tag class if safe; no target |
| `PATH_REPARSE_TAG_UNKNOWN` | reparse bit present but tag unavailable/unknown | fatal / blocks detection | `diagnostic.pathReparseTagUnknown` | numeric tag only if non-sensitive |
| `PATH_SYMLINK_REJECTED` | symbolic link encountered | error / blocks affected subject | `diagnostic.pathSymlinkRejected` | no link target |
| `PATH_JUNCTION_REJECTED` | junction encountered | error / blocks affected subject | `diagnostic.pathJunctionRejected` | no target |
| `PATH_FILESYSTEM_OBJECT_UNKNOWN` | object type/attributes cannot be classified | fatal / blocks detection | `diagnostic.pathFilesystemObjectUnknown` | bounded object class |
| `PATH_FILESYSTEM_IDENTITY_UNKNOWN` | volume/object identity unavailable | fatal / blocks detection | `diagnostic.pathFilesystemIdentityUnknown` | no raw handle/path |
| `PATH_VOLUME_CHANGED` | volume identity differs during observation | fatal / blocks detection | `diagnostic.pathVolumeChanged` | opaque volume classes only |
| `PATH_CHANGED_DURING_OBSERVATION` | replacement, size, type, or final-path mismatch | error/fatal or partial | `diagnostic.pathChangedDuringObservation` | stage and mismatch class |
| `PATH_HARDLINK_IDENTITY_UNKNOWN` | hardlink count/identity cannot support policy | warning/error / blocks ownership-dependent classification | `diagnostic.pathHardlinkIdentityUnknown` | `nlink` class only |
| `PATH_NETWORK_ROOT_UNSUPPORTED` | UNC/network root or network final path | error / blocks detection | `diagnostic.pathNetworkRootUnsupported` | no server/share name |
| `PATH_DEVICE_NAMESPACE_REJECTED` | `\\.\`, `\??\`, `\Device\`, `GLOBALROOT`, or device name | fatal / blocks detection | `diagnostic.pathDeviceNamespaceRejected` | namespace class only |
| `PATH_ALTERNATE_STREAM_REJECTED` | ADS syntax or colon stream | error / blocks affected subject | `diagnostic.pathAlternateStreamRejected` | no stream name |

### 15.3 Privacy and redaction

Diagnostics, logs, DTOs, and user messages must not expose Windows usernames, home directories, drive layouts, server/share names, private directory names, credentials, tokens, environment values, file contents, or full absolute paths. Use a bounded `DisplayPath` such as `C:\…\<redacted>` only when necessary, or a root ID plus relative locator category. Technical details are bounded and structured; they are not formatted raw exceptions containing a full path.

## 16. Node / Electron API Feasibility

### 16.1 Node primitives that are usable but insufficient

| Node API | Documented capability | Boundary limit |
| --- | --- | --- |
| `path.win32` | deterministic Windows string operations; `isAbsolute`, `normalize`, `relative`, `resolve` | string-only; `isAbsolute` is not traversal mitigation; drive-relative behavior is ambient; no filesystem identity |
| `fs.lstat` | returns `Stats` for the symbolic link itself | does not document a complete Windows reparse-tag/junction/mount classification |
| `fs.stat` | returns target object `Stats` | follows links and is path-based; not a handle binding |
| `fs.realpath` | resolves actual location | observation only; not a lock; can race before later path use; network normalized path can fail |
| `fs.open(path, 'r')` | opens an existing path for read with a `FileHandle` | no documented Windows share-mode, reparse-tag, or handle-relative no-follow contract in the Node API |
| `FileHandle.stat` | inspects the open handle | generic `Stats` does not document the Win32 `FILE_ID_INFO`/reparse-tag mapping required here |
| `fs.opendir`/`Dirent` | asynchronous directory stream and basic type predicates | no documented Windows reparse tag or file identity for each entry; each child path remains a race boundary |
| `Stats.dev`, `ino`, `nlink` | generic device/inode/link-count fields | not a documented substitute for Windows volume serial + file ID across all target filesystems; hardlink graph/ownership still unknown |
| `fs.constants` | common flags, with platform availability caveat | Node documents `O_NOFOLLOW` as a symbolic-link flag but lists only a subset as available on Windows; it does not provide the required Win32 handle flags |

Node's `fs` documentation itself advises opening/handling the result rather than doing a separate access precheck because that creates a race. This supports the pipeline design but does not close the Windows namespace/reparse/identity gap.

### 16.2 Electron boundary feasibility

Electron's current explicit `nodeIntegration: false`, `contextIsolation: true`, `sandbox: true`, `webSecurity: true`, and `webviewTag: false` settings are appropriate containment facts and must remain unchanged. They do not make Renderer-supplied paths safe. A future IPC surface must still accept a narrow typed request, validate the sender/frame, pass only a candidate to Main, and return only bounded classified data. A generic `ipcRenderer` bridge or absolute-path DTO would violate the boundary.

### 16.3 Decision

**Node-only is not approved for the declared full boundary.** The missing guarantees are concrete, not a general preference for native code:

1. Windows exposes reparse attributes/tags and handle identity through Win32 handle APIs; Node's documented `lstat`/`Dirent` surface does not expose a complete equivalent.
2. Node's documented Windows flags do not establish the required no-follow/reparse-open semantics.
3. Windows share modes and delete/rename compatibility are selected through `CreateFile` parameters; Node's `fs.open` signature does not expose those parameters as a stable Windows contract.
4. Windows `FILE_ID_INFO` combines volume serial and a 128-bit file ID for open-handle comparison; Node's generic `Stats` fields are not documented as this contract for all relevant filesystems.

Therefore the appropriate decision is `NO_GO_NATIVE_PRIMITIVE_REVIEW_REQUIRED`, not `GO_NODE_ONLY_ROOT_VALIDATOR`.

## 17. Native Helper Gate

No native helper is implemented or added here. A future New System Gate must answer all of the following before Stage 2-D can proceed:

| Question | Required answer |
| --- | --- |
| Is it required now? | Demonstrate that the full fail-closed root policy cannot be reduced to a safe narrower scope without it. |
| Is Node-only insufficient? | Show the exact missing primitive: handle open policy, reparse tag, final path, volume/object identity, and/or handle-relative traversal. |
| Can the API be Main-only? | Yes; no native method may be reachable from Renderer or preload. |
| Can the API be narrow? | Prefer fixed operations such as open/inspect/read/identity/close, no arbitrary Win32 call surface. |
| Can it be removed? | Isolate behind a Main-only interface so deleting the module and dependency restores Static Containment without data repair. |
| Supply-chain/build risk? | Review dependency provenance, signed artifacts, Electron ABI compatibility, packaging, Windows versions, and update/rollback behavior. |
| PowerShell alternative? | Do not treat a PowerShell bridge as an equivalent security primitive; it introduces process, quoting, command-resolution, output-parsing, and race surfaces and is explicitly out of scope here. |
| Rust/C++ alternative? | Require a separate language/dependency/build/signing review; “more robust” is not sufficient justification. |

Candidate native evidence to review, without committing to implementation, is Win32 `CreateFileW`, `GetFinalPathNameByHandleW`, `GetFileInformationByHandleEx` with `FileIdInfo` and `FileAttributeTagInfo`, and a safe descendant-opening strategy. The native review must also determine behavior on SMB, ReFS, FAT/exFAT, removable drives, and reparse filters; unsupported behavior must remain fail-closed.

If the native gate is rejected, the current loss is explicit: PalGuard cannot safely observe arbitrary user-selected roots. The product must remain static containment, or accept only non-filesystem synthetic/domain input. That loss is safer than silently downgrading the boundary.

## 18. Synthetic Test Matrix

This matrix defines future tests. No fixtures are created by this audit. `CI` means a pure lexical test can run on any host; filesystem/reparse tests require a controlled Windows synthetic workspace and must never point at Palworld data. `Manual` means a human-reviewed Windows validation may still be required even after automation.

| Case | Synthetic setup | Expected classification/diagnostic | Blocking effect | Prerequisite/admin | CI | Manual |
| --- | --- | --- | --- | --- | --- | --- |
| valid drive-absolute directory | ordinary temporary `C:` directory | candidate, then valid root only after full evidence | none if all checks pass | Windows; no admin | yes lexical; Windows FS later | no if automated evidence complete |
| empty string | `''` | reject `PATH_FORM_UNSUPPORTED` | fatal request | none | yes | no |
| relative path | `Root\Mods` | reject `PATH_FORM_UNSUPPORTED` | fatal request | none | yes | no |
| drive-relative path | `C:Root\Mods` | reject `PATH_FORM_UNSUPPORTED` | fatal request | none | yes | no |
| rooted path | `\Root\Mods` | reject `PATH_FORM_UNSUPPORTED` | fatal request | none | yes | no |
| parent traversal | `C:\Root\..\Secret` | reject `PATH_INVALID_NAME`/form | fatal request | none | yes | no |
| mixed separators | `C:\Root/Mods` | reject first-policy form | fatal request | none | yes | no |
| UNC | `\\server\share\mods` | reject `PATH_NETWORK_ROOT_UNSUPPORTED` | fatal request | share if testing rejection only | yes | no |
| extended-length path | `\\?\C:\Root\Mods` | reject `PATH_FORM_UNSUPPORTED` | fatal request | none | yes | no |
| device namespace | `\\.\PhysicalDrive0` | reject `PATH_DEVICE_NAMESPACE_REJECTED` | fatal request | none; never open | yes | no |
| NT namespace | `\??\C:\Root` | reject `PATH_DEVICE_NAMESPACE_REJECTED` | fatal request | none; never open | yes | no |
| ADS | `C:\Root\file:stream` | reject `PATH_ALTERNATE_STREAM_REJECTED` | affected subject/request blocked | NTFS only for positive fixture; no admin | yes lexical | no |
| reserved device name | `C:\Root\CON.txt` | reject `PATH_INVALID_NAME` | fatal request/subject | none | yes | no |
| trailing dot | `C:\Root\Mods.` | reject `PATH_INVALID_NAME` | fatal request/subject | Windows semantics | yes lexical | no |
| trailing space | `C:\Root\Mods ` | reject `PATH_INVALID_NAME` | fatal request/subject | Windows semantics | yes lexical | no |
| NUL | `C:\Root\x\0y` | reject `PATH_INVALID_NAME` | fatal request | none | yes | no |
| file instead of directory | ordinary temporary file as root | `PATH_OBJECT_NOT_DIRECTORY` | fatal root | no admin | Windows only | no if automated |
| missing path | non-existent temporary path | `PATH_MISSING` | fatal root | no admin | Windows only | no |
| access denied | ACL-denied temporary directory | `PATH_ACCESS_DENIED` | fatal root/partial child | ACL setup may require admin | Windows-only | possibly |
| symlink root | root is directory symlink | `PATH_SYMLINK_REJECTED` | fatal root | Developer Mode/admin may be needed | Windows-only | possibly |
| junction root | root is junction | `PATH_JUNCTION_REJECTED` | fatal root | no admin sometimes; controlled Windows | Windows-only | possibly |
| reparse descendant | descendant has known reparse tag | `PATH_REPARSE_POINT_REJECTED` | partial/fatal by policy | Windows-specific | Windows-only | yes until native evidence |
| unknown reparse point | synthetic unsupported tag | `PATH_REPARSE_TAG_UNKNOWN` | fatal | native fixture/admin likely | no portable CI | yes |
| hardlink candidate | file has second link outside root | `PATH_HARDLINK_IDENTITY_UNKNOWN` unless policy has identity proof | blocks ownership-dependent classification | same NTFS volume; admin may be needed | Windows-only | yes |
| case variation | root/candidate case variants | same only after filesystem evidence | no implicit error; mismatch is observable | Windows | yes lexical; Windows FS later | no |
| 8.3 alias | long name and optional short alias | alias absent/ambiguous is not failure-safe acceptance | reject or observe final identity | volume may disable 8.3 | Windows-only | yes |
| root replacement race | validate then replace root with junction/other directory | `PATH_CHANGED_DURING_OBSERVATION` | fatal | concurrent synthetic process; no Palworld | Windows-only | yes |
| child replacement race | enumerate then replace child with link | `PATH_CHANGED_DURING_OBSERVATION`/reparse | partial/fatal | concurrent synthetic process | Windows-only | yes |
| size-change race | grow/replace file during bounded read | limit/change diagnostic | affected subject blocked | concurrent synthetic process | Windows-only | yes |
| depth limit | nested temporary tree beyond cap | `OBSERVATION_LIMIT_EXCEEDED` | partial/fatal | no admin | Windows-only | no |
| entry-count limit | many synthetic entries beyond cap | `OBSERVATION_LIMIT_EXCEEDED` | partial/fatal | no admin | Windows-only | no |
| cancellation | cancellation during enumeration/read | partial/cancelled outcome | no clean complete result | no admin | Windows-only | no |
| unsupported filesystem | synthetic device/network/provider not in policy | `PATH_FILESYSTEM_OBJECT_UNKNOWN` or network code | fatal | provider-specific | no portable CI | yes |
| network share | controlled SMB root | `PATH_NETWORK_ROOT_UNSUPPORTED` | fatal | separate host/share | no | yes |
| removable drive | controlled removable volume | `PATH_VOLUME_CHANGED` or unsupported policy | fatal | physical/virtual removable media | no | yes |

Every automated filesystem test must assert no write, create, rename, delete, timestamp mutation, or external process occurred and must clean only its own synthetic fixture. This Stage performs none of these tests.

## 19. Stage 2-D Implementation Scope

Because the gate is `NO_GO_NATIVE_PRIMITIVE_REVIEW_REQUIRED`, the following is the **blocked candidate**, not an authorization to implement:

### 19.1 Required before implementation

- complete the New System Gate for the missing Windows primitives;
- decide whether native support is required and what Windows/filesystem versions are supported;
- define the opaque Main-only root interface and failure/diagnostic codes;
- establish controlled Windows synthetic fixture capability without touching any Palworld path;
- confirm the embedded Electron Node runtime and native ABI/build/signing plan.

### 19.2 Minimal scope after the prerequisite gate

If the prerequisite gate is approved, Stage 2-D should contain only:

- Main-internal candidate lexical validator for the restricted drive-absolute form;
- Main-internal filesystem root inspection;
- explicit regular-directory and reparse policy;
- handle/final-path/volume/object identity evidence;
- opaque `ObservationRootId` and `ValidatedObservationRoot`;
- synthetic Windows path/object/race tests;
- read-only failure diagnostics and bounded resource configuration.

Stage 2-D must still exclude recursive scanning, metadata parser, raw bytes in DTO, Steam discovery, Registry, process detection, PAK/IoStore, IPC, preload, Renderer, real Palworld paths, and all mutation. The first implementation should only accept or reject a root.

### 19.3 Raw `Info.json` boundary

The parser remains a later stage. It requires a validated root and bounded file observation; raw bytes remain Main/Worker-internal. Encoding, BOM, duplicate-key parsing, tokenization, depth, string limits, field projection, and digest semantics are not decided here.

## 20. Unknowns and Blockers

### 20.1 Known blockers

- Node-only full fail-closed root validation is not demonstrated for Windows junctions, mount points, unknown reparse tags, handle-relative no-follow traversal, explicit share modes, or Win32 file identity.
- Exact Electron-embedded Node runtime was not independently observed.
- Actual behavior of the chosen filesystem/open flags on Windows versions and filesystems is not experimentally established.
- No controlled synthetic reparse/hardlink/race fixture has been run.
- No supported policy for network shares, removable drives, ReFS, FAT/exFAT, case-sensitive directories, or 8.3 aliases has been approved.

### 20.2 Palworld-specific unknowns

The repository's Stage 1 documents retain their official/unknown/inferred distinctions. This audit does not assert Palworld installation paths, ownership, Workshop layout, server layout, or MOD locations. No real Palworld directory was read. A validated root is not automatically a Palworld root.

### 20.3 Residual risks even after a native review

A native primitive review will not eliminate concurrent writers, malicious filesystem filters, identity reuse over long periods, network-provider behavior, access-time side effects, or ownership ambiguity. It must define supported environments and fail closed outside them. Read-only observation is not a proof of ownership or a license to mutate.

## 21. Gate Decision

**`NO_GO_NATIVE_PRIMITIVE_REVIEW_REQUIRED`**

This decision is selected because the missing guarantees are specific and security-relevant, while the current repository has enough official evidence to identify the missing primitives. `GO_NODE_ONLY_ROOT_VALIDATOR` is not justified. `NO_GO_EVIDENCE_INSUFFICIENT` is not the selected decision because the current evidence is sufficient to establish a concrete native-primitive review requirement.

Conditions under this decision:

1. Do not implement a filesystem validator in Stage 2-C.
2. Do not weaken the reparse/link/race policy to fit Node's current API surface.
3. Do not add a PowerShell helper, native addon, Rust/C++ helper, package, IPC, preload API, or Renderer path surface in this Stage.
4. Keep Static Containment and its regression tests intact.
5. Treat `approvedRootId` as a current contract string, not as evidence that a root is approved; record the follow-up contract correction for a later Stage.
6. Re-open Stage 2-D only after the New System Gate and synthetic Windows validation plan are independently reviewed.

## Appendix A — Classification Summary

| Claim | Classification |
| --- | --- |
| Stage 2-B has no filesystem adapter or validator | `REPOSITORY_CONFIRMED` |
| current Main/preload/Renderer are static containment | `REPOSITORY_CONFIRMED` |
| Windows supports the listed path namespaces, link types, reparse tags, ADS, and file identity APIs | `OFFICIAL_DOCUMENTED` |
| Node `path` APIs are string transformations and do not prove filesystem safety | `OFFICIAL_DOCUMENTED` |
| Node `lstat`/`Dirent.isSymbolicLink` is not a documented complete junction/unknown-reparse classifier | `OFFICIAL_DOCUMENTED` plus boundary inference |
| Node-only full root validation is not approved | `INFERRED` from official capability gaps and repository safety requirements |
| a native helper can satisfy the gap | `PROPOSED`; not yet validated or approved |
| exact reparse behavior on every supported Windows filesystem/provider | `UNKNOWN` |
| Palworld path/ownership claims | `UNKNOWN` here unless cited from existing Stage 1 evidence |

## Appendix B — Safety and Environment Record

- save data touched: **NO**
- real Palworld environment read: **NO**
- real Palworld environment write: **NO**
- filesystem adapter implemented: **NO**
- path validator implemented: **NO**
- IPC added: **NO**
- preload/Renderer changed: **NO**
- mutation added: **NO**
- synthetic filesystem fixtures created: **NO**
- external process/helper invoked: **NO**
- push: **NOT PERFORMED**
- merge: **NOT PERFORMED**
- pull request: **NOT PERFORMED**
- release: **NOT PERFORMED**
