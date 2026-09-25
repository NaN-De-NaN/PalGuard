import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import {
  parseWholeModBundleList,
  parseWholeModRegistrationPreview,
  parseWholeModRegistrationResult,
  wholeModReasonLabel
} from '../../src/renderer/src/wholeModContract.ts'

const digest = 'a'.repeat(64)
const anchor = {
  role: 'logic-mod-pak',
  relativePath: 'Pal\\Content\\Paks\\LogicMods\\Example.pak',
  byteSize: 3,
  sha256: digest
}
const lua = {
  role: 'lua',
  relativePath: 'Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua',
  byteSize: 3,
  sha256: digest
}

test('registration preview requires approval binding only when READY', () => {
  const ready = parseWholeModRegistrationPreview({
    status: 'READY',
    blockers: [],
    anchor,
    companions: [lua],
    membership: 'USER_DECLARED_EXACT_SET',
    companionMutationAuthority: 'NOT_GRANTED',
    approvalDigest: digest
  })
  assert.equal(ready.companions.length, 1)
  assert.throws(() =>
    parseWholeModRegistrationPreview({
      status: 'READY',
      blockers: [],
      anchor,
      companions: [],
      membership: 'USER_DECLARED_EXACT_SET',
      companionMutationAuthority: 'NOT_GRANTED',
      approvalDigest: null
    })
  )
  assert.throws(() =>
    parseWholeModRegistrationPreview({
      status: 'BLOCKED',
      blockers: [],
      anchor,
      companions: [],
      membership: 'NOT_REGISTERED',
      companionMutationAuthority: 'GRANTED',
      approvalDigest: null
    })
  )
})

test('bundle list rejects widened authority, extra fields, and stale operations', () => {
  const bundle = {
    bundleId: 'bundle-1',
    status: 'REGISTERED',
    reasons: [],
    anchor,
    currentAnchorPath: anchor.relativePath,
    anchorState: 'enabled',
    companions: [lua],
    membership: 'USER_DECLARED_EXACT_SET',
    companionMutationAuthority: 'NOT_GRANTED',
    operations: [
      { operation: 'disable', availability: 'BLOCKED', reasons: ['UNSUPPORTED_COMPANION_MUTATION'] }
    ]
  }
  assert.equal(
    parseWholeModBundleList({ status: 'OK', blockers: [], bundles: [bundle] }).bundles.length,
    1
  )
  assert.throws(() =>
    parseWholeModBundleList({ status: 'OK', blockers: [], bundles: [{ ...bundle, extra: true }] })
  )
  assert.throws(() =>
    parseWholeModBundleList({
      status: 'OK',
      blockers: [],
      bundles: [{ ...bundle, companionMutationAuthority: 'GRANTED' }]
    })
  )
  assert.throws(() =>
    parseWholeModBundleList({
      status: 'OK',
      blockers: [],
      bundles: [
        {
          ...bundle,
          status: 'STALE',
          operations: [
            { operation: 'disable', availability: 'USE_PAK_COMPONENT_TRANSACTION', reasons: [] }
          ]
        }
      ]
    })
  )
  assert.throws(() =>
    parseWholeModBundleList({
      status: 'OK',
      blockers: [],
      bundles: [{ ...bundle, anchor: { ...anchor, sha256: 'x' } }]
    })
  )
})

test('result and labels stay Japanese and fail closed on unknown states', () => {
  assert.equal(
    parseWholeModRegistrationResult({ status: 'REGISTERED', bundleId: 'b', blockers: [] }).status,
    'REGISTERED'
  )
  assert.throws(() =>
    parseWholeModRegistrationResult({ status: 'DONE', bundleId: null, blockers: [] })
  )
  assert.match(wholeModReasonLabel('COMPANION_MISSING:Pal\\x.lua'), /見つかりません.*Pal/)
  assert.match(wholeModReasonLabel('UNSUPPORTED_COMPANION_MUTATION'), /未対応/)
})

test('Whole-MOD UI never offers companion mutation or claims proven ownership', () => {
  const panel = readFileSync(
    new URL('../../src/renderer/src/components/WholeModPanel.tsx', import.meta.url),
    'utf8'
  )
  assert.match(panel, /ゲームフォルダのファイルは変更しません/)
  assert.match(panel, /断定しません/)
  assert.doesNotMatch(panel, /remove_file|delete_file|rename/i)
})
