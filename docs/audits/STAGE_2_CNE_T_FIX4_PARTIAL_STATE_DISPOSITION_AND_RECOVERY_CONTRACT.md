# Stage 2-CNE-T-FIX4 — Partial Provisioning State Disposition and Recovery Contract

Date: 2026-08-06 (Asia/Tokyo)  
Stage: Stage 2-CNE-T-FIX4

## Result

```text
Result: COMPLETE_CONTRACT
Decision: GO_SEPARATE_EXACT_PARTIAL_STATE_CLEANUP_STAGE
Stage 2-CNE-T-FIX3: COMPLETE_OFFLINE
Stage 2-CNE-T-FIX4: COMPLETE_CONTRACT
```

The recorded state is an unusable partial provisioning state. A valid approval
artifact does not prove provisioning success when the mandatory receipt is
absent. This contract does not create a receipt, repair the state, execute
cleanup, retry provisioning, or run the Stage-T probe.

## 1. Fixed classification and current state

```text
Provisioning authorization: CONSUMED_ONCE
Authorization root: PRESENT_AND_VALIDATED
Result root: PRESENT_AND_VALIDATED
Approval artifact: PRESENT_AND_VALIDATED
Provisioning receipt: ABSENT
Stage-T read-only preflight: BLOCKED_PROVISIONING_RECEIPT_ABSENT
Stage-T probe authorization: PRESERVED_UNCONSUMED
Probe: NOT EXECUTED

Classification: INVALID_FOR_STAGE_T
Reusable: NO
Receipt-only recovery: PROHIBITED
Probe eligibility: BLOCKED
Automatic repair: PROHIBITED
Automatic cleanup: PROHIBITED
```

The classification is a disposition of the whole provisioning attempt, not a
claim that either root or the approval artifact is corrupt. The existing roots
and artifact are not reusable as a successful provisioning result and must not
be used to reconstruct a receipt.

The recorded approval snapshot is the only source for future exact identity
comparison. Its current read-only evidence records volume identity
`6a5a79085a78d275`, authorization-root FILE_ID_128
`b7a10000000029040000000000000000`, result-root FILE_ID_128
`44ab00000000ab000000000000000000`, owner SID
`S-1-5-21-4258105375-1130630614-10895288-1002`, attributes `16`, no reparse
leaf or ancestry, approval file SHA-256
`55c280e3fc1070d110a36f777fc4587dabe75f942299968aea52f12bbd275464`, and
approval canonical SHA-256
`1205c92a99f276d496b859233bf9055c6b4f117407723ea3f5fd4130bbbdcd7c`.
These values are evidence for exact matching, not permission to mutate the
live objects.

## 2. Recovery disposition

The only permitted recovery proposal is a sequence of independently approved
stages:

```text
Partial-state contract
  -> separately authorized exact cleanup
  -> offline provisioning implementation repair
  -> focused offline validation
  -> separately authorized one-shot reprovisioning
  -> independent read-only preflight
  -> Stage-T one-shot probe
```

If exact ownership, identity, boundary, or sequencing cannot be established,
the disposition is `NO_GO_STAGE_T_RECOVERY`. No inference from the current
roots, approval artifact, or suspected exception may replace missing
provisioning telemetry.

## 3. Exact cleanup ownership and targets

Cleanup, if authorized by a later Stage, is owned by an exact cleanup operator
under a new authorization. The fixed target set is derived by exact agreement
between FIX2, the provisioning result, the partial-state audit, and a fresh
read-only identity capture:

```text
C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json
C:\PalGuard-Lab\stage2-cne-p2-authorizations
C:\PalGuard-Lab\stage2-cne-p2-diagnostics
```

The first entry is the fixed approval artifact; the latter two are the fixed
authorization and result roots. The receipt is absent and is not a cleanup
target. Parent directories, siblings, retained Evidence, legacy temporary
artifacts, sentinels, diagnostic results, unknown files, and objects whose
identity cannot be proven are never targets.

## 4. Cleanup preconditions

Before the first deletion, a future cleanup Stage must prove every item below.
An unknown, unavailable, mismatched, or newly drifted item permits zero
deletions and stops the Stage:

```text
canonical path exact match
recorded root identity exact match
current root identity exact match
volume identity exact match
directory/file type exact match
reparse leaf absent
reparse ancestry absent
owner SID exact match
ACL exact match
attributes exact match
approval artifact SHA-256 exact match
authorization root inventory contains exactly the approval artifact
result root inventory is empty
receipt absent
sentinel absent
diagnostic result absent
external drift absent
unexpected entry absent
Stage-T probe not executed
Stage-T authorization unconsumed
```

Caller-supplied paths, environment overrides, current-directory resolution,
wildcards, recursive options, and automatic target discovery are rejected.

## 5. Cleanup order and failure contract

The later cleanup plan is fixed to this order:

```text
1. Read-only pre-inventory and identity capture
2. Delete the exact approval artifact
3. Verify the authorization root is empty
4. Remove the exact authorization root directory
5. Verify the result root is empty
6. Remove the exact result root directory
7. Read-only final inventory
8. Write a cleanup receipt to a separate PalGuard-owned location
```

The plan contains no recursive deletion, wildcard, parent-directory removal,
automatic discovery, retry, or cleanup after a final-inventory mismatch. If
approval deletion succeeds but the authorization root is not empty, the Stage
stops and does not remove that root. If authorization-root removal fails, it
does not proceed to the result root. If any partial cleanup failure occurs,
additional deletion stops, remaining objects are retained, completed and
remaining state is recorded accurately, and the result is
`BLOCKED_PARTIAL_CLEANUP`. Deleted objects are not recreated for rollback.

The cleanup receipt is separate from retained Evidence and is not written by
FIX4.

## 6. Provisioner repair and telemetry contract

Before any reprovisioning authorization can be considered, the provisioner
must be repaired and validated offline. At minimum it must:

- normalize every PowerShell single object, empty collection, and array to an
  explicit array before evaluating `.Count`;
- normalize empty directory inventories with `@(...)`;
- record the exact phase and failing operation after approval publication;
- record exception type, message, stack, PowerShell invocation information,
  native/Win32 error code when available, temporary path, and nonce;
- record atomic-publish start and completion, root and approval identities,
  inventory hashes, first-write reached, receipt-publish reached, and a
  completion marker; and
- write telemetry to a fixed location separate from both the fixed roots and
  retained Evidence.

Telemetry failure is not provisioning success. It must fail closed and must not
turn a partial result into `COMPLETE`.

## 7. Provisioning completion order

The repaired provisioner may mark completion only after this sequence succeeds:

```text
Validate authorization
  -> Validate target absence
  -> Create roots
  -> Validate roots
  -> Create and publish approval artifact
  -> Validate approval artifact
  -> Create and publish provisioning receipt
  -> Validate receipt
  -> Cross-correlate all identities and hashes
  -> Mark provisioning COMPLETE
```

`COMPLETE` must never be recorded before receipt publication and validation.

## 8. Independent authorization boundaries

The following authorizations are independent and one cannot consume, alter, or
reissue another:

```text
A. Exact partial-state cleanup authorization
B. Offline provisioner repair authorization
C. One-shot reprovisioning authorization
D. Stage-T one-shot diagnostic probe authorization
```

FIX4 preserves D as `PRESERVED_UNCONSUMED`. A-C are not granted by this
contract. Cleanup does not authorize repair, repair does not authorize
reprovisioning, and reprovisioning does not authorize the probe.

## 9. Offline mock validation contract

The repository-external mock validator is a plan validator only. It generates
no production cleanup operation and performs no deletion. It verifies that the
valid exact state produces the fixed eight-step plan and that each of the
following conditions produces zero planned deletions or stops at the specified
failure boundary:

```text
1. valid exact partial state -> plan is generatable
2. approval hash mismatch -> zero deletions
3. root identity mismatch -> zero deletions
4. volume identity mismatch -> zero deletions
5. owner mismatch -> zero deletions
6. ACL mismatch -> zero deletions
7. attributes mismatch -> zero deletions
8. reparse leaf -> zero deletions
9. reparse ancestry -> zero deletions
10. unexpected authorization entry -> zero deletions
11. non-empty result root -> zero deletions
12. receipt exists -> zero deletions
13. sentinel exists -> zero deletions
14. diagnostic result exists -> zero deletions
15. external drift -> zero deletions
16. wrong canonical path -> zero deletions
17. caller/environment override -> zero deletions
18. wildcard/recursive request -> zero deletions
19. approval deletion -> authorization inventory verification is next
20. non-empty authorization directory -> root removal is refused
21. approval deletion failure -> root removal is not attempted
22. authorization-root removal failure -> result-root removal is not attempted
23. final inventory mismatch -> no additional cleanup
24. partial cleanup failure -> retry invocation count remains zero
25. Stage-T authorization -> remains unconsumed
```

The mock is repository-external and is removed after validation. It does not
invoke `Invoke-P2DiagnosticProductionAttempt`, create a receipt, reserve a
sentinel, start an Observer, call P2 Execute, finalize Evidence, publish a
diagnostic result, or access retained Evidence.

## 10. Completion and safety record

```text
Cleanup Executed: NO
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
Static Containment: ACTIVE
Native Route: NONE
Production Integration: NOT GRANTED
```

FIX4 changes only the contract, current-state record, prototype boundary
summary, and offline mock validation. No real root, approval artifact, receipt
path, retained Evidence, Palworld path, Steam path, save data, game file, or
user data is written.

## Files

- `docs/audits/STAGE_2_CNE_T_FIX4_PARTIAL_STATE_DISPOSITION_AND_RECOVERY_CONTRACT.md`
- `PALGUARD_CURRENT_STATE.md`
- `prototype/windows-primitive-p0/README.md`
- `tests/containment/stage2cne-t-fix4-contract.test.mjs`
