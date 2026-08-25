# PalGuard OSS MVP Specification and Roadmap

- Repository: `NaN-De-NaN/PalGuard`
- Updated: 2026-08-25 (Asia/Tokyo)
- Document role: Current product specification, MVP boundary, implementation roadmap, and post-MVP direction
- Status: Current planning source of truth
- Desktop shell: Tauri 2
- Initial support target: maintainer's current Windows PC
- Default containment: read-only / no real Palworld target mutation

> This document defines what PalGuard is trying to become and the shortest safe path to the first useful MVP.
> It is not an automatic authorization for real-environment mutation, Git commit/push, release, or future write features.
> Live code, tests, Git state, `PALGUARD_CURRENT_STATE.md`, and an explicitly approved current Stage override stale planning text when facts conflict.

---

## 1. Executive Decision

PalGuard is an OSS tool, not a commercial product gate exercise.

Development now optimizes for a useful read-only MVP on the maintainer's current PC while preserving only the safety work needed to prevent destructive behavior.

Priority:

```text
Prevent destructive behavior
-> make one useful end-to-end read-only path work
-> scan the maintainer's real Palworld environment
-> show useful MOD inventory and diagnostics
-> use it in practice
-> fix ordinary bugs iteratively
-> broaden compatibility after MVP
```

The project must not return to a verification-first loop where audits, compatibility proofs, or support matrices become the product.

### 1.1 What remains strict

Before MVP use, PalGuard must prevent:

- writes to Palworld save/user data;
- unintended target writes;
- unintended delete/move/rename;
- following hostile or ambiguous filesystem indirections when authority depends on identity;
- treating unknown files as PalGuard-owned;
- silent repair of unsupported or inconsistent state;
- exposing target mutation capability through the desktop UI.

### 1.2 What does not block MVP

The following are ordinary bugs or later compatibility work unless they create destructive behavior on the current supported PC:

- a detector misses a MOD;
- a parser does not understand a format;
- the UI is incomplete or visually rough;
- the app fails on another user's PC;
- an unsupported Windows/filesystem combination is rejected;
- a nonessential diagnostic is inaccurate or absent;
- broad packaging/signing/update polish is missing.

---

## 2. Product Mission and Long-term Destination

PalGuard is a Windows-first, local-first Palworld MOD diagnostic and, later, safe MOD-management tool.

The long-term tool should help a user understand and eventually manage:

- Palworld Steam-client MOD environments;
- Windows dedicated-server MOD environments;
- official Workshop content;
- supported manual PAK/LogicMods content;
- supported UE4SS/Lua/native-loader content;
- prerequisites such as PalSchema where relevant;
- malformed, duplicate, residual, conflicting, ambiguous, unsupported, or outdated states.

The long-term project may later add:

- install/deploy;
- enable/disable;
- supported configuration changes;
- profiles;
- backup and rollback;
- supported uninstall and cleanup;
- recovery after interrupted operations.

Those capabilities are explicitly **post-MVP** and do not justify delaying the read-only MVP.

Permanent invariant:

> PalGuard never modifies Palworld save data.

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

## 4. Confirmed Foundation Before the MVP Track

The project already has useful safety and architecture assets. They are infrastructure to reuse, not reasons to continue native-evidence work indefinitely.

Confirmed foundation includes:

- Static Containment replacing unsafe legacy mutation paths;
- read-only domain/diagnostic contracts;
- separation of evidence from ownership/authority;
- Windows native no-follow/root identity primitives;
- Route B bounded native-helper work;
- B4 synthetic Main-owned root authority prototype;
- B5A trusted native Windows host tuple source;
- B5 read-only Windows synthetic root observation primitive;
- B5 FIX1 preserving explicit native failure classification through the Main-side boundary;
- strict rejection of destructive rights in the read-only native path;
- explicit UNKNOWN/UNSUPPORTED/MALFORMED-style states rather than silent success.

### 4.1 Current pivot

B5 is the stop point for native-foundation work by default.

New native/audit work must prove that it directly blocks the current MVP vertical slice or prevents destructive behavior. Otherwise it is deferred.

---

## 5. MVP Definition

The first PalGuard MVP is **PalGuard Read-only Diagnostic for the maintainer's current PC**.

MVP is complete when the maintainer can routinely do all of the following:

1. launch the Tauri desktop app;
2. explicitly select the Palworld Steam-client root;
3. have the backend validate the selected root read-only;
4. run a bounded scan of approved MOD-related locations;
5. see a useful MOD-related inventory;
6. see useful diagnostics for obvious missing, malformed, duplicate, unsupported, or ambiguous states;
7. understand scan failures instead of receiving an empty false-success result;
8. rescan without restarting the whole development environment;
9. confirm PalGuard did not write/delete/move/rename target files;
10. keep Palworld save/user data untouched.

### 5.1 MVP user questions

The MVP should answer, within the currently implemented detection depth:

- What MOD-related content did PalGuard observe?
- Where was it observed relative to the approved root?
- What technology does the evidence suggest?
- Is the observation recognized, malformed, unsupported, ambiguous, or unknown?
- Are obvious prerequisites missing?
- Are obvious duplicate loader/package candidates present?
- Did the scan complete, partially fail, or reject the environment?

It does **not** need to answer every possible semantic compatibility question before it is useful.

### 5.2 Report export

A report export is useful but is not allowed to hold the first usable UI hostage.

If scan + inventory + diagnostics work reliably on the current PC, the MVP may close with report export as the immediate first post-MVP enhancement.

---

## 6. Initial Supported Environment

The initial support target is intentionally narrow: the maintainer's current development environment.

Current native evidence baseline:

```text
Windows version family: 10.0 / build 26200
Product type: workstation
Native architecture: amd64
Volume policy: local fixed NTFS
Target: Palworld Steam client
```

This is not a promise of compatibility with all Windows 11 systems.

### 6.1 MVP support policy

For MVP:

- current maintainer PC: supported target;
- current Palworld Steam-client installation: primary real target;
- current local fixed NTFS layout: supported target;
- other machines/configurations: unverified unless later tested.

Unsupported/unverified environments may fail clearly. They do not require compatibility work before MVP completion.

### 6.2 Explicitly deferred environments

Unless required by the maintainer's current environment, defer:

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

## 7. MVP Functional Requirements

### FR-1 — Tauri desktop startup

- Tauri 2 is the canonical desktop shell.
- The WebView/frontend must not receive raw filesystem mutation authority.
- The frontend may request bounded operations and display results.
- A startup failure is an ordinary bug unless it compromises data safety.

### FR-2 — Explicit Steam-client root selection

- The user explicitly selects the Palworld Steam-client root.
- The backend decides whether the root is acceptable for the current-PC MVP.
- Raw path strings are input, not ownership or mutation authority.
- The validated root/capability must not be exported as a reusable arbitrary filesystem token to the WebView.

### FR-3 — Read-only root validation

Reuse B3/B4/B5 concepts where they materially protect the real target:

- root identity/containment;
- no-follow/reparse rejection where required;
- expected Palworld structure;
- current supported host/filesystem tuple;
- explicit failure if authority cannot be established safely.

Do not mechanically reproduce historical Stage machinery that adds no destructive-safety value to the Tauri command path.

### FR-4 — Bounded scan

The backend scans only approved relative locations needed for the current MVP.

The scan must be:

- read-only;
- bounded enough not to freeze the app indefinitely;
- cancellable if the implementation naturally supports it;
- explicit about incomplete/failure results;
- free of cleanup operations against the real Palworld target.

### FR-5 — Useful inventory

For each useful observed artifact/package, expose a bounded DTO containing only information currently needed by the UI, such as:

- observation ID;
- relative location or redacted display location;
- technology candidate;
- declared name/ID where safely parsed;
- support/validation state;
- relevant evidence summary;
- diagnostics.

Do not turn filename/path/metadata into ownership authority.

### FR-6 — Minimum diagnostics

The MVP should preserve useful distinctions such as:

- `UNKNOWN`;
- `UNSUPPORTED`;
- `MALFORMED`;
- `AMBIGUOUS`;
- missing prerequisite candidate;
- duplicate-loader/package candidate;
- target/root rejection;
- observation failure;
- incomplete scan.

Exact enum names may follow the existing domain vocabulary. The requirement is semantic separation, not a new schema for its own sake.

### FR-7 — Rescan and UI state

The UI should support at minimum:

- choose/select root;
- scan;
- rescan;
- loading state;
- empty state;
- failure state;
- inventory list;
- diagnostic/status details.

### FR-8 — No-write guarantee

During MVP real-target scanning, PalGuard must not:

- write target files;
- delete target files;
- move/rename target files;
- change MOD enable/disable state;
- change load order;
- change configuration;
- touch Palworld save/user data.

Application-local files/logs/cache may be written only to PalGuard-owned/user-selected locations and must not be confused with target ownership.

---

## 8. MVP Detection Scope

Detection should be evidence-based but shallow enough to ship.

### 8.1 Required for MVP where present on the maintainer's installation

- Steam-client root structural validation;
- Workshop layout/content candidates supported by existing official/detection knowledge;
- manual PAK candidates;
- LogicMods candidates;
- UE4SS loader/package presence candidates;
- Lua/native-loader layout candidates where cheaply observable;
- PalSchema prerequisite/layout candidates;
- obvious duplicate-loader candidate;
- obvious malformed/unsupported/unknown states.

### 8.2 Detection rule

Use this progression:

```text
Observed artifact
-> bounded evidence
-> technology candidate
-> support/validation state
-> diagnostic
```

Do not require deep parser proof when shallow evidence is already enough for the current user-visible diagnostic.

### 8.3 Explicitly not required for MVP

- repak deep PAK inspection;
- retoc deep IoStore inspection;
- exact UE4SS fork/build identification;
- exhaustive package dependency solving;
- automatic conflict winner;
- definitive "no conflict" claim;
- ownership proof from filenames/metadata;
- complete residual-cleanup classification;
- install-rule execution.

---

## 9. MVP Non-functional Requirements

These are intentionally narrower than commercial release requirements.

| Area | MVP rule |
| --- | --- |
| Destructive safety | No target mutation or save/user-data access. |
| Failures | No false successful empty scan when observation actually failed. |
| Performance | Usable on the maintainer's current PC; pathological general-case optimization is deferred. |
| Modularity | Detectors and backend operations should be replaceable independently. |
| Security boundary | WebView does not decide filesystem authority or receive arbitrary filesystem power. |
| Privacy | Avoid unnecessary exposure of absolute user paths in DTO/UI/report. |
| Reliability | Ordinary crashes/bugs may be fixed iteratively; destructive partial state is unacceptable. |
| Compatibility | Current PC first; broad Windows compatibility deferred. |
| Packaging | Development/runnable Tauri app is sufficient for MVP; installer/signing may follow. |

---

## 10. Architecture to the MVP

Canonical architecture is defined in:

`docs/architecture/PALGUARD_TAURI_MVP_ARCHITECTURE.md`

High-level flow:

```text
Tauri WebView / React + TypeScript
        |
        | bounded command request
        v
Tauri Rust backend safety boundary
        |
        +-> root validation / observation
        +-> existing native helper or Windows primitive when needed
        +-> detector modules
        +-> domain/diagnostic mapping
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
- diagnostic mapping;
- frontend presentation.

A module should be replaceable without rewriting the entire scan pipeline.

Do not add a generic Manager/Registry/Framework/Plugin system before a concrete MVP need exists.

### 10.2 Tauri authority rule

For the fastest safe MVP, prefer a bounded operation such as:

```text
scan_steam_client(selected_path)
```

where the Rust backend performs:

```text
validate input
-> establish backend-only observation authority
-> scan approved relative locations
-> map bounded result
-> return DTO
```

Do not export a long-lived arbitrary filesystem authority token to the WebView merely to preserve old Electron lifecycle shapes.

---

## 11. Finite MVP Roadmap

These are implementation chunks, not automatic reasons to create separate audit/review/fix Stages.

A separate audit/FIX Stage is justified only when it isolates a real destructive-safety boundary or a blocker that cannot be fixed safely inside the current implementation chunk.

### MVP-0 — Documentation and Direction Sync

**Status:** current roadmap/architecture refresh.

Outcome:

- Tauri is canonical desktop target;
- current-PC-first support is canonical;
- OSS MVP speed policy is canonical;
- destructive safety remains strict;
- B5 native evidence work stops being the default next activity.

Exit:

```text
MVP_DIRECTION_SYNCED
```

### MVP-1 — Tauri Read-only Vertical Slice

**Goal:** prove the whole desktop path with minimal data.

Deliver:

- Tauri 2 app shell;
- React/TypeScript frontend reuse where practical;
- one bounded Rust scan command;
- strict request validation;
- backend-only filesystem authority;
- invocation of existing native helper/primitives only where needed;
- synthetic/repository-local Palworld-like root scan;
- one bounded inventory result rendered in the UI.

Acceptance:

- app launches on current PC;
- command round-trip works;
- root validation/scanner code is not implemented in the WebView;
- failure is visible rather than false success;
- no real Palworld target mutation capability is introduced.

Non-scope:

- broad migration cleanup;
- production installer;
- signing;
- other-PC compatibility;
- deep MOD parsing;
- write features.

Exit:

```text
TAURI_VERTICAL_SLICE_WORKS_ON_CURRENT_PC
```

### MVP-2 — Real Palworld Read-only Scan

**Goal:** scan one explicitly authorized real Palworld Steam-client root on the maintainer's PC.

Deliver:

- explicit root selection;
- current-PC root validation;
- bounded scan of approved relative locations;
- sufficient pre/post evidence to confirm no target mutation by PalGuard;
- explicit error on unsupported/unsafe state;
- no automatic repair or cleanup.

Acceptance:

- one real root scan completes or fails explicitly;
- no target file write/delete/move/rename is observed;
- save/user-data remains untouched;
- scanner returns real observed inventory data rather than fixture-only data.

Exit:

```text
REAL_READ_ONLY_SCAN_WORKS
```

### MVP-3 — Minimum Useful MOD Inventory

**Goal:** make the real scan useful rather than exhaustive.

Implement small independent detectors based on what actually exists on the maintainer's installation.

Priority examples:

1. Workshop candidates;
2. manual PAK / LogicMods;
3. UE4SS presence/layout;
4. PalSchema prerequisite/layout;
5. obvious malformed/duplicate/prerequisite diagnostics.

Acceptance:

- at least the currently relevant MOD classes appear separately in the UI/DTO;
- UNKNOWN/UNSUPPORTED remains explicit;
- detector failure does not erase unrelated successful observations;
- no detector has mutation authority.

Exit:

```text
USEFUL_MOD_INVENTORY_VISIBLE
```

### MVP-4 — Usable Diagnostic UI and MVP Close

**Goal:** make PalGuard convenient enough for routine personal use.

Deliver only what actual use needs:

- target/root selection flow;
- scan/rescan;
- inventory list;
- technology/status display;
- diagnostic details;
- useful evidence/details view where needed;
- clear empty/loading/failure states;
- basic layout usable on the maintainer's desktop.

Optional if cheap:

- report export;
- simple filter/search;
- copy diagnostic summary.

MVP acceptance:

1. Tauri app launches on the maintainer's current PC.
2. Real Steam-client root can be selected explicitly.
3. A bounded read-only scan runs.
4. Useful MOD inventory is visible.
5. Useful diagnostics are visible.
6. Unsupported/unknown/failure states are not hidden as empty success.
7. Rescan works.
8. No target write/delete/move/rename occurs.
9. Save/user data is untouched.
10. No user-facing mutation command exists.

Exit:

```text
PALGUARD_READ_ONLY_MVP_COMPLETE
```

---

## 12. Verification and BFV Stop Rule

Before adding an audit, proof, test matrix, compatibility lane, abstraction, helper, or extra Stage, ask:

> If this work is deleted, can the current MVP result still be implemented on the supported PC without risking destructive behavior?

If yes, defer it.

Examples:

```text
Need to prove all Windows 11 builds?
No -> defer.

Need to reject reparse traversal before touching an approved real root?
Yes -> keep.

Need deep PAK parsing merely to show a PAK candidate in inventory?
No -> defer.

Need a test that prevents native error from becoming false-success E1 evidence?
Yes -> keep.
```

Validation is a tool for shipping a safe useful program. It is not the product.

---

## 13. MVP Explicit Non-scope

The initial MVP does not require:

- install/deploy;
- MOD enable/disable;
- delete/move/rename/quarantine;
- residual cleanup;
- load-order changes;
- configuration writes;
- `InstallRule` execution;
- profiles/profile activation;
- target backup/rollback;
- dependency auto-install;
- automatic conflict winners;
- dedicated-server management;
- broad Windows support;
- packaged/signed general-user release;
- updater infrastructure;
- telemetry/crash reporting;
- complete accessibility/localization polish;
- deep parser integration unless a concrete current-PC diagnostic requires it.

---

## 14. Post-MVP Roadmap

Post-MVP priorities are driven by actual use, not completeness anxiety.

### A — Fix real bugs and improve diagnostics

- fix crashes and scan failures encountered in normal use;
- improve misleading/missing diagnostics;
- add detectors for real MOD types encountered by the maintainer;
- improve performance where actual scans are slow.

### B — Packaging and broader usability

- clean Electron-era dead code when safe;
- produce convenient Tauri builds;
- installer/signing if useful for distribution;
- improve localization/accessibility/UI polish;
- document supported/unsupported environments.

### C — Compatibility expansion

Add only from demonstrated demand:

- additional Windows builds;
- other local filesystems;
- ARM64;
- additional target layouts;
- Windows dedicated server.

### D — Deeper read-only analysis

Only when a real diagnostic needs it:

- repak or equivalent PAK analysis;
- retoc or equivalent IoStore analysis;
- richer dependency/correlation logic;
- more sophisticated conflict candidates.

### E — Planning without mutation

Before real writes, PalGuard may add:

- desired-state/profile model;
- write-plan generation;
- preview/diff;
- backup-target calculation;
- no apply operation yet.

### F — Transaction foundation

Future real writes require a separate transactional foundation:

- PalGuard-managed ownership/provenance;
- durable operation journal;
- backup verification;
- rollback;
- interruption recovery;
- current-state revalidation.

### G — First supported write operation

Choose one narrow operation and one supported artifact class.

Every real target mutation must follow:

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

Do not implement install/disable/update/uninstall all at once.

---

## 15. Risks and Stop Conditions

| Risk | Response |
| --- | --- |
| Verification expands without direct MVP value | Apply BFV deletion test and defer. |
| Tauri migration turns into total rewrite | Reuse stable domain/detection/native work where useful; migrate only active path. |
| Current-PC focus accidentally becomes broad compatibility work | Reject/defer unneeded environments. |
| Detector failure becomes empty successful scan | Treat as correctness bug; preserve explicit failure/incomplete state. |
| WebView starts making filesystem-security decisions | Move decision to Rust backend. |
| Paths/metadata become ownership or write authority | Keep as evidence only. |
| MVP starts accumulating write features | Remove them from MVP. |
| Real scan mutates target | Stop immediately and treat as destructive-safety blocker. |
| Old Electron architecture reappears as mandatory | Current Tauri architecture supersedes it for new desktop implementation. |
| Historical audit requirements become automatic next Stages | Historical evidence is reference, not authorization or roadmap. |

---

## 16. Milestone Table

| Milestone | User-visible value | Status |
| --- | --- | --- |
| Static Containment | Unsafe legacy mutation is blocked | Complete |
| Read-only/domain foundation | Evidence/diagnostic contracts exist | Complete |
| Windows observation foundation | Safe synthetic root observation exists | Complete through B5/FIX1 |
| Tauri vertical slice | New desktop architecture actually runs | Next |
| Real read-only scan | Real Palworld root can be observed | Not started |
| Minimum useful inventory | Real MOD-related artifacts are listed | Not started |
| Usable diagnostic UI | Routine personal use is possible | Not started |
| **Read-only OSS MVP** | First genuinely useful PalGuard | Not reached |
| Broader compatibility | Other environments supported | Post-MVP |
| Safe write foundation | Transaction/rollback exists | Post-MVP |
| Safe MOD management | Supported lifecycle operations | Long-term |

---

## 17. Immediate Next Action

The default next implementation Stage is:

```text
MVP-1 — TAURI READ-ONLY VERTICAL SLICE
```

It should not begin by creating another broad audit or support-matrix Stage.

The purpose is to turn the completed safety foundation into visible user value as quickly as possible.

---

## 18. Definition of Success

### MVP success

PalGuard is useful on the maintainer's current PC before it can manage anything:

> Launch Tauri -> select real Palworld root -> scan read-only -> see useful MOD inventory and diagnostics -> target remains unchanged.

### Long-term success

PalGuard grows from a read-only diagnostic OSS tool into a safe MOD manager without losing the boundary that destructive actions require explicit ownership, planning, approval, backup, verification, and rollback.

### Permanent invariant

PalGuard never modifies Palworld save data.
