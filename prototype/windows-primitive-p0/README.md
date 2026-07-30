# PalGuard P0 Windows primitive

This directory contains an evidence-only, disposable Windows prototype for the
P0 source/build slice covering `WIN-ROOT-01`, `WIN-OPEN-01`, and `WIN-ID-01`.
It is not production code, a supported PalGuard route, an Electron integration,
or a Palworld tool.

Authorization boundary:

- Source creation and the fixed `Release|x64` configure/compile/link are authorized.
- The binary must not be executed, including `--help` and `--version`.
- Fixtures, manifests, lab roots, evidence sinks, and lab runs must not be created.
- Palworld, Steam, MOD, configuration, save, and user-data paths must not be accessed.
- Native route selection and production integration remain out of scope.

Frozen toolchain tuple:

```text
Visual Studio Build Tools 2026 18.5.0
MSBuild 18.5.4.18101
MSVC 14.50.35717 / cl 19.50.35729.0
Windows SDK 10.0.26100.0
PlatformToolset v145
x64 / Release / C++20 / /MT /W4 /WX /SDL /utf-8
```

Exact build command from the repository root:

```powershell
& 'C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\MSBuild\Current\Bin\amd64\MSBuild.exe' `
  'prototype\windows-primitive-p0\p0_observer.vcxproj' `
  /m:1 /t:Rebuild /p:Configuration=Release /p:Platform=x64 `
  /p:PlatformToolset=v145 /p:VCToolsVersion=14.50.35717 `
  /p:WindowsTargetPlatformVersion=10.0.26100.0 `
  /p:RunPostBuildEvent=Never /restore:false /warnAsError `
  /bl:'tmp\windows-primitive-p0-build\logs\p0-release.binlog'
```

Build output is disposable and remains below
`tmp/windows-primitive-p0-build/`. It is ignored by Git. Static inspection may
read the PE headers, imports, symbols, hashes, logs, and artifact inventory;
it must not launch the executable. Runtime results for all Windows primitives,
manifest parsing, artifact writing, and cleanup remain `UNVERIFIED` until a
separately authorized runtime stage.

## P0 Synthetic Lab controller

`lab/Invoke-P0SyntheticLab.ps1` is the bounded controller entry gate for the
future P0 synthetic run. It has exactly four modes:

- `SelfTest` validates controller constants and pure helpers without creating
  filesystem objects, loading native code, or starting the observer.
- `Preflight` performs read-only host, fixed-boundary, observer, hash, schema,
  ownership-marker, and privilege checks.
- `Execute` implements the future reviewed runtime sequence but is not
  authorized in the current Stage.
- `InspectLeftovers` inventories only the fixed lab boundary and never cleans
  or creates objects.

Only `SelfTest`, `Preflight`, and `InspectLeftovers` are currently authorized.
Do not invoke `Execute`, even with its exact approval token, until a separate
runtime Stage grants that authority.

The controller accepts no caller-selected paths. Its only lab parent is:

```text
C:\PalGuard-Lab\stage2-cne-p0
```

The future `Execute` sequence is fixed:

```text
Validate
→ Preflight
→ Create unique run root
→ Create ownership markers
→ Create normal P0 fixture
→ Query root/evidence identities
→ Generate strict manifest
→ Launch observer once
→ Enforce timeout
→ Validate Evidence
→ Validate artifact hashes
→ Cleanup fixture/control objects
→ Inspect leftovers
→ Report result
```

Cleanup is fail-closed and allowlist-based. Unknown entries, reparse points,
identity mismatch, or cleanup failure stop automatic cleanup, set host state to
unknown, and require manual recovery review. The controller never uses broad
recursive deletion.

The lab excludes Palworld, Steam, MOD, configuration, save data, and user-data
locations. It does not select a native route; `Native Route Decision` remains
`NONE`.

After review, remove this disposable prototype directory and its ignored build
output only by targeting these exact paths:

```powershell
Remove-Item -LiteralPath 'prototype\windows-primitive-p0' -Recurse
Remove-Item -LiteralPath 'tmp\windows-primitive-p0-build' -Recurse -ErrorAction SilentlyContinue
```
