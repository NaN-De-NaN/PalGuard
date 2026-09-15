import assert from 'node:assert/strict'
import test from 'node:test'
import { parseManualPakBatchInstallResponse } from '../../src/renderer/src/manualPakBatchInstallContract'

const target = (name: string) => ({
  sourceRef: `D:\\mods\\${name}.pak`,
  destinationRef: `Pal\\Content\\Paks\\${name}.pak`,
  sourceIdentity: 'identity',
  sourceSize: 4,
  sourceSha256: 'a'.repeat(64),
  stagingIdentity: null,
  publishedIdentity: null
})

test('accepts the exact PM-14 preview target set', () => {
  const response = {
    status: 'prepared',
    actionKind: 'batch-install',
    operationId: 'pm14-batch-install-a-0',
    rootIdentity: 'root',
    paksIdentity: 'paks',
    selectedCount: 2,
    backupVerifiedCount: 0,
    publishedCount: 0,
    targets: [target('A'), target('B')],
    approvalRequired: true,
    approvalDigest: 'b'.repeat(64),
    blockers: []
  } as const
  assert.deepEqual(parseManualPakBatchInstallResponse(response), response)
})

test('rejects response tampering and counts beyond the bounded contract', () => {
  const response = {
    status: 'prepared',
    actionKind: 'batch-install',
    operationId: 'pm14-batch-install-a-0',
    rootIdentity: 'root',
    paksIdentity: 'paks',
    selectedCount: 65,
    backupVerifiedCount: 0,
    publishedCount: 0,
    targets: [target('A'), target('B')],
    approvalRequired: true,
    approvalDigest: 'b'.repeat(64),
    blockers: []
  } as const
  assert.throws(() => parseManualPakBatchInstallResponse(response))
  assert.throws(() =>
    parseManualPakBatchInstallResponse({ ...response, selectedCount: 2, unexpected: true })
  )
  assert.throws(() =>
    parseManualPakBatchInstallResponse({
      ...response,
      selectedCount: 2,
      targets: [target('A'), { ...target('B'), sourceSize: 0 }]
    })
  )
  assert.throws(() =>
    parseManualPakBatchInstallResponse({ ...response, selectedCount: 3 })
  )
  assert.throws(() =>
    parseManualPakBatchInstallResponse({ ...response, approvalDigest: null })
  )
})
