# Stage 2-OSS-B1 — Palworld Detection Knowledge Contract

- Project: `NaN-De-NaN/PalGuard`
- Stage: `Stage 2-OSS-B1 — PALWORLD DETECTION KNOWLEDGE CONTRACT`
- Mode: `AUDIT / DESIGN / RESEARCH_ONLY / DOC_ONLY`
- Inspected: 2026-08-15 (Asia/Tokyo)
- Primary target: Windows 11 x64 / Palworld Steam client / Read-only Diagnostic
- Static Containment: `ACTIVE`

## 1. Result

`GO_DETECTION_CONTRACT`

PalGuard may map bounded observations into technology candidates without claiming that a MOD is loaded, compatible, safe, owned, or conflict-free. The contract is:

```text
Artifact
  -> bounded observation in an approved target context
  -> evidence record and correlation
  -> technology candidate
  -> existing support / validation / diagnostic axes
  -> user-visible bounded diagnostic
```

The MVP claim does not require a deep PAK or IoStore parser. Official Workshop metadata and package layout can establish officially specified technology declarations; manual PAK, manual LogicMods, UE4SS, and PalSchema artifacts can be retained as explicit candidates from correlated static evidence. Deep PAK mount/list evidence would improve manual LogicMods classification, but BFV does not make it mandatory for the initial read-only candidate contract.

Next-stage recommendations, without authorization:

- Stage 2-OSS-B2: `DEFER_REPAK`; reconsider only for a named diagnostic that must distinguish a manual LogicMod from an ordinary PAK beyond candidate level.
- Stage 2-OSS-B3: `POST_MVP`; no official Palworld IoStore MOD support or MVP diagnostic gap was established.
- Stage 2-OSS-B4: `GO_LOADER_DIAGNOSTICS`; static layout, lineage, prerequisite, duplicate, missing, outdated-or-unverified diagnostics are contractually useful and need no loader execution.

## 2. Stage Contract

### Requested outcome

Fix what evidence is sufficient for PalGuard to make a bounded read-only detection claim for the primary MVP target.

### Acceptance contract

This document must:

1. cover Official Workshop packages, `Info.json`, manual PAK, LogicMods, UE4SS Lua, UE4SS native/C++, PalSchema, mixed packages, and IoStore;
2. separate necessary, supporting, insufficient, and contradictory evidence;
3. preserve Steam-client and dedicated-server applicability;
4. map decisions to existing PalGuard Domain axes;
5. decide parser necessity under BFV;
6. preserve ownership, authority, conflict, and containment boundaries;
7. record current sources and revisions; and
8. receive independent review with `BLOCKER: 0` and `HIGH: 0`.

### Non-scope

No scanner, adapter, parser, schema, Electron, IPC, Preload, Renderer, dependency, package installation, external repository checkout, native execution, loader execution, MOD execution, archive extraction, real Palworld/Steam scan, or mutation is part of this Stage.

## 3. Repository Baseline

```text
Branch: feature/stage2cne-k-p2-handle-enumeration-e2e
HEAD: 68a926e948cbcca26a7215c8dc1a11b256746af8
HEAD subject: docs: record Stage 2-OSS-A ecosystem audit
Stage 2-OSS-A committed prerequisite: PASS
Working tree baseline: DIRTY / pre-existing active Native-track work
```

The baseline contained pre-existing changes to `AGENTS.md`, `PALGUARD_CURRENT_STATE.md`, Native prototype source/lab files, containment tests, audits, contracts, patches, and related untracked files. This Stage does not reset, clean, stash, restore, or modify that state.

Repository facts used by this contract:

- `docs/architecture/READ_ONLY_DOMAIN_MODEL_AND_SHARED_CONTRACT.md` and `src/shared/**` already separate target, provenance, technology, evidence, support, validation, availability, lifecycle, process race, diagnostics, ownership, and authority.
- `src/shared/target.ts` has technologies `pak`, `ue4ss-core`, `lua`, `logic-mod`, `palschema-dependent`, and `unknown`.
- `src/shared/state.ts` has independent support and validation axes rather than one package-result enum.
- `src/shared/diagnostics.ts` already contains `UNSUPPORTED_ARTIFACT`, `MALFORMED_INFO_JSON`, `PACKAGE_NAME_AMBIGUOUS`, `CONTRADICTORY_EVIDENCE`, prerequisite/dependency diagnostics, and observation-failure diagnostics.
- `PackageName`, path, metadata, and artifact grouping are already explicitly separated from ownership and PalGuard operation authority.
- Stage 2-OSS-A is the committed upstream intake baseline, but its moving revisions were reverified rather than assumed current.

`PALGUARD_CURRENT_STATE.md` is intentionally not changed because it contains the active Native track and has pre-existing user changes. Result: `CURRENT_STATE_NOT_UPDATED_TO_AVOID_OVERWRITING_ACTIVE_NATIVE_TRACK`.

## 4. Source / Freshness Record

All external sources below were inspected or revision-checked on 2026-08-15. A moving page or branch is not treated as immutable merely because it is called “current” or “latest.”

| Source | Scope / location | Version or revision inspected | Freshness result | Evidence class |
| --- | --- | --- | --- | --- |
| [Pocketpair PalworldModUploader](https://github.com/pocketpairjp/PalworldModUploader) | `docs/en/01-General.md`, `02-Package.md`, `03-ModUploader.md`, `04-Tech.md` | `main` `ebdf1dae73cc766a9dbdad2ea95c8fd36bb7cc17`; uploader release `v0.3.0`; loader docs describe Palworld v0.7 | HEAD unchanged from Stage A; reverified by `git ls-remote` | `OFFICIAL_CONFIRMED` / `TOOL_REPOSITORY_CONFIRMED` within file scope |
| [Pocketpair dedicated-server MOD guide](https://docs.palworldgame.com/settings-and-operation/mod/) | server Workshop, settings, restart/deployment paths | live guide version `1.0.3` | moving page inspected; server-only unless an independent client source agrees | `OFFICIAL_CONFIRMED`, server scope |
| [Steam Palworld Workshop](https://steamcommunity.com/app/1623730/workshop/) | Workshop availability for app `1623730` | live page | moving page inspected | official platform context, not package validation |
| [Nexus-Mods/game-palworld](https://github.com/Nexus-Mods/game-palworld/tree/16850505152c67b0a4322a4c1ae4cdb5fd69d9e5) | `README.md`, `src/modTypes.ts`, `src/installers.ts`, `src/common.ts`, `src/unrealPakParser.ts` | `main` `16850505152c67b0a4322a4c1ae4cdb5fd69d9e5`; Nexus extension `0.5.0` | HEAD unchanged; repository `package.json` version `0.3.0` conflicts with Nexus/changelog `0.5.0` | `REPOSITORY_CONFIRMED` implementation behavior only |
| [UE4SS-RE/RE-UE4SS](https://github.com/UE4SS-RE/RE-UE4SS/tree/4063b982757d022e3c25230d902884c13fbc49f9) | README, installation, Lua and C++ mod guides | `main` `4063b982757d022e3c25230d902884c13fbc49f9`; stable `v3.0.1` remains a separate older release line | HEAD advanced from Stage A `1c1a149...` | canonical upstream, generic UE4SS scope |
| [Okaetsu/RE-UE4SS](https://github.com/Okaetsu/RE-UE4SS/tree/662df91503379fc383bc745f7ade795d7b2ca215) | Palworld-specific fork / `experimental-palworld` | `main` `662df91503379fc383bc745f7ade795d7b2ca215`; moving release identifies its own build commit | HEAD unchanged; moving asset identity remains revision-sensitive | Palworld ecosystem implementation evidence |
| [Okaetsu/PalSchema](https://github.com/Okaetsu/PalSchema/tree/1bbf638f6ae7fcf3dab220db984f29c328480520) | repository, release, installation and getting-started docs | `main` `1bbf638f6ae7fcf3dab220db984f29c328480520`; release `0.6.1` commit `75137ef...` | HEAD advanced from Stage A `f11945b...`; release 0.6.1 still pins a UE4SS relation | canonical PalSchema upstream |
| [PalSchema installation](https://okaetsu.github.io/PalSchema/docs/installation) and [getting started](https://okaetsu.github.io/PalSchema/docs/gettingstarted) | manual layouts, Palworld fork prerequisite, `MemberVariableLayout.ini`, mod folders | pages last updated 2026-07-09; docs label `0.6.0` while release is `0.6.1` | moving docs inspected; version contradiction retained | upstream documentation |
| [repak](https://github.com/trumank/repak/tree/355b5f62f51959c7cc6dd5a51708646ef483065d) | possible PAK `info`/`list` feasibility only | `main` `355b5f62f51959c7cc6dd5a51708646ef483065d`; release `v0.2.3` | HEAD unchanged; no execution | parser candidate evidence, not adopted |
| [retoc](https://github.com/trumank/retoc/tree/885a8dae740cb1ce1e41ff2e74f67f9f0c118237) | possible IoStore `info`/`list` feasibility only | `main` `885a8dae740cb1ce1e41ff2e74f67f9f0c118237`; release `v0.1.5` | HEAD unchanged; no execution | parser candidate evidence, not adopted |

Repository sources were inspected at the live baseline. Stage 2-OSS-A and the earlier official-spec audit remain historical evidence; this document records any new moving revision rather than replacing history.

Claim-scoped source identifiers used below:

| Source ID | Scope |
| --- | --- |
| `OFF-UPLOADER-CLIENT-SERVER` | Pocketpair uploader/general/technical documents: official loader platform list, five technology declarations, client/server rules and destination table |
| `OFF-SERVER-ONLY` | Pocketpair dedicated-server guide: server source layout, settings, restart/deployment and manifest behavior only |
| `STEAM-APP-CONTEXT` | Steam app `1623730` Workshop availability/context only; not package provenance proof |
| `IMPL-VORTEX` | Vortex observed implementation semantics; never official support |
| `UPSTREAM-UE4SS-GENERIC` | canonical UE4SS generic layout and Lua/C++ conventions; not Palworld compatibility proof |
| `UPSTREAM-UE4SS-PALWORLD` | Okaetsu Palworld fork lineage/layout evidence; not Pocketpair specification |
| `UPSTREAM-PALSCHEMA` | PalSchema layout, release and prerequisite evidence; not Pocketpair specification |

A source ID scopes a specification/implementation claim. It is not a substitute for a future runtime evidence record about a particular observed package.

## 5. Target Applicability

| Target | Contract status | Rules usable here | Rules not imported |
| --- | --- | --- | --- |
| Windows 11 x64 / Steam client | `PRIMARY_MVP_TARGET` | official loader five-type support, Steam app `1623730` Workshop context, client package metadata, client install-rule declarations, official client destination table | server `Mods/Workshop` arbitrary-folder rule, server restart deployment, `ManagedMods`, server `ActiveModList` operation |
| Windows dedicated server | `RESEARCH_EVIDENCE_ONLY` in B1 | server guide paths, `IsServer: true`, restart/deployment and manifest observations | no automatic promotion into Steam-client behavior |
| WinGDK / Game Pass | `NOT_APPLICABLE` to MVP | may explain ecosystem path variance only | Vortex support does not prove official loader support |
| Linux/Wine/non-Windows | `NOT_APPLICABLE` to MVP | none | community ports and layouts do not expand support |

An `IsServer: true` rule is a declared server rule. Its absence or presence does not identify the current target by itself. A package with only server-declared rules has no observed client rule; PalGuard reports client applicability `UNKNOWN` or target mismatch evidence, not a global incompatibility claim.

## 6. Official Specification Baseline

### Official Evidence

- Pocketpair documents the official loader for Windows Steam and Windows dedicated server.
- The supported official technology classes are Paks, Lua via UE4SS, LogicMods via UE4SS, UE4SS core, and PalSchema-dependent mods.
- A client Workshop package uses a package directory under Steam Workshop app `1623730` and a root-level `Info.json`; the package folder normally corresponds to the Workshop item ID.
- `PackageName` is declared loader metadata, may collide across Workshop items, and has nondeterministic winner behavior when duplicated.
- Documented metadata includes `ModName`, `PackageName`, `Thumbnail`, `Version`, `DebugMode`, `MinRevision`, `Author`, `Dependencies`, `Tags`, and singular `InstallRule`.
- The uploader checks readable JSON, a non-empty alphanumeric `PackageName`, at least one `InstallRule`, and `Type`/`Targets` on each rule. This proves an uploader authoring contract, not every runtime loader rejection behavior.
- Official install types map to `Mods\NativeMods\UE4SS`, its `Mods` descendants, `Pal\Content\Paks\LogicMods`, and `Pal\Content\Paks\~WorkshopMods`.
- `Dependencies` is an array of declared `PackageName` strings; no complete resolver, version constraint, optionality, or ordering contract is documented.

### Implementation Evidence

- Vortex distinguishes ordinary PAK, LogicMods, UE4SS Lua, UE4SS native/C++, PalSchema, and mixed packages using archive and layout signals.
- UE4SS documents Lua `Mods/<name>/scripts/main.lua`, C++ `Mods/<name>/dlls/main.dll` or a name-matched DLL, and `mods.txt`/`enabled.txt` intended state.
- PalSchema documents a UE4SS `Mods/PalSchema` core with `dlls`, `mods`, `schemas`, configuration and data-category folders, plus a Palworld-specific UE4SS lineage requirement.

### Inference

Static correlation can establish that artifacts fit a documented technology shape. It cannot establish that a loader ran, a package is compatible, a native DLL is benign, a dependency is satisfied, or the game will remain safe.

### PalGuard Contract Decision

Official metadata and layout have priority for official Workshop claims. Ecosystem layouts may support manual/external-loader candidates only. Contradictions are retained with provenance and never normalized into one “correct” path.

Confidence: high for the scoped official declarations; medium for layout-only manual candidates; low/unknown for runtime compatibility.

Target applicability: Windows Steam client unless a row explicitly says server-only.

## 7. Detection Principles

1. PalGuard detects evidence, not truth from a filename.
2. `E0` presence never becomes ownership, support, compatibility, or delete authority.
3. Every runtime claim binds to explicit target, provenance, observation context, and at least one resolved evidence reference. The current validators do not yet enforce a non-empty evidence list; Section 20 therefore gates future implementation.
4. Official Workshop, manual install, and external-loader observations are separate provenance candidates.
5. A declared technology in valid `Info.json` is metadata evidence; correlated package artifacts strengthen it.
6. Path and folder names provide context only after approved-root and object-identity validation by a future authorized observation boundary.
7. Parser failure, unsupported format, malformed format, no observation, and empty result remain different outcomes.
8. Mixed evidence preserves every supported candidate and emits ambiguity; no precedence heuristic chooses one.
9. A DLL, Lua script, MOD, UE4SS, or PalSchema component is never loaded or executed for detection.
10. “Observed,” “candidate,” “supported by specification,” and “runtime compatible” are different claims.

## 8. Evidence Levels

| Level | Meaning | Examples | Permitted result |
| --- | --- | --- | --- |
| `E0 — Candidate Presence` | one weak observable in an approved context | extension, directory name, expected relative location, expected companion filename | retain candidate only; never a strong classification alone |
| `E1 — Structural Evidence` | bounded structure or metadata is accepted | bounded valid JSON projection, expected companion structure, pair completeness, recognized UE4SS/PalSchema folder shape | structurally observed candidate; compatibility remains unknown |
| `E2 — Correlated Evidence` | independent observations agree | official package root + `Info.json` + matching `InstallRule.Type` + expected package member; Lua layout + loader candidate | technology candidate with stated official/manual ceiling |
| `E3 — Deep Format Evidence` | bounded parser recognizes container/mount/index facts | PAK version/index/mount/list; IoStore container metadata | parser-derived format claim only; no ownership, compatibility, winner, or safety |

Evidence from a lower level is not discarded when a higher level exists. A contradiction at any level caps the result at `AMBIGUOUS`, `CONTRADICTORY_EVIDENCE`, `MALFORMED`, `UNSUPPORTED`, or `UNKNOWN` as applicable.

## 9. Workshop / `Info.json` Contract

### Candidate and stronger evidence

- `E0`: a child directory exists beneath an approved Steam Workshop app `1623730` observation root. This is Workshop-shaped path context only.
- `E1`: root-level `Info.json` is observed and a future bounded duplicate-aware parser yields a valid-looking projection. This remains an official-loader-shaped package candidate.
- `E2`: an independently observed Steam Workshop item/source identity, root context, root-level metadata, declared `PackageName`, at least one structurally accepted `InstallRule`, and correlated package members agree. Only this level may support `official-workshop` provenance.

The package directory name/Workshop item ID, `PackageName`, metadata digest, target, provenance, and observation root remain independent identity components.

### Field semantics

| Field / observation | What it proves | What it does not prove |
| --- | --- | --- |
| root-level `Info.json` | official-loader-shaped package metadata candidate at the observed location | official Workshop provenance, ownership, subscription, enablement, successful load |
| `PackageName` | declared loader key/name in this metadata | global uniqueness, stable primary identity, winner, ownership, deletion authority |
| `InstallRule` | declared rule array using the canonical singular key | safe/executable targets, completed deployment, compatibility |
| `Type` | declared official technology/install class when recognized | actual artifact type or successful load without correlation |
| `Targets` | untrusted declared relative members | safe path, resolved destination, copy/delete/overwrite authority |
| `IsServer: true` | declared server-specific rule | client target identity, client incompatibility, server runtime success |
| `Dependencies` | declared package-name relationships | unique resolution, version satisfaction, ordering, optionality, enablement |
| `MinRevision` | declared minimum revision for comparison with independently observed target revision | full forward/backward compatibility |
| `Version` | opaque string used by documented loader update comparison | semantic version ordering, binary build identity |

### Missing, malformed, ambiguous, contradictory

- unreadable JSON, duplicate keys, oversized bounded input, or invalid top-level shape maps to existing malformed/observation diagnostics;
- a valid JSON object missing uploader-required authoring fields is structurally incomplete for the official-format ceiling, but uploader behavior must not be presented as a complete runtime rejection specification;
- `InstallRules` is not an alias for singular `InstallRule`; both keys together are contradictory evidence;
- unknown `InstallRule.Type` remains unsupported/unknown and is preserved;
- duplicate `PackageName` observations emit `PACKAGE_NAME_AMBIGUOUS` and no winner;
- package outside the official Workshop context is manual/external/unknown provenance, even if its metadata resembles `Info.json`;
- absence of `Dependencies` is field absence, not proof of a complete dependency-free graph.

Safe diagnostic ceiling without independent Steam item/source identity: “official-loader-shaped package structure observed.” With E2 source identity correlation, PalGuard may report an evidence-backed official Workshop provenance candidate. Static metadata never proves enabled, loaded, compatible, safe, or owned.

## 10. Manual PAK Contract

| Bounded term | Minimum evidence | Result meaning |
| --- | --- | --- |
| `POSSIBLE_PAK` | `E0`: `.pak` candidate in an approved Palworld observation context | possible PAK artifact; extension and path are insufficient for format or MOD truth |
| `PAK_RECOGNIZED` | `E3`: bounded parser recognizes a supported PAK container/version/index contract | recognized PAK format only |
| `PALWORLD_PAK_CANDIDATE` | either `E2` official package correlation (`Info.json` Paks rule + package member), or recognized PAK plus approved Palworld context and relevant layout | bounded Palworld PAK technology candidate, not compatibility or ownership |
| `MALFORMED_PAK` | a parser first recognizes the expected format family and then reports a bounded structural violation/truncation | malformed container; never infer from generic tool failure |
| `UNSUPPORTED_PAK` | recognized version/compression/encryption/feature lies outside declared parser capability | known capability absence; preserve candidate and evidence |

Parser timeout, crash, non-machine-readable output, output-limit breach, access denial, and generic nonzero exit are `UNKNOWN`/parser failure evidence, not `MALFORMED_PAK` or `UNSUPPORTED_PAK` unless the parser contract makes that distinction explicitly.

The current Shared Contract has no parser-failure result discriminant or diagnostic code. Consequently `PAK_RECOGNIZED`, `MALFORMED_PAK`, `UNSUPPORTED_PAK`, and parser failure in this section are future knowledge-contract outcomes only; current product DTOs may not emit them. Any future B2/integration Stage must first add and review distinct `recognized`, `malformed`, `unsupported`, `failed`, `not-observed`, and bounded-limit outcomes. Until then PAK observations remain candidate/`unknown` plus existing artifact evidence.

Mount information and package contents are not necessary for an initial `PALWORLD_PAK_CANDIDATE` when official metadata/package correlation exists. They are needed only to elevate an unlabelled manual PAK or distinguish its internal LogicMods semantics beyond candidate level.

## 11. LogicMods Contract

### Official Evidence

Pocketpair lists LogicMods as an official UE4SS-backed type and documents official deployment to `Pal\Content\Paks\LogicMods`.

### Implementation Evidence

Vortex uses PAK mount/list evidence for Blueprint/Logic classification and falls back to an archive path containing `LogicMods`. Current source still parses Blueprint candidates while ordinary-Pak parser detection is commented out. Therefore Vortex behavior is evidence of a practical heuristic, not a universal specification.

### Inference

An official Workshop package with valid `Info.json`, a recognized `LogicMods` rule, and a correlated package member can reach an officially specified structural candidate without PAK parsing. A loose manual `.pak` under `LogicMods` remains a manual LogicMods candidate unless deep mount/list evidence supports the internal relationship.

### PalGuard Contract Decision

- layout alone: `E0`, insufficient for strong manual classification;
- valid official metadata + expected package structure: `E2`, official-format LogicMods candidate;
- bounded PAK mount/list evidence supporting LogicMods: `E3`, stronger manual classification;
- parser failure or mount ambiguity: preserve `logic-mod` plus `pak` candidates or `unknown`, never default to ordinary PAK;
- path under `LogicMods` never proves load, compatibility, ownership, or a conflict winner.

Confidence: high for official type/destination; medium for Vortex-derived manual semantics; unknown for runtime behavior.

Target applicability: Steam client for official client rules; server only when server rules and server context are independently present.

## 12. UE4SS Lua Contract

Candidate evidence includes:

- official Workshop `InstallRule.Type = Lua` plus bounded package structure;
- UE4SS `Mods/<name>/Scripts/main.lua` or case-tolerant `scripts/main.lua` within a correlated UE4SS working-directory candidate;
- a bounded `mods.txt` entry or `enabled.txt` as intended-state evidence only;
- expected official path under `Mods\NativeMods\UE4SS\Mods\{PackageName}` for official-loader provenance.

`.lua`, `main.lua`, a `Scripts` folder, or a `Mods` folder alone is insufficient. Lua candidate evidence without a correlated UE4SS core candidate emits a missing-prerequisite diagnostic. A stale log, `mods.txt` value, or `enabled.txt` cannot prove the script loaded. No Lua is executed or syntax-checked in B1.

Multiple official/manual loader roots, conflicting registration, missing script entry point, or mixed native/Lua contents are retained as ambiguity/contradiction. The result ceiling is structurally observed `lua` technology candidate; current runtime compatibility remains `unknown`.

## 13. UE4SS Native Contract

Canonical UE4SS documents `Mods/<name>/dlls/main.dll` or a name-matched mod DLL, plus `mods.txt` or `enabled.txt` intended state. Official Workshop UE4SS-core declarations and official `Mods\NativeMods\UE4SS` layout provide a separate official-loader provenance.

All DLLs and proxy candidates are hostile input. PalGuard may observe only bounded path, size, digest, file identity, layout, and source/version evidence under a future approved observation boundary. It must not load a DLL, call exports, inject, reflectively inspect, repair, move, rename, quarantine, or delete it.

Layout can establish only:

- UE4SS core candidate;
- UE4SS native/C++ mod candidate;
- proxy present/core missing candidate;
- expected root/mods directory missing candidate;
- multiple loader layouts or Workshop/manual loader coexistence;
- lineage/build unknown or outdated-or-unverified candidate.

Filename `UE4SS.dll`, `dwmapi.dll`, `xinput1_3.dll`, or `main.dll` alone is insufficient. A binary version/resource parser is not required for the MVP candidate contract; even a parsed version would not establish compatibility or benign behavior.

The current `ModTechnology` union has no `ue4ss-native` value. Therefore a native/C++ artifact must map to technology `unknown` plus bounded artifact/layout evidence and diagnostics in the current Domain; it must not be mislabeled `ue4ss-core`. A future B4 implementation must close the documented Domain gap before emitting a distinct native technology value.

## 14. PalSchema Contract

### Official Evidence

Pocketpair lists PalSchema-dependent packages and maps them beneath the official UE4SS/PalSchema hierarchy. The PalSchema core has the reserved declared `PackageName` relationship documented by the uploader technical guide.

### Upstream implementation evidence

PalSchema is an executable UE4SS native runtime, not a static schema parser for PalGuard. Upstream documents a `PalSchema` folder with `dlls`, `mods`, `schemas`, configuration and data-category folders. Release `0.6.1` records a specific UE4SS update relation, while the moving documentation labels `0.6.0`. Upstream also requires the Palworld-specific UE4SS fork and `MemberVariableLayout.ini`; generic “latest UE4SS” is not proof of compatibility.

### Contract decision

- official package declaration plus correlated target structure: officially specified PalSchema-dependent candidate;
- manual `UE4SS/Mods/PalSchema` core shape plus recognized data folders and `.json`/`.jsonc` members: structural PalSchema candidate;
- dependent data package without PalSchema core/UE4SS lineage: missing prerequisite;
- core without expected `dlls`/`mods`/schema structure: incomplete/ambiguous;
- generic canonical UE4SS, missing/unverified `MemberVariableLayout.ini`, or unknown release relation: compatibility `unknown`, not automatic incompatibility;
- PalSchema/UE4SS release or doc mismatch: preserve source/version evidence and emit outdated-or-unverified/contradiction diagnostic.

Static observation cannot prove schema validity, runtime load, applied changes, conflict freedom, ABI compatibility, or save safety. PalSchema is never executed and no configuration is repaired.

## 15. IoStore Decision

Decision: `POST_MVP`.

Pocketpair's current official MOD material does not establish Palworld `.utoc/.ucas` MOD support. Generic Unreal IoStore documentation and Vortex grouping behavior do not establish Palworld support.

PalGuard may retain:

- lone `.utoc` or `.ucas`: `E0`, incomplete/ambiguous opaque candidate;
- correlated same-stem `.utoc/.ucas` pair: `E1`, opaque paired-container candidate;
- package/path correlation: `E2`, Palworld-context opaque candidate only;
- retoc-derived container facts: future `E3`, only after a separately approved feasibility contract.

A pair does not prove MOD technology, health, completeness, ownership, or official support. The current Domain maps it to technology `unknown` plus an opaque/incomplete `ArtifactGroupingState`; it may not emit a distinct IoStore technology claim. No current MVP acceptance claim requires deeper IoStore knowledge. Stage B3 remains Post-MVP unless future evidence establishes official support or a named diagnostic gap.

## 16. Technology Detection Matrix

| Technology / subject | Candidate Evidence | Stronger Evidence | Insufficient Evidence | Contradiction | Source / target scope | Result Ceiling |
| --- | --- | --- | --- | --- | --- | --- |
| Workshop-shaped / official provenance candidate | approved app `1623730` child + root `Info.json` | independently observed Steam item/source identity + bounded metadata + root/package correlation | numeric folder, subscription, path, or metadata alone | missing/malformed metadata, item mismatch, duplicate identity | `OFF-UPLOADER-CLIENT-SERVER` + `STEAM-APP-CONTEXT`; Steam client claim only | E0/E1 `CANDIDATE_ONLY`; E2 evidence-backed `official-workshop` provenance candidate |
| `Info.json` | root-level file in package candidate | bounded duplicate-aware parse + known fields/rules | filename or `PackageName` alone | singular/plural rule conflict, duplicate key, invalid/oversized input | `OFF-UPLOADER-CLIENT-SERVER`; server claims require `OFF-SERVER-ONLY` where used | `STRUCTURALLY_OBSERVED` |
| Manual PAK | `.pak` in approved Palworld context | future PAK recognition + context; or official metadata/member correlation | extension/path alone | parser says non-PAK; correlated metadata disagrees | `OFF-UPLOADER-CLIENT-SERVER` for official Paks declaration; `IMPL-VORTEX` for manual heuristic; Steam client | current Domain `CANDIDATE_ONLY` / `unknown` without future E3 contract |
| LogicMods | expected package/path plus PAK candidate | official metadata correlation or future bounded mount/list evidence | `LogicMods` folder or `.pak` alone | mount/layout/metadata disagree | `OFF-UPLOADER-CLIENT-SERVER` for official client type/path; `OFF-SERVER-ONLY` server deployment; `IMPL-VORTEX` manual semantics | official-format `STRUCTURALLY_OBSERVED`; manual `CANDIDATE_ONLY` |
| UE4SS Lua | correlated `Scripts/main.lua` under UE4SS mod root | official Lua rule or loader + mod structure + intended-state record | `.lua`, folder, `mods.txt`, or stale log alone | multiple roots, missing loader, conflicting registration | `OFF-UPLOADER-CLIENT-SERVER` official route; `UPSTREAM-UE4SS-GENERIC` manual shape; Steam client | `STRUCTURALLY_OBSERVED`; runtime `UNVERIFIED` |
| UE4SS native/C++ artifact | correlated `dlls/main.dll` or named DLL | generic UE4SS structure + explicit Palworld lineage evidence | DLL name/path alone | multiple loader roots/builds, proxy/core mismatch | `UPSTREAM-UE4SS-GENERIC` + `UPSTREAM-UE4SS-PALWORLD`; not an official Pocketpair native-mod type claim | current Domain technology `unknown` + structural artifact evidence; compatibility `UNKNOWN` |
| PalSchema-dependent | PalSchema-named structure or official declaration | core + UE4SS lineage + expected data structure + official package correlation | `PalSchema` folder, JSON, or release name alone | missing core/fork/layout; doc/release mismatch | `OFF-UPLOADER-CLIENT-SERVER` official dependent type; `UPSTREAM-PALSCHEMA`/`UPSTREAM-UE4SS-PALWORLD` manual compatibility; Steam client | `STRUCTURALLY_OBSERVED`; compatibility `UNKNOWN` |
| Mixed package | more than one independent technology signal | valid official multiple rules + correlated per-type members | archive root or filename heuristic alone | signals disagree or membership cannot be correlated | source/target scope retained per member claim | preserve representable candidates; unrepresentable native/IoStore remains `unknown` + `AMBIGUOUS` |
| IoStore opaque artifacts | `.utoc` or `.ucas` candidate | paired opaque artifacts + context; future parser evidence | extension or pair alone for Palworld MOD support | missing pair or identity mismatch | `IMPL-VORTEX` grouping only; official Palworld target scope `UNKNOWN` | current Domain technology `unknown` + opaque grouping; capability `UNVERIFIED` |

## 17. Evidence Sufficiency Matrix

Legend: `R` required for the stated stronger ceiling, `S` supporting, `I` insufficient alone, `N/A` not applicable, `U` unknown/not established.

| Evidence | Workshop | PAK | LogicMods | UE4SS Lua | UE4SS Native | PalSchema | IoStore |
| --- | --- | --- | --- | --- | --- | --- | --- |
| approved target/root context | R | R | R | R | R | R | R |
| extension only | N/A | I | I | I | I | I | I |
| expected relative path only | I | I | I | I | I | I | I |
| root-level bounded `Info.json` | R | S | S | S | S | S | S |
| declared recognized `InstallRule.Type` | S | S | R for official ceiling | R for official ceiling | R for official core ceiling | R for official ceiling | U |
| correlated package member/structure | R | R without E3 official route | R | R | R | R | S |
| Workshop item/package identity correlation | R | S | S | S | S | S | U |
| UE4SS core/working-directory candidate | N/A | N/A | S | R for manual route | R | R | N/A |
| `mods.txt` / `enabled.txt` | N/A | N/A | S | S | S | S | N/A |
| Palworld fork/build/`MemberVariableLayout.ini` evidence | N/A | N/A | S | S | S | R for compatibility claim | N/A |
| PAK format recognition | N/A | R for `PAK_RECOGNIZED` | S | N/A | N/A | N/A | N/A |
| PAK mount/list evidence | N/A | S | R for strong manual distinction | N/A | N/A | S for hybrids | N/A |
| `.utoc/.ucas` pair | N/A | N/A | N/A | N/A | N/A | S for hybrids | R for paired opaque candidate |
| runtime execution/log success | N/A | N/A | N/A | N/A | N/A | N/A | N/A |

Runtime execution is not merely unnecessary; it is prohibited in this Stage.

## 18. Contradiction / Ambiguity Rules

1. Preserve every evidence record with source, target, revision, and observation subject.
2. If official and community evidence differ, official scope governs official support while community behavior remains implementation evidence.
3. If two valid candidates disagree, emit `CONTRADICTORY_EVIDENCE`; do not select by source convenience.
4. If multiple technologies coexist and membership is supportable, retain a mixed package with multiple technology values. If membership is not supportable, retain separate candidates plus `AMBIGUOUS`.
5. A missing prerequisite is not proof the candidate never worked; report the missing/unverified relation.
6. A parser failure is not an empty archive, ordinary PAK, malformed PAK, unsupported PAK, or conflict-free result.
7. A manual/legacy path and official Workshop path may coexist. This is duplicate-loader candidate evidence, not automatic proof of duplicate loading.
8. Version/release mismatch yields outdated-or-unverified evidence unless a reviewed compatibility matrix proves incompatibility.
9. A server-only statement cannot close a client unknown.
10. `PackageName` collision never yields a winner, owner, or deletion authority.

Known current contradictions retained:

- official Workshop `~WorkshopMods` versus legacy Vortex `~mods`;
- legacy UE4SS files directly under `Win64` versus current experimental `Win64/ue4ss` working layout versus official `Mods/NativeMods/UE4SS`;
- Vortex README path descriptions versus current store-aware source behavior;
- Vortex Nexus/changelog `0.5.0` versus repository `package.json` `0.3.0`;
- PalSchema documentation `0.6.0` versus release `0.6.1`;
- generic canonical UE4SS versus PalSchema's Palworld-fork/build requirement.

## 19. Parser Necessity Matrix

| Technology | Shallow Evidence Enough | Deep Parse Needed | MVP Need | Candidate Parser Stage |
| --- | --- | --- | --- | --- |
| Workshop-shaped / official provenance candidate | YES for shape; independent source identity required for provenance | NO | metadata/layout plus source identity correlation | none |
| `Info.json` | PARTIAL; bounded raw JSON parser is later adapter work, not deep archive parsing | NO | bounded duplicate-aware metadata parsing required by scanner implementation stage | later scanner adapter contract, not B2 |
| Manual PAK | YES for candidate; NO for format-recognized claim | CONDITIONAL | not required to retain candidate | B2 only for `PAK_RECOGNIZED`/named diagnostic |
| LogicMods official package | YES with metadata/member correlation | NO | required candidate coverage | none |
| LogicMods manual package | YES for candidate only | CONDITIONAL for reliable PAK-vs-LogicMod distinction | not required for initial candidate ceiling | B2 |
| UE4SS Lua | YES | NO | static layout/prerequisite diagnostics | B4, no parser/runtime |
| UE4SS native/C++ | YES for artifact evidence; current technology remains `unknown` | NO | static hostile-binary/layout diagnostics | B4 after Domain gap closure; no DLL load |
| PalSchema | YES | NO | static lineage/prerequisite/layout diagnostics | B4, no runtime |
| IoStore | YES for opaque artifact grouping; current technology remains `unknown` | CONDITIONAL for format facts | `POST_MVP` | B3 only after named gap |
| Mixed package | PARTIAL | CONDITIONAL only for unresolved PAK/IoStore membership | candidate preservation is enough | B2/B3 only when a named gap survives BFV |

Parser necessity decision:

```text
MVP-required deep parser: NONE
B2: DEFER_REPAK
B3: POST_MVP
B4: GO_LOADER_DIAGNOSTICS (static only)
```

## 20. Domain Mapping

No parallel state model is introduced. Contract terms map as follows:

| B1 term | Existing PalGuard concept |
| --- | --- |
| observed fact | `EvidenceReference.kind = runtime-observation` in a future approved scan |
| official/implementation/inference claim | `SpecificationEvidenceClass` and source registry |
| technology candidate | existing `ModTechnology[]` plus evidence IDs only for currently representable values; native/C++ and IoStore stay `unknown` plus artifact evidence |
| official/manual/external source | `PackageProvenance[]` |
| supported by detector | `SupportState` (`supported`, `unsupported`, `unknown`, `not-applicable`) |
| structurally accepted/malformed/not observed | `ValidationState` |
| ambiguous/contradictory | existing diagnostics, especially `CONTRADICTORY_EVIDENCE`, identity and target diagnostics |
| missing/ambiguous dependency | existing `DependencyObservationState` and diagnostic registry |
| opaque or mixed artifacts | `ArtifactGroupingState` |
| lifecycle or availability | existing independent availability/lifecycle axes; never inferred from disk presence |
| ownership/management authority | existing `AuthoritySummary`; remains independent and non-mutating |

`OBSERVED` and `CANDIDATE` are claim roles, not new mutually exclusive package states. `UNKNOWN`, `UNSUPPORTED`, `MALFORMED`, `NOT_OBSERVED`, and `NOT_APPLICABLE` use existing axes. `AMBIGUOUS` and `CONTRADICTORY_EVIDENCE` remain diagnostics where current Domain already represents them.

Potential gaps for a future implementation Stage only:

- `POTENTIAL_DOMAIN_GAP`: `validateEvidenceIds` accepts an empty array, so current validators do not enforce B1's evidence-bearing claim invariant. Before any scanner integration, every non-`unknown` provenance/technology/support claim must require at least one resolved evidence record. With no evidence, provenance, technology, and support remain `unknown` and validation is `not-observed`/`unknown` as applicable.
- `POTENTIAL_DOMAIN_GAP`: no parser-result discriminant/diagnostic distinguishes parser `failed`, `unsupported`, `malformed`, `not-observed`, and bounded-limit rejection. E3 outcomes may not enter current DTOs until that contract exists.
- `POTENTIAL_DOMAIN_GAP`: `ModTechnology` has no explicit `ue4ss-native` value, so `ue4ss-core` cannot safely carry both loader-core and C++-mod meaning.
- `POTENTIAL_DOMAIN_GAP`: `ModTechnology` has no IoStore candidate value; current `unknown` plus artifact grouping preserves uncertainty but cannot label the technology family.
- `POTENTIAL_DOMAIN_GAP`: loader lineage/build/prerequisite diagnostics proposed by B4 are not all present in the current `DiagnosticCode` registry.

No source/schema change is authorized by this document. These gaps are hard implementation gates: the existing Shared Contract must not be described as already enforcing the full B1 knowledge contract.

## 21. Ownership / Authority Boundary

Detection evidence never implies:

```text
PalGuard ownership
external-manager ownership
safe-to-delete
safe-to-disable
safe-to-repair
safe-to-move-or-rename
```

`PackageName`, Workshop item ID, metadata, path, folder membership, manifest, Vortex recognition, loader registration, digest, and parser results are evidence only. `PalGuardOperationAuthority` remains `none`. The future read-only scanner may not emit an executable plan from B1 evidence.

## 22. Conflict Boundary

B1 may expose evidence that could later contribute to a conflict candidate, such as overlapping declared targets, common assets from a future parser, duplicate `PackageName`, multiple loader layouts, or ambiguous artifact membership.

B1 does not define:

- automatic winner;
- load-order winner or effective priority;
- definitive “no conflict” or conflict-free result;
- safe overwrite/reorder;
- automatic repair.

No parser failure or empty observation may be converted to “no conflict.”

## 23. BFV Decisions

| Claim / requirement | Deletion Test | Disposition |
| --- | --- | --- |
| official Pocketpair metadata/type baseline | removing it prevents official support claims | `MVP_REQUIRED` specification evidence |
| approved target/root and provenance | removing it permits path/target false positives | `MVP_REQUIRED` |
| bounded `Info.json` structure and correlation | removing it prevents official package/type claims | `MVP_REQUIRED` in later scanner adapter |
| Vortex semantics | MVP remains possible without runtime/source adoption | `MVP_OPTIONAL` clean-room knowledge only |
| PAK format recognition | candidate contract still holds without it | `MVP_OPTIONAL`; B2 deferred |
| PAK mount/list evidence | official LogicMods candidate still provable; only manual strong distinction is lost | conditional, not MVP mandatory |
| IoStore parser | no official support or named MVP gap established | `POST_MVP` |
| UE4SS/PalSchema execution | static diagnostics remain possible and execution violates containment | rejected |
| generic scanner/parser framework | not needed to prove B1 | removed from scope |
| ownership/management registry | detection claim does not require it | Post-MVP and separate authority Stage |

Fixed point: official metadata/layout evidence, bounded structural observations, explicit target/provenance, existing Domain axes, and unknown-preserving diagnostics prove the requested bounded detection contract. Additional parser/framework/runtime work fails the current Deletion Test.

## 24. Unknown / Unverified

- complete `Info.json` schema and every official-loader runtime rejection behavior;
- exact safety/path grammar and operational semantics of `InstallRule.Targets`;
- client-side generated/deployed manifest schema and authority;
- dependency version constraints, optionality, ordering, satisfiability, cycles, and synchronization;
- selected winner for duplicate `PackageName`;
- actual enablement, load, runtime compatibility, crash behavior, and save safety from static evidence;
- exact official Workshop UE4SS fork/build identity and its immutable relation to moving assets;
- complete Palworld/UE4SS/PalSchema compatibility matrix across current game revisions;
- whether any observed DLL is benign;
- Palworld-specific IoStore MOD support;
- repak/retoc compatibility, machine-readable stability, malformed-input behavior, and resource safety until a separate feasibility Stage;
- semantic conflict/load-order behavior for PAK, LogicMods, Lua, UE4SS, or PalSchema.

Unknowns remain explicit and do not block `GO_DETECTION_CONTRACT` because the contract's result ceilings do not depend on them.

## 25. Stage 2-OSS-B2/B3/B4 Implications

### B2

`DEFER_REPAK`.

Trigger only if an approved MVP requirement names a diagnostic that cannot be satisfied by official metadata/layout and must distinguish a manual LogicMod or PAK format beyond candidate level. If triggered, B2 remains synthetic, no-Oodle, no-network, immutable-version/hash, Worker-isolated, and `info/list` only.

### B3

`POST_MVP`.

No official Palworld IoStore MOD support and no named MVP gap were established. Opaque pair candidates remain representable without retoc.

### B4

`GO_LOADER_DIAGNOSTICS`.

The useful B4 scope is static: lineage, expected layout, missing prerequisite, multiple loader candidates, stale/outdated-or-unverified build evidence, and unknown compatibility. It must never execute, inject, load, repair, rename, move, delete, or update UE4SS, native mods, or PalSchema.

These recommendations do not authorize any next Stage.

## 26. Containment Record

```text
Static Containment: ACTIVE
Real Palworld Read: NONE
Real Palworld Write: NONE
Steam Environment Scan: NONE
Save Data Access: NONE
MOD Mutation: NONE
Native Helper Execution: NONE
repak Execution: NONE
retoc Execution: NONE
UE4SS Execution: NONE
PalSchema Execution: NONE
DLL Load/Execution: NONE
Archive Extraction: NONE
Dependency Change: NONE
External Repository Nested in PalGuard: NONE
Retained Evidence Change: NONE
```

Only public read-only research and these documentation changes occurred.

## 27. Validation

Validation evidence:

- `git diff --check`: `PASS`;
- new audit `git diff --no-index --check`: `PASS` (no whitespace diagnostics);
- all 28 required numbered sections present: `PASS`;
- exact audit and OSS roadmap diffs reviewed: `PASS`;
- status reviewed against the captured dirty baseline: `PASS`;
- B1-owned changes are this audit plus the OSS roadmap only: `PASS`;
- production source, dependency/lockfile, generated binary, nested repository, retained Evidence, and active Native-track changes introduced by B1: `NONE`;
- unsupported current/latest claims without an inspected date/revision: `NONE FOUND`;
- official/client/server and official/community separation: `PASS`;
- Vortex source copied into PalGuard: `NONE`;
- automatic ownership, conflict-winner, or repair inference: `NONE`.

Independent review record:

```text
Initial adversarial review: REQUEST_CHANGES
BLOCKER: 1
HIGH: 4

Repairs:
- final status held pending re-review;
- empty-evidence validator limitation made a hard implementation gate;
- parser outcomes made future-only until a discriminated contract exists;
- native/C++ and IoStore capped at technology unknown plus artifact evidence;
- claim-scoped source IDs and target applicability added;
- Workshop provenance now requires independent Steam item/source evidence;
- roadmap freshness and B2/B3/B4 dispositions normalized.

Independent re-review: PASS
BLOCKER: 0
HIGH: 0
```

## 28. Final Gate

`GO_DETECTION_CONTRACT`

Gate basis:

- mandatory technologies are covered with bounded result ceilings;
- sources and moving revisions are recorded at 2026-08-15;
- E0–E3 evidence levels, detection matrix, sufficiency matrix, contradiction rules, and parser matrix are complete;
- client/server and official/community claims remain separate;
- ownership, authority, conflict, execution, and mutation boundaries are explicit;
- BFV removes mandatory deep parsing from the MVP contract;
- Static Containment remains active.

The independent re-review and final diff validation in Section 27 satisfy the gate with zero blocker/high findings.
