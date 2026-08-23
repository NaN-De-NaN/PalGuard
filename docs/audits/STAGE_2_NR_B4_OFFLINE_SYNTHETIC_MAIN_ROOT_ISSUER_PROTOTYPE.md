# Stage 2-NR-B4 — Offline Synthetic Main Root Issuer Prototype

## 1. Result

`PASS_OFFLINE_SYNTHETIC`; the issuer, lifecycle, focused validation, containment regression, and independent re-review satisfy Stage 2-NR-B4. Production integration remains not granted.

## 2. Mode

`IMPLEMENT / TEST / REVIEW / OFFLINE_ONLY`.

## 3. Stage

Stage 2-NR-B4, bounded to synthetic Main-internal root issuance.

## 4. Execution Topology

`HYBRID_MULTI_AGENT`; Parent owned Scope/Acceptance/BFV/integration/final validation, the bounded Implementer owned only the three listed files, and the Independent Reviewer remained read-only.

## 5. Reviewed HEAD / baseline

Branch `feature/stage2cne-k-p2-handle-enumeration-e2e`, starting HEAD `f47ed974005d88ed628b26091e82f2fc9254bfb7`; no unrelated edits were made.

## 6. Files

- `src/main/rootAuthorityIssuer.ts`
- `tests/b4-root-authority.test.ts`
- this audit

## 7. Requested Outcome

One untrusted `UserSuppliedPathCandidate` plus complete trusted synthetic evidence can produce one process-local opaque `ValidatedObservationRoot`, otherwise issuance rejects.

## 8. Acceptance

Acceptance A–V is covered by the implementation, tests, final validation, and independent re-review at `BLOCKER 0 / HIGH 0`.

## 9. Scope / Non-Scope

No Electron, Renderer, Preload, native helper, filesystem fixture, Steam access, or real Palworld access was added.

## 10. BFV

The deletion fixed point is one issuer module, one private membership map, one focused test file, and this evidence record; no manager, registry, framework, or dependency was added.

## 11. Existing contract reused

The module imports the existing `UserSuppliedPathCandidate` and retains `approvedRootId`, `volumeSerialNumber`, and `fileId128` vocabulary. `approvedRootId` is generated fresh inside issuance and is never accepted as evidence input.

## 12. Implemented issuer boundary

`issueValidatedObservationRoot` requires explicit target/source, lexical candidate policy, supported environment, complete root/chain evidence, absent contradictions, and matching bookend snapshots.

## 13. Synthetic observation evidence shape

Evidence is a typed record containing exact Windows 11/x64/local-fixed/NTFS/non-network/non-case-sensitive environment, lexical and synthetic final-name evidence, cross-checked candidate components, a distinct validation epoch, the ordered DOS-volume-root-to-parent ancestor chain, complete root/chain objects, four exact contradiction probes, E1 completeness, and five-path root/marker snapshots.

## 14. ValidatedObservationRoot runtime opacity

The authority is frozen and is recognized only through unexported module-private `WeakMap`/`WeakSet` membership; raw path is not retained, contexts must be Main-issued, and lifecycle is not exposed on the authority object. Private state retains only the synthetic canonical DOS locator, validation epoch, supported environment, root identity, and all five marker identities for later revalidation.

## 15. Lifecycle

Explicit transitions are `issued -> scan-claimed -> launch-reserved -> launch-consumed`; invalidation is terminal. Reuse and wrong-context calls fail closed.

## 16. E1 classification behavior

Success is fixed to `SUPPORTED_STEAM_CLIENT_ROOT` with evidence ceiling `E1`.

## 17. Provenance ceiling

`steamProvenance` and `ownership` are both fixed to `UNKNOWN`; no Steam ownership or authenticity claim is emitted.

## 18. Failure model

Expected rejections return discriminated `{ ok: false, error: { code, detail } }` results covering invalid input, environment, path, reparse, structure, contradiction, identity, drift, incompleteness, stale authority, reuse, and context mismatch.

## 19. Forged/replay rejection

JSON copies, look-alike objects, raw paths, and copied `approvedRootId` values are not members of the private map and cannot be redeemed.

## 20. Drift/reparse behavior

Zero/missing identities, changed root or marker snapshots, epoch mismatch, reparse evidence, and wrong structure reject before issuance.

## 21. Focused tests

The focused test file proves 7 deterministic cases covering path families, exact environment, malformed/partial evidence, all chain/ancestor/reparse classes, four contradiction probes, identity/volume/epoch/snapshot drift, forgery/replay, context binding, invalidation, and lifecycle reuse.

## 22. Containment regression

No production write, delete, move, rename, backup, rollback, process execution, or filesystem fixture capability exists in the changed files.

## 23. Type/lint validation

`node --test tests/b4-root-authority.test.ts`: PASS 7/7; `npm run test:contracts`: PASS 54/54; `npm run test:containment`: PASS 15/15; `npm run typecheck`: PASS for contracts/node/web; targeted ESLint: PASS 0 errors/0 warnings; Node syntax checks: PASS; per-file `git diff --no-index --check`: no whitespace errors. Node emitted only its typeless-package reparsing warning; no package metadata was changed to suppress it.

## 24. Independent Review

Initial independent review: `FIX_REQUIRED` — `BLOCKER 0 / HIGH 2 / MEDIUM 2`. The bounded repairs added exact candidate/evidence component counts, identity-to-root volume binding, strict runtime booleans, and exact absent-probe shape. Final independent re-review: `PASS` — `BLOCKER 0 / HIGH 0 / MEDIUM 0 / LOW 0`.

## 25. Safety

Static Containment remains active. The authority exposes no mutation or arbitrary child/process operation.

## 26. Unverified

Actual Windows no-follow observation, handle retention/revalidation, ordinal comparison primitive, Electron sender binding, and helper launch remain unverified/not granted. The private synthetic revalidation state does not prove those primitives.

## 27. Real Environment Writes

None. No Steam, Palworld, save-data, user-data, or fixed production path was accessed.

## 28. Git

No stage, commit, push, PR, merge, reset, restore, or checkout was performed.

## 29. Blocking

None for B4. Production integration and every real Windows/Electron/helper boundary remain outside this Stage.

## 30. exact Next Gate

`SEPARATELY_APPROVED_WINDOWS_ROOT_OBSERVATION_PRIMITIVE_IMPLEMENTATION` — implement and prove the real read-only Windows observation record that supplies B4 evidence. Immediate pre-launch revalidation, Electron binding, and helper launch remain later ungranted work and are not bundled into this Gate.
