import type { InventoryItem, Observation, ScanResult } from './diagnosticPresenter'

export interface ManualPakPlanOperation {
  readonly kind: 'RENAME'
  readonly fromRef: string
  readonly toRef: string
}

export interface ManualPakPlanBlocker {
  readonly code: string
  readonly summary: string
}

export interface ManualPakDisablePlan {
  readonly version: 'palguard.manual-pak-disable-plan.v1'
  readonly kind: 'MANUAL_PAK_DISABLE_RENAME_PREVIEW'
  readonly previewStatus: 'ready' | 'blocked'
  readonly applyAuthorized: false
  readonly sourceItemId: string | null
  readonly currentState: {
    readonly sourceRef: string | null
    readonly observation: 'observed' | 'unverified'
  }
  readonly desiredState: {
    readonly destinationRef: string | null
    readonly runtimeState: 'unverified'
  }
  readonly operations: readonly ManualPakPlanOperation[]
  readonly affectedTargets: readonly string[]
  readonly backupCandidateRefs: readonly string[]
  readonly expectedPostState: {
    readonly source: 'absent' | 'unverified'
    readonly destination: 'present' | 'unverified'
    readonly runtimeState: 'unverified'
    readonly ownership: 'unverified'
  }
  readonly blockers: readonly ManualPakPlanBlocker[]
}

const PLAN_VERSION = 'palguard.manual-pak-disable-plan.v1' as const
const PLAN_KIND = 'MANUAL_PAK_DISABLE_RENAME_PREVIEW' as const

function blockedPlan(
  sourceItemId: string | null,
  blockers: readonly ManualPakPlanBlocker[],
  sourceRef: string | null = null,
  destinationRef: string | null = null
): ManualPakDisablePlan {
  const affectedTargets =
    sourceRef === null || destinationRef === null ? [] : [sourceRef, destinationRef]
  return {
    version: PLAN_VERSION,
    kind: PLAN_KIND,
    previewStatus: 'blocked',
    applyAuthorized: false,
    sourceItemId,
    currentState: {
      sourceRef,
      observation: 'unverified'
    },
    desiredState: {
      destinationRef,
      runtimeState: 'unverified'
    },
    operations: [],
    affectedTargets,
    backupCandidateRefs: sourceRef === null ? [] : [sourceRef],
    expectedPostState: {
      source: 'unverified',
      destination: 'unverified',
      runtimeState: 'unverified',
      ownership: 'unverified'
    },
    blockers
  }
}

function readyPlan(sourceItemId: string, sourceRef: string, destinationRef: string): ManualPakDisablePlan {
  return {
    version: PLAN_VERSION,
    kind: PLAN_KIND,
    previewStatus: 'ready',
    applyAuthorized: false,
    sourceItemId,
    currentState: {
      sourceRef,
      observation: 'observed'
    },
    desiredState: {
      destinationRef,
      runtimeState: 'unverified'
    },
    operations: [{ kind: 'RENAME', fromRef: sourceRef, toRef: destinationRef }],
    affectedTargets: [sourceRef, destinationRef],
    backupCandidateRefs: [sourceRef],
    expectedPostState: {
      source: 'absent',
      destination: 'present',
      runtimeState: 'unverified',
      ownership: 'unverified'
    },
    blockers: []
  }
}

function normalizeRelativePath(value: string): string {
  return value.replaceAll('/', '\\').toLocaleLowerCase()
}

function isSafeRelativeLocator(value: string): boolean {
  if (value.length === 0 || value.startsWith('/') || value.startsWith('\\') || value.includes(':')) {
    return false
  }
  const segments = value.split(/[\\/]/)
  return segments.every((segment) => segment.length > 0 && segment !== '.' && segment !== '..')
}

function basename(relativePath: string): string {
  const segments = relativePath.split(/[\\/]/)
  return segments[segments.length - 1] ?? ''
}

function blocker(code: string, summary: string): ManualPakPlanBlocker {
  return { code, summary }
}

function observedSource(observations: readonly Observation[], sourceRef: string): Observation | undefined {
  const normalizedSource = normalizeRelativePath(sourceRef)
  return observations.find((observation) => normalizeRelativePath(observation.relativePath) === normalizedSource)
}

function hasObservedDestination(observations: readonly Observation[], destinationRef: string): boolean {
  const normalizedDestination = normalizeRelativePath(destinationRef)
  return observations.some(
    (observation) => normalizeRelativePath(observation.relativePath) === normalizedDestination
  )
}

function unsupportedItemPlan(item: InventoryItem): ManualPakDisablePlan {
  const itemName = basename(item.relativePath).toLocaleLowerCase()
  if (item.technologyCandidate !== 'manual-pak') {
    return blockedPlan(item.id, [blocker('PLAN_UNSUPPORTED_ITEM', 'この候補はManual PAKではありません。')])
  }
  if (itemName === 'pal-windows.pak') {
    return blockedPlan(item.id, [blocker('PLAN_PAL_WINDOWS_EXCLUDED', 'Pal-Windows.pakは対象外です。')])
  }
  if (itemName.endsWith('.pak.disabled')) {
    return blockedPlan(item.id, [blocker('PLAN_ITEM_ALREADY_DISABLED', 'この候補はすでに無効化形式です。')])
  }
  if (!itemName.endsWith('.pak')) {
    return blockedPlan(item.id, [blocker('PLAN_UNSUPPORTED_ITEM', 'active-form Manual PAK (*.pak)ではありません。')])
  }
  return blockedPlan(item.id, [])
}

export function createManualPakDisablePlan(
  result: ScanResult,
  selectedItemId: string
): ManualPakDisablePlan {
  const item = result.inventory.items.find((candidate) => candidate.id === selectedItemId)
  if (item === undefined) {
    return blockedPlan(null, [blocker('PLAN_SELECTED_ITEM_NOT_FOUND', '選択された候補がInventory内にありません。')])
  }

  const candidatePlan = unsupportedItemPlan(item)
  if (candidatePlan.blockers.length > 0) return candidatePlan

  if (!isSafeRelativeLocator(item.relativePath)) {
    return blockedPlan(item.id, [blocker('PLAN_UNSAFE_RELATIVE_LOCATOR', '相対パスとして安全に扱えない形式です。')])
  }

  const sourceRef = item.relativePath
  const destinationRef = `${sourceRef}.disabled`
  const blockers: ManualPakPlanBlocker[] = []
  const sourceObservation = observedSource(result.observations, sourceRef)

  if (sourceObservation?.status !== 'observed') {
    blockers.push(blocker('PLAN_SOURCE_NOT_OBSERVED', 'sourceの対応する観測がobservedではありません。'))
  }
  if (!result.complete || !result.inventory.complete) {
    blockers.push(blocker('PLAN_SCAN_INCOMPLETE', 'scanまたはInventoryが未完了のため、absenceを確定できません。'))
  }
  if (hasObservedDestination(result.observations, destinationRef)) {
    blockers.push(blocker('PLAN_DESTINATION_ALREADY_OBSERVED', 'destinationと同じ相対パスが既存観測にあります。'))
  }

  return blockers.length > 0
    ? blockedPlan(item.id, blockers, sourceRef, destinationRef)
    : readyPlan(item.id, sourceRef, destinationRef)
}
