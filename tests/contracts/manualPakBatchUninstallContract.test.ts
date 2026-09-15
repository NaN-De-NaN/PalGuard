import assert from 'node:assert/strict'
import test from 'node:test'
import { parseManualPakBatchUninstallResponse } from '../../src/renderer/src/manualPakBatchUninstallContract'

const target = (index: number) => ({
  provenanceRef: `pm12-install-${index}`,
  provenanceSource: 'pm12a' as const,
  targetRef: `Pal\\Content\\Paks\\M${index}.pak`,
  targetIdentity: `identity-${index}`,
  targetSize: 4,
  targetSha256: 'a'.repeat(64),
  backupIdentity: null,
  deleted: false,
  restored: false,
  backupPlanned: true,
  rollbackPossible: true
})

test('accepts the exact PM-15 preview response', () => {
  const response = {
    status: 'prepared',
    actionKind: 'batch-uninstall',
    operationId: 'pm15-batch-uninstall-a-0',
    rootIdentity: 'root',
    paksIdentity: 'paks',
    selectedCount: 2,
    backupVerifiedCount: 0,
    deletedCount: 0,
    targets: [target(0), target(1)],
    approvalRequired: true,
    approvalDigest: 'b'.repeat(64),
    blockers: []
  } as const
  assert.deepEqual(parseManualPakBatchUninstallResponse(response), response)
})

test('rejects unknown keys, invalid counts, and contradictory approval', () => {
  const response = {
    status: 'prepared',
    actionKind: 'batch-uninstall',
    operationId: 'pm15-batch-uninstall-a-0',
    rootIdentity: 'root',
    paksIdentity: 'paks',
    selectedCount: 2,
    backupVerifiedCount: 0,
    deletedCount: 0,
    targets: [target(0), target(1)],
    approvalRequired: true,
    approvalDigest: 'b'.repeat(64),
    blockers: []
  } as const
  assert.throws(() => parseManualPakBatchUninstallResponse({ ...response, unexpected: true }))
  assert.throws(() => parseManualPakBatchUninstallResponse({ ...response, selectedCount: 65 }))
  assert.throws(() => parseManualPakBatchUninstallResponse({ ...response, approvalDigest: null }))
  assert.throws(() => parseManualPakBatchUninstallResponse({ ...response, deletedCount: 3 }))
  assert.throws(() =>
    parseManualPakBatchUninstallResponse({
      ...response,
      targets: [target(0), { ...target(1), targetSize: 0 }]
    })
  )
})
