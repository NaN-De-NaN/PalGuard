import assert from 'node:assert/strict'
import test from 'node:test'
import {
  prerequisiteCompatibilityLabel,
  prerequisiteComparisonLabel,
  prerequisiteInstalledLabel,
  prerequisiteManagementSourceLabel,
  canManagePalSchema,
  palSchemaManagementBlockMessage
} from '../../src/renderer/src/prerequisitePresenter.ts'

test('presents PM-12C comparison and compatibility states without mutation language', () => {
  assert.equal(prerequisiteInstalledLabel('NOT_DETECTED'), '未検出')
  assert.equal(prerequisiteInstalledLabel('DETECTED_VERSION_UNKNOWN'), '検出済み / バージョン不明')
  assert.equal(prerequisiteComparisonLabel('CURRENT'), '最新版')
  assert.equal(prerequisiteComparisonLabel('UPDATE_AVAILABLE'), '更新があります')
  assert.equal(prerequisiteComparisonLabel('LATEST_UNKNOWN'), '確認できません')
  assert.equal(prerequisiteCompatibilityLabel('COMPATIBLE'), '互換性あり')
  assert.equal(prerequisiteCompatibilityLabel('COMPATIBILITY_MISMATCH'), '互換性不一致')
  assert.equal(prerequisiteCompatibilityLabel('COMPATIBILITY_UNKNOWN'), '互換性不明')
  assert.equal(prerequisiteManagementSourceLabel('EXTERNAL_OR_UNKNOWN'), '外部 / 所有元不明')
  assert.equal(prerequisiteManagementSourceLabel('NOT_DETECTED'), '未検出')
  assert.equal(canManagePalSchema('PALGUARD_MANAGED'), true)
  assert.equal(canManagePalSchema('EXTERNAL_OR_UNKNOWN'), false)
  assert.equal(
    palSchemaManagementBlockMessage('EXTERNAL_OR_UNKNOWN'),
    'PalGuard管理外または所有元不明です。更新するにはPalGuard管理への移行が必要です。'
  )
  assert.equal(palSchemaManagementBlockMessage('PALGUARD_MANAGED'), null)
})
