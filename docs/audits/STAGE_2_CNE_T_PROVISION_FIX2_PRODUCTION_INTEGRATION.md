# Stage 2-CNE-T-PROVISION-FIX2 — Production Provisioner Integration and One-Shot Boundary Repair

Date: 2026-08-06 (Asia/Tokyo)
Stage: Stage 2-CNE-T-PROVISION-FIX2

## Result

~~~text
Result: COMPLETE_OFFLINE
Decision: GO_REPEAT_FOCUSED_REPROVISIONING_REVIEW
Stage 2-CNE-T-PROVISION-REVIEW: FIX_REQUIRED
Production Integration: NOT GRANTED
Reprovisioning: NOT EXECUTED
~~~

FIX2 closes the production-entry, CLI-scope, one-shot authorization, artifact
compatibility, atomic publication, and failure-telemetry blockers in one offline
round. Post-fix validation used only repository-external temporary provisioning
workspaces. No fixed provisioning authorization artifact was created, and the
production provisioning mode was not invoked.

## Root cause

The P2 controller dot-sourced the executable FIX1 provisioner. Its top-level
Mode default assigned SelfTest in the caller scope, replacing the P0 CLI's
requested DiagnosticSelfTest. PowerShell 7 therefore ran aggregate P2 SelfTest
and reached the documented finalization serialization baseline instead of the
focused diagnostic gate.

The fix separates the surfaces:

- Invoke-P2ProvisioningCore.ps1 contains functions only and is the sole
  provisioning import in the P2 controller.
- Invoke-P2OfflineProvisioner.ps1 uses ProvisionerMode, runs the P0 CLI with
  the call operator, and is never dot-sourced by the controller.
- DiagnosticSelfTest, ProvisioningSelfTest, and FixedRootProvisioning remain
  distinct exact dispatch modes. Unknown modes still fail closed.

## Production entry and fixed context

FixedRootProvisioning dispatches to the parameterless
Invoke-P2FixedRootProvisioningProductionAttempt. It constructs only the fixed
production context and accepts no caller path, Run ID, operation, environment
override, current-directory override, or production test context.

~~~text
Provisioning Stage: Stage 2-CNE-T-PROVISION-FIX2
Provisioning Authorization Identity: PALGUARD-STAGE-2-CNE-T-PROVISION-FIX2-ONE-SHOT
Maximum Invocations: 1
Authorization Artifact: C:\PalGuard-Lab\stage2-cne-t-provisioning-authorization.json
Execution Marker: C:\PalGuard-Lab\stage2-cne-t-provisioning-execution.json
Failure Telemetry: C:\PalGuard-Lab\stage2-cne-t-provisioning-failure.json
Authorization Root: C:\PalGuard-Lab\stage2-cne-p2-authorizations
Result Root: C:\PalGuard-Lab\stage2-cne-p2-diagnostics
Approval Artifact: fixed Stage-T approval name
Provisioning Receipt: C:\PalGuard-Lab\stage2-cne-t-provisioning-receipt.json
~~~

The authorization contract is
palguard.p2.cne-t.provisioning-authorization/1. The validator requires exact
Stage, identity, Run ID, operation, canonical paths, executing user SID,
maximum invocation count, approval scope, canonical hash, regular-file
identity, and explicit NOT GRANTED values for Stage-T probe, Observer, P2
Execute, FinalizeEvidence, and destination Publish.

## One-shot execution boundary

The fixed order is:

~~~text
authorization validation
-> target / marker / receipt absence
-> create-new execution marker
-> validate execution marker
-> first root creation
~~~

The marker is the first provisioning write. Existing marker, receipt, root,
approval, sentinel, result, or failure telemetry rejects the call before a new
write. After marker creation, any later failure leaves retry prohibited.
Provisioning authorization consumption never consumes, changes, or reissues
the independent Stage-T diagnostic authorization.

## Shared production contract

Production and repository-external production-path SelfTest call the same core
for:

- collection normalization and phase tracking;
- one-shot gate and execution marker;
- production approval and receipt builders;
- Stage-T production approval and receipt validators;
- canonical serialization and SHA-256;
- same-directory create-new temporary files and atomic no-overwrite move;
- temporary validation, published readback, identity checks, and correlation;
- primary failure, refreshed partial state, and telemetry failure separation.

The approval retains the FIX2 exact 28-field production shape. The receipt
retains the FIX3 exact production shape and self-hash contract. The receipt
temporary file is created first to acquire a stable same-volume file identity;
that identity survives the atomic move and is validated again at the fixed
destination. COMPLETE is recorded only after receipt publication, readback,
production-validator acceptance, and cross-artifact correlation.

## Failure telemetry

On a provisioning failure the code now performs:

~~~text
capture primary failure
-> refresh root identities
-> refresh root inventories and hashes
-> capture remaining objects
-> capture bounded temporary artifacts
-> build telemetry object
-> serialize
-> attempt create-new telemetry write
~~~

The persisted object includes phase, operation, exception type/message/stack,
invocation position, native error presence/code, temporary path/nonce,
first-write and marker state, root creation state, approval and receipt
publication/readback state, refreshed identities and inventories, remaining
objects, temporary artifacts, and overall partial classification.

Telemetry serialization and write failures remain in telemetryFailure; they do
not overwrite primaryFailure, produce success, trigger retry, clean up, or roll
back.

## FINALIZATION_TEMP_HASH_MISMATCH

~~~text
Exact pre-fix requested mode: DiagnosticSelfTest
Actual pre-fix dispatched mode: SelfTest
PowerShell 7 result: FINALIZATION_TEMP_HASH_MISMATCH: cleanup-result.json
Temporary inventory: cleanup-result.json.p2-finalize.tmp
Hash target: cleanup-result.json serialized finalization artifact
Expected hash: NOT RECORDED BY EXISTING ERROR CONTRACT
Actual hash: NOT RECORDED BY EXISTING ERROR CONTRACT
Classification: BASELINE_PROVEN
~~~

Repository history already classifies this as the PowerShell 7 versus legacy
PowerShell 5.1-shaped temporary serialization baseline. The pre-fix run freshly
confirmed that mode pollution exposed it. After the import repair, focused
DiagnosticSelfTest remained focused and passed 66 checks under both engines.
Exact hash values were not reacquired because doing so would require another
aggregate finalization run against retained Evidence, which is outside this
Stage.

A pre-change baseline invocation was unintentionally routed into aggregate
SelfTest by the defect and read existing retained Evidence to create its
repository-external finalization mock. It made no Evidence modification. All
post-fix provisioning and focused diagnostic validation remained
repository-external.

## Validation

~~~text
PowerShell 7 parse: PASS
Windows PowerShell 5.1 parse: PASS
PowerShell 7 ProvisioningSelfTest: PASS — 31 checks
Windows PowerShell 5.1 ProvisioningSelfTest: PASS — 31 checks
PowerShell 7 offline wrapper SelfTest: PASS
Windows PowerShell 5.1 offline wrapper SelfTest: PASS
PowerShell 7 DiagnosticSelfTest: PASS — 66 checks
Windows PowerShell 5.1 DiagnosticSelfTest: PASS — 66 checks
PowerShell 7 cleanup containment SelfTest: PASS
Windows PowerShell 5.1 cleanup containment SelfTest: PASS
Unknown-mode fail-closed regression: PASS
P1 provisioning-mode rejection: PASS
Node syntax checks: PASS
Focused ordinary Node runner: PASS — 18/18
Full containment runner: PASS — 30/30
Direct-import provisioning / FIX1 / FIX3 / FIX4 / cleanup / static tests: PASS — 26/26
Targeted ESLint for new FIX2 tests: PASS
Repository-wide typecheck: PASS
Repository-wide lint: PRE-EXISTING BASELINE FAILURE — 308 unrelated generated/source errors
git diff --check: PASS
~~~

## Files

- prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1
- prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1
- prototype/windows-primitive-p0/lab/Invoke-P2OfflineProvisioner.ps1
- prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1
- tests/containment/stage2cne-t-fix1-offline-provisioner.test.mjs
- tests/containment/stage2cne-t-provision-fix2-production-integration.test.mjs
- prototype/windows-primitive-p0/README.md
- PALGUARD_CURRENT_STATE.md
- docs/audits/STAGE_2_CNE_T_PROVISION_FIX2_PRODUCTION_INTEGRATION.md

No schema, cleanup controller, dependency, Palworld path, save data, retained
artifact, or production root was changed.

## Safety record

~~~text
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
Static Containment: ACTIVE
Native Route: NONE
Git Commit / Push / PR / Merge: NONE
~~~

## Next gate

Repeat the focused reprovisioning review against this offline implementation.
Do not create the fixed authorization artifact, execute FixedRootProvisioning,
reprovision, rerun cleanup, or run the Stage-T probe without separate explicit
authorization.
