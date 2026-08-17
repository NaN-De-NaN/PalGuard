# Stage 2-CNE-T-REPROVISION-AUTHORIZATION-ISSUE1

Date: 2026-08-10 (Asia/Tokyo)  
Mode: EXECUTE  
Stage: Stage 2-CNE-T-REPROVISION-AUTHORIZATION-ISSUE1

## Result

```text
Result: COMPLETE
Stage: Stage 2-CNE-T-REPROVISION-AUTHORIZATION-ISSUE1
Decision: GO_ONE_SHOT_REPROVISIONING
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Offline Validation: PASS
Source Manifest Paths: 6 fixed repository-relative files
Source Manifest Entries: 6/6 current and matched
Source Manifest Canonical SHA-256: 8cb15d8ad22327ba4b18353ed3f081018ff7d88c5b146995799b4d91d0f7ab3b
Authorization ID: stage2-cne-t-reprovision:8a385c02-06e8-426d-815d-f07e4231f953
Authorized At UTC: 2026-08-09T17:40:47.3595088Z
Expires At UTC: 2026-08-10T17:40:47.3595088Z
Authorization Window: VALID — exactly 24 hours
Authorization Fixed Path: C:\PalGuard-Lab\stage2-cne-t-provisioning-authorization.json
Authorization Parent Validation: PASS — fixed canonical parent, local approved volume, no reparse ancestry
Authorization Leaf Pre-State: ABSENT
Authorization Publish Attempts: 1
Authorization Artifact: PRESENT_AND_VALID
Authorization File SHA-256: 96a49a6da0c20cbbae3bcaf9c7ce9c5871d6eddf92d4a0f162e4e5334d61241e
Authorization Canonical SHA-256: c70275b16c0a5f4c05df9fc247a0da77ac1e2e9cd93b34e2ba81abac323b8d16
Readback Validation: PASS — exact bytes, strict object, identity, caller SID, paths, hashes, timestamps, scope, and manifest
Post-Publish Source Manifest: CURRENT
Source Manifest Correlation: MATCHED
Authorization Consumed: NO
Production Invocation Count: 0
Execution Marker: ABSENT
Authorization Root: ABSENT
Result Root: ABSENT
Approval Artifact: ABSENT
Provisioning Receipt: ABSENT
Cleanup Executed: NO
Retry Executed: NO
Probe Executed: NO
Observer Executions: 0
P2 Execute Invocations: 0
FinalizeEvidence Invocations: 0
Publish Invocations: 0
Retained Evidence Accessed: NO
Files: fixed authorization artifact; issuance audit; PALGUARD_CURRENT_STATE.md
Git: NOT STAGED; NOT COMMITTED; NOT PUSHED; NO PR; NO MERGE
Safety: STATIC CONTAINMENT ACTIVE; PRODUCTION ENTRY NOT INVOKED
Unverified: PRODUCTION REPROVISIONING — OUT OF SCOPE AND NOT EXECUTED
Real Environment Writes: FIXED LAB AUTHORIZATION ARTIFACT ONLY
Reprovisioning Authorization: ISSUED_FRESH_UNCONSUMED
Stage-T Authorization: PRESERVED_UNCONSUMED
Next Gate: Stage 2-CNE-T-REPROVISION
```

## Authorization evidence

The authorization was issued only after the required frozen-HEAD, dirty-
baseline, offline-validation, fixed-context, target-absence, manifest, caller-
SID, local-volume, no-reparse, and authorization-leaf-absence gates passed.
The Stage brief supplied the newer explicit REVIEW2 result:
`GO_FRESH_ONE_SHOT_REPROVISIONING_AUTHORIZATION` with `BLOCKER: 0`; no separate
REVIEW2 audit file was present in the worktree.

The fixed parent identity at issuance was:

```text
volumeSerialNumber: 6a5a79085a78d275
fileId128: 3ab1060000008d000000000000000000
expectedCallerSid: S-1-5-21-4258105375-1130630614-10895288-1002
```

The published authorization file identity was:

```text
volumeSerialNumber: 6a5a79085a78d275
fileId128: fa4b04000000de000000000000000000
```

The issuer generated one lowercase UUID-v4 authorization ID, built the exact
24-hour authorization window, and used the repository contract's ordered
canonical-object and SHA-256 functions. Immediately before the only publish
attempt it recalculated the complete manifest and matched it to both the
Stage-start manifest and the artifact. Publication used `CreateNew`, flushed
and closed the stream, and did not expose an overwrite, alternate-path, retry,
repair, or cleanup branch.

## Source manifest

```text
prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1
75e6a54a6f804d356688023fc22853843ad1adb1a1a873007ce0f43dbfa48de7

prototype/windows-primitive-p0/lab/Invoke-P1SyntheticLab.ps1
1641bd8eb32b76f04a5be7dedc1413701cb198d0f48886425ed325ea53412d3d

prototype/windows-primitive-p0/lab/Invoke-P2OfflineProvisioner.ps1
3ae4c81c4ada76efa0efe7fad67df9f46256e142c81976784bfcca3abb33f936

prototype/windows-primitive-p0/lab/Invoke-P2PartialStateCleanup.ps1
2d86a0f6930885acd700fbcc449b90624a1a6ea62d659641f218fffab4547135

prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1
571128c92fa6e17ebf069346598a4008e0f6abd60e8507456c5ec775f348e250

prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1
531cd0cc72a6a6ab4bb4dbedc1a220f4c11f96c55c4fa33b04781ae95416d9c6
```

Manifest version is `PALGUARD_STAGE_2_CNE_T_SOURCE_MANIFEST_V1`, algorithm is
`SHA-256`, and the canonical manifest hash is
`8cb15d8ad22327ba4b18353ed3f081018ff7d88c5b146995799b4d91d0f7ab3b`.

## Offline validation

```text
PowerShell 7 parse: PASS — 3/3 files, 0 errors
Windows PowerShell 5.1 parse: PASS — 3/3 files, 0 errors
PowerShell 7 ProvisioningSelfTest: PASS — 142/142; real writes NONE
Windows PowerShell 5.1 ProvisioningSelfTest: PASS — 142/142; real writes NONE
PowerShell 7 wrapper SelfTest: PASS — 142/142; real writes NONE
Windows PowerShell 5.1 wrapper SelfTest: PASS — 142/142; real writes NONE
Focused Node containment: PASS — 12/12
Direct-import focused containment: PASS — 12/12
Targeted ESLint: PASS — 0 errors, 0 warnings
Repository typecheck: PASS
Node syntax check: PASS
git diff --check: PASS
```

The default sandboxed `node --test` launch first returned process-creation
`EPERM`. The identical focused command was rerun with child-process permission
and passed 12/12; direct import independently passed the same 12 cases.

## Scope and safety

`FixedRootProvisioning` was not invoked. The Stage did not create an execution
marker, authorization root, result root, approval, provisioning receipt,
sentinel, diagnostic result, or failure telemetry. It did not execute cleanup,
retry, receipt-only recovery, the Stage-T probe, Observer, P2 Execute,
FinalizeEvidence, or Destination Publish, and it did not access retained
Evidence or any Palworld, Steam, mod, save-data, or user-data path.

The only repository-external write was the fixed authorization artifact. The
repository changes are this audit record and the current-state update. Existing
dirty baseline content was preserved, and no Git publication action was taken.
