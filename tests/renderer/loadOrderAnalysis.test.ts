import assert from 'node:assert/strict'
import test from 'node:test'
import { analyzeLoadOrder } from '../../src/renderer/src/loadOrderAnalysis.ts'
import type { InventoryItem, InventoryResult, RelationshipEvidence } from '../../src/renderer/src/diagnosticPresenter.ts'

function item(id: string): InventoryItem {
  return {
    id,
    technologyCandidate: 'unknown',
    relativePath: `${id}.pak`,
    kind: 'pak',
    validationState: 'observed',
    evidenceSummary: 'observed',
    diagnostics: []
  }
}

function relationship(overrides: Partial<RelationshipEvidence> = {}): RelationshipEvidence {
  return {
    id: 'relationship-1',
    relation: 'LOAD_ORDER_AFTER',
    sourceRef: 'A',
    targetRef: 'B',
    status: 'observed',
    evidenceSummary: 'observed relationship',
    diagnostics: [],
    ...overrides
  }
}

function inventory(
  ids: readonly string[],
  relationships: readonly RelationshipEvidence[]
): InventoryResult {
  return {
    complete: true,
    items: ids.map(item),
    diagnostics: [],
    detectors: [],
    relationships
  }
}

test('turns explicit LOAD_ORDER_AFTER evidence into target-before-source', () => {
  const analysis = analyzeLoadOrder(inventory(['A', 'B'], [relationship()]))

  assert.deepEqual(analysis.hardConstraints, [
    {
      id: 'B->A',
      beforeRef: 'B',
      afterRef: 'A',
      relationshipId: 'relationship-1',
      evidenceSummary: 'observed relationship'
    }
  ])
  assert.deepEqual(analysis.orderCandidate, ['B', 'A'])
  assert.deepEqual(analysis.unresolvedRelationshipIds, [])
  assert.equal(analysis.currentOrderStatus, 'not-observed')
})

test('does not turn generic REQUIRES evidence into a load-order constraint', () => {
  const analysis = analyzeLoadOrder(
    inventory(['A', 'B'], [relationship({ relation: 'REQUIRES' })])
  )

  assert.deepEqual(analysis.hardConstraints, [])
  assert.deepEqual(analysis.orderCandidate, [])
  assert.deepEqual(analysis.unresolvedRelationshipIds, ['relationship-1'])
  assert.equal(analysis.currentOrderStatus, 'not-observed')
  assert.deepEqual(analysis.diagnostics, [])
})

test('keeps PalSchema-style locator prerequisites unresolved', () => {
  const analysis = analyzeLoadOrder(
    inventory(
      ['palschema:item'],
      [relationship({ sourceRef: 'palschema:item', targetRef: 'MemberVariableLayout.ini' })]
    )
  )

  assert.deepEqual(analysis.hardConstraints, [])
  assert.deepEqual(analysis.unresolvedRelationshipIds, ['relationship-1'])
  assert.deepEqual(analysis.orderCandidate, [])
})

test('keeps missing prerequisites and overlap evidence unresolved', () => {
  const analysis = analyzeLoadOrder(
    inventory(
      ['A', 'B'],
      [
        relationship({ id: 'missing', status: 'missing', targetRef: 'B' }),
        relationship({ id: 'overlap', relation: 'OVERLAP_CANDIDATE' })
      ]
    )
  )

  assert.deepEqual(analysis.hardConstraints, [])
  assert.deepEqual(analysis.unresolvedRelationshipIds, ['missing', 'overlap'])
  assert.deepEqual(analysis.orderCandidate, [])
})

test('sorts a constrained chain and excludes unrelated items', () => {
  const analysis = analyzeLoadOrder(
    inventory(
      ['A', 'B', 'C', 'D'],
      [
        relationship({ id: 'a-requires-b', sourceRef: 'A', targetRef: 'B' }),
        relationship({ id: 'b-requires-c', sourceRef: 'B', targetRef: 'C' })
      ]
    )
  )

  assert.deepEqual(analysis.orderCandidate, ['C', 'B', 'A'])
  assert.equal(analysis.multipleValidOrders, false)
  assert.deepEqual(analysis.orderCandidate.includes('D'), false)
})

test('marks independent constrained components as having multiple valid orders', () => {
  const analysis = analyzeLoadOrder(
    inventory(
      ['A', 'B', 'C', 'D'],
      [
        relationship({ id: 'a-requires-b', sourceRef: 'A', targetRef: 'B' }),
        relationship({ id: 'c-requires-d', sourceRef: 'C', targetRef: 'D' })
      ]
    )
  )

  assert.deepEqual(analysis.orderCandidate, ['B', 'A', 'D', 'C'])
  assert.equal(analysis.multipleValidOrders, true)
})

test('blocks a cyclic hard-constraint graph', () => {
  const analysis = analyzeLoadOrder(
    inventory(
      ['A', 'B'],
      [
        relationship({ id: 'a-requires-b', sourceRef: 'A', targetRef: 'B' }),
        relationship({ id: 'b-requires-a', sourceRef: 'B', targetRef: 'A' })
      ]
    )
  )

  assert.deepEqual(analysis.orderCandidate, [])
  assert.equal(analysis.multipleValidOrders, false)
  assert.deepEqual(analysis.diagnostics, ['ORDER_CONSTRAINT_CYCLE', 'AUTO_RECOMMENDATION_BLOCKED'])
})
