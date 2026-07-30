# PalGuard Current State

- Repository: `NaN-De-NaN/PalGuard`
- State type: Dynamic repository source of truth
- Last evidence confirmation: 2026-07-30 (Asia/Tokyo)
- Live Git verification required: Yes
- Update trigger: Stage, Gate, authorization, or containment change

> This file records the latest confirmed project decision. Live repository
> facts and newer explicit Stage authorization override historical entries.

## 1. Current Decision

```text
Stage: Stage 2-CNE-J — P1 REPARSE / LOCAL VOLUME END-TO-END
Stage 2-CNE-J: COMPLETE
Stage 2-CNE-J-FIX: COMPLETE
P1 Evidence Finalization Contract: COMPLETE
Final Runtime Evidence: unchanged
Additional Observer Executions: 0
Existing Retained Evidence Modified During FIX: NONE
Stage Status: COMPLETED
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
Next Candidate: P2_HANDLE_BOUND_ENUMERATION_END_TO_END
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
Status: BLOCKED_RUNTIME_ATTESTATION
Implementation: COMPLETE_FOR_REVIEW
Static Containment: ACTIVE
P2 Observer Executions: 0 (both authorized controller starts stopped before launch)
P2 Corrective Executions: 1 controller attempt consumed; no third Execute permitted
P2 Retained Evidence Runs: 0
P2 Unexpected Leftovers: NONE
P2 Native Route Decision: NONE
Production Integration Authorization: NOT GRANTED
```

The P2 implementation adds the fixed-boundary run manifest, strict P2 schema pair,
handle-bound `GetFileInformationByHandleEx` enumeration using the extended-directory
information classes, same-handle restart/continuation observations, parent-relative
candidate reopen checks, and transitional observer Evidence with controller-side
fixture cleanup/finalization. P0/P1 source contracts remain unchanged semantically.

Static validation completed:

- P2 PowerShell controller parsing, P2 SelfTest, P0/P1 regression SelfTests, and P1 finalization SelfTest: PASS.
- P2 JSON Schemas: Draft 2020-12 schema checks PASS.
- Final Release|x64 observer build with v145 / SDK 10.0.26100.0: 0 warnings, 0 errors.
- P2 Preflight and InspectLeftovers: PASS; fixed synthetic parent contains only its owner marker and empty control/runs containers.

The two authorized P2 controller starts stopped before observer launch: the first
exposed a controller run-path expression defect; the one corrective start exposed
missing initialization of the P1 no-follow native helper. Both partial layouts were
known empty synthetic directories and were removed leaf-first after exact boundary,
reparse, and emptiness checks. No P2 fixture files, P2 Evidence artifacts, Palworld
files, save data, Steam data, MOD data, or user data were touched.

P2 runtime Evidence is not attested in this task because no observer process reached
execution and the authorized primary-plus-one-corrective controller budget is
consumed. A future P2 runtime attestation requires a separately authorized execution
budget; do not infer support or all-case success from this implementation-only result.