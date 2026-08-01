# PalGuard Windows primitive evidence prototype

This directory contains the disposable Windows evidence prototype used by the
P0 and P1 synthetic stages. It is not production code, a supported PalGuard
route, an Electron integration, or a Palworld tool.

Implemented evidence slices:

- P0: `WIN-ROOT-01`, `WIN-OPEN-01`, and `WIN-ID-01`.
- P1: `WIN-REPARSE-01` and the fixed-root local baseline for `WIN-VOLUME-01`.

The binary and directory names remain unchanged for P0 compatibility:

```text
prototype/windows-primitive-p0/
p0_observer.exe
```

## Containment boundary

Only the fixed synthetic roots are valid:

```text
C:\PalGuard-Lab\stage2-cne-p0
C:\PalGuard-Lab\stage2-cne-p1
```

The controller accepts no caller-selected path. Palworld, Steam, MOD,
configuration, save-data, and user-data paths are excluded. Native route
selection, Electron/IPC integration, packaging, signing, release, and
production use remain unauthorized.

P1 targets and reparse nodes are created only below one generated run root.
The observer treats reparse payloads and path strings as diagnostics, never as
path or identity authority. Cleanup is leaf-first, exact-allowlist-only, and
removes each verified reparse object itself without following its target.
Unknown entries, identity/tag changes, nonempty undeclared directories, and
cleanup failures stop automatic cleanup.

## Controller interface

The controller entry point is:

```powershell
prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1
```

Supported modes are `SelfTest`, `Preflight`, `Execute`, `InspectLeftovers`, and
`FinalizeEvidence`. Phase defaults to P0:

```powershell
-Mode SelfTest
-Mode SelfTest -Phase P1
```

Execute tokens are phase-specific and case-sensitive. A token is rejected for
every non-Execute mode, and P0/P1 tokens are not interchangeable.

### P1 Evidence finalization

Stage 2-CNE-J-FIX adds a controller-only `FinalizeEvidence` mode for an
already-retained P1 transitional bundle. It does not launch the observer or
rerun `Execute`:

```powershell
& .\prototype\windows-primitive-p0\lab\Invoke-P0SyntheticLab.ps1 `
  -Mode FinalizeEvidence -Phase P1 `
  -RunId <exact-32-lowercase-hex-run-id> `
  -ApprovalToken PALGUARD-P1-FINALIZE-APPROVED
```

The production boundary is fixed to
`C:\PalGuard-Lab\stage2-cne-p1\runs\<RunId>`; there is no caller-selected
path parameter. `RunId` is accepted only with `FinalizeEvidence` and must be
exactly 32 lowercase hexadecimal characters. P0, unknown phases, other modes,
and any token mismatch fail closed.

Before any write, the controller verifies the run ownership marker, fixed
boundary/controller IDs, marker-to-Evidence identity, the run and artifact
allow-lists, absence of fixture root/control leftovers/reparse entries, all
manifest and transitional Evidence schemas, matching artifact run IDs, closed
observer handles, determined case states, and a known leftover state. It then
builds the three final controller-owned records and `run-summary.json` in
memory, validates them, writes fsync'd temporary JSON files, atomically replaces
only those four artifacts, and reads back and revalidates hashes and schemas.
A replacement failure after any artifact has been replaced reports
`HOST_STATE_UNKNOWN` and does not retry automatically.

A finalized bundle returns `ALREADY_FINALIZED` with zero writes and stable
hashes. A mismatched final bundle is rejected. SelfTest exercises copied
Evidence in a temporary directory; retained P0/P1 Evidence is read-only and
real P1 Execute/observer execution remains unauthorized.

The P1 observer interface is fixed to:

```text
p0_observer.exe --phase=P1 --run-id=<generated-lower-hex-id>
```

P0 continues to accept its existing `--run-id=<id>` form with no phase.
The observer does not accept a root, target, artifact, or arbitrary path.

### P2 controller-only Evidence finalization

Stage 2-CNE-M adds a controller-only `FinalizeEvidence` path for the retained
P2 run `4b832f1f25dc423496a656f0115758be`. It accepts only the exact approval
token `PALGUARD-P2-FINALIZE-APPROVED`, a fixed-root RunId, and a transitional
bundle whose observer already exited successfully. It never launches the P2
observer and never invokes P2 `Execute`.

The finalizer recognizes the retained legacy `cleanup-result.json.p2-finalize.tmp`
only as a known recovery candidate; any other temporary or unknown entry fails
closed. New temporary files use a run-scoped name, a four-attempt collision
bound, flush/readback/schema/hash validation, and same-directory
`MoveFileExW(REPLACE_EXISTING|WRITE_THROUGH)` replacement with no backup path.
It publishes only the three controller-owned result records and `run-summary.json`,
then verifies the final nine-artifact bundle. A partial publish is reported as
`HOST_STATE_UNKNOWN` and is not retried automatically.

The P2 finalization self-test uses copied Evidence in a repository-external
temporary directory. It covers destination-absent and destination-existing
replacement, path rejection, collision bounds, hash/schema mismatch, unknown
temporary preservation, known temporary recovery, idempotent hashes, and the
P1 finalization regression. The retained P2 run is not changed by SelfTest.
## Evidence contract

Each retained run contains these nine artifacts:

```text
run-manifest.json
environment.json
primitive-results.jsonl
handle-identity.jsonl
errors.jsonl
cleanup-result.json
leftovers.json
recovery-result.json
run-summary.json
```

P1 uses `palguard.p1.run-manifest/1`, `palguard.p1.evidence/1`, and
`palguard.p1.run-summary/1`. P1 Preflight requires an installed Python
application with the `jsonschema` and `referencing` modules; Execute uses its
Draft 2020-12 validator and resolves the manifest schema through a local-only
registry. The controller does not install or update those modules. The observer first records handle cleanup and
a transitional summary. After verified fixture/control cleanup and leftover
inspection, the controller atomically finalizes `executionSuccess`,
`allCasesSupported`, `cleanupState`, and `hostState`. The summary
hashes the other eight artifacts and is not self-hashed.

## Frozen build tuple

```text
Visual Studio Build Tools 2026 18.5.0
MSBuild 18.5.4.18101
MSVC 14.50.35717 / cl 19.50.35729.0
Windows SDK 10.0.26100.0
PlatformToolset v145
x64 / Release / C++20 / /MT /W4 /WX /SDL /utf-8
```

Build from the repository root:

```powershell
& 'C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\MSBuild\Current\Bin\amd64\MSBuild.exe' `
  'prototype\windows-primitive-p0\p0_observer.vcxproj' `
  /m:1 /t:Rebuild /p:Configuration=Release /p:Platform=x64 `
  /p:PlatformToolset=v145 /p:VCToolsVersion=14.50.35717 `
  /p:WindowsTargetPlatformVersion=10.0.26100.0 `
  /p:RunPostBuildEvent=Never /restore:false /warnAsError `
  /bl:'tmp\windows-primitive-p0-build\logs\p1-release.binlog'
```

Build output, logs, binaries, fixtures, and Evidence remain outside Git.
Static Containment remains active and no later phase is automatic.
