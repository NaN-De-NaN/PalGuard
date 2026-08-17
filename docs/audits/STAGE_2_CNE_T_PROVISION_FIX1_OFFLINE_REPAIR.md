# Stage 2-CNE-T-PROVISION-FIX1 — Offline Provisioner Empty-Inventory and Failure-Telemetry Repair

Date: 2026-08-06 (Asia/Tokyo)

## Result

~~~text
Result: COMPLETE_OFFLINE
Decision: GO_FOCUSED_REPROVISIONING_REVIEW
Stage: Stage 2-CNE-T-PROVISION-FIX1
~~~

The suspected failure boundary was the PowerShell empty-directory pipeline result
being consumed as a scalar before Count evaluation. The repair adds an explicit
collection-normalization helper and applies @(...) around both directory
enumeration and injected function results. Empty, scalar, and array results
therefore have one count/hash contract under StrictMode.

The repaired entrypoint is
prototype/windows-primitive-p0/lab/Invoke-P2OfflineProvisioner.ps1. It is a
repository-external mock-only offline provisioner. It does not accept fixed
production paths and does not call the diagnostic production, Observer, Execute,
FinalizeEvidence, or retained-Evidence routes.

## Phase and completion contract

The fixed phases are:

~~~text
PREFLIGHT
AUTHORIZATION_VALIDATED
TARGET_ABSENCE_VALIDATED
AUTHORIZATION_ROOT_CREATE
AUTHORIZATION_ROOT_VALIDATE
RESULT_ROOT_CREATE
RESULT_ROOT_VALIDATE
APPROVAL_TEMP_WRITE
APPROVAL_PUBLISH
APPROVAL_READBACK
APPROVAL_VALIDATE
RECEIPT_BUILD
RECEIPT_TEMP_WRITE
RECEIPT_PUBLISH
RECEIPT_READBACK
RECEIPT_VALIDATE
CROSS_ARTIFACT_CORRELATION
COMPLETE
~~~

The phase and operation are set before each operation. COMPLETE is emitted only
after receipt in-memory build, temporary write, atomic mock publish, readback,
validation, and cross-artifact identity/hash/inventory correlation.

Receipt or completion failures return:

~~~text
Result: BLOCKED_PARTIAL_PROVISIONING
Retry: 0
Automatic cleanup: NO
Automatic rollback: NO
Stage authorization consumed: NO
~~~

## Failure telemetry

The failure record preserves primaryFailure and telemetryFailure separately.
It records stage, provisioning identity, timestamp, exact phase and operation,
exception type/message, PowerShell stack and invocation position, explicit native
error presence/code, temporary path and nonce, first-write state, root creation,
approval/receipt publish and readback state, atomic publish state, identities,
inventories, inventory hashes, remaining objects, and overall result.

Telemetry serialization or write failure cannot replace or rethrow over the
primary provisioning failure. Telemetry is written only inside the mock workspace
under a destination separate from authorization, result, and retained Evidence
locations.

## Offline validation

~~~text
PowerShell 7 parse: PASS
Windows PowerShell 5.1-compatible parse: PASS
Repository-external offline provisioner SelfTest: PASS; 32 checks
Collection cases: empty, single, multiple, null, scalar function, array function
Failure cases: all defined provisioning phases
Primary/telemetry separation: PASS
Native error present/absent recording: PASS
Receipt publish/readback/correlation gate: PASS
Valid completion ordering: PASS
Focused containment test: ADDED
~~~

The SelfTest creates only temporary mock objects and removes each mock workspace
after the case. No production root, approval artifact, provisioning receipt,
Stage-T authorization, diagnostic probe, sentinel, result, Observer, or retained
Evidence is used or modified.

## Safety and next gate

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
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Real Environment Writes: NONE
Stage 2-CNE-T Authorization Consumed: NO
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
Next Gate: FOCUSED_REPROVISIONING_REVIEW
~~~

This is an offline implementation result, not a reprovisioning result. A
separately authorized one-shot reprovisioning decision remains required.
