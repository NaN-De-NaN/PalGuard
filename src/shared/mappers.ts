import { DetectionDiagnostic } from './diagnostics'
import { EvidenceReference } from './evidence'
import { PackageIdentityCandidate } from './identity'
import { infoJsonParseResultToSummary } from './metadata'
import { DetectedPackageDto, DetectionResponseDto } from './dto'
import { validateDetectedPackageDto, validateDetectionResponseDto } from './dtoValidators'
import {
  DetectedPackageSnapshot,
  SnapshotValidationContext,
  validateDetectedPackageSnapshot
} from './snapshot'
import { ContractValidationResult, invalid, isBoundedString, valid } from './validation'
import { CONTRACT_NAME, CONTRACT_VERSION } from './contractVersion'

export interface DetectionResultForMapping {
  readonly kind: 'complete' | 'partial' | 'fatal'
  readonly packages: readonly DetectedPackageSnapshot[]
  readonly diagnostics: readonly DetectionDiagnostic[]
  readonly evidenceRegistry: readonly EvidenceReference[]
}

const unknownStringPresence = { kind: 'unknown' } as const

const candidateForSummary = (
  identity: DetectedPackageSnapshot['identity']
): PackageIdentityCandidate | undefined => {
  if (identity.kind === 'ambiguous') return undefined
  return identity.candidate
}

const packageNameFromSnapshot = (
  snapshot: DetectedPackageSnapshot
): DetectedPackageDto['identitySummary']['packageName'] => {
  if (snapshot.identity.kind === 'ambiguous' || snapshot.infoJson.kind !== 'parsed')
    return unknownStringPresence
  return snapshot.infoJson.projection.packageName
}

const installRuleFromSnapshot = (
  snapshot: DetectedPackageSnapshot
): DetectedPackageDto['installRuleSummary'] => {
  if (snapshot.infoJson.kind !== 'parsed') return unknownStringPresence
  return snapshot.infoJson.projection.installRule
}

const infoJsonSummaryFromSnapshot = (
  snapshot: DetectedPackageSnapshot
): DetectedPackageDto['infoJsonSummary'] => {
  const summary = infoJsonParseResultToSummary(snapshot.infoJson)
  if (snapshot.identity.kind !== 'ambiguous' || summary.kind !== 'observed') return summary
  return { ...summary, packageName: unknownStringPresence }
}

const candidateDigest = (
  identity: DetectedPackageSnapshot['identity']
): DetectedPackageDto['identitySummary']['infoJsonDigest'] => {
  const candidate = candidateForSummary(identity)
  return candidate === undefined ? { kind: 'unknown' } : candidate.components.infoJsonDigest
}

const candidateWorkshopId = (
  identity: DetectedPackageSnapshot['identity']
): DetectedPackageDto['identitySummary']['workshopItemId'] => {
  const candidate = candidateForSummary(identity)
  return candidate?.components.workshopItemId === undefined
    ? { kind: 'unknown' }
    : { kind: 'present', value: candidate.components.workshopItemId }
}

const displayReferenceFor = (snapshot: DetectedPackageSnapshot): string => {
  if (snapshot.identity.kind === 'ambiguous') return `observation:${snapshot.observationId}`
  const components = snapshot.identity.candidate.components
  if (components.declaredPackageName !== undefined) return components.declaredPackageName
  if (components.workshopItemId !== undefined) return `workshop-item:${components.workshopItemId}`
  if (components.packageDirectoryEvidence !== undefined)
    return `directory:${components.packageDirectoryEvidence}`
  return `observation:${snapshot.observationId}`
}

export const mapDetectedPackageToDto = (
  snapshot: unknown,
  evidenceRegistry: readonly EvidenceReference[],
  context: SnapshotValidationContext
): ContractValidationResult<DetectedPackageDto> => {
  const source = validateDetectedPackageSnapshot(snapshot, evidenceRegistry, context)
  if (!source.ok) return source
  const displayReference = displayReferenceFor(source.value)
  if (!isBoundedString(displayReference, 256))
    return invalid(
      'DTO_DISPLAY_REFERENCE_INVALID',
      ['displayReference'],
      'Display reference is not bounded'
    )
  const dto: DetectedPackageDto = {
    observationId: source.value.observationId,
    displayReference,
    target: source.value.target,
    provenance: source.value.provenance,
    technology: source.value.technology,
    identity: source.value.identity,
    authoritySummary: source.value.authority,
    evidenceIds: source.value.evidenceIds,
    state: {
      support: source.value.support,
      validation: source.value.validation,
      availability: source.value.availability,
      lifecycle: source.value.lifecycle,
      processRace: source.value.processRace
    },
    identitySummary: {
      packageName: packageNameFromSnapshot(source.value),
      workshopItemId: candidateWorkshopId(source.value.identity),
      infoJsonDigest: candidateDigest(source.value.identity),
      packageContentSnapshotDigest: source.value.packageContentSnapshotDigest
    },
    infoJsonSummary: infoJsonSummaryFromSnapshot(source.value),
    installRuleSummary: installRuleFromSnapshot(source.value),
    installManifestSummary: source.value.installManifest,
    artifactGroupCount: source.value.artifacts.length,
    dependencyCount: source.value.dependencies.length,
    diagnosticIds: source.value.diagnosticIds
  }
  return validateDetectedPackageDto(dto, evidenceRegistry)
}

const mapDiagnostic = (diagnostic: DetectionDiagnostic): DetectionDiagnostic => ({
  id: diagnostic.id,
  code: diagnostic.code,
  severity: diagnostic.severity,
  scope: diagnostic.scope,
  subjectRef: diagnostic.subjectRef,
  evidenceIds: diagnostic.evidenceIds,
  userMessageKey: diagnostic.userMessageKey,
  technicalDetail: diagnostic.technicalDetail,
  blockingEffect: diagnostic.blockingEffect
})

export const mapDetectionResultToDto = (
  result: DetectionResultForMapping,
  generatedAtUtc = '1970-01-01T00:00:00.000Z'
): ContractValidationResult<DetectionResponseDto> => {
  if (result.kind === 'fatal' && result.packages.length !== 0)
    return invalid(
      'FATAL_PACKAGES_FORBIDDEN',
      ['packages'],
      'Fatal mapping input cannot contain packages'
    )
  const packages: DetectedPackageDto[] = []
  const packageObservationIds = result.packages.map(
    (packageSnapshot) => packageSnapshot.observationId
  )
  const diagnosticRegistry = result.diagnostics.map((diagnostic) => ({
    id: diagnostic.id,
    code: diagnostic.code
  }))
  for (let index = 0; index < result.packages.length; index += 1) {
    const source = result.packages[index]
    if (source === undefined)
      return invalid('MAPPER_INPUT_INVALID', ['packages', index], 'Package snapshot is missing')
    const mapped = mapDetectedPackageToDto(source, result.evidenceRegistry, {
      packageObservationIds,
      diagnosticRegistry
    })
    if (!mapped.ok)
      return {
        ok: false,
        issues: mapped.issues.map((issue) => ({
          ...issue,
          path: ['packages', index, ...issue.path]
        }))
      }
    packages.push(mapped.value)
  }
  const diagnostics = result.diagnostics.map(mapDiagnostic)
  const response: DetectionResponseDto = {
    contract: { name: CONTRACT_NAME, version: CONTRACT_VERSION },
    outcome: result.kind,
    generatedAtUtc,
    evidenceRegistry: result.evidenceRegistry,
    result:
      result.kind === 'fatal' ? { kind: 'fatal', packages: [] } : { kind: result.kind, packages },
    diagnostics
  }
  const validated = validateDetectionResponseDto(response)
  if (!validated.ok) return validated
  return valid(validated.value)
}
