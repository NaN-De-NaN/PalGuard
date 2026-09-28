# PalGuard Selected Feature Pack — Handoff

## REVIEW_FIX2 (latest)

```text
Result: COMPLETE
Mode: BOUNDED FIX
Stage: PALGUARD_SELECTED_FEATURE_PACK_REVIEW_FIX2
Base: 6076257 (branch claude/palguard-1-0-completion-fh6cxl)
Commit: "fix: close PalGuard feature pack safety review" (see `git log -1`)
Real Environment Writes: 0
Next: INDEPENDENT_REVIEW_FIX2_VERIFICATION
```

| Finding | Status | Fix |
| --- | --- | --- |
| HIGH-1 Config-edit reader containment | FIXED | `config_edit::load_contained_record(state, operation_id)` is the only journal read path: valid operation id; namespace and operation dir must be real non-link directories directly below `state`; the chain is held via the existing `transaction::lock_directories` (returned `ContainedOperation` keeps it held while the record is used and saved); journal leaf read no-follow. `unfinished` (and so `blocks_new_operation`), `commit`, `rollback`, `mark_recovery_required`, `recover`, and the Backup Browser all use it; `load_record` is now private and the Safety Center helper was removed. Linked dir / linked namespace → `OPERATION_DIRECTORY_UNSAFE` before any read; linked leaf → `JOURNAL_CORRUPT`; the external journal stays byte-identical (unix symlink test). |
| MEDIUM-1 Absolute root validation | FIXED | `valid_root`: fully-qualified drive path `X:\` / `X:/` on Windows (non-Windows test host: `/…`), no `.`/`..` components, no control chars; UNC, drive-relative (`C:rel`), relative, empty rejected. `target_path` re-checks the root, so a relative root can never form a target path. Record-contract only; operations keep their own root/containment validation. |
| MEDIUM-2 Spaced API key detection | FIXED | Labels are matched on whitespace-normalized lowercase text; `api key` / `api_key` / `api-key` / `apikey` (plus token, authorization, cookie, session, password, secret, credential, private key) labelling a value are rejected in Markdown and JSON strings. "API documentation" still passes. |
| MEDIUM-3 Snapshot credential regression | FIXED | Snapshots reject `absolute_path_pattern` OR `credential_shape_pattern` (authority markers such as approvalDigest / Bearer / GitHub token prefixes / PEM, or a sensitive label labelling a value) for item ids, relative paths and relationship ids. The support pack's broader word list is not applied, so names like `SecretBase_P.pak` remain recordable. |
| Preflight incomplete handling (FIX1) | UNCHANGED | No renderer change in FIX2. |

Validation (Linux cloud): typecheck PASS; test:renderer 99/99; test:contracts 64/64; test:containment 20/20; build:web PASS; cargo check PASS; cargo test 292 pass / 35 fail, failing set identical to `origin/main` baseline (pre-existing Windows-only); a real TS-rendered report still passes the support-pack validator (temporary check, not committed); git diff --check PASS.

Unverified: Windows junction behaviour of the held chain (Linux symlink tests only); Windows UI smoke.

## REVIEW_FIX1

```text
Result: COMPLETE
Mode: BOUNDED FIX
Stage: PALGUARD_SELECTED_FEATURE_PACK_REVIEW_FIX1
Base: 32ff204 (branch claude/palguard-1-0-completion-fh6cxl)
Commit: "fix: harden PalGuard feature pack safety boundaries" (see `git log -1`)
Real Environment Writes: 0
Next: INDEPENDENT_REVIEW_FIX_VERIFICATION
```

| Finding | Status | Fix |
| --- | --- | --- |
| HIGH-1 Backup Browser reparse/junction | FIXED | `safety_center::load_contained_config_record`: operation dir must be a real non-reparse dir directly inside the validated namespace; the whole chain is held via existing `transaction::lock_directories` (no-follow handles, no delete sharing on Windows) during the read; journal leaf read no-follow. `inspect_rename_transaction` holds its chain the same way. Linked dir / linked journal → `malformed`, `recovery_required`, nothing external read (unix symlink test). |
| MEDIUM-1 ConfigEditRecord validation | FIXED | `config_edit::validate_record` is the single full-contract check (version, operation id + dir binding + `kind-` prefix, kind ∈ {ue4ss-load-order, whole-mod-mods-txt, server-palmodsettings}, phase, bounded root without control chars, safe-relative target/linked refs, lowercase 64-hex SHA-256s); used by `load_record` and before the first write in `apply` (unknown kind → `CONFIG_EDIT_KIND_INVALID`). Legal journals written by `apply` are unchanged. Test-only kinds `t`/`server` were replaced by real kinds. |
| MEDIUM-2 Support Pack redaction | FIXED | Backend refuses Windows drive, UNC (`\\`, `//host`), general POSIX absolute (`/x` at a text boundary), `~/`, `file:`; sensitive words (password, secret, credential, approvalDigest, api key, private key, bearer, GitHub token prefixes, PEM); `token`/`authorization`/`cookie`/`session` labelling a value; JSON keys recursively by normalized name. A real TS-rendered report still passes (checked). Limitation: a MOD whose name contains e.g. "secret" makes the pack refuse (fail closed, no leak). Snapshots use only the absolute-path check. |
| MEDIUM-3 Preflight incomplete handling | FIXED | `buildPreflight`: cleanup null / non-PREVIEW, comparison null / BLOCKED / CURRENT_SCAN_INCOMPLETE → `CHECK_INCOMPLETE`; `NO_BASELINE` → `info` finding only (status unchanged). Renderer tests pin all seven cases. |

Validation (Linux cloud): typecheck PASS; test:renderer 99/99; test:contracts 64/64; test:containment 20/20; build:web PASS; cargo check PASS; cargo test 290 pass / 35 fail, failing set identical to `origin/main` baseline (pre-existing Windows-only); git diff --check PASS.

Unverified: Windows junction behaviour of the held chain (Linux symlink test only); Windows UI smoke.

## Feature pack (previous run)

```text
Result: COMPLETE
Mode: Cloud implementation (Claude Code cloud session)
Stage: 1 PALGUARD_STATE_HISTORY_AND_SAFETY_CENTER — COMPLETE (9e82936); 2 PALGUARD_COMPARISON_AND_WHAT_IF_ANALYSIS — COMPLETE
Task: 1–9 complete
Acceptance completed: AC1–AC14
Acceptance remaining: none (Windows runtime/UI smoke is UNVERIFIED, see below)
Branch: claude/palguard-1-0-completion-fh6cxl (fast-forwarded to origin/main 5b197d2 before work)
HEAD: final commit "feat: add PalGuard comparison and what-if tools" (see `git log -1`)
Git: committed and pushed to origin/claude/palguard-1-0-completion-fh6cxl; no PR, merge, release, or version bump
Real Environment Writes: 0
Blocking: none
Exact next action: maintainer Windows smoke of the new Safety Center / Analysis panels, then decide on merge to main (not authorized here)
```

## Stage 2 changes

- `src/renderer/src/components/AnalysisPanel.tsx` (new): Profile Compare (uses `compare_profiles`), Conflict Visualizer (dependency-free SVG + text list, line style + text label per evidence class, raw evidence `<details>`, "no evidence ≠ no conflict"), Load-order What-if (reads mods.txt via existing read-only `read_ue4ss_mods_txt`; order kept in React state only; no mutation command invoked).
- `src/renderer/src/loadOrderAnalysis.ts`: `simulateLoadOrder` (reuses `analyzeLoadOrder` constraints/cycle/unresolved semantics; `writeAuthority: false`), `refsForModName`.
- `src/renderer/src/safetyAnalysis.ts`: `buildRelationshipGraph` evidence classes (confirmed / candidate / unresolved / missing).
- `src-tauri/src/scan_history.rs`: snapshot refuses absolute-path/credential-like ids (`SNAPSHOT_UNSAFE_CONTENT`).
- Docs (AC12): `PALGUARD_CURRENT_STATE.md` "Selected Feature Pack" section and roadmap §13.1/§13.2 — implemented 11 features + 14 `FUTURE_CANDIDATE / NOT AUTHORIZED` entries. Historical Stages untouched.

## Final validation (Linux cloud)

- `npm run version-check`: PASS (2.0.0 in sync; no bump)
- `npm run typecheck`: PASS
- `npm run test:renderer`: 98/98 PASS
- `npm run test:contracts`: 64/64 PASS
- `npm run test:containment`: 20/20 PASS
- `npm run build:web`: PASS
- `cargo check`: PASS
- `cargo test`: 288 pass / 35 fail vs baseline `origin/main` 273 pass / 35 fail — failing set IDENTICAL (pre-existing Windows-only tests on Linux); all 15 new Rust tests pass
- `git diff --check`: PASS
- Cloud host needed `apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev …` and `npm run build:web` (for `dist-tauri`) before cargo could build; environment only, no repo change.

## Security review (changed boundaries)

- App-data metadata: snapshots use existing `app_metadata` chain (reparse/link rejection, create-new, 64 KiB bound, 256-record bound, corrupt → BLOCKED, no prune/delete).
- External GitHub response: fixed endpoint, HTTPS only, redirects rejected, 10 s timeout, 256 KiB bound, strict version parse; release page URL built in backend from a validated `vX.Y.Z` tag only.
- Support pack: backend re-validates Markdown and parsed JSON strings; refuses absolute/UNC paths, credential-like values, `approvalDigest`; output only in app-data `reports`.
- Profile compare / Backup Browser / Cleanup Preview: read-only commands; DTOs carry `NONE_READ_ONLY` / `NONE` / `NONE_PREVIEW_ONLY` and the renderer parsers reject any other authority value.
- Load-order simulator: no Tauri mutation command referenced from `AnalysisPanel.tsx`.

## Unverified

- Windows runtime and UI smoke of all new panels; live call to the GitHub releases endpoint; opening the release page via `explorer.exe`.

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

## Stage 1 validation (Linux cloud)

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

## Real Environment Writes

0
