import assert from 'node:assert/strict'
import test from 'node:test'
import { parseLogicModToggleResponse } from '../../src/renderer/src/logicModToggleContract.ts'

const prepared = {
  status: 'prepared',
  actionKind: 'logic-mod-pak-enable',
  operationId: 'pm34-logic-mod-toggle-1',
  sourceRef: 'Pal\\Content\\Paks\\LogicMods\\Example.pak.disabled',
  destinationRef: 'Pal\\Content\\Paks\\LogicMods\\Example.pak',
  sourceSize: 1234,
  sourceSha256: 'a'.repeat(64),
  ownership: 'unverified',
  runtimeEffect: 'unverified',
  compatibility: 'unverified',
  approvalRequired: true,
  blockers: []
} as const

const disabledPreview = {
  ...prepared,
  actionKind: 'logic-mod-pak-disable',
  sourceRef: 'Pal\\Content\\Paks\\LogicMods\\Example.pak',
  destinationRef: 'Pal\\Content\\Paks\\LogicMods\\Example.pak.disabled'
} as const

test('accepts LogicMod PAK component enable and disable DTOs', () => {
  assert.deepEqual(parseLogicModToggleResponse(prepared), prepared)
  assert.deepEqual(parseLogicModToggleResponse(disabledPreview), disabledPreview)
})

test('rejects wrong action kinds, missing fields, and additional fields', () => {
  assert.throws(() =>
    parseLogicModToggleResponse({ ...prepared, actionKind: 'single-logic-mod-install' })
  )
  const { sourceRef: _sourceRef, ...missingSourceRef } = prepared
  assert.throws(() => parseLogicModToggleResponse(missingSourceRef))
  assert.throws(() => parseLogicModToggleResponse({ ...prepared, extra: true }))
})

test('rejects invalid status, digest, numeric evidence, authority, and blockers', () => {
  assert.throws(() => parseLogicModToggleResponse({ ...prepared, status: 'completed' }))
  assert.throws(() => parseLogicModToggleResponse({ ...prepared, sourceSha256: 'bad' }))
  assert.throws(() => parseLogicModToggleResponse({ ...prepared, sourceSize: Number.NaN }))
  assert.throws(() => parseLogicModToggleResponse({ ...prepared, ownership: 'verified' }))
  assert.throws(() => parseLogicModToggleResponse({ ...prepared, blockers: [42] }))
})
