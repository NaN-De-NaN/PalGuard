# PalGuard Current State

- Repository: `NaN-De-NaN/PalGuard`
- State type: Dynamic repository source of truth
- Last evidence confirmation: 2026-08-11 (Asia/Tokyo)
- Live Git verification required: Yes
- Update trigger: Stage, Gate, authorization, or containment change

> This file records the latest confirmed project decision. Live repository
> facts and newer explicit Stage authorization override historical entries.

## 1. Current Decision

```text
Stage: Stage 2-NR-B1 — READ-ONLY NATIVE HELPER CONTRACT AND OFFLINE PROTOTYPE
Stage 2-NR-B1 Result: PASS
Stage 2-NR-B1 Decision: GO_ROUTE_B_HELPER_SYNTHETIC_VALIDATION
Stage 2-NR-B1 Mode: IMPLEMENT_AND_VALIDATE_OFFLINE
Stage 2-CNE-U: PASS
Stage 2-CNE-T: DEFERRED / NOT EXECUTED
Stage-T Authorization: RETIRED_UNUSED_BY_ARCHITECTURE_DECISION
Stage-T Probe: NOT EXECUTED
Stage-T Authorization Consumed: NO
Phase 0: CLOSED_WITH_DEFER
Phase 0 Exit: DEFER_NATIVE_WITH_EXPLICIT_MVP_IMPACT
Native Route: ROUTE_B_SELECTED_FOR_PRODUCTION_OBSERVATION_DESIGN
Route A: NOT_SELECTED
Route B Implementation: OFFLINE_SYNTHETIC_HELPER_PROTOTYPE_VALIDATED
Route B Production Integration: NOT GRANTED
Node-only Production Fallback: PROHIBITED
Stage 2-CNE-J: COMPLETE
Stage 2-CNE-J-FIX: COMPLETE
Stage 2-CNE-K: BLOCKED_RUNTIME_ATTESTATION
Stage 2-CNE-KR: BLOCKED_RUNTIME_ATTESTATION
Stage 2-CNE-L: COMPLETE_OFFLINE
Stage 2-CNE-M: BLOCKED_EVIDENCE_FINALIZATION
Stage 2-CNE-N: BLOCKED_ROOT_CAUSE_UNVERIFIED
Stage 2-CNE-O: NO_GO_DIAGNOSTIC_FINALIZATION
Stage 2-CNE-P: COMPLETE_OFFLINE
Stage 2-CNE-Q: NO_GO_DIAGNOSTIC_PROBE
P1 Evidence Finalization Contract: COMPLETE
P1 SelfTest Gate Regression: FIXED
P1 Runtime Evidence: UNCHANGED
P1 Retained Evidence Modified: NONE
Stage 2-CNE-K Offline Closure: COMPLETE
Stage 2-CNE-L Offline Closure: COMPLETE
P2 Parent Handle Lifetime Repair: COMPLETE_OFFLINE
Stage 2-CNE-R: COMPLETE_OFFLINE
Stage 2-CNE-S: COMPLETE_OFFLINE
Stage 2-CNE-S Decision: GO_DIAGNOSTIC_PROBE_ONCE
P2 Stage 2-CNE-R Implementation: COMPLETE_OFFLINE
P2 Stage 2-CNE-R Diagnostic Probe: NONE
P2 Stage 2-CNE-R Observer Executions: 0
P2 Stage 2-CNE-R Execute Invocations: 0
P2 Stage 2-CNE-R Publish Invocations: 0
P2 Stage 2-CNE-R Blockers: FIXED
Stage Status: COMPLETE_OFFLINE / STATIC_CONTAINMENT_ACTIVE / RUNTIME_WRITE_0
P0 Runtime Evidence: SUPPORTED
WIN-ROOT-01: SUPPORTED / HOST_STATE_UNKNOWN
WIN-OPEN-01: SUPPORTED / HOST_STATE_UNKNOWN
WIN-ID-01: SUPPORTED / HOST_STATE_UNKNOWN
WIN-ENUM-01: BLOCKED_EVIDENCE_FINALIZATION
P1 Source/Build: COMPLETE
P1 Synthetic Runtime: COMPLETE
P1 Observer Executions: 2
P1 Primary Executions: 1
P1 Corrective Executions: 1
P1 Runtime Authorization: GRANTED_AND_CONSUMED
WIN-REPARSE-01: SUPPORTED
WIN-VOLUME-01: SUPPORTED_LOCAL_BASELINE
LAB-P1-CONTROL-01: SUPPORTED
LAB-REPARSE-01: SUPPORTED
LAB-REPARSE-02: SUPPORTED
LAB-REPARSE-03: SUPPORTED
LAB-REPARSE-06: SUPPORTED
LAB-REPARSE-07: SUPPORTED
LAB-P1-VOLUME-01: SUPPORTED_LOCAL_BASELINE
P1 Retained Evidence Runs: 2
P1 Host State: KNOWN_RETAINED_EVIDENCE
P2 Stage 2-CNE-L Execute: GRANTED_AND_CONSUMED_ONCE
P2 Stage 2-CNE-L Execute Retry: NONE
P2 Further Runtime Authorization: NOT GRANTED
P2 Current Diagnostic Run: 4b832f1f25dc423496a656f0115758be
P2 Controller Finalization: ATTEMPTED_ONCE_FAILED_BEFORE_PUBLISH
P2 Observer Executions in Stage 2-CNE-M: 0
P2 Finalization Executions in Stage 2-CNE-M: 1
P2 Further Finalization Authorization: NOT GRANTED
P2 Retained Evidence Modified by Stage 2-CNE-M: NONE
P2 Stage 2-CNE-N Execute: NONE
P2 Stage 2-CNE-N Observer Executions: 0
P2 Stage 2-CNE-N Retained Finalizations: NONE
P2 Stage 2-CNE-N Target Modifications: NONE
P2 Stage 2-CNE-N Root Cause: F_UNVERIFIED
P2 Stage 2-CNE-N Further Finalization: NOT GRANTED
P2 Stage 2-CNE-O Execute: NONE
P2 Stage 2-CNE-O Observer Executions: 0
P2 Stage 2-CNE-O Retained Finalizations: NONE
P2 Stage 2-CNE-O Target Modifications: NONE
P2 Stage 2-CNE-O Decision: NO_GO_DIAGNOSTIC_FINALIZATION
P2 Stage 2-CNE-P Authorization: IMPLEMENTATION REQUESTED; EXECUTION NOT GRANTED
P2 Stage 2-CNE-Q Review: COMPLETE_OFFLINE
P2 Stage 2-CNE-Q Decision: NO_GO_DIAGNOSTIC_PROBE
P2 Stage 2-CNE-Q Diagnostic Probe: NONE
P2 Stage 2-CNE-Q FinalizeEvidence: NOT GRANTED
P2 Stage 2-CNE-Q Blockers: INVENTORY_DRIFT_CLEANUP_ORDER; FIXED_ROOT_ENFORCEMENT
P2 Stage 2-CNE-S Review: COMPLETE_OFFLINE
P2 Stage 2-CNE-S Blockers: NONE
P2 Stage 2-CNE-S Diagnostic Probe: NOT EXECUTED
P2 Stage 2-CNE-S Diagnostic Probe Authorization: AUTHORIZED_ONCE_FOR_STAGE_2_CNE_T
P2 Stage 2-CNE-S FinalizeEvidence: NOT GRANTED
P2 Stage 2-CNE-T Diagnostic Probe: FRESH_AUTHORIZATION_REQUIRED
P2 Stage 2-CNE-T Run ID: 4b832f1f25dc423496a656f0115758be
P2 Stage 2-CNE-T Operation: TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH
P2 Stage 2-CNE-T Maximum Executions: 1
P2 Stage 2-CNE-T Observer: NOT GRANTED
P2 Stage 2-CNE-T P2 Execute: NOT GRANTED
P2 Stage 2-CNE-T FinalizeEvidence: NOT GRANTED
P2 Stage 2-CNE-T Destination Publish: NOT GRANTED
P2 Stage 2-CNE-T Result: COMPLETE_OFFLINE
P2 Stage 2-CNE-T Decision: GO_INDEPENDENT_STAGE_T_AUTHORIZATION_ARTIFACT_CONTRACT_REVIEW2
P2 Stage 2-CNE-T Consumption Marker Schema: 15 TOTAL / 14 CANONICAL PAYLOAD
P2 Stage 2-CNE-T Consumption Marker Self-Hash: artifactSha256 / NON-CIRCULAR
P2 Stage 2-CNE-T Production Entry Invocation Count: 0
P2 Stage 2-CNE-T Production Preflight: NOT_INVOKED
P2 Stage 2-CNE-T Primary Failure: NONE_WITHIN_FIX2_SCOPE
P2 Stage 2-CNE-T Authorization Artifact: CONTRACT_DEFINED_AND_VALIDATED / 26_FIELDS / FRESH_NOT_ISSUED
P2 Stage 2-CNE-T Authorization Artifact Contract: docs/contracts/STAGE_2_CNE_T_AUTHORIZATION_ARTIFACT_CONTRACT.md
P2 Stage 2-CNE-T Authorization Artifact Manifest Hash: 0a8228abce4f3b1e056ad62a4c2744e6f43f3049b83364a153ced21f54acd62f
P2 Stage 2-CNE-T Authorization Artifact Checks: 34 / PASS
P2 Stage 2-CNE-T Approval: DEDICATED_LEAF_ABSENT / NOT_ISSUED
P2 Stage 2-CNE-T Probe Consumed: NO
P2 Stage 2-CNE-T Sentinel Created: NO
P2 Stage 2-CNE-T Result Written: NO
P2 Stage 2-CNE-T Evidence Modified: NONE
P2 Stage 2-CNE-T-FIX1: COMPLETE_OFFLINE
P2 Stage 2-CNE-T Authorization: CONTRACT_VALIDATED_BUT_NOT_ISSUED_OR_CONSUMED
P2 Stage 2-CNE-T Fresh Authorization: NOT_ISSUED
P2 Stage 2-CNE-T Authorization Publish Attempts: 0
P2 Stage 2-CNE-T Approval Publish Attempts: 0
P2 Stage 2-CNE-T Provisioning Authorization: CONSUMED_ONCE
P2 Stage 2-CNE-T Provisioning Invocation Count: 1
P2 Stage 2-CNE-T Fixed Roots: PRESENT_AND_VALID_FOR_REPROVISIONING
P2 Stage 2-CNE-T Reprovisioning Approval Artifact: PRESENT_AND_VALID_FOR_REPROVISIONING
P2 Stage 2-CNE-T Provisioning Receipt: PRESENT_AND_VALID_FOR_REPROVISIONING
P2 Stage 2-CNE-T-FIX3: COMPLETE_OFFLINE
P2 Stage 2-CNE-T Read-only Preflight: PASS_UNTIL_INDEPENDENT_AUTHORIZATION_CONTRACT_REVIEW
P2 Stage 2-CNE-T Probe: NOT EXECUTED
P2 Stage 2-CNE-T Authorization: CONTRACT_VALIDATED_BUT_NOT_ISSUED_OR_CONSUMED
P2 Stage 2-CNE-T-FIX4: COMPLETE_CONTRACT
P2 Stage 2-CNE-T Partial Provisioning State: INVALID_FOR_STAGE_T
P2 Stage 2-CNE-T Receipt-only Recovery: PROHIBITED
P2 Stage 2-CNE-T-CLEANUP: COMPLETE
P2 Stage 2-CNE-T Partial State Cleanup: REMOVED
P2 Stage 2-CNE-T Cleanup Invocation Count: 1
P2 Stage 2-CNE-T Cleanup Retry: NONE
P2 Stage 2-CNE-T Authorization Root: PRESENT_AND_VALID_FOR_REPROVISIONING
P2 Stage 2-CNE-T Result Root: PRESENT_AND_VALID_FOR_REPROVISIONING
P2 Stage 2-CNE-T Approval Artifact: PRESENT_VALID_FOR_REPROVISIONING_BUT_INVALID_FOR_STAGE_T
P2 Stage 2-CNE-T Cleanup Receipt: PRESENT_AND_VALIDATED
P2 Stage 2-CNE-T Provisioner Repair: COMPLETE_OFFLINE
P2 Stage 2-CNE-T-PROVISION-REVIEW2: FIX_REQUIRED
P2 Stage 2-CNE-T-PROVISION-FIX3: COMPLETE_OFFLINE
P2 Stage 2-CNE-T-PROVISION-REVIEW3: FIX_REQUIRED
P2 Stage 2-CNE-T-PROVISION-FIX4: COMPLETE_OFFLINE
P2 Stage 2-CNE-T-PROVISION B7 Enumeration Failure Handling: FIXED_OFFLINE
P2 Stage 2-CNE-T-PROVISION B7 Structured Complete Contract: VALIDATED
P2 Stage 2-CNE-T-PROVISION B1-B6: CLOSED_UNCHANGED
P2 Stage 2-CNE-T-PROVISION B7 Failure Telemetry: FIXED_OFFLINE
P2 Stage 2-CNE-T-PROVISION Primary Failure Preservation: VALIDATED
P2 Stage 2-CNE-T-PROVISION Failure-State Refresh Boundary: VALIDATED
P2 Stage 2-CNE-T Reprovisioning: COMPLETE / STRICT_READBACK_PASS
P2 Stage 2-CNE-T Cleanup Authorization: CONSUMED_ONCE
P2 Stage 2-CNE-T Repair Authorization: NOT GRANTED
P2 Stage 2-CNE-T Reprovisioning Authorization Contract: COMPLETE
P2 Stage 2-CNE-T Reprovisioning Contract Source: docs/contracts/STAGE_2_CNE_T_REPROVISION_AUTHORIZATION_CONTRACT.md
P2 Stage 2-CNE-T Reprovisioning Execution Authorization: CONSUMED_ONCE_NOT_REUSABLE
P2 Stage 2-CNE-T Reprovisioning Authorization Artifact: PRESENT_AND_VALID
P2 Stage 2-CNE-T Reprovisioning Authorization ID: stage2-cne-t-reprovision:8a385c02-06e8-426d-815d-f07e4231f953
P2 Stage 2-CNE-T Reprovisioning Authorization Consumed: YES / NOT_REUSABLE
P2 Stage 2-CNE-T Reprovisioning Production Invocation Count: 1
P2 Stage 2-CNE-T Reprovisioning Execution Marker: PRESENT_AND_VALID
P2 Stage 2-CNE-T Reprovisioning Fixed Targets: PRESENT_AND_VALID_FOR_REPROVISIONING
P2 Stage 2-CNE-P Target Evidence Modified: NONE
P2 Stage 2-CNE-P Target Inventory: NOT TOUCHED
P2 Stage 2-CNE-P Observer Executions: 0
P2 Stage 2-CNE-P Execute Invocations: 0
P2 Stage 2-CNE-P Publish Invocations: 0
P2 Stage 2-CNE-P Real One-Shot Sentinel: NONE
P0 Retained Evidence: UNCHANGED
P0 Retained Evidence Runs: 2
P0 Metadata Inventory SHA-256 Before/After Corrective Run: d60f763672ed96fb1b5169756ecbb290e2923f5e31d7ca6e3b7b990b2d77a9dd
P1 Final Run ID: 0f7d752697524177841cfbb8b009ae95
P1 Primary Retained Run ID: b865581382564fddbb36b5996e3d9cda
Static Containment: ACTIVE
Native Route Decision: ROUTE_B_SEPARATE_PROCESS_READ_ONLY_NATIVE_HELPER
Route B Protocol Version: 1
Route B Operations: observe-directory
Route B Request / Response / Entry Limits: 65536 / 1048576 / 128
Route B Test Bootstrap: FIXED_REPOSITORY_FIXTURE_PARENT_PLUS_SINGLE_COMPONENT / LAB_ONLY
Route B Independent Review: PASS
Production Integration Authorization: NOT GRANTED
Production Integration: NOT GRANTED
Real Palworld Access: NONE
Next Candidate: NONE_AUTOMATIC / SEPARATE_ROUTE_B_INTEGRATION_AUTHORITY_STAGE_REQUIRED
```

The P1 gate regression was isolated to Windows PowerShell 5.1 native argument
marshalling: JSON passed as a Python argv value lost its double quotes and caused
`JSONDecodeError` during in-memory finalization-plan validation. The controller now
writes the object to a repository-external temporary JSON file and reuses the
existing strict Draft 2020-12 path; the temporary file is removed in `finally`.
P1 retained Evidence and P0/P1 inventories remain unchanged.

The prior Stage 2-CNE-KR P2 Execute created and started the observer, but the observer exited 8 and the controller returned a failed attestation. That run remains retained diagnostically; it was not retried or finalized.
## 2. Current Product Boundary

Currently authorized and completed:

- P0 fixed synthetic root/open/identity evidence.
- P1 source, controller, schema, and fixed Release|x64 build.
- Two fixed P1 synthetic observer executions (primary plus one corrective); authorization consumed.
- Read-only SelfTest, Preflight, InspectLeftovers, Evidence validation, and audit.

Not authorized:

- Another P1 Execute, corrective retest, or observer launch.
- P3 or later runtime work.
- Production helper adoption, production launch/root binding, or Electron integration.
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

Stop at Stage 2-CNE-K / Stage 2-CNE-KR:

```text
Stage 2-CNE-K: BLOCKED_RUNTIME_ATTESTATION
P2 Final Execute Authorization: GRANTED_AND_CONSUMED
Further P2 Runtime Authorization: NOT GRANTED
P2 Observer Executions in this closure: 1
P2 Retained Evidence Runs: 3
P2 Host State: KNOWN_RETAINED_EVIDENCE
Unexpected Leftovers: NONE
Static Containment: ACTIVE
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
```

The one authorized P2 Execute was consumed exactly once. Do not retry P2,
run P0/P1 Execute, finalize the failed P2 Evidence, select a Native Route,
begin P3, integrate Electron, or access a real Palworld/Steam environment
without a separately approved Stage.

## 7. Stage 2-CNE-KR — P2 Reopen Evidence Fidelity Recovery (result)

```text
Stage: Stage 2-CNE-KR — P2 REOPEN EVIDENCE FIDELITY RECOVERY
Status: BLOCKED_RUNTIME_ATTESTATION
Offline Analysis: COMPLETE
Implementation: COMPLETE (offline contract/schema/SelfTest changes)
Runtime Attestation: BLOCKED
P2 Evidence Fidelity Fix Commit: b63a0db
Focused Review Before Execute: PASS
P0 SelfTest: PASS; read-only
P1 SelfTest: PASS; read-only
P1 FinalizeEvidence SelfTest: PASS; read-only
P2 Candidate-Reopen Contract SelfTest: PASS; read-only
P2 Offline Release|x64 Build: PASS; 0 warnings; 0 errors
P2 Offline Observer SHA-256: a2019bb7ceff5ec7c269192e377ec0f58fee8ae9fecd0efb291387982b86c37a
P2 Offline Preflight: PASS
P2 Offline InspectLeftovers: PASS; UNKNOWN_ENTRIES=0
P2 Offline Containment: PASS; direct-import 9/9; npm runner blocked by spawn EPERM
P2 Runtime Authorization: GRANTED_AND_CONSUMED
P2 Execute Count in this closure: 1
P2 Execute Retry: NONE
Further Runtime Authorization: NOT GRANTED

WIN-ENUM-01: FAILED / RUNTIME_ATTESTATION_INCOMPLETE
P2 Final Run ID: 6d77c0f129464719b3526cb5de1bfecf
P2 Runtime Run Summary SHA-256: 8bdee264bb861efcccb6e7498e5036c015fc71b946ef5331897a81b4f080d2293
Controller Exit: 1
Observer Process Created: true
Observer Process Started: true
Observer Launch Hook Reached: true
Observer Exit: 8
Timed Out: false
Output Limit Exceeded: false
Fixture Creation: COMPLETE
Manifest Written: COMPLETE
Schema Validation Before Launch: COMPLETE
Controller Cleanup: COMPLETE
Post-Execute InspectLeftovers: PASS; UNKNOWN_ENTRIES=0
Controller Host State: KNOWN_RETAINED_EVIDENCE
Run Summary Host State: OBSERVER_HANDLES_CLOSED
Runtime Evidence Artifacts: 9/9 present
Controller Evidence Validation: NOT COMPLETED
Execution Success: false
Support State: FAILED

Candidate-Reopen Evidence Records: 6
Candidate Parent Handle Valid: 0/6
Actual Open Attempts: 0
Actual Reopen Successes: 0
Failure Stage: INITIAL_OPEN for 6/6 records
Recorded rawWin32Error: 0 with openAttempts=[]; no actual OS open error was captured
Handle-Close Evidence: not reached for candidate reopen
P2 Runtime Schema: BLOCKED — candidate-reopen record rejected by evidence-artifacts-p2.schema.json

P2 Historical Evidence: RETAINED_UNCHANGED
Historical Baseline Files: 20
Historical Files Changed: 0
Current Retained P2 Runs: 10bb6243222a4851839c0ab87350e403; e59b9541c4594c66a50a1b554bfc923d; 6d77c0f129464719b3526cb5de1bfecf
P0 Retained Evidence: UNCHANGED
P1 Retained Evidence: UNCHANGED
Static Containment: ACTIVE
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Next Candidate: STAGE_2_CNE_T_PROVISIONING_PARTIAL_STATE_REVIEW; NO_RETRY_OR_PROBE
```

The offline fidelity contract fix, strict schema variants, SelfTest gates, Release|x64
build, preflight, and focused review all passed. The single authorized runtime
Execute started the observer and reached its launch hook, but the observer exited
8 before controller Evidence validation and finalization. The retained runtime
bundle is diagnostic evidence only.

The six retained `candidate-reopen` records show `parentHandleValid=false`,
`openAttempts=[]`, `failureStage=INITIAL_OPEN`, and `rawWin32Error=0`. Static
inspection shows the enumeration path closes `current.directory.handle` before
calling `OpenP2CandidateRelative`; the same ordering is present in base commit
`d1eaeb5`. This is the remaining runtime blocker, not a successful reopen result.

The runtime bundle was not manually repaired or finalized. No post-runtime source
fix, observer launch, or retry was performed. Historical P2 Evidence remained
byte-for-byte unchanged, cleanup and leftover inspection completed, and no real
Palworld, Steam, save-data, game-file, or user-data write occurred.

## 8. Stage 2-CNE-L — P2 Parent Handle Lifetime Repair (result)

```text
Stage: Stage 2-CNE-L — P2 PARENT HANDLE LIFETIME REPAIR
Status: BLOCKED_RUNTIME_ATTESTATION
Offline Analysis: COMPLETE
Implementation: COMPLETE — parent owner state, precondition gate, close-order repair
Lifetime Regression SelfTest: PASS; observer not launched
P0 SelfTest: PASS
P1 SelfTest: PASS
P1 FinalizeEvidence SelfTest: PASS
P2 SelfTest: PASS
P2 Preflight: PASS; non-elevated
P2 InspectLeftovers before Execute: PASS; UNKNOWN_ENTRIES=0
Release|x64 Build: PASS; warnings=0; errors=0
Observer SHA-256: 971d7c314d56e3413267581f12fc2f0a46e77ec6603b75e73a4774d6e4a896ff
P2 Runtime Authorization: GRANTED_AND_CONSUMED_ONCE
Additional retry: NONE
Further Runtime Authorization: NOT GRANTED

P2 Run ID: 4b832f1f25dc423496a656f0115758be
Controller Exit: 1
Observer Exit: 0
Timed Out: false
Output Limit Exceeded: false
Controller Failure Phase: evidence-finalization
Controller Failure: Replace(...): The path is not of legal form.

Parent Handle Valid: true=184; false=0
Parent Close Count: 7 inferred from 191/191 successful case-handle close records
Child Close Count: 184/184
Child-Before-Parent: PASS

Enumeration Cases: 7
Explicit Terminals: 7/7
Unique / Expected: 184 / 184
Missing / Unexpected / Duplicates: 0 / 0 / 0

Reopen Eligible / Attempts / Successes / Failures: 184 / 184 / 184 / 0
Directory Retries: 0
Identity Mismatches: 0
Path Fallback: 0
Candidate Handle-Close Failures: 0

Runtime Evidence: 9 required artifacts present; transitional validation PASS
Run Summary SHA-256: 4278c5247c614d5b14c734732ca894a6859a2aefba3f71860998eb23aa04ce76
Finalization: BLOCKED; cleanup-result.json.p2-finalize.tmp remained
Post-Execute InspectLeftovers: FAIL; incomplete Evidence 4b832f1f25dc423496a656f0115758be

Historical P2 Evidence: UNCHANGED
P0 Evidence: UNCHANGED
P1 Evidence: UNCHANGED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
Next Gate: EXPLICIT_ARCHITECTURE_DECISION_REQUIRED
```

The source defect was the pre-existing close at the end of enumeration: the
case-owned parent directory handle was closed before candidate reopen. Stage
2-CNE-L now keeps the non-copyable RAII-backed owner live through enumeration,
all candidate reopen/query/Evidence records, and terminal classification; it
checks owner state, raw-handle validity, parent identity, and component
validation before every reopen. Candidate handles close before the parent, and
the parent closes once before the root.

The single authorized runtime proved the lifetime repair: all 184 candidate
records had `parentHandleValid=true`, one or more open attempts, successful
reopen, and successful candidate close. The runtime still fails the Stage gate
because controller evidence finalization left a temporary artifact, so the
bundle was not manually repaired or finalized. No retry, post-runtime source
fix, P0/P1 Execute, historical Evidence edit, unknown-entry deletion, or real
Palworld/Steam/save-data access occurred.
## 9. Stage 2-CNE-M — P2 Controller-Only Evidence Finalization Recovery (result)

```text
Stage: Stage 2-CNE-M — P2 CONTROLLER-ONLY EVIDENCE FINALIZATION RECOVERY
Status: BLOCKED_EVIDENCE_FINALIZATION
Offline Analysis: COMPLETE
Implementation: COMPLETE — controller-only finalization source/mode/schema/self-test
Runtime Observer Executions in this Stage: 0
P2 Execute: NONE

P2 Final Run ID: 4b832f1f25dc423496a656f0115758be

Root Cause Reproduced Offline:
Failing operation: [System.IO.File]::Replace($source,$destination,$null,$true)
Method overload: System.IO.File.Replace(string,string,string,bool)
Source: cleanup-result.json.p2-finalize.tmp
Destination: cleanup-result.json
Backup path state: null
Exact invalid value: null backup path
Source fix: same-directory PalGuard.P1.Native.Replace -> MoveFileExW(REPLACE_EXISTING|WRITE_THROUGH), with no backup argument

Pre-Finalization Gates:
P0 SelfTest: PASS
P1 SelfTest: PASS; P1 FinalizeEvidence SelfTest: PASS
P2 SelfTest: PASS; P2 FinalizeEvidence SelfTest: PASS
P2 Preflight: PASS; non-elevated
P2 InspectLeftovers: PASS; UNKNOWN_ENTRIES=0
PowerShell 5.1/7 parse: PASS
Draft 2020-12 schema parse: PASS
direct-import containment: PASS; 9/9 tests

Controller-Only Finalization: ATTEMPTED_ONCE
Exit: 1
Failure: access denied creating the new same-directory temporary file for leftovers.json
Temporary inventory after failure: cleanup-result.json.p2-finalize.tmp
Publish phase: NOT REACHED; no final artifact was partially updated
Observer executions: 0
Finalization retries: NONE

Read-Only Post-Failure Verification:
Evidence inventory: 84 files before / 84 after
Historical P0/P1/P2 inventory changes: NONE
Target retained run changes: NONE
Existing transitional Evidence: PRESERVED
Unknown entries deleted: NONE

Static Containment: ACTIVE
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Further P2 Execute: NOT AUTHORIZED
Further P2 Finalization: NOT AUTHORIZED
Next Gate: EXPLICIT_DECISION_REQUIRED
```

The source recovery path and repository-external regression coverage are complete,
but the one authorized retained-run finalization was blocked before publish by a
Windows access-denied error while creating the new `leftovers.json` temporary
file. The retained legacy temporary artifact was preserved and not manually
deleted. Per the Stage authorization, no finalization retry was performed.

## 10. Stage 2-CNE-N — P2 Retained Evidence Access-Denial Audit (result)

```text
Stage: Stage 2-CNE-N — P2 RETAINED EVIDENCE ACCESS-DENIAL AUDIT
Status: BLOCKED_ROOT_CAUSE_UNVERIFIED
Root Cause: F — UNVERIFIED
Target Run: 4b832f1f25dc423496a656f0115758be
Target Evidence: C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be\evidence
```

Read-only audit evidence excludes A (path), B (new-file ACL/owner/attributes),
D (temp collision), and a deterministic C (controller/directory handle conflict
was not reproduced in repository-external mocks). E (external policy/process)
remains possible but unconfirmed: Controlled Folder Access was enabled, with no
matching Defender event retained for the failure window. The historical exact
exception/native code, controller/observer handle trace, and actual temporary
nonce are absent. The required classification is therefore F — UNVERIFIED.

The target inventory is unchanged: 12 entries before and after, identical
pre/post inventory JSON hash `f96e7aa1290fff5e34e48f5878d03071c491dd94cdf755ba439fb79a9033e321`,
reparse count 0, and target modifications NONE. ACL/owner/attribute changes,
legacy temp deletion, P2 Execute, observer executions, and retained finalization
in Stage 2-CNE-N were all NONE. Static containment is ACTIVE; native and
production routes remain NONE / NOT GRANTED.

The completed Windows PowerShell 5.1 SelfTest artifact reports P0/P1/P2
SelfTest and P1/P2 FinalizeEvidence SelfTest PASS with observerExecuted=false.
A later retry timed out after 34 seconds; its agent-started process was stopped,
and a subsequent exact read-only inventory remained unchanged. Direct
containment imports passed 12/12, PowerShell parsing passed for P0/P1/P2, and
no source fix is authorized under F.

Detailed evidence: `docs/audits/STAGE_2_CNE_N_P2_RETAINED_EVIDENCE_ACCESS_DENIAL_AUDIT.md`.
Further P2 Execute and FinalizeEvidence remain NOT GRANTED. The next gate is a
separately authorized diagnostic capture retaining the missing error, nonce,
handle, and external-policy evidence; no retained-run retry or cleanup is
permitted.

## 11. Stage 2-CNE-R — P2 Diagnostic Probe Safety Blocker Fix (result)

Stage: Stage 2-CNE-R — P2 DIAGNOSTIC PROBE SAFETY BLOCKER FIX
Status: COMPLETE_OFFLINE
Decision: NO_GO_DIAGNOSTIC_PROBE
Diagnostic execution authorization: NOT GRANTED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED

Blocker 1: FIXED. Post-operation inventory is captured and compared before
cleanup is considered. External drift, inventory capture failure, and identity
mismatch fail closed with cleanupAttempted=0, cleanupAllowed=0,
cleanupCompleted=0, no retry, and no unknown-entry deletion. Cleanup is
allowed only for EXPECTED_TEMP_ONLY after path, identity, containment,
reparse, legacy, and destination checks. A final inventory mismatch does not
trigger additional cleanup.

Blocker 2: FIXED_OFFLINE. The production diagnostic context and entry point use
fixed Run ID 4b832f1f25dc423496a656f0115758be and fixed canonical run, Evidence,
authorization, sentinel, result, and result-path values. The fixed validator
checks containment, direct-child names, object type, reparse ancestry, volume
identity, inventory, and approval consistency before any temporary operation.
Caller-supplied roots are isolated to the explicit test-only mock context.

Focused SelfTest: PASS; 24/24 cases; mock-only
Stage R regression: PASS; PowerShell 7 and Windows PowerShell 5.1
Direct containment/static regression: PASS
P2 aggregate SelfTest: known baseline FINALIZATION_TEMP_HASH_MISMATCH before
the Stage R diagnostic path; no Stage R production operation was reached
Node test runner: known spawn EPERM; direct static regression used

Target Evidence modified: NONE
Target inventory accessed: NONE
ACL modified: NONE
Attributes modified: NONE
Legacy temp modified: NONE
Real sentinel created: NONE
Diagnostic probe executed: NONE
P2 Execute: NONE
Observer executions: 0
Retained-run finalization: NONE
Publish invocations: 0
Root escape: NONE
Unknown entries deleted: NONE
Native Route: NONE
Production Integration: NONE
Real Environment Writes: NONE
Push: NONE
PR: NONE
Merge: NONE
Next Gate: Stage 2-CNE-S focused review

The repository-external mock and direct-import checks exercised the new
fail-closed branches without accessing retained Evidence or creating the real
sentinel. Real diagnostic execution remains unauthorized.


## 12. Stage 2-CNE-S — P2 Diagnostic Probe Safety Blocker Fix Review (result)

Stage: Stage 2-CNE-S — P2 DIAGNOSTIC PROBE SAFETY BLOCKER FIX REVIEW
Status: COMPLETE_OFFLINE
Decision: GO_DIAGNOSTIC_PROBE_ONCE
Diagnostic probe authorization: AUTHORIZED_ONCE_FOR_STAGE_2_CNE_T
FinalizeEvidence authorization: NOT GRANTED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED

The Stage 2-CNE-Q inventory/cleanup-order and fixed-root enforcement blockers
are closed by f671287. Review evidence is recorded in
docs/audits/STAGE_2_CNE_S_P2_DIAGNOSTIC_PROBE_SAFETY_BLOCKER_FIX_REVIEW.md.

Blocker review:

```text
Post-inventory before cleanup: PASS
External drift cleanup prohibition: PASS; supplemental cleanupAttempted=0
Inventory capture failure: PASS; supplemental post-capture cleanupAttempted=0
Temporary identity gate: PASS; supplemental cleanupAttempted=0
Final inventory verification: PASS
Additional cleanup prohibition: PASS; final-mismatch cleanup event count=1
Fixed Run ID/root/Evidence/authorization/result roots: PASS; production context has no caller path parameters
Caller/environment/current-directory override: REJECTED
Mandatory fixed validator: PASS; before temporary operation
Test-only injection isolation: PASS
Validator failure side effects: 0
BLOCKER: NONE
REQUIRED_NON_BLOCKING: Stage Q native-error wiring and conservative integrity/ACL capture remain unchanged
ADVISORY: DiagnosticSelfTest remains direct-import-only
```

Next Stage: Stage 2-CNE-T — P2 Retained Evidence One-Shot Diagnostic Probe Execution
Authorized next action: Execute one temporary diagnostic probe against the fixed target in Stage 2-CNE-T
Run ID: 4b832f1f25dc423496a656f0115758be
Stage: Stage 2-CNE-T
Operation: temporary diagnostic probe; destination publish: NOT GRANTED
Maximum executions: 1
Diagnostic probe authorization: AUTHORIZED_ONCE_FOR_STAGE_2_CNE_T
FinalizeEvidence authorization: NOT GRANTED
Observer: NOT GRANTED
P2 Execute: NOT GRANTED
Destination publish: NOT GRANTED

Safety record:

```text
Target Evidence modified: NONE
Target inventory accessed: NONE
ACL modified: NONE
Attributes modified: NONE
Legacy temp modified: NONE
Real sentinel created: NONE
Diagnostic probe executed: NONE
P2 Execute: NONE
Observer executions: 0
Retained-run finalization: NONE
Publish invocations: 0
Root escape: NONE
Unknown entries deleted: NONE
Native Route: NONE
Production Integration: NONE
Real Environment Writes: NONE
Push: NONE
PR: NONE
Merge: NONE
```

Unverified: the real retained-run probe and live fixed production roots were not accessed; Node test runner remains blocked by spawn EPERM, while direct static assertions passed.

## 13. Stage 2-CNE-T-FIX1 — P2 One-Shot Diagnostic Probe Pre-Execution Gate Repair (result)

```text
Stage: Stage 2-CNE-T-FIX1
Status: BLOCKED_BEFORE_EXECUTION
Stage 2-CNE-T Probe Consumed: NO
Stage 2-CNE-T Sentinel Created: NO
Stage 2-CNE-T Result Written: NO
Stage 2-CNE-T Evidence Modified: NONE
Stage 2-CNE-T-FIX1: BLOCKED_AUTHORIZATION_ROOT_CONTRACT
Stage 2-CNE-T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
```

The live production diagnostic surface was still labeled Stage P and stopped
at the obsolete authorization failure. FIX1 changes the diagnostic identity to
Stage T, binds the fixed operation `TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH`,
uses the Stage T sentinel/token identity, and routes the fixed production context
through the existing one-shot attempt only after the fixed validator passes.
The validator now requires both canonical output roots to pre-exist as ordinary,
non-reparse directories on the run root's volume, with an empty authorization
root (except the controller-owned sentinel after reservation) and an empty result
root. No root creation, fallback, cleanup, or caller/environment/current-directory
override is permitted.

The existing fixed-root contract defines the canonical paths and fail-closed
validation but does not define who provisions the missing authorization root or
result root. FIX1 therefore records a contract blocker rather than creating either
root. The repository-external focused `DiagnosticSelfTest` is exposed through the
existing P2 mode and passes 33 mock-only cases, including missing-root zero-side-
effect gates, caller/environment/current-directory override rejection, reparse
and volume checks, sentinel/result-entry rejection, and forbidden-route counters.

Safety record:

```text
Diagnostic probe executed: NONE
Sentinel created: NONE
Result written: NONE
Evidence modified: NONE
Observer executions: 0
P2 Execute invocations: 0
FinalizeEvidence invocations: 0
Publish invocations: 0
Real Environment Writes: NONE
```

Next Gate: define external provisioning ownership and verification for both fixed
output roots, provision them outside the controller under a separately reviewed
pre-execution procedure, then rerun only the fixed Stage T preflight. Do not run the one-shot probe from FIX1.

## 14. Stage 2-CNE-T-FIX2 — Fixed Root External Provisioning Contract (result)

Stage 2-CNE-T-FIX1: COMPLETE_OFFLINE
Stage 2-CNE-T-FIX2: COMPLETE_CONTRACT
Stage 2-CNE-T Production Entry: REPAIRED_OFFLINE
Stage 2-CNE-T Fixed Root Provisioning: NOT EXECUTED
Stage 2-CNE-T Probe: NOT EXECUTED
Stage 2-CNE-T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED

FIX2 assigns provisioning to a separately authorized external operator. The
controller consumes neither provisioning authority nor approval creation
authority: it accepts only the fixed Stage-T approval artifact, validates exact
paths, root identities, volume, owner SID, ACL SDDL, attributes, inventory,
and artifact hash, then proceeds only through the already retained Stage-T
one-shot authorization.

The contract, approval artifact fields, root inventories, provisioning receipt,
read-only preflight, reuse rules, and stop conditions are defined once in
docs/audits/STAGE_2_CNE_T_FIX2_FIXED_ROOT_EXTERNAL_PROVISIONING_CONTRACT.md.
No real root, approval artifact, receipt, sentinel, result, or retained
Evidence was created or accessed by FIX2.

Safety record:

Authorization Root Created: NO
Result Root Created: NO
Approval Artifact Created: NO
Probe Executed: NO
Sentinel Created: NO
Result Written: NO
Evidence Modified: NONE
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Real Environment Writes: NONE
Stage 2-CNE-T Authorization Consumed: NO

Next Gate: a separately approved fixed-root provisioning Stage may execute the
external procedure; after its receipt and read-only preflight pass, a separate
Stage-T execution authorization is still required.
## 15. Stage 2-CNE-T-PROVISION-AUDIT — Partial provisioning audit (result)

Stage: Stage 2-CNE-T-PROVISION-AUDIT
Mode: AUDIT / read-only
Result: BLOCKED_RECEIPT_ROOT_CAUSE_UNVERIFIED
Decision: NO_RECEIPT_ONLY_RECOVERY; NO_RETRY; NO_STAGE-T_PROBE

The live authorization and result roots remain consistent with the recorded
partial state. The authorization root contains exactly the fixed approval
artifact and the result root is empty. Root identities, volume identity,
owner SID, ACL SDDL, attributes, no-reparse ancestry, approval field set, file
SHA-256, and canonical approval SHA-256 all match the approved snapshot.

The available provisioning record identifies a PowerShell 7 empty-directory
read-only .Count check as the suspected root cause after approval publish and
before receipt publish. Exact exception type/message, stack, native/Win32
error, failing call, temporary receipt path, and atomic receipt-publish trace
are not preserved. A receipt-only recovery would therefore require facts not
currently available and is blocked; the audit does not infer them.

Safety record:
Provisioning Retried: NO
Receipt Created: NO
Roots Modified: NONE
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Modified: NONE
Stage-T Authorization Consumed: NO

Validation: PowerShell 7/5.1 parse PASS; direct fixed containment, inventory,
identity, security, approval schema/hash, sentinel/result/receipt absence, and
git diff --check PASS. Node containment runner remains a baseline failure
(spawn EPERM before test execution). Retained Evidence was not accessed.

Next Gate: obtain primary provisioning failure telemetry or use a separately
approved invalidation/recovery Stage. Do not create a receipt, retry
provisioning, access Evidence, or run Stage-T probe from this state.
## 16. Stage 2-CNE-T-FIX3 — Mandatory provisioning receipt preflight gate (result)

Stage 2-CNE-T-FIX3: COMPLETE_OFFLINE
Decision: GO_PARTIAL_STATE_DISPOSITION_CONTRACT
Stage 2-CNE-T-PROVISION: BLOCKED_PARTIAL_PROVISIONING
Stage 2-CNE-T-PROVISION-AUDIT: BLOCKED_RECEIPT_ROOT_CAUSE_UNVERIFIED
Fixed Authorization Root: PRESENT_PARTIAL_STATE
Fixed Result Root: PRESENT_PARTIAL_STATE
Approval Artifact: PRESENT_VALIDATED_PARTIAL_STATE
Provisioning Receipt: ABSENT
Stage T Read-only Preflight: BLOCKED_PROVISIONING_RECEIPT_ABSENT
Stage T Probe: NOT EXECUTED
Stage T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED

FIX3 adds the fixed provisioning receipt as a mandatory, fail-closed Stage-T
production preflight gate. The gate validates the narrow receipt contract,
strict field set, UTF-8 JSON, receipt identity/hash, fixed paths, root and
volume identities, owner/ACL/attributes, approval-file identity and hashes,
and current root inventories. Validation runs after fixed root and approval
validation and before sentinel, temporary, result, probe, Observer, Execute,
FinalizeEvidence, or Publish routes.

The current partial state was checked read-only and was rejected because the
canonical receipt is absent. No provisioning retry or receipt creation was
performed. The mock-only DiagnosticSelfTest covered valid receipt acceptance,
missing/invalid/mismatched receipt cases, reparse/canonical-path rejection,
and zero preflight side effects.

Safety record:

Provisioning Retried: NO
Receipt Created: NO
Roots Modified: NONE
Approval Artifact Modified: NO
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Modified: NONE
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Real Environment Writes: NONE
Stage 2-CNE-T Authorization Consumed: NO

Next Gate: define and separately approve the partial-state disposition contract.
Do not create a receipt, retry provisioning, or run the Stage-T probe.

## 17. Stage 2-CNE-T-FIX4 — Partial provisioning disposition and recovery contract

```text
Stage 2-CNE-T-FIX3: COMPLETE_OFFLINE
Stage 2-CNE-T-FIX4: COMPLETE_CONTRACT
Partial Provisioning State: INVALID_FOR_STAGE_T
Receipt-only Recovery: PROHIBITED
Partial State Cleanup: NOT EXECUTED
Provisioner Repair: NOT EXECUTED
Reprovisioning: NOT EXECUTED
Stage T Probe: NOT EXECUTED
Stage T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
```

FIX4 fixes the disposition of the existing partial state. The roots and
approval artifact are not reusable as successful provisioning output, and a
receipt must not be reconstructed from them. Exact cleanup, provisioner
repair, reprovisioning, and the Stage-T probe are separate authorizations and
separate executions.

The exact cleanup target set is the fixed approval artifact, fixed
authorization root, and fixed result root only. Any unknown or mismatched
cleanup gate stops with zero deletion; cleanup order and partial-failure
handling are defined in the FIX4 contract document.

Next Gate: separately approve exact partial-state cleanup. If ownership,
identity, boundary, or recovery sequencing cannot be proven, use
`NO_GO_STAGE_T_RECOVERY`. Do not create a receipt, execute cleanup, retry
provisioning, or run the Stage-T probe from this state.

## 18. Stage 2-CNE-T-CLEANUP — Exact partial-state cleanup result

```text
Stage 2-CNE-T-CLEANUP: COMPLETE
Result: COMPLETE
Decision: GO_OFFLINE_PROVISIONER_REPAIR_STAGE
Partial Provisioning State: REMOVED
Cleanup Authorization: CONSUMED_ONCE
Cleanup Invocation Count: 1
Cleanup Retry: NONE
Authorization Root: ABSENT
Result Root: ABSENT
Approval Artifact: ABSENT
Cleanup Receipt: PRESENT_AND_VALIDATED
Provisioning Receipt: ABSENT
Provisioner Repair: NOT EXECUTED
Reprovisioning: NOT EXECUTED
Stage T Probe: NOT EXECUTED
Stage T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
```

The separately authorized cleanup validated the FIX4 canonical paths,
FILE_ID_128 values, volume, owner SID, ACL, attributes, no-reparse state,
approval schema and byte/canonical hashes, exact authorization/result
inventories, parent inventory, and the absence of the provisioning receipt,
sentinel, diagnostic result, and prior cleanup receipt before its first
deletion.

The controller then deleted the exact approval artifact, removed the now-empty
authorization root non-recursively, removed the empty result root
non-recursively, verified final absence and unchanged siblings, and wrote the
separate create-new cleanup receipt at
`C:\PalGuard-Lab\stage2-cne-t-cleanup-receipt.json`.

```text
Approval Artifact Deleted: YES
Authorization Root Removed: YES
Result Root Removed: YES
Cleanup Receipt Created: YES
Remaining Objects: NONE
Unexpected Entries Deleted: NONE
Provisioning Retried: NO
Provisioning Receipt Created: NO
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Modified: NONE
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Real Environment Writes: EXACT PARTIAL-STATE CLEANUP ONLY
Stage 2-CNE-T Authorization Consumed: NO
```

Next Gate: separately approve offline provisioner repair. Do not rerun cleanup,
reconstruct a provisioning receipt, reprovision, or execute the Stage-T probe.

## 20. Stage 2-CNE-T-PROVISION-FIX1 — offline provisioner repair (current)

~~~text
Stage 2-CNE-T-CLEANUP: COMPLETE
Partial Provisioning State: REMOVED
Stage 2-CNE-T-PROVISION-FIX1: COMPLETE_OFFLINE
Provisioner Collection Normalization: COMPLETE_OFFLINE
Provisioner Failure Telemetry: COMPLETE_OFFLINE
Fixed Authorization Root: ABSENT
Fixed Result Root: ABSENT
Approval Artifact: ABSENT
Provisioning Receipt: ABSENT
Reprovisioning: NOT EXECUTED
Stage T Probe: NOT EXECUTED
Stage T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
Decision: GO_FOCUSED_REPROVISIONING_REVIEW
~~~

FIX1 repaired the suspected PowerShell empty-inventory scalar Count boundary
with explicit array normalization in a repository-external mock-only
provisioner. The fixed phase contract records the phase and operation before
each operation. Failure telemetry records the primary failure independently
from telemetry failure, including exception, invocation, stack, native-code
presence, temporary path/nonce, partial-state flags, identities, inventories,
hashes, and remaining objects. Completion is possible only after receipt
publish, readback, validation, and cross-artifact correlation.

Offline SelfTest passed 32 checks under the available PowerShell 5.1-compatible
parser and PowerShell 7. No real provisioning, cleanup, fixed-root creation,
approval/receipt creation, probe, sentinel, diagnostic result, Observer,
Execute, FinalizeEvidence, Publish, retained Evidence access, or Stage-T
authorization consumption occurred. Next gate is a separately reviewed
focused reprovisioning decision.
## 21. Stage 2-CNE-T-PROVISION-FIX2 — production provisioner integration and one-shot boundary repair

```text
Stage 2-CNE-T-PROVISION-REVIEW: FIX_REQUIRED
Stage 2-CNE-T-PROVISION-FIX2: COMPLETE_OFFLINE
Production Provisioning Entry: IMPLEMENTED_OFFLINE
Production Call Graph: VALIDATED_MOCK_ONLY
CLI Mode Preservation: FIXED
Production Approval Contract: VALIDATED
Production Receipt Contract: VALIDATED
One-Shot Provisioning Boundary: VALIDATED_OFFLINE
FINALIZATION_TEMP_HASH_MISMATCH: BASELINE_PROVEN
Fixed Provisioning Authorization Artifact: ABSENT
Fixed Provisioning Execution Marker: ABSENT
Fixed Authorization Root: ABSENT
Fixed Result Root: ABSENT
Approval Artifact: ABSENT
Provisioning Receipt: ABSENT
Reprovisioning: NOT EXECUTED
Stage T Probe: NOT EXECUTED
Stage T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
Decision: GO_REPEAT_FOCUSED_REPROVISIONING_REVIEW
```

FIX2 adds the explicit P2 `FixedRootProvisioning` production dispatch and the
function-only `Invoke-P2ProvisioningCore.ps1` private core. The production entry
accepts no caller path, Run ID, operation, environment override, current-directory
override, or test-context parameter. It fixes the production paths and validates
the separately issued `palguard.p2.cne-t.provisioning-authorization/1` artifact
at `C:\PalGuard-Lab\stage2-cne-t-provisioning-authorization.json`. The fixed
identity is `PALGUARD-STAGE-2-CNE-T-PROVISION-FIX2-ONE-SHOT`; maximum invocations
is one, and the artifact grants no Stage-T probe, Observer, P2 Execute,
FinalizeEvidence, or destination Publish authority.

The execution marker at
`C:\PalGuard-Lab\stage2-cne-t-provisioning-execution.json` is created with
create-new semantics before either output root. Any existing marker, receipt,
root, approval, result, sentinel, or failure telemetry blocks the call. Marker
creation consumes the provisioning authorization even when a later phase fails;
retry, automatic cleanup, and automatic rollback remain prohibited.

The production and repository-external SelfTest call graph share collection
normalization, phase tracking, full approval and receipt builders, the Stage-T
production validators, canonical hashing, same-directory atomic publish,
readback, cross-artifact correlation, failure-state refresh, and primary versus
telemetry error preservation. Failure state is refreshed before serialization,
so persisted telemetry includes current identities, inventories, remaining
objects, and temporary artifacts.

PowerShell 7 and Windows PowerShell 5.1 production-path SelfTests passed 31
checks each. Focused `DiagnosticSelfTest` passed 66 checks under both engines and
remained `DiagnosticSelfTest`; the previous PS7 aggregate
`FINALIZATION_TEMP_HASH_MISMATCH` was therefore excluded from the focused gate.
The mismatch is the documented pre-existing PowerShell 7 versus legacy
PowerShell 5.1 serialization baseline for `cleanup-result.json`, not a FIX2
provisioning defect.

A pre-change baseline invocation was unintentionally redirected by the known
mode-pollution bug into aggregate `SelfTest`. That aggregate path read existing
retained Evidence to create its repository-external finalization mock. It did
not modify retained Evidence. After the wrapper/core split, focused diagnostic
and provisioning validation use repository-external workspaces only.

```text
Real Provisioning Executed: NO
Cleanup Executed: NO
Authorization Root Created: NO
Result Root Created: NO
Approval Artifact Created: NO
Provisioning Receipt Created: NO
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Modified: NONE
Retained Evidence Access: PRE-FIX BASELINE READ ONLY; UNINTENDED; NO MODIFICATION
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Real Environment Writes: NONE
Stage 2-CNE-T Authorization Consumed: NO
```

## 22. Stage 2-CNE-T-PROVISION-FIX3 — primary failure preservation across failure-state refresh

~~~text
Stage 2-CNE-T-PROVISION-REVIEW2: FIX_REQUIRED
Stage 2-CNE-T-PROVISION-FIX3: COMPLETE_OFFLINE
B1-B6: CLOSED_UNCHANGED
B7 Failure Telemetry: FIXED_OFFLINE
Primary Failure Preservation: VALIDATED
Failure-State Refresh Boundary: VALIDATED
Real Reprovisioning: NOT EXECUTED
Stage T Probe: NOT EXECUTED
Stage T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
Decision: GO_B7_ONLY_FINAL_REVIEW
~~~

FIX3 places identity refresh, authorization/result inventory refresh, remaining
object capture, temporary-artifact capture, snapshot construction, telemetry
serialization, and telemetry write inside one protected secondary-failure
boundary. Any secondary exception is returned separately with its exact
REFRESH, SNAPSHOT, SERIALIZE, or WRITE stage; it cannot replace or rethrow over
the primary provisioning failure.

Refresh progress is committed to state after each completed step. The
structured result reports complete, partial, or unavailable failure state
without treating uncaptured values as successful empty values. A fallback
record preserves the original secondary failure even if telemetry-failure
capture itself also fails.

Repository-external production-path SelfTest passed 38 checks under PowerShell
7 and Windows PowerShell 5.1. It covers identity, both inventory, remaining
object, temporary artifact, snapshot, serialization, write, and combined
secondary failures while retaining the original receiptPublish phase,
operation, exception, stack, and native-error contract. Direct-import
containment passed 18/18, targeted ESLint passed, and repository typecheck
passed. No real provisioning, fixed-root access, authorization creation,
cleanup, probe, sentinel, diagnostic result, retained Evidence access,
Observer, P2 Execute, FinalizeEvidence, or Publish occurred.

Next Gate: repeat only the B7-focused final reprovisioning review. Do not create
the fixed authorization artifact, execute reprovisioning, or run the Stage-T
probe without separate explicit authorization.
## 23. Stage 2-CNE-T-PROVISION-FIX4 — enumeration fail-closed and explicit completion

~~~text
Stage 2-CNE-T-PROVISION-REVIEW3: FIX_REQUIRED
Stage 2-CNE-T-PROVISION-FIX4: COMPLETE_OFFLINE
B1-B6: CLOSED_UNCHANGED
B7 Enumeration Failure Handling: FIXED_OFFLINE
B7 Structured Complete Contract: VALIDATED
Real Reprovisioning: NOT EXECUTED
Stage T Probe: NOT EXECUTED
Stage T Authorization: PRESERVED_UNCONSUMED
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
Decision: GO_B7_FINAL_CONFIRMATION_REVIEW
~~~

FIX4 makes every failure-state directory enumeration terminating with
`-ErrorAction Stop`. Authorization-root, result-root, remaining-object, and
temporary-artifact enumeration commit their captured values and completion
flags only after enumeration, normalization, and result construction succeed.
A normal empty directory therefore records an empty inventory with completion
`true`, while an enumeration failure leaves the corresponding flag `false` and
returns a secondary `REFRESH` failure without replacing the receiptPublish
primary failure.

The structured result now includes a top-level boolean `complete`. Every
failure path returns `success=false` and `complete=false`; only the production
mock path after receipt validation and cross-artifact correlation returns
`success=true` and `complete=true`.

Repository-external ProvisioningSelfTest and wrapper SelfTest passed 46 checks
under PowerShell 7 and Windows PowerShell 5.1. The focused direct-import tests,
targeted ESLint, repository typecheck, and diff checks are recorded in
`docs/audits/STAGE_2_CNE_T_PROVISION_FIX4_ENUMERATION_FAIL_CLOSED.md`.
No real provisioning, fixed-root access, authorization creation, cleanup,
probe, sentinel, diagnostic result, retained Evidence access, Observer,
P2 Execute, FinalizeEvidence, or Publish occurred.

Next Gate: B7-only final confirmation review. Reprovisioning and the Stage-T
probe remain separately gated and unauthorized.

## 24. Stage 2-CNE-T-REPROVISION — blocked authorization contract

```text
Result: BLOCKED_BEFORE_REPROVISIONING
Decision: BLOCKED_REPROVISIONING_AUTHORIZATION_CONTRACT
Production Invocation Count: 0
Reprovisioning Authorization Artifact: NOT CREATED
Reprovisioning Authorization Consumed: NO
Execution Marker: ABSENT
Authorization Root: ABSENT
Result Root: ABSENT
Approval Artifact: ABSENT
Provisioning Receipt: ABSENT
Stage-T Authorization: PRESERVED_UNCONSUMED
Stage-T Probe: NOT EXECUTED
Real Environment Writes: NONE
Next Gate: READ_ONLY_PARTIAL_STATE_AUDIT
```

The separately granted one-shot execution Stage froze HEAD
`1fa8a57a2fdd2350739356b61cb84992c91d56b1` and the existing dirty working
tree, then completed the required offline provisioning checks and a read-only
fixed-target preflight. PowerShell 7 and Windows PowerShell 5.1 parse,
ProvisioningSelfTest 46/46, wrapper SelfTest 46/46, focused production-path
tests 14/14, targeted provisioning ESLint, repository typecheck, and
`git diff --check` passed. The cleanup receipt matched SHA-256
`7f3883ea3ed4568bf0c19b2be2f1e3eb26e5feb679067da0fef160cc12b89b5e`
and its strict recorded completion contract. All nine fixed provisioning
targets and known temporary artifacts were absent; the fixed parent/run volume,
owner, ACL, attributes, no-reparse ancestry, and sibling inventory passed.

Production invocation stopped before authorization creation. The current
production source fixes the authorization Stage to
`Stage 2-CNE-T-PROVISION-FIX2` and the identity to
`PALGUARD-STAGE-2-CNE-T-PROVISION-FIX2-ONE-SHOT`. Its exact authorization
schema also has no `sourceManifestHash` or authorization timestamp field. It
therefore cannot represent the newly required `Stage 2-CNE-T-REPROVISION`
authorization identity without a prohibited source/schema change, runtime
override, or invented artifact path. No authorization artifact, source
manifest telemetry artifact, execution marker, root, approval, receipt,
failure telemetry, sentinel, or diagnostic result was created. No retry,
cleanup, rollback, Observer, P2 Execute, FinalizeEvidence, Publish, or retained
Evidence access occurred.

The complete result is recorded in
`docs/audits/STAGE_2_CNE_T_REPROVISION_RESULT.md`. The next action is the
specified read-only audit gate; reprovisioning retry and the Stage-T probe are
not authorized by this result.

## 25. Stage 2-CNE-T-REPROVISION-CONTRACT1 — authorization contract closure

```text
Result: CONTRACT_COMPLETE
Decision: GO_REPROVISIONING_AUTHORIZATION_CONTRACT_FIX
Contract Source of Truth: docs/contracts/STAGE_2_CNE_T_REPROVISION_AUTHORIZATION_CONTRACT.md
Stage Identity: Stage 2-CNE-T-REPROVISION
Operation Identity: FIXED_ROOT_ONE_SHOT_REPROVISIONING
Authorization Kind: STAGE_2_CNE_T_REPROVISION_ONE_SHOT_V1
Reprovisioning Authorization: UNCONSUMED_BUT_NOT_REUSABLE
Stage-T Authorization: PRESERVED_UNCONSUMED
Production Invocation Count: 0
Execution Marker: ABSENT
Real Environment Writes: NONE
Next Gate: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX1
```

The canonical contract fixes the authorization instance ID, six-file source
manifest and byte-level canonicalization, exact UTC authorization window,
authorization file and canonical hashes, one-shot consumption point,
execution-marker binding, approval/receipt provenance chain, fixed production
context, and production/mock separation. The prior read-only NO-GO audit
remains historical evidence; this Stage closes its missing-contract blocker
without changing PowerShell, tests, schemas, or production entry behavior.

No new runtime authorization was issued. The earlier reprovisioning execution
authorization was not consumed but is not reusable; implementation changes will
require a newly calculated source manifest and a fresh authorization after
independent review. The Stage-T authorization remains separately preserved and
unconsumed. No authorization artifact, execution marker, root, approval,
receipt, cleanup, retry, probe, Observer, P2 Execute, FinalizeEvidence,
Destination Publish, or retained Evidence access occurred.

## 26. Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX1 — offline implementation

```text
Result: COMPLETE_OFFLINE
Decision: GO_INDEPENDENT_REPROVISIONING_AUTH_CONTRACT_REVIEW
Stage: Stage 2-CNE-T-REPROVISION
Operation: FIXED_ROOT_ONE_SHOT_REPROVISIONING
Authorization Kind: STAGE_2_CNE_T_REPROVISION_ONE_SHOT_V1
ProvisioningSelfTest: PASS — 116/116 on PowerShell 7 and Windows PowerShell 5.1
Production Invocation Count: 0
Real Environment Writes: NONE
Reprovisioning Authorization: UNCONSUMED_BUT_NOT_REUSABLE
Stage-T Authorization: PRESERVED_UNCONSUMED
Next Gate: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-REVIEW1
```

The canonical reprovisioning authorization contract is implemented offline in
the fixed provisioning entry, shared core, and repository-external focused
tests. The production entry is zero-argument and no longer contains a script-
global test context path. Production resolves its fixed context, repository
source root, and UTC validation time internally; only the shared mock core
accepts an explicit repository-external source root and validation clock.

The implementation validates the exact authorization schema, lowercase UUID-v4
instance ID, expected caller SID, false one-shot scope flags, exact UTC window,
six-file source manifest, raw artifact hash, canonical hash, and fixed path
identities. It recalculates the current source manifest immediately before the
single marker attempt, consumes authorization immediately before `CreateNew`,
and returns `BLOCKED_PARTIAL_REPROVISIONING_NO_DURABLE_MARKER` when that one
attempt fails without a durable marker.

Execution-marker readback and the authorization -> marker -> approval ->
receipt chain strictly correlate file and canonical hashes, authorization
timestamps, manifest identity, root identities, volume, security, inventory,
approval hash, and receipt self-hash. Focused regressions cover every source
file mutation, timestamp and ID boundaries, strict missing/extra/duplicate
fields, marker consumption/failure, and provenance mismatches. PowerShell 7 and
Windows PowerShell 5.1 parse, direct and wrapper SelfTests, focused Node tests,
targeted ESLint, repository typecheck, and diff checks pass.

The implementation record is
`docs/audits/STAGE_2_CNE_T_REPROVISION_AUTH_CONTRACT_FIX1.md`. No runtime
authorization was issued or consumed, and no fixed production path, Stage-T
artifact, retained Evidence, Palworld, Steam, mod, save, or user-data path was
accessed or modified.

## 27. Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX2 — blocker closure

```text
Result: COMPLETE_OFFLINE
Decision: GO_RERUN_INDEPENDENT_REPROVISIONING_AUTH_CONTRACT_REVIEW
Stage: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX2
Strict Integer Validation: PASS — JSON-converted CLR type checked before comparison
Fixed Target Leaf Validation: PASS — parent enumeration and no-follow inspection
Dangling Reparse Validation: PASS — existing and dangling symlink/junction fixtures rejected
Evidence Root Validation: PASS — reparse fixture rejected before target enumeration
Phase Order: PASS — authorization < fixed context < target < manifest < marker
ProvisioningSelfTest: PASS — 142/142 under PowerShell 7 and Windows PowerShell 5.1
Wrapper SelfTest: PASS — 142/142 under PowerShell 7 and Windows PowerShell 5.1
Focused Node Containment: PASS — 12/12
Direct-Import Focused Containment: PASS — 12/12
Targeted ESLint: PASS — 0 errors, 0 warnings
Repository Typecheck: PASS
Production Invocation Count: 0
Fixed Production Root Accessed: NO
Execution Marker: ABSENT
Authorization / Result Roots: ABSENT
Approval / Receipt: ABSENT
Retained Evidence Access: NONE
Real Environment Writes: NONE
Reprovisioning Authorization: UNCONSUMED_BUT_NOT_REUSABLE
Stage-T Authorization: PRESERVED_UNCONSUMED
Next Gate: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-REVIEW2
```

FIX2 closes REVIEW1’s strict-integer, dangling-reparse absence, and phase-order
findings in the function-only provisioning core. The integer helper rejects
string, floating, exponent, boolean, null, array, and object values for both
`sourceManifestEntryCount` and `maximumExecutions`. Target absence now uses
canonical fixed-parent enumeration and the existing handle-bound no-follow
identity/reparse helper; enumeration and inspection failures remain
fail-closed. Authorization validation runs before fixed-context and target
enumeration, and manifest recalculation remains immediately before marker
attempt.

All validation used repository-external temporary mocks. No fresh runtime
authorization was issued, no production mode was invoked, no fixed-root
artifact was created, and no cleanup, retry, probe, Observer, P2 Execute,
FinalizeEvidence, Publish, or retained Evidence access occurred. The complete
record is `docs/audits/STAGE_2_CNE_T_REPROVISION_AUTH_CONTRACT_FIX2.md`.

## 28. Stage 2-CNE-T-REPROVISION-AUTHORIZATION-ISSUE1 — fresh issuance

```text
Result: COMPLETE
Decision: GO_ONE_SHOT_REPROVISIONING
Authorization Artifact: PRESENT_AND_VALID
Authorization ID: stage2-cne-t-reprovision:8a385c02-06e8-426d-815d-f07e4231f953
Authorized At UTC: 2026-08-09T17:40:47.3595088Z
Expires At UTC: 2026-08-10T17:40:47.3595088Z
Authorization Window: VALID — 24 hours
Maximum Invocations: 1
Source Manifest Entries: 6/6 current and matched
Source Manifest Canonical SHA-256: 8cb15d8ad22327ba4b18353ed3f081018ff7d88c5b146995799b4d91d0f7ab3b
Authorization File SHA-256: 96a49a6da0c20cbbae3bcaf9c7ce9c5871d6eddf92d4a0f162e4e5334d61241e
Authorization Canonical SHA-256: c70275b16c0a5f4c05df9fc247a0da77ac1e2e9cd93b34e2ba81abac323b8d16
Authorization Publish Attempts: 1
Readback Validation: PASS
Authorization Consumed: NO
Production Invocation Count: 0
Execution Marker: ABSENT
Authorization / Result Roots: ABSENT
Approval / Provisioning Receipt: ABSENT
Cleanup / Retry / Probe: NOT EXECUTED
Observer / P2 Execute / FinalizeEvidence / Publish Invocations: 0
Retained Evidence Accessed: NO
Real Environment Writes: FIXED LAB AUTHORIZATION ARTIFACT ONLY
Reprovisioning Authorization: ISSUED_FRESH_UNCONSUMED
Stage-T Authorization: PRESERVED_UNCONSUMED
Next Gate: Stage 2-CNE-T-REPROVISION
```

The fixed artifact at
`C:\PalGuard-Lab\stage2-cne-t-provisioning-authorization.json` was published
once with `CreateNew`, flushed, closed, and read back through the strict
repository authorization validator. Exact file bytes, ordered canonical
object, caller SID, fixed paths, authorization and file identities, timestamps,
all prohibition flags, and both authorization hashes validated. The complete
six-file source manifest matched the Stage-start, immediate pre-publish, file
readback, and post-publish calculations.

The production entry was not invoked, so the authorization remains fresh and
unconsumed. No marker, production root, approval, receipt, cleanup, retry,
Stage-T probe, Observer, P2 Execute, FinalizeEvidence, Destination Publish, or
retained Evidence access occurred. The complete issuance record is
`docs/audits/STAGE_2_CNE_T_REPROVISION_AUTHORIZATION_ISSUE1.md`.

## 29. Stage 2-CNE-T — one-shot diagnostic probe preflight result

```text
Result: BLOCKED_BEFORE_PROBE
Decision: BLOCKED_STAGE_T_APPROVAL_CONTRACT_MISMATCH
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Reprovisioning State: COMPLETE_AND_STRICTLY_VALID_FOR_REPROVISIONING_CONTRACT
Stage-T Production Preflight: BLOCKED_APPROVAL_EXACT_PROPERTY_GATE
Primary Failure: P2 diagnostic approval artifact has missing or unknown properties.
Probe Production Entry: NOT INVOKED
Probe Production Invocation Count: 0
Stage-T Authorization Consumed: NO
Sentinel: ABSENT
Diagnostic Result: ABSENT
Retained Evidence Modified: NONE
Retry: NO
Cleanup: NO
Observer / P2 Execute / FinalizeEvidence / Publish Invocations: 0 / 0 / 0 / 0
Next Gate: SEPARATELY_AUTHORIZED_STAGE_T_APPROVAL_COMPATIBILITY_REVIEW
```

The reprovisioning authorization, current six-file source manifest, execution
marker, fixed roots, approval artifact, and receipt all passed the existing
reprovisioning validators read-only. The resulting approval is nevertheless
incompatible with the Stage-T diagnostic validator: it has the reprovisioning
Stage and operation plus ten provenance fields that the exact Stage-T approval
shape rejects. The Stage-T validator failed before sentinel reservation,
temporary creation, or result publication. The production entry was therefore
not invoked and the one-shot Stage-T authorization remains unconsumed.

PowerShell 7 and Windows PowerShell 5.1 parse passed for all six manifest
files, Stage-T `DiagnosticSelfTest` passed 66/66, focused Node containment
passed 5/5, and `git diff --check` passed. The retained Evidence inventory hash
was `22e4780040f6e1bc93f0b73a7895c6c6f5350a8ff973af6ed1eff88a0d368dcc`
before and after preflight. The full result is recorded in
`docs/audits/STAGE_2_CNE_T_ONE_SHOT_DIAGNOSTIC_PROBE_RESULT.md`.

## 30. Stage 2-CNE-T-APPROVAL-COMPATIBILITY-FIX1 — Route B offline result

```text
Result: COMPLETE_OFFLINE
Decision: GO_INDEPENDENT_STAGE_T_APPROVAL_COMPATIBILITY_REVIEW
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Reprovisioning Approval: EXISTING_LEAF_PRESERVED — 38 fields
Stage-T Diagnostic Approval: DEDICATED_LEAF — 28 fields
Reprovisioning Receipt: EXISTING_LEAF_PRESERVED — 30 fields
Stage-T Diagnostic Receipt: DEDICATED_LEAF — 20 fields
Approval Path Separation: YES
Receipt Path Separation: YES
Result Path Separation: YES
Current Source Manifest SHA-256: 8c54a344d926a5797c7f796994a2e91145a19d43e532a8723b9810cc09beefb7
PowerShell 7 / Windows PowerShell 5.1 Parse: PASS
DiagnosticSelfTest: PASS — 67/67 under PowerShell 7 and Windows PowerShell 5.1
ProvisioningSelfTest: PASS — 142/142 under PowerShell 7 and Windows PowerShell 5.1
Wrapper SelfTest: PASS — 142/142 under PowerShell 7 and Windows PowerShell 5.1
Focused Node Containment: PASS — 20/20
Targeted ESLint / Repository Typecheck: PASS
Production Invocation Count: 0
Fixed Root Writes: NONE
Probe / Sentinel / Diagnostic Result: NOT EXECUTED / ABSENT / ABSENT
Cleanup / Retry / Observer / P2 Execute / FinalizeEvidence / Publish: 0
Real Environment Writes: NONE
Next Gate: Stage 2-CNE-T-APPROVAL-COMPATIBILITY-REVIEW2
```

FIX1 applies Route B to the approval compatibility blocker. The old
reprovisioning approval and receipt remain at their existing fixed leaves and
continue to use their exact 38/30-field contracts. Stage-T diagnostic now has
its own approval, receipt, sentinel, and result leaves under the same fixed
roots. Preflight validates the reprovisioning prerequisite first, then the
dedicated Stage-T approval and receipt, root inventories, and one-shot
absence gates. A repository-external collision fixture confirms the old
reprovisioning pair cannot satisfy Stage-T planning.

No fixed-root write, runtime issuance, reprovisioning execution, probe,
cleanup, retained Evidence access, or authorization consumption occurred.
The supplied stage-state input reports reprovisioning authorization as
`CONSUMED_AND_NOT_REUSABLE` and Stage-T authorization as
`UNCONSUMED_BUT_NOT_REUSABLE_AFTER_SOURCE_CHANGE`; this offline fix did not
change or re-verify those runtime states. The complete record is
`docs/audits/STAGE_2_CNE_T_APPROVAL_COMPATIBILITY_FIX1.md`.

## 31. Stage 2-CNE-T-AUTHORIZATION-APPROVAL-ISSUE1 — blocked before issuance

```text
Result: BLOCKED_BEFORE_STAGE_T_AUTHORIZATION_ISSUANCE
Decision: BLOCKED_BEFORE_STAGE_T_AUTHORIZATION_ISSUANCE
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Source Manifest Pre-Issuance: 8b78398c0801248cbd70e628f6e9511fe24ce89859baa14cb9a02ab5426b03b1
Source Manifest Post-Decision: 8b78398c0801248cbd70e628f6e9511fe24ce89859baa14cb9a02ab5426b03b1
Manifest Stable: YES
Old Stage-T Authorization: UNCONSUMED_BUT_NOT_REUSABLE_AFTER_SOURCE_CHANGE
Fresh Stage-T Authorization: NOT_ISSUED
Fresh Stage-T Approval: NOT_ISSUED
Authorization Publish Attempts: 0
Approval Publish Attempts: 0
Reprovisioning: COMPLETE_AND_STRICTLY_VALID
Reprovisioning Artifacts Modified: NONE
Sentinel: ABSENT
Diagnostic Result: ABSENT
Probe Production Invocation Count: 0
Fixed Root Writes: NONE
Retained Evidence Accessed / Modified: NO / NONE
Observer / P2 Execute / FinalizeEvidence / Publish Invocations: 0 / 0 / 0 / 0
Next Gate: SEPARATELY_APPROVED_STAGE_T_AUTHORIZATION_ARTIFACT_CONTRACT_FIX
```

The live source has a dedicated Stage-T approval/receipt/sentinel/result route,
but no distinct production fixed leaf, exact schema, canonical hash builder,
strict validator, source/SID binding, timestamp contract, or approval
correlation for a fresh Stage-T authorization artifact. The existing
reprovisioning authorization contract is separately owned, consumed, and
non-reusable. Because the authorized Stage prohibited guessing the missing
authorization contract or path, issuance stopped with runtime write zero and
the dependent dedicated approval was not attempted.

The six-file manifest matched the approved hash, both PowerShell parsers passed
6/6, `DiagnosticSelfTest` passed 67/67, focused containment passed 8/8, and the
reprovisioning authorization/marker/approval/receipt/root chain passed strict
read-only validation. The dedicated approval, sentinel, diagnostic result,
temporary artifacts, and failure telemetry were absent. The complete result is
recorded in
`docs/audits/STAGE_2_CNE_T_AUTHORIZATION_APPROVAL_ISSUE1.md`.

## 32. Stage 2-CNE-T-AUTHORIZATION-ARTIFACT-CONTRACT-FIX2 — offline result

```text
Result: COMPLETE_OFFLINE
Decision: GO_INDEPENDENT_STAGE_T_AUTHORIZATION_ARTIFACT_CONTRACT_REVIEW2
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Scope: THREE_FIX2_BLOCKERS_ONLY
Durable Stage-T Consumption: FIXED_AND_FAIL_CLOSED
Fresh Authorization-to-Approval Binding: FIXED_AND_VALIDATED
Strict Nested Root Identity: FIXED_AND_VALIDATED
Stage-T Authorization Artifact: 26 FIELDS / FRESH_NOT_ISSUED
Stage-T Diagnostic Approval: 30 FIELDS / FRESH_NOT_ISSUED
Reprovisioning Approval: 38 FIELDS / UNCHANGED
Reprovisioning Receipt: 30 FIELDS / UNCHANGED
Source Manifest Version: PALGUARD_STAGE_2_CNE_T_SOURCE_MANIFEST_V1
Source Manifest SHA-256: 0a8228abce4f3b1e056ad62a4c2744e6f43f3049b83364a153ced21f54acd62f
PowerShell 7 Parse: PASS
Windows PowerShell 5.1 Parse: PASS
PowerShell 7 DiagnosticSelfTest: PASS / 67 MAIN / 53 AUTHORIZATION
PowerShell 7 ProvisioningSelfTest: PASS / 142
PowerShell 7 Wrapper SelfTest: PASS / 142
Focused FIX1/FIX2/Route-B Node Containment: PASS / 13
Full Containment Direct-Import Regression: PASS / 47
Targeted ESLint: PASS / 0 ERRORS / 0 WARNINGS
Repository TypeScript Typecheck: PASS
git diff --check: PASS
Production Invocation Count: 0
Fixed Root Writes: NONE
Authorization Issued: NO
Approval Issued: NO
Probe / Sentinel / Diagnostic Result: NOT EXECUTED / ABSENT / ABSENT
Real Environment Writes: NONE
Next Gate: Stage 2-CNE-T-AUTHORIZATION-ARTIFACT-CONTRACT-REVIEW2
```

FIX2 closes only the three authorized blockers. A durable, fixed-leaf
consumption marker is created with exclusive creation, flush/readback, and an
uncertain-state fail-closed boundary before the sentinel attempt; restart
replay is rejected and later sentinel/probe failure cannot reset consumption.
The dedicated 30-field Stage-T approval now binds the fresh authorization ID
and authorization artifact hash. Nested authorization and result root
identities require the exact two-field ordered object, exact string primitive
types, non-zero format-valid values, and independent equality to the inspected
fixed roots. The existing reprovisioning 38-field approval and 30-field
receipt remain separate and unchanged.

All runtime checks used repository-external mock fixtures or static inspection.
No `C:\PalGuard-Lab` path was accessed, no authorization or approval was
issued, no probe/sentinel/result was executed or created, and no retained
Evidence or user data was accessed or modified. No Git stage, commit, push, PR,
merge, reset, or checkout operation was performed. The complete audit is
recorded in
`docs/audits/STAGE_2_CNE_T_AUTHORIZATION_ARTIFACT_CONTRACT_FIX2.md`.

## 33. Stage 2-CNE-T-CONSUMPTION-MARKER-SCHEMA-RECONCILE1 — result

```text
Mode: FIX
Stage: Stage 2-CNE-T-CONSUMPTION-MARKER-SCHEMA-RECONCILE1
Result: COMPLETE_OFFLINE
Decision: GO_INDEPENDENT_CONSUMPTION_MARKER_SCHEMA_REVIEW
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Root Cause: documentation-only count mismatch; no missing property
Differing Property: NONE
Route Selected: 15_FIELD_CANONICAL
Consumption Marker Total Property Count: 15
Consumption Marker Canonical Payload Count: 14
Consumption Marker Self-Hash Property: artifactSha256 / NON-CIRCULAR
Contract / Audit / Builder / Validator / Canonicalizer / Tests: MATCH
Durable Consumption Regression: PRESERVED
Authorization / Approval Regression: PRESERVED
Nested Root Identity Regression: PRESERVED
Reprovisioning Regression: PRESERVED
Source Manifest Pass 1: 0a8228abce4f3b1e056ad62a4c2744e6f43f3049b83364a153ced21f54acd62f
Source Manifest Pass 2: 0a8228abce4f3b1e056ad62a4c2744e6f43f3049b83364a153ced21f54acd62f
Manifest Stable: YES
BLOCKER: 0
REQUIRED_NON_BLOCKING: existing out-of-scope baseline lint findings only
ADVISORY: node --test worker-spawn limitation if still present in this environment
Next Gate: Stage 2-CNE-T-CONSUMPTION-MARKER-SCHEMA-REVIEW1
```

The exact ordered marker properties are:

```text
schemaVersion
stage
operation
authorizationKind
authorizationId
runId
sourceManifestCanonicalSha256
authorizationArtifactSha256
expectedCallerSid
approvalPath
sentinelPath
resultPath
maximumExecutions
consumedAtUtc
artifactSha256
```

The first 14 properties are the deterministic canonical payload; the final
property is excluded from its own SHA-256 input. The 15 fields bind fresh
authorization identity, source manifest, caller SID, fixed paths, one-shot
semantics, consumption time, durable replay detection, and marker integrity.
No authorization, approval, marker, sentinel, probe, diagnostic result, or
retained-Evidence access was performed. No `C:\PalGuard-Lab` path was accessed;
fixed-root writes and real-environment writes remain `NONE`.

## 34. Stage 2-CNE-T-AUTHORIZATION-APPROVAL-ISSUE2 — blocked at Project Permission Gate

```text
Result: BLOCKED_PROJECT_PERMISSION_GATE
Decision: BLOCKED_PROJECT_PERMISSION_GATE
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Execution Topology: SINGLE_AGENT
Host Runtime Gate: REUSE_RECENT_VALID_GATE / WINDOWS_NATIVE_RUNTIME_READY
Host Runtime Changes Detected: NO_INVALIDATING_EVIDENCE
Project Permission Gate: BLOCKED
Permission Profile: MANAGED / WORKSPACE_AND_TEMP_WRITE_ONLY
C:\PalGuard-Lab Write Authority: ABSENT
C:\PalGuard-Lab Access: NONE
Authorization Publish Attempts: 0
Approval Publish Attempts: 0
Fixed Root Writes: NONE
Fresh Stage-T Authorization: NOT_ISSUED
Fresh Stage-T Approval: NOT_ISSUED
Consumption Marker / Sentinel / Diagnostic Result: NOT_CREATED / NOT_CREATED / NOT_CREATED
Probe Production Invocation Count: 0
Observer / P2 Execute / FinalizeEvidence / Destination Publish: 0 / 0 / 0 / 0
Git: NO_STAGE / NO_COMMIT / NO_PUSH / NO_PR
Next Gate: RESTART_STAGE_2_CNE_T_AUTHORIZATION_APPROVAL_ISSUE2_WITH_EXACT_LEAF_WRITE_PROFILE
```

The Windows-native Host Runtime Gate was reused after confirming the current
PowerShell host, OS user, physical Codex CLI (`0.147.0`), Codex App package,
managed sandbox, and repository working directory with no invalidating
evidence. The active managed permission profile permits writes only to the
repository workspace and approved temporary roots; it does not grant the
required exact `C:\PalGuard-Lab` artifact leaves. Switching to an unsandboxed
escalation would materially broaden write authority and is prohibited by this
Stage's Project Permission Gate. Execution therefore stopped before any
`C:\PalGuard-Lab` access, Stage-T preflight, manifest calculation, retained
evidence access, or artifact publication. The complete record is
`docs/audits/STAGE_2_CNE_T_AUTHORIZATION_APPROVAL_ISSUE2.md`.

## 35. Stage 2-NR-B1 — read-only native helper contract and offline prototype

```text
Result: PASS
Decision: GO_ROUTE_B_HELPER_SYNTHETIC_VALIDATION
Mode: IMPLEMENT_AND_VALIDATE_OFFLINE
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Process: ONE_HELPER / ONE_REQUEST / ONE_RESPONSE / EXIT
Protocol Version: 1
Operation: observe-directory
Request / Response / Entry / Enumeration-Call Limits: 65536 / 1048576 / 128 / 128
Request Schema / Response Schema: DRAFT_2020_12 / STRICT_ADDITIONAL_PROPERTIES_FALSE
Root Bootstrap: FIXED_REPOSITORY_FIXTURE_PARENT_PLUS_SINGLE_VALIDATED_COMPONENT / LAB_ONLY
Root and Ancestor Reparse Handling: FAIL_CLOSED_NO_FOLLOW
Enumeration: HANDLE_BOUND / DIRECT_CHILD_ONLY / NO_RECURSION
Child Reopen: PARENT_RELATIVE / NO_PATH_FALLBACK / READ_ONLY
Child-before-parent Close: PASS
External Response Trust Boundary: RAW_BYTES / FATAL_UTF8 / STRICT_SHAPE_AND_CORRELATION
Focused Tests: PASS 8/8 / 0 SKIPPED
B1 Release x64 Build: PASS / 0 WARNINGS / 0 ERRORS
Existing P0 Release x64 Build: PASS / 0 WARNINGS / 0 ERRORS
Static Containment Regression: PASS 8/8
Independent Review: PASS
Target Writes / Deletes / Moves / Renames: 0 / 0 / 0 / 0
Palworld / Steam / C:\PalGuard-Lab / Retained Evidence Access: 0 / 0 / 0 / 0
Electron / Preload / Renderer / Production Integration: NONE
Static Containment: ACTIVE
Next Gate: SEPARATELY_APPROVED_ROUTE_B_INTEGRATION_AUTHORITY_STAGE
```

The B1 helper is an offline synthetic prototype only. It derives its fixed
test fixture parent from the expected repository build layout, validates every
ancestor as an ordinary non-reparse directory, accepts only one bounded child
component out of band, and opens that child parent-relative with the existing
read-only P2 primitives. The protocol does not accept a target path. Production
helper location, integrity, launch/root authority, packaging, signing, process
containment, timeout, and Electron Main integration remain unverified and are
not authorized. The complete B1 record is
`docs/audits/STAGE_2_NR_B1_READ_ONLY_NATIVE_HELPER_CONTRACT_AND_OFFLINE_PROTOTYPE.md`.
