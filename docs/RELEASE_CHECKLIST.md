# PalGuard 1.0 — Windows Final Verification & Release Checklist

- Product milestone: PalGuard 1.0 / package version: 2.0.0
- Branch: `claude/palguard-1-0-completion-fh6cxl`
- Artifact: `PalGuard_2.0.0_x64-setup.exe` (Tauri 2 NSIS, per-user install, **unsigned**)
- Cloud status: CLOUD_AUDIT_PASS. Everything below needs a real Windows PC.

**Rules for this checklist:** no real Palworld MOD mutation (no install/enable/disable/update/uninstall/UE4SS apply), no save-data access, no Workshop changes. The only writes allowed are the PalGuard build output, the PalGuard installation, and PalGuard's own app-data (`%APPDATA%\com.palguard.app`).

## Prerequisites

Windows 10/11 x64, Git, Node.js 22 LTS, Rust stable (`x86_64-pc-windows-msvc`), Visual Studio Build Tools 2026 with MSVC 14.50.35717 and Windows SDK 10.0.26100 (pinned in `b1_helper.vcxproj`), WebView2 runtime.

## 1. Get the branch

```powershell
git clone https://github.com/NaN-De-NaN/PalGuard.git PalGuard-1.0
cd PalGuard-1.0
git checkout claude/palguard-1-0-completion-fh6cxl
git status --short --branch
git log -1 --oneline
```

## 2. Install dependencies and run fast checks

```powershell
npm ci
npm run version-check
npm run typecheck
npm test
```

Expected: all pass (`npm test` = renderer + contracts + legacy containment bundle + containment).

## 3. Build the native helper

```powershell
$msbuild = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.Component.MSBuild -find 'MSBuild\**\Bin\amd64\MSBuild.exe' | Select-Object -First 1
& $msbuild 'prototype\windows-primitive-p0\b1_helper.vcxproj' /m:1 /t:Rebuild /p:Configuration=Release /p:Platform=x64 /restore:false /warnAsError
Test-Path 'tmp\windows-primitive-p0-build\b1\Release\b1_helper.exe'
```

Expected: `True`.

## 4. Windows Rust tests

```powershell
cargo test --manifest-path src-tauri\Cargo.toml 2>&1 | Tee-Object -FilePath tmp\rust-test.log
Select-String -Path tmp\rust-test.log -Pattern '^test result'
```

Expected: `0 failed` (on Linux, 35 Windows-path/NTFS tests are known to fail. On Windows they must pass). Record any failure verbatim.

## 5. Build the installer

```powershell
npm run release:win
Get-ChildItem src-tauri\target\release\bundle\nsis\*.exe
Get-FileHash src-tauri\binaries\b1_helper-x86_64-pc-windows-msvc.exe -Algorithm SHA256
Get-FileHash src-tauri\target\release\bundle\nsis\PalGuard_2.0.0_x64-setup.exe -Algorithm SHA256
```

Record both SHA-256 values for the release notes.

## 6. Install

Run `PalGuard_2.0.0_x64-setup.exe`. SmartScreen will warn because the installer is unsigned ("詳細情報" → "実行"). No administrator prompt is expected.

```powershell
$app = "$env:LOCALAPPDATA\PalGuard"
Get-ChildItem $app | Select-Object Name, Length
```

Human Review: `PalGuard.exe` **and** `b1_helper.exe` are both present in the install folder.

## 7. Launch

Start PalGuard from the Start menu.
Human Review: the window opens in Japanese, and there are no error dialogs.

## 8. Read-only real scan

Close Palworld and make sure Steam is not updating it. Tick both confirmations, select `...\steamapps\common\Palworld`, and press Scan.

Human Review:
- The inventory, diagnostics, relationships, and load-order diagnostics render. There is no `HELPER_UNAVAILABLE` error.
- Unknown items are shown as 未確認/UNKNOWN, not as safe or broken.
- Do **not** press any Apply/Execute/実行 button.

## 9. Workshop correlation (read-only)

Press "Workshopとの対応を確認".
Human Review:
- The result is OBSERVED (or UNAVAILABLE if no Workshop content exists).
- Package names, versions, and rule types are readable.
- Correlations say 候補, and every package shows 管理権限: なし.
- No subscribe/unsubscribe/delete control exists.

## 10. Whole-MOD UI (no game writes)

1. Under "LogicMod PAK componentごとの操作", press "MOD全体の構成を確認" on any LogicMod PAK.
2. Press "登録内容をPreview" (read-only).
3. Press "管理bundleを確認".

Human Review:
- An unmanaged PAK shows the Preview as 登録できません with a clear reason.
- A PalGuard-managed PAK (if one exists) shows the exact fingerprint set and "Lua/ネイティブcomponentの変更権限: なし".
- The candidates are labeled 候補 and are never shown as confirmed ownership.
- Optional: "この構成で管理登録する" and "登録を解除" write **only** under `%APPDATA%\com.palguard.app\palguard-metadata-v1\`. Confirm the game folder is unchanged. Skip this step if in doubt.

## 11. Profile UI (no game writes)

1. Press "現在の状態から新しいプロファイルを作る", name the profile, change one desired state, and save.
2. Press "差分をPreview".

Human Review:
- The difference, the required operation, and the backup target are understandable.
- The "…の選択に反映" button only pre-selects items in the Manual PAK batch area. **Do not** press the batch Preview/Execute.
- Delete the test profile.

## 12. Uninstall

Uninstall PalGuard from Windows Settings → Apps.

```powershell
Test-Path "$env:LOCALAPPDATA\PalGuard\PalGuard.exe"   # expected False
```

Human Review: the Palworld folder and save data are unchanged. The PalGuard app-data (backups/journals/metadata) may remain by design.

## Before publishing (maintainer decisions)

- **LICENSE**: the README declares MIT, but the repository has no `LICENSE` file, and the installer metadata carries no license field. Add the license file you intend (for example the MIT text with the copyright holder) before publishing.
- Version: never publish below `1.2.1`. `2.0.0` = PalGuard 1.0 milestone.
- Tagging, GitHub Release creation, and upload are manual maintainer steps.
