# PalGuard Current State

- Repository: `NaN-De-NaN/PalGuard`
- State type: Dynamic repository source of truth
- Updated: 2026-08-30 (Asia/Tokyo)
- Live Git verification required: Yes

> This file intentionally summarizes the current actionable state. Historical Stage detail belongs in `docs/audits/` and Git history rather than accumulating indefinitely here.

## 1. Current Decision

```text
Current Track: PM-11_FIRST_SUPPORTED_WRITE_PROVEN
Desktop Shell Decision: TAURI_2
MVP Support Strategy: CURRENT_MAINTAINER_PC_FIRST
Static Containment: ACTIVE_WITH_PM11_BOUNDED_WRITE
Real Palworld Writes: OPERATION-SPECIFIC_ONLY
Save/User-data Writes: PROHIBITED
Next Candidate: PM-12_MANUAL_PAK_ENABLE
```

The project has proven its first bounded real write operation. Further write expansion remains operation-specific, explicitly authorized, backed up, verified, and fail-closed; save/user-data writes remain prohibited.

## 2. PM-11 — First Supported Write Operation

```text
Result: PASS / CLOSED
Evidence: FIRST_SUPPORTED_MANUAL_PAK_WRITE_PROVEN
Supported Operation: MANUAL_PAK_DISABLE_RENAME
Proof Target: Pal\Content\Paks\TreeModV105_P.pak
Destination: Pal\Content\Paks\TreeModV105_P.pak.disabled
Transaction: COMMITTED
Backup: CREATED_AND_VERIFIED
Final Revalidation: PASS
Fresh Final Scan: SOURCE_ABSENT / DESTINATION_PRESENT
Final MOD State: DISABLED
Ownership: UNVERIFIED
Runtime Effect: UNVERIFIED
Save/User-data Writes: NONE
PM-11B Real Target Writes:
- 1 explicit proof-setup rename: .pak.disabled -> .pak
- 1 PalGuard supported rename: .pak -> .pak.disabled
Final Environment: RESTORED_TO_DISABLED_STATE
```

PM-12 is `UNBLOCKED / NOT STARTED`. Its next candidate is manual PAK enable (`.pak.disabled` -> `.pak`).

## 3. Latest Native Route Results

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

## 4. Git / Working Tree Snapshot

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

## 5. Product Direction Change

Effective 2026-08-25:

- PalGuard is treated as an OSS tool, not a commercial-product certification target.
- MVP completion speed is prioritized after destructive-safety invariants.
- Initial compatibility target is the maintainer's current PC only.
- Tauri 2 replaces Electron as the desktop target.
- Non-destructive bugs are normal post-MVP fixes and do not justify broad pre-emptive audits.
- Architecture should remain modular enough for local replacement/extension, but speculative frameworks are rejected.

## 6. MVP Boundary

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

## 7. MVP Close

```text
MVP-1: PASS / CLOSED
MVP-2: PASS / CLOSED
MVP-3: PASS / CLOSED
MVP-4: PASS / CLOSED

Maintainer Human Review: PASS
Real installation: 36 inventory items / 113 observations
PALGUARD_READ_ONLY_MVP_COMPLETE
```

The read-only MVP is complete on the maintainer's current PC. Packaging, broader compatibility, and other post-MVP work are not started automatically.

## 8. Permanent Safety

```text
Palworld save-data modification: NEVER
Unknown file auto delete/move/rename: NEVER
Real target writes: STATIC CONTAINMENT / OPERATION-SPECIFIC AUTHORIZATION REQUIRED
Frontend arbitrary filesystem authority: PROHIBITED
Silent weak fallback for security proof: PROHIBITED
```

Historical CNE/NR evidence remains available in the audit documents and should be consulted only when a current change touches those boundaries.
