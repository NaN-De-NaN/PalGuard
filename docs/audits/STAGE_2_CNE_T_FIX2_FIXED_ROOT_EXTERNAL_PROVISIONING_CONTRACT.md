 # Stage 2-CNE-T-FIX2 — Fixed Root External Provisioning Contract

Date: 2026-08-04 (Asia/Tokyo)
Stage: Stage 2-CNE-T-FIX2

## Result

Result: COMPLETE_CONTRACT
Decision: GO_SEPARATE_FIXED_ROOT_PROVISIONING_STAGE
Stage 2-CNE-T Authorization Consumed: NO
Real Environment Writes: NONE

FIX2 fixes the ownership and authorization boundary for both fixed roots. It
does not provision roots, create an approval artifact, create a sentinel,
execute the probe, or access retained Evidence.

## 1. Provisioning owner and independent authorization

The provisioning owner is the user-authorized external operator. A separately
approved provisioning Stage authorizes that operator to create the exact roots,
produce the exact approval artifact, and write a receipt. The Stage-T
diagnostic controller is not the provisioning owner and has no provisioning
repair or fallback path.

Provisioning authorization and Stage-T probe authorization remain independent:

1. User authorizes the external provisioning Stage.
2. External operator provisions roots and approval artifact.
3. Operator records the receipt and performs read-only preflight.
4. Separate retained Stage-T authorization permits at most one probe.

Provisioning does not create the Stage-T sentinel and does not authorize
Observer, P2 Execute, FinalizeEvidence, or destination publish.

## 2. Canonical fixed paths

All paths are absolute, normalized, and compared with ordinal
case-insensitive equality. Caller arguments, environment variables, current
directory, mock roots, and alternate volumes are rejected.

| Item | Canonical value |
| --- | --- |
| Parent | C:\PalGuard-Lab |
| Run root | C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be |
| Evidence root | C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be\evidence |
| Authorization root | C:\PalGuard-Lab\stage2-cne-p2-authorizations |
| Result root | C:\PalGuard-Lab\stage2-cne-p2-diagnostics |
| Approval file | .p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json |
| Sentinel | .p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.sentinel |
| Result file | p2-diagnostic-result.json |

Authorization and result roots are direct children of the parent, outside the
run root, on the run root volume, and separate from retained Evidence. The
live constants are Get-P2DiagnosticFixedPaths, P2DiagnosticAuthorizationRoot,
P2DiagnosticResultRoot, and P2DiagnosticApprovalName.

## 3. Common root contract

The operator creates only the two exact directories. Each root and all
ancestry must be an ordinary directory with no symlink, junction, mount point,
or other reparse point; have exact normalized path and fixed local volume; and
expose readable no-follow identity, volume identity, owner SID, ACL SDDL, and
attributes.

The owner SID and complete ACL SDDL must equal the approved snapshot in the
approval artifact and receipt. The initial directory attributes and inventory
are evidence, not guessed defaults. Missing or unreadable identity evidence
fails closed as BLOCKED_PROVISIONING_IDENTITY_CONTRACT; missing or mismatched
owner/ACL evidence fails closed as BLOCKED_PROVISIONING_ACL_CONTRACT.

## 4. Authorization root and approval artifact

Before reservation, authorization root contains exactly the one fixed approval
file and no other entry. After reservation it may contain only that unchanged
file plus the controller-created sentinel. The controller never creates,
changes, replaces, or deletes the approval artifact.

The artifact is UTF-8 JSON without BOM, schema palguard.p2.cne-t.approval/1,
with no extra or missing fields. Exact fields:

schemaVersion, stage, runId, operation, maximumExecutions, observer,
p2Execute, finalizeEvidence, destinationPublish, approvalVersion,
authorizationIdentity, provisioningOwnerSid, authorizationRoot, resultRoot,
runRoot, evidenceRoot, approvalPath, sentinelPath, resultPath,
authorizationRootIdentity, resultRootIdentity, authorizationRootOwnerSid,
authorizationRootAclSddl, authorizationRootAttributes, resultRootOwnerSid,
resultRootAclSddl, resultRootAttributes, artifactSha256.

Required values:

stage = Stage 2-CNE-T
runId = 4b832f1f25dc423496a656f0115758be
operation = TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH
maximumExecutions = 1
observer = NOT GRANTED
p2Execute = NOT GRANTED
finalizeEvidence = NOT GRANTED
destinationPublish = NOT GRANTED

approvalVersion is an opaque approved version. authorizationIdentity is the
external issuer identity and provisioningOwnerSid is a Windows SID. The
artifact records exact paths, root identities, owner SIDs, ACL SDDL, and
attributes.

artifactSha256 is lowercase SHA-256 over the canonical compact JSON of every
field except artifactSha256, in field order, UTF-8 without BOM. The controller
recomputes it. The receipt independently records the exact approval-file byte
hash and file identity. Unknown fields, mismatches, reparse state, duplicate
entries, or unreadable evidence fail closed without deletion or replacement.

## 5. Result root contract

At preflight the result root must be an empty ordinary directory. The
controller may create only p2-diagnostic-result.json after the one-shot gates.
The existing temporary diagnostic file remains under fixed Evidence with the
run ID and 32-lowercase-hex nonce rule.

No other result-root file, fallback path, Evidence publish, cleanup, movement,
rename, or root deletion is allowed. Existing, partial, temporary, or unknown
result entries cause fail-closed refusal and are preserved.

## 6. Existing-root decisions

| State | Decision |
| --- | --- |
| Missing root | BLOCKED; no creation |
| File instead of directory | BLOCKED; no replacement |
| Reparse root or ancestry | BLOCKED; no traversal or repair |
| Wrong path, volume, or identity | BLOCKED; no fallback or reuse |
| Owner/ACL/attributes unavailable or wrong | BLOCKED_PROVISIONING_ACL_CONTRACT |
| Unknown authorization/result entry | BLOCKED; preserve entry |
| Correct unused roots | read-only preflight only |
| Prior receipt | evidence only; revalidate live roots |
| Prior sentinel/result/temporary artifact | BLOCKED; no reuse or cleanup |

Unknown, inconsistent, or previously used state means no deletion, no repair,
no reuse, and fail closed.

## 7. Provisioning receipt

The future provisioning Stage writes a receipt outside both roots and outside
retained Evidence. FIX2 does not create it. Minimum fields:

stage, provisioningAuthorizationIdentity, timestamp, executingUserSid,
canonicalPaths, rootIdentities, volumeIdentities, ownerSids, aclEvidence,
attributeEvidence, initialInventories, approvalArtifactSha256, result.

The receipt is evidence, not a Stage-T authorization token. Missing, malformed,
inconsistent, or changed receipt blocks the future provisioning Stage.

## 8. Read-only preflight and controller boundary

The production entry creates a fixed context only. It validates, in order:

1. Stage, Run ID, operation, and all fixed paths;
2. direct-child relationships and no-reparse ancestry;
3. directory type, no-follow identity, and same-volume identity;
4. root owner SID, ACL SDDL, and attributes;
5. exact approval artifact fields and hash;
6. authorization and result inventories without deletion;
7. one-shot reservation;
8. existing temporary probe path.

The production context has no root creation, approval writer, fallback, cleanup,
repair, or caller/environment override. Mock provisioning helpers are limited
to repository-external temporary SelfTest contexts.

## 9. Offline validation and safety

The focused repository-external mock SelfTest passes 43 cases, covering valid
preflight without probe invocation, missing roots with zero side effects,
wrong object types, path overrides, reparse leaf and ancestry, volume and root
identity mismatch, owner/ACL mismatch, approval Run ID/operation/Stage P/
maximum-executions/hash mismatch, unexpected entries preserved, one-shot
behavior, inventory drift, temporary failures, and zero Observer/Execute/
FinalizeEvidence/publish calls.

Expected FIX2 safety:

Authorization Root Created: NO
Result Root Created: NO
Approval Artifact Created: NO
Probe Executed: NO
Sentinel Created: NO
Result Written: NO
Evidence Modified: NONE
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Real Environment Writes: NONE
Stage 2-CNE-T Authorization Consumed: NO

No real fixed root, approval artifact, receipt, sentinel, result, retained
Evidence, Palworld path, Steam path, MOD path, save data, or user data was
accessed or modified by FIX2.

## 10. Next gate and non-scope

Next gate: a separately approved fixed-root provisioning Stage. It must stop
after receipt generation and read-only preflight; it must not run the probe.
Probe execution remains a later separately authorized one-shot Stage.

FIX2 does not provision roots, change ACLs or attributes, create receipts or
sentinels, execute probes, start an Observer, run P2 Execute, finalize Evidence,
publish, select a native route, access Palworld/Steam/MOD/save/user data, or
commit, push, create a PR, merge, or release.
