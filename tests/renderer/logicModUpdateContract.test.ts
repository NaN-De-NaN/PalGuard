import assert from 'node:assert/strict'
import test from 'node:test'
import { parseLogicModUpdateResponse } from '../../src/renderer/src/logicModUpdateContract.ts'

const prepared = {
  status: 'prepared',
  actionKind: 'single-managed-logic-mod-update',
  operationId: 'pm36-logic-mod-update-1',
  installOperationId: 'pm33-logic-mod-install-1',
  currentRef: 'Pal\\Content\\Paks\\LogicMods\\Example.pak.disabled',
  logicalDestinationRef: 'Pal\\Content\\Paks\\LogicMods\\Example.pak',
  currentState: 'disabled',
  currentIdentity: '{"volumeSerial":1,"fileId":2,"creationTime":3}',
  currentSize: 4,
  currentSha256: 'a'.repeat(64),
  sourceRef: 'C:\\Modding\\Example.pak',
  sourceIdentity: '{"volumeSerial":1,"fileId":4,"creationTime":5}',
  sourceSize: 8,
  sourceSha256: 'b'.repeat(64),
  backupPlanned: true,
  managedAuthority: 'PalGuard-managed exact provenance',
  approvalRequired: true,
  blockers: []
} as const

test('accepts a ready disabled component update with explicit approval', () => {
  assert.deepEqual(parseLogicModUpdateResponse(prepared), prepared)
})

test('accepts no-change and read-only recovery discovery responses', () => {
  const noChange = parseLogicModUpdateResponse({
    ...prepared,
    status: 'no-change',
    operationId: null,
    backupPlanned: false,
    approvalRequired: false,
    blockers: ['SOURCE_DIGEST_UNCHANGED']
  })
  assert.equal(noChange.approvalRequired, false)
  assert.equal(noChange.backupPlanned, false)

  const clear = parseLogicModUpdateResponse({
    status: 'clear',
    actionKind: 'single-managed-logic-mod-update',
    operationId: null,
    installOperationId: null,
    currentRef: null,
    logicalDestinationRef: null,
    currentState: null,
    currentIdentity: null,
    currentSize: null,
    currentSha256: null,
    sourceRef: null,
    sourceIdentity: null,
    sourceSize: null,
    sourceSha256: null,
    backupPlanned: false,
    managedAuthority: 'not granted',
    approvalRequired: false,
    blockers: []
  })
  assert.equal(clear.status, 'clear')
})

test('rejects unknown fields and approval without managed ready evidence', () => {
  assert.throws(() => parseLogicModUpdateResponse({ ...prepared, destinationPath: 'x' }))
  assert.throws(() => parseLogicModUpdateResponse({ ...prepared, currentSize: 0 }))
  assert.throws(() => parseLogicModUpdateResponse({ ...prepared, currentSha256: 'bad' }))
  assert.throws(() =>
    parseLogicModUpdateResponse({ ...prepared, managedAuthority: 'not granted' })
  )
  assert.throws(() =>
    parseLogicModUpdateResponse({ ...prepared, status: 'blocked', blockers: ['SOURCE_MISMATCH'] })
  )
})
