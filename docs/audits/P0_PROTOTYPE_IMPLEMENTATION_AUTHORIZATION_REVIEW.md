# Stage 2-CNE-D — P0 Prototype Implementation Authorization Review

```text
Stage: Stage 2-CNE-D — P0 Prototype Implementation Authorization Review
Review Authorization: GRANTED
Prototype Implementation Authorization: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
Synthetic Fixture Creation: NOT GRANTED
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Static Containment: ACTIVE
```

Repository: `NaN-De-NaN/PalGuard`

Review date: 2026-07-28 (Asia/Tokyo)

Requested model: GPT-5.6 Sol mid

Actual model: not exposed; not inferred

Execution environment: Codex App / Windows PowerShell

## Executive Decision

```text
Decision: GO_P0_SOURCE_BUILD_IMPLEMENTATION
Prototype Implementation Authorization: GRANTED_P0_SOURCE_BUILD_ONLY
Prototype Runtime Execution Authorization: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
Synthetic Fixture Creation: NOT GRANTED
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Static Containment: ACTIVE
```

The live host has a complete stable, non-preview x64 MSVC/Windows SDK tuple. A later separately requested Stage may create only the allowlisted P0 source and build definition, compile/link, inventory artifacts, and perform static build inspection. It may not run the executable. Build success is not runtime evidence and changes no `WIN-*` item to `SUPPORTED` or `PASS`.

## Current Authorization Boundary

Authorized for the next implementation Stage only:

- create or modify only the Future File Allowlist;
- use the frozen installed toolchain without install, update, repair, download, or package-manager activity;
- configure, compile, and link only `Release|x64`;
- save logs and artifact inventory below the ignored build root;
- inspect source, options, imports, symbols, hashes, and artifacts without launching the binary.

Not authorized: prototype or primitive runtime execution; fixture/lab creation; Palworld, Steam, MOD, configuration, save-data, or user-data access; Electron/IPC/product integration; dependencies, packaging, signing, release, update, or route selection; or P1-P4.

## Reviewed Evidence

Live Git was verified at `649971d49be946e1d7536108ceb96e8d0cf5a121` (`docs: plan isolated Windows primitive prototype`). `main` and `origin/main` matched, the tracked tree was clean, and existing untracked review patches were left untouched.

Reviewed sources: `AGENTS.md`, `PALGUARD_CURRENT_STATE.md`, `NATIVE_EVIDENCE_CLOSURE_PLAN.md`, `WINDOWS_NATIVE_OBSERVATION_PRIMITIVE_DECISION.md`, `OFFICIAL_WINDOWS_API_CONTRACT_CLOSURE.md`, `SYNTHETIC_WINDOWS_FILESYSTEM_LAB_SPEC.md`, and `ISOLATED_WINDOWS_PRIMITIVE_PROTOTYPE_PLAN.md`.

Repository facts, official contracts, proposals, and runtime-unverified claims remain distinct. No runtime evidence was produced.

## P0 Scope

The one reviewed problem is whether a bounded source/build Stage can begin for exactly:

```text
WIN-ROOT-01
WIN-OPEN-01
WIN-ID-01
```

Future source may implement manifest validation, fixed-root read-only open, one parent-handle-relative child open, handle-derived type/identity queries, raw Win32/`NTSTATUS` retention, fixed support states, deterministic close, and evidence serialization. None may execute in the build Stage.

## Non-Goals

P1-P4 remain deferred. P0 excludes enumeration, mutation, TOCTOU scheduling, reparse matrices, junctions, symlinks, mounts, mappings, network paths, `SUBST`, case-sensitive directory creation, ACL changes, real scanning, Palworld/Steam, Electron, IPC, N-API, production helper design, signing, packaging, update, rollback, support-matrix closure, and route selection.

## Future Implementation Package

Selected path:

```text
prototype/windows-primitive-p0/
```

`prototype/` avoids presenting the harness as a supported production tool and is clearer than an open-ended experiment. It is a standalone Windows console harness, independent from product source, Electron, npm build, installer, release, and signing. It adds no third-party runtime dependency and is not a production route. This directory is not created now.

Generated output is separated at the existing ignored root:

```text
tmp/windows-primitive-p0-build/
```

No binary, object, PDB, log, manifest, fixture, or evidence artifact may be tracked.

## Future File Allowlist

```text
prototype/windows-primitive-p0/README.md
prototype/windows-primitive-p0/p0_observer.vcxproj
prototype/windows-primitive-p0/src/main.cpp
prototype/windows-primitive-p0/src/win_handle.hpp
prototype/windows-primitive-p0/src/p0_root_open.hpp
prototype/windows-primitive-p0/src/p0_root_open.cpp
prototype/windows-primitive-p0/src/p0_identity.hpp
prototype/windows-primitive-p0/src/p0_identity.cpp
prototype/windows-primitive-p0/src/manifest.hpp
prototype/windows-primitive-p0/src/manifest.cpp
prototype/windows-primitive-p0/src/evidence.hpp
prototype/windows-primitive-p0/src/evidence.cpp
prototype/windows-primitive-p0/src/support_state.hpp
prototype/windows-primitive-p0/schemas/run-manifest.schema.json
prototype/windows-primitive-p0/schemas/evidence-artifacts.schema.json
```

Roles are fixed respectively to build/run documentation, build definition, entry point, handle wrapper, P0 root/open, P0 identity, manifest validation, artifact serialization, error/support mapping, and schemas. Adding or relocating a file requires review.

Explicitly outside: `src/**`, `tests/containment/**`, `tests/domain/**`, `tests/shared-contract/**`, `package.json`, `package-lock.json`, Electron configuration, Main/Preload/Renderer, and all Palworld/Steam paths.

## Installed Toolchain Observation

Read-only observation on 2026-07-28:

| Tuple field | Observed value |
| --- | --- |
| Windows edition label | Windows 10 Home |
| Display / OS build | 25H2 / 10.0.26200.8894 |
| architecture | 64-bit / AMD64 |
| Visual Studio product | Build Tools 2026 18.5.0+11709.299 |
| channel | `VisualStudio.18.Release`, `isPrerelease: false` |
| installation | complete, launchable, no reboot required |
| MSVC toolset | 14.50.35717 |
| `cl.exe` | 19.50.35729.0 |
| `link.exe` | 14.50.35729.0 |
| MSBuild | 18.5.4.18101 |
| Windows SDK | 10.0.26100.0 |
| x64 `kernel32.lib` / `ntdll.lib` | present / present |
| CMake | not found; not required |
| Latest official stable observed | Visual Studio 2026 18.8.1 |
| Latest official stable release date | 2026-07-22 |
| Latest major update observed | Visual Studio 2026 18.8.0 |
| Latest major update release date | 2026-07-14 |
| Installed frozen tuple | Build Tools 2026 18.5.0 |
| Update performed | NO |

The edition label is recorded exactly and not normalized into another marketing name. `Latest official stable` identifies Microsoft's current stable release at review time. `Installed stable tuple` means only that the observed 18.5.0 installation is on the stable channel and is not Preview/Insiders; it does not mean latest. `Frozen reproducible tuple` is the exact installed 18.5.0/MSVC/SDK/MSBuild combination authorized for the later source/build Stage.

## Official Toolchain Baseline

Microsoft material rechecked on 2026-07-28:

- [Visual Studio 2026 release notes](https://learn.microsoft.com/en-us/visualstudio/releases/2026/release-notes)
- [Visual Studio 2026 lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/visual-studio-2026)
- [C++ command-line tools](https://learn.microsoft.com/en-us/cpp/build/building-on-the-command-line)
- [MSBuild reference for C++](https://learn.microsoft.com/en-us/cpp/build/reference/msbuild-reference-cpp)
- [`/std`](https://learn.microsoft.com/en-us/cpp/build/reference/std-specify-language-standard-version)
- [`/MT`](https://learn.microsoft.com/en-us/cpp/build/reference/md-mt-ld-use-run-time-library)
- [`/utf-8`](https://learn.microsoft.com/en-us/cpp/build/reference/utf-8-set-source-and-executable-character-sets-to-utf-8)
- [linker `/WX`](https://learn.microsoft.com/en-us/cpp/build/reference/wx-treat-linker-warnings-as-errors)

Build Tools are covered by the Visual Studio 2026 lifecycle; MSBuild is the native C++ project system; installed command files select the host/target/toolset/SDK environment. Microsoft release notes identify Visual Studio 2026 18.8.1, released 2026-07-22, as the latest official stable observed on 2026-07-28, and identify the July Update 18.8.0, released 2026-07-14, as the latest major update. The installed 18.5.0 tuple is older but is a complete non-preview stable-channel installation.

The versions are intentionally distinct: `18.8.1` is the latest stable patch release at review time; `18.8.0` is the latest major update; and `18.5.0` is the installed frozen tuple permitted for this source/build Stage.

The 18.5.0 tuple remains accepted because it is already installed, on the Stable channel, not Preview/Insiders, and its exact MSVC/SDK/MSBuild tuple is fixed. It is reproducible for the source/build-only Stage, so changing the tuple by updating is unnecessary.

This review does not claim that 18.5.0 is latest or generally preferred. It remains accepted only as the already-installed frozen reproducible tuple for one locally authored, exact-allowlist, offline `.vcxproj`. The project contract prohibits `InitialTargets`, pre-build, pre-link, post-build, custom-build, package restore, nonstandard imports, and executable launch. Project provenance and those prohibitions must be statically verified before MSBuild consumes the file. If that provenance or restriction cannot be proved, or if the frozen components differ, the decision becomes `HOLD_P0_AUTHORIZATION_GAPS`; no update is performed automatically.

## Toolchain Decision

```text
Toolchain Decision: ACCEPT_INSTALLED_STABLE_TUPLE
Latest official stable observed: Visual Studio 2026 18.8.1 (2026-07-22)
Latest major update observed: Visual Studio 2026 18.8.0 (2026-07-14)
Installed frozen tuple: Build Tools 2026 18.5.0
Update performed: NO
Install / update / repair: NOT REQUIRED
Network/package download: NOT REQUIRED
Generator: MSBuild 18.5.4.18101
Project: .vcxproj
PlatformToolset: v145
VCToolsVersion: 14.50.35717
Compiler / linker: 19.50.35729.0 / 14.50.35729.0
WindowsTargetPlatformVersion: 10.0.26100.0
Host / target: x64 / x64
Configuration of record: Release
Runtime: /MT
Language: /std:c++20
Character model: UNICODE, _UNICODE, /utf-8
```

Stop if any frozen value is absent or different.

## Build Contract

Only `Release|x64` is evidence-authoritative. Fix `Application`, `v145`, `14.50.35717`, SDK `10.0.26100.0`, `stdcpp20`, conformance mode, `/MT`, `/W4`, compiler and linker `/WX`, SDL checks, Unicode, `/utf-8`, Console subsystem, and x64 target machine. `InitialTargets` must be absent, and imports are limited to the standard Microsoft C++ `.props`/`.targets` resolved from the frozen `VCTargetsPath`. No pre-build, pre-link, post-build, custom-build, restore, nonstandard import, or run target is allowed. `OutDir`/`IntDir` stay below the ignored build root.

Future build command:

```powershell
& 'C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\MSBuild\Current\Bin\amd64\MSBuild.exe' `
  'prototype\windows-primitive-p0\p0_observer.vcxproj' `
  /m:1 /t:Rebuild /p:Configuration=Release /p:Platform=x64 `
  /p:PlatformToolset=v145 /p:VCToolsVersion=14.50.35717 `
  /p:WindowsTargetPlatformVersion=10.0.26100.0 `
  /p:RunPostBuildEvent=Never /restore:false /warnAsError `
  /bl:'tmp\windows-primitive-p0-build\logs\p0-release.binlog'
```

Save source/schema hashes, tool versions, logs, output path/size/hash inventory, PE machine type, imports, symbols, and no-launch confirmation.

Permitted: project evaluation, configure, compile, link, warning review, symbol/import/PE inspection, hashes, inventory, and static review. Forbidden: binary execution, primitive tests, lab/fixture creation, and Palworld/Steam use.

## Windows API Allowlist

Official pages rechecked on 2026-07-28: [`CreateFileW`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew), [`NtCreateFile`](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile), [`GetFileInformationByHandleEx`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex), [`FILE_ID_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info), [`RtlNtStatusToDosError`](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-rtlntstatustodoserror), [`CloseHandle`](https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-closehandle), and the individually linked BCrypt APIs below.

### CreateFileW Operation Profiles

`CreateFileW` is not a general filesystem primitive. Exactly three call sites/profiles are allowed. Their constants must be separate named constants and a call site may not select or combine profiles dynamically.

| Profile | `dwDesiredAccess` | `dwShareMode` | `lpSecurityAttributes` | `dwCreationDisposition` | `dwFlagsAndAttributes` | `hTemplateFile` | Size bound | Error capture and ownership |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `P0_MANIFEST_READ_V1` | `GENERIC_READ` | `FILE_SHARE_READ` | `nullptr` | `OPEN_EXISTING` | `FILE_FLAG_OPEN_REPARSE_POINT` | `nullptr` | exactly 1,048,576 bytes maximum | On `INVALID_HANDLE_VALUE`, call `GetLastError` immediately before logging, allocation, conversion, or another API. A successful handle is exclusively owned by the manifest reader and closed once by the handle wrapper. |
| `P0_ROOT_BOOTSTRAP_V1` | `FILE_READ_ATTRIBUTES \| FILE_TRAVERSE \| SYNCHRONIZE` | `FILE_SHARE_READ \| FILE_SHARE_WRITE \| FILE_SHARE_DELETE` | `nullptr` | `OPEN_EXISTING` | `FILE_FLAG_BACKUP_SEMANTICS \| FILE_FLAG_OPEN_REPARSE_POINT` | `nullptr` | not a content-read profile | On `INVALID_HANDLE_VALUE`, capture `GetLastError` immediately. A successful root handle is exclusively owned by the root wrapper and remains open through child open and both identity queries, then closes once. |
| `P0_EVIDENCE_CREATE_NEW_V1` | `GENERIC_WRITE` | `0` | `nullptr` | `CREATE_NEW` | `FILE_ATTRIBUTE_NORMAL` | `nullptr` | 8,388,608 bytes per artifact and 67,108,864 bytes per run | On `INVALID_HANDLE_VALUE`, capture `GetLastError` immediately. A successful handle is exclusively owned by the artifact writer, flushed once after complete writes, and closed once. |

#### Manifest Read

The manifest path is derived only from the literal lab parent plus the validated 32-character lowercase hexadecimal `runId`. Arbitrary paths, current working directory, environment variables, registry discovery, user-profile discovery, path fallback, and alternate API fallback are prohibited.

After open and before `GetFileSizeEx` or `ReadFile`, query `FileAttributeTagInfo`. The manifest must be an ordinary non-directory, non-reparse file. A reparse point, directory, unknown type, query failure, zero-length file, or size above 1,048,576 bytes stops before parsing. `GetFileSizeEx` and every `ReadFile` failure capture `GetLastError` immediately. The reader uses a pre-sized bounded buffer and rejects short/inconsistent EOF; it does not switch to streaming, another location, or another API.

#### Root Bootstrap

Microsoft documents `OPEN_EXISTING` for opening an existing directory, `FILE_FLAG_BACKUP_SEMANTICS` for obtaining a directory handle, and `FILE_FLAG_OPEN_REPARSE_POINT` for opening the final reparse object rather than following its target. No access bit, share bit, or flag may be added or removed at runtime.

Immediately after the root open and before any child open, query in this order:

1. `GetFileInformationByHandleEx(FileAttributeTagInfo)`;
2. `GetFileInformationByHandleEx(FileIdInfo)`;
3. repeat `GetFileInformationByHandleEx(FileIdInfo)` on the same retained handle.

The root is accepted only when `FILE_ATTRIBUTE_DIRECTORY` is set, `FILE_ATTRIBUTE_REPARSE_POINT` is clear, the reparse tag is zero, both complete `VolumeSerialNumber + FILE_ID_128` observations agree, and the complete identity equals the controller manifest's expected root identity. Otherwise stop with raw error/status evidence. Path-string equality cannot substitute for identity.

Flag-removal fallback, alternate API fallback, path-identity substitution, reparse-target following, and acceptance of an unknown object are prohibited. This final-component no-follow bootstrap does not prove that the entire ancestor chain is reparse-safe; P0 records that limitation and cannot promote `WIN-ROOT-01` beyond the exact observed tuple.

#### Evidence Create-New

Only the prederived evidence sink and exact mandatory artifact names are accepted. Existing artifacts are never opened for write. `CREATE_NEW` failure with `ERROR_FILE_EXISTS` is `FAILED`; overwrite, truncate, append, rename, replace, alternate-directory, or alternate-API fallback is prohibited.

Serialize each artifact into a bounded in-memory UTF-8 buffer before opening it. Write fixed chunks of at most 65,536 bytes. Every synchronous `WriteFile` must return success and `bytesWritten == requestedBytes`; a short successful write is `FAILED` immediately and is not retried as an append. Each failed `WriteFile` captures `GetLastError` immediately. After all full writes, call `FlushFileBuffers` exactly once; failure captures `GetLastError` immediately and is `FAILED`. Close follows flush; close failure is separately retained and prevents success. A partial artifact is never treated as evidence and is never replaced during the run.

### Remaining Windows API Allowlist

| API / primitive | Evidence ID | Fixed purpose | Input authority | Raw error and fallback | Cleanup |
| --- | --- | --- | --- | --- | --- |
| `GetFileSizeEx`, `ReadFile` | support I/O | bounded manifest read under `P0_MANIFEST_READ_V1` only | validated manifest handle | immediate `GetLastError`; no alternate input path/API | manifest wrapper |
| `NtCreateFile` + `OBJECT_ATTRIBUTES.RootDirectory` | `WIN-OPEN-01` | exactly one validated child; `FILE_READ_ATTRIBUTES \| SYNCHRONIZE`, full sharing, `FILE_OPEN`, `FILE_OPEN_REPARSE_POINT \| FILE_SYNCHRONOUS_IO_NONALERT`, `OBJ_CASE_INSENSITIVE`; `OBJ_DONT_REPARSE` fixed candidate | retained validated root plus one manifested component | retain returned `NTSTATUS` and `IO_STATUS_BLOCK.Status`; no path/API/option fallback | child wrapper |
| `GetFileInformationByHandleEx(FileAttributeTagInfo)` | `WIN-ROOT-01`, `WIN-OPEN-01` | classify actual manifest/root/child handle | retained handle | immediate `GetLastError`; no path fallback | no new handle |
| `GetFileInformationByHandleEx(FileIdInfo)` / `FILE_ID_INFO` | `WIN-ID-01` | complete identity twice per root/child handle | retained handle | immediate `GetLastError`; no legacy/path/cross-API fallback | no new handle |
| `RtlNtStatusToDosError` | `WIN-OPEN-01` | optional presentation after original status storage | stored `NTSTATUS` | preserve original and `ERROR_MR_MID_NOT_FOUND`; no reverse mapping | none |
| `GetLastError` | all Win32 calls | immediate Win32 failure capture | immediately preceding failed call | delayed recapture prohibited | none |
| `CloseHandle` | all Win32 handles | deterministic reverse-order close | exclusively owned valid handle | immediate close error; failure=`FAILED` | terminal action |
| `WriteFile`, `FlushFileBuffers` | support I/O | `P0_EVIDENCE_CREATE_NEW_V1` only | fixed evidence handle | immediate error, no replace/append fallback | output wrapper |
| `GetSystemTimePreciseAsFileTime`, `QueryPerformanceCounter` | support metadata | timestamp and monotonic order | no path authority | missing data=`UNVERIFIED`/`FAILED` | none |

`OBJ_DONT_REPARSE` runtime behavior remains `UNVERIFIED`. No enumeration, mapping, volume, reparse-control, mutation, process, network, registry, privilege, ACL, Electron, dynamic-alternate, or package API is allowed. `GetFinalPathNameByHandleW` is excluded because path strings are not identity authority.

### BCrypt SHA-256 Contract

The only authorized hash design is the explicit provider/hash-object lifecycle below. [`BCryptHash`](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcrypthash) one-shot hashing, CNG pseudo-handles, reusable hashes, the default-provider search (`pszImplementation = nullptr`), third-party crypto, and runtime fallback between designs are prohibited.

Fixed lifecycle:

```text
BCryptOpenAlgorithmProvider
-> BCryptGetProperty(BCRYPT_OBJECT_LENGTH)
-> BCryptGetProperty(BCRYPT_HASH_LENGTH)
-> allocate bounded caller-owned hash-object buffer and fixed 32-byte digest
-> BCryptCreateHash
-> zero or more BCryptHashData calls
-> BCryptFinishHash
-> BCryptDestroyHash
-> zero and release hash-object buffer
-> BCryptCloseAlgorithmProvider
```

Fixed policy:

```text
algorithm: BCRYPT_SHA256_ALGORITHM
provider: MS_PRIMITIVE_PROVIDER
provider open flags: 0
pseudo-handle: NOT USED
reusable hash: NOT USED
BCRYPT_HASH_REUSABLE_FLAG: NOT SET
one-shot BCryptHash: NOT USED
BCRYPT_OBJECT_LENGTH: required; 1..1,048,576 bytes
BCRYPT_HASH_LENGTH: required; must equal 32 bytes
hash-object allocation: caller-owned zero-initialized bounded byte buffer
provider/internal hash-object allocation: NOT USED
hash input chunk: at most 1,048,576 bytes per BCryptHashData call
```

Every BCrypt call returns an `NTSTATUS`. The original numeric value is captured immediately and retained in `rawNtStatus`, including cleanup failures. It may inform `supportState`, but is never replaced by a Win32 error, text message, or generic `FAILED`. `STATUS_NOT_SUPPORTED`/`STATUS_NOT_FOUND` becomes `UNSUPPORTED` only for the exact call/profile; all unexpected statuses are `FAILED` with raw value. No call falls back to another provider, algorithm, flags, pseudo-handle, one-shot API, or library.

| API | Purpose | Header / import | Fixed algorithm/property/flags and input authority | Raw `NTSTATUS` / unsupported / fallback | Ownership and cleanup order |
| --- | --- | --- | --- | --- | --- |
| [`BCryptOpenAlgorithmProvider`](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptopenalgorithmprovider) | open the single SHA-256 provider | `bcrypt.h` / `Bcrypt.lib` | `pszAlgId=BCRYPT_SHA256_ALGORITHM`; `pszImplementation=MS_PRIMITIVE_PROVIDER`; `dwFlags=0`; no user/provider input | capture return immediately; `STATUS_NOT_FOUND`/`STATUS_NOT_SUPPORTED`=`UNSUPPORTED`; no default-provider/pseudo-handle fallback | owns `BCRYPT_ALG_HANDLE`; close last after all hashes/buffers |
| [`BCryptGetProperty`](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptgetproperty) | query object and digest sizes | `bcrypt.h` / `Bcrypt.lib` | exactly two calls on algorithm handle: `BCRYPT_OBJECT_LENGTH`, then `BCRYPT_HASH_LENGTH`; `pbOutput` points to `ULONG`; `cbOutput=sizeof(ULONG)`; `pcbResult` required and must equal `sizeof(ULONG)`; `dwFlags=0` | capture each return; unsupported property=`UNSUPPORTED`; no guessed/default size | no new handle; validate before allocation |
| [`BCryptCreateHash`](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptcreatehash) | create one non-reusable SHA-256 hash object | `bcrypt.h` / `Bcrypt.lib` | caller-owned buffer sized by validated `BCRYPT_OBJECT_LENGTH`; `pbSecret=nullptr`; `cbSecret=0`; `dwFlags=0` | capture return; provider/hash-interface absence=`UNSUPPORTED`; no internal-allocation/reusable fallback | owns `BCRYPT_HASH_HANDLE`; destroy before buffer/provider |
| [`BCryptHashData`](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcrypthashdata) | append bounded artifact bytes | `bcrypt.h` / `Bcrypt.lib` | capped serialized artifact bytes already in memory before create-new output; chunks <=1,048,576; `dwFlags=0`; empty input uses zero calls; build-stage source hashes are external validation and are not read by P0 runtime | capture every return; any failure=`FAILED`; no alternate hash path | hash handle remains owned; no new allocation/handle |
| [`BCryptFinishHash`](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptfinishhash) | emit SHA-256 digest | `bcrypt.h` / `Bcrypt.lib` | fixed 32-byte output buffer; `cbOutput=32`; `dwFlags=0` | capture return; wrong/unsupported output behavior=`FAILED`; no retry with another size/API | hash becomes finished and cannot be reused |
| [`BCryptDestroyHash`](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptdestroyhash) | destroy hash on success or failure after creation | `bcrypt.h` / `Bcrypt.lib` | exact owned hash handle only | capture cleanup status; failure=`FAILED`; never discard or overwrite primary status | first cleanup action; then zero/release object buffer |
| [`BCryptCloseAlgorithmProvider`](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptclosealgorithmprovider) | close explicitly opened provider | `bcrypt.h` / `Bcrypt.lib` | exact owned non-pseudo algorithm handle; `dwFlags=0` | capture cleanup status; failure=`FAILED`; no pseudo-handle substitution | final cleanup after all hashes destroyed and buffers released |

Digest computation is performed once per required bounded input using a fresh non-reusable hash handle. Cleanup is attempted on every failure path for resources already acquired, in the fixed order above. Cleanup `NTSTATUS` values are separate evidence and never overwrite the original operational failure.

## Input Manifest Contract

```text
Schema: palguard.p0.run-manifest/1
Only CLI input: --run-id=<32 lowercase hexadecimal characters>
Fixed parent: C:\PalGuard-Lab\stage2-cne-p0
Boundary ID: PALGUARD-P0-LAB-V1
Manifest: C:\PalGuard-Lab\stage2-cne-p0\control\<runId>\run-manifest.json
Lab root: C:\PalGuard-Lab\stage2-cne-p0\runs\<runId>\root
Evidence: C:\PalGuard-Lab\stage2-cne-p0\runs\<runId>\evidence
```

These literal future disposable-lab paths are not created now and do not use current directory, environment, registry, profile, or arbitrary input as authority.

Required fields: `schemaVersion`, `runId`, `createdAt`, `controllerBuildId`, `environmentTupleId`, `labBoundaryId`, `labRoot`, `labRootRef`, `labRootRelativeComponents`, `expectedRootType`, `expectedRootIdentity`, `cases`, `artifactSinkRef`, `ownership`, and `limits`. Each case requires `caseId`, `evidenceIds`, `phase`, `childComponent`, `expectedObjectKind`, `requestedOperationProfileId`, and `expectedSupportDisposition`.

The controller manifest must match the schema, run ID, boundary, exact derived root/sink, and a new dedicated root. Reject repository root, profile, Desktop, Documents, Downloads, AppData, Windows, Program Files, Palworld, Steam, MOD/config/save paths even through aliases. Reject dot names, separators, drive/UNC/device/native syntax, ADS, NUL, controls, invalid UTF-8, absolute names, reserved devices, normalization changes, unmanifested names, absent/null/empty/type-mismatched/duplicate/unknown/over-limit fields. Do not normalize rejection into acceptance. Validation failure stops before any primitive.

## Output Evidence Contract

Mandatory artifacts:

```text
run-manifest.json
environment.json
primitive-results.jsonl
handle-identity.jsonl
errors.jsonl
cleanup-result.json
leftovers.json
recovery-result.json
run-summary.json
```

Every applicable record requires `schemaVersion`, `runId`, `caseId`, `evidenceId`, `phase`, `timestamp`, `monotonicSequence`, `operation`, `requestedOperation`, `observedResult`, `supportState`, `rawWin32Error`, `rawNtStatus`, `handleIdentity`, `volumeIdentity`, `cleanupState`, `toolchainTuple`, and `artifactHash`. Identity records also require `handleRole`, `objectKind`, `volumeSerialNumber`, `fileId128`, `identityContract`, `queryAttempt`, and `closeResult`.

Inapplicable/unavailable values are JSON `null` with a reason code; omission, empty strings, zero, or fabricated defaults are invalid. An uncalled primitive cannot be `SUPPORTED`. Artifacts are capped UTF-8, create-new, flushed and closed. Partial/replaced/missing/malformed/inconsistent/unhashed artifacts are `FAILED`; `run-summary.json` hashes all others. Runtime-unexecuted behavior is never recorded as observed.

## Error and Support-State Taxonomy

| State | Meaning | Forbidden conversion |
| --- | --- | --- |
| `SUPPORTED` | exact runtime profile succeeded with complete evidence/cleanup on exact tuple | never from review/build/uncalled API |
| `REJECTED` | fixed policy rejected input/state | never unknown error or capability absence |
| `UNSUPPORTED` | known capability absence | never success, rejection, or fallback |
| `UNVERIFIED` | absent/incomplete/stale/contradictory/not-run evidence | never safe/supported |
| `FAILED` | contract/unexpected/artifact/identity/close/cleanup/host failure | never downgraded |

Required families: `INPUT_INVALID`, `BOUNDARY_REJECTED`, `ROOT_IDENTITY_MISMATCH`, `OBJECT_TYPE_REJECTED`, `CAPABILITY_UNSUPPORTED`, `ACCESS_DENIED`, `SHARING_VIOLATION`, `ENTRY_NOT_FOUND`, `OBSERVATION_LIMIT_EXCEEDED`, `UNEXPECTED_NTSTATUS`, `UNEXPECTED_WIN32_ERROR`, `ARTIFACT_INCOMPLETE`, `HANDLE_CLOSE_FAILED`, `CLEANUP_FAILED`, `LEFTOVER_DETECTED`, and `HOST_STATE_UNKNOWN`.

Unexpected errors retain raw values and are `FAILED`; missing data is not a safe default; missing required fields stop before primitive use; close/cleanup failure prevents success.

## Build-Only Validation Boundary

The next Stage may prove only exact-file presence, offline `Release|x64` build, zero `/W4 /WX` warnings, x64 PE, saved logs/inventory/versions/hashes, API-allowlist compliance, and static state/error/close paths. The executable must not launch for smoke, version, help, schema, or any reason. All runtime evidence remains `UNVERIFIED`.

## Runtime and Lab Prohibition

```text
Prototype Runtime Execution Authorization: NOT GRANTED
Synthetic Fixture Creation: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
```

No build command may chain a launch; no test runner may discover the binary; no manifest, root, fixture, sink, link, mapping, mount, ACL, or lab object may be created; no real or synthetic primitive may execute.

## Risk Review

| Risk | Prevention | Detection | Failure result | Evidence | Remaining uncertainty |
| --- | --- | --- | --- | --- | --- |
| arbitrary path acceptance | bounded run ID and literal boundary | parser/static review | `FAILED`; no primitive call | later input-validation record | runtime not executed |
| relative path escape | one-component grammar and exact derived root | validator/static review | `REJECTED`; no primitive call | later validation record | Unicode/filesystem behavior unverified |
| root replacement | expected root type and complete handle identity | repeated same-handle query and controller correlation | `FAILED` | later handle-identity records | race behavior unverified |
| reparse traversal | no-follow root profile, parent-relative child, tag rejection, no fallback | option constants and later tag/status records | `FAILED` or `UNSUPPORTED` | later primitive/tag evidence | ancestor and `OBJ_DONT_REPARSE` behavior unverified |
| handle leak | move-only RAII and reverse close | static ownership review and later close records | `FAILED` | later cleanup record | exceptional runtime paths untested |
| wrong share mode | fixed full-sharing profile | source constant/call record review | `FAILED` | later requested-operation record | provider behavior unverified |
| wrong access mask | fixed read-attributes/synchronize-only profile | source constant/call record review | `FAILED` | later requested-operation record | provider behavior unverified |
| identity truncation | complete `FILE_ID_INFO` structure only | compile-time size checks and schema review | `FAILED` | later identity record | client support unverified |
| volume identity omission | complete volume serial plus file ID required | schema and record validation | `FAILED` | later identity record | filesystem support unverified |
| `NTSTATUS` loss | store original return/status before conversion | source control-flow review | `FAILED` | later raw-status field | runtime paths unverified |
| Win32 error overwrite | immediate `GetLastError` capture | source control-flow review | `FAILED` | later raw-error field | runtime paths unverified |
| architecture mismatch | x64-only project properties | project evaluation and PE machine inspection | build failure / `FAILED` inventory | build log and PE inventory | none for frozen build tuple |
| toolchain drift | pin exact MSBuild/MSVC versions | pre-build version inventory | `HOLD_P0_AUTHORIZATION_GAPS` | toolchain record | future host drift |
| SDK drift | pin 10.0.26100.0 | project evaluation and SDK inventory | `HOLD_P0_AUTHORIZATION_GAPS` | build log | future SDK servicing |
| build output contamination | exact ignored `OutDir`/`IntDir` | Git status and artifact inventory | `FAILED` | final diff and inventory | unknown files must block deletion |
| unexpected binary execution | no run/post-build/custom target | project target and command review | `FAILED`; stop Stage | build log/no-launch record | operator action outside authorization |
| production code coupling | isolated unregistered path | repository reference/import scan | `FAILED` | diff and reference scan | none if allowlist holds |
| third-party dependency introduction | Windows SDK and standard library only | project/package/import diff | `FAILED` | dependency and import audit | OS/CRT imports remain tuple-specific |
| unsupported OS misclassification | exact tuple and distinct support states | environment/state record validation | `UNSUPPORTED` or `UNVERIFIED` | later environment artifact | no runtime support claim exists |

## Removal and Rollback

Revert the single future implementation Commit or remove only the fifteen inventoried tracked files and then only empty prototype directories. Remove generated output only by exact inventoried paths below `tmp/windows-primitive-p0-build/`; unknown content blocks deletion. Broad recursive deletion is forbidden. Existing checks must return to baseline and no product/npm/Electron/package/release/runtime reference may remain.

## GO Gate Assessment

| Gate | Result |
| --- | --- |
| exactly three Evidence IDs | PASS |
| exact directory/files | PASS |
| stable installed tuple; no install/update | PASS |
| exact build command/API allowlist | PASS |
| input/output/state contracts | PASS |
| build-only separated from runtime | PASS |
| auto-run/fixture/lab prohibited | PASS |
| production disconnected; no dependency | PASS |
| bounded rollback and mechanical checks | PASS |
| unresolved source/build safety gap | NONE |

Runtime uncertainty remains `UNVERIFIED`; compilation cannot promote it.

## Stop／No-Go Conditions

Stop if the tuple changes; install/update/repair/download/CMake/Preview is needed; file/API/evidence/boundary/build scope expands; arbitrary paths, environment/current-directory authority, third-party JSON, or product code is needed; raw errors/identity cannot be retained; outputs escape the ignored root; execution is required; Electron/IPC/package/signing/release/Palworld/Steam/fixture/lab/route work is needed; or rollback is not inventory-bounded. Use `HOLD_P0_AUTHORIZATION_GAPS` for repairable gaps and `NO_GO_P0_IMPLEMENTATION_UNSAFE` when isolation, fail-closed evidence, or rollback cannot be preserved.

## Open Questions

Runtime-only questions remain: exact `NtCreateFile`/`OBJ_DONT_REPARSE` behavior; complete `FileIdInfo` behavior; separately reviewed controller ownership; and later P1-P4 profiles. All remain `UNVERIFIED`.

## Final Authorization Matrix

| Capability | Authorization |
| --- | --- |
| allowlisted P0 source/build files | `GRANTED_P0_SOURCE_BUILD_ONLY` in a later explicit Stage |
| configure / compile / link | `GRANTED_P0_SOURCE_BUILD_ONLY` |
| static source/build/artifact inspection | `GRANTED_P0_SOURCE_BUILD_ONLY` |
| prototype/primitive runtime | `NOT GRANTED` |
| synthetic fixture/lab | `NOT GRANTED` |
| Palworld/Steam | `NOT GRANTED` |
| Electron/IPC/dependency | `NOT GRANTED` |
| production integration | `NOT GRANTED` |
| native route | `NONE` |

```text
Final Decision: GO_P0_SOURCE_BUILD_IMPLEMENTATION
Stage 2-CNE-C: COMPLETE
Stage 2-CNE-D: authorization review completed
Prototype Implementation Authorization: GRANTED_P0_SOURCE_BUILD_ONLY
Prototype Runtime Execution Authorization: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
Synthetic Fixture Creation: NOT GRANTED
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Static Containment: ACTIVE
```