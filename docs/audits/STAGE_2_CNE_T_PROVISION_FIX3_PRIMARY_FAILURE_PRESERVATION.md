# Stage 2-CNE-T-PROVISION-FIX3 — Primary Failure Preservation Across Failure-State Refresh

Date: 2026-08-06 (Asia/Tokyo)
Stage: Stage 2-CNE-T-PROVISION-FIX3

## Result

~~~text
Result: COMPLETE_OFFLINE
Decision: GO_B7_ONLY_FINAL_REVIEW
Stage 2-CNE-T-PROVISION-REVIEW2: FIX_REQUIRED
B1-B6: CLOSED_UNCHANGED
B7 Failure Telemetry: FIXED_OFFLINE
Production Integration: NOT GRANTED
Reprovisioning: NOT EXECUTED
~~~

## Root cause and repair

The primary provisioning catch recorded the original failure, but
Update-P2ProvisioningFailureState ran outside the telemetry try/catch.
Identity, inventory, remaining-object, or temporary-artifact refresh errors
could therefore escape the core and replace the original failure result.

FIX3 moves the complete secondary sequence into one protected boundary:

~~~text
REFRESH
  -> identities
  -> authorization-root inventory
  -> result-root inventory
  -> remaining objects
  -> temporary artifacts
SNAPSHOT
SERIALIZE
WRITE
~~~

The original primary failure remains immutable. A secondary error is returned
separately with its exact failure stage, exception type/message, PowerShell
stack and invocation position, and native-error presence/code. If recording
that secondary error also fails, a bounded fallback keeps the original
secondary error and adds the capture failure rather than throwing either one.

## Partial state contract

Refresh results are committed after each completed step. Explicit completion
flags distinguish a successfully captured empty collection from an uncaptured
value. Failure results expose the best available snapshot and classify it as
complete, partial, or unavailable. No missing field is synthesized as a
successful value.

Every failure result remains fail-closed:

~~~text
success: false
retryAllowed: false
retryInvocations: 0
automaticCleanupAttempted: false
automaticCleanup: false
completionRecorded: false
stageAuthorizationConsumed: false
~~~

## Fault injection

The repository-external production-path SelfTest covers:

- identity refresh failure;
- authorization-root inventory refresh failure;
- result-root inventory refresh failure;
- remaining-object capture failure;
- temporary-artifact capture failure;
- snapshot construction failure;
- telemetry serialization failure;
- telemetry write failure; and
- combined identity-refresh plus telemetry-failure-capture failure.

All cases retain the original receiptPublish primary phase, operation,
exception, stack, and native-error contract. No secondary exception escapes.

## Validation

~~~text
PowerShell 7 parse: PASS
Windows PowerShell 5.1 parse: PASS
PowerShell 7 ProvisioningSelfTest: PASS — 38 checks
Windows PowerShell 5.1 ProvisioningSelfTest: PASS — 38 checks
PowerShell 7 wrapper SelfTest: PASS — 38 checks
Windows PowerShell 5.1 wrapper SelfTest: PASS — 38 checks
Production-path mock integration: PASS
Refresh / snapshot / serialize / write fault injection: PASS
Combined secondary failure: PASS
Primary error preservation: PASS
No secondary failure escape: PASS
Direct-import containment: PASS — 18/18
Targeted ESLint: PASS
Repository typecheck: PASS
~~~

## Files

- prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1
- tests/containment/stage2cne-t-provision-fix2-production-integration.test.mjs
- tests/containment/stage2cne-t-fix1-offline-provisioner.test.mjs
- prototype/windows-primitive-p0/README.md
- PALGUARD_CURRENT_STATE.md
- docs/audits/STAGE_2_CNE_T_PROVISION_FIX3_PRIMARY_FAILURE_PRESERVATION.md

## Safety

~~~text
Real Provisioning Executed: NO
Roots Created: NO
Approval Artifact Created: NO
Provisioning Receipt Created: NO
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Accessed: NO
Evidence Modified: NONE
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Stage 2-CNE-T Authorization Consumed: NO
Static Containment: ACTIVE
Native Route: NONE
Git Commit / Push / PR / Merge: NONE
~~~

## Next gate

Run only the B7-focused final reprovisioning review. Do not create a production
authorization artifact, access fixed roots or retained Evidence, execute
reprovisioning, cleanup, or the Stage-T probe without separate authorization.
