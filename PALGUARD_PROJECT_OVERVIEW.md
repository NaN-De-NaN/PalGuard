# PalGuard Project Overview

- Repository: `NaN-De-NaN/PalGuard`
- Project type: Windows-first proprietary freeware desktop tool
- Desktop shell: Tauri 2
- Primary language: Japanese
- Secondary language: English
- Updated: 2026-08-25 (Asia/Tokyo)
- Knowledge role: Stable project purpose and scope

## 1. Mission

PalGuard is a Windows-first proprietary freeware tool for safely detecting, diagnosing, and eventually managing Palworld MOD environments. Its official binaries are free to use under LICENSE; PalGuard source is not open source.

The immediate goal is not commercial-product completeness. The immediate goal is a useful read-only MVP that works on the maintainer's current Windows PC without damaging Palworld, Steam, save data, user data, or unrelated files.

Development priority is:

1. Prevent destructive behavior and save/user-data damage.
2. Get a useful MVP working on the current maintainer PC as quickly as practical.
3. Keep module boundaries clear enough that individual parts can be fixed or extended later.
4. Improve compatibility, polish, coverage, and distribution quality after the MVP works.

A non-destructive defect such as a startup failure, missed detector, unsupported environment, UI bug, or inaccurate optional diagnostic is a normal bug to fix. It is not, by itself, a reason to delay the MVP with broad pre-emptive audit work.

## 2. MVP Destination

The first useful PalGuard MVP is complete when, on the maintainer's current PC:

1. a Tauri desktop application launches;
2. the user explicitly chooses a Palworld Steam-client root;
3. PalGuard validates and scans that root read-only;
4. PalGuard shows a useful MOD-related inventory and diagnostics;
5. unsupported or unknown observations remain visible as such; and
6. the target Palworld environment is not modified.

Installer polish, code signing, broad Windows support, dedicated-server support, deep PAK/IoStore parsing, automatic conflict winners, and all write operations are not MVP blockers.

## 3. Current Host-first Support Policy

For the first MVP, support is intentionally narrow:

- the maintainer's current Windows 11 workstation;
- amd64;
- the currently observed Windows build family used by Stage 2-NR-B5A/B5;
- local fixed NTFS volumes used by the current development machine;
- Steam-client target first.

Other users, other Windows builds, ARM64, Windows Server, network shares, ReFS, FAT/exFAT, removable media, unusual mount layouts, and other filesystems are post-MVP compatibility work unless the maintainer explicitly promotes one into current scope.

## 4. Long-term Capabilities

Potential later capabilities include:

- Steam Workshop and manual MOD inventory;
- UE4SS, Lua, LogicMods, PalSchema, PAK, and IoStore diagnostics;
- Windows dedicated-server support;
- profiles and desired-state comparison;
- safe install, enable/disable, configuration, and uninstall flows;
- backup, rollback, interruption recovery, and ownership tracking;
- richer conflict and dependency diagnostics.

Long-term features do not authorize current implementation or mutation.

## 5. Product Principles

- A path, filename, folder name, `PackageName`, metadata field, parser result, or UI value is evidence, not mutation authority.
- Read-only observation and future write execution remain separate systems.
- Unknown and unsupported states stay explicit.
- Security-critical filesystem decisions remain outside the WebView.
- The frontend may present and classify bounded read-only DTOs, but it does not gain arbitrary filesystem authority.
- Prefer a small working vertical slice over a generalized framework.
- Preserve reusable domain and detection logic where it saves time; do not preserve Electron architecture for its own sake.

## 6. Desktop Architecture Direction

PalGuard uses Tauri 2 as the desktop shell.

Target responsibilities:

- **Tauri WebView / React + TypeScript**: UI, user input, grouping, filtering, presentation, non-authoritative read-only classification where appropriate.
- **Tauri Rust backend**: command validation, filesystem/process boundary, target validation, root authority, helper orchestration, final safety decisions.
- **Native Windows helper**: bounded Windows-specific observation where existing B1/B5 primitives are the shortest safe path.
- **Domain / detection modules**: reusable detection, classification, diagnostics, evidence vocabulary, and DTOs; keep them independent of Tauri UI details where practical.

The existing B3/B4/B5 work establishes safety invariants and evidence vocabulary. It does not require a one-for-one port of the previous Electron/Main/Preload shape.

## 7. Permanent Safety Boundary

PalGuard never modifies Palworld save data.

Until a future write Stage is explicitly authorized, real Palworld environments remain read-only. Any future write operation must be separately designed around validation, preview, explicit approval, backup, apply, verification, and rollback.
