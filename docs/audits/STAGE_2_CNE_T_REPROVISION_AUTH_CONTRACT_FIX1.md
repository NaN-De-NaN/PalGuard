# Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX1 — Offline Implementation

Date: 2026-08-06 (Asia/Tokyo)
Mode: FIX
Stage: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX1

## Result

```text
Result: COMPLETE_OFFLINE
Decision: GO_INDEPENDENT_REPROVISIONING_AUTH_CONTRACT_REVIEW
BLOCKER: 0
Production Invocation Count: 0
Real Environment Writes: NONE
Reprovisioning Authorization: UNCONSUMED_BUT_NOT_REUSABLE
Stage-T Authorization: PRESERVED_UNCONSUMED
Next Gate: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-REVIEW1
```

The canonical contract in
`docs/contracts/STAGE_2_CNE_T_REPROVISION_AUTHORIZATION_CONTRACT.md` is now
implemented in the offline provisioning source and repository-external mock
gate. This Stage did not invoke `FixedRootProvisioning`, issue an authorization,
create a fixed execution marker, create fixed roots, publish approval or receipt
artifacts, run cleanup or retry, execute the Stage-T probe, or access retained
Evidence.

## Implemented contract

The reprovisioning path now uses these exact identities, separately from the
unchanged Stage-T diagnostic probe identity:

```text
stage: Stage 2-CNE-T-REPROVISION
operation: FIXED_ROOT_ONE_SHOT_REPROVISIONING
authorizationKind: STAGE_2_CNE_T_REPROVISION_ONE_SHOT_V1
```

Authorization validation is strict and fail-closed. It enforces exact property
sets and order, rejects duplicate JSON property names, validates the lowercase
UUID-v4 `authorizationId`, validates all false scope flags as booleans, requires
`maximumInvocations == 1`, correlates the fixed path identities and caller SID,
and rejects the legacy Stage, operation, authorization kind, and schema.

The source manifest covers exactly the six canonical PowerShell paths. The
implementation validates version, algorithm, cardinality, path set, ordinal
order, duplicate absence, lowercase file hashes, current file bytes, and the
canonical `<path><TAB><sha256><LF>` hash. Production resolves its repository
source root internally. Tests pass a repository-external fixture source root
directly to the shared core. The complete manifest is recalculated after all
other pre-write gates and immediately before the marker phase.

Authorization timestamps use exact invariant-culture parsing of
`yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'`. The validator enforces a positive window of
at most 24 hours, expiry at validation time, and the five-minute future bound.
Only the shared-core test path accepts an explicit validation clock; production
uses internal UTC time and rejects source-root or clock overrides.

Authorization canonical bytes are built from the contract-fixed property order,
independent of source-object insertion order. The raw authorization file hash
and canonical hash remain separate. Both are bound into the execution marker,
approval, and receipt.

Immediately before the single marker `CreateNew` attempt, the core enters
`MARKER_CREATE_ATTEMPT`, sets `authorizationConsumed=true`, increments the
attempt count once, and performs exactly one create call. A create failure with
no durable marker returns
`BLOCKED_PARTIAL_REPROVISIONING_NO_DURABLE_MARKER`, retains consumed state, and
does not retry, clean up, select an alternate path, or write telemetry.

Execution-marker readback validates the exact field set, types, identities,
timestamps, manifest binding, authorization file and canonical hashes,
one-shot ordinals, and false retry/cleanup/probe flags. Approval and receipt
builders and validators now retain the allowed ten reprovisioning provenance
fields. Final correlation rereads and recomputes authorization, marker, and
approval file/canonical hashes before `COMPLETE`, while preserving existing
root identity, volume, security, inventory, approval hash, and receipt self-hash
gates.

The production entry accepts no arguments, constructs only its fixed context,
and has no script-global, environment, caller-context, source-root, clock, or
mock override. Tests call the shared core directly through a test-only factory.
The removed `$script:P2ProvisioningSelfTestContext` path has no replacement in
the production entry or its call graph.

## Focused regression evidence

`ProvisioningSelfTest` now reports 116/116. Its focused cases include:

- new identity acceptance and legacy identity rejection;
- invalid authorization IDs, missing/extra/duplicate fields, wrong types, and
  every prohibited capability flag;
- exact UTC boundaries, five-minute future acceptance, 24-hour acceptance,
  expiry, overlong windows, offsets, local form, fraction errors, and lowercase
  `z` rejection;
- exact six-entry manifest acceptance, structural failures, uppercase hashes,
  canonical mismatch, and one mutation for each of the six source files;
- canonical hash stability across property insertion order;
- marker success/failure consumption, exactly one create attempt, strict
  missing/extra/mismatch readback, and no retry;
- authorization-to-marker, marker-to-approval, and approval-to-receipt file,
  canonical, manifest, and timestamp mismatch rejection;
- existing primary/secondary failure preservation and terminating enumeration.

## Validation

```text
PowerShell 7 parse: PASS — 3 scoped files
Windows PowerShell 5.1 parse: PASS — 3 scoped files
PowerShell 7 ProvisioningSelfTest: PASS — 116/116
Windows PowerShell 5.1 ProvisioningSelfTest: PASS — 116/116
PowerShell 7 wrapper SelfTest: PASS — 116/116
Windows PowerShell 5.1 wrapper SelfTest: PASS — 116/116
Focused Node containment: PASS — 6/6
Direct-import focused containment: PASS — 6/6
Targeted ESLint: PASS — 0 errors, 0 warnings
Repository typecheck: PASS
git diff --check: PASS — tracked and scoped untracked files
```

The Node test was run in both the default isolated test-runner mode and
`--test-isolation=none` direct-import mode. No full repository test, native
build, production runtime, or real-environment validation was run because those
were outside this Stage.

## Completion report

```text
Result: COMPLETE_OFFLINE
Stage: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX1
Decision: GO_INDEPENDENT_REPROVISIONING_AUTH_CONTRACT_REVIEW
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Contract Source of Truth: docs/contracts/STAGE_2_CNE_T_REPROVISION_AUTHORIZATION_CONTRACT.md
Files: prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1; prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1; tests/containment/stage2cne-t-provision-fix2-production-integration.test.mjs; docs/audits/STAGE_2_CNE_T_REPROVISION_AUTH_CONTRACT_FIX1.md; PALGUARD_CURRENT_STATE.md; prototype/windows-primitive-p0/README.md
Stage / Operation / Authorization Kind: PASS — Stage 2-CNE-T-REPROVISION / FIXED_ROOT_ONE_SHOT_REPROVISIONING / STAGE_2_CNE_T_REPROVISION_ONE_SHOT_V1
Authorization ID Validation: PASS — exact lowercase UUID-v4 grammar
Source Manifest: PASS — exact six paths, canonical bytes/hash, current-file revalidation
Timestamp Validation: PASS — exact UTC, 5-minute future limit, 24-hour maximum window, expiry
Authorization Hash Binding: PASS — raw file and canonical hashes separated and correlated
Consumption Point: PASS — immediately before exactly one marker CreateNew attempt
Marker Create Failure: PASS — BLOCKED_PARTIAL_REPROVISIONING_NO_DURABLE_MARKER; consumed; no retry
Marker Binding: PASS — strict readback and complete authorization/manifest correlation
Approval Correlation: PASS — authorization and marker file/canonical provenance
Receipt Correlation: PASS — authorization, marker, and approval provenance plus receipt self-hash
Production / Mock Separation: PASS — zero-argument production entry; no global/environment/test override
Focused Tests: PASS — ProvisioningSelfTest 116/116
PowerShell 7: PASS
Windows PowerShell 5.1: PASS
Node Containment: PASS — 6/6 isolated and 6/6 direct-import
ESLint: PASS — 0 errors, 0 warnings
Typecheck: PASS
git diff --check: PASS
BLOCKER: 0
REQUIRED_NON_BLOCKING: 0
ADVISORY: Independent contract review remains required before any new authorization is issued.
Git: NOT STAGED; NOT COMMITTED; NOT PUSHED; NO PR; NO MERGE
Safety: STATIC CONTAINMENT ACTIVE; OFFLINE MOCKS ONLY
Unverified: Production provisioning, real authorization issuance, and real artifact correlation were not executed and remain unauthorized.
Production Invocation Count: 0
Execution Marker Created: NO
Authorization Root Created: NO
Result Root Created: NO
Approval Artifact Created: NO
Provisioning Receipt Created: NO
Cleanup Executed: NO
Retry Executed: NO
Probe Executed: NO
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Retained Evidence Accessed: NO
Real Environment Writes: NONE
Reprovisioning Authorization: UNCONSUMED_BUT_NOT_REUSABLE
Stage-T Authorization: PRESERVED_UNCONSUMED
Next Gate: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-REVIEW1
```

No save data, Palworld installation, Steam path, mod path, retained Evidence,
or user data was accessed or modified.
