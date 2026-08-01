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
P1 SelfTest Gate Regression: FIXED
P1 Runtime Evidence: UNCHANGED
P1 Retained Evidence Modified: NONE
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
P0 Retained Evidence: UNCHANGED
P0 Retained Evidence Runs: 2
P0 Metadata Inventory SHA-256 Before/After Corrective Run: d60f763672ed96fb1b5169756ecbb290e2923f5e31d7ca6e3b7b990b2d77a9dd
P1 Final Run ID: 0f7d752697524177841cfbb8b009ae95
P1 Primary Retained Run ID: b865581382564fddbb36b5996e3d9cda
Static Containment: ACTIVE
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Next Candidate: P2_RUNTIME_FAILURE_DIAGNOSIS_REQUIRES_SEPARATE_AUTHORIZATION
```

The P1 gate regression was isolated to Windows PowerShell 5.1 native argument
marshalling: JSON passed as a Python argv value lost its double quotes and caused
`JSONDecodeError` during in-memory finalization-plan validation. The controller now
writes the object to a repository-external temporary JSON file and reuses the
existing strict Draft 2020-12 path; the temporary file is removed in `finally`.
P1 retained Evidence and P0/P1 inventories remain unchanged.

The one authorized final P2 Execute created and started the observer, but the
observer exited 8 and the controller returned a failed attestation. The run is
retained diagnostically, with cleanup and leftover inspection complete; no retry
or Evidence finalization was performed.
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

Stop at Stage 2-CNE-K:

```text
Stage 2-CNE-K: BLOCKED_RUNTIME_ATTESTATION
P2 Final Execute Authorization: GRANTED_AND_CONSUMED
Further P2 Runtime Authorization: NOT GRANTED
P2 Observer Executions in this closure: 0
P2 Retained Evidence Runs: 2
P2 Host State: KNOWN_RETAINED_EVIDENCE
Unexpected Leftovers: NONE
Static Containment: ACTIVE
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
```

The final authorized P2 Execute was consumed once. Do not retry P2, run P0/P1
Execute, finalize the failed P2 Evidence, select a Native Route, begin P3,
integrate Electron, or access a real Palworld/Steam environment without a
separately approved Stage.
## 7. Stage 2-CNE-K — P2 Handle-Bound Enumeration End-to-End (current task)

```text
Stage: Stage 2-CNE-K — P2 HANDLE-BOUND ENUMERATION END-TO-END
Status: BLOCKED_RUNTIME_ATTESTATION
Offline Analysis: COMPLETE
Implementation: COMPLETE
P1 SelfTest Gate Regression: FIXED
P1 Runtime Evidence: UNCHANGED
P1 Retained Evidence Modified: NONE
Transcript Regression: PASS
P2 Controller Pre-Launch Fix: COMPLETE
P2 Enumeration End-Semantics Fix: COMPLETE
P2 Candidate-Reopen Offline Analysis: COMPLETE
P2 Candidate-Reopen Contract Fix: COMPLETE
P2 Candidate-Reopen Contract SelfTest: PASS
P2 Candidate-Reopen Schema: explicit success/failure oneOf; raw error required on failure
P2 Raw Candidate Records: 150
P2 Protocol Entries: 150
P2 Restart Duplicates: 2
P2 Continuation Duplicates: 0
P2 Unique Candidate Entries: 148
P2 Manifest Expected Candidates: 184
P2 Reopen-Eligible Candidates: 148
P2 Reopen Attempts: 5
P2 Reopen Successes: 0
P2 Reopen Root Cause: FILE_ONLY_OPEN_FOR_DIRECTORY
P2 Explicit-End Remaining Case: LAB-ENUM-02 / ENUMERATION_TERMINAL_DEFECT
P2 Explicit-End Classification: call 0; information class 19; buffer 64; records 0; rawWin32Error 24; terminal not promoted
P2 Retained Evidence Inventory: PRE_POST_IDENTICAL; 9/9 artifacts; no retained Evidence writes
P2 Offline Observer Executions: 0
P2 Offline Release|x64 Build: PASS; 0 warnings; 0 errors
P2 Offline Observer SHA-256: 712799a9ea40ac88563bde2c1589bef772af29f3808a89eb9c773b8d8f84cac4
P2 Offline Preflight: PASS
P2 Offline InspectLeftovers: PASS; UNKNOWN_ENTRIES=0
P2 Offline Containment: PASS; direct-import 9/9; npm runner blocked by spawn EPERM

P2 Controller Execute Attempts (historical): 3
P2 Controller Execute Attempts (final): 1
P2 Controller Execute Attempts (total): 4
P2 Observer Executions (historical): 1
P2 Observer Executions (final): 1
P2 Observer Executions (total): 2
P2 Runtime Authorization: GRANTED_AND_CONSUMED
Further Runtime Authorization: NOT GRANTED

WIN-ENUM-01: FAILED / RUNTIME_ATTESTATION_INCOMPLETE
P2 Final Run ID: 10bb6243222a4851839c0ab87350e403
P2 Runtime Observer SHA-256: 90ae867e0edf7fbbdde9e4be247d3d06192b476e3e12cb015ae14e263533d3d1
P2 Final Build Observer SHA-256: 90ae867e0edf7fbbdde9e4be247d3d06192b476e3e12cb015ae14e263533d3d1
P2 Run Summary SHA-256: 866d16ec2121c63fc04915600f93dd3185e7a375f6f3d069144c223c5b34c9e3
Controller Exit: 1
Observer Process Created: true
Observer Process Started: true
Observer Exit: 8
Timed Out: false
Output Limit Exceeded: false

Cases: 7
Support States: LAB-NORMAL-03 FAILED; LAB-NORMAL-04 SUPPORTED; LAB-ENUM-01 FAILED; LAB-ENUM-02 UNVERIFIED; LAB-ENUM-03 FAILED; LAB-ENUM-04 FAILED; LAB-ENUM-REOPEN-01 FAILED
Enumeration Calls: 19
Terminal Raw Results: rawWin32Error 18 for 6 cases; rawWin32Error 24 for LAB-ENUM-02
Explicit Enumeration End: 6/7
Observed Candidate Names: 148
Candidate Reopens: 5 attempted / 0 succeeded
Missing / Unexpected / Duplicate: not aggregated because observer failed
Identity Mismatch: 0 observed
Unexpected Reparse: 0 observed
Path Fallback: 0 observed

Evidence Artifacts: 9/9 present
JSON / JSONL Parse: PASS
Draft 2020-12 Schema: BLOCKED — handle-identity.jsonl candidate-reopen rejected record failed schema validation
Artifact Hash / Byte Count / Recorded Handle Close: PASS
Controller Evidence Validation: NOT COMPLETED
Execution Success: false
All Cases Supported: false
Support State: FAILED

Fixture Cleanup: COMPLETE (controller cleanup)
Control Cleanup: COMPLETE
Unexpected Leftovers: NONE
P2 Host State: KNOWN_RETAINED_EVIDENCE
P2 Retained Evidence Runs: 2
Historical P2 Evidence: RETAINED_UNCHANGED

P0 Retained Evidence: UNCHANGED
P1 Retained Evidence: UNCHANGED
Static Containment: ACTIVE
Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
Next Candidate: P2_RUNTIME_FAILURE_DIAGNOSIS_REQUIRES_SEPARATE_AUTHORIZATION
```

The final P2 run created and started the observer, reached the launch hook, and
recorded all seven cases. Six cases reached explicit terminal observation with
raw Win32 result 18; `LAB-ENUM-02` returned raw Win32 result 24 and remained
`UNVERIFIED` without an explicit end. Five candidate reopen attempts were
recorded and all five failed closed as `LAB_ENTRY_DISAPPEARED`; no identity
mismatch, unexpected reparse, or path fallback was observed.

The controller retained 9/9 artifacts and confirmed cleanup/leftovers, but the
observer exit code 8 prevented controller Evidence validation and finalization.
Manual read-only checks confirmed artifact hashes, byte counts, and recorded
handle-close metadata. The retained `handle-identity.jsonl` contains a
`candidate-reopen` rejected record that fails the P2 schema, so this run is
runtime diagnostic evidence only and cannot be attested as successful.

Historical P2 run `e59b9541c4594c66a50a1b554bfc923d` remains unchanged. No
additional Execute, retry, observer launch, manual Evidence repair, or
FinalizeEvidence operation was performed.

Stage 2-CNE-K offline candidate-reopen contract closure completed read-only. The retained run was analyzed without modifying any Evidence artifact; the five rejected candidate records remain historical runtime evidence and are intentionally not finalized. No Observer execution, P2 Execute, native route, production integration, or real-environment write occurred in this closure.
