# Stage 2-CNE-T-CLEANUP — Exact Partial Provisioning State Cleanup Result

Date: 2026-08-06 (Asia/Tokyo)  
Stage: Stage 2-CNE-T-CLEANUP

## Result

```text
Result: COMPLETE
Decision: GO_OFFLINE_PROVISIONER_REPAIR_STAGE
Cleanup Authorization: GRANTED_ONCE_FOR_STAGE_2_CNE_T_CLEANUP / CONSUMED_ONCE
Cleanup Invocation Count: 1
Retry Invocations: 0
```

The one-shot cleanup removed only the three FIX4 contract-pinned partial-state
objects. The provisioning receipt was not created or reconstructed, the
provisioner was not retried, and the Stage-T diagnostic authorization remains
preserved and unconsumed.

## Canonical targets

```text
C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json
C:\PalGuard-Lab\stage2-cne-p2-authorizations
C:\PalGuard-Lab\stage2-cne-p2-diagnostics
```

The cleanup receipt was written separately at:

```text
C:\PalGuard-Lab\stage2-cne-t-cleanup-receipt.json
SHA-256: 7f3883ea3ed4568bf0c19b2be2f1e3eb26e5feb679067da0fef160cc12b89b5e
```

## Pre-cleanup validation

All fail-closed gates passed before the first deletion:

- cleanup authorization identity exact match and prior cleanup receipt absent;
- fixed canonical paths and fixed local volume exact match;
- authorization-root FILE_ID_128
  `b7a10000000029040000000000000000` exact match;
- result-root FILE_ID_128 `44ab00000000ab000000000000000000`
  exact match;
- volume identity `6a5a79085a78d275` exact match;
- owner SID, ACL SDDL, attributes, directory/file types, and no-reparse leaf or
  ancestry exact match;
- approval file SHA-256
  `55c280e3fc1070d110a36f777fc4587dabe75f942299968aea52f12bbd275464`
  and canonical SHA-256
  `1205c92a99f276d496b859233bf9055c6b4f117407723ea3f5fd4130bbbdcd7c`
  exact match;
- strict 28-field approval validation passed;
- authorization inventory contained only the exact approval artifact;
- result inventory was empty;
- provisioning receipt, Stage-T sentinel, and diagnostic result were absent;
- Stage-T probe had not executed and its authorization was unconsumed; and
- parent inventory contained only the recorded P0, P1, P2, authorization, and
  result entries.

The executing user SID was
`S-1-5-21-4258105375-1130630614-10895288-1002`. The approval artifact's
pre-delete FILE_ID_128 was `17e00000000058000000000000000000`.

## Cleanup execution

The exact fixed sequence completed once:

1. Captured the pre-cleanup identities and inventories.
2. Revalidated and deleted the exact approval artifact.
3. Verified the authorization root was empty.
4. Revalidated and removed the exact authorization root non-recursively.
5. Verified the result root was empty.
6. Revalidated and removed the exact result root non-recursively.
7. Verified final target absence and unchanged sibling inventory.
8. Created the separate cleanup receipt with create-new semantics.

```text
Approval Artifact Deleted: YES
Authorization Root Removed: YES
Result Root Removed: YES
Cleanup Receipt Created: YES
Remaining Objects: NONE
Unexpected Entries Deleted: NONE
```

## Post-cleanup validation

Fresh read-only validation after receipt creation confirmed:

```text
Approval Artifact: ABSENT
Authorization Root: ABSENT
Result Root: ABSENT
Provisioning Receipt: ABSENT
Stage-T Sentinel: ABSENT
Diagnostic Result: ABSENT
Cleanup Receipt: PRESENT_AND_PARSED
Stage-T Authorization: PRESERVED_UNCONSUMED
Unexpected Entries Deleted: NONE
```

The final direct parent inventory contains the unchanged P0, P1, and P2
directories plus the new fixed cleanup receipt. No retained Evidence content
was accessed by the production cleanup path; direct static containment also
confirmed that the cleanup controller contains no Observer, P2 Execute,
FinalizeEvidence, diagnostic publish, or Stage-T probe route.

## Offline validation

```text
PowerShell 7 parse: PASS
Windows PowerShell 5.1 parse: PASS
PowerShell 7 repository-external cleanup mock: PASS
Windows PowerShell 5.1 repository-external cleanup mock: PASS
FIX4 25-branch plan validator: PASS
Cleanup static containment tests: PASS
P2 diagnostic receipt/containment regression tests: PASS
Direct-import Node tests: 10 PASS / 0 FAIL
git diff --check: PASS
```

The ordinary Node test runner's `spawn EPERM` remains a known baseline before
test-file execution. The established direct-import validation path passed.

## Safety record

```text
Provisioning Retried: NO
Provisioning Receipt Created: NO
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Modified: NONE
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Real Environment Writes: EXACT PARTIAL-STATE CLEANUP ONLY
Stage 2-CNE-T Authorization Consumed: NO
Save Data Touched: NO
Palworld / Steam / MOD / User Data Accessed: NO
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
```

## Next gate

Proceed only to a separately approved offline provisioner repair Stage. Do not
rerun cleanup, reconstruct a provisioning receipt, reprovision, or execute the
Stage-T probe from this result.

## Files

- `prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1`
- `prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1`
- `prototype/windows-primitive-p0/lab/Invoke-P2PartialStateCleanup.ps1`
- `tests/containment/stage2cne-t-cleanup-gate.test.mjs`
- `prototype/windows-primitive-p0/README.md`
- `PALGUARD_CURRENT_STATE.md`
- `docs/audits/STAGE_2_CNE_T_CLEANUP_RESULT.md`
