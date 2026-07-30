# PalGuard Current State

- Repository: `NaN-De-NaN/PalGuard`
- State type: Dynamic repository source of truth
- Last evidence confirmation: 2026-07-28 (Asia/Tokyo)
- Live Git verification required: Yes
- Update trigger: Stage, Gate, authorization, or containment change

> This file records the latest confirmed project decision. Before work begins,
> verify the live branch, `HEAD`, working tree, and latest approved documents.
> Live repository facts override stale branch or commit values in this file.

## 1. Current Decision

```text
Stage: Stage 2-CNE-F — P0 LAB CONTROLLER SOURCE IMPLEMENTATION
Stage 2-CNE-F: P0 LAB CONTROLLER SOURCE IMPLEMENTATION
Stage Status: COMPLETED
Stage 2-CNE-B: COMPLETE
Stage 2-CNE-C: COMPLETE
Stage 2-CNE-D: COMPLETE
Stage 2-CNE-E: COMPLETE
P0 Source/Build Implementation: COMPLETE
P0 Runtime Evidence: UNVERIFIED
Stage 2-CNE-D Decision: GO_P0_SOURCE_BUILD_IMPLEMENTATION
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
Next Gate: GO_P0_CONTROLLER_REVIEW
```

Last confirmed Stage reference:

```text
Branch: feature/stage2cne-f-p0-lab-controller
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
  only its read-only `SelfTest`, `Preflight`, and `InspectLeftovers` gates.
  Fixture creation, prototype runtime execution, and lab execution remain
  unauthorized.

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

## 4. Safety Record for Stage 2-CNE-D

```text
Save data touched: NO
Real Palworld environment read: NO
Real Palworld environment write: NO
Synthetic filesystem objects created: NO
Junction/symlink/mount/mapping created: NO
Native code or prototype implemented: NO
Dependency changed: NO
Build or Electron configuration changed: NO
Package, install, or signing executed: NO
IPC, preload, or Renderer changed: NO
Mutation added: NO
Lab executed: NO
Native route selected: NO
```

## 5. Next Gate

There is no automatic runtime or lab-execution step after Stage 2-CNE-F.

The sole next Gate candidate is:

```text
GO_P0_CONTROLLER_REVIEW
```

That Gate may review the bounded controller source and its read-only
`SelfTest`, `Preflight`, and `InspectLeftovers` behavior. It does not authorize
`Execute`, binary execution, primitive runtime calls, fixture creation, lab
execution, dependency addition, route selection, Electron integration,
production use, or Palworld/Steam access.

## 6. Stop Condition

Remain at:

```text
Native Route Decision: NONE
Implementation Authorization: NOT GRANTED
Prototype Implementation Authorization: GRANTED_P0_SOURCE_BUILD_ONLY
Prototype Runtime Execution Authorization: NOT GRANTED
Controller Source Authorization: GRANTED
Controller SelfTest/Preflight Authorization: GRANTED
Synthetic Fixture Creation Authorization: NOT GRANTED
Lab Execution Authorization: NOT GRANTED
Static Containment: ACTIVE
```

until the controller is reviewed and any later runtime Stage is explicitly
approved.

Do not invoke `Execute`, start runtime execution, create fixtures, execute the
lab, package, sign, observe a real environment, or add write functionality from
this file.
