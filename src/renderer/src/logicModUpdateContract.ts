export interface LogicModUpdateResponse {
  readonly status:
    | 'clear'
    | 'prepared'
    | 'no-change'
    | 'recovery-required'
    | 'recovery-completed'
    | 'committed'
    | 'rolled-back'
    | 'blocked'
  readonly actionKind: 'single-managed-logic-mod-update'
  readonly operationId: string | null
  readonly installOperationId: string | null
  readonly currentRef: string | null
  readonly logicalDestinationRef: string | null
  readonly currentState: 'enabled' | 'disabled' | null
  readonly currentIdentity: string | null
  readonly currentSize: number | null
  readonly currentSha256: string | null
  readonly sourceRef: string | null
  readonly sourceIdentity: string | null
  readonly sourceSize: number | null
  readonly sourceSha256: string | null
  readonly backupPlanned: boolean
  readonly managedAuthority: 'PalGuard-managed exact provenance' | 'not granted'
  readonly approvalRequired: boolean
  readonly blockers: readonly string[]
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function isNullableText(value: unknown, maximum = 32_768): value is string | null {
  return value === null ||
    (typeof value === 'string' && value.length > 0 && value.length <= maximum && !value.includes('\0'))
}

function isNullableSize(value: unknown): value is number | null {
  return value === null ||
    (typeof value === 'number' && Number.isSafeInteger(value) && value > 0)
}

function isOwnKeys(value: Record<string, unknown>, keys: readonly string[]): boolean {
  return Object.keys(value).length === keys.length && keys.every((key) => key in value)
}

export function parseLogicModUpdateResponse(value: unknown): LogicModUpdateResponse {
  if (!isRecord(value)) throw new Error('INVALID_LOGIC_MOD_UPDATE_RESPONSE')
  const keys = [
    'status',
    'actionKind',
    'operationId',
    'installOperationId',
    'currentRef',
    'logicalDestinationRef',
    'currentState',
    'currentIdentity',
    'currentSize',
    'currentSha256',
    'sourceRef',
    'sourceIdentity',
    'sourceSize',
    'sourceSha256',
    'backupPlanned',
    'managedAuthority',
    'approvalRequired',
    'blockers'
  ] as const
  const statuses = new Set([
    'clear',
    'prepared',
    'no-change',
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
    value.actionKind !== 'single-managed-logic-mod-update' ||
    !isNullableText(value.operationId, 96) ||
    !isNullableText(value.installOperationId, 96) ||
    !isNullableText(value.currentRef) ||
    !isNullableText(value.logicalDestinationRef) ||
    (value.currentState !== null && value.currentState !== 'enabled' && value.currentState !== 'disabled') ||
    !isNullableText(value.currentIdentity, 512) ||
    !isNullableSize(value.currentSize) ||
    (value.currentSha256 !== null &&
      (typeof value.currentSha256 !== 'string' || !/^[0-9a-f]{64}$/i.test(value.currentSha256))) ||
    !isNullableText(value.sourceRef) ||
    !isNullableText(value.sourceIdentity, 512) ||
    !isNullableSize(value.sourceSize) ||
    (value.sourceSha256 !== null &&
      (typeof value.sourceSha256 !== 'string' || !/^[0-9a-f]{64}$/i.test(value.sourceSha256))) ||
    typeof value.backupPlanned !== 'boolean' ||
    (value.managedAuthority !== 'PalGuard-managed exact provenance' &&
      value.managedAuthority !== 'not granted') ||
    typeof value.approvalRequired !== 'boolean' ||
    !Array.isArray(value.blockers) ||
    !value.blockers.every((blocker) => typeof blocker === 'string' && blocker.length <= 256)
  ) {
    throw new Error('INVALID_LOGIC_MOD_UPDATE_RESPONSE')
  }

  if (
    value.approvalRequired &&
    (value.operationId === null ||
      (value.status !== 'prepared' && value.status !== 'recovery-required') ||
      value.managedAuthority !== 'PalGuard-managed exact provenance')
  ) {
    throw new Error('INVALID_LOGIC_MOD_UPDATE_APPROVAL_STATE')
  }
  if (value.status === 'prepared' &&
    (value.currentRef === null || value.sourceRef === null || !value.backupPlanned ||
      value.managedAuthority !== 'PalGuard-managed exact provenance')) {
    throw new Error('INVALID_LOGIC_MOD_UPDATE_READY_STATE')
  }
  if (value.status === 'no-change' && (value.approvalRequired || value.backupPlanned)) {
    throw new Error('INVALID_LOGIC_MOD_UPDATE_NO_CHANGE_STATE')
  }
  if (value.status === 'clear' && (value.operationId !== null || value.approvalRequired)) {
    throw new Error('INVALID_LOGIC_MOD_UPDATE_CLEAR_STATE')
  }

  return {
    status: value.status as LogicModUpdateResponse['status'],
    actionKind: value.actionKind,
    operationId: value.operationId,
    installOperationId: value.installOperationId,
    currentRef: value.currentRef,
    logicalDestinationRef: value.logicalDestinationRef,
    currentState: value.currentState,
    currentIdentity: value.currentIdentity,
    currentSize: value.currentSize,
    currentSha256: value.currentSha256,
    sourceRef: value.sourceRef,
    sourceIdentity: value.sourceIdentity,
    sourceSize: value.sourceSize,
    sourceSha256: value.sourceSha256,
    backupPlanned: value.backupPlanned,
    managedAuthority: value.managedAuthority,
    approvalRequired: value.approvalRequired,
    blockers: value.blockers
  }
}
