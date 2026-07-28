# Stage 2-CNE — Native Evidence Closure Plan

Stage: `Stage 2-CNE — Native Evidence Closure Planning`

Planning Decision: `GO_EVIDENCE_PLANNING_ONLY`

Native Route Decision: `NONE`

Implementation Authorization: `NOT GRANTED`

Static Containment: `ACTIVE`

Repository: `NaN-De-NaN/PalGuard`

Planning base: `3c753f2d508f81bd4bc3153f93d5f1ce35e662bc`

Planning branch: `audit/stage2cne-native-evidence-closure-plan`

Confirmation date: 2026-07-26 (Asia/Tokyo)

Requested model: GPT-5.6 Sol mid

Actual model: not exposed by the Codex App task metadata; not inferred

Execution environment: Codex App / Windows PowerShell

## 1. Executive Decision

This document authorizes evidence planning only. It does not authorize native
code, a prototype, a dependency, a build configuration change, packaging, code
signing, a helper process, IPC, preload or Renderer exposure, a filesystem
fixture, a real filesystem experiment, or Palworld environment access.

The inherited runtime decision remains:

```text
Decision: NO_GO_EVIDENCE_INSUFFICIENT
Selected Route: NONE
Static Containment: ACTIVE
```

Neither a Custom C++ Node-API addon nor a Separate Signed Helper is selected.
The purpose of this plan is to define what evidence a later explicitly approved
Stage must produce before route selection can even be audited.

The stop condition for this Stage is a complete, internally consistent plan
with no implementation or experiment. Unknown or unavailable evidence fails
closed and cannot be recorded as `PASS`.

## 2. Scope, Non-Scope, and Evidence Language

### 2.1 Scope

This plan defines:

- the current immutable Gate and containment conditions;
- blocking evidence, required artifacts, validation methods, pass criteria,
  and fail/stop criteria;
- evidence comparison for exactly two routes;
- Windows primitive, packaged Electron, build, signing, update, rollback, and
  isolation validation;
- a future synthetic Windows filesystem lab;
- a support-matrix decision method;
- independently approved future work packages; and
- final `GO_ROUTE_SELECTION`, `NO_GO_NATIVE`, and `DEFER_NATIVE` conditions.

### 2.2 Non-scope

This Stage creates no native code, addon, helper, prototype, dependency,
fixture, junction, symlink, mount point, `subst` mapping, network mapping,
package, signed artifact, updater, process, IPC, preload API, Renderer feature,
or filesystem adapter. It changes no source, test, package, lockfile, Electron
configuration, build configuration, user configuration, mod state, or
Palworld/Steam data.

No stash operation is permitted. No real Palworld, Steam, Workshop, MOD,
`Saved`, save-data, server, Registry, or user-data path is read or written.

### 2.3 Evidence labels

| Label | Meaning |
| --- | --- |
| `Official fact` | behavior stated by a current official Microsoft, Electron, Node.js, or selected-toolchain source |
| `Repository fact` | version, configuration, code, test, or audit fact verified in this repository |
| `Proposed validation` | a future bounded experiment or review defined by this plan |
| `Unverified assumption` | a plausible claim not yet supported by a required artifact |
| `Open question` | a decision that must remain unresolved until its evidence work package completes |

Evidence statuses in this plan are limited to `NOT_STARTED`,
`DOCUMENTED_ONLY`, `BLOCKED`, and `NOT_APPLICABLE`. No row is `PASS`.

## 3. Repository and Official Baseline

### 3.1 Repository facts

| Fact | Value | Evidence label |
| --- | --- | --- |
| PalGuard version | `1.2.1` | `Repository fact` |
| installed Electron | `39.6.0` | `Repository fact` |
| declared Electron range | `^39.2.6` | `Repository fact` |
| installed electron-builder | `26.7.0` | `Repository fact` |
| installed TypeScript | `5.9.3` | `Repository fact` |
| installed `@types/node` | `22.19.11` | `Repository fact` |
| shell Node | `v24.13.1` | `Repository fact`; not the Electron native target |
| Electron embedded Node | `22.22.0` | `Official fact` for Electron `39.6.0` |
| native dependency/addon | none declared | `Repository fact` |
| application IPC / preload API | none | `Repository fact` |
| active native rebuild setting | `electron-builder.yml`: `npmRebuild: false` | `Repository fact` |
| active ASAR unpack declaration | `resources/**` only | `Repository fact`; effective native layout unproved |
| signing configuration | `package.json` has `cscLink: null`; current signing is not operationally proved | `Repository fact` |
| build metadata | `package.json` and `electron-builder.yml` materially disagree | `Repository fact`; effective packaged configuration unproved |

Electron's release record identifies Electron `39.6.0`, Chromium
`142.0.7444.265`, and Node `22.22.0`
([Electron 39.6.0](https://releases.electronjs.org/release/v39.6.0)).
Electron officially supports only its latest three stable major releases.
The official schedule marks Electron 39 end-of-life on 2026-05-05; on this
planning date the supported stable lines are 41, 42, and 43. Therefore the
installed Electron 39 line is not a currently supported product baseline and
`VERSION-COMPAT-01` remains blocked. No version change is authorized here
([Electron schedule](https://releases.electronjs.org/schedule),
[Electron release timelines](https://www.electronjs.org/docs/latest/tutorial/electron-timelines)).

### 3.2 Controlling repository evidence

This plan is subordinate to:

- `docs/audits/READ_ONLY_OBSERVATION_ROOT_BOUNDARY_AUDIT.md`;
- `docs/audits/WINDOWS_NATIVE_OBSERVATION_PRIMITIVE_DECISION.md`;
- `AGENTS.md`;
- the current repository contracts and containment tests; and
- the exact source/configuration present at the entry commit of each future
  work package.

Later repository evidence supersedes this plan where the two conflict, but it
does not silently broaden implementation authority.

## 4. Current Blocking Evidence

The following evidence remains blocking:

1. component-wise root bootstrap feasibility;
2. `NtCreateFile` `RootDirectory` parent-relative open behavior;
3. no-follow component traversal;
4. reparse attribute, tag, and type classification;
5. handle-bound directory enumeration;
6. parent-relative reopening of each enumerated child name;
7. opened-child type, tag, and `FILE_ID_INFO` identity authority;
8. `FILE_ID_INFO` point-in-time stability and comparison rules;
9. TOCTOU and path/entry replacement resistance;
10. drive, DOS-device, and `subst` classification;
11. mapped network drive classification;
12. volume mount-point and volume-GUID correlation;
13. case-sensitive directory classification;
14. unsupported filesystem rejection;
15. packaged Electron native loading;
16. reproducible build and source-to-artifact provenance;
17. Authenticode signing, timestamp, and verification;
18. update atomicity and rollback;
19. addon/helper crash, hang, and resource isolation;
20. synthetic Windows filesystem validation; and
21. a supported Windows, architecture, drive, and filesystem matrix; and
22. verified-to-executed artifact identity and replacement resistance.

These are tracked by the matrix below. A documented API surface is not proof of
PalGuard's composed security property.

## 5. Evidence Closure Matrix

| Evidence ID | Question | Affected Route | Why Blocking | Required Artifact | Validation Method | Required Environment | Pass Criteria | Fail / Stop Criteria | Safety Constraints | Dependencies | Current Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `WIN-ROOT-01` | Can a trusted local drive/volume root handle be established before any untrusted component is opened? | A, B | An absolute final no-follow open does not validate intermediate ancestors | reviewed bootstrap contract, trace, negative-result table | official-contract review then isolated prototype trace | approved Windows synthetic lab | every candidate begins at a correlated local root handle; ambiguous mapping rejects | no safe starting handle, mapping disagreement, or absolute candidate open treated as authority | no real/user/Palworld paths; read-only handles only | `WIN-DRIVE-01`, `WIN-VOLUME-01`, `LAB-SYNTHETIC-01` | `DOCUMENTED_ONLY` |
| `WIN-OPEN-01` | Does `NtCreateFile` with `RootDirectory` open exactly one bounded child relative to the retained parent? | A, B | Component membership depends on parent-relative capability | API contract, native call trace, error map | contract review plus positive/negative isolated prototype | approved Windows lab and pinned SDK | only one validated component accepted; dot, separators, absolute/device names reject | resolution escapes parent contract, unsupported behavior, or ambiguous NTSTATUS | no create/write/delete access; bounded names | `WIN-ROOT-01`, `LAB-SYNTHETIC-01` | `DOCUMENTED_ONLY` |
| `WIN-REPARSE-01` | Can every opened component be inspected without following it and every reparse object rejected? | A, B | Unknown redirection breaks root containment | flag/access matrix, tag/type corpus results | `FILE_OPEN_REPARSE_POINT`/handle metadata experiment | controlled reparse-capable Windows lab | every ancestor and child reparse case rejects before descent/read | any followed reparse, unclassified tag accepted, or unsupported result treated as ordinary | empty allowlist; no target reads | `WIN-OPEN-01`, `LAB-SYNTHETIC-01` | `DOCUMENTED_ONLY` |
| `WIN-ENUM-01` | Which handle-bound directory enumeration API has a bounded, reviewable contract? | A, B | Path enumeration would reopen namespace authority | comparison report and selected API contract | compare `FileIdBoth*`, `FileIdExtd*`, `NtQueryDirectoryFile`; prototype selected candidate | pinned Windows/SDK/filesystem lab | enumeration starts from retained handle; buffers/count/restart/cancel/errors bounded; entries reopened relative | incomplete/malformed/unknown result accepted as complete; entry ID used as authority | entry names only; no path fallback | `WIN-OPEN-01`, `WIN-ID-01`, `LAB-SYNTHETIC-01` | `DOCUMENTED_ONLY` |
| `WIN-ID-01` | Can the actually opened child handle provide usable volume plus `FILE_ID_128` comparisons? | A, B | Enumeration/path facts cannot bind later work to the same object | identity lifetime contract and race results | `FileIdInfo` before/after bounded operations and replacement cases | approved NTFS lab plus rejected-filesystem lanes | equality/change semantics repeatable within defined lifetime; absent/changed identity rejects | partial/legacy ID accepted, reuse assumptions exceed evidence, or filesystem returns ambiguous data | identity never grants ownership/mutation | `WIN-OPEN-01`, `WIN-VOLUME-01`, `LAB-SYNTHETIC-01` | `DOCUMENTED_ONLY` |
| `WIN-TOCTOU-01` | Do retained handles and revalidation fail closed under rename, replace, junction swap, and concurrent changes? | A, B | Read-only path traversal remains attacker-controlled | adversarial schedule matrix and observed outcomes | deterministic race harness with repetition and bounded inconclusive result | isolated Windows lab | no replaced/reparse object is silently trusted; unstable/incomplete results are explicit | any escape, false stable result, unbounded retry, or false complete enumeration | dedicated temporary root; no production processes | `WIN-ROOT-01` through `WIN-ID-01`, `LAB-SYNTHETIC-01` | `NOT_STARTED` |
| `WIN-DRIVE-01` | Can local fixed, removable, mapped network, DOS-device, and `subst` roots be classified and correlated? | A, B | A drive letter is not proof of a local volume root | classifier decision table and mapping-change results | correlate `GetDriveTypeW`, `QueryDosDeviceW`, opened-handle evidence | controlled local, mapped, `subst`, removable lanes | local fixed classification requires agreeing evidence; every other/unknown mapping rejects | `subst`/network/removable accepted as local, mapping race ignored, or unavailable classifier accepted | no Registry/Steam discovery; test mappings lab-owned only | `LAB-SYNTHETIC-01` | `DOCUMENTED_ONLY` |
| `WIN-VOLUME-01` | Can mount point, volume GUID, filesystem, and opened-handle identity be correlated? | A, B | Mounts can cross volume/namespace boundaries | volume correlation contract and mismatch corpus | `GetVolumePathNameW`, `GetVolumeNameForVolumeMountPointW`, `GetVolumeInformationByHandleW`, handle ID comparison | controlled mounted-volume and ordinary-volume lab | expected root/GUID/serial/filesystem agree; mount/unknown/mismatch rejects | path-only result treated as authority or unsupported volume accepted | no volume mutation outside lab; mount setup requires separate approval | `WIN-DRIVE-01`, `LAB-SYNTHETIC-01` | `DOCUMENTED_ONLY` |
| `WIN-CASE-01` | Can per-directory case sensitivity be classified from the retained handle? | A, B | Name matching and duplicate assumptions change under case-sensitive directories | handle-query contract and mixed-case corpus | `GetFileInformationByHandleEx(FileCaseSensitiveInfo)` per retained directory | controlled Windows lab | disabled state is observed consistently for accepted scope; enabled/unknown/unavailable rejects | case-sensitive or unclassified directory accepted | no global setting changes; lab-owned directory only | `LAB-SYNTHETIC-01` | `DOCUMENTED_ONLY` |
| `NAPI-ABI-01` | Can an addon use only a pinned stable Node-API surface under the repository Electron runtime? | A | Node-API ABI stability does not prove Electron target compatibility or addon safety | API inventory, `NAPI_VERSION`, compiler/link record | source review and runtime version probe in approved prototype | pinned Electron, headers, MSVC/SDK | no V8/libuv/unstable Node C++ dependency; target version loads and reports expected contract | non-Node-API ABI dependency, wrong headers/lib, version mismatch, or undocumented surface | Main-only; no Renderer/preload import | `VERSION-COMPAT-01`, `BUILD-REPRO-01` | `DOCUMENTED_ONLY` |
| `ARTIFACT-EXEC-01` | Can the artifact whose signature, digest, and version were verified be proven identical to the artifact actually used by `process.dlopen` or process launch? | A, B | A path/file replacement after verification and before load/launch could execute an unverified binary | route-specific artifact binding contract, replacement-race test results, actual loaded/executed image identity record | deterministic replacement tests from post-verification through load/launch, including same-name/different-digest, duplicate, ASAR temp, and update-swap cases | disposable packaged-artifact test environment | verified artifact identity equals loaded/executed artifact identity, or a reproducible unreplaceable boundary is evidenced; uncertain binding does not start native observation | path-only preverification is treated as sufficient; post-verification replacement succeeds; executed artifact identity cannot be confirmed; or an ambiguous candidate is loaded/launched | synthetic packaged artifacts only; no real/user/Palworld paths; no native observation authorization | `BUILD-REPRO-01`, `SIGN-AUTHENTICODE-01`, `VERSION-COMPAT-01` | `NOT_STARTED` |
| `NAPI-PACKAGE-01` | Does the exact addon load only from the intended packaged Electron location and fail closed otherwise? | A | development loading does not prove packaged loading | preliminary package-layout/load record, followed by final signed inventory, ASAR/unpacked path record, and load matrix | first test unsigned disposable package feasibility; after build/signing evidence, install/launch the signed package and corrupt/missing/wrong-arch variants | disposable Windows VM | final expected signed/digest-matched addon loads; every negative variant disables observation | temp extraction ambiguity, wrong binary accepted, silent fallback, or dev-only success | no application release; synthetic operation only | `NAPI-ABI-01`, `BUILD-REPRO-01`, `SIGN-AUTHENTICODE-01`, `VERSION-COMPAT-01`, `ARTIFACT-EXEC-01` | `NOT_STARTED` |
| `NAPI-CRASH-01` | What happens to Main/application state on addon access violation, exception, or hang? | A | In-process native failure can terminate or block Main | crash/hang test report and recovery decision | fault-injection prototype in disposable VM | packaged Electron test VM | blast radius is explicitly accepted by final Gate; no user-data mutation or partial authority | unbounded Main hang, unsafe restart loop, or unacceptable app-wide crash impact | synthetic calls only; no persistent tokens/state | `NAPI-PACKAGE-01`, `LAB-SYNTHETIC-01` | `NOT_STARTED` |
| `HELPER-PROTOCOL-01` | Is a fixed authenticated/versioned helper protocol bounded and non-authoritative outside Main? | B | A generic process protocol could expose arbitrary filesystem/native operations | protocol schema, parser limits, authentication/lifetime model | contract fuzzing and negative-message corpus | isolated helper prototype Stage | fixed operations only; bounded frames; version/auth/session failures reject | arbitrary paths/flags/functions, confused-deputy token, parser ambiguity, or unbounded response | Main-only launcher; no shell; no Renderer/preload protocol | `VERSION-COMPAT-01`, `LAB-SYNTHETIC-01` | `NOT_STARTED` |
| `HELPER-ISOLATION-01` | Can helper crash/hang/resource abuse be contained and recovered without unsafe automatic restart? | B | Process isolation is only useful if lifecycle/resource policy works | process/job/timeout design and fault results | access violation, hang, oversized output, leak, exit-code tests | disposable Windows VM | Main remains responsive; handles/process terminate; observation disables; bounded manual recovery | orphan process/handle, unbounded wait/restart, partial result acceptance, or Renderer impact | least privilege; no inherited broad handles | `HELPER-PROTOCOL-01` | `NOT_STARTED` |
| `HELPER-PACKAGE-01` | Is the exact signed helper found, launched, and verified from the packaged application? | B | Search-path substitution or version drift defeats isolation | preliminary package-layout/launch record, followed by final signed binary inventory and launch path/digest/signature/version matrix | first test unsigned disposable package feasibility; after build/signing evidence, run installed-package positive/negative launch tests | disposable Windows VM | final only expected absolute packaged artifact with matching signature/digest/protocol launches | PATH/current-directory lookup, unsigned/wrong helper accepted, or silent fallback | no shell resolution; no external executable discovery | `HELPER-PROTOCOL-01`, `BUILD-REPRO-01`, `SIGN-AUTHENTICODE-01`, `VERSION-COMPAT-01`, `ARTIFACT-EXEC-01` | `NOT_STARTED` |
| `BUILD-REPRO-01` | Can source, toolchain, dependencies, and artifact inventory be reproduced and traced? | A, B | Untraceable native binaries cannot be reviewed or safely updated | locked build manifest, two clean-build reports, digests, SBOM/inventory, symbols policy | repeat clean builds on pinned images and compare normalized/bitwise output per approved definition | isolated Windows CI/VM with pinned MSVC, SDK, Node/Electron inputs | complete source-to-binary trace and repeatability threshold met | undeclared input, unexplained binary delta, missing source revision, or mutable dependency | no credentials in repo/logs; no publication | official contract closure | `NOT_STARTED` |
| `SIGN-AUTHENTICODE-01` | Can expected binaries be signed, timestamped, chain-verified, and rejected when unsigned/modified/mismatched? | A, B | Signature absence or weak verification enables substitution | SignTool transcript, certificate/timestamp policy, negative corpus, key-boundary design | sign in approved signing lane; `signtool verify /pa` plus digest/version checks | controlled signing service/VM; certificate acquisition separately approved | valid chain/timestamp/policy plus expected digest/version/protocol; all negative cases reject | warning treated as pass, expired/untimestamped behavior undefined, key exposed, modified binary accepted | no certificate purchase in this Stage; secrets outside repo | `BUILD-REPRO-01` | `DOCUMENTED_ONLY` |
| `UPDATE-ROLLBACK-01` | Can application/native-component updates be transactionally promoted, compatible, and recoverable to last known good? | A, B | Mixed versions and partial replacement can disable or corrupt the boundary | compatibility matrix, update transaction design, failure/rollback results | install old/new combinations; interrupt replacement; corrupt/missing/signature/protocol variants | disposable installed-app VM | incompatible pair never starts observation; no partial set becomes active; verified last-known-good recovery | partial active state, unsafe downgrade, rollback loop, unsigned artifact, or state requiring user-data repair | only PalGuard-owned components; never Palworld data | `BUILD-REPRO-01`, `SIGN-AUTHENTICODE-01`, `VERSION-COMPAT-01`, `ARTIFACT-EXEC-01`, applicable route package evidence (`NAPI-PACKAGE-01` or `HELPER-PACKAGE-01`) | `NOT_STARTED` |
| `VERSION-COMPAT-01` | Which Windows, Electron, Node-API, architecture, helper/addon protocol versions form an approved tuple? | A, B | `^` ranges and later updates can change the target | compatibility manifest and supported/negative tuple results | exact-version packaged tests and mismatch injection | pinned Windows VMs and artifact set | every accepted tuple explicit and reproducible; all other tuples reject | implicit semver acceptance, wrong architecture/version loads, or unsupported Electron line used | no dependency update in evidence planning | provisional tuple from Official API Contract Closure | `BLOCKED` |
| `LAB-SYNTHETIC-01` | Can a dedicated temporary Windows lab safely and repeatably produce all filesystem cases and clean them? | A, B | Primitive evidence cannot use real user or Palworld data | approved lab spec, root guard, fixture manifest, cleanup/leftover report | dry review before any fixture; later isolated setup/run/verify/cleanup | disposable Windows VM or dedicated test host | all objects confined to verified lab root; deterministic diagnostics; zero leftovers; host protections pass | root guard ambiguity, cleanup crosses lab root, privilege cannot be bounded, or leftover persists | separate explicit approval; never real Palworld/Steam/user paths | official API contract closure | `NOT_STARTED` |
| `SUPPORT-MATRIX-01` | Which Windows/filesystem/drive combinations are `SUPPORTED`, `UNSUPPORTED`, or `UNVERIFIED`? | A, B | Product policy cannot outrun classifiers and reproduced evidence | signed-off support matrix linked to evidence IDs | aggregate official support, lab results, package/build/signing/isolation results | all required approved lanes | `SUPPORTED` only where every blocking dependency passes; unknown stays `UNVERIFIED` | unsupported/unknown marked supported, classifier unavailable, or stale Electron/Windows baseline | initial NTFS local-fixed scope is proposal only | all `WIN-*`, route, `ARTIFACT-EXEC-01`, build, signing, update, lab evidence | `BLOCKED` |

## 6. Windows Primitive Evidence Plan

Microsoft documents `NtCreateFile` with an optional `RootDirectory` handle and
relative `ObjectName`, and documents `FILE_OPEN_REPARSE_POINT` as an open option
([NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile)).
This is evidence that the primitive exists, not evidence that PalGuard's
multi-call bootstrap is safe.

The future primitive work must use this sequence as a hypothesis to test:

```text
restricted drive-absolute lexical classification
  -> drive identifier + bounded single components
  -> drive/DOS-device/volume correlation
  -> trusted local drive/volume root handle
  -> root type/tag/filesystem/identity inspection
  -> one NtCreateFile parent-relative no-follow open per component
  -> type/tag/identity inspection of every opened component
  -> reject every reparse component
  -> promote only the final retained handle
```

### 6.1 Primitive evidence and non-guarantees

| Primitive | Evidence it can provide | What it does not guarantee | Planned decision |
| --- | --- | --- | --- |
| lexical classifier | candidate is a restricted drive-absolute form with bounded components | drive mapping, filesystem object identity, absence of reparse ancestors | reject every unsupported form before native access |
| `GetDriveTypeW` | fixed/removable/remote classification for a root path | absence of `subst`, retained-handle binding, stable mapping | correlate; never use alone |
| `QueryDosDeviceW` | DOS-device mapping for a drive identifier | stable global meaning across context/time or safe volume identity | reject unexpected/changing/unrecognized mappings |
| `GetVolumePathNameW` | volume mount point associated with a supplied path | path-independent authority or race freedom | observation to correlate only |
| `GetVolumeNameForVolumeMountPointW` | volume GUID path for a drive/mounted-folder root | support on every filesystem/network case or stable mapping | require agreement or reject |
| root-handle establishment candidate | a retained starting file object | that the candidate's drive/mapping classification was correct | method remains an open security decision |
| `NtCreateFile` + `RootDirectory` | a child open relative to an existing directory handle | safe component parsing, no-follow policy, race-free tree snapshot | test one bounded component only |
| `FILE_OPEN_REPARSE_POINT` | the opened component can be inspected as a reparse object rather than normal target traversal | validation of earlier ancestors or safety of an absolute final open | apply at every relative component open |
| `GetFileInformationByHandleEx(FileAttributeTagInfo)` | attributes and reparse tag from the opened handle | that a tag is safe or that unknown filters have safe semantics | initial reparse allowlist remains empty |
| `FileIdBothDirectoryInfo` / restart | handle-bound names and legacy entry IDs with continuation/restart | complete concurrent snapshot or final child identity authority | compare candidate only |
| `FileIdExtdDirectoryInfo` / restart | handle-bound names, tag field, and `FILE_ID_128` entry field | that enumeration metadata still names the object later opened | compare candidate only |
| `NtQueryDirectoryFile` | handle-bound enumeration with explicit buffers, restart, filtering, and filesystem-specific statuses | simple user-mode binding, complete concurrent snapshot, portable status behavior | compare candidate only |
| parent-relative reopen | actual child handle for an enumerated bounded name | that enumeration was complete or unchanged | opened child handle becomes observation subject |
| `GetFileInformationByHandleEx(FileIdInfo)` | volume serial plus `FILE_ID_128` for the opened object | eternal uniqueness, ownership, root membership by itself | point-in-time comparison only |
| `GetVolumeInformationByHandleW` | filesystem name/flags/serial for the opened handle | local-fixed origin, absence of mount/`subst`, SMB support | correlate; unknown/unsupported rejects |
| `FileCaseSensitiveInfo` | case-sensitive state for a retained directory handle | support on every Windows/filesystem tuple | query each accepted directory; enabled/unknown rejects initially |

Microsoft documents the directory information classes and their restart forms
in
[`FILE_INFO_BY_HANDLE_CLASS`](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class),
the extended entry layout in
[`FILE_ID_EXTD_DIR_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_extd_dir_info),
and concurrent-change and buffer/status behavior for
[`NtQueryDirectoryFile`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-ntquerydirectoryfile).

### 6.2 Bounds and stop conditions

The selected primitive contract must bound component length, buffer bytes,
entries per buffer, total entries, restart count, native call duration,
cancellation latency, handles, error/status translation, and cleanup time.

Stop primitive feasibility work with a `NO_GO_NATIVE` recommendation if it:

- cannot establish a trusted starting handle without trusting an unvalidated
  absolute candidate path;
- follows any reparse component before rejection;
- accepts an enumeration entry ID instead of reopening and inspecting the
  actual child;
- reports a changing directory as a guaranteed complete snapshot;
- retries indefinitely;
- cannot distinguish unsupported/unknown from supported; or
- needs write/delete/configuration authority.

## 7. Route Evidence Comparison

Only these routes are eligible for evidence collection:

- Route A: Custom C++ Node-API addon
- Route B: Separate signed helper executable

No score selects a route. A route remains ineligible if any mandatory threshold
fails, regardless of strengths elsewhere.

| Dimension | Route | Known | Unknown | Required Evidence | Pass Threshold | Route-specific Risk |
| --- | --- | --- | --- | --- | --- | --- |
| Windows primitive access | A | custom C++ can call required APIs | composed behavior unproved | all `WIN-*` artifacts through addon | identical fail-closed primitive results | native memory error is in Main |
| Windows primitive access | B | helper can call required APIs outside Electron ABI | process/protocol binding unproved | all `WIN-*` artifacts through helper | identical fail-closed primitive results | protocol can become broader than intended |
| Electron packaging | A | `.node` loading uses `process.dlopen` and needs real unpacked placement | effective current layout | `NAPI-PACKAGE-01`, `ARTIFACT-EXEC-01` | exact packaged addon inventory/load and verified-to-loaded identity pass | ASAR/temp extraction or wrong binary |
| Electron packaging | B | helper is an external executable | exact packaged absolute location/launch | `HELPER-PACKAGE-01`, `ARTIFACT-EXEC-01` | only verified packaged helper launches with matching executed identity | search-path substitution |
| ABI/runtime compatibility | A | Node-API is ABI-stable when used exclusively | exact Electron/Node-API/toolchain tuple | `NAPI-ABI-01`, `VERSION-COMPAT-01` | pinned tuple passes; mismatches reject | accidental V8/libuv/Node C++ ABI use |
| ABI/runtime compatibility | B | helper protocol can avoid Electron addon ABI | OS/runtime/protocol tuple | `HELPER-PROTOCOL-01`, `VERSION-COMPAT-01` | explicit protocol tuple passes | executable/OS API compatibility drift |
| crash isolation | A | addon executes in Main | acceptable blast radius | `NAPI-CRASH-01` | final audit explicitly accepts measured impact | access violation can terminate Main |
| crash isolation | B | process boundary can isolate faults | job/handle/lifecycle policy | `HELPER-ISOLATION-01` | Main remains safe and responsive | orphan/helper restart failure |
| hang/timeout recovery | A | synchronous native work can block caller | interruptibility | `NAPI-CRASH-01` | all operations bounded/cancellable | Main event-loop hang |
| hang/timeout recovery | B | Main can enforce process/IPC timeouts | termination and cleanup reliability | `HELPER-ISOLATION-01` | bounded terminate/cleanup without loop | blocked pipe or unkillable resource |
| input validation boundary | A | Main can call a fixed addon API | native parser/bounds | API contract and fuzz corpus | no arbitrary path/flag/function surface | JS/native type confusion |
| input validation boundary | B | Main can send fixed messages | authentication/framing/parser | `HELPER-PROTOCOL-01` | bounded authenticated session protocol | confused deputy/spoofed peer |
| output contract | A | Node-API can return typed bounded values | native corruption handling | malformed/corrupt return tests | invalid output disables session | corrupted process memory |
| output contract | B | protocol can carry bounded values | truncation/oversize/version handling | protocol negative corpus | malformed/oversize output rejects | desynchronization/truncation |
| code signing | A | packaged addon can be signed | verification point/policy | `SIGN-AUTHENTICODE-01` | signature + digest + version verified | signed but wrong addon |
| code signing | B | helper executable can be signed | verification before launch | `SIGN-AUTHENTICODE-01` | signature + digest + protocol verified | signed but wrong helper |
| update atomicity | A | addon/app must be one compatible unit | replacement/rollback behavior | `UPDATE-ROLLBACK-01` | no mixed active tuple | locked `.node`/partial package |
| update atomicity | B | helper/app/protocol must be one compatible unit | process-in-use replacement | `UPDATE-ROLLBACK-01` | no mixed active tuple | old helper remains running |
| rollback | A | removal can disable observation | last-known-good addon/app recovery | rollback matrix | verified recovery or Static Containment | addon load crashes before recovery |
| rollback | B | removal can disable observation | helper/process/state recovery | rollback matrix | verified recovery or Static Containment | orphan helper survives rollback |
| reproducible build | A | narrow C++ binding graph is possible | compiler/header/output reproducibility | `BUILD-REPRO-01` | approved repeatability threshold | Electron headers/link inputs |
| reproducible build | B | Electron ABI is not a build input | executable runtime/toolchain reproducibility | `BUILD-REPRO-01` | approved repeatability threshold | extra launcher/protocol code |
| debuggability | A | in-process symbols can show addon stack | production dump/privacy policy | symbol/dump plan | faults attributable without user-data leak | Main dump contains broader state |
| debuggability | B | helper can have separate logs/dumps | correlation and tamper policy | bounded diagnostic plan | route-specific fault evidence | cross-process correlation complexity |
| testability | A | direct API tests are possible | fault isolation/hang harness | packaged negative tests | repeatable positive/negative suite | crashing test host/Main |
| testability | B | protocol/process can be fault-injected | realistic launcher/auth harness | packaged negative tests | repeatable positive/negative suite | test-only protocol backdoor risk |
| distribution complexity | A | one native addon payload | rebuild/ASAR/signing tuple | artifact inventory | all required files explicit | per-Electron/arch packaging |
| distribution complexity | B | Electron ABI independent | helper/signing/protocol/lifecycle inventory | artifact inventory | all required files explicit | additional executable/process policy |
| failure blast radius | A | Main process is native failure boundary | Renderer/application effect | `NAPI-CRASH-01` | risk accepted by final route audit | entire Main termination |
| failure blast radius | B | helper process is primary failure boundary | repeated failure/recovery impact | `HELPER-ISOLATION-01` | Main/Renderer stay contained | restart storm/resource exhaustion |

User/save-data safety outranks distribution convenience, performance, and
implementation effort.

## 8. Packaged Electron Evidence

Node-API is ABI-stable across Node.js versions only when the addon uses
Node-API exclusively; V8, libuv, and Node.js C++ APIs do not share that
guarantee
([Node-API](https://nodejs.org/api/n-api.html)).
Electron documents that native modules may require rebuilding for Electron's
target ABI, architecture, headers, and `node.lib`
([Electron native Node modules](https://www.electronjs.org/docs/latest/tutorial/using-native-node-modules/)).

Electron also documents that `process.dlopen` requires a real path and may
cause extraction from ASAR, while explicitly unpacked native libraries reside
in `app.asar.unpacked`
([Electron ASAR archives](https://www.electronjs.org/docs/latest/tutorial/asar-archives)).
electron-builder documents `npmRebuild` and `asarUnpack`; its default
`npmRebuild` is true, while this repository explicitly sets false
([electron-builder configuration](https://www.electron.build/docs/configuration/)).

Future packaged evidence must separate:

1. development loading;
2. unpacked packaged-directory loading;
3. installed packaged-application loading; and
4. updated installed-application loading.

Package layout and pre-load verification are not sufficient by themselves.
Each route must bind the signature/digest/version-verified artifact to the
artifact actually loaded or launched and record the resulting image identity.
If the boundary between verification and execution cannot be shown to resist
replacement, native observation does not start.

Required negative cases:

| Case | Required result |
| --- | --- |
| architecture mismatch | load/launch rejected; observation disabled |
| missing binary | explicit fail-closed diagnostic; no fallback |
| corrupted binary | digest/signature/load verification rejects |
| unsigned binary | rejects before use |
| wrong-version binary | version/protocol tuple rejects |
| load failure | Main remains in Static Containment |
| startup failure | no partial native session/state |
| update version mismatch | update does not promote; last known good or Static Containment |
| unexpected ASAR/temp path | rejects; packaged inventory must identify the actual file |
| verified artifact replaced before load | replacement is detected; load is rejected and observation is disabled |
| verified helper replaced before launch | replacement is detected; launch is rejected and observation is disabled |
| same-name different-digest artifact | digest/identity mismatch rejects; no fallback |
| parent-directory replacement | parent replacement invalidates the binding; load/launch is rejected |
| ASAR extracted-file identity mismatch | actual extracted-file mismatch rejects; native observation does not start |
| update-time old/new artifact swap | mixed artifact identity/version set does not activate; last known good or Static Containment |
| actual process image mismatch | executed image identity mismatch rejects; observation is disabled |
| duplicate binary candidate | ambiguity rejects; no search-path selection |

This Stage does not build, package, install, launch, or modify Electron
configuration.

## 9. Build and Supply-Chain Evidence

### 9.1 Required build record

Each route must record:

- source commit and clean-tree status;
- pinned Windows image, architecture, MSVC toolset, Windows SDK, build system,
  Node/Electron headers, Node-API version where applicable, and environment;
- complete first- and third-party source/dependency provenance;
- clean dependency resolution and binary inventory;
- compiler/linker flags;
- generated files and deterministic-input policy;
- native artifact, symbols, manifest, installer, and metadata digests;
- release artifact identifiers; and
- removal procedure.

Two clean environments must repeat the build. The meaning of "reproducible"
remains an `Open question`: the later Build Evidence Stage must choose either
bit-for-bit equality or an approved normalized comparison that enumerates every
excluded nondeterministic metadata field. Unexplained differences fail.

Debug symbols must be retained in a restricted release-debugging store,
identified by artifact/source revision, excluded from ordinary distribution
unless explicitly approved, and reviewed for source/user-data leakage.

No new dependency is justified by this plan. Any future dependency requires its
own provenance, maintenance, license, install-script, transitive binary, and
removal review.

## 10. Signing Evidence

Microsoft documents that SignTool can sign, RFC 3161 timestamp, and verify
Authenticode signatures; `verify /pa` applies the default Authenticode policy,
builds the certificate chain, and produces success/failure/warning exit codes
([SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool)).
Microsoft recommends SHA-256/RFC 3161 timestamping for new signatures
([Timestamping Authenticode signatures](https://learn.microsoft.com/en-us/windows/win32/seccrypto/time-stamping-authenticode-signatures)).
For runtime verification, `WinVerifyTrust` with the Authenticode action reports
success only when its return value is exactly zero; it is not an `HRESULT`
([WinVerifyTrust](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/nf-wintrust-winverifytrust)).

The future signing evidence must define and test:

- signing identity and permitted subjects/issuers;
- SHA-256 file digest and RFC 3161 timestamp policy;
- signature, timestamp, certificate-chain, revocation/policy, and intended OS
  verification;
- behavior while the signing certificate is valid, expired with a valid
  timestamp, expired without an acceptable timestamp, revoked, untrusted, or
  unavailable;
- unsigned, modified-after-signing, wrongly signed, and warning-result
  rejection;
- release key/service access, separation of duties, audit logs, rotation,
  revocation, recovery, and incident response; and
- verification before addon use or helper launch.

Signature validity is necessary but insufficient. The artifact must also match
the release manifest's expected digest, architecture, version, route, and
protocol/Node-API tuple.

Certificate purchase, paid signing services, signing-key creation, and signing
are outside this Stage and require separate approval.

## 11. Update and Rollback Evidence

Update evidence concerns PalGuard-owned application/native components only. It
must never write, restore, or roll back Palworld data, mods, settings, or save
data.

Required compatibility/failure matrix:

| Installed condition | Required behavior |
| --- | --- |
| old application + new native component | do not activate unless tuple explicitly compatible |
| new application + old native component | do not activate unless tuple explicitly compatible |
| partial update | do not promote partial set |
| missing component | observation disabled |
| corrupted component | verification rejects |
| signature mismatch | verification rejects |
| protocol/Node-API mismatch | explicit incompatible diagnostic |
| startup failure after promotion | bounded rollback to verified last known good or Static Containment |
| runtime failure after promotion | disable native observation; rollback policy is explicit, bounded, and auditable |
| interrupted atomic replacement | old complete set remains active or no set activates |
| repeated failed rollback | stop automatically; remain Static Containment |

The future design must identify an immutable release unit, stage it separately,
verify signature/digest/inventory/compatibility, promote it through a documented
recoverable transaction, verify startup, and retain a bounded verified
last-known-good unit. It must not claim that Windows provides a general atomic
transaction for an arbitrary multi-file application tree. `ReplaceFileW` is a
single-file replacement primitive with explicit failure states, not proof of
whole-release atomicity
([ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)).
Any installer/package-manager transaction relied upon by a future route must be
fault-injected and evidenced. Rollback must never repair user data and must not
silently downgrade security policy.

electron-builder documents NSIS as an auto-updatable Windows target, but that
does not prove PalGuard's native-component atomicity or rollback
([electron-builder auto update](https://www.electron.build/docs/features/auto-update/)).

## 12. Crash and Isolation Evidence

Both routes must inject:

- access violation;
- uncaught native exception;
- process crash;
- hang and infinite wait;
- oversized and malformed response;
- unexpected exit/status;
- protocol/version mismatch;
- handle, memory, process, and temporary-resource leak; and
- repeated restart/recovery attempts.

Route A passes only if the final route audit explicitly accepts the measured
Main/application blast radius, all callable operations are bounded, and no
failure creates mutation authority, persistent token state, or unsafe automatic
re-entry. An in-process access violation that makes the required safety
properties unverifiable is grounds for `NO_GO_NATIVE` for Route A.

Route B passes only if the helper is launched by verified absolute artifact
identity, placed in a bounded process/job/lifetime policy, communicates over a
fixed authenticated/versioned protocol, times out and terminates cleanly, leaves
no orphan or inherited broad handle, and cannot enter an automatic restart
storm.

For both routes, Renderer/preload remain outside the native boundary. Main must
remain the only policy owner. No crash dump, log, or diagnostic may expose
unredacted absolute user paths or user file content.

## 13. Synthetic Windows Filesystem Lab Plan

### 13.1 Entry gate and isolation

No lab object is created by this Stage. A later Synthetic Lab Specification
must be independently approved before any filesystem fixture exists.

The lab must use a newly created, dedicated temporary root on a disposable
Windows VM or dedicated test host. Before setup and cleanup, it must resolve and
record the exact lab root, prove it is not a workspace root, home root, drive
root, Palworld, Steam, Workshop, MOD, `Saved`, save-data, server, or user
configuration path, and restrict every operation to that root or a separately
declared lab-owned drive/share.

Administrator/Developer Mode requirements must be per-case and off by default.
Privileged cases run in a separate lane. Cleanup is an explicit verified phase,
not an unconditional broad recursive delete.

### 13.2 Planned cases

| Case | Setup class | Expected result class |
| --- | --- | --- |
| normal NTFS directory | lab-owned ordinary directory | eligible only if all other checks pass |
| file symlink | lab-owned link/target | reparse rejected |
| directory symlink | lab-owned link/target | reparse rejected |
| junction | lab-owned junction/target | reparse rejected |
| volume mount point | separate approved lab volume | unsupported/mount rejected |
| `SUBST` drive | lab-owned temporary mapping | DOS-device mapping rejected |
| mapped network drive | isolated lab share | remote/mapped drive rejected |
| removable drive classification | dedicated removable/virtual lab media | unsupported/rejected |
| case-sensitive directory | lab-owned directory with approved setup | case-sensitive rejected initially |
| rename during traversal | deterministic actor schedule | unstable observation |
| replace during traversal | deterministic actor schedule | identity/type change rejected |
| reparse-point swap | deterministic actor schedule | reparse/unstable rejected |
| access denied | lab-owned ACL case | access denied, no bypass |
| sharing violation | controlled compatible/incompatible handle | explicit bounded failure |
| long path/component limits | bounded lab tree | accepted within approved bounds or explicit limit failure |
| unsupported filesystem | approved separate lab volume | unsupported/unknown rejected |
| unknown reparse tag | privileged isolated fixture if safely producible | unknown tag rejected |

Every case must specify prerequisite privilege, exact setup, expected diagnostic
code, maximum duration/resources, repeat count, evidence capture, cleanup, and
leftover detection. A skipped capability-dependent case is `UNVERIFIED`, never
`PASS`.

### 13.3 Cleanup and host protection

The lab runner must:

1. maintain a manifest of every object/mapping/process it creates;
2. close handles and stop actors before cleanup;
3. remove only manifest-owned objects after revalidating the lab root;
4. remove mappings/mounts through their specific inverse operations;
5. scan for leftovers, open processes/handles, and mappings;
6. fail the run if any leftover remains; and
7. destroy the disposable VM where cleanup cannot be proved.

No test may infer permission to touch a real Palworld environment.

## 14. Support Matrix Decision Method

Allowed classifications are:

- `SUPPORTED`: all blocking evidence for the exact tuple is current,
  reproducible, and passed;
- `UNSUPPORTED`: policy or reproduced evidence explicitly rejects the tuple;
- `UNVERIFIED`: evidence, classifier, environment, or current-version coverage
  is missing, stale, or contradictory.

The matrix key must include Windows edition/version/build, architecture,
Electron version/support state, Node-API or helper protocol version, drive
class, DOS-device/mount class, filesystem, and case-sensitivity state.

| Candidate | Initial planning classification | Evidence needed before `SUPPORTED` |
| --- | --- | --- |
| Windows 10 | `UNVERIFIED` | current Electron support, exact build, primitive/package/signing/isolation suite |
| Windows 11 | `UNVERIFIED` | exact build and all blocking evidence |
| Windows Server | `UNVERIFIED` | explicit product need, Electron support, server/filesystem/provider suite |
| x64 | `UNVERIFIED` | route artifact and packaged suite |
| arm64 | `UNVERIFIED` | separate toolchain/artifact/package suite |
| NTFS | `UNVERIFIED` | full local-fixed primitive and negative suite |
| ReFS | `UNVERIFIED` | dedicated identity/mount/enumeration evidence; initial proposal may reject |
| FAT / exFAT | `UNVERIFIED` | dedicated identity/case/reparse capability evidence; initial proposal may reject |
| local fixed drive | `UNVERIFIED` | correlated drive/DOS-device/volume/handle classifiers |
| removable drive | `UNVERIFIED` | classifier and replacement evidence; initial proposal may reject |
| mapped network drive | `UNVERIFIED` | drive/provider classification; initial proposal rejects |
| `SUBST` drive | `UNVERIFIED` | DOS-device mapping evidence; initial proposal rejects |
| volume mount point | `UNVERIFIED` | mount/GUID/handle correlation; initial proposal rejects |
| case-sensitive directory | `UNVERIFIED` | per-handle classification and name behavior; initial proposal rejects |
| unknown filesystem | `UNSUPPORTED` | fail-closed invariant; never promoted without a new reviewed tuple |

Limiting an initial product proposal to x64, supported Windows, local fixed
NTFS, non-reparse, case-insensitive directories is permissible as a future
proposal. It is not selected or approved here.

## 15. Future Work Packages

Each package requires explicit authorization and a new commit/Stage boundary.
Completion of one package does not authorize the next.

### 15.1 Official API Contract Closure

- Purpose: freeze the official primitive, Node-API, Electron, packaging,
  signing, and Windows support contracts.
- Scope: documents and headers only; select candidate APIs and error/bound rules.
- Non-Scope: code, package, build, fixture, process, signing.
- Entry Gate: this plan independently reviewed.
- Required Artifact: contract audit mapped to every `DOCUMENTED_ONLY` evidence row, plus a provisional Windows/Electron/architecture/native-component version tuple for experiments only.
- Validation: official-link freshness, header/version mapping, adversarial review.
- Exit Gate: no unresolved category error; prototype questions explicit; the provisional tuple is not a product support claim.
- Rollback / Removal: delete the audit; Static Containment unchanged.
- Explicit Approval Required: yes.

### 15.2 Synthetic Lab Specification

- Purpose: specify safe, repeatable, isolated Windows fixtures and cleanup.
- Scope: lab design and dry-run review only.
- Non-Scope: creating fixtures, links, mappings, volumes, or processes.
- Entry Gate: Official API Contract Closure accepted.
- Required Artifact: lab root guard, case manifests, privilege lanes, cleanup proof.
- Validation: destructive-target review and tabletop failure simulation.
- Exit Gate: independent safety approval; no ambiguous cleanup target.
- Rollback / Removal: delete specification; no created state.
- Explicit Approval Required: yes.

### 15.3 Isolated Windows Primitive Feasibility Prototype

- Purpose: determine whether the required component-wise and classification
  primitives work in the synthetic lab.
- Scope: minimal disposable native prototype for `WIN-*` evidence only.
- Non-Scope: Electron integration, product API, IPC, Renderer, real paths,
  shipping dependency, or mutation.
- Entry Gate: approved API contract and lab specification.
- Required Artifact: source, build manifest, bounded traces, negative/race results.
- Validation: all `WIN-*` cases with repetitions and cleanup verification.
- Exit Gate: primitive evidence reproducible or `NO_GO_NATIVE` recommendation.
- Rollback / Removal: destroy prototype artifacts and disposable lab/VM.
- Explicit Approval Required: yes; this planning document is not approval.

### 15.4 Electron Packaged Loading Experiment

- Purpose: establish preliminary unpacked and installed package-layout/load feasibility before final signed and reproducible verification.
- Scope: minimal route-specific unsigned disposable load/launch experiment for surviving route candidates.
- Non-Scope: final `NAPI-PACKAGE-01` or `HELPER-PACKAGE-01` PASS, signing, reproducibility claim, update claim, product filesystem feature, Renderer/preload API, release.
- Entry Gate: primitive feasibility evidence accepted; provisional Electron tuple pinned.
- Required Artifact: preliminary package inventory and positive/negative feasibility matrix.
- Validation: expected location plus missing/corrupt/wrong-version/wrong-architecture cases; unsigned status is recorded and cannot satisfy the final package-evidence Pass Criteria.
- Exit Gate: preliminary packaged feasibility is sufficient to enter §15.5; package evidence remains open.
- Rollback / Removal: uninstall disposable package and destroy VM/artifacts.
- Explicit Approval Required: yes.

### 15.5 Build / Signing / Update Evidence

- Purpose: prove source-to-binary provenance, repeatability, signature policy,
  compatibility, atomic update, and rollback.
- Scope: isolated CI/signing/update evidence for surviving route candidates.
- Non-Scope: public release, paid service/certificate without separate approval,
  Palworld data.
- Entry Gate: preliminary packaged feasibility from §15.4 accepted; final package evidence remains open.
- Required Artifact: build manifests, digests, signing transcript, update matrix,
  last-known-good recovery results, final signed/reproducible packaged revalidation
  for the applicable route, and the route artifact-binding contract, replacement-
  race outcomes, and actual loaded/executed image identity records.
- Validation: two clean builds, every negative signing/update case, all
  `ARTIFACT-EXEC-01` replacement cases, and the applicable final
  `NAPI-PACKAGE-01` or `HELPER-PACKAGE-01` load/launch matrix.
- Exit Gate: `BUILD-REPRO-01`, `SIGN-AUTHENTICODE-01`,
  `UPDATE-ROLLBACK-01`, `VERSION-COMPAT-01`, `ARTIFACT-EXEC-01`, and the
  applicable package evidence pass.
- Rollback / Removal: revoke test artifacts, remove credentials from workers,
  destroy VMs, retain audit evidence only.
- Explicit Approval Required: yes.

### 15.6 Crash / Isolation Evidence

- Purpose: measure and decide route failure blast radius.
- Scope: route-specific fault injection and bounded recovery.
- Non-Scope: product observation feature or automatic production restart.
- Entry Gate: packaged signed compatible artifacts available.
- Required Artifact: crash/hang/leak/oversize/malformed/restart results.
- Validation: Section 12 fault matrix in disposable VMs.
- Exit Gate: at least one route satisfies its mandatory isolation threshold, or
  `NO_GO_NATIVE`.
- Rollback / Removal: destroy fault artifacts/VMs; no persistent helper state.
- Explicit Approval Required: yes.

### 15.7 Final Route Decision

- Purpose: decide whether evidence permits a route-selection audit.
- Scope: evidence synthesis, support matrix, residual risk, and route eligibility.
- Non-Scope: route implementation, product integration, release.
- Entry Gate: every blocking Evidence ID has a final reviewed result.
- Required Artifact: immutable evidence index and independent review.
- Validation: reproduce critical results and verify no stale/missing dependency.
- Exit Gate: exactly one of `GO_ROUTE_SELECTION`, `NO_GO_NATIVE`, or
  `DEFER_NATIVE`.
- Rollback / Removal: decision can preserve Static Containment without data migration.
- Explicit Approval Required: yes.

## 16. Final Gate

### 16.1 `GO_ROUTE_SELECTION`

This result is eligible only when:

- every blocking evidence row is independently reviewed as passed;
- Windows primitive feasibility is reproducible;
- all required synthetic negative/race tests pass;
- packaged Electron behavior is confirmed for the exact tuple;
- build repeatability and artifact provenance satisfy the approved definition;
- signature, timestamp, chain, digest, version, and protocol verification work;
- for each route, the verified artifact identity matches the artifact actually
  loaded/launched, or a reproducible replacement-resistant execution boundary
  is evidenced;
- update promotion has no partially active set and rollback works;
- crash/isolation policy satisfies its route-specific threshold;
- the exact support matrix is approved; and
- at least one route satisfies every mandatory threshold.

`GO_ROUTE_SELECTION` authorizes only a route-selection audit. It does not select
a route and does not authorize implementation.

### 16.2 `NO_GO_NATIVE`

Recommend `NO_GO_NATIVE` if any of these is established:

- component-wise safety or a trusted starting handle cannot be proved;
- TOCTOU/replacement behavior cannot fail closed;
- unsupported/unknown states cannot be distinguished from supported;
- verified-to-executed artifact identity or replacement resistance cannot be
  established;
- package, signature, update, or rollback safety cannot be established;
- every remaining route has an unacceptable crash/hang blast radius; or
- required evidence cannot be reproduced.

### 16.3 `DEFER_NATIVE`

Recommend `DEFER_NATIVE` when feasibility is not disproved, but current cost,
supported environment, signing capability, toolchain, lab, staffing, or
evidence availability is insufficient.

During deferral, allowed work remains:

- domain-only and synthetic in-memory classification;
- contract/audit/documentation work;
- bounded parser work only where a separately approved Stage does not require
  filesystem authority; and
- Static Containment regression maintenance.

Stopped work remains:

- arbitrary or real filesystem observation;
- native addon/helper/prototype continuation outside an approved evidence Stage;
- root validation claims;
- IPC/preload/Renderer native exposure; and
- all mod, configuration, game-file, user-data, and save-data mutation.

## 17. Current Decision, Safety Record, and Open Questions

Current decision after this plan:

```text
Planning Decision: GO_EVIDENCE_PLANNING_ONLY
Native Route Decision: NONE
Decision: NO_GO_EVIDENCE_INSUFFICIENT
Static Containment: ACTIVE
Implementation Authorization: NOT GRANTED
```

Safety record:

- save data touched: **NO**
- real Palworld environment read: **NO**
- real Palworld environment write: **NO**
- synthetic filesystem objects created: **NO**
- junction/symlink/mount/mapping created: **NO**
- native code/prototype implemented: **NO**
- dependency changed: **NO**
- build/Electron configuration changed: **NO**
- package/install/signing executed: **NO**
- IPC/preload/Renderer changed: **NO**
- mutation added: **NO**

Open questions:

- the exact trusted drive/volume root-handle establishment primitive;
- the selected handle-bound enumeration API and bounded error contract;
- the accepted Windows/Electron/architecture baseline at experiment time;
- bit-for-bit versus normalized reproducible-build threshold;
- Authenticode certificate/provider/key boundary and expired-certificate policy;
- acceptable Route A Main-process blast radius;
- Route B protocol authentication and process/job design;
- atomic update mechanism and last-known-good retention; and
- whether cost and lab/signing availability lead to `DEFER_NATIVE`.

The plan stops here. No adjacent implementation, prototype, dependency update,
design change, or filesystem experiment is authorized.
