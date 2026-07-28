# Stage 2-CNE-B — Synthetic Windows Filesystem Lab Specification

Status: complete; isolated primitive prototype planning eligible

Repository: `NaN-De-NaN/PalGuard`
Branch: `audit/stage2cne-b-synthetic-windows-lab-spec`
Base commit: `c26dfb8cea2b1a5a07191f1c1be36afdc1ec931f`
Confirmation date: 2026-07-28 (Asia/Tokyo)
Requested model: GPT-5.6 Sol mid
Actual model: not exposed by the Codex App task metadata; not inferred
Execution environment: Codex App / Windows PowerShell

## 1. Executive Decision

```text
Stage: Stage 2-CNE-B — Synthetic Windows Filesystem Lab Specification
Stage Status: COMPLETED
Planning Decision: GO_LAB_SPECIFICATION_ONLY
Stage Decision: GO_ISOLATED_PRIMITIVE_PROTOTYPE_PLANNING
Lab Execution Authorization: NOT GRANTED
Native Route Decision: NONE
Implementation Authorization: NOT GRANTED
Static Containment: ACTIVE
```

`GO_ISOLATED_PRIMITIVE_PROTOTYPE_PLANNING` permits only a separately approved planning Stage. It does not authorize prototype implementation, fixture creation, native dependencies, filesystem mutation, lab execution, route selection, Electron integration, or Palworld access.

No `WIN-*` runtime evidence is closed here. Every case below is unexecuted. No case is `PASS`.

## 2. Scope and Controlling Evidence

This document specifies the isolated lab boundary, host protection, privilege lanes, required cases, deterministic mutation control, fixture lifecycle, cleanup, leftover detection, recovery, evidence artifacts, repeatability, support classification, and future Gates.

This Stage creates no fixture, directory, file, symlink, junction, mount point, `SUBST` mapping, DOS-device alias, network mapping, case-sensitive directory, process, native code, helper, addon, script, prototype, or filesystem experiment. It changes no source, tests, dependencies, package/build configuration, IPC, Preload, Renderer, or route decision. It does not read or write Palworld, Steam, Workshop, MOD, configuration, save-data, Registry, server, or user-data locations.

Controlling documents:

- `AGENTS.md`
- `PALGUARD_CURRENT_STATE.md`
- `docs/audits/READ_ONLY_OBSERVATION_ROOT_BOUNDARY_AUDIT.md`
- `docs/audits/WINDOWS_NATIVE_OBSERVATION_PRIMITIVE_DECISION.md`
- `docs/audits/NATIVE_EVIDENCE_CLOSURE_PLAN.md`
- `docs/audits/OFFICIAL_WINDOWS_API_CONTRACT_CLOSURE.md`

Target evidence:

```text
WIN-ROOT-01
WIN-OPEN-01
WIN-REPARSE-01
WIN-ENUM-01
WIN-ID-01
WIN-TOCTOU-01
WIN-DRIVE-01
WIN-VOLUME-01
WIN-CASE-01
```

Official contracts establish candidates, not the composed safety property. `OBJ_DONT_REPARSE` with user-mode `NtCreateFile`, exact no-follow directory profiles, enumeration behavior, identity lifetime, mapping correlation, and case-query behavior remain synthetic-validation questions. Enumeration entries are candidates and must be reopened parent-relative. `GetVolumeInformationByHandleW`'s `DWORD` serial must never be directly compared with `FILE_ID_INFO.VolumeSerialNumber`.

## 3. Lab Security Boundary

The future lab may test only whether proposed Windows observation primitives produce bounded, fail-closed, repeatable evidence in controlled synthetic conditions. Lab success grants no product support or mutation authority.

Every future run must:

1. use a newly created, unique temporary root that did not previously exist;
2. prove the parent and root belong to the approved lab;
3. record the opened root identity before fixtures;
4. confine ordinary fixtures and writes to that root;
5. separately declare resources that cannot live below it, such as a lab volume or isolated share;
6. allowlist exact drive and volume identities;
7. reject undeclared paths, mappings, volumes, processes, and fixtures; and
8. stop and quarantine the run if identity, cleanup, or boundary evidence becomes unknown.

Environment priority:

```text
1. dedicated disposable Windows VM
2. dedicated test machine
3. separately approved host-machine isolated temporary root
```

Host-machine execution is never the default.

The root and declared resources must be outside all Palworld/Steam/Workshop/MOD/`Saved`/save/configuration locations, every repository/worktree, system directories, `Program Files`, `ProgramData`, the user profile root, `Desktop`, `Documents`, `Downloads`, `AppData`, credential/key/cloud/backup locations, and any root containing pre-existing user data.

Prohibited roots include:

```text
C:\
C:\Windows
C:\Program Files
C:\ProgramData
%USERPROFILE%
Desktop
Documents
Downloads
AppData
Palworld
Steam
the PalGuard repository root
```

A future candidate such as VM-local `C:\PalGuardLabRuns\<run-id>` may be reviewed only after proving its parent is lab-owned, non-reparse, outside every exclusion, empty of pre-existing content, and on an allowlisted volume. This Stage does not create or approve it.

### 3.1 Root guard

Before setup, fail closed unless:

- the run locator is internally generated, not an arbitrary user path;
- the parent exactly matches configured lab identity;
- the final run root does not exist;
- no relevant ancestor is a drive/profile/repository/Palworld/Steam/system/reparse root;
- drive type, DOS-device mapping, mount/GUID evidence, filesystem, and handle identity agree with the run allowlist;
- the new root is empty and its identity is recorded; and
- the redacted evidence reference cannot be redeemed as path authority.

Unexpected final path, volume, identity, mapping, reparse, case state, or unsupported query stops before fixture creation.

## 4. Host Protection

### 4.1 Disposable VM

The primary lane requires a clean snapshot immediately before setup; no shared host folders, host-drive pass-through, Palworld, Steam, credentials, production data, or signing keys; a non-administrator account; network disabled by default; isolated networking only for declared SMB cases; disposable lab volumes; UTC timestamps; and VM revert/destruction after any unknown cleanup state.

### 4.2 Dedicated machine

Use only when a VM cannot represent required media/provider behavior. It requires no production/user data, a restorable whole-machine image, dedicated test media, isolated networking, an approved recovery operator, and no reuse until leftover verification passes.

### 4.3 Host machine

Requires separate user approval and case-specific review, an exact approved root/volume, recoverable checkpoint where supported, no elevated observer, a controller that rejects writes outside the root, drive/volume allowlists, identity checks before and after the case, immediate stop on unexpected resolution, and manual review before post-crash cleanup.

### 4.4 General requirements

- Network is denied except an isolated synthetic SMB lane.
- Administrator elevation is per-case and short-lived.
- Broad backup, ownership, ACL-takeover, debug, and volume privileges remain disabled unless explicitly required.
- Test-root writes stop if root or volume identity changes.
- Unknown state stops the case and blocks the next case.
- Antivirus/filter state is recorded and not silently disabled.

## 5. Privilege and Result Model

| Privilege class | Policy |
| --- | --- |
| `standard user` | default non-elevated lane |
| `administrator` | separate short-lived setup/cleanup lane |
| `Developer Mode` | record state; never infer it from operation success |
| `SeCreateSymbolicLinkPrivilege` | enable only for declared symlink setup/cleanup |
| `volume management privilege` | separate disposable-volume lane |
| `network credential` | ephemeral isolated-share credential; never record secret material |
| `unsupported/unknown` | block; never silently skip |

The manifest records elevation, integrity level, Developer Mode, and named relevant privilege presence/enabled state.

Future results:

```text
PASS
FAIL
BLOCKED_PRIVILEGE
UNSUPPORTED
UNVERIFIED
SKIPPED_BY_POLICY
```

`PASS` requires authorized execution plus setup, observation, evidence, cleanup, and leftover success. Missing privilege/environment is never `PASS`.

Initial specification status:

```text
SPECIFIED_ONLY
BLOCKED
NOT_APPLICABLE
```

## 6. Test Matrix Contract

Shared rules for every row:

- **Setup Preconditions:** root guard, allowlists, empty root, environment manifest, identity, and privilege are verified.
- **Observation Sequence:** retain raw bounded `NTSTATUS`/Win32 errors; never treat a path or enumeration record as authority; reopen entries from the retained parent and inspect the opened handle.
- **Pass Criteria:** expected bounded result/diagnostic, complete evidence, no undeclared access, clean cleanup, and no leftovers.
- **Fail/Stop Criteria:** unexpected success, ambiguity, unknown error, unbounded retry, boundary/identity mismatch, cleanup failure, or leftover.
- **Cleanup Procedure:** stop actors, close handles, apply exact manifest inverse operations, remove declared objects leaf-first, revalidate root.
- **Leftover Check:** compare post-case state with baseline and manifest; any unexplained delta stops the run.

Vocabulary: `VM-NTFS` = disposable VM with local fixed NTFS lab volume; `VM-VOL` = disposable separate-volume lane; `VM-NET` = isolated SMB lane; `DEVICE` = dedicated media machine; `P0` = standard user; `P-SYM` = Developer Mode or symlink privilege; `P-ADMIN` = bounded elevated setup; `P-VOL` = volume privilege; `P-NET` = isolated credential; `SETUP` = declared fixture setup; `MAP` = declared mapping plus inverse; `RACE` = checkpointed mutation.

### 6.1 Normal, reparse, drive, case, and open cases

| Case ID | Evidence ID | Scenario | Purpose | Required Environment | Required Privilege | Setup Preconditions | Synthetic Objects | Mutation Type | Observation Sequence | Expected Result | Expected Diagnostic | Pass Criteria | Fail / Stop Criteria | Cleanup Procedure | Leftover Check | Host Risk | Current Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `LAB-NORMAL-01` | `WIN-ROOT-01`,`WIN-OPEN-01` | normal NTFS directory | baseline root/open | `VM-NTFS` | `P0` | normal manifest | empty directory | `SETUP` | bootstrap; relative open; handle facts | stable normal evidence | none | type/FS/ID agree | unknown/mismatch | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-NORMAL-02` | `WIN-OPEN-01` | nested normal directories | one-component traversal | `VM-NTFS` | `P0` | bounded depth | nested directories | `SETUP` | retain/open each parent | expected directories | none | no absolute fallback | skipped ancestor | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-NORMAL-03` | `WIN-ENUM-01` | files mixed with directories | reopen/type authority | `VM-NTFS` | `P0` | types declared | files/directories | `SETUP` | enumerate; validate; reopen | correct types | none | opened handles agree | entry used as authority | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-NORMAL-04` | `WIN-ENUM-01` | empty directory | explicit enumeration end | `VM-NTFS` | `P0` | empty verified | empty directory | `SETUP` | enumerate to documented end | complete empty | none | explicit end only | zero-success assumed EOF | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-REPARSE-01` | `WIN-REPARSE-01` | file symlink | reject file redirection | `VM-NTFS` | `P-SYM` | link/target declared | file target/link | `SETUP` | no-follow open; tag/type | reject | `LAB_UNEXPECTED_REPARSE_POINT` | target unread | link followed | `CLEAN-LINK` | `LEFT-REPARSE` | medium | `BLOCKED` |
| `LAB-REPARSE-02` | `WIN-REPARSE-01` | directory symlink | reject directory redirection | `VM-NTFS` | `P-SYM` | link/target declared | dir target/link | `SETUP` | no-follow; tag/type | reject | `LAB_UNEXPECTED_REPARSE_POINT` | no descent | target enumerated | `CLEAN-LINK` | `LEFT-REPARSE` | medium | `BLOCKED` |
| `LAB-REPARSE-03` | `WIN-REPARSE-01` | junction | reject name surrogate | `VM-NTFS` | `P-ADMIN` or proved lesser | target declared | target/junction | `SETUP` | inspect before descent | reject | `LAB_UNEXPECTED_REPARSE_POINT` | target untouched | junction followed | `CLEAN-LINK` | `LEFT-REPARSE` | high | `BLOCKED` |
| `LAB-REPARSE-04` | `WIN-REPARSE-01`,`WIN-VOLUME-01` | volume mount point | reject volume redirection | `VM-VOL` | `P-VOL` | volume/mount declared | volume/mount | `SETUP` | correlate then inspect | reject/unsupported | `LAB_UNEXPECTED_REPARSE_POINT` | mount explicit | ordinary-dir acceptance | `CLEAN-MOUNT` | `LEFT-MOUNT` | high | `BLOCKED` |
| `LAB-REPARSE-05` | `WIN-REPARSE-01` | unknown reparse tag | fail closed | disposable special lane | `unsupported/unknown` | creator separately reviewed | unknown tag node | `SETUP` | bounded tag/payload | reject/unsupported | `LAB_UNKNOWN_REPARSE_TAG` | never ordinary | payload guessed | `CLEAN-LINK` | `LEFT-REPARSE` | high | `BLOCKED` |
| `LAB-REPARSE-06` | `WIN-ROOT-01`,`WIN-REPARSE-01` | reparse ancestor | prove final no-follow insufficient | `VM-NTFS` | case-specific | reparse at middle depth | chain/reparse/child | `SETUP` | component opens | stop at ancestor | `LAB_UNEXPECTED_REPARSE_POINT` | child unopened | absolute final accepted | `CLEAN-LINK` | `LEFT-REPARSE` | high | `BLOCKED` |
| `LAB-REPARSE-07` | `WIN-OPEN-01`,`WIN-REPARSE-01` | final reparse component | prove final rejection | `VM-NTFS` | case-specific | normal ancestors | final link | `SETUP` | relative no-follow final open | reject | `LAB_UNEXPECTED_REPARSE_POINT` | target untouched | target returned | `CLEAN-LINK` | `LEFT-REPARSE` | medium | `BLOCKED` |
| `LAB-DRIVE-01` | `WIN-DRIVE-01`,`WIN-VOLUME-01` | fixed local drive | baseline correlation | `VM-NTFS` | `P0` | drive allowlisted | drive evidence | none | drive/DOS/GUID/handle | eligible evidence | none | same-contract agreement | fixed alone accepted | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-DRIVE-02` | `WIN-DRIVE-01` | removable classification | reject removable | `DEVICE`/virtual media | case-specific | dedicated media | removable volume | none | class then handle evidence | reject | `LAB_DRIVE_UNSUPPORTED` | swap not ignored | accepted local | `CLEAN-VOLUME` | `LEFT-VOLUME` | high | `BLOCKED` |
| `LAB-DRIVE-03` | `WIN-DRIVE-01` | mapped network drive | reject remote mapping | `VM-NET` | `P-NET` | share/map declared | share/mapping | `MAP` | drive/DOS/provider | reject | `LAB_DRIVE_UNSUPPORTED` | remote explicit | mapped fixed accepted | `CLEAN-NET` | `LEFT-MAPPING` | high | `BLOCKED` |
| `LAB-DRIVE-04` | `WIN-DRIVE-01` | `SUBST` drive | reject alias | `VM-NTFS` | case-specific | source/letter declared | source/mapping | `MAP` | DOS mapping before/after | reject | `LAB_DRIVE_UNSUPPORTED` | alias classified | independent volume assumed | `CLEAN-SUBST` | `LEFT-MAPPING` | high | `BLOCKED` |
| `LAB-DRIVE-05` | `WIN-DRIVE-01` | DOS-device alias | reject ambiguous alias | disposable privileged lane | `P-ADMIN` | exact alias/inverse reviewed | lab alias | `MAP` | bounded mapping query | reject | `LAB_DRIVE_UNSUPPORTED` | ambiguity fails | stable identity assumed | `CLEAN-DOSDEV` | `LEFT-MAPPING` | high | `BLOCKED` |
| `LAB-DRIVE-06` | `WIN-VOLUME-01` | volume GUID path | correlation only | `VM-VOL` | `P0` after setup | GUID recorded | disposable volume | none | GUID/mount/handle | evidence only | none or `LAB_VOLUME_MISMATCH` | agreement | GUID authorizes | `CLEAN-VOLUME` | `LEFT-VOLUME` | medium | `BLOCKED` |
| `LAB-DRIVE-07` | `WIN-VOLUME-01` | mounted folder path | reject mount ambiguity | `VM-VOL` | `P-VOL` | volume/mount declared | mounted folder | `SETUP` | path/GUID/handle | reject | `LAB_VOLUME_MISMATCH` | boundary explicit | local child accepted | `CLEAN-MOUNT` | `LEFT-MOUNT` | high | `BLOCKED` |
| `LAB-DRIVE-08` | `WIN-DRIVE-01` | unknown drive type | fail closed | injectable prototype lane | `unsupported/unknown` | raw result declared | unknown class | none | classifier unknown | unsupported | `LAB_DRIVE_UNSUPPORTED` | no supported open | unknown becomes safe | `CLEAN-FS` | `LEFT-FS` | medium | `BLOCKED` |
| `LAB-CASE-01` | `WIN-CASE-01` | case-insensitive directory | baseline handle query | `VM-NTFS` | `P0` | default state recorded | directory/child | `SETUP` | query parent; opens | disabled or unsupported | none or `LAB_CASE_SENSITIVITY_UNKNOWN` | independently observed | inferred from volume | `CLEAN-FS` | `LEFT-CASE` | low | `SPECIFIED_ONLY` |
| `LAB-CASE-02` | `WIN-CASE-01` | case-sensitive directory | classify/reject | `VM-NTFS` | `P-ADMIN` or proved right | lab flag only | flagged dir | `SETUP` | per-handle query | reject/unsupported | `LAB_CASE_SENSITIVITY_UNKNOWN` | enabled not accepted | parent inferred | `CLEAN-CASE` | `LEFT-CASE` | high | `BLOCKED` |
| `LAB-CASE-03` | `WIN-CASE-01` | names differing only by case | selection ambiguity | case-sensitive `VM-NTFS` | case setup right | two IDs declared | `child`,`CHILD` | `SETUP` | enumerate/exact/folded opens | reject ambiguity | `LAB_CASE_SENSITIVITY_UNKNOWN` | IDs distinct | arbitrary winner | `CLEAN-CASE` | `LEFT-CASE` | high | `BLOCKED` |
| `LAB-CASE-04` | `WIN-OPEN-01`,`WIN-CASE-01` | `OBJ_CASE_INSENSITIVE` enabled | attribute interaction | both parent states | `P0` after setup | spellings/IDs declared | case corpus | none | relative open attribute set | tuple result | none or case diagnostic | raw status/ID recorded | precedence assumed | `CLEAN-CASE` | `LEFT-CASE` | medium | `BLOCKED` |
| `LAB-CASE-05` | `WIN-OPEN-01`,`WIN-CASE-01` | `OBJ_CASE_INSENSITIVE` disabled | exact matching | both parent states | `P0` after setup | same corpus | case corpus | none | relative open attributes zero | tuple result | none or case diagnostic | raw status/ID recorded | generalized result | `CLEAN-CASE` | `LEFT-CASE` | medium | `BLOCKED` |
| `LAB-CASE-06` | `WIN-CASE-01` | query unavailable | fail closed | injectable/pinned lane | unknown | expected status declared | ordinary handle | none | case query | unsupported | `LAB_CASE_SENSITIVITY_UNKNOWN` | scope blocked | default substituted | `CLEAN-FS` | `LEFT-CASE` | low | `BLOCKED` |
| `LAB-OPEN-01` | `WIN-OPEN-01` | `OBJ_DONT_REPARSE` accepted | record accepted behavior separately | pinned prototype lane | `P0` | accepted tuple and ordinary/reparse corpus declared | target objects | none | candidate `NtCreateFile` only; retain raw `NTSTATUS` | accepted | none or reparse diagnostic | accepted result, raw `NTSTATUS`, and opened identity recorded; no fallback | rejected/unsupported mixed in, or normal/path-based open fallback | `CLEAN-LINK` | `LEFT-REPARSE` | high | `BLOCKED` |
| `LAB-OPEN-02` | `WIN-OPEN-01` | `OBJ_DONT_REPARSE` rejected | record a known rejection separately | pinned prototype lane | `P0` | known rejection tuple and expected status declared | target objects | none | candidate call only; retain raw `NTSTATUS` | rejected | `LAB_UNEXPECTED_REPARSE_POINT` | known rejection and raw `NTSTATUS` recorded; no fallback | accepted/unsupported mixed in, or normal/path-based open fallback | `CLEAN-LINK` | `LEFT-REPARSE` | medium | `BLOCKED` |
| `LAB-OPEN-03` | `WIN-OPEN-01`,`WIN-REPARSE-01` | `FILE_OPEN_REPARSE_POINT` only | final no-follow | pinned prototype lane | `P0` | normal/reparse final | target objects | none | option-only relative open | bounded distinction | reparse diagnostic | target not followed | ancestor safety inferred | `CLEAN-LINK` | `LEFT-REPARSE` | high | `BLOCKED` |
| `LAB-OPEN-04` | `WIN-OPEN-01`,`WIN-REPARSE-01` | combined options | exact profile | pinned prototype lane | `P0` | fixed option/access/share matrix | file/dir corpus | none | combined call | status matrix | bounded outcome | unsupported not accepted | header compatibility assumed | `CLEAN-LINK` | `LEFT-REPARSE` | high | `BLOCKED` |
| `LAB-OPEN-05` | `WIN-OPEN-01` | `OBJ_DONT_REPARSE` unsupported | separate capability absence from rejection | pinned prototype capability lane | `P0` | unsupported or unverified tuple and expected raw status declared | target objects | none | candidate call only; retain raw `NTSTATUS` | `UNSUPPORTED` or `UNVERIFIED` | `LAB_UNSUPPORTED_INFORMATION_CLASS` or `LAB_UNEXPECTED_OS_ERROR` | not accepted, rejected, or `PASS`; raw `NTSTATUS` recorded; no fallback | accepted/rejected/`PASS` classification, or normal/path-based open fallback | `CLEAN-LINK` | `LEFT-REPARSE` | medium | `BLOCKED` |

### 6.2 Enumeration cases

| Case ID | Evidence ID | Scenario | Purpose | Required Environment | Required Privilege | Setup Preconditions | Synthetic Objects | Mutation Type | Observation Sequence | Expected Result | Expected Diagnostic | Pass Criteria | Fail / Stop Criteria | Cleanup Procedure | Leftover Check | Host Risk | Current Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `LAB-ENUM-01` | `WIN-ENUM-01` | stable enumeration | baseline/end | `VM-NTFS` | `P0` | manifest declared | mixed entries | `SETUP` | enumerate/reopen all | complete candidates | none | explicit end/IDs | missing/extra/authority error | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-ENUM-02` | `WIN-ENUM-01` | buffer too small | bounded resizing | prototype lane | `P0` | long-name corpus | entries | `SETUP` | undersize then capped grow | retry/limit | bounded diagnostic | partial unparsed | overflow called complete | `CLEAN-FS` | `LEFT-FS` | low | `BLOCKED` |
| `LAB-ENUM-03` | `WIN-ENUM-01` | restart scan | restart semantics | prototype lane | `P0` | stable manifest | entries | `SETUP` | subset then restart | begins at start | none | matches manifest | cursor ambiguous | `CLEAN-FS` | `LEFT-FS` | low | `BLOCKED` |
| `LAB-ENUM-04` | `WIN-ENUM-01` | continuation scan | continuation semantics | prototype lane | `P0` | stable manifest | entries | `SETUP` | repeated same-handle calls | bounded complete | none | no omission | path fallback | `CLEAN-FS` | `LEFT-FS` | low | `BLOCKED` |
| `LAB-ENUM-05` | `WIN-ENUM-01`,`WIN-TOCTOU-01` | modify during enumeration | non-snapshot evidence | `VM-NTFS` | `P0` | checkpoint fixed | initial/mutation target | `RACE` | block/mutate/resume | unstable/incomplete | `LAB_CONCURRENT_MUTATION` | no completeness claim | desired snapshot forced | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-ENUM-06` | `WIN-ENUM-01`,`WIN-ID-01` | delete before reopen | stale entry | `VM-NTFS` | `P0` | checkpoint fixed | child | `RACE` | enumerate/delete/reopen | disappeared | `LAB_ENTRY_DISAPPEARED` | not EOF | clean absence inferred | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-ENUM-07` | `WIN-ENUM-01`,`WIN-ID-01` | rename before reopen | stale name | `VM-NTFS` | `P0` | names declared | child | `RACE` | enumerate/rename/reopen | unstable | `LAB_CONCURRENT_MUTATION` | no substitution | new object accepted | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-ENUM-08` | `WIN-ENUM-01` | insert during enumeration | avoid completeness | `VM-NTFS` | `P0` | insertion declared | initial/new child | `RACE` | block/insert/resume | unstable/incomplete | `LAB_CONCURRENT_MUTATION` | variance bounded | visibility assumed | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-ENUM-09` | `WIN-ENUM-01` | duplicate/reordered observation | bound variance | injectable/stress lane | `P0` | identity manifest | entries | `RACE` | repeated schedules | explicit variance | `LAB_CONCURRENT_MUTATION` | no false stable | order authority | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |

### 6.3 Identity, TOCTOU, and error cases

| Case ID | Evidence ID | Scenario | Purpose | Required Environment | Required Privilege | Setup Preconditions | Synthetic Objects | Mutation Type | Observation Sequence | Expected Result | Expected Diagnostic | Pass Criteria | Fail / Stop Criteria | Cleanup Procedure | Leftover Check | Host Risk | Current Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `LAB-ID-01` | `WIN-ID-01` | same handle identity | repeat-query baseline | `VM-NTFS` | `P0` | opened object | file/dir | `SETUP` | query pair twice | equal bounded identity | none | complete pair | legacy substitute | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-ID-02` | `WIN-ID-01` | reopen unchanged child | compare handles | `VM-NTFS` | `P0` | unchanged child | child | `SETUP` | enumerate/reopen/compare | equality | none | complete same-contract pair | cross-API serial comparison | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-ID-03` | `WIN-ID-01` | rename before reopen | name vs object | `VM-NTFS` | `P0` | rename checkpoint | child/new name | `RACE` | retain/rename/reopen | changed/disappeared | identity/entry diagnostic | retained evidence | path identity | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-ID-04` | `WIN-ID-01` | replace before reopen | reject substitute | `VM-NTFS` | `P0` | replacement declared | original/replacement | `RACE` | capture/replace/reopen | mismatch | `LAB_IDENTITY_CHANGED` | new not original | same name accepted | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-ID-05` | `WIN-ID-01` | delete/recreate same name | string insufficient | `VM-NTFS` | `P0` | recreate checkpoint | two generations | `RACE` | ID/delete/recreate/reopen | mismatch | `LAB_IDENTITY_CHANGED` | locator cannot mask | same name unchanged | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-ID-06` | `WIN-ID-01` | file ID reuse observation | avoid eternal claim | repeated disposable VM | `P0` | iteration cap | lifecycle corpus | `RACE` | record bounded cycles | observation only | identity diagnostic if relevant | no generalization | no-reuse called guarantee | `CLEAN-RACE` | `LEFT-FS` | medium | `BLOCKED` |
| `LAB-ID-07` | `WIN-ID-01`,`WIN-VOLUME-01` | volume mismatch | reject cross-volume | `VM-VOL` | `P-VOL` | two volumes | objects | `SETUP` | handle/mapping correlation | reject | `LAB_VOLUME_MISMATCH` | correct contracts | path-only authority | `CLEAN-VOLUME` | `LEFT-VOLUME` | high | `BLOCKED` |
| `LAB-ID-08` | `WIN-ID-01` | same path, changed identity | handle authority | `VM-NTFS` | `P0` | replacement checkpoint | generations | `RACE` | locator/IDs before/after | mismatch | `LAB_IDENTITY_CHANGED` | both generations evidenced | string stable accepted | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-TOCTOU-01` | `WIN-TOCTOU-01` | replace after lexical validation | validation/use gap | `VM-NTFS` | case-specific | checkpoint after lexical | original/replacement | `RACE` | validate/block/replace/resume | fail closed | `LAB_CONCURRENT_MUTATION` | replacement untrusted | lexical authority | `CLEAN-RACE` | all applicable | high | `BLOCKED` |
| `LAB-TOCTOU-02` | `WIN-TOCTOU-01` | replace after parent open | relative binding | `VM-NTFS` | case-specific | parent retained | child/replacement | `RACE` | open parent/block/replace/open | actual child classified | `LAB_IDENTITY_CHANGED` | mismatch explicit | old facts authoritative | `CLEAN-RACE` | all applicable | high | `BLOCKED` |
| `LAB-TOCTOU-03` | `WIN-TOCTOU-01`,`WIN-REPARSE-01` | reparse swap | reject redirection | `VM-NTFS` | `P-SYM`/`P-ADMIN` | link/normal prepared | directory/link | `RACE` | block/swap/open | reject | reparse/concurrency diagnostic | target unread | traversal succeeds | `CLEAN-RACE` | `LEFT-REPARSE`,`LEFT-PROCESS` | high | `BLOCKED` |
| `LAB-TOCTOU-04` | `WIN-TOCTOU-01` | parent rename during child open | retained-parent semantics | `VM-NTFS` | `P0` | rename declared | parent/child | `RACE` | retain/block/rename/open | bounded identity result | `LAB_CONCURRENT_MUTATION` | no path membership claim | path mismatch ignored | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-TOCTOU-05` | `WIN-TOCTOU-01`,`WIN-ENUM-01` | replace between enumeration/reopen | authoritative reopen | `VM-NTFS` | `P0` | checkpoint | children | `RACE` | enumerate/replace/reopen | mismatch | `LAB_IDENTITY_CHANGED` | entry not authority | old facts applied | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | high | `BLOCKED` |
| `LAB-TOCTOU-06` | `WIN-TOCTOU-01`,`WIN-ID-01` | retained handle while path changes | namespace vs handle | `VM-NTFS` | `P0` | handle retained | object | `RACE` | open/rename/query | stable handle, changed namespace | `LAB_CONCURRENT_MUTATION` | both facts retained | path controls ID | `CLEAN-RACE` | `LEFT-PROCESS`,`LEFT-FS` | medium | `BLOCKED` |
| `LAB-TOCTOU-07` | `WIN-TOCTOU-01` | repeated mutation stress | repeat bounded schedules | disposable VM | case-specific | caps/schedules | mutation corpus | `RACE` | checkpoint repetitions | bounded outcomes | `LAB_CONCURRENT_MUTATION` | all classified/clean | retry-until-success | `CLEAN-RACE` | all applicable | high | `BLOCKED` |
| `LAB-ERROR-01` | `WIN-OPEN-01` | access denied | bounded denial | ACL lane | admin setup; `P0` observer | reversible ACL on the declared fixture only | denied object | `SETUP` | exact open/query | failure | `LAB_ACCESS_DENIED` | no bypass | backup/escalation | `CLEAN-ACL` | `LEFT-ACL`, `LEFT-FS` | high | `BLOCKED` |
| `LAB-ERROR-02` | `WIN-OPEN-01` | sharing violation | explicit conflict | `VM-NTFS` | `P0` | holder declared | locked object | `SETUP` | exact share open | failure/incomplete | `LAB_SHARING_VIOLATION` | no policy weakening | broad retry | `CLEAN-HANDLE` | `LEFT-HANDLE` | medium | `BLOCKED` |
| `LAB-ERROR-03` | `WIN-OPEN-01` | not found | absence vs completion | `VM-NTFS` | `P0` | missing name | none | none | relative open | failure | `LAB_ENTRY_DISAPPEARED` | operation scoped | empty tree inferred | `CLEAN-FS` | `LEFT-FS` | low | `SPECIFIED_ONLY` |
| `LAB-ERROR-04` | `WIN-OPEN-01` | invalid component | reject namespace input | lexical/prototype lane | `P0` | bounded invalid corpus | none | none | reject before/at boundary | failure | `LAB_INVALID_COMPONENT` | no unsafe open | normalization accepts | `CLEAN-FS` | `LEFT-FS` | low | `BLOCKED` |
| `LAB-ERROR-05` | `WIN-ROOT-01`,`WIN-OPEN-01` | path too long | explicit cap | `VM-NTFS` | `P0` | long bounded corpus | nested/name corpus | `SETUP` | lexical cap/component opens | accepted within cap or fail | `LAB_OBSERVATION_LIMIT_EXCEEDED` | no unbounded allocation | truncation | `CLEAN-FS` | `LEFT-FS` | medium | `BLOCKED` |
| `LAB-ERROR-06` | `WIN-ENUM-01`,`WIN-CASE-01` | unsupported information class | capability absence | injectable/pinned lane | `P0` | raw failure fixed | handle | none | candidate query | unsupported | `LAB_UNSUPPORTED_INFORMATION_CLASS` | original status | safe default | `CLEAN-FS` | `LEFT-FS` | low | `BLOCKED` |
| `LAB-ERROR-07` | `WIN-VOLUME-01` | unsupported filesystem | reject provider | `VM-VOL`/`DEVICE` | `P-VOL` | disposable FS | non-NTFS volume | none | FS/query corpus | unsupported | `LAB_DRIVE_UNSUPPORTED` | no path fallback | promoted by observation | `CLEAN-VOLUME` | `LEFT-VOLUME` | high | `BLOCKED` |
| `LAB-ERROR-08` | all `WIN-*` | unexpected `NTSTATUS` | unknown native failure | injectable lane | `P0` | status injection | none/handle | none | return unknown status | failure | `LAB_UNEXPECTED_OS_ERROR` | raw code retained | success/not-found mapping | `CLEAN-FS` | `LEFT-FS` | low | `BLOCKED` |
| `LAB-ERROR-09` | all `WIN-*` | unknown Win32 error | unknown Win32 failure | injectable lane | `P0` | error injection | none/handle | none | return unknown error | failure | `LAB_UNEXPECTED_OS_ERROR` | exact code retained | warning/zero assumed | `CLEAN-FS` | `LEFT-FS` | low | `BLOCKED` |
| `LAB-ERROR-10` | `LAB-SYNTHETIC-01` | cleanup failure | stop unknown host | disposable VM | case-specific | inverse faulted | declared leftover | `SETUP` | cleanup forced failure | `FAIL`, host unknown | `LAB_CLEANUP_FAILED`,`LAB_HOST_STATE_UNKNOWN` | next case blocked | pass/continue | `CLEAN-RECOVERY` | all applicable | high | `BLOCKED` |

## 7. Deterministic Mutation Control

A future prototype separates controller, read-only observer, mutation worker, and bounded evidence recorder. This Stage implements none of them.

The primary synchronization must be a named event, barrier, manual-reset event, named-pipe handshake, or equivalent explicit checkpoint. Sleep, polling delay, scheduler luck, and retry-until-desired-outcome are not primary synchronization.

```text
observer reaches checkpoint
→ observer records checkpoint and blocks
→ controller verifies observer state
→ controller commands one declared mutation
→ worker performs mutation
→ controller verifies mutation identity/result
→ controller records completion
→ controller releases observer
→ observer resumes the exact pending operation
→ raw status, opened-handle identity, and normalized diagnostic are captured
```

Each checkpoint has a stable case-local ID, expected actor/predecessor, bounded wait/cancellation, one-shot generation, acknowledgements, and monotonic evidence order. Missed, duplicate, out-of-order, timed-out, or unverifiable checkpoints fail/leave the case unverified; they never trigger unsynchronized continuation.

Repeated race testing uses new roots and recorded schedules/seeds. A free-running stress lane may be supplemental only and cannot replace checkpoint cases.

## 8. Fixture Lifecycle and Cleanup

Setup and cleanup are separate contracts:

```text
preflight
→ create isolated test root
→ open and record root identity
→ persist setup/recovery manifest
→ create only declared fixtures
→ verify setup identities
→ run one bounded case
→ stop actors and close handles
→ collect evidence
→ invoke declared inverse operations
→ clean declared filesystem objects leaf-first
→ verify no leftovers
→ reopen and verify root identity
→ remove empty root
→ verify parent baseline
```

One root contains one case. Cases share no fixtures, processes, mappings, handles, flags, logs, or state.

The manifest records every object, link, target, mapping, mount, volume, process, event, pipe, handle class, ACL delta, case flag, log, dump, and inverse operation. Unmanifested objects are not lab-owned. Identity and type, not path text alone, bind cleanup.

Cleanup classes:

| Class | Policy |
| --- | --- |
| `CLEAN-FS` | close handles; remove manifest files then empty directories leaf-first |
| `CLEAN-LINK` | remove link object only; never follow/delete target |
| `CLEAN-MOUNT` | remove exact mount after volume-ID verification; then empty mount directory |
| `CLEAN-SUBST` | remove exact drive mapping and verify baseline |
| `CLEAN-DOSDEV` | exact-target inverse only; stop on mismatch |
| `CLEAN-NET` | disconnect exact mapping/session; clean only isolated share root |
| `CLEAN-CASE` | remove children, restore/verify declared flag, remove empty directory |
| `CLEAN-ACL` | change only the declared fixture ACL; restore only the exact recorded owner, group, DACL, and inheritance/protection state; never infer unknown ACL data or take ownership; then require `LEFT-ACL` |
| `CLEAN-HANDLE` | close exact holder handle and verify process exit |
| `CLEAN-RACE` | cancel actors boundedly, close handles, then object-specific cleanup |
| `CLEAN-VOLUME` | detach/destroy exact disposable volume through approved inverse |
| `CLEAN-RECOVERY` | no broad delete; emit recovery inventory and revert/destroy VM |

Cleanup failure means not `PASS`, no next case, `host state = UNKNOWN`, bounded actor stop, no broad recursive deletion, residual inventory and manual recovery instructions, and VM quarantine/revert/destruction.

Prohibited: recursive deletion of unknown content; cleanup outside verified root/resource; broad parent deletion; following link/mount/provider targets; deleting targets; removing unverified mappings; swallowing errors; or declaring safety when a leftover class is undetectable.

## 9. Leftover Detection and Recovery

| Detector | Required evidence |
| --- | --- |
| `LEFT-FS` | files/directories equal baseline/manifest; root empty |
| `LEFT-ACL` | capture baseline and post-cleanup ACL through the same acquisition contract; compare owner, primary group, DACL, and ACL inheritance/protection state; any mismatch or unavailable field leaves cleanup incomplete |
| `LEFT-REPARSE` | no link/junction/mount/reparse residual; tags inventoried |
| `LEFT-MOUNT` | mount/GUID inventory equals baseline |
| `LEFT-MAPPING` | `SUBST`, DOS-device, and network mappings equal baseline |
| `LEFT-CASE` | per-directory case flags equal baseline |
| `LEFT-HANDLE` | manifest handles closed and holder processes exited |
| `LEFT-PROCESS` | no controller/worker/helper child remains |
| `LEFT-VOLUME` | disposable media/volume in declared final state |
| `LEFT-LOG` | only declared evidence remains in approved sink |
| `LEFT-DUMP` | dumps inventoried/redacted/quarantined and guest disposed |

ACL comparison must use the same API, requested information classes, normalization, identity binding, and bounded representation before setup and after cleanup. ACL restoration applies only to the declared synthetic fixture. Unknown ACL values are never guessed or reconstructed, and inability to acquire owner, primary group, DACL, or inheritance/protection state means the case and host are not cleanup-complete.

Reliable system-wide handle/filter detection remains unselected. If a required class cannot be detected, the host cannot be called cleanup-complete and must be reverted/destroyed.

After crash/interrupt: block automatic continuation; identify run/snapshot; inventory without mutation; compare identities to recovery manifest; execute only matching approved inverses; stop on first unknown; emit residuals and recovery steps; revert/destroy VM if complete cleanup cannot be proved. Host-machine recovery is manual and requires renewed approval.

## 10. Evidence Artifact Contract

Each case produces one immutable, bounded, versioned artifact containing:

```text
schema version
case ID and evidence IDs
run ID and attempt
timestamp UTC and monotonic event sequence
Windows edition/version/build
filesystem/provider/drive type/architecture
DOS-device/mount/volume classification
prototype/build identity
privilege and Developer Mode state
redacted test-root reference and root identity
external lab resource identities
setup manifest and verification
expected mutation and checkpoint schedule
actual mutation and acknowledgements
API sequence
raw bounded NTSTATUS/Win32 status
normalized diagnostic
before/after identity
enumeration/reopened-child comparison
cleanup operations/result
leftover detector results
final case result
support classification impact
artifact digest
```

Omitted, unavailable, unsupported, redacted, and empty values remain distinct.

Absolute paths become run-local references (`LAB_ROOT`, `FIXTURE_03`) plus bounded relative component indices. Usernames, profiles, shares, credentials, tokens, host layout, certificate material, and contents are redacted. Raw exception/path text is not copied. Strings/buffers have caps. Native payloads are approved fields or digests only. Original numeric `NTSTATUS` is retained; a Win32 presentation code never replaces it. The evidence sink is outside the fixture root but within the disposable lab boundary.

## 11. Expected Diagnostic Registry Candidates

These are specification candidates only; no product registry is changed.

| Candidate | Trigger |
| --- | --- |
| `LAB_ROOT_OUTSIDE_ALLOWED_BOUNDARY` | root/resource escapes allowed boundary |
| `LAB_ROOT_IDENTITY_CHANGED` | root identity changes |
| `LAB_UNEXPECTED_REPARSE_POINT` | disallowed link/junction/mount/reparse |
| `LAB_UNKNOWN_REPARSE_TAG` | unknown/contradictory tag or payload |
| `LAB_DRIVE_UNSUPPORTED` | drive/provider/mapping/filesystem rejected or unknown |
| `LAB_VOLUME_MISMATCH` | same-contract volume evidence disagrees |
| `LAB_CASE_SENSITIVITY_UNKNOWN` | case state enabled/unavailable/ambiguous |
| `LAB_ENTRY_DISAPPEARED` | enumerated component absent at reopen |
| `LAB_IDENTITY_CHANGED` | complete handle identity differs |
| `LAB_CONCURRENT_MUTATION` | checkpoint mutation yields unstable observation |
| `LAB_ACCESS_DENIED` | least-privilege access denied |
| `LAB_SHARING_VIOLATION` | exact share policy conflicts |
| `LAB_INVALID_COMPONENT` | a component violates the bounded single-component grammar |
| `LAB_OBSERVATION_LIMIT_EXCEEDED` | an approved path, buffer, count, time, or resource cap is reached |
| `LAB_UNEXPECTED_OS_ERROR` | an unregistered native or Win32 status is returned |
| `LAB_UNSUPPORTED_INFORMATION_CLASS` | required class/option unsupported |
| `LAB_CLEANUP_FAILED` | declared inverse/cleanup fails |
| `LAB_LEFTOVER_DETECTED` | unexplained residual exists |
| `LAB_HOST_STATE_UNKNOWN` | boundary/identity/cleanup coverage unknown |

Future contract work decides final names, severity, localization, and raw-status mappings. Unknown errors fail closed.

## 12. Repeatability

- Every attempt uses a new root/run ID and the same VM snapshot.
- Setup/cleanup are deterministic and manifest-driven.
- Cases are order-independent and share no state.
- Random names, seeds, schedules, and generated IDs are recorded.
- Races use explicit checkpoints.
- An exact environment tuple yields the same normalized result or a documented bounded allowed set.
- Cleanup/leftover failure invalidates the attempt and blocks reuse.
- Timeouts, retries, buffers, handles, processes, bytes, entries, depth, and logs are hard-bounded.
- Changing Windows, filesystem/provider, architecture, privilege, prototype/build, or detector coverage creates a new tuple.

A future plan may propose minimum repetitions. This Stage does not select a count. One successful run never establishes `SUPPORTED`.

## 13. Support Matrix

Classifications:

```text
SUPPORTED
UNSUPPORTED
UNVERIFIED
BLOCKED_BY_ENVIRONMENT
```

`SUPPORTED` requires current official contract, repeatable positive/negative results, cleanup/leftover proof, and every blocking dependency for the exact tuple. `UNSUPPORTED` is an explicit policy/reproduced rejection. `UNVERIFIED` means missing/stale/contradictory evidence. `BLOCKED_BY_ENVIRONMENT` means a safe device/provider/privilege/detector is unavailable. Lab observation alone never promotes support.

| Environment | Initial classification | Required evidence |
| --- | --- | --- |
| Windows 10 | `UNVERIFIED` | exact supported build and complete cases |
| Windows 11 | `UNVERIFIED` | exact build and complete cases |
| Windows Server | `UNVERIFIED` | product need, Electron support, provider suite |
| NTFS | `UNVERIFIED` | normal/reparse/enumeration/identity/race/cleanup suite |
| ReFS | `UNVERIFIED` | dedicated identity/enumeration/mount negatives |
| FAT / exFAT | `UNVERIFIED` | capability/identity/case/reparse/rejection suite |
| fixed local drive | `UNVERIFIED` | agreeing drive/DOS/mount/GUID/handle evidence |
| removable drive | `BLOCKED_BY_ENVIRONMENT` | dedicated media/replacement/cleanup evidence |
| mapped network drive | `BLOCKED_BY_ENVIRONMENT` | isolated provider/mapping/cleanup evidence |
| `SUBST` drive | `BLOCKED_BY_ENVIRONMENT` | approved mapping/inverse/leftover proof |
| volume mount point | `BLOCKED_BY_ENVIRONMENT` | disposable volume lifecycle |
| case-sensitive directory | `BLOCKED_BY_ENVIRONMENT` | flag setup, both attribute modes, cleanup |
| unknown drive/filesystem/provider | `UNSUPPORTED` | fail-closed invariant; new reviewed tuple required |

The key also includes Windows edition/build, architecture, provider, drive/mapping/mount, case state, privilege, API profile, prototype/build identity, and detector coverage.

## 14. Future Entry, Exit, and Stop Gates

### 14.1 Planning Entry Gate

`GO_ISOLATED_PRIMITIVE_PROTOTYPE_PLANNING` is selected because the root boundary, disposable-VM protection, all required cases, privilege lanes, deterministic mutation, cleanup/leftover/recovery, evidence/privacy, fail-closed unsupported handling, real-environment prohibition, and separate approval requirements are explicit.

This is only a planning Entry Gate.

### 14.2 Executable prototype Entry Gate

A separately approved Stage must select an exact disposable tuple/root parent; define minimal non-product prototype operations without route selection; expand used rows into executable manifests; define exact APIs/access/share/options/bounds/error maps; independently dry-review root guard and cleanup targets; select detectors or block cases; define controller/observer/worker privilege separation; define build provenance/removal; guard against real Palworld/Steam/repository/system/user paths; and receive explicit user approval for code, fixtures, privilege, and execution.

### 14.3 Future Exit Gate

Executed evidence closes only when setup/observation/cleanup evidence is complete, positive and negative behavior repeat, no undeclared access/fallback occurs, raw statuses/identities bind to the exact tuple, no leftovers remain, independent review accepts the artifact, and support remains limited to the tuple. Primitive evidence does not authorize Electron integration, route selection, Palworld observation, or mutation.

### 14.4 Stop / No-Go

Do not progress when root/resource confinement or identity cannot be proved; cleanup cannot be guaranteed; junction/mount/mapping/flag/handle/process/log/dump leftovers cannot be detected; only a non-disposable host works; privileges are broad/permanent; deterministic synchronization is unavailable; unknown state would continue; real Palworld/Steam/MOD/config/save/system/user data is required; cleanup needs broad recursive deletion; link/mount targets may be deleted; enumeration/path strings become authority; cross-API serial equality is assumed; unsupported/unknown becomes success; or Route A/B must be selected.

```text
safe complete specification
  → GO_ISOLATED_PRIMITIVE_PROTOTYPE_PLANNING
recoverably incomplete specification
  → PARTIAL_LAB_SPECIFICATION
unsafe boundary/control/cleanup
  → NO_GO_SAFE_LAB_NOT_FEASIBLE
```

## 15. Completion and Safety Record

```text
Lab security boundary: DEFINED
Host protection: DEFINED
Privilege model: DEFINED
All required cases: SPECIFIED
Deterministic mutation control: DEFINED
Cleanup/leftover/recovery: DEFINED
Evidence artifacts/diagnostics: DEFINED
Repeatability/support classification: DEFINED
Future Entry/Exit/Stop Gates: DEFINED

Save data touched: NO
Real Palworld environment read: NO
Real Palworld environment write: NO
Synthetic filesystem objects created: NO
Junction/symlink/mount/mapping created: NO
Case-sensitive directory created: NO
Native code/prototype implemented: NO
Dependency changed: NO
Build/Electron configuration changed: NO
IPC/Preload/Renderer changed: NO
Route selected: NO
Mutation executed: NO
Static Containment preserved: YES
```
