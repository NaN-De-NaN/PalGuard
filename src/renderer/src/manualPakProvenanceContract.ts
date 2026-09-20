export interface CommittedManualPakInstallCandidate {
  readonly provenanceRef: string
  readonly operationId: string
  readonly provenanceSource: 'pm12a' | 'pm14'
  readonly targetRef: string
  readonly targetBasename: string
  readonly committedStatus: 'committed'
  readonly rootIdentity: string
  readonly paksIdentity: string
  readonly targetIdentity: string
  readonly targetSize: number
  readonly targetSha256: string
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function boundedString(value: unknown, max: number): value is string {
  return typeof value === 'string' && value.length > 0 && value.length <= max && !value.includes('\0')
}

function candidate(value: unknown): value is CommittedManualPakInstallCandidate {
  if (!isRecord(value)) return false
  const keys = [
    'provenanceRef',
    'operationId',
    'provenanceSource',
    'targetRef',
    'targetBasename',
    'committedStatus',
    'rootIdentity',
    'paksIdentity',
    'targetIdentity',
    'targetSize',
    'targetSha256'
  ] as const
  const provenanceShape =
    typeof value.provenanceRef === 'string' &&
    typeof value.operationId === 'string' &&
    (value.provenanceSource === 'pm12a'
      ? value.provenanceRef === value.operationId && /^pm12-install-[a-z0-9-]+$/iu.test(value.operationId)
      : value.provenanceSource === 'pm14' &&
        /^pm14-batch-install-[a-z0-9-]+#[0-9]+$/iu.test(value.provenanceRef) &&
        value.provenanceRef.startsWith(`${value.operationId}#`) &&
        /^pm14-batch-install-[a-z0-9-]+$/iu.test(value.operationId))
  const targetShape =
    typeof value.targetRef === 'string' &&
    typeof value.targetBasename === 'string' &&
    value.targetRef.startsWith('Pal\\Content\\Paks\\') &&
    value.targetRef.toLowerCase().endsWith('.pak') &&
    !value.targetRef.toLowerCase().endsWith('.pak.disabled') &&
    !value.targetRef.slice('Pal\\Content\\Paks\\'.length).includes('\\') &&
    value.targetRef.slice('Pal\\Content\\Paks\\'.length) === value.targetBasename
  return (
    Object.keys(value).length === keys.length &&
    keys.every((key) => key in value) &&
    boundedString(value.provenanceRef, 128) &&
    boundedString(value.operationId, 96) &&
    (value.provenanceSource === 'pm12a' || value.provenanceSource === 'pm14') &&
    provenanceShape &&
    boundedString(value.targetRef, 512) &&
    boundedString(value.targetBasename, 255) &&
    targetShape &&
    value.committedStatus === 'committed' &&
    boundedString(value.rootIdentity, 4096) &&
    boundedString(value.paksIdentity, 4096) &&
    boundedString(value.targetIdentity, 4096) &&
    typeof value.targetSize === 'number' &&
    Number.isSafeInteger(value.targetSize) &&
    value.targetSize > 0 &&
    typeof value.targetSha256 === 'string' &&
    /^[0-9a-f]{64}$/iu.test(value.targetSha256)
  )
}

export function parseCommittedManualPakInstallCandidates(
  value: unknown
): readonly CommittedManualPakInstallCandidate[] {
  if (!Array.isArray(value) || value.length > 64 || !value.every(candidate)) {
    throw new Error('INVALID_COMMITTED_MANUAL_PAK_INSTALL_CANDIDATES')
  }
  const refs = new Set<string>()
  const targets = new Set<string>()
  for (const item of value) {
    const target = item.targetRef.toLowerCase()
    if (refs.has(item.provenanceRef) || targets.has(target)) {
      throw new Error('INVALID_COMMITTED_MANUAL_PAK_INSTALL_CANDIDATES')
    }
    refs.add(item.provenanceRef)
    targets.add(target)
  }
  return value
}
