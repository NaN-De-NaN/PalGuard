import { MAX_EVIDENCE_IDS_PER_SUBJECT, MAX_TECHNICAL_DETAIL_LENGTH } from './contractConstants'
import { EvidenceRegistryId, validateEvidenceIds } from './evidence'
import { installRuleHasUnsupportedEntry } from './installRule'
import { hasInstallRuleFieldContradiction, hasNonCanonicalInstallRulesField } from './metadata'
import type { DetectedPackageDto } from './dto'
import type { DetectedPackageSnapshot } from './snapshot'
import {
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isBoundedIdentifier,
  isPlainRecord,
  valid
} from './validation'

export type DiagnosticCode =
  | 'UNSUPPORTED_ARTIFACT'
  | 'MALFORMED_INFO_JSON'
  | 'DUPLICATE_JSON_KEY'
  | 'INFO_JSON_OVERSIZED'
  | 'NON_CANONICAL_INSTALL_RULE_FIELD'
  | 'PACKAGE_NAME_AMBIGUOUS'
  | 'PACKAGE_IDENTITY_COLLISION'
  | 'TARGET_MISMATCH'
  | 'OWNERSHIP_UNKNOWN'
  | 'CONTRADICTORY_EVIDENCE'
  | 'INSTALL_RULE_UNSUPPORTED'
  | 'INSTALL_RULE_SCHEMA_UNKNOWN'
  | 'INSTALL_MANIFEST_SCHEMA_UNKNOWN'
  | 'INSTALL_MANIFEST_AUTHORITY_UNKNOWN'
  | 'DEPENDENCY_UNRESOLVED'
  | 'DEPENDENCY_AMBIGUOUS'
  | 'DEPENDENCY_CONSTRAINT_UNSUPPORTED'
  | 'DEPENDENCY_CYCLE_CANDIDATE'
  | 'LOAD_ORDER_SEMANTICS_UNKNOWN'
  | 'PACKAGE_STATE_UNSTABLE'
  | 'PROCESS_STATE_UNKNOWN'
  | 'PROCESS_RUNNING'
  | 'PATH_CONTEXT_UNVALIDATED'
  | 'OBSERVATION_LIMIT_EXCEEDED'
  | 'CONTRACT_VERSION_UNSUPPORTED'
  | 'CONTRACT_DISCRIMINANT_UNKNOWN'

export type DiagnosticSeverity = 'info' | 'warning' | 'error' | 'fatal'
export type DiagnosticBlockingEffect =
  | 'none'
  | 'blocks-classification'
  | 'blocks-detection'
  | 'blocks-future-operation'
export type DiagnosticScope =
  | 'request'
  | 'target'
  | 'package'
  | 'artifact'
  | 'dependency'
  | 'metadata'
  | 'process'
  | 'contract'

export interface DetectionDiagnostic {
  readonly id: string
  readonly code: DiagnosticCode
  readonly severity: DiagnosticSeverity
  readonly scope: DiagnosticScope
  readonly subjectRef: string
  readonly evidenceIds: readonly EvidenceRegistryId[]
  readonly userMessageKey: string
  readonly technicalDetail: string
  readonly blockingEffect: DiagnosticBlockingEffect
}

interface DiagnosticDefinition {
  readonly severity: DiagnosticSeverity
  readonly blockingEffect: DiagnosticBlockingEffect
  readonly userMessageKey: string
}

export const DIAGNOSTIC_DEFINITIONS: Readonly<Record<DiagnosticCode, DiagnosticDefinition>> = {
  UNSUPPORTED_ARTIFACT: {
    severity: 'warning',
    blockingEffect: 'blocks-classification',
    userMessageKey: 'diagnostic.unsupportedArtifact'
  },
  MALFORMED_INFO_JSON: {
    severity: 'error',
    blockingEffect: 'blocks-classification',
    userMessageKey: 'diagnostic.malformedInfoJson'
  },
  DUPLICATE_JSON_KEY: {
    severity: 'error',
    blockingEffect: 'blocks-classification',
    userMessageKey: 'diagnostic.duplicateJsonKey'
  },
  INFO_JSON_OVERSIZED: {
    severity: 'error',
    blockingEffect: 'blocks-classification',
    userMessageKey: 'diagnostic.infoJsonOversized'
  },
  NON_CANONICAL_INSTALL_RULE_FIELD: {
    severity: 'error',
    blockingEffect: 'blocks-classification',
    userMessageKey: 'diagnostic.nonCanonicalInstallRuleField'
  },
  PACKAGE_NAME_AMBIGUOUS: {
    severity: 'error',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.packageNameAmbiguous'
  },
  PACKAGE_IDENTITY_COLLISION: {
    severity: 'error',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.packageIdentityCollision'
  },
  TARGET_MISMATCH: {
    severity: 'error',
    blockingEffect: 'blocks-classification',
    userMessageKey: 'diagnostic.targetMismatch'
  },
  OWNERSHIP_UNKNOWN: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.ownershipUnknown'
  },
  CONTRADICTORY_EVIDENCE: {
    severity: 'error',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.contradictoryEvidence'
  },
  INSTALL_RULE_UNSUPPORTED: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.installRuleUnsupported'
  },
  INSTALL_RULE_SCHEMA_UNKNOWN: {
    severity: 'error',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.installRuleSchemaUnknown'
  },
  INSTALL_MANIFEST_SCHEMA_UNKNOWN: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.installManifestSchemaUnknown'
  },
  INSTALL_MANIFEST_AUTHORITY_UNKNOWN: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.installManifestAuthorityUnknown'
  },
  DEPENDENCY_UNRESOLVED: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.dependencyUnresolved'
  },
  DEPENDENCY_AMBIGUOUS: {
    severity: 'error',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.dependencyAmbiguous'
  },
  DEPENDENCY_CONSTRAINT_UNSUPPORTED: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.dependencyConstraintUnsupported'
  },
  DEPENDENCY_CYCLE_CANDIDATE: {
    severity: 'error',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.dependencyCycleCandidate'
  },
  LOAD_ORDER_SEMANTICS_UNKNOWN: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.loadOrderSemanticsUnknown'
  },
  PACKAGE_STATE_UNSTABLE: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.packageStateUnstable'
  },
  PROCESS_STATE_UNKNOWN: {
    severity: 'warning',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.processStateUnknown'
  },
  PROCESS_RUNNING: {
    severity: 'error',
    blockingEffect: 'blocks-future-operation',
    userMessageKey: 'diagnostic.processRunning'
  },
  PATH_CONTEXT_UNVALIDATED: {
    severity: 'warning',
    blockingEffect: 'blocks-classification',
    userMessageKey: 'diagnostic.pathContextUnvalidated'
  },
  OBSERVATION_LIMIT_EXCEEDED: {
    severity: 'fatal',
    blockingEffect: 'blocks-detection',
    userMessageKey: 'diagnostic.observationLimitExceeded'
  },
  CONTRACT_VERSION_UNSUPPORTED: {
    severity: 'fatal',
    blockingEffect: 'blocks-detection',
    userMessageKey: 'diagnostic.contractVersionUnsupported'
  },
  CONTRACT_DISCRIMINANT_UNKNOWN: {
    severity: 'fatal',
    blockingEffect: 'blocks-detection',
    userMessageKey: 'diagnostic.contractDiscriminantUnknown'
  }
}

export const diagnosticCodes = Object.keys(DIAGNOSTIC_DEFINITIONS) as DiagnosticCode[]

export const isDiagnosticCode = (value: unknown): value is DiagnosticCode =>
  typeof value === 'string' && diagnosticCodes.includes(value as DiagnosticCode)

const appendRequiredCode = (codes: DiagnosticCode[], code: DiagnosticCode): void => {
  if (!codes.includes(code)) codes.push(code)
}

export const requiredDiagnosticCodesForSnapshot = (
  snapshot: Pick<DetectedPackageSnapshot, 'infoJson' | 'installManifest'>
): readonly DiagnosticCode[] => {
  const codes: DiagnosticCode[] = []
  if (snapshot.infoJson.kind === 'malformed') appendRequiredCode(codes, 'MALFORMED_INFO_JSON')
  if (snapshot.infoJson.kind === 'duplicate-key') appendRequiredCode(codes, 'DUPLICATE_JSON_KEY')
  if (snapshot.infoJson.kind === 'oversized') appendRequiredCode(codes, 'INFO_JSON_OVERSIZED')
  if (snapshot.infoJson.kind === 'parsed') {
    if (hasNonCanonicalInstallRulesField(snapshot.infoJson.projection)) {
      appendRequiredCode(codes, 'NON_CANONICAL_INSTALL_RULE_FIELD')
      appendRequiredCode(codes, 'INSTALL_RULE_SCHEMA_UNKNOWN')
    }
    if (hasInstallRuleFieldContradiction(snapshot.infoJson.projection)) {
      appendRequiredCode(codes, 'CONTRADICTORY_EVIDENCE')
    }
    if (
      snapshot.infoJson.projection.installRule.kind === 'present' &&
      installRuleHasUnsupportedEntry(snapshot.infoJson.projection.installRule.value)
    ) {
      appendRequiredCode(codes, 'INSTALL_RULE_UNSUPPORTED')
      appendRequiredCode(codes, 'INSTALL_RULE_SCHEMA_UNKNOWN')
    }
  }
  if (snapshot.installManifest.kind === 'observed-artifact') {
    appendRequiredCode(codes, 'INSTALL_MANIFEST_SCHEMA_UNKNOWN')
    appendRequiredCode(codes, 'INSTALL_MANIFEST_AUTHORITY_UNKNOWN')
  }
  return codes
}

export const requiredDiagnosticCodesForDto = (
  packageDto: Pick<
    DetectedPackageDto,
    'infoJsonSummary' | 'installRuleSummary' | 'installManifestSummary'
  >
): readonly DiagnosticCode[] => {
  const codes: DiagnosticCode[] = []
  const infoJson = packageDto.infoJsonSummary
  if (infoJson.kind === 'observed') {
    if (infoJson.parseKind === 'malformed') appendRequiredCode(codes, 'MALFORMED_INFO_JSON')
    if (infoJson.parseKind === 'duplicate-key') appendRequiredCode(codes, 'DUPLICATE_JSON_KEY')
    if (infoJson.parseKind === 'oversized') appendRequiredCode(codes, 'INFO_JSON_OVERSIZED')
    if (
      infoJson.parseKind === 'parsed' &&
      infoJson.unknownFields.kind === 'observed' &&
      infoJson.unknownFields.fieldNames.includes('InstallRules')
    ) {
      appendRequiredCode(codes, 'NON_CANONICAL_INSTALL_RULE_FIELD')
      appendRequiredCode(codes, 'INSTALL_RULE_SCHEMA_UNKNOWN')
      if (packageDto.installRuleSummary.kind === 'present')
        appendRequiredCode(codes, 'CONTRADICTORY_EVIDENCE')
    }
  }
  if (
    packageDto.installRuleSummary.kind === 'present' &&
    installRuleHasUnsupportedEntry(packageDto.installRuleSummary.value)
  ) {
    appendRequiredCode(codes, 'INSTALL_RULE_UNSUPPORTED')
    appendRequiredCode(codes, 'INSTALL_RULE_SCHEMA_UNKNOWN')
  }
  if (packageDto.installManifestSummary.kind === 'observed-artifact') {
    appendRequiredCode(codes, 'INSTALL_MANIFEST_SCHEMA_UNKNOWN')
    appendRequiredCode(codes, 'INSTALL_MANIFEST_AUTHORITY_UNKNOWN')
  }
  return codes
}

export const validateDiagnostic = (
  value: unknown,
  registry: readonly import('./evidence').EvidenceReference[]
): ContractValidationResult<DetectionDiagnostic> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, [
      'id',
      'code',
      'severity',
      'scope',
      'subjectRef',
      'evidenceIds',
      'userMessageKey',
      'technicalDetail',
      'blockingEffect'
    ])
  ) {
    return invalid('DIAGNOSTIC_SHAPE_INVALID', [], 'Diagnostic has an unexpected field')
  }
  const definition = DIAGNOSTIC_DEFINITIONS[value.code as DiagnosticCode]
  if (
    definition === undefined ||
    value.severity !== definition.severity ||
    value.blockingEffect !== definition.blockingEffect ||
    value.userMessageKey !== definition.userMessageKey
  ) {
    return invalid(
      'DIAGNOSTIC_REGISTRY_INVALID',
      ['code'],
      'Diagnostic does not match the stable registry'
    )
  }
  const scopes: readonly DiagnosticScope[] = [
    'request',
    'target',
    'package',
    'artifact',
    'dependency',
    'metadata',
    'process',
    'contract'
  ]
  if (
    !isBoundedIdentifier(value.id) ||
    !scopes.includes(value.scope as DiagnosticScope) ||
    !isBoundedIdentifier(value.subjectRef) ||
    typeof value.technicalDetail !== 'string' ||
    value.technicalDetail.length > MAX_TECHNICAL_DETAIL_LENGTH ||
    typeof value.userMessageKey !== 'string' ||
    value.userMessageKey.length === 0 ||
    !Array.isArray(value.evidenceIds) ||
    value.evidenceIds.length > MAX_EVIDENCE_IDS_PER_SUBJECT
  ) {
    return invalid('DIAGNOSTIC_INVALID', [], 'Diagnostic fields are invalid or exceed bounds')
  }
  const evidenceIds = validateEvidenceIds(value.evidenceIds, registry)
  if (!evidenceIds.ok)
    return invalid(
      'DIAGNOSTIC_EVIDENCE_INVALID',
      ['evidenceIds'],
      'Diagnostic evidence IDs do not resolve'
    )
  return valid({
    id: value.id,
    code: value.code as DiagnosticCode,
    severity: value.severity as DiagnosticSeverity,
    scope: value.scope as DiagnosticScope,
    subjectRef: value.subjectRef,
    evidenceIds: evidenceIds.value,
    userMessageKey: value.userMessageKey,
    technicalDetail: value.technicalDetail,
    blockingEffect: value.blockingEffect as DiagnosticBlockingEffect
  })
}
