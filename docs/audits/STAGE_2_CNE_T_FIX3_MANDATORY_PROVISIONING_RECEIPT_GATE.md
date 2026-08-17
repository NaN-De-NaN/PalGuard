# Stage 2-CNE-T-FIX3 — Mandatory Provisioning Receipt Preflight Gate

Date: 2026-08-06 (Asia/Tokyo)  
Stage: Stage 2-CNE-T-FIX3

## Result

~~~
Result: COMPLETE_OFFLINE
Decision: GO_PARTIAL_STATE_DISPOSITION_CONTRACT
Stage 2-CNE-T-PROVISION: BLOCKED_PARTIAL_PROVISIONING
Stage 2-CNE-T-PROVISION-AUDIT: BLOCKED_RECEIPT_ROOT_CAUSE_UNVERIFIED
~~~

FIX3 closes the gap where the fixed roots and approval artifact existed but the
canonical provisioning receipt was absent while Stage-T production preflight
could still pass. The receipt is now a mandatory, fail-closed preflight gate.
FIX3 does not create or repair the receipt, roots, approval artifact, sentinel,
diagnostic result, or Evidence.

## Receipt contract

The production receipt path is fixed at:

~~~
C:\PalGuard-Lab\stage2-cne-t-provisioning-receipt.json
~~~

The narrow receipt contract is palguard.p2.cne-t.provisioning-receipt/1. The
validator rejects missing, non-regular, reparse, wrong-volume, oversized,
invalid-UTF-8, BOM, malformed, unknown-field, missing-field, identity, hash,
path, inventory, owner, ACL, attribute, approval-correlation, partial,
rollback, Stage, Run ID, operation, or provisioning-identity mismatches.

The receipt records fixed canonical paths, root identities, volume identities,
owner SIDs, ACL evidence, attributes, initial root inventories, approval-file
identity and byte/canonical hashes, a successful provisioning result with no
rollback or partial state, and its own identity/hash. The receipt hash covers
the canonical receipt object excluding only the hash field itself.

## Validation order

The production path is read-only and validates:

~~~
fixed context
-> fixed roots and ancestry
-> approval artifact
-> provisioning receipt
-> cross-artifact correlation and current inventories
-> sentinel/result absence
-> temporary diagnostic operation
~~~

Receipt validation is before sentinel reservation, temporary-file creation,
diagnostic-result creation, probe body, Observer, P2 Execute, finalization, and
publish. A receipt preflight failure returns without writing a result record.

## Mock SelfTest

The repository-external mock-only DiagnosticSelfTest passed with 66 cases,
including:

- valid receipt acceptance without probe or sentinel;
- absent, directory, malformed, unknown-field, reparse, wrong-canonical-path,
  partial, rollback, Stage, Run ID, operation, provisioning identity, root
  path, root identity, volume, owner, ACL, attribute, approval hash,
  inventory, and receipt-hash rejection;
- zero sentinel, temporary, result, Observer, Execute, FinalizeEvidence, and
  Publish side effects on preflight failure.

Mock receipt files were temporary test fixtures and were removed with their
temporary contexts. No production receipt was created.

## Current partial-state confirmation

A read-only invocation of the Stage-T production entry against the existing
fixed partial state returned:

~~~
BLOCKED_PROVISIONING_RECEIPT_ABSENT
~~~

The invocation did not create or modify any receipt, root, approval artifact,
sentinel, diagnostic result, or Evidence and did not execute the probe.

## Safety and next gate

~~~
Provisioning Retried: NO
Receipt Created: NO
Roots Modified: NONE
Approval Artifact Modified: NO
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
~~~

The next gate is a separately approved partial-state disposition contract.
Do not create a receipt, retry provisioning, or run the Stage-T probe.

## Files

- prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1
- tests/containment/p2-diagnostic-finalization-gate.test.mjs
- prototype/windows-primitive-p0/README.md
- PALGUARD_CURRENT_STATE.md