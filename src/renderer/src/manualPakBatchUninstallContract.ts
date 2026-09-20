export type ManualPakBatchUninstallStatus =
  | 'prepared'
  | 'committed'
  | 'rolled-back'
  | 'recovery-required'
  | 'recovery-completed'
  | 'blocked'

export interface ManualPakBatchUninstallTarget {
  readonly provenanceRef: string
  readonly provenanceSource: 'pm12a' | 'pm14'
  readonly targetRef: string
  readonly targetIdentity: string
  readonly targetSize: number
  readonly targetSha256: string
  readonly backupIdentity: string | null
  readonly deleted: boolean
  readonly restored: boolean
  readonly backupPlanned: boolean
  readonly rollbackPossible: boolean
}

export interface ManualPakBatchUninstallResponse {
  readonly status: ManualPakBatchUninstallStatus
  readonly actionKind: 'batch-uninstall' | 'batch-uninstall-recovery' | 'none'
  readonly operationId: string | null
  readonly rootIdentity: string | null
  readonly paksIdentity: string | null
  readonly selectedCount: number
  readonly backupVerifiedCount: number
  readonly deletedCount: number
  readonly targets: readonly ManualPakBatchUninstallTarget[]
  readonly approvalRequired: boolean
  readonly approvalDigest: string | null
  readonly blockers: readonly string[]
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function boundedString(value: unknown, max: number): value is string {
  return typeof value === 'string' && value.length > 0 && value.length <= max && !value.includes('\0')
}

function nullableString(value: unknown, max: number): value is string | null {
  return value === null || boundedString(value, max)
}

function count(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 && value <= 64
}

function identity(value: unknown): value is string {
  return boundedString(value, 4096)
}

function target(value: unknown): value is ManualPakBatchUninstallTarget {
  if (!isRecord(value)) return false
  const keys = [
    'provenanceRef',
    'provenanceSource',
    'targetRef',
    'targetIdentity',
    'targetSize',
    'targetSha256',
    'backupIdentity',
    'deleted',
    'restored',
    'backupPlanned',
    'rollbackPossible'
  ] as const
  return (
    Object.keys(value).length === keys.length &&
    keys.every((key) => key in value) &&
    boundedString(value.provenanceRef, 128) &&
    (value.provenanceSource === 'pm12a' || value.provenanceSource === 'pm14') &&
    boundedString(value.targetRef, 512) &&
    identity(value.targetIdentity) &&
    typeof value.targetSize === 'number' &&
    Number.isSafeInteger(value.targetSize) &&
    value.targetSize > 0 &&
    typeof value.targetSha256 === 'string' &&
    /^[0-9a-f]{64}$/iu.test(value.targetSha256) &&
    nullableString(value.backupIdentity, 4096) &&
    typeof value.deleted === 'boolean' &&
    typeof value.restored === 'boolean' &&
    typeof value.backupPlanned === 'boolean' &&
    typeof value.rollbackPossible === 'boolean'
  )
}

export function parseManualPakBatchUninstallResponse(
  value: unknown
): ManualPakBatchUninstallResponse {
  if (!isRecord(value)) throw new Error('INVALID_MANUAL_PAK_BATCH_UNINSTALL_RESPONSE')
  const keys = [
    'status',
    'actionKind',
    'operationId',
    'rootIdentity',
    'paksIdentity',
    'selectedCount',
    'backupVerifiedCount',
    'deletedCount',
    'targets',
    'approvalRequired',
    'approvalDigest',
    'blockers'
  ] as const
  const statuses = new Set<ManualPakBatchUninstallStatus>([
    'prepared',
    'committed',
    'rolled-back',
    'recovery-required',
    'recovery-completed',
    'blocked'
  ])
  const actionKinds = new Set<ManualPakBatchUninstallResponse['actionKind']>([
    'batch-uninstall',
    'batch-uninstall-recovery',
    'none'
  ])
  if (
    Object.keys(value).length !== keys.length ||
    keys.some((key) => !(key in value)) ||
    typeof value.status !== 'string' ||
    !statuses.has(value.status as ManualPakBatchUninstallStatus) ||
    typeof value.actionKind !== 'string' ||
    !actionKinds.has(value.actionKind as ManualPakBatchUninstallResponse['actionKind']) ||
    !nullableString(value.operationId, 96) ||
    !nullableString(value.rootIdentity, 4096) ||
    !nullableString(value.paksIdentity, 4096) ||
    !count(value.selectedCount) ||
    !count(value.backupVerifiedCount) ||
    !count(value.deletedCount) ||
    !Array.isArray(value.targets) ||
    value.targets.length !== value.selectedCount ||
    value.targets.length > 64 ||
    !value.targets.every(target) ||
    value.backupVerifiedCount > value.selectedCount ||
    value.deletedCount > value.selectedCount ||
    typeof value.approvalRequired !== 'boolean' ||
    !nullableString(value.approvalDigest, 64) ||
    (value.approvalDigest !== null && !/^[0-9a-f]{64}$/iu.test(value.approvalDigest)) ||
    (value.approvalRequired && (value.operationId === null || value.approvalDigest === null)) ||
    !Array.isArray(value.blockers) ||
    !value.blockers.every((blocker) => boundedString(blocker, 256))
  ) {
    throw new Error('INVALID_MANUAL_PAK_BATCH_UNINSTALL_RESPONSE')
  }
  return {
    status: value.status as ManualPakBatchUninstallStatus,
    actionKind: value.actionKind as ManualPakBatchUninstallResponse['actionKind'],
    operationId: value.operationId,
    rootIdentity: value.rootIdentity,
    paksIdentity: value.paksIdentity,
    selectedCount: value.selectedCount,
    backupVerifiedCount: value.backupVerifiedCount,
    deletedCount: value.deletedCount,
    targets: value.targets,
    approvalRequired: value.approvalRequired,
    approvalDigest: value.approvalDigest,
    blockers: value.blockers
  }
}

export function parseManualPakBatchUninstallRecoveryCandidate(
  value: unknown
): ManualPakBatchUninstallResponse | null {
  if (value === null) return null
  const candidate = parseManualPakBatchUninstallResponse(value)
  if (
    candidate.status !== 'recovery-required' ||
    candidate.actionKind !== 'batch-uninstall-recovery' ||
    candidate.operationId === null ||
    candidate.approvalDigest === null ||
    !candidate.approvalRequired
  ) {
    throw new Error('INVALID_MANUAL_PAK_BATCH_UNINSTALL_RECOVERY_CANDIDATE')
  }
  return candidate
}
