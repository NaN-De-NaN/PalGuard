# Stage 2-CNE-T-REPROVISION — Fixed-Root One-Shot Reprovisioning Result

Date: 2026-08-06 (Asia/Tokyo)
Stage: Stage 2-CNE-T-REPROVISION

## Result

```text
Result: BLOCKED_BEFORE_REPROVISIONING
Stage: Stage 2-CNE-T-REPROVISION
Decision: BLOCKED_REPROVISIONING_AUTHORIZATION_CONTRACT
Production Invocation Count: 0
Next Gate: READ_ONLY_PARTIAL_STATE_AUDIT
```

The one-shot production entry was not invoked. The current exact authorization
contract cannot represent the newly required reprovisioning Stage and identity
without a prohibited source/schema change, runtime override, or invented path.
The stop occurred before authorization artifact creation and before execution
marker creation, so neither the reprovisioning execution authorization nor the
independent Stage-T probe authorization was consumed.

## Reviewed HEAD / working tree

```text
HEAD: 1fa8a57a2fdd2350739356b61cb84992c91d56b1
Branch: feature/stage2cne-k-p2-handle-enumeration-e2e
Working tree: DIRTY_BASELINE_FROZEN
git diff --check: PASS
```

The pre-existing working tree included Stage-T source, test, documentation, and
audit changes. Those existing bytes were frozen as the Stage baseline; this
Stage changed no source, schema, or test file. A final manifest recalculation
was identical.

## Source manifest

Approval and provisioning-receipt validation are implemented in PowerShell;
the production call graph does not load an external approval or receipt schema.
The manifest covered every PowerShell file loaded by the production entry plus
the offline wrapper used by the mandatory gate.

```text
prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1
  75e6a54a6f804d356688023fc22853843ad1adb1a1a873007ce0f43dbfa48de7
prototype/windows-primitive-p0/lab/Invoke-P1SyntheticLab.ps1
  1641bd8eb32b76f04a5be7dedc1413701cb198d0f48886425ed325ea53412d3d
prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1
  63c1db42e063e8b87f3cda652a21e20ae4f118a97397a80d9de9e0d536cbd1b7
prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1
  96fd6484be627c7380432b33898549f8786079e95ab22b9d5b15745f2dd9aa82
prototype/windows-primitive-p0/lab/Invoke-P2PartialStateCleanup.ps1
  2d86a0f6930885acd700fbcc449b90624a1a6ea62d659641f218fffab4547135
prototype/windows-primitive-p0/lab/Invoke-P2OfflineProvisioner.ps1
  3ae4c81c4ada76efa0efe7fad67df9f46256e142c81976784bfcca3abb33f936

Canonical manifest SHA-256:
  7b45d314bd52e505b4860e5f2c8062b6826236a6784617b15899e0da3c4a1389

Initial / final comparison: IDENTICAL
External manifest publication: NOT PERFORMED
```

No approved fixed telemetry path or authorization field exists for the source
manifest. Publishing it to an invented path would violate the Stage contract;
this is part of the authorization-contract blocker.

## Offline validation

```text
PowerShell 7 parse: PASS
Windows PowerShell 5.1 parse: PASS
PowerShell 7 ProvisioningSelfTest: PASS — 46/46
Windows PowerShell 5.1 ProvisioningSelfTest: PASS — 46/46
PowerShell 7 wrapper SelfTest: PASS — 46/46
Windows PowerShell 5.1 wrapper SelfTest: PASS — 46/46
Production-path mock integration and CLI mode preservation: PASS
FIX4 adversarial enumeration and structured completion: PASS
Approval production validator: PASS — mock path
Receipt production validator: PASS — mock path
One-shot second-invocation rejection: PASS — mock path
Receipt-before-COMPLETE ordering: PASS — mock path
Atomic publish and failure injection: PASS — mock path
Primary / secondary failure preservation: PASS — mock path
Focused direct-import Node tests: PASS — 14/14
Targeted provisioning ESLint: PASS
Repository typecheck: PASS
git diff --check: PASS
```

An initially over-broad ESLint command also included two unrelated pre-existing
cleanup/FIX4 contract tests and reported 4 return-type errors plus 26 formatting
warnings. No file was changed. The required targeted provisioning files passed
when run at their established scope.

## Cleanup receipt gate

```text
Canonical path: PASS
Regular file / no reparse leaf or ancestry: PASS
Volume identity: 6a5a79085a78d275 — PASS
Owner SID: S-1-5-21-4258105375-1130630614-10895288-1002 — PASS
ACL / attributes: PASS
Strict UTF-8 JSON and exact field set: PASS
Result: COMPLETE
Cleanup invocation count: 1
Retry count: 0
Remaining objects: 0
Stage-T authorization: PRESERVED_UNCONSUMED
SHA-256: 7f3883ea3ed4568bf0c19b2be2f1e3eb26e5feb679067da0fef160cc12b89b5e — PASS
```

The cleanup receipt was read only and was not changed, moved, or deleted.

## Fixed target preflight

The production context supplied every path. No caller path, environment
override, current-directory fallback, or alternate volume was used.

```text
Authorization artifact: ABSENT
Execution marker: ABSENT
Failure telemetry: ABSENT
Authorization root: ABSENT
Result root: ABSENT
Approval artifact: ABSENT
Provisioning receipt: ABSENT
Stage-T sentinel: ABSENT
Diagnostic result: ABSENT
Known temporary artifacts: ABSENT

Parent volume: 6a5a79085a78d275 / Fixed — PASS
Parent FILE_ID_128: 3ab1060000008d000000000000000000
Run-root FILE_ID_128: 74e91800000013000000000000000000
Parent owner / ACL / attributes: PASS
Leaf / ancestry reparse: ABSENT
Sibling inventory: stage2-cne-p0, stage2-cne-p1, stage2-cne-p2,
  stage2-cne-t-cleanup-receipt.json — PASS
Stage-T probe: NOT EXECUTED
Stage-T probe authorization: PRESERVED_UNCONSUMED
Retained Evidence access: NONE
```

## Authorization contract blocker

The required new authorization must identify
`Stage 2-CNE-T-REPROVISION`, carry a fresh identity, source manifest hash, and
authorization timestamp. The current production implementation instead:

- hard-codes `Stage 2-CNE-T-PROVISION-FIX2`;
- hard-codes `PALGUARD-STAGE-2-CNE-T-PROVISION-FIX2-ONE-SHOT`;
- requires the authorization artifact to contain exactly 15 fields;
- rejects unknown fields; and
- has no `sourceManifestHash` or authorization timestamp field.

The fixed authorization builder and validator are in
`Invoke-P2ProvisioningCore.ps1`; the fixed constants are in
`Invoke-P2SyntheticLab.ps1`. Source/schema modification is non-scope, and the
production entry rejects caller or environment overrides. Therefore no valid
new authorization artifact could be constructed. The Stage-mandated result is:

```text
BLOCKED_REPROVISIONING_AUTHORIZATION_CONTRACT
Production invocation count: 0
```

## Completion report

```text
Result: BLOCKED_BEFORE_REPROVISIONING
Stage: Stage 2-CNE-T-REPROVISION
Decision: BLOCKED_REPROVISIONING_AUTHORIZATION_CONTRACT
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_FROZEN
Source Manifest: CALCULATED_TWICE_IDENTICAL; NOT PUBLISHED — NO APPROVED FIXED PATH OR FIELD
Offline Validation: PASS AT REQUIRED TARGETED SCOPE
Cleanup Receipt: PRESENT_AND_VALID
Reprovisioning Authorization: NOT_CREATED_CONTRACT_INCOMPATIBLE
Authorization Consumption: NOT STARTED / NOT CONSUMED
Production Entry: NOT INVOKED
Production Invocation Count: 0
Execution Marker: ABSENT
Provisioning Phases: NOT STARTED
Authorization Root: ABSENT
Result Root: ABSENT
Approval Artifact: ABSENT
Approval File SHA-256: NOT APPLICABLE
Approval Canonical SHA-256: NOT APPLICABLE
Provisioning Receipt: ABSENT
Receipt File SHA-256: NOT APPLICABLE
Receipt Canonical / Self-Hash: NOT APPLICABLE
Cross-Artifact Correlation: NOT APPLICABLE
Temporary Artifacts: ABSENT
Post-Execution Read-only Validation: NOT APPLICABLE — PRODUCTION ENTRY NOT INVOKED
Failure Telemetry: ABSENT / NOT WRITTEN BEFORE EXECUTION MARKER
Primary Failure Preservation: NOT APPLICABLE — NO PRODUCTION FAILURE PATH ENTERED
Remaining Objects: FIXED PROVISIONING TARGETS NONE; CLEANUP RECEIPT PRESERVED
Validation: OFFLINE AND PRE-EXECUTION READ-ONLY GATES RECORDED ABOVE
Baseline Failures: OVER-BROAD UNRELATED ESLINT — 4 ERRORS / 26 WARNINGS; REQUIRED TARGET PASSED
Files: PALGUARD_CURRENT_STATE.md; docs/audits/STAGE_2_CNE_T_REPROVISION_RESULT.md; prototype/windows-primitive-p0/README.md
Git: NOT STAGED; NOT COMMITTED; NOT PUSHED; NO PR; NO MERGE
Safety: STATIC CONTAINMENT ACTIVE; NO RETRY; NO CLEANUP; NO ROLLBACK
Unverified: NO PRODUCTION APPROVAL/RECEIPT/ROOT CORRELATION EXISTS BECAUSE INVOCATION WAS BLOCKED
Cleanup Executed: NO
Automatic Retry: NO
Manual Retry: NO
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Accessed: NO
Evidence Modified: NONE
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Real Environment Writes: NONE
Reprovisioning Authorization Consumed: NO
Stage 2-CNE-T Authorization Consumed: NO
Next Gate: READ_ONLY_PARTIAL_STATE_AUDIT
```

No save data, Palworld installation, Steam path, mod path, retained Evidence,
or user data was accessed or modified. No cleanup, retry, rollback recreation,
receipt-only recovery, probe, Observer, P2 Execute, FinalizeEvidence, or publish
operation occurred.

## Contract closure addendum — Stage 2-CNE-T-REPROVISION-CONTRACT1

Date: 2026-08-06 (Asia/Tokyo)

This append-only addendum preserves the audit result above as the historical
read-only execution decision. The missing reprovisioning authorization contract
is now canonicalized separately; no audit evidence above is replaced or
reinterpreted.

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

The canonical contract fixes exact authorization identity literals, the fresh
`authorizationId` rule, the six-entry source manifest and canonical hash,
authorization timestamps and expiry, authorization consumption before the
single execution-marker `CreateNew`, marker failure state, authorization and
marker hash binding, approval/receipt provenance correlation, and strict
production/mock separation.

No runtime UUID or timestamp was issued, and the manifest hashes recorded by
this audit are not authorized for reuse after implementation changes. The
previous reprovisioning authorization remains unconsumed as history but cannot
authorize the next implementation or a later production call. A fresh one-shot
authorization may be issued only after the implementation fix and independent
review. The independent Stage-T authorization remains preserved and
unconsumed.
