# PalGuard Tauri MVP Architecture

- Repository: `NaN-De-NaN/PalGuard`
- Status: Current architecture direction
- Updated: 2026-08-25 (Asia/Tokyo)
- Desktop shell: Tauri 2
- Current official Tauri core reference checked: `tauri 2.11.5` (2026-07-01)

Official references:

- Releases: <https://tauri.app/release/tauri/all-versions/>
- Runtime authority: <https://v2.tauri.app/security/runtime-authority/>
- Permissions: <https://v2.tauri.app/security/permissions/>

The repository should pin concrete dependency versions when the Tauri implementation begins. This document describes architecture, not a permanent version pin.

## 1. Goal

Build the shortest safe path from the current repository to a useful read-only desktop app on the maintainer's current PC.

The architecture must support later replacement of individual detectors, parsers, or UI pieces without requiring a framework-first rewrite.

## 2. Core Rule

Security authority stays outside the WebView.

A path supplied by the UI is an untrusted locator. A detector result is evidence. Neither becomes write authority.

For the read-only MVP, prefer a single command that validates and scans within one backend operation instead of creating a complex persistent capability system.

## 3. Proposed Runtime Shape

```text
React / TypeScript WebView
        |
        | operation-specific invoke
        v
Tauri Rust backend
  - validate command payload
  - validate current host tuple
  - validate selected root
  - invoke/reuse Windows helper where useful
  - perform bounded read-only scan orchestration
  - return bounded DTO
        |
        +----> existing C++ Route-B helper / B5 primitives
        |
        +----> app-owned logs/report output only when requested

WebView
  - render inventory
  - group/filter
  - show evidence and diagnostics
  - no arbitrary filesystem authority
```

## 4. MVP Commands

Keep the command surface small. Initial candidates:

### `scan_steam_client`

Input:

```text
candidateRoot: string   # untrusted locator
```

Backend sequence:

```text
validate request
-> confirm supported current-host tuple
-> validate candidate root using the approved Windows safety invariants
-> observe required Steam-client root structure
-> scan only approved relative MOD locations
-> create bounded DTO
-> return success or explicit read-only error
```

Do not return a reusable filesystem capability to the WebView.

For speed, the initial MVP may revalidate on every scan instead of maintaining a complex opaque authority across commands. B3/B4/B5 invariants remain relevant even if their previous Electron-era lifecycle is not ported one-for-one.

### Optional later `export_report`

Input should be an already-bounded result plus an explicit user-selected destination. Report export writes outside the Palworld target only. It is not required to block the first usable scan UI.

## 5. Existing Code Reuse

### Reuse strongly

- evidence levels and diagnostics vocabulary;
- root identity vocabulary (`volumeSerialNumber`, `fileId128`);
- B5A trusted host tuple source;
- B5 no-follow/parent-relative/reparse/identity rules;
- B1 bounded helper protocol patterns;
- Stage 2-OSS-B1 detection knowledge;
- Stage 2-OSS-B4 static UE4SS/PalSchema diagnostic knowledge;
- pure TypeScript types/classification logic that does not depend on Electron authority.

### Do not preserve merely for compatibility

- Electron Main/Preload/Renderer topology;
- `ipcRenderer` contracts;
- Electron packaging/signing gates;
- Main-only WeakMap authority lifecycle if a simpler Tauri per-scan backend lifetime preserves the same safety invariant;
- Stage-T provisioning machinery unrelated to the read-only Tauri MVP.

## 6. Frontend Responsibilities

Frontend may:

- request scan;
- show chosen path as presentation data;
- show progress/result/error;
- group/filter/sort observations;
- run non-authoritative diagnostic formatting over bounded DTOs.

Frontend must not:

- directly call Node filesystem APIs;
- receive a generic Tauri filesystem or shell capability;
- decide path/reparse/identity safety;
- construct trusted root state;
- mutate Palworld files.

## 7. Rust Backend Responsibilities

- command request validation;
- support-target gating for the maintainer's current host;
- root validation and final safety decision;
- helper process invocation through a fixed backend-owned executable path;
- helper stdout/stderr size limits and strict parsing;
- scan resource limits;
- conversion to a versioned DTO;
- optional app-owned logging/report writes.

Do not expose `std::process::Command` or a generic shell plugin to the WebView.

## 8. Native Helper Strategy

The existing helper is valuable because it already contains reviewed Windows primitives.

MVP preference:

1. reuse the helper from the Rust backend;
2. add only a finite real-root observation operation when needed;
3. keep all operations read-only;
4. validate helper output again in Rust/backend;
5. avoid broad C++ refactoring or an all-purpose filesystem service.

If direct Rust Windows APIs later become clearly simpler, migration can occur detector-by-detector after the MVP works.

## 9. Detection Architecture

Use small detectors instead of a generic scanner framework.

Example modules:

```text
root_observation
workshop_detector
manual_pak_detector
ue4ss_detector
palschema_detector
diagnostics
```

Each detector receives a bounded root/relative observation context and returns observations/diagnostics. A detector may fail without making the whole application destructive.

MVP does not require deep PAK or IoStore semantic parsing.

## 10. Data Contract

Return versioned serializable DTOs such as:

```text
ScanResult
  version
  target
  complete
  observations[]
  diagnostics[]
  limits
```

Observations should prefer relative paths or redacted display paths. Absolute paths are not authority tokens.

Unknown/malformed/unsupported states remain explicit.

## 11. Modularity Rule

A module boundary is justified when it lets one detector, backend operation, or UI surface change without rewriting the rest.

Do not add a Manager/Registry/Plugin Framework merely because future MOD formats may exist.

## 12. Validation Rule

For each vertical slice, validate only what was changed plus destructive-safety regressions.

Examples:

- command/parser change -> focused input/DTO tests;
- Windows root logic change -> path/reparse/identity tests;
- detector change -> detector fixtures;
- UI change -> typecheck/build/manual smoke.

Do not block the MVP on packaging, signing, ARM64, other Windows builds, or alternate filesystems.
