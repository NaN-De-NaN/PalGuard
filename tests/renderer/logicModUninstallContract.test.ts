import assert from 'node:assert/strict'
import test from 'node:test'
import { parseLogicModUninstallResponse } from '../../src/renderer/src/logicModUninstallContract.ts'

const prepared = {
  status: 'prepared',
  actionKind: 'single-managed-logic-mod-uninstall',
  operationId: 'pm35-logic-mod-uninstall-1',
  installOperationId: 'pm33-logic-mod-install-1',
  targetRef: 'Pal\\Content\\Paks\\LogicMods\\Example.pak',
  currentState: 'active',
  targetSize: 4,
  targetSha256: 'a'.repeat(64),
  approvalDigest: 'b'.repeat(64),
  backupPlanned: true,
  deleteAuthority: 'PalGuard-managed exact install provenance',
  runtimeEffect: 'unverified',
  compatibility: 'unverified',
  approvalRequired: true,
  blockers: []
} as const

test('accepts a bounded active managed LogicMod uninstall preview', () => {
  assert.deepEqual(parseLogicModUninstallResponse(prepared), prepared)
})

test('accepts disabled suffix and terminal recovery states', () => {
  assert.equal(
    parseLogicModUninstallResponse({ ...prepared, currentState: 'disabled suffix observed' })
      .currentState,
    'disabled suffix observed'
  )
  assert.equal(
    parseLogicModUninstallResponse({
      ...prepared,
      status: 'committed',
      approvalRequired: false,
      blockers: ['RESCAN_REQUIRED']
    }).status,
    'committed'
  )
})

test('represents an unmanaged candidate without granting delete authority', () => {
  const blocked = parseLogicModUninstallResponse({
    ...prepared,
    status: 'blocked',
    operationId: null,
    installOperationId: null,
    approvalDigest: null,
    deleteAuthority: 'not granted',
    approvalRequired: false,
    blockers: ['PALGUARD_MANAGED_PROVENANCE_NOT_FOUND', 'DELETE_AUTHORITY_NOT_GRANTED']
  })
  assert.equal(blocked.approvalRequired, false)
  assert.equal(blocked.deleteAuthority, 'not granted')
})

test('rejects unknown fields and authority or evidence overclaims', () => {
  assert.throws(() => parseLogicModUninstallResponse({ ...prepared, targetPath: 'x' }))
  assert.throws(() => parseLogicModUninstallResponse({ ...prepared, deleteAuthority: 'owned' }))
  assert.throws(() => parseLogicModUninstallResponse({ ...prepared, targetSize: 0 }))
  assert.throws(() => parseLogicModUninstallResponse({ ...prepared, targetSha256: 'invalid' }))
  assert.throws(() => parseLogicModUninstallResponse({ ...prepared, currentState: 'unknown' }))
})
