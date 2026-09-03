export type ManualPakBatchStatus =
  | 'prepared'
  | 'committed'
  | 'rolled-back'
  | 'recovery-required'
  | 'recovery-completed'
  | 'legacy-close-plan'
  | 'legacy-closed'
  | 'blocked'

export interface ManualPakBatchTarget {
  readonly sourceRef: string
  readonly destinationRef: string
}

export interface ManualPakBatchResponse {
  readonly status: ManualPakBatchStatus
  readonly actionKind: 'batch' | 'batch-recovery' | 'legacy-close' | 'none'
  readonly operationId: string | null
  readonly direction: 'disable' | 'enable'
  readonly selectedCount: number
  readonly backupVerifiedCount: number
  readonly appliedCount: number
  readonly targets: readonly ManualPakBatchTarget[]
  readonly approvalRequired: boolean
  readonly approvalDigest: string | null
  readonly blockers: readonly string[]
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function isBoundedString(value: unknown, max = 512): value is string {
  return typeof value === 'string' && value.length <= max
}

function isNullableBoundedString(value: unknown, max: number): value is string | null {
  return value === null || isBoundedString(value, max)
}

function isSafeCount(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 && value <= 64
}

function isBlockers(value: unknown): value is readonly string[] {
  return Array.isArray(value) && value.every((blocker) => isBoundedString(blocker, 256))
}

function isStatus(value: unknown): value is ManualPakBatchStatus {
  return (
    value === 'prepared' ||
    value === 'committed' ||
    value === 'rolled-back' ||
    value === 'recovery-required' ||
    value === 'recovery-completed' ||
    value === 'legacy-close-plan' ||
    value === 'legacy-closed' ||
    value === 'blocked'
  )
}

function isActionKind(value: unknown): value is ManualPakBatchResponse['actionKind'] {
  return (
    value === 'batch' ||
    value === 'batch-recovery' ||
    value === 'legacy-close' ||
    value === 'none'
  )
}

function isDirection(value: unknown): value is ManualPakBatchResponse['direction'] {
  return value === 'disable' || value === 'enable'
}

function isTarget(value: unknown): value is ManualPakBatchTarget {
  return (
    isRecord(value) &&
    Object.keys(value).length === 2 &&
    isBoundedString(value.sourceRef) &&
    isBoundedString(value.destinationRef)
  )
}

function isTargets(value: unknown): value is readonly ManualPakBatchTarget[] {
  return Array.isArray(value) && value.length <= 64 && value.every(isTarget)
}

export function parseManualPakBatchResponse(value: unknown): ManualPakBatchResponse {
  if (!isRecord(value)) throw new Error('INVALID_MANUAL_PAK_BATCH_RESPONSE')
  const keys = [
    'status',
    'actionKind',
    'operationId',
    'direction',
    'selectedCount',
    'backupVerifiedCount',
    'appliedCount',
    'targets',
    'approvalRequired',
    'approvalDigest',
    'blockers'
  ] as const
  if (Object.keys(value).length !== keys.length || keys.some((key) => !(key in value))) {
    throw new Error('INVALID_MANUAL_PAK_BATCH_RESPONSE')
  }
  const targets = value.targets
  const blockers = value.blockers
  if (
    !isStatus(value.status) ||
    !isActionKind(value.actionKind) ||
    !isNullableBoundedString(value.operationId, 96) ||
    !isDirection(value.direction) ||
    !isSafeCount(value.selectedCount) ||
    !isSafeCount(value.backupVerifiedCount) ||
    !isSafeCount(value.appliedCount) ||
    !isTargets(targets) ||
    typeof value.approvalRequired !== 'boolean' ||
    !isNullableBoundedString(value.approvalDigest, 64) ||
    !isBlockers(blockers)
  ) {
    throw new Error('INVALID_MANUAL_PAK_BATCH_RESPONSE')
  }
  return {
    status: value.status,
    actionKind: value.actionKind,
    operationId: value.operationId,
    direction: value.direction,
    selectedCount: value.selectedCount,
    backupVerifiedCount: value.backupVerifiedCount,
    appliedCount: value.appliedCount,
    targets,
    approvalRequired: value.approvalRequired,
    approvalDigest: value.approvalDigest,
    blockers
  }
}
