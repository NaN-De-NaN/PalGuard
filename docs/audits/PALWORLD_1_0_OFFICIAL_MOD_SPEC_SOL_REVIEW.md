# Palworld 1.0 Official Mod Specification — Sol Review

## 1. Review Decision

**Decision: `PASS_WITH_REQUIRED_CORRECTIONS`**

The Stage 1 audit is directionally correct and safe to use as a fail-closed planning input. It correctly separates the client, Windows dedicated server, Steam Workshop, official package, legacy-mod, PAK, and IoStore boundaries, and it does not authorize PalGuard to write, delete, move, rename, deploy, or execute `InstallRule` data.

The audit requires limited documentation corrections before it is treated as a design reference:

1. `InstallManifest.json` creation and location are confirmed for the dedicated-server restart flow, but its role, authority, schema, client scope, and rollback meaning are not confirmed. The audit must not say that the loader uses it as managed deployment state unless that statement is explicitly marked as an inference.
2. Runtime contract claims must retain provenance at the claim level: the Pocketpair Server Guide is evidence for the server flow, while the Pocketpair Mod Uploader repository is a tool/documentation source for package schema, uploader validation, and creator guidance.
3. The term `game-managed` must not be read as a positive PalGuard ownership proof. Where used in path tables, it should be qualified as an official-loader or game-deployment destination with ownership still external to PalGuard.

No P0 or P1 defect was found in the Stage 1 audit's safety boundary. These corrections do not authorize implementation or relax the fail-closed posture.

## 2. Review Metadata

- Review: Stage 1-SR — Palworld 1.0 Official Mod Specification Sol Review
- Repository: `NaN-De-NaN/PalGuard`
- Review date: 2026-07-23 (Asia/Tokyo)
- Requested model in the execution instruction: `GPT-5.6 Sol`, effort `mid`
- Actual execution surface: Codex App with `GPT-5`; no model switch to Sol was available
- Review branch: `review/palworld-1.0-official-mod-spec-sol`
- Review base: `7afaed056980fee63399b6911d4359df3303abbf`
- Stage 1 audit reviewed: `docs/audits/PALWORLD_1_0_OFFICIAL_MOD_SPEC_AUDIT.md`
- Stage 1 audit commit: `7afaed056980fee63399b6911d4359df3303abbf`
- Evidence access date: `2026-07-23`
- Review scope: evidence integrity, terminology, client/server separation, Workshop ownership, PAK/IoStore, `InstallRule`, configuration mutation, legacy boundaries, decision matrix, and Stage 2 gate
- Out of scope: implementation, real Palworld or Steam filesystem access, save data, SteamCMD, package extraction, `InstallRule` execution, configuration mutation, dependency changes, source/test/README changes, push, merge, PR, release, stash, amend, rebase, and force operations

## 3. Scope

This review evaluates whether the Stage 1 audit can safely serve as a pre-design specification. It does not re-run the former PalGuard MOD manager or treat community convention as official behavior.

The review uses the following evidence classes:

- `OFFICIAL_CONFIRMED`: a claim stated by Pocketpair's official Palworld documentation or by Valve/Epic documentation for the generic behavior being described.
- `REPOSITORY_CONFIRMED`: a fact observed in the PalGuard repository at the review base.
- `TOOL_REPOSITORY_CONFIRMED`: a claim stated by Pocketpair's official `PalworldModUploader` repository, limited to the scope of that tool or its creator documentation.
- `COMMUNITY_REPORTED`: a non-official observation; no community report was used to authorize behavior.
- `INFERRED`: a PalGuard safety or design conclusion derived from confirmed facts.
- `UNKNOWN`: not established by the reviewed evidence.

The review treats a missing contract as `UNKNOWN`, not as permission to infer a permissive behavior.

## 4. Repository and Commit Verification

The review start gate passed:

- The working tree was clean before the review branch was created.
- `7afaed056980fee63399b6911d4359df3303abbf` exists and is the Stage 1 audit commit.
- `docs/audits/PALWORLD_1_0_OFFICIAL_MOD_SPEC_AUDIT.md` is present in that commit.
- Branch `review/palworld-1.0-official-mod-spec-sol` was created from that exact commit.
- No existing stash was inspected or changed.
- `AGENTS.md` is absent from the repository working tree. It was not created; the user-supplied task contract was applied.

Repository facts confirmed during this review:

- `src/main/index.ts` contains the hardened static containment BrowserWindow and no application IPC registration.
- `src/preload/index.ts` is side-effect-free (`export {}`), and the preload declaration is not a renderer bridge.
- `src/renderer/src/App.tsx` reaches only `EmergencyContainment`.
- `tests/containment/static-containment.test.mjs` rejects the former privileged channels and Palworld-targeted legacy entry points in source and built bundles.
- `docs/EMERGENCY_SAFETY_NOTICE.md` states that Palworld files, MOD/PAK files, logs, save data, and configuration are not accessed or modified.
- The repository is therefore a static containment build, not an active MOD manager.

## 5. Evidence Sample Review

Twenty-two high-impact Stage 1 claims were checked against the cited source pages rather than search snippets. The result is that the safety conclusion is supported, with the limited corrections recorded in Findings.

| ID | Claim sampled from Stage 1 | Source checked | Evidence class | Result | Review note |
| --- | --- | --- | --- | --- | --- |
| ES-01 | The official loader and Workshop integration were introduced with v0.7 | Pocketpair `01-General.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | The page states the December 2025 v0.7 introduction. |
| ES-02 | Five official loader types are documented | Pocketpair `01-General.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | Paks, Lua, LogicMods, UE4SS core, and PalSchema-dependent mods are listed. |
| ES-03 | The supported platforms are Windows Steam and Windows dedicated server | Pocketpair `01-General.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | This is a tool/documentation scope claim, not proof of every runtime behavior. |
| ES-04 | Server-side mods are limited to the Windows dedicated server | Pocketpair Server Guide 1.0.0 | `OFFICIAL_CONFIRMED` | ACCEPT | The guide states this directly. |
| ES-05 | A client Workshop path example ends in app ID `1623730` | Pocketpair `02-Package.md`; Server Guide | `TOOL_REPOSITORY_CONFIRMED` / `OFFICIAL_CONFIRMED` | ACCEPT_WITH_CORRECTION | The example is not a universal absolute path; Stage 1 correctly records Steam library discovery as unknown. |
| ES-06 | Client package folders match the Steam item ID | Pocketpair `02-Package.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT_WITH_CORRECTION | Correct for the documented client layout; it must not be generalized to the server folder contract. |
| ES-07 | A server package may use any folder name when `Info.json` is directly under it | Pocketpair Server Guide 1.0.0 | `OFFICIAL_CONFIRMED` | ACCEPT | This is explicitly limited to the default server `Mods/Workshop` layout. |
| ES-08 | Direct `Info.json` presence identifies an official package directory | Pocketpair `02-Package.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT_WITH_CORRECTION | It identifies a package-format candidate, not Steam ownership or PalGuard ownership. |
| ES-09 | `PackageName` is not strictly unique across Workshop items | Pocketpair `04-Tech.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | The documented duplicate behavior supports composite identity. |
| ES-10 | Uploader validation requires readable JSON, alphanumeric `PackageName`, and an `InstallRule` with `Type` and `Targets` | Pocketpair `03-ModUploader.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | The scope is uploader validation, not a complete runtime JSON Schema. |
| ES-11 | The schema key is singular `InstallRule` and its value is an array | Pocketpair `02-Package.md`; `04-Tech.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT_WITH_CORRECTION | The server guide uses plural `InstallRules` in prose; Stage 1 correctly preserves the singular JSON key. |
| ES-12 | `IsServer: true` marks a rule intended for a dedicated server | Pocketpair Server Guide; `03-ModUploader.md`; `04-Tech.md` | `OFFICIAL_CONFIRMED` / `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | The audit correctly treats it as a declaration, not as permission for PalGuard to execute the rule. |
| ES-13 | Official destinations are documented for UE4SS, Lua, PalSchema, LogicMods, and Paks | Pocketpair Server Guide; `04-Tech.md` | `OFFICIAL_CONFIRMED` / `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | Destination mapping is confirmed; arbitrary target-path security is not. |
| ES-14 | `PalModSettings.ini` contains the global flag, `WorkshopRootDir`, and repeated `ActiveModList` | Pocketpair Server Guide; `04-Tech.md` | `OFFICIAL_CONFIRMED` / `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | Encoding, comments, duplicate lines, and write atomicity remain unknown. |
| ES-15 | Dedicated-server mods apply after restart and `InstallManifest.json` is created under `ManagedMods` | Pocketpair Server Guide 1.0.0 | `OFFICIAL_CONFIRMED` | ACCEPT_WITH_CORRECTION | Creation event and path are confirmed; manifest authority, schema, and rollback semantics are not. See SR-P2-001. |
| ES-16 | Version changes trigger reinstall and `DebugMode` forces reinstall on launch | Pocketpair `03-ModUploader.md`; `04-Tech.md` | `TOOL_REPOSITORY_CONFIRMED` | ACCEPT | Stage 1 correctly preserves plain-string comparison and unknown partial-failure behavior. |
| ES-17 | Steam may update existing Workshop items before launch and newly subscribed items may download after launch | Valve Workshop Implementation Guide | `OFFICIAL_CONFIRMED` | ACCEPT | This supports the audit's race guard and stable-state requirement. |
| ES-18 | Steam requires waiting for `DownloadItemResult_t` before disk access after an initiated download/update | Valve Workshop Implementation Guide | `OFFICIAL_CONFIRMED` | ACCEPT | The audit correctly applies this as a Steam lifecycle constraint, not ownership proof. |
| ES-19 | `GetItemInstallInfo` returns an absolute installed folder and timestamp | Valve `ISteamUGC` | `OFFICIAL_CONFIRMED` | ACCEPT | The API is evidence for installed state/path, not a PalGuard write grant. |
| ES-20 | Unreal PAK and IoStore are distinct generic packaging mechanisms | Epic PAK and Zen Loader documentation | `OFFICIAL_CONFIRMED` | ACCEPT | The audit does not convert this generic engine fact into a Palworld IoStore claim. |
| ES-21 | Palworld 1.0 IoStore use for official MODs is unconfirmed | Pocketpair sources plus Epic generic sources | `UNKNOWN` | ACCEPT | This is the required fail-closed result. |
| ES-22 | Disabling old MODs is not equivalent to removal before 1.0 | Pocketpair 1.0 MOD announcement | `OFFICIAL_CONFIRMED` | ACCEPT | The audit correctly separates disable, uninstall, residual detection, and quarantine. |

No sampled claim justified executing an installation rule, writing `PalModSettings.ini`, editing `ActiveModList`, trusting `InstallManifest.json` as sole ownership proof, or mutating Steam-managed content.

## 6. Official Terminology Review

| Term | Official/schema usage | Stage 1 assessment | Sol correction / canonical internal treatment |
| --- | --- | --- | --- |
| `Info.json` | File directly under a package directory; metadata consumed by the loader | ACCEPT | Treat as untrusted package metadata and preserve raw/unknown fields. |
| `PackageName` | Loader key in `Info.json`; also used in some deployed folder names | ACCEPT | Never use as the sole global identity or ownership proof. |
| `InstallRule` | Singular JSON field containing an array of rule objects | ACCEPT | Canonical parser key is exactly `InstallRule`. |
| `InstallRules` | Plural prose in the Server Guide; concept wording in documentation | ACCEPT_WITH_CORRECTION | Do not invent an `InstallRules` JSON key. Preserve source wording in evidence notes. |
| `InstallManifest.json` | Server guide confirms automatic creation and location after restart | ACCEPT_WITH_CORRECTION | Canonical artifact name is exact; schema, authority, and rollback meaning remain `UNKNOWN`. |
| `PalModSettings.ini` | Loader configuration file under `Mods` | ACCEPT | External/game-managed configuration; no Stage 2 write authority. |
| `ActiveModList` | Repeated entries containing `PackageName` values | ACCEPT | Model as membership/enablement evidence; order semantics remain unknown. |
| `WorkshopRootDir` | Absolute directory setting or launch option for server; client handling documented separately | ACCEPT | Keep client and server target profiles separate. |
| `ManagedMods` | Server-side directory containing the documented generated manifest | ACCEPT_WITH_CORRECTION | Treat as a path observation, not proof that PalGuard owns deployed files. |
| `NativeMods` | Documented destination root for UE4SS-related installs | ACCEPT | Destination evidence only; not PalGuard ownership. |
| `LogicMods` | Official install type and destination category | ACCEPT | Do not infer ownership for loose existing files. |
| `~WorkshopMods` | Documented destination for Paks | ACCEPT | Group archive evidence by package where possible; do not manage individual archives. |

The Stage 1 canonical internal representation should use `InstallRule` for the parsed field and retain a separate source-note flag for prose mentions of `InstallRules`.

## 7. Client Contract Review

**Decision: `ACCEPT_WITH_CORRECTION`**

Confirmed:

- The official loader documentation lists Windows Steam as a supported platform.
- The client Workshop content example uses app ID `1623730`.
- The client package-folder convention is documented as the Steam item ID in the Pocketpair tool repository.
- Client users are directed to enable mods through Mod Management.
- The official loader installs/copies enabled content when Palworld starts.

Not confirmed:

- A universal absolute client Workshop path across Steam libraries.
- The exact generated client configuration path and write timing.
- Client live reload.
- Client/server MOD synchronization or join-time equality.
- Whether a server distributes or automatically installs its MOD set to clients.

Required correction: keep all client findings labelled as client-specific and tool-repository-backed where applicable. Never use the client item-ID folder convention to classify a server package or to prove ownership.

## 8. Windows Dedicated Server Contract Review

**Decision: `ACCEPT_WITH_CORRECTION`**

Confirmed by the Server Guide 1.0.0:

- Server-side MOD support is documented for the Windows dedicated server.
- The default source is `Mods/Workshop` beside the server executable.
- A default server package may use any folder name when `Info.json` is directly under it.
- `WorkshopRootDir` or `-workshopdir` can point to an explicit Workshop directory.
- `bGlobalEnableMod`, repeated `ActiveModList`, and `PackageName` matching are documented.
- Restart is required; the guide documents the generated `Mods/ManagedMods/<PackageName>/InstallManifest.json` path.
- The guide documents deployment destinations and the `IsServer` server-design check.

Required correction: state only that the manifest is created at that path during the server restart/deployment flow. Its schema, authority, ownership meaning, uninstall completeness, and rollback semantics remain `UNKNOWN`.

## 9. Steam Workshop Review

**Decision: `ACCEPT_WITH_CORRECTION`**

Valve's generic contract confirms subscription, installation, update, download callbacks, installed-folder lookup, and temporary server copies. It does not give PalGuard authority to alter Steam-managed content. The audit's read-only source boundary is therefore the correct PalGuard policy.

The following distinctions are preserved:

- Steam PublishedFileId/item ID is not the same identifier as Palworld `PackageName`.
- Steam installed-folder evidence is not PalGuard ownership proof.
- A download/update is not stable until the appropriate Steam state/callback is available.
- Unsubscribe timing does not prove that every residual file is gone.
- A server-cached Workshop copy and a Steam-managed client source are different ownership contexts.

Required correction: use “Steam-managed source” as an ownership-policy term, not as a claim that every file under a path is safe, current, or exclusively Steam-owned.

## 10. Metadata Contract Review

### 10.1 Info.json

**Decision: `ACCEPT`**

The audit correctly treats `Info.json` as package metadata and not as a trusted execution policy. The reviewed documents do not publish a complete JSON Schema, duplicate-key policy, encoding policy, signature requirement, or unknown-field policy. Bounded parsing, raw-byte preservation, and explicit malformed/unsupported states are appropriate Stage 2 requirements.

### 10.2 PackageName

**Decision: `ACCEPT`**

`PackageName` is a loader key and a declared relationship value. The tool repository states that it need not be strictly unique; duplicate selection order is not guaranteed. The audit correctly requires target, path, Workshop evidence, digest, version, and ownership state to be kept separately.

### 10.3 InstallRule / InstallRules

**Decision: `ACCEPT_WITH_CORRECTION`**

The singular JSON field `InstallRule` is confirmed as an array with `Type`, `Targets`, and optional `IsServer` in the Pocketpair tool documentation. The Server Guide uses plural `InstallRules` in prose. The audit's parser decision is correct: parse only the exact schema key `InstallRule` and never execute it.

Required correction: provenance must make clear that documented fields and uploader validation come from the official tool repository, while server deployment behavior comes from the Server Guide. Neither source documents a complete security grammar for `Targets`.

### 10.4 InstallManifest.json

**Decision: `ACCEPT_WITH_CORRECTION`**

The path and creation event are supported. The audit must not promote the manifest to an authority, ownership proof, rollback log, or cross-platform contract. The safe Stage 2 representation is an observed artifact with unknown schema and unknown authority.

## 11. PalModSettings.ini Review

**Decision: `ACCEPT`**

The documented fields and examples are accurately reproduced. The client is operated through Mod Management, while the server guide describes direct configuration. The audit correctly refuses to infer safe third-party writes from the existence of the file.

Still unknown: encoding, newline and comment preservation, duplicate-key semantics, ordering, concurrent writes, process locking, atomicity, backup, rollback, and recovery. Stage 2 must remain read-only for this file.

## 12. ActiveModList Review

**Decision: `ACCEPT`**

The audit correctly records repeated `ActiveModList` lines as PackageName membership and does not promote their order to a load-order contract. No reviewed source establishes duplicate-line behavior, missing-entry behavior, dependency insertion, or client/server equivalence. Editing and reordering remain blocked.

## 13. PAK Review

**Decision: `ACCEPT`**

Pocketpair documents Paks as an official package type and documents the `Pal\Content\Paks\~WorkshopMods` destination. That does not establish ownership for arbitrary `.pak` files under `Pal\Content\Paks`.

The Stage 1 decision to treat `.pak` artifacts as opaque, group them by package evidence where possible, and never toggle or delete them individually is supported and conservative. Unsupported, encrypted, malformed, or partial archives must remain unknown rather than conflict-free.

## 14. IoStore Review

**Decision: `UNKNOWN`**

Epic confirms the generic Unreal relationship between PAK and IoStore containers, including `.utoc` and `.ucas`. The reviewed Pocketpair sources do not establish that Palworld 1.0 official MOD packages use IoStore, what the Palworld package unit would be, or whether `.utoc` and `.ucas` may be independently managed.

The Stage 1 audit does not make that unsupported Palworld claim and correctly blocks archive mutation. No correction changes this decision.

## 15. Dependency and Load Order Review

### Dependency

**Decision: `UNKNOWN`**

`Dependencies` is documented as an array of package names, and the Server Guide mentions prerequisite MODs. Required/optional semantics, version constraints, cycles, failure behavior, item synchronization, and client/server equality are not specified. A partial declaration graph may be displayed; a satisfiability or compatibility result may not be claimed.

### Load order

**Decision: `UNKNOWN`**

Multiple `ActiveModList` entries are documented, but order semantics are not. The documented lack of guaranteed selection order for duplicate PackageName values further prevents a safe winner model. Stage 1 correctly blocks reordering and Winner claims.

## 16. Legacy Mod Boundary Review

**Decision: `ACCEPT`**

The audit correctly separates official packages from manually placed PAKs, loose UE4SS/Lua/LogicMods/PalSchema trees, and ownership-unknown residual files. Official support for a package type does not prove that an existing loose installation was placed by the official loader or is safe to modify.

The 1.0 migration warning supports keeping disabling, uninstall, residual detection, quarantine, and ownership-unknown states separate. No automatic deletion or movement of legacy files is authorized.

## 17. Ownership and Deletion Boundary

**Decision: `ACCEPT`**

The Stage 1 boundary is correctly stricter than the official operator guidance. Pocketpair may document that an operator can delete a server Workshop folder, but that instruction is not a delegated authorization for PalGuard. PalGuard lacks a positive ownership, transaction, backup, rollback, and recovery contract for arbitrary source or deployed files.

The required correction is terminological: “game-managed” should be read as an external deployment destination, not as PalGuard ownership. Unknown ownership remains read-only and non-actionable.

## 18. Security Boundary Review

**Decision: `ACCEPT`**

The audit's path, reparse-point, archive, duplicate-key, partial-download, process-running, update-race, configuration transaction, and game-file protection boundaries are safety requirements and inferences, not claims that Pocketpair has specified every threat. The document generally labels those boundaries as `UNKNOWN` or `INFERRED` and does not execute them.

The current static containment repository state is consistent with this fail-closed boundary. The review found no instruction in Stage 1 to weaken containment or to access real user paths.

## 19. Stage 1 Decision Matrix

| # | Subject | Decision | Reason | Evidence | Risk | Required correction | Stage impact |
| ---: | --- | --- | --- | --- | --- | --- | --- |
| 1 | Stage 1 Executive Decision | ACCEPT_WITH_CORRECTION | Fail-closed read-only direction is supported | Sections 5–18 and evidence samples | Overclaiming a manifest role could mislead later design | Narrow the manifest statement | No implementation change |
| 2 | Client Mod Contract | ACCEPT_WITH_CORRECTION | Client scope and unknown synchronization are separated | Server Guide; Pocketpair tool docs | Client/server conflation remains a future risk | Keep client item-ID convention client-only | Read-only target-specific model |
| 3 | Windows Dedicated Server Contract | ACCEPT_WITH_CORRECTION | Server flow is directly documented | Server Guide 1.0.0 | Manifest authority is not documented | Record creation/path only | Read-only server profile |
| 4 | Workshop Contract | ACCEPT_WITH_CORRECTION | Steam lifecycle is correctly separated from Palworld ownership | Valve Steamworks docs | External state can be mistaken for ownership | Keep source read-only and evidence-based | No Workshop mutation |
| 5 | `Info.json` Contract | ACCEPT | Package metadata and unknown schema are correctly handled | Pocketpair `02-Package.md`, `03-ModUploader.md` | Malformed policy remains unknown | Preserve raw/unknown fields | Bounded parser only |
| 6 | `PackageName` Contract | ACCEPT | Non-unique loader key is correctly modelled | Pocketpair `04-Tech.md` | Collision and selection order remain unknown | Composite identity | No sole-key ownership |
| 7 | `InstallRule` / `InstallRules` Contract | ACCEPT_WITH_CORRECTION | Singular schema key and plural prose are identified | Pocketpair docs | Provenance could be collapsed in prose | Preserve source-level provenance | Parse/display only |
| 8 | `InstallManifest.json` Contract | ACCEPT_WITH_CORRECTION | Creation path is confirmed, authority is not | Server Guide | Trusting it could misclassify ownership | Mark schema/authority unknown | Observation only |
| 9 | `PalModSettings.ini` Contract | ACCEPT | Fields are documented but write semantics are not | Server Guide; `04-Tech.md` | Corrupt/concurrent write risk | Read-only | No writer in Stage 2 |
| 10 | `ActiveModList` Contract | ACCEPT | Membership is documented; order is not | Server Guide; `04-Tech.md` | Reordering could change load behavior | No edit/reorder | Membership evidence only |
| 11 | PAK Contract | ACCEPT | Official destination is documented; arbitrary ownership is not | Pocketpair docs; Epic generic PAK docs | Game PAK mutation risk | Opaque artifacts | No per-file mutation |
| 12 | IoStore Contract | UNKNOWN | Palworld-specific use is not established | Epic generic docs only | False support claim | Keep unknown | No parser/manager |
| 13 | Dependency Model | UNKNOWN | Only names/prerequisites are documented | Pocketpair package/server docs | False satisfiability or compatibility | Partial graph only | No resolver |
| 14 | Load Order Model | UNKNOWN | No safe order contract is documented | Pocketpair technical docs | False Winner guidance | No reorder/winner | Blocked |
| 15 | Runtime Guard | ACCEPT | Startup/restart and Steam update races support process/stability guards | Pocketpair; Valve | Live mutation would race external loaders | Fail closed | Read-only snapshots |
| 16 | Legacy Mod Boundary | ACCEPT | Loose files are separated from official packages | Pocketpair 1.0 warning and package docs | Residual files have unknown ownership | No auto-delete/move | Separate source states |
| 17 | Ownership Model | ACCEPT | Composite evidence and unknown ownership are required | Client/server and Workshop evidence | Single-field ownership is unsafe | Qualify “game-managed” | Composite identity |
| 18 | Safe Management Boundary | ACCEPT | No write/delete/execute operations are authorized | Stage 1 decisions; repository containment | Future scope creep | Preserve fail-closed rules | No mutation |
| 19 | Proposed Domain Model | ACCEPT_WITH_CORRECTION | Target/evidence/ownership/unknown states are suitable | Stage 1 proposed model | External “managed” wording may be confused with PalGuard ownership | Qualify state names/docs | Read-only model |
| 20 | Stage 2 Decision | ACCEPT | Candidate A follows from unresolved contracts | Stage 1 unknowns and this review | Filesystem prototype would operationalize unknowns | Gate to read-only domain model | `GO_READ_ONLY_DOMAIN_MODEL` |

## 20. Findings

### SR-P2-001 — InstallManifest role is stated more strongly than the cited source

- Severity: `P2`
- Location: Stage 1 Sections 9.4, 17 item 16, Appendix A, and Appendix B
- Claim checked: `InstallManifest.json` is used as part of managed deployment state.
- Evidence checked: Pocketpair Server Guide 1.0.0, which confirms automatic creation at `Mods/ManagedMods/<PackageName>/InstallManifest.json` during server restart/deployment.
- Problem: The cited page establishes creation, location, and timing, but does not publish the schema, authority, ownership semantics, rollback meaning, or the proposition that PalGuard may rely on it as a managed-state authority.
- Impact: A future implementer could promote the manifest to an ownership proof or uninstall/rollback authority despite the later Stage 1 safety text rejecting that use.
- Required correction: Replace the claim with “the server loader creates an `InstallManifest.json` artifact at the documented path; schema, authority, ownership, and rollback semantics are `UNKNOWN`.” Mark any stronger role as `INFERRED` only if retained as a design hypothesis.

### SR-P2-002 — Provenance should remain explicit where official runtime and tool-repository claims are combined

- Severity: `P2`
- Location: Stage 1 Sections 5.1, 9.1, 9.3, and the combined claims in Sections 17 and 20.4
- Claim checked: the official loader contract confirms package schema, uploader validation, runtime deployment, and all type semantics as one undifferentiated official fact.
- Evidence checked: Pocketpair Server Guide for server runtime behavior; Pocketpair `PalworldModUploader` repository for creator/tool documentation and uploader validation.
- Problem: Appendix A generally preserves the distinction, but some narrative paragraphs use `OFFICIAL_CONFIRMED` for a combined claim whose parts have different source scopes.
- Impact: A later reader may assume that tool uploader validation is a complete game-runtime schema or that creator documentation defines client/server behavior not stated by the Server Guide.
- Required correction: Keep `TOOL_REPOSITORY_CONFIRMED` attached to uploader validation, package layout, and creator guidance; use `OFFICIAL_CONFIRMED` for the Server Guide runtime statements; retain both when a conclusion combines them.

### SR-P2-003 — “Game-managed” needs an ownership qualifier in the path matrix

- Severity: `P2`
- Location: Stage 1 Appendix B and Sections 16.5/20.4
- Claim checked: deployed official MOD destinations are `Game-managed` while not PalGuard-managed.
- Evidence checked: Pocketpair destination mapping and repository ownership policy.
- Problem: “Game-managed” is a useful internal category, but the official sources establish loader destinations, not a positive ownership grant to PalGuard or a universal ownership manifest for every file already present there.
- Impact: A domain model could incorrectly convert a destination category into permission to delete or rewrite a deployed file.
- Required correction: Rename or qualify the category as `Official-loader/game-deployment destination; PalGuard ownership not established`. Keep deletion disallowed unless a future PalGuard ownership proof exists.

### SR-P3-001 — The `InstallRule`/`InstallRules` terminology variance should be repeated in the executive terminology summary

- Severity: `P3`
- Location: Stage 1 Executive Decision and terminology summary
- Claim checked: `InstallRule` is the canonical schema key while `InstallRules` appears in prose.
- Evidence checked: Pocketpair `02-Package.md`, `04-Tech.md`, and Server Guide 1.0.0.
- Problem: The technical sections are clear, but a summary reader could miss that the plural form is documentation prose rather than a second accepted JSON field.
- Impact: Low; the implementation decision later in the audit is already safe.
- Required correction: Add one explicit sentence to the executive terminology summary: “Schema key: `InstallRule`; `InstallRules` is prose terminology only.”

### Finding Totals

| Severity | Count |
| --- | ---: |
| P0 | 0 |
| P1 | 0 |
| P2 | 3 |
| P3 | 1 |
| Total | 4 |

## 21. Required Corrections

The following corrections are required before Stage 1 is used as an unqualified design reference:

1. Narrow every `InstallManifest.json` claim to confirmed creation/path/timing. Keep schema, authority, ownership, uninstall, rollback, and client scope as `UNKNOWN`.
2. Preserve `OFFICIAL_CONFIRMED` versus `TOOL_REPOSITORY_CONFIRMED` at narrative claim boundaries, not only in the evidence appendix.
3. Qualify `game-managed` as an external official-loader destination, not as PalGuard ownership.
4. Add the singular-schema/plural-prose terminology note to the executive summary.

These are document corrections for the original audit. This review does not modify the original audit document, source, tests, package metadata, or README files.

## 22. Stage 2 Gate

**Gate: `GO_READ_ONLY_DOMAIN_MODEL`**

Stage 2 may begin only with an Electron/React-independent, read-only Domain/Application model and synthetic fixtures. It may define:

- target-specific client and Windows dedicated-server records;
- composite package identity;
- evidence levels and source provenance;
- untrusted bounded metadata snapshots;
- `InstallRule` display/parsing states without execution;
- ownership-unknown and external-managed states;
- downloading/updating/process-running/unsupported/malformed states;
- partial dependency declarations and unresolved load-order semantics;
- immutable snapshots and user-visible evidence reasons.

Stage 2 may not yet:

- discover real Steam libraries or Palworld installations automatically;
- read save data or access a real Palworld environment;
- write `PalModSettings.ini`, `ActiveModList`, or `InstallManifest.json`;
- execute `InstallRule` or copy/deploy package contents;
- mutate Steam Workshop source content;
- rename, move, delete, quarantine, or toggle `.pak`, `.utoc`, or `.ucas` files;
- claim IoStore support, dependency resolution, load-order safety, client/server synchronization, or rollback.

`GO_FULL_DOMAIN_MODEL` is not justified because write contracts and ownership semantics remain incomplete. `NO_GO` is not required because a read-only domain model can represent the unknowns without operationalizing them.

## 23. Final Recommendation

Keep the Stage 1 audit's fail-closed direction and Candidate A recommendation. Apply the four Required Corrections as documentation maintenance before treating the audit as design canonical. Do not create a filesystem prototype or re-enable PalGuard mutation features.

The recommended sequence is:

1. Correct the Stage 1 audit wording in a later, separately authorized documentation change.
2. Design and test a target-specific read-only Domain/Application contract.
3. Preserve unknown and unsupported states as first-class outcomes.
4. Reassess real filesystem detection only after ownership, package identity, process/update guards, and archive grouping are explicitly represented.

## Appendix A. Checked Sources

| Source | Owner | URL | Published date | Updated date | Accessed | Scope used | Contradiction / limitation |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Installing Mods on a Server, Palworld Server Guide 1.0.0 | Pocketpair, Inc. | https://docs.palworldgame.com/settings-and-operation/mod/ | Version 1.0.0; page date not shown | Not shown | 2026-07-23 | Windows dedicated-server scope, paths, settings, restart, deployment, manifest creation, version update, removal guidance | Server-specific; does not publish complete manifest/schema/security semantics |
| `01-General.md` | Pocketpair official repository | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/01-General.md | December 2025 v0.7 stated | Not shown | 2026-07-23 | Official loader origin, five types, supported platforms | Creator/tool documentation; not a complete runtime contract |
| `02-Package.md` | Pocketpair official repository | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/02-Package.md | Not shown | Not shown | 2026-07-23 | Package folder, client Workshop layout, item-ID folder, `Info.json`, schema example | Client folder convention must not be generalized to server |
| `03-ModUploader.md` | Pocketpair official repository | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/03-ModUploader.md | Not shown | Not shown | 2026-07-23 | Uploader validation, `PackageName`, `IsServer`, version/debug guidance | Uploader validation is not a complete game-runtime schema |
| `04-Tech.md` | Pocketpair official repository | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/04-Tech.md | Not shown | Not shown | 2026-07-23 | `PalModSettings.ini`, `ActiveModList`, PackageName collisions, `InstallRule`, destinations, install/update behavior | Tool/creator documentation; unsupported path grammar remains unknown |
| Palworld 1.0 — Official Release Changelog | Pocketpair via Steam Community | https://steamcommunity.com/app/1623730/announcements/detail/686383649529010624 | 2026-07-09 | Not shown | 2026-07-23 | General MOD risk warning | Warning, not a package schema |
| Important: About MODs and 1.0! | Pocketpair via Steam Community | https://steamcommunity.com/app/1623730/announcements/detail/1811772772360578 | 2026-07-08 | Not shown | 2026-07-23 | Legacy MOD residuals, manual cleanup warning, backup, one-by-one reinstall | Operator safety guidance; does not grant PalGuard deletion authority |
| Steam Workshop Implementation Guide | Valve | https://partner.steamgames.com/doc/features/workshop/implementation | Not shown | Not shown | 2026-07-23 | Subscription, update timing, callbacks, server temporary copies, SteamCMD scope | Generic Steam contract, not Palworld-specific loader behavior |
| `ISteamUGC` Interface | Valve | https://partner.steamgames.com/doc/api/isteamugc?language=english | Not shown | Not shown | 2026-07-23 | Installed folder and timestamp | API evidence is not ownership proof |
| Packaging Your Project | Epic Games | https://dev.epicgames.com/documentation/en-us/unreal-engine/packaging-your-project | Unreal Engine 5.8 documentation | Not shown | 2026-07-23 | Generic PAK archive meaning | Does not prove Palworld PAK layout or MOD ownership |
| Zen Loader in Unreal Engine | Epic Games | https://dev.epicgames.com/documentation/en-us/unreal-engine/zen-loader-in-unreal-engine | Unreal Engine 5.8 documentation | Not shown | 2026-07-23 | Generic `.utoc`/`.ucas` relationship | Does not prove Palworld 1.0 IoStore use |

## Appendix B. Checked Claims

The following claim ledger is the compact traceability set for the 22 evidence samples. All dates are access dates unless otherwise stated.

| Claim ID | Classification | Source / section | Published | Updated | Accessed | Confidence | Review disposition |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ES-01 | TOOL_REPOSITORY_CONFIRMED | `01-General.md`, introduction | December 2025 v0.7 stated | Not shown | 2026-07-23 | High | Accepted; retain tool-source provenance |
| ES-02 | TOOL_REPOSITORY_CONFIRMED | `01-General.md`, First Step | Not shown | Not shown | 2026-07-23 | High | Accepted |
| ES-03 | TOOL_REPOSITORY_CONFIRMED | `01-General.md`, Supported Platforms | Not shown | Not shown | 2026-07-23 | High | Accepted; scope-limited |
| ES-04 | OFFICIAL_CONFIRMED | Server Guide, opening note | Version 1.0.0 | Not shown | 2026-07-23 | High | Accepted |
| ES-05 | TOOL_REPOSITORY_CONFIRMED / OFFICIAL_CONFIRMED | `02-Package.md`; Server Guide client path tip | Not shown / Version 1.0.0 | Not shown | 2026-07-23 | High | Accepted with non-universal-path correction |
| ES-06 | TOOL_REPOSITORY_CONFIRMED | `02-Package.md`, Workshop Content Directory | Not shown | Not shown | 2026-07-23 | High for client layout | Accepted with target separation |
| ES-07 | OFFICIAL_CONFIRMED | Server Guide, Placing Workshop Mods | Version 1.0.0 | Not shown | 2026-07-23 | High | Accepted; default server layout only |
| ES-08 | TOOL_REPOSITORY_CONFIRMED | `02-Package.md`, Info.json File | Not shown | Not shown | 2026-07-23 | High | Accepted as package recognition, not ownership |
| ES-09 | TOOL_REPOSITORY_CONFIRMED | `04-Tech.md`, Package Name | Not shown | Not shown | 2026-07-23 | High | Accepted |
| ES-10 | TOOL_REPOSITORY_CONFIRMED | `03-ModUploader.md`, upload checks | Not shown | Not shown | 2026-07-23 | High for uploader | Accepted with runtime-scope boundary |
| ES-11 | TOOL_REPOSITORY_CONFIRMED / OFFICIAL_CONFIRMED | `02-Package.md`; `04-Tech.md`; Server Guide prose | Not shown / Version 1.0.0 | Not shown | 2026-07-23 | High | Accepted with terminology correction |
| ES-12 | OFFICIAL_CONFIRMED / TOOL_REPOSITORY_CONFIRMED | Server Guide troubleshooting; `03-ModUploader.md`; `04-Tech.md` | Version 1.0.0 / Not shown | Not shown | 2026-07-23 | High | Accepted |
| ES-13 | OFFICIAL_CONFIRMED / TOOL_REPOSITORY_CONFIRMED | Server Guide deployment; `04-Tech.md` types | Version 1.0.0 / Not shown | Not shown | 2026-07-23 | High | Accepted; target semantics remain incomplete |
| ES-14 | OFFICIAL_CONFIRMED / TOOL_REPOSITORY_CONFIRMED | Server Guide settings; `04-Tech.md` configuration | Version 1.0.0 / Not shown | Not shown | 2026-07-23 | High | Accepted |
| ES-15 | OFFICIAL_CONFIRMED | Server Guide, Deploy Mods by Restarting | Version 1.0.0 | Not shown | 2026-07-23 | High for creation/path; low for authority | Accepted with required correction |
| ES-16 | TOOL_REPOSITORY_CONFIRMED | `03-ModUploader.md`; `04-Tech.md`, Updating Mods | Not shown | Not shown | 2026-07-23 | High | Accepted |
| ES-17 | OFFICIAL_CONFIRMED | Steam Workshop Implementation Guide, Item Installation | Not shown | Not shown | 2026-07-23 | High | Accepted |
| ES-18 | OFFICIAL_CONFIRMED | Steam Workshop Implementation Guide, DownloadItem | Not shown | Not shown | 2026-07-23 | High | Accepted |
| ES-19 | OFFICIAL_CONFIRMED | `ISteamUGC::GetItemInstallInfo` | Not shown | Not shown | 2026-07-23 | High | Accepted |
| ES-20 | OFFICIAL_CONFIRMED | Epic PAK and Zen Loader docs | Unreal Engine 5.8 | Not shown | 2026-07-23 | High as generic engine fact | Accepted with Palworld boundary |
| ES-21 | UNKNOWN | No reviewed Pocketpair source; Epic generic docs only | N/A | N/A | 2026-07-23 | High | Accepted; keep unknown |
| ES-22 | OFFICIAL_CONFIRMED | Pocketpair 1.0 MOD announcement | 2026-07-08 | Not shown | 2026-07-23 | High | Accepted |

No `COMMUNITY_REPORTED` claim was used as a design authorization. No source contradiction supports a more permissive mutation policy.
