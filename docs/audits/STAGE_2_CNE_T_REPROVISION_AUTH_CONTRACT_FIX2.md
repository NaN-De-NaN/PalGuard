# Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX2

Date: 2026-08-08 (Asia/Tokyo)
Mode: FIX
Stage: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX2

## Result

```text
Result: COMPLETE_OFFLINE
Stage: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX2
Decision: GO_RERUN_INDEPENDENT_REPROVISIONING_AUTH_CONTRACT_REVIEW
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
BLOCKER: 0
REQUIRED_NON_BLOCKING: 0
Production Invocation Count: 0
Fixed Production Root Accessed: NO
Execution Marker Created: NO
Authorization / Result Roots Created: NO
Approval / Receipt Created: NO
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
Next Gate: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-REVIEW2
```

This offline fix closes the two blocker findings and the required phase-order
finding from REVIEW1. It does not issue authorization, invoke
`FixedRootProvisioning`, create fixed production artifacts, access retained
Evidence, or modify Palworld, Steam, mod, save, or user-data paths.

## Implemented fixes

### Strict integer validation

`Assert-P2ProvisioningExactInteger` checks the CLR type returned after JSON
conversion before any comparison. It accepts only the integral primitive CLR
types supported by the PowerShell 5.1 / 7 JSON conversion boundary and then
requires exact value `6` or `1` as appropriate. Boolean, string, floating,
decimal, null, array, and object values are rejected; `0` is not treated as
missing.

The helper is used for:

```text
marker.sourceManifestEntryCount == 6
approval.maximumExecutions == 1
authorization.maximumInvocations == 1
marker.maximumInvocations == 1
marker.invocationOrdinal == 1
```

The self-test exercises both required fields with these JSON values:

```text
integer: PASS
"6": FAIL
6.0: FAIL
6e0: FAIL
true: FAIL
null: FAIL
[6]: FAIL
{"value":6}: FAIL
```

### Fixed-target no-follow absence

The target absence gate no longer uses `Test-Path` as its absence authority.
The fixed parent is opened through the existing handle-bound no-follow helper,
enumerated with terminating errors, and checked using exact child names with
ordinal case-insensitive comparison. Existing entries are inspected with
`Get-P1NoFollowInfo`, which opens the leaf without following its reparse
target. Any regular file, directory, symlink, junction, mount/reparse point,
unknown reparse entry, case-ambiguous entry, or inspection failure blocks.

The fixed inventory covers:

```text
evidenceRoot                       existing fixed directory / no-follow gate
authorizationRoot                  reserved directory leaf
resultRoot                         reserved directory leaf
approvalPath                       reserved approval leaf
receiptPath                        reserved provisioning receipt leaf
executionMarkerPath                reserved execution marker leaf
sentinelPath                       reserved Stage-T sentinel leaf
resultPath                         reserved diagnostic-result leaf
telemetryPath                      reserved failure telemetry leaf
receipt temporary artifacts         .stage2-cne-t.receipt.<32-lower-hex>.tmp
approval temporary artifacts        covered when authorizationRoot exists
```

An absent parent target proves nested reserved leaves absent; an existing
parent target fails before any nested write path is considered. Parent
enumeration failure and leaf attribute/identity/reparse inspection failure are
both fail-closed and occur before marker consumption.

SelfTest covers regular and directory leaves, existing and dangling file and
directory symlinks, a junction, simulated parent enumeration failure,
simulated leaf inspection failure, and an evidence-root reparse fixture.

### Phase order

The side-effect-free phase trace is now:

```text
FIXED_CONTEXT_CONSTRUCTED
-> AUTHORIZATION_VALIDATED
-> FIXED_CONTEXT_VALIDATED
-> TARGET_ABSENCE_VALIDATED
-> OFFLINE_GATES_VALIDATED
-> SOURCE_MANIFEST_REVALIDATED
-> MARKER_CREATE_ATTEMPT
```

Authorization parsing, schema, identity, caller, timestamp, and hash
validation therefore precede fixed-context and target-leaf enumeration.
Manifest recalculation remains immediately before the single marker attempt.
Production remains zero-argument and fixed-context-only; mock contexts remain
repository-external and call the shared core directly.

## Validation

```text
PowerShell 7 parse: PASS — core, wrapper, controller
Windows PowerShell 5.1 parse: PASS — core, wrapper, controller
PowerShell 7 ProvisioningSelfTest: PASS — 142/142
Windows PowerShell 5.1 ProvisioningSelfTest: PASS — 142/142
PowerShell 7 wrapper SelfTest: PASS — 142/142
Windows PowerShell 5.1 wrapper SelfTest: PASS — 142/142
Focused Node containment: PASS — 12/12
Direct-import focused containment: PASS — 12/12
Targeted ESLint: PASS — 0 errors, 0 warnings
Repository typecheck: PASS
Node syntax check: PASS
git diff --check: PASS — scoped files
```

The default `node --test` command initially hit sandbox process-creation
`EPERM`; the same focused command was rerun with the required process
permission and passed 12/12. No full repository test, native build, or
production runtime was run.

## Completion report

```text
Files:
prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1
tests/containment/stage2cne-t-provision-fix2-production-integration.test.mjs
docs/audits/STAGE_2_CNE_T_REPROVISION_AUTH_CONTRACT_FIX2.md
PALGUARD_CURRENT_STATE.md
prototype/windows-primitive-p0/README.md

Strict Integer Validation: PASS — type checked before comparison
Rejected Integer Cases: PASS — string, double, exponent, boolean, null, array, object
Fixed Target Leaf Inventory: PASS — roots, approval, receipt, marker, sentinel, result, telemetry, known temporaries
Leaf Absence Authority: PASS — canonical parent enumeration plus no-follow leaf inspection
Dangling Reparse Validation: PASS — existing and dangling file/directory symlinks rejected
Evidence Root Validation: PASS — reparse fixture rejected before target enumeration
Enumeration / Inspection Failure Handling: PASS — fail-closed, no absent conversion
Phase Order: PASS — authorization < fixed context < target < manifest < marker
Production / Mock Separation: PASS
ProvisioningSelfTest: PASS — 142/142 under both PowerShell engines
Wrapper SelfTest: PASS — 142/142 under both PowerShell engines
Node Containment: PASS — 12/12 isolated and direct-import
ESLint: PASS
Typecheck: PASS
git diff --check: PASS
BLOCKER: 0
REQUIRED_NON_BLOCKING: 0
ADVISORY: Independent REVIEW2 remains required before issuing fresh authorization
Git: NOT STAGED; NOT COMMITTED; NOT PUSHED; NO PR; NO MERGE
Safety: STATIC CONTAINMENT ACTIVE; REPOSITORY-EXTERNAL MOCKS ONLY
Unverified: Production provisioning, fresh authorization issuance, and fixed-root artifact correlation
Real Environment Writes: NONE
```

No save data, Palworld installation, Steam path, mod path, retained Evidence,
or user data was accessed or modified. The next gate is an independent
reprovisioning authorization contract review; no fresh authorization or
Stage-T probe authorization is implied by this result.
