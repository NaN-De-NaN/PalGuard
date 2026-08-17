# PalGuard Windows primitive evidence prototype

This directory contains the disposable Windows evidence prototype used by the
P0 and P1 synthetic stages. It is not production code, a supported PalGuard
route, an Electron integration, or a Palworld tool.

Implemented evidence slices:

- P0: `WIN-ROOT-01`, `WIN-OPEN-01`, and `WIN-ID-01`.
- P1: `WIN-REPARSE-01` and the fixed-root local baseline for `WIN-VOLUME-01`.

The binary and directory names remain unchanged for P0 compatibility:

```text
prototype/windows-primitive-p0/
p0_observer.exe
```

## Containment boundary

Only the fixed synthetic roots are valid:

```text
C:\PalGuard-Lab\stage2-cne-p0
C:\PalGuard-Lab\stage2-cne-p1
```

The controller accepts no caller-selected path. Palworld, Steam, MOD,
configuration, save-data, and user-data paths are excluded. Native route
selection, Electron/IPC integration, packaging, signing, release, and
production use remain unauthorized.

P1 targets and reparse nodes are created only below one generated run root.
The observer treats reparse payloads and path strings as diagnostics, never as
path or identity authority. Cleanup is leaf-first, exact-allowlist-only, and
removes each verified reparse object itself without following its target.
Unknown entries, identity/tag changes, nonempty undeclared directories, and
cleanup failures stop automatic cleanup.

## Controller interface

The controller entry point is:

```powershell
prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1
```

Supported modes are `SelfTest`, `Preflight`, `Execute`, `InspectLeftovers`, and
`FinalizeEvidence`. Phase defaults to P0:

```powershell
-Mode SelfTest
-Mode SelfTest -Phase P1
```

Execute tokens are phase-specific and case-sensitive. A token is rejected for
every non-Execute mode, and P0/P1 tokens are not interchangeable.

### P1 Evidence finalization

Stage 2-CNE-J-FIX adds a controller-only `FinalizeEvidence` mode for an
already-retained P1 transitional bundle. It does not launch the observer or
rerun `Execute`:

```powershell
& .\prototype\windows-primitive-p0\lab\Invoke-P0SyntheticLab.ps1 `
  -Mode FinalizeEvidence -Phase P1 `
  -RunId <exact-32-lowercase-hex-run-id> `
  -ApprovalToken PALGUARD-P1-FINALIZE-APPROVED
```

The production boundary is fixed to
`C:\PalGuard-Lab\stage2-cne-p1\runs\<RunId>`; there is no caller-selected
path parameter. `RunId` is accepted only with `FinalizeEvidence` and must be
exactly 32 lowercase hexadecimal characters. P0, unknown phases, other modes,
and any token mismatch fail closed.

Before any write, the controller verifies the run ownership marker, fixed
boundary/controller IDs, marker-to-Evidence identity, the run and artifact
allow-lists, absence of fixture root/control leftovers/reparse entries, all
manifest and transitional Evidence schemas, matching artifact run IDs, closed
observer handles, determined case states, and a known leftover state. It then
builds the three final controller-owned records and `run-summary.json` in
memory, validates them, writes fsync'd temporary JSON files, atomically replaces
only those four artifacts, and reads back and revalidates hashes and schemas.
A replacement failure after any artifact has been replaced reports
`HOST_STATE_UNKNOWN` and does not retry automatically.

A finalized bundle returns `ALREADY_FINALIZED` with zero writes and stable
hashes. A mismatched final bundle is rejected. SelfTest exercises copied
Evidence in a temporary directory; retained P0/P1 Evidence is read-only and
real P1 Execute/observer execution remains unauthorized.

The P1 observer interface is fixed to:

```text
p0_observer.exe --phase=P1 --run-id=<generated-lower-hex-id>
```

P0 continues to accept its existing `--run-id=<id>` form with no phase.
The observer does not accept a root, target, artifact, or arbitrary path.

### P2 controller-only Evidence finalization

Stage 2-CNE-M adds a controller-only `FinalizeEvidence` path for the retained
P2 run `4b832f1f25dc423496a656f0115758be`. It accepts only the exact approval
token `PALGUARD-P2-FINALIZE-APPROVED`, a fixed-root RunId, and a transitional
bundle whose observer already exited successfully. It never launches the P2
observer and never invokes P2 `Execute`.

The finalizer recognizes the retained legacy `cleanup-result.json.p2-finalize.tmp`
only as a known recovery candidate; any other temporary or unknown entry fails
closed. New temporary files use a run-scoped name, a four-attempt collision
bound, flush/readback/schema/hash validation, and same-directory
`MoveFileExW(REPLACE_EXISTING|WRITE_THROUGH)` replacement with no backup path.
It publishes only the three controller-owned result records and `run-summary.json`,
then verifies the final nine-artifact bundle. A partial publish is reported as
`HOST_STATE_UNKNOWN` and is not retried automatically.

The P2 finalization self-test uses copied Evidence in a repository-external
temporary directory. It covers destination-absent and destination-existing
replacement, path rejection, collision bounds, hash/schema mismatch, unknown
temporary preservation, known temporary recovery, idempotent hashes, and the
P1 finalization regression. The retained P2 run is not changed by SelfTest.
### Stage 2-CNE-T diagnostic pre-execution gate

The P2 controller exposes the existing `DiagnosticSelfTest` mode for the
repository-external, mock-only Stage 2-CNE-T gate:

```powershell
& .\prototype\windows-primitive-p0\lab\Invoke-P0SyntheticLab.ps1 `
  -Mode DiagnosticSelfTest -Phase P2
```

The production diagnostic entry uses the fixed Stage T Run ID, operation,
canonical run/Evidence/authorization/result roots, and Stage T sentinel. The
authorization and result roots must be externally provisioned and pass fixed
identity, type, reparse, volume, and entry validation. The controller never
creates those roots or falls back to caller, environment, or current-directory
paths. The one-shot probe, observer, P2 Execute, FinalizeEvidence, and publish
routes are not invoked by `DiagnosticSelfTest`.

FIX2 fixes the external provisioning boundary: the operator separately
provisions both roots and the fixed Stage-T approval artifact. The controller
does not create or repair them.

FIX3 makes the canonical provisioning receipt mandatory at the Stage-T
production preflight boundary. It validates the fixed receipt path, strict
receipt fields and UTF-8 JSON, receipt identity/hash, fixed Stage/Run ID/
operation, root and volume identities, owner/ACL/attributes, approval-file
identity and hashes, and current inventories. Missing or inconsistent receipt
state returns BLOCKED_PROVISIONING_RECEIPT_* before sentinel, temporary,
result, probe, Observer, Execute, FinalizeEvidence, or Publish work. The
production entry has no receipt writer or fallback; only the test-only mock
context creates a temporary valid receipt for SelfTest.

### Stage 2-CNE-T-FIX4 partial-state disposition

FIX4 classifies the current state as `INVALID_FOR_STAGE_T`: it is not reusable,
receipt-only recovery is prohibited, and probe eligibility remains blocked.
The fixed approval artifact and both fixed roots are not treated as successful
provisioning output and must not be used to reconstruct a receipt.

The canonical FIX4 contract is
`docs/audits/STAGE_2_CNE_T_FIX4_PARTIAL_STATE_DISPOSITION_AND_RECOVERY_CONTRACT.md`.
Any future cleanup requires a separate exact-target authorization and must
validate paths, identities, volume, type, reparse, owner, ACL, attributes,
approval hash, inventories, absence of receipt/sentinel/diagnostic result,
absence of drift, and preserved Stage-T authorization before the first delete.
Cleanup is exact-only and non-recursive; partial failure stops with
`BLOCKED_PARTIAL_CLEANUP` and does not retry or recreate deleted objects.

Provisioner repair, reprovisioning, and Stage-T probe execution are separate
authorizations. `COMPLETE` is valid only after receipt publication,
validation, and cross-object identity/hash correlation. FIX4 adds no cleanup,
receipt writer, reprovisioning path, or production write behavior.

### Stage 2-CNE-T-CLEANUP exact partial-state cleanup

The separately authorized `PartialStateCleanup` mode is P2-only and accepts
only the fixed cleanup authorization identity. It derives every target from
the existing Stage-T fixed-path constants and accepts no caller path,
environment override, wildcard, recursive option, or retry.

Before its first deletion it validates the FIX4-recorded root identities,
volume, owner, ACL, attributes, no-reparse leaf and ancestry state, approval
schema and byte/canonical hashes, exact root inventories, parent inventory,
absence of provisioning and cleanup receipts, sentinel and diagnostic result,
and preserved Stage-T authorization. Each object is revalidated immediately
before its exact non-recursive removal.

The successful one-shot result removed the exact approval artifact and both
fixed roots, then created the separate receipt at
`C:\PalGuard-Lab\stage2-cne-t-cleanup-receipt.json`. It did not create a
provisioning receipt, retry provisioning, reserve the Stage-T sentinel, run a
probe, access retained Evidence, launch an Observer, call P2 Execute,
FinalizeEvidence, or publish a diagnostic result.

`PartialStateCleanupSelfTest` exercises the same fixed order against a
repository-external mock, including all destructive stop boundaries. The
production cleanup authorization is consumed and the cleanup must not be run
again. The next possible Stage is separately authorized offline provisioner
repair.
## Evidence contract

Each retained run contains these nine artifacts:

```text
run-manifest.json
environment.json
primitive-results.jsonl
handle-identity.jsonl
errors.jsonl
cleanup-result.json
leftovers.json
recovery-result.json
run-summary.json
```

P1 uses `palguard.p1.run-manifest/1`, `palguard.p1.evidence/1`, and
`palguard.p1.run-summary/1`. P1 Preflight requires an installed Python
application with the `jsonschema` and `referencing` modules; Execute uses its
Draft 2020-12 validator and resolves the manifest schema through a local-only
registry. The controller does not install or update those modules. The observer first records handle cleanup and
a transitional summary. After verified fixture/control cleanup and leftover
inspection, the controller atomically finalizes `executionSuccess`,
`allCasesSupported`, `cleanupState`, and `hostState`. The summary
hashes the other eight artifacts and is not self-hashed.

## Frozen build tuple

```text
Visual Studio Build Tools 2026 18.5.0
MSBuild 18.5.4.18101
MSVC 14.50.35717 / cl 19.50.35729.0
Windows SDK 10.0.26100.0
PlatformToolset v145
x64 / Release / C++20 / /MT /W4 /WX /SDL /utf-8
```

Build from the repository root:

```powershell
& 'C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\MSBuild\Current\Bin\amd64\MSBuild.exe' `
  'prototype\windows-primitive-p0\p0_observer.vcxproj' `
  /m:1 /t:Rebuild /p:Configuration=Release /p:Platform=x64 `
  /p:PlatformToolset=v145 /p:VCToolsVersion=14.50.35717 `
  /p:WindowsTargetPlatformVersion=10.0.26100.0 `
  /p:RunPostBuildEvent=Never /restore:false /warnAsError `
  /bl:'tmp\windows-primitive-p0-build\logs\p1-release.binlog'
```

Build output, logs, binaries, fixtures, and Evidence remain outside Git.
Static Containment remains active and no later phase is automatic.

## Stage 2-CNE-T-PROVISION-FIX1 — offline provisioner repair

FIX1 adds the mock-only offline provisioner at
prototype/windows-primitive-p0/lab/Invoke-P2OfflineProvisioner.ps1. It
normalizes empty, scalar, and array PowerShell results before count/index use,
records a fixed provisioning phase and operation before each operation, and
keeps primary provisioning failure separate from telemetry failure.

The receipt contract is fail-closed: approval publication is not completion.
The mock may report COMPLETE only after receipt temporary write, atomic publish,
readback, validation, and cross-artifact identity/hash/inventory correlation.
Receipt or telemetry failures preserve BLOCKED_PARTIAL_PROVISIONING and do not
retry, clean up, roll back, consume Stage-T authorization, or enter diagnostic
execution.

Run the repository-external offline validation with:

~~~powershell
& "$PSScriptRoot\Invoke-P2OfflineProvisioner.ps1" -ProvisionerMode SelfTest
~~~

This SelfTest is compatible with Windows PowerShell 5.1 and PowerShell 7,
creates only temporary mock workspaces, removes them after each case, and does
not access fixed PalGuard roots, retained Evidence, Palworld, Steam, save data,
or user data.

### Stage 2-CNE-T approval compatibility FIX1 — Route B

The existing reprovisioning approval and receipt retain their fixed leaves and
exact schemas: the 38-field approval is under the authorization root and the
30-field receipt is `C:\PalGuard-Lab\stage2-cne-t-provisioning-receipt.json`.
Stage-T diagnostic preflight uses dedicated leaves under the same fixed roots:
the 28-field diagnostic approval ends in
`stage-2-cne-t-diagnostic.approval.json`, the 20-field diagnostic receipt is
`C:\PalGuard-Lab\stage2-cne-t-diagnostic-receipt.json`, and the diagnostic
sentinel/result also use dedicated names. The diagnostic validator never
passes the reprovisioning approval through its exact-property gate.

Stage-T first validates the existing reprovisioning approval/receipt as a
historical prerequisite, then validates the dedicated diagnostic approval and
receipt, root inventories, and sentinel/result absence. The collision case is
covered by the repository-external `DiagnosticSelfTest`; it blocks when the
dedicated diagnostic approval is absent. This compatibility repair adds no
fixed-root writer, runtime issuance, probe, cleanup, or diagnostic publisher.

### Stage 2-CNE-T authorization artifact contract FIX1

FIX1 defines the dedicated offline authorization artifact required before the
Stage-T diagnostic pre-execution gate. It is separate from the existing
reprovisioning authorization and from the unchanged 28-field diagnostic
approval. The exact contract is recorded in
`docs/contracts/STAGE_2_CNE_T_AUTHORIZATION_ARTIFACT_CONTRACT.md`.

The production authorization leaf is fixed and caller-independent:

```text
C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t-diagnostic.authorization.json
```

The artifact has exactly 26 properties. Its strict validator binds the fixed
Stage, operation, authorization kind, fresh lowercase UUID-v4 authorization
ID, fixed run ID, current caller SID, exact root/path identities, current
six-entry source manifest, exact UTC authorization window, and canonical
self-hash. `maximumExecutions` is exactly `1`; Observer, P2 Execute,
FinalizeEvidence, and destination Publish are all strictly `false`.

The existing approval schema is not widened. Its validator correlates existing
identity, owner, Stage, operation, execution-limit, path, and root-identity
fields to the new authorization artifact. Stage-T authorization consumption
is recorded immediately before the sentinel `CreateNew`; marker failure leaves
the authorization consumed and prohibits retry or reset.

`DiagnosticSelfTest` covers the 26-field contract with 34 authorization checks
and creates only repository-external temporary mock artifacts. The production
context remains writer-free: FIX1 issues no authorization or approval, runs no
probe, creates no fixed sentinel, and performs no real-environment write.
The next gate is an independent Stage-T authorization-contract review.

## Stage 2-CNE-T-PROVISION-FIX2 — production provisioner integration

The P2 CLI now has two explicit provisioning modes:

```powershell
# Repository-external production-call-graph validation only.
& "$PSScriptRoot\Invoke-P0SyntheticLab.ps1" -Mode ProvisioningSelfTest -Phase P2

# Production entry. Do not execute without the separately reviewed fixed
# authorization artifact and a later explicit reprovisioning authorization.
& "$PSScriptRoot\Invoke-P0SyntheticLab.ps1" -Mode FixedRootProvisioning -Phase P2
```

`Invoke-P2OfflineProvisioner.ps1` is an executable SelfTest wrapper. The P2
controller does not dot-source it; it imports only the function-only private
`Invoke-P2ProvisioningCore.ps1`. This preserves the caller's requested mode and
prevents generic `Mode`, `Stage`, `RunId`, `Operation`, `Result`, `Context`, and
`Error` values in a parent CLI scope from being overwritten.

The production entry has no path, Run ID, operation, or test-context parameters.
It fixes the Stage-T roots and artifacts plus these provisioning controls:

```text
Authorization artifact: C:\PalGuard-Lab\stage2-cne-t-provisioning-authorization.json
Execution marker:       C:\PalGuard-Lab\stage2-cne-t-provisioning-execution.json
Failure telemetry:      C:\PalGuard-Lab\stage2-cne-t-provisioning-failure.json
Authorization identity: PALGUARD-STAGE-2-CNE-T-PROVISION-FIX2-ONE-SHOT
Maximum invocations:    1
```

Authorization validation and target absence precede execution-marker creation.
The marker is the first provisioning write and permanently prevents retry even
when a later phase fails. The core then creates and validates the two fixed
roots, builds the full Stage-T approval, validates it before and after
same-directory atomic publication, builds the canonical provisioning receipt,
validates it before and after publication, cross-correlates all identities and
hashes, and only then records `COMPLETE`.

Failure telemetry refreshes identities, inventories, remaining objects, and
temporary artifacts before serialization. A telemetry serialization or write
failure is preserved separately and never replaces the primary provisioning
failure. Production failures do not retry, automatically clean up, roll back,
run the diagnostic probe, consume Stage-T probe authorization, start Observer,
call P2 Execute, finalize Evidence, or publish a diagnostic result.

FIX2 validation is mock-only and repository-external. It does not create the
fixed authorization artifact, execution marker, roots, approval, or receipt,
and it does not authorize or perform reprovisioning.

## Stage 2-CNE-T-PROVISION-FIX3 — primary failure preservation

FIX3 protects the complete failure-telemetry sequence as one secondary-failure
boundary: identity and inventory refresh, remaining-object and temporary
artifact capture, snapshot construction, serialization, and write. A failure
at any of these stages is returned in telemetryFailure with the exact REFRESH,
SNAPSHOT, SERIALIZE, or WRITE classification and never replaces or escapes over
the original provisioning failure.

Refresh completion flags distinguish acquired empty values from values that
were not acquired. The structured failure result includes the primary failure,
best available telemetry failure, complete/partial/unavailable failure state,
no retry, and no automatic cleanup. A combined regression also preserves both
the original refresh failure and telemetry-failure capture failure.

ProvisioningSelfTest exercises all FIX3 failures against repository-external
temporary workspaces under both Windows PowerShell 5.1 and PowerShell 7. FIX3
does not change the production entry, authorization, one-shot marker, approval
or receipt schemas, atomic publish, cleanup, diagnostic, or Stage-T execution
routes, and it does not authorize real reprovisioning.
## Stage 2-CNE-T-PROVISION-FIX4 — fail-closed failure-state enumeration

FIX4 changes only the B7 failure completion contract. Failure-state refresh
enumeration for authorization-root inventory, result-root inventory,
remaining objects, and temporary artifacts now uses terminating errors. Each
completion flag remains `false` until enumeration, explicit array
normalization, captured-value assignment, and hashing where applicable have
all succeeded.

An empty directory is recorded as `[]` with its completion flag `true`.
Enumeration failure is returned as a secondary `REFRESH` failure with the flag
`false`; it cannot be converted into an empty success or replace the original
receiptPublish failure. Structured results expose a top-level boolean
`complete`: failure returns `success=false`, `complete=false`, and success
returns both values `true` only after receipt validation and cross-artifact
correlation.

`ProvisioningSelfTest` covers empty, one-entry, and multiple-entry inventories,
all four enumeration failure sites, all existing secondary failure stages, and
the successful production-path mock under PowerShell 7 and Windows PowerShell
5.1. It remains repository-external and does not authorize or perform fixed-root
provisioning, cleanup, the Stage-T probe, or retained Evidence access.

## Stage 2-CNE-T-REPROVISION — authorization contract blocker

The separately authorized one-shot reprovisioning Stage did not invoke
`FixedRootProvisioning`. Read-only preflight found the cleanup receipt valid,
all fixed provisioning targets absent, and the fixed parent/run boundary valid.
The focused offline gate passed under PowerShell 7 and Windows PowerShell 5.1.

The production authorization contract remains fixed to:

```text
Stage: Stage 2-CNE-T-PROVISION-FIX2
Authorization identity: PALGUARD-STAGE-2-CNE-T-PROVISION-FIX2-ONE-SHOT
Exact authorization fields: no sourceManifestHash or authorization timestamp
```

The required new `Stage 2-CNE-T-REPROVISION` authorization therefore cannot be
constructed without changing source/schema, applying a caller/runtime override,
or inventing an unapproved artifact path. All are prohibited in this Stage.
The result is `BLOCKED_REPROVISIONING_AUTHORIZATION_CONTRACT` with production
invocation count 0, no authorization consumption, no execution marker, no fixed
roots or artifacts, no retry, and no Stage-T probe. See
`docs/audits/STAGE_2_CNE_T_REPROVISION_RESULT.md`.

## Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX1 — offline authorization contract

The fixed production provisioning path now uses the dedicated reprovisioning
identity `Stage 2-CNE-T-REPROVISION` /
`FIXED_ROOT_ONE_SHOT_REPROVISIONING` /
`STAGE_2_CNE_T_REPROVISION_ONE_SHOT_V1`. The Stage-T diagnostic probe retains
its separate diagnostic operation.

The production entry remains zero-argument. It creates its fixed context and
internally resolves the repository source root and UTC validation time. There
is no script-global, environment, caller-context, source-root, clock, or mock
override. Repository-external tests call the shared core directly with an
explicit fixture source root and clock.

The strict authorization gate validates the exact schema and property order,
duplicate-free JSON, lowercase UUID-v4 authorization ID, expected caller SID,
exact false capability flags, fixed paths, exact UTC authorization window,
canonical authorization hash, raw authorization file hash, and the exact
six-file source manifest. It recalculates that manifest immediately before the
marker phase.

Authorization is consumed in memory immediately before exactly one execution-
marker `CreateNew` attempt. Marker creation failure returns
`BLOCKED_PARTIAL_REPROVISIONING_NO_DURABLE_MARKER` with consumed state and no
retry or alternate write. Marker, approval, and receipt readback strictly bind
authorization, manifest, timestamps, raw file hashes, canonical hashes, roots,
volume, security, inventory, approval hash, and receipt self-hash.

`ProvisioningSelfTest` covers 116 repository-external cases under PowerShell 7
and Windows PowerShell 5.1. No real reprovisioning, authorization issuance,
fixed-root creation, Stage-T probe, retained Evidence access, or Palworld,
Steam, mod, save, or user-data access is authorized by this implementation.
See `docs/audits/STAGE_2_CNE_T_REPROVISION_AUTH_CONTRACT_FIX1.md`.

## Stage 2-CNE-T-REPROVISION-AUTH-CONTRACT-FIX2 — blocker closure

FIX2 closes the REVIEW1 findings without changing the production/mock
boundary, issuing authorization, or invoking the fixed production path.

`Assert-P2ProvisioningExactInteger` checks the CLR type returned after JSON
conversion before comparing values. It accepts only integral primitive types
and rejects strings, floating values, exponent notation, booleans, null,
arrays, and objects for both `sourceManifestEntryCount` and
`maximumExecutions`. The same local helper also protects the other one-shot
invocation counters.

Fixed-target absence no longer relies on `Test-Path`. The core opens each
canonical fixed parent through the existing no-follow helper, enumerates it
with terminating errors, compares exact child names using ordinal
case-insensitive matching, and inspects any matching entry with the existing
handle-bound no-follow identity/reparse primitive. Regular files, directories,
existing and dangling symlinks, junctions, unknown reparses, ambiguous names,
parent enumeration failures, and leaf inspection failures all block before
authorization consumption. The inventory includes the evidence root gate,
authorization/result roots, approval, receipt, execution marker, Stage-T
sentinel, diagnostic result, telemetry, and known temporary artifacts.

The phase trace is now authorization validation before fixed-context and target
validation, followed by offline gates, source-manifest recalculation, and the
single marker attempt. Manifest recalculation remains immediately before the
marker phase.

The repository-external `ProvisioningSelfTest` and offline wrapper self-test
cover 142 cases under both PowerShell 7 and Windows PowerShell 5.1, including
the strict JSON integer matrix, regular and reparse target fixtures, and
evidence-root reparse rejection. The focused Node containment tests cover the
contract statically and by direct import. No fixed production root, runtime
authorization, execution marker, approval, receipt, cleanup, retry, Stage-T
probe, or retained Evidence was accessed.

See `docs/audits/STAGE_2_CNE_T_REPROVISION_AUTH_CONTRACT_FIX2.md`.
