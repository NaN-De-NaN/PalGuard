# Stage 2-CNE-T-AUTHORIZATION-ARTIFACT-CONTRACT-FIX2 — offline result

```text
Mode: FIX
Stage: Stage 2-CNE-T-AUTHORIZATION-ARTIFACT-CONTRACT-FIX2
Result: COMPLETE_OFFLINE
Decision: GO_INDEPENDENT_STAGE_T_AUTHORIZATION_ARTIFACT_CONTRACT_REVIEW2
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Scope: THREE_FIX2_BLOCKERS_ONLY
Next Gate: Stage 2-CNE-T-AUTHORIZATION-ARTIFACT-CONTRACT-REVIEW2
```

## Blocker closure

### 1. Durable one-shot consumption and restart/replay protection

Stage-T now owns a fixed consumption-marker leaf separate from the
authorization, approval, sentinel, result, and reprovisioning execution-marker
leaves. The marker has an exact 15-field schema: a 14-field canonical payload
plus its self-hash. Publication uses exclusive `CreateNew`, flushes and closes
the file, then performs strict no-follow readback. State is set to `UNCERTAIN`
before the create attempt; uncertain create/readback blocks retry, deletion,
replacement, and authorization reuse. A valid marker rejects later preflight,
including after restart. A sentinel or probe failure after successful marker
readback cannot reset consumption.

### 1a. Consumption marker schema reconciliation

The earlier 16/15 count was a documentation error, not a missing production
property. The contract's listed properties, the production builder,
validator, canonicalizer, and focused test all contain this same exact ordered
schema:

```text
schemaVersion
stage
operation
authorizationKind
authorizationId
runId
sourceManifestCanonicalSha256
authorizationArtifactSha256
expectedCallerSid
approvalPath
sentinelPath
resultPath
maximumExecutions
consumedAtUtc
artifactSha256
```

The first 14 properties are the canonical payload and `artifactSha256` is the
15th, non-circular self-hash property. No property exists only in the 16-field
wording. The 15 implemented fields fully bind authorization instance
identity, source manifest, caller SID, fixed paths, one-shot semantics,
consumption time, durable replay detection, and marker integrity. No dummy,
optional, legacy, or dual-schema field is added. Route A is therefore safe;
production builder, validator, and canonicalizer remain unchanged.

### 2. Fresh authorization-to-approval instance binding

The dedicated Stage-T approval remains separate from the existing
reprovisioning approval. It is exactly 30 fields and now binds both
`authorizationId` and `authorizationArtifactSha256` from the strictly
validated fresh authorization artifact. The validator compares both values
exactly, in addition to the existing stage, run, operation, path, SID, root
identity, and security correlations. The reprovisioning approval remains an
unchanged 38-field contract.

### 3. Strict nested root identity validation

Both authorization root and result root identity objects require exactly the
ordered properties `volumeSerialNumber` and `fileId128`. Both values must be
actual string primitives, match the fixed lowercase hexadecimal widths, and be
non-zero. Missing, extra, reordered, null, array, object, numeric, coercible,
wrong-volume, and wrong-file cases are rejected in mock-only authorization
contract self-tests. The authorization and approval paths independently compare
the validated identities with the currently inspected fixed roots.

## Validation evidence

```text
PowerShell 7 parse: PASS (6/6)
Windows PowerShell 5.1 parse: PASS (6/6)
PowerShell 7 DiagnosticSelfTest: PASS (67 main / 53 authorization)
Windows PowerShell 5.1 DiagnosticSelfTest: PASS (67 main / 53 authorization)
PowerShell 7 ProvisioningSelfTest: PASS (142/142)
Windows PowerShell 5.1 ProvisioningSelfTest: PASS (142/142)
PowerShell 7 offline provisioner wrapper SelfTest: PASS (142/142)
Windows PowerShell 5.1 offline provisioner wrapper SelfTest: PASS (142/142)
Focused FIX1/FIX2/Route-B Node containment: PASS (13/13)
Full containment direct-import regression: PASS (47/47)
Targeted Node syntax checks: PASS
Targeted ESLint: PASS (0 errors / 0 warnings)
Repository TypeScript typecheck: PASS
git diff --check: PASS
Source manifest version: PALGUARD_STAGE_2_CNE_T_SOURCE_MANIFEST_V1
Source manifest SHA-256: 0a8228abce4f3b1e056ad62a4c2744e6f43f3049b83364a153ced21f54acd62f
```

`node --test` remains unavailable in this restricted environment because its
worker process spawn returns `EPERM`; the same containment tests were imported
in-process and passed 47/47. This is an execution-environment limitation, not a
test failure.

All PowerShell checks used repository-external temporary mock fixtures or
static parsing. No `C:\PalGuard-Lab` path was accessed. No authorization or
approval was issued; no production invocation, probe, sentinel, diagnostic
result, cleanup, retry, Observer, P2 Execute, FinalizeEvidence, Publish, or
retained-Evidence access occurred. No save data or user data was touched.

The existing dirty worktree was preserved. No reset, checkout, stage, commit,
push, pull request, merge, or real-environment write was performed.

## Stage 2-CNE-T consumption-marker schema reconciliation result

```text
Stage: Stage 2-CNE-T-CONSUMPTION-MARKER-SCHEMA-RECONCILE1
Result: COMPLETE_OFFLINE
Decision: GO_INDEPENDENT_CONSUMPTION_MARKER_SCHEMA_REVIEW
Root Cause: documentation-only count mismatch
Differing Property: NONE
Route: 15_FIELD_CANONICAL
Consumption Marker Total: 15
Canonical Payload: 14
Self Hash: artifactSha256 / excluded from authenticated bytes
Contract / Audit / Builder / Validator / Canonicalizer / Tests: MATCH
Durable Consumption Regression: PASS / unchanged
Fresh Authorization -> Approval Regression: PASS / unchanged
Nested Identity Regression: PASS / unchanged
Reprovisioning Regression: PASS / unchanged
Source Manifest Pass 1: 0a8228abce4f3b1e056ad62a4c2744e6f43f3049b83364a153ced21f54acd62f
Source Manifest Pass 2: 0a8228abce4f3b1e056ad62a4c2744e6f43f3049b83364a153ced21f54acd62f
Manifest Stable: YES
BLOCKER: 0
```

Validation for this docs/schema-assertion-only Route A was:

```text
PowerShell 7 parse: PASS (6/6)
Windows PowerShell 5.1 parse: PASS (6/6)
PowerShell 7 DiagnosticSelfTest: PASS (67 main / 53 authorization)
Windows PowerShell 5.1 DiagnosticSelfTest: PASS (67 main / 53 authorization)
Focused consumption-marker / authorization / identity / reprovisioning Node import: PASS (5/5)
Focused ESLint: PASS (0 errors / 0 warnings)
git diff --check: PASS
```

No production builder, validator, or canonicalizer change was required. No
authorization, approval, marker, sentinel, probe, diagnostic result, cleanup,
retry, retained-Evidence access, fixed-root write, or real-environment write
occurred. The next gate is
`Stage 2-CNE-T-CONSUMPTION-MARKER-SCHEMA-REVIEW1`.
