# PalGuard Repository Guidance

This file defines repository-specific rules for `NaN-De-NaN/PalGuard`.
It supplements the user-level OMX/Codex guidance. Do not duplicate or replace the global OMX workflow, agent catalog, model routing, or runtime instructions here.

## 1. Mission

PalGuard is a Windows-first desktop application for safely detecting, diagnosing, and eventually managing Palworld mods.

Current development must prioritize:

1. Save-data and user-data safety.
2. Prevention of unintended deletion, movement, renaming, or writes.
3. The current containment state and the explicitly approved Stage.
4. Existing contracts and backward compatibility.
5. Official Palworld and upstream technical specifications.
6. The smallest change that satisfies the current task.

Long-term product goals do not authorize implementation beyond the current approved Stage.

## 2. Source of Truth and Task Start

Before planning or editing:

1. Inspect the current branch, `git status`, recent commits, and changed files.
2. Read the repository's current progress/state documents, audits, contracts, tests, and any task-specific handoff.
3. Identify the explicitly approved Stage and its completion criteria.
4. Treat repository code, tests, and current state documents as higher priority than historical plans or long-term goals.
5. Distinguish:
   - official specification
   - fact verified from repository code or data
   - proposal
   - inference
   - unverified assumption

If the approved Stage or containment state is unclear, default to read-only analysis and do not implement write behavior.

## 3. Containment Gate

Unless the current repository source of truth explicitly authorizes otherwise, PalGuard remains under Static Containment / read-only development.

Do not design, implement, restore, or re-enable:

- writes to a real Palworld client or dedicated-server environment
- mod enable or disable operations
- load-order changes or resets
- UE4SS configuration changes
- updates to `PalModSettings.ini` or `ActiveModList`
- deletion, movement, or renaming of mods, settings, residual files, or game files
- unverified conflict winners or definitive “no conflict” decisions
- automatic repair of unknown or unsupported states

Read-only work may include:

- detection
- parsing
- classification
- diagnostics
- evidence collection
- conflict candidates
- write-plan generation without execution
- backup-target calculation without backup creation

Never execute a generated plan as a write operation without a separately approved write Stage.

## 4. Scope Lock

Apply these rules to every task:

- One Stage solves one clearly defined problem.
- Implement only the requested and approved scope.
- Do not add adjacent refactors, renames, abstractions, optimizations, dependency upgrades, or unrelated fixes.
- Prefer existing functions and patterns before adding new systems.
- Stop when the stated completion criteria are satisfied.
- Record adjacent issues separately; do not mix them into the current change.

New managers, registries, adapters, frameworks, scanners, schemas, transaction layers, or management UIs require all of the following:

- required by the current approved Stage
- existing structure cannot safely satisfy the requirement
- a concrete present blocker exists
- scope can be kept narrow
- rollback or removal is explainable
- the cost of not adding it now is explicit

“May be useful later” is not sufficient justification.

## 5. Safety Invariants

Always preserve these invariants:

- Never modify Palworld save data.
- Never automatically delete, move, or rename unknown files.
- Distinguish game files, user data, and managed mods.
- Treat disable, uninstall, and residual cleanup as separate operations.
- Treat mods, archives, JSON, logs, paths, URLs, and IPC input as untrusted.
- Validate path normalization and allowed-root membership.
- Reject path traversal, absolute archive paths, symlinks, junctions, reparse points, and project-external references unless an approved contract explicitly handles them.
- Reject archive bombs, unsafe expansion ratios, excessive sizes, and unsupported formats.
- Prefer fail-closed behavior for unknown or inconsistent states.
- Do not perform dangerous changes while Palworld or a dedicated server is running.
- Do not leave partially applied state after failure.

Future write operations must follow:

`Scan -> Validate -> Plan -> Preview -> User Approval -> Backup -> Apply -> Verify -> Commit or Rollback`

## 6. Architecture Boundaries

### Main Process

Owns:

- filesystem access
- process checks
- network access
- backups and transactions
- IPC sender and input validation
- final path and safety decisions

Do not place large scans, PAK/IoStore parsing, hashing, repeated synchronous I/O, or large business-logic blocks directly in IPC handlers.

### Preload

Expose only small, typed, operation-specific APIs.

Do not expose:

- the full `ipcRenderer`
- arbitrary channel sending
- raw Electron APIs
- arbitrary paths passed directly to Main

### Renderer

Owns presentation, user input, state display, and plan preview.

Do not allow:

- direct Node.js or Electron API use
- direct filesystem decisions
- arbitrary path operations
- final security decisions

### Shared Contracts

Own:

- IPC request and response types
- domain types
- error codes
- diagnostics
- evidence and provenance

### Worker / Utility Process

Use for:

- PAK or IoStore parsing
- hashing
- large file scans
- long-running CPU or I/O work

### Domain / Application

Keep mod detection, classification, diagnostics, and plan generation independent from Electron, React, and OS-specific UI concerns.

## 7. TypeScript and Electron Requirements

For new or modified code:

- Do not introduce `any`.
- Do not introduce `@ts-ignore`.
- Do not use unverified type assertions to bypass validation.
- Validate external and IPC data at runtime.
- Keep `contextIsolation: true`.
- Keep `sandbox: true`.
- Keep `nodeIntegration: false`.
- Keep `webSecurity: true`.
- Keep `webviewTag: false`.
- Deny navigation, new windows, and permission requests by default.
- Validate external URLs against an explicit allowlist.

Do not change these security settings without a dedicated, explicitly approved security Stage.

## 8. Research Rules

Use sources in this order:

1. Current repository code, state documents, contracts, tests, and execution results.
2. Pocketpair and Palworld official documentation.
3. Official Electron, React, TypeScript, and Node.js documentation.
4. Official repositories for UE4SS, PalSchema, and directly used tools.
5. Reliable community material.
6. Clearly labeled inference.

Check current official sources when version-dependent behavior affects the decision.
Do not browse for repository-local facts that can be verified directly from code or tests.

## 9. Change and Validation Rules

For implementation work:

1. Inspect before editing.
2. Make the smallest reversible change.
3. Add or update tests directly tied to the changed behavior.
4. Run targeted validation first.
5. Run broader checks only when relevant to the touched surface.
6. Compare failures against the baseline and separate pre-existing failures from new failures.
7. Inspect the final diff.

Potential validation includes:

- JSON parsing
- schema validation
- unit tests
- contract tests
- containment tests
- integration tests
- lint
- typecheck
- build
- IPC boundary checks
- path traversal tests
- symlink / junction / reparse-point tests
- archive safety tests
- rollback tests
- read-only real-environment verification

Do not claim write, delete, move, configuration, or load-order functionality complete from automated tests alone.

## 10. Permissions and Git

Safe local inspection, editing, linting, typechecking, testing, and building are allowed when they are within the requested scope.

Explicit user authorization is required for:

- commit
- push
- pull request creation
- merge
- release
- writes to a real Palworld environment
- deletion of user data, mods, settings, or save data
- paid services
- large dependency upgrades
- material scope expansion

Authorization for one action does not imply authorization for another.
For example, permission to commit and push does not authorize merge or release.

Do not modify unrelated existing user changes.

## 11. Completion Report

For completed work, report:

```text
Result:
Files:
Validation:
Git:
Unverified:
Real Environment Writes:
```

Add when relevant:

```text
Safety:
Compatibility:
Rollback:
```

Clearly separate:

- completed and verified
- completed but not verified
- blocked
- out of scope
- pre-existing baseline failures

Never report unverified work as complete.

## 12. Final Check

Before concluding, confirm:

- no save data was touched
- the current Stage and containment gate were not exceeded
- scope remained minimal
- read-only and write paths remain separated
- external input and arbitrary paths were not trusted
- dangerous Electron privileges were not exposed
- changes correspond to validation
- rollback remains possible
- no unrelated changes were included
- remaining uncertainty is stated
- the stop condition has been met
