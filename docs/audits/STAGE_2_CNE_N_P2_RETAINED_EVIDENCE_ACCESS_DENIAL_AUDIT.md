# Stage 2-CNE-N — P2 Retained Evidence Access-Denial Audit

Date: 2026-08-02 (Asia/Tokyo)

## Result

```text
Stage: Stage 2-CNE-N — P2 RETAINED EVIDENCE ACCESS-DENIAL AUDIT
Status: BLOCKED_ROOT_CAUSE_UNVERIFIED
Root Cause: F — UNVERIFIED
Target Run: 4b832f1f25dc423496a656f0115758be
Target Evidence: C:\PalGuard-Lab\stage2-cne-p2\runs\4b832f1f25dc423496a656f0115758be\evidence
```

The audit did not modify the retained run. Read-only evidence excludes the
known path, ACL/owner, reparse-point, and temp-collision explanations for the
new `leftovers.json` temporary-file creation failure. A simple controller or
directory handle conflict was not reproduced in repository-external mocks.
The historical controller/observer handle trace, exact exception/native error,
and actual temporary nonce were not retained, so an external policy/process or
an unobserved runtime condition cannot be confirmed. Per the Stage gate, the
result is F and no source fix or retained finalization is authorized.

## Failure

The retained state records only:

```text
Operation: creation of a new same-directory temporary file for leftovers.json
Historical result: ACCESS DENIED
Publish phase: NOT REACHED
Partial publish: NONE
```

The controller path is `Publish-P2FinalizationPlan` in
`prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1`; the failing
operation is the `Write-P0CreateNewJson` call for the newly generated
`leftovers.json` temporary path. The exact historical exception type, Win32
error code, native text, attempted nonce, and script line were not retained in
the repository, target Evidence, or available diagnostic output. They remain
`UNKNOWN_NOT_RETAINED` and are not inferred from the mock results below.

## Path and directory evidence

Read-only diagnostics were saved outside the repository under:

```text
C:\tmp\PalGuard-Stage2CNE-N-73e4ab98a95e48828bf702413162d684
```

The destination `evidence\leftovers.json` and a grammar-valid placeholder
temporary name were absolute, on the same volume, root-contained, free of
relative segments, duplicate separators, invalid characters, trailing dot or
space, and reserved DOS names. The evidence directory length was 76 and the
destination path length was 91. No reparse points were found in the directory
chain or target tree. The actual temporary nonce was not retained.

The evidence directory and its parent have owner/group `ZANTO\zanto`, no deny
ACE, and inherited `Authenticated Users: Modify` access. The read-only ACL
check observed `CreateFiles=true` and `WriteData=true` for the current token;
the current process is a non-administrator member of `Authenticated Users`.
This does not prove the historical operation's final Windows access check, but
it does not support root cause B for creation of a new file.

## Process and legacy temporary evidence

The retained run does not contain controller identity or a handle trace. A
read-only Windows PowerShell 5.1 context check matched the expected non-admin,
medium-integrity `ZANTO\zanto` context. The controller source starts its
observer without a separate credential or elevation, but the exact historical
runtime comparison remains unverified.

The only recognized legacy temporary artifact is:

```text
evidence\cleanup-result.json.p2-finalize.tmp
Size: 90017 bytes
SHA-256: b60aff0b0a84f26348f9d49cb702b2c3775385a62bf54becdd741080db60137a
Last write UTC: 2026-08-01T13:27:59.3358843Z
Attributes: Archive
Owner: ZANTO\zanto
Reparse: none
```

It was read only and preserved. Its name is different from the hidden
`leftovers.json` temporary grammar, and the repository-external mock succeeded
with an equivalent legacy artifact present. Root cause D is therefore not
supported by the retained inventory.

## Handle and policy audit

Static review of the finalization path found no persistent reader, writer,
directory, JSON, native, or IPC handle. The short-lived JSON writer disposes
its `FileStream` in `finally`; readback, hashing, and known-temp inspection
complete before publish. This is evidence against a deterministic controller
handle leak, not proof about the missing historical runtime trace.

Repository-external `MoveFileExW(REPLACE_EXISTING|WRITE_THROUGH)` mocks showed:

```text
Source/destination available: success
Destination already present: success
Source read or delete-denied handle held: Win32 32, sharing violation
Destination read or delete-denied handle held: Win32 5, access denied
Legacy temp present: success; legacy temp preserved
Directory handle held with normal FILE_LIST_DIRECTORY access: new temp create success
```

The mocks demonstrate that access denial at publish is distinct from denial at
new-temp creation. They do not reproduce the historical retained-run failure.

Windows Defender real-time protection and Controlled Folder Access were enabled
at audit time. No matching Defender Operational event was found for the
2026-08-01 failure window, and protected-folder/allow-list details were not
available to the non-admin audit context. Root cause E is consequently a
candidate only, not a confirmed explanation.

Classification:

```text
A — Path/normalization: not supported by read-only diagnostics
B — ACL/owner/attributes: not supported for new-file creation
C — Controller handle lifetime: not reproduced; historical trace missing
D — Temp collision: not supported by target inventory or mock
E — External policy/process: possible, not confirmed
F — UNVERIFIED: selected because the decisive historical evidence is absent
```

## Validation

- Complete target-run inventory: 12 entries before and after; identical.
- Pre/post inventory JSON SHA-256: `f96e7aa1290fff5e34e48f5878d03071c491dd94cdf755ba439fb79a9033e321`.
- Target file modifications: `NONE`.
- ACL, owner, attributes, and reparse checks: read-only; target tree reparse count `0`.
- Path grammar and root-containment checks: pass.
- `InspectLeftovers -Mode InspectLeftovers -Phase P2`: pass; unknown entries `0`.
- Windows PowerShell 5.1 P2 SelfTest: pass; P0/P1/P2 SelfTest and P1/P2
  FinalizeEvidence SelfTest flags were true; observer executed `false`.

The post-documentation PS5.1 SelfTest retry timed out after 34 seconds and the agent-started process was terminated. It produced no target Evidence change; the exact inventory recheck after termination remained identical. The PASS above is based on the earlier completed run retained at C:\tmp\PalGuard-Stage2CNE-N-73e4ab98a95e48828bf702413162d684\p2-selftest-windows-powershell-5.1.txt.

- Repository-external publish and handle mocks: pass as recorded above.
- Direct containment imports: `9/9` pass; P2 finalization gate: `3/3` pass.
- P2 Execute: `NONE`; observer executions: `0`; retained finalization:
  `NONE` in Stage 2-CNE-N.
- PowerShell parse checks: pass for P0/P1/P2 scripts.

An unrelated cross-version diagnostic remains: the current P2 SelfTest under
PowerShell 7 reports `FINALIZATION_TEMP_HASH_MISMATCH` against the legacy
PowerShell 5.1-shaped temporary. It is a serialization-compatibility issue,
not evidence for A–E, and no fix was made under this access-denial Stage.

## Safety and Git

```text
Target writes/deletes/moves/renames: NONE
ACL/owner/attribute changes: NONE
Legacy temporary deletion: NONE
Save/game/user-data access: NONE
Native/production route: NONE
P2 Execute: NONE
Observer executions: 0
Retained finalization: NONE
Root escape: NONE
Unknown deletions: NONE
Push/PR/merge: NONE
Further P2 Execute: NOT GRANTED
Further P2 FinalizeEvidence: NOT GRANTED
```

Only this audit document and `PALGUARD_CURRENT_STATE.md` are intended to be
committed. The pre-existing untracked review patch files were preserved.

## Next gate

Remain blocked until a separately authorized diagnostic capture retains the
controller stdout/stderr and error object, actual temporary path/nonce,
`GetLastWin32Error`/native text, and a contemporaneous handle or external-policy
trace. A retained-run finalization retry, observer launch, ACL change, policy
change, or manual temp cleanup is outside this authorization.
