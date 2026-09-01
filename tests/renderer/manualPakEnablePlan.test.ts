import assert from 'node:assert/strict'
import test from 'node:test'
import type {
  InventoryItem,
  Observation,
  ScanResult
} from '../../src/renderer/src/diagnosticPresenter.ts'
import { createManualPakEnablePlan } from '../../src/renderer/src/manualPakEnablePlan.ts'

function item(
  overrides: Partial<
    Pick<InventoryItem, 'id' | 'relativePath' | 'technologyCandidate' | 'kind'>
  > = {}
): InventoryItem {
  return {
    id: overrides.id ?? 'manual-pak:pal\\content\\paks\\CoolMod.pak.disabled',
    relativePath: overrides.relativePath ?? 'Pal\\Content\\Paks\\CoolMod.pak.disabled',
    technologyCandidate: overrides.technologyCandidate ?? 'manual-pak',
    kind: overrides.kind ?? 'file',
    validationState: 'candidate' as const,
    evidenceSummary: 'synthetic observed',
    diagnostics: []
  }
}

function result(
  items: readonly InventoryItem[] = [item()],
  observations: readonly Pick<Observation, 'relativePath' | 'status'>[] = [
    { relativePath: 'Pal\\Content\\Paks\\CoolMod.pak.disabled', status: 'observed' }
  ],
  complete = true,
  inventoryComplete = true
): ScanResult {
  return {
    version: 'test',
    target: 'C:\\Palworld',
    complete,
    inventory: {
      complete: inventoryComplete,
      items,
      diagnostics: [],
      detectors: [],
      relationships: []
    },
    observations: observations.map((observation, index) => ({
      id: `obs-${index}`,
      relativePath: observation.relativePath,
      kind: 'file',
      status: observation.status,
      area: 'paks',
      byteSize: 1
    })),
    diagnostics: [],
    limits: { maxObservations: 100, observationsReturned: observations.length }
  }
}

test('root-level disabled pak produces an enable preview', () => {
  const plan = createManualPakEnablePlan(result(), item().id)
  assert.equal(plan.previewStatus, 'ready')
  assert.equal(plan.kind, 'MANUAL_PAK_ENABLE_RENAME_PREVIEW')
  assert.equal(plan.applyAuthorized, false)
  assert.deepEqual(plan.operations[0], {
    kind: 'RENAME',
    fromRef: 'Pal\\Content\\Paks\\CoolMod.pak.disabled',
    toRef: 'Pal\\Content\\Paks\\CoolMod.pak'
  })
})

for (const [name, overrides] of [
  ['official pak', { relativePath: 'Pal\\Content\\Paks\\Pal-Windows.pak.disabled' }],
  ['nested pak', { relativePath: 'Pal\\Content\\Paks\\Nested\\CoolMod.pak.disabled' }],
  ['active pak', { relativePath: 'Pal\\Content\\Paks\\CoolMod.pak' }],
  ['wrong technology', { technologyCandidate: 'logic-mod' }]
] as const) {
  test(`${name} is blocked`, () => {
    const candidate = item(overrides)
    const observations =
      name === 'nested pak'
        ? [{ relativePath: candidate.relativePath, status: 'observed' as const }]
        : undefined
    const plan = createManualPakEnablePlan(
      result([candidate], observations ?? undefined),
      candidate.id
    )
    assert.equal(plan.previewStatus, 'blocked')
    assert.ok(plan.blockers.length > 0)
  })
}

test('incomplete evidence and an existing destination block enable', () => {
  const candidate = item()
  const plan = createManualPakEnablePlan(
    result(
      [candidate],
      [
        { relativePath: candidate.relativePath, status: 'observed' as const },
        { relativePath: 'Pal\\Content\\Paks\\CoolMod.pak', status: 'observed' as const }
      ],
      false,
      true
    ),
    candidate.id
  )
  assert.equal(plan.previewStatus, 'blocked')
  assert.deepEqual(
    plan.blockers.map((entry) => entry.code),
    ['PLAN_SCAN_INCOMPLETE', 'PLAN_DESTINATION_ALREADY_OBSERVED']
  )
})

test('non-file source is blocked', () => {
  const candidate = item({
    id: 'directory',
    relativePath: 'Pal\\Content\\Paks\\CoolMod.pak.disabled',
    kind: 'directory'
  })
  const plan = createManualPakEnablePlan(result([candidate]), candidate.id)
  assert.equal(plan.previewStatus, 'blocked')
  assert.ok(plan.blockers.some((entry) => entry.code === 'PLAN_SOURCE_NOT_REGULAR_FILE'))
  assert.deepEqual(plan.operations, [])
})
