import {
  MAX_ARRAY_ITEMS,
  MAX_ARTIFACT_GROUPS,
  MAX_DEPENDENCIES,
  MAX_DIAGNOSTICS,
  MAX_DISPLAY_REFERENCE_LENGTH,
  MAX_PACKAGES,
  MAX_RESPONSE_BYTES
} from './contractConstants'
import { validateAuthoritySummary } from './authority'
import { CONTRACT_NAME, CONTRACT_VERSION } from './contractVersion'
import { validateDigest } from './digest'
import { validateEvidenceIds, validateEvidenceRegistry, EvidenceReference } from './evidence'
import { validatePackageIdentity } from './identity'
import { validateInstallManifestSummary } from './installManifest'
import { validateInstallRulePresence, validateUnknownFieldSummary } from './metadata'
import { requiredDiagnosticCodesForDto, validateDiagnostic } from './diagnostics'
import { DetectedPackageDto, DetectionDiagnosticDto, DetectionResponseDto } from './dto'
import {
  validateAvailabilityState,
  validateLifecycleObservation,
  validateProcessRaceState,
  validateSupportState,
  validateValidationState
} from './state'
import {
  isModTechnology,
  isPackageProvenance,
  ModTechnology,
  PackageProvenance,
  validateTargetKind
} from './target'
import {
  ContractValidationIssue,
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isBoundedIdentifier,
  isBoundedString,
  isPlainRecord,
  isUtcTimestamp,
  utf8ByteLength,
  valid
} from './validation'
import { FieldPresence } from './metadataPresence'
import { InfoJsonSummary, InfoJsonParseKind } from './metadata'

const withIssues = <T>(
  issues: readonly ContractValidationIssue[]
): ContractValidationResult<T> => ({ ok: false, issues })

const validateBoundedStringPresence = (
  value: unknown
): ContractValidationResult<FieldPresence<string>> =>
  validateStringPresenceWithGuard(value, (candidate): candidate is string =>
    isBoundedString(candidate, MAX_DISPLAY_REFERENCE_LENGTH)
  )

const validateStringPresenceWithGuard = (
  value: unknown,
  guard: (candidate: unknown) => candidate is string
): ContractValidationResult<FieldPresence<string>> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string')
    return invalid('FIELD_PRESENCE_INVALID', [], 'String presence must be discriminated')
  if (value.kind === 'present') {
    return hasExactKeys(value, ['kind', 'value']) && guard(value.value)
      ? valid({ kind: 'present', value: value.value })
      : invalid('FIELD_PRESENCE_INVALID', [], 'Present string is invalid')
  }
  return hasExactKeys(value, ['kind']) &&
    (value.kind === 'absent' || value.kind === 'unknown' || value.kind === 'not-observed')
    ? valid({ kind: value.kind })
    : invalid('FIELD_PRESENCE_INVALID', [], 'String absence variant is invalid')
}

const validateStringList = (
  value: unknown,
  maxItems = MAX_ARRAY_ITEMS
): ContractValidationResult<readonly string[]> => {
  if (
    !Array.isArray(value) ||
    value.length > maxItems ||
    value.some((item) => !isBoundedIdentifier(item))
  )
    return invalid('STRING_LIST_INVALID', [], 'String list is invalid or exceeds its bound')
  return valid(value)
}

const validateTechnologyList = (
  value: unknown
): ContractValidationResult<readonly ModTechnology[]> => {
  if (
    !Array.isArray(value) ||
    value.length === 0 ||
    value.length > 6 ||
    value.some((item) => !isModTechnology(item)) ||
    new Set(value).size !== value.length
  )
    return invalid('TECHNOLOGY_INVALID', [], 'Technology list is invalid or duplicated')
  return valid(value)
}

const validateProvenanceList = (
  value: unknown
): ContractValidationResult<readonly PackageProvenance[]> => {
  if (
    !Array.isArray(value) ||
    value.length === 0 ||
    value.length > 4 ||
    value.some((item) => !isPackageProvenance(item)) ||
    new Set(value).size !== value.length
  )
    return invalid('PROVENANCE_INVALID', [], 'Provenance list is invalid or duplicated')
  return valid(value)
}

const sameStructuredValue = (left: unknown, right: unknown): boolean =>
  JSON.stringify(left) === JSON.stringify(right)

const validateInfoJsonSummary = (value: unknown): ContractValidationResult<InfoJsonSummary> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string')
    return invalid('INFO_JSON_SUMMARY_INVALID', [], 'Info summary must be discriminated')
  if (value.kind === 'unknown' || value.kind === 'not-observed')
    return hasExactKeys(value, ['kind'])
      ? valid({ kind: value.kind })
      : invalid(
          'INFO_JSON_SUMMARY_SHAPE_INVALID',
          [],
          'Info summary absence variant has extra fields'
        )
  if (
    value.kind !== 'observed' ||
    !hasExactKeys(value, ['kind', 'parseKind', 'packageName', 'installRule', 'unknownFields'])
  )
    return invalid(
      'INFO_JSON_SUMMARY_SHAPE_INVALID',
      [],
      'Observed info summary has an unexpected field'
    )
  const parseKinds: readonly InfoJsonParseKind[] = [
    'parsed',
    'malformed',
    'duplicate-key',
    'oversized'
  ]
  if (!parseKinds.includes(value.parseKind as InfoJsonParseKind))
    return invalid('INFO_JSON_SUMMARY_INVALID', ['parseKind'], 'Unknown Info summary parse kind')
  const packageName = validateBoundedStringPresence(value.packageName)
  const installRule = validateInstallRulePresence(value.installRule)
  const unknownFields = validateUnknownFieldSummary(value.unknownFields)
  if (!packageName.ok || !installRule.ok || !unknownFields.ok)
    return invalid('INFO_JSON_SUMMARY_INVALID', [], 'Info summary nested values are invalid')
  if (value.parseKind !== 'parsed') {
    if (packageName.value.kind === 'present' || installRule.value.kind === 'present')
      return invalid(
        'INFO_JSON_SUMMARY_SEMANTICS_INVALID',
        [],
        'Failed Info.json summaries cannot expose parsed metadata'
      )
    if (unknownFields.value.kind === 'observed')
      return invalid(
        'INFO_JSON_SUMMARY_SEMANTICS_INVALID',
        ['unknownFields'],
        'Failed Info.json summaries cannot expose parsed unknown fields'
      )
  }
  return valid({
    kind: 'observed',
    parseKind: value.parseKind as InfoJsonParseKind,
    packageName: packageName.value,
    installRule: installRule.value,
    unknownFields: unknownFields.value
  })
}

export const validateDigestDto = validateDigest
export const validateFieldPresenceDto = validateBoundedStringPresence
export const validateEvidenceRegistryDto = validateEvidenceRegistry
export const validatePackageIdentityDto = validatePackageIdentity
export const validateAuthoritySummaryDto = validateAuthoritySummary
export const validateInfoJsonSummaryDto = validateInfoJsonSummary
export const validateInstallRuleSummaryDto = validateInstallRulePresence
export const validateInstallManifestSummaryDto = validateInstallManifestSummary

export const validateDetectedPackageDto = (
  value: unknown,
  registry: readonly EvidenceReference[]
): ContractValidationResult<DetectedPackageDto> => {
  const expected = [
    'observationId',
    'displayReference',
    'target',
    'provenance',
    'technology',
    'identity',
    'authoritySummary',
    'evidenceIds',
    'state',
    'identitySummary',
    'infoJsonSummary',
    'installRuleSummary',
    'installManifestSummary',
    'artifactGroupCount',
    'dependencyCount',
    'diagnosticIds'
  ]
  if (!isPlainRecord(value) || !hasExactKeys(value, expected))
    return invalid('DTO_PACKAGE_SHAPE_INVALID', [], 'Detected package DTO has an unexpected field')
  if (
    !isBoundedIdentifier(value.observationId) ||
    !isBoundedString(value.displayReference, MAX_DISPLAY_REFERENCE_LENGTH)
  )
    return invalid('DTO_PACKAGE_FIELD_INVALID', [], 'Package DTO identifiers are invalid')
  const target = validateTargetKind(value.target)
  const provenance = validateProvenanceList(value.provenance)
  const technology = validateTechnologyList(value.technology)
  const identity = validatePackageIdentity(value.identity)
  const authority = validateAuthoritySummary(value.authoritySummary)
  const evidenceIds = validateEvidenceIds(value.evidenceIds, registry)
  if (
    !isPlainRecord(value.state) ||
    !hasExactKeys(value.state, [
      'support',
      'validation',
      'availability',
      'lifecycle',
      'processRace'
    ])
  )
    return invalid('DTO_PACKAGE_STATE_INVALID', ['state'], 'Package state axes are not independent')
  const support = validateSupportState(value.state.support)
  const validation = validateValidationState(value.state.validation)
  const availability = validateAvailabilityState(value.state.availability)
  const lifecycle = validateLifecycleObservation(value.state.lifecycle)
  const processRace = validateProcessRaceState(value.state.processRace)
  if (
    !isPlainRecord(value.identitySummary) ||
    !hasExactKeys(value.identitySummary, [
      'packageName',
      'workshopItemId',
      'infoJsonDigest',
      'packageContentSnapshotDigest'
    ])
  )
    return invalid('DTO_IDENTITY_SUMMARY_INVALID', [], 'Identity summary has an unexpected field')
  const packageName = validateBoundedStringPresence(value.identitySummary.packageName)
  const workshopItemId = validateBoundedStringPresence(value.identitySummary.workshopItemId)
  const infoJsonDigest = validateDigest(value.identitySummary.infoJsonDigest)
  const contentDigest = validateDigest(value.identitySummary.packageContentSnapshotDigest)
  const infoJsonSummary = validateInfoJsonSummary(value.infoJsonSummary)
  const installRuleSummary = validateInstallRulePresence(value.installRuleSummary)
  const manifest = validateInstallManifestSummary(value.installManifestSummary)
  const artifacts = validateNonNegativeBoundedCount(
    value.artifactGroupCount,
    MAX_ARTIFACT_GROUPS,
    'artifactGroupCount'
  )
  const dependencies = validateNonNegativeBoundedCount(
    value.dependencyCount,
    MAX_DEPENDENCIES,
    'dependencyCount'
  )
  const diagnosticIds = validateStringList(value.diagnosticIds)
  if (!target.ok) return target
  if (!provenance.ok) return provenance
  if (!technology.ok) return technology
  if (!identity.ok) return identity
  if (!authority.ok) return authority
  if (!evidenceIds.ok) return evidenceIds
  if (!support.ok) return support
  if (!validation.ok) return validation
  if (!availability.ok) return availability
  if (!lifecycle.ok) return lifecycle
  if (!processRace.ok) return processRace
  if (!packageName.ok) return packageName
  if (!workshopItemId.ok) return workshopItemId
  if (!infoJsonDigest.ok) return infoJsonDigest
  if (!contentDigest.ok) return contentDigest
  if (!infoJsonSummary.ok) return infoJsonSummary
  if (!installRuleSummary.ok) return installRuleSummary
  if (!manifest.ok) return manifest
  if (!artifacts.ok) return artifacts
  if (!dependencies.ok) return dependencies
  if (!diagnosticIds.ok) return diagnosticIds
  if (new Set(diagnosticIds.value).size !== diagnosticIds.value.length)
    return invalid(
      'DIAGNOSTIC_ID_DUPLICATE',
      ['diagnosticIds'],
      'Package diagnostic IDs must be unique'
    )
  if (
    identity.value.kind === 'ambiguous' &&
    identity.value.diagnosticIds.some((id) => !diagnosticIds.value.includes(id))
  )
    return invalid(
      'DIAGNOSTIC_REFERENCE_INVALID',
      ['identity', 'diagnosticIds'],
      'Ambiguous identity diagnostic IDs must be package diagnostic IDs'
    )
  if (identity.value.kind !== 'ambiguous' && provenance.value.length !== 1)
    return invalid(
      'IDENTITY_PROVENANCE_AMBIGUOUS',
      ['identity'],
      'Stable or observation-only identity requires exactly one provenance'
    )
  if (identity.value.kind === 'stable' || identity.value.kind === 'observation-only') {
    const candidate = identity.value.candidate
    if (candidate.components.provenance !== provenance.value[0])
      return invalid(
        'IDENTITY_PROVENANCE_MISMATCH',
        ['identity'],
        'Identity candidate provenance must match the DTO provenance'
      )
    if (
      packageName.value.kind === 'present' &&
      packageName.value.value !== candidate.components.declaredPackageName
    )
      return invalid(
        'IDENTITY_SUMMARY_PACKAGE_NAME_MISMATCH',
        ['identitySummary', 'packageName'],
        'Identity package name must match the candidate'
      )
    if (
      workshopItemId.value.kind === 'present' &&
      workshopItemId.value.value !== candidate.components.workshopItemId
    )
      return invalid(
        'IDENTITY_SUMMARY_WORKSHOP_ITEM_MISMATCH',
        ['identitySummary', 'workshopItemId'],
        'Identity Workshop item ID must match the candidate'
      )
    if (!sameStructuredValue(infoJsonDigest.value, candidate.components.infoJsonDigest))
      return invalid(
        'IDENTITY_SUMMARY_INFO_DIGEST_MISMATCH',
        ['identitySummary', 'infoJsonDigest'],
        'Identity Info.json digest must match the candidate'
      )
    if (
      identity.value.kind === 'stable' &&
      identity.value.candidate.anchor.kind === 'content-and-directory' &&
      !sameStructuredValue(
        contentDigest.value,
        identity.value.candidate.anchor.contentSnapshotDigest
      )
    )
      return invalid(
        'IDENTITY_SUMMARY_CONTENT_DIGEST_MISMATCH',
        ['identitySummary', 'packageContentSnapshotDigest'],
        'Identity content digest must match the stable content anchor'
      )
  }
  if (identity.value.kind === 'ambiguous') {
    if (
      packageName.value.kind === 'present' ||
      workshopItemId.value.kind === 'present' ||
      infoJsonDigest.value.kind === 'known'
    )
      return invalid(
        'IDENTITY_SUMMARY_CANDIDATE_VALUE_FORBIDDEN',
        ['identitySummary'],
        'Ambiguous identity cannot select candidate-specific summary values'
      )
    const candidateProvenance = new Set(
      identity.value.candidates.map((candidate) => candidate.components.provenance)
    )
    const dtoProvenance = new Set(provenance.value)
    if (
      candidateProvenance.size !== dtoProvenance.size ||
      [...candidateProvenance].some((item) => !dtoProvenance.has(item))
    )
      return invalid(
        'IDENTITY_PROVENANCE_MISMATCH',
        ['identity', 'candidates'],
        'Ambiguous identity provenance must match the DTO provenance set'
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
      'Identity candidates must retain the explicit target'
    )
  if (infoJsonSummary.value.kind === 'observed') {
    if (
      !sameStructuredValue(infoJsonSummary.value.packageName, packageName.value) ||
      !sameStructuredValue(infoJsonSummary.value.installRule, installRuleSummary.value)
    )
      return invalid(
        'DTO_METADATA_SUMMARY_MISMATCH',
        ['infoJsonSummary'],
        'Info.json and DTO metadata summaries must agree'
      )
  } else if (installRuleSummary.value.kind === 'present') {
    return invalid(
      'DTO_METADATA_SUMMARY_MISMATCH',
      ['installRuleSummary'],
      'Non-parsed Info.json cannot expose a present InstallRule summary'
    )
  }
  return valid({
    observationId: value.observationId,
    displayReference: value.displayReference,
    target: target.value,
    provenance: provenance.value,
    technology: technology.value,
    identity: identity.value,
    authoritySummary: authority.value,
    evidenceIds: evidenceIds.value,
    state: {
      support: support.value,
      validation: validation.value,
      availability: availability.value,
      lifecycle: lifecycle.value,
      processRace: processRace.value
    },
    identitySummary: {
      packageName: packageName.value,
      workshopItemId: workshopItemId.value,
      infoJsonDigest: infoJsonDigest.value,
      packageContentSnapshotDigest: contentDigest.value
    },
    infoJsonSummary: infoJsonSummary.value,
    installRuleSummary: installRuleSummary.value,
    installManifestSummary: manifest.value,
    artifactGroupCount: artifacts.value,
    dependencyCount: dependencies.value,
    diagnosticIds: diagnosticIds.value
  })
}

const validateNonNegativeBoundedCount = (
  value: unknown,
  max: number,
  name: string
): ContractValidationResult<number> =>
  typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 && value <= max
    ? valid(value)
    : invalid('DTO_COUNT_INVALID', [name], 'Count is invalid or exceeds its bound')

export const validateDetectionDiagnosticDto = (
  value: unknown,
  registry: readonly EvidenceReference[]
): ContractValidationResult<DetectionDiagnosticDto> => {
  const result = validateDiagnostic(value, registry)
  if (!result.ok) return result
  return valid(result.value)
}

export const validateDetectionResponseDto = (
  value: unknown
): ContractValidationResult<DetectionResponseDto> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, [
      'contract',
      'outcome',
      'generatedAtUtc',
      'evidenceRegistry',
      'result',
      'diagnostics'
    ])
  )
    return invalid('DTO_RESPONSE_SHAPE_INVALID', [], 'Response envelope has an unexpected field')
  if (
    !isPlainRecord(value.contract) ||
    !hasExactKeys(value.contract, ['name', 'version']) ||
    value.contract.name !== CONTRACT_NAME ||
    value.contract.version !== CONTRACT_VERSION
  )
    return invalid('CONTRACT_VERSION_UNSUPPORTED', ['contract'], 'Unsupported response contract')
  if (value.outcome !== 'complete' && value.outcome !== 'partial' && value.outcome !== 'fatal')
    return invalid('CONTRACT_DISCRIMINANT_UNKNOWN', ['outcome'], 'Unknown response outcome')
  if (!isUtcTimestamp(value.generatedAtUtc))
    return invalid('DTO_TIMESTAMP_INVALID', ['generatedAtUtc'], 'Generated timestamp must be UTC')
  const registry = validateEvidenceRegistry(value.evidenceRegistry)
  if (!registry.ok) return registry
  if (!Array.isArray(value.diagnostics) || value.diagnostics.length > MAX_DIAGNOSTICS)
    return invalid(
      'OBSERVATION_LIMIT_EXCEEDED',
      ['diagnostics'],
      'Diagnostic count exceeds its bound'
    )
  const diagnostics: DetectionDiagnosticDto[] = []
  const diagnosticIds = new Set<string>()
  for (let index = 0; index < value.diagnostics.length; index += 1) {
    const diagnostic = validateDetectionDiagnosticDto(value.diagnostics[index], registry.value)
    if (!diagnostic.ok)
      return withIssues(
        diagnostic.issues.map((issue) => ({
          ...issue,
          path: ['diagnostics', index, ...issue.path]
        }))
      )
    if (diagnosticIds.has(diagnostic.value.id))
      return invalid(
        'DIAGNOSTIC_ID_DUPLICATE',
        ['diagnostics', index, 'id'],
        'Diagnostic IDs must be unique'
      )
    diagnosticIds.add(diagnostic.value.id)
    diagnostics.push(diagnostic.value)
  }
  if (
    !isPlainRecord(value.result) ||
    typeof value.result.kind !== 'string' ||
    value.result.kind !== value.outcome ||
    !hasExactKeys(value.result, ['kind', 'packages'])
  )
    return invalid(
      'DTO_OUTCOME_MISMATCH',
      ['result'],
      'Response outcome and result kind must match'
    )
  if (!Array.isArray(value.result.packages) || value.result.packages.length > MAX_PACKAGES)
    return invalid(
      'OBSERVATION_LIMIT_EXCEEDED',
      ['result', 'packages'],
      'Package count exceeds its bound'
    )
  if (value.result.kind === 'fatal' && value.result.packages.length !== 0)
    return invalid(
      'FATAL_PACKAGES_FORBIDDEN',
      ['result', 'packages'],
      'Fatal result cannot contain packages'
    )
  const packages: DetectedPackageDto[] = []
  const observationIds = new Set<string>()
  const diagnosticIdSet = new Set(diagnosticIds)
  const diagnosticById = new Map(diagnostics.map((diagnostic) => [diagnostic.id, diagnostic]))
  for (let index = 0; index < value.result.packages.length; index += 1) {
    const packageDto = validateDetectedPackageDto(value.result.packages[index], registry.value)
    if (!packageDto.ok)
      return withIssues(
        packageDto.issues.map((issue) => ({
          ...issue,
          path: ['result', 'packages', index, ...issue.path]
        }))
      )
    for (const diagnosticId of packageDto.value.diagnosticIds) {
      if (!diagnosticIdSet.has(diagnosticId))
        return invalid(
          'DIAGNOSTIC_REFERENCE_INVALID',
          ['result', 'packages', index, 'diagnosticIds'],
          'Package diagnostic ID is dangling'
        )
    }
    for (const code of requiredDiagnosticCodesForDto(packageDto.value)) {
      const resolved = packageDto.value.diagnosticIds.some((diagnosticId) => {
        const diagnostic = diagnosticById.get(diagnosticId)
        return diagnostic?.code === code && diagnostic.subjectRef === packageDto.value.observationId
      })
      if (!resolved)
        return invalid(
          'DTO_REQUIRED_DIAGNOSTIC_INVALID',
          ['result', 'packages', index, 'diagnosticIds'],
          `Package fact requires diagnostic code ${code} with its observation as subject`
        )
    }
    if (observationIds.has(packageDto.value.observationId))
      return invalid(
        'PACKAGE_OBSERVATION_ID_DUPLICATE',
        ['result', 'packages', index, 'observationId'],
        'Package observation IDs must be unique within a response'
      )
    observationIds.add(packageDto.value.observationId)
    packages.push(packageDto.value)
  }
  const result =
    value.result.kind === 'complete'
      ? { kind: 'complete' as const, packages }
      : value.result.kind === 'partial'
        ? { kind: 'partial' as const, packages }
        : { kind: 'fatal' as const, packages: [] as const }
  const response: DetectionResponseDto = {
    contract: { name: CONTRACT_NAME, version: CONTRACT_VERSION },
    outcome: value.outcome,
    generatedAtUtc: value.generatedAtUtc,
    evidenceRegistry: registry.value,
    result,
    diagnostics
  }
  let serialized: string
  try {
    serialized = JSON.stringify(response)
  } catch {
    return invalid('DTO_SERIALIZATION_INVALID', [], 'Validated response could not be serialized')
  }
  if (typeof serialized !== 'string' || utf8ByteLength(serialized) > MAX_RESPONSE_BYTES)
    return invalid('OBSERVATION_LIMIT_EXCEEDED', [], 'Serialized response exceeds its byte budget')
  return valid(response)
}

export const isDetectionResponseDto = (value: unknown): value is DetectionResponseDto =>
  validateDetectionResponseDto(value).ok
