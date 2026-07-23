# Palworld 1.0 Official Mod Specification Audit

## 1. Executive Decision

**Decision: COMPLETE_WITH_LIMITATIONS**

TOOL_REPOSITORY_CONFIRMED (Pocketpair's official PalworldModUploader repository): the documented loader scope includes the Windows Steam client and Windows dedicated server, with five documented mod types: Paks, Lua through UE4SS, LogicMods through UE4SS, UE4SS core, and PalSchema-dependent mods. This is tool/documentation evidence, not a complete game-runtime contract.

OFFICIAL_CONFIRMED (Pocketpair's Server Guide and 1.0 announcement): the reviewed server/runtime guidance covers Windows dedicated-server mod deployment and warns about MOD-related stability and save-data risks.

INFERRED (PalGuard safety boundary): the reviewed official contract is sufficient to define a read-only package discovery boundary. It is not sufficient to authorize PalGuard to copy, delete, rename, deploy, or edit Workshop content, game files, PalModSettings.ini, ActiveModList, or InstallRule targets.

PalGuard must remain fail-closed:

- Treat a Workshop package as a directory containing Info.json, not as an individual PAK file.
- Treat the Steam Workshop directory as Steam-managed and read-only.
- Treat Info.json as untrusted metadata, not an ownership proof or a trusted execution policy.
- Treat PackageName as a loader key only; it is not globally unique.
- Treat the canonical JSON key `InstallRule` as an untrusted declarative copy/deployment description. `InstallRules` is prose terminology for multiple rules, not a second JSON key or parser alias. PalGuard must not execute it.
- Do not manage .pak, .utoc, or .ucas files individually.
- Do not infer that a file is a MOD from its name, extension, or directory alone.
- Do not modify configuration while the client, dedicated server, Steam download, Workshop update, or official loader startup may be using the files.
- Do not claim dependency resolution, load-order safety, client/server synchronization, rollback, or uninstall safety where the official sources do not define those contracts.

**Stage 2 Gate: `GO_READ_ONLY_DOMAIN_MODEL`**

Stage 2 is limited to an Electron-independent Domain Model, Shared Contract, provenance model, ownership state, support state, read-only detection result, synthetic fixtures, schema validation, explicit unknown/unsupported states, and client/server separation. Filesystem mutation, real game-environment scanning, Workshop changes, `InstallRule` execution, configuration editing, manifest generation/editing, archive extraction, MOD enablement/disablement, uninstall, and load-order changes remain prohibited.

## 2. Scope and Audit Date

- Work: Stage 1 — Palworld 1.0 Official Mod Specification Audit
- Repository: NaN-De-NaN/PalGuard
- Audit date: 2026-07-23
- Target game documentation: Palworld Server Guide 1.0.0, accessed 2026-07-23
- Target official mod documentation: Pocketpair official PalworldModUploader repository, main branch, accessed 2026-07-23
- Target Steam documentation: Steamworks Workshop documentation, accessed 2026-07-23
- Target Unreal documentation: Unreal Engine 5.8 documentation, accessed 2026-07-23
- Scope: official mod loader, Workshop package contract, client/server separation, metadata, configuration, PAK/IoStore boundary, dependency/load order, runtime/update safety, legacy manual MOD separation, and PalGuard safe-management decisions
- Explicitly out of scope: implementation, real Palworld inspection, Steam or SteamCMD execution, Workshop subscription changes, package copying/deletion/movement/renaming, PAK extraction, IoStore extraction, registry or Steam-library discovery, save-data access, source-code changes, test changes, package changes, README changes, push, merge, PR, release, and stash operations

This document separates official facts, repository facts, tool-repository facts, community reports, inferences, and unknowns. A missing official statement is recorded as UNKNOWN; it is not filled with community convention.

## 3. Repository Baseline

### 3.1 Start gate

The required start checks were performed on 2026-07-23:

~~~text
git status --short --branch
## main...origin/main

git rev-parse HEAD
1f8b4f6c05d20fc9f47a8f6dd3d82db723d0707a

git fetch origin --prune
completed successfully

git rev-parse origin/main
1f8b4f6c05d20fc9f47a8f6dd3d82db723d0707a
~~~

Start conditions were satisfied:

- working tree was clean;
- HEAD matched the required base commit;
- origin/main matched HEAD;
- branch audit/palworld-1.0-official-mod-spec was created from that base;
- no rebase, amend, stash, force push, or main modification was performed.

### 3.2 Required-file status

The following required files were read:

- package.json
- README_JA.md
- README_EN.md
- docs/audits/CURRENT_STATE_AUDIT.md
- docs/audits/EMERGENCY_CONTAINMENT_DECISION.md
- docs/audits/EMERGENCY_CONTAINMENT_SOL_REVIEW.md
- docs/EMERGENCY_SAFETY_NOTICE.md
- src/main/index.ts
- src/preload/index.ts
- src/preload/index.d.ts
- src/renderer/src/App.tsx
- tests/containment/static-containment.test.mjs

AGENTS.md does not exist in the repository working tree. The user-supplied AGENTS.md contract and the attached Stage 1 execution instructions were applied as the governing task instructions.

### 3.3 Current PalGuard state

Repository-confirmed facts:

- src/main/index.ts creates a BrowserWindow with nodeIntegration false, contextIsolation true, sandbox true, webSecurity true, and webviewTag false.
- src/preload/index.ts and src/preload/index.d.ts are side-effect-free and expose no renderer bridge.
- src/renderer/src/App.tsx reaches only EmergencyContainment.
- static-containment.test.mjs rejects legacy IPC, filesystem, update, log, PAK, and MOD entry points in source and built bundles.
- docs/EMERGENCY_SAFETY_NOTICE.md states that Palworld installation files, MOD/PAK files, logs, save data, and configuration files are not accessed or modified.
- package.json and the README files were not changed in this stage.
- The current repository is therefore a static containment build, not an active MOD manager.

Existing audit documents record the earlier v1.2.1 risks: raw Renderer-supplied paths, lack of game-owned PAK separation, non-transactional renames, unsupported PAK results collapsing into empty results, broad legacy IPC, and lack of rollback or ownership proof. This audit does not reopen or reimplement those paths.

## 4. Source Hierarchy and Evidence Method

### 4.1 Source priority

Evidence was evaluated in this order:

1. Current PalGuard repository and existing audits
2. User-supplied Stage 1 instructions and repository operating contract
3. Pocketpair official Palworld 1.0 Steam announcements
4. Pocketpair official Palworld Server Guide 1.0.0
5. Pocketpair official PalworldModUploader repository and its documentation
6. Valve Steamworks documentation
7. Epic Unreal Engine documentation
8. Community sources only for identifying possible follow-up topics, never as official contract evidence

Search-result snippets were not used as final evidence. The cited pages were opened and their relevant text was reviewed. Official pages with no explicit publication or update date are recorded as date unknown; the access date is always recorded.

### 4.2 Classification vocabulary

- OFFICIAL_CONFIRMED: stated by Pocketpair, Valve, or Epic official documentation applicable to the claim.
- REPOSITORY_CONFIRMED: observed in the PalGuard repository at the audit base.
- TOOL_REPOSITORY_CONFIRMED: stated by Pocketpair's official Mod Uploader repository, but not necessarily a game-runtime contract.
- COMMUNITY_REPORTED: a non-official community observation; not used to authorize behavior.
- INFERRED: a safety or design conclusion derived from confirmed facts.
- UNKNOWN: not established by the reviewed sources.
- UNRESOLVED_CONTRADICTION: materially inconsistent official statements that cannot safely be collapsed into one generic contract.

### 4.3 Important source records

| Source title | Owner | URL | Published / updated | Accessed | Use |
| --- | --- | --- | --- | --- | --- |
| Installing Mods on a Server, Palworld Server Guide 1.0.0 | Pocketpair, Inc. | https://docs.palworldgame.com/settings-and-operation/mod/ | Version 1.0.0; page date not shown | 2026-07-23 | Server scope, paths, settings, restart, deployment, removal |
| 01-General.md | Pocketpair official repository | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/01-General.md | Repository main; exact page date not shown | 2026-07-23 | Official loader origin, types, platforms |
| 02-Package.md | Pocketpair official repository | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/02-Package.md | Repository main; exact page date not shown | 2026-07-23 | Package directory and Info.json |
| 03-ModUploader.md | Pocketpair official repository | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/03-ModUploader.md | Repository main; exact page date not shown | 2026-07-23 | Uploader behavior, fields, validation, local metadata |
| 04-Tech.md | Pocketpair official repository | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/04-Tech.md | Repository main; exact page date not shown | 2026-07-23 | PalModSettings.ini, Info.json, InstallRule, install/update |
| Palworld 1.0 - Official Release Changelog | Pocketpair via Steam Community | https://steamcommunity.com/app/1623730/announcements/detail/686383649529010624 | 2026-07-09 | 2026-07-23 | 1.0 release and mod safety warning |
| Important: About MODs and 1.0! | Pocketpair via Steam Community | https://steamcommunity.com/app/1623730/announcements/detail/1811772772360578 | 2026-07-08 | 2026-07-23 | Old MOD removal, Workshop unsubscribe, save-data warning |
| Steam Workshop Implementation Guide | Valve | https://partner.steamgames.com/doc/features/workshop/implementation | Page date not shown | 2026-07-23 | Subscription, update, callbacks, server download, SteamCMD scope |
| ISteamUGC Interface | Valve | https://partner.steamgames.com/doc/api/isteamugc?language=english | Page date not shown | 2026-07-23 | Installed path, download state, timestamp |
| Packaging Your Project | Epic Games | https://dev.epicgames.com/documentation/en-us/unreal-engine/packaging-your-project | Unreal Engine 5.8 documentation | 2026-07-23 | Generic PAK meaning |
| Zen Loader in Unreal Engine | Epic Games | https://dev.epicgames.com/documentation/en-us/unreal-engine/zen-loader-in-unreal-engine | Unreal Engine 5.8 documentation | 2026-07-23 | Generic IoStore container relationship |

## 5. Official Mod System Overview

### 5.1 Confirmed official scope

TOOL_REPOSITORY_CONFIRMED (Pocketpair's official PalworldModUploader repository; tool/documentation scope only):

- The official loader and Steam Workshop integration were introduced in the December 2025 v0.7 update.
- The documented loader supports Paks as resource replacement, Lua through UE4SS, LogicMods through UE4SS, UE4SS core, and PalSchema-dependent mods.
- The documented supported platforms are Windows Steam and Windows dedicated server.

OFFICIAL_CONFIRMED (Pocketpair's Server Guide and 1.0 announcement):

- The current Palworld Server Guide page is version 1.0.0.
- Pocketpair's 1.0 announcement warns that MODs may cause crashes, save-data corruption/loss, and other unexpected issues.

The tool-repository statements do not establish a complete game-runtime schema or guarantee every behavior of every package, script, PAK, or external loader found on disk.

### 5.2 1.0 migration posture

OFFICIAL_CONFIRMED (Pocketpair's 1.0 announcement):

- Pocketpair warned before 1.0 that old MOD data and loaders could remain active even when disabled.
- Pocketpair recommended save-data backup, manual removal of old MOD files/loaders, Steam file-integrity verification, and an unmodded launch before applying the update.
- Pocketpair stated that Workshop unsubscribe alone does not remove all residual files requiring manual handling.
- Pocketpair recommended reinstalling MODs one at a time only after creators update them for 1.0.

INFERRED:

The official 1.0 posture is conservative and supports a fail-closed PalGuard boundary. A disabled entry is not equivalent to an uninstalled or harmless package.

## 6. Client Mod Contract

### 6.1 Supported client

TOOL_REPOSITORY_CONFIRMED (Pocketpair official Mod Uploader repository; tool/documentation scope only): the documented loader supports the Windows Steam client. The reviewed official documentation does not extend the loader contract to non-Steam Windows builds, Microsoft Store builds, Xbox, PlayStation, Linux clients, or macOS clients.

### 6.2 Client Workshop directory

TOOL_REPOSITORY_CONFIRMED:

- The normal client Workshop content directory is the 1623730 directory under the Steam Workshop content directory.
- The documented example is C:\Program Files (x86)\Steam\steamapps\workshop\content\1623730.
- The game client detects the Workshop directory through Steam integration.
- Subscribed mods are automatically placed there.

The example is not a universal absolute path. Steam library relocation and multiple libraries are not resolved by this audit.

### 6.3 Client activation and load timing

TOOL_REPOSITORY_CONFIRMED (Pocketpair official Mod Uploader documentation; client tool/documentation scope only):

- The client can enable mods through Options -> Mod Management.
- PalModSettings.ini is a configuration file for the loader, but client users are directed to operate it through Mod Management rather than edit it directly.
- The official loader installs/copies enabled mods when Palworld starts.

UNKNOWN:

- The exact client-side generated configuration path for every current distribution.
- Whether a particular client menu action rewrites a file immediately or stores a pending state for startup.
- A supported live reload contract.
- A client-side package synchronization protocol for dedicated servers.

Safe default: require the client to be stopped before any future PalGuard write; do not implement client live edits in Stage 1 or Stage 2.

### 6.4 Client/server consistency

No official source reviewed here states that the client automatically receives, validates, or synchronizes the server's Workshop package set. A client may need a compatible mod to join, but the exact join-time equality contract is UNKNOWN.

## 7. Windows Dedicated Server Mod Contract

### 7.1 Supported server

OFFICIAL_CONFIRMED (Pocketpair Server Guide):

- Server-side mods work only on the Windows edition of the dedicated server according to the current server guide.
- Only mods built to run on servers work on the server.
- Linux dedicated server deployment exists as a general server deployment option, but the official server-side MOD guide does not extend this mod-loader contract to Linux.

TOOL_REPOSITORY_CONFIRMED (Pocketpair Mod Uploader documentation; tool/documentation scope only):

- A server package needs an `InstallRule` object with `IsServer` true to be designed for server use.
- A package can contain client and server `InstallRule` entries and use the same files for both when configured that way.

### 7.2 Default server package location

OFFICIAL_CONFIRMED (Pocketpair Server Guide):

The default server layout is relative to the server executable:

~~~text
.\PalServer.exe
.\Mods\PalModSettings.ini
.\Mods\Workshop\[any folder name]\Info.json
~~~

The server guide explicitly allows any folder name under the default Mods/Workshop directory, provided Info.json is directly under the package folder.

### 7.3 Explicit server Workshop directory

OFFICIAL_CONFIRMED (Pocketpair Server Guide):

- Mods/PalModSettings.ini may contain WorkshopRootDir=<absolute path> under [PalModSettings].
- The launch option -workshopdir="<absolute path>" may specify a Workshop directory.
- All compatible mods found under the explicitly configured Workshop directory are loaded.

These are game/server inputs, not instructions for PalGuard to write or execute.

### 7.4 Server enable, deploy, update, and remove

OFFICIAL_CONFIRMED (Pocketpair Server Guide):

- bGlobalEnableMod must be true to globally enable mods.
- ActiveModList contains PackageName entries.
- Multiple ActiveModList lines are allowed.
- The server must be restarted to apply mods.
- On restart, the loader creates an `InstallManifest.json` artifact at `Mods/ManagedMods/<PackageName>/InstallManifest.json`.
- Files are deployed according to the InstallRule in Info.json.
- To disable a mod, remove its PackageName from ActiveModList and restart.
- The server guide says a Workshop folder may be deleted if needed, then the server must be restarted.

TOOL_REPOSITORY_CONFIRMED (Pocketpair `04-Tech.md`; tool/documentation scope only):

- When Info.json `Version` changes, restart automatically uninstalls the old version and redeploys the new one.

The removal item is an operator instruction, not permission for PalGuard. The documented manifest creation does not establish manifest authority, ownership, uninstall, rollback, or recovery semantics. PalGuard must not delete a package or deployed file without a future ownership proof, transaction, backup, rollback, and explicit user-visible operation model.

## 8. Steam Workshop Contract

### 8.1 App ID and item identity

TOOL_REPOSITORY_CONFIRMED (Pocketpair `02-Package.md`; client layout only):

- Palworld's Steam App ID is 1623730.
- The client Workshop content directory uses the app ID directory 1623730.
- Pocketpair's Mod Uploader documentation says a client package folder name matches the Steam item ID.

OFFICIAL_CONFIRMED (Valve Steamworks documentation):

- Steam's Workshop item identity is a PublishedFileId / item ID.
- Steamworks exposes the item install folder through GetItemInstallInfo rather than requiring an application to infer it from a hard-coded path.

The Workshop item ID and Palworld PackageName are different identifiers. The package folder can identify an item in the documented client layout, while PackageName identifies a loader entry and is not globally unique.

### 8.2 Download and update state

OFFICIAL_CONFIRMED (Valve Steamworks):

- SubscribeItem causes a Workshop item to be downloaded and installed as soon as possible.
- UnsubscribeItem removes the item after the game quits.
- Steam can update installed Workshop items before launch.
- Newly subscribed content may download in the background after the game starts.
- DownloadItem may be used to initiate or prioritize a download.
- After DownloadItem returns true, the caller must wait for DownloadItemResult_t before accessing the item on disk.
- GetItemInstallInfo is valid for installed content and returns the absolute installed folder and a timestamp.
- Game servers can download a workshop item by PublishedFileId and receive a temporary cached copy.

Safe default:

- Do not scan or mutate a package while a Steam download or update is in progress.
- Do not assume unsubscribe synchronously removes all local content.
- Treat Steam's installed path and state as external evidence, not as PalGuard ownership.
- If Steam state cannot be queried or verified, package state is unknown.

### 8.3 SteamCMD

OFFICIAL_CONFIRMED (Valve Steamworks documentation and Pocketpair Server Guide; source-specific scope):

- SteamCMD can create/update Workshop items for testing through a VDF build configuration.
- Steamworks documentation states that SteamCMD requires credentials and should be used for testing purposes rather than as a normal customer-facing publishing path.
- The Palworld server guide documents SteamCMD as one way to obtain the dedicated server, with app ID 2394010.

This Stage did not run SteamCMD and does not authorize PalGuard to invoke it.

### 8.4 Workshop ownership and mutation

The official sources establish Steam-managed download and installation behavior, but they do not grant a third-party manager authority to rewrite, move, rename, or delete files inside the Steam Workshop content directory.

Decision: Workshop content is read-only for PalGuard. Package changes must be performed by Steam/Pocketpair's official loader or by an explicitly scoped future import workflow that copies into an application-owned quarantine without modifying the source.

## 9. Package and Metadata Contract

### 9.1 Info.json

TOOL_REPOSITORY_CONFIRMED (Pocketpair official Mod Uploader repository; tool/documentation scope only):

- Each package contains one Info.json.
- The presence of Info.json directly under the package directory is what makes the folder recognizable as a mod directory in the official package guide.
- Info.json is JSON metadata used to identify the mod and configure installation.
- The official example includes ModName, PackageName, Thumbnail, Version, DebugMode, MinRevision, Author, Dependencies, Tags, and InstallRule.
- The official uploader validates readable JSON, non-empty alphanumeric PackageName, and at least one `InstallRule` with Type and Targets before upload.

These tool-repository observations must not be treated as a complete game-runtime JSON schema. The reviewed sources do not provide a complete JSON Schema, duplicate-key policy, encoding policy, comment policy, unknown-field policy, maximum size, signing requirement, or canonical serialization rules.

### 9.2 PackageName

TOOL_REPOSITORY_CONFIRMED (Pocketpair `03-ModUploader.md` and `04-Tech.md`; tool/documentation scope only):

- PackageName identifies the loader entry.
- The uploader requires a non-empty value containing only A-Z, a-z, and 0-9.
- PackageName is used as a folder name in some installed locations.
- The PalSchema core must use PackageName PalSchema.
- PackageName need not be strictly unique across all Workshop items.
- If multiple subscribed items share a PackageName, only one is enabled and the order is not guaranteed.

Decision: PackageName is not a globally unique ownership key. PalGuard may use it as a metadata key within a snapshot, but must pair it with target, package path, Workshop item evidence, Info.json digest, Version, and ownership state.

### 9.3 InstallRule

The canonical JSON key in `Info.json` is **`InstallRule`** (singular), and its value is an array. PalGuard adopts `InstallRule` as its internal canonical field name. `InstallRules` is only a document-level plural expression for multiple installation rules; it is not another JSON key and must not be silently accepted as a parser alias.

TOOL_REPOSITORY_CONFIRMED (Pocketpair `02-Package.md`, `03-ModUploader.md`, and `04-Tech.md`; tool/documentation scope only):

- InstallRule is an array of objects.
- A rule includes Type and Targets.
- IsServer true marks a server rule.
- Targets examples include ./Scripts.
- Types and documented destination roots are:

| Type | Documented destination |
| --- | --- |
| UE4SS | Mods\NativeMods\UE4SS |
| Lua | Mods\NativeMods\UE4SS\Mods\{PackageName} |
| PalSchema | Mods\NativeMods\UE4SS\Mods\PalSchema\mods |
| LogicMods | Pal\Content\Paks\LogicMods |
| Paks | Pal\Content\Paks\~WorkshopMods |

- The official loader copies package contents from Workshop into the game directory when installing.
OFFICIAL_CONFIRMED (Pocketpair Server Guide):

- The server deployment flow states that deployment follows `InstallRule`.

UNKNOWN / SECURITY-RELEVANT:

- Whether Targets can contain absolute paths, drive-relative paths, UNC paths, parent traversal, environment variables, wildcards, reparse points, or alternate data streams.
- Whether the loader canonicalizes or rejects traversal and symlink/junction escapes.
- Whether duplicate destinations, overlapping targets, file deletion rules, overwrites, or rule order have specified semantics.
- Whether an InstallRule can execute code or only copy files.
- Whether a malformed rule blocks the package, skips one rule, or partially deploys.
- Whether client and server apply the same validation.

Decision: InstallRule is not an executable permission for PalGuard. PalGuard must parse it as untrusted data only, display a bounded normalized summary, and reject any unsupported or unsafe rule without performing deployment.

### 9.4 InstallManifest.json

OFFICIAL_CONFIRMED (Pocketpair Server Guide; creation/path/timing only):

- On dedicated-server restart, the loader creates an `InstallManifest.json` artifact at `Mods/ManagedMods/<PackageName>/InstallManifest.json`.

UNKNOWN:

- Complete JSON schema, field semantics, and completeness.
- Whether the artifact is client-generated, server-generated only, or generated in both contexts.
- Whether it contains hashes, source paths, destination paths, Version, rule identity, or recovery information.
- Whether it has deployment, ownership, management, deletion, safe-uninstall, rollback, or recovery authority.
- Whether a partial deployment leaves a recoverable or transactionally complete artifact.
- Whether PalGuard may generate, edit, delete, or otherwise manage it.

Decision: `InstallManifest.json` is an official-loader-generated artifact that PalGuard may observe read-only in a future snapshot. Its existence is not ownership proof, rollback information, uninstall authority, recovery authority, or permission for PalGuard to generate, edit, delete, or use it alone to select deletion targets.

## 10. PalModSettings.ini

### 10.1 Officially documented shape

OFFICIAL_CONFIRMED (Pocketpair Server Guide for server configuration):

~~~ini
[PalModSettings]
bGlobalEnableMod=True
WorkshopRootDir=C:\Program Files (x86)\Steam\steamapps\workshop\content\1623730
ActiveModList=SuperFastHandiworkQuivern
ActiveModList=UE4SS
~~~

TOOL_REPOSITORY_CONFIRMED (Pocketpair `04-Tech.md` for tool/documentation details; not a complete runtime contract):

Documented fields:

| Field | Type / form | Meaning | Client | Server |
| --- | --- | --- | --- | --- |
| bGlobalEnableMod | boolean-looking INI value | Global enable flag | Used by loader; client operated through Mod Management | Directly edited by operator |
| WorkshopRootDir | absolute path value | Workshop directory | Automatically added when subscribed items exist according to official tool docs | Must be set when using an external Workshop directory |
| ActiveModList | repeated string key | PackageName values for enabled mods | Managed by Mod Management | Directly edited by operator |

The documented location is Mods\PalModSettings.ini relative to the game/server deployment context. The server guide states it is generated after the dedicated server is launched once.

### 10.2 Safe handling decision

PalModSettings.ini must be treated as an external official-loader/game-deployment configuration file; `game-managed` here does not establish PalGuard ownership or edit authority:

- PalGuard must not edit it in this Stage.
- PalGuard must not assume that repeated-key order is meaningful.
- PalGuard must preserve unknown keys, duplicate keys, comments, whitespace, line endings, and encoding in any future design.
- A future writer needs compare-before-write, an exclusive process-running guard, a backup, a temporary file, durable flush, atomic replacement, rollback/recovery marker, and a user-visible diff.
- A parse error, duplicate key, unknown encoding, or concurrent change must fail closed.

The official sources do not define encoding, newline, comment, duplicate-key, atomicity, or corruption recovery behavior.

## 11. ActiveModList

OFFICIAL_CONFIRMED (Pocketpair Server Guide for server membership/disable timing):

- ActiveModList contains PackageName entries.
- Multiple entries are allowed.
- Removing an entry disables the mod after restart.

TOOL_REPOSITORY_CONFIRMED (Pocketpair `04-Tech.md`; tool/documentation scope only):

- The loader checks Info.json files under WorkshopRootDir and enables entries whose PackageName matches.

UNKNOWN:

- Whether line order determines load order.
- Whether duplicate ActiveModList entries are deduplicated, applied repeatedly, or rejected.
- Whether missing PackageName entries are warning/error states.
- Whether dependency entries are automatically added.
- Whether dependency order is validated.
- Whether an entry can represent a Workshop item ID instead of PackageName.
- Whether client and server handle duplicate or missing entries identically.

Decision: ActiveModList is an enablement membership list, not a documented load-order contract. PalGuard must not reorder it, generate it, or claim a winner/priority result from its order.

## 12. PAK and IoStore Relationship

### 12.1 Official Palworld facts

TOOL_REPOSITORY_CONFIRMED (Pocketpair official Mod Uploader repository; package/tool scope):

- Paks are an official loader type for resource replacement.
- Paks are packaged under the package Paks directory by the official Mod Uploader.
- The official destination for Paks is Pal\Content\Paks\~WorkshopMods.
- LogicMods have a different destination: Pal\Content\Paks\LogicMods.
- The package unit is the Workshop package directory containing Info.json, not a single archive.

### 12.2 Generic Unreal facts

OFFICIAL_CONFIRMED (Epic Unreal Engine documentation; generic engine facts only):

- Epic describes .pak as an archive format used to store cooked content.
- Unreal packaging can use .pak, or IoStore container files .utoc and .ucas instead.
- Unreal's Zen Loader documentation describes .utoc as describing container information and .ucas as holding container data.

These are Unreal Engine facts. They do not prove that Palworld 1.0 uses IoStore for official MOD packages, that a particular package contains .utoc/.ucas, or that a Palworld .pak can be safely parsed with a generic parser.

### 12.3 PalGuard decisions

The following are UNKNOWN for Palworld 1.0 unless additional official evidence is obtained:

- Whether official Workshop Paks are always .pak or can contain IoStore files.
- Whether .utoc and .ucas are accepted as official MOD content.
- Mount points and PackageName correspondence inside Palworld archives.
- Whether multiple archive files form one logical mod and what the atomic unit is.
- Whether individual archive files can be disabled independently.
- Whether official game archives are signed/encrypted/organized in a way that provides a reliable ownership proof.
- Whether filenames or prefixes reliably identify game-owned versus MOD-owned PAKs.
- Whether official tools expose a stable manifest or hash for each deployed archive.

Decision:

- .pak, .utoc, and .ucas are opaque package artifacts for PalGuard.
- They must be grouped by owning package evidence where possible.
- They must not be individually renamed, moved, deleted, or treated as independent enablement units.
- A file found under Pal\Content\Paks is game-owned or ownership-unknown unless positive evidence proves it is a PalGuard-managed object.
- Filename, extension, folder name, archive contents, or a heuristic parser alone is not ownership proof.
- Unsupported, encrypted, malformed, partial, or unrecognized archives must remain UNKNOWN, never conflict-free.

## 13. Dependency and Load Order Model

### 13.1 Dependencies

TOOL_REPOSITORY_CONFIRMED (Pocketpair package documentation) / OFFICIAL_CONFIRMED (Pocketpair Server Guide for the server prerequisite statement):

- Info.json has a Dependencies array of other mod package names.
- The server guide mentions prerequisite mods.

UNKNOWN:

- Required versus optional dependency distinction.
- Version constraints.
- Load-before, load-after, incompatibility, or conflict declarations.
- Duplicate dependency behavior.
- Missing dependency behavior.
- Disabled dependency behavior.
- Dependency cycle detection and failure behavior.
- Workshop app/item dependency synchronization.
- Client/server dependency equality and distribution.

Decision: Official metadata alone cannot support a safe resolver. PalGuard may display declared dependency names as unverified declarations, but must not claim that the graph is complete or satisfiable.

### 13.2 Load order

OFFICIAL_CONFIRMED (Pocketpair Server Guide for documented ActiveModList membership) / TOOL_REPOSITORY_CONFIRMED (Pocketpair technical documentation for PackageName collision behavior):

- The official docs document multiple ActiveModList entries.
- The docs explicitly state that duplicate PackageName selection order is not guaranteed.

UNKNOWN:

- ActiveModList order semantics.
- Archive mount priority.
- InstallRule array order semantics.
- Any load-before/load-after mechanism.
- Safe runtime reordering.

Decision: PalGuard must not provide load-order editing or a conflict winner model from the official contract.

## 14. Runtime and Update Constraints

### 14.1 Restart requirement

OFFICIAL_CONFIRMED (Pocketpair Server Guide for dedicated-server restart):

- The dedicated server must be restarted to apply mods.

TOOL_REPOSITORY_CONFIRMED (Pocketpair `04-Tech.md`; tool/documentation scope only):

- The official loader installs at Palworld startup.
- Version changes are applied on restart.
- The loader can reinstall DebugMode packages on every launch.

UNKNOWN:

- Client live reload.
- Dedicated-server file locking details.
- Exact startup read timing for each file.
- Whether any configuration write is safe while the process is open.

Safe default: process-running guard is mandatory; if the relevant client/server process cannot be proven stopped, the operation is blocked.

### 14.2 Steam update race

OFFICIAL_CONFIRMED (Valve Steamworks documentation):

- Steam updates existing Workshop items as part of launch/update processing.
- Newly subscribed items may download in the background.
- Steamworks requires waiting for DownloadItemResult_t before disk access after an initiated download/update.

Safe default: Workshop inspection that cannot obtain a stable installed state is UNKNOWN; Workshop updates and game startup are mutual exclusion windows for any future PalGuard action.

### 14.3 Atomicity and rollback

No reviewed official Palworld source specifies atomic deployment, backup, rollback, fsync, transaction logging, recovery markers, or partial-copy behavior for the official loader.

INFERRED PalGuard requirement:

- Official-loader actions are external and cannot be made safe by assuming atomicity.
- PalGuard must not imitate or preempt the loader's deployment.
- Any future PalGuard-owned configuration transaction must define its own compare-before-write, backup, temp file, durable flush, atomic replacement, rollback, and recovery behavior.

## 15. Legacy Manual Mod Compatibility

### 15.1 Manual PAK

TOOL_REPOSITORY_CONFIRMED (Pocketpair package/tool documentation): Paks are supported by the documented loader when placed in a valid package with Info.json and InstallRule.

UNKNOWN: A manually copied PAK in Pal\Content\Paks is not proven to be an official Workshop package or a PalGuard-owned object.

Decision: Manual PAK remains a separate source type. It may be displayed as ownership-unknown/manual evidence, never merged into official Workshop management.

### 15.2 UE4SS

TOOL_REPOSITORY_CONFIRMED (Pocketpair package/tool documentation): The documented loader supports UE4SS core, Lua through UE4SS, and LogicMods through UE4SS as package types.

UNKNOWN: A legacy UE4SS installation outside a valid official package is not proven to use the same manifest, lifecycle, or ownership model.

Decision: Manual UE4SS is external and read-only/unknown for PalGuard.

### 15.3 Lua

TOOL_REPOSITORY_CONFIRMED (Pocketpair package/tool documentation): official Lua support is documented only in the official package/InstallRule model. A loose script tree or old UE4SS deployment remains separate and untrusted.

### 15.4 LogicMods

TOOL_REPOSITORY_CONFIRMED (Pocketpair package/tool documentation): LogicMods support is documented for packages, with the documented destination Pal\Content\Paks\LogicMods. Loose files or existing directory contents do not prove package ownership.

### 15.5 PalSchema

TOOL_REPOSITORY_CONFIRMED (Pocketpair package/tool documentation): the official package documentation identifies PalSchema-dependent packages and requires the PalSchema core PackageName to be PalSchema. The documentation also points to a community PalSchema guide for authoring details; that community material is `COMMUNITY_REPORTED` and is not runtime authorization.

Decision: Official package metadata may identify a PalSchema dependency, but a loose PalSchema installation is not an official Workshop ownership proof and must not be co-managed.

### 15.6 1.0 removal warning

OFFICIAL_CONFIRMED (Pocketpair's 1.0 announcement): disabling is explicitly separate from removal, and old MOD files/loaders can still load. PalGuard must keep disable, uninstall, residual detection, and quarantine as distinct future states.

## 16. Security Boundaries

### 16.1 Path and reparse threats

| Threat | Officially specified? | PalGuard safe default |
| --- | --- | --- |
| ../ or ..\ traversal in Targets | UNKNOWN | Reject; never execute |
| Absolute path | UNKNOWN | Reject unless a future allowlist explicitly proves the root |
| UNC path | UNKNOWN | Reject |
| Drive-relative path | UNKNOWN | Reject |
| Junction | UNKNOWN | Reject or fail closed after canonical/reparse validation |
| Symlink | UNKNOWN | Reject or fail closed after canonical/reparse validation |
| Hardlink | UNKNOWN | Require ownership/inode/file-identity proof before any mutation |
| Reparse point | UNKNOWN | Do not traverse for management operations |
| Alternate data stream | UNKNOWN | Reject |
| Reserved device name | UNKNOWN | Reject |
| Case-folding collision | UNKNOWN | Canonicalize and detect collisions |
| Unicode normalization collision | UNKNOWN | Preserve original and compare normalized identities before any write |

### 16.2 Package and archive threats

| Threat | Evidence status | PalGuard safe default |
| --- | --- | --- |
| Zip slip / nested archive | UNKNOWN for loader contract | Do not extract |
| Archive/decompression bomb | UNKNOWN | Do not unpack; bound all future reads |
| Oversized file or JSON | UNKNOWN | Size-limit and reject |
| Duplicate archive entry | UNKNOWN | Treat as malformed |
| Duplicate JSON key | UNKNOWN | Treat as malformed/ambiguous |
| Unexpected encoding | UNKNOWN | Do not rewrite |
| Unknown Info.json fields | UNKNOWN | Preserve in snapshots; do not discard |
| Invalid signature/encryption | UNKNOWN | Report unsupported/unknown, never conflict-free |
| Partial download | OFFICIAL Steam state can signal download in progress | Block scan/use until stable |
| Interrupted update | UNKNOWN Palworld recovery behavior | Preserve prior state; no destructive action |

### 16.3 Workshop threats

Workshop content is not trusted input merely because Steam downloaded it:

- item ID and on-disk metadata can disagree;
- PackageName can collide across items;
- package folder names are context-dependent;
- stale or unsubscribed content can remain;
- Steam may update or move content;
- metadata and content can be partially downloaded;
- the loader may copy content into official-loader/game-deployment destinations.

Safe default: display evidence and state, never execute InstallRule and never change Steam-managed content.

### 16.4 Configuration update threats

Any future writer for PalModSettings.ini or another PalGuard-owned state file needs:

- explicit process-running guard;
- compare-before-write and optimistic-concurrency check;
- backup and recoverable temporary file;
- bounded parse and unknown-field preservation;
- durable flush appropriate to Windows;
- atomic replacement within the same directory;
- recovery marker or transaction log;
- rollback on partial failure;
- user-visible diff;
- a test proving no write when validation fails.

These are PalGuard safety requirements, not claims about the official loader's implementation.

### 16.5 Game-file protection

No reviewed official source provides a complete ownership proof for arbitrary files under Pal\Content\Paks. Therefore:

- game PAKs are protected by default;
- official package directories are identified read-only by Info.json and path evidence;
- `game-managed` means only an official-loader/game-deployment destination; it does not mean PalGuard-owned, MOD-owned, deletable, movable, or renameable;
- deployment authority, ownership evidence, management authority, and deletion authority are separate axes;
- deployed files are not automatically PalGuard-owned;
- an archive's extension or name is insufficient;
- lack of a conflict is not evidence of a safe or valid archive;
- unknown ownership is not an actionable target.

## 17. Confirmed Facts

The following facts are sufficiently supported for domain design. Classification remains source-scoped: Pocketpair Server Guide and 1.0 announcement claims are `OFFICIAL_CONFIRMED`; claims taken only from the PalworldModUploader repository are `TOOL_REPOSITORY_CONFIRMED`; Valve and Epic claims are `OFFICIAL_CONFIRMED` only for their own generic contracts. Tool-repository evidence is not a game-runtime guarantee.

1. `TOOL_REPOSITORY_CONFIRMED`: Palworld has a documented official loader and Workshop integration introduced with v0.7.
2. `OFFICIAL_CONFIRMED`: The current official Server Guide is version 1.0.0.
3. `TOOL_REPOSITORY_CONFIRMED` / `OFFICIAL_CONFIRMED` (target-specific): the documented loader scope is the Windows Steam client and Windows dedicated server.
4. `TOOL_REPOSITORY_CONFIRMED`: documented loader types are Paks, Lua/UE4SS, LogicMods/UE4SS, UE4SS core, and PalSchema-dependent mods.
5. `TOOL_REPOSITORY_CONFIRMED`: the client Workshop app ID directory is 1623730.
6. `TOOL_REPOSITORY_CONFIRMED` (client layout): client packages are documented under the Steam Workshop content directory, normally with an item-ID folder.
7. `TOOL_REPOSITORY_CONFIRMED` / `OFFICIAL_CONFIRMED` (scope-specific): a package contains Info.json directly under the package directory.
8. `TOOL_REPOSITORY_CONFIRMED`: Info.json contains metadata including PackageName, Version, Dependencies, and InstallRule.
9. `TOOL_REPOSITORY_CONFIRMED` (uploader validation): readable JSON, alphanumeric PackageName, and at least one InstallRule with Type and Targets are checked before upload.
10. `TOOL_REPOSITORY_CONFIRMED`: PackageName is not globally unique and duplicate selection order is not guaranteed.
11. `TOOL_REPOSITORY_CONFIRMED`: InstallRule is an array; Type and Targets are documented; IsServer marks server rules.
12. `TOOL_REPOSITORY_CONFIRMED`: documented destinations exist for UE4SS, Lua, PalSchema, LogicMods, and Paks.
13. `OFFICIAL_CONFIRMED` / `TOOL_REPOSITORY_CONFIRMED` (scope-specific): PalModSettings.ini uses bGlobalEnableMod, WorkshopRootDir, and repeated ActiveModList.
14. `OFFICIAL_CONFIRMED` (server membership): ActiveModList values are PackageName entries and multiple entries are allowed.
15. `OFFICIAL_CONFIRMED`: dedicated-server mods require restart to apply.
16. `OFFICIAL_CONFIRMED` (creation/path/timing only): `InstallManifest.json` is generated under Mods/ManagedMods/<PackageName> after server restart. Its schema, field semantics, completeness, authority, ownership, uninstall, rollback, recovery, and PalGuard management permissions are `UNKNOWN`.
17. `TOOL_REPOSITORY_CONFIRMED`: version comparison is a plain-string change check; DebugMode forces reinstall on launch.
18. `OFFICIAL_CONFIRMED` (Valve Steamworks): Steam requires download/update completion before disk access through the documented UGC flow.
19. `OFFICIAL_CONFIRMED` (Epic generic engine documentation): Unreal's PAK and IoStore formats are distinct generic packaging mechanisms; Palworld IoStore use remains unknown.
20. `OFFICIAL_CONFIRMED` (Pocketpair's 1.0 announcement): disabling old MODs is not enough for 1.0 cleanup.

## 18. Unknown or Unconfirmed Specifications

The following remain UNKNOWN and are implementation blockers:

- complete Info.json JSON schema and required/optional status of every field;
- encoding, newline, comments, duplicate-key, unknown-field, and malformed-file behavior;
- InstallRule path grammar and security validation;
- deletion/overwrite semantics of InstallRule;
- complete InstallManifest.json schema, field semantics, completeness, authority, ownership, uninstall, rollback, recovery, and PalGuard management permissions;
- client generated-file path and exact write timing;
- ActiveModList ordering semantics;
- dependency version constraints and failure semantics;
- load-before/load-after/incompatibility semantics;
- client/server mod distribution or join-time equality;
- Palworld 1.0 use of IoStore for official MODs;
- Palworld-specific .utoc/.ucas package unit and mount points;
- reliable game PAK versus MOD PAK ownership proof;
- individual archive disablement safety;
- loader locking and partial-deployment recovery;
- client live reload;
- Workshop residual-file behavior beyond the official warning;
- Steam library discovery and multi-library selection;
- stable hashes/signatures for package ownership;
- whether the server's arbitrary folder-name rule is valid for every external WorkshopRootDir configuration;
- whether any official loader behavior can be safely delegated to a third-party manager.

## 19. Contradictions

| Issue | Evidence | Classification | Safe resolution |
| --- | --- | --- | --- |
| Client package directory versus server package folder | Pocketpair tool docs say the client package folder name matches the Steam item ID; the server guide says the default server Mods/Workshop folder may use any folder name | UNRESOLVED_CONTRADICTION (context-specific statements) | Treat client and server path contracts separately. Do not use folder name alone as ownership proof. On the server, folder name is UNKNOWN unless paired with Info.json and external item evidence. |
| InstallRule versus InstallRules wording | Info.json schema and technical guide use the singular key InstallRule; server prose sometimes uses InstallRules as a concept | TERMINOLOGY_VARIANCE | `InstallRule` is the canonical JSON key and internal field; `InstallRules` is prose only. Parse only the exact schema key and do not invent an InstallRules key or alias. |
| PackageName uniqueness | Official technical guide says PackageName need not be unique and duplicate selection order is not guaranteed | No contradiction; safety-critical limitation | Never use PackageName as the sole global identity. |
| InstallManifest scope | Server guide documents automatic creation under ManagedMods; uploader/package docs do not publish a schema or client contract | DOCUMENTATION_GAP | Treat it as an official-loader-generated artifact observed read-only at the documented server path; schema, authority, ownership, completeness, uninstall, rollback, recovery, and PalGuard management permissions remain UNKNOWN. |

The client/server context may explain the folder-name difference, but the reviewed sources do not define one generic cross-target folder identity contract. It remains UNRESOLVED_CONTRADICTION for any shared PalGuard abstraction. No unresolved contradiction was resolved in favor of a more permissive write or delete operation.

## 20. PalGuard Safe Management Boundary

### 20.1 Safe now

The current static containment build may display the emergency notice and language toggle only, consistent with the repository-confirmed containment tests.

### 20.2 Safe in a future read-only design

After Stage 2 contracts are designed and tested, PalGuard may:

- inspect an explicitly supplied, user-approved root without auto-discovering real Steam libraries;
- enumerate candidate package directories without writing;
- identify Info.json directly under a candidate package;
- parse bounded JSON while preserving raw bytes and unknown fields;
- display PackageName, Version, Dependencies, Tags, InstallRule types, and IsServer declarations as untrusted metadata;
- report Workshop item ID/path evidence separately from PackageName;
- report deployed paths as an official-loader/game-deployment destination and keep ownership as a separate state; use ownership-unknown unless independently proven;
- report unsupported PAK/IoStore artifacts without claiming conflict-free;
- present client/server records as separate targets;
- show a user-visible evidence level and reason for every classification.

### 20.3 Not safe under this audit

PalGuard must not:

- write to or move files in Steam Workshop content;
- execute InstallRule;
- create, edit, or delete InstallManifest.json;
- use InstallManifest.json alone to prove ownership or select deletion targets;
- use InstallManifest.json as rollback, uninstall, or recovery authority;
- edit PalModSettings.ini or ActiveModList;
- toggle PAKs by renaming them;
- change load order;
- delete or quarantine files without positive ownership proof;
- parse a PAK as proof that it is a MOD;
- manage .pak, .utoc, or .ucas independently;
- unify client and server profiles without target-specific contracts;
- claim dependency resolution or load-order safety;
- operate while the game/server/Steam update is active;
- access real Palworld folders in this Stage.

### 20.4 Mandatory decision ledger

| # | Decision | Evidence | Confidence | Safe default | Implementation impact |
| --- | --- | --- | --- | --- | --- |
| 1. Workshop package recognition | Recognize a package directory with direct Info.json, not an individual archive | Pocketpair 02-Package.md; Server Guide | High | Candidate package only until metadata and path evidence agree | Domain unit is package directory |
| 2. Direct Workshop modification | No | Steam-managed subscription/install/update flow; no third-party write authority | High | Read-only Workshop source | No Workshop mutation API |
| 3. Ownership proof | No single field proves ownership; use composite evidence | Workshop item/path, Info.json, target, raw digest; PackageName is non-unique | High | Missing evidence means ownership-unknown | Composite identity and evidence model |
| 4. Game PAK versus MOD PAK | Cannot be safely distinguished by name, extension, or folder alone | Repository audit; official docs define package destinations but not arbitrary-file ownership | High | Protect game/unknown archives | Ownership classifier is required |
| 5. Individual .pak/.utoc/.ucas management | No | Official package unit is directory; Palworld IoStore relationship is UNKNOWN | High | Group as opaque artifacts | No per-file toggle or deletion |
| 6. Info.json trust | It is loader metadata, not trusted authority | Pocketpair package/uploader docs; no signature or ownership schema | High | Parse bounded, preserve raw/unknown, never execute | Strict untrusted parser |
| 7. PackageName uniqueness | No; it is not globally unique | Pocketpair 04-Tech.md | High | Pair with target/path/item/digest | PackageName cannot be primary key |
| 8. InstallRule execution | No | Official loader copies according to InstallRule; target path grammar/security is undocumented | High | Parse/display only; reject unsupported rules | No InstallRule executor |
| 9. PalModSettings.ini editing | No in Stage 1; future write requires a separate contract | Client uses Mod Management; server edits directly; format details incomplete | High | Read-only, process guard | Dedicated safe INI writer only after Stage 2 |
| 10. ActiveModList editing | No | Membership is documented; order semantics are not | High | Do not reorder or generate | Model as enablement membership with unknown order |
| 11. Shared client/server profile | No | Client and server paths, activation, and IsServer rules differ | High | Separate targets and profiles | Target-specific domain contracts |
| 12. Dependency resolution from metadata | No | Dependencies is only an array of PackageName declarations; constraint semantics absent | High | Partial graph, unresolved warnings | No automatic resolver |
| 13. Safe load-order changes | No | No official order semantics; duplicate PackageName order is not guaranteed | High | No reorder/winner claim | Conflict UI remains blocked |
| 14. Change while game/server runs | No | Client install at startup; server restart required | High | Process-running guard | No live mutation |
| 15. Change during Steam update | No | Steamworks requires completion callback before disk access | High | Block until stable installed state | Steam/update race state |
| 16. Integrate manual PAK with official Workshop | No for management; display separately as unknown/manual | Official package model does not prove loose-file ownership | High | Separate source and ownership state | No unified mutation list |
| 17. Disable versus uninstall | They are separate operations and states | Pocketpair 1.0 warning says disabling old data is insufficient | High | Never call disable a cleanup | Separate lifecycle states |
| 18. Residual MOD detection | No universal proof is documented | Pocketpair warns of residual files; exact list/manifest semantics are incomplete | Medium | Report residual candidate, never auto-delete | Evidence-based residual detector later |
| 19. Unsupported MOD handling | Fail closed | PAK/IoStore and malformed metadata behavior is incomplete | High | UNKNOWN/unsupported, not conflict-free | Capability and error states are mandatory |
| 20. Stage 2 direction | `GO_READ_ONLY_DOMAIN_MODEL`: Domain Model and Shared Contract Design | Multiple ownership, target, order, manifest, and rollback unknowns remain | High | No filesystem mutation prototype | Design and tests precede detection |

## 21. Proposed Domain Model

The following is a proposed Electron/React-independent Domain/Application model. It is not an official Palworld schema.

~~~typescript
type ModSource =
  | 'official-workshop'
  | 'manual-pak'
  | 'ue4ss'
  | 'lua'
  | 'logic-mod'
  | 'palschema'
  | 'unknown'

type ModTarget =
  | 'steam-client'
  | 'windows-dedicated-server'

type EvidenceLevel =
  | 'official-confirmed'
  | 'repository-confirmed'
  | 'tool-repository-confirmed'
  | 'community-reported'
  | 'inferred'
  | 'unknown'

type OwnershipState =
  | 'managed'
  | 'externally-managed'
  | 'game-owned'
  | 'ownership-unknown'

type PackageState =
  | 'stable'
  | 'downloading'
  | 'updating'
  | 'unsubscribed-residual'
  | 'malformed'
  | 'unsupported'
  | 'missing-dependency'
  | 'process-running'
  | 'unknown'

type ArtifactKind =
  | 'package-directory'
  | 'info-json'
  | 'install-manifest'
  | 'pal-mod-settings'
  | 'active-mod-list'
  | 'pak'
  | 'utoc'
  | 'ucas'
  | 'manual-file'
  | 'unknown'

interface ModPackageSnapshot {
  target: ModTarget
  source: ModSource
  packagePath: string
  workshopAppId?: string
  workshopItemId?: string
  packageName?: string
  version?: string
  infoJsonDigest?: string
  infoJsonRaw?: Uint8Array
  declaredDependencies: string[]
  installRules?: OfficialInstallRuleSet
  ownership: OwnershipState
  state: PackageState
  evidence: EvidenceLevel
}

interface UnknownInstallRule {
  raw: unknown
}

interface OfficialInstallRuleSet {
  sourceField: 'InstallRule'
  provenance:
    | 'official-runtime-documentation'
    | 'official-tool-repository'
    | 'unknown'
  rules: readonly UnknownInstallRule[]
}
~~~

Design constraints:

- No Electron, React, filesystem mutation, or Steam side effects in the Domain/Application layer.
- Paths are evidence values, not renderer authority.
- Package identity is composite; PackageName is not sufficient.
- Raw metadata, unknown fields, and `InstallRule` source provenance are preserved.
- The rule model remains opaque/unknown until the complete rule schema is confirmed; it is not narrowed to an executable or complete runtime type.
- Unsupported and unknown states are first-class.
- Client/server targets cannot be silently merged.

## 22. Proposed Detection Strategy

This section proposes a future read-only strategy; it is not implemented in Stage 1.

1. Require an explicit target profile: steam-client or windows-dedicated-server.
2. Require an explicit root supplied by the user or a test fixture. Do not scan the registry or Steam libraries.
3. Canonicalize the root and reject non-directory, reparse-point, junction, symlink, UNC, and traversal escapes for the detection boundary.
4. For client Workshop content, require app ID 1623730 as a separate evidence value and treat the item-ID directory as a candidate only.
5. For server Mods/Workshop, do not require the folder name to equal an item ID because the official guide permits any folder name.
6. Require Info.json directly under a candidate package directory.
7. Read bounded raw bytes, parse strict JSON, reject duplicate/ambiguous data, and retain the raw document plus unknown fields.
8. Validate PackageName as a declared loader key, not as ownership.
9. Validate InstallRule structure and allowlist only known Type values for display. Never execute Targets.
10. Record IsServer and target separately.
11. Record Workshop state, item ID, install path, update timestamp, and download state only when obtained from an authoritative Steam/API observation; otherwise leave it unknown.
12. Group archive artifacts under the package evidence if and only if the package directory and rules establish the relationship; otherwise classify the archive as ownership-unknown.
13. Do not treat an empty archive parse result as conflict-free.
14. Build dependency declarations as a partial graph and report unresolved names, duplicates, cycles, and unsupported constraints as warnings/unknowns.
15. Produce an immutable snapshot with evidence, confidence, raw metadata digest, and detected race state.
16. Re-scan after Steam/game state changes; never use stale Renderer-persisted absolute paths as mutation authority.

## 23. Proposed Transaction Requirements

No mutation is authorized by this Stage. If a later stage proposes PalGuard-owned configuration or quarantine operations, it must define:

- explicit operation scope and ownership proof;
- client/server process-running guard;
- Steam download/update guard;
- preflight collision and destination analysis;
- canonical path and reparse-point validation;
- compare-before-write using content digest and file identity;
- backup of every affected PalGuard-owned object;
- same-directory temporary file;
- bounded write and durable flush;
- atomic replacement only after validation;
- journal or recovery marker before the first mutation;
- per-file and whole-operation rollback;
- recovery from partial failure;
- idempotence;
- user-visible dry-run diff;
- unknown-field, comment, and newline preservation for INI/JSON where supported;
- no mutation of Steam-managed source packages;
- tests for traversal, junction, symlink, hardlink, collision, partial write, process running, concurrent change, interrupted update, and rollback.

InstallRule execution is outside this transaction model. It remains the official loader's responsibility.

## 24. Stage 2 Preconditions

### 24.1 Recommended candidate

**Gate: `GO_READ_ONLY_DOMAIN_MODEL`**

**Stage 2 — PalGuard Domain Model and Shared Contract Design**

This is Candidate A. Candidate B, Official Mod Filesystem Detection Prototype, is premature as an implementation stage because the ownership and update contracts remain incomplete.

Permitted in Stage 2:

- Electron-independent Domain Model;
- Shared Contract;
- explicit source provenance model;
- ownership state and support state;
- read-only detection result;
- synthetic fixture and schema validation;
- first-class unknown/unsupported representation;
- client/server separation.

Prohibited in Stage 2:

- filesystem mutation or real game-environment scanning;
- Workshop changes;
- `InstallRule` execution;
- `PalModSettings.ini` or `ActiveModList` editing;
- `InstallManifest.json` generation or editing;
- PAK or IoStore extraction;
- MOD enablement, disablement, uninstall, or load-order changes;
- automatic Steam discovery, SteamCMD execution, or access to save data.

### 24.2 Required before any filesystem implementation

The following must be resolved or explicitly represented as UNKNOWN in a reviewed shared contract:

- client/server paths and target identity;
- Workshop ownership evidence;
- package unit and composite identity;
- exact Info.json validation boundary;
- InstallRule path and copy semantics;
- InstallManifest scope and schema status;
- ActiveModList update contract;
- PalModSettings.ini update contract;
- game PAK versus MOD PAK identification;
- .pak/.utoc/.ucas grouping;
- process-running guard;
- Steam download/update guard;
- rollback and recovery unit;
- unknown-package handling;
- unsupported archive handling;
- dependency graph incompleteness;
- load-order semantics not being assumed.

### 24.3 Exit criteria for Stage 2

- Domain/Application types are target-specific and Electron-independent.
- Composite identity does not use PackageName alone.
- All unknowns above have explicit states and user-facing consequences.
- A read-only synthetic fixture contract exists.
- No real Steam library, registry, Palworld installation, Workshop directory, save data, or game process is touched.
- Containment tests remain unchanged and pass.

## 25. Recommended Next Stage

Proceed under the gate **`GO_READ_ONLY_DOMAIN_MODEL`** to **Stage 2 — PalGuard Domain Model and Shared Contract Design**.

Purpose:

- convert the audit into an explicit shared contract;
- define evidence, ownership, target, state, dependency, and unsupported-artifact types;
- define read-only detection interfaces without implementing real filesystem scanning;
- specify failure and race states before any future write authority exists.

Do not proceed directly to PAK mutation, configuration editing, Workshop management, automatic Steam discovery, or a filesystem write prototype.

## Appendix A. Evidence Matrix

| Claim | Classification | Source title | Source owner | URL | Published date | Updated date | Accessed date | Relevant section | Summary | Confidence | Contradictions |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Official loader introduced with v0.7 and supports five mod types | TOOL_REPOSITORY_CONFIRMED | 01-General.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/01-General.md | December 2025 update stated | Not shown | 2026-07-23 | The First Step | Tool/documentation scope: Paks, Lua, LogicMods, UE4SS core, PalSchema | High | Not a complete runtime contract |
| Official platforms are Windows Steam and Windows dedicated server | TOOL_REPOSITORY_CONFIRMED | 01-General.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/01-General.md | Not shown | Not shown | 2026-07-23 | Supported Platforms | Two supported platforms listed in the tool documentation | High | Server guide separately narrows server-side mods to Windows |
| Server-side mods only work on Windows dedicated server | OFFICIAL_CONFIRMED | Installing Mods on a Server | Pocketpair | https://docs.palworldgame.com/settings-and-operation/mod/ | Version 1.0.0 | Not shown | 2026-07-23 | Opening note | Server guide explicitly limits server-side mods | High | General server docs also list Linux deployment; mod-loader scope remains Windows |
| Client Workshop path uses app ID 1623730 | TOOL_REPOSITORY_CONFIRMED | 02-Package.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/02-Package.md | Not shown | Not shown | 2026-07-23 | Workshop Content Directory | Example path ends in workshop/content/1623730 | High | Absolute example path is not universal |
| Client package folder matches Steam item ID | TOOL_REPOSITORY_CONFIRMED | 02-Package.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/02-Package.md | Not shown | Not shown | 2026-07-23 | Workshop Content Directory | Package folder name is documented as Steam item ID | High for client layout | Server guide permits any folder name |
| Server default package can use any folder name with direct Info.json | OFFICIAL_CONFIRMED | Installing Mods on a Server | Pocketpair | https://docs.palworldgame.com/settings-and-operation/mod/ | Version 1.0.0 | Not shown | 2026-07-23 | Placing Workshop Mods | Default layout under Mods/Workshop/[any folder name] | High | Context differs from client layout |
| Info.json direct presence identifies a package directory | TOOL_REPOSITORY_CONFIRMED | 02-Package.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/02-Package.md | Not shown | Not shown | 2026-07-23 | Info.json File | One Info.json directly in each package | High | Does not prove Steam ownership |
| PackageName is a loader key and is not globally unique | TOOL_REPOSITORY_CONFIRMED | 04-Tech.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/04-Tech.md | Not shown | Not shown | 2026-07-23 | Package Name | Duplicate PackageName selection is not guaranteed | High | None |
| PackageName must be alphanumeric for uploader validation | TOOL_REPOSITORY_CONFIRMED | 03-ModUploader.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/03-ModUploader.md | Not shown | Not shown | 2026-07-23 | Save Info.json / Upload | A-Z, a-z, 0-9 requirement | High for uploader | Runtime schema completeness unknown |
| InstallRule is an array with Type and Targets; IsServer marks server | TOOL_REPOSITORY_CONFIRMED | 04-Tech.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/04-Tech.md | Not shown | Not shown | 2026-07-23 | Install Rules & Types | Tool/documentation scope: destination type and target examples documented | High | Not a complete runtime schema; path security semantics unknown |
| PAK destination is Pal/Content/Paks/~WorkshopMods | TOOL_REPOSITORY_CONFIRMED | 04-Tech.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/04-Tech.md | Not shown | Not shown | 2026-07-23 | Install Rules & Types | Tool/documentation scope: documented Paks install path | High | Not a complete runtime ownership contract; does not distinguish arbitrary existing PAKs |
| PalModSettings.ini fields and repeated ActiveModList | OFFICIAL_CONFIRMED / TOOL_REPOSITORY_CONFIRMED | 04-Tech.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/04-Tech.md | Not shown | Not shown | 2026-07-23 | PalModSettings.ini | Server guide/runtime and tool-documentation field descriptions kept separate | High | Encoding and order unknown |
| Server restart applies and deploys mods | OFFICIAL_CONFIRMED | Installing Mods on a Server | Pocketpair | https://docs.palworldgame.com/settings-and-operation/mod/ | Version 1.0.0 | Not shown | 2026-07-23 | Deploy Mods by Restarting the Server | Restart required; InstallManifest generated | High | Client live reload unknown |
| InstallManifest is generated under ManagedMods | OFFICIAL_CONFIRMED | Installing Mods on a Server | Pocketpair | https://docs.palworldgame.com/settings-and-operation/mod/ | Version 1.0.0 | Not shown | 2026-07-23 | Deploy Mods by Restarting the Server | Creation/path/timing only; schema, authority, ownership, completeness, uninstall, rollback, recovery, and PalGuard permissions unknown | Medium | Client scope unknown |
| Version comparison is plain-string and DebugMode reinstalls every launch | TOOL_REPOSITORY_CONFIRMED | 04-Tech.md | Pocketpair | https://github.com/pocketpairjp/PalworldModUploader/blob/main/PalworldModUploader/docs/en/04-Tech.md | Not shown | Not shown | 2026-07-23 | Updating Mods | Tool/documentation scope: version change triggers reinstall; no semver requirement | High | Not a complete runtime guarantee; partial failure behavior unknown |
| Steam requires download completion before disk access | OFFICIAL_CONFIRMED | Steam Workshop Implementation Guide | Valve | https://partner.steamgames.com/doc/features/workshop/implementation | Not shown | Not shown | 2026-07-23 | DownloadItem / Item Installation | Wait for callback before accessing disk | High | Steam state is not PalGuard ownership |
| GetItemInstallInfo returns installed absolute folder and timestamp | OFFICIAL_CONFIRMED | ISteamUGC Interface | Valve | https://partner.steamgames.com/doc/api/isteamugc?language=english | Not shown | Not shown | 2026-07-23 | GetItemInstallInfo | API exposes path and update timestamp for installed content | High | API not present in current PalGuard |
| Pocketpair warns that disabling old MODs is insufficient for 1.0 | OFFICIAL_CONFIRMED | Important: About MODs and 1.0! | Pocketpair | https://steamcommunity.com/app/1623730/announcements/detail/1811772772360578 | 2026-07-08 | Not shown | 2026-07-23 | About MODs and 1.0 | Manual removal and verification recommended | High | None |
| Unreal PAK and IoStore are different package mechanisms | OFFICIAL_CONFIRMED | Packaging Your Project / Zen Loader | Epic Games | https://dev.epicgames.com/documentation/en-us/unreal-engine/packaging-your-project | Unreal Engine 5.8 | Not shown | 2026-07-23 | Packaging / IoStore | .pak archive versus .utoc/.ucas containers | High as engine fact | Palworld usage remains unknown |

## Appendix B. Path Matrix

Deletion Allowed is No unless both official permission and a future PalGuard ownership proof exist. This audit found no such combined proof for a PalGuard operation.

In this matrix, `game-managed` is not an ownership class. It means only `official-loader/game-deployment destination`: a location used by the official loader or game deployment flow. Deployment authority, ownership evidence, management authority, and deletion authority are separate axes. A `Yes` in that column never grants PalGuard permission to write, move, rename, or delete.

| Artifact | Client Path | Server Path | Steam-managed | Official-loader/game-deployment destination | PalGuard-managed | Read-only | Writable by external loader/operator | Deletion Allowed | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Workshop content root | Steam library\steamapps\workshop\content\1623730 | Explicit WorkshopRootDir or external path; default server source may be Mods\Workshop | Yes | No | No | Yes | No | No | Pocketpair package docs; Steamworks |
| Client Workshop item package | Workshop root\<item ID> | Not a client/server-common path | Yes | Loader reads it | No | Yes | No | No | Pocketpair package docs |
| Server default Workshop package | N/A | PalServer directory\Mods\Workshop\<any folder>\Info.json | Operator/Steam source depends on acquisition | Loader reads/deploys | No | Yes | No | No | Server Guide 1.0.0 |
| Info.json | Directly under client package | Directly under server package | Source package managed by Steam or operator | Loader-managed input | No | Yes | No | No | Pocketpair package docs |
| PalModSettings.ini | Mods\PalModSettings.ini; client UI is supported path | Mods\PalModSettings.ini | No | Yes | No | Yes | Game/operator may write | No | Pocketpair technical/server docs |
| ActiveModList | Inside PalModSettings.ini | Inside PalModSettings.ini | No | Yes | No | Yes | Game/operator may write | No | Pocketpair technical/server docs |
| InstallManifest.json | UNKNOWN | Mods\ManagedMods\<PackageName>\InstallManifest.json | No | Yes; creation/path only, authority unknown | No | Yes | Loader-generated; PalGuard observation only | No | Server Guide 1.0.0 |
| Official PAK package artifact | Package source Paks\; installed target documented | Package source Paks\; installed target Pal\Content\Paks\~WorkshopMods | Source Workshop is Steam-managed | Installed destination is an official-loader/game-deployment destination; ownership not established | No | Yes | External loader only | No | Pocketpair technical docs |
| LogicMods artifact | Package source LogicMods\ | Installed target Pal\Content\Paks\LogicMods | Source may be Steam-managed | Installed destination is an official-loader/game-deployment destination; ownership not established | No | Yes | External loader only | No | Pocketpair technical docs |
| .utoc / .ucas | UNKNOWN | UNKNOWN | UNKNOWN | UNKNOWN | No | Yes | No | No | Palworld-specific contract UNKNOWN; generic Unreal fact only |
| Manual PAK | User-selected unknown path | User-selected unknown path | No | Possibly | No | Yes | No | No | Repository audit plus official package separation |
| Legacy UE4SS/Lua/PalSchema | User-selected unknown path | User-selected unknown path | No unless packaged | Possibly | No | Yes | No | No | Official package model does not prove loose-file ownership |

## Appendix C. Client vs Server Matrix

| Feature | Steam Client | Windows Dedicated Server | Evidence class | Source | PalGuard Handling | Unknowns |
| --- | --- | --- | --- | --- | --- | --- |
| Official loader platform | Windows Steam | Windows dedicated server | TOOL_REPOSITORY_CONFIRMED / OFFICIAL_CONFIRMED (target-specific) | 01-General.md; Server Guide | Separate target profiles | Non-Windows loader scope |
| Workshop app ID | 1623730 | Source may be specified externally | TOOL_REPOSITORY_CONFIRMED for client layout | 02-Package.md | Record separately from PackageName | Multi-library path |
| Workshop package folder | Item ID in documented client layout | Any folder name allowed in default Mods/Workshop | TOOL_REPOSITORY_CONFIRMED / OFFICIAL_CONFIRMED (context-specific) | 02-Package.md; Server Guide | Folder name is evidence only | Generic server ownership |
| Info.json | Directly under package | Directly under package | TOOL_REPOSITORY_CONFIRMED / OFFICIAL_CONFIRMED (scope-specific) | 02-Package.md; Server Guide | Read-only parse | Complete schema |
| PackageName | Loader key | Loader key | TOOL_REPOSITORY_CONFIRMED | 04-Tech.md | Composite identity only | Collisions |
| bGlobalEnableMod | UI-managed Mod Management path | Direct INI setting | OFFICIAL_CONFIRMED / TOOL_REPOSITORY_CONFIRMED | 04-Tech.md; Server Guide | Do not edit | Client write timing |
| WorkshopRootDir | Automatically added per official tool docs | Manually set or launch option | OFFICIAL_CONFIRMED / TOOL_REPOSITORY_CONFIRMED | 04-Tech.md; Server Guide | Do not edit | Exact client generation |
| ActiveModList | UI-managed | Direct INI setting | OFFICIAL_CONFIRMED / TOOL_REPOSITORY_CONFIRMED | 04-Tech.md; Server Guide | Do not reorder/edit | Order semantics |
| IsServer InstallRule | Client rule may omit | Required for server-designed mod | TOOL_REPOSITORY_CONFIRMED | 04-Tech.md | Display only | Mixed-rule failure |
| Apply timing | Palworld startup | Server restart | TOOL_REPOSITORY_CONFIRMED / OFFICIAL_CONFIRMED | 04-Tech.md; Server Guide | Process guard | Live reload |
| InstallManifest | UNKNOWN | Generated under ManagedMods; creation/path/timing only | OFFICIAL_CONFIRMED | Server Guide | Read-only observation only; no authority or ownership proof | Schema, completeness, client scope, uninstall, rollback, recovery |
| Dependencies | Declared PackageName array | Same declaration plus server compatibility | TOOL_REPOSITORY_CONFIRMED / OFFICIAL_CONFIRMED (scope-specific) | 02-Package.md; Server Guide | Display declarations only | Version/cycle resolution |
| Client/server synchronization | UNKNOWN | UNKNOWN | UNKNOWN | No reviewed source | Never assume synchronization | Join contract |
| Steam update race | Background/launch update possible | API/temp cache flow possible | OFFICIAL_CONFIRMED (Valve Steamworks) | Steamworks | Block while unstable | Palworld integration |

## Appendix D. Terminology

| Term | Meaning in this audit |
| --- | --- |
| Official loader | Pocketpair's official Palworld MOD loader introduced with v0.7 and documented for 1.0.0 |
| Workshop item | Steam-published user-generated content identified by a Steam PublishedFileId/item ID |
| App ID | Steam application identifier; Palworld client Workshop app ID is 1623730 |
| Package | A folder in the official package format containing Info.json and mod payload |
| Info.json | Package metadata consumed by the official loader |
| PackageName | Official loader key stored in Info.json; not globally unique |
| InstallRule | Canonical singular JSON key in Info.json; its value is an array. PalGuard uses this exact name internally, while the complete rule schema remains unknown |
| InstallRules | Document-level plural terminology for multiple installation rules; not a JSON key and not a parser alias |
| InstallManifest.json | Official-loader-generated artifact at the documented server path; schema, field semantics, completeness, authority, ownership, uninstall, rollback, recovery, and PalGuard management permissions are unknown |
| PalModSettings.ini | INI file holding global mod enablement, WorkshopRootDir, and ActiveModList |
| ActiveModList | Repeated PackageName entries for enabled mods; load-order semantics unknown |
| PAK | Unreal archive artifact; official Palworld package type and destination are documented |
| IoStore | Unreal container mechanism using .utoc and .ucas; Palworld official MOD usage is unknown |
| UE4SS | A mod/runtime category supported by the official package model; loose legacy installs remain separate |
| Lua | Official package InstallRule type through UE4SS |
| LogicMods | Official package InstallRule type with a documented Pal\Content\Paks\LogicMods destination |
| PalSchema | Official dependency/package category; PalSchema core PackageName is PalSchema |
| game-managed | Only an official-loader/game-deployment destination; it does not establish PalGuard ownership, MOD ownership, management authority, or deletion authority |
| Deployment authority | Authority of the official loader/game deployment flow to use a destination; separate from ownership and PalGuard permission |
| Ownership evidence | Evidence linking an artifact to a source or owner; a destination, manifest, filename, or PackageName alone is insufficient |
| Management authority | Permission to inspect or manage an artifact; not implied by deployment destination or manifest presence |
| Deletion authority | Separate future permission to delete an artifact; unknown ownership means no deletion authority |
| Managed | A future PalGuard ownership state only when independently evidenced; not a claim that official-loader deployed files are PalGuard-owned |
| Ownership proof | Evidence sufficient to authorize a specific future PalGuard action; filenames and extensions are insufficient |
| UNKNOWN | Evidence is insufficient; fail-closed behavior is required |
