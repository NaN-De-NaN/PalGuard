# Stage 2-CNE-T-APPROVAL-COMPATIBILITY-FIX1 — offline result

```text
Mode: FIX
Stage: Stage 2-CNE-T-APPROVAL-COMPATIBILITY-FIX1
Result: COMPLETE_OFFLINE
Decision: GO_INDEPENDENT_STAGE_T_APPROVAL_COMPATIBILITY_REVIEW
Reviewed HEAD / Working Tree: 1fa8a57a2fdd2350739356b61cb84992c91d56b1 / DIRTY_BASELINE_PRESERVED
Next Gate: Stage 2-CNE-T-APPROVAL-COMPATIBILITY-REVIEW2
```

## Root cause and selected route

Stage 2-CNE-T-REPROVISION and the Stage-T diagnostic preflight were resolving
the same approval and receipt leaves while requiring incompatible exact JSON
schemas. Reprovisioning owns the existing 38-field approval and 30-field
receipt. Stage-T diagnostic owns a new dedicated approval, receipt, sentinel,
and result leaf under the same fixed authorization/result roots (Route B).

The reprovisioning leaves and validators remain unchanged in contract. The
Stage-T prerequisite validator reads the historical reprovisioning artifacts
and excludes the new dedicated Stage-T approval/sentinel from the historical
inventory comparison; it does not pass the reprovisioning approval to the
Stage-T approval validator.

| Artifact | Fixed path / leaf | Owner | Exact schema |
| --- | --- | --- | ---: |
| Reprovision approval | `C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json` | Stage 2-CNE-T-REPROVISION | 38 fields |
| Stage-T diagnostic approval | `C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t-diagnostic.approval.json` | Stage-T diagnostic | 28 fields |
| Reprovision receipt | `C:\PalGuard-Lab\stage2-cne-t-provisioning-receipt.json` | Stage 2-CNE-T-REPROVISION | 30 fields |
| Stage-T diagnostic receipt | `C:\PalGuard-Lab\stage2-cne-t-diagnostic-receipt.json` | Stage-T diagnostic | 20 fields |
| Reprovision result | `C:\PalGuard-Lab\stage2-cne-p2-diagnostics\p2-diagnostic-result.json` | Stage 2-CNE-T-REPROVISION | existing leaf |
| Stage-T diagnostic result | `C:\PalGuard-Lab\stage2-cne-p2-diagnostics\p2-cne-t-diagnostic-result.json` | Stage-T diagnostic | dedicated leaf |
| Reprovision sentinel | `...stage-2-cne-t.sentinel` | Stage 2-CNE-T-REPROVISION | existing leaf |
| Stage-T diagnostic sentinel | `...stage-2-cne-t-diagnostic.sentinel` | Stage-T diagnostic | dedicated leaf |

Approval path separation: `YES`. Receipt path separation: `YES`. Result and
sentinel path separation: `YES`. The old reprovisioning paths are not aliases
of the Stage-T diagnostic paths.

## Preflight and safety contract

The Stage-T output-root preflight now runs in this order:

1. Validate the fixed authorization/result roots and volume identity.
2. Validate the existing reprovisioning approval/receipt prerequisite with its
   38/30-field contracts and historical inventories.
3. Validate the dedicated 28-field Stage-T approval.
4. Validate the dedicated 20-field Stage-T diagnostic receipt.
5. Validate exact root entries and absence of the dedicated sentinel/result.
6. Continue to the existing fail-closed probe gate only after all gates pass.

The collision fixture proves that an old reprovisioning approval/receipt pair
cannot satisfy Stage-T planning, and that a missing dedicated Stage-T approval
blocks before a diagnostic receipt/result is created. No fixed-root operation
was invoked by this repair.

## Validation evidence

```text
PowerShell 7 DiagnosticSelfTest: PASS, 67/67
Windows PowerShell 5.1 DiagnosticSelfTest: PASS, 67/67
PowerShell 7 / Windows PowerShell 5.1 parse: PASS
PowerShell 7 ProvisioningSelfTest: PASS, 142/142
Windows PowerShell 5.1 ProvisioningSelfTest: PASS, 142/142
PowerShell 7 offline provisioner wrapper SelfTest: PASS, 142/142
Windows PowerShell 5.1 offline provisioner wrapper SelfTest: PASS, 142/142
Focused Node containment: PASS, 20/20
Node syntax check: PASS
Targeted ESLint: PASS, 0 errors, 0 warnings
Repository TypeScript typecheck: PASS
git diff --check: PASS
Current Source Manifest SHA-256: 8c54a344d926a5797c7f796994a2e91145a19d43e532a8723b9810cc09beefb7
```

All PowerShell and mock validation used repository-external temporary
fixtures. Production invocation count was `0`; fixed authorization/result
roots were not created or accessed; no probe, sentinel, diagnostic result,
cleanup, retry, retained Evidence, Observer, P2 Execute, FinalizeEvidence, or
Publish operation occurred. No authorization was issued or consumed by this
fix, and no Git stage/commit/push/PR operation was performed.

The supplied stage-state input reports the pre-existing reprovisioning
authorization as `CONSUMED_AND_NOT_REUSABLE` and the Stage-T authorization as
`UNCONSUMED_BUT_NOT_REUSABLE_AFTER_SOURCE_CHANGE`. Those runtime states were
not changed or re-verified in this offline-only fix.
