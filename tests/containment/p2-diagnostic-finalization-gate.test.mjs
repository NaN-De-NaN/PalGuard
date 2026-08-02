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

test('P2 diagnostic surface is fixed-root, mock-only, fail-closed, and publish-free', () => {
  const controller = readFileSync(controllerPath, 'utf8')
  const start = controller.indexOf('function Assert-P2DiagnosticMode')
  assert.notEqual(start, -1)
  const diagnostic = controller.slice(start)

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
})
