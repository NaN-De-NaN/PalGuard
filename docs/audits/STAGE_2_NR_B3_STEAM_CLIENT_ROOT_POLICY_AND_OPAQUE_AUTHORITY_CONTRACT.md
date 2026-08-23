# Stage 2-NR-B3 — Steam Client Root Policy and Opaque Authority Contract

## 1. Result

```text
Result: PASS
Decision: GO_OFFLINE_SYNTHETIC_MAIN_ROOT_ISSUER_IMPLEMENTATION_GATE
Production Integration: NOT GRANTED
Static Containment: ACTIVE
Real Palworld / Steam Access: NONE
Filesystem Mutation Authority: NONE
```

This Stage defines the minimum contract by which PalGuard Main may later
classify an explicitly user-selected directory as a
`SUPPORTED_STEAM_CLIENT_ROOT` and hold it as a process-local opaque read-only
authority. It does not implement the validator, issuer, helper launch, or any
Electron surface.

`SUPPORTED_STEAM_CLIENT_ROOT` has a deliberately narrow meaning in this
contract: the selected root is an identity-bound local-NTFS directory whose
required structure matches the repository-supported Windows Steam-client
observation profile. It does **not** prove Steam ownership, an active Steam
installation, purchase, subscription, current installation completeness,
authentic game bytes, loader execution, or package provenance.

## 2. Mode / Stage / topology

```text
Mode: AUDIT / DESIGN / DOC_ONLY / OFFLINE_ONLY
Stage: Stage 2-NR-B3 — STEAM CLIENT ROOT POLICY AND OPAQUE AUTHORITY CONTRACT
Execution Topology: HYBRID_MULTI_AGENT
Parent: Scope / Acceptance / BFV / path and authority decisions / all writes
Child 1: read-only repository and contract evidence investigation
Child 2: read-only adversarial path / reparse / TOCTOU / authority review
```

## 3. Reviewed HEAD / working tree

```text
Branch: feature/stage2cne-k-p2-handle-enumeration-e2e
Reviewed HEAD: 0a47f42e464fa6d24abe8595e9aacfb16c860225
HEAD Subject: chore: add shared Codex Claude development workflow
Stage 2-NR-B2 Commit: 51cf0c1 docs: define Stage 2-NR-B2 production boundary
Working Tree at Start: CLEAN
```

Live Git HEAD was used. No assumed post-B2 hash was used.

## 4. Requested Outcome

Define the minimum safe, evidence-backed contract for Main to:

1. receive one explicit user directory selection without accepting Renderer
   path authority;
2. decide whether the selected object matches the narrow supported
   Steam-client Palworld observation-root profile;
3. bind that decision to open-handle identity rather than later path strings;
4. retain a non-serializable read-only authority for exactly one later scan;
   and
5. fail closed on ambiguity, reparse involvement, identity drift, marker
   substitution, namespace replacement, or stale validation.

## 5. Acceptance

| ID | Decision |
| --- | --- |
| A | One exact MVP policy is defined in Sections 9–13. |
| B | A directory name, basename `Palworld`, or any single marker is insufficient. |
| C | A selected path is an untrusted locator and never becomes authority. |
| D | Main is the sole issuer. |
| E | Renderer cannot construct, deserialize, redeem, renew, or replay the authority. |
| F | Root identity is exactly `volumeSerialNumber` plus `fileId128`. |
| G | Root, every ancestor, and every policy marker have an empty reparse allowlist. |
| H | Rename, replacement, marker drift, and stale validation fail closed. |
| I | Classification is capped at existing `E1 — Structural Evidence`. |
| J | Client, server, Workshop-only, manual, copied, and ambiguous candidates remain distinct. |
| K | No filesystem mutation is authorized. |
| L | No generic Manager, Registry, capability framework, or scanner is introduced. |
| M | The next Gate has one problem: an offline synthetic Main-only issuer prototype. |
| N | Static Containment remains `ACTIVE`. |

## 6. Scope / Non-Scope

### Scope

- one explicit user-selected root policy;
- an exact MVP marker set and evidence ceiling;
- lexical, namespace, filesystem, reparse, identity, and drift rules;
- the conceptual `ValidatedObservationRoot` contract;
- Main-only issuance, lifetime, invalidation, and non-replay rules; and
- exact prerequisites for a later offline synthetic implementation Gate.

### Non-Scope

- real Steam, Palworld, Workshop, save, game, MOD, or user-data access;
- drive or Steam-library discovery;
- reading Steam client databases, `libraryfolders.vdf`, or
  `appmanifest_1623730.acf`;
- implementing any validator, issuer, TypeScript type, native object, helper,
  launch, handle duplication, Electron Main handler, Preload, Renderer, schema,
  parser, adapter, or test;
- adapting the current raw-path Electron IPC handlers or the B1/P0
  path/environment bootstrap into production authority;
- verifying game executable bytes, signature, digest, installation state,
  ownership, subscription, or Steam process state;
- adding dependencies or restoring retired Stage-T code; and
- any write, delete, move, rename, configuration, load-order, Git commit, push,
  PR, merge, or release operation.

## 7. BFV

The BFV Contract is the Requested Outcome, Acceptance A–N, and the PalGuard
Safety / Standing Invariants.

| Proposed claim | Deletion test | Result |
| --- | --- | --- |
| Main-owned explicit selection | Removing it permits Renderer or ambient discovery to choose authority | `MVP_REQUIRED` |
| Exact two-chain root structure | Removing either chain permits a directory name or one weak marker to pass | `MVP_REQUIRED` |
| Local fixed NTFS tuple | Removing it widens into unproved volume/filesystem behavior | `MVP_REQUIRED` |
| Component no-follow and empty reparse allowlist | Removing it permits namespace redirection | `MVP_REQUIRED` |
| Root and required-marker identities | Removing them permits replacement after name validation | `MVP_REQUIRED` |
| Retained read-only root handle | Removing it makes a later path string authoritative | `MVP_REQUIRED` |
| Issuing sender/frame/document binding | Removing it permits cross-frame consumption of Main's active slot | `MVP_REQUIRED` |
| Immediate-before-launch revalidation | Removing it leaves stale validation and marker drift open | `MVP_REQUIRED` |
| Random non-path correlation ID | Removing it conflates UI/report identity with paths; encoding a path would leak authority | `MVP_REQUIRED` |
| Steam manifest/library discovery | The narrow explicit-selection and structural contract remains provable without it | `REMOVED / NOT AUTHORIZED` |
| Executable/hash/signature marker registry | Root observation authority does not require authentic-game-byte proof | `REMOVED / SEPARATE GATE` |
| Optional MOD directories as required markers | A clean or differently provisioned client root may omit them | `OPTIONAL EVIDENCE ONLY` |
| Generic capability/manager/registry/schema | One process-local root authority needs no framework | `REJECTED` |
| Persistent/replayable authority | One scan can retain one live handle in Main | `REJECTED` |

Fixed Point is reached with one selection, one exact structural policy, one
retained root handle, one identity vocabulary, one Main-only authority, one
scan lifetime, and one immediate pre-launch revalidation. Deleting any retained
claim breaks Acceptance; adding a discovery, provenance, persistence, or
framework claim does not help prove it.

## 8. Existing evidence reused

- `PALGUARD_CURRENT_STATE.md` keeps Route B production integration ungranted,
  real Steam/Palworld access at none, and Static Containment active.
- Stage 2-CNE-U selects a separate-process read-only helper and prohibits a
  Node-only production fallback.
- Stage 2-NR-B1 proves a path-free bounded protocol, handle-bound identity,
  parent-relative no-follow child opens, and the reviewed identity vocabulary
  `volumeSerialNumber` / `fileId128`, but only for synthetic fixtures.
- Stage 2-NR-B2 requires a Main-owned opaque root, a retained read-only handle,
  an explicit inherited duplicate, root identity correlation, and bookend
  drift checks. It expressly leaves the exact root markers and issuer blocked.
- Stage 2-OSS-B1 defines the `E0`–`E3` ladder, Steam Workshop app `1623730`
  context, official package metadata/layout evidence, client/server separation,
  and the rule that paths and metadata are evidence rather than ownership or
  mutation authority.
- The roadmap fixes the MVP at an explicit user-selected, Main-validated,
  local-NTFS Windows Steam-client root and prohibits persisting an arbitrary
  path as authority.
- Current committed code uses `target: 'steam-client'`, a
  `UserSuppliedPathCandidate`, and opaque `approvedRootId` vocabulary, but does
  not implement validation or trusted issuance.
- Current committed read-only code and prior audits consistently locate the
  client observation branches beneath `Pal\Content\Paks` and
  `Pal\Binaries\Win64`; Stage 2-OSS-B4 records `Pal\Binaries\Win64` as the
  Steam-side layout and `Content\Pal\Binaries\WinGDK` as a distinct Game Pass
  implementation layout.
- The official server evidence records `PalServer.exe`, `Mods\Workshop`, and
  `Mods\ManagedMods` as server-context markers. They are not client markers.

These sources support a narrow structural classification. They do not support
a Steam ownership or current-client-provenance claim.

## 9. User-selected root policy

MVP starts from exactly one directory chosen through a Main-owned native
directory-selection operation after the user explicitly selects target
`steam-client`.

```text
Renderer: request that Main show the bounded steam-client root chooser
Main: show chooser and receive the OS-selected candidate locally
Main: validate candidate and either retain an internal authority or return a
      bounded non-authoritative result
Renderer: never sends the selected absolute path back as authority
```

An existing Renderer-provided string, stored setting, command-line argument,
environment value, current directory, registry value, Steam-discovered value,
helper output, or deserialized object cannot enter the issuer. Automatic drive
or library scanning is not part of MVP.

The committed legacy `select-folder`, `scan-mods`, log, and mutation IPC
surfaces are contained historical implementation, not an issuer or consumer of
this authority. Their stored/raw `installPath` values cannot be upgraded,
looked up, or passed into `ValidatedObservationRoot`; replacing or isolating
those surfaces requires a separate Electron integration Gate. Likewise, the
P0/B1 `OpenRootBootstrap` path and environment-derived synthetic root are
test-only and cannot be adapted into the production issuer.

The selection permits Main to inspect only the exact selected candidate and
the fixed relative markers in Section 10. No unrelated ancestor/sibling scan or
discovery is allowed; the mandated component-wise ancestor walk required by
Sections 12–14 is permitted solely for path safety and root validation. The
selection does not permit arbitrary descendant scans, Workshop-tree scans, or
persistence of the path as an authority token.

## 10. Steam-client root marker policy

### 10.1 Exact MVP decision

Main may classify the selected directory as
`SUPPORTED_STEAM_CLIENT_ROOT` only when **all** of the following are true in one
validation epoch:

1. target was explicitly selected as `steam-client` through the Main-owned
   operation in Section 9;
2. the selected object passes every path, local-volume, NTFS, object-kind,
   identity, and reparse rule in Sections 12–14;
3. from the retained root handle, Main opens each component of both required
   relative chains parent-relative, read-only, no-follow, and verifies every
   component is an ordinary non-reparse directory:

   ```text
   Pal\Content\Paks
   Pal\Binaries\Win64
   ```

4. the two chains resolve under the same retained root identity and the same
   supported local NTFS volume;
5. root and required-marker identities are stable across the validation
   bookends;
6. none of the contradictory markers in Section 10.4 is present; and
7. every required observation is complete and internally consistent.

No basename is required. A root named `Palworld` receives no evidentiary
credit. Conversely, a different basename is not rejected if the exact
handle-bound policy passes. Names are locators for bounded relative opens;
open-handle identity and the complete correlated structure carry the policy.

### 10.2 Marker roles

| Role | Evidence | Policy use |
| --- | --- | --- |
| Palworld structural evidence | `Pal\Content\Paks` | required; correlated Palworld content branch |
| Steam-client profile evidence | `Pal\Binaries\Win64` | required; repository-recorded Steam-side binary layout |
| Same-root structural evidence | both chains opened from one retained root | required; prevents unrelated-path correlation |
| Explicit target intent | user chose `steam-client` through Main | required context; not provenance proof |
| Directory basename | `Palworld` or any other name | insufficient and ignored |
| Steam ownership/provenance | none proved by this marker set | remains `UNKNOWN` |

### 10.3 Optional metadata/evidence

The following may be observed later only as bounded evidence beneath an
already validated root; none is required for issuance and none raises the root
classification above `E1`:

- `Pal\Content\Paks\LogicMods`;
- `Pal\Content\Paks\~WorkshopMods`;
- `Pal\Binaries\Win64\Mods` and its documented loader-shaped descendants; and
- downstream package `Info.json`, Workshop item ID, and app `1623730`
  correlations governed by Stage 2-OSS-B1.

If an optional marker is inspected during issuance and is missing, the root is
not rejected. If it is present but is reparse, wrong-kind, outside-root,
unstable, or contradictory, issuance fails closed; it is not ignored into
success.

Steam library metadata, an app manifest, an executable name, a signature, a
digest, a running Steam process, and a Workshop subscription are not approved
MVP markers by current repository evidence. They may not be guessed or silently
added by implementation.

### 10.4 Contradictory and unsupported markers

Every contradiction probe below is root-relative and must be absent for
success:

| Exact relative path | Contradictory object kind | Missing | Any other present kind |
| --- | --- | --- | --- |
| `PalServer.exe` | regular file | allowed | ambiguous / reject |
| `Mods\Workshop` | ordinary directory | allowed | ambiguous / reject |
| `Mods\ManagedMods` | ordinary directory | allowed | ambiguous / reject |
| `Content\Pal\Binaries\WinGDK` | ordinary directory | allowed | ambiguous / reject |

The first three are dedicated-server-context evidence. The last is a distinct
WinGDK/Game Pass implementation layout outside MVP. A reparse, inaccessible,
wrong-kind, or unstable object at one of these exact probes is ambiguous and
also rejects; uncertainty is not treated as absence.

Workshop app `1623730` package evidence without the required root structure is
Workshop-only evidence and cannot issue a game observation root.

## 11. Evidence ceiling

The B1 ladder applies without adding a new level:

- each name or expected relative location alone is `E0 — Candidate Presence`;
- the complete two-chain, same-root, identity-bound, non-reparse correlation is
  `E1 — Structural Evidence`;
- downstream independent Workshop/package correlation may reach `E2`, but is
  neither required nor consumed by root issuance; and
- no `E3` parser evidence is used.

Therefore `SUPPORTED_STEAM_CLIENT_ROOT` means **supported E1 Steam-client
observation layout**, not Steam provenance. It does not prove an authentic,
complete, current, owned, subscribed, enabled, loaded, compatible, or safe
installation. Package/manual/Workshop provenance remains a separate axis.

## 12. Normalization / path policy

The OS chooser result is still untrusted. Validation occurs before any semantic
marker open.

| Concern | Exact MVP rule |
| --- | --- |
| Accepted caller form | one non-empty drive-absolute DOS path, `^[A-Za-z]:\\...`, backslash separators only |
| Length | 1–256 UTF-16 code units, reusing the committed bounded display-input ceiling; no truncation |
| Relative forms | relative, rooted-without-drive, and drive-relative forms rejected |
| Dot segments | `.` and `..` rejected; they are never normalized away |
| Empty components | repeated separators and empty components rejected |
| Alternate separators | `/` and mixed separators rejected, not rewritten |
| Trailing separator | rejected for a selected Palworld root |
| Drive case | drive letter normalized to uppercase for the internal diagnostic locator only |
| Component case | not authoritative; final handle-derived spelling may be retained internally; identity decides equality |
| Case-sensitive directories | unsupported / reject |
| UNC/network | UNC, mapped-network final target, and network drive rejected |
| Extended/device/NT namespace | caller `\\?\`, `\\.\`, `\??\`, `\Device\`, `GLOBALROOT`, volume-GUID, and DOS-device aliases rejected |
| ADS | colon permitted only as the drive delimiter at index 1; every other colon rejected |
| Reserved/invalid names | DOS device names, NUL/control characters, unpaired UTF-16 surrogates, `<>"|?*`, trailing dot/space, and otherwise invalid components rejected case-insensitively, including reserved names with extensions |
| Component length | each component must contain 1–255 UTF-16 code units before any open |
| Unicode/final-name equality | no Unicode normalization or confusable folding; obtain the handle-derived normalized DOS final path, remove only the API-added internal extended prefix, require the same drive and component count, then compare each original component to the handle-derived component by Windows ordinal case-insensitive comparison; any difference other than case, including 8.3/alias or normalization-form substitution, rejects |
| Path length failure | any lexical, buffer, append, native-open, or final-path length failure rejects; no truncation or fallback prefixing |
| Canonicalization | lexical validation first; component-by-component no-follow opens; handle-derived final namespace evidence second; never `resolve`/`normalize` and trust |
| Project-external root | allowed only as the exact Main-chooser candidate after this full policy; no generic “external path allowed” rule and no ancestor/sibling widening |

Internally, native code may use the namespace form required to operate on the
already validated handle. That implementation detail is never an accepted
caller path form, serializable locator, or authority.

Final-path and drive-mapping evidence must agree with the selected drive,
supported local volume, retained handle identity, and component walk. An 8.3
alias, substituted drive, changed drive mapping, ambiguous canonical name, or
unexpected namespace is unsupported and fails closed.

## 13. Reparse policy

MVP uses an empty reparse allowlist.

| Object | Required behavior |
| --- | --- |
| Root itself | reject any reparse attribute/tag or inability to prove absence |
| Every ancestor from volume root to selected root | open component-by-component no-follow; reject any reparse or ambiguity |
| Required marker component | parent-relative no-follow open; reject any reparse or ambiguity |
| Present optional/contradictory marker inspected by policy | parent-relative no-follow inspection; reparse/unknown is rejection, not absence |
| Symlink | reject |
| Junction | reject |
| Mount point | reject |
| Dangling link | reject on reparse/open uncertainty; never follow |
| Unknown/third-party tag | reject |
| Known tag | still reject; a known tag is classification evidence, not containment proof |

No path-based precheck followed by a normal open can satisfy this contract.
No target of a reparse point is opened to decide whether it appears safe.

## 14. Root identity contract

The only root object-identity vocabulary is the reviewed B1/P2 tuple:

```text
volumeSerialNumber: 16-character lowercase hexadecimal FILE_ID_INFO value
fileId128:           32-character lowercase hexadecimal FILE_ID_128 value
```

The complete pair from the same `FILE_ID_INFO` query is compared only with the
complete pair from another handle query using the same contract. It is not
cross-compared with the distinct 32-bit filesystem volume-serial API.

Issuance sequence:

1. Main obtains a provisional read-only no-follow root handle after the full
   ancestor walk.
2. Main captures root identity `R1` and supported volume/filesystem evidence.
3. Main opens all required markers parent-relative and captures each required
   marker identity set `M1`.
4. Main re-queries the retained root as `R2` and required markers as `M2`.
5. Issuance requires `R1 == R2`, `M1 == M2`, same supported volume, ordinary
   directory kinds, and unchanged non-reparse evidence.
6. Main retains the original root handle. The canonical locator becomes
   diagnostic/bookend evidence only and is no longer authority.

Missing, all-zero, partial, unsupported, inconsistent, or mismatched identity is
fatal. Identity is point-in-time object evidence, not eternal uniqueness,
ownership, or semantic Palworld proof.

## 15. `ValidatedObservationRoot` conceptual contract

No TypeScript type or runtime object is created here. Conceptually, the
Main-internal authority contains only:

1. a fresh unpredictable non-path correlation ID;
2. target claim `steam-client`;
3. root-policy/evidence version;
4. support classification `SUPPORTED_STEAM_CLIENT_ROOT` with `E1` ceiling;
5. retained non-inheritable root handle with only directory-list,
   attribute-query, and synchronization rights;
6. root `volumeSerialNumber` / `fileId128`;
7. supported drive class, filesystem, and volume evidence;
8. required-marker relative locators and identity snapshot;
9. Main-internal canonical locator solely for diagnostics and bookend reopen;
   and
10. issuing `webContents` / frame / live-document binding; and
11. active scan/lifecycle state.

The path is not the authority. The correlation ID is not redeemable authority.
The evidence snapshot does not replace the retained handle. No mutation right,
arbitrary child path, output path, executable path, process option, helper
handle value, generic operation list, or future extension slot exists.

## 16. Issuer authority

Main is the only issuer and lifecycle owner.

```mermaid
flowchart LR
  R[Renderer: request chooser] --> P[Typed Preload operation]
  P --> M[Main: user selection + root validation]
  M -->|failure DTO only| R
  M --> A[Main-only ValidatedObservationRoot]
  A --> V[Immediate pre-launch revalidation]
  V --> H[Later exact helper launch Gate]
```

- Renderer may request the operation but cannot supply or recover the trusted
  object.
- Renderer and Preload requests contain no selected path, root ID, handle,
  policy object, authority token, or caller-chosen correlation ID.
- Preload exposes one operation-specific request and no arbitrary channel or
  filesystem API.
- Main validates the IPC sender/frame before showing the chooser.
- Main binds the authority to the exact validated issuing `webContents`, frame,
  and live document/navigation context. Only that same still-valid context may
  request the scan that consumes it; navigation, reload, frame destruction,
  another window/frame, or a concurrent second consumer invalidates/rejects.
- The authority is process-local, non-serializable, non-deserializable,
  non-persistent, and bound to one scan.
- It permits at most one later B2 helper launch for that scan. Success, failure,
  cancellation, timeout, app shutdown, handle invalidity, or drift consumes and
  invalidates it.
- It cannot be cloned, renewed, transferred between windows/webContents,
  shared across scans, or recovered after Main restart.
- No generic capability framework is implied.

## 17. Serialization / replay prohibition

`ValidatedObservationRoot`, its retained handle, native handle value, canonical
locator, marker identities, and lifecycle state never cross IPC, enter Shared
DTOs, logs, settings, command lines, environment variables, report files, JSON,
or disk persistence.

The existing `approvedRootId`/future observation-root ID may be returned only as
bounded non-path correlation/display data. It cannot be presented back to
Main to redeem, renew, reconstruct, or select an authority. A scan request
operates on Main's current active selection slot; a caller-provided ID is never
looked up as a capability. App restart loses all authority.

Unknown fields, structurally similar objects, stale IDs, duplicate requests,
and replayed IPC messages fail closed. Renderer possession of a display result
never implies root access.

## 18. TOCTOU / drift contract

| Drift/failure | Required result |
| --- | --- |
| Root renamed while retained handle survives | invalidate; namespace bookend no longer names the retained object |
| Root path replaced with another object | invalidate on reopened identity mismatch |
| Required marker missing/replaced/renamed | invalidate on marker identity/structure mismatch |
| Marker becomes reparse/wrong kind | invalidate |
| Root/marker identity changes or cannot be queried | invalidate |
| Drive mapping, volume, filesystem, or namespace changes | invalidate |
| Retained handle becomes invalid | invalidate |
| Root disappears or canonical locator cannot reopen | invalidate |
| Validation succeeded but launch is delayed | immediate revalidation is mandatory; no grace period |
| Any check returns unsupported/unknown/ambiguous | invalidate; no helper launch |

Invalidation closes the retained handle and removes the process-local authority.
No path reacquisition, fallback, retry, automatic reclassification, or empty
successful observation follows.

## 19. Immediate-before-launch revalidation requirements

Immediately before a later helper process is created, Main must, within one
bounded operation:

1. prove the authority is active, process-local, unconsumed, and bound to the
   current scan;
2. re-query the retained handle's rights, directory kind, non-reparse state,
   filesystem/drive/volume evidence, and identity `R3`;
3. reopen the Main-internal canonical locator through the same component-wise
   no-follow ancestor policy, obtain `R4`, and require
   `R1 == R2 == R3 == R4`;
4. reopen every required marker parent-relative from the retained root, verify
   exact structure/non-reparse state, and require identities equal `M1/M2`;
5. re-probe every contradictory marker and fail if present or ambiguous;
6. require the supported policy/evidence version and target classification to
   remain current;
7. only then create one same-or-narrower read-only inheritable duplicate for
   the exact B2 handle allowlist; and
8. atomically consume the authority for this scan launch.

If the process is not launched after the check, the authority is invalidated;
the next attempt requires a new user selection and issuance. A helper response
still undergoes B2 post-exit retained-handle, namespace, marker, identity, and
Main response validation before any Domain observation is trusted.

## 20. Unsupported / unknown matrix

| Candidate/state | Root decision | Evidence/provenance result |
| --- | --- | --- |
| Directory merely named `Palworld` | reject | `E0` name only |
| Manual install candidate beneath a passing root | root may pass; package remains separate | `manual-install` or `unknown`, never Workshop |
| Workshop app/package evidence only | reject as game root | Workshop-shaped/package evidence only |
| Dedicated-server root or any server contradiction marker | reject | dedicated-server candidate; never client |
| Copied client-shaped directory passing every exact rule | root may pass only as supported E1 layout | Steam provenance and ownership remain `UNKNOWN`; report copied/manual possibility |
| Incomplete install missing either required chain | reject | incomplete/unknown; no repair |
| Stale Steam metadata | ignored for issuance | cannot raise provenance or override current root evidence |
| Ambiguous Steam library evidence | ignored/reject as provenance evidence | root remains governed only by exact E1 policy; ambiguity is reported |
| WinGDK/Game Pass layout | reject | not applicable to MVP |
| Unsupported Windows tuple | reject | `UNSUPPORTED` |
| Network, removable, ReFS, FAT/exFAT, unknown filesystem | reject | `UNSUPPORTED` |
| Any root/ancestor/marker reparse involvement | reject | reparse/unknown diagnostic |
| Identity instability or unavailable identity | reject | changed/unknown diagnostic |
| Required marker inaccessible/wrong kind | reject | incomplete/ambiguous, never absent-success |
| Optional MOD marker absent | no root effect | `NOT_OBSERVED` |
| Optional MOD marker present but unsafe/ambiguous | reject issuance if inspected | contradiction/unsafe evidence |

No row authorizes repair, copying, normalization into another target type, or
automatic discovery of an alternative root.

## 21. MVP-required

- Main-owned explicit user selection with target fixed to `steam-client`;
- the exact two required chains and contradiction probes in Section 10;
- the exact lexical/namespace policy in Section 12;
- fixed local NTFS and supported Windows tuple only;
- empty reparse allowlist for root, ancestors, and markers;
- retained read-only root handle and `volumeSerialNumber` / `fileId128` binding;
- required-marker identity snapshots;
- process-local, non-serializable, same-sender/frame, one-scan, one-launch
  authority;
- immediate pre-launch and B2 post-exit bookend validation; and
- bounded diagnostics that preserve unknown/unsupported/ambiguous without raw
  absolute path disclosure.

## 22. MVP-optional

- bounded observation of the optional MOD directories after root validation;
- a redacted canonical display path retained only inside Main diagnostics;
- in-memory reason codes/timing for issuance failure; and
- stricter root-path length or component-count bounds if synthetic evidence
  shows the current 256-code-unit request ceiling is too broad.

Optional controls may only narrow the same policy. They may not introduce
discovery, persistence, provenance overclaims, path redemption, or mutation.

## 23. Post-MVP

- separately reviewed Steam library/app-manifest correlation that can improve
  provenance without replacing handle-bound root validation;
- support for additional Windows/filesystem tuples, case-sensitive
  directories, longer caller path forms, or other namespaces;
- a separate dedicated-server root contract;
- independently reviewed real-environment read-only validation; and
- separately approved additional observation roots such as a Steam Workshop
  package root.

Post-MVP provenance evidence does not automatically become ownership,
subscription, authenticity, or mutation authority.

## 24. Rejected abstractions

```text
RootManager: REJECTED
CapabilityManager / generic capability framework: REJECTED
Root Registry / marker Registry / hash Registry: REJECTED
Steam discovery service / broad drive Scanner: REJECTED FOR MVP
Serializable or persistent trusted-root object: REJECTED
Renderer-redeemable root token: REJECTED
Generic path validator exposed over IPC: REJECTED
Automatic client/server/manual target inference: REJECTED
Path-string fallback after handle failure: PROHIBITED
```

One Main-owned chooser, one exact policy function, one retained authority, and
one scan lifetime are sufficient.

## 25. Implementation prerequisites

Before production helper launch work may begin, one separately approved
offline synthetic implementation Stage must prove:

1. exact lexical rejection for relative, traversal, mixed separator, trailing
   separator, UNC, extended/device/NT, ADS, reserved-name, overlength, and
   ambiguous forms;
2. component-wise ancestor/root/marker no-follow behavior with symlink,
   junction, mount-point, dangling, and unknown-reparse negative fixtures;
3. exact required-marker pass and directory-name-only, missing-marker,
   Workshop-only, each exact server-marker path/object-kind, WinGDK,
   wrong-kind, and contradiction rejects;
4. local fixed NTFS/drive classification and unsupported filesystem/volume
   rejection using synthetic disposable roots only;
5. `volumeSerialNumber` / `fileId128` double capture, retained-handle binding,
   root replacement, rename, marker substitution, and identity-drift rejection;
6. a Main-internal non-serializable one-scan issuer with no Renderer-redeemable
   token or persisted path authority, including same-sender/frame consumption,
   navigation invalidation, and concurrent cross-frame rejection;
7. immediate-before-launch revalidation as a callable precondition without
   launching a helper; and
8. zero target mutation and no access outside the synthetic fixture.

No implementation may invent additional root markers. If the exact policy
cannot be implemented with the reviewed native primitives, the Gate fails and
returns to contract review; it does not downgrade to path-based trust.

## 26. Exact next Gate

```text
Next: Stage 2-NR-B4 — OFFLINE SYNTHETIC MAIN ROOT ISSUER PROTOTYPE
Mode: IMPLEMENT_AND_VALIDATE_OFFLINE / SYNTHETIC_ONLY
One Problem: implement and prove the Main-internal issuer and pre-launch
             revalidation contract for synthetic roots only
Excludes: helper launch, handle inheritance, Electron/Preload/Renderer,
          discovery, real Steam/Palworld access, and mutation
```

Passing B4 would close only the root-issuer implementation prerequisite. It
would not grant production integration or real-environment access.

## 27. Safety

```text
Save Data Touched: NO
Palworld / Steam / Workshop / User Data Access: NONE
Target Read: NONE
Target Mutation: NONE
Helper Launch: NONE
Handle Inheritance: NONE
Electron / Preload / Renderer Change: NONE
Static Containment: ACTIVE
Read-only / Write-path Separation: PRESERVED
Production Integration: NOT GRANTED
Rollback: delete this one uncommitted document
```

All paths, handles, metadata, object names, IPC values, and future helper output
remain untrusted until their owning boundary validates them. No filesystem
mutation is authorized by root validation or by the resulting authority.

## 28. Unverified

- This contract is not implemented or runtime-validated.
- No real or synthetic Steam-client/Palworld root was accessed in this Stage.
- The exact marker policy intentionally proves only an E1 supported layout,
  not Steam ownership, authenticity, current installation, or provenance.
- The current official/repository evidence does not approve Steam
  library/app-manifest semantics as a root marker.
- The supported Windows 11 x64 build tuple and local NTFS primitive composition
  remain subject to the next synthetic implementation evidence.
- Root rename/replacement, marker substitution, identity drift, path length,
  case, 8.3 alias, and namespace behavior remain unverified until B4.
- B2 helper binary, restricted token, process/job boundary, handle inheritance,
  launch, transport, lifecycle, and Main response validation remain unimplemented.

## 29. Git

```text
Expected File Change:
  docs/audits/STAGE_2_NR_B3_STEAM_CLIENT_ROOT_POLICY_AND_OPAQUE_AUTHORITY_CONTRACT.md

Source/Test/Runtime Changes: NONE
PALGUARD_CURRENT_STATE.md Change: NONE
Roadmap Change: NONE
Commit: NONE
Push: NONE
PR: NONE
Merge: NONE
Reset/Clean/Stash/Restore: NONE
```
