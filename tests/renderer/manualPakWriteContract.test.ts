import assert from 'node:assert/strict'
import test from 'node:test'
import { parseManualPakWriteResponse } from '../../src/renderer/src/manualPakWriteContract.ts'
import { parseManualPakBatchResponse } from '../../src/renderer/src/manualPakBatchContract.ts'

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

test('accepts a terminal recovery response that requires rescan', () => {
  const recoveryCompleted = {
    ...prepared,
    status: 'recovery-completed',
    actionKind: 'recovery',
    approvalRequired: false,
    blockers: ['RECOVERY_COMPLETED_RESCAN_REQUIRED', 'ROLLED_BACK']
  } as const
  assert.deepEqual(parseManualPakWriteResponse(recoveryCompleted), recoveryCompleted)
})

test('rejects unknown response fields and ownership overclaims', () => {
  assert.throws(() => parseManualPakWriteResponse({ ...prepared, unexpected: true }))
  assert.throws(() => parseManualPakWriteResponse({ ...prepared, ownership: 'user-owned' }))
})

test('rejects malformed operation identifiers and blockers', () => {
  assert.throws(() => parseManualPakWriteResponse({ ...prepared, operationId: 42 }))
  assert.throws(() => parseManualPakWriteResponse({ ...prepared, blockers: ['x'.repeat(257)] }))
})

test('accepts a bounded authoritative batch preview and rejects extra fields', () => {
  const batch = {
    status: 'prepared',
    actionKind: 'batch',
    operationId: 'pm13-batch-1',
    direction: 'disable',
    selectedCount: 2,
    backupVerifiedCount: 0,
    appliedCount: 0,
    targets: [
      {
        sourceRef: 'Pal\\Content\\Paks\\A.pak',
        destinationRef: 'Pal\\Content\\Paks\\A.pak.disabled'
      },
      {
        sourceRef: 'Pal\\Content\\Paks\\B.pak',
        destinationRef: 'Pal\\Content\\Paks\\B.pak.disabled'
      }
    ],
    approvalRequired: true,
    approvalDigest: 'a'.repeat(64),
    blockers: []
  } as const
  assert.deepEqual(parseManualPakBatchResponse(batch), batch)
  assert.throws(() => parseManualPakBatchResponse({ ...batch, sourceRef: 'C:\\unsafe' }))
})

test('accepts the additive legacy compatibility close plan and terminal result', () => {
  const plan = {
    status: 'legacy-close-plan',
    actionKind: 'legacy-close',
    operationId: 'pm13-batch-1',
    direction: 'disable',
    selectedCount: 1,
    backupVerifiedCount: 0,
    appliedCount: 0,
    targets: [
      {
        sourceRef: 'Pal\\Content\\Paks\\A.pak',
        destinationRef: 'Pal\\Content\\Paks\\A.pak.disabled'
      }
    ],
    approvalRequired: true,
    approvalDigest: 'b'.repeat(64),
    blockers: []
  } as const
  assert.deepEqual(parseManualPakBatchResponse(plan), plan)
  assert.deepEqual(
    parseManualPakBatchResponse({ ...plan, status: 'legacy-closed', approvalRequired: false, approvalDigest: null }),
    { ...plan, status: 'legacy-closed', approvalRequired: false, approvalDigest: null }
  )
})
