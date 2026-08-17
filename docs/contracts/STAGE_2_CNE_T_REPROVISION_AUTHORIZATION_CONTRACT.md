# Stage 2-CNE-T-REPROVISION-CONTRACT1 — Reprovisioning Authorization Contract

Date: 2026-08-06 (Asia/Tokyo)
Mode: SPEC
Stage: Stage 2-CNE-T-REPROVISION-CONTRACT1

## Result

```text
Result: CONTRACT_COMPLETE
Decision: GO_REPROVISIONING_AUTHORIZATION_CONTRACT_FIX
Contract Source of Truth: docs/contracts/STAGE_2_CNE_T_REPROVISION_AUTHORIZATION_CONTRACT.md
Reprovisioning Authorization: UNCONSUMED_BUT_NOT_REUSABLE
Stage-T Authorization: PRESERVED_UNCONSUMED
Real Environment Writes: NONE
Next Gate: Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX1
```

This document is the canonical repository contract for the next offline
reprovisioning authorization implementation Stage. It closes the contract
blocker recorded by `Stage 2-CNE-T-REPROVISION-AUDIT1`; it does not implement
the contract, issue a new authorization, invoke production, create an execution
marker, or authorize the Stage-T probe.

The earlier one-shot reprovisioning execution authorization was not consumed,
but it is not reusable. A new runtime authorization may be issued only after
the implementation fix and its independent review complete. The independent
Stage-T authorization remains preserved and unconsumed.

## 1. Fixed authorization identity and scope

The following names, values, types, and casing are exact:

```text
schema: PALGUARD_STAGE_2_CNE_T_REPROVISION_AUTHORIZATION_V1
stage: Stage 2-CNE-T-REPROVISION
operation: FIXED_ROOT_ONE_SHOT_REPROVISIONING
authorizationKind: STAGE_2_CNE_T_REPROVISION_ONE_SHOT_V1
maximumInvocations: 1
automaticRetryAllowed: false
manualRetryAllowed: false
automaticCleanupAllowed: false
receiptOnlyRecoveryAllowed: false
stageTProbeAllowed: false
observerAllowed: false
p2ExecuteAllowed: false
finalizeEvidenceAllowed: false
destinationPublishAllowed: false
```

These legacy values are prohibited in a reprovisioning authorization,
execution marker, approval, or provisioning receipt:

```text
Stage 2-CNE-T-PROVISION-FIX2
TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH
STAGE_2_CNE_T_PROVISION_FIX2_ONE_SHOT
```

The authorization grants only one fixed-root reprovisioning invocation. It
does not grant retry, cleanup, receipt-only recovery, the Stage-T probe,
Observer, P2 Execute, FinalizeEvidence, or Destination Publish.

## 2. Authorization instance ID

The field name is `authorizationId`. Its exact form is:

```text
stage2-cne-t-reprovision:<lowercase UUID v4>
```

The accepted syntax is equivalent to:

```text
^stage2-cne-t-reprovision:[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$
```

Example fixture value:

```text
stage2-cne-t-reprovision:123e4567-e89b-42d3-a456-426614174000
```

Rules:

1. Production source must not hard-code a specific runtime UUID.
2. A test fixture may use a fixed UUID.
3. The runtime value is issued only by a fresh one-shot authorization after
   implementation repair and independent review.
4. Authorization, execution marker, approval, and receipt must contain the
   byte-for-byte identical `authorizationId`.
5. An uppercase UUID, another prefix, a non-v4 UUID, or a value with leading or
   trailing characters is rejected.

## 3. Fixed production context and path identities

The fixed `runId` is:

```text
4b832f1f25dc423496a656f0115758be
```

The authorization canonical payload contains `fixedPathIdentities`. It has
exactly the following properties in the listed order and with the listed
values:

| Property | Exact path |
| --- | --- |
| `parent` | `C:\PalGuard-Lab` |
| `runRoot` | `C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be` |
| `evidenceRoot` | `C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be\evidence` |
| `authorizationRoot` | `C:\PalGuard-Lab\stage2-cne-p2-authorizations` |
| `resultRoot` | `C:\PalGuard-Lab\stage2-cne-p2-diagnostics` |
| `approvalPath` | `C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json` |
| `receiptPath` | `C:\PalGuard-Lab\stage2-cne-t-provisioning-receipt.json` |
| `sentinelPath` | `C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.sentinel` |
| `resultPath` | `C:\PalGuard-Lab\stage2-cne-p2-diagnostics\p2-diagnostic-result.json` |
| `authorizationArtifactPath` | `C:\PalGuard-Lab\stage2-cne-t-provisioning-authorization.json` |
| `executionMarkerPath` | `C:\PalGuard-Lab\stage2-cne-t-provisioning-execution.json` |
| `telemetryPath` | `C:\PalGuard-Lab\stage2-cne-t-provisioning-failure.json` |

Path comparison and validation retain the existing fixed-production contract:
absolute normalized paths, ordinal case-insensitive equality, fixed parent and
containment relationships, same approved local volume, and no reparse leaf or
ancestry. A caller path, environment override, current-directory fallback,
alternate root, alternate marker, or alternate telemetry path is prohibited.

The authorization field `expectedCallerSid` is the Windows SID fixed by the
fresh authorization issuer for the approved production caller. It must match
the SID grammar `^S-[0-9-]+$`. Production resolves its current caller SID and
requires ordinal byte-for-byte equality with `expectedCallerSid`; an absent,
unreadable, malformed, or mismatched SID fails before consumption with
production invocation `0` and write `0`. A runtime SID is not hard-coded into
repository source or this contract.

## 4. Source manifest

The field name is `sourceManifest`, with this exact shape and property order:

```text
version
algorithm
entries
canonicalSha256
```

Fixed values:

```text
version: PALGUARD_STAGE_2_CNE_T_SOURCE_MANIFEST_V1
algorithm: SHA-256
```

Each item in `entries` has exactly two properties, `path` followed by
`sha256`. The entries are fixed to exactly these six repository-relative paths:

```text
prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1
prototype/windows-primitive-p0/lab/Invoke-P1SyntheticLab.ps1
prototype/windows-primitive-p0/lab/Invoke-P2OfflineProvisioner.ps1
prototype/windows-primitive-p0/lab/Invoke-P2PartialStateCleanup.ps1
prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1
prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1
```

Canonicalization is exact:

1. Every path is repository-relative.
2. The separator is `/`.
3. Each Unicode path string is encoded directly as UTF-8.
4. Entries are sorted by path using ordinal ascending comparison.
5. Each file SHA-256 is exactly 64 lowercase hexadecimal characters.
6. Each canonical line is
   `<relative-path><TAB><lowercase-sha256><LF>`.
7. The six lines are concatenated as UTF-8 without BOM.
8. `canonicalSha256` is the lowercase SHA-256 of those concatenated bytes.
9. `entries` must contain exactly the six listed paths and their current hashes.
10. Missing, extra, duplicate, out-of-order, malformed, or hash-mismatched
    entries are rejected.

The production entry recalculates the entire manifest after offline validation
has completed and immediately before it enters the execution-marker phase. The
recalculated entries and `canonicalSha256` must exactly match the authorization.
Any mismatch stops before production invocation and before any write:

```text
Production invocation count: 0
Write count: 0
Authorization consumed: false
```

Implementation changes will change the manifest. The hashes recorded by the
prior read-only reprovisioning audit must not be copied into or reused by a
runtime authorization.

## 5. Authorization timestamps

The exact fields are:

```text
authorizedAtUtc
expiresAtUtc
```

Both use this exact invariant-culture format:

```text
yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'
```

Example:

```text
2026-08-06T13:00:00.0000000Z
```

Validation rules:

1. Parse with the exact format and invariant culture.
2. Accept only the UTC `Z` form.
3. Reject offsets, local time, missing or shortened fractional seconds, and
   non-exact representations.
4. `expiresAtUtc` must be later than `authorizedAtUtc`.
5. The authorization window must not exceed 24 hours.
6. Reject when validation time is later than `expiresAtUtc`.
7. Reject when `authorizedAtUtc` is more than five minutes later than validation
   time.
8. Do not correct, extend, refresh, or automatically reissue either timestamp.
9. Runtime timestamps are fixed only when the fresh execution authorization is
   issued.

All timestamp and expiry checks complete before authorization consumption and
before production invocation or write.

## 6. Authorization artifact canonicalization and hashes

The authorization canonical payload has exactly the following properties in
this order:

```text
schema
stage
operation
authorizationKind
authorizationId
runId
authorizedAtUtc
expiresAtUtc
maximumInvocations
automaticRetryAllowed
manualRetryAllowed
automaticCleanupAllowed
receiptOnlyRecoveryAllowed
stageTProbeAllowed
observerAllowed
p2ExecuteAllowed
finalizeEvidenceAllowed
destinationPublishAllowed
sourceManifest
fixedPathIdentities
expectedCallerSid
```

The on-disk authorization artifact contains those canonical payload fields in
that order followed by `authorizationCanonicalSha256` as its final top-level
field. The final self-hash field is excluded from the canonical payload it
hashes. `authorizationFileSha256` is derived only after exact artifact bytes
have been persisted and read back; it is not embedded in the authorization
file and therefore is not self-referential.

The canonical nested order for `sourceManifest`, each manifest entry, and
`fixedPathIdentities` is the order fixed in Sections 3 and 4. Unknown fields,
missing fields, duplicate JSON property names, type mismatches, non-exact
literals, or reordered manifest entries are rejected.

Canonical authorization bytes are the compact JSON serialization of that
ordered payload, encoded as UTF-8 without BOM and without a trailing newline.
Strings, booleans, integers, arrays, and JSON escaping must retain the existing
repository canonical-JSON behavior; platform-dependent property enumeration
or a sorted-key substitute is not allowed.

Two binding hashes are derived after strict file readback:

```text
authorizationFileSha256
authorizationCanonicalSha256
```

`authorizationFileSha256` is the lowercase SHA-256 of the exact authorization
file bytes. `authorizationCanonicalSha256` is the lowercase SHA-256 of the
canonical authorization bytes defined above. Both are exactly 64 lowercase
hexadecimal characters. The execution marker, approval, and provisioning
receipt each retain both values and validate them byte-for-byte. Neither value
may be substituted with the manifest hash or an artifact identity.

## 7. Authorization consumption

The single consumption point is:

```text
immediately before the execution marker CreateNew call
```

Required sequence:

1. Complete all read-only validation, including fixed context, caller SID,
   exact authorization file, timestamps, current source manifest, prohibited
   target absence, and prior-result/authorization reuse gates.
2. Immediately before marker creation, change in-memory state to
   `authorizationConsumed=true`.
3. Call execution marker `CreateNew` exactly once.
4. The authorization remains consumed whether `CreateNew` succeeds or fails.
5. A marker creation failure still returns
   `authorizationConsumed=true` and must not be retried.
6. If no durable marker remains, the exact result state is:

   ```text
   BLOCKED_PARTIAL_REPROVISIONING_NO_DURABLE_MARKER
   ```

7. Any later attempt requires a read-only partial-state audit and a new
   authorization.
8. A fallback marker, another marker path, marker reconstruction, or marker
   creation after later writes is prohibited.

This contract does not claim that source code alone makes the same
authorization cryptographically unusable. The production result, audit record,
and operator authorization jointly maintain the fail-closed no-reexecution
boundary.

## 8. Execution marker binding

The execution marker contains exactly the following required fields in the
listed order:

```text
schema
stage
operation
authorizationKind
authorizationId
runId
callerSid
authorizedAtUtc
expiresAtUtc
sourceManifest.version
sourceManifest.canonicalSha256
sourceManifestEntryCount
authorizationFileSha256
authorizationCanonicalSha256
maximumInvocations
invocationOrdinal
automaticRetryAllowed
manualRetryAllowed
automaticCleanupAllowed
stageTProbeAllowed
createdAtUtc
```

Nested `sourceManifest.version` and `sourceManifest.canonicalSha256` are stored
as the exact `sourceManifest` subfields represented above. Required values are
bound to the authorization and fixed production context; `callerSid` equals
`expectedCallerSid`, `sourceManifestEntryCount` is `6`, `maximumInvocations` and
`invocationOrdinal` are both `1`, all listed allowed flags are `false`, and
`createdAtUtc` uses the exact timestamp format from Section 5.

Marker readback rejects an unknown field, missing field, duplicate property,
wrong type, wrong order where canonical order is required, or any correlation
mismatch. The marker is canonicalized using its listed order and the same
compact UTF-8-without-BOM JSON rules. After durable readback, its derived exact
byte and canonical hashes are named:

```text
executionMarkerFileSha256
executionMarkerCanonicalSha256
```

## 9. Approval and receipt correlation

Only the following new reprovisioning provenance fields may be added to the
existing approval and provisioning-receipt contracts:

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

The correlation chain is exact:

```text
authorization
-> execution marker
-> approval
-> provisioning receipt
```

Binding rules:

1. The execution marker retains the authorization file and canonical hashes.
2. The approval retains the authorization hashes and the execution marker file
   and canonical hashes.
3. The provisioning receipt retains the same upstream authorization and marker
   provenance and retains the existing approval file and canonical-hash
   correlation.
4. Every artifact repeats the exact `authorizationKind`, `authorizationId`,
   authorization timestamps, and source manifest version/hash.
5. Readback recomputes and byte-for-byte validates every direct and upstream
   hash before completion.
6. Existing root identity, volume identity, approval hash, provisioning receipt
   self-hash, exact inventory, security, and path correlation remain mandatory.

The approval and receipt change allowance is limited to those reprovisioning
provenance fields and their strict validation. This contract does not authorize
changes to:

```text
Stage-T probe operation semantics
retained Evidence schemas
diagnostic-result schema
Observer contract
P2 Execute contract
FinalizeEvidence contract
Destination Publish contract
```

## 10. Production and mock separation

The production entry contract is:

1. It accepts no arguments.
2. It does not read test context from script, global, or environment variables.
3. It constructs the fixed production context inside the production function.
4. It has no hook that can replace the production context.
5. It passes only that fixed context to the shared core.

The test contract is:

1. Tests do not call the production entry with a mock context.
2. Tests call the shared core directly.
3. A test-only factory creates mock context and passes it as an explicit
   argument.
4. A global override equivalent to `$script:P2ProvisioningSelfTestContext` is
   prohibited.
5. Mock workspaces remain repository-external and cannot resolve to fixed
   production paths.

## 11. Authorization state and next gate

The previous reprovisioning authorization remains unconsumed as a historical
fact, but it cannot be used by the next implementation or execution Stage:

```text
Reprovisioning Authorization: UNCONSUMED_BUT_NOT_REUSABLE
Authorization Artifact: NOT CREATED
Execution Marker: ABSENT
Production Invocation Count: 0
```

The Stage-T authorization is separate and unchanged:

```text
Stage-T Authorization: PRESERVED_UNCONSUMED
Stage-T Probe: NOT EXECUTED
```

No contract text authorizes authorization issuance, artifact creation,
production invocation, retry, cleanup, receipt-only recovery, Stage-T probe,
Observer, P2 Execute, FinalizeEvidence, Destination Publish, or retained
Evidence access.

The only next gate opened by this contract is the offline implementation Stage:

```text
Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX1
```

That Stage must implement this exact contract without issuing or consuming a
runtime authorization and without writing to the real PalGuard lab or any
Palworld, Steam, mod, save-data, or user-data path.
