import { MAX_ID_LENGTH, MAX_STABLE_KEY_LENGTH } from './contractConstants'
import { Digest, KnownDigest, validateDigest } from './digest'
import { PackageProvenance, TargetKind, isPackageProvenance, validateTargetKind } from './target'
import {
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isBoundedIdentifier,
  isBoundedString,
  isPlainRecord,
  valid
} from './validation'

export interface PackageIdentityComponents {
  readonly target: TargetKind
  readonly provenance: PackageProvenance
  readonly observationRootId: string
  readonly workshopAppId?: string
  readonly workshopItemId?: string
  readonly packageDirectoryEvidence?: string
  readonly declaredPackageName?: string
  readonly infoJsonDigest: Digest
}

export type StableIdentityAnchor =
  | {
      readonly kind: 'workshop-item'
      readonly workshopAppId: string
      readonly workshopItemId: string
    }
  | {
      readonly kind: 'content-and-directory'
      readonly contentSnapshotDigest: KnownDigest
      readonly packageDirectoryEvidence: string
    }

export interface PackageIdentityCandidate {
  readonly components: PackageIdentityComponents
  readonly anchor?: StableIdentityAnchor
}

export type PackageIdentity =
  | {
      readonly kind: 'stable'
      readonly stableKey: string
      readonly candidate: PackageIdentityCandidate & { readonly anchor: StableIdentityAnchor }
    }
  | {
      readonly kind: 'observation-only'
      readonly observationId: string
      readonly candidate: PackageIdentityCandidate
    }
  | {
      readonly kind: 'ambiguous'
      readonly candidates: readonly PackageIdentityCandidate[]
      readonly diagnosticIds: readonly string[]
    }

const isSafeRelativeEvidence = (value: unknown): value is string => {
  if (
    !isBoundedString(value, MAX_ID_LENGTH) ||
    value.includes('\u0000') ||
    value.includes('\\') ||
    /^(?:[A-Za-z]:|\/)/.test(value)
  )
    return false
  const segments = value.split('/')
  return segments.every((segment) => segment.length > 0 && segment !== '.' && segment !== '..')
}

const validateComponents = (
  value: unknown
): ContractValidationResult<PackageIdentityComponents> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, [
      'target',
      'provenance',
      'observationRootId',
      'infoJsonDigest',
      ...Object.keys(value).filter((key) =>
        [
          'workshopAppId',
          'workshopItemId',
          'packageDirectoryEvidence',
          'declaredPackageName'
        ].includes(key)
      )
    ])
  ) {
    return invalid(
      'IDENTITY_COMPONENTS_SHAPE_INVALID',
      [],
      'Identity components have an unexpected field'
    )
  }
  const target = validateTargetKind(value.target)
  const digest = validateDigest(value.infoJsonDigest)
  if (
    !target.ok ||
    !isPackageProvenance(value.provenance) ||
    !isBoundedIdentifier(value.observationRootId) ||
    !digest.ok
  ) {
    return invalid('IDENTITY_COMPONENTS_INVALID', [], 'Identity components are invalid')
  }
  for (const key of ['workshopAppId', 'workshopItemId', 'declaredPackageName'] as const) {
    if (value[key] !== undefined && !isBoundedIdentifier(value[key]))
      return invalid('IDENTITY_COMPONENT_INVALID', [key], 'Identity component is not bounded')
  }
  if (
    value.packageDirectoryEvidence !== undefined &&
    !isSafeRelativeEvidence(value.packageDirectoryEvidence)
  )
    return invalid(
      'IDENTITY_DIRECTORY_EVIDENCE_INVALID',
      ['packageDirectoryEvidence'],
      'Directory evidence must not be an absolute path'
    )
  const workshopAppId = typeof value.workshopAppId === 'string' ? value.workshopAppId : undefined
  const workshopItemId = typeof value.workshopItemId === 'string' ? value.workshopItemId : undefined
  const packageDirectoryEvidence =
    typeof value.packageDirectoryEvidence === 'string' ? value.packageDirectoryEvidence : undefined
  const declaredPackageName =
    typeof value.declaredPackageName === 'string' ? value.declaredPackageName : undefined
  return valid({
    target: target.value,
    provenance: value.provenance,
    observationRootId: value.observationRootId,
    ...(workshopAppId === undefined ? {} : { workshopAppId }),
    ...(workshopItemId === undefined ? {} : { workshopItemId }),
    ...(packageDirectoryEvidence === undefined ? {} : { packageDirectoryEvidence }),
    ...(declaredPackageName === undefined ? {} : { declaredPackageName }),
    infoJsonDigest: digest.value
  })
}

const validateAnchor = (
  value: unknown,
  components: PackageIdentityComponents
): ContractValidationResult<StableIdentityAnchor> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string')
    return invalid('IDENTITY_ANCHOR_INVALID', [], 'Identity anchor must be discriminated')
  if (value.kind === 'workshop-item') {
    if (
      !hasExactKeys(value, ['kind', 'workshopAppId', 'workshopItemId']) ||
      !isBoundedIdentifier(value.workshopAppId) ||
      !isBoundedIdentifier(value.workshopItemId) ||
      components.workshopAppId !== value.workshopAppId ||
      components.workshopItemId !== value.workshopItemId
    ) {
      return invalid(
        'IDENTITY_ANCHOR_MISMATCH',
        [],
        'Workshop identity anchor does not match components'
      )
    }
    return valid({
      kind: 'workshop-item',
      workshopAppId: value.workshopAppId,
      workshopItemId: value.workshopItemId
    })
  }
  if (value.kind === 'content-and-directory') {
    const digest = validateDigest(value.contentSnapshotDigest)
    if (
      !hasExactKeys(value, ['kind', 'contentSnapshotDigest', 'packageDirectoryEvidence']) ||
      !digest.ok ||
      digest.value.kind !== 'known' ||
      !isSafeRelativeEvidence(value.packageDirectoryEvidence) ||
      components.packageDirectoryEvidence !== value.packageDirectoryEvidence
    ) {
      return invalid(
        'IDENTITY_ANCHOR_MISMATCH',
        [],
        'Content/directory identity anchor does not match components'
      )
    }
    return valid({
      kind: 'content-and-directory',
      contentSnapshotDigest: digest.value,
      packageDirectoryEvidence: value.packageDirectoryEvidence
    })
  }
  return invalid('CONTRACT_DISCRIMINANT_UNKNOWN', ['kind'], 'Unknown identity anchor')
}

export const createStablePackageKey = (
  candidate: PackageIdentityCandidate
): ContractValidationResult<string> => {
  const validated = validateCandidate(candidate)
  if (!validated.ok) return validated
  const normalized = validated.value
  const components = normalized.components
  if (normalized.anchor === undefined)
    return invalid('IDENTITY_ANCHOR_REQUIRED', [], 'Stable identity requires an anchor')

  const encode = (value: string): string => `${value.length}:${value}`
  const encodeOptional = (value: string | undefined): string =>
    value === undefined ? '0:' : `1:${encode(value)}`
  const encodeDigest = (value: Digest): string =>
    value.kind === 'known' ? `known:${encode(value.value)}` : value.kind
  const anchor =
    normalized.anchor.kind === 'workshop-item'
      ? `workshop:${encode(normalized.anchor.workshopAppId)}:${encode(normalized.anchor.workshopItemId)}`
      : `content:${encode(normalized.anchor.contentSnapshotDigest.value)}:directory:${encode(normalized.anchor.packageDirectoryEvidence)}`
  const key = [
    'palguard-id-v1',
    `target=${encode(components.target)}`,
    `provenance=${encode(components.provenance)}`,
    `root=${encode(components.observationRootId)}`,
    `workshopApp=${encodeOptional(components.workshopAppId)}`,
    `workshopItem=${encodeOptional(components.workshopItemId)}`,
    `directory=${encodeOptional(components.packageDirectoryEvidence)}`,
    `name=${encodeOptional(components.declaredPackageName)}`,
    `infoDigest=${encode(encodeDigest(components.infoJsonDigest))}`,
    `anchor=${encode(anchor)}`
  ].join('|')
  return key.length <= MAX_STABLE_KEY_LENGTH
    ? valid(key)
    : invalid('IDENTITY_KEY_LIMIT_EXCEEDED', [], 'Stable identity key exceeds its bound')
}

export const buildStablePackageKey = createStablePackageKey

const validateCandidate = (value: unknown): ContractValidationResult<PackageIdentityCandidate> => {
  if (
    !isPlainRecord(value) ||
    !Object.prototype.hasOwnProperty.call(value, 'components') ||
    Object.keys(value).some((key) => key !== 'components' && key !== 'anchor')
  )
    return invalid('IDENTITY_CANDIDATE_INVALID', [], 'Identity candidate has an unexpected field')
  const components = validateComponents(value.components)
  if (!components.ok) return components
  if (value.anchor === undefined) return valid({ components: components.value })
  const anchor = validateAnchor(value.anchor, components.value)
  return anchor.ok ? valid({ components: components.value, anchor: anchor.value }) : anchor
}

export const validatePackageIdentityCandidate = validateCandidate

export const validatePackageIdentity = (
  value: unknown
): ContractValidationResult<PackageIdentity> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string')
    return invalid('IDENTITY_INVALID', [], 'Package identity must be discriminated')
  if (value.kind === 'stable') {
    if (
      !hasExactKeys(value, ['kind', 'stableKey', 'candidate']) ||
      typeof value.stableKey !== 'string' ||
      value.stableKey.length === 0 ||
      value.stableKey.length > MAX_STABLE_KEY_LENGTH
    )
      return invalid('IDENTITY_STABLE_SHAPE_INVALID', [], 'Stable identity shape is invalid')
    const candidate = validateCandidate(value.candidate)
    if (!candidate.ok || candidate.value.anchor === undefined)
      return invalid(
        'IDENTITY_STABLE_ANCHOR_INVALID',
        ['candidate'],
        'Stable identity requires a permitted anchor'
      )
    const key = createStablePackageKey(candidate.value)
    if (!key.ok || key.value !== value.stableKey)
      return invalid(
        'IDENTITY_STABLE_KEY_INVALID',
        ['stableKey'],
        'Stable key does not match candidate anchor'
      )
    return valid({
      kind: 'stable',
      stableKey: value.stableKey,
      candidate: candidate.value as PackageIdentityCandidate & {
        readonly anchor: StableIdentityAnchor
      }
    })
  }
  if (value.kind === 'observation-only') {
    if (
      !hasExactKeys(value, ['kind', 'observationId', 'candidate']) ||
      !isBoundedIdentifier(value.observationId)
    )
      return invalid(
        'IDENTITY_OBSERVATION_SHAPE_INVALID',
        [],
        'Observation-only identity shape is invalid'
      )
    const candidate = validateCandidate(value.candidate)
    if (!candidate.ok) return candidate
    if (candidate.value.anchor !== undefined)
      return invalid(
        'IDENTITY_OBSERVATION_ANCHOR_FORBIDDEN',
        ['candidate', 'anchor'],
        'Observation-only identity cannot declare a stable anchor'
      )
    return valid({
      kind: 'observation-only',
      observationId: value.observationId,
      candidate: candidate.value
    })
  }
  if (value.kind === 'ambiguous') {
    if (
      !hasExactKeys(value, ['kind', 'candidates', 'diagnosticIds']) ||
      !Array.isArray(value.candidates) ||
      value.candidates.length < 2 ||
      value.candidates.length > MAX_ID_LENGTH ||
      !Array.isArray(value.diagnosticIds) ||
      value.diagnosticIds.length === 0 ||
      value.diagnosticIds.some((id) => !isBoundedIdentifier(id)) ||
      new Set(value.diagnosticIds).size !== value.diagnosticIds.length
    )
      return invalid(
        'IDENTITY_AMBIGUOUS_SHAPE_INVALID',
        [],
        'Ambiguous identity must preserve candidates and diagnostics'
      )
    const candidates: PackageIdentityCandidate[] = []
    for (let index = 0; index < value.candidates.length; index += 1) {
      const candidate = validateCandidate(value.candidates[index])
      if (!candidate.ok)
        return invalid(
          'IDENTITY_CANDIDATE_INVALID',
          ['candidates', index],
          'Ambiguous candidate is invalid'
        )
      candidates.push(candidate.value)
    }
    return valid({ kind: 'ambiguous', candidates, diagnosticIds: value.diagnosticIds })
  }
  return invalid('CONTRACT_DISCRIMINANT_UNKNOWN', ['kind'], 'Unknown identity variant')
}
