# PalGuard 2.1.1 Maintenance Release — Windows Installer Build & Smoke Checklist

- Product milestone: PalGuard 1.0 / package version: 2.1.1
- Current release source: `main`
- Artifact: `PalGuard_2.1.1_x64-setup.exe` (Tauri 2 NSIS, per-user install, **unsigned**)
- Preparation status: 2.1.1 is **NOT YET PUBLISHED**. Installer build and smoke below belong to the follow-up `PALGUARD_2_1_1_WINDOWS_RELEASE_BUILD_AND_SMOKE` Stage and are not complete in the preparation Stage.

**Rules for this checklist:** no real Palworld MOD mutation (no install/enable/disable/update/uninstall/UE4SS apply), no save-data access, no Workshop changes. The only writes allowed are the PalGuard build output, the PalGuard installation, and PalGuard's own app-data (`%APPDATA%\com.palguard.app`).

## Prerequisites

Windows 10/11 x64, Git, Node.js 22 LTS, Rust stable (`x86_64-pc-windows-msvc`), Visual Studio Build Tools 2026 with MSVC 14.50.35717 and Windows SDK 10.0.26100 (pinned in `b1_helper.vcxproj`), WebView2 runtime.

## 1. Get the branch

```powershell
git clone https://github.com/NaN-De-NaN/PalGuard.git PalGuard-1.0
cd PalGuard-1.0
git checkout main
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
npm run build:web
```

Tauri's `generate_context!()` reads `frontendDist = "../dist-tauri"`, so build the frontend before running Rust tests from a fresh clone.

Windows transaction tests use the production process-state gate. Under default parallel execution, concurrent `tasklist` probes can encounter environment-dependent `Access denied`; PalGuard correctly fails closed when process state is unknown. Run the Windows final suite single-threaded for a stable result without changing that safety behavior.

```powershell
cargo test --manifest-path src-tauri\Cargo.toml -- --test-threads=1 2>&1 | Tee-Object -FilePath tmp\rust-test.log
Select-String -Path tmp\rust-test.log -Pattern '^test result'
```

Expected on the canonical Windows host: `413 passed; 0 failed; 1 ignored`. Record any failure verbatim.

Focused extended suites (synthetic temp folders only):

```powershell
cargo test --manifest-path src-tauri\Cargo.toml -- config_edit ue4ss_mods_txt whole_mod dedicated_server workshop profiles
```

## 5. Build the installer

```powershell
npm run release:win
Get-ChildItem src-tauri\target\release\bundle\nsis\*.exe
Get-FileHash src-tauri\binaries\b1_helper-x86_64-pc-windows-msvc.exe -Algorithm SHA256
Get-FileHash src-tauri\target\release\bundle\nsis\PalGuard_2.1.1_x64-setup.exe -Algorithm SHA256
```

Record both SHA-256 values for the release notes.

## 6. Install

Run `PalGuard_2.1.1_x64-setup.exe`. SmartScreen will warn because the installer is unsigned ("詳細情報" → "実行"). No administrator prompt is expected.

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

## 11a. UE4SS mods.txt panel (Preview only on the real client)

Press "mods.txtを確認".
Human Review:
- Launch Palworld once, then quit it before checking, so `UE4SS.log` records the mods.txt that UE4SS actually used. Without that evidence the status stays 読み取りのみ (for example 「UE4SS.logがありません」 or 「使われたmods.txtを特定できません」); that is the expected fail-closed result.
- The status is 管理できます only if exactly one mods.txt is authoritative. Otherwise it is 読み取りのみ, with a reason (ControllingModsTxt, multiple Mods folders, official-loader UE4SS, duplicates, etc.).
- Built-ins and Keybinds are labeled fixed. Mods with enabled.txt are labeled as bypassing mods.txt.
- Reorder two mods and press "読み込み順をPreview": before/after order and the backup target are shown. **Do not press 承認して…** on the real client.

## 11b. Whole-MOD lifecycle (Preview only on the real client)

On a registered bundle, press "MOD全体を無効化 Preview".
Human Review:
- The PAK action, each Lua/native member's mods.txt entry (before → after), the backup targets, and "Lua/ネイティブのファイル: 移動・削除しません" are shown.
- Blockers (for example enabled.txt) are understandable. **Do not execute** on the real client.

## 11c. Recovery UI

Press "未完了の設定変更を確認". Expected: 未完了の設定変更はありません.

## 11d. Dedicated Server — synthetic fixture Apply (safe)

```powershell
$srv = Join-Path $env:TEMP 'PalGuardServerFixture'
New-Item -ItemType Directory -Force "$srv\Mods\Workshop\DemoPkg" | Out-Null
Set-Content "$srv\PalServer.exe" 'fixture' -NoNewline
Set-Content "$srv\Mods\PalModSettings.ini" "[PalModSettings]`r`nbGlobalEnableMod=True`r`nActiveModList=DemoPkg`r`n" -NoNewline -Encoding UTF8
Set-Content "$srv\Mods\Workshop\DemoPkg\Info.json" '{"ModName":"Demo","PackageName":"DemoPkg","Version":"1","InstallRule":[{"Type":"Lua","IsServer":true,"Targets":["./Scripts"]}]}' -Encoding UTF8
$srv
```

In PalGuard, switch to 専用サーバー and select the printed folder.
Human Review:
- DemoPkg shows 有効（ActiveModList）, サーバー対応 あり, and "サーバーの再起動で展開されます".
- "無効化 Preview" shows `- ActiveModList=DemoPkg`, the backup target, and "Workshopソースの削除: 行いません".
- Press "承認して変更する". Expected: 変更しました (Palworld/PalServer must not be running).

```powershell
Get-Content "$srv\Mods\PalModSettings.ini"            # ActiveModList=DemoPkg removed, other lines unchanged
Test-Path "$srv\Mods\Workshop\DemoPkg\Info.json"      # True (source never removed)
Remove-Item -Recurse -Force $srv                        # clean up the fixture
```

## 11e. Dedicated Server — real server (read-only)

If you run a real Windows dedicated server: stop nothing, select its folder, and review the scan only. The "Preview" is allowed. **Do not execute** without a separately authorized write proof.
Human Review: selecting the Steam client folder here shows "これはSteamクライアントのフォルダです".

## 11f. Workshop management mode

In the Steam client Workshop panel:
Human Review:
- The panel states USER_MEDIATED_ONLY.
- "Steamのページを開く" opens `https://steamcommunity.com/sharedfiles/filedetails/?id=<ID>` in the browser.
- PalGuard itself shows no subscribe/unsubscribe result.

## 11g. Profile integration

Create a profile that includes a PAK that belongs to a bundle with Lua/native members.
Human Review: its change is blocked with "「MOD全体を有効化/無効化」から操作してください".

## Real write proofs (not part of this checklist)

Any real client or server mutation (Whole-MOD lifecycle, mods.txt reorder, ActiveModList change on a real server) needs a separate maintainer authorization naming:
- the exact target;
- the exact operation;
- the backup location;
- the rollback plan.

## 12. Uninstall

Uninstall PalGuard from Windows Settings → Apps.

```powershell
Test-Path "$env:LOCALAPPDATA\PalGuard\PalGuard.exe"   # expected False
```

Human Review: the Palworld folder and save data are unchanged. The PalGuard app-data (backups/journals/metadata) may remain by design.

## Proprietary freeware release gates

Before publishing a public PalGuard 2.1.1 binary release, verify each item:

- The PalGuard proprietary freeware [LICENSE](../LICENSE) is present.
- [THIRD_PARTY_NOTICES.txt](../THIRD_PARTY_NOTICES.txt) is present and distributed with the release.
- `package.json` marks the npm package `private: true` and uses `SEE LICENSE IN LICENSE`.
- Current README files and the user manual do not claim that PalGuard itself is MIT-licensed or open source.
- The distributed NSIS installer is the version covered by the PalGuard LICENSE and matching third-party notices.
- Manually verify the source repository's visibility and distribution policy; repository visibility is an external GitHub setting and is not changed by this checklist.
- Confirm the public release does not accidentally publish PalGuard source artifacts or a source archive.

## Before publishing (maintainer decisions)

- Version: `2.1.1` is the maintenance package version for the PalGuard 1.0 product milestone; do not publish a lower version.
- Tagging, GitHub Release creation, and upload are manual maintainer steps.
