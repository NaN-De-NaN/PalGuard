# PalGuard Current State

- Repository: `NaN-De-NaN/PalGuard`
- State type: Dynamic repository source of truth
- Updated: 2026-10-08 (Asia/Tokyo)
- Live Git verification required: Yes

> This file intentionally summarizes the current actionable state. Historical Stage detail belongs in `docs/audits/` and Git history rather than accumulating indefinitely here.

## 1. Current Decision

```text
Current Track: PALGUARD_2_1_1_PUBLIC_RELEASE / PUBLISHED / PASS / COMPLETE
Product Milestone: PalGuard 2.1.1 public release complete
Package Version: 2.1.1
Desktop Shell: TAURI_2
Distribution Model: PROPRIETARY_FREEWARE
Development Repository: PUBLIC
Public Distribution: NaN-De-NaN/PalGuard-Releases
Release: v2.1.1 / PUBLISHED
Support Target: Windows x64 / Steam client + supported Windows Dedicated Server
Supported Product Scope: Safe MOD diagnosis and supported management operations
Real Palworld Writes (this build/smoke Stage): 0
Supported real-write model: OPERATION_SPECIFIC_ONLY (Validate -> Plan -> Preview -> User Approval -> Backup -> Apply -> Verify -> Commit or Rollback)
Save/User-data Writes: PROHIBITED
Supported scope: docs/PALGUARD_1_0_SUPPORT_MATRIX.md
Release steps: docs/RELEASE_CHECKLIST.md
```

## PalGuard 2.1.1 Public Release Closure (2026-10-08)

```text
Stage: PALGUARD_2_1_1_PUBLIC_RELEASE / PUBLISHED / PASS / COMPLETE
Version: v2.1.1
Release Date: 2026-10-08
Release Repository: NaN-De-NaN/PalGuard-Releases
Release URL: https://github.com/NaN-De-NaN/PalGuard-Releases/releases/tag/v2.1.1
Release: PUBLIC / NON-PRERELEASE
Assets: 2 / UPLOADED / SHA-256 VERIFIED
Installer: PalGuard_2.1.1_x64-setup.exe
Installer SHA-256: 77E4D826DE43D8C5AB86E275C496C04B6230F5D295F83DD2B6B0B291F71FC40B
Docs: PalGuard_2.1.1_Docs.zip
Docs SHA-256: F52DFC6A8C29C58E2B8B08468A95FD2013210667CA5BF0A196190272386A4BC5
Windows Installer Build: PASS
Windows Install Smoke: PASS
Windows Launch Smoke: PASS
Real Palworld Writes: 0
```

The earlier build/smoke section below preserves its pre-publication snapshot; the release status above is current.

## PalGuard 2.1.1 Windows Release Build & Smoke (2026-10-06)

```text
Stage: PALGUARD_2_1_1_WINDOWS_RELEASE_BUILD_AND_SMOKE / PASS / COMPLETE
Source commit: 4178dad
Installer: PalGuard_2.1.1_x64-setup.exe
Installer size: 4,923,435 bytes
Installer SHA-256: 77E4D826DE43D8C5AB86E275C496C04B6230F5D295F83DD2B6B0B291F71FC40B
Native helper SHA-256: D0BDE94476905E3E692ED83D308CE77EB834EB59F21981508A2D16B9FC38ACE0
Windows installer build: PASS
Install smoke: PASS
Launch smoke: PASS
Tauri NSIS tool cache: existing verified cache accepted; makensis executed from %LOCALAPPDATA%\tauri\NSIS
Real Palworld Writes: 0
Public release: NOT YET PUBLISHED
Release readiness: READY_FOR_2_1_1_PUBLIC_RELEASE
Git commit / push / tag / release for this closure: NONE
Next: PALGUARD_2_1_1_PUBLIC_RELEASE
```

## PalGuard 2.1.1 Maintenance Release Preparation (2026-10-06)

```text
Stage: PALGUARD_2_1_1_MAINTENANCE_RELEASE_PREPARATION / PASS / COMPLETE
Package version: 2.1.1
Included maintenance: Tauri 2.12 / Vite 7.3 security maintenance; exact Windows native host baseline 26300 restore
Canonical Windows Rust suite: 413 passed / 0 failed / 1 ignored
Validation: npm ci PASS; version-check PASS; typecheck PASS; npm test PASS; native helper Release|x64 rebuild PASS; build:web PASS; single-threaded Windows Rust PASS
Real Palworld Writes: 0
Public release: NOT YET
Installer build: NOT PERFORMED / FOLLOW-UP STAGE
Installer smoke: NOT PERFORMED / FOLLOW-UP STAGE
Release Preparation: READY_FOR_WINDOWS_INSTALLER_BUILD_AND_SMOKE
Git: main based on 0ebd3be; uncommitted; no push / no tag / no release
Next: PALGUARD_2_1_1_WINDOWS_RELEASE_BUILD_AND_SMOKE
```

## Windows Rust Baseline Restore (2026-10-06)

```text
Stage: PALGUARD_WINDOWS_RUST_BASELINE_RESTORE / COMPLETE
Root cause: exact native host tuple gate was stale; current RtlGetVersion + IsWow64Process2 observation differed only in buildNumber
Old tuple: 10.0 / build 26200 / workstation / amd64
Observed current tuple: 10.0 / build 26300 / workstation / amd64
Minimal fix: synchronize the exact build gate across native helper, Rust and TypeScript validation, and helper response schema; no range or alternate host support
Canonical Windows Rust suite: 413 passed / 0 failed / 1 ignored
Real Palworld Writes: 0
Git: commit 0ebd3be; main / origin/main synchronized; 2.1.1 not yet released
```

## Tauri 2.12 / Vite 7.3 Security Maintenance Closure (2026-10-06)

```text
Stage: PALGUARD_TAURI_2_12_VITE_7_3_SECURITY_MAINTENANCE / COMPLETE
Tauri runtime: 2.12.0
tauri-build: 2.7.0
@tauri-apps/api / @tauri-apps/cli: 2.12.1 / 2.12.1
Rust MSRV: 1.90
Vite resolved: 7.3.7
Legacy containment: electron-vite 5.0.0 / unchanged
Validation: npm ci PASS; typecheck PASS; build:web PASS; npm test PASS; tauri:build PASS
Canonical Windows Rust suite (Release|x64 helper; single-threaded):
  baseline 737e8d8: 393 passed / 20 failed / 1 ignored
  maintenance tree: 393 passed / 20 failed / 1 ignored
  failed-test set difference: 0
Dependency regression: NOT OBSERVED
AC-5: PASS_WITH_PRE_EXISTING_BASELINE_FAILURE
Pre-existing Rust failures: NOT FIXED / NOT ABSORBED INTO THIS STAGE
Real Palworld writes: 0
Commit / Push / Release: NONE
```

## PalGuard 2.1.0 Release Closure (2026-09-28)

```text
Stage: PALGUARD_2_1_0_RELEASED / CLOSED
Private development repository: NaN-De-NaN/PalGuard
Public distribution repository: NaN-De-NaN/PalGuard-Releases
Version: 2.1.0
Release preparation commit: b27e9b5
v2.1.0 GitHub Release: PUBLISHED / NON-PRERELEASE
Selected Feature Pack: INTEGRATED / REVIEWED / WINDOWS_HUMAN_REVIEW_PASS
Windows junction/reparse runtime: PASS / FAIL-CLOSED
Windows release installer build: PASS
Installer install: PASS
Installed launch: PASS
Human UI Review: PASS
Real Palworld writes during Selected Feature Pack review/release: 0
Public release: PASS
Distribution: PROPRIETARY FREEWARE / source private
PR: NOT APPLICABLE - branch was fast-forward integrated before PR creation
```

Release assets:

| Asset | SHA-256 |
| --- | --- |
| PalGuard_2.1.0_x64-setup.exe | ED7B6274DCB8D4A2D8221250152D085745DDD93428C3ACBCEC9EB41EDB2849AC |
| PalGuard_2.1.0_Docs.zip | 92FE5182B1443E2225C04CC74E017229B9435267E266FFFC9A7D86B48C59358F |

Current next: 2.1.0 is complete. Future development remains need-driven and requires a separately approved Stage.
## PalGuard 2.0.0 Release Closure (2026-09-28)

```text
Stage: PALGUARD_2_0_0_RELEASED / CLOSED
Private development repository: NaN-De-NaN/PalGuard
Public distribution repository: NaN-De-NaN/PalGuard-Releases
Version: 2.0.0
Live Git baseline before this documentation sync: branch `main`; HEAD `f060222`; `main == origin/main`; worktree clean
v2.0.0 GitHub Release: PUBLISHED / NON-PRERELEASE
Windows release installer build: PASS
Installer install: PASS
Installed launch: PASS
Human UI Review: PASS
Freeware license finalization: PASS
Third-party license audit: PASS
Public release: PASS
Distribution: PROPRIETARY FREEWARE / source private
```

Release assets:

| Asset | SHA-256 |
| --- | --- |
| `PalGuard_2.0.0_x64-setup.exe` | `731657C7974D4F16B5B5ACB193673D6CECF918B25CB1E4A5323F08584812B4A4` |
| `PalGuard_2.0.0_Docs.zip` | `DBE7B19384DF9E1D202C4428814BB9F7DAEED2034EE4EE546CD9C68D0C5B9231` |

Current next: 2.0.0 is complete. Future development is need-driven and requires a separately approved Stage. No future feature or real-environment operation is authorized by this roadmap sync.

## Selected Feature Pack (2026-09-28, post-2.0.0)

```text
Stage 1: PALGUARD_STATE_HISTORY_AND_SAFETY_CENTER — COMPLETE
Stage 2: PALGUARD_COMPARISON_AND_WHAT_IF_ANALYSIS — COMPLETE
Integration: main / v2.1.0 released / feature branch deleted
Real Palworld writes / save-data access: 0 / 0
New write surfaces: PalGuard app-data only (scan-snapshots-v1 records, reports/*.zip)
Handoff: docs/handoffs/PALGUARD_SELECTED_FEATURE_PACK_HANDOFF.md
```

| Feature | Backend / UI | Authority |
| --- | --- | --- |
| Update Checker | `check_palguard_update`, `open_palguard_release_page` / `UpdateCheckCard` | Fixed GitHub `releases/latest` endpoint of `PalGuard-Releases`; notify only; no download/install/execute |
| Scan History / Previous Diff | `record_scan_snapshot`, `list_scan_snapshots`, `compare_scan_snapshot` / Safety Center | App-data `scan-snapshots-v1` only; complete scans only; same-lineage comparison; no pruning |
| Known-good Snapshot | same model, `kind = known-good` | Comparison baseline only: not a backup, not rollback/ownership authority, no restore |
| Post-Game-Update Check | `compare_scan_snapshot` (fresh scan vs Known-good, else latest history) | Difference observed does not mean a Palworld update caused it; no appmanifest dependency |
| Support Diagnostic Pack | `export_support_pack` | ZIP in app-data `reports`; existing redacted report + backend re-check for paths/credentials/authority tokens |
| Backup Browser | `browse_palguard_backups` | Read-only over known transaction namespaces; malformed/unknown fail closed; no restore/delete |
| Safe Cleanup Preview | `preview_cleanup_candidates` | Preview only; `PALGUARD_MANAGED` only with committed install provenance; nothing recommended; no Apply |
| Preflight Check | renderer aggregation (`safetyAnalysis.ts`) | `NO_KNOWN_PALGUARD_BLOCKER` / `ATTENTION` / `PALGUARD_ACTION_BLOCKED` / `CHECK_INCOMPLETE`; never "safe" |
| Profile Compare | `compare_profiles` / Analysis panel | Read-only; Current↔Profile and Profile↔Profile share one vocabulary; apply stays in the existing Profile plan flow |
| Conflict Visualizer | renderer SVG over `InventoryResult.relationships` | Candidate ≠ incompatibility; no winner; no evidence ≠ no conflict; raw evidence shown |
| Load-order What-if | `simulateLoadOrder` over read-only `read_ue4ss_mods_txt` | In-memory only; never writes mods.txt; apply stays in the existing mods.txt Preview/approval flow |

Future candidates (recorded, not implemented):

| Candidate | Status |
| --- | --- |
| Profile Import / Export | FUTURE_CANDIDATE / NOT AUTHORIZED |
| MOD state timeline | FUTURE_CANDIDATE / NOT AUTHORIZED |
| Recovery Center enhancement | FUTURE_CANDIDATE / NOT AUTHORIZED |
| MOD update candidate detection | FUTURE_CANDIDATE / NOT AUTHORIZED |
| Workshop information enhancement | FUTURE_CANDIDATE / NOT AUTHORIZED |
| Compatibility Rules DB | FUTURE_CANDIDATE / NOT AUTHORIZED |
| PalGuard-managed Cleanup Apply | FUTURE_CANDIDATE / NOT AUTHORIZED |
| MOD-set shareable Manifest | FUTURE_CANDIDATE / NOT AUTHORIZED |
| Dedicated Server Profile | FUTURE_CANDIDATE / NOT AUTHORIZED |
| Client / Dedicated Server sync diagnostics | FUTURE_CANDIDATE / NOT AUTHORIZED |
| MOD Notes / Tags | FUTURE_CANDIDATE / NOT AUTHORIZED |
| Multiple Palworld environment management | FUTURE_CANDIDATE / NOT AUTHORIZED |
| Portable diagnostic mode | FUTURE_CANDIDATE / NOT AUTHORIZED |
| Expert Evidence View | FUTURE_CANDIDATE / NOT AUTHORIZED |

> The dated completion, audit, and Stage records below are historical evidence. Their branch, release-readiness, PM activity, and next-action statements describe the time of those records; they do not override the current decision and 2.1.0 closure above.

## PalGuard 1.0 Extended Completion (2026-09-25)

```text
Result: PALGUARD_1_0_EXTENDED_CLOUD_READY / WINDOWS_FINAL_VERIFICATION_REQUIRED
Phase 1 Whole-MOD Lua/native lifecycle: COMPLETE (7d8f876)
Phase 2 Evidence-backed load-order apply: COMPLETE for UE4SS mods.txt (7d8f876); ActiveModList / PAK order UNSUPPORTED
Phase 3 Windows Dedicated Server: COMPLETE to ActiveModList authority (b7bf4d6)
Phase 4 Workshop management: USER_MEDIATED_ONLY (7c015c5)
Real client / server writes, Steam account mutations: 0 / 0 / 0
```

Official sources used (fetched 2026-09-25; docs.ue4ss.com, docs.palworldgame.com, partner.steamgames.com were egress-blocked in the cloud session):

- RE-UE4SS repository docs `docs/installation-guide.md` (Multiple Mods Directories, `UE4SS_MODS_PATHS`, ControllingModsTxt), `docs/guides/installing-a-c++-mod.md` (mods.txt enable, "do not move up!" Keybinds, enabled.txt "does not allow load ordering and bypasses mods.txt"), `docs/guides/creating-a-lua-mod.md`, and upstream `UE4SS/src/UE4SSProgram.cpp` `start_mods` (parser rules, load order, enabled.txt pass).
- Pocketpair PalworldModUploader `docs/en/04-Tech.md` / `02-Package.md` (PalModSettings.ini keys, ActiveModList as a set of enabled PackageNames, IsServer InstallRule, install paths, restart deployment); Palworld Server Guide 1.0.0 as quoted in `docs/audits/PALWORLD_1_0_OFFICIAL_MOD_SPEC_AUDIT.md`.
- Valve `ValveSoftware/source-sdk-2013` `src/public/steam/isteamugc.h` and `steam_api.h` (UGC subscribe/unsubscribe/subscribed-items take no AppID; app context via launch-as-app or development app-ID file).

Implemented:

- `config_edit`: journaled, verified config-file replacement (namespace `config-edit-v1`, joins the shared write interlock; the parent directory is held during apply/rollback).
- `ue4ss_mods_txt`: upstream-faithful parser/serializer, single-authority resolution, Whole-MOD member toggles, and user-selected reorder with hard-constraint/cycle checks; commands `read_ue4ss_mods_txt`, `prepare/execute_ue4ss_load_order`, `discover_config_edit_recovery`, `recover_config_edit`.
- Whole-MOD lifecycle: `prepare/execute_whole_mod_lifecycle` (PAK toggle + linked mods.txt edit, rollback/recovery by the observed PAK state).
- `dedicated_server`: `scan_dedicated_server`, `prepare/execute_server_mod_toggle`; UI target switch Steam client / Dedicated server.
- Workshop: management mode `USER_MEDIATED_ONLY`, official item page URL, `open_workshop_item_page`.

Audit (extended scope):

- BLOCKER 0
- HIGH 0
- MEDIUM 3 fixed: parent-directory hold during config replace; whitespace-only mods.txt lines treated as ignored (upstream parity); drive-root `WorkshopRootDir` rejected.
- Also fixed during implementation: the DLL companion shape match; lifecycle defaults replaced with explicit blockers.
- LOW deferred: a linked PAK recovery in an unexpected state stays blocked until manual review (no in-app acknowledge).
- Follow-up safety-boundary review (2026-09-25), both fixed:
  - `WorkshopRootDir` (untrusted config) is read only inside the selected server root or at the Workshop scope of its own Steam library; otherwise `EXTERNAL_WORKSHOP_ROOT_REQUIRES_EXPLICIT_APPROVAL`, and nothing is read.
  - mods.txt authority requires last-run `UE4SS.log` evidence: exactly one mods directory equal to this `Mods`, no `UE4SS_MODS_PATHS` line, no controlling mods.txt, only this mods.txt parsed. `ModsFolderPath` and game-specific working-directory redirects also block. PalGuard's own environment is no longer treated as proof. Residual: a launch environment changed after the last run is undetectable locally.

Windows remaining: docs/RELEASE_CHECKLIST.md (steps 1–12 plus 11a–11g; the synthetic dedicated-server fixture Apply is the only write).

## PalGuard 1.0 Final Independent Audit (2026-09-25)

```text
Scope: main..HEAD (2af4de2, cddecfc, ac87bf6, db3f2c0), adversarial review
Result: CLOUD_AUDIT_PASS / WINDOWS_FINAL_VERIFICATION_REQUIRED
BLOCKER: 0
HIGH: 2 fixed
MEDIUM: 4 fixed
LOW: deferred (below)
```

Fixed:

- HIGH: profile planning treated unreadable/corrupt Whole-MOD state as "no bundles" (`unwrap_or_default`), which could hand off a PAK of a companion bundle. `bundle_views` now returns an error, and the plan is BLOCKED with `WHOLE_MOD_STATE_UNAVAILABLE`.
- HIGH: release builds preferred `CARGO_MANIFEST_DIR/../tmp/.../b1_helper.exe` over the bundled sidecar when the source tree existed. The dev helper is now debug-build only.
- MEDIUM: a profile plan with a global blocker still carried hand-off item ids and backup targets. They are now cleared in the backend; the renderer parser rejects them and the UI shows hand-off only for READY_FOR_PREVIEW.
- MEDIUM: a re-registered, identical Whole-MOD set collided with the unregistered record (same bundle id). The id now also binds the registration time.
- MEDIUM: Workshop package directories and their subdirectories were not held during reading. Each is now held with the reparse-checked directory lock.
- MEDIUM: the installer metadata asserted `license: MIT` without a LICENSE file. That field is removed; adding a LICENSE file is a maintainer publish step.

Verified without change:

- Lockfile: 269 entries removed (electron-builder tree), 0 added, 0 changed apart from the root version; `npm ci` and `npm ls --all` succeed.
- Releases 1.1.1 and 1.2.1 are published, so 2.0.0 is required (no semver downgrade).
- Non-Windows stubs are `cfg(not(windows))`-exclusive and fail closed; Windows code is unchanged.
- The containment runtime-only filter excludes only the trailing `mod tests`.

Deferred LOW:

- Membership fingerprints use size + SHA-256, not the NTFS file ID (content-identical replacement is accepted as the same member).
- Profiles bind the root by path, not NTFS identity (the hand-off re-validates through existing transactions).
- Legacy Electron dev dependencies remain for the containment build and typecheck; they are not shipped.
- A same-second re-registration returns METADATA_RECORD_EXISTS (retry).

Validation (Linux): version-check PASS; typecheck PASS; npm test (renderer 86/86, contracts 64/64, containment 20/20); build:web PASS; cargo check PASS; `tauri build --no-bundle` PASS; cargo test 251 pass / 35 fail, and the failing set is identical to main + portability-only patch (234 pass / 35 fail).

Windows remaining: docs/RELEASE_CHECKLIST.md steps 1–12.

## PalGuard 1.0 Completion Run (2026-09-25)

```text
Branch: claude/palguard-1-0-completion-fh6cxl (not merged; no tag; no GitHub Release)
Macro Phase 1 Whole-MOD Management: COMPLETE (2af4de2)
Macro Phase 2 Supported Lifecycle: COMPLETE (2af4de2; existing lifecycle reused, whole-MOD operation contract added)
Macro Phase 3 Profiles / Dependency / Conflict / Load Order: COMPLETE (cddecfc)
Macro Phase 4 Workshop / Detection Coverage: COMPLETE (ac87bf6)
Macro Phase 5 Release Readiness: COMPLETE (cloud-verifiable); Windows installer build + smoke UNVERIFIED
Real Palworld Writes / Deletes / Renames in this run: 0 / 0 / 0
Save/User-data Writes: 0
```

Implemented:

- Whole-MOD: `prepare_whole_mod_registration` / `register_whole_mod_bundle` (approval-digest bound, exact user-declared set, size + SHA-256) / `list_whole_mod_bundles` (revalidation: root identity, content, toggle-aware anchor, managed provenance; drift -> STALE) / `unregister_whole_mod_bundle` (append-only tombstone). Records only in `%APPDATA%\com.palguard.app\palguard-metadata-v1\`. One Lua + one native candidate is not ambiguous; competing same-role candidates are.
- Lifecycle: existing Manual PAK (install single/batch, enable/disable single/batch, provenance-only uninstall single/batch), LogicMod (install, toggle, managed update/uninstall, recovery), and UE4SS (preview, PM-20-bound real apply, recovery) are the 1.0 lifecycle. Whole-MOD operations delegate to the PAK transaction only for PAK-only bundles; bundles with Lua/native members block whole operations (`UNSUPPORTED_COMPANION_MUTATION`). Manual PAK update = uninstall + install.
- Profiles: `save_profile` / `list_profiles` / `delete_profile` / `plan_profile` (fresh scan -> difference -> operations mapped to existing approval-bound transactions -> backup targets; collisions, protected/unsupported locations, missing items, companion bundles blocked; conflict/REQUIRES warnings; load-order mutation `UNSUPPORTED_IN_1_0`). UI hands Manual PAK changes to the existing batch Preview.
- Workshop: `correlate_workshop` reads only `<library>\steamapps\workshop\content\1623730` of the selected root's library; bounded no-follow Info.json parsing (duplicate keys rejected, InstallRule never executed); PAK name+size and PackageName-directory correlation; duplicate PackageName -> ambiguous; ownership never granted.
- Release: version 2.0.0 synced by `npm run version-check`; `npm run release:win` (helper staging + `tauri build --config src-tauri/tauri.windows-release.conf.json`, NSIS per-user, `b1_helper` sidecar); electron-builder path removed; READMEs rewritten for the Tauri app; containment and contract baseline failures fixed.
- Host portability: non-Windows fail-closed stub for handle-relative rename so the crate and tests compile on Linux.

Validation (Linux cloud host):

```text
npm run typecheck: PASS
renderer tests: 85/85 PASS
contract tests: 64/64 PASS (PM-20 fixture fixed)
containment: 18/18 PASS (after build:legacy-containment)
top-level TS/MJS tests: PASS (native-helper cases skip on Linux)
cargo test: all new-module tests PASS; 35 failures are Windows-path/NTFS-only tests (C:\ parsing, NTFS identity) that cannot pass on Linux
tauri build --no-bundle (Linux release compile): PASS
```

Unverified (Windows / real environment only):

- NSIS installer build, native helper sidecar staging, installed-app smoke
- Full Rust suite on Windows (Windows-only tests)
- Whole-MOD registration against a real managed LogicMod (requires Windows NTFS root identity)
- Workshop correlation against a real Steam library
- Human UI review of the new Whole-MOD, Profile, and Workshop panels

Resume entry point: none required for 1.0 scope. Next: Windows release build + smoke per `docs/RELEASE_CHECKLIST.md`, then maintainer tag/release.

## PM-36 — PalGuard-Managed LogicMod PAK Component Update / Replace

```text
Result: PASS / CLOSED / PUSHED
Commit: `91ca785 feat: add managed LogicMod update`
Scope: one direct-child LogicMod PAK component with valid committed PM-33 managed provenance
Source: one external .pak with the same logical filename
State: enabled remains enabled; .pak.disabled remains disabled
Transaction: logic-mod-update-v1; verified backup, final revalidation, replace, verification, commit or rollback/recovery-required
Provenance: committed updates chain from prior managed authority and bind the resulting identity, size, SHA-256, and state
Continuity: PM-34 toggle and PM-35 uninstall authority verified against updated synthetic components
Real Environment Writes / Deletes / Renames: 0 / 0 / 0
Save/User-data Writes: 0
Real Palworld Update Authority: NOT GRANTED
Commit / Push: PUSHED (historical PM-36 commit above)
```

Focused PM-33–36 LogicMod tests passed (48), shared transaction tests passed (97), `cargo check`, web typecheck/build, the PM-36 renderer contract tests (3), targeted changed-module `rustfmt --check`, and `git diff --check` passed. `npm run test:contracts` remains blocked by the unrelated PM-20 fixture missing `freshAssessment.packageIdentity`; repository-wide `cargo fmt --check` reports existing formatting drift outside PM-36. PM-36 is recorded PASS / CLOSED / PUSHED at the commit above. No real Palworld mutation or save/user-data access was performed.

## PM-37 — Empty LogicMods Directory Observation Fix

```text
Result: PASS / CLOSED / PUSHED
Commit: `346e6b2 fix: handle empty LogicMods directory scan`
```

## PM-38 — LogicMod Bundle Relationship / Whole-MOD Planning

```text
Result: PASS / CLOSED / PUSHED
Commit: `54c1706 feat: add LogicMod bundle relationship planning`
HEAD baseline: `346e6b2 fix: handle empty LogicMods directory scan`
Scope: managed direct-child LogicMod PAK anchor; existing bounded inventory and PM-33/36 provenance only
Relationship: case-insensitive same-name Lua/native-DLL-shaped candidates remain candidates, never ownership
FIX1: current root identity is reacquired and compared through the same transaction identity path used by PM-33/PM-36; stale, mismatched, and foreign identities remain fail-closed
FIX2: root changes and successful rescans clear bundle assessments; generation checks discard responses started before invalidation
Human UI Review: PASS — managed PAK recognized; Lua and native/DLL-shaped companions detected as candidates; Lua is not presented as confirmed same-MOD ownership; native ownership and runtime loading remain unverified; companions are unmanaged; whole-MOD management and Apply are unavailable
Lua unobserved finding: did not recur after restart; a fresh scan detected the Lua candidate, so no backend Lua detector bug was identified
Authority: exact managed PAK provenance is reported per anchor; companion and whole-MOD authority remain NOT_GRANTED
Apply: unavailable
Validation: PM-38/PM-33–36 LogicMod tests (55), inventory relationship tests (32), and renderer bundle contract tests (3) passed; FIX2 renderer lifecycle tests (7), web typecheck/build, changed Rust rustfmt check, `cargo check`, and `git diff --check` passed. Full `npm run test:contracts` remains blocked by the pre-existing PM-20 fixture missing `freshAssessment.packageIdentity`.
Real Environment Writes / Deletes / Renames: 0 / 0 / 0
Save/User-data Writes: 0
Commit / Push: PUSHED
```

## PM-16 — Evidence-Based Dependency / Conflict Candidate Diagnostics

```text
Result: PM16_FIX3_HUMAN_UI_REVIEW_PASS / PM-16 CLOSED
Scope: existing InventoryResult.relationships and RelationshipEvidence only
Dependency evidence: Lua -> exact matching UE4SS root; PalSchema -> current UE4SS candidate
Existing evidence: PalSchema -> MemberVariableLayout.ini and UE4SS overlap preserved
Conflict candidate: same-directory .pak + .pak.disabled logical-slot collision only
Load order: generic REQUIRES is not directional; current order remains not-observed
UI: relationship summaries use 確認済み / 要確認 / 未確認; mixed observed+missing evidence is grouped; UNKNOWN items explain unclassified/read-only boundaries; 今すること is read-only; raw evidence retained under 技術詳細; no repair control or winner assertion
Real Environment Writes: NONE
Save/User-data Writes: NONE
Mutation Authority Added: NONE
Commit / Push: NOT PERFORMED
Human Review: PASS
Relationship diagnostics: PASS
Unknown explainability: PASS
Load Order safety/readability: PASS
Manual PAK collision: synthetic proof accepted / real collision not created
Real Palworld Writes: 0
Save/User-data Writes: 0
```

Focused renderer proof passed for UNKNOWN explainability, relationship state grouping/actionability, report preservation, and load-order boundaries. Typecheck, changed-scope ESLint, web build, and `git diff --check` passed. Full Tauri cargo validation was not run because this FIX3 changed no Rust production code; no PM-16 code failure was observed.

## 2. PM-11 — First Supported Write Operation

```text
Result: PASS / CLOSED
Evidence: FIRST_SUPPORTED_MANUAL_PAK_WRITE_PROVEN
Supported Operation: MANUAL_PAK_DISABLE_RENAME
Proof Target: Pal\Content\Paks\TreeModV105_P.pak
Destination: Pal\Content\Paks\TreeModV105_P.pak.disabled
Transaction: COMMITTED
Backup: CREATED_AND_VERIFIED
Final Revalidation: PASS
Fresh Final Scan: SOURCE_ABSENT / DESTINATION_PRESENT
Final MOD State: DISABLED
Ownership: UNVERIFIED
Runtime Effect: UNVERIFIED
Save/User-data Writes: NONE
PM-11B Real Target Writes:
- 1 explicit proof-setup rename: .pak.disabled -> .pak
- 1 PalGuard supported rename: .pak -> .pak.disabled
Final Environment: RESTORED_TO_DISABLED_STATE
```

PM-12 is `CLOSED`; PM-12B is closed on its supplied exact real proof. The
closure did not access the real Palworld environment or perform any additional
mutation.
PM-13 is the completed batch expansion recorded below.

## 3. PM-13 — Manual PAK Batch Enable/Disable

```text
Result: PM13_MANUAL_PAK_BATCH_ENABLE_DISABLE_PASS / CLOSED
Manual PAK Batch Enable/Disable: PROVEN
Real two-target DISABLE: COMMITTED
Backup: 2/2 VERIFIED
Apply: 2/2
Unfinished journals: 0
Save/user-data writes: NONE
```

Real proof:

```text
Operation: pm13-batch-18d2a7bf95883690-1
Direction: DISABLE
GliderRestoreV136_P.pak -> GliderRestoreV136_P.pak.disabled
LEGENDARY CHIPS 6.1_P.pak -> LEGENDARY CHIPS 6.1_P.pak.disabled
```

Safety closure:

```text
Exact pair only
2 verified backups
2 authorized renames
identity continuity 2/2
digest continuity 2/2
fresh post-scan complete=true
save/user-data writes: NONE
other MOD actions: NONE
```

Recovery exercised:

```text
Failed operation: pm13-batch-18d26d25a6814614-1
Result: PM13_EXACT_FAILED_JOURNAL_RECOVERY_PASS
rolling-back -> rolled-back / historical closed
Recovery blocker: NONE
```

The exercised failure path fail-closed, never treated partial apply as committed,
and succeeded after identity-bound recovery correction. The final proof had no
unfinished journal. `RESIDUAL_PROCESS_START_MICRORACE` remains an explicit
warning; in-game runtime effect and ownership are `UNVERIFIED`.

## 3D. PM-14 — Manual PAK Batch Install

```text
Result: PM14_REAL_PROOF_CLOSED
Real Batch Install Proof: CLOSED
Supported Operation: BOUNDED_EXTERNAL_MANUAL_PAK_BATCH_INSTALL
Batch Bound: 2..64 sources
Transaction: OPERATION-SPECIFIC DURABLE JOURNAL
Apply: VERIFIED BACKUP -> OPERATION-BOUND STAGE -> NO-REPLACE PUBLISH
Failure Handling: IDENTITY-BOUND ROLLBACK / RECOVERY_REQUIRED
Cross-operation Interlock: PM-11 / PM-12A / PM-12B / PM-13 / PM-14
Save/User-data Writes: NONE
Real Environment Writes: NONE
Commit / Push: historical eedc286; current live HEAD 5e2db9a; no new commit/push
```

PM-14 implementation and synthetic validation cover exact batch preview and
approval binding, source identity/size/SHA-256 evidence, backend-derived
destinations, destination collision rejection, verified backups, operation-bound
staging, no-replace publication, all-or-nothing rollback, durable restart
recovery, fail-closed journal handling, runtime safety gating, and strict
renderer response parsing. Directory boundaries are identity-checked and held
through apply/recovery on the supported Windows path.

PM-14 real proof is closed in the current live state. PM-12A, PM-12B, and
PM-13 historical closures remain unchanged.

## PM-15 — Manual PAK Batch Uninstall

```text
Result: PM15_REAL_PROOF_CLOSED
Real Batch Uninstall Proof: CLOSED
Supported Operation: PROVENANCE-ONLY MANUAL PAK BATCH UNINSTALL
Batch Bound: 2..64 managed installed targets
Authority: committed PM-12A or committed PM-14 target provenance only
Preview: ordered exact target set, root/Paks identity, target identity/size/SHA-256
Approval: operation-bound exact digest / single-use
Mutation: backup-all-before-delete; identity-bound delete; verified no-replace restore
Recovery: durable PM-15 journal; corrupt/ambiguous state fail-closed
Cross-operation Interlock: PM-11 / PM-12A / PM-12B / PM-13 / PM-14 / PM-15
Synthetic Temp-root Proof: PASS
Real Environment Writes: NONE
Commit / Push: historical eedc286; current live HEAD 5e2db9a; no new commit/push
```

PM-15 accepts only opaque managed-install provenance references. Renderer paths,
inventory items, filenames, present `.pak`/`.pak.disabled`, Workshop inference,
and unknown/manual pre-existing MODs never grant uninstall authority. The
implementation backs up and verifies every target before the first delete,
revalidates held identity/parent/size/digest before each delete, and restores
only from operation-bound verified backups without replacement. A restore
collision or incomplete/corrupt journal remains `RECOVERY_REQUIRED` and blocks
other mutation operations. Synthetic validation covered the bounded contract,
exact approval binding, two-target execute/commit, and restore-collision
no-overwrite behavior.

PM-15 real proof is closed in the current live state. No save/user-data write
or unknown-content cleanup authority was added.

## 3A. PM-12A — Single Manual PAK Install

```text
Result: PM12A_SINGLE_MANUAL_PAK_INSTALL_PASS / CLOSED
Real Proof: PM12A_REAL_SINGLE_MANUAL_PAK_INSTALL_PROVEN
Operation: pm12-install-18d2be77fae90914-0
Exact Source: D:\Modding\PalGuardProof\plaguemaskandhat_P.pak
Exact Destination: D:\Steam\steamapps\common\Palworld\Pal\Content\Paks\plaguemaskandhat_P.pak
Final transaction: backup VERIFIED; staging VERIFIED; publication NO-REPLACE PASS; post-verification PASS; journal COMMITTED
Unfinished recovery: 0
Current real environment state: plaguemaskandhat_P.pak = INSTALLED / PRESENT
Transaction provenance: PROVEN
MOD ownership: UNVERIFIED
Runtime effect: UNVERIFIED
Compatibility: UNVERIFIED
Save/user-data writes: NONE
Other MOD operations: NONE
```

Real environment writes:

```text
1 transaction state/journal
1 verified PalGuard-managed source backup
1 operation-bound staging artifact
1 exact destination publication
Save/user-data: NONE
Other MOD operations: NONE
```

Real proof safety closure:

```text
single exact source only
destination no-replace
verified source backup
operation-bound staging
staging -> destination identity continuity
destination size/digest verification
fresh backend scan complete
inventory complete
journal committed
unfinished recovery 0
```

The proven claim is limited to: this exact source was installed by this
PalGuard transaction to this exact destination. It does not prove MOD
ownership, runtime effect, or compatibility. The installed target remains in
place; no disable, delete, uninstall, cleanup, or rename was performed for
closure.

### PM-12A FIX1 — Recovery discovery compatibility

```text
Result: PM12A_FIX1_RECOVERY_DISCOVERY_COMPATIBILITY_PASS
Root cause: transaction::discover_real_recovery misclassified manual-pak-batch-v1 as a rename transaction and required a nonexistent plan.json
Known batch namespace: classified by batch contract
Valid committed / rolled-back / legacy closed: non-blocking
Unfinished / corrupt / ambiguous state: fail-closed blocking
```

FIX1 is part of PM-12A closure and is not an independent Stage. PM-12A
provenance remains historical evidence for the PM-12B authority boundary.

## 3B. PM-12B — Single Manual PAK Uninstall

```text
PM-12B PASS / CLOSED

Real Proof:
PM12B_REAL_UNINSTALL_PROOF_PASS

Operation:
pm12b-uninstall-18d35ae2e3893020-0

Authority:
valid committed PM-12A transaction-created exact target only

Backup:
VERIFIED / RETAINED

Target:
plaguemaskandhat_P.pak = ABSENT

Journal:
COMMITTED / 6 records

Recovery:
unfinished transactions = 0

Save/User-data writes:
NONE

PM-12B: CLOSED
PM-12: CLOSED
```

The proven chain is limited to PM-12A exact committed provenance, fresh exact
identity validation, verified backup, exact identity-bound delete, target
absence, transaction `COMMITTED`, and unfinished recovery `0`. PM-12A
provenance remains historical evidence; it is not generalized into MOD
ownership or arbitrary uninstall authority.

Integrated PM-12B fixes:

```text
PM12B_RECOVERY_FIX_PASS
PM12B_PATH_RECOVERY_ALIGNMENT_FIX_PASS
PM12B_JOURNAL_LOCATOR_FIX_PASS
```

These fixes preserve this contract:

```text
semantic-invalid journal -> fail-closed
valid unfinished history -> recovery candidate
canonical nested PM-12A transaction path
corrupt/ambiguous state -> blocking
relative/traversal/unsupported persisted locator -> rejected
identity-bound uninstall authority
backup-before-delete
no-replace rollback
```

PM-12B does not authorize general MOD ownership, arbitrary uninstall,
runtime MOD effect, compatibility, residual cleanup, batch operations,
`.pak.disabled`, source cleanup, or save/user-data operations. Backup and
journal artifacts remain retained. Closure real-environment access and writes:
`NONE`.

```text
NEXT LIFECYCLE OPERATION NOT YET SELECTED
```

## 3C. PM-12C — Prerequisite Version Intelligence

```text
Result: PM12C_PREREQUISITE_VERSION_INTELLIGENCE_PASS / CLOSED
Supported prerequisites: PalSchema; Okaetsu RE-UE4SS
Upstream source: fixed GitHub REST latest-release endpoints only
Installed evidence: detector evidence reused; version is UNKNOWN unless bounded evidence proves it
Compatibility: explicit PalSchema UE4SS requirement only; latest/latest is never treated as compatible by itself
Management source: PALGUARD_MANAGED / STEAM_WORKSHOP / EXTERNAL_OR_UNKNOWN remain separate; unresolved source is UNKNOWN
Fresh Human Review: PASS
PalSchema Latest: 0.6.71
Required UE4SS: 2281fa31
UE4SS Latest: 2281fa31
Installed versions: DETECTED / VERSION_UNKNOWN where exact version cannot be proven
Compatibility: UNKNOWN when installed exact version cannot be proven
TLS Provider Fix: PM12C_TLS_PROVIDER_FIX_PASS (integrated; custom provider NONE)
Mutation: NONE
Write capability: WRITE_CAPABILITY_NOT_AUTHORIZED
Commit / Push: NOT PERFORMED
```

PM-12C performs at most one backend-owned release check per normal scan/rescan,
or on explicit `最新版を確認`. Network failures, rate limits, redirects,
malformed metadata, and bound violations remain `UNKNOWN`. The runtime asset
candidate `UE4SS-Palworld.zip` is identified for diagnosis only; the developer
asset is not treated as the runtime package. No download, install, update,
downgrade, Workshop mutation, target write, or save/user-data write is
authorized.

```text
Next: GO_COMMIT_PM12C_CLOSURE
```

## 3D. PM-12D — PalSchema Managed Version Transactions

```text
Result: PM12D_PALSCHEMA_MANAGED_VERSION_TRANSACTION_PASS / CLOSED
PalSchema only: PASS
Official release catalog: PASS
Exact release / asset binding: PASS
Bounded acquisition/archive validation: PASS
Managed package manifest: PASS
Synthetic upgrade: PASS
Synthetic downgrade: PASS
Rollback: PASS
Management authority: PALGUARD_MANAGED only
EXTERNAL_OR_UNKNOWN mutation: REJECTED
Real Palworld update/downgrade: NOT PROVEN / NOT AUTHORIZED
```

Human Review:

```text
PM12D_HUMAN_REVIEW_PASS
Latest PalSchema: 0.6.71
Older release selection: PASS
Current real management source: EXTERNAL_OR_UNKNOWN
Real update authority: BLOCKED
Real downgrade authority: BLOCKED
Real Environment Writes: NONE
```

Authority ceiling:

```text
PALGUARD_MANAGED -> version transition candidate
EXTERNAL_OR_UNKNOWN -> NO APPLY AUTHORITY
STEAM_WORKSHOP -> NO APPLY AUTHORITY
```

Release metadata, version match, hash match, and package-layout match are
evidence only; they do not promote ownership. Migration/adoption of an
external PalSchema requires a separate exact file set, backup, preview, and
explicit approval. PM-12D performed no real-environment access, download,
install, update, downgrade, migration, takeover, or UI polish.

At the time of this historical snapshot, deferred UX polish was unassigned
and PM-12 was recorded as `ACTIVE`; subsequent PM-12 closure records below
and the current 2.0.0 closure above supersede that status.

```text
Next: separate authorization/design required
```

## 3E. PM-12E — Existing PalSchema Safe Adoption

```text
Result: PM12E_PALSCHEMA_SAFE_ADOPTION_PASS / CLOSED
PM-12D: CLOSED
Human Review: PASS
Human Review reason: exact official release matchなしのため安全にBLOCK
PalSchema: EXTERNAL_OR_UNKNOWN
Installed version: VERSION_UNKNOWN
Latest official release observed: 0.6.71
Official exact release match: NONE
Edition: UNKNOWN
Managed files: 0
PALGUARD_MANAGED authority: NOT GRANTED
Real Adoption: NOT AUTHORIZED
Real Environment Writes: 0
```

Human Review PASSはadoption可能を意味しない。既存PalSchemaのassessmentは
read-onlyであり、target-side marker単独ではauthorityを付与しない。trusted
app-data provenance、fresh Windows identityによるPalworld / PalSchema root
identity検証を必要とし、stale / mismatch / reparse / forged marker、runtime
unknown/unsafe、genuine unknown namespace collisionはfail-closedとする。
Unrelated Workshop contentだけではPalSchema adoptionをBLOCKしないが、
PalSchema/mods、config、generated、cache、logs等のuser/runtime contentは
保護する。production adoption write surfaceは未公開である。

```text
FIX1/FIX2/FIX3: PM-12E内部の修正履歴として統合
Next: separate authorization/design required
```

## 3F. PM-12F — PalSchema / UE4SS Prerequisite Assessment

```text
Result: PM12F_UE4SS_PREREQUISITE_ASSESSMENT_PASS / CLOSED
Human Review: PM12F_HUMAN_REVIEW_PASS
PalSchema exact official release: UNKNOWN / NOT PROVEN
Installed UE4SS: VERSION_UNKNOWN
Required UE4SS: UNKNOWN
Prerequisite: UE4SS_PREREQUISITE_UNKNOWN
Adoption Readiness: PALSCHEMA_ADOPTION_BLOCKED
Real Adoption: NOT AUTHORIZED
Real Environment Writes: 0
```

Human Review confirmed that the current real environment did not provide
proof of an exact official PalSchema release, and the installed UE4SS identity
remained unknown. The prerequisite therefore remains explicitly unknown and
the adoption assessment is fail-closed. PM-12F adds no write, configuration,
enable/disable, update, replacement, ownership, adoption-plan, or UI-polish
authority. PM-12E root identity, provenance, runtime, namespace, and unknown /
block semantics remain preserved.

```text
PM-12F: CLOSED
Next: separate authorization/design required
```

## 3G. PM-12G — UE4SS Safe Management Assessment

```text
PM12G_UE4SS_SAFE_MANAGEMENT_ASSESSMENT_PASS
PM12G_HUMAN_REVIEW_PASS
PM-12G: CLOSED

Assessment: UNKNOWN
Apply authority: NOT_GRANTED
Ownership: NOT_GRANTED
Real Environment Writes: 0

Human Reviewでは複数/曖昧なUE4SS rootが観測されたため、
single-root classificationを行わずfail-closedした。

Protected / Unknown = 0 / 0 はこのための意図した結果であり、
wiring leakではない。

Blocker:
- DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE
- INSTALLED_UE4SS_VERSION_UNKNOWN
- OFFICIAL_RUNTIME_PACKAGE_UNKNOWN
- TARGET_UE4SS_UNKNOWN_FROM_EXACT_PALSCHEMA_RELEASE
- UE4SS_TARGET_COMPARISON_UNKNOWN

Next: separate authorization/design required
```

## 3H. PM-12H — UE4SS Update Plan Preview Human Review Closure

```text
PM12H_UE4SS_UPDATE_PLAN_PREVIEW_PASS
PM12H_HUMAN_REVIEW_PASS
PM-12H: CLOSED

Target PalSchema: 0.6.71
Required UE4SS: 2281fa31
Plan: BLOCKED
Apply Authority: NOT_GRANTED
Real Environment Writes: 0
```

Human Review時の `OFFICIAL_UE4SS_TARGET_UNKNOWN` は transient acquisition
failureであり、Planのfail-closedを変えない。後続確認ではexact official
archiveの取得、digest、ZIP validationを確認できた。

PM-12HはUE4SS Update Plan authorityのStageとしてCLOSEDであり、Cargo PATH
やPalworld root UXの変更を統合しない。

## 3I. PM-12I — UE4SS Bounded Update Transaction

```text
PM12I_UE4SS_BOUNDED_UPDATE_TRANSACTION_PASS
PM12I_FIX1_RESIDUAL_CURRENT_LAYOUT_FALSE_AMBIGUITY_PASS
PM12I_FIX1_HUMAN_REVIEW_PASS
PM-12I: CLOSED

false current-layout duplicate: CLOSED
genuine duplicate semantics: PRESERVED
DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE: ABSENT after real-root rescan
production Apply surface: ABSENT
Real UE4SS Apply: NOT AUTHORIZED
Real Environment Writes: 0
```

PM-12I closure records the bounded update transaction and FIX1 Human Review
result only. The four retained UNKNOWN states were subsequently assessed and
classified by PM-12J; they are not PM-12I failure results.

No code, tests, dependency, UI, or transaction schema changes were made for
this closure sync. PM-12I does not authorize a real UE4SS apply.

## 3J. PM-12J — UE4SS UNKNOWN Evidence Resolution Assessment

```text
PM12J_UE4SS_UNKNOWN_EVIDENCE_ASSESSMENT_PASS
PM12J_CLOSURE_SYNC_PASS
PM-12J: CLOSED

OFFICIAL_UE4SS_TARGET_UNKNOWN:
  HISTORICAL_TRANSIENT_INSTANCE / CURRENTLY_RESOLVED
  The past observed instance is resolved by current evidence; the diagnostic
  contract remains valid for future exact acquisition failures.
  Needs Fix: NO

OFFICIAL_RUNTIME_PACKAGE_UNKNOWN:
  TRANSIENT
  Fail-closed when acquisition, network, or package verification fails.
  Needs Fix: NO

TARGET_UE4SS_UNKNOWN_FROM_EXACT_PALSCHEMA_RELEASE:
  LEGITIMATE_UNKNOWN
  Selected PalSchema exact UE4SS identity is not proven.
  Needs Fix: NO

INSTALLED_UE4SS_VERSION_UNKNOWN:
  LEGITIMATE_UNKNOWN
  No explicit bounded installed-identity evidence is available.
  Needs Fix: NO

Selected PalSchema 0.6.71 -> required UE4SS 2281fa31:
  exact official release, stable runtime package, bounded download, and
  digest/archive validation are established by the production exact-target
  route.

Code Fix Required: NO
Real UE4SS Apply: NOT AUTHORIZED
Real Environment Writes: 0
```

This assessment resolves the classification of the four retained UNKNOWN
states without treating the diagnostic itself as obsolete. No code, tests,
dependency, UI, or schema changes are required.

## 3J-A. PM-18 — UE4SS Production Apply Gate

```text
Result: PM18_HUMAN_UI_REVIEW_PASS / CLOSED
Scope: operation-bound UE4SS ADD / REPLACE only
Preview: exact root identity, target release/package/archive digest, operations, backup set, and preserved refs
Synthetic READY Preview: PASS
READY Preview: ADD 20 / REPLACE 1 / Backup 1
Approval: explicit approval-bound single-use operation digest
Transaction: PM-12I bounded backup -> staging -> apply -> verify -> rollback reused
Protected / unknown content: never written, deleted, renamed, or adopted
Runtime / stale target / collision gates: fail-closed
Production command: prepare_ue4ss_update / execute_ue4ss_update only
Synthetic proof: PM-12I focused transaction tests pass
Human UI Review: PASS
At PM-13 closure: Real UE4SS Apply was NOT PERFORMED / NOT AUTHORIZED.
Real Environment Writes: 0
Save/User-data Writes: 0
PalSchema mutation: 0
Commit / Push: NOT AUTHORIZED
```

The PM-18 implementation keeps `EXTERNAL_OR_UNKNOWN` separate from
`PALGUARD_MANAGED`; approval grants authority only to the exact operation.
At PM-18 closure, execute rejected non-synthetic roots with
`REAL_UE4SS_APPLY_NOT_AUTHORIZED`. A real UE4SS update remains separately
controlled by the later PM-20 proof contract; PM-18 closure itself did not
authorize execution against a real Palworld environment.

## 3J-B. PM-19 — UE4SS Durable Recovery Gate

```text
Result: PM19_UE4SS_DURABLE_RECOVERY_GATE_PASS
Mode: SYNTHETIC RECOVERY / REAL APPLY BLOCKED
Stage: PM-19 — UE4SS DURABLE RECOVERY GATE
Execution Topology: SINGLE_AGENT
Commit: 5e2db9a
Durable journal: current-root-bound phase / ADD / REPLACE / pre-post digest+identity / verified backup refs
Recovery discovery: discover_ue4ss_recovery; malformed, ambiguous, wrong-root, and reparse state fail-closed
Recovery command: recover_ue4ss_transaction; exact ADD removal and verified REPLACE restore only
Interlock: unfinished UE4SS recovery blocks PM-11..PM-15 and PM-18 through existing write gate
UI: normal-user recovery entry shows root, phase, target count, and explicit approval
Synthetic proof: ADD interruption PASS; REPLACE interruption PASS; drift/backup/collision/wrong-root fail-closed PASS
Protected content: unchanged
Real UE4SS Apply: NOT EXECUTED / NOT AUTHORIZED
Real Palworld Writes: 0
Save/User-data Writes: 0
Protected/Unknown Mutation: 0
Commit / Push: NOT PERFORMED
Human Review: REQUIRED
```

PM-19 adds no Real Apply authority, no MOD enable/disable authority, no
PalSchema mutation, and no settings/mods.txt/mods.json/load-order mutation.
COMMITTED and ROLLED_BACK UE4SS journals remain historical and non-blocking;
unfinished or malformed journals remain blocking until the user completes the
recovery entry or human review resolves the blocker.

## 3J-C. PM-20 — Real UE4SS Apply Proof

```text
Result: PM20_REAL_UE4SS_APPLY_PROOF_PASS / PM-20 CLOSED
Mode: REAL UE4SS APPLY PROOF / STATIC CONTAINMENT
Execution Topology: SINGLE_AGENT
Real transaction: COMMITTED
Post-apply fresh Preview: all 4 target files unchanged
Backup targets: 0
Blockers: NONE
Installed UE4SS version authority: DETECTED_VERSION_UNKNOWN
Ownership authority: NOT_GRANTED
Management authority: NOT_GRANTED
GO_PM20_REAL_UE4SS_APPLY_PROOF: CONSUMED
Additional Real Palworld mutation: NOT AUTHORIZED
Real Palworld Writes: 0 additional beyond the recorded proof
Save/User-data Writes: 0
Commit / Push: NOT PERFORMED
```

The PM-20 proof records a committed Real UE4SS transaction whose post-apply
fresh Preview observed no changes in the four target files. The proof does not
upgrade installed-version authority, ownership, or management authority, and
does not authorize another Real Palworld mutation.

## 3K. Independent UX Stages

```text
PALGUARD-DEV-LAUNCH-CARGO-PATH-FIX: PASS / CLOSED
PALGUARD-LAST-ROOT-CANDIDATE-RESTORE: PASS / CLOSED
```

`PALGUARD-DEV-LAUNCH-CARGO-PATH-FIX` はWindows dev launcherのprocess-local
Cargo PATH補正だけを扱う。`%USERPROFILE%\\.cargo\\bin` はBATの子プロセスへだけ追加し、User/System PATH、Rust、registry、PowerShell profile、npm依存関係は変更しない。

`PALGUARD-LAST-ROOT-CANDIDATE-RESTORE` はrenderer localStorageの
`palguard.lastPalworldRoot` に、backend scanが成功したrootだけを保存する。
last root is candidate only / fresh backend validation required。保存値は
authority、ownership、validation proof、write authorizationではなく、復元時も
Palworld停止確認、Steam idle確認、ユーザーのScan操作、Rust backend validationを
必要とし、auto-scanしない。許可された新しい永続writeはこのUI preferenceだけである。

## 3K-A. PM-21 — Dev Launch Rust Warning Cleanup

```text
Result: PM21_PALGUARD_DEV_LAUNCH_RUST_WARNING_CLEANUP_PASS / PM-21 CLOSED
Production cargo check dead_code warnings: 4 -> 0
ue4ss_transaction tests: 24 passed / 0 failed
Human dev launch smoke: PASS
Real Palworld Writes: 0
Transaction behavior: UNCHANGED
Remaining Windows linker linker_messages warning: PM-21 NON-SCOPE
```

## 3K-B. PM-22 — Scan Result Guidance UX

```text
Result: PM22_SCAN_RESULT_ACTION_GUIDANCE_PASS / PM-22 CLOSED
Scope: renderer presentation / guidance only
Orientation: PASS
Actionability: PASS
Human UI Review: PASS
Scan guidance: PASS
Section guidance: PASS
Result → Meaning → Action guidance: PASS
Technical detail preservation: PASS
Backend / IPC / handler / safety gate: UNCHANGED
Real Palworld Writes: 0
Save/User-data Writes: 0
Commit / Push: NOT PERFORMED
```

Validation:

- renderer tests: 53 passed / 0 failed
- typecheck: PASS
- web build: PASS
- ESLint: 0 errors
- git diff --check: PASS
- containment: 16/17; remaining failure is pre-existing in unchanged Rust backend and is not attributed to PM-22 changes

Human Review:

- Scan後に見る場所が分かる: PASS
- Scan結果を見た後に何をするか分かる: PASS
- Diagnostics / MOD candidates / relationships / load-order に安全な次アクションを表示
- Manual PAKは実変更操作であることを明示
- unknown / unresolved / zero relationships を「安全」「競合なし」と誤表示しない

PM-22は新しい診断・推薦・write authorityを追加していない。
既存のScan結果を、結果 → 意味 → 今すること、の順で理解できるようにしたRenderer UX Stageである。

## 3K-C. PM-23 — PALGUARD_SCAN_RESULT_INFORMATION_DENSITY_UX

```text
Result: PM-23 PASS / CLOSED
Relationship: attention系を初期表示、confirmedをcollapse
Inventory: diagnosticsありを初期表示、通常候補をcollapse
Search / technologyFilter / attentionOnly: filtered resultを直接表示
PM-22 Action Guidance: 保持
Scope: renderer presentation only
Real Palworld Writes: 0
Human UI Review: PASS
```

PM-23は新しい分類エンジンや診断・relationship semanticsを追加せず、既存のrelationship stateとitem diagnosticsだけでScan結果の初期表示密度を調整した。検索・技術filter・注意のみの利用時は、ユーザーが指定したfiltered resultを折りたたみ内へ隠さず直接表示する。

## 3K-D. PM-24 — PALGUARD_UE4SS_INSTALLED_VERSION_EVIDENCE

```text
Result: PASS / CLOSED

Implementation:
- verified official package identity FILE set is compared against current files
- current size and SHA-256 exact match are both required
- complete match only -> VERSION_KNOWN / official release tag
- missing, mismatch, hash/read failure, incomplete scan, or ambiguous root -> DETECTED_VERSION_UNKNOWN
- protected mutable/user content and runtime evidence are excluded from version identity
- ownership and apply authority remain unchanged

Official Package:
VERIFIED / UE4SS-Palworld-g2281fa31.zip

Validation:
- Focused Rust: 23/23 PASS
- Containment: 17/17 PASS
- cargo check: PASS
- rustfmt: PASS
- git diff --check: PASS
- Full Rust: 283 PASS / 1 ignored / 1 unrelated host-runtime failure

Human Review:
PASS
Real environment: UE4SS detected; official package verified; duplicate/ambiguous UE4SS root kept installed version at DETECTED_VERSION_UNKNOWN
Management source: EXTERNAL_OR_UNKNOWN
Ownership: NOT_GRANTED
Apply authority: NOT_GRANTED
Automatic apply: NONE
Real exact VERSION_KNOWN match: NOT PROVEN

Safety:
Real Palworld Writes: 0
Save/User-data Writes: 0
MOD mutation: 0
UE4SS Apply: 0
Ownership: NOT_GRANTED
Apply Authority: NOT_GRANTED
```

PM-24 proves the exact-package VERSION_KNOWN path through machine tests and proves the real environment's duplicate/ambiguous-root fail-closed path through Human Review. The real environment must not be recorded as having proven installed version `2281fa31`.

## 3K-E. PM-25 — PALGUARD_UE4SS_AMBIGUOUS_ROOT_EXPLAINABILITY

```text
Result: PASS / CLOSED

Implementation:
- ambiguity candidates are exposed as bounded read-only evidence
- candidate root, layout classification, and actually observed marker evidence are shown
- candidate winner is not selected
- no repair/delete/disable recommendation is generated
- single-root / non-ambiguous state does not show PM-25 candidate UI

Human Review:
- PASS
- real environment showed two UE4SS candidates separately
- per-candidate evidence was understandable
- the reason for DETECTED_VERSION_UNKNOWN was understandable
- no winner or repair inference was shown

Observed candidates:
- pal\\binaries\\win64 — legacy UE4SS layout candidate
- pal\\binaries\\win64\\ue4ss — current UE4SS layout candidate

Authority:
- Installed version: DETECTED_VERSION_UNKNOWN
- Ownership: NOT_GRANTED
- Apply Authority: NOT_GRANTED
- Management authority: unchanged

Safety:
- Real Palworld Writes: 0
- Save/User-data Writes: 0
- UE4SS Apply: 0
- delete/move/rename: 0
- MOD mutation: 0
```

`legacy` and `current` are layout classifications only. PM-25 does not establish the active UE4SS root, a preferred candidate, or any removal, disable, rename, repair, or apply action. It proves ambiguity explainability, not ambiguity resolution.

## 3K-F. PM-26 — UE4SS COMPOSITE LAYOUT CORRELATION

```text
Result: PASS / CLOSED
Stage: PM-26 — UE4SS COMPOSITE LAYOUT CORRELATION
Human UI Review: PASS

Implementation:
- legacy/current UE4SS candidates are correlated read-only only for the exact bounded pair
- verified Okaetsu/RE-UE4SS package identity is the authority source
- legacy and current UE4SS.dll SHA-256 digests must exactly match the unique official core member
- PM-24 exact installed package identity evidence is required
- missing, mismatch, read/hash failure, unknown, conflicting, or alternate loader evidence fails closed
- only proven correlation may promote installed version evidence to VERSION_KNOWN / the official tag
- active root, winner, ownership, management authority, and apply authority are not determined

Machine Proof:
CORRELATED_SAME_BUILD path: MACHINE TEST PROVEN
Required:
- exact bounded legacy/current topology
- verified official package
- unique official UE4SS.dll identity
- legacy UE4SS.dll digest exact match
- current UE4SS.dll digest exact match
- PM-24 package identity exact match
- no unsafe alternate/unknown loader evidence

Human Review:
Composite Correlation: UNRESOLVED / NOT PROVEN
Reason: additional unknown loader-shaped evidence observed
Installed Version: DETECTED_VERSION_UNKNOWN
Active Root: NOT PROVEN
Ambiguous Candidates: PRESERVED
Ownership: NOT_GRANTED
Apply Authority: NOT_GRANTED
Winner Selection: NONE

The real environment did not prove CORRELATED_SAME_BUILD or VERSION_KNOWN 2281fa31.

Validation:
- Rust PM-26 tests: 28/28 PASS
- UE4SS transaction tests: 24/24 PASS
- cargo check: PASS
- npm run typecheck: PASS
- npm run build:web: PASS
- Renderer tests: 6/6 PASS
- Containment: 17/17 PASS
- git diff --check: PASS
- Contract compile: PASS
- Contract runner: host spawn EPERM
- Full Rust: 275/290 PASS; remaining 14 failures are existing Windows host-runtime constraints
- Contract runner EPERM and existing Windows host-runtime failures are not PM-26 regressions

Safety:
Real Palworld Writes: 0
Save/User-data Writes: 0
UE4SS Apply: 0
delete/move/rename: 0
MOD mutation: 0
backup creation: 0
transaction execution: 0
Ownership: NOT_GRANTED
Apply Authority: NOT_GRANTED
```

PM-26 separates machine same-build proof from real-environment human evidence. The machine path proves only that a narrowly bounded composite layout can be correlated when all exact evidence is present; the real environment remains fail-closed because additional unknown loader-shaped evidence prevented correlation. PM-26 does not select an active root or authorize any mutation.

## 3K-G. PM-27 — UE4SS UNKNOWN LOADER EVIDENCE QUALIFICATION

```text
Result: PASS / CLOSED
Stage: PM-27 — UE4SS UNKNOWN LOADER EVIDENCE QUALIFICATION
Human UI Review: PASS

Implementation:
- broad "unknown item under Win64 == unknown loader" predicate removed
- UNKNOWN MOD evidence and loader/root identity evidence are separate
- UNKNOWN inventory items remain present and UNKNOWN
- UNKNOWN MOD evidence alone does not block PM-26 composite correlation as loader ambiguity
- NativeMods / Workshop UE4SS / third UE4SS root / incomplete scan / digest or package identity mismatch remain fail-closed

Machine Proof:
- UNKNOWN DLL/Lua items under UE4SS Mods paths are preserved while exact composite correlation continues
- synthetic exact package identity reaches CORRELATED_SAME_BUILD
- VERSION_KNOWN / 2281fa31 promotion path is machine-test proven
- authority ceiling unchanged

Real Environment Human Review:
UNKNOWN MOD candidate: PRESERVED
UNKNOWN MOD treated as loader: NO
Previous reason "An additional unknown loader-shaped evidence source was observed.": ABSENT
Composite Correlation: UNRESOLVED / NOT PROVEN
Current reason: The current candidate does not exactly match the verified official package identity.
Installed Version: DETECTED_VERSION_UNKNOWN
Active Root: NOT PROVEN
Ownership: NOT_GRANTED
Apply Authority: NOT_GRANTED

Validation:
- Focused UE4SS management tests: 30/30 PASS
- UE4SS transaction tests: 24/24 PASS
- UNKNOWN inventory preservation: 1/1 PASS
- cargo check: PASS
- changed-file rustfmt: PASS
- git diff --check: PASS
- Full cargo test: 277 passed / 14 failed / 1 ignored
- 14 failures: existing Windows host-runtime constraints
- Repository-wide cargo fmt --check: unrelated existing Rust formatting differences; PM-27 changed-file formatting PASS

Safety:
Real Palworld Writes: 0
Save/User-data Writes: 0
UE4SS Apply: 0
MOD mutation: 0
delete/move/rename: 0
transaction execution: 0
Active Root: NOT PROVEN
Ownership: NOT_GRANTED
Apply Authority: NOT_GRANTED
```

PM-27 closes the unknown MOD / loader evidence qualification defect. Human Review proves that the real environment retains the UNKNOWN MOD candidate, does not classify it as loader evidence, and proceeds to the exact current package identity check, which remains unresolved on mismatch. The real environment did not prove CORRELATED_SAME_BUILD or VERSION_KNOWN 2281fa31. No active root, ownership, winner, repair, cleanup, or apply authority is granted.

## 3L. PM-17 — Prerequisite Update UX Integration

```text
Result: PM17_FIX1_HUMAN_UI_REVIEW_PASS
PM-17: CLOSED
Scope: renderer presentation only
Human Review: PASS
Management assessment: explicitly read-only
PalSchema -> UE4SS Preview causality: explicit
Internal values: Japanese primary labels; raw authority/evidence retained in technical details
Authority / transaction semantics: unchanged
Apply surface: ABSENT
REAL_UPDATE_APPLY_NOT_AUTHORIZED
Real Environment Writes: 0
Save/User-data Writes: 0
PalSchema mutation: 0
UE4SS mutation: 0
Validation: focused renderer tests 4/4; typecheck; changed-scope ESLint; web build; diff check
Commit / Push: NOT PERFORMED
```

Human Review:

```text
PalSchema / UE4SS current state: understandable
Management authority / BLOCK reason: understandable
PalSchema -> required UE4SS Preview flow: understandable
Read-only management-assessment wording: PASS
Raw backend terminology isolation: PASS
Real Apply surface: ABSENT
```

これらのStageはPM-12Hのrelease/package/security semanticsとは独立しているため、
PM-12Hを再openせず、1 Stage = 1問題の境界を維持する。

## 4. Latest Native Route Results

### Stage 2-NR-B4

```text
Result: PASS / CLOSED
Purpose: offline synthetic Main root issuer prototype
Evidence ceiling: E1
Steam provenance: UNKNOWN
Ownership: UNKNOWN
```

### Stage 2-NR-B5A

```text
Result: PASS / CLOSED
Purpose: trusted native Windows host tuple source
Native version source: RtlGetVersion
Native architecture source: IsWow64Process2(nativeMachine)
Observed host tuple: 10.0 / build 26200 / workstation / amd64
VERSION-COMPAT-01: UNBLOCKED_BY_TRUSTED_NATIVE_SOURCE
SUPPORT-MATRIX-01: SOURCE_PREREQUISITE_UNBLOCKED
```

### Stage 2-NR-B5 + FIX1

```text
Result: PASS_WINDOWS_SYNTHETIC / CLOSED
Architect final review: PASS
BLOCKER: 0
HIGH: 0
Remaining LOW: non-blocking validation coverage limitations
```

Confirmed capabilities include:

- bounded read-only native helper protocol;
- parent-relative/no-follow Windows child opening;
- root/marker identity and volume correlation;
- reparse rejection;
- independent initial/confirmation observation;
- final-name correlation as evidence, not authority;
- exact current-host tuple gate;
- native error classification preserved across the Main validation boundary;
- B4 compatibility with E1 ceiling and UNKNOWN provenance/ownership.

These results are sufficient to stop extending synthetic native evidence by default.

## 5. Historical Git / Working Tree Snapshot at PM-13 Closure

Last confirmed during PM-13 closure:

```text
Branch: main
HEAD: 34bd3a782d2485a625c4f6c065a826285b871497
Branch state: ahead of origin by 4 commits
PM-13 implementation changes: uncommitted
.beads/interactions.jsonl: modified / preserve until explicitly staged
Commit/Push: NOT AUTHORIZED
```

Always re-check live Git before acting; this snapshot is not a substitute for `git status`.

## 6. Historical Product Direction Change (Effective 2026-08-25)

Effective 2026-08-25:

- PalGuard is treated as an OSS tool, not a commercial-product certification target.
- MVP completion speed is prioritized after destructive-safety invariants.
- Initial compatibility target is the maintainer's current PC only.
- Tauri 2 replaces Electron as the desktop target.
- Non-destructive bugs are normal post-MVP fixes and do not justify broad pre-emptive audits.
- Architecture should remain modular enough for local replacement/extension, but speculative frameworks are rejected.

## 7. MVP Boundary

MVP means:

1. Tauri app launches on the maintainer's current PC.
2. User explicitly selects a Palworld Steam-client root.
3. Backend validates and scans that root read-only.
4. PalGuard shows a useful MOD inventory and diagnostics.
5. Unknown/unsupported states remain explicit.
6. No target writes, deletes, moves, renames, or save/user-data changes occur.

Not required for MVP:

- installer polish;
- code signing;
- broad Windows support matrix;
- other-user compatibility;
- dedicated server;
- ARM64;
- alternate filesystems;
- deep PAK/IoStore parsing;
- automatic conflict winners;
- install/enable/disable/uninstall;
- backup/rollback transaction implementation.

## 8. MVP Close

```text
MVP-1: PASS / CLOSED
MVP-2: PASS / CLOSED
MVP-3: PASS / CLOSED
MVP-4: PASS / CLOSED

Maintainer Human Review: PASS
Real installation: 36 inventory items / 113 observations
PALGUARD_READ_ONLY_MVP_COMPLETE
```

The read-only MVP is complete on the maintainer's current PC. Packaging, broader compatibility, and other post-MVP work are not started automatically.

## 9. Permanent Safety

```text
Palworld save-data modification: NEVER
Unknown file auto delete/move/rename: NEVER
Real target writes: STATIC CONTAINMENT / OPERATION-SPECIFIC AUTHORIZATION REQUIRED
Frontend arbitrary filesystem authority: PROHIBITED
Silent weak fallback for security proof: PROHIBITED
```

Historical CNE/NR evidence remains available in the audit documents and should be consulted only when a current change touches those boundaries.
