export interface ManualPakWriteResponse {
  readonly status:
    | 'prepared'
    | 'recovery-required'
    | 'recovery-completed'
    | 'committed'
    | 'rolled-back'
    | 'blocked'
  readonly actionKind: 'rename' | 'enable' | 'recovery' | 'none'
  readonly operationId: string | null
  readonly sourceRef: string | null
  readonly destinationRef: string | null
  readonly ownership: 'unverified'
  readonly runtimeEffect: 'unverified'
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

export function parseManualPakWriteResponse(value: unknown): ManualPakWriteResponse {
  if (!isRecord(value)) throw new Error('INVALID_MANUAL_PAK_WRITE_RESPONSE')
  const keys = [
    'status',
    'actionKind',
    'operationId',
    'sourceRef',
    'destinationRef',
    'ownership',
    'runtimeEffect',
    'approvalRequired',
    'blockers'
  ] as const
  if (!isOwnKeys(value, keys)) throw new Error('INVALID_MANUAL_PAK_WRITE_RESPONSE')
  const status = value.status
  const actionKind = value.actionKind
  if (
    (status !== 'prepared' &&
      status !== 'recovery-required' &&
      status !== 'recovery-completed' &&
      status !== 'committed' &&
      status !== 'rolled-back' &&
      status !== 'blocked') ||
    (actionKind !== 'rename' &&
      actionKind !== 'enable' &&
      actionKind !== 'recovery' &&
      actionKind !== 'none') ||
    !isNullableString(value.operationId) ||
    !isNullableString(value.sourceRef) ||
    !isNullableString(value.destinationRef) ||
    value.ownership !== 'unverified' ||
    value.runtimeEffect !== 'unverified' ||
    typeof value.approvalRequired !== 'boolean' ||
    !Array.isArray(value.blockers) ||
    !value.blockers.every((blocker) => typeof blocker === 'string' && blocker.length <= 256)
  ) {
    throw new Error('INVALID_MANUAL_PAK_WRITE_RESPONSE')
  }
  return {
    status,
    actionKind,
    operationId: value.operationId,
    sourceRef: value.sourceRef,
    destinationRef: value.destinationRef,
    ownership: value.ownership,
    runtimeEffect: value.runtimeEffect,
    approvalRequired: value.approvalRequired,
    blockers: value.blockers
  }
}
