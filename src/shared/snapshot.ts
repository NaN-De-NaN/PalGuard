import {
  MAX_ARRAY_ITEMS,
  MAX_DIAGNOSTICS,
  MAX_EVIDENCE_IDS_PER_SUBJECT,
  MAX_PACKAGES
} from './contractConstants'
import { validateArtifactGroups, ArtifactGroupObservation } from './artifacts'
import { validateAuthoritySummary, AuthoritySummary } from './authority'
import { validateDependencies, DependencyObservation } from './dependencies'
import { validateEvidenceIds, EvidenceRegistryId, EvidenceReference } from './evidence'
import { validatePackageIdentity, PackageIdentity } from './identity'
import { validateInfoJsonParseResult, InfoJsonParseResult } from './metadata'
import {
  DiagnosticCode,
  DetectionDiagnostic,
  isDiagnosticCode,
  requiredDiagnosticCodesForSnapshot
} from './diagnostics'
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

export interface SnapshotValidationContext {
  readonly packageObservationIds: readonly string[]
  readonly diagnosticRegistry: readonly Pick<DetectionDiagnostic, 'id' | 'code'>[]
}

export const validateSnapshotValidationContext = (
  value: unknown,
  currentObservationId: string
): ContractValidationResult<SnapshotValidationContext> => {
  if (!isBoundedIdentifier(currentObservationId))
    return invalid(
      'SNAPSHOT_CURRENT_OBSERVATION_ID_INVALID',
      [],
      'Current snapshot observation ID is invalid'
    )
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, ['packageObservationIds', 'diagnosticRegistry'])
  )
    return invalid(
      'SNAPSHOT_VALIDATION_CONTEXT_SHAPE_INVALID',
      [],
      'Snapshot validation context has an unexpected field'
    )
  if (
    !Array.isArray(value.packageObservationIds) ||
    value.packageObservationIds.length > MAX_PACKAGES ||
    value.packageObservationIds.some((id) => !isBoundedIdentifier(id))
  )
    return invalid(
      'SNAPSHOT_PACKAGE_REGISTRY_INVALID',
      ['packageObservationIds'],
      'Package observation IDs are invalid or exceed their bound'
    )
  if (new Set(value.packageObservationIds).size !== value.packageObservationIds.length)
    return invalid(
      'SNAPSHOT_PACKAGE_ID_DUPLICATE',
      ['packageObservationIds'],
      'Package observation IDs must be unique'
    )
  if (!value.packageObservationIds.includes(currentObservationId))
    return invalid(
      'SNAPSHOT_CURRENT_OBSERVATION_MISSING',
      ['packageObservationIds'],
      'Current snapshot observation ID must be present in the package registry'
    )
  if (!Array.isArray(value.diagnosticRegistry) || value.diagnosticRegistry.length > MAX_DIAGNOSTICS)
    return invalid(
      'SNAPSHOT_DIAGNOSTIC_REGISTRY_INVALID',
      ['diagnosticRegistry'],
      'Diagnostic registry is invalid or exceeds its bound'
    )
  const diagnosticRegistry: Array<Pick<DetectionDiagnostic, 'id' | 'code'>> = []
  const diagnosticIds = new Set<string>()
  for (let index = 0; index < value.diagnosticRegistry.length; index += 1) {
    const entry = value.diagnosticRegistry[index]
    if (
      !isPlainRecord(entry) ||
      !hasExactKeys(entry, ['id', 'code']) ||
      !isBoundedIdentifier(entry.id) ||
      !isDiagnosticCode(entry.code)
    )
      return invalid(
        'SNAPSHOT_DIAGNOSTIC_REGISTRY_ENTRY_INVALID',
        ['diagnosticRegistry', index],
        'Diagnostic registry entry must contain a bounded ID and known code'
      )
    if (diagnosticIds.has(entry.id))
      return invalid(
        'SNAPSHOT_DIAGNOSTIC_ID_DUPLICATE',
        ['diagnosticRegistry', index, 'id'],
        'Diagnostic registry IDs must be unique'
      )
    diagnosticIds.add(entry.id)
    diagnosticRegistry.push({ id: entry.id, code: entry.code })
  }
  return valid({
    packageObservationIds: [...value.packageObservationIds],
    diagnosticRegistry
  })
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
    value.some((item) => !isPackageProvenance(item)) ||
    new Set(value).size !== value.length
  )
    return invalid('PROVENANCE_INVALID', ['provenance'], 'Provenance candidates are invalid')
  return valid(value)
}

const validateTechnology = (value: unknown): ContractValidationResult<readonly ModTechnology[]> => {
  if (
    !Array.isArray(value) ||
    value.length === 0 ||
    value.length > 6 ||
    value.some((item) => !isModTechnology(item)) ||
    new Set(value).size !== value.length
  )
    return invalid('TECHNOLOGY_INVALID', ['technology'], 'Technology observations are invalid')
  return valid(value)
}

export const validateDetectedPackageSnapshot = (
  value: unknown,
  registry: readonly EvidenceReference[],
  context: SnapshotValidationContext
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
  const validatedContext = validateSnapshotValidationContext(context, value.observationId)
  if (!validatedContext.ok) return validatedContext
  const packageObservationIds = new Set(validatedContext.value.packageObservationIds)
  const diagnosticRegistry = validatedContext.value.diagnosticRegistry
  const identity = validatePackageIdentity(value.identity)
  const target = validateTargetKind(value.target)
  const provenance = validateProvenance(value.provenance)
  const technology = validateTechnology(value.technology)
  const digest = validateDigest(value.packageContentSnapshotDigest)
  const infoJson = validateInfoJsonParseResult(value.infoJson, diagnosticRegistry)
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
  if (new Set(diagnosticIds.value).size !== diagnosticIds.value.length)
    return invalid(
      'DIAGNOSTIC_ID_DUPLICATE',
      ['diagnosticIds'],
      'Package diagnostic IDs must be unique'
    )
  const packageDiagnosticIds = new Set(diagnosticIds.value)
  const diagnosticCodeById = new Map(
    diagnosticRegistry.map((diagnostic) => [diagnostic.id, diagnostic.code])
  )
  if (diagnosticIds.value.some((id) => !diagnosticCodeById.has(id)))
    return invalid(
      'DIAGNOSTIC_REFERENCE_INVALID',
      ['diagnosticIds'],
      'Package diagnostic ID must resolve to a top-level diagnostic'
    )
  const requireDiagnosticCode = (code: DiagnosticCode): boolean =>
    diagnosticIds.value.some((id) => diagnosticCodeById.get(id) === code)
  if (infoJson.value.kind !== 'parsed' && infoJson.value.kind !== 'not-observed') {
    for (const id of infoJson.value.diagnosticIds) {
      if (!packageDiagnosticIds.has(id))
        return invalid(
          'DIAGNOSTIC_REFERENCE_INVALID',
          ['infoJson', 'diagnosticIds'],
          'Info.json diagnostic ID must be a package diagnostic ID'
        )
    }
  }
  const snapshot: DetectedPackageSnapshot = {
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
  }
  for (const code of requiredDiagnosticCodesForSnapshot(snapshot)) {
    if (!requireDiagnosticCode(code))
      return invalid(
        'SNAPSHOT_REQUIRED_DIAGNOSTIC_INVALID',
        ['diagnosticIds'],
        `Snapshot fact requires diagnostic code ${code}`
      )
  }
  if (identity.value.kind === 'ambiguous') {
    for (const id of identity.value.diagnosticIds) {
      if (!packageDiagnosticIds.has(id))
        return invalid(
          'DIAGNOSTIC_REFERENCE_INVALID',
          ['identity', 'diagnosticIds'],
          'Ambiguous identity diagnostic ID must be a package diagnostic ID'
        )
      if (diagnosticRegistry !== undefined && !diagnosticCodeById.has(id))
        return invalid(
          'DIAGNOSTIC_REFERENCE_INVALID',
          ['identity', 'diagnosticIds'],
          'Ambiguous identity diagnostic ID must resolve to a top-level diagnostic'
        )
    }
  }
  for (let index = 0; index < dependencies.value.length; index += 1) {
    const dependency = dependencies.value[index]
    if (dependency === undefined) continue
    for (const id of dependency.diagnosticIds) {
      if (!packageDiagnosticIds.has(id))
        return invalid(
          'DIAGNOSTIC_REFERENCE_INVALID',
          ['dependencies', index, 'diagnosticIds'],
          'Dependency diagnostic ID must be a package diagnostic ID'
        )
      if (diagnosticRegistry !== undefined && !diagnosticCodeById.has(id))
        return invalid(
          'DIAGNOSTIC_REFERENCE_INVALID',
          ['dependencies', index, 'diagnosticIds'],
          'Dependency diagnostic ID must resolve to a top-level diagnostic'
        )
    }
    if (dependency.candidateObservationIds.some((id) => !packageObservationIds.has(id)))
      return invalid(
        'DEPENDENCY_CANDIDATE_REFERENCE_INVALID',
        ['dependencies', index, 'candidateObservationIds'],
        'Dependency candidate observation ID must resolve to a result package'
      )
  }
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
  if (identity.value.kind !== 'ambiguous' && provenance.value.length !== 1)
    return invalid(
      'IDENTITY_PROVENANCE_AMBIGUOUS',
      ['identity'],
      'Multiple provenance observations require an ambiguous identity'
    )
  if (identity.value.kind === 'stable' || identity.value.kind === 'observation-only') {
    if (
      provenance.value.length !== 1 ||
      identity.value.candidate.components.provenance !== provenance.value[0]
    )
      return invalid(
        'IDENTITY_PROVENANCE_MISMATCH',
        ['identity'],
        'Stable or observation-only identity provenance must match the snapshot'
      )
  }
  if (identity.value.kind === 'ambiguous') {
    const candidateProvenance = new Set(
      identity.value.candidates.map((candidate) => candidate.components.provenance)
    )
    const snapshotProvenance = new Set(provenance.value)
    if (
      candidateProvenance.size !== snapshotProvenance.size ||
      [...candidateProvenance].some((item) => !snapshotProvenance.has(item))
    )
      return invalid(
        'IDENTITY_PROVENANCE_MISMATCH',
        ['identity', 'candidates'],
        'Ambiguous identity provenance must match the snapshot provenance set'
      )
  }
  if (
    identity.value.kind === 'stable' &&
    identity.value.candidate.anchor.kind === 'content-and-directory' &&
    (digest.value.kind !== 'known' ||
      digest.value.value !== identity.value.candidate.anchor.contentSnapshotDigest.value)
  )
    return invalid(
      'IDENTITY_CONTENT_DIGEST_MISMATCH',
      ['identity', 'candidate', 'anchor', 'contentSnapshotDigest'],
      'Content/directory anchor digest must match the package snapshot digest'
    )
  if (identity.value.kind === 'ambiguous' && identity.value.candidates.length > MAX_ARRAY_ITEMS)
    return invalid(
      'IDENTITY_LIMIT_EXCEEDED',
      ['identity', 'candidates'],
      'Identity candidates exceed the bound'
    )
  return valid(snapshot)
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
