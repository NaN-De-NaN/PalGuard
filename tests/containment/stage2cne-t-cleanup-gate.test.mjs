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
const cleanupPath = join(
  repositoryRoot,
  'prototype',
  'windows-primitive-p0',
  'lab',
  'Invoke-P2PartialStateCleanup.ps1'
)

const entryPath = join(
  repositoryRoot,
  'prototype',
  'windows-primitive-p0',
  'lab',
  'Invoke-P0SyntheticLab.ps1'
)

function functionSlice(source, start, end) {
  const startIndex = source.indexOf(`function ${start}`)
  assert.notEqual(startIndex, -1, `${start} must exist`)
  const endIndex = source.indexOf(`function ${end}`, startIndex + 1)
  assert.notEqual(endIndex, -1, `${end} must follow ${start}`)
  return source.slice(startIndex, endIndex)
}

test('Stage 2-CNE-T cleanup entry is exact, separately authorized, and P2-only', () => {
  const entry = readFileSync(entryPath, 'utf8')
  const cleanup = readFileSync(cleanupPath, 'utf8')
  const controller = readFileSync(controllerPath, 'utf8')

  assert.match(entry, /'PartialStateCleanupSelfTest'/)
  assert.match(entry, /'PartialStateCleanup'/)
  assert.match(entry, /Invoke-P2PartialStateCleanupSelfTest/)
  assert.match(entry, /Invoke-P2PartialStateCleanupProductionAttempt/)
  assert.match(cleanup, /GRANTED_ONCE_FOR_STAGE_2_CNE_T_CLEANUP/)
  assert.match(controller, /C:\\PalGuard-Lab\\stage2-cne-p2-authorizations/)
  assert.match(controller, /C:\\PalGuard-Lab\\stage2-cne-p2-diagnostics/)
  assert.match(cleanup, /C:\\PalGuard-Lab\\stage2-cne-t-cleanup-receipt\.json/)
})

test('production cleanup has fixed order, exact non-recursive deletion, and no forbidden route', () => {
  const controller = readFileSync(cleanupPath, 'utf8')
  const attempt = functionSlice(
    controller,
    'Invoke-P2PartialStateCleanupAttempt',
    'Invoke-P2PartialStateCleanupProductionAttempt'
  )

  const order = [
    'Assert-P2PartialStateCleanupPreconditions',
    'Remove-P2PartialStateApprovalExact',
    'Assert-P2PartialStateAuthorizationRootEmpty',
    'Remove-P2PartialStateAuthorizationRootExact',
    'Assert-P2PartialStateResultRootEmpty',
    'Remove-P2PartialStateResultRootExact',
    'Assert-P2PartialStateFinalInventory',
    'Write-P2PartialStateCleanupReceipt',
  ]
  let previous = -1
  for (const symbol of order) {
    const current = attempt.indexOf(symbol)
    assert.ok(current > previous, `${symbol} must follow the prior cleanup step`)
    previous = current
  }

  for (const remover of [
    functionSlice(controller, 'Remove-P2PartialStateApprovalExact', 'Assert-P2PartialStateAuthorizationRootEmpty'),
    functionSlice(controller, 'Remove-P2PartialStateAuthorizationRootExact', 'Assert-P2PartialStateResultRootEmpty'),
    functionSlice(controller, 'Remove-P2PartialStateResultRootExact', 'Assert-P2PartialStateFinalInventory'),
  ]) {
    assert.doesNotMatch(remover, /Remove-Item|Wildcard|Recurse|Get-ChildItem/)
  }
  assert.match(controller, /\[IO\.File\]::Delete\(\$Context\.approvalPath\)/)
  assert.match(controller, /\[IO\.Directory\]::Delete\(\$Context\.authorizationRoot,\$false\)/)
  assert.match(controller, /\[IO\.Directory\]::Delete\(\$Context\.resultRoot,\$false\)/)

  assert.doesNotMatch(attempt, /Invoke-P2DiagnosticProductionAttempt|Reserve-P2DiagnosticOneShot|Invoke-P2DiagnosticTemporaryProbe|Write-P2DiagnosticResult|FinalizeEvidence|observerStub|executeStub|publishStub/)
  assert.doesNotMatch(attempt, /while\s*\(|do\s*\{/i)
})

test('mock cleanup covers exact success and every destructive stop boundary outside production roots', () => {
  const controller = readFileSync(cleanupPath, 'utf8')
  const selfTestStart = controller.indexOf(
    'function Invoke-P2PartialStateCleanupSelfTest'
  )
  assert.notEqual(selfTestStart, -1)
  const selfTest = controller.slice(selfTestStart)

  for (const required of [
    'valid exact cleanup',
    'approval deletion failure stops roots',
    'authorization root non-empty stops root removal',
    'authorization root removal failure stops result root',
    'result root non-empty stops result removal',
    'final inventory mismatch performs no additional cleanup',
    'retry invocation count remains zero',
    'Stage-T authorization remains unconsumed',
    'retained Evidence is not accessed',
  ]) {
    assert.match(selfTest, new RegExp(required.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
  }
  assert.match(controller, /New-P2DiagnosticMockContext/)
  assert.match(selfTest, /mockOnly=\$true/)
})
