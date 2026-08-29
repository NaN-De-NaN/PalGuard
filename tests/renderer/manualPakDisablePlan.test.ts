import assert from 'node:assert/strict'
import test from 'node:test'
import type { InventoryItem, ScanResult } from '../../src/renderer/src/diagnosticPresenter.ts'
import { createManualPakDisablePlan } from '../../src/renderer/src/manualPakDisablePlan.ts'

function item(overrides: Partial<InventoryItem> = {}): InventoryItem {
  return {
    id: 'cool-mod',
    technologyCandidate: 'manual-pak',
    relativePath: 'Pal\\Content\\Paks\\CoolMod.pak',
    kind: 'pak',
    validationState: 'observed',
    evidenceSummary: 'observed',
    diagnostics: [],
    ...overrides
  }
}

function result(
  items: readonly InventoryItem[] = [item()],
  observations: ScanResult['observations'] = [
    {
      id: 'observation-cool-mod',
      relativePath: 'Pal\\Content\\Paks\\CoolMod.pak',
      kind: 'file',
      status: 'observed',
      area: 'content-paks',
      byteSize: 42
    }
  ],
  overrides: Partial<ScanResult> = {}
): ScanResult {
  return {
    version: 'test',
    target: 'steam-client',
    complete: true,
    observations,
    diagnostics: [],
    limits: { maxObservations: 128, observationsReturned: observations.length },
    inventory: {
      complete: true,
      items,
      diagnostics: [],
      detectors: [],
      relationships: []
    },
    ...overrides
  }
}

function blockerCodes(plan: ReturnType<typeof createManualPakDisablePlan>): readonly string[] {
  return plan.blockers.map((blocker) => blocker.code)
}

test('creates a read-only rename preview for one observed Manual PAK', () => {
  const plan = createManualPakDisablePlan(result(), 'cool-mod')

  assert.equal(plan.previewStatus, 'ready')
  assert.equal(plan.applyAuthorized, false)
  assert.deepEqual(plan.operations, [
    {
      kind: 'RENAME',
      fromRef: 'Pal\\Content\\Paks\\CoolMod.pak',
      toRef: 'Pal\\Content\\Paks\\CoolMod.pak.disabled'
    }
  ])
  assert.deepEqual(plan.affectedTargets, [
    'Pal\\Content\\Paks\\CoolMod.pak',
    'Pal\\Content\\Paks\\CoolMod.pak.disabled'
  ])
  assert.deepEqual(plan.backupCandidateRefs, ['Pal\\Content\\Paks\\CoolMod.pak'])
  assert.deepEqual(plan.expectedPostState, {
    source: 'absent',
    destination: 'present',
    runtimeState: 'unverified',
    ownership: 'unverified'
  })
})

test('blocks a destination collision without suggesting overwrite', () => {
  const plan = createManualPakDisablePlan(
    result(undefined, [
      {
        id: 'source',
        relativePath: 'Pal\\Content\\Paks\\CoolMod.pak',
        kind: 'file',
        status: 'observed',
        area: 'content-paks',
        byteSize: 42
      },
      {
        id: 'destination',
        relativePath: 'Pal\\Content\\Paks\\CoolMod.pak.disabled',
        kind: 'file',
        status: 'observed',
        area: 'content-paks',
        byteSize: 42
      }
    ]),
    'cool-mod'
  )

  assert.equal(plan.previewStatus, 'blocked')
  assert.deepEqual(blockerCodes(plan), ['PLAN_DESTINATION_ALREADY_OBSERVED'])
  assert.deepEqual(plan.operations, [])
})

test('blocks incomplete scan or incomplete inventory', () => {
  const incompleteScan = createManualPakDisablePlan(result(undefined, undefined, { complete: false }), 'cool-mod')
  const incompleteInventory = createManualPakDisablePlan(
    result(undefined, undefined, { inventory: { ...result().inventory, complete: false } }),
    'cool-mod'
  )

  assert.deepEqual(blockerCodes(incompleteScan), ['PLAN_SCAN_INCOMPLETE'])
  assert.deepEqual(blockerCodes(incompleteInventory), ['PLAN_SCAN_INCOMPLETE'])
  assert.deepEqual(incompleteScan.operations, [])
})

test('blocks unsupported, already-disabled, and Pal-Windows items', () => {
  const unsupported = createManualPakDisablePlan(
    result([item({ technologyCandidate: 'logic-mod' })]),
    'cool-mod'
  )
  const disabled = createManualPakDisablePlan(
    result([item({ relativePath: 'Pal\\Content\\Paks\\CoolMod.pak.disabled' })]),
    'cool-mod'
  )
  const official = createManualPakDisablePlan(
    result([item({ relativePath: 'Pal\\Content\\Paks\\Pal-Windows.pak' })]),
    'cool-mod'
  )

  assert.deepEqual(blockerCodes(unsupported), ['PLAN_UNSUPPORTED_ITEM'])
  assert.deepEqual(blockerCodes(disabled), ['PLAN_ITEM_ALREADY_DISABLED'])
  assert.deepEqual(blockerCodes(official), ['PLAN_PAL_WINDOWS_EXCLUDED'])
  assert.deepEqual(unsupported.operations, [])
  assert.deepEqual(disabled.operations, [])
  assert.deepEqual(official.operations, [])
})

test('blocks unsafe relative locators', () => {
  for (const relativePath of ['..\\CoolMod.pak', 'C:\\CoolMod.pak', '\\CoolMod.pak', '\\\\server\\share\\CoolMod.pak']) {
    const plan = createManualPakDisablePlan(result([item({ relativePath })]), 'cool-mod')
    assert.equal(plan.previewStatus, 'blocked', relativePath)
    assert.deepEqual(blockerCodes(plan), ['PLAN_UNSAFE_RELATIVE_LOCATOR'], relativePath)
    assert.deepEqual(plan.operations, [], relativePath)
  }
})

test('requires an observed source correlation', () => {
  const plan = createManualPakDisablePlan(result(undefined, []), 'cool-mod')

  assert.equal(plan.previewStatus, 'blocked')
  assert.deepEqual(blockerCodes(plan), ['PLAN_SOURCE_NOT_OBSERVED'])
  assert.deepEqual(plan.operations, [])
})

test('uses case-insensitive relative comparison for destination collision', () => {
  const plan = createManualPakDisablePlan(
    result(undefined, [
      {
        id: 'source',
        relativePath: 'Pal\\Content\\Paks\\CoolMod.PAK',
        kind: 'file',
        status: 'observed',
        area: 'content-paks',
        byteSize: 42
      },
      {
        id: 'destination',
        relativePath: 'pal/content/paks/coolmod.pak.DISABLED',
        kind: 'file',
        status: 'observed',
        area: 'content-paks',
        byteSize: 42
      }
    ]),
    'cool-mod'
  )

  assert.equal(plan.previewStatus, 'blocked')
  assert.deepEqual(blockerCodes(plan), ['PLAN_DESTINATION_ALREADY_OBSERVED'])
})

test('resolves only the selected inventory item', () => {
  const plan = createManualPakDisablePlan(result([item(), item({ id: 'other-mod', relativePath: 'Other.pak' })]), 'other-mod')

  assert.equal(plan.sourceItemId, 'other-mod')
  assert.equal(plan.previewStatus, 'blocked')
  assert.deepEqual(plan.operations, [])
  assert.deepEqual(blockerCodes(plan), ['PLAN_SOURCE_NOT_OBSERVED'])
})
