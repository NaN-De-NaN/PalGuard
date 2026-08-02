# Stage 2-CNE-R — P2 Diagnostic Probe Safety Blocker Fix

Date: 2026-08-02 (Asia/Tokyo)
Repository: NaN-De-NaN/PalGuard
Branch: feature/stage2cne-k-p2-handle-enumeration-e2e
Base: d9e119ffd78af10de68895293b42b16e20ee0d4c

## Decision

Stage 2-CNE-R is COMPLETE_OFFLINE. The Stage 2-CNE-Q decision remains
NO_GO_DIAGNOSTIC_PROBE. Diagnostic execution authorization remains
NOT GRANTED. Static Containment remains ACTIVE; Native Route and Production
Integration remain NONE / NOT GRANTED.

This change is limited to the two Q blockers:

1. Cleanup was previously reachable before post-operation inventory comparison.
2. The executable diagnostic surface did not enforce every fixed target and root
   independently of caller-supplied values.

## Blocker 1 — inventory and cleanup ordering

Invoke-P2DiagnosticMockAttempt now follows this order:

create, write, flush, close -> post-operation inventory -> pre/post comparison ->
drift classification -> cleanup eligibility -> conditional cleanup -> final
inventory -> final comparison -> result.

The comparison distinguishes EXPECTED_TEMP_ONLY, EXTERNAL_DRIFT,
INVENTORY_CAPTURE_FAILED, and IDENTITY_MISMATCH. Cleanup is allowed only when
the controller has the successful pre-inventory, exact expected temporary path,
matching object identity, fixed Evidence containment, no reparse point, no
external drift, no legacy temporary overlap, and no destination/unknown entry
overlap.

External drift, inventory capture failure, and identity mismatch leave the
temporary in place. They set cleanupAttempted=0, cleanupAllowed=0, and
cleanupCompleted=0; they do not retry, perform additional cleanup, or delete an
unknown entry. A final inventory mismatch blocks the result and never performs
a second cleanup. The result records cleanupAttempted, cleanupAllowed,
cleanupCompleted, cleanupSkipReason, preInventoryHash,
postOperationInventoryHash, finalInventoryHash, and externalDrift.

There is no unconditional cleanup in a finally block.

## Blocker 2 — fixed target and root enforcement

The production diagnostic entry point has no RunId, RunRoot, EvidenceRoot,
AuthorizationRoot, SentinelPath, ResultRoot, or ResultPath parameters. It creates
a fixed context from canonical script-scope constants and calls the fixed
validator before any temporary operation. The validator enforces:

- Run ID 4b832f1f25dc423496a656f0115758be
- run root C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be
- canonical Evidence, authorization, and result roots
- sentinel and result direct-child names
- root containment and object type
- reparse ancestry rejection
- shared volume identity
- inventory and approval consistency

The repository-external SelfTest uses an explicit mock context with mock=true.
The production validator rejects that context, and the production entry itself
remains blocked because diagnostic execution authorization is not granted.
Environment variables, current directory, configuration files, and caller
globals do not select production roots.

## Files and validation

Changed files:

- prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1
- tests/containment/p2-diagnostic-finalization-gate.test.mjs
- PALGUARD_CURRENT_STATE.md
- docs/audits/STAGE_2_CNE_R_P2_DIAGNOSTIC_PROBE_SAFETY_BLOCKER_FIX.md

Validation evidence:

- Windows PowerShell 5.1 parse: PASS
- PowerShell 7 parse: PASS
- existing focused diagnostic SelfTest: PASS, 24/24
- Stage R repository-external mock regression: PASS on PowerShell 7 and 5.1
- direct-import/static containment regression: PASS
- Node syntax check: PASS
- Node test runner: known baseline spawn EPERM
- P2 aggregate SelfTest: known baseline FINALIZATION_TEMP_HASH_MISMATCH before
  Stage R production entry; no production diagnostic operation was reached
- git diff --check: PASS

## Safety record

Target Evidence modified: NONE
Target inventory accessed: NONE
ACL modified: NONE
Attributes modified: NONE
Legacy temp modified: NONE
Real sentinel created: NONE
Diagnostic probe executed: NONE
P2 Execute: NONE
Observer executions: 0
Retained-run finalization: NONE
Publish invocations: 0
Root escape: NONE
Unknown entries deleted: NONE
Native Route: NONE
Production Integration: NONE
Real Environment Writes: NONE
Push: NONE
PR: NONE
Merge: NONE

## Next gate

Stage 2-CNE-S focused review of only these two blocker fixes. Diagnostic
execution authorization remains NOT GRANTED.

Unverified: a real retained-run diagnostic probe was not executed, and no
real sentinel or production root was written. The known Node runner EPERM and
pre-existing aggregate finalization hash-mismatch baseline remain outside this
Stage R fix.
