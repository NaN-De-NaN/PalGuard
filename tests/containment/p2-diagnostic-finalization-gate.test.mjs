import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))
const controllerPath = join(
  repositoryRoot,
  'prototype',
  'windows-primitive-p0',
  'lab',
  'Invoke-P2SyntheticLab.ps1'
)

const controller = readFileSync(controllerPath, 'utf8')
const diagnosticStart = controller.indexOf('function Assert-P2DiagnosticMode')
assert.notEqual(diagnosticStart, -1)
const diagnostic = controller.slice(diagnosticStart)

// eslint-disable-next-line @typescript-eslint/explicit-function-return-type
function functionSlice(source, name, nextName) {
  const start = source.indexOf(`function ${name}`)
  assert.notEqual(start, -1, `${name} must exist`)
  const end = nextName ? source.indexOf(`function ${nextName}`, start) : source.length
  assert.notEqual(end, -1, `${nextName ?? 'end'} must exist after ${name}`)
  return source.slice(start, end)
}

test('P2 diagnostic surface is fixed-root, mock-only, fail-closed, and publish-free', () => {
  const production = functionSlice(
    controller,
    'Invoke-P2DiagnosticProductionAttempt',
    'Invoke-P2DiagnosticAuthorizationContractSelfTest'
  )

  assert.match(controller, /\$script:P2DiagnosticStage='Stage 2-CNE-T'/)
  assert.match(
    controller,
    /\$script:P2DiagnosticOperation='TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH'/
  )
  assert.match(controller, /\$script:P2DiagnosticRunId='4b832f1f25dc423496a656f0115758be'/)
  assert.match(controller, /CreateNew/)
  assert.match(controller, /GetLastWin32Error/)
  assert.match(diagnostic, /P2DiagnosticLegacyTempName/)
  assert.match(diagnostic, /aclSddl/)
  assert.match(diagnostic, /reparseTag/)
  assert.match(diagnostic, /inventoryEqual/)
  assert.match(diagnostic, /P2DiagnosticApprovalArtifact/)
  assert.match(diagnostic, /P2DiagnosticSentinelName/)
  assert.match(diagnostic, /P2DiagnosticOperation/)
  assert.match(diagnostic, /observerStub/)
  assert.match(diagnostic, /executeStub/)
  assert.match(diagnostic, /publishStub/)
  assert.match(diagnostic, /result='BLOCKED'/)
  assert.doesNotMatch(
    production,
    /Start-Process|Invoke-P2Execute|Invoke-P2FinalizeEvidence|Invoke-P2AtomicPublish|MoveFileExW|\[PalGuard\.P1\.Native\]::Replace/
  )
  assert.match(production, /function Invoke-P2DiagnosticProductionAttempt \{\s+param\(\)/)
  assert.match(controller, /Assert-P2DiagnosticFixedContext \$Context/)
  assert.match(production, /Invoke-P2DiagnosticAttempt -TestContext \$Context -AllowProduction/)
  assert.doesNotMatch(
    production,
    /Invoke-P2DiagnosticTemporaryProbe|Reserve-P2DiagnosticOneShot|Write-P2DiagnosticResult/
  )
  assert.doesNotMatch(
    production,
    /-RunId|-RunRoot|-EvidenceRoot|-AuthorizationRoot|-SentinelPath|-ResultRoot|-ResultPath/
  )
})

test('P2 diagnostic inventories precede conditional cleanup and final verification', () => {
  const attempt = functionSlice(
    controller,
    'Invoke-P2DiagnosticAttempt',
    'Invoke-P2DiagnosticMockAttempt'
  )
  const postInventory = attempt.indexOf("Get-P2DiagnosticInventorySnapshot $Context 'post'")
  const comparison = attempt.indexOf('Compare-P2DiagnosticInventory $pre $post')
  const cleanup = attempt.indexOf('Remove-P2DiagnosticTemporaryExact $Context $spec')
  const finalInventory = attempt.indexOf("Get-P2DiagnosticInventorySnapshot $Context 'final'")
  const validator = attempt.indexOf('Assert-P2DiagnosticContextPaths $Context')
  const probe = attempt.indexOf('Invoke-P2DiagnosticTemporaryProbe $Context $spec')

  assert.ok(postInventory >= 0)
  assert.ok(validator >= 0 && probe > validator)
  assert.ok(comparison > postInventory)
  assert.ok(cleanup > comparison)
  assert.ok(finalInventory > cleanup)
  assert.match(attempt, /cleanup-after-post-inventory/)
  assert.doesNotMatch(attempt, /finally\s*\{[^}]*Remove-P2DiagnosticTemporaryExact/s)
  for (const field of [
    'cleanupAttempted',
    'cleanupAllowed',
    'cleanupCompleted',
    'cleanupSkipReason',
    'preInventoryHash',
    'postOperationInventoryHash',
    'finalInventoryHash',
    'externalDrift'
  ]) {
    assert.match(attempt, new RegExp(`\\.${field}`))
  }
  for (const classification of [
    'EXPECTED_TEMP_ONLY',
    'EXTERNAL_DRIFT',
    'INVENTORY_CAPTURE_FAILED',
    'IDENTITY_MISMATCH'
  ]) {
    assert.match(controller, new RegExp(classification))
  }
})

test('P2 production entry fixes every root and isolates test injection', () => {
  const production = functionSlice(
    controller,
    'Invoke-P2DiagnosticProductionAttempt',
    'Invoke-P2DiagnosticSelfTest'
  )
  const mockAttempt = functionSlice(
    controller,
    'Invoke-P2DiagnosticMockAttempt',
    'New-P2DiagnosticProductionContext'
  )

  assert.match(
    controller,
    /\$script:P2DiagnosticAuthorizationRoot='C:\\PalGuard-Lab\\stage2-cne-p2-authorizations'/
  )
  assert.match(
    controller,
    /\$script:P2DiagnosticResultRoot='C:\\PalGuard-Lab\\stage2-cne-p2-diagnostics'/
  )
  assert.match(controller, /\$script:P2DiagnosticApprovalName=/)
  assert.match(controller, /function Assert-P2DiagnosticApprovalArtifact/)
  assert.match(controller, /function Get-P2DiagnosticRootSecurityState/)
  assert.doesNotMatch(
    production,
    /New-P2DiagnosticApprovalArtifact|Write-P2DiagnosticMockApprovalArtifact|Directory::CreateDirectory/
  )
  assert.match(controller, /function Assert-P2DiagnosticFixedContext/)
  assert.match(controller, /function Assert-P2DiagnosticOutputRootContract/)
  assert.match(controller, /Assert-P2DiagnosticContextPaths \$Context/)
  assert.match(controller, /authorizationRoot.*sentinelPath.*resultRoot.*resultPath/)
  assert.match(controller, /mock=\$false/)
  assert.match(controller, /function Invoke-P2DiagnosticAttempt/)
  assert.match(controller, /function Invoke-P2DiagnosticMockAttempt/)
  assert.match(mockAttempt, /if\(\$TestContext\.mock-ne\$true\)/)
  assert.match(
    controller,
    /function Invoke-P2DiagnosticAttempt[\s\S]*Assert-P2DiagnosticContextPaths \$Context/
  )
  assert.doesNotMatch(production, /\$env:|Get-Location|Get-CurrentDirectory/)
  assert.doesNotMatch(
    controller.slice(controller.indexOf('function Invoke-P2DiagnosticProductionAttempt')),
    /-RunId|-RunRoot|-EvidenceRoot|-AuthorizationRoot|-SentinelPath|-ResultRoot|-ResultPath/
  )
})
test('Stage T provisioning receipt is a mandatory preflight gate', () => {
  const outputContract = functionSlice(
    controller,
    'Assert-P2DiagnosticOutputRootContract',
    'Assert-P2DiagnosticFixedContext'
  )
  const attempt = functionSlice(
    controller,
    'Invoke-P2DiagnosticAttempt',
    'Invoke-P2DiagnosticMockAttempt'
  )
  const production = functionSlice(
    controller,
    'Invoke-P2DiagnosticProductionAttempt',
    'Invoke-P2DiagnosticSelfTest'
  )

  assert.match(controller, /='C:\\PalGuard-Lab\\stage2-cne-t-provisioning-receipt\.json'/)
  assert.match(controller, /function Read-P2DiagnosticReceipt/)
  assert.match(controller, /function Assert-P2DiagnosticProvisioningReceipt/)
  assert.match(controller, /palguard\.p2\.cne-t\.provisioning-receipt\/1/)
  assert.match(
    outputContract,
    /Assert-P2DiagnosticApprovalArtifact[\s\S]*Assert-P2DiagnosticProvisioningReceipt[\s\S]*authorizationEntries/
  )
  assert.match(controller, /receiptSha256/)
  assert.match(controller, /initialInventories/)
  assert.match(attempt, /preflight-gate/)
  assert.match(attempt, /preflightFailed/)
  assert.match(attempt, /return \[pscustomobject\]\$blocked/)
  assert.doesNotMatch(production, /New-P2DiagnosticMockReceipt|WriteAllText.*receipt/)
})

test('receipt preflight failure remains side-effect free', () => {
  const attempt = functionSlice(
    controller,
    'Invoke-P2DiagnosticAttempt',
    'Invoke-P2DiagnosticMockAttempt'
  )
  const gate = attempt.indexOf('Assert-P2DiagnosticContextPaths $Context')
  const sentinel = attempt.indexOf('Reserve-P2DiagnosticOneShot $Context')
  const probe = attempt.indexOf('Invoke-P2DiagnosticTemporaryProbe $Context')
  const result = attempt.indexOf('Write-P2DiagnosticResult $Context')

  assert.ok(gate >= 0)
  assert.ok(sentinel > gate)
  assert.ok(probe > sentinel)
  assert.ok(result > probe)
  assert.match(attempt.slice(0, sentinel), /preflightFailed/)
  assert.match(attempt.slice(0, sentinel), /resultFileSaved=\$false/)
})
