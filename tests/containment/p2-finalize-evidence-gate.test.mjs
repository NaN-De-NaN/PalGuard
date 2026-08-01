import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))
const p2ControllerPath = join(
  repositoryRoot,
  'prototype',
  'windows-primitive-p0',
  'lab',
  'Invoke-P2SyntheticLab.ps1'
)
const p0ControllerPath = join(
  repositoryRoot,
  'prototype',
  'windows-primitive-p0',
  'lab',
  'Invoke-P0SyntheticLab.ps1'
)
const p2SchemaPath = join(
  repositoryRoot,
  'prototype',
  'windows-primitive-p0',
  'schemas',
  'evidence-artifacts-p2.schema.json'
)

test('P2 controller finalization remains fixed-root, no-observer, and atomic', () => {
  const controller = readFileSync(p2ControllerPath, 'utf8')

  assert.match(controller, /FinalizeEvidence/)
  assert.match(controller, /PALGUARD-P2-FINALIZE-APPROVED/)
  assert.match(controller, /C:\\PalGuard-Lab\\stage2-cne-p2/)
  assert.match(controller, /P2FinalizeTemporaryRetryLimit=4/)
  assert.match(controller, /MoveFileExW\(REPLACE_EXISTING\|WRITE_THROUGH\)/)
  assert.match(controller, /\[PalGuard\.P1\.Native\]::Replace\(/)
  assert.doesNotMatch(controller, /\[IO\.File\]::Replace\(/)
  assert.match(controller, /observerExecuted=\$false/)
  assert.doesNotMatch(
    controller,
    /function Invoke-P2FinalizeEvidence \\{[\\s\\S]*?function Invoke-P2FinalizeEvidenceSelfTest[\\s\\S]*?Start-Process/
  )
})

test('P0 dispatches P2 FinalizeEvidence without adding an Execute route', () => {
  const controller = readFileSync(p0ControllerPath, 'utf8')

  assert.match(controller, /FinalizeEvidence requires Phase P1 or P2/)
  assert.match(controller, /'FinalizeEvidence' \{ Invoke-P2FinalizeEvidence -RunId \$RunId/)
})

test('P2 schema accepts controller-owned final record operations and final flags', () => {
  const schema = readFileSync(p2SchemaPath, 'utf8')

  assert.match(schema, /"controller-fixture-cleanup"/)
  assert.match(schema, /"controller-leftover-inspection"/)
  assert.match(schema, /"controller-recovery-not-required"/)
  assert.match(schema, /"observerExecutionSuccess"/)
  assert.match(schema, /"evidenceFinalizationSuccess"/)
  assert.match(schema, /"observerExitCode"/)
})