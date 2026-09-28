import type { InventoryResult, RelationshipEvidence } from './diagnosticPresenter'

export interface LoadOrderConstraint {
  readonly id: string
  readonly beforeRef: string
  readonly afterRef: string
  readonly relationshipId: string
  readonly evidenceSummary: string
}

export interface LoadOrderAnalysis {
  readonly currentOrderStatus: 'not-observed'
  readonly hardConstraints: readonly LoadOrderConstraint[]
  readonly unresolvedRelationshipIds: readonly string[]
  readonly orderCandidate: readonly string[]
  readonly multipleValidOrders: boolean
  readonly diagnostics: readonly string[]
}

function compareConstraints(left: LoadOrderConstraint, right: LoadOrderConstraint): number {
  return (
    left.beforeRef.localeCompare(right.beforeRef) ||
    left.afterRef.localeCompare(right.afterRef) ||
    left.relationshipId.localeCompare(right.relationshipId)
  )
}

function directionalRefs(relationship: RelationshipEvidence): {
  readonly beforeRef: string
  readonly afterRef: string
} | undefined {
  if (relationship.relation === 'LOAD_ORDER_BEFORE') {
    return { beforeRef: relationship.sourceRef, afterRef: relationship.targetRef }
  }
  if (relationship.relation === 'LOAD_ORDER_AFTER') {
    return { beforeRef: relationship.targetRef, afterRef: relationship.sourceRef }
  }
  return undefined
}

export function analyzeLoadOrder(
  inventory: Pick<InventoryResult, 'items' | 'relationships'>
): LoadOrderAnalysis {
  const itemIds = new Set(inventory.items.map((item) => item.id))
  const hardConstraints: LoadOrderConstraint[] = []
  const unresolvedRelationshipIds: string[] = []

  for (const relationship of inventory.relationships) {
    const refs = directionalRefs(relationship)
    const isHardConstraint =
      refs !== undefined &&
      relationship.status === 'observed' &&
      itemIds.has(refs.beforeRef) &&
      itemIds.has(refs.afterRef)

    if (isHardConstraint) {
      hardConstraints.push({
        id: `${refs.beforeRef}->${refs.afterRef}`,
        beforeRef: refs.beforeRef,
        afterRef: refs.afterRef,
        relationshipId: relationship.id,
        evidenceSummary: relationship.evidenceSummary
      })
    } else {
      unresolvedRelationshipIds.push(relationship.id)
    }
  }

  const sortedConstraints = hardConstraints.sort(compareConstraints)
  const nodes = new Set<string>()
  const outgoing = new Map<string, Set<string>>()
  const indegree = new Map<string, number>()

  for (const constraint of sortedConstraints) {
    nodes.add(constraint.beforeRef)
    nodes.add(constraint.afterRef)
    if (!outgoing.has(constraint.beforeRef)) outgoing.set(constraint.beforeRef, new Set())
    if (!outgoing.has(constraint.afterRef)) outgoing.set(constraint.afterRef, new Set())
    if (!indegree.has(constraint.beforeRef)) indegree.set(constraint.beforeRef, 0)
    if (!indegree.has(constraint.afterRef)) indegree.set(constraint.afterRef, 0)

    const successors = outgoing.get(constraint.beforeRef)
    if (successors !== undefined && !successors.has(constraint.afterRef)) {
      successors.add(constraint.afterRef)
      indegree.set(constraint.afterRef, (indegree.get(constraint.afterRef) ?? 0) + 1)
    }
  }

  const candidate: string[] = []
  const ready = [...nodes].filter((node) => indegree.get(node) === 0).sort()
  let multipleValidOrders = false

  while (ready.length > 0) {
    if (ready.length > 1) multipleValidOrders = true
    const current = ready.shift()
    if (current === undefined) break
    candidate.push(current)

    for (const successor of outgoing.get(current) ?? []) {
      const nextIndegree = (indegree.get(successor) ?? 0) - 1
      indegree.set(successor, nextIndegree)
      if (nextIndegree === 0) {
        ready.push(successor)
        ready.sort()
      }
    }
  }

  const hasCycle = candidate.length !== nodes.size
  return {
    currentOrderStatus: 'not-observed',
    hardConstraints: sortedConstraints,
    unresolvedRelationshipIds: [...new Set(unresolvedRelationshipIds)].sort(),
    orderCandidate: hasCycle ? [] : candidate,
    multipleValidOrders: hasCycle ? false : multipleValidOrders,
    diagnostics: hasCycle ? ['ORDER_CONSTRAINT_CYCLE', 'AUTO_RECOMMENDATION_BLOCKED'] : []
  }
}

/** One slot of a hypothetical order and the inventory refs it stands for. */
export interface WhatIfEntry {
  readonly key: string
  readonly refs: readonly string[]
}

export interface WhatIfResult {
  readonly satisfied: readonly LoadOrderConstraint[]
  readonly violations: readonly LoadOrderConstraint[]
  /** Constraints whose endpoints are not both in the hypothetical order. */
  readonly notEvaluated: readonly LoadOrderConstraint[]
  readonly cycle: boolean
  readonly unresolvedRelationshipIds: readonly string[]
  readonly multipleValidOrders: boolean
  readonly hardConstraintCount: number
  /** Always false: a simulation is never write authority. */
  readonly writeAuthority: false
}

/**
 * Evaluate a user-arranged, in-memory order against the existing hard
 * constraints. It reuses `analyzeLoadOrder` semantics: only observed
 * LOAD_ORDER_BEFORE / LOAD_ORDER_AFTER evidence is a hard constraint, cycles
 * block any recommendation, and unresolved relations stay unresolved.
 */
export function simulateLoadOrder(
  inventory: Pick<InventoryResult, 'items' | 'relationships'>,
  order: readonly WhatIfEntry[]
): WhatIfResult {
  const analysis = analyzeLoadOrder(inventory)
  const position = new Map<string, number>()
  order.forEach((entry, index) => {
    for (const ref of entry.refs) if (!position.has(ref)) position.set(ref, index)
  })
  const satisfied: LoadOrderConstraint[] = []
  const violations: LoadOrderConstraint[] = []
  const notEvaluated: LoadOrderConstraint[] = []
  for (const constraint of analysis.hardConstraints) {
    const before = position.get(constraint.beforeRef)
    const after = position.get(constraint.afterRef)
    if (before === undefined || after === undefined) notEvaluated.push(constraint)
    else if (before < after) satisfied.push(constraint)
    else violations.push(constraint)
  }
  const cycle = analysis.diagnostics.includes('ORDER_CONSTRAINT_CYCLE')
  return {
    satisfied,
    violations,
    notEvaluated,
    cycle,
    unresolvedRelationshipIds: analysis.unresolvedRelationshipIds,
    multipleValidOrders: cycle ? false : analysis.multipleValidOrders || analysis.hardConstraints.length === 0,
    hardConstraintCount: analysis.hardConstraints.length,
    writeAuthority: false
  }
}

/** Inventory refs that belong to one UE4SS mod folder name. */
export function refsForModName(inventory: Pick<InventoryResult, 'items'>, name: string): readonly string[] {
  const needle = `\\mods\\${name.toLowerCase()}\\`
  return inventory.items
    .filter((item) => (item.relativePath.replace(/\//g, '\\').toLowerCase() + '\\').includes(needle))
    .map((item) => item.id)
}
