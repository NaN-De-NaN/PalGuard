# Stage 2-OSS-A — Ecosystem Reference Intake Audit

**Mode:** `AUDIT / RESEARCH_ONLY / DOC_ONLY`

**Inspected date:** `2026-08-14`

**Decision:** `GO_UPSTREAM_SHORTLIST`

**Containment:** Static Containment / read-only

**Product authority:** `docs/roadmap/PALGUARD_PRODUCT_SPEC_AND_MVP_ROADMAP.md` remains the higher-order product roadmap.

## 1. Result

Stage 2-OSS-A is `COMPLETE`. The repaired draft received an independent zero-blocker/zero-high re-review. The seven mandatory upstream groups were inspected against current official pages, canonical repositories, immutable commits where available, release metadata, licenses, and relevant implementation surfaces.

The result is a bounded shortlist, not an adoption or implementation approval:

- Pocketpair documentation is the `OFFICIAL_BASELINE` and is MVP-required as specification evidence only.
- Vortex Palworld behavior is an R1 clean-room knowledge source for a future detection contract.
- repak remains an R2 feasibility candidate for bounded PAK observation, with a hard Oodle network/write/license gate.
- retoc remains an R2 feasibility candidate only if a named IoStore diagnostic gap survives B1; extraction and other write surfaces are held at R4.
- PalSchema and UE4SS are R1 diagnostic references only. PalGuard must not load or execute either runtime.
- PalMac contributes future safety concepts, but is not a Windows PalGuard dependency.
- No third-party dependency is `MVP_REQUIRED` on present evidence.

No implementation, dependency change, binary download, parser/native execution, Palworld/Steam access, or real-environment write occurred.

## 2. Contract

The requested outcome was to decide, for each mandatory upstream, its canonical identity, inspected revision, license state, useful capability, operational authority, PalGuard architecture fit, adoption class, MVP necessity, and next-stage disposition.

The governing invariants were:

- official specification outranks observed ecosystem behavior;
- current repository evidence outranks historical planning;
- unknown, conflicting, or version-dependent claims remain explicit;
- external OSS receives no filesystem-root, ownership, deletion, mutation, support, conflict-winner, or write-authorization authority;
- R2 means candidate only and does not authorize dependency addition;
- BFV removes any dependency that is not necessary to prove the Read-only Diagnostic MVP contract;
- the active Native track and its evidence/authorization state remain untouched.

## 3. Live Repository Baseline

Baseline captured before research:

| Field | Value |
|---|---|
| Branch | `feature/stage2cne-k-p2-handle-enumeration-e2e` |
| HEAD | `1fa8a57a2fdd2350739356b61cb84992c91d56b1` |
| Recent HEAD subject | `docs: correct Stage 2-CNE-T one-shot authorization state` |
| Working tree | Dirty before Stage 2-OSS-A; all pre-existing changes preserved |
| Active Native track | `Stage 2-NR-B1 — READ-ONLY NATIVE HELPER CONTRACT AND OFFLINE PROTOTYPE` |
| Native track result | `PASS`; `GO_ROUTE_B_HELPER_SYNTHETIC_VALIDATION` |
| Static containment | Active |

The active Native stage was neither advanced nor rolled back. `PALGUARD_CURRENT_STATE.md` was intentionally not edited because its primary role is the active Native track and no natural parallel-track insertion point outweighed the overwrite/conflict risk.

Disposition: `CURRENT_STATE_NOT_UPDATED_TO_AVOID_OVERWRITING_ACTIVE_NATIVE_TRACK`.

## 4. Research Method

Research used three read-only lanes plus Parent synthesis:

1. upstream/release/license inventory;
2. official Palworld specification and ecosystem comparison;
3. parser/security/authority assessment;
4. Parent contradiction resolution, BFV, architecture mapping, and documentation ownership.

Evidence priority was repository facts, Pocketpair/Valve/Epic official sources, canonical upstream repositories/releases/licenses, then explicitly labeled ecosystem observations. GitHub repository heads were checked on 2026-08-14. No external repository was cloned into PalGuard and no third-party executable was downloaded or run.

Version-sensitive claims use the inspected date and a page version, tag, or commit. A moving release name is not treated as an immutable version.

## 5. Official Specification Baseline

### Pocketpair / Palworld

The current Pocketpair [Installing Mods on a Server guide](https://docs.palworldgame.com/settings-and-operation/mod/) identifies itself as version `1.0.3`. This is newer than the historical repository audit that recorded version `1.0.0`; the historical audit remains a valid historical record and is not rewritten retroactively.

Current official observations:

- server-side mods are documented for Windows dedicated servers;
- the default server source is `Mods/Workshop/[any folder name]/Info.json`, with `Info.json` directly beneath the package folder;
- `WorkshopRootDir=<absolute path>` and `-workshopdir=...` can override the source root;
- the documented Steam client example root uses app ID `1623730`;
- `Mods/PalModSettings.ini`, `bGlobalEnableMod`, repeated `ActiveModList`, `-NoMods`, and restart behavior are official loader controls;
- a server restart creates `Mods/ManagedMods/<PackageName>/InstallManifest.json`;
- the live guide displays official deployment locations for UE4SS, Lua, PalSchema, LogicMods, and Paks;
- official loader redeployment is triggered by plain-string `Version` change behavior described by the uploader technical documentation.

The official [PalworldModUploader repository](https://github.com/pocketpairjp/PalworldModUploader) was inspected at release/head `v0.3.0`, commit [`ebdf1dae73cc766a9dbdad2ea95c8fd36bb7cc17`](https://github.com/pocketpairjp/PalworldModUploader/commit/ebdf1dae73cc766a9dbdad2ea95c8fd36bb7cc17). Its [general](https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/01-General.md), [package](https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/02-Package.md), [uploader](https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/03-ModUploader.md), and [technical](https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/04-Tech.md) documentation establish these bounded conclusions:

- the exact JSON member is singular `InstallRule`, whose value is an array;
- `Dependencies` is a nullable array of `PackageName` strings, not a resolver contract;
- `PackageName` is not globally unique and duplicate selection order is not guaranteed;
- `Version` equality is plain string comparison, not semantic versioning;
- official mod technologies are Paks, Lua via UE4SS, LogicMods via UE4SS, UE4SS core, and PalSchema-dependent packages;
- the reviewed official targets are Windows Steam client and Windows dedicated server.

### Contradictions and conservative resolutions

| Topic | Official | Observed implementation / variance | PalGuard decision | Confidence |
|---|---|---|---|---|
| `InstallRule` naming | Schema/model use singular `InstallRule`; official explanatory prose sometimes pluralizes the concept | Historical/community material also uses `InstallRules` | Parse only exact `InstallRule`; retain `InstallRules` as unknown/contradiction evidence; never execute targets | High |
| Destination leaf | Server guide 1.0.3 shows `{PackageName}` leaves for Paks and PalSchema | Uploader technical table displays base destinations without the leaf | Record exact source/version/string; do not synthesize executable path grammar | High on variance; medium on a base-vs-final explanation |
| Client/server folder identity | Client package folder matches Workshop item ID; server accepts any folder name | Server removal prose uses Workshop-ID wording | Treat item ID as stable only under the client root or with independent evidence; never infer it from a server folder | High |
| Official/manual paths | Official loader uses `Mods\\NativeMods\\UE4SS` and `~WorkshopMods` | Manual ecosystems use Binaries-based UE4SS and legacy `~mods` | Preserve separate official, legacy/manual, and manager-observed provenance | High |
| Platform scope | Official reviewed scope is Windows Steam client and Windows dedicated server | External managers describe Xbox/WinGDK/manual layouts | External behavior does not expand official support | High |
| IoStore | No explicit Pocketpair declaration of Palworld mod `.utoc/.ucas` support was found | Vortex groups `.pak/.utoc/.ucas` | Official Palworld IoStore support remains `UNKNOWN`; model opaque grouped candidates only | High for the evidence gap |
| UE4SS identity | Official docs name UE4SS but do not pin a reviewed repository/fork/version | PalSchema requires a Palworld-specific fork | Record loader lineage/source/version independently; filenames are not compatibility proof | High |
| `InstallManifest.json` authority | Server restart creates the documented path | External/manual managers may not create it | Observe path/presence/digest only; schema, completeness, ownership, uninstall, rollback, and client scope remain `UNKNOWN` | High |

Valve's [Workshop implementation guide](https://partner.steamgames.com/doc/features/workshop/implementation) and [ISteamUGC API](https://partner.steamgames.com/doc/api/isteamugc?language=english) support the generic distinction among app ID, published item ID, subscription/install state, and install location. They do not prove PalGuard ownership or deletion authority.

Epic's [packaging overview](https://dev.epicgames.com/documentation/en-us/unreal-engine/packaging-your-project) and [Zen Loader / IoStore documentation](https://dev.epicgames.com/documentation/en-us/unreal-engine/zen-loader-in-unreal-engine) establish generic Unreal relationships only; they do not establish Palworld mod support.

## 6. Upstream Inventory

| Upstream | Canonical Repo | Default Branch | Stable Release | Inspected Commit | License | Maintenance | Role |
|---|---|---|---|---|---|---|---|
| Pocketpair official | [Server guide](https://docs.palworldgame.com/settings-and-operation/mod/) and [PalworldModUploader](https://github.com/pocketpairjp/PalworldModUploader) | Guide: N/A; uploader: `main` | Guide `1.0.3`; uploader `v0.3.0` (2026-02-16) | Uploader `ebdf1dae73cc766a9dbdad2ea95c8fd36bb7cc17` | Documentation: no OSS license displayed; exact reuse rights `UNVERIFIED` | Live official documentation; uploader current release/head inspected | `OFFICIAL_BASELINE` |
| PalMac | [ejscott/PalMac](https://github.com/ejscott/PalMac) | `main` | No stable; prerelease `v0.3.0-alpha.2` (2026-07-30) | `dca5f4d72fe78e1331a3c054be4be298b03954f6` | MIT | Not archived; very young alpha/source-only project | Safety concept reference |
| Vortex Palworld extension | [Nexus-Mods/game-palworld](https://github.com/Nexus-Mods/game-palworld) | `main` | GitHub `v0.1.7` (2024-02-21); head package `0.5.0` has no verified matching release | `16850505152c67b0a4322a4c1ae4cdb5fd69d9e5` | GPL v3; `only`/`or-later` `UNVERIFIED` | Active head (2026-08-11); published release lags source | Detection knowledge reference |
| repak | [trumank/repak](https://github.com/trumank/repak) | `master` | `v0.2.3` (2026-01-02), commit `e215472c51db69328b1ce77be2db24d24c1d646b` | `355b5f62f51959c7cc6dd5a51708646ef483065d` | `MIT OR Apache-2.0` | Not archived; post-release malformed-input fix observed | PAK parser candidate |
| retoc | [trumank/retoc](https://github.com/trumank/retoc) | `master` | `v0.1.5` (2026-01-02), commit `d034ade1ae8117d4786eaf6b0418d4cf48474d7f` | `885a8dae740cb1ce1e41ff2e74f67f9f0c118237` | MIT | Active head (2026-08-13) | IoStore parser candidate |
| PalSchema | [Okaetsu/PalSchema](https://github.com/Okaetsu/PalSchema) | `main` | `0.6.1` (2026-07-19), commit `75137ef80c50115ece5f51859c26d7751f582f27` | `f11945bdc285983334a911fef77bec9da24e8497` | MIT | Active; docs label `0.6.0` while release is `0.6.1` | Compatibility reference |
| UE4SS canonical | [UE4SS-RE/RE-UE4SS](https://github.com/UE4SS-RE/RE-UE4SS) | `main` | Stable `v3.0.1` (2024-02-14); moving `experimental-latest` | `1c1a1497f942c707f47ba668db75b25e86f6c08a` | MIT | Active; stable materially behind moving experimental channel | Loader lineage reference |
| UE4SS Palworld fork | [Okaetsu/RE-UE4SS](https://github.com/Okaetsu/RE-UE4SS) | `main` | Moving `experimental-palworld`; not reproducibly identified by tag alone | `662df91503379fc383bc745f7ade795d7b2ca215` | MIT | Active fork; mutable release assets/build references | Palworld compatibility reference |

All listed GitHub repositories were non-archived and non-disabled at inspection. “Active” is not a safety or compatibility claim.

Release/build evidence relevant to supply-chain feasibility:

- repak `v0.2.3` publishes Windows x64 ZIP/MSI, Linux x64 archive, source, checksums, and a manifest. The workspace exposes library and CLI surfaces; the CLI default enables Oodle.
- retoc `v0.1.5` publishes Windows x64, macOS, Linux, source, checksums, and a manifest. Its release also advertises a PowerShell download-and-execute installer path; that path is explicitly rejected. The workspace contains library and CLI surfaces and depends on repak with Oodle enabled.
- These artifact lists are availability evidence only. No artifact was downloaded, installed, or executed, and reproducible build status remains unverified.

## 7. License Matrix

| Upstream | Exact recorded license | Source redistribution | Binary redistribution | Reuse disposition | Uncertainty |
|---|---|---|---|---|---|
| Pocketpair docs/uploader | Server page has copyright notice and no inspected OSS grant; uploader root license not established | Link/cite and independently encode facts | Not applicable to this audit | Specification reference only | Exact reuse/redistribution rights `UNVERIFIED` |
| PalMac | MIT ([inspected LICENSE](https://github.com/ejscott/PalMac/blob/dca5f4d72fe78e1331a3c054be4be298b03954f6/LICENSE)) | Retain copyright/license notice | Same top-level MIT condition; Palworld assets excluded | Direct reuse legally permissive but architecture-mismatched; prefer R1 concepts | No Windows safety proof |
| Vortex extension | GPL v3 ([inspected LICENSE](https://github.com/Nexus-Mods/game-palworld/blob/16850505152c67b0a4322a4c1ae4cdb5fd69d9e5/LICENSE.md)); only/or-later unresolved | Copied/derived distribution carries GPL obligations | Distributed derivative/bundle analysis required | Prefer clean-room R1 semantic extraction; no source copy | Exact SPDX expression and transitive licenses `UNVERIFIED` |
| repak | `MIT OR Apache-2.0` ([MIT at inspected commit](https://github.com/trumank/repak/blob/355b5f62f51959c7cc6dd5a51708646ef483065d/LICENSE-MIT), [Apache-2.0 at inspected commit](https://github.com/trumank/repak/blob/355b5f62f51959c7cc6dd5a51708646ef483065d/LICENSE-APACHE)) | Choose and comply with one grant | Same plus component/transitive review | R2 feasibility only; vendoring unnecessary | Downloaded Oodle binary rights are not established by repak license |
| retoc | MIT ([inspected LICENSE](https://github.com/trumank/retoc/blob/885a8dae740cb1ce1e41ff2e74f67f9f0c118237/LICENSE)) | Retain notice/license | Same plus transitive review | R2 feasibility only | repak/Oodle and other bundled/transitive rights separate |
| PalSchema | MIT ([inspected LICENSE](https://github.com/Okaetsu/PalSchema/blob/f11945bdc285983334a911fef77bec9da24e8497/LICENSE)) | Retain notice/license | Full bundle contains third-party components requiring separate review | R1 diagnostic knowledge only | Full release composition `UNVERIFIED` |
| UE4SS canonical | MIT ([inspected LICENSE](https://github.com/UE4SS-RE/RE-UE4SS/blob/1c1a1497f942c707f47ba668db75b25e86f6c08a/LICENSE)) | Retain notice/license | Full bundles/submodules require separate review | R1 diagnostic knowledge only | Full binary composition and moving-asset identity `UNVERIFIED` |
| UE4SS Palworld fork | MIT ([inspected fork LICENSE](https://github.com/Okaetsu/RE-UE4SS/blob/662df91503379fc383bc745f7ade795d7b2ca215/LICENSE)) | Retain notice/license | Fork release bundle/submodules require separate review | R1 diagnostic knowledge only | Full binary composition and mutable `experimental-palworld` asset identity `UNVERIFIED` |

These are evidence records, not legal advice or a legal compatibility opinion.

## 8. Capability Matrix

Legend: `Y` = observed/documented capability, `N` = not established as a capability in the inspected scope, `U` = unknown or insufficiently proven, `Spec` = specification evidence rather than an executable capability.

| Capability | Official | PalMac | Vortex | repak | retoc | PalSchema | UE4SS | PalGuard Need |
|---|---|---|---|---|---|---|---|---|
| Steam / Workshop discovery | Spec | N | Y | N | N | N | N | MVP-required observation contract |
| `Info.json` | Spec | Y | Y | N | N | N | N | MVP-required bounded parsing |
| `PackageName` | Spec | Y | Y | N | N | N | N | Required as declared identity evidence, never sole identity |
| `InstallRule` | Spec | U | Y | N | N | N | N | Observe exact singular field; never execute targets |
| PAK candidate detection | Spec | Y | Y | Y | Y | U | U | MVP-required at opaque/layout level; deep parse optional |
| LogicMods / Blueprint | Spec | U | Y | mount/list evidence possible | IoStore evidence possible | U | U (runtime technology is not detection capability) | R1 detection knowledge useful |
| UE4SS Lua | Spec | U | Y | N | N | U | Y | Layout/lineage diagnostics optional |
| UE4SS native/C++ | Spec | U | Y | N | N | Y (native runtime) | Y | Layout/lineage diagnostics optional; never execute |
| PalSchema | Spec | U | Y | N | N | Y | prerequisite runtime | Compatibility diagnostics optional |
| IoStore `.utoc/.ucas` | U for Palworld mods | Y as paired artifacts | Y as grouped family | N | Y | U | U | Opaque pair candidate useful; deep parse post-BFV |
| Dependency declarations | Spec | Y | Y | N | N | concrete prerequisite evidence | loader prerequisites | MVP-required display/warnings; no resolver |
| Version compatibility | Partial/opaque | Partial | Partial | format support only | format support only | Partial, release-linked | fork/build-specific | Diagnostic-only and explicit `UNKNOWN` when unproven |

Vortex observations come from the inspected commit's [mod type detection](https://github.com/Nexus-Mods/game-palworld/blob/16850505152c67b0a4322a4c1ae4cdb5fd69d9e5/src/modTypes.ts), [installers](https://github.com/Nexus-Mods/game-palworld/blob/16850505152c67b0a4322a4c1ae4cdb5fd69d9e5/src/installers.ts), and [PAK wrapper](https://github.com/Nexus-Mods/game-palworld/blob/16850505152c67b0a4322a4c1ae4cdb5fd69d9e5/src/unrealPakParser.ts). They are `OBSERVED_IMPLEMENTATION`, not official support claims.

## 9. Safety Matrix

`YES/NO` is used only where the inspected scope establishes the capability. `UNKNOWN` means no adequate proof, not safety.

| Upstream | Read | Write | Extract | Delete | Network | Process | Path Risk | Archive Risk | Authority Risk |
|---|---|---|---|---|---|---|---|---|---|
| Pocketpair official loader behavior (specification only) | Spec | Spec | UNKNOWN | Spec | UNKNOWN | UNKNOWN | Official roots/overrides are documented; no PalGuard authority is granted | UNKNOWN | High if documented behavior is mistaken for an adopted executable capability |
| PalMac | YES | YES | NO for archive-internal extraction in stated model | YES for managed uninstall | NO by stated security model | YES, including privilege preparation | macOS symlink/path controls; Windows junction/reparse/ADS unproven | Size ceilings and package checks; no archive-internal inspection | High for current containment because it is a manager |
| Vortex extension | YES | YES | YES / deployment transforms | YES / uninstall lifecycle | YES | YES | Manual roots and shell-built parser command; hostile path risk | Traversal/resource limits not proven | High; manager owns deployment/config behavior |
| repak | YES | YES (`pack`, library writer/append/delete) | YES | YES in library/index operations | YES conditionally: default CLI Oodle loader | No child process observed in parser core | Lexical unpack guard exists; reparse/UNC/device/ADS/case behavior unproven | No explicit count/ratio/byte/CPU/memory/time caps found | High unless commands and authority are isolated |
| retoc | YES | YES (`manifest`, pack/convert/get surfaces) | YES | UNKNOWN | YES conditionally through repak Oodle feature | No child process observed in inspected core | `unpack` output join lacks observed containment/reparse defense | No explicit resource caps; malformed paths include panics/unwraps | High; broad write/conversion surface |
| PalSchema | YES at runtime | YES, including generated/runtime artifacts | UNKNOWN | UNKNOWN | UNKNOWN | YES, injected native runtime | Filesystem behavior not fully audited | Not an archive parser | Critical if loaded; broad game-process authority |
| UE4SS canonical/fork | YES at runtime | YES (runtime/config/dump/editor capabilities) | UNKNOWN | UNKNOWN | UNKNOWN | YES, injected native loader plus Lua/C++ execution | Filesystem behavior not fully audited | Not an archive parser | Critical if loaded; arbitrary mod execution authority |

Specific security observations:

- PalMac provides useful concepts: declarative packages, package-specific managed roots, filename flattening, symlink endpoint rejection, case-insensitive duplicate detection, `.utoc/.ucas` atomicity, size/free-space ceilings, executable-magic rejection, manifest-path revalidation, a game-running gate, and atomic rollback. These are macOS evidence only.
- Vortex's inspected `listPak` path builds a quoted shell command string and uses `child_process.exec`; PalGuard must not copy this process boundary. Its downloader/deployer/config writers are out of scope.
- repak `v0.2.3`/head provides human-facing text rather than a stable JSON contract. No explicit file-count, expansion-ratio, total-uncompressed-byte, CPU, memory, output, or timeout limits were found. `get` can buffer a whole entry.
- repak CLI enables `oodle` by default. [`oodle_loader::fetch_oodle`](https://github.com/trumank/repak/blob/355b5f62f51959c7cc6dd5a51708646ef483065d/oodle_loader/src/lib.rs#L101-L194) can fetch a library over HTTPS, verify a hard-coded SHA-256, and write it beside the executable. The downloaded binary's rights are `UNVERIFIED`.
- retoc requests repak with the Oodle feature, so it inherits the conditional network/write concern. `action_manifest` writes `pakstore.json` in the current directory. Its inspected unpack path did not show normalization/prefix/absolute/reparse containment; extraction is therefore R4.
- retoc `verify` must not be described as comprehensive integrity verification; inspected code comments/TODOs leave coverage semantics uncertain.
- PalSchema/UE4SS are executable runtime frameworks, not Worker parser candidates.

Supplemental normalized safety evidence (`Y` = proven present, `N` = proven absent in the inspected scope, `U` = unknown/not proven, `Partial` = a bounded mechanism exists but does not close the dimension):

| Upstream | Absolute-path rejection | Symlink | Junction/reparse | Executable validation | Resource limits | Malformed handling | Managed-root restriction | Manifest revalidation | Privilege model | Arbitrary path acceptance |
|---|---|---|---|---|---|---|---|---|---|---|
| Pocketpair specification | U | U | U | U | U | U | Official loader paths documented; security boundary U | U | U | Workshop root override accepts an absolute operator path by specification |
| PalMac | Y for declared package paths | Y | U on Windows | Y as spoofing defense | Y | Partial/fail-closed claims | Y | Y | Separated bootstrap | U on Windows |
| Vortex extension | U | U | U | U | U | Parser failure handling observed but comprehensive behavior U | Manager-selected roots | U | Process/user context | Y in manager/tool surfaces |
| repak | Partial lexical containment for unpack | U | U | U | U | Partial; recent panic fix observed | N at library/CLI boundary | N | Caller process | Y |
| retoc | N in inspected unpack path | U | U | U | U | Partial; unwrap/panic surfaces observed | N at library/CLI boundary | N | Caller process | Y |
| PalSchema | U | U | U | U | U | U | Runtime installation layout, not PalGuard managed root | U | Injected game process | U |
| UE4SS canonical/fork | U | U | U | U | U | U | Runtime installation layout, not PalGuard managed root | U | Injected game process | U |

## 10. PalGuard Architecture Mapping

```text
Pocketpair / Valve / Epic specification evidence
                         ↓
                 Detection Contract
                         ↓
Main / approved native observation boundary
  - resolves approved read-only root and file identity
  - retains filesystem and support authority
                         ↓
              Approved Observation Context
                         ↓
Worker / Utility Process (only after a separate approved Stage)
  - fixed executable version and hash
  - fixed argv; shell:false
  - no network, inherited credentials, or unrelated handles
  - read-only operation allowlist
  - job/process/resource/output limits
  - no extract/get/pack/write/manifest/convert surface
                         ↓
            Tiny runtime-validated DTO
                         ↓
              Domain / Application
  - evidence, provenance, candidate classification
  - explicit UNKNOWN / MALFORMED / UNSUPPORTED / PARSER_FAILED
                         ↓
          Classification / Diagnostics UI
```

Any future B2/B3 prototype must use synthetic fixtures only and isolate failure. Nonzero exit, panic, timeout, oversized or non-UTF-8 output, schema drift, encryption, malformed content, or unsupported format becomes explicit unknown/failure evidence; it never becomes a confident winner or “no conflict” result.

External OSS never owns PalGuard approved roots, path authority, identity, ownership, support status, delete authority, mutation, or write authorization.

## 11. BFV / MVP Necessity

Deletion Test result:

| Upstream / capability | Can MVP contract be proven without it? | BFV disposition |
|---|---|---|
| Pocketpair official specification | No; supported terminology and package boundary require official evidence | `MVP_REQUIRED` as specification only |
| PalMac runtime/code | Yes | `RESEARCH_ONLY`; future safety concepts require separate justification |
| Vortex runtime/code | Yes | `MVP_OPTIONAL`; semantic reference only, no dependency |
| repak | Yes unless a named diagnostic requires inner PAK evidence | `MVP_OPTIONAL`; feasibility only |
| retoc | Yes; official Palworld IoStore mod support is unproven | `POST_MVP`; B3 may only test whether this remains deferrable |
| PalSchema runtime | Yes | `MVP_OPTIONAL`; compatibility evidence only, runtime rejected |
| UE4SS runtime | Yes | `MVP_OPTIONAL`; lineage/layout evidence only, runtime rejected |

Fixed point: no third-party runtime/dependency is required today. Official metadata, bounded layout evidence, composite identity, provenance, and explicit unknown states are sufficient to continue the read-only contract work. Deep parsing must be justified by a named diagnostic that cannot be proven with those cheaper signals.

## 12. Adoption Classification

| Upstream | Class | MVP Need | PalGuard Layer | Use | Do Not Use | Next Stage |
|---|---|---|---|---|---|---|
| Pocketpair official | R1 | `MVP_REQUIRED` | Official Specification → Detection Contract | `OFFICIAL_BASELINE`: exact documented facts with source/version/provenance | Documentation copying, target execution, ownership inference | B1 |
| PalMac | R1 | `RESEARCH_ONLY` | Safety/design reference | Managed-root, revalidation, limits, atomicity concepts | Swift/macOS code, privilege bridge, manager authority | None required for MVP |
| Vortex extension | R1 | `MVP_OPTIONAL` | Detection Contract reference | Clean-room signal hierarchy and technology vocabulary | GPL source copy, downloader/deployer/config mutation, shell boundary | B1 |
| repak | R2 | `MVP_OPTIONAL` | Worker/Utility PAK parser candidate | `info`/`list` feasibility under hard isolation | Held surfaces: default Oodle fetch, `unpack`, `pack`, `get`, library write/delete | B2 |
| retoc | R2 | `POST_MVP` | Worker/Utility IoStore candidate | `info`/`list` only if a diagnostic gap is proven | Held surfaces: `manifest`, extraction, pack/convert/get, broad verify claims, Oodle network | B3 conditional |
| PalSchema | R1 | `MVP_OPTIONAL` | Domain diagnostics reference | Framework/submodule/prerequisite/version evidence | Runtime held: loading, schema generation, config repair | B4 |
| UE4SS canonical | R1 | `MVP_OPTIONAL` | Domain diagnostics reference | Canonical lineage/layout/duplicate/missing/outdated evidence | Runtime held: loading/injection, Lua/C++ execution, automatic repair | B4 |
| UE4SS Palworld fork | R1 | `MVP_OPTIONAL` | Domain diagnostics reference | Fork/build/prerequisite and moving-release evidence | Runtime held: loading/injection, Lua/C++ execution, automatic repair | B4 |

No R3 vendoring/fork candidate is justified.

## 13. Gap Analysis

### Already stronger or more explicit in PalGuard contracts

Repository contracts already establish properties not safely supplied by the inspected upstreams:

- separation of observation and mutation authority;
- approved Windows path/root identity rather than arbitrary caller paths;
- composite identity rather than `PackageName` alone;
- exact unknown/unsupported/failure states;
- untrusted `Info.json`, `InstallRule`, dependency, and manifest observations;
- no external conflict winner, ownership, support, or deletion authority;
- Worker/Utility isolation for large parsing instead of IPC-handler execution;
- Static Containment and a staged authorization model.

### Worth borrowing as concepts

- PalMac: hostile-package limits, manifest path revalidation, case-fold duplicate checks, reparse-aware Windows adaptation, atomic grouped artifacts, executable-spoof diagnostics;
- Vortex: separate PAK/LogicMods/Lua/C++/PalSchema candidates and rank parsed mount/index evidence above layout and extension-only signals;
- repak/retoc: possible inner-path/container evidence, only through bounded read-only feasibility;
- PalSchema/UE4SS: loader lineage, fork/build prerequisite, `MemberVariableLayout.ini`, Steam/WinGDK root distinction, Workshop/manual duplicate-loader diagnostics.

### Missing but MVP-relevant

- a reviewed clean-room B1 detection contract that preserves official/manual provenance;
- bounded evidence vocabulary for opaque PAK and `.utoc/.ucas` grouped candidates;
- source/version/accessed-date fields for compatibility assertions;
- explicit parser failure/result DTO and resource budget if B2/B3 is later justified.

### Post-MVP only

- install/update/enable/disable/uninstall behavior;
- managed ownership registry and transaction UX;
- automatic loader/config repair;
- extraction, conversion, per-entry management, dependency resolution, or conflict winners;
- runtime loading of PalSchema or UE4SS.

## 14. Recommended Shortlist

1. **Pocketpair official specification** — retain as mandatory baseline, versioned and source-specific.
2. **Vortex observed detection semantics** — use only for clean-room B1 signal extraction, with official counterpart and provenance for every claim.
3. **repak** — retain as a B2 feasibility candidate, not an MVP dependency. Require a no-Oodle/no-network configuration, immutable identity/hash, synthetic hostile fixtures, `info`/`list` allowlist, and Worker isolation.
4. **PalSchema plus canonical/Okaetsu UE4SS lineages** — retain for B4 diagnostic contract only.
5. **retoc** — retain as a conditional B3 candidate, but run no feasibility until B1 identifies a concrete IoStore evidence gap.

## 15. Rejected / Held Candidates

- PalMac direct reuse/dependency: held due to macOS/Swift mismatch, alpha maturity, and write-manager scope.
- Vortex source/runtime adoption: held due to GPL reuse implications, deployment/network/process authority, unsafe shell-command pattern, and architecture mismatch.
- repak default CLI Oodle behavior: held until networking is disabled and Oodle licensing/provisioning is separately resolved; extraction/pack/get/write surfaces rejected for contained MVP.
- retoc manifest/extraction/pack/conversion/get surfaces: rejected for contained MVP; extraction is R4 due to observed path-safety gap.
- retoc as an immediate MVP dependency: held because official Palworld IoStore support and a necessary diagnostic gap are both unproven.
- PalSchema/UE4SS runtime loading, installation, config editing, or automated repair: rejected.
- any R3 vendoring/forking: rejected by BFV; no present blocker justifies it.

## 16. Unknown / Unverified

- exact official `InstallRule.Targets` grammar, security semantics, and execution behavior;
- official Palworld mod support for `.utoc/.ucas`;
- `InstallManifest.json` schema, completeness, authority, client scope, ownership, rollback, and recovery semantics;
- dependency version constraints, optionality, cycles, ordering, auto-install/enable, or client/server synchronization;
- exact official Workshop UE4SS fork/build identity;
- full binary/transitive license composition for UE4SS, PalSchema, repak/retoc Oodle paths, and Vortex bundles;
- Oodle redistribution/use rights in a PalGuard distribution;
- repak/retoc Palworld-format compatibility, fuzz/panic hardening, deterministic machine-readable output, Windows device/UNC/drive-relative/ADS/case/reparse behavior, and enforceable resource bounds;
- precise safety semantics of retoc `verify`;
- compatibility matrix across current Palworld, PalSchema, canonical UE4SS, Okaetsu fork, official Workshop loader, client, and dedicated server;
- Vortex GPL `only` versus `or-later` expression.

## 17. Stage 2-OSS-B Recommendations

| Stage | Recommendation | Contract |
|---|---|---|
| Stage 2-OSS-B1 | `GO_DETECTION_CONTRACT_CANDIDATE` | Official-first clean-room contract; preserve platform/source/path provenance; no source copy or target execution |
| Stage 2-OSS-B2 | `GO_REPAK_FEASIBILITY_CANDIDATE` | Synthetic fixtures only; no-Oodle/no-network; pinned executable/hash; `info`/`list` only; strict Worker/job/output/resource caps |
| Stage 2-OSS-B3 | `HOLD_CONDITIONAL` | Start only if B1 proves a named IoStore diagnostic gap; same isolation/no-Oodle gates; no extraction/manifest/write/convert/get |
| Stage 2-OSS-B4 | `GO_LOADER_DIAGNOSTICS_CANDIDATE` | Model lineage, fork/build, prerequisite, duplicate/missing/outdated/unknown states; never execute or repair loaders |

These are recommendations only. No B-stage is auto-authorized by this audit.

## 18. Containment Record

```text
Real Palworld Read: NONE
Real Palworld Write: NONE
Steam Environment Scan: NONE
Save Data Access: NONE
MOD Mutation: NONE
Native Helper Execution: NONE
Parser Execution: NONE
Dependency Change: NONE
External Binary Adoption: NONE
External Repository Checkout in PalGuard: NONE
```

The current Native source, schemas, controller, tests, retained Evidence, authorization root, result root, sentinel, and runtime state were not modified.

## 19. Validation

Recorded validation to date:

- live branch, HEAD, recent history, active Stage, and dirty baseline captured;
- all seven mandatory upstream groups inspected at current official/canonical sources;
- inventory, license, capability, safety, adoption, BFV, architecture, gaps, shortlist, holds, unknowns, and B-stage recommendations recorded;
- official/community/inference claims separated;
- version and moving-release mismatches recorded rather than normalized;
- tracked working-tree `git diff --check`: `PASS`;
- untracked audit/roadmap `git diff --no-index --check`: `PASS` after whitespace repair;
- required numbered audit section count: `20`;
- first independent adversarial review: `BLOCKER 3 / HIGH 4`; all blocker/high repairs applied in this draft;
- repaired draft independent re-review: `PASS`; `BLOCKER: 0`; `HIGH: 0`;
- no source/package/dependency/generated-binary/third-party-checkout/native-evidence changes introduced by this Stage.

## 20. Final Gate

`GO_UPSTREAM_SHORTLIST`

Gate interpretation:

- Stage 2-OSS-A research, Parent synthesis, validation, and independent re-review are complete.
- Pocketpair official evidence is the only MVP-required upstream input, and only as specification.
- B1, B2, and B4 are bounded next-stage candidates; B3 is held until a concrete gap is proven.
- No external runtime, parser, dependency, source copy, binary, or write capability is adopted.
- Static Containment remains active.
- Independent re-review reported zero blockers and zero high findings; final documentation validation passed.
