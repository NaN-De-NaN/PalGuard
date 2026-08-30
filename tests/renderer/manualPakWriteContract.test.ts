import assert from 'node:assert/strict'
import test from 'node:test'
import { parseManualPakWriteResponse } from '../../src/renderer/src/manualPakWriteContract.ts'

const prepared = {
  status: 'prepared',
  actionKind: 'rename',
  operationId: 'pm11-1',
  sourceRef: 'Pal\\Content\\Paks\\Example.pak',
  destinationRef: 'Pal\\Content\\Paks\\Example.pak.disabled',
  ownership: 'unverified',
  runtimeEffect: 'unverified',
  approvalRequired: true,
  blockers: []
} as const

test('accepts the bounded backend prepared response', () => {
  assert.deepEqual(parseManualPakWriteResponse(prepared), prepared)
})

test('rejects unknown response fields and ownership overclaims', () => {
  assert.throws(() => parseManualPakWriteResponse({ ...prepared, unexpected: true }))
  assert.throws(() => parseManualPakWriteResponse({ ...prepared, ownership: 'user-owned' }))
})

test('rejects malformed operation identifiers and blockers', () => {
  assert.throws(() => parseManualPakWriteResponse({ ...prepared, operationId: 42 }))
  assert.throws(() => parseManualPakWriteResponse({ ...prepared, blockers: ['x'.repeat(257)] }))
})
