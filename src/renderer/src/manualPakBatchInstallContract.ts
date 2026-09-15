export type ManualPakBatchInstallStatus =
  | 'prepared'
  | 'committed'
  | 'rolled-back'
  | 'recovery-required'
  | 'recovery-completed'
  | 'blocked'

export interface ManualPakBatchInstallTarget {
  readonly sourceRef: string
  readonly destinationRef: string
  readonly sourceIdentity: string
  readonly sourceSize: number
  readonly sourceSha256: string
  readonly stagingIdentity: string | null
  readonly publishedIdentity: string | null
}

export interface ManualPakBatchInstallResponse {
  readonly status: ManualPakBatchInstallStatus
  readonly actionKind: 'batch-install' | 'batch-install-recovery' | 'none'
  readonly operationId: string | null
  readonly rootIdentity: string | null
  readonly paksIdentity: string | null
  readonly selectedCount: number
  readonly backupVerifiedCount: number
  readonly publishedCount: number
  readonly targets: readonly ManualPakBatchInstallTarget[]
  readonly approvalRequired: boolean
  readonly approvalDigest: string | null
  readonly blockers: readonly string[]
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function isBoundedString(value: unknown, max: number): value is string {
  return typeof value === 'string' && value.length <= max && !value.includes('\0')
}

function isNullableString(value: unknown, max: number): value is string | null {
  return value === null || isBoundedString(value, max)
}

function isCount(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 && value <= 64
}

function isIdentity(value: unknown): value is string {
  return isBoundedString(value, 4096) && value.length > 0
}

function isTarget(value: unknown): value is ManualPakBatchInstallTarget {
  if (!isRecord(value)) return false
  const keys = [
    'sourceRef',
    'destinationRef',
    'sourceIdentity',
    'sourceSize',
    'sourceSha256',
    'stagingIdentity',
    'publishedIdentity'
  ] as const
  return (
    Object.keys(value).length === keys.length &&
    keys.every((key) => key in value) &&
    isBoundedString(value.sourceRef, 32768) &&
    isBoundedString(value.destinationRef, 512) &&
    isIdentity(value.sourceIdentity) &&
    typeof value.sourceSize === 'number' &&
    Number.isSafeInteger(value.sourceSize) &&
    value.sourceSize > 0 &&
    typeof value.sourceSha256 === 'string' &&
    /^[0-9a-f]{64}$/i.test(value.sourceSha256) &&
    isNullableString(value.stagingIdentity, 4096) &&
    isNullableString(value.publishedIdentity, 4096)
  )
}

export function parseManualPakBatchInstallResponse(value: unknown): ManualPakBatchInstallResponse {
  if (!isRecord(value)) throw new Error('INVALID_MANUAL_PAK_BATCH_INSTALL_RESPONSE')
  const keys = [
    'status',
    'actionKind',
    'operationId',
    'rootIdentity',
    'paksIdentity',
    'selectedCount',
    'backupVerifiedCount',
    'publishedCount',
    'targets',
    'approvalRequired',
    'approvalDigest',
    'blockers'
  ] as const
  if (Object.keys(value).length !== keys.length || keys.some((key) => !(key in value))) {
    throw new Error('INVALID_MANUAL_PAK_BATCH_INSTALL_RESPONSE')
  }
  const statuses = new Set<ManualPakBatchInstallStatus>([
    'prepared',
    'committed',
    'rolled-back',
    'recovery-required',
    'recovery-completed',
    'blocked'
  ])
  const actionKinds = new Set<ManualPakBatchInstallResponse['actionKind']>([
    'batch-install',
    'batch-install-recovery',
    'none'
  ])
  if (
    typeof value.status !== 'string' ||
    !statuses.has(value.status as ManualPakBatchInstallStatus) ||
    typeof value.actionKind !== 'string' ||
    !actionKinds.has(value.actionKind as ManualPakBatchInstallResponse['actionKind']) ||
    !isNullableString(value.operationId, 96) ||
    !isNullableString(value.rootIdentity, 4096) ||
    !isNullableString(value.paksIdentity, 4096) ||
    !isCount(value.selectedCount) ||
    !isCount(value.backupVerifiedCount) ||
    !isCount(value.publishedCount) ||
    !Array.isArray(value.targets) ||
    value.targets.length > 64 ||
    !value.targets.every(isTarget) ||
    value.targets.length !== value.selectedCount ||
    value.backupVerifiedCount > value.selectedCount ||
    value.publishedCount > value.selectedCount ||
    typeof value.approvalRequired !== 'boolean' ||
    !isNullableString(value.approvalDigest, 64) ||
    (value.approvalDigest !== null && !/^[0-9a-f]{64}$/i.test(value.approvalDigest)) ||
    (value.approvalRequired && (value.operationId === null || value.approvalDigest === null)) ||
    !Array.isArray(value.blockers) ||
    !value.blockers.every((blocker) => isBoundedString(blocker, 256))
  ) {
    throw new Error('INVALID_MANUAL_PAK_BATCH_INSTALL_RESPONSE')
  }
  return {
    status: value.status as ManualPakBatchInstallStatus,
    actionKind: value.actionKind as ManualPakBatchInstallResponse['actionKind'],
    operationId: value.operationId,
    rootIdentity: value.rootIdentity,
    paksIdentity: value.paksIdentity,
    selectedCount: value.selectedCount,
    backupVerifiedCount: value.backupVerifiedCount,
    publishedCount: value.publishedCount,
    targets: value.targets,
    approvalRequired: value.approvalRequired,
    approvalDigest: value.approvalDigest,
    blockers: value.blockers
  }
}
