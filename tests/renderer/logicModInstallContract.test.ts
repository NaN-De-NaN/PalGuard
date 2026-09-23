import assert from 'node:assert/strict'
import test from 'node:test'
import { parseLogicModInstallResponse } from '../../src/renderer/src/logicModInstallContract.ts'

const prepared = {
  status: 'prepared',
  actionKind: 'single-logic-mod-install',
  operationId: 'pm33-logic-mod-install-1',
  sourceRef: 'D:\\Mods\\Cool.pak',
  destinationRef: 'Pal\\Content\\Paks\\LogicMods\\Cool.pak',
  sourceSize: 1234,
  sourceSha256: 'a'.repeat(64),
  ownership: 'unverified',
  runtimeEffect: 'unverified',
  compatibility: 'unverified',
  approvalRequired: true,
  blockers: []
} as const

test('accepts the bounded LogicMod install preview DTO', () => {
  assert.deepEqual(parseLogicModInstallResponse(prepared), prepared)
})

test('rejects unknown, missing, or additional fields', () => {
  assert.throws(() => parseLogicModInstallResponse({ ...prepared, extra: true }))
  const { sourceRef: _sourceRef, ...missingSource } = prepared
  assert.throws(() => parseLogicModInstallResponse(missingSource))
  assert.throws(() => parseLogicModInstallResponse({ ...prepared, destinationPath: 'D:\\target' }))
})

test('rejects another action kind and unsafe statuses or values', () => {
  assert.throws(() =>
    parseLogicModInstallResponse({ ...prepared, actionKind: 'single-manual-pak-install' })
  )
  assert.throws(() => parseLogicModInstallResponse({ ...prepared, status: 'unknown' }))
  assert.throws(() => parseLogicModInstallResponse({ ...prepared, sourceSize: Number.POSITIVE_INFINITY }))
  assert.throws(() => parseLogicModInstallResponse({ ...prepared, sourceSha256: 'not-a-digest' }))
  assert.throws(() => parseLogicModInstallResponse({ ...prepared, ownership: 'verified' }))
  assert.throws(() => parseLogicModInstallResponse({ ...prepared, blockers: [42] }))
})
