# PalGuard (English)

PalGuard is a Windows desktop tool that **safely** diagnoses and manages Palworld (Steam, Windows) MOD environments.
Every change goes through Preview → your approval → backup → apply → verify, and rolls back automatically on failure.
**Save data is never modified.**

> PalGuard 1.0 is the new Tauri application. The previous Electron releases (v1.1.1 / v1.2.1) were withdrawn for safety reasons. Do not use them.

## What 1.0 does

- **Scan and diagnose** Manual PAK, LogicMod, UE4SS, Lua, PalSchema, and Workshop artifacts read-only.
- **Manual PAK**: install (single / batch), enable / disable (single / batch), uninstall of PAKs PalGuard installed.
- **LogicMod PAK**: install, enable / disable, update and uninstall of PalGuard-managed PAKs.
- **Whole-MOD bundles**: register a managed LogicMod PAK together with the Lua / native candidates *you* select, then enable/disable the whole set (PAK + UE4SS `mods.txt` entries) as one operation. Lua/native files are never moved or deleted. Any drift marks the bundle STALE.
- **UE4SS mods.txt load order**: reorder user-selected installed mods (official UE4SS order semantics); built-ins and `Keybinds` stay fixed.
- **Windows Dedicated Server**: select a `PalServer.exe` folder, inspect packages, `IsServer` evidence and deployment state, and add/remove `ActiveModList` entries (you restart the server).
- **Profiles**: save a desired enabled/disabled state and preview the difference, required operations, and backup targets.
- **Dependency / conflict / load-order diagnostics** without automatic winners.
- **Steam Workshop**: correlation between Info.json packages and installed files, plus a button to open each item's official page; subscribing/unsubscribing is done by you in Steam (USER_MEDIATED_ONLY).
- **UE4SS / PalSchema** version evidence, official releases, update plan preview, and recovery of interrupted transactions.
- **Diagnostic report export** (Markdown / JSON).

## What 1.0 does not do (shown as unsupported)

Installing/updating/deleting Lua or native files, ActiveModList or PAK ordering, client-side `PalModSettings.ini` edits, subscribing/unsubscribing Workshop items on your behalf, server start/stop or launch options, deleting Workshop sources or deployed files, deleting or updating MODs not installed by PalGuard, automatic cleanup of unknown files, Linux dedicated servers, non-Steam builds, and non-Windows hosts. See the [support matrix](docs/PALGUARD_1_0_SUPPORT_MATRIX.md).

## Install

Download `PalGuard_2.1.0_x64-setup.exe` from [Releases](https://github.com/NaN-De-NaN/PalGuard-Releases/releases) and run it (no administrator rights required). The installer is not code-signed, so Windows SmartScreen shows a warning ("More info" → "Run anyway").

## Use

1. Quit Palworld and make sure Steam is not updating it.
2. Select `...\steamapps\common\Palworld` and press Scan.
3. For any change, open its Preview, check targets and backups, then approve.
4. Rescan afterwards. If a change was interrupted, PalGuard shows a recovery entry on the next start and blocks other writes until recovery completes.

Versioning: "PalGuard 1.0" is the product milestone. The current package version is `2.1.0`; the first Tauri release was `2.0.0` because `1.1.1` and `1.2.1` had already been published.

## Development

`npm ci`, `npm run dev`, `npm test`, `npm run test:rust`, `npm run typecheck`. Release steps: [docs/RELEASE_CHECKLIST.md](docs/RELEASE_CHECKLIST.md).

## License and distribution

PalGuard is freeware: the official, unmodified binary may be used free of charge for personal or organizational purposes. PalGuard itself is currently proprietary and is not open source. Viewing source code does not grant permission to copy, modify, publish, or distribute it. Redistribution of PalGuard binaries is restricted by [LICENSE](LICENSE); you may share the official [Releases page](https://github.com/NaN-De-NaN/PalGuard-Releases/releases). Third-party software remains governed by its own license terms; see [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt).
