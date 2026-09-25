import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import {
  currentProfileEntries,
  parseProfilePlan,
  profileReasonLabel
} from '../../src/renderer/src/profileContract.ts'

const basePlan = {
  status: 'READY_FOR_PREVIEW',
  profileId: 'profile-1',
  profileName: '通常',
  blockers: [],
  changes: [
    {
      slotRef: 'Pal\\Content\\Paks\\A_P.pak',
      technology: 'manual-pak',
      itemId: 'manual-pak:a',
      currentState: 'enabled',
      desiredState: 'disabled',
      operation: 'MANUAL_PAK_DISABLE',
      currentRef: 'Pal\\Content\\Paks\\A_P.pak',
      resultRef: 'Pal\\Content\\Paks\\A_P.pak.disabled',
      backupTarget: 'Pal\\Content\\Paks\\A_P.pak',
      blockers: [],
      warnings: []
    }
  ],
  unchangedCount: 0,
  unlistedRefs: [],
  backupTargets: ['Pal\\Content\\Paks\\A_P.pak'],
  diagnostics: {
    dependencyObserved: 0,
    missingPrerequisites: [],
    conflictCandidates: [],
    unresolvedRelations: []
  },
  loadOrder: {
    currentOrder: 'NOT_OBSERVED',
    mutation: 'UNSUPPORTED_IN_1_0',
    recommendation: 'HARD_CONSTRAINTS_ONLY'
  },
  handoff: {
    manualPakBatchEnable: [],
    manualPakBatchDisable: ['manual-pak:a'],
    logicModToggles: []
  },
  applyAuthority: 'NONE_USE_EXISTING_PREVIEW_AND_APPROVAL'
}

test('profile plan parser accepts preview-only plans and rejects authority drift', () => {
  assert.equal(parseProfilePlan(basePlan).changes[0].operation, 'MANUAL_PAK_DISABLE')
  assert.throws(() => parseProfilePlan({ ...basePlan, applyAuthority: 'APPLY' }))
  assert.throws(() =>
    parseProfilePlan({ ...basePlan, loadOrder: { ...basePlan.loadOrder, mutation: 'SUPPORTED' } })
  )
  assert.throws(() =>
    parseProfilePlan({
      ...basePlan,
      changes: [{ ...basePlan.changes[0], blockers: ['STATE_COLLISION'] }]
    })
  )
  assert.throws(() => parseProfilePlan({ ...basePlan, extra: 1 }))
})

test('current entries never guess a desired state for colliding slots', () => {
  const entries = currentProfileEntries([
    { technologyCandidate: 'manual-pak', relativePath: 'Pal\\Content\\Paks\\A_P.pak', kind: 'pak' },
    {
      technologyCandidate: 'manual-pak',
      relativePath: 'Pal\\Content\\Paks\\B_P.pak.disabled',
      kind: 'pak'
    },
    { technologyCandidate: 'manual-pak', relativePath: 'Pal\\Content\\Paks\\C_P.pak', kind: 'pak' },
    {
      technologyCandidate: 'manual-pak',
      relativePath: 'Pal\\Content\\Paks\\C_P.pak.disabled',
      kind: 'pak'
    },
    {
      technologyCandidate: 'logic-mod',
      relativePath: 'Pal\\Content\\Paks\\LogicMods',
      kind: 'directory'
    },
    { technologyCandidate: 'lua', relativePath: 'x\\main.lua', kind: 'file' }
  ])
  assert.deepEqual(
    entries.map((entry) => [entry.slotRef, entry.desired]),
    [
      ['Pal\\Content\\Paks\\A_P.pak', 'enabled'],
      ['Pal\\Content\\Paks\\B_P.pak', 'disabled']
    ]
  )
  assert.match(profileReasonLabel('CONFLICT_CANDIDATE_UNRESOLVED:x'), /決めません/)
})

test('profile UI states that plans do not change files and load order is unsupported', () => {
  const panel = readFileSync(
    new URL('../../src/renderer/src/components/ProfilePanel.tsx', import.meta.url),
    'utf8'
  )
  assert.match(panel, /プロファイル自体はファイルを変更しません/)
  assert.match(panel, /1\.0では未対応/)
  assert.match(panel, /反映だけでは何も変更されません/)
})

test('blocked profile plans cannot carry hand-offs or backup targets', () => {
  assert.throws(() =>
    parseProfilePlan({ ...basePlan, status: 'BLOCKED', blockers: ['INVENTORY_INCOMPLETE'] })
  )
  assert.throws(() =>
    parseProfilePlan({ ...basePlan, blockers: ['WHOLE_MOD_STATE_UNAVAILABLE:X'] })
  )
  const blocked = parseProfilePlan({
    ...basePlan,
    status: 'BLOCKED',
    blockers: ['WHOLE_MOD_STATE_UNAVAILABLE:BUNDLE_RECORD_CORRUPT'],
    backupTargets: [],
    handoff: { manualPakBatchEnable: [], manualPakBatchDisable: [], logicModToggles: [] }
  })
  assert.equal(blocked.status, 'BLOCKED')
  assert.match(profileReasonLabel('WHOLE_MOD_STATE_UNAVAILABLE:X'), /停止/)
  const panel = readFileSync(
    new URL('../../src/renderer/src/components/ProfilePanel.tsx', import.meta.url),
    'utf8'
  )
  assert.match(panel, /plan\.status === 'READY_FOR_PREVIEW' && plan\.blockers\.length === 0/)
})
