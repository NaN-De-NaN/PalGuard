# PalGuard Current State

- Repository: `NaN-De-NaN/PalGuard`
- State type: Dynamic repository source of truth
- Last evidence confirmation: 2026-08-01 (Asia/Tokyo)
- Live Git verification required: Yes
- Update trigger: Stage, Gate, authorization, or containment change

> This file records the latest confirmed project decision. Live repository
> facts and newer explicit Stage authorization override historical entries.

## 1. Current Decision

```text
Stage: Stage 2-CNE-K — P2 HANDLE-BOUND ENUMERATION END-TO-END
Stage 2-CNE-J: COMPLETE
Stage 2-CNE-J-FIX: COMPLETE
P1 Evidence Finalization Contract: COMPLETE
Final Runtime Evidence: unchanged
Additional Observer Executions: 0
Existing Retained Evidence Modified During FIX: NONE
Stage 2-CNE-K Offline Closure: COMPLETE
Stage Status: BLOCKED_RUNTIME_ATTESTATION
P0 Runtime Evidence: SUPPORTED
WIN-ROOT-01: SUPPORTED / HOST_STATE_UNKNOWN
WIN-OPEN-01: SUPPORTED / HOST_STATE_UNKNOWN
WIN-ID-01: SUPPORTED / HOST_STATE_UNKNOWN
P1 Source/Build: COMPLETE
P1 Synthetic Runtime: COMPLETE
P1 Observer Executions: 2
P1 Primary Executions: 1
P1 Corrective Executions: 1
P1 Runtime Authorization: GRANTED_AND_CONSUMED
Corrective Execute Controller Exit Code: 1 (schema registry defect after observer/cleanup)
Corrective Finalization Exit Code: 0 (observer not re-executed)
Observer Exit Code: 0
Timed Out: false
Output Limit Exceeded: false
Execution Success: true
All Cases Supported: true
WIN-REPARSE-01: SUPPORTED
WIN-VOLUME-01: SUPPORTED_LOCAL_BASELINE
LAB-P1-CONTROL-01: SUPPORTED
LAB-REPARSE-01: SUPPORTED
LAB-REPARSE-02: SUPPORTED
LAB-REPARSE-03: SUPPORTED
LAB-REPARSE-06: SUPPORTED
LAB-REPARSE-07: SUPPORTED
LAB-P1-VOLUME-01: SUPPORTED_LOCAL_BASELINE
Fixture Cleanup: COMPLETE
Control Cleanup: COMPLETE
Unexpected Leftovers: NONE
P1 Retained Evidence Runs: 2
P1 Host State: KNOWN_RETAINED_EVIDENCE
P0 Retained Evidence: UNCHANGED
P0 Retained Evidence Runs: 2
P0 Metadata Inventory SHA-256 Before/After Corrective Run: d60f763672ed96fb1b5169756ecbb290e2923f5e31d7ca6e3b7b990b2d77a9dd
P1 Final Run ID: 0f7d752697524177841cfbb8b009ae95
P1 Primary Retained Run ID: b865581382564fddbb36b5996e3d9cda
Corrective Runtime Observer SHA-256: 20130d7d8ebe05bdd5e14feb8c574f86e13ce90eca360cab58ba0246990296e7
Final Build Observer SHA-256: cbba500905484cf0aed6abf7a8c5c4e2e3f459f26c2884b4bb19ac0b975faea1
Run Summary SHA-256: acdcb6a9f6181cc30ae53e212824e4e9fcf89da5391efa8b7a37d70af675d99c
Evidence Artifacts: 9/9
Evidence Schema Validation: PASS
Artifact Hash / Handle Close Validation: PASS
BCrypt SHA-256 Evidence: HASH_RECORDED_PROVIDER_UNVERIFIED
Native Route Decision: NONE
Static Containment: ACTIVE
Production Integration Authorization: NOT GRANTED
Next Candidate: P2_RUNTIME_FAILURE_DIAGNOSIS_REQUIRES_SEPARATE_AUTHORIZATION
```

Strict review invalidated the primary success attestation because the initial
controller/observer implementation did not fully close ordinary-object cleanup
identity checks, reparse payload print-name bounds, Draft 2020-12 validation,
controller-owned final Evidence, or experimental `OBJ_DONT_REPARSE` Evidence.
Those deterministic defects were corrected and the one authorized corrective
observer execution was consumed.

The corrective observer exited 0 and every reparse case classified the reparse
node without matching the target identity, opening the requested descendant, or
reading target content. The controller then stopped after safe cleanup because
the validator registry lacked the Evidence schema's relative manifest `$ref`.
The retained 9/9 artifacts validated after the registry correction, and the same
corrective run was completed by controller-only atomic finalization and rehash;
no third observer execution occurred. The fixed-root volume result remains
`SUPPORTED_LOCAL_BASELINE`, and the DWORD volume serial was not compared with
the `FILE_ID_INFO` 64-bit serial.

## 2. Current Product Boundary

Currently authorized and completed:

- P0 fixed synthetic root/open/identity evidence.
- P1 source, controller, schema, and fixed Release|x64 build.
- Two fixed P1 synthetic observer executions (primary plus one corrective); authorization consumed.
- Read-only SelfTest, Preflight, InspectLeftovers, Evidence validation, and audit.

Not authorized:

- Another P1 Execute, corrective retest, or observer launch.
- P3 or later runtime work.
- Native route selection or production helper adoption.
- Electron, IPC, Preload, or Renderer integration.
- Palworld, Steam, MOD, configuration, save-data, or user-data access.
- Real filesystem scanning or mutation.
- Dependency upgrades, packaging, signing, tag, release, merge, or deployment.

Static Containment remains active. The P1 prototype is evidence-only and does
not create a production write path.

## 3. Confirmed Project Progress

- Stage 0 established emergency safety containment.
- Stage 1 reviewed the Palworld 1.0 official MOD specification.
- Stage 2-A/B established the read-only domain model and synthetic contracts.
- Stage 2-C through 2-CNE-D defined the Windows-native evidence closure plan,
  official API contract, synthetic lab, prototype plan, and frozen toolchain.
- Stage 2-CNE-E/F implemented the P0 observer and bounded controller.
- Stage 2-CNE-G performed the original P0 run and retained its failure record.
- Stage 2-CNE-H fixed the controller exit-result contract without another run.
- Stage 2-CNE-I performed one successful P0 retest. Both P0 Evidence runs remain
  retained and unchanged.
- Stage 2-CNE-J added strict P1 schemas, phase-separated controller contracts,
  parent-relative no-follow reparse observation, bounded payload validation,
  handle-bound local-volume correlation, and a controller-finalized run summary.
  The primary attestation was invalidated by strict review; one corrective runtime
  and a controller-only Evidence finalization completed with all seven cases supported.

Historical P0 retained Evidence remains:

```text
Stage 2-CNE-G Run ID: eef2e54c5e5e4dc5b368ef4396df2666
Stage 2-CNE-G Run Summary SHA-256: ec0de41c08d08dcd1fc70a5cc5b76af1e23deda96b20a9bbcc4bada93751d8a6
Stage 2-CNE-I Run ID: f087597419f249f1939ff108af794ff6
Stage 2-CNE-I Run Summary SHA-256: 44882d6ff5d9ea27946c99bbf5d2c674ae19fcfe7825499ba9dfbbaddbf73a4d
```

## 4. Remaining Evidence Limits

The current host closes only the P1 safe local subset. It does not generalize:

- other local volumes or filesystems;
- volume mount points, VHD/VHDX, removable media, or multi-volume layouts;
- network shares, mapped drives, SUBST, or DOS-device aliases;
- unknown or third-party reparse tags;
- case-sensitive directories;
- handle-bound enumeration or concurrent mutation/TOCTOU;
- packaged helper loading, signing, update, rollback, or crash isolation;
- BCrypt provider provenance beyond the recorded artifact hash.

These remain later evidence candidates, not implementation authorization.

## 5. Safety Record for Stage 2-CNE-J

```text
Save data touched: NO
Real Palworld environment read: NO
Real Palworld environment write: NO
Steam / MOD / user data accessed: NO
Synthetic filesystem objects created: YES — two fixed P1 runs only
File symbolic link created: YES — fixed run-local target; cleaned
Directory symbolic links created: YES — fixed run-local targets; cleaned
Junction created: YES — fixed run-local target; cleaned
Volume, mount, mapping, VHD/VHDX created: NO
Unknown entries deleted: NO
Root escape detected: NO
Target followed: NO
Target content read: NO
Fixture root remaining: NO
Control directory remaining: NO
Retained P1 Evidence: YES — two runs; final corrective run 9/9 validated artifacts
P0 retained Evidence modified: NO
Dependency changed: NO
Electron / IPC / Preload / Renderer changed: NO
Native route selected: NO
Production integration performed: NO

Stage 2-CNE-J-FIX safety record:
Observer executions: 0
Fixture creation: NONE
Existing P0 Evidence modified: NONE
Existing P1 Evidence modified: NONE
Unknown entries deleted: NONE
```

## 6. Next Gate and Stop Condition

Stop at Stage 2-CNE-J-FIX:

```text
Stage 2-CNE-J-FIX: COMPLETE
P1 Evidence Finalization Contract: COMPLETE
P1 Observer Executions: 2
Additional Observer Executions: 0
Corrective Executions: 1
Execution Success: true
All Cases Supported: true
Fixture Cleanup: COMPLETE
Unexpected Leftovers: NONE
P1 Host State: KNOWN_RETAINED_EVIDENCE
P0 Retained Evidence: UNCHANGED
Native Route Decision: NONE
Static Containment: ACTIVE
Production Integration Authorization: NOT GRANTED
Next Candidate: P2_HANDLE_BOUND_ENUMERATION_END_TO_END
```

The next candidate is recorded only for planning. Do not execute P1 again, begin
P2, select a route, integrate Electron, package, sign, release, or access a real
Palworld/Steam environment without a separately approved Stage.

## 7. Stage 2-CNE-K — P2 Handle-Bound Enumeration End-to-End (current task)

```text
Stage: Stage 2-CNE-K — P2 HANDLE-BOUND ENUMERATION END-TO-END
Status: BLOCKED_RUNTIME_ATTESTATION
Offline Analysis: COMPLETE
Implementation: COMPLETE
Transcript Regression: PASS
P2 Controller Pre-Launch Fix: COMPLETE
P2 Enumeration End-Semantics Fix: COMPLETE

P2 Controller Execute Attempts (historical): 3
P2 Observer Executions in this closure: 0
Retained Historical P2 Observer Executions: 1
P2 Runtime Authorization: GRANTED_AND_CONSUMED
Further Runtime Authorization: NOT GRANTED

WIN-ENUM-01: FAILED / RUNTIME_ATTESTATION_INCOMPLETE
P2 Run ID: e59b9541c4594c66a50a1b554bfc923d
P2 Runtime Observer SHA-256: 176cfdda1312ab4c071e50e81b5a8928e0b77f91c067219b05c7484852df4bfa
P2 Final Build Observer SHA-256: 90ae867e0edf7fbbdde9e4be247d3d06192b476e3e12cb015ae14e263533d3d1
P2 Run Summary SHA-256: ff2428326b56eab937499b85bcab067fb8d7bbf9658b8955c34f2e86dec6734a
Pre-analysis Evidence Inventory SHA-256: 5e81efa25cc192480394fd6082f219d0e5c5ae55a9811cfc36fd703e1da880ad
Post-analysis Evidence Inventory SHA-256: 5e81efa25cc192480394fd6082f219d0e5c5ae55a9811cfc36fd703e1da880ad
Evidence Modified: NONE

Controller Exit: 1
Observer Exit: 8 (retained historical run)
Timed Out: false
Output Limit Exceeded: false
Evidence Artifacts: 9/9 retained transitional Evidence
JSON / JSONL Parse: PASS
Draft 2020-12 Schema: PASS
Artifact Hash / Byte Count: PASS
Recorded Handle Close: PASS
Explicit Enumeration End: FAIL (4/7 cases in retained run)
Candidate Reopens: 4 attempted / 4 succeeded
Candidate Identity Mismatch: 0
Offline Corrected Runtime Result: NOT ATTESTED

Offline Transcript Root Cause: OBSERVER_STATE_MACHINE_DEFECT
Fixture Creation in this closure: NONE
Fixture Cleanup: COMPLETE (historical run)
Control Cleanup: COMPLETE (historical run)
Unexpected Leftovers: NONE
P2 Host State: KNOWN_RETAINED_EVIDENCE
P2 Retained Evidence Runs: 1

P0 Retained Evidence: UNCHANGED
P1 Retained Evidence: UNCHANGED
Static Containment: ACTIVE
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Next Candidate: P2_RUNTIME_FAILURE_DIAGNOSIS_REQUIRES_SEPARATE_AUTHORIZATION
```

The two historical controller attempts failed before observer launch. Attempt 1
(`5e751d2f32094bb68aa54f617d05dc1c`) stopped during run-path validation because
one malformed expression combined two `Test-Path` calls and passed the control path
as an invalid positional argument. Attempt 2
(`a9c8eea5acc84ee9928bdb19952d8a34`) created only the empty run layout and then
stopped during ownership identity capture because `[PalGuard.P1.Native]` had not
been initialized. Both had `observerProcessCreated=false`,
`observerProcessStarted=false`, no fixture, no manifest, no schema validation, and
complete cleanup with no P2 retained Evidence.

The focused controller fix separates run-path checks, initializes the P1 no-follow
native prerequisite during preflight, validates fixture/manifest/ownership/launch
state before process creation, separates controller-attempt and observer-execution
counters, preserves primary errors separately from cleanup errors, and performs
allowlist-only cleanup with no-follow identity checks immediately before deletion.
Offline regressions cover both historical failures, the mock launch hook without an
observer execution, manifest and relative `$ref` schema validation, ownership and
identity, pre-launch cleanup, unknown-entry fail-closed behavior, and P0/P1/P1
finalization regressions.

The single final authorized attempt created and started the observer, but the observer
returned exit code 8. Its retained Evidence records `supportState=FAILED`, two
`ARTIFACT_INCOMPLETE` case results, one `UNEXPECTED_WIN32_ERROR` case result, and
only four of seven cases reaching explicit enumeration end. The observer closed all
recorded handles; the controller then removed the fixed synthetic fixture and control
objects and confirmed no unexpected leftovers. The retained transitional Evidence is
diagnostic evidence, not a successful runtime attestation, and it was not
controller-finalized as successful Evidence.

Offline closure classified the defect as an observer state-machine defect. The source
now requires context-qualified terminal recognition, continues protocol-only empty
batches on the same handle, performs one restart probe before ordinary continuation,
keeps unknown errors fail-closed without converting them to terminal, rejects stale
success/error state, validates candidate sets and reopen identity, and separates
execution success from aggregate support. The exact retained raw values and missing
parser dimensions are preserved as transcript regression inputs; no corrected P2
observer execution, fixture creation, or Evidence finalization was performed.

No additional Execute is authorized. Do not retry P2, run P0/P1 Execute, finalize P1,
select a Native Route, begin P3, integrate Electron, or access a real Palworld/Steam,
MOD, save, or user-data environment without separate authorization.