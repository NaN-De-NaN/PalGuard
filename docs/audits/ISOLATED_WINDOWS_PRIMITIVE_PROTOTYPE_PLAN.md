# Stage 2-CNE-C — Isolated Windows Primitive Prototype Plan

```text
Stage: Stage 2-CNE-C — Isolated Windows Primitive Prototype Plan
Planning Authorization: GRANTED
Prototype Implementation Authorization: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
Synthetic Fixture Creation: NOT GRANTED
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Static Containment: ACTIVE
```

Repository: `NaN-De-NaN/PalGuard`

Planning date: 2026-07-28 (Asia/Tokyo)

Requested model: GPT-5.6 Sol mid

Actual model: not exposed; not inferred

Execution environment: Codex App / Windows PowerShell

## Executive Decision

```text
Decision: GO_ISOLATED_PRIMITIVE_PROTOTYPE_IMPLEMENTATION_REVIEW
Native Route Decision: NONE
Prototype Implementation Authorization: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
Synthetic Fixture Creation: NOT GRANTED
Production Integration Authorization: NOT GRANTED
Static Containment: ACTIVE
```

This plan may proceed only to an independent review of whether one minimal
evidence-only prototype can be implemented. It does not authorize prototype
implementation, fixture creation, lab execution, Route A or Route B selection,
PalGuard or Electron integration, production use, packaging, or signing.

The planned evidence-only form is a disposable, standalone Windows native
console harness. A minimal C++ executable using the Windows SDK is the preferred
P0 candidate because it can call the required primitives directly without an
Electron or package dependency. This recommendation is prototype-only, does not
select a production route, and does not permanently exclude another language or
form from a later production review.

## Current Authorization Boundary

Stage 2-CNE-B is complete and selected
`GO_ISOLATED_PRIMITIVE_PROTOTYPE_PLANNING`. Static Containment remains active,
and the native route remains `NONE`.

Authorized here:

- planning and documentation;
- comparison of evidence-only forms;
- definition of P0 inputs, outputs, evidence, cleanup, and future Gates.

Not authorized:

- native source, addon, helper, controller, observer, or worker implementation;
- compilation, fixture creation, filesystem mutation, or lab execution;
- compiler, SDK, dependency, package, lockfile, or build-configuration change;
- IPC, preload, Renderer, Electron, packaging, signing, update, or production work;
- Palworld, Steam, MOD, configuration, save-data, or user-data access;
- Route A or Route B selection.

Live repository facts and execution results supersede stale planning facts but
do not silently broaden authorization.

## Prototype Purpose

The prototype has one problem:

> Determine whether handle-bound primitive observation can run inside an
> isolated Windows lab root and emit structured evidence.

It is an evidence-acquisition-only, disposable lab harness. It is not product
code, a production route, or a final safety proof. It is never called from
Electron, Main, Preload, or Renderer; never enters the normal build, package, or
release; never targets real Palworld, Steam, MOD, configuration, or save data;
and accepts only a fresh controller-owned root inside an approved lab boundary.

| Dimension | Evidence-only prototype form | Production route |
| --- | --- | --- |
| Purpose | Acquire bounded primitive evidence | Deliver supported PalGuard behavior |
| Current decision | Standalone native console harness preferred for review | `NONE` |
| Electron dependency | None | Undecided |
| Packaging/signing | Excluded | Undecided and unauthorized |
| Lifetime | Disposable and removable | Undecided |
| Result effect | Updates evidence status only | Requires a later route-selection Gate |

## Non-Goals

P0 does not address enumeration, reparse fixture creation, TOCTOU mutation,
junctions, symlinks, mount points, mappings, `SUBST`, DOS-device aliases,
network providers, removable volumes, case-sensitive directory creation, ACL
changes, Electron loading, Node-API ABI, IPC, signing, packaging, production
helpers, updater, rollback, UI, scanner, MOD detection, or production support.

P0 may observe an already-created ordinary lab root and ordinary child only
after fixture creation and execution receive separate approval. It must not
create, alter, delete, rename, or repair them.

## Evidence Mapping

The first implementation review covers P0 only. No row is `PASS` in this
planning Stage.

| Evidence ID | Question to prove | Required Windows primitive | Prototype phase | Required privilege | Fixture dependency | Expected artifact | Success condition | Unsupported condition | Failure condition | Deferred reason |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `WIN-ROOT-01` | Can the approved lab root be opened and correlated before child access? | restricted root bootstrap; native root handle; handle metadata; bounded drive/volume correlation | P0 | standard user | fresh ordinary root from an authorized controller | root identity and raw call records | read-only directory handle stays inside boundary and has complete identity evidence | required root/identity primitive safely unavailable for the tuple | mapping disagreement, ambiguous root, unknown error, reparse encounter, or path-only authority | P0 scope |
| `WIN-OPEN-01` | Can exactly one validated child be opened relative to the retained parent? | `NtCreateFile` with `OBJECT_ATTRIBUTES.RootDirectory`; explicit access/share/disposition/options; raw `NTSTATUS` | P0 | standard user | one ordinary declared child | operation and child-handle records | one component accepted; unsafe grammar rejects; no fallback | required option/profile has a known capability-absence result | escape, unexpected object, discarded status, fallback, or ambiguity | P0 scope |
| `WIN-REPARSE-01` | Can every component be inspected without following redirection? | `FILE_OPEN_REPARSE_POINT`; candidate `OBJ_DONT_REPARSE`; tag/type query | P1 | case-dependent | approved reparse corpus | tag/type/status matrix | every reparse/unknown tag rejects without target access | exact no-follow profile unavailable without fallback | target followed, unknown tag accepted, or unsupported becomes success | P0 creates no reparse fixture |
| `WIN-ENUM-01` | Can enumeration remain handle-bound with authoritative child reopen? | selected handle enumeration API; parent-relative reopen | P2 | standard user | declared mixed-entry corpus | bounded trace and reopen comparison | explicit completion and authoritative reopen for every entry | candidates safely unavailable | path enumeration, entry authority, malformed/incomplete result accepted | enumeration excluded from P0 |
| `WIN-ID-01` | Can the opened handle provide a usable point-in-time volume plus `FILE_ID_128` identity? | `GetFileInformationByHandleEx(FileIdInfo)` / `FILE_ID_INFO` | P0 | standard user | ordinary root and child | identity records before close | complete same-contract identity captured and repeat-query recorded | `FileIdInfo` safely unavailable | partial/legacy substitute, path equality, cross-API serial equality, or missing identity accepted | P0 observes point-in-time identity only |
| `WIN-TOCTOU-01` | Do retained handles fail closed during controlled replacement? | retained handles, identity requery, deterministic coordination | P3 | case-dependent | mutation corpus and actors | checkpoint and identity traces | every mutation yields a bounded explicit result | mutation/detector unavailable | escape, false stability, unbounded retry, unsynchronized timing | requires separate mutation and cleanup approval |
| `WIN-DRIVE-01` | Can local, remote, removable, DOS-device, and `SUBST` roots be classified? | `GetDriveTypeW`; `QueryDosDeviceW`; root-handle evidence | P4 | case-dependent | mapping/device lanes | classifier table | only agreeing evidence may support a later claim | required lane unavailable | unknown/changing/remote/removable/alias accepted | P0 creates no mappings |
| `WIN-VOLUME-01` | Can mount, GUID, filesystem, and handle identity be correlated? | `GetVolumePathNameW`; `GetVolumeNameForVolumeMountPointW`; `GetVolumeInformationByHandleW`; handle identity | P1 | setup may require separate privilege | disposable volume/mount lane | correlation record | same-contract observations agree; mismatch rejects | provider/API lane unavailable | path-only authority or cross-contract serial equality | P0 does not close mount/volume correlation |
| `WIN-CASE-01` | Can case state be classified from each retained directory handle? | `GetFileInformationByHandleEx(FileCaseSensitiveInfo)` candidate | P4 | observation standard; setup separate | both case-state lanes | per-handle state record | disabled observed for exact tuple; enabled/unknown rejects | class safely unavailable | inferred/default or ambiguous state accepted | P0 must not change case state |

## P0 Minimal Primitive Slice

```text
P0 — Root/Open/Identity Observation
Evidence: WIN-ROOT-01, WIN-OPEN-01, WIN-ID-01
```

P0 performs only:

1. validate a controller-produced manifest and fixed lab-boundary policy;
2. establish a read-only handle to the fresh declared root;
3. record root type and same-contract `FILE_ID_INFO`;
4. validate one declared child as exactly one bounded component;
5. open it relative to the retained root handle;
6. record call options, raw status, object type, and child identity;
7. repeat identity query on the same retained handles;
8. close all handles deterministically;
9. write required hashed artifacts outside the fixture root but inside the lab;
10. perform read-only leftover comparison and emit a final result.

P0 does not claim safe ancestor traversal, identity lifetime, TOCTOU resistance,
enumeration correctness, reparse coverage, or environment support.

The implementation review must freeze exact root-bootstrap calls; desired
access, share, disposition, options, and object attributes; component, manifest,
buffer, output, handle, and time limits; raw status capture points; accepted
object types; and the `OBJ_DONT_REPARSE` behavior. That flag remains an
unverified user-mode `NtCreateFile` candidate and must never silently fall back.

The `DWORD` serial from `GetVolumeInformationByHandleW` must never be assumed
equal to `FILE_ID_INFO.VolumeSerialNumber`.

P0 succeeds for one exact tuple only when all artifacts parse and share one run
ID; the boundary and root identity verify; declared calls occur without
fallback; complete handle-derived identities and raw results are recorded;
handles close; leftovers are fully classified; and artifact hashes verify. One
success is evidence for review, not product support or a route decision.

## Deferred Prototype Phases

| Phase | Evidence | Purpose | Entry dependency | Status |
| --- | --- | --- | --- | --- |
| P1 — Reparse and Volume Observation | `WIN-REPARSE-01`, `WIN-VOLUME-01` | no-follow/tag and volume profiles | accepted P0 review plus fixture/execution approval | Deferred; not automatic scope |
| P2 — Handle-bound Enumeration | `WIN-ENUM-01` | bound enumeration and reopen every entry | P0 evidence and API/profile review | Deferred |
| P3 — Deterministic Identity and TOCTOU | `WIN-ID-01`, `WIN-TOCTOU-01` | identity lifetime and replacement schedules | P0/P2 plus mutation, actor, cleanup, synchronization approval | Deferred |
| P4 — Drive, Mapping and Case-Sensitivity Matrix | `WIN-DRIVE-01`, `WIN-VOLUME-01`, `WIN-CASE-01` | classify mapping/provider/case tuples | dedicated environments and privilege lanes | Deferred |

P0 completion authorizes none of these phases.

## Candidate Prototype Forms

| Candidate | API/status capability | Isolation and reproducibility | P0 decision |
| --- | --- | --- | --- |
| Windows SDK native console harness | Direct API, raw status, relative open | standalone; pin MSVC/SDK and hash inputs/artifacts | Preferred evidence-only form |
| C++ test executable | Concrete minimal form of the native harness; deterministic handle wrappers possible | no package dependency; compiler/SDK must be frozen | Preferred P0 language candidate |
| Rust Windows API harness | Direct bindings and raw status possible | adds Rust/Cargo/crate provenance | Not selected for first P0; excess footprint for this question |
| PowerShell plus compiled helper | Helper still required; status crosses layers | adds script/interpreter/provenance surface | Excluded from P0 |
| N-API addon | Native API possible | shares Electron/ABI/rebuild/ASAR concerns | Excluded; mixes P0 with Route A |
| Standalone helper process | Direct API and strong process isolation | production launch/protocol binding still undecided | Harness is standalone, but Route B is not selected |

## Selection Criteria

The exact candidate must be reviewed for official API access; raw Win32 and
`NTSTATUS` preservation; parent-relative open; no-fallback reparse behavior;
reproducible source/compiler/linker/SDK/binary identity; toolchain availability;
standard-user operation; artifact/crash isolation; deterministic close and
cleanup; Electron independence; removability; and supply-chain footprint.

Reject a P0 form that requires Electron, npm dependencies, production packaging,
automatic elevation, arbitrary paths, a real user/game environment, or an
unreproducible toolchain.

## Input Manifest Contract

Only a manifest created by the separately authorized controller is input. The
observer accepts a bounded `runId`, not an arbitrary root path. It derives the
manifest location from a frozen lab parent and run ID. The lab parent is fixed
by the approved environment and is not read from current directory, environment
variables, registry discovery, or user input.

Required fields:

```text
schemaVersion
runId
createdAt
controllerBuildId
environmentTupleId
labBoundaryId
labRootRef
labRootRelativeComponents
expectedRootType
expectedRootIdentity
cases[]
artifactSinkRef
ownership[]
limits
```

Each P0 case contains:

```text
caseId
evidenceIds
phase
childComponent
expectedObjectKind
requestedOperationProfileId
expectedSupportDisposition
```

The root is new, empty before controller setup, and manifest-owned. Absolute
text is not authority; boundary, type, and handle identity are revalidated.
Repository root, user profile, Desktop, Documents, Downloads, AppData,
Palworld, Steam, MOD/config/save paths, Windows, and Program Files are explicit
deny targets even through aliases.

`childComponent` is one non-empty bounded component. Reject dot names,
separators, drive/UNC/device/native syntax, ADS syntax, embedded NUL, control or
invalid encoding, rooted/empty/oversized/normalization-changing values, reserved
device names, and any unmanifested value. Rejected input is not normalized into
accepted input. Absent, `null`, empty, zero, `false`, and empty arrays remain
distinct; malformed or missing required data stops before root open.

## Output Evidence Contract

The predeclared evidence sink is outside the fixture root but inside the
disposable lab boundary. Mandatory artifacts:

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

Every applicable record contains:

```text
schemaVersion
runId
caseId
evidenceId
phase
timestamp
monotonicSequence
hostFingerprint
osVersion
architecture
filesystemType
volumeIdentity
requestedOperation
observedResult
rawWin32Error
rawNtStatus
supportState
cleanupState
artifactHash
```

Identity records also contain `handleRole`, `objectKind`,
`volumeSerialNumber`, `fileId128`, `identityContract`, `queryAttempt`, and
`closeResult`.

`hostFingerprint` is a run-scoped digest of approved tuple fields, not a
username, profile path, machine name, credential, or unrelated inventory. Paths
use `LAB_ROOT` plus component indices. Files are versioned, capped UTF-8
JSON/JSONL and written using create-new and explicit close/flush semantics. The
implementation review must define partial/replacement rejection.
`run-summary.json` hashes all other artifacts and cannot succeed if one is
missing, malformed, unhashed, or inconsistent.

## Error and Support-State Taxonomy

```text
SUPPORTED
REJECTED
UNSUPPORTED
UNVERIFIED
FAILED
```

`SUPPORTED` means only that the exact prototype primitive/profile behaved as
required for the recorded tuple. `REJECTED` is a policy rejection.
`UNSUPPORTED` is known capability absence. `UNVERIFIED` is missing,
incomplete, stale, or contradictory evidence. `FAILED` is a contract,
unexpected-error, artifact, close, or cleanup failure.

Required error families:

```text
INPUT_INVALID
BOUNDARY_REJECTED
ROOT_IDENTITY_MISMATCH
OBJECT_TYPE_REJECTED
CAPABILITY_UNSUPPORTED
ACCESS_DENIED
SHARING_VIOLATION
ENTRY_NOT_FOUND
OBSERVATION_LIMIT_EXCEEDED
UNEXPECTED_NTSTATUS
UNEXPECTED_WIN32_ERROR
ARTIFACT_INCOMPLETE
HANDLE_CLOSE_FAILED
CLEANUP_FAILED
LEFTOVER_DETECTED
HOST_STATE_UNKNOWN
```

Original numeric `NTSTATUS` is retained at the call boundary. Win32 error is
retained separately. Unknown never becomes success; `UNSUPPORTED` is not merged
with `REJECTED`; `UNVERIFIED`, `FAILED`, cleanup failure, and missing artifacts
cannot pass; path or enumeration equality cannot establish identity.

## Lab Root Boundary

Environment priority:

1. disposable Windows VM;
2. dedicated test machine;
3. explicitly approved host with an isolated temporary parent.

The host is not the default. A future review fixes the exact environment,
immutable lab-parent policy, and prohibited-root inventory.

The controller selects a new run ID below the fixed parent, proves the root did
not pre-exist, and records parent/root identity. The observer validates the
manifest, boundary identifier, relative grammar, root type, and identity before
opening the root read-only. Child access is parent-handle-relative. Any mapping,
volume, type, identity, or boundary disagreement stops the run. Manifest, path
text, and enumeration output are locators or evidence, not sole authority.

## Privilege Model

P0 begins as standard user and never auto-elevates, bypasses UAC, enables
privileges, changes ACL/ownership, or changes Developer Mode. Access denied is
recorded, not retried as administrator. A future privileged case requires a
separate run, manifest, approval, tuple, artifact set, and cleanup review. If
cleanup cannot be proved first, it does not run. Privilege and Developer Mode
state are recorded without user identity.

## Fixture Ownership

This Stage creates no fixture. A future fixture contract provides one new root
per run, no shared cases, controller-created and manifest-registered objects
only, ordinary P0 root/child objects only, and identity/type capture after
creation. It never deletes an unregistered or mismatched object, follows or
deletes a reparse/mount target, recursively deletes by path text, or cleans
outside the verified run. Unknown objects are not adopted; they stop execution
and make host state `UNKNOWN`.

## Cleanup and Leftover Contract

P0 is observation-only, but its controller owns lifecycle:

```text
stop new operations
→ close and verify observer handles
→ stop and verify observer process
→ finalize evidence
→ compare declared identities without following reparses
→ stop on unknown or mismatch
→ remove only manifest-owned ordinary children
→ verify root empty and identity unchanged
→ remove the empty owned root
→ compare fixed-parent baseline
→ inventory evidence and process leftovers
```

Cleanup is type-specific and leaf-first. Broad recursion, target deletion,
path-only ownership, swallowed errors, or cleanup outside the verified root is
prohibited. `cleanup-result.json` records every inverse, identity, result, and
first failure. `leftovers.json` records applicable filesystem objects, reparses,
mappings, mounts, handles, processes, logs, and unknowns.

Cleanup failure prevents support/success and the next case, sets host state
`UNKNOWN`, emits manual recovery, and quarantines/reverts/destroys the
disposable VM unless cleanup is independently proved.

## Crash and Interrupt Recovery

Before execution the controller persists run/snapshot IDs, allowed boundary,
owned identities, processes, evidence sink, exact inverses, and last phase.
After crash, timeout, cancellation, interruption, or malformed artifact:

1. do not resume or create another case in that root;
2. inventory the declared run without mutation;
3. compare current identities/types with the recovery manifest;
4. execute only exact approved identity-matching inverses;
5. stop on the first unknown or mismatch;
6. emit `recovery-result.json` and `leftovers.json`;
7. revert/destroy the disposable VM if cleanup is not proved.

`recovery-result.json` records `schemaVersion`, `runId`, `snapshotId`,
`lastCompletedPhase`, `trigger`, `inventoryResult`, every attempted inverse and
identity comparison, `firstUnknown`, `hostState`, `manualRecoverySteps`,
`leftoversArtifactHash`, and its own artifact hash. It is mandatory after any
crash/interrupt path and is referenced from `run-summary.json`.

Host recovery is manual and needs renewed approval. Retries are bounded and
never retry-until-success.

## Deterministic Synchronization

P0 has no mutation actor; it orders artifacts with a monotonic sequence and
explicit phases. A deferred TOCTOU phase uses a named/manual-reset event,
barrier, named-pipe handshake, explicit checkpoint, or controller/observer
coordination:

```text
observer records checkpoint and blocks
→ controller verifies it
→ controller performs one authorized lab-only mutation
→ controller records and confirms mutation
→ controller releases observer
→ observer resumes the exact operation and records status/identity
→ cleanup begins
```

Sleep, polling delay, scheduler luck, and retry-until-desired-outcome are not
primary synchronization.

## Build Reproducibility Plan

No toolchain is installed or changed here. The implementation review must:

1. inventory MSVC Build Tools, compiler, linker, Windows SDK, headers,
   libraries, and architecture in the disposable image;
2. freeze one exact x64 tuple with versions and hashes;
3. build offline with no package-manager or network fetch;
4. record compiler/linker commands, source hashes, warnings, binary hash,
   imports, and debug-symbol policy;
5. rebuild in a fresh copy of the same image and compare defined fields;
6. reject a missing, changed, unpinned, or unreproducible tuple.

Proposed future implementation file allowlist:

```text
tools/windows-primitive-p0/README.md
tools/windows-primitive-p0/p0_observer.cpp
tools/windows-primitive-p0/p0_manifest.schema.json
tools/windows-primitive-p0/p0_artifact.schema.json
tools/windows-primitive-p0/p0_observer.vcxproj
tools/windows-primitive-p0/p0_observer.vcxproj.filters
```

Review may narrow the list; expansion or relocation requires explicit review.
No binary, intermediate, fixture, manifest, artifact, or SDK file is tracked.
`package.json`, lockfiles, Electron config, `src/**`, and `tests/**` remain out
of scope unless a later user-approved Stage changes them.

## Validation Plan

Before implementation authorization:

- independently review root guards and prohibited roots;
- trace every accepted input to a schema field and rule;
- freeze APIs, access/share/disposition/options, bounds, and raw error capture;
- verify file allowlist and removal;
- verify no Electron, package, fixture, or execution dependency;
- dry-review cleanup targets;
- prove negative and unsupported results cannot become success.

Future implementation-only validation uses a clean offline build, static review
for handles/buffers/integers/errors, import review, and source/binary hashes. It
executes no lab case without separately granted fixture and execution authority.

Future P0 execution validation, when authorized, includes ordinary root/child,
lexical negatives before unsafe open, not-found/access-denied/unsupported and
unknown-status preservation through safe controlled lanes, same-handle identity
repeat, deterministic close, cleanup/leftover proof, schemas/hashes, and
independent artifact review. It never touches repository, user, Palworld, or
Steam roots.

## Removal and Rollback

The harness remains outside product source, build, dependencies, Electron,
packaging, and runtime. Removal verifies no process uses it; inventories files
against the allowlist; disposes generated output through the lab-image or exact
manifest contract; removes source only in a separately reviewed repository
change; runs repository checks; and verifies no product import, IPC, dependency,
package, or build reference. Rollback never deletes unknown content. Reverting
or destroying the disposable VM is preferred when state is unproved.

## Future Implementation Entry Gate

Implementation may be requested only after independent review confirms:

```text
prototype form: standalone evidence-only Windows native console harness
P0 scope: WIN-ROOT-01, WIN-OPEN-01, WIN-ID-01 only
non-scope: fixed
file allowlist: fixed or narrowed
toolchain: exact MSVC/SDK/compiler/linker/architecture tuple frozen
input manifest: schema, fixed boundary, run ID, lexical rules approved
output evidence: schemas, caps, hashes, partial-write handling approved
error and support taxonomies: raw-code and no-PASS rules approved
privilege: standard user, no automatic elevation
lab boundary: exact disposable environment and fixed parent approved
fixture ownership: manifest and identity contract approved
cleanup and leftovers: exact inverses and detectors dry-reviewed
crash recovery: recovery manifest and VM disposition approved
build and validation: offline reproducible procedures approved
removal: product-independent rollback approved
stop conditions: accepted without exception
```

Also required: independent review `PASS`; explicit user authorization for the
implementation Stage; fixed branch, live base, and paths; fixed environment;
implementation, fixture creation, and lab execution treated as three separate
permissions; `Native Route Decision: NONE`; and production integration still
not granted. Implementation authorization alone does not grant compilation,
fixture creation, or execution outside its exact Stage.

## Stop／No-Go Conditions

Return `NO_GO_SAFE_PROTOTYPE_NOT_FEASIBLE` if the lab root cannot be fixed;
arbitrary paths/environment/current directory remain authority; identity or
ownership is incomplete; cleanup needs unknown or broad deletion; admin is the
default; only a real/non-disposable environment works; raw status, identity, or
hashes cannot be preserved; state taxonomies collapse; the toolchain cannot be
frozen; artifacts cannot be isolated; Electron or a production route is
required; cleanup failure allows continuation; recovery is undefined; evidence
mapping is ambiguous; or P0 completion cannot be mechanically checked.

Return `PARTIAL_PROTOTYPE_PLAN` when the safety model appears repairable but any
Entry Gate item is unspecified. A partial plan cannot authorize implementation.

## Open Questions

1. Which exact installed MSVC and Windows SDK tuple will be frozen in the VM?
2. Which exact `NtCreateFile` option profile is buildable and observable,
   especially for `OBJ_DONT_REPARSE`?
3. Which restricted root-bootstrap sequence avoids treating path resolution as
   final authority?
4. What later evidence bounds `FILE_ID_INFO` lifetime and replacement behavior?
5. Which enumeration, reparse, mapping, volume, and case profiles will deferred
   phases select?
6. What repetitions and environment matrix would support a later claim? One P0
   result is insufficient.

None authorizes implementation or broadens P0.

## Planning Completion Record

```text
Plan sections: COMPLETE
Evidence mapping: COMPLETE
P0 single-problem scope: DEFINED
Deferred phases: EXCLUDED FROM P0
Evidence-only prototype form: PREFERRED FOR IMPLEMENTATION REVIEW
Production route: NONE
Prototype implemented: NO
Synthetic fixture created: NO
Lab executed: NO
Native code created: NO
Dependency changed: NO
Electron/IPC/product integration changed: NO
Real Palworld/Steam environment accessed: NO
Static Containment preserved: YES
```
