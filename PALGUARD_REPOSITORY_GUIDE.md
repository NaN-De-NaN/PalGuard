# PalGuard Repository Guide

- Repository: `NaN-De-NaN/PalGuard`
- Knowledge role: Source-of-truth and operating guide
- Updated: 2026-08-25 (Asia/Tokyo)

## 1. Source-of-truth Priority

When information conflicts:

1. live repository code, tests, Git state, and current execution evidence;
2. repository `PALGUARD_CURRENT_STATE.md`;
3. latest approved Stage/audit/contract;
4. root `AGENTS.md`;
5. stable project overview/safety/roadmap documents;
6. conversation history;
7. inference.

Historical audit records remain evidence but do not force the current implementation architecture when the underlying safety invariant can be preserved more simply.

## 2. Task Start

Before editing:

1. inspect branch, `git status --short --branch`, and `HEAD`;
2. read `PALGUARD_CURRENT_STATE.md`;
3. read the current task-specific contract/audit;
4. identify the one requested outcome;
5. identify destructive-risk boundaries;
6. apply BFV: remove validation, abstraction, compatibility work, and review steps that are not needed to prove the current outcome or safety invariant.

If a task can safely advance the MVP without a new audit Stage, prefer implementation.

## 3. Current Architecture Areas

Current repository paths may still contain Electron-era names. Do not perform a broad rename before it helps the Tauri MVP.

Target structure:

```text
AGENTS.md
PALGUARD_CURRENT_STATE.md
PALGUARD_PROJECT_OVERVIEW.md
PALGUARD_SAFETY_CONSTRAINTS.md
PALGUARD_REPOSITORY_GUIDE.md

docs/audits/
docs/architecture/
docs/roadmap/

src/                         # reusable/frontend TypeScript as migration permits
src-tauri/                   # Tauri Rust backend and app shell
prototype/windows-primitive-p0/  # existing native helper/primitives until intentionally migrated

tests/
```

Do not create directories merely to match this target.

## 4. Migration Rule: Electron -> Tauri

Electron is no longer the target desktop shell.

Do not spend a separate Stage removing all Electron-era files before the Tauri vertical slice works. Instead:

- stop adding new Electron integration;
- reuse pure TypeScript/domain/contracts when useful;
- implement new desktop boundary work in Tauri/Rust;
- leave obsolete Electron code contained until deletion materially reduces risk or confusion;
- remove/migrate old code incrementally once equivalent Tauri behavior exists.

## 5. Scope and Modularity

- One implementation chunk should produce one user-visible or enabling result.
- Prefer narrow modules with explicit inputs/outputs.
- Keep filesystem/security authority in backend/native layers.
- Keep detection/diagnostic logic separable from UI rendering where practical.
- Avoid generic Manager/Registry/Framework layers unless a current MVP feature cannot be implemented cleanly without one.
- Do not optimize for hypothetical plugin ecosystems or broad platform support before MVP.

Extensibility means a detector, parser, command, or screen can be replaced or extended locally. It does not require a generalized framework first.

## 6. Validation Strategy

Validation should be proportional to risk.

Always validate directly touched destructive/security boundaries. For ordinary read-only/UI/domain changes, focused tests plus relevant regression are normally sufficient.

Do not create a new audit or review Stage solely because another test variant is imaginable.

Examples:

- Tauri command boundary changed -> focused command/input tests and containment check.
- Windows path/reparse logic changed -> focused path/reparse/identity tests.
- detector changed -> detector fixtures and relevant contract tests.
- UI layout changed -> build/typecheck and focused UI/manual check as appropriate.

Broad packaging, signing, other-Windows-version, alternate-filesystem, or other-user compatibility checks are post-MVP unless they directly block the maintainer's PC.

## 7. Permissions

Explicit user authorization remains required for:

- commit;
- push;
- PR;
- merge;
- release;
- real Palworld writes;
- delete/move/rename of user/game/MOD data;
- large dependency upgrades;
- paid services;
- material scope expansion.

Read-only real Palworld access also requires the active Stage/task to explicitly allow it, even though it is not a write.

## 8. Completion Report

Use a compact report:

```text
Result:
Mode:
Stage:
Files:
Validation:
Safety:
Real Environment Writes:
Git:
Unverified:
Next:
```

Do not report non-destructive compatibility or polish gaps as security blockers unless they actually prevent the current MVP result.
