# PalGuard Product Specification and Roadmap

- Repository: `NaN-De-NaN/PalGuard`
- Updated: 2026-09-28 (Asia/Tokyo)
- Document role: Current product specification and 2.0.0 release state; historical implementation route retained below
- Status: **PalGuard 2.0.0 RELEASED / CLOSED**
- Product: Proprietary freeware; development source is private
- Desktop shell: Tauri 2
- Package version: 2.0.0
- Distribution: `NaN-De-NaN/PalGuard-Releases`
- Support target: Windows x64; Steam client and supported Windows Dedicated Server
- Product scope: Safe MOD diagnosis and supported management operations
- Default containment: read-only; real writes require explicit operation-specific authority

> PalGuard 2.0.0 is released as proprietary freeware. The development repository is private; public distribution is through `NaN-De-NaN/PalGuard-Releases`.
>
> The 2.0.0 release is complete. Future development is need-driven and requires a separately approved Stage. This document does not authorize real-environment mutation, Git commit/push, another release, or future write features.
>
> `PALGUARD_CURRENT_STATE.md` is the dynamic current-state authority. Sections explicitly labeled as historical retain the earlier implementation route and must not be read as current work or next actions.

---

## 1. Executive Decision

PalGuard 2.0.0 has been publicly released as **proprietary freeware**. Its development source remains private. Open-source distribution is not the current product state; it may be reconsidered separately in the future.

Release state:

```text
PALGUARD_2_0_0_RELEASED / CLOSED
Version: 2.0.0
Desktop: Tauri 2 / Windows x64
Public Distribution: NaN-De-NaN/PalGuard-Releases
Release: v2.0.0 / PUBLISHED / NON-PRERELEASE
Installer build / install / installed launch / Human UI Review: PASS
```

Current next:

```text
2.0.0 release complete.
Future development is need-driven and requires a separately approved Stage.
```

The supported product scope is Palworld Steam-client and supported Windows Dedicated Server environments, with safe MOD diagnosis and supported management operations.

The existing operation-specific write safety contract remains mandatory:

```text
Validate -> Plan -> Preview -> User Approval -> Backup -> Apply -> Verify -> Commit or Rollback
```

No default feature sequence is active. A future feature requires a concrete need and a separately approved Stage.

### 1.1 What remains strict

PalGuard must continue to prevent:

- writes to Palworld save/user data;
- unintended target writes;
- unintended delete/move/rename;
- following hostile or ambiguous filesystem indirections when authority depends on identity;
- treating unknown files as PalGuard-owned;
- silent repair of unsupported or inconsistent state;
- exposing unrestricted target mutation capability through the desktop UI;
- presenting weak evidence as ownership, compatibility certainty, safe-to-delete authority, or a conflict winner.

### 1.2 What no longer needs to block progress

The following are ordinary bugs or later compatibility work unless they create destructive behavior on the current supported PC:

- a detector misses a MOD;
- a parser does not understand a format;
- a diagnostic explanation is incomplete;
- the UI needs polish;
- the app fails on another user's PC;
- an unsupported Windows/filesystem combination is rejected;
- packaging/signing/update infrastructure is incomplete;
- broad fault-injection coverage is incomplete;
- a future optional convenience feature is absent.

---

## 2. Product Mission and Long-term Destination

The historical implementation route in Sections 4–14 records the earlier MVP and PM-stage plan. Its stage statuses and proposed sequence are retained as history, not current authority.

PalGuard 2.0.0 is a Windows-first Palworld MOD diagnostic and supported safe MOD-management tool, distributed as proprietary freeware.

The long-term tool should help a user understand and eventually manage:

- Palworld Steam-client MOD environments;
- Windows dedicated-server MOD environments;
- official Steam Workshop content;
- supported manual PAK/LogicMods content;
- supported UE4SS/Lua/native-loader content;
- prerequisites such as PalSchema where relevant;
- malformed, duplicate, residual, conflicting, ambiguous, unsupported, or outdated states;
- dependency relationships;
- load-order constraints and recommendation candidates.

The long-term project may later add:

- install/deploy;
- enable/disable;
- supported configuration changes;
- profiles;
- load-order application;
- backup and rollback;
- supported uninstall and cleanup;
- recovery after interrupted operations.

Future capability changes require need-driven, separately approved Stages and must preserve the safety contract.

Permanent invariant:

> **PalGuard never modifies Palworld save data.**

---

## 3. Source and Freshness Priority

When sources conflict, use this order:

1. live repository code, tests, Git state, and execution evidence;
2. `PALGUARD_CURRENT_STATE.md`;
3. current explicitly approved Stage/Acceptance;
4. `PALGUARD_SAFETY_CONSTRAINTS.md`;
5. `docs/architecture/PALGUARD_TAURI_MVP_ARCHITECTURE.md`;
6. this specification/roadmap;
7. `PALGUARD_PROJECT_OVERVIEW.md` and `PALGUARD_REPOSITORY_GUIDE.md`;
8. historical Stage/audit documents;
9. conversation history or inference.

Historical B3/B4/B5/native-evidence audits remain evidence of completed work. They do not automatically define the next product Stage.

---

## 4. Historical MVP Foundation and State at Original Roadmap

The project has moved beyond the read-only foundation phase.

Confirmed foundation includes:

- Static Containment replacing unsafe legacy mutation paths;
- read-only domain/diagnostic contracts;
- separation of evidence from ownership/authority;
- Windows native no-follow/root identity primitives;
- Route B bounded native-helper work;
- B4 synthetic Main-owned root authority prototype;
- B5A trusted native Windows host tuple source;
- B5 read-only Windows synthetic root observation primitive;
- B5 FIX1 preserving explicit native failure classification;
- strict rejection of destructive rights in the read-only native path;
- Tauri 2 desktop vertical slice;
- real Palworld read-only root observation;
- useful MOD inventory classification;
- Japanese-first diagnostic UI;
- search/filter;
- rescan;
- explicit unknown/malformed/ambiguous/unsupported presentation.

### 4.1 Read-only MVP closure

The following MVP stages are complete:

```text
MVP-1 — TAURI READ-ONLY VERTICAL SLICE
PASS / CLOSED

MVP-2 — REAL PALWORLD READ-ONLY SCAN
PASS / CLOSED

MVP-3 — MINIMUM USEFUL MOD INVENTORY
PASS / CLOSED

MVP-4 — USABLE DIAGNOSTIC UI AND MVP CLOSE
PASS / CLOSED
```

MVP decision:

```text
PALGUARD_READ_ONLY_MVP_COMPLETE
```

### 4.2 Latest confirmed real-use snapshot

At MVP close, the maintainer's current Palworld Steam-client installation produced:

```text
Native observations: 113
Useful inventory: 36

Manual PAK: 6
LogicMods: 5
UE4SS: 2
Lua: 14
PalSchema: 1
Unknown: 8
```

Observed diagnostics included:

- `AMBIGUOUS`;
- `DUPLICATE_LOADER_CANDIDATE`;
- `MALFORMED_LAYOUT`;
- `WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE`;
- `UNKNOWN`.

These values are a historical close snapshot, not a permanent fixture. Live scan results override them.

### 4.3 Current pivot

Native-foundation work is no longer the default next activity.

New native/path/security work must show one of:

1. it directly enables the current approved user-facing Stage; or
2. it prevents a concrete destructive-safety failure.

Otherwise defer it.

---

## 5. Completed MVP Definition

The first PalGuard MVP is **PalGuard Read-only Diagnostic for the maintainer's current PC**.

It is complete because the maintainer can:

1. launch the Tauri desktop app;
2. explicitly select the Palworld Steam-client root;
3. have the backend validate the selected root read-only;
4. run a bounded scan of approved MOD-related locations;
5. see useful MOD-related inventory;
6. see useful diagnostics for missing, malformed, duplicate, unsupported, ambiguous, or unknown states;
7. understand failures instead of receiving an empty false-success result;
8. rescan without restarting the app;
9. inspect evidence/details;
10. search/filter the inventory;
11. confirm PalGuard did not write/delete/move/rename target files;
12. keep Palworld save/user data untouched.

### 5.1 Questions the completed MVP can answer

Within the currently implemented detection depth:

- What MOD-related content did PalGuard observe?
- Where was it observed relative to the approved root?
- What technology does the evidence suggest?
- Is the observation recognized, malformed, unsupported, ambiguous, or unknown?
- Are obvious prerequisites missing?
- Are obvious duplicate loader/package candidates present?
- Did the scan complete, partially fail, or reject the environment?
- What evidence caused a displayed diagnostic?

### 5.2 Questions the completed MVP does not yet reliably answer

The current MVP does not yet promise:

- whether every installed MOD is active at runtime;
- whether two MODs are semantically compatible;
- an authoritative conflict winner;
- a definitive "no conflict" conclusion;
- the correct load order for every MOD set;
- deep internal PAK/IoStore semantics;
- ownership or safe-to-delete authority;
- external Steam Workshop package correlation outside the approved root;
- automatic repair;
- installation/enable/disable/update/uninstall.

---

## 6. Initial Supported Environment

The initial support target remains intentionally narrow: the maintainer's current development environment.

Current native evidence baseline:

```text
Windows version family: 10.0 / build 26200
Product type: workstation
Native architecture: amd64
Volume policy: local fixed NTFS
Target: Palworld Steam client
```

This is not a promise of compatibility with all Windows 11 systems.

### 6.1 Current support policy

- current maintainer PC: supported target;
- current Palworld Steam-client installation: primary real target;
- current local fixed NTFS layout: supported target;
- other machines/configurations: unverified unless later tested.

Unsupported/unverified environments may fail clearly. They do not require compatibility work until demonstrated demand exists.

### 6.2 Deferred environments

Unless required by a concrete current Stage, defer:

- ARM64;
- Windows Server;
- older Windows builds;
- other Windows 11 build families;
- network shares;
- mapped drives;
- removable drives;
- ReFS/FAT/exFAT;
- SUBST/DOS-device aliases;
- VHD/VHDX and unusual volume mounts;
- third-party reparse layouts not encountered on the supported target.

---

## 7. Current Read-only Functional Contract

### FR-1 — Tauri desktop startup

- Tauri 2 is the canonical desktop shell.
- The WebView/frontend does not receive raw filesystem mutation authority.
- The frontend requests bounded operations and displays results.
- A startup failure is an ordinary bug unless it compromises data safety.

### FR-2 — Explicit Steam-client root selection

- The user explicitly selects the Palworld Steam-client root.
- The backend decides whether the root is acceptable.
- Raw path strings are input, not ownership or mutation authority.
- A validated root must not become a reusable arbitrary filesystem token in the WebView.

### FR-3 — Read-only root validation

Reuse B3/B4/B5 concepts where they materially protect the real target:

- root identity/containment;
- no-follow/reparse rejection where required;
- expected Palworld structure;
- supported host/filesystem tuple;
- explicit failure if authority cannot be established safely.

### FR-4 — Bounded scan

The backend scans only approved relative locations required by the current read-only feature set.

The scan remains:

- read-only;
- bounded;
- explicit about incomplete/failure results;
- free of cleanup operations against the real Palworld target.

### FR-5 — Useful inventory

For each useful observed artifact/package, expose only bounded DTO information needed by the UI, such as:

- observation ID;
- relative/redacted location;
- technology candidate;
- declared name/ID where safely parsed;
- support/validation state;
- relevant evidence summary;
- diagnostics.

Do not turn filename/path/metadata into ownership authority.

### FR-6 — Diagnostic state separation

Preserve useful distinctions such as:

- `UNKNOWN`;
- `UNSUPPORTED`;
- `MALFORMED`;
- `AMBIGUOUS`;
- missing prerequisite candidate;
- duplicate-loader/package candidate;
- target/root rejection;
- observation failure;
- incomplete scan.

### FR-7 — UI states

The UI supports:

- choose/select root;
- scan;
- rescan;
- loading;
- empty;
- partial/failure;
- inventory;
- diagnostics;
- details/evidence;
- search/filter.

### FR-8 — No-write guarantee

Read-only stages must not:

- write target files;
- delete target files;
- move/rename target files;
- change MOD enable/disable state;
- change load order;
- change configuration;
- touch Palworld save/user data.

Application-local/report files may be written only to PalGuard-owned or explicitly user-selected destinations and must not be confused with Palworld target ownership.

---

## 8. Current Detection Scope

### 8.1 Implemented useful classes

Current MVP detection includes, where supported by observed evidence:

- Steam-client root structure;
- bounded Workshop candidates inside the approved root;
- manual PAK candidates;
- LogicMods candidates;
- UE4SS layout/presence candidates;
- Lua layout candidates;
- PalSchema layout/prerequisite candidates;
- duplicate-loader candidates;
- malformed/ambiguous/unknown states.

### 8.2 Evidence progression

Use:

```text
Observed artifact
-> bounded evidence
-> technology candidate
-> support/validation state
-> diagnostic
```

Never silently promote this to:

```text
ownership
safe-to-delete
compatibility certainty
conflict winner
mutation authority
```

### 8.3 Deep analysis remains demand-driven

Do not add repak/retoc/deep parsers merely for completeness.

Deep parsing is justified only when a concrete diagnostic cannot be answered safely and usefully with shallower evidence.

---

## 9. Non-functional Requirements

| Area | Rule |
| --- | --- |
| Destructive safety | No unintended target mutation; save/user data remains protected. |
| Failures | No false successful empty scan when observation actually failed. |
| Performance | Usable on the maintainer's current PC; optimize real bottlenecks, not theoretical ones. |
| Modularity | Detectors/backend operations remain small and replaceable. |
| Security boundary | WebView does not decide filesystem authority or receive arbitrary filesystem power. |
| Privacy | Avoid unnecessary absolute-path/raw-content exposure. |
| Reliability | Ordinary bugs are fixed iteratively; destructive partial state is unacceptable. |
| Compatibility | Expand only from demonstrated demand. |
| Packaging | Useful but not a prerequisite for diagnostic feature work unless distribution becomes the active goal. |
| Explainability | Recommendations/diagnostics should state the evidence and uncertainty that produced them. |

---

## 10. Architecture Direction

Canonical architecture:

```text
Tauri WebView / React + TypeScript
        |
        | bounded command request
        v
Tauri Rust backend safety boundary
        |
        +-> root validation / observation
        +-> existing native helper or Windows primitive when needed
        +-> small detector modules
        +-> diagnostic / recommendation mapping
        |
        v
versioned bounded DTO
        |
        v
WebView presentation
```

### 10.1 Modularity rule

Prefer small modules by responsibility:

- root selection/validation;
- native observation bridge;
- scanner orchestration;
- Workshop detector;
- PAK/LogicMods detector;
- UE4SS detector;
- PalSchema detector;
- dependency/correlation analysis;
- load-order diagnostics;
- diagnostic mapping;
- report mapping/export;
- frontend presentation.

Do not add a generic Manager/Registry/Framework/Plugin system merely for future use.

### 10.2 Authority rule

Read-only evidence may feed recommendations and plans.

It must not directly become a write operation.

Conceptually:

```text
Observation
-> Classification
-> Diagnostic
-> Recommendation
-> Plan
```

and only a separately authorized future write stage may continue to:

```text
Approval
-> Backup
-> Apply
-> Verify
-> Commit or Rollback
```

---

## 11. Completed MVP Roadmap

These milestones are now historical completed implementation chunks.

| Stage | Result | Status |
| --- | --- | --- |
| MVP-0 — Documentation and Direction Sync | Tauri/current-PC-first/read-only direction fixed | CLOSED |
| MVP-1 — Tauri Read-only Vertical Slice | Tauri command round-trip and synthetic scan | PASS / CLOSED |
| MVP-2 — Real Palworld Read-only Scan | Real selected root observed read-only | PASS / CLOSED |
| MVP-3 — Minimum Useful MOD Inventory | Useful classified MOD inventory | PASS / CLOSED |
| MVP-4 — Usable Diagnostic UI and MVP Close | Routine diagnostic UI, search/filter, Human Review | PASS / CLOSED |

MVP exit:

```text
PALGUARD_READ_ONLY_MVP_COMPLETE
```

Do not reopen MVP stages merely to add optional Post-MVP features.

---

## 12. Verification and BFV Stop Rule

Before adding an audit, proof, test matrix, compatibility lane, abstraction, helper, or extra Stage, ask:

> If this work is deleted, can the requested outcome still be implemented on the supported PC without risking destructive behavior?

If yes, defer it.

Examples:

```text
Need to prove all Windows 11 builds for a PalSchema explanation change?
No -> defer.

Need to prevent an external Workshop read scope from escaping its approved Steam library root?
Yes -> keep.

Need deep PAK parsing only because it might be useful someday?
No -> defer.

Need to preserve a failed detector as INCOMPLETE instead of complete empty success?
Yes -> keep.

Need a new generic plugin framework for three small detectors?
No -> defer.
```

Validation is a tool for shipping a safe useful program. It is not the product.

---

## 13. Current Non-scope Until Explicitly Authorized

The completed read-only MVP does **not** authorize:

- install/deploy;
- MOD enable/disable outside an explicitly authorized operation-specific Stage;
- delete/move/rename/quarantine;
- residual cleanup;
- load-order mutation;
- configuration writes;
- `InstallRule` execution;
- profile activation;
- target backup/rollback execution;
- dependency auto-install;
- automatic conflict winners;
- dedicated-server mutation;
- broad machine compatibility work;
- release/signing work unless selected as the active Stage.

### 13.1 Selected Feature Pack (post-2.0.0, completed on branch)

Implemented as target-read-only observation plus PalGuard-owned metadata/output writes. It does not widen any supported write authority; the Validate → Plan → Preview → User Approval → Backup → Apply → Verify → Commit or Rollback contract is unchanged.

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

### 13.2 Future Candidates

The following were considered and are **not** implemented. Each requires a separately approved Stage.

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

---

# 14. Historical Post-MVP Implementation Roadmap

Post-MVP work is now ordered by **user-visible value and dependency**, not completeness anxiety.

The default route toward the Safe MOD Manager is below.

A Stage may be skipped or reordered only when real use demonstrates a stronger need.

---

## PM-1 — Diagnostic Explainability and Real-use Accuracy

**Default next Stage.**

Goal:

> Make existing diagnostics explain what PalGuard actually saw and why it reached the conclusion.

Current high-value examples:

- explain why PalSchema is `MALFORMED_LAYOUT`;
- show which expected/observed layout members produced the result;
- explain `DUPLICATE_LOADER_CANDIDATE` using the actual candidate artifacts;
- improve `AMBIGUOUS` / `UNKNOWN` explanations;
- fix real detector misses or misleading messages found during routine use.

Example direction:

```text
PalSchema
構成に問題がある可能性があります

✓ PalSchema candidate directory observed
✓ category/layout evidence observed
✗ expected layout member not observed

Result:
MALFORMED_LAYOUT

PalGuard has not modified or repaired this installation.
```

Rules:

- explanation must remain evidence-bounded;
- no auto-repair;
- no safe-to-delete claim;
- do not invent a new deep parser unless the explanation genuinely requires it.

Exit candidate:

```text
DIAGNOSTICS_EXPLAIN_REAL_FINDINGS
```

---

## PM-2 — External Steam Workshop Read-only Correlation

Goal:

> Safely observe the Palworld Workshop package area outside the selected game root and correlate it with current Workshop candidates.

Current blocker/evidence:

```text
WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE
```

Required direction:

- establish an explicit bounded external read scope;
- identify the relevant Steam library/Workshop root without scanning the whole drive;
- validate containment/reparse/identity as required by the selected design;
- observe only the Palworld-relevant Workshop content area;
- correlate package IDs/artifacts as evidence;
- preserve missing/ambiguous/unsupported states.

Do not:

- recursively search arbitrary Steam libraries;
- turn Workshop ID/path into ownership or safe-delete authority;
- add mutation capability;
- auto-subscribe/unsubscribe;
- modify Steam metadata.

Exit candidate:

```text
WORKSHOP_REAL_CONTENT_VISIBLE_READ_ONLY
```

---

## PM-3 — Diagnostic Report Export

Goal:

> Save the current bounded diagnostic result for sharing, comparison, troubleshooting, and future history features.

Initial formats:

```text
Markdown
JSON
```

Prefer the smallest useful implementation.

A report may contain:

- PalGuard version;
- scan timestamp;
- supported environment summary;
- redacted/controlled target identifier;
- inventory summary;
- bounded observations;
- diagnostics;
- evidence summaries;
- detector completion state;
- explicit unknown/unsupported states.

Do not export by default:

- raw secrets;
- unrestricted file contents;
- reusable authority tokens;
- unnecessary full absolute paths.

Write boundary:

```text
Palworld target:
READ ONLY

Report destination:
PalGuard-owned or explicitly user-selected output
```

Report export is **not** Palworld target mutation.

Exit candidate:

```text
DIAGNOSTIC_REPORT_EXPORT_WORKS
```

---

## PM-4 — Routine Real-use Detector Iteration

Goal:

> Fix concrete misses, false classifications, performance problems, and newly encountered real MOD layouts.

This is not a broad completeness Stage.

Only add work demonstrated by real use, such as:

- a current MOD technology PalGuard fails to recognize;
- a known layout that produces misleading `UNKNOWN`;
- an actual scan bottleneck;
- a diagnostic that cannot distinguish two materially different states.

No speculative detector inventory.

Exit is issue-specific.

---

## PM-5 — Dependency and Conflict Evidence

Goal:

> Build richer read-only relationships between already observed MOD candidates.

Possible evidence sources, when actually available:

- explicit prerequisite metadata;
- existing configuration/manifest declarations;
- package identifiers;
- known loader relationships;
- known file/destination overlap;
- deep PAK/IoStore evidence only when necessary.

Produce relationship classes such as:

```text
REQUIRES
REQUIRED_BY
LOADS_WITH
OVERLAP_CANDIDATE
CONFLICT_CANDIDATE
UNRESOLVED_RELATION
```

Exact enum names should reuse existing vocabulary where possible.

Important:

- a shared file/path is not automatically a conflict;
- a conflict candidate is not automatically incompatibility;
- PalGuard must not invent a winner;
- "no conflict" requires evidence strong enough for that exact claim.

Deep `repak` / `retoc` integration belongs here only if a real diagnostic gap requires it.

Exit candidate:

```text
DEPENDENCY_AND_CONFLICT_EVIDENCE_VISIBLE
```

---

## PM-6 — Load-order Diagnostics and Recommendation

Goal:

> Explain whether the current observed ordering violates known requirements and propose evidence-backed order candidates.

This is a **read-only recommendation Stage**.

### 14.6.1 Hard ordering constraints

A hard constraint may be produced only from sufficiently strong evidence, for example:

- explicit dependency/prerequisite;
- machine-readable "load before/load after" declaration;
- loader/framework contract;
- other reviewed deterministic ordering rule.

Example:

```text
PalSchema -> CoreLib -> BetterUI
```

Meaning:

```text
PalSchema must precede CoreLib
CoreLib must precede BetterUI
```

### 14.6.2 Soft recommendations

Weaker evidence may produce only a recommendation/candidate:

- potential asset overlap;
- known interaction;
- user-selected winner preference;
- incomplete relationship evidence.

Example:

```text
ModA / ModB
Potential overlap observed.

No automatic winner selected.
Order recommendation depends on which behavior the user wants to prioritize.
```

### 14.6.3 Dependency graph

PalGuard may model ordering as a graph and perform deterministic analysis such as:

- prerequisite ordering;
- topological ordering where possible;
- cycle detection;
- unresolved constraints;
- multiple valid order candidates.

Cycle example:

```text
A -> B
B -> C
C -> A
```

Result:

```text
ORDER_CONSTRAINT_CYCLE
AUTO_RECOMMENDATION_BLOCKED
```

### 14.6.4 UI outcome

Target user experience:

```text
Load Order Health

12 MODs checked

✓ 8 no known ordering issue
⚠ 3 recommendation candidates
✕ 1 unresolved dependency/order issue
```

A recommended sequence should explain **why** each constrained relationship exists.

### 14.6.5 Critical boundary

This Stage may:

```text
observe current order
diagnose
recommend
preview an alternative order
```

It may **not**:

```text
rewrite load order
edit PalModSettings.ini
edit ActiveModList
rename/move MOD files
enable/disable MODs
```

Actual load-order mutation belongs to the later transactional write roadmap.

Exit candidate:

```text
LOAD_ORDER_DIAGNOSTICS_AND_RECOMMENDATION_WORK
```

---

## PM-7 — Packaging and Distribution, When Useful

This is a product-delivery side track, not a mandatory blocker before deeper diagnostics.

Possible work:

- clean Electron-era dead code when it directly reduces maintenance cost;
- produce convenient Tauri builds;
- installer;
- signing if useful;
- update/distribution workflow;
- beginner-facing usage documentation.

Start when the goal becomes:

> "Use PalGuard conveniently without the development environment"  
> or  
> "Let another user install it."

Do not force this ahead of higher-value diagnostic work for the maintainer.

---

## PM-8 — Compatibility and Dedicated-server Expansion, On Demand

Add only from demonstrated demand:

- additional Windows builds;
- additional local filesystems;
- ARM64;
- additional Steam library layouts;
- Windows dedicated server;
- server Workshop observation;
- read-only `PalModSettings.ini` / `ActiveModList` diagnostics.

This is not the default next Stage merely because the project is OSS.

---

## PM-9 — Planning Without Mutation

This is the bridge from diagnostic tool to MOD manager.

Goal:

> Show exactly what PalGuard would change **without changing it**.

Possible capabilities:

- desired-state/profile model;
- install plan;
- enable/disable plan;
- update plan;
- uninstall plan;
- load-order change plan;
- target diff/preview;
- backup-target calculation;
- conflict/precondition checks.

Concept:

```text
Current observed state
-> desired state
-> proposed operations
-> affected targets
-> required backup set
-> expected post-state
```

Still forbidden:

```text
Apply
```

Exit candidate:

```text
SAFE_CHANGE_PLAN_PREVIEW_WORKS
```

---

## PM-10 — Transaction and Rollback Foundation

Before any real target mutation, PalGuard needs a separate write foundation.

Required concepts:

- PalGuard-managed ownership/provenance;
- strict target/root/path validation;
- durable operation journal;
- backup creation;
- backup verification;
- current-state revalidation immediately before apply;
- bounded apply;
- post-apply verification;
- rollback;
- interruption/crash recovery;
- last-known-good state where appropriate.

Write contract:

```text
Validate
-> Plan
-> Preview
-> User Approval
-> Backup
-> Apply
-> Verify
-> Commit or Rollback
```

A failed or uncertain operation must not silently leave an accepted partial state.

Before real Palworld writes, use synthetic/lab targets.

Exit candidate:

```text
TRANSACTION_FOUNDATION_PROVEN
```

---

## PM-11 — First Supported Write Operation

**PASS / CLOSED**

PM-11 proved the first bounded real write for one narrow operation and one supported artifact class.

```text
Result: FIRST_SUPPORTED_MANUAL_PAK_WRITE_PROVEN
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

The supported operation is manual PAK disable by rename. Ownership and runtime effect remain unverified. PM-13 below extends this bounded path to an exact two-target batch. PM-12 is the active lifecycle-expansion Stage; PM-12B is now closed on its supplied exact real proof.

Historical candidate examples and the original selection constraints remain below for future bounded write stages.

Candidate examples:

```text
Install one PalGuard-managed Manual PAK package
```

or:

```text
Disable one explicitly supported PalGuard-managed MOD class
```

The exact first operation should be chosen based on:

1. smallest destructive surface;
2. strongest ownership/provenance evidence;
3. simplest backup/rollback;
4. highest user value.

PM-11 did not implement:

```text
install
update
enable
disable
uninstall
load-order apply
cleanup
```

all at once.

Real target execution requires explicit Stage authorization and user approval.

Exit is operation-specific.

---

## PM-13 — Manual PAK Batch Enable/Disable

**PASS / CLOSED**

PM-13 proved the identity-bound transactional path for an exact two-target
Manual PAK batch. The real proof was a two-target `DISABLE` batch and did not
modify save or user data.

```text
Result: PM13_MANUAL_PAK_BATCH_ENABLE_DISABLE_PASS / CLOSED
Real Proof: PM13_REAL_BATCH_PROOF_COMMITTED
Operation: pm13-batch-18d2a7bf95883690-1
Direction: DISABLE
selectedCount: 2
backupVerifiedCount: 2
appliedCount: 2
final phase: committed
unfinished journals: 0
recovery blocker: NONE
```

Exact pair:

```text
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

The exercised recovery proof was:

```text
Failed operation: pm13-batch-18d26d25a6814614-1
Result: PM13_EXACT_FAILED_JOURNAL_RECOVERY_PASS
rolling-back -> rolled-back / historical closed
Recovery blocker: NONE
```

The partial-apply path was fail-closed and never treated as `COMMITTED`;
identity-bound recovery succeeded after the correction, and the final proof
had zero unfinished journals. `RESIDUAL_PROCESS_START_MICRORACE` remains a
known warning. In-game runtime effect and ownership remain `UNVERIFIED` and
are not PM-13 failures.

PM-13 implementation retains cross-volume backup support, held-handle source
authority, byte-count/size/digest verification, correct 24-byte
`FILE_ID_DESCRIPTOR` handling, `FileNameInfo` validation, held-handle relative
rollback rename, journal folding, `OpenFileById` recovery, wrong-parent
rejection, and fail-closed state transitions.

Real-environment writes were limited to the supplied exact pair proof. No
additional batch, recovery, cleanup, or mutation is authorized by this closure.

---

## PM-12 — Safe MOD Lifecycle Expansion

### PM-12A — Single Manual PAK Install

**PM12A_SINGLE_MANUAL_PAK_INSTALL_PASS / CLOSED**

PM-12A is the first closed operation unit inside the still-active PM-12 Stage.
It proves one explicitly selected regular `.pak` source into its derived
`Pal\Content\Paks\<name>.pak` destination. It is not a general installer and
does not infer ownership or compatibility.

```text
Result: PM12A_SINGLE_MANUAL_PAK_INSTALL_PASS / CLOSED
Real Proof: PM12A_REAL_SINGLE_MANUAL_PAK_INSTALL_PROVEN
Operation: pm12-install-18d2be77fae90914-0
Exact Source: D:\Modding\PalGuardProof\plaguemaskandhat_P.pak
Exact Destination: D:\Steam\steamapps\common\Palworld\Pal\Content\Paks\plaguemaskandhat_P.pak
Final transaction: backup VERIFIED; staging VERIFIED; publication NO-REPLACE PASS; post-verification PASS; journal COMMITTED
Unfinished recovery: 0
Current real environment state: INSTALLED / PRESENT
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

The proven claim is limited to the transaction provenance of this exact source
and exact destination. It does not prove MOD ownership, runtime effect, or
compatibility. The proof target remains installed/present; closure performed
no disable, delete, uninstall, cleanup, or rename.

PM-12A includes the integrated FIX1 recovery-discovery compatibility result:

```text
PM12A_FIX1_RECOVERY_DISCOVERY_COMPATIBILITY_PASS
Root cause: transaction::discover_real_recovery misclassified manual-pak-batch-v1 as a rename transaction and required a nonexistent plan.json
Known batch namespace -> batch contract classification
Valid committed / rolled-back / legacy closed -> non-blocking
Unfinished / corrupt / ambiguous state -> fail-closed blocking
```

PM-12 remains **ACTIVE**. FIX1 is not an independent Stage.

### PM-12B — Single Manual PAK Uninstall

**PM12B_SINGLE_MANUAL_PAK_UNINSTALL_PASS / CLOSED**

PM-12B closes the single manual PAK uninstall operation. Its authority is
limited to the exact destination recorded by a valid committed PM-12A
transaction created by PalGuard. Filename, path, hash, inventory
classification, or Manual PAK status alone are never sufficient.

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
PM-12: ACTIVE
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

The renderer supplies only an untrusted PM-12A install operation selector. The
Rust backend resolves the committed journal, derives the exact target, and
owns all identity and mutation decisions. Backup and uninstall journal
artifacts remain retained after commit. PM-12B does not prove general MOD
ownership, arbitrary uninstall authority, runtime MOD effect, compatibility,
residual cleanup, batch uninstall, update, or load-order apply. Closure real
Palworld access and writes: `NONE`.

```text
NEXT LIFECYCLE OPERATION NOT YET SELECTED
```

### PM-12C — Prerequisite Version Intelligence

**PM12C_PREREQUISITE_VERSION_INTELLIGENCE_PASS / CLOSED**

PM-12C is an independent read-only intelligence unit. Its initial catalog is
limited to `Okaetsu/PalSchema` and `Okaetsu/RE-UE4SS`; it is not a generic
repository manager, arbitrary URL checker, or dependency graph.

The Rust backend calls GitHub's fixed `/releases/latest` endpoint at most once
per normal scan/rescan or explicit manual check. It rejects redirects and
untrusted release metadata outside bounded repository, release, tag/name,
asset count/name/size, and HTTPS checks. Network failure, rate limit, malformed
JSON, and bound failure become `UNKNOWN`. `UE4SS-Palworld.zip` is recognized as
a runtime asset candidate for display only; `UE4SS-Palworld_zDev.zip` is not
treated as the normal runtime package, and PM-12C never downloads an asset.

Installed version is reported as `NOT_DETECTED`, `DETECTED_VERSION_UNKNOWN`, or
`VERSION_KNOWN`. Existing detector layout/path evidence is reused, but path or
filename alone never creates a version. PalSchema uses bounded semantic
comparison; UE4SS compares exact upstream release identity. Compatibility is
reported only when one unambiguous PalSchema release-text requirement names an
exact UE4SS commit and that requirement applies to the installed PalSchema
release. `CURRENT`, `UPDATE_AVAILABLE`, `VERSION_UNKNOWN`,
`LATEST_UNKNOWN`, `COMPATIBLE`, `COMPATIBILITY_MISMATCH`, and
`COMPATIBILITY_UNKNOWN` remain explicit.

Management source is kept separate as `PALGUARD_MANAGED`, `STEAM_WORKSHOP`, or
`EXTERNAL_OR_UNKNOWN`. Duplicate-loader/source evidence is diagnostic only;
Workshop/manual packages are never merged, overwritten, subscribed, disabled,
renamed, or repaired.

```text
Result: PM12C_PREREQUISITE_VERSION_INTELLIGENCE_PASS / CLOSED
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
Next: GO_COMMIT_PM12C_CLOSURE
```

### PM-12D — PalSchema Managed Version Transactions

```text
PM12D_PALSCHEMA_MANAGED_VERSION_TRANSACTION_PASS / CLOSED
PM12D_HUMAN_REVIEW_PASS
Latest PalSchema: 0.6.71
Older release selection: PASS
Current real management source: EXTERNAL_OR_UNKNOWN
Real update authority: BLOCKED
Real downgrade authority: BLOCKED
Real Environment Writes: NONE
```

PM-12D is PalSchema-only and closes the official release catalog, exact
release/asset binding, bounded acquisition and archive validation, managed
package manifest, synthetic upgrade, synthetic downgrade, and rollback proof.
`PALGUARD_MANAGED` is a version-transition candidate authority only.
`EXTERNAL_OR_UNKNOWN` and `STEAM_WORKSHOP` have **NO APPLY AUTHORITY**.
Release metadata, version equality, hash equality, and package-layout equality
remain evidence and do not infer ownership.

Real Palworld update/downgrade is **NOT PROVEN / NOT AUTHORIZED**. The current
real PalSchema source is `EXTERNAL_OR_UNKNOWN`; any future migration/adoption
requires a separate exact file set, backup, preview, and explicit approval
before a later real transition proof could be considered. PM-12D performed no
real-environment access, download, install, update, downgrade, migration, or
takeover, and creates no new Stage.

Deferred UX polish remains unassigned: Japanese / English toggle, localized
Evidence summaries, expandable technical details, and internal Stage labels
hidden from normal UI.

```text
PM-12D: PASS / CLOSED
Next: separate authorization/design required
```

### PM-12E — Existing PalSchema Safe Adoption

```text
PM12E_PALSCHEMA_SAFE_ADOPTION_PASS / CLOSED
PM12E_HUMAN_REVIEW_PASS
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

PM-12E implemented the Existing PalSchema Safe Adoption assessment and
completed the synthetic ownership handoff proof. Human Review PASS records that
the real installation remained `EXTERNAL_OR_UNKNOWN` and no exact official
release match existed; therefore adoption remained safely blocked. It does not
mean that adoption was possible, and no ownership or write authority was
granted. The assessment is read-only; target-side markers alone never grant
authority, trusted app-data provenance and fresh Windows identity validation
are required, and stale, mismatched, reparse, forged, unknown/unsafe runtime,
or genuine unknown namespace evidence remains fail-closed. Production adoption
write surface remains unpublished. FIX1/FIX2/FIX3 are integrated PM-12E fix
history, not independent Stages.

```text
PM-12E: CLOSED
Next: separate authorization/design required
```

### PM-12F — PalSchema / UE4SS Prerequisite Assessment

```text
PM12F_UE4SS_PREREQUISITE_ASSESSMENT_PASS / CLOSED
PM12F_HUMAN_REVIEW_PASS
PalSchema exact official release: UNKNOWN / NOT PROVEN
Installed UE4SS: VERSION_UNKNOWN
Required UE4SS: UNKNOWN
Prerequisite: UE4SS_PREREQUISITE_UNKNOWN
Adoption Readiness: PALSCHEMA_ADOPTION_BLOCKED
Real Adoption: NOT AUTHORIZED
Real Environment Writes: 0
```

Human Review confirmed the expected fail-closed result: the real environment
did not prove an exact official PalSchema release, and the installed UE4SS
identity was unknown. PM-12F is assessment-only and does not authorize
PalSchema adoption, an adoption plan, backup/apply, UE4SS update or
replacement, configuration changes, ownership, or UI polish. PM-12E identity,
provenance, runtime, namespace, and safe unknown/block semantics remain intact.

```text
PM-12F: CLOSED
Next: separate authorization/design required
```

### PM-12G — UE4SS Safe Management Assessment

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

### PM-12H — UE4SS Update Plan Preview Human Review Closure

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

### PM-12I — UE4SS Bounded Update Transaction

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

PM-12I is a documentation-only closure of the existing PM-12 bounded update
transaction. The four retained UNKNOWN states were assessed and closed by
PM-12J; they are not PM-12I failure results.

### PM-12J — UE4SS UNKNOWN Evidence Resolution Assessment

```text
PM12J_UE4SS_UNKNOWN_EVIDENCE_ASSESSMENT_PASS
PM12J_CLOSURE_SYNC_PASS
PM-12J: CLOSED

OFFICIAL_UE4SS_TARGET_UNKNOWN: HISTORICAL_TRANSIENT_INSTANCE / CURRENTLY_RESOLVED
OFFICIAL_RUNTIME_PACKAGE_UNKNOWN: TRANSIENT
TARGET_UE4SS_UNKNOWN_FROM_EXACT_PALSCHEMA_RELEASE: LEGITIMATE_UNKNOWN
INSTALLED_UE4SS_VERSION_UNKNOWN: LEGITIMATE_UNKNOWN

4 UNKNOWN classifications resolved
Needs Fix: NO (all four)
Code Fix Required: NO
Real UE4SS Apply: NOT AUTHORIZED
Real Environment Writes: 0
```

`OFFICIAL_UE4SS_TARGET_UNKNOWN` is not an obsolete diagnostic. The instance
observed in the past was transient and is currently resolved by the available
evidence; the diagnostic contract remains valid for future exact acquisition
failures. The other UNKNOWN states remain explicit fail-closed or legitimate
unknown classifications when their bounded evidence is absent.

The selected PalSchema `0.6.71` requires UE4SS `2281fa31`; the exact official
release, stable runtime package, bounded download, and digest/archive
validation are established by the production exact-target route.

This is a documentation-only PM-12 closure. No new Stage or next-stage name is
introduced, and no real UE4SS apply is authorized.

### Independent UX Stages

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

この2 StageはPM-12Hのrelease/package/security semanticsとは独立しているため、
PM-12Hを再openせず、1 Stage = 1問題の境界を維持する。

Deferred UX polish (no Stage assigned; implementation deferred):

- restore Japanese / English display switching;
- localize renderer-facing diagnostic and evidence explanations;
- preserve stable internal evidence/diagnostic codes;
- keep paths, hashes, and versions untranslated;
- replace long raw Evidence with concise localized summaries and expandable technical details;
- use `✓ observed`, `⚠ unknown`, and `✕ missing/problem` for structured evidence.

PM-12D — Transactional Prerequisite Version Management is now `PASS / CLOSED`
for the synthetic PalSchema proof recorded above. It does not authorize real
update/downgrade. The next write boundary is a separate safe migration/adoption
of an existing `EXTERNAL_OR_UNKNOWN` PalSchema, requiring an exact file set,
preview, backup, and explicit approval; migration is not ownership inference.

After the first write operation is proven, expand one operation/artifact class at a time toward:

- install/deploy;
- update;
- enable/disable;
- supported configuration management;
- profile activation;
- supported uninstall;
- explicit-owned residual cleanup;
- recovery;
- last-known-good restoration.

### 14.12.1 Load-order application

Actual load-order mutation belongs here or in a dedicated transactional Stage after PM-10.

It must use:

```text
Current state validation
-> Recommendation selected by user
-> Exact proposed order preview
-> User Approval
-> Backup
-> Apply
-> Verify resulting order
-> Commit or Rollback
```

PalGuard must never treat the PM-6 recommendation engine as direct mutation authority.

---

## 15. Current Next

```text
PalGuard 2.0.0 release: COMPLETE / CLOSED
Next: need-driven future development only; requires a separately approved Stage
```

No PM-1…PM-12 default sequence or specific future feature is currently active. The PM sequence documented in the historical implementation route above records prior planning and execution; it is not the current next action.

## 16. Current Release State

| Field | Current state |
| --- | --- |
| Product milestone | PalGuard 2.0.0 RELEASED / CLOSED |
| Version / desktop | 2.0.0 / Tauri 2 |
| Platform and scope | Windows x64; Steam client and supported Windows Dedicated Server; safe MOD diagnosis and supported management operations |
| Distribution | Proprietary freeware |
| Development source | Private (`NaN-De-NaN/PalGuard`) |
| Public distribution | `NaN-De-NaN/PalGuard-Releases`; v2.0.0 published, non-prerelease |
| Installer build / install / installed launch | PASS |
| Human UI Review | PASS |
| License finalization / third-party license audit | PASS |
| Current next | Separately approved, need-driven Stage |

Open-source licensing or publication is not the current product state. It may be reconsidered through a separate future decision; historical OSS-oriented design notes in the PM route describe their original context.

---

## 17. Risks and Stop Conditions

| Risk | Response |
| --- | --- |
| Verification expands without direct user value | Apply BFV deletion test and defer. |
| Future development becomes an unapproved broad rewrite | Require a need-driven, separately approved Stage. |
| Support expands beyond the published Windows x64 scope without a need | Defer until a separately approved Stage requires it. |
| Detector failure becomes empty successful scan | Treat as correctness bug; preserve explicit failure/incomplete state. |
| WebView starts making filesystem-security decisions | Move decision to Rust backend. |
| Paths/metadata become ownership or write authority | Keep as evidence only. |
| Unsupported or ambiguous security evidence appears | Fail closed. |
| Diagnostic text overclaims certainty | Downgrade to candidate/ambiguous/unknown and show evidence. |
| Workshop support expands into arbitrary Steam/drive traversal | Stop and redesign bounded read scope. |
| Conflict analysis invents a winner | Preserve candidate/choice semantics. |
| Load-order recommendation becomes automatic mutation | Stop; keep recommendation and apply as separate Stages. |
| Real scan mutates target | Stop immediately and treat as destructive-safety blocker. |
| A write operation lacks verified backup/rollback | Do not authorize real-environment execution. |
| Real writes lack operation-specific authority | Do not authorize the operation; preserve the required transaction sequence. |
| Save/user data becomes part of a MOD-management operation | Prohibit the operation. |

## 18. Immediate Next Action

The 2.0.0 release is complete. Future development is need-driven and requires a separately approved Stage. No specific feature is currently designated as the default next action.

---

## 19. Definition of Success

### Current release success

PalGuard 2.0.0 is publicly released as proprietary freeware with its development source private and supported operations bounded by explicit authority.

### Permanent write-safety contract

Any real-environment write must have operation-specific authority and follow:

```text
Validate
-> Plan
-> Preview
-> User Approval
-> Backup
-> Apply
-> Verify
-> Commit or Rollback
```

Unknown files must never be automatically deleted, moved, or renamed. Unsupported or ambiguous security evidence fails closed. No operation may modify Palworld save or user data.

### Permanent invariant

> **PalGuard never modifies Palworld save data.**
