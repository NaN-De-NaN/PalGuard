# PalGuard Release Checklist (Windows x64)

Release artifact: `PalGuard_<version>_x64-setup.exe` (Tauri 2 NSIS, per-user install).
The canonical app is Tauri 2. Do **not** use the removed Electron/electron-builder path.

## 0. Preconditions

- Windows 10/11 x64, Node.js 22 LTS, Rust stable (MSVC), Visual Studio Build Tools with the C++ workload and Windows SDK 10.0.26100.
- Clean working tree on the release branch; no `.beads/**` changes staged.

## 1. Version

```powershell
npm run version-check   # package.json / tauri.conf.json / Cargo.toml / Cargo.lock must match
```

Never lower the version below a published release (`1.2.1` is published). Record the milestone/version mapping in `docs/PALGUARD_1_0_SUPPORT_MATRIX.md`.

## 2. Validation (all must pass)

```powershell
npm ci
npm run typecheck
npm test                 # renderer + contracts + legacy containment bundle + containment
npm run test:rust        # on Windows: expect the full suite to pass
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check   # changed files at minimum
git diff --check
```

## 3. Native helper (read-only observation sidecar)

```powershell
& '<MSBuild.exe>' 'prototype\windows-primitive-p0\b1_helper.vcxproj' `
  /m:1 /t:Rebuild /p:Configuration=Release /p:Platform=x64 /warnAsError
npm run release:helper   # copies tmp\...\b1\Release\b1_helper.exe to src-tauri\binaries\ and prints SHA-256
```

Record the printed SHA-256 in the release notes.

## 4. Build the installer

```powershell
npm run release:win      # version-check + typecheck + helper staging + tauri build (NSIS)
```

Output: `src-tauri\target\release\bundle\nsis\PalGuard_<version>_x64-setup.exe`.
Code signing is not configured; the installer is unsigned (SmartScreen warning is expected).

## 5. Windows smoke test (real PC, human)

1. Install from the NSIS installer (per-user) and start PalGuard from the Start menu.
2. Confirm `b1_helper.exe` sits next to `PalGuard.exe`.
3. Select the Palworld root and Scan: inventory, diagnostics, and relationships render; no error about the helper.
4. Workshop panel: "Workshopとの対応を確認" returns OBSERVED or UNAVAILABLE without errors.
5. Whole-MOD panel and Profiles: list/Preview work; registration writes only under `%APPDATA%\com.palguard.app\palguard-metadata-v1\`.
6. Do **not** perform real MOD writes during smoke unless separately authorized; synthetic proofs cover the transactions.
7. Uninstall PalGuard; confirm the game folder is untouched.

## 6. Publish (maintainer only)

Tagging, GitHub Release creation, and upload are manual maintainer steps and are not performed by automation or agents.
