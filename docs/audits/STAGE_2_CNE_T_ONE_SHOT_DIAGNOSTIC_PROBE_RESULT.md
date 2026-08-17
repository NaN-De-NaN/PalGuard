# Stage 2-CNE-T — One-Shot Diagnostic Probe Preflight Result

Date: 2026-08-10 (Asia/Tokyo)  
Mode: EXECUTE  
Stage: Stage 2-CNE-T

## Result

```text
Result: BLOCKED_BEFORE_PROBE
Stage: Stage 2-CNE-T
Decision: BLOCKED_STAGE_T_APPROVAL_CONTRACT_MISMATCH

Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED

Stage-T Authorization: VALID_AND_UNCONSUMED
Stage-T Approval: PRESENT_BUT_INVALID_FOR_STAGE_T_PRODUCTION_PREFLIGHT
Authorization Validation: FAIL_CLOSED — P2 diagnostic approval artifact has missing or unknown properties.
Authorization Consumption: NO

Reprovisioning State: COMPLETE_AND_STRICTLY_VALID_FOR_REPROVISIONING_CONTRACT
Target Pre-State: SENTINEL_ABSENT / DIAGNOSTIC_RESULT_ABSENT / PROBE_EXECUTION_COUNT_0

Probe Production Entry: NOT INVOKED
Probe Production Invocation Count: 0

Sentinel: ABSENT
Sentinel Hash / Identity: NOT APPLICABLE

Diagnostic Result: ABSENT
Diagnostic Result Hash: NOT APPLICABLE
Diagnostic Result Classification: NOT APPLICABLE

Observed Primitive: NOT OBSERVED — PROBE DID NOT START
Observed Result: NOT OBSERVED — PROBE DID NOT START
Evidence Sufficiency: NOT EVALUATED

Retained Evidence Access: APPROVED READ-ONLY INVENTORY / METADATA / HASH OBSERVATION ONLY
Retained Evidence Modified: NONE

Failure: P2 diagnostic approval artifact has missing or unknown properties.
Primary Failure Preservation: PRESERVED_VERBATIM

Retry: NO
Cleanup: NO

Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0

Unexpected Artifacts: NONE
Temporary Artifacts: NONE

Validation: PASS AT REQUIRED PRE-PROBE SCOPE; PRODUCTION PREFLIGHT FAILED AS RECORDED
Files: docs/audits/STAGE_2_CNE_T_ONE_SHOT_DIAGNOSTIC_PROBE_RESULT.md; PALGUARD_CURRENT_STATE.md

Git: NOT STAGED; NOT COMMITTED; NOT PUSHED; NO PR; NO MERGE
Safety: STATIC CONTAINMENT ACTIVE; NO PROBE / RETRY / CLEANUP / ROLLBACK
Unverified: NATIVE OBSERVATION AND EVIDENCE SUFFICIENCY — PROBE DID NOT START

Real Environment Writes: REPOSITORY AUDIT/CURRENT-STATE RECORD ONLY; PALWORLD / STEAM / MOD / SAVE / USER-DATA WRITES NONE
Stage-T Authorization Consumed: NO

Next Gate: SEPARATELY_AUTHORIZED_STAGE_T_APPROVAL_COMPATIBILITY_REVIEW
```

## Repository and source gate

The repository remained at the expected HEAD
`1fa8a57a2fdd2350739356b61cb84992c91d56b1`. The pre-existing dirty
baseline was preserved. `git diff --check` passed before the decision.

The six-file reprovisioning source manifest still exactly matched the issued
authorization and the consumed execution marker:

```text
Source Manifest Canonical SHA-256:
8cb15d8ad22327ba4b18353ed3f081018ff7d88c5b146995799b4d91d0f7ab3b

Authorization File SHA-256:
96a49a6da0c20cbbae3bcaf9c7ce9c5871d6eddf92d4a0f162e4e5334d61241e

Authorization Canonical SHA-256:
c70275b16c0a5f4c05df9fc247a0da77ac1e2e9cd93b34e2ba81abac323b8d16
```

No post-review change to those six files was observed.

## Reprovisioning correlation

The existing reprovisioning validators passed read-only validation at
`2026-08-10T03:51:53.7571541+00:00`:

```text
Execution Marker: PRESENT_AND_VALID
Execution Marker File SHA-256: 63b16dd8b7d3fc313d143e9ccf59d40944117948015992425f976f5927d3ee73
Execution Marker Canonical SHA-256: 358177e4915f15a2cde58ee72f960882a15b8549cc9c181292ddd02f1b198ef3

Authorization Root: PRESENT_AND_VALID
Result Root: PRESENT_AND_VALID
Approval Artifact: PRESENT_AND_VALID_FOR_REPROVISIONING
Approval File SHA-256: 5f69fd56a8203442369487c159aaa9caaec95a62c480fa584a309df709262845
Approval Canonical SHA-256: 7b73cf0961dae41920e3e43cbf4e53c492302fd1edcd158308ba219b54419a04

Provisioning Receipt: PRESENT_AND_VALID_FOR_REPROVISIONING
Receipt File SHA-256: 445a576d9c8ef238461aac3b1a70d2fee24dd47151b9e5dd9ca80ce2c8ea4440
Receipt Self SHA-256: ca3a8624b8b249a61e5168489ad5b7b20e1e28878a377b38574b63e7800ff4f6

Failure Telemetry: ABSENT
Temporary Receipt Artifacts: NONE
Reprovisioning Authorization: CONSUMED_AND_NOT_REUSABLE
Reprovisioning Production Invocation Count: 1
Reprovisioning Retry: NO
```

The authorization root contained only the fixed approval artifact. The result
root was empty. The Stage-T sentinel and diagnostic result were absent.

## Stage-T preflight blocker

The production Stage-T read-only validator was invoked directly without
calling `Invoke-P2DiagnosticProductionAttempt`. It rejected the approval at
the exact-property gate with this primary failure:

```text
P2 diagnostic approval artifact has missing or unknown properties.
```

The Stage-T validator requires the exact 28-field Stage-T diagnostic approval
shape. The reprovisioning approval has 38 fields. Its ten additional fields
are:

```text
authorizationKind
authorizationId
authorizedAtUtc
expiresAtUtc
sourceManifestVersion
sourceManifestCanonicalSha256
authorizationFileSha256
authorizationCanonicalSha256
executionMarkerFileSha256
executionMarkerCanonicalSha256
```

The same artifact also carries the reprovisioning identities instead of the
Stage-T diagnostic identities:

```text
Expected Stage: Stage 2-CNE-T
Actual Stage: Stage 2-CNE-T-REPROVISION

Expected Operation: TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH
Actual Operation: FIXED_ROOT_ONE_SHOT_REPROVISIONING
```

This is a pre-probe contract failure. The production entry was not invoked,
the Stage-T authorization was not consumed, and the artifact was not modified
or reissued.

## Focused validation

```text
PowerShell 7 parse: PASS — 6/6 source-manifest files
Windows PowerShell 5.1 parse: PASS — 6/6 source-manifest files
Stage-T DiagnosticSelfTest: PASS — 66/66
Stage-T SelfTest Observer Executions: 0
Stage-T SelfTest P2 Execute Invocations: 0
Stage-T SelfTest Publish Invocations: 0
Focused Node containment: PASS — 5/5
git diff --check: PASS

Production read-only preflight: EXPECTED FAIL-CLOSED
Primary failure: P2 diagnostic approval artifact has missing or unknown properties.
```

The first sandboxed Node test launch was blocked by the established
process-creation `spawn EPERM` baseline. The identical focused test was rerun
with child-process permission and passed 5/5.

Retained Evidence inventory was observed read-only immediately before and
after the production preflight:

```text
Evidence Inventory SHA-256 Before:
22e4780040f6e1bc93f0b73a7895c6c6f5350a8ff973af6ed1eff88a0d368dcc

Evidence Inventory SHA-256 After:
22e4780040f6e1bc93f0b73a7895c6c6f5350a8ff973af6ed1eff88a0d368dcc

Inventory Equality: TRUE
Evidence Modified: NONE
```

No Palworld, Steam, mod, save-data, or user-data path was accessed or
modified. No Stage-T retry, alternate probe, sentinel creation, result write,
cleanup, rollback, Observer, P2 Execute, FinalizeEvidence, or Destination
Publish occurred.
