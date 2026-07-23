import {
  MAX_DETAIL_KEY_LENGTH,
  MAX_EVIDENCE_IDS_PER_SUBJECT,
  MAX_EVIDENCE_RECORDS
} from './contractConstants'
import {
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isBoundedIdentifier,
  isBoundedSourceRef,
  isPlainRecord,
  isUtcTimestamp,
  valid
} from './validation'

export type EvidenceRegistryId = string
export type SpecificationEvidenceClass =
  | 'OFFICIAL_CONFIRMED'
  | 'REPOSITORY_CONFIRMED'
  | 'TOOL_REPOSITORY_CONFIRMED'
  | 'COMMUNITY_REPORTED'
  | 'INFERRED'
  | 'UNKNOWN'
  | 'UNRESOLVED_CONTRADICTION'
export type RuntimeObservationEvidence =
  | 'user-approved-root'
  | 'path-context'
  | 'direct-info-json'
  | 'workshop-item-id'
  | 'steam-api-observation'
  | 'content-digest'
  | 'manifest-observed'
  | 'process-state-observed'
  | 'unknown'

export interface SpecificationEvidenceReference {
  readonly kind: 'specification'
  readonly id: EvidenceRegistryId
  readonly specificationClass: SpecificationEvidenceClass
  readonly sourceRef: string
  readonly detailKey: string
}

export interface RuntimeObservationEvidenceReference {
  readonly kind: 'runtime-observation'
  readonly id: EvidenceRegistryId
  readonly observationKind: RuntimeObservationEvidence
  readonly observedAtUtc: string
  readonly sourceRef: string
  readonly detailKey: string
}

export interface CorrelatedEvidenceReference {
  readonly kind: 'correlated'
  readonly id: EvidenceRegistryId
  readonly specificationEvidenceId: EvidenceRegistryId
  readonly runtimeEvidenceId: EvidenceRegistryId
  readonly relationKey: string
  readonly detailKey: string
}

export type EvidenceReference =
  | SpecificationEvidenceReference
  | RuntimeObservationEvidenceReference
  | CorrelatedEvidenceReference

const specificationClasses: readonly SpecificationEvidenceClass[] = [
  'OFFICIAL_CONFIRMED',
  'REPOSITORY_CONFIRMED',
  'TOOL_REPOSITORY_CONFIRMED',
  'COMMUNITY_REPORTED',
  'INFERRED',
  'UNKNOWN',
  'UNRESOLVED_CONTRADICTION'
]
const observationKinds: readonly RuntimeObservationEvidence[] = [
  'user-approved-root',
  'path-context',
  'direct-info-json',
  'workshop-item-id',
  'steam-api-observation',
  'content-digest',
  'manifest-observed',
  'process-state-observed',
  'unknown'
]

const isBoundedDetail = (value: unknown): value is string =>
  typeof value === 'string' && value.length > 0 && value.length <= MAX_DETAIL_KEY_LENGTH

export const validateEvidenceReference = (
  value: unknown
): ContractValidationResult<EvidenceReference> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string') {
    return invalid(
      'EVIDENCE_SHAPE_INVALID',
      [],
      'Evidence reference must be a discriminated record'
    )
  }
  if (value.kind === 'specification') {
    if (!hasExactKeys(value, ['kind', 'id', 'specificationClass', 'sourceRef', 'detailKey'])) {
      return invalid('EVIDENCE_SHAPE_INVALID', [], 'Specification evidence has an unexpected field')
    }
    if (
      !isBoundedIdentifier(value.id) ||
      !specificationClasses.includes(value.specificationClass as SpecificationEvidenceClass)
    ) {
      return invalid('EVIDENCE_INVALID', [], 'Specification evidence has an invalid id or class')
    }
    if (!isBoundedSourceRef(value.sourceRef) || !isBoundedDetail(value.detailKey)) {
      return invalid('EVIDENCE_INVALID', [], 'Specification evidence references are not bounded')
    }
    return valid({
      kind: 'specification',
      id: value.id,
      specificationClass: value.specificationClass as SpecificationEvidenceClass,
      sourceRef: value.sourceRef,
      detailKey: value.detailKey
    })
  }
  if (value.kind === 'runtime-observation') {
    if (
      !hasExactKeys(value, [
        'kind',
        'id',
        'observationKind',
        'observedAtUtc',
        'sourceRef',
        'detailKey'
      ])
    ) {
      return invalid('EVIDENCE_SHAPE_INVALID', [], 'Runtime evidence has an unexpected field')
    }
    if (
      !isBoundedIdentifier(value.id) ||
      !observationKinds.includes(value.observationKind as RuntimeObservationEvidence)
    ) {
      return invalid('EVIDENCE_INVALID', [], 'Runtime evidence has an invalid id or kind')
    }
    if (
      !isUtcTimestamp(value.observedAtUtc) ||
      !isBoundedSourceRef(value.sourceRef) ||
      !isBoundedDetail(value.detailKey)
    ) {
      return invalid('EVIDENCE_INVALID', [], 'Runtime evidence timestamp or references are invalid')
    }
    return valid({
      kind: 'runtime-observation',
      id: value.id,
      observationKind: value.observationKind as RuntimeObservationEvidence,
      observedAtUtc: value.observedAtUtc,
      sourceRef: value.sourceRef,
      detailKey: value.detailKey
    })
  }
  if (value.kind === 'correlated') {
    if (
      !hasExactKeys(value, [
        'kind',
        'id',
        'specificationEvidenceId',
        'runtimeEvidenceId',
        'relationKey',
        'detailKey'
      ])
    ) {
      return invalid('EVIDENCE_SHAPE_INVALID', [], 'Correlated evidence has an unexpected field')
    }
    if (
      !isBoundedIdentifier(value.id) ||
      !isBoundedIdentifier(value.specificationEvidenceId) ||
      !isBoundedIdentifier(value.runtimeEvidenceId)
    ) {
      return invalid('EVIDENCE_INVALID', [], 'Correlated evidence IDs are invalid')
    }
    if (!isBoundedDetail(value.relationKey) || !isBoundedDetail(value.detailKey)) {
      return invalid('EVIDENCE_INVALID', [], 'Correlated evidence keys are invalid')
    }
    if (
      value.id === value.specificationEvidenceId ||
      value.id === value.runtimeEvidenceId ||
      value.specificationEvidenceId === value.runtimeEvidenceId
    ) {
      return invalid(
        'EVIDENCE_SELF_REFERENCE',
        [],
        'Correlated evidence cannot self-reference or reuse one endpoint'
      )
    }
    return valid({
      kind: 'correlated',
      id: value.id,
      specificationEvidenceId: value.specificationEvidenceId,
      runtimeEvidenceId: value.runtimeEvidenceId,
      relationKey: value.relationKey,
      detailKey: value.detailKey
    })
  }
  return invalid('CONTRACT_DISCRIMINANT_UNKNOWN', ['kind'], 'Unknown evidence discriminant')
}

export const validateEvidenceRegistry = (
  value: unknown
): ContractValidationResult<readonly EvidenceReference[]> => {
  if (!Array.isArray(value) || value.length > MAX_EVIDENCE_RECORDS) {
    return invalid('EVIDENCE_LIMIT_EXCEEDED', [], 'Evidence registry exceeds its bound')
  }
  const entries: EvidenceReference[] = []
  const ids = new Set<string>()
  for (let index = 0; index < value.length; index += 1) {
    const entry = validateEvidenceReference(value[index])
    if (!entry.ok) {
      return {
        ok: false,
        issues: entry.issues.map((issue) => ({ ...issue, path: [index, ...issue.path] }))
      }
    }
    if (ids.has(entry.value.id)) {
      return invalid('EVIDENCE_ID_DUPLICATE', [index, 'id'], 'Evidence IDs must be unique')
    }
    ids.add(entry.value.id)
    entries.push(entry.value)
  }
  const byId = new Map(entries.map((entry) => [entry.id, entry]))
  for (let index = 0; index < entries.length; index += 1) {
    const entry = entries[index]
    if (entry === undefined)
      return invalid('EVIDENCE_REFERENCE_INVALID', [index], 'Evidence registry entry is missing')
    if (entry.kind !== 'correlated') {
      continue
    }
    const specification = byId.get(entry.specificationEvidenceId)
    const runtime = byId.get(entry.runtimeEvidenceId)
    if (specification?.kind !== 'specification' || runtime?.kind !== 'runtime-observation') {
      return invalid(
        'EVIDENCE_REFERENCE_INVALID',
        [index],
        'Correlated evidence endpoints must resolve to direct variants'
      )
    }
  }
  return valid(entries)
}

export const validateEvidenceIds = (
  value: unknown,
  registry: readonly EvidenceReference[]
): ContractValidationResult<readonly EvidenceRegistryId[]> => {
  if (!Array.isArray(value) || value.length > MAX_EVIDENCE_IDS_PER_SUBJECT) {
    return invalid('EVIDENCE_ID_LIMIT_EXCEEDED', [], 'Evidence IDs exceed their subject bound')
  }
  const ids = new Set(registry.map((entry) => entry.id))
  const seen = new Set<string>()
  const result: string[] = []
  for (let index = 0; index < value.length; index += 1) {
    const id = value[index]
    if (!isBoundedIdentifier(id) || !ids.has(id) || seen.has(id)) {
      return invalid(
        'EVIDENCE_REFERENCE_INVALID',
        [index],
        'Evidence ID is missing, dangling, or duplicated'
      )
    }
    seen.add(id)
    result.push(id)
  }
  return valid(result)
}
