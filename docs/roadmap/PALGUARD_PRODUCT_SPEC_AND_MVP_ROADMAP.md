# PalGuard Product Specification and MVP Roadmap

- Repository: `NaN-De-NaN/PalGuard`
- Document role: Product target, MVP definition, architecture direction, and finite roadmap
- Status: Draft for repository review
- Prepared: 2026-08-02 (Asia/Tokyo)
- Default containment: Static Containment / read-only
- Proposed repository path: `docs/roadmap/PALGUARD_PRODUCT_SPEC_AND_MVP_ROADMAP.md`

> This document defines the product destination and the path to the first usable release.
> It does not authorize implementation, native execution, real-environment access, packaging,
> signing, or mutation. Each implementation Stage still requires explicit authorization.
>
> `PALGUARD_CURRENT_STATE.md` remains the dynamic source of truth for the active Stage and Gate.
> Live repository code, tests, Git state, and the latest approved Stage documents override this
> planning document when facts conflict.

---

## 1. Executive Decision

PalGuard will be developed in two clearly separated product horizons.

1. **MVP: PalGuard Read-only Diagnostic**
   - Safely observe a user-approved Palworld environment.
   - Detect, classify, and diagnose MOD-related packages and artifacts.
   - Show evidence, uncertainty, unsupported states, and conflict candidates.
   - Never modify the Palworld environment.

2. **Long-term product: PalGuard Safe MOD Manager**
   - Add installation, deployment, enable/disable, configuration, profiles,
     backups, rollback, recovery, and supported lifecycle management.
   - All mutation must use a separately authorized transactional system.

The MVP is complete when a normal user can launch the Windows application,
select an explicitly supported Palworld Steam-client root, run a bounded read-only
scan, understand the observed MOD state, and export a diagnostic report without
PalGuard writing to the target environment.

The current Stage 2-CNE work is not the MVP itself. It is evidence work required
to establish a trustworthy Windows observation boundary before a real scanner is
allowed to exist.

---

## 2. Source and Freshness Boundary

### 2.1 Source priority

Use the following order when facts conflict:

1. Live repository code, tests, Git state, and execution evidence
2. Repository-maintained `PALGUARD_CURRENT_STATE.md`
3. Latest approved Stage, audit, review, or contract document
4. Root `AGENTS.md`
5. Stable project knowledge documents
6. This roadmap
7. Conversation history and inference

### 2.2 Current-state freshness note

The repository-maintained current state could not be read live while preparing
this draft. The current-progress section therefore combines:

- confirmed repository snapshots through Stage 2-CNE planning and contract work;
- subsequent user-provided Stage completion reports and handoff results through
  2026-08-02.

Before this document is committed, the live branch, `HEAD`, working tree,
`PALGUARD_CURRENT_STATE.md`, latest audit documents, and tests must be checked.
Any mismatch must be corrected in favor of the live repository.

---

## 3. Product Mission

PalGuard is a Windows-first, safety-first MOD management application for
Palworld.

It is evolving from a legacy PAK filename-switching utility into an application
that can safely:

1. observe the real environment;
2. classify and diagnose what exists;
3. explain evidence and uncertainty;
4. preview safe actions;
5. eventually manage supported MOD lifecycles through backup, verification,
   and rollback.

Long-term usefulness never overrides the active containment boundary or the
explicitly approved Stage.

---

## 4. Confirmed Progress to Date

### 4.1 Foundation completed or established

| Area | Result |
| --- | --- |
| Legacy safety audit | Unsafe mutation, IPC, raw-path, ownership, parser, and rollback gaps were identified. |
| Emergency containment | Dangerous legacy behavior was replaced by a static read-only containment screen and regression boundary. |
| Official specification review | Palworld 1.0 MOD-related official claims were reviewed; unresolved claims remain explicit unknowns. |
| Read-only domain architecture | Target, provenance, technology, identity, evidence, ownership, authority, support, validation, availability, lifecycle, race state, and diagnostics were separated. |
| Shared contracts | Pure Electron-independent read-only contracts, validators, mappings, diagnostics, and synthetic tests were implemented. |
| Electron boundary | Main, Preload, Renderer, Shared Contract, Domain/Application, and Worker responsibilities were defined. |
| Windows path-safety decision | Node-only validation was judged insufficient for the required Windows filesystem safety boundary. |
| Native evidence program | A bounded evidence-closure plan and synthetic Windows filesystem laboratory program were created. |

### 4.2 Native synthetic evidence progress

Subsequent Stage 2-CNE work has materially advanced the Windows observation
prototype and laboratory evidence. Reported progress includes:

- trusted-root and local-volume handling work;
- reparse-point and volume classification work;
- handle-bound child enumeration and reopen validation;
- parent/child handle lifetime ordering correction;
- successful `184 / 184` child reopen observation in the retained run;
- observer completion with exit code `0` in the successful enumeration run;
- versioned evidence schemas and controller-side evidence validation;
- fixed execution/evidence roots, one-shot authorization concepts, sentinels,
  cleanup, leftover detection, and retained-run finalization controls;
- no Palworld environment access and no user-data mutation during the synthetic
  laboratory work.

These results are important infrastructure evidence, but they do not yet form a
product scanner or authorize a native route for production use.

### 4.3 Latest known active blocker

The latest user-provided handoff identifies:

```text
Stage: Stage 2-CNE-U — ROUTE B ARCHITECTURE DECISION
Status: CLOSED_WITH_DEFER
Native route: ROUTE_B_SEPARATE_PROCESS_READ_ONLY_NATIVE_HELPER
Probe consumed: NO
Sentinel created: NO
Result written: NO
Evidence modified: NO
Runtime/source/test changes: NO
```

The reported pre-execution blockers were:

- the fixed authorization root was missing;
- the fixed result root was missing;
- the production entry still behaved as the earlier Stage P path and returned
  authorization failure;
- the one-shot probe remained unconsumed.

Therefore the project remains safely stopped before production execution. Stage-T
is formally deferred and its unused authorization is retired by architecture
decision; the next implementation work is separately scoped as the Route B
helper contract and offline prototype.

Subsequent to this handoff, Stage 2-NR-B1 (read-only native helper contract and
offline prototype) completed with result `PASS`. It implements and validates,
offline only, a separate-process read-only native helper for the Route B
design: a fixed-fixture synthetic bootstrap, fail-closed reparse handling,
handle-bound parent-relative child reopen, and a strict versioned
request/response contract. No Palworld, Steam, or `C:\PalGuard-Lab` path was
accessed, and no Electron/Preload/Renderer integration occurred. Production
helper location, integrity, launch/root authority, packaging, signing, and
Electron Main integration remain unverified and unauthorized; a separately
approved Route B production-boundary/integration authority Stage is required
before any production use.

### 4.4 What is not complete

The following product capabilities remain unimplemented or unauthorized:

- real Palworld filesystem scanner;
- Steam library or installation discovery;
- real `Info.json`, Workshop, PAK, IoStore, UE4SS, Lua, LogicMods, or PalSchema
  adapters;
- Main-to-Preload-to-Renderer read-only IPC surface;
- product scan UI and diagnostic report UI;
- real-environment read-only validation;
- supported production native route and support matrix;
- packaged and signed production observation runtime;
- installation, deployment, enable/disable, configuration, load-order,
  profile, backup, rollback, recovery, or uninstall behavior.

---

## 5. Final Product Specification

### 5.1 Product destination

The final PalGuard product is a Japanese-first, English-capable Windows desktop
application that safely observes and manages supported Palworld MOD environments
for:

- Palworld Steam clients;
- Windows dedicated servers;
- official Workshop packages;
- supported manual MOD formats;
- supported external-loader formats and prerequisites.

### 5.2 Long-term functional capabilities

#### Environment and target management

- Keep Steam-client and Windows dedicated-server targets separate.
- Support multiple explicitly registered environments.
- Show target health, process state, game version, supported tuple, and last scan.
- Never infer a target from an arbitrary path alone.

#### MOD inventory and diagnosis

- Detect supported Workshop, manual PAK, UE4SS, Lua, LogicMods, PalSchema, and
  related package/artifact structures.
- Observe `Info.json`, `PackageName`, `InstallRule`, dependencies, manifests,
  and configuration only within their verified scope.
- Diagnose malformed, unsupported, outdated, residual, ambiguous,
  contradictory, missing-prerequisite, unstable, and target-mismatched states.
- Present asset, destination, and load-order conflict candidates without
  claiming an unverified winner.

#### Safe lifecycle management

- Install or deploy supported packages.
- Enable or disable supported packages.
- Update supported configurations, including only those fields and files with
  an approved contract.
- Uninstall only PalGuard-managed or explicitly authorized content.
- Treat disable, uninstall, residual cleanup, and external-manager ownership as
  separate operations.

#### Profiles, backup, and recovery

- Create target-specific MOD profiles.
- Preview profile differences before activation.
- Create verified backups before every mutation.
- Maintain operation journals and last-known-good state.
- Verify the resulting state or perform rollback.
- Recover from interruption, crash, partial failure, or stale state.

### 5.3 Long-term write transaction contract

Every future write operation must follow:

```text
Scan
  -> Validate
  -> Plan
  -> Preview
  -> User Approval
  -> Backup
  -> Apply
  -> Verify
  -> Commit or Rollback
```

No operation may skip approval, backup, verification, or rollback because the
read-only result appears obvious.

---

## 6. MVP Specification — PalGuard Read-only Diagnostic

### 6.1 MVP objective

Deliver the first genuinely useful and safe product release without introducing
mutation authority.

A user must be able to answer:

- What MOD-related content was observed?
- Which target and source does the evidence support?
- Which formats are supported, unsupported, malformed, or unknown?
- Which prerequisites or dependencies appear missing?
- Which files or packages are residual or ambiguous candidates?
- Which potential conflicts require human attention?
- Why did PalGuard reach each conclusion?

### 6.2 Initial supported scope

The MVP should deliberately begin with a narrow support matrix:

- OS: explicitly approved Windows 11 x64 tuple;
- filesystem: fixed local NTFS volume only;
- application: packaged PalGuard desktop application;
- target: Palworld Steam client first;
- root: explicit user-selected and Main-validated Palworld root;
- mode: read-only observation and report export;
- unsupported environments: fail closed and display `UNVERIFIED` or
  `UNSUPPORTED`.

Network drives, removable drives, ReFS, FAT/exFAT, unknown reparse tags,
unsupported Windows versions, and unapproved target layouts do not need to be
supported by the first MVP. They must be rejected or reported, not guessed.

### 6.3 MVP functional requirements

#### FR-1 Application startup

- Launch as a hardened Electron application.
- Preserve `contextIsolation`, sandboxing, disabled Node integration, denied
  navigation, denied new windows, and denied permissions by default.
- Display application version and supported environment tuple.

#### FR-2 Explicit target registration

- Require the user to select `steam-client` explicitly.
- Require explicit root selection through a bounded Main-owned operation.
- Validate root type, normalized containment, filesystem, volume, reparse
  state, and expected target markers.
- Do not persist an arbitrary path as authority.

#### FR-3 Read-only scan

- Create a bounded, cancellable scan request.
- Observe only approved roots and approved relative locations.
- Apply file-count, size, depth, duration, parser, and diagnostic limits.
- Perform large scans, hashing, or package parsing outside the Renderer and
  outside oversized IPC handlers.

#### FR-4 Inventory

For every observed package or artifact, expose bounded information including:

- observation ID;
- target;
- provenance candidates;
- MOD technology candidates;
- composite identity components;
- declared names and IDs where observed;
- support state;
- validation state;
- availability/lifecycle/race state where available;
- ownership and management-authority evidence;
- evidence references;
- diagnostics.

#### FR-5 Diagnostics

The MVP must preserve and display:

- `UNKNOWN`;
- `UNSUPPORTED`;
- `MALFORMED`;
- `AMBIGUOUS`;
- `CONTRADICTORY_EVIDENCE`;
- `NOT_OBSERVED`;
- `NOT_APPLICABLE`;
- process/update instability;
- target mismatch;
- path or filesystem rejection;
- bounded parser or observation failure.

Unsupported or failed observations must never become an empty successful scan.

#### FR-6 Conflict candidates

- Show evidence-backed candidate collisions or overlapping destinations/assets.
- Never present an automatic winner or definitive conflict-free result unless a
  future reviewed semantic contract proves it.

#### FR-7 Report export

- Export a bounded diagnostic report containing DTO-safe observations,
  diagnostics, evidence references, application version, support tuple, scan
  timestamp, and redacted root identity.
- Do not export raw file contents, secrets, unrestricted absolute paths, or
  mutation tokens.

#### FR-8 No-write guarantee

- The scanner, UI, report export, and native observation layer must not write to
  the selected Palworld target.
- Any application-local cache or report output must use a separate approved
  PalGuard-owned location and must never be mistaken for target ownership.

### 6.4 MVP non-functional requirements

| Requirement | MVP rule |
| --- | --- |
| Safety | No save-data access or target mutation. Unknowns fail closed. |
| Performance | Scans are cancellable and bounded; Renderer remains responsive. |
| Reliability | Partial scans are explicitly marked incomplete; no silent fallback. |
| Security | Every IPC request and native result is runtime-validated. |
| Privacy | Reports redact or pseudonymize user-specific absolute paths by default. |
| Accessibility | Core results are understandable without reading raw logs. |
| Language | Japanese first; English-capable message keys and UI structure. |
| Reproducibility | Same stable fixture and tuple produce equivalent classified output. |
| Supportability | Version, tuple, evidence, and diagnostics are exportable for support. |

### 6.5 MVP explicit non-scope

The MVP does not include:

- installation or deployment;
- enable or disable;
- rename, move, delete, quarantine, or residual cleanup;
- configuration or load-order changes;
- `InstallRule` execution;
- `PalModSettings.ini` or `ActiveModList` updates;
- profiles or profile activation;
- backups or rollback of the target environment;
- automatic dependency installation;
- automatic conflict winners;
- Windows dedicated-server management;
- unsupported filesystem or Windows tuple support.

### 6.6 MVP acceptance criteria

The MVP is complete only when all of the following are true:

1. A supported packaged Windows build launches with the hardened Electron
   boundary intact.
2. A supported Steam-client root can be explicitly selected and validated.
3. A real approved environment can be scanned read-only without modifying it.
4. Supported fixtures and approved real observations produce bounded inventory,
   evidence, and diagnostics.
5. Unsupported, malformed, ambiguous, contradictory, and unknown inputs remain
   visibly distinct.
6. Renderer receives only versioned, serializable, bounded DTOs.
7. Cancellation, timeout, process/update instability, and partial failure are
   handled without false success.
8. A diagnostic report can be exported to a PalGuard-owned location.
9. Pre/post target snapshots confirm no target writes.
10. All targeted contract, containment, IPC, native-boundary, integration,
    typecheck, and packaging tests pass for the supported tuple.
11. The support matrix clearly lists supported, unsupported, and unverified
    environments.
12. No MVP claim depends on future write capability.

---

## 7. Architecture to the MVP

### 7.1 Layer responsibilities

| Layer | Responsibilities | Prohibited responsibilities |
| --- | --- | --- |
| Renderer | UI, user input, localization, grouping, filtering, presentation | Filesystem access, reclassification, ownership or safety decisions |
| Preload | Small typed operation-specific bridge | Full `ipcRenderer`, arbitrary channels, raw Electron API, arbitrary paths |
| Main Process | IPC sender validation, request validation, root approval, filesystem/process boundary, orchestration, final security decisions | Large parser logic or unbounded synchronous scan work inside handlers |
| Application | Use cases, scan orchestration, cancellation, limits, report creation | Electron/React UI details, direct mutation |
| Domain | Identity, evidence, state axes, classification, diagnostics | Electron, React, filesystem, network, raw bytes |
| Shared Contract | Versioned requests, responses, DTOs, diagnostics, error codes | `Buffer`, functions, class instances, arbitrary capability tokens |
| Worker / Utility Process | Large scans, hashing, PAK/IoStore parsing, bounded CPU/I/O work | Final authority decisions or direct Renderer trust |
| Native observation boundary | Handle-bound Windows observation and identity evidence | Mutation, target management, silent fallback to weaker path checks |

### 7.2 Read-only data flow

```text
User chooses explicit target and root
  -> Renderer sends bounded selection request
  -> Preload exposes operation-specific API
  -> Main validates sender and request
  -> Main establishes approved observation context
  -> Native/Node observation adapters collect bounded evidence
  -> Application maps observations into Domain classification
  -> Domain emits diagnostics and immutable snapshots
  -> Shared mapper creates versioned bounded DTO
  -> Renderer displays results
  -> Optional report is written only to a PalGuard-owned location
```

### 7.3 Trust rules

- Paths are untrusted input, not authority.
- Directory enumeration names are candidates, not authority.
- Children are reopened relative to an approved parent handle where required.
- File identity, volume, reparse state, filesystem, and target context remain
  explicit evidence.
- `Info.json`, manifests, package names, Workshop IDs, and path location are
  observations, not ownership or deletion authority.
- Native helper/addon output enters as `unknown` and is schema-validated.
- No weaker Node-only fallback may silently replace a required native proof.

### 7.4 MVP adapter strategy

Do not create a generic all-purpose scanner framework first. Add adapters only
when required by the current phase.

Proposed minimum sequence:

1. approved-root observation adapter;
2. bounded directory/artifact inventory adapter;
3. `Info.json` bounded parser;
4. Workshop package-layout observer for the approved Steam-client tuple;
5. manual PAK / supported external-loader observation adapters;
6. conflict-candidate and dependency-diagnostic mappers;
7. report exporter.

Each adapter must preserve unsupported and unknown states rather than returning
empty success.

---

## 8. Finite Roadmap

The following phases are planning groups, not automatic implementation
authorization. Each approved Stage should still solve one problem and stop at
its stated exit criteria.

### Phase 0 — Close or defer the current native evidence Gate

**Current position:** Stage 2-CNE-U, closed with defer; Route B selected.

**Objective:** Reach a reviewed decision about the bounded Windows observation
primitive without consuming authorization through accidental or unrelated work.

**Required outcomes:**

- verify live branch, `HEAD`, working tree, Stage authorization, and latest
  audit documents;
- resolve why fixed authorization/result roots are missing;
- resolve production-entry mismatch with the expected Stage T contract;
- preserve the unconsumed probe until the exact authorized execution Gate;
- either produce the required retained evidence or formally record a no-go /
  defer decision;
- update `PALGUARD_CURRENT_STATE.md`.

**Exit Gate:**

```text
GO_NATIVE_ROUTE_DECISION
or
DEFER_NATIVE_WITH_EXPLICIT_MVP_IMPACT
or
NO_GO_NATIVE_ROUTE_UNSAFE
```

### Phase 1 — Native route and support-matrix decision

**Objective:** Select or reject a production observation route for a narrow
supported tuple.

**Deliverables:**

- Route A / Route B / defer decision;
- approved Windows, Electron, architecture, ABI, filesystem, and package tuple;
- crash and isolation decision;
- package loading/launch boundary;
- artifact identity and integrity policy;
- supported / unsupported / unverified matrix;
- exact constraints for the real read-only scanner.

**Exit Gate:** approved bounded route or explicit architecture replanning.

### Phase 2 — Read-only scanner core

**Objective:** Implement the smallest Electron-independent scan use case.

**Deliverables:**

- `DetectionRequest` and scan application port implementation;
- cancellation and resource limits;
- approved-root observation context;
- bounded inventory observations;
- Domain classification and diagnostic mapping;
- synthetic fixtures and contract tests;
- no IPC or product UI yet unless strictly needed for the Stage.

**Exit Gate:** deterministic fixture-based read-only scan results with no
filesystem mutation capability.

### Phase 3 — Steam-client observation adapters

**Objective:** Support the minimum package/artifact formats required for the MVP.

**Deliverables:**

- approved Steam-client root validation;
- Workshop package-layout observation for the approved tuple;
- bounded `Info.json` parsing;
- initial manual PAK and supported loader observation;
- package/artifact correlation without ownership inference;
- dependency, residual, unsupported, and conflict-candidate diagnostics.

**Exit Gate:** supported synthetic environment produces complete bounded
inventory and explicit diagnostics.

### Phase 4 — Bounded Electron integration and UI

**Objective:** Expose the read-only scanner to the user without weakening the
Electron boundary.

**Deliverables:**

- versioned IPC schemas;
- sender validation and operation-specific Main handlers;
- minimal Preload API;
- scan start, progress, cancellation, and result DTOs;
- Japanese-first target selection, scan, inventory, diagnostic, evidence, and
  report UI;
- containment tests proving no mutation or arbitrary path capability was added.

**Exit Gate:** full synthetic end-to-end scan through the packaged-style UI
boundary.

### Phase 5 — Approved real-environment read-only validation

**Objective:** Prove the MVP against explicitly approved real Steam-client
environments without writes.

**Deliverables:**

- pre/post filesystem observation proving no target writes;
- representative supported and unsupported environments;
- process/update race handling;
- performance and cancellation evidence;
- privacy/redaction review;
- support matrix update;
- known limitations and recovery instructions.

**Exit Gate:** real-environment read-only validation accepted.

### Phase 6 — Package and release the Read-only Diagnostic MVP

**Objective:** Ship the first usable PalGuard product.

**Deliverables:**

- reproducible approved package path;
- integrity/signing policy required by the selected native route;
- installation and update behavior that cannot weaken the native boundary;
- versioned support bundle/report;
- beginner-facing usage and limitation guide;
- release checklist and rollback of the PalGuard application itself.

**Exit Gate:** all MVP acceptance criteria in Section 6.6 pass.

---

## 9. Post-MVP Roadmap

### Post-MVP A — Windows dedicated-server read-only support

- separate server target and root contract;
- official server Workshop layout observation;
- `PalModSettings.ini` and `ActiveModList` read-only observation;
- server-specific restart and process-state diagnostics;
- no writes.

### Post-MVP B — Profiles and planning without application

- target-specific profile model;
- desired-state comparison;
- write-plan generation and preview only;
- backup-target calculation only;
- no plan execution.

### Post-MVP C — Transaction and rollback foundation

- PalGuard-managed ownership registry for future operations;
- durable operation journal;
- backup format and verification;
- rollback and crash/interruption recovery;
- current-state revalidation;
- synthetic write laboratory only before any real target write.

### Post-MVP D — First supported write operation

Choose one narrowly bounded operation, such as a supported PalGuard-managed
package deployment, rather than implementing all lifecycle actions together.

It must pass:

```text
Validate -> Plan -> Preview -> Approval -> Backup -> Apply -> Verify -> Commit/Rollback
```

A failure or uncertainty must leave the previous verified state intact.

### Post-MVP E — Full safe MOD management

Expand one operation and one supported package class at a time toward:

- install/deploy;
- update;
- enable/disable;
- approved configuration management;
- profile activation;
- supported uninstall;
- residual cleanup with explicit ownership;
- recovery and last-known-good restoration.

---

## 10. Milestone Table

| Milestone | User-visible result | Mutation authority | Status |
| --- | --- | --- | --- |
| Safety containment | Unsafe legacy operations unavailable | None | Completed |
| Read-only contract foundation | Domain and diagnostic vocabulary exists | None | Completed |
| Native evidence closure | Windows observation route can be judged | None | Route B selected; NR-B1 offline prototype passed; production integration authority Stage still required |
| Scanner core | Synthetic environment can be classified | None | Not started |
| Steam-client adapters | Supported MOD inventory can be created | None | Not started |
| Electron UI integration | User can run a synthetic end-to-end scan | None | Not started |
| Real read-only validation | User-approved real environment can be diagnosed | None | Not started |
| **Read-only Diagnostic MVP** | First usable PalGuard release | None | Not reached |
| Server read-only expansion | Dedicated server can be diagnosed | None | Post-MVP |
| Plan/profile preview | Desired changes can be previewed | None | Post-MVP |
| Transaction foundation | Writes can be safely simulated and rolled back in lab | Synthetic only | Post-MVP |
| Safe MOD Manager | Supported lifecycle operations are available | Explicit, bounded, transactional | Long-term target |

---

## 11. Risks and Stop Conditions

| Risk | Required response |
| --- | --- |
| Native evidence cannot support a safe route | Defer native route and explicitly re-scope the MVP; do not silently downgrade safety. |
| Stage 2-CNE continues indefinitely | Freeze its exit criteria to the narrow MVP support tuple and stop adding unrelated evidence requirements. |
| Roadmap becomes automatic authorization | Repeat that every Stage needs explicit approval and one-problem scope. |
| Unsupported input becomes empty success | Treat as a blocking correctness defect. |
| UI begins making security decisions | Move the decision back to Main/Domain and add boundary tests. |
| Paths or metadata become ownership authority | Block action and preserve evidence as insufficient/unknown. |
| Scanner performance blocks Renderer | Move bounded work to Worker/Utility Process. |
| MVP expands into write management | Remove write features from MVP and retain them in Post-MVP phases. |
| Real validation modifies target data | Stop, preserve evidence, and treat as a BLOCKER. |
| A write feature lacks backup or rollback | Do not authorize real-environment execution. |

---

## 12. Immediate Next Actions

1. Stage 2-CNE-T is formally deferred and its unused authorization retired by
   architecture decision (Stage 2-CNE-U); `PALGUARD_CURRENT_STATE.md` reflects
   this result. No further Stage-T verification action is pending.
2. Review and place this document at
   `docs/roadmap/PALGUARD_PRODUCT_SPEC_AND_MVP_ROADMAP.md`.
3. Treat **PalGuard Read-only Diagnostic** as the official MVP boundary.
4. The native observation Gate is closed with defer; Route B is selected and
   its Stage 2-NR-B1 offline prototype has passed. A separately approved Route B
   production-boundary/integration authority Stage is required next.
5. After that Route B production-boundary decision, authorize one finite Stage
   for the Electron-independent read-only scanner core.
6. Do not add write, profile activation, backup, rollback, or server-management
   completion criteria to the MVP.

---

## 13. Definition of Success

### MVP success

PalGuard is useful before it can manage anything: it safely explains the MOD
environment, preserves uncertainty, and produces evidence without changing the
target.

### Final product success

PalGuard can manage supported MOD lifecycles while making accidental writes,
unknown-file deletion, partial application, and unrecoverable state materially
harder than manual management.

### Permanent invariant

PalGuard never modifies Palworld save data.
