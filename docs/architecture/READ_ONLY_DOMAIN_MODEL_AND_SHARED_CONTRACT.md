# Stage 2-A — Read-only Domain Model and Shared Contract Architecture

Status: design contract only. This document does not implement detection, filesystem access, IPC, or mutation.

Repository: `NaN-De-NaN/PalGuard`
Base commit: `68dc9d5ce7ae2170c8a62f1109c60850cebd3dc1`
Design branch: `design/stage2-readonly-domain-contract`
Date: 2026-07-23 (Asia/Tokyo)

## 1. Executive Decision

**Gate: `GO_IMPLEMENT_READ_ONLY_CONTRACTS`**

Stage 2-B may implement the pure Electron/React-independent domain types, bounded validators, mappers, diagnostics, and synthetic tests described here. Stage 2-B must not implement a real filesystem scanner, Steam discovery, IPC publication, Renderer integration, configuration editing, archive parsing, `InstallRule` execution, or any mutation.

The decision is a contract gate, not a product-release approval. The current repository remains in Static Containment. The present Main process has no application IPC handlers or Palworld filesystem access; preload exports nothing; and the Renderer shows only the emergency containment screen. That boundary must remain true until a separately reviewed stage authorizes a bounded read-only surface.

The architecture resolves the Stage 1 proposal corrections by making the following independent axes first-class:

- acquisition provenance is separate from MOD technology;
- specification evidence is separate from runtime observation evidence;
- deployment context, ownership evidence, external management authority, external deletion authority, and PalGuard operation authority are separate;
- support, validation, availability, lifecycle observation, and process race are separate state axes;
- package identity is composite and never `PackageName`-only;
- unknown, unsupported, malformed, ambiguous, contradictory, and not-observed are observable outcomes rather than empty success values;
- `Info.json`, `InstallRule`, and `InstallManifest.json` are untrusted observations;
- the future Shared DTO is serializable and bounded and exposes no raw bytes, arbitrary filesystem capability, or mutation authority.

No claim in this contract grants PalGuard authority to modify Steam-managed content, official-loader destinations, configuration, archives, or user data.

## 2. Scope

### In scope

- the pure Domain Model;
- the future Application Port for a read-only detector;
- the Main-internal observation model and trust-boundary responsibilities;
- the future Shared IPC DTO and serialization rules;
- the Renderer View Model boundary;
- target-specific client/server contracts;
- composite identity, provenance, evidence, authority, state, diagnostic, and fixture contracts;
- a concrete Stage 2-B file and test plan.

### Out of scope

- real Palworld or Steam paths, Workshop content, registry, save data, game processes, or server data;
- filesystem, Steam, process, network, PAK, IoStore, or configuration adapters;
- IPC handlers or preload methods;
- UI changes;
- `Info.json` reading from a real file;
- `InstallRule` execution or target-path resolution;
- `InstallManifest.json` generation, editing, or interpretation as authority;
- enable, disable, deploy, delete, remove, move, rename, rollback, or recovery commands;
- dependency resolution, load-order semantics, conflict winners, or automatic install/enable behavior;
- package, lockfile, TypeScript, Electron, or dependency changes in Stage 2-A.

### Evidence policy

The repository and current tests take precedence over historical audit snapshots. Stage 1 audit and review documents are the specification input. No additional external research was required for this design; the official source URLs, versions, and confirmation dates already recorded in `docs/audits/PALWORLD_1_0_OFFICIAL_MOD_SPEC_AUDIT.md` and `docs/audits/PALWORLD_1_0_OFFICIAL_MOD_SPEC_SOL_REVIEW.md` remain the source register.

The repository has no `AGENTS.md` file. The instructions supplied for this Stage are therefore the applicable task instructions.

## 3. Current Repository Boundary

### 3.1 Verified baseline

The start gate was satisfied before this branch was created:

| Check | Result |
| --- | --- |
| current branch before work | `main` |
| `HEAD` before branch creation | `68dc9d5ce7ae2170c8a62f1109c60850cebd3dc1` |
| `origin/main` | `68dc9d5ce7ae2170c8a62f1109c60850cebd3dc1` |
| working tree before branch creation | clean |
| existing stash | preserved; not read, applied, dropped, or cleared |
| design branch | `design/stage2-readonly-domain-contract` |

### 3.2 Current runtime boundary

| Repository area | Current fact at the base commit | Stage 2-A consequence |
| --- | --- | --- |
| `src/main/index.ts` | Creates a hardened BrowserWindow, loads the local Renderer, denies unwanted navigation/webviews/permissions, and has no IPC registration or filesystem import | Do not add detector or IPC code in this Stage |
| `src/preload/index.ts` | `export {}` | No Renderer capability exists to extend |
| `src/preload/index.d.ts` | `export {}` | No shared API declaration exists |
| `src/renderer/src/App.tsx` | Renders only `EmergencyContainment` | No detection View Model or controls may be added |
| `src/renderer/src/components/EmergencyContainment.tsx` | Static bilingual warning with a local language toggle | Static Containment remains the visible product state |
| `tests/containment/static-containment.test.mjs` | Verifies no legacy IPC, preload bridge, path-bearing UI, or Palworld-targeted operation | Must remain a regression gate in Stage 2-B |
| `package.json` | TypeScript `^5.9.3`, Electron `^39.2.6`, Electron Vite `^5.0.0`; `typecheck` covers `tsconfig.node.json` and `tsconfig.web.json` | Stage 2-B must validate shared code without changing versions |
| `tsconfig.node.json` | Main/preload/config include only | Candidate shared-project design is required before source addition |
| `tsconfig.web.json` | Static containment Renderer and preload declarations include only | Do not infer a complete shared compilation boundary from current includes |

`docs/audits/CURRENT_STATE_AUDIT.md` describes an earlier legacy application snapshot and contains historical pre-containment findings. It is useful evidence for why the safety boundary exists, but the current source and containment tests are authoritative for current behavior. The Stage 1 official-spec audit and SOL review are the authority for Palworld contract claims and their explicit unknowns.

## 4. Source and Evidence Classification

### 4.1 Specification evidence

`SpecificationEvidenceClass` describes how a claim about the external MOD system is supported. It does **not** prove that a particular user file is owned by that system.

```ts
type SpecificationEvidenceClass =
  | 'OFFICIAL_CONFIRMED'
  | 'REPOSITORY_CONFIRMED'
  | 'TOOL_REPOSITORY_CONFIRMED'
  | 'COMMUNITY_REPORTED'
  | 'INFERRED'
  | 'UNKNOWN'
  | 'UNRESOLVED_CONTRADICTION'
```

Rules:

- `OFFICIAL_CONFIRMED` is limited to the specific official document, version, scope, and behavior it confirms.
- `TOOL_REPOSITORY_CONFIRMED` supports official tool/package documentation, not every runtime behavior.
- `REPOSITORY_CONFIRMED` means a fact about this repository, its tests, or its generated artifacts.
- `COMMUNITY_REPORTED` and `INFERRED` never authorize a write or execution.
- `UNKNOWN` is a valid result and must not be converted into a default value.
- `UNRESOLVED_CONTRADICTION` blocks a stronger classification until the contradiction is resolved.

### 4.2 Runtime observation evidence

`RuntimeObservationEvidence` records what a future detector actually observed in an explicitly approved context. These values are not specification claims.

```ts
type RuntimeObservationEvidence =
  | 'user-approved-root'
  | 'path-context'
  | 'direct-info-json'
  | 'workshop-item-id'
  | 'steam-api-observation'
  | 'content-digest'
  | 'manifest-observed'
  | 'process-state-observed'
  | 'unknown'
```

Examples:

- a direct `Info.json` observation can support “metadata was found here”; it cannot prove Steam ownership;
- a Workshop item ID can support an identity component; it cannot prove PalGuard management authority;
- a `steam-api-observation` can support a reported lifecycle state; it cannot authorize mutation of the installed folder;
- a `content-digest` can identify an observed snapshot; it cannot prove who may delete it;
- `path-context` records context, not trust in the path string.

### 4.3 Evidence record

Every claim-bearing domain record refers to a bounded, discriminated evidence registry rather than a free-form confidence string or a partially populated record:

```ts
type EvidenceRegistryId = string

type EvidenceReference =
  | {
      readonly kind: 'specification'
      readonly id: EvidenceRegistryId
      readonly specificationClass: SpecificationEvidenceClass
      readonly sourceRef: string
      readonly detailKey: string
    }
  | {
      readonly kind: 'runtime-observation'
      readonly id: EvidenceRegistryId
      readonly observationKind: RuntimeObservationEvidence
      readonly observedAtUtc: string
      readonly sourceRef: string
      readonly detailKey: string
    }
  | {
      readonly kind: 'correlated'
      readonly id: EvidenceRegistryId
      readonly specificationEvidenceId: EvidenceRegistryId
      readonly runtimeEvidenceId: EvidenceRegistryId
      readonly relationKey: string
      readonly detailKey: string
    }
```

`sourceRef` is a stable document/source identifier, not a secret or arbitrary local path. A runtime observation always has `observedAtUtc`; a specification record always has `specificationClass`; a correlated record always names both registry IDs and a relation key. There is no evidence-less variant. Diagnostic and package evidence IDs are valid only when they resolve to an entry in the response evidence registry, and validators reject dangling IDs.

### 4.4 Concept Separation Matrix

| Concept | Meaning | Source of truth | May be `UNKNOWN` | May authorize mutation | Renderer may calculate |
| --- | --- | --- | --- | --- | --- |
| target | explicit client/server scope of the request | user request plus validated Main context | no for a valid request; mismatch may be unknown | no | no |
| provenance | acquisition/source context | runtime observation evidence plus scoped specification | yes | no | no |
| technology | observed MOD format/technology set | metadata/artifact evidence | yes | no | no |
| specification evidence | support for an external contract claim | reviewed source register | yes | no | no |
| runtime observation evidence | fact observed in this run/root | Main observation context | yes | no | no |
| package identity | composite correlation identity | identity components and digests | yes | no | no |
| deployment context | documented external destination/flow | scoped official evidence | yes | no | no |
| ownership evidence | link between observation and source/owner | runtime evidence records | yes | no | no |
| external management authority | external lifecycle manager | explicit authority evidence | yes | no | no |
| external deletion authority | external deletion responsibility | explicit authority evidence | yes | no | no |
| PalGuard operation authority | PalGuard permission to mutate | Stage 2 policy | no; always `none` | no | no |
| support state | capability claimed by detector | detector capability registry | yes | no | no |
| validation state | bounded input/result quality | validator result | yes | no | no |
| availability state | stable/download/update observation | Steam/runtime observation when available | yes | no | no |
| lifecycle observation | subscription/residual/deployment observation | runtime observation | yes | no | no |
| process race state | process/update stability | Main process observation | yes | no | no |
| load-order meaning | semantic priority/winner | no established source | yes | no | no |
| diagnostic | stable explanation/blocker | domain classification | no code; fields may be unknown | no | only message-key presentation |

The Renderer may format and group already classified DTO values, but it may not calculate any row that can change an identity, authority, state, support, ownership, or blocking decision.

## 5. Domain Layer Boundaries

The layers are separate contracts, even if Stage 2-B initially stores them in a small number of modules.

| Layer | Owns | May import | Must not own |
| --- | --- | --- | --- |
| Domain Model | immutable business vocabulary, classification results, identity, evidence, state axes, diagnostics | TypeScript standard types only | Electron, React, Node filesystem, Steam SDK, network, UI copy |
| Application Port | detector request/result interface, cancellation, limits, adapter boundary | Domain Model | concrete filesystem/Steam/process adapters, IPC, UI |
| Main-internal Observation Model | raw bytes, canonical path values, file identity, bounded parser results, digests, trusted observation context | Domain Model plus Node-only implementation types in Main-only modules | Renderer DTOs, mutation authority, arbitrary Renderer paths |
| Shared IPC DTO | versioned serializable bounded wire shape | Domain-neutral serializable types | `Buffer`, `Date`, `Map`, `Set`, class instances, functions, raw bytes, arbitrary path capability, UI text |
| Renderer View Model | display grouping, localized message keys, formatting flags | Shared DTO and presentation helpers | reclassification, ownership decisions, path validation, authority decisions, filesystem calls |

The mapping direction is one-way at each trust boundary:

```text
approved request -> Main observation -> Domain classification -> bounded DTO -> Renderer View Model
```

The Renderer never sends an observed path, package identity, ownership claim, or operation choice back as authority. Any future request must be a new, explicitly reviewed command contract; no mutation command is part of this design.

All domain collections are `readonly` and all snapshot objects are treated as immutable after construction. Stage 2-B receives synthetic parser-result records rather than raw JSON text; those records are narrowed by validators that emit diagnostics. A later reviewed parser stage may introduce a raw-text boundary. `unknown` is never cast directly to a trusted domain type.

## 6. Target Model

```ts
type TargetKind = 'steam-client' | 'windows-dedicated-server'
```

`TargetKind` is mandatory on `DetectionRequest`, package snapshots, identity, evidence, and target mismatch diagnostics. There is no implicit `auto` target.

| Dimension | `steam-client` | `windows-dedicated-server` |
| --- | --- | --- |
| target evidence | Windows Steam support and client-specific Workshop layout evidence | Windows dedicated-server support and server guide evidence |
| root selection | explicit user-approved root; no Steam-library discovery | explicit user-approved root or explicitly supplied server Workshop root; no registry/discovery |
| package folder identity | documented client layout may use Workshop item ID; candidate evidence only | default `Mods/Workshop` package folder may use any folder name; never require an item ID folder |
| activation | client Mod Management/startup behavior is target-specific | `bGlobalEnableMod`, `ActiveModList`, and restart/deployment flow are target-specific observations |
| `IsServer` | a rule declaration may indicate server intent; it does not identify the target alone | a rule declaration may support server compatibility classification only with other target evidence |
| configuration | exact generated path and write timing are not fully known | `PalModSettings.ini` and `ActiveModList` are observed artifacts; editing is out of scope |
| restart/race | client live reload is unknown; stable state is required | restart is documented for deployment; a running process blocks future mutation and is a diagnostic state |
| Workshop evidence | app ID `1623730` is client-layout evidence when observed; item ID is separate from `PackageName` | server source may be an explicit Workshop root or operator-provided source; do not import client folder rules |
| manifest | client scope is unknown | generation/path/timing is `OFFICIAL_CONFIRMED`; schema and authority are `UNKNOWN` |

The detector must reject a request without an explicit target. A package that contains both client and server declarations is represented as one observed package with target-specific rule summaries, not as an automatically synchronized client/server package.

## 7. Provenance and MOD Technology

### 7.1 Separate axes

```ts
type PackageProvenance =
  | 'official-workshop'
  | 'manual-install'
  | 'external-loader'
  | 'unknown'

type ModTechnology =
  | 'pak'
  | 'ue4ss-core'
  | 'lua'
  | 'logic-mod'
  | 'palschema-dependent'
  | 'unknown'
```

`DetectedPackageSnapshot.provenance` is one or more evidence-backed acquisition contexts, while `technology` is a readonly set because one Workshop package may contain multiple technologies. A package cannot be classified as `official-workshop` merely because it contains a `.pak`; a loose manual PAK is not an official Workshop package merely because its destination resembles a documented loader destination.

If evidence supports more than one provenance or technology, preserve all candidates with an ambiguity diagnostic. Never select one by extension, folder name, or `PackageName` alone.

### 7.2 Package versus artifact provenance

A package directory, a source package, a deployed artifact, and a loose archive are different observation subjects. Artifact membership may be associated with a package only when package-directory evidence and metadata/rule evidence support the association. Otherwise the artifact remains a separate ownership-unknown candidate.

## 8. Composite Package Identity

### 8.1 Identity components

`PackageName` is a declared loader key and display value, never a global primary key. An absolute path is a location observation, never an identity key. The model retains these independent components for each candidate:

```ts
interface PackageIdentityComponents {
  readonly target: TargetKind
  readonly provenance: PackageProvenance
  readonly observationRootId: string
  readonly workshopAppId?: string
  readonly workshopItemId?: string
  readonly packageDirectoryEvidence?: string
  readonly declaredPackageName?: string
  readonly infoJsonDigest: Digest
}

type StableIdentityAnchor =
  | {
      readonly kind: 'workshop-item'
      readonly workshopAppId: string
      readonly workshopItemId: string
    }
  | {
      readonly kind: 'content-and-directory'
      readonly contentSnapshotDigest: KnownDigest
      readonly packageDirectoryEvidence: string
    }

interface PackageIdentityCandidate {
  readonly components: PackageIdentityComponents
  readonly anchor?: StableIdentityAnchor
}
```

`observationRootId` is an opaque identity for the approved observation scope and is not an absolute path. `packageDirectoryEvidence` is a bounded relative locator or folder identity captured as evidence; it is not a capability token. A `PackageName` or an absolute path alone is never an anchor.

### 8.2 Stable, observation-only, and ambiguous identity

```ts
type PackageIdentity =
  | {
      readonly kind: 'stable'
      readonly stableKey: string
      readonly candidate: PackageIdentityCandidate & {
        readonly anchor: StableIdentityAnchor
      }
    }
  | {
      readonly kind: 'observation-only'
      readonly observationId: string
      readonly candidate: PackageIdentityCandidate
    }
  | {
      readonly kind: 'ambiguous'
      readonly candidates: readonly PackageIdentityCandidate[]
      readonly diagnosticIds: readonly string[]
    }
```

`stable` is permitted only when exactly one non-contradictory provenance candidate exists and its anchor is either a complete Workshop app/item pair or a known content digest combined with package-directory evidence. Multiple or contradictory provenance candidates always produce `ambiguous`; stable-key generation is forbidden. A candidate with no permitted stable anchor is `observation-only` and retains an observation ID only. `ambiguous` retains every candidate and diagnostic ID rather than choosing a winner.

The stable key is a canonical serialization of the stable candidate and anchor. It is separate from the package content snapshot digest: the stable key correlates an identity candidate, while `packageContentSnapshotDigest` describes the bytes observed in one snapshot. Neither is an absolute path or `PackageName`, and a changed content snapshot must not silently overwrite an earlier observation.

| Identifier | Permitted inputs | Use | Stability |
| --- | --- | --- | --- |
| stable package key | one target + one provenance + complete immutable source anchor | correlate snapshots within the defined identity policy | stable only within the stated target/provenance/anchor scope |
| display reference | declared name, Workshop item ID, folder evidence, and bounded display labels | Renderer display and diagnostics | not a key; may be duplicated |
| observation ID | run-scoped observation context and nonce | correlate one detection run and diagnostics | temporary; never a mutation authority |
| ambiguous identity | all competing candidate components + diagnostic IDs | preserve uncertainty and block selection | never a stable or management identity |

### 8.3 Collisions and prohibited keys

When two candidates have the same `PackageName`, preserve both snapshots and use an `ambiguous` identity for name-based lookup. When proposed stable keys collide while content digest, root context, Workshop identity, or target evidence differs, emit `PACKAGE_IDENTITY_COLLISION`, preserve all candidates, and block any future action. There is no winner, merge, overwrite, or deduplication rule in this contract. `PackageName`-only and absolute-path-only keys are invalid by construction and must be rejected by validators.

## 9. Ownership and Authority Model

### 9.1 Independent axes

```ts
type DeploymentContext =
  | 'official-loader-destination'
  | 'steam-source-destination'
  | 'external-loader-destination'
  | 'not-observed'
  | 'unknown'

type OwnershipEvidenceState =
  | 'steam-managed-source-observed'
  | 'official-loader-observed'
  | 'external-loader-observed'
  | 'user-supplied-root-only'
  | 'metadata-only'
  | 'insufficient'
  | 'conflicting'
  | 'unknown'

type ExternalManagementAuthority =
  | 'steam'
  | 'official-loader'
  | 'external-loader'
  | 'operator'
  | 'unknown'

type ExternalDeletionAuthority =
  | 'steam-or-platform-owner'
  | 'official-loader-or-operator'
  | 'external-loader-or-operator'
  | 'unknown'

type PalGuardOperationAuthority = 'none'

interface AuthoritySummary {
  readonly deploymentContext: DeploymentContext
  readonly ownershipEvidence: OwnershipEvidenceState
  readonly externalManagement: ExternalManagementAuthority
  readonly externalDeletion: ExternalDeletionAuthority
  readonly palguardOperation: PalGuardOperationAuthority
}
```

These fields answer different questions:

- deployment context: where an external loader is documented to deploy or observe an artifact;
- ownership evidence: what evidence links the observation to a source/owner;
- external management authority: who is externally responsible for lifecycle management;
- external deletion authority: who, if anyone, is documented/authorized to remove the object;
- PalGuard operation authority: whether PalGuard may mutate the subject; this is always `none` in Stage 2.

`game-managed` is not a valid replacement for these axes. A documented game or loader destination is not proof that PalGuard owns the file or may delete it. `steam` is an `ExternalManagementAuthority` value; `none` is a separate `PalGuardOperationAuthority` value and they are not members of one union. In every Stage 2 result, `palguardOperation` is `none`, and no Shared DTO field may be interpreted as permission.

### 9.2 Evidence rules

- direct `Info.json` is metadata evidence only;
- `InstallManifest.json` is an observed artifact only;
- Steam API state is lifecycle/source evidence only;
- a user-approved root proves observation scope, not ownership;
- a documented destination proves a destination contract, not ownership of arbitrary existing files;
- conflicting source/path/metadata facts produce `conflicting` and block action;
- insufficient evidence produces `unknown`/`insufficient`, never an inferred owner.

## 10. Support, Validation, Availability, Lifecycle, and Race State

### 10.1 Independent axes

```ts
type SupportState = 'supported' | 'unsupported' | 'unknown' | 'not-applicable'
type ValidationState = 'valid-looking' | 'malformed' | 'unknown' | 'not-observed'
type AvailabilityState =
  | 'available'
  | 'downloading'
  | 'updating'
  | 'unavailable'
  | 'unknown'
  | 'not-observed'
type LifecycleObservation =
  | 'subscribed'
  | 'unsubscribed-residual'
  | 'deployed-observed'
  | 'residual-candidate'
  | 'unknown'
  | 'not-observed'
type ProcessRaceState =
  | 'stable'
  | 'process-running'
  | 'update-in-progress'
  | 'unstable'
  | 'unknown'
  | 'not-applicable'
```

These are orthogonal. A malformed package can be available; an unsupported `.utoc` can be stable; a valid-looking package can be downloading; an unsubscribed residual can be readable but not removable; a process-running state is a blocker, not package support.

### 10.2 Consequence rules

| State | Meaning | UI effect | Future operation effect | Severity | Fail-closed rule |
| --- | --- | --- | --- | --- | --- |
| `UNKNOWN` | evidence is insufficient | show “unknown” via message key; never blank/normal | block any operation relying on the missing fact | warning/error by scope | do not convert to empty, false, zero, or supported |
| `UNSUPPORTED` | the detector does not claim capability for this artifact/technology | show unsupported capability | block parser-dependent or mutation-dependent operation | warning | retain candidate and evidence |
| `MALFORMED` | input violates the bounded parser contract | show invalid input | block metadata-dependent classification | error | preserve bounded raw/digest and diagnostics |
| `AMBIGUOUS` | multiple candidates or interpretations remain | show ambiguity | block selection, ownership, dependency match, and winner claims | error | keep all alternatives |
| `CONTRADICTORY_EVIDENCE` | evidence records disagree | show conflict | block all future actions for the subject | error/fatal | do not choose by priority unless a reviewed policy exists |
| `NOT_OBSERVED` | this subject/field was not requested or could not be observed | show not observed where relevant | block only operations requiring it; do not imply negative fact | info/warning | preserve distinction from unknown |
| `NOT_APPLICABLE` | the state axis does not apply to the subject | omit or show not applicable | no blocker from this axis | info | never treat as available/stable |
| `DOWNLOADING` | external content is being downloaded | show unstable availability | block content-dependent operation | warning | no package read assumption |
| `UPDATING` | external content is changing | show unstable availability | block content-dependent operation | warning | require a later stable observation |
| `PROCESS_RUNNING` | target process may hold or change relevant state | show process/race blocker | block future mutation and any claim requiring a stable snapshot | error | do not race the process |

`valid-looking` means only that the bounded local contract accepted the observed shape; it is not a signed, complete, or authoritative official-schema validation result.

## 11. `Info.json` Contract

### 11.1 Observation pipeline

Stage 2-B explicitly does **not** implement a raw JSON text/byte parser. It implements validators, projections, DTOs, and mappers over synthetic parser-result records. The synthetic contract keeps these stages separate:

```text
synthetic parser-result record
  -> parse result (parsed / malformed / oversized / duplicate-key / not-observed)
  -> known-field projection
  -> bounded unknown-field preservation
  -> validation diagnostics
```

F-04 and the duplicate-key fixture variant use synthetic `malformed` and `duplicate-key` parser-result records; they do not contain raw JSON text or real file bytes. `JSON.parse` is not treated as duplicate-key detection because a standard parse loses duplicate occurrence information. A later reviewed stage may add a bounded duplicate-aware raw JSON parser with its own parser contract, input type, byte/depth/string/count limits, duplicate-key behavior, and malformed-text tests. That later parser is outside the Stage 2-B file layout.

When a later adapter is authorized, Main-internal observation may retain raw bytes, file identity, canonical observed path, byte size, and digest. The Shared DTO receives only bounded summaries, digest metadata, field presence/names/counts, and diagnostics. Raw bytes never cross the Renderer boundary.

### 11.2 Key policy

- The canonical JSON key is exactly `InstallRule`.
- `InstallRules` is not an alias and must be reported as a non-canonical/unsupported field; it must not populate `InstallRule`.
- If both keys occur, preserve both observations and emit a contradiction/malformed diagnostic; do not select one.
- The complete `Info.json` schema is `UNKNOWN`.
- Stage 2-B must not invent required or optional fields beyond the fields explicitly evidenced by Stage 1. A missing field is represented by an explicit presence variant, not `null`, an empty array, zero, or false.
- Duplicate-key, malformed, and oversized outcomes are accepted only as synthetic parser-result discriminants in Stage 2-B. Last-write-wins, first-write-wins, and silent deduplication are forbidden in the contract.
- Unknown fields are preserved in the synthetic Main-side projection as bounded JSON-safe data plus their raw-document digest summary. The Shared DTO includes bounded unknown field names/counts and an explicit truncation marker when the configured budget is exceeded; unknown data is never silently discarded.
- A later raw parser must report oversized input before unbounded allocation or recursion. Its exact limits are a later-stage parser contract, not a Stage 2-B implementation detail.
- Metadata is never ownership proof, execution policy, or deletion authority.

### 11.3 Contract shape

```ts
type InfoJsonParseResult =
  | { readonly kind: 'parsed'; readonly projection: InfoJsonProjection }
  | { readonly kind: 'malformed'; readonly diagnosticIds: readonly string[] }
  | { readonly kind: 'duplicate-key'; readonly diagnosticIds: readonly string[] }
  | { readonly kind: 'oversized'; readonly diagnosticIds: readonly string[] }
  | { readonly kind: 'not-observed' }

interface InfoJsonProjection {
  readonly packageName: FieldPresence<string>
  readonly installRule: FieldPresence<InstallRuleObservation>
  readonly unknownFieldSummary: UnknownFieldSummary
}
```

In Stage 2-B this is a synthetic parser-result record supplied by a fixture or a reviewed test helper; it is not the output of a raw-text parser. A future raw parser must satisfy a separately reviewed contract before it may produce these variants from bytes.

An absent field, an unknown field, and a field that was not observed are different `FieldPresence` variants. The projection and wire DTO never use nullable values to encode those states.

## 12. `InstallRule` Contract

`InstallRule` is read-only, opaque, and non-executable.

```ts
interface InstallRuleObservation {
  readonly sourceField: 'InstallRule'
  readonly ruleCount: number
  readonly provenance: readonly SpecificationEvidenceClass[]
  readonly entries: readonly InstallRuleEntrySummary[]
}

interface InstallRuleEntrySummary {
  readonly type: 'known-type' | 'unknown-type' | 'not-observed'
  readonly declaredServerTarget: 'true' | 'false' | 'absent' | 'unknown'
  readonly targetCount: FieldPresence<number>
  readonly rawEntryDigest: Digest
}
```

Rules:

- preserve the canonical source field and source provenance;
- retain raw/unknown rule representations in Main-internal bounded observations when available;
- separate a known summary from raw representation;
- never publish `Targets` as executable or resolved paths;
- do not infer path grammar, copy semantics, overwrite semantics, delete semantics, or array-order semantics;
- retain unknown rule types and report `INSTALL_RULE_UNSUPPORTED`;
- treat `IsServer` as a declaration on an entry, never as the sole target classifier;
- do not use names such as `ExecutableInstallRule`, `ResolvedTarget`, or `SafeTarget`;
- do not execute, preview as executable, or convert a rule into an operation plan.

## 13. `InstallManifest.json` Observation Contract

The only supported model is a **read-only observed artifact**.

| Property | Contract |
| --- | --- |
| generation/path/timing evidence | `OFFICIAL_CONFIRMED` for the documented Windows dedicated-server flow only |
| complete schema | `UNKNOWN` |
| manifest authority knowledge | `UNKNOWN` |
| ownership proof | `UNKNOWN` |
| uninstall authority | `UNKNOWN` |
| rollback authority | `UNKNOWN` |
| recovery authority | `UNKNOWN` |
| client scope | `UNKNOWN` |
| PalGuard operation authority | `none` |

The detector may retain an observed filename, bounded size, digest, target, path context, and `manifest-observed` evidence. It must not call the artifact a deployment plan, ownership proof, deletion plan, rollback record, uninstall manifest, or PalGuard-managed manifest. No field in the Shared DTO may imply any of those meanings.

## 14. Artifact Grouping

`.pak`, `.utoc`, and `.ucas` are not individual management units. The model distinguishes:

```ts
type ArtifactGroupingState =
  | 'package-associated-opaque-artifact'
  | 'loose-manual-artifact'
  | 'game-owned-candidate'
  | 'ownership-unknown-artifact'
  | 'unsupported-container-group'
  | 'incomplete-ambiguous-grouping'
```

An opaque artifact group may contain multiple related files, but a relationship is recorded only when evidence supports it. A lone `.utoc` or `.ucas` is not independently managed and does not establish Palworld IoStore support. Palworld-specific IoStore use remains `UNKNOWN`.

An empty or unavailable archive parse result is not `conflict-free`. It is unsupported, not observed, malformed, or unknown according to the actual failure. No conflict winner, effective priority, or safe reorder field exists.

## 15. Dependency Contract

Dependencies are partial declarations, not a complete resolver.

```ts
type DependencyObservationState =
  | 'declared'
  | 'duplicate-declaration'
  | 'missing-candidate'
  | 'ambiguous-candidate'
  | 'cycle-candidate'
  | 'unsupported-constraint'
  | 'incomplete-graph'
  | 'unknown'
```

The contract may retain:

- declared dependency name;
- declaration evidence and source package identity;
- duplicate declarations;
- exact candidate matches where evidence permits;
- missing/ambiguous candidates;
- cycle candidates;
- unsupported constraint representations;
- incomplete graph diagnostics.

The contract must not infer version constraints, optionality, install order, enablement, client/server synchronization, or satisfiability.

`resolved: true`, if an internal implementation ever exposes that field, has a narrow meaning: exactly one candidate identity was observed, it matches the explicit target and declaration, no duplicate/ambiguous candidate exists, the observation is stable, and no unsupported constraint remains. It means “unique observed declaration match,” not “compatible,” “enabled,” “installed,” “safe,” or “authorized.” The recommended Shared DTO uses `matchState` instead of a bare boolean to avoid this ambiguity.

## 16. Load-Order Unknowns

The following remain `UNKNOWN` and are intentionally absent from the Shared Contract:

- `ActiveModList` order semantics;
- archive mount priority;
- `InstallRule` array order semantics;
- load-before/load-after semantics;
- duplicate `PackageName` winner;
- safe runtime reorder behavior.

Forbidden Shared Contract fields include `loadOrderIndex`, `winningPackage`, `effectivePriority`, and `safeReorder`.

If an observation needs to retain the literal order seen in an input document, use a fact-only name such as `observedListPosition` or `sourceSequencePosition` and label it “observed sequence, semantic meaning unknown.” It must never be used as a priority or winner claim.

## 17. Read-only Detection Port

The following is an application-facing interface design only. It has no adapter and is not imported by the current application. `DetectionContext`, `CancellationSignal`, the request/result orchestration records, and the adapter-facing port belong under `src/application/**`; they are not Shared DTO vocabulary.

Supporting record vocabulary used by the examples below:

```ts
type KnownDigest = {
  readonly kind: 'known'
  readonly algorithm: 'sha-256'
  readonly value: string
}

type Digest =
  | KnownDigest
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

type FieldPresence<T> =
  | { readonly kind: 'present'; readonly value: T }
  | { readonly kind: 'absent' }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

type UnknownFieldSummary =
  | {
      readonly kind: 'observed'
      readonly fieldNames: readonly string[]
      readonly fieldCount: number
      readonly preservedValueCount: number
      readonly truncated: boolean
      readonly rawDocumentDigest: Digest
    }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

type InfoJsonSummary =
  | {
      readonly kind: 'observed'
      readonly parseKind: 'parsed' | 'malformed' | 'duplicate-key' | 'oversized'
      readonly packageName: FieldPresence<string>
      readonly installRule: FieldPresence<InstallRuleObservation>
      readonly unknownFields: UnknownFieldSummary
    }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

type InstallManifestObservation =
  | {
      readonly kind: 'observed-artifact'
      readonly schema: 'unknown'
      readonly manifestAuthorityKnowledge: 'unknown'
      readonly ownershipProof: 'unknown'
      readonly uninstallAuthority: 'unknown'
      readonly rollbackAuthority: 'unknown'
      readonly recoveryAuthority: 'unknown'
      readonly digest: Digest
      readonly byteSize: FieldPresence<number>
    }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

interface DetectionContextSummary {
  readonly target: TargetKind
  readonly approvedRootId: string
  readonly startedAtUtc: string
  readonly completedAtUtc?: string
}

interface ArtifactGroupObservation {
  readonly grouping: ArtifactGroupingState
  readonly memberCount: number
  readonly memberDigests: readonly Digest[]
}

interface DependencyObservation {
  readonly declaredName: string
  readonly state: DependencyObservationState
  readonly candidateObservationIds: readonly string[]
  readonly diagnosticIds: readonly string[]
}

type DiagnosticCode =
  | 'UNSUPPORTED_ARTIFACT'
  | 'MALFORMED_INFO_JSON'
  | 'DUPLICATE_JSON_KEY'
  | 'INFO_JSON_OVERSIZED'
  | 'NON_CANONICAL_INSTALL_RULE_FIELD'
  | 'PACKAGE_NAME_AMBIGUOUS'
  | 'PACKAGE_IDENTITY_COLLISION'
  | 'TARGET_MISMATCH'
  | 'OWNERSHIP_UNKNOWN'
  | 'CONTRADICTORY_EVIDENCE'
  | 'INSTALL_RULE_UNSUPPORTED'
  | 'INSTALL_RULE_SCHEMA_UNKNOWN'
  | 'INSTALL_MANIFEST_SCHEMA_UNKNOWN'
  | 'INSTALL_MANIFEST_AUTHORITY_UNKNOWN'
  | 'DEPENDENCY_UNRESOLVED'
  | 'DEPENDENCY_AMBIGUOUS'
  | 'DEPENDENCY_CONSTRAINT_UNSUPPORTED'
  | 'DEPENDENCY_CYCLE_CANDIDATE'
  | 'LOAD_ORDER_SEMANTICS_UNKNOWN'
  | 'PACKAGE_STATE_UNSTABLE'
  | 'PROCESS_STATE_UNKNOWN'
  | 'PROCESS_RUNNING'
  | 'PATH_CONTEXT_UNVALIDATED'
  | 'OBSERVATION_LIMIT_EXCEEDED'
  | 'CONTRACT_VERSION_UNSUPPORTED'
  | 'CONTRACT_DISCRIMINANT_UNKNOWN'
```

```ts
interface DetectionRequest {
  readonly requestId: string
  readonly target: TargetKind
  readonly approvedRoot: UserSuppliedPathCandidate
  readonly limits: DetectionLimits
}

interface UserSuppliedPathCandidate {
  readonly displayValue: string
  readonly source: 'user-approved-root'
}

interface DetectionLimits {
  readonly maxInputBytes: number
  readonly maxJsonDepth: number
  readonly maxPackages: number
  readonly maxDiagnostics: number
}

interface DetectionContext {
  readonly target: TargetKind
  readonly approvedRootId: string
  readonly observationStartedAtUtc: string
  readonly cancellation: CancellationSignal
}

interface CancellationSignal {
  readonly isCancellationRequested: () => boolean
}

type DetectionResult =
  | {
      readonly kind: 'complete'
      readonly context: DetectionContextSummary
      readonly packages: readonly DetectedPackageSnapshot[]
      readonly diagnostics: readonly DetectionDiagnostic[]
    }
  | {
      readonly kind: 'partial'
      readonly context: DetectionContextSummary
      readonly packages: readonly DetectedPackageSnapshot[]
      readonly diagnostics: readonly DetectionDiagnostic[]
    }
  | {
      readonly kind: 'fatal'
      readonly context: DetectionContextSummary | null
      readonly packages: readonly []
      readonly diagnostics: readonly DetectionDiagnostic[]
    }
```

Port rules:

- explicit target and an explicit user-approved root are mandatory;
- auto-discovery, Registry reads, Steam-library enumeration, SteamCMD, and process adapters are absent;
- the request has no mutation command, path-to-delete field, enable/disable field, or execution request;
- a path candidate is validated by a future Main adapter and becomes an observed value only after validation; the string itself is not authority;
- cancellation and size limits are part of the port so a later adapter cannot silently become unbounded;
- `partial` means some subjects were classified with diagnostics; it does not mean all unobserved subjects are absent;
- `fatal` means no trustworthy package result is available; it is not an empty successful scan;
- a result carries no implicit operation capability.

### 17.1 Detected package snapshot

```ts
interface DetectedPackageSnapshot {
  readonly observationId: string
  readonly identity: PackageIdentity
  readonly target: TargetKind
  readonly provenance: readonly PackageProvenance[]
  readonly technology: readonly ModTechnology[]
  readonly packageContentSnapshotDigest: Digest
  readonly infoJson: InfoJsonParseResult
  readonly installManifest: InstallManifestObservation
  readonly authority: AuthoritySummary
  readonly support: SupportState
  readonly validation: ValidationState
  readonly availability: AvailabilityState
  readonly lifecycle: LifecycleObservation
  readonly processRace: ProcessRaceState
  readonly artifacts: readonly ArtifactGroupObservation[]
  readonly dependencies: readonly DependencyObservation[]
  readonly evidenceIds: readonly EvidenceRegistryId[]
  readonly diagnosticIds: readonly string[]
}
```

This is a readonly observation snapshot, not a management object. It contains no methods and no operation capability. The `provenance` array preserves every candidate: exactly one non-contradictory candidate may map to `stable` or `observation-only`, while multiple or contradictory candidates must map to `ambiguous`; the mapper may not select one. `packageContentSnapshotDigest` is always a separate `Digest` union value and is never substituted for `stableKey`.

## 18. Shared IPC DTO

### 18.1 Envelope and bounds

The future wire contract uses a discriminated, versioned envelope:

```ts
interface DetectionResponseDto {
  readonly contract: {
    readonly name: 'palguard.read-only-detection'
    readonly version: 1
  }
  readonly outcome: 'complete' | 'partial' | 'fatal'
  readonly generatedAtUtc: string
  readonly evidenceRegistry: readonly EvidenceReferenceDto[]
  readonly result: DetectionResultDto
  readonly diagnostics: readonly DetectionDiagnosticDto[]
}

type EvidenceReferenceDto = EvidenceReference
type PackageIdentityDto = PackageIdentity
type AuthoritySummaryDto = AuthoritySummary

type DetectionResultDto =
  | {
      readonly kind: 'complete'
      readonly packages: readonly DetectedPackageDto[]
    }
  | {
      readonly kind: 'partial'
      readonly packages: readonly DetectedPackageDto[]
    }
  | {
      readonly kind: 'fatal'
      readonly packages: readonly []
    }

interface DetectedPackageDto {
  readonly observationId: string
  readonly displayReference: string
  readonly target: TargetKind
  readonly provenance: readonly PackageProvenance[]
  readonly technology: readonly ModTechnology[]
  readonly identity: PackageIdentityDto
  readonly authoritySummary: AuthoritySummaryDto
  readonly evidenceIds: readonly EvidenceRegistryId[]
  readonly state: {
    readonly support: SupportState
    readonly validation: ValidationState
    readonly availability: AvailabilityState
    readonly lifecycle: LifecycleObservation
    readonly processRace: ProcessRaceState
  }
  readonly identitySummary: {
    readonly packageName: FieldPresence<string>
    readonly workshopItemId: FieldPresence<string>
    readonly infoJsonDigest: Digest
    readonly packageContentSnapshotDigest: Digest
  }
  readonly infoJsonSummary: InfoJsonSummary
  readonly installRuleSummary: FieldPresence<InstallRuleObservation>
  readonly installManifestSummary: InstallManifestObservation
  readonly artifactGroupCount: number
  readonly dependencyCount: number
  readonly diagnosticIds: readonly string[]
}

interface DetectionDiagnosticDto {
  readonly id: string
  readonly code: DiagnosticCode
  readonly severity: DiagnosticSeverity
  readonly scope: string
  readonly subjectRef: string
  readonly evidenceIds: readonly EvidenceRegistryId[]
  readonly userMessageKey: string
  readonly technicalDetail: string
  readonly blockingEffect: DiagnosticBlockingEffect
}
```

The exact numeric budgets are Stage 2-B constants and must be tested. The contract requires bounds for package count, diagnostic count, evidence-registry entry count, strings, JSON depth, unknown-field summary size, archive/member counts, and total response size. A limit failure is a diagnostic/fatal or partial result, not silent truncation without a marker.

### 18.2 DTO rules

- values are JSON-serializable primitives, arrays, and plain records only;
- no Node `Buffer`, Electron object, class instance, function, `Date`, `Map`, `Set`, `BigInt`, or unbounded `Uint8Array`;
- raw bytes remain Main-internal; the DTO may expose digest algorithm/value and byte size;
- timestamps are ISO 8601 UTC strings with a `Z` offset;
- byte sizes are non-negative safe integers; they are not strings or floating-point measurements;
- a known digest has an algorithm and concrete value; `unknown` and `not-observed` digest variants have no value field;
- optional/present data uses a documented discriminated presence variant; `undefined`, `null` digest values, empty digests, and sentinel empty arrays are never used to encode unknown/not-observed;
- paths are display-only bounded values or opaque observation references; a DTO path is never a capability token;
- stable IDs are bounded opaque strings and are not accepted as mutation targets;
- diagnostics carry stable codes and message keys, not completed Japanese/English sentences;
- evidence IDs are accepted only when they resolve to the response `evidenceRegistry`; package and diagnostic mappings must preserve them;
- `authoritySummary`, `infoJsonSummary`, `installRuleSummary`, and `installManifestSummary` are mapped as classified values; the Renderer formats them and never recalculates authority or evidence;
- raw bytes and raw `InstallRule.Targets` never enter the DTO; rule summaries contain only bounded observation facts;
- unknown metadata fields are represented by bounded field summaries and truncation/digest markers; they are not silently discarded;
- no DTO includes `enable`, `disable`, `remove`, `delete`, `deploy`, `rollback`, `safeTarget`, `winningPackage`, or equivalent command/capability concepts.

### 18.3 Versioning

- An unknown contract name, unsupported major version, or unknown discriminant causes fail-closed rejection with `CONTRACT_VERSION_UNSUPPORTED` or `CONTRACT_DISCRIMINANT_UNKNOWN`.
- Known readers may ignore additive fields only when the envelope and discriminant are known and the ignored field cannot change safety classification.
- New enum/discriminant members are not treated as a known safe default by old Renderers; they render an “unsupported result” View Model and preserve the diagnostic.
- A response that cannot be validated within bounds is not passed to the Renderer as a partial normal result.
- Version negotiation is not a mutation authorization mechanism and is not implemented in Static Containment.

## 19. Error and Diagnostic Registry

### 19.1 Diagnostic shape

```ts
type DiagnosticSeverity = 'info' | 'warning' | 'error' | 'fatal'
type DiagnosticBlockingEffect =
  | 'none'
  | 'blocks-classification'
  | 'blocks-detection'
  | 'blocks-future-operation'

interface DetectionDiagnostic {
  readonly id: string
  readonly code: DiagnosticCode
  readonly severity: DiagnosticSeverity
  readonly scope: 'request' | 'target' | 'package' | 'artifact' | 'dependency' | 'metadata' | 'process'
  readonly subjectRef: string
  readonly evidenceIds: readonly EvidenceRegistryId[]
  readonly userMessageKey: string
  readonly technicalDetail: string
  readonly blockingEffect: DiagnosticBlockingEffect
}
```

`technicalDetail` is bounded and must not contain secrets or unbounded raw input. `userMessageKey` is resolved by the Renderer presentation layer; the domain never stores Japanese or English completion text.

### 19.2 Stable code registry

| Code | Typical trigger | Minimum effect |
| --- | --- | --- |
| `UNSUPPORTED_ARTIFACT` | artifact technology is outside detector capability | blocks classification |
| `MALFORMED_INFO_JSON` | bounded JSON parse/shape failure | blocks metadata classification |
| `DUPLICATE_JSON_KEY` | duplicate JSON key detected | blocks metadata classification |
| `INFO_JSON_OVERSIZED` | input exceeds configured limit | blocks metadata classification |
| `NON_CANONICAL_INSTALL_RULE_FIELD` | `InstallRules` used instead of `InstallRule` | blocks rule classification |
| `PACKAGE_NAME_AMBIGUOUS` | multiple candidates share a declared name | blocks identity/dependency selection |
| `PACKAGE_IDENTITY_COLLISION` | composite identity collision with differing evidence/content | blocks future operation |
| `TARGET_MISMATCH` | observed declaration/path does not match explicit target | blocks target classification |
| `OWNERSHIP_UNKNOWN` | evidence cannot identify an owner | blocks future operation |
| `CONTRADICTORY_EVIDENCE` | evidence records conflict | blocks future operation |
| `INSTALL_RULE_UNSUPPORTED` | unknown rule type/constraint | blocks rule-dependent operation |
| `INSTALL_RULE_SCHEMA_UNKNOWN` | complete rule schema is not established | blocks execution/target resolution |
| `INSTALL_MANIFEST_SCHEMA_UNKNOWN` | observed manifest has unknown schema | blocks manifest interpretation |
| `INSTALL_MANIFEST_AUTHORITY_UNKNOWN` | manifest authority is not established | blocks ownership/action claim |
| `DEPENDENCY_UNRESOLVED` | no unique candidate is observed | blocks dependency conclusion |
| `DEPENDENCY_AMBIGUOUS` | more than one candidate matches | blocks dependency selection |
| `DEPENDENCY_CONSTRAINT_UNSUPPORTED` | version/constraint semantics unavailable | blocks satisfiability claim |
| `DEPENDENCY_CYCLE_CANDIDATE` | declarations form a possible cycle | blocks resolver conclusion |
| `LOAD_ORDER_SEMANTICS_UNKNOWN` | source sequence cannot prove priority | blocks winner/reorder claim |
| `PACKAGE_STATE_UNSTABLE` | downloading/updating/unstable observation | blocks stable snapshot claim |
| `PROCESS_STATE_UNKNOWN` | process state was not observed | blocks any future mutation-dependent action |
| `PROCESS_RUNNING` | target process is running | blocks future operation |
| `PATH_CONTEXT_UNVALIDATED` | path is only a user/string candidate | blocks observation classification |
| `OBSERVATION_LIMIT_EXCEEDED` | package/diagnostic/size budget exceeded | partial or fatal result |
| `CONTRACT_VERSION_UNSUPPORTED` | unsupported contract version | blocks DTO consumption |
| `CONTRACT_DISCRIMINANT_UNKNOWN` | unknown union member | blocks DTO consumption |
```

Stage 2-B must test code stability and field completeness. Renaming a code is a contract change, not a cosmetic edit.

## 20. Serialization and Versioning Details

### 20.1 Canonical wire rules

| Concern | Rule |
| --- | --- |
| schema version | explicit integer major version in the envelope; current design version is `1` |
| timestamp | ISO 8601 UTC string, e.g. `2026-07-23T00:00:00.000Z`; no `Date` object |
| byte size | non-negative integer within the configured safe bound |
| digest | `{ kind: 'known', algorithm: 'sha-256', value: string }` or `{ kind: 'unknown' }` or `{ kind: 'not-observed' }`; no null digest value |
| absent optional field | omit from wire or use a discriminated `kind`; never depend on `undefined` surviving serialization |
| large integer | encode as bounded decimal string only if a future field cannot fit a safe integer; no direct `BigInt` |
| collections | arrays with bounded count; no `Map`/`Set` |
| raw bytes | Main-internal only; DTO receives digest/size/summary |
| unknown fields | preserve in Main; DTO summary includes names/count/truncation/digest marker |
| forward compatibility | additive known-safe fields may be ignored; unknown discriminants fail closed |
| malformed wire data | diagnostic and no normal View Model; never default to empty success |

### 20.2 Round-trip requirement

Every DTO variant used in Stage 2-B must pass encode/decode round-trip tests and a negative test for each prohibited value category. The decoded result must preserve discriminants, diagnostic codes, IDs, state axes, digest algorithm/value, timestamps, bounded summaries, and explicit unknown/not-observed distinctions.

## 21. Security and Trust Boundaries

### 21.1 Path contract

The following are different types/concepts and must not be represented by one string:

```text
UserSuppliedPathCandidate
ValidatedObservationRoot
ObservedPath
DisplayPath
OperationAuthority
```

Stage 2-A does not implement validation. A future Main adapter must address drive casing, traversal, UNC paths, symlinks, junctions, reparse points, reserved names, alternate data streams, hardlinks, and race changes before treating an observation as bounded. Canonicalization by type name alone is not a guarantee. Renderer-supplied paths are never Main authority, and a path is never the sole package identity.

### 21.2 Current static boundary

The containment test is a required regression, not a design suggestion. Stage 2-B must not import the future contracts into the current Renderer or preload in a way that reintroduces privileged code. Pure shared modules must be importable by tests without importing Electron, React, Node filesystem APIs, Steam SDKs, or network modules.

### 21.3 Untrusted metadata and external state

`Info.json`, `InstallRule`, `InstallManifest.json`, filenames, folder names, Workshop IDs, Steam status, and package names are untrusted inputs/observations. They may influence diagnostics and candidate classification only within the evidence policy. None is an execution request, write grant, ownership proof, or deletion authority.

## 22. Client / Server Difference Matrix

| Contract field | Steam client | Windows dedicated server | PalGuard rule |
| --- | --- | --- | --- |
| package root | explicit approved client root; documented Workshop layout is evidence | explicit approved server root or explicit Workshop root | no auto-discovery |
| folder identity | item-ID folder may be documented in the client layout | default server package folder may be any name | never share the folder rule |
| activation | client Mod Management/startup behavior | global enable, `ActiveModList`, restart/deployment flow | observations only |
| configuration | exact generated path/timing unknown | `PalModSettings.ini` fields documented, write semantics incomplete | no edits |
| `InstallRule.IsServer` | declaration may indicate intended server rule | declaration supports compatibility evidence | never sole target classifier |
| restart | live reload unknown | restart required for documented server deployment | process/race state separate |
| Workshop evidence | client app ID `1623730` and item ID are separate evidence values | source may be explicit/operator/server Workshop root | client item folder never generalized |
| generated manifest | scope unknown | created under documented `ManagedMods` path during restart flow | observed artifact; schema/authority unknown |
| dependencies | declaration names only | declaration names/prerequisite observations only | no sync/satisfiability guarantee |
| load order | semantics unknown | `ActiveModList` membership/order semantics unknown | no semantic order/winner field |
| ownership | Steam source may be observed, not PalGuard-owned | operator/Steam/source context may differ | axes remain separate |

## 23. Unknown / Unsupported Consequence Matrix

| Condition | Classification | Renderer message key family | Diagnostic | Future read-only effect | Future write effect |
| --- | --- | --- | --- | --- | --- |
| insufficient facts | `UNKNOWN` | `status.unknown` | `OWNERSHIP_UNKNOWN` or scoped code | retain candidate and evidence | blocked |
| unsupported container/rule | `UNSUPPORTED` | `status.unsupported` | `UNSUPPORTED_ARTIFACT` / `INSTALL_RULE_UNSUPPORTED` | show opaque candidate | blocked |
| invalid JSON | `MALFORMED` | `status.malformed` | `MALFORMED_INFO_JSON` | show bounded parse failure | blocked |
| duplicate/multiple matches | `AMBIGUOUS` | `status.ambiguous` | `PACKAGE_NAME_AMBIGUOUS` / dependency code | show all candidates | blocked |
| conflicting sources | `CONTRADICTORY_EVIDENCE` | `status.contradictory` | `CONTRADICTORY_EVIDENCE` | preserve both evidence sets | blocked |
| Steam download | `DOWNLOADING` | `status.downloading` | `PACKAGE_STATE_UNSTABLE` | no stable content claim | blocked |
| Steam update | `UPDATING` | `status.updating` | `PACKAGE_STATE_UNSTABLE` | require later observation | blocked |
| target process alive | `PROCESS_RUNNING` | `status.processRunning` | `PROCESS_RUNNING` | present race blocker | blocked |

## 24. Write Authority Matrix

Stage 2-A and Stage 2-B write permission is **NO for every row**. Planned read permission is conditional on a future explicit target and approved root; it is not current permission to access a real environment.

| Subject | Deployment context | Ownership evidence | External management | External deletion | PalGuard operation authority | Stage 2 read permission (future detector) | Stage 2 write permission |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Steam Workshop source package | `steam-source-destination` | Steam-managed only when observed | `steam` | `steam-or-platform-owner` / `unknown` | `none` | conditional, bounded metadata only | **NO** |
| official-loader deployment destination | `official-loader-destination` | loader observation is not ownership proof | `official-loader` / `operator` | `official-loader-or-operator` / `unknown` | `none` | conditional, opaque observation | **NO** |
| `InstallManifest.json` | official server generation/path evidence | `unknown` | `unknown` | `unknown` | `none` | conditional observation only | **NO** |
| `PalModSettings.ini` | loader/game configuration destination | `unknown` | `official-loader` / `operator` / `unknown` | `unknown` | `none` | conditional bounded observation only | **NO** |
| `ActiveModList` | loader/game configuration member | `unknown` | `official-loader` / `operator` / `unknown` | `unknown` | `none` | conditional bounded observation only | **NO** |
| manual PAK | `external-loader-destination` or `unknown` | `user-supplied-root-only` / `unknown` | `external-loader` / `unknown` | `external-loader-or-operator` / `unknown` | `none` | conditional opaque candidate | **NO** |
| UE4SS installation | `external-loader-destination` / `unknown` | external loader observation only | `external-loader` / `unknown` | `unknown` | `none` | conditional bounded candidate | **NO** |
| game PAK | `official-loader-destination` / `unknown` | game-owned candidate / unknown | `unknown` | `unknown` | `none` | conditional candidate only; no mutation classification | **NO** |
| unknown archive | `unknown` | `unknown` | `unknown` | `unknown` | `none` | conditional candidate only | **NO** |

The matrix intentionally does not convert an external operator's documented ability to delete a server folder into PalGuard authority.

## 25. Proposed TypeScript File Layout

Stage 2-A creates no TypeScript files. Stage 2-B should use a small pure boundary:

```text
src/shared/
  contractVersion.ts       # wire name/version and bounds
  contractConstants.ts     # shared bounds and contract constants
  jsonValue.ts             # bounded serializable/synthetic parser-result value vocabulary
  digest.ts                # known/unknown/not-observed digest union and validation
  target.ts                # TargetKind and target-specific values
  evidence.ts              # specification/runtime evidence references
  identity.ts              # composite identity components and IDs
  authority.ts             # deployment/ownership/external/PalGuard axes
  state.ts                 # independent state axes and blockers
  metadata.ts              # synthetic Info.json parser-result projection and summaries
  installRule.ts           # opaque, non-executable rule observations
  artifacts.ts             # grouped opaque artifacts
  dependencies.ts          # partial declarations
  diagnostics.ts           # stable codes and diagnostic shape
  dto.ts                    # bounded Shared IPC DTO only
  dtoValidators.ts          # runtime DTO/evidence-registry validators
  mappers.ts                # pure domain-to-DTO mappers
  index.ts                  # public runtime and type exports
src/application/
  detectionContext.ts       # DetectionContext and CancellationSignal
  readOnlyDetectionPort.ts # DetectionRequest/Result and adapter-facing port
src/main/observation/
  ...                       # future Main-only observations; no Stage 2-B filesystem adapter
tests/domain/
tests/shared-contract/
tests/fixtures/synthetic/
```

No file in `src/shared` may import from `electron`, `react`, `react-dom`, `node:fs`, `node:path`, Steam SDKs, network libraries, Renderer modules, or `src/application`. Shared contains only serializable domain vocabulary, DTOs, DTO validators, pure mappers, and contract constants. The `src/application` boundary owns `DetectionContext`, `CancellationSignal`, request/result orchestration, and the adapter-facing port. The `src/main/observation` boundary may use Node types only after a later stage authorizes an adapter.

`src/shared/index.ts` is a normal public barrel: it must export runtime DTO validators and pure mappers as well as type declarations. It must not be unconditionally implemented as a type-only export barrel.

### 25.1 TypeScript project options

| Candidate | Main/Preload/Renderer imports | duplicate compilation | DOM/Node leakage control | declaration emit | testability | migration cost | TypeScript 5.9.3 / future TS7 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A — independent `tsconfig.shared.json` | direct source imports from each existing project | shared source is checked by its own project and may be followed by importing projects; acceptable for this internal contract | strong if shared config uses only standard ES libs and empty `types` | optional declaration-only validation; no package boundary required | excellent; pure project can be tested in Node test runner | lowest; preserves Electron Vite resolution | conservative and low-risk for both versions |
| B — add `src/shared` to node/web includes | direct source imports | duplicate program ownership is explicit; higher drift risk | weak; shared code is checked inside Node and DOM programs | tied to app configs; declaration output is not a clean boundary | good but environment contamination is easier | low initially, higher as contract grows | likely works, but makes future compiler changes noisier |
| C — project references/shared package | package-like imports and emitted declarations | best if references and build order are maintained | strong | strongest; declaration boundary is explicit | good, but requires reference/build setup in tests and Vite | highest; resolver and output coordination must be designed | robust long term, but more migration surface than this stage needs |

**Recommendation: Candidate A.** Add a pure `tsconfig.shared.json` in Stage 2-B with `src/shared/**/*.ts`, `noEmit` for ordinary typecheck, ES-only libs, and no Node/DOM types. Run a separate declaration-only smoke check if declarations are needed by the test harness. Keep the current `tsconfig.node.json` and `tsconfig.web.json` changes minimal: import the source contracts normally, and do not add shared files to the Renderer environment by broad glob. Candidate C should be reconsidered only when the shared contract becomes a separately published package or declaration consumers require it. This recommendation minimizes migration cost, avoids project-reference/Vite resolution work, and still gives an independent environment-leakage check under TypeScript 5.9.3 and a straightforward future TypeScript 7 migration.

## 26. Stage 2-B Implementation Plan

Stage 2-B is pure contract implementation, not detector integration.

### 26.1 Implementation order

1. Add `src/shared` modules, the `src/application` port/context modules, and the recommended pure shared TypeScript project configuration.
2. Implement literal unions and readonly records for target, provenance, technology, identity, authority, state, diagnostics, and bounds.
3. Implement validation and projection over synthetic `Info.json` parser-result records. Do not implement a raw JSON text/byte parser or call `JSON.parse` for duplicate detection; represent malformed and duplicate-key outcomes as synthetic records.
4. Implement opaque `InstallRule` summaries with canonical `InstallRule` handling and rejection of `InstallRules` as an alias.
5. Implement manifest observation, artifact grouping, partial dependency declarations, and observation-only sequence facts.
6. Implement Domain-to-DTO mappers. The mapper must preserve authority summaries, evidence IDs, identity discriminants, and all presence variants while removing raw bytes, Node/Electron objects, class instances, functions, arbitrary path authority, and completed UI messages.
7. Implement DTO validation and serialization round trips with fail-closed handling for version/discriminant/limit failures.
8. Keep the current application in Static Containment; do not import the new contracts into `src/main`, `src/preload`, or `src/renderer` during this stage.

### 26.2 Planned tests

| Test group | Required assertions |
| --- | --- |
| unit types/constructors | readonly discriminants, explicit target, no default/implicit target |
| error code tests | every registry code is stable, scoped, and maps to a message key/blocking effect |
| serialization round trip | every DTO union variant survives encode/decode with timestamps, digests, IDs, states, summaries, and diagnostics |
| exhaustive union tests | compile-time exhaustiveness for state, diagnostic, artifact, and result discriminants |
| unknown-field preservation | synthetic unknown fields survive projection; DTO emits an explicit observed/unknown/not-observed summary with bounded names/count/digest/truncation marker |
| absence-safe union tests | known/unknown/not-observed digests and presence summaries reject null/empty/zero/false sentinel encodings |
| evidence registry integrity | every package/diagnostic evidence ID resolves to exactly one bounded registry entry; every variant is exhaustive |
| authority mapping | deployment context, ownership evidence, external authorities, and PalGuard `none` survive mapping; Renderer performs no recomputation |
| identity union tests | stable/observation-only/ambiguous variants enforce anchors, preserve candidates/diagnostic IDs, and keep content snapshot digest separate |
| duplicate-key fixture tests | synthetic duplicate-key records reject classification; no first/last-write behavior is implemented in Stage 2-B |
| canonical field tests | `InstallRule` accepted; `InstallRules` never aliases it; both keys produce contradiction/malformed diagnostics |
| client/server separation | client item-ID convention never classifies server folders; server arbitrary folder name never becomes client item identity; target mismatch blocks |
| PackageName collision tests | duplicate names produce separate snapshots and ambiguity; no winner/merge |
| InstallRule non-execution tests | targets remain opaque; no filesystem/path operation is called; unknown types remain unsupported |
| bounded-input tests | synthetic parser-result and DTO bounds fail closed and do not produce empty success |
| Electron/React import prohibition | static scan or TypeScript project check rejects forbidden imports from `src/shared` |
| containment regression | `npm.cmd run test:containment` remains 8/8 PASS after pure files are added |
| no-adapter proof | Stage 2-B module graph contains no filesystem, Steam, process, network, or IPC adapter |
| partial/fatal result tests | partial retains trustworthy packages and diagnostics; fatal has no package result and is not an empty complete result |
| race-state tests | downloading/updating/process-running/unknown are independent and block future actions |

### 26.3 Explicit Stage 2-B prohibitions

The implementation plan must fail review if it contains:

- real filesystem scanning or a filesystem adapter;
- Steam library/Registry/API/SteamCMD discovery or adapter;
- IPC handler or preload bridge publication;
- Renderer integration;
- write, rename, move, delete, enable, disable, deploy, rollback, recovery, or configuration editing;
- `InstallRule` execution or path resolution;
- PAK or IoStore parsing;
- an `any` type or `@ts-ignore` escape;
- a `PackageName`-only key;
- a raw JSON text/byte parser or duplicate-key detection via `JSON.parse`;
- a boolean that collapses an unknown/unsupported/malformed/ambiguous state;
- raw bytes or operation authority in the DTO.

## 27. Open Questions

These are intentionally preserved as unknowns rather than guessed:

1. The complete `Info.json` schema, encoding rules, signature/authenticity model, and official duplicate-key behavior.
2. The complete `InstallRule` type and target grammar, including copy/overwrite/order semantics.
3. Palworld 1.0 official MOD use of IoStore and the package relationship of `.utoc`/`.ucas`.
4. Client generated configuration path/timing and live reload semantics.
5. `InstallManifest.json` schema, authority, completeness, ownership, uninstall, rollback, recovery, and client scope.
6. `PalModSettings.ini` encoding, comments, duplicates, ordering, locking, atomicity, and concurrent-write behavior.
7. `ActiveModList` order semantics, duplicate handling, and dependency insertion behavior.
8. Dependency version constraints, optionality, cycle handling, and client/server synchronization.
9. A stable cross-install identity for manually copied content without a signed source identity.
10. The exact future path-validation and reparse-point policy for a Main-owned approved root.

None of these open questions blocks implementation of the pure fail-closed contracts. Each blocks a stronger capability claim or any mutation.

## 28. Gate Decision

**Decision: `GO_IMPLEMENT_READ_ONLY_CONTRACTS`**

Rationale:

- provenance and MOD technology are separate;
- specification evidence and runtime observation evidence are separate;
- client and Windows dedicated-server targets have separate roots, folder identity, activation, configuration, restart, Workshop, and manifest contracts;
- identity is composite and collision-preserving;
- deployment, ownership, management, and deletion axes are separate;
- support, validation, availability, lifecycle, and process race states are independent;
- `UNKNOWN`, `UNSUPPORTED`, `MALFORMED`, `AMBIGUOUS`, `CONTRADICTORY_EVIDENCE`, `NOT_OBSERVED`, and `NOT_APPLICABLE` remain first-class;
- `Info.json` is untrusted, `InstallRule` is opaque/non-executable, and `InstallManifest.json` is observation-only with unknown schema/authority;
- `.pak`, `.utoc`, and `.ucas` are grouped opaque artifacts rather than individual management units;
- dependency and load-order contracts do not claim resolution, satisfiability, winner, or priority;
- future DTOs are versioned, bounded, serializable, and free of raw bytes and operation authority;
- Stage 2-B file and test targets are concrete;
- no filesystem, Steam, IPC, Renderer, mutation, or archive implementation is authorized;
- Static Containment remains the current runtime state.

The next gate is not a filesystem implementation. It is review and verification of the pure contracts and synthetic tests described in Section 26.

## Appendix A — Stage 1 Proposal Correction Matrix

| Original concept | Problem | Decision | Replacement design | Compatibility impact |
| --- | --- | --- | --- | --- |
| `ModSource` | mixed acquisition provenance, technology, and sometimes target | do not reuse as one union | `PackageProvenance` + readonly `ModTechnology[]` + mandatory `TargetKind` | Stage 2-B names and maps are new; no runtime compatibility is required in Static Containment |
| `EvidenceLevel` | specification evidence and observed user-environment facts were mixed | split the evidence spaces | `SpecificationEvidenceClass` plus `RuntimeObservationEvidence` and `EvidenceReference[]` | callers must state whether a fact is a source claim or a runtime observation |
| `OwnershipState` | `managed`, `externally-managed`, and `game-owned` could be read as PalGuard authority | never use one ownership union for all meanings | `DeploymentContext`, `OwnershipEvidenceState`, `ExternalManagementAuthority`, `ExternalDeletionAuthority`, `PalGuardOperationAuthority` | any future action code must consume explicit axes and still default PalGuard operation authority to `none` |
| `PackageState` | support, malformed input, downloading, residual lifecycle, and process race are different facts | split into independent axes | `SupportState`, `ValidationState`, `AvailabilityState`, `LifecycleObservation`, `ProcessRaceState` | UI and tests must not rely on one mutually exclusive package state |
| `ModPackageSnapshot` | path, package name, ownership, and state were colocated without bounded DTO rules | retain snapshot concept but make it observation-only | `DetectedPackageSnapshot` with composite identity, evidence, authority axes, independent states, diagnostics, and opaque artifacts | no mutation method or authority is added |
| `UnknownInstallRule` | `raw: unknown` alone does not specify trust boundary or safe DTO handling | preserve raw only Main-internally and summarize safely | `InstallRuleObservation` + `InstallRuleEntrySummary` + bounded raw digest/unknown representation | no executable/resolved-target type exists |
| `OfficialInstallRuleSet` | name could imply official completeness and its provenance could be collapsed | do not model a complete official rule set | canonical `InstallRule` observation with explicit provenance and unknown schema | `InstallRules` prose remains a source note, never a JSON alias |

The old proposal is therefore a source design to audit, not a compatibility contract to copy. Any future implementation that recreates its conflated axes fails the Stage 2-B gate.
