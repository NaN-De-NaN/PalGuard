# PalGuard Emergency Containment Sol Review

## 1. Review Metadata

- Review: PalGuard Stage 0.5 independent containment decision review
- Reviewer model: `gpt-5.6-sol`
- Reasoning effort: `high`
- Review date: 2026-07-23 (Asia/Tokyo)
- Repository: `NaN-De-NaN/PalGuard`
- Branch: `main`
- Base commit: `13188a03505b7237817eccc087f58567a931eb4c`
- Original decision reviewed: `WITHDRAW_CURRENT_RELEASE`
- Scope: decision validation only; no full re-audit, implementation, Release operation, real Palworld installation, or real MOD inspection
- Files reviewed:
  - `docs/audits/CURRENT_STATE_AUDIT.md`
  - `docs/audits/EMERGENCY_CONTAINMENT_DECISION.md`
  - `src/main/ipc.ts`
  - `src/main/pakReader.ts`
  - `src/preload/index.ts`
  - `src/renderer/src/pages/ModList.tsx`

The review independently evaluated the release decision, emergency-fix ordering, feature classification, and whether a smaller equally safe containment option exists.

## 2. Decision

```text
Decision:
MODIFY

Current Release:
WITHDRAW

Emergency Read-Only Fix:
REQUIRED

Implementation Order:
Withdraw v1.2.1 and publish Japanese/English warnings, then ship either a filesystem-noncontact static containment build or a diagnostic read-only build satisfying the full read-path criteria, and only then resume Palworld 1.0 work.

Original Decision Changes:
- Add the smaller filesystem-noncontact static containment build as an emergency option.
- Make Log ALLOW explicitly conditional on resolving reads from a validated Main-owned installation root; current v1.2.1 Log is not unconditionally ALLOW.
- Qualify the original “minimum emergency fix” as the minimum only when diagnostic features are retained.
```

The core safety direction is confirmed. The modification concerns the minimum implementation boundary, not the need to withdraw `v1.2.1` or block hazardous operations.

## 3. Evidence Confirmed

### Renderer paths reach Main filesystem mutation

- `src/preload/index.ts:8-14` forwards Renderer-provided paths and path arrays through application IPC.
- `src/main/ipc.ts:204-231` accepts a `modPath` and renames suffix-matching `.pak` / `.pak.disabled` files.
- `src/main/ipc.ts:234-277` derives a parent `mods.txt` path from `modPath` and writes it directly.
- No ownership, canonical containment, approved-root, reparse-point, or running-process validation appears on these mutation paths.

This establishes a code-level mutation path without requiring an exploit or reported accident.

### PAK discovery has no ownership separation

- `src/main/ipc.ts:31-65` recursively scans `Pal/Content/Paks`.
- `src/main/ipc.ts:49-58` classifies every discovered `.pak` or `.pak.disabled` file as a PAK MOD record.
- `src/renderer/src/pages/ModList.tsx:72-78` sends every scanned PAK path to `reset-load-order`.
- No code in the reviewed files distinguishes game-owned PAKs from managed, imported, user-owned, or unknown PAKs.

The normal UI can therefore include game-owned or unknown PAKs in an operation intended for MODs.

### Load-order operations can return success after partial failure

- `src/main/ipc.ts:151-164` catches individual reset rename failures and still returns `true`.
- `src/main/ipc.ts:321-361` performs a two-pass temporary/final rename, catches failures without rollback, and returns `true`.

The success result does not prove complete application or recovery.

### Unsupported parsing is indistinguishable from no conflict

- `src/main/pakReader.ts:58-60` returns `null` when the expected magic is not found.
- `src/main/pakReader.ts:92-95` converts missing parser information into an empty asset list.
- `src/main/pakReader.ts:70-76,96-101` uses unchecked numeric conversion and allocates the declared index size without a safety bound.
- `src/main/ipc.ts:184-201` logs parser failures and returns only accumulated conflicts.

Unsupported, malformed, unreadable, and genuinely conflict-free results are not represented as separate states.

### Conflict and Winner output is not trustworthy

- `src/main/ipc.ts:168-182` stores conflict MODs as `{ name, path }` objects.
- `src/renderer/src/pages/ModList.tsx:53-61,106-110` compares that array using string names.
- `src/renderer/src/pages/ModList.tsx:163-167` renders conflict and Winner status from those comparisons.

The data-shape mismatch and uncertain parser evidence support blocking both current Conflict and Winner displays.

### Generic IPC is exposed

- `src/preload/index.ts:2,20` imports `electronAPI` and publishes it as `window.electron`.
- `docs/audits/CURRENT_STATE_AUDIT.md` records the locally installed toolkit implementation exposing generic `ipcRenderer.send`, `sendSync`, `invoke`, event-listener methods, `webFrame`, `webUtils`, and selected `process` properties.

The narrow `window.api` is therefore not the only Renderer bridge.

## 4. Evidence Not Proven

- The current state of every external download or Release channel was not inspected.
- The number of affected users and frequency of hazardous operations are unknown.
- No actual game-owned PAK was observed entering the scan in a real installation.
- No real corruption incident, exploit, malicious Renderer, or partial-rename fault injection was executed.
- Compatibility of the heuristic parser with any current Palworld container version was not established.
- No evidence proves that external wrappers or deployment policy reduce the repository-visible IPC authority.
- The exact engineering duration of either emergency-build option was not measured.

These unknowns do not negate the withdrawal decision. The ordinary code path permits unowned file mutation, and absence of a reported accident is not a safety control.

## 5. Release Recommendation

**Current Release: `WITHDRAW`**

`WITHDRAW_CURRENT_RELEASE` is proportionate to the evidence:

- P0 behavior is reachable through normal product controls.
- Warning-only continuation cannot establish ownership or prevent mutation.
- Existing binaries cannot be made read-only through Release text alone.
- Continued normal distribution would expose new users to a known hazardous boundary.

Withdrawal means stopping normal recommendation and download direction, publishing prominent Japanese/English warnings, and preserving provenance rather than silently replacing the binary. This review recommends those actions but does not perform them.

## 6. Feature Classification Review

| Feature | Original classification | Review | Reason |
| --- | --- | --- | --- |
| Scan | WARN | **CONFIRM** | Read-only but ownership-unknown and synchronous/unbounded |
| PAK toggle | BLOCK | **CONFIRM** | Raw-path rename and missing ownership/containment |
| Load-order change | BLOCK | **CONFIRM** | Multi-file rename without rollback or truthful success |
| Load-order reset | BLOCK | **CONFIRM** | Every scanned PAK can be submitted |
| UE4SS toggle | BLOCK | **CONFIRM** | Direct `mods.txt` write derived from raw path |
| Conflict display | BLOCK | **CONFIRM** | Unsupported/error states collapse and IPC shape is inconsistent |
| Winner display | BLOCK | **CONFIRM** | Conflict association is structurally wrong and load order is not authoritative |
| Log display | ALLOW with condition | **MODIFY / CLARIFY** | Current Renderer-origin raw path is not unconditionally safe; ALLOW only after Main-owned-root validation |
| Update display | WARN | **CONFIRM** | Informational, but response and external-link boundaries remain unvalidated |

For current `v1.2.1`, Log should be treated as WARN or BLOCK under a strict containment policy. It becomes ALLOW only in a verified diagnostic read-only build that derives the log location from a validated Main-owned installation identity.

## 7. Minimum Safe Emergency Fix

### Smaller equivalent-safety option: static containment build

A smaller alternative exists that provides equal or greater game-file safety:

1. Remove `window.electron`.
2. Expose no path-bearing preload API.
3. Remove or permanently reject scan, log, conflict, update, toggle, reset, and load-order IPC.
4. Show only version identification, the safety warning, recovery guidance, and a linkless notice.
5. Remove all mutation, Conflict, and Winner controls.
6. Add synthetic tests proving mutation channels and path-bearing IPC are absent and no Palworld-targeted filesystem operation occurs.

This option sacrifices diagnostics but avoids implementing Main-owned installation identity and safe read IPC in the first emergency build.

### Diagnostic-preserving read-only option

If scan, logs, or update information must be retained, the original decision’s broader requirements remain necessary:

- named preload methods only;
- validated Main-owned installation identity;
- approved-root derivation in Main;
- runtime payload and sender/frame validation;
- bounded reads and explicit failure states;
- no mutation handlers;
- Conflict and Winner disabled unless capability and contract tests pass;
- validated or disabled external links;
- synthetic no-write and containment tests.

Therefore, an emergency read-only fix is required, but the original document does not describe the absolute smallest safe implementation.

## 8. Required Changes to the Original Decision

- Keep `WITHDRAW_CURRENT_RELEASE`.
- Keep the requirement that containment precede Palworld 1.0 work.
- Keep BLOCK for PAK toggle, load-order change, load-order reset, UE4SS toggle, Conflict, and Winner.
- Add a static, filesystem-noncontact containment build to the option comparison and implementation sequence.
- State that the Section 8 mandatory scope is the minimum for a diagnostic-preserving read-only build, not the minimum for all safe emergency builds.
- Clarify that current `v1.2.1` Log is not unconditionally ALLOW; ALLOW begins only after Main-owned-root validation and no-write tests.
- Do not weaken the user-notice, versioning, or Release provenance requirements.

No change is required to the core withdrawal decision or emergency priority.

## 9. Final Conclusion

**Decision: `MODIFY`**

**Current Release: `WITHDRAW`**

**Emergency Read-Only Fix: `REQUIRED`**

The original decision is correct on release withdrawal, urgency, and hazardous-feature blocking. It requires modification because a smaller filesystem-noncontact static containment build can achieve equivalent or greater game-file safety, and because Log ALLOW must be explicitly tied to a corrected Main-owned read boundary.

Implementation order: **withdraw `v1.2.1` and issue bilingual warnings, ship the smallest verified containment build appropriate to retained features, then resume Palworld 1.0 work.**
