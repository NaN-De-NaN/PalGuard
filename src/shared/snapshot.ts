import { MAX_ARRAY_ITEMS, MAX_EVIDENCE_IDS_PER_SUBJECT } from './contractConstants'
import { validateArtifactGroups, ArtifactGroupObservation } from './artifacts'
import { validateAuthoritySummary, AuthoritySummary } from './authority'
import { validateDependencies, DependencyObservation } from './dependencies'
import { validateEvidenceIds, EvidenceRegistryId, EvidenceReference } from './evidence'
import { validatePackageIdentity, PackageIdentity } from './identity'
import { validateInfoJsonParseResult, InfoJsonParseResult } from './metadata'
import { validateInstallManifestSummary, InstallManifestObservation } from './installManifest'
import { Digest, validateDigest } from './digest'
import {
  AvailabilityState,
  LifecycleObservation,
  ProcessRaceState,
  SupportState,
  ValidationState,
  validateAvailabilityState,
  validateLifecycleObservation,
  validateProcessRaceState,
  validateSupportState,
  validateValidationState
} from './state'
import {
  isModTechnology,
  ModTechnology,
  PackageProvenance,
  TargetKind,
  isPackageProvenance,
  validateTargetKind
} from './target'
import {
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isBoundedIdentifier,
  isPlainRecord,
  isUtcTimestamp,
  valid
} from './validation'

export interface DetectionContextSummary {
  readonly target: TargetKind
  readonly approvedRootId: string
  readonly startedAtUtc: string
  readonly completedAtUtc?: string
}

export interface DetectedPackageSnapshot {
  readonly observationId: string
  readonly identity: PackageIdentity
  readonly target: TargetKind
  readonly provenance: readonly PackageProvenance[]
  readonly technology: readonly ModTechnology[]
  readonly packageContentSnapshotDigest: Digest
  readonly infoJson: InfoJsonParseResult
  readonly installManifest: InstallManifestObservation
  readonly authority: AuthoritySummary
  readonly support: SupportState
  readonly validation: ValidationState
  readonly availability: AvailabilityState
  readonly lifecycle: LifecycleObservation
  readonly processRace: ProcessRaceState
  readonly artifacts: readonly ArtifactGroupObservation[]
  readonly dependencies: readonly DependencyObservation[]
  readonly evidenceIds: readonly EvidenceRegistryId[]
  readonly diagnosticIds: readonly string[]
}

const validateIds = (
  value: unknown,
  path: readonly (string | number)[]
): ContractValidationResult<readonly string[]> => {
  if (
    !Array.isArray(value) ||
    value.length > MAX_EVIDENCE_IDS_PER_SUBJECT ||
    value.some((id) => !isBoundedIdentifier(id))
  )
    return invalid('ID_COLLECTION_INVALID', path, 'ID collection is invalid or exceeds its bound')
  return valid(value)
}

const validateProvenance = (
  value: unknown
): ContractValidationResult<readonly PackageProvenance[]> => {
  if (
    !Array.isArray(value) ||
    value.length === 0 ||
    value.length > 4 ||
    value.some((item) => !isPackageProvenance(item))
  )
    return invalid('PROVENANCE_INVALID', ['provenance'], 'Provenance candidates are invalid')
  return valid(value)
}

const validateTechnology = (value: unknown): ContractValidationResult<readonly ModTechnology[]> => {
  if (
    !Array.isArray(value) ||
    value.length === 0 ||
    value.length > 6 ||
    value.some((item) => !isModTechnology(item))
  )
    return invalid('TECHNOLOGY_INVALID', ['technology'], 'Technology observations are invalid')
  return valid(value)
}

export const validateDetectedPackageSnapshot = (
  value: unknown,
  registry: readonly EvidenceReference[]
): ContractValidationResult<DetectedPackageSnapshot> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, [
      'observationId',
      'identity',
      'target',
      'provenance',
      'technology',
      'packageContentSnapshotDigest',
      'infoJson',
      'installManifest',
      'authority',
      'support',
      'validation',
      'availability',
      'lifecycle',
      'processRace',
      'artifacts',
      'dependencies',
      'evidenceIds',
      'diagnosticIds'
    ])
  ) {
    return invalid(
      'SNAPSHOT_SHAPE_INVALID',
      [],
      'Detected package snapshot has an unexpected field'
    )
  }
  if (!isBoundedIdentifier(value.observationId))
    return invalid('SNAPSHOT_ID_INVALID', ['observationId'], 'Observation ID is invalid')
  const identity = validatePackageIdentity(value.identity)
  const target = validateTargetKind(value.target)
  const provenance = validateProvenance(value.provenance)
  const technology = validateTechnology(value.technology)
  const digest = validateDigest(value.packageContentSnapshotDigest)
  const infoJson = validateInfoJsonParseResult(value.infoJson)
  const manifest = validateInstallManifestSummary(value.installManifest)
  const authority = validateAuthoritySummary(value.authority)
  const support = validateSupportState(value.support)
  const validation = validateValidationState(value.validation)
  const availability = validateAvailabilityState(value.availability)
  const lifecycle = validateLifecycleObservation(value.lifecycle)
  const processRace = validateProcessRaceState(value.processRace)
  const artifacts = validateArtifactGroups(value.artifacts)
  const dependencies = validateDependencies(value.dependencies)
  const evidenceIds = validateEvidenceIds(value.evidenceIds, registry)
  const diagnosticIds = validateIds(value.diagnosticIds, ['diagnosticIds'])
  if (!identity.ok) return identity
  if (!target.ok) return target
  if (!provenance.ok) return provenance
  if (!technology.ok) return technology
  if (!digest.ok) return digest
  if (!infoJson.ok) return infoJson
  if (!manifest.ok) return manifest
  if (!authority.ok) return authority
  if (!support.ok) return support
  if (!validation.ok) return validation
  if (!availability.ok) return availability
  if (!lifecycle.ok) return lifecycle
  if (!processRace.ok) return processRace
  if (!artifacts.ok) return artifacts
  if (!dependencies.ok) return dependencies
  if (!evidenceIds.ok) return evidenceIds
  if (!diagnosticIds.ok) return diagnosticIds
  if (
    identity.value.kind === 'stable' &&
    identity.value.candidate.components.target !== target.value
  )
    return invalid(
      'IDENTITY_TARGET_MISMATCH',
      ['identity'],
      'Identity target must match package target'
    )
  if (
    identity.value.kind === 'observation-only' &&
    identity.value.candidate.components.target !== target.value
  )
    return invalid(
      'IDENTITY_TARGET_MISMATCH',
      ['identity'],
      'Identity target must match package target'
    )
  if (
    identity.value.kind === 'ambiguous' &&
    identity.value.candidates.some((candidate) => candidate.components.target !== target.value)
  )
    return invalid(
      'IDENTITY_TARGET_MISMATCH',
      ['identity'],
      'All identity candidates must retain the explicit target'
    )
  if (identity.value.kind === 'ambiguous' && identity.value.candidates.length > MAX_ARRAY_ITEMS)
    return invalid(
      'IDENTITY_LIMIT_EXCEEDED',
      ['identity', 'candidates'],
      'Identity candidates exceed the bound'
    )
  return valid({
    observationId: value.observationId,
    identity: identity.value,
    target: target.value,
    provenance: provenance.value,
    technology: technology.value,
    packageContentSnapshotDigest: digest.value,
    infoJson: infoJson.value,
    installManifest: manifest.value,
    authority: authority.value,
    support: support.value,
    validation: validation.value,
    availability: availability.value,
    lifecycle: lifecycle.value,
    processRace: processRace.value,
    artifacts: artifacts.value,
    dependencies: dependencies.value,
    evidenceIds: evidenceIds.value,
    diagnosticIds: diagnosticIds.value
  })
}

export const validateDetectionContextSummary = (
  value: unknown
): ContractValidationResult<DetectionContextSummary> => {
  if (
    !isPlainRecord(value) ||
    Object.keys(value).some(
      (key) => !['target', 'approvedRootId', 'startedAtUtc', 'completedAtUtc'].includes(key)
    ) ||
    !('target' in value) ||
    !('approvedRootId' in value) ||
    !('startedAtUtc' in value)
  )
    return invalid('CONTEXT_SUMMARY_INVALID', [], 'Detection context summary is invalid')
  const target = validateTargetKind(value.target)
  if (
    !target.ok ||
    !isBoundedIdentifier(value.approvedRootId) ||
    !isUtcTimestamp(value.startedAtUtc) ||
    (value.completedAtUtc !== undefined && !isUtcTimestamp(value.completedAtUtc))
  )
    return invalid('CONTEXT_SUMMARY_INVALID', [], 'Detection context summary values are invalid')
  return valid({
    target: target.value,
    approvedRootId: value.approvedRootId,
    startedAtUtc: value.startedAtUtc,
    ...(value.completedAtUtc === undefined ? {} : { completedAtUtc: value.completedAtUtc })
  })
}
