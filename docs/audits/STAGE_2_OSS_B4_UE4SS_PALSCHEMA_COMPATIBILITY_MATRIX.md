# Stage 2-OSS-B4 — UE4SS / PalSchema Compatibility Matrix

- Project: `NaN-De-NaN/PalGuard`
- Stage: `Stage 2-OSS-B4 — UE4SS / PALSCHEMA COMPATIBILITY MATRIX`
- Mode: `AUDIT / DESIGN / RESEARCH_ONLY / DOC_ONLY`
- Inspected: 2026-08-17 (Asia/Tokyo)
- Primary target: Windows 11 x64 / Palworld Steam client / Read-only Diagnostic
- Static Containment: `ACTIVE`

## 1. Result

`GO_STATIC_LOADER_DIAGNOSTICS_CONTRACT`

PalGuard may make a bounded set of static, read-only diagnostic claims about UE4SS and PalSchema presence, coarse lineage, structural completeness, and duplicate-install risk, without executing, loading, or hashing-against-a-maintained-registry any of the three upstreams. The strongest safe ceiling for most claims is `CANDIDATE`, `STRUCTURALLY_OBSERVED`, or `RUNTIME_COMPATIBILITY_UNVERIFIED`. Exact fork build/version identification is **not achievable** from currently available static/on-disk evidence and is deferred, not solved, by this Stage — the Palworld UE4SS fork's own upstream release metadata was found to be internally self-contradictory (Section 7), which forecloses any confident version/hash claim without a separately authorized, separately maintained hash registry (Section 16).

`OSS_MVP_RESEARCH_SUFFICIENT` — no further OSS research is required before returning to the primary PalGuard roadmap. B2 remains `DEFER_REPAK`. B3 remains `POST_MVP`.

## 2. Stage Contract

### Requested outcome

Fix what PalGuard may safely say, from static read-only observation alone, about UE4SS and PalSchema presence, lineage, prerequisite satisfaction, and duplicate-install risk — without proving runtime compatibility.

### Governing rule

Static presence does not prove runtime compatibility. `PRESENCE_OBSERVED` is not `COMPATIBLE`. A recognizable folder shape is not a working mod. This Stage distinguishes `PRESENCE_OBSERVED`, `LINEAGE_CANDIDATE`, `VERSION_CORRELATION_AVAILABLE`, `PREREQUISITE_MATCH_CANDIDATE`, `STATICALLY_CONSISTENT`, and `RUNTIME_COMPATIBILITY_UNVERIFIED` and keeps every diagnostic within E0–E2 evidence (Section 9, reused from Stage 2-OSS-B1). No E4/runtime level exists.

### Non-scope

No UE4SS/PalSchema execution, DLL load, injection, game launch, MOD execution, repair, install, uninstall, real Palworld/Steam scan, save-data access, scanner/registry/resolver implementation, dependency addition, or Electron/IPC/Preload/Renderer/Native-Helper change occurred or is authorized by this Stage.

## 3. Repository Baseline

```text
Branch: feature/stage2cne-k-p2-handle-enumeration-e2e
HEAD (before this Stage's write): a4c3a4ce43f3a9276ce2e21fd563501285e76828
HEAD subject: docs: define Stage 2-OSS-B1 detection contract
Stage 2-OSS-A committed prerequisite: PASS (68a926e)
Stage 2-OSS-B1 committed prerequisite: PASS (a4c3a4c)
Working tree baseline: DIRTY / pre-existing active Native-track work (Stage 2-NR-B1 / Stage 2-CNE-T-PROVISION line)
```

This Stage does not reset, clean, stash, restore, or modify the pre-existing dirty state. `PALGUARD_CURRENT_STATE.md`, the Native prototype sources, containment tests, and pending Stage 2-CNE-T audits/patches are untouched by this Stage.

Repository facts used by this contract (reconfirmed from `src/shared/**`):

- `src/shared/target.ts` — `ModTechnology` remains `'pak' | 'ue4ss-core' | 'lua' | 'logic-mod' | 'palschema-dependent' | 'unknown'`. No `ue4ss-native` or IoStore value exists (unchanged from the B1 finding).
- `src/shared/diagnostics.ts` — `DiagnosticCode` has generic `DEPENDENCY_UNRESOLVED`, `DEPENDENCY_AMBIGUOUS`, `CONTRADICTORY_EVIDENCE`, `OWNERSHIP_UNKNOWN`, `TARGET_MISMATCH`, but no loader-lineage-specific or duplicate-loader-specific code.
- `src/shared/state.ts` — `SupportState`, `ValidationState`, `AvailabilityState`, `LifecycleObservation`, `ProcessRaceState` are independent axes; none directly represents "loader lineage" (canonical vs. fork vs. unknown).
- `src/shared/authority.ts` — `PalGuardOperationAuthority = 'none'` only. No repair/delete/enable/disable authority exists to leak.

## 4. Source / Freshness Record

All sources below were reverified live via read-only WebFetch/WebSearch (GitHub REST API JSON preferred over rendered HTML) on **2026-08-17**. B1's 2026-08-15 revisions are treated as historical, not assumed current.

| Source | Scope | Revision inspected 2026-08-17 | Freshness result vs. B1 (2026-08-15) | Evidence class |
| --- | --- | --- | --- | --- |
| [UE4SS-RE/RE-UE4SS](https://github.com/UE4SS-RE/RE-UE4SS) | canonical UE4SS | `main` HEAD `d7e7826d415b0332b43439a64e6c87f64019be03` (2026-08-15T16:46:15Z); stable tag `v3.0.1` unchanged (2024-02-14) | HEAD differs from B1's recorded `4063b982757d022e3c25230d902884c13fbc49f9`; both same calendar date window but different SHAs — see Section 6 discrepancy note | `REPOSITORY_CONFIRMED`, triangulated 3 ways (REST API, raw Atom feed, `experimental-latest` asset filename `git describe` string) |
| [UE4SS-RE/RE-UE4SS releases/tags/experimental-latest](https://github.com/UE4SS-RE/RE-UE4SS/releases/tag/experimental-latest) | moving pre-release channel | asset `UE4SS_v3.0.1-1028-gd7e7826d.zip`, asset `updated_at: 2026-08-15T17:03:19Z` | new evidence class not separately tracked in B1; confirms 1028-commit gap between stable and moving channel | `REPOSITORY_CONFIRMED` |
| [Okaetsu/RE-UE4SS](https://github.com/Okaetsu/RE-UE4SS) | Palworld UE4SS fork | `main` unchanged, `pushed_at: 2026-08-06T07:24:46Z`; `compare/UE4SS-RE:main...Okaetsu:main` → `behind_by: 10, ahead_by: 0`, merge-base `662df91503379fc383bc745f7ade795d7b2ca215` | HEAD unchanged from B1's `662df915...`; new finding this pass: `main` has **zero** independent commits vs. upstream (pure tracking fork) | `REPOSITORY_CONFIRMED` |
| [Okaetsu/RE-UE4SS releases/tags/experimental-palworld](https://github.com/Okaetsu/RE-UE4SS/releases/tag/experimental-palworld) | Palworld-specific distribution | `published_at: 2025-02-20T15:16:34Z` (not 2026 — corrects any HTML-render misreading); tag ref resolves to `c62ada0915b54d607034894553198376c8096726`; release prose cites a **different** SHA `c838a8acaade1a0f860bdf249f039e58f4e10088` | materially new finding not present in B1: tag ref and release prose cite mutually inconsistent commits, and neither matches Palworld-specific content — see Section 7 | `REPOSITORY_CONFIRMED`, internally inconsistent (recorded, not resolved) |
| [Okaetsu/PalSchema](https://github.com/Okaetsu/PalSchema) | canonical PalSchema | `main` HEAD `e05954b1435f7a018e8a9208cec36ad6a30ad6e2`; latest release **`0.6.3`** (2026-08-15T12:54:33Z) | supersedes B1's recorded `0.6.1` (2026-07-19); `0.6.2` and `0.6.3` both shipped same day 2026-08-15, `0.6.3` hotfixes a `0.6.2` regression | `REPOSITORY_CONFIRMED`, tag SHA = HEAD SHA (internally consistent) |
| [PalSchema docs — installation](https://okaetsu.github.io/PalSchema/docs/installation) / [getting started](https://okaetsu.github.io/PalSchema/docs/gettingstarted) | manual install, UE4SS prerequisite, layout | pages dated "Last updated Aug 3, 2026" / "Jul 9, 2026", both still display version **`0.6.0`** | doc/release mismatch **widened**: B1 recorded a 1-version gap (`0.6.0` docs vs `0.6.1` release); now a 3-version gap (`0.6.0` docs vs `0.6.3` release) | `OFFICIAL_UPSTREAM_DOCS`, moving page |
| [docs.ue4ss.com — installation guide](https://docs.ue4ss.com/installation-guide.html) | canonical UE4SS install layout | live page | new source not separately cited in B1; documents old flat layout and new `ue4ss/` subfolder layout, plus "central install" multi-game layout | `UPSTREAM_DOCS_CONFIRMED` |
| [pwmodding.wiki — UE4SS installation](https://pwmodding.wiki/docs/users/ue4ss/installation) | Palworld-community install guide for the fork | live page | new source; documents `<Pal>\Binaries\Win64\` (Steam) / `<Pal>\Binaries\WinGDK\` (Game Pass) manual install path | `COMMUNITY_DOCS`, implementation evidence only |

Claim-scoped source identifiers (extends the B1 set):

| Source ID | Scope |
| --- | --- |
| `UPSTREAM-UE4SS-CANONICAL-B4` | canonical UE4SS install-layout change, `experimental-latest` mutability, `patternsleuth-games.md` game list |
| `UPSTREAM-UE4SS-PALWORLD-B4` | Okaetsu fork tag/branch/commit inconsistency, tracking-fork status, coexistence warning |
| `UPSTREAM-PALSCHEMA-B4` | PalSchema `0.6.3` release notes, exact UE4SS-prerequisite quote, distribution channels |
| `COMMUNITY-PWMODDING` | Palworld-community install-path documentation for the fork; implementation evidence, not official Pocketpair specification |

## 5. Target Scope

Unchanged from Stage 2-OSS-B1 Section 5: Windows 11 x64 / Steam client is `PRIMARY_MVP_TARGET`; Windows dedicated server remains `RESEARCH_EVIDENCE_ONLY`; WinGDK/Game Pass and non-Windows remain `NOT_APPLICABLE` to MVP, though the fork's community install guide documents a WinGDK path (`Content/Pal/Binaries/WinGDK/`) as implementation evidence only — it does not expand official support.

## 6. Canonical UE4SS Baseline

- Identity: `UE4SS-RE/RE-UE4SS`, MIT license, default branch `main`.
- Stable release: `v3.0.1`, published 2024-02-14, `prerelease: false`. Exact commit SHA for the tag was **not resolvable** via the REST API fields fetched this pass — `UNKNOWN`.
- Moving channel: `experimental-latest`, `prerelease: true`, assets rebuilt on every push. Current asset name `UE4SS_v3.0.1-1028-gd7e7826d.zip` is a `git describe` string — 1028 commits ahead of `v3.0.1`, embedding short SHA `d7e7826d`, which cross-corroborates HEAD-of-main.
- HEAD of `main`: `d7e7826d415b0332b43439a64e6c87f64019be03` (2026-08-15T16:46:15Z), triangulated via REST API, raw Atom commit feed, and the `experimental-latest` asset filename independently.
- **Discrepancy record (unresolved, not normalized)**: Stage 2-OSS-B1 recorded HEAD as `4063b982757d022e3c25230d902884c13fbc49f9`, also dated 2026-08-15. This Stage's fresh, triple-triangulated check returns `d7e7826d...` for the same calendar date. Both are well-formed 40-hex SHAs. The exact reconciliation (later same-day commits vs. a transcription artifact in one of the two sessions) is unverified. This Stage records `d7e7826d...` as the more strongly evidenced value (3 independent corroborating sources vs. B1's single-source record) without asserting B1 was wrong.
- Install layout **changed across versions** and both remain valid simultaneously: the historical/legacy layout places `dwmapi.dll`, `UE4SS.dll`, and the `Mods` folder directly in the game's `Binaries/Win64/`; the current default layout (per the `experimental-latest` release body itself) moves `UE4SS.dll`, settings, and mods into a `ue4ss/` subfolder next to the executable, leaving only the `dwmapi.dll` proxy in `Win64/`. The release body states existing legacy installs continue to work "if the UE4SS dll is replaced directly." A "central install" (multi-game) layout is separately documented at docs.ue4ss.com, splitting a shared `UE4SS.dll` location from a per-game working directory holding `Mods`, `UE4SS-settings.ini`, `UE4SS.log`, `UE4SS.dll`, `dwmapi.dll`.
- No documented on-disk version-authenticity marker was found (no binary resource-version field, dedicated `VERSION` file, or startup log version line is documented by upstream). Any version string that might exist in a log/ini is not proof of authenticity — release-asset naming shows version identifiers are build-time strings, trivially copyable alongside the DLL.
- `UE4SS-settings.ini` is packaged (`assets/UE4SS-settings.ini` in-repo). `UE4SS.log` is documented as created in the working directory (moderate confidence, not independently re-fetched from the primary doc page). No `mods.txt`/`enabled.txt`-style file was found or documented this pass; the `Mods` folder's own per-mod subdirectories appear to represent enabled state. This narrows — but does not contradict — B1's more general Section 12/13 references to `mods.txt`/`enabled.txt` as a UE4SS-ecosystem convention observed via Vortex/PalSchema documentation rather than canonical UE4SS itself.
- License: MIT, confirmed via GitHub API `license.spdx_id`.
- **Game compatibility**: canonical `docs/patternsleuth-games.md` is a generic Unreal-Engine-version compatibility list organized by engine version, not by game. **Palworld is not named anywhere in it.** The canonical README states only UE version targeting ("4.12 to 5.7"). Canonical UE4SS's own issue tracker carries multiple open Palworld-specific bug reports (crashes, save errors, connection refusals tied to Palworld engine build `0.4.1.5`) — user-filed evidence of known friction, not an upstream compatibility claim. This directly confirms the B4 instruction's prohibition: do not infer Palworld compatibility from generic UE4SS support.

Unknown / could not verify: exact commit SHA for the `v3.0.1` tag; existence of a binary version-resource field; verbatim `UE4SS.log` format; verbatim LICENSE file text (SPDX confirmed, body not re-read).

## 7. Palworld Fork Baseline

- Identity: `Okaetsu/RE-UE4SS`, a real GitHub fork (`fork: true`) of `UE4SS-RE/RE-UE4SS`, default branch `main`. `main` has **zero independent commits** versus upstream (`ahead_by: 0, behind_by: 10`) — it is a pure tracking fork with no Palworld-specific development on `main` itself.
- No `experimental-palworld` **branch** exists. Palworld-specific distribution exists only as a release **tag**: `main`, `luaobj-constexpr-fix`, `cppmod-modname-fallback`, `bp-hooks`, `logicmod-temp-fix` are the only branches present.
- **Critical finding — internally inconsistent release metadata.** The `experimental-palworld` release:
  - `published_at: 2025-02-20T15:16:34Z` (not 2026 — corrects a plausible HTML-render misreading in earlier passes).
  - Release prose states the build is cut from SHA `c838a8acaade1a0f860bdf249f039e58f4e10088` and says "Updated on 19th of July 2026."
  - The tag **ref itself** resolves to a *different* SHA, `c62ada0915b54d607034894553198376c8096726` — dated 2025-02-20, message "Merge pull request #801 ... Performance improvements for script hooks" — a generic upstream merge with no Palworld-specific content.
  - The SHA *named in the prose* (`c838a8ac...`) does exist but is dated 2026-07-15 with message "feat(LuaMadeSimple): add optional argument for is_function" — also unrelated to Palworld/engine `0.4.1.5`, and it postdates the release, so it cannot be what was originally shipped in February 2025 either.
  - **Net effect: neither commit reference in this release reliably identifies what is actually inside the shipped zip files.** This is stronger and more specific than B1's general "moving release, not reproducibly identified by tag alone" note — it is a demonstrated tag-ref/prose-SHA/content mismatch, not merely staleness risk.
  - A second, undocumented tag `3.0.1-Pal-1` → `8be2aadd3c4d091b07d8c6e9d23eb6b3d1defeda` exists with **no GitHub Release page** (404), dated 2024-09-04, message "Update UE Submodule" — an orphaned/stale tag, not a stable pinned alternative.
  - Release assets: `UE4SS-Palworld.zip` (7,217,022 bytes), `UE4SS-Palworld_zDev.zip` (38,016,495 bytes), plus a bundled `MemberVariableLayout.ini`. **Both asset filenames are unversioned** (no embedded SHA/version string), in direct contrast to canonical UE4SS's `experimental-latest` asset (`UE4SS_v3.0.1-1028-gd7e7826d.zip`), which embeds a `git describe` identity for free.
  - Corroboration: `UE4SS-Palworld.zip`'s asset `updated_at` is `2026-07-19T07:14:13Z` — matching the release prose's "Updated on 19th of July 2026" claim. `UE4SS-Palworld_zDev.zip` was updated even more recently, `2026-08-10T19:56:52Z`. **The GitHub release's displayed `published_at` date (Feb 2025) does not reflect binary currency** — the only timestamp that tracks actual shipped-content freshness is the mutable asset `updated_at` field, which is not observable from a user's local disk at all (it is release-page/API metadata, not a file artifact). This means a purely on-disk PalGuard diagnostic has **no reliable freshness signal for this fork whatsoever** — not even an untrustworthy one.
- Relationship to PalSchema: same maintainer (Okaetsu), but PalSchema's own README points to generic "UE4SS Docs" rather than an explicit in-README named dependency on this specific fork/tag. The dependency direction is documented on PalSchema's *docs site* (Section 8), not confirmed in-repository this pass.
- Static distinguishing evidence: presence of `MemberVariableLayout.ini` alongside a `ue4ss` folder is the primary Palworld-specific static marker. Binary/DLL filenames (`UE4SS.dll`, `dwmapi.dll`) are **not** distinguishable by name alone between canonical and fork builds; disambiguation would require hash or embedded build-string comparison, and per the finding above there is no trustworthy canonical hash to compare against from upstream release metadata itself.
- Historical/stale-fork risk: the release's own body confirms this build was cut specifically because Palworld game patch `0.4.1.5` introduced breaking engine edits. The maintainer states intent to keep the GitHub release and Steam Workshop UE4SS build "always on the same version," and explicitly warns: *"if you're using the workshop version of UE4SS, you should NOT have this installed at the same time, otherwise the game WILL crash due to attempting to load two copies of ue4ss."* This is affirmative, maintainer-documented evidence of a duplicate-loader failure mode (Section 14).
- License: MIT.
- Manual install path (per `COMMUNITY-PWMODDING`, implementation evidence only, not Pocketpair specification): `<Pal>\Binaries\Win64\` (Steam) or `<Pal>\Binaries\WinGDK\` (Game Pass), receiving the `ue4ss` folder, `dwmapi.dll`, and (for manual installs) `MemberVariableLayout.ini` inside `ue4ss\`. No `Mods\NativeMods\UE4SS` reference was found in this community source — that path pattern belongs to Pocketpair's *official Workshop loader* (per Stage 2-OSS-B1 Section 6), a distinct install mechanism from this fork's manual `Binaries\Win64\` path. The two paths are independently real and can physically coexist on disk without a file conflict (different load mechanisms — Workshop's own vs. the `dwmapi.dll` proxy) while producing a runtime crash if both are active — exactly the duplicate-loader-candidate shape B1 anticipated in Section 16 ("Duplicate Loader Contract").

**Primary question — can PalGuard statically distinguish canonical UE4SS, this Palworld fork, stale variants, and unknown variants without executing them?**

Partially. PalGuard can distinguish, with reasonable static confidence:

- canonical UE4SS layout vs. a Palworld-fork-shaped layout, via presence/absence of `MemberVariableLayout.ini` next to the `ue4ss` working directory, plus the unversioned-vs-`git describe`-named asset convention (observable only if the user's own download artifact/README is retained, not typically true post-install);
- the legacy flat `Win64/` layout vs. the current `ue4ss/`-subfolder layout for either lineage (both valid, per Section 6);
- coexistence of an official-Workshop-path UE4SS-core candidate and a manual-`Binaries\Win64\`-path UE4SS candidate (duplicate-loader candidate).

PalGuard **cannot** statically distinguish, with the currently available evidence:

- which exact commit/build of the fork is installed, or whether it is "stale" relative to the fork's own latest — the fork ships no version string in its release filenames, its tag/commit metadata is internally self-contradictory (above), and no changelog of discrete point releases exists to anchor against;
- whether an on-disk `UE4SS.dll` is the canonical build or the fork build by name/hash alone, without a separately maintained and separately authorized hash registry (Section 16) built from actually-observed shipped bytes rather than tag/commit metadata (which cannot be trusted for this fork).

Unknown / could not verify: whether PalSchema's README/docs states this fork/tag as a hard dependency in-repository (only a docs-site statement was found, Section 8); whether embedded build-date/version strings exist inside `UE4SS.dll` itself (would require opening/parsing the binary — out of scope); a `Mods\NativeMods\UE4SS`-style alternate manual path (not evidenced in the community source consulted); the tag's move history (GitHub API exposes only current ref state).

## 8. PalSchema Baseline

- Identity: `Okaetsu/PalSchema`, not a fork (`fork: false`), MIT license, default branch `main`, `pushed_at: 2026-08-15T12:54:33Z`.
- Latest stable release: **`0.6.3`**, published 2026-08-15T12:54:33Z, `target_commitish: main`. Commit SHA verified two independent ways (tag object SHA and HEAD-of-main SHA both resolve to `e05954b1435f7a018e8a9208cec36ad6a30ad6e2`, an internally **consistent** record — unlike the UE4SS fork in Section 7). Release chain since B1's `0.6.1` (2026-07-19): `0.6.2` and `0.6.3` both published 2026-08-15, with `0.6.3` explicitly hotfixing a `0.6.2` regression (record-data-reset bug affecting capture counts) the same day.
- **Doc/release mismatch widened**: live docs (`/installation`, `/gettingstarted`) still display version `0.6.0` as of pages dated "Last updated Aug 3, 2026" / "Jul 9, 2026" — a 3-version gap against the actual `0.6.3` release, versus the 1-version gap (`0.6.0` docs / `0.6.1` release) B1 recorded on 2026-08-15.
- **Exact current UE4SS prerequisite, quoted**: *"As of Palworld patch 0.4.1.5, you'll need the Palworld specific version of UE4SS"*, linking directly to `https://github.com/Okaetsu/RE-UE4SS/releases/tag/experimental-palworld`, warning *"If you skip this step, you will experience crashing when you start Palworld, you've been warned."* The `0.6.3` release notes independently restate: *"You must update your UE4SS to the latest available version available here [same tag link] for the mod to function properly."* This is a specific-fork requirement, not a loose "latest UE4SS" statement — and per Section 7, "latest available version" at that link is not a statically verifiable quantity from the tag's own metadata. The docs separately explain *why*: Palworld's engine modifications require a `MemberVariableLayout.ini` that only this fork ships, and PalSchema states it is "specifically built on the linked version of UE4SS."
- Static layout evidence: install path is `.../Pal/Binaries/Win64` (Steam) or `.../Content/Pal/Binaries/WinGDK` (Game Pass) → `Mods/` (UE4SS mods directory) → a `PalSchema/` folder extracted there. UE4SS-level files referenced: `mods.json`, `mods.txt` (standard UE4SS mod-toggle files, not PalSchema-specific), `UE4SS-settings.ini`, and `MemberVariableLayout.ini` (required at the UE4SS installation directory, per the fork requirement above). PalSchema's own mod-package layout, under its `mods/` directory, is one folder per mod (e.g. `mods/MyFirstMod/`) containing category subfolders with a fixed literal set observed in current docs: `appearance`, `blueprints`, `buildings`, `enums`, `helpguide`, `items`, `pals`, `raw` (for arbitrary data-table mods, explicitly documented as having no safety logic), `skins`, `spawns`, `translations` — each holding `.json`/`.jsonc` files.
- **Not reconfirmed this pass**: the `dlls/` and `schemas/` top-level folders under `Mods/PalSchema/` that Stage 2-OSS-B1 previously recorded. This pass's doc fetches did not resurface those names (a WebFetch summarization limitation, not a contradiction). Treat as `UNKNOWN` this pass, not overridden and not freshly confirmed — B1's record stands as the best available evidence pending a future re-check.
- Version markers: release archive naming embeds version (`PalSchema_0.6.3.zip`, `PalSchema_0.6.3_Dev.zip`). Source contains `version.h`/`version.rc` at repo root, consistent with a compiled Windows PE `VERSIONINFO` resource likely present on the shipped DLL — this is an **inference from source layout**, not a directly observed binary field (no binary was downloaded or inspected).
- Static prerequisite check feasibility: no manifest file inside the PalSchema package itself was found declaring/naming a required sibling UE4SS DLL. The dependency is enforced only by (a) documented runtime crash behavior, and (b) the shared requirement that both PalSchema and the fork rely on `MemberVariableLayout.ini` existing in the UE4SS installation directory. **The strongest safe static proxy signal is: does `MemberVariableLayout.ini` exist in the UE4SS root** — not a PalSchema-authored manifest, but the one concrete file both upstream sources independently anchor the prerequisite to.
- Safe vs. overclaim: `SAFE` — "PalSchema folder present, `MemberVariableLayout.ini` absent from the UE4SS root → prerequisite-missing candidate; PalSchema's own documentation states this exact absence is the crash trigger." `OVERCLAIM` — "mod broken," "will not work," "confirmed incompatible." Absence of a file is necessary-condition evidence, not sufficient proof of runtime behavior.
- Distribution/Workshop: PalSchema itself is distributed via Steam Workshop, Nexusmods, and manual GitHub-release zips (three parallel channels) per the `0.6.3` release notes. Whether PalSchema mod packages flow through Pocketpair's official `PalSchema-dependent` Workshop taxonomy category (established in Stage 2-OSS-B1 Section 6) was not independently re-verified this pass — treat B1's record as standing.
- Version-mismatch/breakage history: PalSchema's `0.6.3` notes directly document a same-day regression-and-hotfix cycle (`0.6.2` → `0.6.3`). The earlier B1-referenced Palworld-0.7.0-era pak-location compatibility issue around PalSchema `0.5.0`+ was not independently re-verified this pass.

Unknown / could not verify: exact current `dlls/`/`schemas/` folder names under `Mods/PalSchema/`; whether the Pocketpair Workshop `PalSchema-dependent` category statement still holds (not re-checked); the `0.5.0`-era Palworld-0.7.0 pak-location detail from B1 (not re-confirmed); literal on-disk DLL version-resource field content (out of scope — no binary inspection).

## 9. Evidence Model

Reused unchanged from Stage 2-OSS-B1 Section 8:

| Level | Meaning | B4 applicability |
| --- | --- | --- |
| `E0 — Candidate Presence` | one weak observable in an approved context | `.pak`/DLL/folder name alone; insufficient for any strong claim |
| `E1 — Structural Evidence` | bounded structure/metadata accepted | recognized `ue4ss`/`Mods/PalSchema` folder shape, `MemberVariableLayout.ini` presence |
| `E2 — Correlated Evidence` | independent observations agree | Workshop-path loader + manual-path loader coexistence; PalSchema folder + missing `MemberVariableLayout.ini` |
| `E3 — Deep Format Evidence` | bounded parser recognizes container/mount/index facts | not applicable to loader diagnostics; reserved for PAK/IoStore (B2/B3), which remain deferred |

B4 diagnostics remain within E0–E2, consistent with the Stage instruction. No E4/runtime level is introduced. Runtime execution is prohibited, not merely unnecessary.

## 10. Static Compatibility Claim Ceiling

| Claim shape | Permitted | Prohibited |
| --- | --- | --- |
| "UE4SS-shaped artifact observed" | `PRESENCE_OBSERVED` | "UE4SS is installed and working" |
| "`MemberVariableLayout.ini` + `ue4ss` folder observed" | `LINEAGE_CANDIDATE` (Palworld-fork-shaped) | "this is the Palworld fork, build X" |
| "PalSchema folder + declared UE4SS-fork requirement" | `PREREQUISITE_MATCH_CANDIDATE` if `MemberVariableLayout.ini` present, `PREREQUISITE_MISSING_CANDIDATE` if absent | "PalSchema will load" / "PalSchema is broken" |
| "layout matches documented shape with no internal contradiction" | `STATICALLY_CONSISTENT` | "compatible" |
| anything about actual injection, pattern-scan success, ABI compatibility, Lua execution, save safety | none | any claim at all — remains `RUNTIME_COMPATIBILITY_UNVERIFIED` unconditionally |

## 11. Presence / Structure Rules

- A bare `.dll` named `UE4SS.dll`, `dwmapi.dll`, or a `Mods` folder alone is `E0`, insufficient for any technology candidate beyond `PRESENCE_OBSERVED`.
- A recognized `ue4ss/` (or legacy flat-`Win64`) layout with `UE4SS-settings.ini` present is `E1`, `STRUCTURALLY_OBSERVED` UE4SS-core candidate.
- A recognized `Mods/PalSchema/` folder with a `mods/` subdirectory containing at least one recognized category name (Section 8) is `E1`, `STRUCTURALLY_OBSERVED` PalSchema candidate.
- Both legacy-flat and current `ue4ss/`-subfolder layouts must be checked; a single fixed-path check misclassifies valid installs (Section 6).
- Layout observation alone never proves the loader executed successfully, loaded a proxy DLL correctly, or is free of tampering.

## 12. Version Correlation Rules

- PalSchema's declared UE4SS prerequisite is a **named fork/tag URL**, not a parseable numeric version. PalGuard cannot compute a `VERSION_MISMATCH_CANDIDATE` against it, because the tag's own upstream metadata is internally inconsistent (Section 7) and carries no reliable version identity to compare against.
- The correct ceiling for "PalSchema requires this fork, is the observed UE4SS from that fork?" is `VERSION_RELATIONSHIP_UNVERIFIED`, not `VERSION_MISMATCH_CANDIDATE`, unless a future separately authorized hash registry (Section 16) supplies a trustworthy reference built from actually-observed shipped bytes.
- The one exception where a **coarse** version-shape correlation is safe: if the observed UE4SS layout has no `MemberVariableLayout.ini` at all, that is evidence the installed UE4SS is *not* fork-shaped (canonical-shaped instead), which is a lineage-bucket distinction (Section 15), not a numeric version comparison.
- PalSchema's own docs-vs-release version string mismatch (Section 8) is a fact about PalGuard's *research freshness*, not an on-disk observable — a user's local install does not carry PalSchema's website docs page. It must not be surfaced as a user-facing diagnostic; it belongs in this Stage's freshness record only.

## 13. Prerequisite Rules

- `PalSchema/` folder present + `MemberVariableLayout.ini` absent from the UE4SS root → `PREREQUISITE_MISSING_CANDIDATE`. This is the single highest-confidence prerequisite diagnostic this Stage established: both upstream sources (PalSchema docs, UE4SS fork release notes) independently anchor the requirement to this exact file, and PalSchema's own documentation states its absence is the crash trigger.
- Prohibited results from this evidence: `BROKEN`, `SAFE_TO_REPAIR`, `INSTALL_UE4SS`. Only the candidate label is permitted, per the Stage 2-OSS-B4 instruction's Missing Prerequisite Contract.
- `MemberVariableLayout.ini` present does not prove the correct fork build is present (Section 7) — it proves only that *some* file meeting the fork's documented name/location convention exists, which itself could be copied from any fork build, valid or stale.

## 14. Duplicate Loader Rules

- Coexistence of (a) an official-Workshop-deployed UE4SS-core candidate at Pocketpair's documented `Mods\NativeMods\UE4SS` path (Stage 2-OSS-B1 Section 6) and (b) a manual-install UE4SS candidate at `Binaries\Win64\` (`dwmapi.dll` + `ue4ss/` folder, per Section 7) is `DUPLICATE_LOADER_CANDIDATE`.
- This is the strongest-evidenced diagnostic in this Stage: the fork maintainer's own release notes explicitly warn that having both installed simultaneously **will** cause a crash from double-loading UE4SS. This is affirmative upstream documentation of the failure mode, not PalGuard inference.
- The two install locations can physically coexist on disk without any file-level conflict (different load mechanisms), so file-existence checks at both paths are both necessary and sufficient for the candidate-level claim; no deeper parsing is required.
- Result ceiling remains `DUPLICATE_LOADER_CANDIDATE`. PalGuard must not select a winner, disable one, delete one, or claim which (if either) will "win" at runtime.
- The undocumented, unreleased `3.0.1-Pal-1` tag (Section 7) is not evidence of a second maintained loader; it is stale/orphaned tag evidence only and must not be surfaced as an installable candidate.

## 15. Lineage Rules

- `CANONICAL_UE4SS_CANDIDATE`: `ue4ss`/legacy layout present, `MemberVariableLayout.ini` absent, no other fork-specific marker found.
- `PALWORLD_FORK_CANDIDATE`: `ue4ss`/legacy layout present, `MemberVariableLayout.ini` present alongside it.
- `UNKNOWN_UE4SS_LINEAGE`: layout present but neither of the above conditions cleanly resolves (e.g. partial/incomplete extraction, or a third-party layout PalGuard does not recognize).
- Filename equality alone (`UE4SS.dll`, `dwmapi.dll` present in both lineages) is insufficient to distinguish lineage — confirmed by both research lanes independently.
- `STALE_LINEAGE_CANDIDATE` is **not achievable** at the MVP static-evidence ceiling for the Palworld fork specifically: no version string exists in the fork's release filenames, its tag/commit metadata is self-contradictory (Section 7), and no changelog of discrete point releases exists to anchor a staleness comparison. This diagnostic name remains reserved in vocabulary but its evidence ceiling is `UNKNOWN` until a separately authorized hash-registry Stage exists (Section 16).

### Required Lineage Matrix

| Component | Canonical Source | Version Evidence | Fork Evidence | Static Distinguishability | Runtime Meaning |
| --- | --- | --- | --- | --- | --- |
| UE4SS (canonical) | `UE4SS-RE/RE-UE4SS` | `git describe` string in `experimental-latest` asset filename only; no in-package version marker documented; stable-tag commit SHA unresolved | N/A | layout shape (flat `Win64` vs. `ue4ss/` subfolder); absence of `MemberVariableLayout.ini` | `UNVERIFIED` |
| UE4SS (Palworld fork) | `Okaetsu/RE-UE4SS` `experimental-palworld` tag | unversioned asset filenames; tag ref / release-prose SHA / actual content mutually inconsistent (Section 7); asset `updated_at` is the only freshness-correlated timestamp and is not locally observable | fork of `UE4SS-RE/RE-UE4SS`, 0 ahead / 10 behind on `main` (pure tracking fork); Palworld distribution is a release tag, not a branch | `MemberVariableLayout.ini` + `ue4ss` folder = coarse lineage candidate only; exact build indeterminate statically | `UNVERIFIED` |
| PalSchema | `Okaetsu/PalSchema` | release tag/asset filenames versioned and internally consistent (`0.6.3`); live docs lag release by 3 versions (docs-side only, not on-disk observable) | N/A (not a fork) | `Mods/PalSchema` folder + `mods/<name>/<category>/` structure; `dlls/`/`schemas/` subfolder names unconfirmed this pass | `UNVERIFIED` |

Runtime Meaning is `UNVERIFIED` for all three rows by Stage design; no B4 evidence closes that column.

## 16. Hash Strategy Decision

`USEFUL_LATER`, `NOT_REQUIRED_FOR_MVP`.

A versioned known-artifact hash registry would materially improve fork build-identity and staleness diagnostics — it is the only mechanism identified in this Stage that could close the `STALE_LINEAGE_CANDIDATE` gap left open in Section 15. But it is explicitly **not** built in B4, per the Stage instruction, and this Stage additionally records a caution for whoever builds it later: it must be seeded from **actually-observed shipped asset bytes** (e.g. a hash computed from a downloaded release zip at a recorded point in time), not from the fork's tag/commit metadata — Section 7 demonstrated that metadata is self-contradictory and cannot be trusted as a hash-registry provenance source on its own. No third-party binary was downloaded to populate any hash in this Stage.

## 17. Diagnostic Matrix

### Required Compatibility Matrix

| Observed State | Required Evidence | Supporting Evidence | Safe Diagnostic | Forbidden Claim | Ceiling |
| --- | --- | --- | --- | --- | --- |
| No UE4SS observed | absence of `ue4ss`/legacy layout at both official and manual paths | — | `NOT_OBSERVED` | "UE4SS not needed" | E0 |
| Canonical candidate | `ue4ss`/legacy layout present, `MemberVariableLayout.ini` absent | `UE4SS-settings.ini` present | `CANONICAL_UE4SS_CANDIDATE` | "confirmed canonical build" | E1 |
| Palworld fork candidate | `ue4ss`/legacy layout + `MemberVariableLayout.ini` present | — | `PALWORLD_FORK_CANDIDATE` | "confirmed fork build/version" | E1 |
| Unknown lineage | layout present, ambiguous/partial marker set | — | `UNKNOWN_UE4SS_LINEAGE` | any lineage assertion | E0/E1 |
| Stale candidate | none available at MVP ceiling (Section 15) | — | not emitted; falls to `RUNTIME_COMPATIBILITY_UNVERIFIED` | `STALE_LINEAGE_CANDIDATE` (until hash registry exists) | N/A |
| Multiple loaders | official-Workshop path + manual `Binaries\Win64` path both structurally observed | maintainer-documented crash warning | `DUPLICATE_LOADER_CANDIDATE` | "one will win"/"safe to remove one" | E2 |
| PalSchema without loader | `Mods/PalSchema` present, no `ue4ss`/legacy layout observed at all | — | `PREREQUISITE_MISSING_CANDIDATE` | "install UE4SS to fix" | E1 |
| PalSchema with matching lineage candidate | `Mods/PalSchema` present, `PALWORLD_FORK_CANDIDATE` lineage + `MemberVariableLayout.ini` present | — | `PREREQUISITE_MATCH_CANDIDATE` | "PalSchema will load" | E2 |
| PalSchema with mismatching evidence | `Mods/PalSchema` present, `CANONICAL_UE4SS_CANDIDATE` lineage (no `MemberVariableLayout.ini`) | fork docs' explicit crash warning | `PREREQUISITE_MISSING_CANDIDATE` | "confirmed incompatible"/"broken" | E1/E2 |
| Malformed/incomplete PalSchema | `Mods/PalSchema` present but missing expected `mods/` subdirectory or no recognized category folder | — | `MALFORMED` (existing Domain vocabulary) | "corrupted install" (implies cause) | E1 |
| Contradictory version evidence | two disagreeing structural signals (e.g. both a canonical-shaped and fork-shaped marker set observed at the same working directory) | — | `CONTRADICTORY_EVIDENCE` (existing `DiagnosticCode`) | pick one and report it as fact | E1/E2 |

## 18. Evidence Sufficiency Matrix

Legend: `R` required, `S` supporting, `I` insufficient alone, `U` unknown/not established.

| Evidence | Canonical lineage | Fork lineage | Duplicate loader | PalSchema prerequisite | Stale/version identity |
| --- | --- | --- | --- | --- | --- |
| `ue4ss`/legacy layout presence at one path | R | R | S | S | I |
| `MemberVariableLayout.ini` presence | disqualifying if present | R | N/A | R for match | I (no version content) |
| Official Workshop path (`Mods\NativeMods\UE4SS`) presence | S | S | R (one of two) | S | U |
| Manual `Binaries\Win64\ue4ss` path presence | S | S | R (other of two) | S | U |
| `Mods/PalSchema` + `mods/<category>` structure | N/A | N/A | N/A | R | N/A |
| Release/asset filename version string | S when present (canonical `experimental-latest` only) | I (fork ships none) | N/A | N/A | U — fork case unresolvable |
| Tag/commit SHA metadata | S (canonical, partially) | I — self-contradictory (Section 7) | N/A | N/A | U |
| Hash registry (future, not built) | N/A | N/A | N/A | N/A | R for any confident claim |
| Runtime execution/log | N/A | N/A | N/A | N/A | N/A — prohibited |

## 19. Domain Mapping

No new axis is added to `src/shared/**`. B4 terms map as follows:

| B4 term | Existing PalGuard concept |
| --- | --- |
| `PRESENCE_OBSERVED` / `CANDIDATE` | claim role on existing `ModTechnology`/evidence, not a new state (same pattern B1 established) |
| `CANONICAL_UE4SS_CANDIDATE` / `PALWORLD_FORK_CANDIDATE` / `UNKNOWN_UE4SS_LINEAGE` | **no existing axis represents loader lineage** — see gap below |
| `PREREQUISITE_MISSING_CANDIDATE` | no existing `DiagnosticCode` is wired to loader-level file prerequisites today. `Info.json`'s `Dependencies` array is handled by a separate axis, `DependencyObservationState` (`src/shared/dependencies.ts`, e.g. `missing-candidate`), not by `DiagnosticCode`'s `DEPENDENCY_UNRESOLVED`/`DEPENDENCY_AMBIGUOUS` values — `DEPENDENCY_UNRESOLVED` exists only as an enum member and `DIAGNOSTIC_DEFINITIONS` entry with no current trigger site in `requiredDiagnosticCodesForSnapshot`/`Dto`. A future scanner Stage would need either to wire a `DiagnosticCode` trigger or extend `DependencyObservationState`'s existing `missing-candidate` shape to cover loader-file prerequisites like `MemberVariableLayout.ini` |
| `DUPLICATE_LOADER_CANDIDATE` | **no existing `DiagnosticCode` value fits precisely** — nearest is `CONTRADICTORY_EVIDENCE`, which is semantically close (two things disagree) but not the same claim (two loader installs coexisting is not evidentiary disagreement, it is a documented crash-risk topology) |
| `MALFORMED` (PalSchema structure) | existing `ValidationState = 'malformed'` |
| `CONTRADICTORY_EVIDENCE` | existing `DiagnosticCode` value, usable as-is |
| ownership/repair authority | existing `AuthoritySummary`, `PalGuardOperationAuthority = 'none'` — unaffected |

Potential gaps recorded for a future implementation Stage only (no code change made here):

- `POTENTIAL_DOMAIN_GAP`: no existing axis represents "loader lineage" (canonical / Palworld-fork / unknown). `ModTechnology`'s single `ue4ss-core` value cannot carry this distinction without conflating it with the pre-existing native/C++ gap B1 already flagged.
- `POTENTIAL_DOMAIN_GAP`: no `DiagnosticCode` value cleanly represents `DUPLICATE_LOADER_CANDIDATE`. Reusing `CONTRADICTORY_EVIDENCE` would work but mislabels the semantics for a user-facing message key.
- `POTENTIAL_DOMAIN_GAP`: no existing mechanism — neither `DiagnosticCode`'s `DEPENDENCY_UNRESOLVED` (which has no current trigger site at all) nor `DependencyObservationState`'s `missing-candidate` (which is scoped to `Info.json` `Dependencies`) — covers loader-file-level prerequisites like `MemberVariableLayout.ini`. A future scanner Stage would need either a new `DiagnosticCode` trigger or a broadened `DependencyObservationState` condition.

These remain documentation-only findings. No `src/shared/**` file was modified by this Stage.

## 20. Runtime-Unverified Boundary

The following remain unknowable from B4 static evidence, unconditionally:

- successful injection/loading of either UE4SS lineage;
- whether the observed fork build matches Palworld's current game patch requirement;
- pattern-scan/AOB success (canonical UE4SS's own `patternsleuth-games.md` disclaimer: full AOB match does not imply full support);
- Unreal Engine version runtime compatibility;
- DLL ABI compatibility;
- actual mod startup, Lua execution, PalSchema schema application;
- game stability, crash risk beyond the specific documented duplicate-loader case (Section 14), or save safety.

## 21. Ownership / Authority Boundary

No UE4SS/PalSchema evidence gathered or modeled in this Stage grants PalGuard ownership, external-manager ownership, safe-delete, safe-disable, safe-repair, safe-move/rename, conflict-winner, or mutation authority. `AuthoritySummary.palguardOperation` remains `'none'` (Section 3). This applies equally to the duplicate-loader finding in Section 14: PalGuard may report the candidate, never select or remove one side of it.

## 22. Security Boundary

All UE4SS/PalSchema DLLs and native modules remain hostile input. This Stage did not download, load, execute, inject, or reflectively inspect any binary from either upstream. A future scanner must never `LoadLibrary`, invoke exports, execute loaders, inject code, run MODs, permit DLL search-path execution, or use file metadata (including the version markers found unreliable in Sections 6–7) as execution authority.

## 23. BFV Decisions

| Candidate distinction | Deletion Test | Disposition |
| --- | --- | --- |
| coarse loader presence (any candidate) | removing it prevents the most basic user-facing "is a loader here" answer | `MVP_REQUIRED` |
| canonical-vs-fork-shaped lineage via `MemberVariableLayout.ini` | removing it collapses the single highest-value B4 finding | `MVP_REQUIRED` |
| duplicate-loader candidate (Workshop path + manual path) | removing it discards the only maintainer-documented crash-risk diagnostic found in this Stage | `MVP_REQUIRED` |
| PalSchema structural candidate | removing it prevents PalSchema detection entirely | `MVP_REQUIRED` |
| PalSchema missing-prerequisite candidate | removing it discards the second maintainer-documented crash trigger found | `MVP_REQUIRED` |
| exact fork build/version identification | not achievable with current evidence regardless of effort (Section 7) | `REJECT` for MVP; not a scope-creep risk, a genuine evidence ceiling |
| stale-lineage-vs-current detection | blocked on the same unresolved upstream metadata problem | `POST_MVP`, contingent on a future hash-registry Stage |
| known-artifact hash registry | MVP claims above do not require it | `POST_MVP` / `USEFUL_LATER` (Section 16) |
| LoaderManager / CompatibilityRegistry / PackageManager / AutoRepair / generic plugin framework / version resolver framework | none of the above MVP-required distinctions need them | `REJECT` — explicitly prohibited by the Stage instruction, and BFV independently confirms no MVP claim depends on them |

Fixed point: the five `MVP_REQUIRED` rows are provable from the static evidence already gathered in Sections 6–8 without any further research, framework, or execution. Removing any of them loses a distinct, evidence-backed, upstream-documented user value; removing the `REJECT`/`POST_MVP` rows loses nothing the MVP contract depends on.

## 24. Unknown / Unverified

- exact commit SHA the canonical `v3.0.1` tag points to;
- reconciliation of the canonical-UE4SS HEAD SHA discrepancy between this Stage (`d7e7826d...`) and Stage 2-OSS-B1 (`4063b982...`) recorded on the same calendar date;
- existence of any binary version-resource field or embedded build string inside canonical or fork `UE4SS.dll` (not inspected — out of scope);
- verbatim `UE4SS.log` format and whether it prints a version string on startup;
- whether PalSchema's in-repository README (not just its docs site) explicitly names the fork/tag as a hard dependency;
- current `dlls/`/`schemas/` folder names under `Mods/PalSchema/` (not reconfirmed this pass; B1's record stands unverified-but-unrefuted);
- whether Pocketpair's `PalSchema-dependent` Workshop taxonomy category (B1 Section 6) still applies unchanged;
- the `Okaetsu/RE-UE4SS` `experimental-palworld` tag's move history prior to its current ref state (GitHub API exposes only current state);
- a `Mods\NativeMods\UE4SS`-style official manual-fork install path (only the community `Binaries\Win64\` path was evidenced);
- full binary/transitive composition of any release zip for any of the three upstreams (carried forward from Stage 2-OSS-A, unchanged).

None of these unknowns block the `GO_STATIC_LOADER_DIAGNOSTICS_CONTRACT` gate — the MVP-required diagnostics in Section 23 do not depend on them.

## 25. MVP Recommendation

### Required MVP Matrix

| Diagnostic | User Value | Evidence Cost | MVP Need | Decision |
| --- | --- | --- | --- | --- |
| Loader coarse presence (any candidate, either path) | high | low | required | `MVP_REQUIRED` |
| Canonical-vs-fork-shaped lineage candidate | high | low–medium | required | `MVP_REQUIRED` |
| Legacy-flat vs. `ue4ss/`-subfolder layout recognition | high (avoids false negatives) | low | required | `MVP_REQUIRED` |
| Duplicate loader candidate (Workshop + manual path) | high (documented crash risk) | medium (two-path check) | required | `MVP_REQUIRED` |
| PalSchema structural candidate | high | low | required | `MVP_REQUIRED` |
| PalSchema missing-UE4SS-prerequisite candidate | high (documented crash trigger) | low | required | `MVP_REQUIRED` |
| Exact fork build/version identification | low achievable value given unreliable upstream metadata | high (needs registry or DLL parsing) | not achievable now | `REJECT` |
| Stale-lineage-vs-current detection | blocked value (no reliable anchor) | high (needs online reference) | deferred | `POST_MVP` |
| Numeric version-mismatch between PalSchema's declared requirement and installed fork build | blocked value (same evidence gap) | high | deferred | `POST_MVP` |
| Known-artifact hash registry | enables the two rows above later | high, separate Stage | not needed now | `POST_MVP` / `USEFUL_LATER` |
| PalSchema docs-vs-release self-mismatch as a user-facing diagnostic | not locally observable, not applicable to on-disk scanning | n/a | not applicable | `REJECT` |

## 26. OSS Track Closure Recommendation

`OSS_MVP_RESEARCH_SUFFICIENT`.

The static loader diagnostics contract needed for the MVP is now fully specified from evidence already in hand (Sections 6–8, 23, 25). The remaining open questions (Section 24) are either genuinely unattainable from static evidence without a new authorized capability (a hash registry, live upstream queries, or binary parsing — all explicitly out of scope and all correctly deferred to `POST_MVP`), or are narrow freshness/reconfirmation gaps that do not change any MVP-required diagnostic's evidence ceiling. No further OSS upstream research is required before returning to the primary PalGuard roadmap.

B2: `DEFER_REPAK` (unchanged from Stage 2-OSS-B1).
B3: `POST_MVP` (unchanged from Stage 2-OSS-B1).

## 27. Containment Record

```text
Static Containment: ACTIVE
Real Palworld Read: NONE
Real Palworld Write: NONE
Steam Scan: NONE
Save Data Access: NONE
UE4SS Execution: NONE
PalSchema Execution: NONE
DLL Load: NONE
Native Helper Execution: NONE
Parser Execution: NONE
Dependency Change: NONE
Third-party binary downloaded: NONE
External repository checked out into PalGuard: NONE
```

Only public read-only research (GitHub REST API, upstream documentation pages) and this documentation change occurred. The active Native track (`PALGUARD_CURRENT_STATE.md`, Native prototype sources, Stage 2-CNE-T audits/patches) was not modified.

## 28. Validation

- `git diff --check` on this file: `PASS` (0 output).
- `git diff --no-index --check /dev/null <this file>`: `PASS` (no whitespace diagnostics; exit 1 reflects the expected always-a-diff comparison against `/dev/null`, not a whitespace error).
- Required numbered section count: 29 present (this document defines Sections 1–29 as required by the Stage instruction; Sections 24/25/26 of the master instruction — the standalone Compatibility Matrix, Lineage Matrix, and MVP Matrix — are embedded within document Sections 17, 15, and 25 respectively, each explicitly labeled).
- Canonical and fork UE4SS not conflated: confirmed — every claim in Sections 6–7 is scoped to its own repository and cross-referenced only where evidence explicitly correlates them (e.g. `MemberVariableLayout.ini`).
- Presence not promoted to compatibility: confirmed — Section 10 fixes the claim ceiling; no section asserts "compatible," "working," or "safe" from static evidence alone.
- Runtime behavior not inferred from static evidence: confirmed — Section 20 is unconditional.
- No repair recommendation becomes authority: confirmed — Section 21, and Section 13's explicit prohibited-claims list.
- B2 remains deferred, B3 remains Post-MVP: confirmed, no new evidence in this Stage disturbs either B1 disposition.
- Production source, dependency, binary, nested-repo, retained-Evidence changes: `NONE`.

Independent review record:

```text
Independent review: PASS
BLOCKER: 0
HIGH: 1

Repair:
- Section 19's DEPENDENCY_UNRESOLVED wiring claim was factually wrong: requiredDiagnosticCodesForSnapshot/Dto has no trigger site for DEPENDENCY_UNRESOLVED at all. Info.json Dependencies is actually handled by the separate DependencyObservationState axis (src/shared/dependencies.ts). Corrected in Section 19 (both the Domain Mapping table row and the POTENTIAL_DOMAIN_GAP bullet); the section's conclusion (no mechanism covers loader-file-level prerequisites) was already correct and is unchanged.

All other findings: none. No compatibility overclaim, presence==compatibility mistake, filename-only-trust mistake, DLL-version-spoofing-treated-as-reliable, ownership inference, unnecessary architecture, or scope creep was found. All 10 Stage-required review questions answered NO/confirmed-safe. Section 26 OSS_MVP_RESEARCH_SUFFICIENT claim independently judged justified.
```

## 29. Final Gate

`GO_STATIC_LOADER_DIAGNOSTICS_CONTRACT`

Basis:

- UE4SS canonical/fork distinction is bounded: coarse lineage is achievable (Section 15), exact build identity explicitly is not and is correctly deferred rather than guessed.
- PalSchema prerequisite contract is complete: the exact upstream-quoted requirement, its static proxy signal (`MemberVariableLayout.ini`), and safe/overclaim boundaries are fixed (Section 13).
- Static claim ceilings are defined for every diagnostic surfaced (Section 10, Section 17).
- Runtime-unverified boundary is explicit and unconditional (Section 20).
- Diagnostics matrix, lineage matrix, evidence sufficiency matrix, and MVP matrix are complete (Sections 15, 17, 18, 25).
- BFV removed no MVP-required row and added no unjustified framework (Section 23).
- Containment intact throughout (Section 27).
- `OSS_MVP_RESEARCH_SUFFICIENT` (Section 26).
- Independent review complete: `BLOCKER: 0`, `HIGH: 1` (Section 28) — the one HIGH finding was a documentation-accuracy correction with no effect on any safety, containment, or MVP disposition, and has been repaired in this document.
