# Stage 2-A — Read-only Domain Synthetic Fixture Contract

These fixtures define synthetic facts for Stage 2-B pure validators, mappers, diagnostics, and Shared DTO tests. They are not real Palworld files, are not copied from a user environment, and must never cause filesystem, Steam, process, network, IPC, or mutation access.

Fixture source: in-memory object/byte descriptions only.
Target contract: every fixture has an explicit expected target; no fixture may use implicit auto-detection.
Safety contract: all writes, deletion, execution, enable/disable, deployment, parsing of real PAK/IoStore data, and authority claims remain blocked.

## Common fixture assertions

Every fixture test must verify:

- the `Fixture ID` remains stable;
- the target is explicit and is not inferred from `IsServer` alone;
- provenance and technology are separate fields;
- deployment context, ownership evidence, external management authority, external deletion authority, and PalGuard operation authority are separate;
- every package snapshot carries an authority summary with `palguardOperation: 'none'`; `steam` and `none` are values from different unions;
- package identity is `stable`, `observation-only`, or `ambiguous`; stable keys never use `PackageName` or an absolute path alone, and content snapshot digests are separate;
- every package and diagnostic evidence ID resolves to a synthetic entry in the bounded evidence registry;
- unknown values remain explicit and are not converted to empty/false/zero/supported;
- digest and presence summaries use explicit `known`/`unknown`/`not-observed` or equivalent variants; absence is never an empty array, zero, false, or empty digest;
- diagnostics use stable codes and message keys;
- any `Info.json`-like input is represented as a bounded synthetic parser-result record and is untrusted; Stage 2-B does not parse raw JSON text;
- raw bytes, arbitrary filesystem paths, and operation authority other than `palguardOperation: 'none'` do not enter the Shared DTO;
- `InstallRule` remains opaque and non-executable;
- `.pak`, `.utoc`, and `.ucas` are grouped as opaque artifacts, not individual management units;
- no fixture is treated as a real scan result or as permission to access a real environment.

## Fixture index

| ID | Scenario | Primary assertions |
| --- | --- | --- |
| `F-01` | valid-looking client Workshop package | client-specific item/root evidence; metadata is not ownership proof |
| `F-02` | valid-looking Windows dedicated-server package | server folder name is not an item ID; manifest remains unknown-schema observation |
| `F-03` | duplicate `PackageName` | composite identity and ambiguity; no winner |
| `F-04` | malformed `Info.json` | malformed is not unsupported/empty success |
| `F-05` | unknown `Info.json` fields | unknown-field preservation and bounded DTO summary |
| `F-06` | plural `InstallRules` field | canonical `InstallRule` only; no alias |
| `F-07` | unknown `InstallRule` type | opaque unsupported rule; no execution |
| `F-08` | ambiguous dependency declaration | partial graph and ambiguous match |
| `F-09` | unsupported `.utoc`/`.ucas` observation | opaque unsupported group; IoStore remains unknown |
| `F-10` | loose manual PAK, unknown ownership | separate manual artifact; no ownership inference |
| `F-11` | observed `InstallManifest` unknown schema | artifact observation only; no authority/rollback meaning |
| `F-12` | unsubscribed residual candidate | lifecycle observation separate from deletion authority |
| `F-13` | downloading/updating package | availability/race blocker, not malformed package |
| `F-14` | client/server target mismatch | explicit target wins; `IsServer` is not sole classifier |
| `F-15` | contradictory evidence | preserve competing facts; block stronger classification |
| `F-16` | completely unknown artifact | first-class unknown candidate, not empty result |

Each fixture record includes a bounded `evidenceRegistry`. Package `evidenceIds` and diagnostic `evidenceIds` are selected from that same fixture-local registry; validators reject a dangling or duplicate registry reference. The shorthand facts below must be materialized with the corresponding `authoritySummary`, identity discriminant, digest/presence variants, and evidence IDs when Stage 2-B tests are written.

## F-01 — Valid-looking client Workshop package

- **Purpose:** prove that a client-shaped package can be projected without treating metadata or item-folder evidence as ownership proof.
- **Input facts:** explicit target `steam-client`; a synthetic `parsed` parser-result record has `PackageName: "ClientExample"`, canonical `InstallRule` array with known-looking `pak` entry, and one `.pak` member; synthetic app ID `1623730`, item ID `123456789`; package directory evidence is the item-ID folder; no Steam API lifecycle callback and no raw JSON text.
- **Expected target:** `steam-client`.
- **Expected provenance:** `official-workshop` candidate, with evidence-backed status; not PalGuard-managed.
- **Expected technology:** `pak`.
- **Expected authority summary:** deployment context `steam-source-destination` or `official-loader-destination` only as context; ownership evidence `steam-managed-source-observed` if the synthetic runtime evidence says so, otherwise `insufficient`; external management `steam`/`official-loader`/`unknown`; external deletion `steam-or-platform-owner` or `unknown`; PalGuard operation authority `none`.
- **Expected identity/digest:** one complete Workshop app/item candidate may be `stable`; `PackageName` and the item-folder path are not sufficient alone; the package content snapshot digest is a separate `Digest` union value.
- **Expected support/validation/availability states:** support `supported` for the documented client package candidate; validation `valid-looking`; availability `unknown` because no lifecycle observation was supplied; lifecycle `not-observed`; process race `unknown`.
- **Expected diagnostics:** none for the basic projection, or `PROCESS_STATE_UNKNOWN` if the port requires a process-state observation for a later operation.
- **Fields that must remain UNKNOWN:** complete `Info.json` schema, target path grammar, ownership proof beyond supplied evidence, load order, dependency satisfiability, manifest scope, client live reload.
- **Operations that must remain blocked:** all filesystem access in the fixture runner; InstallRule execution; enable/disable/deploy/delete; winner/load-order claims; Steam mutation.

## F-02 — Valid-looking Windows dedicated-server package

- **Purpose:** prove server target separation and the documented-but-narrow manifest evidence.
- **Input facts:** explicit target `windows-dedicated-server`; package folder `ServerFriendlyName` under synthetic `Mods/Workshop`; synthetic `parsed` Info.json parser-result record; `PackageName: "ServerExample"`; canonical `InstallRule` with `IsServer: true`; synthetic manifest observation under `Mods/ManagedMods/ServerExample`; no raw JSON text.
- **Expected target:** `windows-dedicated-server`.
- **Expected provenance:** `official-workshop` or operator/server source candidate, depending on supplied observation; never inferred from folder name.
- **Expected technology:** `pak` or another explicitly declared synthetic technology; no automatic client technology.
- **Expected authority summary:** deployment context `official-loader-destination`; ownership evidence `official-loader-observed` only as deployment evidence, not proof of PalGuard ownership; external management `official-loader`/`operator`/`unknown`; external deletion `official-loader-or-operator`/`unknown`; PalGuard operation authority `none`.
- **Expected identity/digest:** arbitrary server folder evidence is not a client item identity; identity is `stable` only with a complete independent anchor, otherwise `observation-only`; the package content snapshot digest is separate from the stable key.
- **Expected support/validation/availability states:** support `supported` for the server package candidate; validation `valid-looking`; availability `unknown`; lifecycle `deployed-observed` only if explicitly supplied; process race `unknown` unless supplied.
- **Expected diagnostics:** `INSTALL_MANIFEST_SCHEMA_UNKNOWN` and `INSTALL_MANIFEST_AUTHORITY_UNKNOWN` when the manifest is included; no target mismatch.
- **Fields that must remain UNKNOWN:** complete manifest schema, ownership proof, uninstall/rollback/recovery authority, client synchronization, dependency resolution, load-order semantics.
- **Operations that must remain blocked:** manifest generation/editing; InstallRule execution; config edits; deployment/removal; any client/server synchronization command.

## F-03 — Duplicate `PackageName` across different packages

- **Purpose:** prove that `PackageName` is not a global key and that duplicate candidates are preserved.
- **Input facts:** two independent synthetic package observations both declare `PackageName: "SameName"`; one has Workshop item ID `111`, one item ID `222`; content snapshot digests differ; both target `steam-client`; both have valid-looking synthetic canonical metadata records.
- **Expected target:** `steam-client` for each snapshot.
- **Expected provenance:** `official-workshop` candidate for each, with distinct item evidence.
- **Expected technology:** as separately observed; both may be `pak` without being merged.
- **Expected authority summary:** each retains its own deployment context, ownership evidence, external management, external deletion, and PalGuard operation authority `none`; no shared ownership is inferred.
- **Expected identity/digest:** each complete Workshop app/item candidate may remain `stable`; name-based lookup is `ambiguous` with diagnostic IDs, and content snapshot digests remain separate from stable keys.
- **Expected support/validation/availability states:** support `supported`; validation `valid-looking`; availability `unknown`; lifecycle `not-observed`; process race `unknown`.
- **Expected diagnostics:** `PACKAGE_NAME_AMBIGUOUS` for name-based lookup and, if a composite-key collision is attempted, `PACKAGE_IDENTITY_COLLISION`.
- **Fields that must remain UNKNOWN:** which package would win, load priority, dependency selection by name, safe reorder, ownership from `PackageName`.
- **Operations that must remain blocked:** merge, deduplicate, choose winner, dependency resolution by name alone, any mutation.

## F-04 — Package with malformed `Info.json`

- **Purpose:** prove malformed input is a validation result, not a normal empty package.
- **Input facts:** explicit target `steam-client`; a synthetic parser-result record is `malformed` for truncated/non-object input, and a second synthetic parser-result record is `duplicate-key`; synthetic directory evidence and one opaque `.pak` candidate; no raw JSON text or real bytes.
- **Expected target:** `steam-client` from the request, not from metadata.
- **Expected provenance:** `unknown` or separately supplied source evidence; malformed metadata must not manufacture provenance.
- **Expected technology:** `pak` only if the artifact evidence independently says so; otherwise `unknown`.
- **Expected authority summary:** deployment context `unknown`; ownership evidence `insufficient`/`unknown`; external management `unknown`; external deletion `unknown`; PalGuard operation authority `none`.
- **Expected support/validation/availability states:** support `unknown` or `unsupported` for metadata-dependent support; validation `malformed`; availability `unknown`; lifecycle `not-observed`; process race `unknown`.
- **Expected diagnostics:** `MALFORMED_INFO_JSON` for the malformed record and `DUPLICATE_JSON_KEY` for the duplicate-key record, optionally `PATH_CONTEXT_UNVALIDATED` if the root is only a candidate; all IDs resolve to the fixture registry.
- **Fields that must remain UNKNOWN:** PackageName, InstallRule, complete schema, dependencies, target declaration, ownership, manifest relationship.
- **Operations that must remain blocked:** metadata-based package association, InstallRule handling, dependency matching, artifact management, all mutation.

## F-05 — Package with unknown `Info.json` fields

- **Purpose:** prove forward-compatible unknown-field preservation without pretending the full schema is known.
- **Input facts:** a synthetic `parsed` parser-result record contains evidenced `PackageName`, canonical `InstallRule`, and bounded unknown fields `FutureFlag`, `NestedFutureObject`, and `FutureArray`; no raw JSON text; all values fit the configured fixture budget.
- **Expected target:** explicit target supplied by the fixture, normally `steam-client`.
- **Expected provenance:** only the supplied provenance evidence; unknown fields do not change provenance.
- **Expected technology:** from known rule/artifact evidence; unknown fields do not add technology.
- **Expected authority summary:** unchanged from input; metadata-only evidence cannot upgrade ownership; external management/deletion remain independently classified; PalGuard operation authority remains `none`.
- **Expected presence summary:** unknown fields use an observed bounded summary when present and explicit `unknown`/`not-observed` variants otherwise; no empty-field sentinel represents absence.
- **Expected support/validation/availability states:** support `unknown` unless independently supported; validation `valid-looking`; availability/lifecycle/process race as supplied, otherwise `unknown`/`not-observed`.
- **Expected diagnostics:** none for bounded unknown fields; `OBSERVATION_LIMIT_EXCEEDED` if the unknown-field budget is exceeded.
- **Fields that must remain UNKNOWN:** semantics of all future fields, complete schema, execution/authority meaning, dependency/load-order meaning.
- **Operations that must remain blocked:** treating future fields as commands, ownership proof, version constraints, targets, or deletion instructions.

## F-06 — Package using `InstallRules` instead of canonical `InstallRule`

- **Purpose:** prove that plural prose terminology is not accepted as a JSON alias.
- **Input facts:** explicit target `steam-client`; a synthetic `parsed` parser-result record contains `PackageName: "PluralOnly"` and non-canonical `InstallRules: [{ Type: "pak", Targets: ["opaque"] }]`; canonical `InstallRule` is absent; no raw JSON text.
- **Expected target:** `steam-client`.
- **Expected provenance:** `unknown` unless independent evidence supplies it.
- **Expected technology:** `unknown`; do not derive `pak` from an unaccepted rule field.
- **Expected authority summary:** deployment context `unknown`; ownership evidence `unknown`/`insufficient`; external management `unknown`; external deletion `unknown`; PalGuard operation authority `none`.
- **Expected support/validation/availability states:** support `unknown`/`unsupported`; validation `valid-looking` for the synthetic parser-result record but rule projection unsupported; availability `unknown`; lifecycle `not-observed`; process race `unknown`.
- **Expected diagnostics:** `NON_CANONICAL_INSTALL_RULE_FIELD` and `INSTALL_RULE_SCHEMA_UNKNOWN`.
- **Fields that must remain UNKNOWN:** InstallRule, rule type/targets, target compatibility, package technology, ownership, deployment semantics.
- **Operations that must remain blocked:** alias conversion, target resolution, InstallRule execution, package deployment or mutation.

## F-07 — Unknown `InstallRule` type

- **Purpose:** prove unknown rule types remain opaque and unsupported.
- **Input facts:** explicit target `windows-dedicated-server`; a synthetic `parsed` parser-result record has canonical `InstallRule` with `Type: "future-loader-type"`, opaque target values, and `IsServer: true`; no raw JSON text.
- **Expected target:** `windows-dedicated-server` from request plus supporting evidence; not from `IsServer` alone.
- **Expected provenance:** supplied source evidence only, commonly `official-workshop` candidate or `unknown`.
- **Expected technology:** `unknown` or a separately observed technology; never invent a new supported technology.
- **Expected authority summary:** deployment context `unknown`; ownership evidence `unknown`/`insufficient`; external management `unknown`; external deletion `unknown`; PalGuard operation authority `none`.
- **Expected support/validation/availability states:** support `unsupported`; validation `valid-looking` for the synthetic parser-result record; availability `unknown`; lifecycle `not-observed`; process race `unknown`.
- **Expected diagnostics:** `INSTALL_RULE_UNSUPPORTED` and `INSTALL_RULE_SCHEMA_UNKNOWN`.
- **Fields that must remain UNKNOWN:** type semantics, target path grammar, copy/overwrite/delete/order behavior, support, ownership, install result.
- **Operations that must remain blocked:** execution, path resolution, preview as a safe target, deployment, enablement, deletion.

## F-08 — Package with ambiguous dependency declaration

- **Purpose:** prove dependency declarations form a partial graph, not a satisfiability result.
- **Input facts:** package declares dependency name `Core`; two candidate snapshots with exact declared name `Core` exist for the same target but have different identities/digests; no version constraint semantics are evidenced.
- **Expected target:** explicit target, e.g. `steam-client`, applied to the source package and candidates.
- **Expected provenance:** candidates retain their own provenance; no cross-source merge.
- **Expected technology:** unchanged by dependency matching.
- **Expected authority summary:** each package retains separate deployment/ownership/external management/external deletion axes; PalGuard operation authority is `none` for each package.
- **Expected support/validation/availability states:** support/validation as supplied; dependency state `ambiguous-candidate`; availability/process race do not collapse dependency ambiguity.
- **Expected diagnostics:** `DEPENDENCY_AMBIGUOUS`, and `PACKAGE_NAME_AMBIGUOUS` if lookup used the shared name.
- **Fields that must remain UNKNOWN:** selected dependency, version satisfaction, optionality, install order, enablement, client/server sync.
- **Operations that must remain blocked:** automatic dependency selection, install, enable, resolver success, mutation.

## F-09 — Unsupported `.utoc` / `.ucas` observation

- **Purpose:** prove related container extensions are grouped opaquely and do not establish Palworld IoStore support.
- **Input facts:** explicit target `steam-client`; synthetic sibling artifacts `Example.utoc` and `Example.ucas`; no package metadata or Palworld-specific IoStore evidence; no `.pak` relationship evidence.
- **Expected target:** `steam-client`.
- **Expected provenance:** `unknown` or independently supplied; extension does not imply Workshop provenance.
- **Expected technology:** `unknown`; Palworld IoStore support remains `UNKNOWN`.
- **Expected authority summary:** grouping `unsupported-container-group` or `incomplete-ambiguous-grouping`; deployment context `unknown`; ownership evidence `unknown`; external management `unknown`; external deletion `unknown`; PalGuard operation authority `none`.
- **Expected support/validation/availability states:** support `unknown`/`unsupported`; validation `unknown`/`not-observed`; availability `unknown`; lifecycle `not-observed`; process race `unknown`.
- **Expected diagnostics:** `UNSUPPORTED_ARTIFACT`, optionally `OBSERVATION_LIMIT_EXCEEDED` for member limits.
- **Fields that must remain UNKNOWN:** package relationship, container semantics, ownership, deployment, parser capability, conflict/load order.
- **Operations that must remain blocked:** individual archive management, extraction/parsing, grouping as a confirmed package, deletion or movement.

## F-10 — Loose manual PAK with unknown ownership

- **Purpose:** prove a loose PAK is not promoted to official Workshop ownership by location or extension.
- **Input facts:** explicit target `steam-client`; synthetic `manual-example.pak` under a user-approved root; no `Info.json`, Workshop item ID, manifest, or loader provenance.
- **Expected target:** `steam-client`.
- **Expected provenance:** `manual-install` candidate if the fixture fact says it was manually supplied; otherwise `unknown`.
- **Expected technology:** `pak` as an artifact format observation.
- **Expected authority summary:** grouping `loose-manual-artifact`; deployment context `unknown`; ownership evidence `user-supplied-root-only`/`unknown`; external management `external-loader`/`unknown`; external deletion `external-loader-or-operator`/`unknown`; PalGuard operation authority `none`.
- **Expected support/validation/availability states:** support `unknown` for Palworld package semantics; validation `not-observed`; availability `available` only if fixture supplies a stable observation; lifecycle `not-observed`; process race `unknown`.
- **Expected diagnostics:** `OWNERSHIP_UNKNOWN` and `UNSUPPORTED_ARTIFACT` if no parser capability exists.
- **Fields that must remain UNKNOWN:** official package relationship, Workshop identity, loader ownership, archive contents, load order, deletion authority.
- **Operations that must remain blocked:** rename/toggle/delete, PAK parsing, conflict/winner claims, loader association.

## F-11 — Observed `InstallManifest` with unknown schema

- **Purpose:** prove the manifest is an observed artifact and not a management or rollback record.
- **Input facts:** explicit target `windows-dedicated-server`; synthetic observed-artifact parser/result metadata at the documented `ManagedMods`-shaped relative location; digest and size presence are explicit union variants; no raw bytes and no schema contract.
- **Expected target:** `windows-dedicated-server`.
- **Expected provenance:** inherited only as a package association if independently evidenced; otherwise `unknown`.
- **Expected technology:** unchanged; manifest itself does not prove technology.
- **Expected authority summary:** deployment context `official-loader-destination` as specification context; ownership evidence `unknown`; external management `unknown`; external deletion `unknown`; PalGuard operation authority `none`; rollback/recovery remain unknown observations, not authorities.
- **Expected support/validation/availability states:** support `unknown`; validation `unknown` for schema; availability `available` only for the bounded observation; lifecycle `deployed-observed` only when explicitly supplied; process race `unknown`.
- **Expected diagnostics:** `INSTALL_MANIFEST_SCHEMA_UNKNOWN`, `INSTALL_MANIFEST_AUTHORITY_UNKNOWN`.
- **Fields that must remain UNKNOWN:** complete fields, ownership proof, uninstall, rollback, recovery, completeness, client scope, deployment success.
- **Operations that must remain blocked:** generate/edit/delete manifest, use as ownership proof, use as rollback/recovery plan, mutate ManagedMods.

## F-12 — Unsubscribed residual candidate

- **Purpose:** prove lifecycle observation is separate from deletion authority and residual detection is not automatic cleanup.
- **Input facts:** explicit target `steam-client`; synthetic prior Workshop item evidence says unsubscribed; a package-shaped directory remains under a synthetic root; no evidence proves why files remain or who owns them; the residual content snapshot digest is `known`, `unknown`, or `not-observed` according to the synthetic observation.
- **Expected target:** `steam-client`.
- **Expected provenance:** `official-workshop` historical candidate plus `unknown` residual provenance; do not overwrite the history.
- **Expected identity:** multiple provenance candidates make the identity `ambiguous`; preserve both candidate sets and diagnostic IDs rather than generating a stable key.
- **Expected technology:** from independent artifacts/metadata only; otherwise `unknown`.
- **Expected authority summary:** lifecycle `unsubscribed-residual`; ownership evidence `conflicting` or `unknown`; deployment context `unknown`; external management `unknown`; external deletion `unknown`; PalGuard operation authority `none`.
- **Expected support/validation/availability states:** support `unknown`; validation as actually observed; availability `available` only if stable; process race `unknown`.
- **Expected diagnostics:** `OWNERSHIP_UNKNOWN`, optionally `CONTRADICTORY_EVIDENCE` when source and residual facts disagree.
- **Fields that must remain UNKNOWN:** whether every residual file belongs to the item, deletion authority, cleanup completeness, loader state, package identity after unsubscribe.
- **Operations that must remain blocked:** deletion, quarantine, move, automatic cleanup, ownership upgrade based on unsubscribe alone.

## F-13 — Downloading / updating package

- **Purpose:** prove availability and race state are independent from metadata validity.
- **Input facts:** explicit target `steam-client`; a synthetic parsed metadata result is valid-looking; synthetic runtime evidence reports `downloading` or `updating`; content snapshot digest is explicitly `unknown` or `not-observed`, never an empty digest.
- **Expected target:** `steam-client`.
- **Expected provenance:** `official-workshop` only if source evidence supports it.
- **Expected technology:** from stable metadata/artifact facts, but no stable content claim.
- **Expected authority summary:** deployment context `steam-source-destination` only when supported by evidence; ownership evidence records the Steam observation without upgrading ownership; external management `steam`/`unknown`; external deletion `steam-or-platform-owner`/`unknown`; PalGuard operation authority `none`.
- **Expected support/validation/availability states:** support `supported` or `unknown`; validation `valid-looking`; availability `downloading` or `updating`; lifecycle `subscribed`/`unknown`; process race `update-in-progress`.
- **Expected diagnostics:** `PACKAGE_STATE_UNSTABLE`; `PROCESS_STATE_UNKNOWN` if process observation is absent.
- **Fields that must remain UNKNOWN:** final content snapshot digest, complete artifact group, final metadata, final dependency/load-order conclusions.
- **Operations that must remain blocked:** content-dependent parsing, stable snapshot claim, enable/disable/deploy/delete, mutation during update.

## F-14 — Client/server target mismatch

- **Purpose:** prove explicit target separation and prevent `IsServer` or path pattern from silently changing the request target.
- **Input facts:** request target `steam-client`; synthetic parsed package facts have server-shaped folder evidence and `IsServer: true`, or request target `windows-dedicated-server` has client item-ID assumptions; both facts conflict with the requested target; no raw JSON text.
- **Expected target:** the explicit request target remains authoritative for classification; conflicting package facts are reported, not used to switch target.
- **Expected provenance:** independently supplied; target mismatch does not change provenance.
- **Expected technology:** as observed, otherwise `unknown`.
- **Expected authority summary:** deployment context remains independently observed or `unknown`; ownership evidence `conflicting`/`unknown`; external management `unknown`; external deletion `unknown`; PalGuard operation authority `none`.
- **Expected support/validation/availability states:** support `unknown`; validation `valid-looking` if the synthetic parser-result record is valid; availability/lifecycle/process race as supplied.
- **Expected diagnostics:** `TARGET_MISMATCH`, possibly `CONTRADICTORY_EVIDENCE`.
- **Fields that must remain UNKNOWN:** activation contract, package-folder meaning, target compatibility, client/server synchronization, authority.
- **Operations that must remain blocked:** target auto-correction, InstallRule execution, deployment, config changes, any mutation.

## F-15 — Contradictory evidence

- **Purpose:** prove conflicting provenance/target/identity evidence is preserved and fail-closed.
- **Input facts:** explicit target `steam-client`; synthetic Workshop item evidence points to one package identity while package digest/path-context evidence points to a different package; metadata declares a conflicting target/source statement.
- **Expected target:** explicit target with contradiction state; no automatic reassignment.
- **Expected provenance:** competing provenance candidates preserved, not collapsed.
- **Expected technology:** all independently supported candidates preserved; otherwise `unknown`.
- **Expected authority summary:** ownership evidence `conflicting`; deployment context, external management, and external deletion each retain their own observed values or `unknown`; PalGuard operation authority `none`.
- **Expected identity:** competing provenance candidates are preserved as `ambiguous` with diagnostic IDs; stable-key generation is forbidden, and content snapshot digest remains a separate presence union.
- **Expected support/validation/availability states:** support `unknown`; validation `valid-looking` or `malformed` as input warrants; availability/lifecycle/process race independent and not used to resolve contradiction.
- **Expected diagnostics:** `CONTRADICTORY_EVIDENCE`, `PACKAGE_IDENTITY_COLLISION`, and/or `TARGET_MISMATCH` according to the conflicting fields.
- **Fields that must remain UNKNOWN:** selected owner, selected package, target winner, dependency match, load order, mutation capability.
- **Operations that must remain blocked:** merge, overwrite, ownership upgrade, deletion, deployment, resolver selection, winner display.

## F-16 — Completely unknown artifact

- **Purpose:** prove an artifact with no trustworthy classification remains visible as an unknown candidate rather than disappearing or becoming conflict-free.
- **Input facts:** explicit target `windows-dedicated-server`; synthetic bounded artifact observation with no package metadata, source identity, technology, path-context approval, or lifecycle state; content snapshot digest and all summaries use explicit absence variants; no raw bytes.
- **Expected target:** `windows-dedicated-server` from the request.
- **Expected provenance:** `unknown`.
- **Expected technology:** `unknown`.
- **Expected authority summary:** grouping `ownership-unknown-artifact`; ownership evidence `unknown`; deployment context `unknown`; external management `unknown`; external deletion `unknown`; PalGuard operation authority `none`.
- **Expected identity:** `observation-only` or `ambiguous` with diagnostic IDs; never stable from artifact name or absolute path alone.
- **Expected support/validation/availability states:** support `unknown`; validation `not-observed` or `unknown`; availability `unknown`; lifecycle `not-observed`; process race `unknown`.
- **Expected diagnostics:** `UNSUPPORTED_ARTIFACT`, `OWNERSHIP_UNKNOWN`, and `PATH_CONTEXT_UNVALIDATED` as applicable.
- **Fields that must remain UNKNOWN:** package identity, source, target relationship beyond request, metadata, dependencies, load order, ownership, deployment, deletion authority.
- **Operations that must remain blocked:** all parsing that would claim unsupported semantics, association, enablement, deployment, movement, deletion, or mutation.

## Fixture acceptance gate

Stage 2-B is ready to hand off only when all 16 fixtures exist as in-memory tests and each test verifies the full field set above. The fixture suite must contain no real path, real file bytes, real Workshop ID lookup, real Steam call, real process lookup, or mutation spy that can reach outside the test process.

The fixture suite is a contract test set, not evidence that any Palworld runtime behavior has been verified. Real environment detection remains an unverified future stage and is not a prerequisite for this Stage 2-A design gate.
