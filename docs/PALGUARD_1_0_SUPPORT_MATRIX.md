# PalGuard 1.0 — Supported Scope / サポート範囲

- Product milestone: **PalGuard 1.0**
- Package / installer version: **2.0.0** (see "Versioning" below)
- Desktop shell: **Tauri 2** (the legacy Electron app is withdrawn and not shipped)
- First-class target: the maintainer's Windows 10/11 x64 PC, Palworld **Steam client** (`<Steam library>\steamapps\common\Palworld`)

## 1. Permanent safety guarantees

| Guarantee | 1.0 behavior |
|---|---|
| Palworld save data / user data | **Never read for mutation, never written** |
| Unknown / unmanaged files | Never auto-deleted, moved, renamed, adopted, or added to a bundle |
| Steam Workshop content | Read-only; no subscribe/unsubscribe/metadata change |
| Every supported write | Validate → Plan → Preview → explicit approval → Backup → Apply → Verify → Commit or Rollback |
| Interrupted write | Durable journal; the next session shows a recovery entry and blocks other writes until it is resolved |
| Links / junctions / reparse points, traversal, absolute archive entries | Rejected (fail-closed) |
| Ambiguous / unsupported / unknown state | Shown as such; no operation is offered |
| Conflict winner / load order | Never chosen or changed automatically |
| WebView | No filesystem or shell authority; all security decisions are made in the Rust backend |

## 2. Artifact support matrix

| Artifact | Detect / diagnose | Install | Enable / Disable | Update | Uninstall | Recovery |
|---|---|---|---|---|---|---|
| Manual PAK (`Pal\Content\Paks\*.pak`, direct child) | ✅ | ✅ single + batch (2–64), external `.pak` only, no-replace | ✅ single + batch (rename ↔ `.pak.disabled`) | — (uninstall + install) | ✅ **PalGuard-installed only** (single + batch) | ✅ |
| LogicMod PAK (`Pal\Content\Paks\LogicMods\*.pak`, direct child) | ✅ | ✅ single | ✅ | ✅ PalGuard-managed only | ✅ PalGuard-managed only | ✅ |
| Whole-MOD bundle (managed LogicMod PAK + user-declared Lua/native members) | ✅ candidates + revalidation | Register / unregister (PalGuard metadata only) | PAK-only bundle: via LogicMod PAK operation. Bundle with Lua/native members: **blocked** | same rule | same rule | n/a (no MOD file write) |
| Lua scripts (UE4SS `Mods\<Name>\Scripts\main.lua`) | ✅ | ❌ | ❌ | ❌ | ❌ | — |
| Native DLL-shaped files under UE4SS `Mods` | ✅ as UNKNOWN candidates | ❌ | ❌ | ❌ | ❌ | — |
| UE4SS core | ✅ layout / version evidence / ambiguity explanation | — | — | Preview for all roots; **real apply only under the PM-20 exact proof contract** | ❌ | ✅ |
| PalSchema | ✅ + official release catalog | ❌ (assessment only) | ❌ | ❌ (transaction engine is proof-only) | ❌ | — |
| Steam Workshop packages (`steamapps\workshop\content\1623730`) | ✅ Info.json summary + correlation with installed files | ❌ | ❌ | ❌ | ❌ | — |
| Load order (`PalModSettings.ini`, `ActiveModList`, PAK priority) | ✅ hard-constraint diagnostics, cycles | — | — | ❌ **mutation unsupported in 1.0** | — | — |
| Profiles (desired enabled/disabled state) | ✅ difference, change plan, backup targets | — | Hand-off to existing approval-bound operations | — | — | — |
| Dedicated server, non-Steam builds, Linux/macOS | ❌ unsupported | | | | | |

✅ supported · ❌ not supported (shown as unsupported) · — not applicable

### Ownership rules

- Uninstall / update authority comes **only** from PalGuard's own committed transaction provenance bound to the current root identity. Filename, path, Workshop ID, or name similarity never grants ownership.
- Registration scope: bound to the exact approved set. Registration and unregistration write only PalGuard app-data metadata, never MOD files. If the bundle state itself cannot be read (corrupt/edited record), Whole-MOD and profile planning stop instead of treating it as "no bundles".
- Whole-MOD membership is **user-declared**: PalGuard records the exact set the user approved (paths, sizes, SHA-256) but never claims the files are proven to be the same MOD. Any drift (missing, changed, root mismatch, lost provenance, both `.pak` and `.pak.disabled` present) marks the bundle **要再確認 (STALE)** and blocks all operations.
- Lua and native companions have no established safe enable/disable/uninstall semantics, so a whole-MOD operation that would only change the PAK and leave scripts running is blocked. The PAK component can still be operated on individually.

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
