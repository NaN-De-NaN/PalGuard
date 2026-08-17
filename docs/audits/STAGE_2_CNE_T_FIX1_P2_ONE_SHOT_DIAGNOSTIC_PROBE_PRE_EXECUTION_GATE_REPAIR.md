# Stage 2-CNE-T-FIX1 — P2 One-Shot Diagnostic Probe Pre-Execution Gate Repair

Date: 2026-08-04 (Asia/Tokyo)
Repository: `NaN-De-NaN/PalGuard`
Stage: Stage 2-CNE-T-FIX1

## Result

```text
Status: BLOCKED_BEFORE_EXECUTION
Stage 2-CNE-T-FIX1: BLOCKED_AUTHORIZATION_ROOT_CONTRACT
Stage 2-CNE-T Authorization: PRESERVED_UNCONSUMED
Probe Executed: NO
Sentinel Created: NO
Result Written: NO
Evidence Modified: NONE
```

## Root cause and contract decision

The production diagnostic entry used the Stage 2-CNE-P label, P sentinel/token
identity, and an obsolete authorization-failure stop. The fixed Stage T operation
is now explicit and the production context reaches the existing one-shot attempt
only after fixed validation. The entry has no path, Run ID, environment, or
current-directory parameters.

The canonical authorization root remains
`C:\PalGuard-Lab\stage2-cne-p2-authorizations`; the canonical result root remains
`C:\PalGuard-Lab\stage2-cne-p2-diagnostics`. Both are outside the run root and
must pre-exist as ordinary, non-reparse directories on the run root's volume.
The authorization root may contain only the controller-owned Stage T sentinel
after reservation; the result root must be empty before result creation. The
controller does not create either root, generate authorization material, delete
unknown entries, or fall back to another path.

Existing repository contracts establish the fixed paths and validation rules but
do not identify the external owner or approved provisioning procedure for the
missing authorization and result roots. The safe result is therefore
`BLOCKED_AUTHORIZATION_ROOT_CONTRACT`, with result-root provisioning unresolved
as the corresponding secondary contract gap.

## Changed surface

- `prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1`
  - Stage T operation/stage/sentinel/token identity.
  - Fixed authorization/result root existence, type, reparse, volume, and entry gates.
  - Shared attempt for explicit mock-only SelfTest and fixed production invocation.
  - No production fallback or automatic root provisioning.
- `prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1`
  - Exposes the existing `DiagnosticSelfTest` mode for Phase P2.
- `tests/containment/p2-diagnostic-finalization-gate.test.mjs`
  - Aligns static assertions with the Stage T entry and shared attempt boundary.
- `PALGUARD_CURRENT_STATE.md`
  - Records the before-execution block and FIX1 result.

## Focused validation

```text
PowerShell 7 DiagnosticSelfTest: PASS — 33/33 mock-only cases
Windows PowerShell 5.1 DiagnosticSelfTest: PASS — 33/33 mock-only cases
PowerShell 5.1 parse: PASS
PowerShell 7 parse: PASS
Node syntax check: PASS
Direct static containment assertions: PASS
Node test runner: KNOWN BASELINE FAILURE — spawn EPERM before test execution
git diff --check: PASS
```

The mock cases use only generated system-temporary workspaces. They cover
missing authorization/result roots with zero pre-execution side effects, wrong
Run ID, caller/environment/current-directory overrides, authorization/result
reparse rejection, volume mismatch, existing sentinel, approval mismatch,
unexpected result entry preservation, validator ordering, and forbidden observer,
Execute, FinalizeEvidence, and publish counters.

## Safety record

```text
Target Evidence accessed: NONE
Target Evidence modified: NONE
Live fixed roots accessed: NONE
Authorization root created: NONE
Result root created: NONE
Unknown entries deleted: NONE
Observer executions: 0
P2 Execute invocations: 0
FinalizeEvidence invocations: 0
Publish invocations: 0
Real Environment Writes: NONE
```

## Next gate

Define and separately approve the external provisioning owner and verification
contract for both fixed output roots. Only after that contract is recorded may a
fixed-root preflight be rerun. This FIX1 did not consume Stage T authorization
and did not execute the one-shot probe.