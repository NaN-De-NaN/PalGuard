# Stage 2-CNE-T-PROVISION-AUDIT

Result: BLOCKED_RECEIPT_ROOT_CAUSE_UNVERIFIED

This read-only audit found the fixed authorization and result roots consistent
with the recorded partial provisioning state: the authorization root contains
exactly the fixed approval artifact and the result root is empty. Root identity,
volume identity, owner SID, ACL, attributes, no-reparse ancestry, approval
field set, file SHA-256, and canonical approval SHA-256 all match the approved
snapshot. The canonical receipt path is absent; the Stage-T sentinel and
diagnostic result are absent.

The available result record identifies a PowerShell 7 empty-directory
read-only `.Count` check on a scalar empty pipeline after approval publish and
before receipt publish. The exact exception type/message, stack, native/Win32
error, exact failing call, temporary receipt path, and atomic receipt-publish
trace are not preserved and are not inferred. Therefore receipt-only recovery
is blocked under the contract.

```text
Stage: Stage 2-CNE-T-PROVISION-AUDIT
Provisioning Retried: NO
Receipt Created: NO
Roots Modified: NONE
Probe Executed: NO
Sentinel Created: NO
Diagnostic Result Written: NO
Evidence Modified: NONE
Stage-T Authorization Consumed: NO
PowerShell 7/5.1 parse: PASS
Direct fixed containment/inventory/identity/security/hash checks: PASS
Node containment runner: BASELINE BLOCKED - spawn EPERM before test execution
```

Next gate: obtain primary provisioning failure telemetry or use a separately
approved invalidation/recovery Stage. Do not create a receipt, retry
provisioning, access retained Evidence, or run the Stage-T probe.

## Evidence detail

Canonical receipt path: C:\PalGuard-Lab\stage2-cne-t-provisioning-receipt.json;
no current temporary receipt candidate was observed and its historical name is
UNVERIFIED. Live volume identity is 6a5a79085a78d275; authorization and result
FILE_ID_128 values are respectively
b7a10000000029040000000000000000 and
44ab00000000ab000000000000000000. Owner SID is
S-1-5-21-4258105375-1130630614-10895288-1002, attributes are 16, and no
reparse leaf or ancestry was observed. The approval file SHA-256 is
55c280e3fc1070d110a36f777fc4587dabe75f942299968aea52f12bbd275464; its
canonical SHA-256 is
1205c92a99f276d496b859233bf9055c6b4f117407723ea3f5fd4130bbbdcd7c.

ACL SDDL for both roots:
O:S-1-5-21-4258105375-1130630614-10895288-1002G:S-1-5-21-4258105375-1130630614-10895288-1002D:AI(A;OICIID;FA;;;BA)(A;OICIID;FA;;;SY)(A;OICIID;0x1200a9;;;BU)(A;ID;0x1301bf;;;AU)(A;OICIIOID;SDGXGWGR;;;AU)

Approval validation: UTF-8 without BOM PASS; exact field set 28/28 PASS;
Stage/Run ID/operation/one-shot grant constraints PASS; file and canonical
hash PASS. Current authorization inventory is exactly one approval artifact;
current result inventory is empty; sentinel, result, and receipt are absent.
Current inventories match the recorded post-provisioning state, but a complete
historical before/after comparison is UNVERIFIED because the receipt and
primary execution telemetry are absent. No ACL/access-denied, Controlled
Folder Access, or handle-conflict evidence was found.
