import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import {
  parseWorkshopReport,
  workshopStatusLabel
} from '../../src/renderer/src/workshopContract.ts'

const pkg = {
  workshopId: '123',
  status: 'CORRELATED_CANDIDATE',
  packageName: 'CoolMod',
  modName: 'Cool',
  version: '1',
  ruleTypes: ['LogicMods'],
  serverRules: 0,
  packagePakFiles: 1,
  correlations: [
    {
      relativePath: 'Pal\\Content\\Paks\\LogicMods\\Cool.pak',
      itemId: 'logic-mod:x',
      evidence: 'PAK_NAME_AND_SIZE_MATCH'
    }
  ],
  notes: [],
  ownership: 'NOT_GRANTED',
  pageUrl: 'https://steamcommunity.com/sharedfiles/filedetails/?id=123',
  management: 'USER_MEDIATED_ONLY'
}
const report = {
  status: 'OBSERVED',
  scope: 'steamapps\\workshop\\content\\1623730',
  packages: [pkg],
  diagnostics: [],
  mutation: 'NONE_STEAM_MANAGED_READ_ONLY',
  management: {
    mode: 'USER_MEDIATED_ONLY',
    reason: 'STEAMWORKS_UGC_REQUIRES_OWNING_APP_CONTEXT',
    subscriptionState: 'NOT_OBSERVABLE_WITHOUT_APP_CONTEXT',
    userAction: 'OPEN_OFFICIAL_ITEM_PAGE'
  }
}

test('workshop report is read-only evidence and rejects ownership or mutation drift', () => {
  assert.equal(parseWorkshopReport(report).packages[0].correlations.length, 1)
  assert.throws(() => parseWorkshopReport({ ...report, mutation: 'UNSUBSCRIBE' }))
  assert.throws(() =>
    parseWorkshopReport({ ...report, packages: [{ ...pkg, ownership: 'GRANTED' }] })
  )
  assert.throws(() =>
    parseWorkshopReport({ ...report, packages: [{ ...pkg, workshopId: '../x' }] })
  )
  assert.match(workshopStatusLabel('AMBIGUOUS_PACKAGE_NAME'), /判断できません/)
})

test('workshop UI states Steam-managed read-only boundary', () => {
  const panel = readFileSync(
    new URL('../../src/renderer/src/components/WorkshopPanel.tsx', import.meta.url),
    'utf8'
  )
  assert.match(panel, /購読・解除・変更・削除を一切行いません/)
  assert.match(panel, /所有関係の証明ではありません/)
})

test('Workshop management is user-mediated and page URLs are the exact official item page', () => {
  assert.throws(() => parseWorkshopReport({ ...report, management: { ...report.management, mode: 'PROGRAMMATIC_SUPPORTED' } }))
  assert.throws(() => parseWorkshopReport({ ...report, packages: [{ ...pkg, pageUrl: 'https://evil.example/?id=123' }] }))
  assert.throws(() => parseWorkshopReport({ ...report, packages: [{ ...pkg, pageUrl: 'https://steamcommunity.com/sharedfiles/filedetails/?id=999' }] }))
  const panel = readFileSync(new URL('../../src/renderer/src/components/WorkshopPanel.tsx', import.meta.url), 'utf8')
  assert.match(panel, /USER_MEDIATED_ONLY/)
  assert.match(panel, /PalGuardは購読・購読解除を行わず/)
})
