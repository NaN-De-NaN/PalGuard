import assert from 'node:assert/strict'
import test from 'node:test'
import { parseManualPakUninstallResponse } from '../../src/renderer/src/manualPakUninstallContract.ts'

const prepared = {
  status: 'prepared',
  actionKind: 'single-manual-pak-uninstall',
  operationId: 'pm12b-uninstall-1',
  installOperationId: 'pm12-install-1',
  targetRef: 'Pal\\Content\\Paks\\Cool.pak',
  targetSize: 4,
  targetSha256: 'a'.repeat(64),
  approvalDigest: 'b'.repeat(64),
  backupPlanned: true,
  rollbackPossible: true,
  approvalRequired: true,
  blockers: []
} as const

test('accepts a bounded uninstall preview', () => {
  assert.deepEqual(parseManualPakUninstallResponse(prepared), prepared)
})

test('accepts terminal uninstall and recovery states', () => {
  assert.deepEqual(
    parseManualPakUninstallResponse({
      ...prepared,
      status: 'committed',
      approvalRequired: false,
      blockers: ['RESCAN_REQUIRED']
    }),
    {
      ...prepared,
      status: 'committed',
      approvalRequired: false,
      blockers: ['RESCAN_REQUIRED']
    }
  )
  assert.deepEqual(
    parseManualPakUninstallResponse({
      ...prepared,
      status: 'recovery-required',
      approvalRequired: false,
      blockers: ['RECOVERY_REQUIRED']
    }).status,
    'recovery-required'
  )
})

test('rejects renderer overclaims and unknown fields', () => {
  assert.throws(() => parseManualPakUninstallResponse({ ...prepared, unexpected: true }))
  assert.throws(() => parseManualPakUninstallResponse({ ...prepared, targetSize: 0 }))
  assert.throws(() =>
    parseManualPakUninstallResponse({ ...prepared, targetSha256: 'not-a-digest' })
  )
  assert.throws(() =>
    parseManualPakUninstallResponse({ ...prepared, approvalDigest: 'not-a-digest' })
  )
})
