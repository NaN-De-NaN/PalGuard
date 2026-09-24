export interface LogicModUninstallResponse {
  readonly status:
    | 'prepared'
    | 'recovery-required'
    | 'recovery-completed'
    | 'committed'
    | 'rolled-back'
    | 'blocked'
  readonly actionKind: 'single-managed-logic-mod-uninstall'
  readonly operationId: string | null
  readonly installOperationId: string | null
  readonly targetRef: string | null
  readonly currentState: 'active' | 'disabled suffix observed' | null
  readonly targetSize: number | null
  readonly targetSha256: string | null
  readonly approvalDigest: string | null
  readonly backupPlanned: boolean
  readonly deleteAuthority:
    | 'PalGuard-managed exact install provenance'
    | 'not granted'
  readonly runtimeEffect: 'unverified'
  readonly compatibility: 'unverified'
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

export function parseLogicModUninstallResponse(value: unknown): LogicModUninstallResponse {
  if (!isRecord(value)) throw new Error('INVALID_LOGIC_MOD_UNINSTALL_RESPONSE')
  const keys = [
    'status',
    'actionKind',
    'operationId',
    'installOperationId',
    'targetRef',
    'currentState',
    'targetSize',
    'targetSha256',
    'approvalDigest',
    'backupPlanned',
    'deleteAuthority',
    'runtimeEffect',
    'compatibility',
    'approvalRequired',
    'blockers'
  ] as const
  const statuses = new Set([
    'prepared',
    'recovery-required',
    'recovery-completed',
    'committed',
    'rolled-back',
    'blocked'
  ])
  if (
    !isOwnKeys(value, keys) ||
    typeof value.status !== 'string' ||
    !statuses.has(value.status) ||
    value.actionKind !== 'single-managed-logic-mod-uninstall' ||
    !isNullableString(value.operationId) ||
    !isNullableString(value.installOperationId) ||
    !isNullableString(value.targetRef) ||
    (value.currentState !== null &&
      value.currentState !== 'active' &&
      value.currentState !== 'disabled suffix observed') ||
    (value.targetSize !== null &&
      (typeof value.targetSize !== 'number' ||
        !Number.isSafeInteger(value.targetSize) ||
        value.targetSize <= 0)) ||
    (value.targetSha256 !== null &&
      (typeof value.targetSha256 !== 'string' || !/^[0-9a-f]{64}$/i.test(value.targetSha256))) ||
    (value.approvalDigest !== null &&
      (typeof value.approvalDigest !== 'string' || !/^[0-9a-f]{64}$/i.test(value.approvalDigest))) ||
    typeof value.backupPlanned !== 'boolean' ||
    (value.deleteAuthority !== 'PalGuard-managed exact install provenance' &&
      value.deleteAuthority !== 'not granted') ||
    value.runtimeEffect !== 'unverified' ||
    value.compatibility !== 'unverified' ||
    typeof value.approvalRequired !== 'boolean' ||
    !Array.isArray(value.blockers) ||
    !value.blockers.every((blocker) => typeof blocker === 'string' && blocker.length <= 256)
  ) {
    throw new Error('INVALID_LOGIC_MOD_UNINSTALL_RESPONSE')
  }
  return {
    status: value.status as LogicModUninstallResponse['status'],
    actionKind: value.actionKind,
    operationId: value.operationId,
    installOperationId: value.installOperationId,
    targetRef: value.targetRef,
    currentState: value.currentState,
    targetSize: value.targetSize,
    targetSha256: value.targetSha256,
    approvalDigest: value.approvalDigest,
    backupPlanned: value.backupPlanned,
    deleteAuthority: value.deleteAuthority,
    runtimeEffect: value.runtimeEffect,
    compatibility: value.compatibility,
    approvalRequired: value.approvalRequired,
    blockers: value.blockers
  }
}
