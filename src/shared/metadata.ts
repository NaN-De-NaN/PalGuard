import { MAX_ARRAY_ITEMS, MAX_UNKNOWN_FIELD_NAMES } from './contractConstants'
import { validateDigest, Digest } from './digest'
import { FieldPresence, validateStringPresence } from './metadataPresence'
import { InstallRuleObservation, validateInstallRuleSummary } from './installRule'
import {
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isBoundedString,
  isPlainRecord,
  valid
} from './validation'

export {
  FieldPresence,
  absent,
  notObserved,
  present,
  unknownPresence,
  validateFieldPresence,
  validateNumberPresence,
  validateStringPresence
} from './metadataPresence'

export type InfoJsonParseKind = 'parsed' | 'malformed' | 'duplicate-key' | 'oversized'

export type UnknownFieldSummary =
  | {
      readonly kind: 'observed'
      readonly fieldNames: readonly string[]
      readonly fieldCount: number
      readonly preservedValueCount: number
      readonly truncated: boolean
      readonly rawDocumentDigest: Digest
    }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

export type InfoJsonSummary =
  | {
      readonly kind: 'observed'
      readonly parseKind: InfoJsonParseKind
      readonly packageName: FieldPresence<string>
      readonly installRule: FieldPresence<InstallRuleObservation>
      readonly unknownFields: UnknownFieldSummary
    }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

export interface InfoJsonProjection {
  readonly packageName: FieldPresence<string>
  readonly installRule: FieldPresence<InstallRuleObservation>
  readonly unknownFieldSummary: UnknownFieldSummary
}

export type InfoJsonParseResult =
  | { readonly kind: 'parsed'; readonly projection: InfoJsonProjection }
  | { readonly kind: 'malformed'; readonly diagnosticIds: readonly string[] }
  | { readonly kind: 'duplicate-key'; readonly diagnosticIds: readonly string[] }
  | { readonly kind: 'oversized'; readonly diagnosticIds: readonly string[] }
  | { readonly kind: 'not-observed' }

const parseKinds: readonly InfoJsonParseKind[] = [
  'parsed',
  'malformed',
  'duplicate-key',
  'oversized'
]

export const validateUnknownFieldSummary = (
  value: unknown
): ContractValidationResult<UnknownFieldSummary> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string') {
    return invalid(
      'UNKNOWN_FIELD_SUMMARY_INVALID',
      [],
      'Unknown field summary must be discriminated'
    )
  }
  if (value.kind === 'unknown' || value.kind === 'not-observed') {
    return hasExactKeys(value, ['kind'])
      ? valid({ kind: value.kind })
      : invalid(
          'UNKNOWN_FIELD_SUMMARY_SHAPE_INVALID',
          [],
          'Unknown field absence variant has extra fields'
        )
  }
  if (
    value.kind !== 'observed' ||
    !hasExactKeys(value, [
      'kind',
      'fieldNames',
      'fieldCount',
      'preservedValueCount',
      'truncated',
      'rawDocumentDigest'
    ])
  ) {
    return invalid(
      'UNKNOWN_FIELD_SUMMARY_SHAPE_INVALID',
      [],
      'Unknown field summary shape is invalid'
    )
  }
  if (
    !Array.isArray(value.fieldNames) ||
    value.fieldNames.length > MAX_UNKNOWN_FIELD_NAMES ||
    value.fieldNames.some((name) => !isBoundedString(name, 128))
  ) {
    return invalid(
      'UNKNOWN_FIELD_SUMMARY_INVALID',
      ['fieldNames'],
      'Unknown field names exceed their bound'
    )
  }
  if (
    typeof value.fieldCount !== 'number' ||
    typeof value.preservedValueCount !== 'number' ||
    !Number.isSafeInteger(value.fieldCount) ||
    value.fieldCount < value.fieldNames.length ||
    value.fieldCount > MAX_ARRAY_ITEMS ||
    !Number.isSafeInteger(value.preservedValueCount) ||
    value.preservedValueCount < 0 ||
    value.preservedValueCount > value.fieldCount ||
    typeof value.truncated !== 'boolean'
  ) {
    return invalid(
      'UNKNOWN_FIELD_SUMMARY_INVALID',
      [],
      'Unknown field counts or truncation marker are invalid'
    )
  }
  if (value.truncated !== value.fieldCount > value.fieldNames.length) {
    return invalid(
      'UNKNOWN_FIELD_SUMMARY_TRUNCATION_INVALID',
      ['truncated'],
      'Truncation must be explicit when names are bounded'
    )
  }
  const digest = validateDigest(value.rawDocumentDigest)
  return digest.ok
    ? valid({
        kind: 'observed',
        fieldNames: value.fieldNames,
        fieldCount: value.fieldCount,
        preservedValueCount: value.preservedValueCount,
        truncated: value.truncated,
        rawDocumentDigest: digest.value
      })
    : invalid(
        'UNKNOWN_FIELD_SUMMARY_DIGEST_INVALID',
        ['rawDocumentDigest'],
        'Unknown field document digest is invalid'
      )
}

export const validateInfoJsonProjection = (
  value: unknown
): ContractValidationResult<InfoJsonProjection> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, ['packageName', 'installRule', 'unknownFieldSummary'])
  ) {
    return invalid(
      'INFO_JSON_PROJECTION_SHAPE_INVALID',
      [],
      'Info projection has an unexpected field'
    )
  }
  const packageName = validateStringPresence(value.packageName)
  if (!packageName.ok)
    return invalid(
      'INFO_JSON_PACKAGE_NAME_INVALID',
      ['packageName'],
      'PackageName presence is invalid'
    )
  const installRule = validateInstallRulePresence(value.installRule)
  if (!installRule.ok)
    return invalid(
      'INFO_JSON_INSTALL_RULE_INVALID',
      ['installRule'],
      'InstallRule presence is invalid'
    )
  const unknownFields = validateUnknownFieldSummary(value.unknownFieldSummary)
  if (!unknownFields.ok)
    return invalid(
      'INFO_JSON_UNKNOWN_FIELDS_INVALID',
      ['unknownFieldSummary'],
      'Unknown field summary is invalid'
    )
  return valid({
    packageName: packageName.value,
    installRule: installRule.value,
    unknownFieldSummary: unknownFields.value
  })
}

export const validateInstallRulePresence = (
  value: unknown
): ContractValidationResult<FieldPresence<InstallRuleObservation>> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string') {
    return invalid('FIELD_PRESENCE_INVALID', [], 'InstallRule presence must be discriminated')
  }
  if (value.kind === 'present') {
    if (!hasExactKeys(value, ['kind', 'value']))
      return invalid(
        'FIELD_PRESENCE_SHAPE_INVALID',
        [],
        'InstallRule present value has extra fields'
      )
    const rule = validateInstallRuleSummary(value.value)
    return rule.ok
      ? valid({ kind: 'present', value: rule.value })
      : invalid('INSTALL_RULE_INVALID', ['value'], 'InstallRule value is invalid')
  }
  return hasExactKeys(value, ['kind']) &&
    (value.kind === 'absent' || value.kind === 'unknown' || value.kind === 'not-observed')
    ? valid({ kind: value.kind })
    : invalid('FIELD_PRESENCE_INVALID', [], 'InstallRule presence variant is invalid')
}

const validateDiagnosticIds = (value: unknown): ContractValidationResult<readonly string[]> => {
  if (
    !Array.isArray(value) ||
    value.length > MAX_ARRAY_ITEMS ||
    value.some((item) => typeof item !== 'string' || item.length === 0 || item.length > 128)
  ) {
    return invalid(
      'DIAGNOSTIC_ID_INVALID',
      ['diagnosticIds'],
      'Diagnostic IDs are invalid or exceed their bound'
    )
  }
  return valid(value)
}

export const validateInfoJsonParseResult = (
  value: unknown
): ContractValidationResult<InfoJsonParseResult> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string') {
    return invalid('INFO_JSON_RESULT_INVALID', [], 'Info parser result must be discriminated')
  }
  if (value.kind === 'parsed') {
    if (!hasExactKeys(value, ['kind', 'projection']))
      return invalid('INFO_JSON_RESULT_SHAPE_INVALID', [], 'Parsed result has extra fields')
    const projection = validateInfoJsonProjection(value.projection)
    return projection.ok
      ? valid({ kind: 'parsed', projection: projection.value })
      : invalid('INFO_JSON_PROJECTION_INVALID', ['projection'], 'Parsed projection is invalid')
  }
  if (value.kind === 'not-observed') {
    return hasExactKeys(value, ['kind'])
      ? valid({ kind: 'not-observed' })
      : invalid('INFO_JSON_RESULT_SHAPE_INVALID', [], 'Not-observed result has extra fields')
  }
  if (parseKinds.includes(value.kind as InfoJsonParseKind) && value.kind !== 'parsed') {
    if (!hasExactKeys(value, ['kind', 'diagnosticIds']))
      return invalid('INFO_JSON_RESULT_SHAPE_INVALID', [], 'Failed parser result has extra fields')
    const ids = validateDiagnosticIds(value.diagnosticIds)
    return ids.ok
      ? valid({
          kind: value.kind as Exclude<InfoJsonParseKind, 'parsed'>,
          diagnosticIds: ids.value
        })
      : ids
  }
  return invalid('CONTRACT_DISCRIMINANT_UNKNOWN', ['kind'], 'Unknown Info.json parser result')
}

export const infoJsonParseResultToSummary = (value: InfoJsonParseResult): InfoJsonSummary => {
  if (value.kind === 'not-observed') return { kind: 'not-observed' }
  if (value.kind !== 'parsed') {
    return {
      kind: 'observed',
      parseKind: value.kind,
      packageName: { kind: 'unknown' },
      installRule: { kind: 'unknown' },
      unknownFields: { kind: 'unknown' }
    }
  }
  return {
    kind: 'observed',
    parseKind: 'parsed',
    packageName: value.projection.packageName,
    installRule: value.projection.installRule,
    unknownFields: value.projection.unknownFieldSummary
  }
}

export const hasNonCanonicalInstallRulesField = (value: InfoJsonProjection): boolean =>
  value.unknownFieldSummary.kind === 'observed' &&
  value.unknownFieldSummary.fieldNames.includes('InstallRules')

export const hasInstallRuleFieldContradiction = (value: InfoJsonProjection): boolean =>
  value.installRule.kind === 'present' &&
  value.unknownFieldSummary.kind === 'observed' &&
  value.unknownFieldSummary.fieldNames.includes('InstallRules')
