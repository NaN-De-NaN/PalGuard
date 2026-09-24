import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { logicModBundleBlockerLabel, parseLogicModBundlePlan } from '../../src/renderer/src/logicModBundleContract.ts'

const appSource = readFileSync(new URL('../../src/renderer/src/App.tsx', import.meta.url), 'utf8')

function appSection(startMarker: string, endMarker: string): string {
  const start = appSource.indexOf(startMarker)
  const end = appSource.indexOf(endMarker, start)
  assert.notEqual(start, -1, `Missing App.tsx section: ${startMarker}`)
  assert.notEqual(end, -1, `Missing App.tsx section end: ${endMarker}`)
  return appSource.slice(start, end)
}

const anchor = {
  itemId: 'logic-mod:example',
  relativePath: 'Pal\\Content\\Paks\\LogicMods\\Example.pak',
  componentKind: 'logic-mod',
  enabledState: 'enabled',
  managedAuthority: 'PALGUARD_MANAGED_EXACT_PROVENANCE',
  mutationAuthority: 'PAK_COMPONENT_ONLY'
}

const plan = {
  status: 'BLOCKED',
  anchor,
  luaCandidates: [{
    component: { ...anchor, itemId: 'lua:example', relativePath: 'Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua', componentKind: 'lua', enabledState: 'not-applicable', managedAuthority: 'NOT_GRANTED', mutationAuthority: 'NOT_GRANTED' },
    relationship: 'SAME_NAME_BUNDLE_CANDIDATE',
    evidence: 'name and layout candidate'
  }],
  nativeCandidates: [],
  unresolvedReasons: ['COMPANION_AUTHORITY_NOT_GRANTED'],
  affectedCandidateRefs: [anchor.relativePath, 'Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\Scripts\\main.lua'],
  applyAvailable: false
} as const

test('accepts exact anchor candidate plan with Apply unavailable', () => {
  assert.deepEqual(parseLogicModBundlePlan(plan, anchor.itemId), plan)
})

test('fails closed for malformed, wrong-anchor, or Apply-enabled plan', () => {
  assert.throws(() => parseLogicModBundlePlan({ ...plan, applyAvailable: true }, anchor.itemId))
  assert.throws(() => parseLogicModBundlePlan(plan, 'logic-mod:other'))
  assert.throws(() => parseLogicModBundlePlan({ ...plan, nativeCandidates: [{}] }, anchor.itemId))
})

test('presents backend blockers in plain Japanese', () => {
  assert.equal(logicModBundleBlockerLabel('COMPANION_AUTHORITY_NOT_GRANTED'), 'companionの管理権限がありません。')
  assert.equal(logicModBundleBlockerLabel('UNKNOWN_BLOCKER'), '構成を確認できない理由があります。')
})

test('invalidates prior bundle assessments when the selected root changes', () => {
  const chooseRoot = appSection('const chooseRoot = async', 'const scan = async')
  assert.match(chooseRoot, /invalidateLogicModBundleAssessments\(\)/)
})

test('invalidates prior bundle assessments after a successful rescan', () => {
  const scan = appSection('const scan = async', 'const checkPrerequisiteReleaseMetadata')
  assert.match(
    scan,
    /await invoke<ScanResult>\('scan_steam_client',[\s\S]*?invalidateLogicModBundleAssessments\(\)/
  )
})

test('clears old state and ignores assessment responses from before invalidation', () => {
  const invalidator = appSection(
    'const invalidateLogicModBundleAssessments',
    'const [logicModUpdateRecoveryState'
  )
  const bundleCard = appSection(
    '<section className="logic-mod-bundle-preview"',
    '<div className="logic-mod-action-groups">'
  )
  assert.match(invalidator, /logicModBundleGeneration\.current\s*\+=\s*1/)
  assert.match(invalidator, /setLogicModBundleStates\(new Map\(\)\)/)
  assert.match(bundleCard, /const requestGeneration = logicModBundleGeneration\.current/)
  assert.equal((bundleCard.match(/requestGeneration !== logicModBundleGeneration\.current/g) ?? []).length, 2)
})

test('rechecks bundle assessment by invoking the backend on every button press', () => {
  const bundleCard = appSection(
    '<section className="logic-mod-bundle-preview"',
    '<div className="logic-mod-action-groups">'
  )
  assert.match(bundleCard, /void invoke<unknown>\('assess_logic_mod_bundle'/)
  assert.match(bundleCard, /request: \{ candidateRoot, selectedItemId: item\.id \}/)
})
