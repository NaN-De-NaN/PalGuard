# Stage 2-CNE-T-PROVISION - Provisioning Result

Date: 2026-08-04 (Asia/Tokyo)
Stage: Stage 2-CNE-T-PROVISION

## Result

```text
Result: BLOCKED_PARTIAL_PROVISIONING
Decision: STOP; DO NOT RETRY; DO NOT RUN STAGE-T PROBE
Provisioning Authorization: CONSUMED_ONCE
Provisioning Invocation Count: 1
Root Cause: PowerShell 7 empty-directory read-only check attempted .Count on a scalar empty pipeline result after approval publish.
```

The provisioning procedure started once. It created the two fixed directories
and the fixed approval artifact. A subsequent read-only validation failed
before the receipt publish. The partial state is preserved; no cleanup,
replacement, retry, or repair was attempted.

## Fixed paths and live state

```text
Parent: C:\PalGuard-Lab
Run Root: C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be
Evidence Root: C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be\evidence
Authorization Root: C:\PalGuard-Lab\stage2-cne-p2-authorizations
Result Root: C:\PalGuard-Lab\stage2-cne-p2-diagnostics
Approval: C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json
Receipt: C:\PalGuard-Lab\stage2-cne-t-provisioning-receipt.json - ABSENT
```

```text
Authorization Root Created: YES
Result Root Created: YES
Approval Artifact Created: YES
Provisioning Receipt Created: NO
Authorization Inventory: approval artifact only
Result Inventory: empty
Sentinel: ABSENT
Diagnostic Result: ABSENT
Approval Artifact File SHA-256: 55c280e3fc1070d110a36f777fc4587dabe75f942299968aea52f12bbd275464
Approval Artifact Canonical SHA-256: 1205c92a99f276d496b859233bf9055c6b4f117407723ea3f5fd4130bbbdcd7c
Volume: 6a5a79085a78d275
Owner SID: S-1-5-21-4258105375-1130630614-10895288-1002
Root Attributes: 16
```

The approval artifact passed the fixed Stage-T field, path, identity,
owner/ACL, attribute, exact-property, and canonical SHA-256 validation. The
controller fixed-context read-only preflight also passed after the partial
state was observed.

## Validation

```text
PowerShell 7 DiagnosticSelfTest: PASS - 43/43 mock-only cases
Windows PowerShell 5.1 DiagnosticSelfTest: PASS - 43/43 mock-only cases
PowerShell 7 parse: PASS
Windows PowerShell 5.1 parse: PASS
Node syntax check: PASS
git diff --check: PASS
Controller fixed read-only preflight: PASS
Node containment test runner: BASELINE BLOCKED - spawn EPERM before test execution
```

## Safety record

```text
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Modified: NONE
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Rollback: NOT ATTEMPTED; partial state preserved
Real Environment Writes: fixed authorization/result roots and fixed approval artifact only
Stage 2-CNE-T Authorization Consumed: NO
```

The provisioning authorization was consumed once; the independent Stage-T
probe authorization remains preserved and unconsumed. No Palworld, Steam, MOD,
save-data, or user-data path was accessed.

Next gate: focused manual review of the preserved partial provisioning state.
No provisioning retry or diagnostic probe is authorized by this result.
