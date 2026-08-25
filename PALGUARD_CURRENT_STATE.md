# PalGuard Current State

- Repository: `NaN-De-NaN/PalGuard`
- State type: Dynamic repository source of truth
- Updated: 2026-08-25 (Asia/Tokyo)
- Live Git verification required: Yes

> This file intentionally summarizes the current actionable state. Historical Stage detail belongs in `docs/audits/` and Git history rather than accumulating indefinitely here.

## 1. Current Decision

```text
Current Track: READ_ONLY_MVP_ACCELERATION
Desktop Shell Decision: TAURI_2
MVP Support Strategy: CURRENT_MAINTAINER_PC_FIRST
Static Containment: ACTIVE
Real Palworld Writes: NOT AUTHORIZED
Save/User-data Writes: PROHIBITED
Next Candidate: MVP-1_TAURI_READ_ONLY_VERTICAL_SLICE
```

The project is leaving evidence-first native research as the primary activity and returning to product implementation. Further audit/evidence work must directly protect against destructive behavior or directly unblock the current MVP slice.

## 2. Latest Native Route Results

### Stage 2-NR-B4

```text
Result: PASS / CLOSED
Purpose: offline synthetic Main root issuer prototype
Evidence ceiling: E1
Steam provenance: UNKNOWN
Ownership: UNKNOWN
```

### Stage 2-NR-B5A

```text
Result: PASS / CLOSED
Purpose: trusted native Windows host tuple source
Native version source: RtlGetVersion
Native architecture source: IsWow64Process2(nativeMachine)
Observed host tuple: 10.0 / build 26200 / workstation / amd64
VERSION-COMPAT-01: UNBLOCKED_BY_TRUSTED_NATIVE_SOURCE
SUPPORT-MATRIX-01: SOURCE_PREREQUISITE_UNBLOCKED
```

### Stage 2-NR-B5 + FIX1

```text
Result: PASS_WINDOWS_SYNTHETIC / CLOSED
Architect final review: PASS
BLOCKER: 0
HIGH: 0
Remaining LOW: non-blocking validation coverage limitations
```

Confirmed capabilities include:

- bounded read-only native helper protocol;
- parent-relative/no-follow Windows child opening;
- root/marker identity and volume correlation;
- reparse rejection;
- independent initial/confirmation observation;
- final-name correlation as evidence, not authority;
- exact current-host tuple gate;
- native error classification preserved across the Main validation boundary;
- B4 compatibility with E1 ceiling and UNKNOWN provenance/ownership.

These results are sufficient to stop extending synthetic native evidence by default.

## 3. Git / Working Tree Snapshot

Last confirmed during B5/FIX1 review:

```text
Branch: feature/stage2cne-k-p2-handle-enumeration-e2e
HEAD: 250c79b977121577e79148bf44eac24983353bee
Branch state: ahead of origin by 2 commits
B5A/B5/FIX1 changes: uncommitted
.beeds/interactions.jsonl: modified / preserve until explicitly staged
Commit/Push: NOT AUTHORIZED
```

Always re-check live Git before acting; this snapshot is not a substitute for `git status`.

## 4. Product Direction Change

Effective 2026-08-25:

- PalGuard is treated as an OSS tool, not a commercial-product certification target.
- MVP completion speed is prioritized after destructive-safety invariants.
- Initial compatibility target is the maintainer's current PC only.
- Tauri 2 replaces Electron as the desktop target.
- Non-destructive bugs are normal post-MVP fixes and do not justify broad pre-emptive audits.
- Architecture should remain modular enough for local replacement/extension, but speculative frameworks are rejected.

## 5. MVP Boundary

MVP means:

1. Tauri app launches on the maintainer's current PC.
2. User explicitly selects a Palworld Steam-client root.
3. Backend validates and scans that root read-only.
4. PalGuard shows a useful MOD inventory and diagnostics.
5. Unknown/unsupported states remain explicit.
6. No target writes, deletes, moves, renames, or save/user-data changes occur.

Not required for MVP:

- installer polish;
- code signing;
- broad Windows support matrix;
- other-user compatibility;
- dedicated server;
- ARM64;
- alternate filesystems;
- deep PAK/IoStore parsing;
- automatic conflict winners;
- install/enable/disable/uninstall;
- backup/rollback transaction implementation.

## 6. Immediate Next Implementation Direction

### MVP-1 — Tauri Read-only Vertical Slice

Target outcome:

```text
Tauri UI
  -> explicit root locator
  -> Rust command validation
  -> existing native helper / Windows observation where useful
  -> bounded synthetic or local test scan
  -> versioned inventory DTO
  -> UI display
```

This is an implementation Stage, not a new audit program.

After the vertical slice works, the next intended step is an explicitly authorized read-only scan of the maintainer's real Palworld Steam-client root, followed by minimum useful MOD inventory detectors.

## 7. Permanent Safety

```text
Palworld save-data modification: NEVER
Unknown file auto delete/move/rename: NEVER
Real target writes: STATIC CONTAINMENT / NOT AUTHORIZED
Frontend arbitrary filesystem authority: PROHIBITED
Silent weak fallback for security proof: PROHIBITED
```

Historical CNE/NR evidence remains available in the audit documents and should be consulted only when a current change touches those boundaries.
