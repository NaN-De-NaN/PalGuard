# PalGuard (English)

PalGuard is a Windows desktop tool that **safely** diagnoses and manages Palworld (Steam, Windows) MOD environments.
Every change goes through Preview → your approval → backup → apply → verify, and rolls back automatically on failure.
**Save data is never modified.**

> PalGuard 1.0 is the new Tauri application. The previous Electron releases (v1.1.1 / v1.2.1) were withdrawn for safety reasons. Do not use them.

## What 1.0 does

- **Scan and diagnose** Manual PAK, LogicMod, UE4SS, Lua, PalSchema, and Workshop artifacts read-only.
- **Manual PAK**: install (single / batch), enable / disable (single / batch), uninstall of PAKs PalGuard installed.
- **LogicMod PAK**: install, enable / disable, update and uninstall of PalGuard-managed PAKs.
- **Whole-MOD bundles**: register a managed LogicMod PAK together with the Lua / native candidates *you* select. Membership is revalidated on every check; any drift marks the bundle STALE and blocks operations.
- **Profiles**: save a desired enabled/disabled state and preview the difference, required operations, and backup targets.
- **Dependency / conflict / load-order diagnostics** without automatic winners.
- **Steam Workshop correlation** between Info.json packages and installed files (Workshop is never modified).
- **UE4SS / PalSchema** version evidence, official releases, update plan preview, and recovery of interrupted transactions.
- **Diagnostic report export** (Markdown / JSON).

## What 1.0 does not do (shown as unsupported)

Lua / native DLL mutation, load-order or `PalModSettings.ini` changes, Workshop subscription or file changes, deleting or updating MODs not installed by PalGuard, automatic cleanup of unknown files, dedicated servers, non-Steam builds, and non-Windows hosts. See the [support matrix](docs/PALGUARD_1_0_SUPPORT_MATRIX.md).

## Install

Download `PalGuard_2.0.0_x64-setup.exe` from [Releases](https://github.com/NaN-De-NaN/PalGuard/releases) and run it (no administrator rights required). The installer is not code-signed, so Windows SmartScreen shows a warning ("More info" → "Run anyway").

## Use

1. Quit Palworld and make sure Steam is not updating it.
2. Select `...\steamapps\common\Palworld` and press Scan.
3. For any change, open its Preview, check targets and backups, then approve.
4. Rescan afterwards. If a change was interrupted, PalGuard shows a recovery entry on the next start and blocks other writes until recovery completes.

Versioning: "PalGuard 1.0" is the product milestone; the package version is `2.0.0` because `1.1.1` and `1.2.1` were already published.

## Development

`npm ci`, `npm run dev`, `npm test`, `npm run test:rust`, `npm run typecheck`. Release steps: [docs/RELEASE_CHECKLIST.md](docs/RELEASE_CHECKLIST.md).

## License

MIT License
