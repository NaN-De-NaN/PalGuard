# Stage 2-CNE-T Authorization Artifact Contract

Status: `CONTRACT_COMPLETE_OFFLINE`

This contract defines the dedicated authorization artifact required by the
Stage 2-CNE-T temporary diagnostic pre-execution gate. It is separate from the
Stage 2-CNE-T reprovisioning authorization and from the 30-field diagnostic
approval. It does not authorize issuance, approval, probing, Observer, P2
Execute, FinalizeEvidence, destination publication, cleanup, or writes to a
real Palworld environment.

## Fixed target

Production uses only the following fixed authorization leaf:

```text
Authorization root:
C:\PalGuard-Lab\stage2-cne-p2-authorizations

Authorization artifact:
C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t-diagnostic.authorization.json

Durable consumption marker:
C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t-diagnostic.consumed.json
```

The leaf name is derived from the fixed run ID and is not caller supplied.
The production context is writer-free. The mock-only SelfTest creates the
same contract under a repository-external temporary workspace and removes it
after each case.

## Exact JSON schema

The artifact is a strict JSON object with exactly 26 properties in this order:

```text
schemaVersion
stage
operation
authorizationKind
authorizationId
runId
authorizedAtUtc
expiresAtUtc
maximumExecutions
expectedCallerSid
sourceManifestVersion
sourceManifestCanonicalSha256
authorizationRoot
resultRoot
runRoot
evidenceRoot
approvalPath
sentinelPath
resultPath
authorizationRootIdentity
resultRootIdentity
observer
p2Execute
finalizeEvidence
destinationPublish
artifactSha256
```

The nested root identity objects also have exactly these properties, in order:

```text
volumeSerialNumber
fileId128
```

Required literal values are:

```text
schemaVersion:       PALGUARD_STAGE_2_CNE_T_DIAGNOSTIC_AUTHORIZATION_V1
stage:               Stage 2-CNE-T
operation:           TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH
authorizationKind:   STAGE_2_CNE_T_DIAGNOSTIC_ONE_SHOT_V1
maximumExecutions:   1
observer:            false
p2Execute:           false
finalizeEvidence:    false
destinationPublish:  false
```

`authorizationId` must be `stage2-cne-t-diagnostic:` followed by a fresh
lowercase UUID v4. `runId` is the fixed 32-character lowercase run ID.
`expectedCallerSid` is the exact current executing-user SID, validated again
at read time. All paths are canonical fixed paths; the approval, sentinel,
consumption-marker, and result leaves are the dedicated Stage-T diagnostic
leaves. Root identity objects are read with no-follow identity inspection and
must match the current fixed roots. The consumption marker leaf is fixed from
the run ID, is not caller supplied, and is distinct from the authorization,
approval, sentinel, result, and reprovisioning marker leaves.

## Time, manifest, and self-hash binding

`authorizedAtUtc` and `expiresAtUtc` use the exact
`yyyy-MM-ddTHH:mm:ss.fffffffZ` UTC representation. Expiry must be later than
authorization, no more than 24 hours later, not expired, and authorization may
not be more than five minutes in the future at validation time.

`sourceManifestVersion` is
`PALGUARD_STAGE_2_CNE_T_SOURCE_MANIFEST_V1`. The current manifest contains the
six source files returned by `Get-P2ProvisioningSourceManifestPaths`, in that
order. Each line is the relative path, an actual TAB byte, the lowercase
SHA-256 file hash, and an actual LF byte. The canonical bytes are BOM-less
UTF-8 and are hashed with SHA-256. The implementation independently rebuilds
the current manifest during validation; a cached or stale hash is rejected.

`artifactSha256` is the lowercase SHA-256 of the canonical compact,
BOM-less UTF-8 JSON representation of the first 25 properties, preserving
their property order. The self-hash property is excluded from the bytes being
hashed. Unknown, missing, reordered, null, or wrong-typed properties are
rejected.

## Durable consumption marker

The Stage-T consumption marker is a separate exact object with 15 top-level
properties in this order:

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

The marker schema is required and ordered as follows:

| Order | Property | Primitive type | Required | Validation / binding |
| ---: | --- | --- | --- | --- |
| 1 | `schemaVersion` | string | yes | exact `PALGUARD_STAGE_2_CNE_T_DIAGNOSTIC_CONSUMPTION_V1` |
| 2 | `stage` | string | yes | exact `Stage 2-CNE-T` |
| 3 | `operation` | string | yes | exact `TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH` |
| 4 | `authorizationKind` | string | yes | exact Stage-T diagnostic authorization kind |
| 5 | `authorizationId` | string | yes | exact fresh authorization instance ID |
| 6 | `runId` | string | yes | exact authorization run ID |
| 7 | `sourceManifestCanonicalSha256` | string | yes | exact current source-manifest SHA-256 |
| 8 | `authorizationArtifactSha256` | string | yes | exact authorization artifact self-hash |
| 9 | `expectedCallerSid` | string | yes | exact authorized caller SID |
| 10 | `approvalPath` | string | yes | exact fixed Stage-T approval path |
| 11 | `sentinelPath` | string | yes | exact fixed Stage-T sentinel path |
| 12 | `resultPath` | string | yes | exact fixed Stage-T result path |
| 13 | `maximumExecutions` | integer JSON number | yes | exact value `1` |
| 14 | `consumedAtUtc` | string | yes | exact UTC timestamp representation |
| 15 | `artifactSha256` | string | yes | lowercase SHA-256 self-hash |

The canonical self-hash payload is exactly the first 14 properties, in the
same order. `artifactSha256` is excluded from the bytes that it authenticates.
All properties are required; missing, extra, reordered, null, and wrong-typed
properties are rejected. The marker uses exact JSON primitive types and binds
the authorization's fresh ID, source-manifest hash, artifact hash, caller SID,
and fixed paths. It is published with `CreateNew`, flushed, closed, and read
back through the strict JSON/no-follow validator before the authorization is
considered consumed.

If marker creation or readback is uncertain, the state is
`BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN`; retry, deletion,
replacement, and authorization reuse are prohibited. A valid marker for the
same authorization ID, run ID, and source manifest causes
`AUTHORIZATION_ALREADY_CONSUMED` during every later preflight, including after
process restart. A sentinel or probe failure after successful marker readback
does not reset consumption.

## Approval correlation

The dedicated Stage-T diagnostic approval is an exact 30-field artifact. In
addition to the existing fields, it contains these fresh-instance bindings:

```text
authorizationId
authorizationArtifactSha256
```

The approval builder obtains both values only from the strictly validated fresh
authorization artifact. Its validator requires byte-for-byte equality with the
authorization's `authorizationId` and `artifactSha256`; a matching run ID,
root, SID, paths, stage, or operation cannot substitute for either binding.
Its validator additionally correlates
the following existing fields to this authorization artifact:

```text
authorizationIdentity  == authorizationKind
provisioningOwnerSid   == expectedCallerSid
runId                  == runId
stage                  == stage
operation              == operation
maximumExecutions      == maximumExecutions
authorizationRoot      == authorizationRoot
resultRoot             == resultRoot
runRoot                == runRoot
evidenceRoot           == evidenceRoot
approvalPath           == approvalPath
sentinelPath           == sentinelPath
resultPath             == resultPath
authorizationRootIdentity == authorizationRootIdentity
resultRootIdentity       == resultRootIdentity
authorizationId          == authorizationId
authorizationArtifactSha256 == artifactSha256
```

The reprovisioning authorization and its approval leaf are never accepted as
the Stage-T diagnostic authorization or approval. Their exact contracts remain
unchanged.

## One-shot boundary

The runtime order is:

```text
read and validate fixed roots and reprovisioning receipt
read and strictly validate Stage-T authorization artifact
read and strictly validate the dedicated 30-field Stage-T approval
validate absence/readability of the exact durable consumption marker
validate sentinel/result pre-state and all diagnostic preflight state
CreateNew the exact durable consumption marker
flush/close and strictly read back the marker
mark authorization durably CONSUMED
CreateNew the exact sentinel once, recording authorization artifactSha256
continue only into the already-gated diagnostic path
```

The durable marker is published before the sentinel `CreateNew`, not merely
recorded in process memory. If sentinel `CreateNew` fails, the authorization
remains durably consumed and no retry, reset, recreation, or alternate marker
is permitted. The marker contains both the fresh authorization ID and its
artifact self-hash so the consumed authorization is correlated to the exact
one-shot instance.

## Containment boundary

This fix is offline and mock-only. Production authorization construction is
not an issuance path and the production diagnostic context has no writer.
No fixed PalGuard root, approval, sentinel, result, save, mod, retained
Evidence, or user-data path is created, changed, moved, renamed, or deleted by
this contract SelfTest. Static Containment remains active.
