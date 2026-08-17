import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))
const labRoot = join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'lab')
const controller = readFileSync(join(labRoot, 'Invoke-P2SyntheticLab.ps1'), 'utf8')
const core = readFileSync(join(labRoot, 'Invoke-P2ProvisioningCore.ps1'), 'utf8')

// eslint-disable-next-line @typescript-eslint/explicit-function-return-type
function slice(source, name, nextName) {
  const start = source.indexOf(`function ${name}`)
  assert.notEqual(start, -1, `${name} must exist`)
  const end = nextName ? source.indexOf(`function ${nextName}`, start) : source.length
  assert.notEqual(end, -1, `${nextName ?? 'end'} must follow ${name}`)
  return source.slice(start, end)
}

// eslint-disable-next-line @typescript-eslint/explicit-function-return-type
function directExactNames(source, label) {
  const match = source.match(
    /\$approvalNames=@\(([^)]*)\)|Assert-P0ExactProperties\s+\$\w+\s+@\(([^)]*)\)/
  )
  assert.ok(match, `${label} exact-property assertion must exist`)
  const body = match[1] ?? match[2]
  return [...body.matchAll(/'([^']+)'/g)].map((item) => item[1])
}

// eslint-disable-next-line @typescript-eslint/explicit-function-return-type
function assignedExactNames(source, label) {
  const match = source.match(/\$names=@\(([^)]*)\)/)
  assert.ok(match, `${label} exact-property name list must exist`)
  return [...match[1].matchAll(/'([^']+)'/g)].map((item) => item[1])
}

test('Route B fixes exact fixed-leaf ownership without changing reprovisioning leaves', () => {
  const oldApproval = '.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json'
  const diagnosticApproval =
    '.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t-diagnostic.approval.json'
  const oldReceipt = 'stage2-cne-t-provisioning-receipt.json'
  const diagnosticReceipt = 'stage2-cne-t-diagnostic-receipt.json'
  const oldResult = 'p2-diagnostic-result.json'
  const diagnosticResult = 'p2-cne-t-diagnostic-result.json'

  assert.match(
    controller,
    /\$script:P2ProvisioningApprovalName="\.p2-cne-t-\$\(\$script:P2DiagnosticRunId\)-stage-2-cne-t\.approval\.json"/
  )
  assert.match(
    controller,
    /\$script:P2DiagnosticApprovalName="\.p2-cne-t-\$\(\$script:P2DiagnosticRunId\)-stage-2-cne-t-diagnostic\.approval\.json"/
  )
  assert.match(
    controller,
    new RegExp(`P2ProvisioningReceiptPath='C:\\\\PalGuard-Lab\\\\${oldReceipt}`)
  )
  assert.match(
    controller,
    new RegExp(`P2DiagnosticReceiptPath='C:\\\\PalGuard-Lab\\\\${diagnosticReceipt}`)
  )
  assert.match(controller, new RegExp(`P2ProvisioningResultName='${oldResult}`))
  assert.match(controller, new RegExp(`P2DiagnosticResultName='${diagnosticResult}`))

  const provisioningPaths = slice(core, 'Get-P2ProvisioningFixedPaths', 'New-P2ProvisioningState')
  assert.doesNotMatch(provisioningPaths, /Get-P2DiagnosticFixedPaths/)
  assert.match(provisioningPaths, /P2ProvisioningApprovalName/)
  assert.match(provisioningPaths, /P2ProvisioningReceiptPath/)
  assert.match(provisioningPaths, /P2ProvisioningResultName/)

  const diagnosticPaths = slice(controller, 'Get-P2DiagnosticFixedPaths', 'New-P2DiagnosticState')
  assert.match(diagnosticPaths, /P2DiagnosticApprovalName/)
  assert.match(diagnosticPaths, /P2DiagnosticReceiptPath/)
  assert.match(diagnosticPaths, /P2DiagnosticResultName/)
  assert.match(diagnosticPaths, /provisioningReceiptPath=\$script:P2ProvisioningReceiptPath/)

  const reprovisioningApprovalPath = `C:\\PalGuard-Lab\\stage2-cne-p2-authorizations\\${oldApproval}`
  const stageTApprovalPath = `C:\\PalGuard-Lab\\stage2-cne-p2-authorizations\\${diagnosticApproval}`
  const reprovisioningReceiptPath = `C:\\PalGuard-Lab\\${oldReceipt}`
  const stageTReceiptPath = `C:\\PalGuard-Lab\\${diagnosticReceipt}`
  assert.notEqual(reprovisioningApprovalPath, stageTApprovalPath)
  assert.notEqual(reprovisioningReceiptPath, stageTReceiptPath)
  assert.notEqual(
    `C:\\PalGuard-Lab\\stage2-cne-p2-diagnostics\\${oldResult}`,
    `C:\\PalGuard-Lab\\stage2-cne-p2-diagnostics\\${diagnosticResult}`
  )
})

test('Stage-T and reprovisioning exact schemas remain separate', () => {
  const diagnosticApproval = slice(
    controller,
    'Assert-P2DiagnosticApprovalArtifact',
    'Get-P2DiagnosticReceiptCanonicalObject'
  )
  const diagnosticReceipt = slice(
    controller,
    'Assert-P2DiagnosticProvisioningReceipt',
    'Get-P2DiagnosticComparableInventory'
  )
  const reprovisioningApproval = slice(
    core,
    'Assert-P2ProvisioningApprovalArtifact',
    'Publish-P2ProvisioningAtomicFile'
  )
  const reprovisioningReceipt = slice(
    core,
    'Assert-P2ProvisioningReceipt',
    'New-P2ProvisioningFailure'
  )

  assert.equal(directExactNames(diagnosticApproval, 'Stage-T approval').length, 30)
  assert.equal(directExactNames(diagnosticReceipt, 'Stage-T diagnostic receipt').length, 20)
  assert.equal(assignedExactNames(reprovisioningApproval, 'reprovisioning approval').length, 38)
  assert.match(
    reprovisioningApproval,
    /authorizationKind.*authorizationId.*authorizedAtUtc.*expiresAtUtc/
  )
  assert.match(diagnosticApproval, /authorizationId.*authorizationArtifactSha256/)
  assert.doesNotMatch(
    diagnosticApproval,
    /(?:'authorizationKind'|'authorizedAtUtc'|'expiresAtUtc'|'sourceManifestVersion'|'executionMarkerFileSha256')/
  )
  assert.doesNotMatch(
    diagnosticReceipt,
    /(?:'authorizationKind'|'authorizationId'|'authorizedAtUtc'|'expiresAtUtc'|'sourceManifestVersion'|'executionMarkerFileSha256')/
  )

  assert.equal(assignedExactNames(reprovisioningReceipt, 'reprovisioning receipt').length, 30)
  assert.match(reprovisioningReceipt, /P2 reprovision receipt/)
  assert.match(controller, /Assert-P2DiagnosticReprovisioningPrerequisite/)
  assert.match(controller, /P2 reprovisioning prerequisite receipt/)
})

test('Preflight validates the reprovisioning prerequisite before dedicated Stage-T artifacts', () => {
  const outputContract = slice(
    controller,
    'Assert-P2DiagnosticOutputRootContract',
    'Assert-P2DiagnosticFixedContext'
  )
  const prerequisite = outputContract.indexOf('Assert-P2DiagnosticReprovisioningPrerequisite')
  const approval = outputContract.indexOf('Assert-P2DiagnosticApprovalArtifact')
  const receipt = outputContract.indexOf('Assert-P2DiagnosticProvisioningReceipt')
  assert.ok(prerequisite >= 0 && approval > prerequisite && receipt > approval)
  assert.match(
    controller,
    /P2ProvisioningApprovalName,\$script:P2DiagnosticAuthorizationName,\$script:P2DiagnosticApprovalName/
  )
  assert.match(controller, /SkipDiagnosticArtifacts/)
  assert.match(
    controller,
    /reprovisioning approval\/receipt collision isolated from Stage-T planning/
  )
  assert.doesNotMatch(
    slice(controller, 'New-P2DiagnosticProductionContext', 'Invoke-P2DiagnosticProductionAttempt'),
    /WriteAllText|CreateDirectory/
  )
})
