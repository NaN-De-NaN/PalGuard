export interface LogicModToggleResponse {
  readonly status: 'prepared' | 'blocked' | 'recovery-required' | 'committed' | 'rolled-back'
  readonly actionKind: 'logic-mod-pak-enable' | 'logic-mod-pak-disable'
  readonly operationId: string | null
  readonly sourceRef: string | null
  readonly destinationRef: string | null
  readonly sourceSize: number | null
  readonly sourceSha256: string | null
  readonly ownership: 'unverified'
  readonly runtimeEffect: 'unverified'
  readonly compatibility: 'unverified'
  readonly approvalRequired: boolean
  readonly blockers: readonly string[]
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function hasExactKeys(value: Record<string, unknown>, expected: readonly string[]): boolean {
  const keys = Object.keys(value)
  return keys.length === expected.length && expected.every((key) => Object.hasOwn(value, key))
}

function isNullableString(value: unknown): value is string | null {
  return value === null || (typeof value === 'string' && value.length <= 32_768)
}

function isStatus(value: unknown): value is LogicModToggleResponse['status'] {
  return (
    value === 'prepared' ||
    value === 'blocked' ||
    value === 'recovery-required' ||
    value === 'committed' ||
    value === 'rolled-back'
  )
}

function isActionKind(value: unknown): value is LogicModToggleResponse['actionKind'] {
  return value === 'logic-mod-pak-enable' || value === 'logic-mod-pak-disable'
}

export function parseLogicModToggleResponse(value: unknown): LogicModToggleResponse {
  if (!isRecord(value)) throw new Error('INVALID_LOGIC_MOD_TOGGLE_RESPONSE')
  const keys = [
    'status',
    'actionKind',
    'operationId',
    'sourceRef',
    'destinationRef',
    'sourceSize',
    'sourceSha256',
    'ownership',
    'runtimeEffect',
    'compatibility',
    'approvalRequired',
    'blockers'
  ] as const
  if (!hasExactKeys(value, keys)) throw new Error('INVALID_LOGIC_MOD_TOGGLE_RESPONSE')
  if (
    !isStatus(value.status) ||
    !isActionKind(value.actionKind) ||
    !isNullableString(value.operationId) ||
    !isNullableString(value.sourceRef) ||
    !isNullableString(value.destinationRef) ||
    (value.sourceSize !== null &&
      (typeof value.sourceSize !== 'number' ||
        !Number.isSafeInteger(value.sourceSize) ||
        value.sourceSize < 0)) ||
    (value.sourceSha256 !== null &&
      (typeof value.sourceSha256 !== 'string' || !/^[0-9a-f]{64}$/i.test(value.sourceSha256))) ||
    value.ownership !== 'unverified' ||
    value.runtimeEffect !== 'unverified' ||
    value.compatibility !== 'unverified' ||
    typeof value.approvalRequired !== 'boolean' ||
    !Array.isArray(value.blockers) ||
    !value.blockers.every((blocker) => typeof blocker === 'string' && blocker.length <= 256)
  ) {
    throw new Error('INVALID_LOGIC_MOD_TOGGLE_RESPONSE')
  }
  return {
    status: value.status,
    actionKind: value.actionKind,
    operationId: value.operationId,
    sourceRef: value.sourceRef,
    destinationRef: value.destinationRef,
    sourceSize: value.sourceSize,
    sourceSha256: value.sourceSha256,
    ownership: value.ownership,
    runtimeEffect: value.runtimeEffect,
    compatibility: value.compatibility,
    approvalRequired: value.approvalRequired,
    blockers: value.blockers
  }
}
