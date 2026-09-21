export interface Ue4ssRecoveryResponse {
  readonly status: 'none' | 'recovery-required' | 'recovery-completed' | 'blocked'
  readonly operationId: string | null
  readonly approvalRequired: boolean
  readonly approvalDigest: string | null
  readonly rootRef: string | null
  readonly rootIdentity: string | null
  readonly phase: string | null
  readonly targetCount: number
  readonly addTargets: readonly string[]
  readonly replaceTargets: readonly string[]
  readonly backupTargets: readonly string[]
  readonly blockers: readonly string[]
}

function object(value: unknown): Record<string, unknown> {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new Error('UE4SS recovery response must be an object')
  }
  return value as Record<string, unknown>
}

function boundedString(value: unknown, max: number): value is string {
  return typeof value === 'string' && value.length > 0 && value.length <= max && !value.includes('\0')
}

function nullableString(value: unknown, max: number): value is string | null {
  return value === null || boundedString(value, max)
}

function digest(value: unknown): value is string | null {
  return nullableString(value, 64) && (value === null || /^[0-9a-f]{64}$/iu.test(value))
}

function stringArray(value: unknown): value is readonly string[] {
  if (
    !Array.isArray(value) ||
    value.length > 64 ||
    !value.every((item) => boundedString(item, 512))
  ) {
    throw new Error('UE4SS recovery response contains an invalid path list')
  }
  return true
}

function isOwnKeys(value: Record<string, unknown>, keys: readonly string[]): boolean {
  return Object.keys(value).length === keys.length && keys.every((key) => key in value)
}

export function parseUe4ssRecoveryResponse(value: unknown): Ue4ssRecoveryResponse {
  const candidate = object(value)
  const keys = [
    'status',
    'operationId',
    'approvalRequired',
    'approvalDigest',
    'rootRef',
    'rootIdentity',
    'phase',
    'targetCount',
    'addTargets',
    'replaceTargets',
    'backupTargets',
    'blockers'
  ] as const
  const status = candidate.status
  if (
    !isOwnKeys(candidate, keys) ||
    status !== 'none' &&
    status !== 'recovery-required' &&
    status !== 'recovery-completed' &&
    status !== 'blocked'
  ) {
    throw new Error('UE4SS recovery response contains an invalid status')
  }
  if (
    typeof candidate.approvalRequired !== 'boolean' ||
    !nullableString(candidate.operationId, 160) ||
    !digest(candidate.approvalDigest) ||
    !nullableString(candidate.rootRef, 32768) ||
    !nullableString(candidate.rootIdentity, 4096) ||
    !nullableString(candidate.phase, 32) ||
    typeof candidate.targetCount !== 'number' ||
    !Number.isSafeInteger(candidate.targetCount) ||
    candidate.targetCount < 0 ||
    candidate.targetCount > 64 ||
    !stringArray(candidate.addTargets) ||
    !stringArray(candidate.replaceTargets) ||
    !stringArray(candidate.backupTargets) ||
    candidate.addTargets.length + candidate.replaceTargets.length !== candidate.targetCount ||
    candidate.backupTargets.length !== candidate.replaceTargets.length ||
    !Array.isArray(candidate.blockers) ||
    !candidate.blockers.every((item) => boundedString(item, 256))
  ) {
    throw new Error('UE4SS recovery response contains an invalid approval flag')
  }
  if (
    candidate.approvalRequired !== (status === 'recovery-required') ||
    (candidate.approvalRequired &&
      (candidate.operationId === null ||
        candidate.approvalDigest === null ||
        candidate.rootRef === null ||
        candidate.rootIdentity === null ||
        candidate.phase === null))
  ) {
    throw new Error('UE4SS recovery response contains an invalid recovery state')
  }
  return {
    status: status as Ue4ssRecoveryResponse['status'],
    operationId: candidate.operationId,
    approvalRequired: candidate.approvalRequired,
    approvalDigest: candidate.approvalDigest,
    rootRef: candidate.rootRef,
    rootIdentity: candidate.rootIdentity,
    phase: candidate.phase,
    targetCount: candidate.targetCount,
    addTargets: candidate.addTargets,
    replaceTargets: candidate.replaceTargets,
    backupTargets: candidate.backupTargets,
    blockers: candidate.blockers
  }
}
