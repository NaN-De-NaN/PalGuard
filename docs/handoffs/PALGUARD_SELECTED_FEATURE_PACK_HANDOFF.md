# PalGuard Selected Feature Pack — Handoff

```text
Result: IN_PROGRESS
Mode: Cloud implementation (Claude Code cloud session)
Stage: 1 PALGUARD_STATE_HISTORY_AND_SAFETY_CENTER — COMPLETE; 2 PALGUARD_COMPARISON_AND_WHAT_IF_ANALYSIS — IN_PROGRESS
Task: Task 5 checkpoint done; next Task 6–9
Acceptance completed: AC1, AC2, AC3, AC5, AC8, AC9, AC10, AC11, AC13 (Stage 1 surface); AC4 backend (compare_profiles) done, UI pending
Acceptance remaining: AC4 UI, AC6, AC7, AC12, AC14 final
Branch: claude/palguard-1-0-completion-fh6cxl (fast-forwarded to origin/main 5b197d2 before work)
HEAD: see `git log -1` (Stage 1 commit "feat: add PalGuard state history and safety center")
```

## Changed files (Stage 1)

- `src-tauri/src/scan_history.rs` (new): one snapshot model for History / Known-good / Post-update. Commands `record_scan_snapshot`, `list_scan_snapshots`, `compare_scan_snapshot`. Namespace `palguard-metadata-v1/scan-snapshots-v1` via existing `app_metadata` (create-new, bounded, reparse-rejecting, corrupt record = whole list BLOCKED). Lineage = SHA-256 digest of target kind + normalized root (no absolute path persisted). Incomplete scans are never recorded. No pruning.
- `src-tauri/src/safety_center.rs` (new): `browse_palguard_backups` (read-only; rename-transaction plan/journal + config-edit journals parsed; operation namespaces reported as presence + shared recovery interlock; malformed/unknown entries shown and fail closed; `restoreAuthority`/`deleteAuthority` = `NONE`), `preview_cleanup_candidates` (only committed PM-12A/PM-14 install provenance with exact target ref = `PALGUARD_MANAGED`; `cleanupRecommended` always false; no apply).
- `src-tauri/src/support_pack.rs` (new): `export_support_pack` → ZIP (`summary.md`, `diagnostics.json`, optional `comparison.json`, `manifest.json`) in app-data `reports` (existing `zip` crate). Backend refuses drive/UNC/`/home`/`/Users` paths, credential-like values, and `approvalDigest`.
- `src-tauri/src/update_check.rs` (new): `check_palguard_update` (fixed GitHub endpoint, HTTPS only, no redirects, 10 s timeout, 256 KiB bound, strict `x.y.z`), `open_palguard_release_page` (backend-built fixed URL for a strictly validated tag; reuses Workshop `open_url`).
- `src-tauri/src/profiles.rs`: `compare_profiles` (read-only, one vocabulary for Current↔Profile and Profile↔Profile).
- `src-tauri/src/transaction.rs`: read-only `inspect_rename_transaction`; `NON_RENAME_STATE_DIRECTORIES` visibility only.
- `src-tauri/src/config_edit.rs`: `load_record` visibility only. `src-tauri/src/workshop.rs`: `open_url` visibility only.
- `src-tauri/src/lib.rs`: module + command registration.
- Renderer: `featurePackContract.ts`, `safetyAnalysis.ts` (Preflight + relationship graph model), `loadOrderAnalysis.ts` (`simulateLoadOrder`), `components/SafetyCenterPanel.tsx`, `components/UpdateCheckCard.tsx`, `App.tsx` wiring, `main.css`.
- Tests: `tests/renderer/featurePack.test.ts`; Rust unit tests in each new module.

## Validation (Linux cloud)

- `npm run typecheck`: PASS
- `npm run test:renderer`: 96/96 PASS
- `npm run test:contracts`: 64/64 PASS
- `npm run build:legacy-containment` + `npm run test:containment`: 20/20 PASS
- `npm run build:web`: PASS
- `cargo test`: 288 pass / 35 fail; baseline `origin/main` 273 pass / 35 fail; failing set IDENTICAL (pre-existing Windows-only tests on Linux)
- `git diff --check`: PASS

## Safety

- No Palworld target write, no save/user-data access, no delete/move/rename/restore/quarantine added.
- Writes only: app-data `palguard-metadata-v1/scan-snapshots-v1/*.json` and app-data `reports/palguard-support-pack-*.zip`.
- No new dependency.

## Unverified

- Windows runtime / UI smoke of the new panels; live GitHub endpoint call (not executed from the cloud session).

## Real Environment Writes

0

## Exact next action

Stage 2: ProfileCompare UI, Conflict Visualizer (SVG), Load-order What-if UI (`simulateLoadOrder`), AC12 docs, final validation, commit `feat: add PalGuard comparison and what-if tools`, push.
