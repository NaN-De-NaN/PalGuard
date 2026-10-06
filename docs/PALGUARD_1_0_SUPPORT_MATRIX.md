# PalGuard 1.0 — Supported Scope / サポート範囲

- Product milestone: **PalGuard 1.0**
- Package / installer version: **2.1.1** (see "Versioning" below; maintenance preparation, not yet published)
- Desktop shell: **Tauri 2** (the legacy Electron app is withdrawn and not shipped)
- Targets: Palworld **Steam client** (`<Steam library>\steamapps\common\Palworld`) and **Windows Dedicated Server** (`PalServer.exe` root), selected explicitly in the UI
- First-class host: the maintainer's Windows x64 PC; native helper observation is pinned to the current maintainer tuple `10.0 / build 26300 / workstation / amd64` (observed 2026-10-06). This records one host baseline and does not authorize other Windows builds, ARM64, or Server hosts.

## 1. Permanent safety guarantees

| Guarantee | 1.0 behavior |
|---|---|
| Palworld save data / user data | **Never read for mutation, never written** |
| Unknown / unmanaged files | Never auto-deleted, moved, renamed, adopted, or added to a bundle |
| Steam Workshop content | Read-only; no subscribe/unsubscribe/metadata change by PalGuard (user acts in Steam) |
| Every supported write | Validate → Plan → Preview → explicit approval → Backup → Apply → Verify → Commit or Rollback |
| Interrupted write | Durable journal; the next session shows a recovery entry and blocks other writes until it is resolved |
| Links / junctions / reparse points, traversal, absolute archive entries | Rejected (fail-closed) |
| Ambiguous / unsupported / unknown state | Shown as such; no operation is offered |
| Conflict winner / load order | Never chosen automatically; only a user-selected UE4SS mods.txt order is applied after Preview + approval |
| WebView | No filesystem or shell authority; all security decisions are made in the Rust backend |

## 2. Artifact support matrix

| Artifact | Detect / diagnose | Install | Enable / Disable | Update | Uninstall | Recovery |
|---|---|---|---|---|---|---|
| Manual PAK (`Pal\Content\Paks\*.pak`, direct child) | ✅ | ✅ single + batch (2–64), external `.pak` only, no-replace | ✅ single + batch (rename ↔ `.pak.disabled`) | — (uninstall + install) | ✅ **PalGuard-installed only** (single + batch) | ✅ |
| LogicMod PAK (`Pal\Content\Paks\LogicMods\*.pak`, direct child) | ✅ | ✅ single | ✅ | ✅ PalGuard-managed only | ✅ PalGuard-managed only | ✅ |
| Whole-MOD bundle (managed LogicMod PAK + user-declared Lua/native members) | ✅ candidates + revalidation | Register / unregister (PalGuard metadata only) | ✅ one logical operation: PAK toggle + the members' UE4SS `mods.txt` entries (Lua/native files are never moved or deleted) | PAK-only bundle: LogicMod update. With Lua/native members: ❌ | PAK-only bundle: LogicMod uninstall. With Lua/native members: ❌ | ✅ (mods.txt journal linked to the PAK step) |
| UE4SS Lua mod (`<UE4SS>\Mods\<Name>\Scripts\main.lua`) | ✅ | ❌ | ✅ via `mods.txt` `<Name> : 1/0`, only as a registered Whole-MOD member and only when one mods.txt is provably authoritative | ❌ | ❌ | ✅ |
| UE4SS C++/native mod (`<UE4SS>\Mods\<Name>\dlls\*.dll`) | ✅ as candidates | ❌ | ✅ same rule as Lua | ❌ | ❌ | ✅ |
| UE4SS core | ✅ layout / version evidence / ambiguity explanation | — | — | Preview for all roots; **real apply only under the PM-20 exact proof contract** | ❌ | ✅ |
| PalSchema | ✅ + official release catalog | ❌ (assessment only) | ❌ | ❌ (transaction engine is proof-only) | ❌ | — |
| Steam Workshop packages (client, `steamapps\workshop\content\1623730`) | ✅ Info.json summary + correlation | ❌ | **USER_MEDIATED_ONLY**: PalGuard opens the official item page; the user subscribes/unsubscribes in Steam | ❌ | ❌ | — |
| Load order: UE4SS `mods.txt` | ✅ | — | — | ✅ reorder of user-selected installed mod entries (built-ins, `Keybinds`, comments, unknown lines keep position) | — | ✅ |
| Load order: `ActiveModList`, PAK priority | ✅ diagnostics | — | — | ❌ unsupported (no official ordering semantics) | — | — |
| Profiles (desired enabled/disabled state) | ✅ difference, change plan, backup targets | — | Hand-off to existing approval-bound operations | — | — | — |
| Dedicated Server (Windows): `Mods\PalModSettings.ini` `ActiveModList` | ✅ packages, `IsServer` evidence, InstallManifest, deployed files, restart-required state | ❌ | ✅ add/remove one `ActiveModList` entry (restart the server yourself) | ❌ (loader redeploys on Version change) | ❌ Workshop source removal / deployed-file cleanup | ✅ |
| Dedicated Server launch options (`-workshopdir`, …), server start/stop | shown as not observed | — | — | — | — | — |
| Linux dedicated server, non-Steam builds, macOS | ❌ unsupported | | | | | |

✅ supported · ❌ not supported (shown as unsupported) · — not applicable

### Ownership rules

- Uninstall / update authority comes **only** from PalGuard's own committed transaction provenance bound to the current root identity. Filename, path, Workshop ID, or name similarity never grants ownership.
- Registration scope: bound to the exact approved set. Registration and unregistration write only PalGuard app-data metadata, never MOD files. If the bundle state itself cannot be read (corrupt/edited record), Whole-MOD and profile planning stop instead of treating it as "no bundles".
- Whole-MOD membership is **user-declared**: PalGuard records the exact set the user approved (paths, sizes, SHA-256) but never claims the files are proven to be the same MOD. Any drift (missing, changed, root mismatch, lost provenance, both `.pak` and `.pak.disabled` present) marks the bundle **要再確認 (STALE)** and blocks all operations.
- Lua and native members are enabled/disabled **only** through their UE4SS `mods.txt` entry, together with the PAK, as one logical operation. Their files are never renamed, moved, or deleted, and they have no install/update/uninstall authority. A standalone PAK toggle of a bundle anchor remains available but is not a Whole-MOD operation.

### mods.txt authority (UE4SS official behavior)

PalGuard edits `mods.txt` only when exactly one file is authoritative: one UE4SS root, no official-loader UE4SS (`Mods\NativeMods\UE4SS`), no `ControllingModsTxt` or `ModsFolderPaths` override in `UE4SS-settings.ini`, no `UE4SS_MODS_PATHS` environment variable, and an existing UTF-8 `mods.txt` without duplicate or malformed entries. In addition, the game's own process environment (`UE4SS_MODS_PATHS` is read with `getenv` inside the game) and launch setup cannot be observed from PalGuard, so PalGuard's own environment is **not** proof. PalGuard requires positive evidence from the most recent real run: `UE4SS.log` (recreated on every launch) must list exactly one mods directory equal to this `Mods` folder, no `UE4SS_MODS_PATHS` override, no controlling mods.txt, and only this `mods.txt` in its "Starting mods (from mods.txt (…))" lines. `ModsFolderPath` overrides (root or legacy settings) and a game-specific working directory also block. Missing, old-format, or inconclusive logs BLOCK every mods.txt write (Whole-MOD Lua/native toggle, load-order apply). Residual limit: a launch environment changed after the last run cannot be detected by any local tool; re-launching Palworld refreshes the evidence. A mod folder containing `enabled.txt` bypasses mods.txt upstream, so PalGuard blocks changes for it. New entries are inserted directly above `Keybinds` as the official guide instructs.

### Dedicated server authority

A configured `WorkshopRootDir` is read only when it lies inside the selected server root or equals the Workshop scope of the Steam library containing that root; any other path returns `EXTERNAL_WORKSHOP_ROOT_REQUIRES_EXPLICIT_APPROVAL` and nothing outside is read (the config string is never read authority). Only `ActiveModList` membership is edited (official: removing an entry disables the mod after restart). Enabling requires a unique PackageName with an `IsServer: true` InstallRule. The server must be stopped (`PalServer.exe` process gate). PalGuard never starts/stops the server, never changes launch options, never deletes Workshop sources or deployed files, and never reads the server's save directory.

## 3. Backup and recovery

- Every write transaction backs up the affected file into PalGuard's app-data folder **before** any change, verifies the backup (size + SHA-256), applies with no-replace semantics, and verifies the result.
- On any failure the transaction rolls back from the verified backup. If rollback itself cannot be proven, the journal stays `RECOVERY_REQUIRED` and PalGuard blocks every other write until the user runs the recovery entry shown in the UI.
- Backups and journals are retained (never auto-deleted).
- PalGuard metadata (Whole-MOD bundles, profiles) lives in `%APPDATA%\com.palguard.app\palguard-metadata-v1\`. Records are create-new and tamper-evident; a corrupted or edited record stops the feature (fail-closed) instead of being trusted.

## 4. Distribution

- Installer: Tauri 2 NSIS, per-user (`%LOCALAPPDATA%\PalGuard`), **not code-signed** (SmartScreen warning expected).
- The read-only native observation helper `b1_helper.exe` ships next to `PalGuard.exe`; release builds never load a helper from the source tree.
- License: the README declares MIT; a `LICENSE` file must be added by the maintainer before publishing. The installer metadata does not assert a license until then.

## 5. Versioning

PalGuard `1.1.1` and `1.2.1` were published GitHub releases of the withdrawn Electron application. Semantic versions must not go backwards, so the first Tauri release of the **PalGuard 1.0 product milestone** is published as package version **2.0.0** (major bump: new desktop shell, new installer, no settings migration from the Electron app). "PalGuard 1.0" names the product milestone; `2.0.0` is the installer/package version. `npm run version-check` keeps `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and `Cargo.lock` aligned.
