# PalGuard Emergency Containment Decision

## 1. Decision Metadata

- Decision: PalGuard Stage 0.5 — emergency containment of current hazardous functionality
- Repository: `NaN-De-NaN/PalGuard`
- Branch: `main`
- Decision date: 2026-07-23 (Asia/Tokyo)
- Base commit: `13188a03505b7237817eccc087f58567a931eb4c`
- Base commit subject: `docs: add PalGuard current state audit`
- Product under decision: PalGuard `v1.2.1`
- Primary evidence: `docs/audits/CURRENT_STATE_AUDIT.md`
- Scope: upper-level product safety and release judgment; no implementation, release mutation, real Palworld installation, or real MOD was accessed
- Safety priority: preventing game-owned file modification takes precedence over feature availability and backward compatibility

## 2. Executive Decision

**Decision: `WITHDRAW_CURRENT_RELEASE`**

PalGuard `v1.2.1` must not remain the recommended or normally distributed release in its current form. Its ordinary UI can send recursively discovered PAK paths into rename operations without distinguishing game-owned files from managed MODs. The Main Process also accepts Renderer-origin raw paths, and multi-file operations can partially fail while returning success. These are reachable product behaviors, not merely theoretical attack scenarios.

The immediate policy is:

1. Stop recommending and normally distributing `v1.2.1`.
2. Tell existing users to stop all PAK toggle, load-order, reset, and UE4SS toggle operations.
3. Produce a minimal emergency release before Palworld 1.0 feature work.
4. Make that emergency release read-only: retain narrowly scoped discovery and diagnostics, but block all file mutations, Winner claims, and unsupported-as-conflict-free presentation.
5. Do not re-enable mutation until ownership, path containment, transaction, rollback, and synthetic filesystem tests meet the exit criteria in this document.

A warning-only response is insufficient. It cannot prevent a normal user from selecting a game-owned PAK that the application itself presented as a MOD, nor can it prevent a compromised Renderer from reaching generic or application-specific IPC surfaces.

## 3. Evidence Used

The decision uses repository evidence at base `13188a0`:

- `PG-S0-001` (P0): Renderer-origin raw paths reach filesystem reads, writes, and renames without canonical containment or ownership checks.
- `PG-S0-003` (P0): recursive `.pak` discovery does not separate game-owned, user-owned, PalGuard-owned, or unknown files.
- `PG-S0-002` (P1): load-order and reset operations lack preflight, durable journal, rollback, and truthful partial-failure results.
- `PG-S0-004` (P1): unsupported, malformed, unreadable, and genuinely conflict-free PAK results are not represented separately.
- `PG-S0-005` (P1): Main returns conflict MOD objects while Renderer compares them as strings, invalidating conflict association and Winner logic.
- `PG-S0-006` (P1): IPC requests have no runtime payload validation or sender/frame validation.
- `src/preload/index.ts:20-21` exposes the broad `@electron-toolkit/preload` `electronAPI` as `window.electron`, including generic IPC methods.
- `src/main/ipc.ts:49-58` classifies every recursively discovered `.pak` or `.pak.disabled` file as a MOD candidate.
- `src/renderer/src/pages/ModList.tsx:75-78` sends all scanned PAK paths to `reset-load-order`.
- `src/main/ipc.ts:151-164` renames supplied paths and returns `true` even after per-file failures.
- `src/main/ipc.ts:204-231` toggles any supplied `.pak` or `.pak.disabled` path by filename suffix.
- `src/main/ipc.ts:321-361` performs two-pass load-order renames without rollback and returns `true` after failures.
- `src/main/ipc.ts:168-201` and `src/renderer/src/pages/ModList.tsx:53-61,106-110` use incompatible conflict representations.
- `src/main/pakReader.ts:48-101` uses fixed footer assumptions, unchecked numeric conversions, and unbounded index allocation; unsupported input can become an empty asset list.
- `package.json` contains no automated test command, and the repository contains no transaction, ownership, parser, or UI safety tests.

No accident report, exploit execution, or real game file is required to establish the decision. The code-level path from ordinary UI actions to unowned file mutation is sufficient.

## 4. Risk Model

### Safety classifications

| Risk | Current reachability | Impact | Recovery | Containment implication |
| --- | --- | --- | --- | --- |
| Game-owned PAK renamed as a MOD | Ordinary scan plus reset/toggle UI | Game installation corruption or launch/runtime failure | Often recoverable through verification or reinstall, but not guaranteed to be understood by the user | P0; mutation must stop |
| Renderer-origin arbitrary matching-path mutation | Application-specific and generic IPC boundary | Files outside an approved installation root can be renamed or overwritten | Depends on target and available backup | P0; raw path authority and generic IPC must be removed |
| Partial load-order rename | Ordinary up/down/reset UI | Mixed temporary/final names and incorrect MOD state | Usually recoverable manually, but state is not journaled | P1; warning cannot make the operation transactional |
| UE4SS `mods.txt` overwrite | Ordinary script toggle UI | Configuration corruption or wrong MOD line changed | Often recoverable if original content is known | P1/P2; direct writes must stop until safe editing exists |
| False conflict-free result | Automatic refresh/conflict scan | User acts on missing or unsupported evidence | No direct file damage, but unsafe decisions may follow | P1; no conflict-free claim without explicit capability state |
| Incorrect Winner display | Automatic conflict UI | Misleading load-order guidance | Informational correction only | P1; Winner must stop |
| Renderer compromise with broad bridge | `window.electron` generic IPC plus unsandboxed window | Enlarged access to Main IPC and Electron-adjacent functions | Incident-dependent | Remove broad bridge and validate remaining IPC |

### Decision rules applied

- Reachable game-file corruption is treated as P0 even when recovery is often possible.
- Unknown ownership is read-only.
- A confirmation dialog or warning does not establish ownership, containment, atomicity, or rollback.
- A boolean `true` is not evidence that a multi-file operation completed.
- Unsupported parser input is not equivalent to no conflict.
- No reported accident is not evidence of safety.

## 5. Option Comparison

| Option | Game-file and MOD risk | User / Renderer impact | Implementation, evidence, and testability | Roadmap / compatibility / release urgency | Decision |
| --- | --- | --- | --- | --- | --- |
| A — Maintain current behavior | Leaves both P0 paths and all P1 mutation defects reachable | No immediate UX disruption, but normal actions remain hazardous; Renderer compromise retains broad impact | No implementation, but contradicts available evidence and cannot be validated as safe | Preserves compatibility only by preserving unsafe behavior; release urgency remains critical | **REJECT** |
| B — Warning only | Does not prevent unowned PAK selection, raw-path IPC, partial rename, or direct `mods.txt` overwrite | Adds friction and may create false reassurance | Small implementation; easy to test visually, but cannot prove containment | Minimal roadmap disruption, but unacceptable residual risk | **REJECT** |
| C — Disable only hazardous mutation features | Closes ordinary UI mutation if both UI and Main handlers are blocked; does not by itself close generic IPC or misleading conflict/Winner output | Existing users lose management actions but keep diagnostics | Small-to-medium implementation; must prove Main rejects calls, not only hide controls | Useful containment component; incomplete if broad IPC and certainty claims remain | **CONDITIONAL COMPONENT** |
| D — Read-only mode | Removes file mutation and can preserve diagnostic value; residual read/privacy/availability risks remain manageable with bounded IPC | Largest feature reduction short of withdrawal, but behavior is understandable and recoverable | Medium implementation; strongly testable with synthetic directories and assertions that no files change | Best temporary product state and least likely to conflict with later Palworld 1.0 architecture | **RECOMMENDED TARGET STATE** |
| E — Stop current release distribution | Immediately prevents new users from receiving the known-hazard binary; existing installations remain exposed until notice reaches users | New downloads stop; existing users need clear guidance | Release-channel action and communication, with no code dependency | Highest urgency; reversible after a verified emergency build exists | **RECOMMENDED IMMEDIATE RELEASE ACTION** |
| F — Implement an emergency fix first | Can close the two P0 paths before broader compatibility work | Requires a new version and migration message; users regain a supported diagnostic build | Medium, bounded scope; testable without real game data using temporary directories | Must precede Palworld 1.0 feature expansion; avoids building new features on unsafe boundaries | **REQUIRED NEXT ENGINEERING STEP** |

The selected policy is one containment sequence: **Option E immediately, followed by Option F producing Option D**. Options A and B are unsafe. Option C is necessary but insufficient unless implemented as part of the read-only emergency release.

## 6. Required Decisions

| # | Question | Decision | Basis |
| ---: | --- | --- | --- |
| 1 | Can `v1.2.1` be recommended as-is? | **NO** | Ordinary UI paths can mutate game-owned or unknown PAKs. |
| 2 | Can `v1.2.1` continue to be distributed as-is? | **NO** | Distribution would expose new users to known P0 behavior without containment. |
| 3 | Must PAK toggle stop immediately? | **YES** | It renames suffix-matching Renderer-supplied paths without ownership or containment. |
| 4 | Must load-order change stop immediately? | **YES** | It renames multiple unowned paths without preflight or rollback and can return false success. |
| 5 | Must load-order reset stop immediately? | **YES** | The UI submits every scanned PAK, including potential game-owned PAKs. |
| 6 | Must UE4SS `mods.txt` editing stop immediately? | **YES** | It directly overwrites a configuration file derived from a raw path, without atomic replacement or safe literal matching. |
| 7 | Can conflict display remain as reference information? | **CONDITIONAL** | Only after it is explicitly non-authoritative, parser failures are visible, object/string contracts agree, and no empty result is presented as proof of no conflict. Until then it is blocked. |
| 8 | Must Winner display stop? | **YES** | Current Winner calculation uses incompatible data shapes and lacks authoritative load-order proof. |
| 9 | Must the product move to read-only mode? | **YES** | Read-only mode is the smallest product state that removes mutation while retaining bounded diagnostic value. |
| 10 | Must the emergency fix precede Palworld 1.0 work? | **YES** | New compatibility work must not be built on known P0 mutation and ownership boundaries. |
| 11 | Must the existing release receive a warning? | **YES** | Existing binaries cannot be made safe remotely; users need explicit stop-use instructions. |
| 12 | Is an existing-user notice required? | **YES** | Users may continue hazardous operations after distribution stops unless directly informed. |

## 7. Recommended Immediate Product State

The supported interim state is a **new, versioned read-only containment release**. `v1.2.1` itself is withdrawn; it is not reclassified as safe merely by publishing a warning.

| Feature | Decision | Reason | Required condition |
| --- | --- | --- | --- |
| Scan | **WARN** | Read-only discovery is useful, but current `.pak` results are ownership-unknown candidates and scanning is synchronous/unbounded | Label results as candidates, never as owned MODs; no mutation controls; validate the selected installation root; bound scan work |
| PAK toggle | **BLOCK** | P0 raw-path and ownership risk | Remains blocked until ownership, containment, preflight, rollback, and tests satisfy Section 13 |
| Load-order change | **BLOCK** | Multi-file non-transactional rename with false-success behavior | Remains blocked until transactional operation planning and rollback are verified |
| Load-order reset | **BLOCK** | Submits all scanned PAKs, including potential game files | Remains blocked until only positively owned MODs can enter the plan |
| UE4SS toggle | **BLOCK** | Direct non-atomic `mods.txt` overwrite from a raw path | Remains blocked until controlled-root, literal-name, atomic-write, backup, and tests exist |
| Conflict display | **BLOCK** | Unsupported and parse-failed PAKs collapse into empty evidence; Main/Renderer shape is inconsistent | May later become **WARN** only after explicit capability/error states and contract tests |
| Winner display | **BLOCK** | Current calculation is structurally wrong and load order is not authoritative | Requires verified conflict contract and authoritative load-order evidence; not part of the emergency release |
| Log display | **ALLOW** | Observed behavior is read-only and bounded to a 50 KiB tail per file | Resolve through a validated Main-owned installation; preserve failure/unknown status |
| Update display | **WARN** | Informational only, but remote shape, response limits, and external URL handling are not validated | Disable external links or require HTTPS plus host allowlist; show stale/error/unknown distinctly |

## 8. Minimum Emergency Fix Scope

### Mandatory for the emergency read-only release

1. Remove `window.electron` / broad `electronAPI` exposure. Expose only named application operations.
2. Remove or hard-deny the Main IPC handlers for PAK toggle, load-order change, load-order reset, and UE4SS `mods.txt` writes. Hiding Renderer controls alone is insufficient.
3. Remove or disable all corresponding Renderer controls and explain why they are unavailable.
4. Stop accepting Renderer-provided raw filesystem paths for remaining operations. Resolve a validated, Main-owned selected installation identity and derive allowed read paths in Main.
5. Add runtime request validation and sender/frame validation for every remaining IPC operation.
6. Treat all scanned PAKs as ownership-unknown candidates. Do not provide an action that can mutate them.
7. Disable conflict and Winner UI in the minimal build, unless the build instead implements explicit `unsupported` / `parse-failed` states and a tested shared conflict contract. Disabling is the smaller acceptable containment.
8. Ensure no mutation channel is reachable through either `window.api` or another preload/global bridge.
9. Add minimum synthetic temporary-directory tests proving:
   - mutation IPC channels are absent or always rejected;
   - scan/log operations do not write, rename, or remove files;
   - arbitrary Renderer paths cannot escape the selected Main-owned root;
   - unsupported parser input is not presented as conflict-free if conflict display is retained.
10. Update the application version and clearly identify the build as an emergency read-only containment release, not Palworld 1.0 compatibility.
11. Publish Japanese and English warnings for `v1.2.1` and stop presenting it as the recommended download.

### Recommended in the same emergency release

- Set explicit secure BrowserWindow preferences, including `contextIsolation: true`, `nodeIntegration: false`, and a tested path toward `sandbox: true`.
- Block unexpected navigation and validate external URLs by protocol and host.
- Return typed result/error states instead of booleans, empty arrays, or console-only failures.
- Bound scan depth, file count, work duration, and cancellation behavior.
- Separate Renderer preferences from privileged Main-owned installation state.

### May be deferred to the formal safety/Palworld 1.0 stages

- A complete ownership database and import/deployment model, provided all mutation remains blocked.
- Game-owned PAK exclusion heuristics, provided scan results remain read-only ownership-unknown candidates.
- Transaction journals, backup, quarantine, atomic multi-file operations, and rollback, provided mutation remains blocked.
- A new PAK/IoStore parser, provided conflict/Winner claims remain blocked.
- Workshop, `Info.json`, `InstallRules`, profiles, dependency management, and the target architecture migration.

Operation preflight, positive ownership, transactionality, and rollback are not optional forever; they are exit requirements before any mutation feature can be re-enabled.

## 9. Features Allowed Before Fix

Because `v1.2.1` is withdrawn, the following are harm-reduction instructions for existing users, not a recommendation to continue using the release:

- Select or view the configured installation path.
- View MOD scan results only as unverified file candidates.
- View local logs.
- View static application information.
- View update text only without relying on unvalidated external links.

Users must not interpret an empty conflict display as proof of compatibility or safety.

## 10. Features Blocked Before Fix

- PAK enable/disable.
- Load-order up/down changes.
- Load-order reset.
- UE4SS/script enable/disable through `mods.txt`.
- Any other file write, rename, move, removal, deployment, or configuration rewrite.
- Conflict-free claims for unsupported, unreadable, corrupt, or unparsed PAKs.
- Winner badges or authoritative load-order claims.
- Use of `window.electron.ipcRenderer.*` as an application API.

## 11. User Communication Requirement

**User notice required: YES**

The notice must be available in Japanese and English and must:

- identify affected version `v1.2.1`;
- state that normal MOD-management operations can rename game-owned or unknown PAK files because ownership is not distinguished;
- instruct users to stop PAK toggle, load-order, reset, and UE4SS toggle operations immediately;
- state that conflict and Winner displays are not authoritative;
- explain that withdrawal is preventive and does not depend on a known public accident report;
- distinguish the future emergency read-only release from Palworld 1.0 compatibility;
- avoid claiming that “disabled” means no MOD files can load;
- provide a recovery-oriented contact or issue-reporting path without asking users to upload save data or private logs publicly.

A generic “use at your own risk” disclaimer is not sufficient because it does not identify the affected operations or prevent the product from presenting game-owned files as actionable MODs.

## 12. Release Handling Recommendation

1. Mark `v1.2.1` as withdrawn, unsafe for mutation use, or otherwise not recommended on every normal download surface.
2. Stop directing new users to the `v1.2.1` binary.
3. Preserve release provenance and checksums if needed for auditability; do not silently replace the binary under the same version.
4. Add a prominent Japanese/English warning to the existing release entry and project landing surfaces.
5. Publish the emergency read-only build as a new version after Section 13 criteria pass.
6. Do not describe the emergency build as full Palworld 1.0 support.
7. Resume broader compatibility development only after the emergency release closes the P0 paths.

Release urgency is **immediate**. This document recommends release actions but does not execute them.

## 13. Exit Criteria

### Exit from current-release withdrawal to a supported read-only release

All of the following must be demonstrated:

- `window.electron` and generic IPC exposure are absent.
- Only named, necessary read-only operations are exposed by preload.
- Mutation UI controls and Main mutation handlers are absent or hard-denied.
- Remaining IPC inputs have runtime validation and sender/frame checks.
- Remaining filesystem reads are resolved from a validated Main-owned installation identity and approved roots.
- Synthetic tests prove no write, rename, move, or delete occurs during supported workflows.
- Scan results are labeled ownership-unknown candidates and cannot become mutation targets.
- Conflict and Winner displays are disabled, or explicit unsupported/error states and shared-contract tests are complete.
- External update links are disabled or protocol/host validated.
- Japanese and English warning/release notes are complete.
- Version, build identity, typecheck, targeted tests, build, and packaging checks pass from the intended release configuration.

### Exit from read-only containment to mutation re-enablement

All of the following additional criteria are required:

- Stable installation and MOD identities are Main-owned.
- Game-owned, user-owned, PalGuard-owned, and unknown files are explicitly separated.
- Unknown files are read-only.
- Canonical containment handles drive casing, traversal, UNC paths, symlinks, junctions, reparse points, reserved names, and alternate data streams.
- Relevant running processes block mutation by default.
- Every mutation is represented by a preflighted operation plan.
- Backups, durable journal, postcondition validation, rollback, and recovery behavior are tested.
- Partial failure cannot return success.
- Temporary-directory integration tests cover collisions, read-only targets, interrupted operations, and rollback.
- Conflict/Winner behavior, if used for mutation decisions, has explicit parser capability and authoritative load-order evidence.

## 14. Unknowns

- No real Palworld installation, game-owned PAK, user MOD, save data, or `mods.txt` file was accessed.
- The prevalence of affected user workflows and whether any user has already experienced corruption are unknown.
- The exact behavior of current Palworld PAK/IoStore formats is outside this Stage.
- Current release-host configuration and the mechanics of marking or withdrawing the release were not inspected or changed.
- The emergency fix implementation effort is estimated only by source scope; no code was changed and no test framework was selected.
- It is unknown whether external wrappers or deployment policy reduce exposure, but no such control is present in the repository.

These unknowns do not weaken the containment decision because the two P0 paths are established by repository code and ordinary UI reachability.

## 15. Final GO / NO-GO

| Product state | Decision |
| --- | --- |
| Continue recommending or distributing `v1.2.1` as-is | **NO-GO** |
| Existing users continue mutation functions | **NO-GO** |
| Warning-only continuation | **NO-GO** |
| Emergency read-only release after Section 13 criteria | **CONDITIONAL GO** |
| Re-enable mutation before ownership and transaction exit criteria | **NO-GO** |
| Begin Palworld 1.0 feature expansion before emergency containment | **NO-GO** |

**Final decision: `WITHDRAW_CURRENT_RELEASE`.**

The next supported product state is a separately versioned, verified read-only emergency release. Mutation features remain blocked until positive ownership, bounded path authority, transactional safety, rollback, and automated filesystem tests are complete.
