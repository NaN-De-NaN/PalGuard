import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import {
  moveEntry,
  parseConfigRecoveryList,
  parseLoadOrderPreview,
  parseModsTxtView
} from '../../src/renderer/src/ue4ssModsTxtContract.ts'
import {
  parseWholeModLifecyclePreview,
  parseWholeModLifecycleResult
} from '../../src/renderer/src/wholeModContract.ts'

test('mods.txt view rejects reorderable built-ins and unknown fields', () => {
  const entry = {
    lineNumber: 1,
    name: 'Alpha',
    enabled: true,
    kind: 'mod',
    installed: true,
    enabledTxt: false,
    reorderable: true
  }
  const view = {
    status: 'AUTHORITATIVE',
    blockers: [],
    modsTxtRef: 'x',
    entries: [entry],
    loadOrderAuthority: 'UE4SS_MODS_TXT_ORDER'
  }
  assert.equal(parseModsTxtView(view).entries.length, 1)
  assert.throws(() => parseModsTxtView({ ...view, entries: [{ ...entry, kind: 'keybinds' }] }))
  assert.throws(() => parseModsTxtView({ ...view, loadOrderAuthority: 'PAK_PRIORITY' }))
  assert.throws(() => parseModsTxtView({ ...view, extra: 1 }))
})

test('load-order preview needs approval binding only when READY', () => {
  const ready = {
    status: 'READY',
    blockers: [],
    modsTxtRef: 'x',
    beforeOrder: ['A', 'B'],
    afterOrder: ['B', 'A'],
    backupTargets: ['x'],
    approvalDigest: 'd',
    restartRequired: true
  }
  assert.equal(parseLoadOrderPreview(ready).status, 'READY')
  assert.throws(() => parseLoadOrderPreview({ ...ready, approvalDigest: null }))
  assert.throws(() => parseLoadOrderPreview({ ...ready, status: 'BLOCKED' }))
  assert.deepEqual(moveEntry(['A', 'B', 'C'], 'C', -1), ['A', 'C', 'B'])
  assert.deepEqual(moveEntry(['A', 'B'], 'A', -1), ['A', 'B'])
})

test('Whole-MOD lifecycle never claims file deletion and binds approval', () => {
  const preview = {
    status: 'READY',
    blockers: [],
    action: 'disable',
    pakAction: {
      kind: 'LOGIC_MOD_PAK_DISABLE',
      sourceRef: 'a.pak',
      destinationRef: 'a.pak.disabled'
    },
    companionActions: [
      { relativePath: 'x', role: 'lua', modName: 'X', before: 'enabled', after: 'disabled' }
    ],
    modsTxtRef: 'm',
    backupTargets: ['a.pak', 'm'],
    fileDeletion: 'NEVER',
    approvalDigest: 'd',
    restartRequired: true
  }
  assert.equal(parseWholeModLifecyclePreview(preview).companionActions[0]?.after, 'disabled')
  assert.throws(() => parseWholeModLifecyclePreview({ ...preview, fileDeletion: 'ALLOWED' }))
  assert.throws(() => parseWholeModLifecyclePreview({ ...preview, approvalDigest: null }))
  assert.equal(
    parseWholeModLifecycleResult({
      status: 'ROLLED_BACK',
      blockers: [],
      configOperationId: null,
      pakStatus: 'rolled-back',
      restartRequired: false
    }).status,
    'ROLLED_BACK'
  )
  assert.throws(() =>
    parseWholeModLifecycleResult({
      status: 'DONE',
      blockers: [],
      configOperationId: null,
      pakStatus: null,
      restartRequired: false
    })
  )
  assert.equal(parseConfigRecoveryList({ status: 'NONE', entries: [] }).entries.length, 0)
  const panel = readFileSync(
    new URL('../../src/renderer/src/components/WholeModPanel.tsx', import.meta.url),
    'utf8'
  )
  assert.match(panel, /移動・削除しません/)
})
