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

function functionSlice(source, name, nextName) {
  const start = source.indexOf(`function ${name}`)
  assert.notEqual(start, -1, `${name} must exist`)
  const end = nextName ? source.indexOf(`function ${nextName}`, start) : source.length
  assert.notEqual(end, -1, `${nextName ?? 'end'} must exist after ${name}`)
  return source.slice(start, end)
}

test('P2 diagnostic surface is fixed-root, mock-only, fail-closed, and publish-free', () => {
  const production = functionSlice(controller, 'Invoke-P2DiagnosticProductionAttempt', 'Invoke-P2DiagnosticSelfTest')

  assert.match(controller, /\$script:P2DiagnosticRunId='4b832f1f25dc423496a656f0115758be'/)
  assert.match(controller, /CreateNew/)
  assert.match(controller, /GetLastWin32Error/)
  assert.match(diagnostic, /P2DiagnosticLegacyTempName/)
  assert.match(diagnostic, /aclSddl/)
  assert.match(diagnostic, /reparseTag/)
  assert.match(diagnostic, /inventoryEqual/)
  assert.match(diagnostic, /P2DiagnosticApprovalToken/)
  assert.match(diagnostic, /observerStub/)
  assert.match(diagnostic, /executeStub/)
  assert.match(diagnostic, /publishStub/)
  assert.match(diagnostic, /result='BLOCKED'/)
  assert.doesNotMatch(
    diagnostic,
    /Start-Process|Invoke-P2Execute|Invoke-P2FinalizeEvidence|Invoke-P2AtomicPublish|MoveFileExW|\[PalGuard\.P1\.Native\]::Replace/
  )
  assert.match(production, /function Invoke-P2DiagnosticProductionAttempt \{\s+param\(\)/)
  assert.match(production, /Assert-P2DiagnosticFixedContext \$Context/)
  assert.match(production, /P2 diagnostic execution authorization is not granted/)
  assert.doesNotMatch(production, /Invoke-P2DiagnosticTemporaryProbe|Reserve-P2DiagnosticOneShot|Write-P2DiagnosticResult/)
  assert.doesNotMatch(production, /-RunId|-RunRoot|-EvidenceRoot|-AuthorizationRoot|-SentinelPath|-ResultRoot|-ResultPath/)
})

test('P2 diagnostic inventories precede conditional cleanup and final verification', () => {
  const attempt = functionSlice(controller, 'Invoke-P2DiagnosticMockAttempt', 'New-P2DiagnosticProductionContext')
  const postInventory = attempt.indexOf("Get-P2DiagnosticInventorySnapshot $Context 'post'")
  const comparison = attempt.indexOf('Compare-P2DiagnosticInventory $pre $post')
  const cleanup = attempt.indexOf('Remove-P2DiagnosticTemporaryExact $Context $spec')
  const finalInventory = attempt.indexOf("Get-P2DiagnosticInventorySnapshot $Context 'final'")

  assert.ok(postInventory >= 0)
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
  for (const classification of ['EXPECTED_TEMP_ONLY', 'EXTERNAL_DRIFT', 'INVENTORY_CAPTURE_FAILED', 'IDENTITY_MISMATCH']) {
    assert.match(controller, new RegExp(classification))
  }
})

test('P2 production entry fixes every root and isolates test injection', () => {
  const production = functionSlice(controller, 'Invoke-P2DiagnosticProductionAttempt', 'Invoke-P2DiagnosticSelfTest')
  const mockAttempt = functionSlice(controller, 'Invoke-P2DiagnosticMockAttempt', 'New-P2DiagnosticProductionContext')

  assert.match(controller, /\$script:P2DiagnosticAuthorizationRoot='C:\\PalGuard-Lab\\stage2-cne-p2-authorizations'/)
  assert.match(controller, /\$script:P2DiagnosticResultRoot='C:\\PalGuard-Lab\\stage2-cne-p2-diagnostics'/)
  assert.match(controller, /function Assert-P2DiagnosticFixedContext/)
  assert.match(controller, /Assert-P2DiagnosticContextPaths \$Context/)
  assert.match(controller, /authorizationRoot.*sentinelPath.*resultRoot.*resultPath/)
  assert.match(controller, /mock=\$false/)
  assert.match(mockAttempt, /if\(\$Context\.mock-ne\$true\)/)
  assert.match(mockAttempt, /Assert-P2DiagnosticContextPaths \$Context/)
  assert.doesNotMatch(production, /\$env:|Get-Location|Get-CurrentDirectory/)
  assert.doesNotMatch(controller.slice(controller.indexOf('function Invoke-P2DiagnosticProductionAttempt')), /-RunId|-RunRoot|-EvidenceRoot|-AuthorizationRoot|-SentinelPath|-ResultRoot|-ResultPath/)
})
