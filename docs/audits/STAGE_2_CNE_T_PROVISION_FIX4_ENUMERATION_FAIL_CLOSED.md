# Stage 2-CNE-T-PROVISION-FIX4 — Enumeration Fail-Closed and Explicit Failure Completion

Date: 2026-08-06 (Asia/Tokyo)
Stage: Stage 2-CNE-T-PROVISION-FIX4

## Result

~~~text
Result: COMPLETE_OFFLINE
Decision: GO_B7_FINAL_CONFIRMATION_REVIEW
Stage 2-CNE-T-PROVISION-REVIEW3: FIX_REQUIRED
B1-B6: CLOSED_UNCHANGED
B7 Enumeration Failure Handling: FIXED_OFFLINE
B7 Structured Complete Contract: VALIDATED
Production Integration: NOT GRANTED
Reprovisioning: NOT EXECUTED
~~~

## Root cause and repair

Failure-state refresh used non-terminating directory enumeration. The
remaining-object and temporary-artifact paths explicitly suppressed errors
with `SilentlyContinue`, while authorization/result inventory refresh called a
helper whose `Get-ChildItem` invocation was also non-terminating. Enumeration
failure could therefore be normalized into an empty array and later marked
complete.

FIX4 keeps the change inside the provisioning failure-state refresh. Each of
the four enumeration sites now calls `Get-ChildItem -ErrorAction Stop`, performs
explicit array normalization, constructs the inventory or captured-object
value, assigns the result, and only then marks that step complete. Reparse-point
rejection and deterministic inventory sorting remain equivalent to the
existing diagnostic inventory contract.

## Empty versus unavailable

The repository-external SelfTest verifies these distinct outcomes:

- authorization root, normal empty inventory: `[]`, completion `true`;
- result root, normal empty inventory: `[]`, completion `true`;
- authorization root, one entry: one normalized name, completion `true`;
- result root, multiple entries: sorted normalized names, completion `true`;
- authorization/result/remaining/temporary enumeration failure: failed step
  completion `false`, failure state `partial`, secondary stage `REFRESH`.

No enumeration exception is caught and converted to an empty success value.
The secondary exception remains inside the protected telemetry boundary and
does not escape or replace the original receiptPublish failure.

## Explicit completion contract

The top-level structured result now always includes boolean `complete` derived
from the same final state as `success`:

~~~text
Failure: success=false, complete=false
Success: success=true, complete=true
~~~

The success case is still reachable only after receipt publication, readback,
validation, cross-artifact correlation, and the existing `COMPLETE` phase.
FIX4 does not change approval, receipt, atomic publish, schema, authorization,
cleanup, diagnostic, or production entry behavior.

## Adversarial and structured regression

PowerShell 7 and Windows PowerShell 5.1 execute the same 46-check
ProvisioningSelfTest and wrapper SelfTest. Coverage includes:

- empty, scalar, array, one-entry, and multiple-entry normalization;
- authorization-root enumeration failure;
- result-root enumeration failure;
- remaining-object enumeration failure;
- temporary-artifact enumeration failure;
- identity, inventory refresh, remaining-object, temporary-artifact, snapshot,
  serialization, telemetry-write, and combined secondary failure injection;
- original receiptPublish phase, operation, exception, stack, and native error;
- `failureState != complete`, failed completion flag, `REFRESH` classification,
  `success=false`, boolean `complete=false`, retry count zero, and automatic
  cleanup count zero for enumeration failures; and
- production-path mock success with `success=true` and boolean `complete=true`.

## Validation

~~~text
PowerShell 7 parse: PASS
Windows PowerShell 5.1 parse: PASS
PowerShell 7 ProvisioningSelfTest: PASS — 46 checks
Windows PowerShell 5.1 ProvisioningSelfTest: PASS — 46 checks
PowerShell 7 wrapper SelfTest: PASS — 46 checks
Windows PowerShell 5.1 wrapper SelfTest: PASS — 46 checks
Enumeration adversarial injection — PS7: PASS — 4/4
Enumeration adversarial injection — PS5.1: PASS — 4/4
Structured complete-field assertions: PASS
Combined secondary failure injection: PASS
Production-path mock integration: PASS
Direct-import focused containment: PASS — 9/9
Targeted ESLint: PASS
Repository typecheck: PASS
git diff --check: PASS
~~~

The normal Node test runner still reports the documented `spawn EPERM`
baseline. Running the same focused files with `--test-isolation=none` passed
9/9 and supplied the direct-import evidence above.

## Files

- prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1
- tests/containment/stage2cne-t-provision-fix2-production-integration.test.mjs
- tests/containment/stage2cne-t-fix1-offline-provisioner.test.mjs
- prototype/windows-primitive-p0/README.md
- PALGUARD_CURRENT_STATE.md
- docs/audits/STAGE_2_CNE_T_PROVISION_FIX4_ENUMERATION_FAIL_CLOSED.md

## Safety

~~~text
Real Provisioning Executed: NO
Roots Accessed: NO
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

Run only the B7 final confirmation review. Do not create a production
authorization artifact, access fixed roots or retained Evidence, execute
reprovisioning, cleanup, or the Stage-T probe without separate authorization.
