# Stage 2-CNE-T Authorization Artifact Contract FIX2 — Checkpoint

Date: 2026-08-11 (Asia/Tokyo)
Status: COMPLETE_OFFLINE — checkpoint closed after FIX2 verification

## Scope

The attached request authorizes only the three FIX2 blockers:

1. durable Stage-T one-shot consumption and restart/replay protection;
2. fresh authorization-to-approval instance binding;
3. strict nested root identity validation without string coercion.

Authorization issuance, approval issuance, real fixed-root access, marker
issuance against `C:\PalGuard-Lab`, sentinel/probe execution, cleanup, commit,
push, PR, and merge remain out of scope.

## Work completed so far

Modified implementation:

- `prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1`
  - added fixed Stage-T consumption marker leaf:
    `.p2-cne-t-<fixed-run-id>-stage-2-cne-t-diagnostic.consumed.json`;
  - added exact 14-field marker payload plus self-hash field (15 total),
    strict readback, `CreateNew`, flush/close, and fail-closed uncertain state;
  - integrated marker absence/readback into Stage-T production preflight;
  - excludes the Stage-T marker/sentinel from the historical provisioning
    receipt inventory comparison after consumption;
  - added `authorizationId` and `authorizationArtifactSha256` to the Stage-T
    diagnostic approval builder, canonical hash, exact validator, and mock;
  - strengthened Stage-T nested identity validation to exact property order,
    exact string primitive types, format, and non-zero values;
  - added mock-only focused checks for durable consumption, restart replay,
    sentinel/probe failure after consumption, uncertain marker publish,
    corrupt marker, and cross-instance approval/hash mismatch.
- `prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1`
  - made the shared exact-integral CLR type predicate explicit and reliable for
    JSON-converted integer values.

No real PalGuard fixed root was accessed or modified by the validation.

## Verified before stopping

- PowerShell 7 / Windows PowerShell 5.1 parser: PASS (6/6 each).
- `DiagnosticSelfTest`: PASS under both shells (67 main / 53 authorization).
- `ProvisioningSelfTest`: PASS under both shells (142/142).
- offline provisioner wrapper `SelfTest`: PASS under both shells (142/142).
- focused FIX1/FIX2/Route-B containment: PASS (13/13).
- full containment direct-import regression: PASS (47/47).
- targeted ESLint: PASS (0 errors / 0 warnings).
- repository TypeScript typecheck: PASS.
- `git diff --check`: PASS.
- final source manifest SHA-256: `0a8228abce4f3b1e056ad62a4c2744e6f43f3049b83364a153ced21f54acd62f`.

## Completed continuation work

1. Updated `tests/containment/stage2cne-t-authorization-artifact-contract-fix1.test.mjs`
   from the old 28-field Stage-T approval expectation to 30 fields and add
   the new binding assertions.
2. Added and passed a focused FIX2 Node containment test covering:
   - marker path/schema/order/self-hash and preflight ordering;
   - restart/replay and marker failure semantics;
   - Authorization A + Approval A pass and cross-instance failures;
   - strict identity missing/extra/reordered/wrong-type/null/array/object and
     wrong-volume/wrong-file cases for both authorization and result identities;
   - 30-field Stage-T approval versus unchanged 38-field reprovisioning approval
     and unchanged 30-field reprovisioning receipt.
3. Ran the focused Node tests and targeted ESLint; distinguished the known
   baseline findings in `stage2cne-t-fix4-contract.test.mjs` from new findings.
4. Ran PowerShell 7 and Windows PowerShell 5.1 parse checks, then the required
   `ProvisioningSelfTest` 142/142, wrapper 142/142, route/import/static
   containment regressions, repository typecheck, and final `git diff --check`.
5. Updated directly affected source-of-truth documents:
   - `docs/contracts/STAGE_2_CNE_T_AUTHORIZATION_ARTIFACT_CONTRACT.md`;
   - `PALGUARD_CURRENT_STATE.md`;
   - add the final FIX2 audit record.
6. Recomputed the six-file canonical source manifest after all code/test changes
   using the existing manifest helper. Do not reuse the previous hash.
7. Inspected the final diff and recorded `COMPLETE_OFFLINE`. No commit or push
   was performed.

The final audit is `docs/audits/STAGE_2_CNE_T_AUTHORIZATION_ARTIFACT_CONTRACT_FIX2.md`.

## Known implementation notes

- The marker is deliberately separate from the sentinel and from the
  reprovisioning execution marker.
- A successful marker readback sets the authorization state to `CONSUMED` before
  sentinel creation. Sentinel or probe failure must not reset it.
- Marker `CreateNew`/readback uncertainty sets `UNCERTAIN`; retry, deletion,
  replacement, and authorization reuse remain prohibited.
- Stage-T approval is now intended to be exactly 30 top-level fields. The
  reprovisioning approval and receipt contracts must remain 38 and 30 fields.
- The worktree was already dirty before this task. Preserve unrelated user
  changes and do not reset or checkout files.

## Resume prompt

Paste the following as the next prompt:

```text
Continue Stage 2-CNE-T-AUTHORIZATION-ARTIFACT-CONTRACT-FIX2 from
docs/audits/STAGE_2_CNE_T_AUTHORIZATION_ARTIFACT_CONTRACT_FIX2_CHECKPOINT.md.

Read AGENTS.md and the checkpoint first. Preserve the existing dirty worktree;
do not reset, checkout, commit, push, create a PR, or access C:\PalGuard-Lab.
Continue only the authorized offline FIX2 scope. Inspect the current diff before
editing. Finish the remaining Node containment tests, update the Stage-T
contract/current-state/audit docs, recompute the six-file source manifest, run
PowerShell 7 and Windows PowerShell 5.1 parse checks, DiagnosticSelfTest,
ProvisioningSelfTest 142/142, wrapper/route/direct-import regressions, targeted
ESLint, repository typecheck, and git diff --check. Distinguish baseline lint
findings from new findings. Stop after the three FIX2 blockers and their direct
validation are complete, and report COMPLETE_OFFLINE only with evidence.
```
