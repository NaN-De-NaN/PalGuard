export interface ManualPakUninstallResponse {
  readonly status:
    | 'prepared'
    | 'recovery-required'
    | 'recovery-completed'
    | 'committed'
    | 'rolled-back'
    | 'blocked'
  readonly actionKind: 'single-manual-pak-uninstall'
  readonly operationId: string | null
  readonly installOperationId: string | null
  readonly targetRef: string | null
  readonly targetSize: number | null
  readonly targetSha256: string | null
  readonly approvalDigest: string | null
  readonly backupPlanned: boolean
  readonly rollbackPossible: boolean
  readonly approvalRequired: boolean
  readonly blockers: readonly string[]
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function isNullableString(value: unknown): value is string | null {
  return value === null || typeof value === 'string'
}

function isOwnKeys(value: Record<string, unknown>, keys: readonly string[]): boolean {
  return Object.keys(value).length === keys.length && keys.every((key) => key in value)
}

export function parseManualPakUninstallResponse(value: unknown): ManualPakUninstallResponse {
  if (!isRecord(value)) throw new Error('INVALID_MANUAL_PAK_UNINSTALL_RESPONSE')
  const keys = [
    'status',
    'actionKind',
    'operationId',
    'installOperationId',
    'targetRef',
    'targetSize',
    'targetSha256',
    'approvalDigest',
    'backupPlanned',
    'rollbackPossible',
    'approvalRequired',
    'blockers'
  ] as const
  if (!isOwnKeys(value, keys)) throw new Error('INVALID_MANUAL_PAK_UNINSTALL_RESPONSE')
  const statuses = new Set([
    'prepared',
    'recovery-required',
    'recovery-completed',
    'committed',
    'rolled-back',
    'blocked'
  ])
  if (
    typeof value.status !== 'string' ||
    !statuses.has(value.status) ||
    value.actionKind !== 'single-manual-pak-uninstall' ||
    !isNullableString(value.operationId) ||
    !isNullableString(value.installOperationId) ||
    !isNullableString(value.targetRef) ||
    (value.targetSize !== null &&
      (typeof value.targetSize !== 'number' ||
        !Number.isSafeInteger(value.targetSize) ||
        value.targetSize <= 0)) ||
    (value.targetSha256 !== null &&
      (typeof value.targetSha256 !== 'string' || !/^[0-9a-f]{64}$/i.test(value.targetSha256))) ||
    (value.approvalDigest !== null &&
      (typeof value.approvalDigest !== 'string' ||
        !/^[0-9a-f]{64}$/i.test(value.approvalDigest))) ||
    typeof value.backupPlanned !== 'boolean' ||
    typeof value.rollbackPossible !== 'boolean' ||
    typeof value.approvalRequired !== 'boolean' ||
    !Array.isArray(value.blockers) ||
    !value.blockers.every((blocker) => typeof blocker === 'string' && blocker.length <= 256)
  ) {
    throw new Error('INVALID_MANUAL_PAK_UNINSTALL_RESPONSE')
  }
  return {
    status: value.status as ManualPakUninstallResponse['status'],
    actionKind: value.actionKind,
    operationId: value.operationId,
    installOperationId: value.installOperationId,
    targetRef: value.targetRef,
    targetSize: value.targetSize,
    targetSha256: value.targetSha256,
    approvalDigest: value.approvalDigest,
    backupPlanned: value.backupPlanned,
    rollbackPossible: value.rollbackPossible,
    approvalRequired: value.approvalRequired,
    blockers: value.blockers
  }
}
