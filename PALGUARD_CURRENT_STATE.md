# PalGuard Current State

- Repository: `NaN-De-NaN/PalGuard`
- State type: Dynamic repository source of truth
- Last evidence confirmation: 2026-07-30 (Asia/Tokyo)
- Live Git verification required: Yes
- Update trigger: Stage, Gate, authorization, or containment change

> This file records the latest confirmed project decision. Before work begins,
> verify the live branch, `HEAD`, working tree, and latest approved documents.
> Live repository facts override stale branch or commit values in this file.

## 1. Current Decision

```text
Stage: Stage 2-CNE-H — P0 RUNTIME RESULT CONTRACT FIX
Stage 2-CNE-H: COMPLETE
Stage 2-CNE-G: BLOCKED_AFTER_SINGLE_EXECUTION
Stage Status: COMPLETED
Stage 2-CNE-B: COMPLETE
Stage 2-CNE-C: COMPLETE
Stage 2-CNE-D: COMPLETE
Stage 2-CNE-E: COMPLETE
Stage 2-CNE-F: COMPLETE
P0 Source/Build Implementation: COMPLETE
P0 Runtime Result Contract Fix: COMPLETE
P0 Synthetic Runtime Execution: BLOCKED_AFTER_SINGLE_EXECUTION
Stage 2-CNE-G Runtime Authorization: GRANTED_ONCE_AND_CONSUMED
P0 Observer Executions: 1
Additional Observer Executions: 0
Execute Retry: NOT PERFORMED
P0 Runtime Evidence: RECORDED
Evidence Bundle Validation: PASS
Fixture Cleanup: COMPLETE
Control Cleanup: COMPLETE
Unexpected Leftovers: NONE
Retained Evidence Runs: 1
Host State: KNOWN_RETAINED_EVIDENCE
Stage 2-CNE-D Decision: GO_P0_SOURCE_BUILD_IMPLEMENTATION
BCrypt SHA-256 Evidence: HASH_RECORDED_PROVIDER_UNVERIFIED
Prototype Implementation Authorization: GRANTED_P0_SOURCE_BUILD_ONLY
Controller Source Authorization: GRANTED
Controller SelfTest/Preflight Authorization: GRANTED
Synthetic Fixture Creation Authorization: NOT GRANTED
Prototype Runtime Execution Authorization: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
Synthetic Fixture Creation: NOT GRANTED
Native Route Decision: NONE
Overall Decision: NO_GO_EVIDENCE_INSUFFICIENT
Static Containment: ACTIVE
Implementation Authorization: NOT GRANTED
Production Integration Authorization: NOT GRANTED
Next Gate: EXPLICIT_P0_RUNTIME_RETEST_AUTHORIZATION_REQUIRED
WIN-ROOT-01: SUPPORTED / HOST_STATE_UNKNOWN
WIN-OPEN-01: SUPPORTED / HOST_STATE_UNKNOWN
WIN-ID-01: SUPPORTED / HOST_STATE_UNKNOWN
Run ID: eef2e54c5e5e4dc5b368ef4396df2666
Observer SHA-256: b0700475907ba8aa8c15a88313e1f2ad422fe2bd8386453d1ae0db9665cfd486
Run Summary SHA-256: ec0de41c08d08dcd1fc70a5cc5b76af1e23deda96b20a9bbcc4bada93751d8a6
Runtime Date: 2026-07-30 (Asia/Tokyo)
Execute Exit Code: 1
Observer Exit Code: null (controller report)
Run Summary Support State: SUPPORTED
Run Summary Reason Code: HOST_STATE_UNKNOWN
```

Root Cause: The controller trusted the `Start-Process -PassThru -NoNewWindow`
process object's `ExitCode` without first forcing native handle capture. On the
Stage G host, that property remained `null` after Evidence generation completed.
Fix: Capture the process handle before waiting, preserve exit-code capture errors
and primary failures, and derive success and host state from all measured results.
Validation: SelfTest, mocked result-contract checks, read-only leftover inspection,
and containment tests pass without another observer execution.

Last confirmed Stage reference:

```text
Branch: runtime/stage2cne-g-p0-synthetic-execution
Primary Document: prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1
```

The branch reference above is a historical confirmation value, not a substitute
for checking the live repository.

Previous confirmed Stage history is retained below:

```text
Stage: Stage 2-CNE-B — Synthetic Windows Filesystem Lab Specification
Stage Status: COMPLETED
Planning Decision: GO_LAB_SPECIFICATION_ONLY
Stage Decision: GO_ISOLATED_PRIMITIVE_PROTOTYPE_PLANNING
Branch: audit/stage2cne-b-synthetic-windows-lab-spec
Stage Base: c26dfb8cea2b1a5a07191f1c1be36afdc1ec931f
Primary Document: docs/audits/SYNTHETIC_WINDOWS_FILESYSTEM_LAB_SPEC.md
```

## 2. Current Product Boundary

The runtime remains under Static Containment.

Currently authorized:

- P0 Synthetic Lab controller source implementation
- P0 runtime result contract fix and controller SelfTest
- Controller `SelfTest`, `Preflight`, and `InspectLeftovers` read-only execution
- Evidence planning
- Audit and review of the evidence-closure plan
- Read-only contract work
- Synthetic, non-Palworld test design where separately approved
- Documentation of unknowns, blockers, and future Gate requirements

Not authorized:

- Native addon or helper implementation beyond the completed P0 source/build slice
- Prototype runtime execution
- Synthetic fixture creation or lab execution
- Selection of Route A or Route B
- Dependency changes
- Electron build or packaging changes
- Code signing or certificate purchase
- Update or rollback implementation
- IPC, preload, or Renderer capability expansion
- Real filesystem scanner implementation
- Real Palworld environment access
- Any mutation, deployment, enablement, disablement, deletion, or movement

## 3. Confirmed Project Progress

### Completed or established

- Stage 0 repository and safety audit identified unsafe legacy mutation and IPC
  boundaries.
- Emergency Static Containment replaced dangerous runtime behavior with a
  read-only containment screen and regression boundary.
- Stage 1 reviewed the Palworld 1.0 official MOD specification and retained
  unresolved claims as unknown rather than guessing.
- Stage 2-A defined the read-only domain model and shared-contract architecture.
- Stage 2-B implemented pure read-only contracts and synthetic tests without
  filesystem, IPC, Renderer, or mutation capability.
- Stage 2-C concluded that Node-only validation was insufficient for the
  required Windows path-safety evidence.
- Stage 2-CN did not select a native route because evidence remained
  insufficient.
- Stage 2-CNE produced an evidence-closure plan only.
- Stage 2-CNE-A confirmed enough Microsoft official API contract to specify a
  synthetic Windows filesystem lab, while leaving every runtime-dependent
  Windows evidence item open or partial.
- Stage 2-CNE-B specified an isolated synthetic Windows filesystem lab,
  including privilege lanes, deterministic mutation checkpoints, cleanup,
  leftover detection, evidence artifacts, and fail-closed future Gates. It did
  not create fixtures or execute the lab.
- Stage 2-CNE-C planned a disposable, evidence-only Windows primitive
  prototype and limited its first slice to root/open/identity observation. It
  did not implement the prototype, create fixtures, execute a lab, select a
  native route, or authorize production integration.
- Stage 2-CNE-D fixed the P0 package, exact file and API allowlists, installed
  stable toolchain tuple, input/output/error contracts, build-only validation
  boundary, and rollback. It authorized only a later source/build Stage.
- Stage 2-CNE-E completed the allowlisted P0 source/build implementation and
  static build validation. P0 runtime evidence remains `UNVERIFIED`; no
  prototype binary or synthetic lab was executed.
- Stage 2-CNE-F adds the bounded P0 Synthetic Lab controller source and permits
  only its read-only SelfTest, Preflight, and InspectLeftovers gates.
- Stage 2-CNE-G performed one authorized fixed P0 synthetic runtime execution.
  The controller returned exit code 1 after producing a complete retained
  Evidence bundle; no retry or source/controller/schema change was made.
- Stage 2-CNE-H fixes the controller-only runtime result contract without a
  second Execute or observer launch. It preserves process exit results and
  failure reasons, requires every success condition, and reports the inspected
  post-cleanup host state.

### Current blocker

PalGuard does not yet have sufficient reproducible evidence to choose and
authorize a Windows-native observation route.

Blocking evidence areas include:

- Trusted drive or volume root-handle establishment
- Handle-bound enumeration and bounded error behavior
- Reparse tag, mount point, junction, symlink, and filesystem classification
- Exact Windows, Electron, architecture, and ABI support tuple
- Packaged Electron native loading or helper launch behavior
- Reproducible build and artifact inventory
- Authenticode signing, timestamp, verification, and key boundary
- Update, rollback, and last-known-good retention
- Crash, hang, process isolation, and recovery behavior
- Synthetic Windows filesystem lab results
- Final supported, unsupported, and unverified environment matrix

## 4. Safety Record for Stage 2-CNE-G

```text
Save data touched: NO
Real Palworld environment read: NO
Real Palworld environment write: NO
Synthetic filesystem objects created: YES — fixed P0 lab fixture only
Junction/symlink/mount/mapping created: NO
Native code or prototype implemented: NO
Dependency changed: NO
Build or Electron configuration changed: NO
Package, install, or signing executed: NO
IPC, preload, or Renderer changed: NO
Mutation added: NO
Lab executed: YES — fixed P0 synthetic lab only
Native route selected: NO
```

## 5. Next Gate

There is no automatic runtime or lab-execution step after Stage 2-CNE-H.

The next Gate requires explicit P0 runtime retest authorization:

```text
EXPLICIT_P0_RUNTIME_RETEST_AUTHORIZATION_REQUIRED
```

The Stage G Execute authorization was consumed by the single invocation. No
second Execute, observer launch, runtime retest, route selection, Electron
integration, production use, or Palworld/Steam access is authorized by this
record.

## 6. Stop Condition

Remain at:

```text
Stage 2-CNE-H: COMPLETE
Stage 2-CNE-G: BLOCKED_AFTER_SINGLE_EXECUTION
Stage 2-CNE-G Runtime Authorization: GRANTED_ONCE_AND_CONSUMED
P0 Observer Executions: 1
Additional Observer Executions: 0
Execute Retry: NOT PERFORMED
P0 Runtime Evidence: RECORDED
Host State: KNOWN_RETAINED_EVIDENCE
Retained Evidence Runs: 1
BCrypt SHA-256 Evidence: HASH_RECORDED_PROVIDER_UNVERIFIED
Native Route Decision: NONE
Implementation Authorization: NOT GRANTED
Prototype Implementation Authorization: GRANTED_P0_SOURCE_BUILD_ONLY
Prototype Runtime Execution Authorization: NOT GRANTED
Controller Source Authorization: GRANTED
Controller SelfTest/Preflight Authorization: GRANTED
Synthetic Fixture Creation Authorization: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
Static Containment: ACTIVE
Next Gate: EXPLICIT_P0_RUNTIME_RETEST_AUTHORIZATION_REQUIRED
```

until explicit P0 runtime retest authorization is granted.

Do not invoke `Execute`, start runtime execution, create fixtures, execute the
lab, package, sign, observe a real environment, or add write functionality from
this file.
