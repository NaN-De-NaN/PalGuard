# PalGuard Safety Constraints

- Repository: `NaN-De-NaN/PalGuard`
- Knowledge role: Stable safety boundary
- Default state: Static Containment / read-only
- Updated: 2026-08-25 (Asia/Tokyo)

## 1. Safety Priority

PalGuard is a proprietary freeware tool, not a commercial-product certification exercise. Safety work must focus on preventing destructive outcomes while allowing non-destructive bugs to be fixed iteratively.

### Must prevent before MVP use

- save-data or user-data damage;
- unintended writes to the Palworld target;
- unintended delete, move, or rename;
- unknown-file cleanup;
- path escape or traversal into unrelated data;
- following an unapproved symlink, junction, mount point, or reparse point;
- partial write state from a future mutation flow;
- converting failed/unknown security evidence into authority.

### Acceptable as ordinary MVP bugs

The following may exist temporarily if they do not create destructive behavior:

- startup failure;
- unsupported machine or environment;
- missed MOD detection;
- incomplete diagnostics;
- UI bugs;
- parser failure;
- false-negative classification;
- performance or polish issues.

These should be fixed, but broad pre-emptive verification for every possible non-destructive failure is not an MVP requirement.

## 2. Non-negotiable Invariants

- Never modify Palworld save data.
- Never automatically delete, move, or rename an unknown file.
- Distinguish game files, user data, externally managed content, and PalGuard-managed content.
- Treat disable, uninstall, and residual cleanup as separate operations.
- Do not infer ownership or mutation authority from filenames, paths, metadata, or parser output.
- Do not report unsupported input as verified safe or conflict-free.
- Do not present an unverified conflict winner as authoritative.
- Fail closed when evidence required for a security decision is missing, inconsistent, stale, or unsupported.
- Do not leave partially applied state after any future write failure.

## 3. Static Containment

Until explicitly changed by a future approved Stage, real Palworld and Steam target environments are read-only.

Prohibited:

- MOD enable/disable;
- load-order changes;
- updates to UE4SS configuration, `PalModSettings.ini`, or `ActiveModList`;
- install, uninstall, deployment, residual cleanup, or repair;
- delete, move, rename, or overwrite within real Palworld/Steam/save/user-data targets;
- `InstallRule` execution;
- automatic repair of unknown/unsupported state.

Allowed read-only work may include:

- explicit root selection;
- path/root validation;
- detection and inventory;
- metadata parsing;
- classification and diagnostics;
- bounded hashing or parsing when directly useful;
- conflict candidates;
- report/export to a PalGuard-owned user-selected or app-owned location.

## 4. Tauri Security Boundary

The Tauri WebView is not filesystem authority.

### WebView / TypeScript

May:

- request bounded operations;
- supply user-selected locators as untrusted input;
- display inventory, evidence, diagnostics, and progress;
- perform non-authoritative presentation/classification over already-bounded DTOs.

Must not:

- obtain arbitrary filesystem APIs;
- obtain a generic shell-execution API;
- decide that a path is safe merely from string checks;
- construct or replay trusted root authority;
- perform final destructive/security decisions.

### Tauri Rust backend

Owns:

- command input validation;
- filesystem/process boundary;
- normalized root checks and allowed-root enforcement;
- helper invocation and response validation;
- final root/security decisions;
- any future backup/transaction/write boundary.

Prefer small operation-specific `#[tauri::command]` surfaces. Do not expose a generic "read any path", "execute command", or unrestricted shell/filesystem capability to the frontend.

Tauri capabilities/permissions should expose only commands needed by the current UI. Remote origins are not granted access unless explicitly required by a future Stage.

Official references:

- Tauri runtime authority: <https://v2.tauri.app/security/runtime-authority/>
- Tauri permissions: <https://v2.tauri.app/security/permissions/>

## 5. Untrusted Inputs

Treat as untrusted:

- user-selected paths;
- MOD files and directories;
- archives;
- PAK, IoStore, Lua, JSON, INI, logs, manifests;
- Steam/Workshop metadata;
- native helper output;
- Tauri command payloads;
- external URLs and update metadata.

Apply protections in proportion to the operation. Security-critical paths require normalization, root membership, traversal rejection, reparse handling, type checks, bounded sizes/counts, and explicit error handling.

Do not build a generalized validation framework merely to cover hypothetical post-MVP inputs.

## 6. Windows Native Boundary

Stage 2-NR-B5A/B5 established a trusted host tuple source and a synthetic read-only Windows root observation primitive for the maintainer's current host profile.

This evidence may be reused as the basis for the MVP, but it does not automatically authorize real Palworld access or broad Windows compatibility.

For MVP work:

- support the current maintainer PC first;
- reuse the existing native helper/primitives when that is the shortest safe route;
- do not add write/delete access rights;
- do not silently fall back from required native proof to weaker lexical path checks;
- do not reopen an endless evidence program for unsupported hosts that are outside the MVP support target.

## 7. Future Write Contract

A future real write operation must use a separate Stage and the minimum safe flow:

`Validate -> Plan -> Preview -> User Approval -> Backup -> Apply -> Verify -> Commit or Rollback`

This requirement applies to destructive or state-changing operations. It does not mean the read-only MVP must implement transaction infrastructure now.
