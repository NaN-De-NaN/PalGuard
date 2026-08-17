# Stage 2-CNE-T Authorization Artifact Contract FIX1 Audit

Date: 2026-08-11 (Asia/Tokyo)

## Result

```text
Result: COMPLETE_OFFLINE
Stage: Stage 2-CNE-T-AUTHORIZATION-ARTIFACT-CONTRACT-FIX1
Decision: GO_INDEPENDENT_STAGE_T_AUTHORIZATION_CONTRACT_REVIEW
Property Count: 26
Blockers: 0
Required Non-Blocking Items: 0
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Static Containment: ACTIVE
Real Environment Writes: NONE
```

FIX1 defines and validates the missing dedicated Stage-T authorization
artifact. It does not issue a production artifact, execute the diagnostic
probe, create the fixed production sentinel, publish a result, or change any
Palworld, save, mod, retained Evidence, or user-data path.

## Contract evidence

The implementation is in
`prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1` and the
canonical contract is
`docs/contracts/STAGE_2_CNE_T_AUTHORIZATION_ARTIFACT_CONTRACT.md`.

```text
Schema: PALGUARD_STAGE_2_CNE_T_DIAGNOSTIC_AUTHORIZATION_V1
Kind: STAGE_2_CNE_T_DIAGNOSTIC_ONE_SHOT_V1
Stage: Stage 2-CNE-T
Operation: TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH
Maximum executions: 1
Authorization ID: stage2-cne-t-diagnostic:<lowercase UUID v4>
Fixed authorization leaf: .p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t-diagnostic.authorization.json
Observer / P2 Execute / FinalizeEvidence / Destination Publish: false / false / false / false
```

The exact 26-field validator rejects missing, unknown, reordered, null, and
wrong-typed values; wrong Stage/operation/kind/ID/run/SID; stale manifest;
wrong fixed leaves or root identities; invalid time windows; prohibited flags;
and a mismatched canonical self-hash. It independently recomputes the current
six-entry source manifest and validates no-follow root and leaf identity.

The approval remains the unchanged exact 28-field Stage-T diagnostic approval.
FIX1 adds only cross-object correlation through its existing identity, owner,
run ID, Stage, operation, execution-limit, path, and root-identity fields. The
reprovisioning authorization and approval contracts remain separate and are
still validated as historical prerequisites rather than accepted as this
artifact.

## Source manifest evidence

The current source manifest was calculated from the six helper-declared files
using actual TAB/LF separators and BOM-less UTF-8 canonical bytes:

```text
Manifest version: PALGUARD_STAGE_2_CNE_T_SOURCE_MANIFEST_V1
Canonical SHA-256: c376a9c4009afa8bcbb69276e6cb59d842df5d4f9769df2b1c40d8f8a4450b95
Pre-fix supplied hash: 8b78398c0801248cbd70e628f6e9511fe24ce89859baa14cb9a02ab5426b03b1 (not reused)
```

The six file hashes were independently read from the working tree at audit
time and are recorded by the validator at runtime; the artifact is not
reusable after any source-manifest change.

## One-shot and failure evidence

Authorization consumption is set immediately before the exact sentinel
`CreateNew`. A forced marker creation failure leaves the authorization consumed
and the sentinel absent, which prevents retry or reset. The marker payload is
bound to the authorization artifact self-hash. No production marker was
created or consumed.

## Validation

```text
PowerShell 7 parse: PASS
Windows PowerShell 5.1 parse: PASS
PowerShell 7 DiagnosticSelfTest: PASS (legacy 67; authorization 34)
Windows PowerShell 5.1 DiagnosticSelfTest: PASS (legacy 67; authorization 34)
PowerShell 7 ProvisioningSelfTest: PASS (142/142)
Windows PowerShell 5.1 ProvisioningSelfTest: PASS (142/142)
PowerShell 7 offline provisioner wrapper SelfTest: PASS (142/142)
Windows PowerShell 5.1 offline provisioner wrapper SelfTest: PASS (142/142)
Focused authorization Node tests: PASS (5/5)
Approval compatibility Node tests: PASS (3/3)
Diagnostic finalization gate Node tests: PASS (5/5)
Direct-import focused containment: PASS (13/13)
Targeted ESLint: PASS (0 errors, 0 warnings)
Repository typecheck: PASS
Node syntax check: PASS
git diff --check: PASS
```

The focused tests cover exact property count/order, strict type and field
validation, current SID and manifest rebinding, fixed leaf selection,
no-follow absence and fail-closed enumeration/inspection/reparse faults,
unchanged approval correlation, production writer-free construction, and the
one-shot consumption-before-`CreateNew` failure boundary.

## Completion boundary

```text
Authorization Issued: NO
Approval Issued: NO
Probe Executed: NO
Production Sentinel Created: NO
Diagnostic Result Written: NO
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Cleanup Invocations: 0
Git Commit / Push / PR / Merge: NONE
Next Gate: STAGE_2_CNE_T_AUTHORIZATION_ARTIFACT_CONTRACT_REVIEW1
```

The next review must independently confirm this contract and a fresh
authorization artifact before any production preflight. The separate
reprovisioning authorization remains unchanged and is not reused.
