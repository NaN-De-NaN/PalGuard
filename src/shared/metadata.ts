import {
  MAX_ARRAY_ITEMS,
  MAX_UNKNOWN_FIELD_NAMES,
  MAX_UNKNOWN_FIELD_VALUES
} from './contractConstants'
import { validateDigest, Digest } from './digest'
import { JsonValue, validateJsonValue } from './jsonValue'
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

export interface UnknownFieldEntry {
  readonly name: string
  readonly value: JsonValue
}

export type UnknownFieldObservation =
  | {
      readonly kind: 'observed'
      readonly fieldNames: readonly string[]
      readonly fieldCount: number
      readonly preservedValueCount: number
      readonly values: readonly UnknownFieldEntry[]
      readonly truncated: boolean
      readonly rawDocumentDigest: Digest
    }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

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
  readonly unknownFieldSummary: UnknownFieldObservation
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
    value.fieldNames.some((name) => !isBoundedString(name, 128)) ||
    new Set(value.fieldNames).size !== value.fieldNames.length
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
    value.preservedValueCount > MAX_UNKNOWN_FIELD_VALUES ||
    value.preservedValueCount > value.fieldCount ||
    value.preservedValueCount > value.fieldNames.length ||
    typeof value.truncated !== 'boolean'
  ) {
    return invalid(
      'UNKNOWN_FIELD_SUMMARY_INVALID',
      [],
      'Unknown field counts or truncation marker are invalid'
    )
  }
  const expectedTruncated =
    value.fieldCount > value.fieldNames.length || value.fieldCount > value.preservedValueCount
  if (value.truncated !== expectedTruncated) {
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

const validateUnknownFieldEntries = (
  value: unknown,
  fieldNames: readonly string[],
  preservedValueCount: number
): ContractValidationResult<readonly UnknownFieldEntry[]> => {
  if (!Array.isArray(value) || value.length > MAX_UNKNOWN_FIELD_VALUES) {
    return invalid(
      'UNKNOWN_FIELD_VALUES_INVALID',
      ['values'],
      'Unknown field values exceed their bound'
    )
  }
  const names = new Set<string>()
  const entries: UnknownFieldEntry[] = []
  for (let index = 0; index < value.length; index += 1) {
    const entry = value[index]
    if (
      !isPlainRecord(entry) ||
      !hasExactKeys(entry, ['name', 'value']) ||
      !isBoundedString(entry.name, 128) ||
      !fieldNames.includes(entry.name) ||
      names.has(entry.name)
    ) {
      return invalid(
        'UNKNOWN_FIELD_ENTRY_INVALID',
        ['values', index],
        'Unknown field value entry has an invalid or duplicate name'
      )
    }
    const jsonValue = validateJsonValue(entry.value)
    if (!jsonValue.ok)
      return invalid(
        'UNKNOWN_FIELD_VALUE_INVALID',
        ['values', index, 'value'],
        'Unknown field value is not bounded JSON'
      )
    names.add(entry.name)
    entries.push({ name: entry.name, value: jsonValue.value })
  }
  if (entries.length !== preservedValueCount || preservedValueCount > fieldNames.length)
    return invalid(
      'UNKNOWN_FIELD_VALUE_COUNT_INVALID',
      ['preservedValueCount'],
      'Preserved value count must exactly match preserved entries and names'
    )
  return valid(entries)
}

export const validateUnknownFieldObservation = (
  value: unknown
): ContractValidationResult<UnknownFieldObservation> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string')
    return invalid('UNKNOWN_FIELD_SUMMARY_INVALID', [], 'Unknown field observation is invalid')
  if (value.kind === 'unknown' || value.kind === 'not-observed') {
    return hasExactKeys(value, ['kind'])
      ? valid({ kind: value.kind })
      : invalid('UNKNOWN_FIELD_SUMMARY_SHAPE_INVALID', [], 'Unknown field absence has extra fields')
  }
  if (
    value.kind !== 'observed' ||
    !hasExactKeys(value, [
      'kind',
      'fieldNames',
      'fieldCount',
      'preservedValueCount',
      'values',
      'truncated',
      'rawDocumentDigest'
    ])
  )
    return invalid(
      'UNKNOWN_FIELD_SUMMARY_SHAPE_INVALID',
      [],
      'Unknown field observation is invalid'
    )
  const summary = validateUnknownFieldSummary({
    kind: 'observed',
    fieldNames: value.fieldNames,
    fieldCount: value.fieldCount,
    preservedValueCount: value.preservedValueCount,
    truncated: value.truncated,
    rawDocumentDigest: value.rawDocumentDigest
  })
  if (!summary.ok) return summary
  if (summary.value.kind !== 'observed')
    return invalid(
      'UNKNOWN_FIELD_SUMMARY_INVALID',
      [],
      'Observed field summary lost its discriminant'
    )
  const entries = validateUnknownFieldEntries(
    value.values,
    summary.value.fieldNames,
    summary.value.preservedValueCount
  )
  if (!entries.ok) return entries
  return valid({ ...summary.value, values: entries.value })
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
  const unknownFields = validateUnknownFieldObservation(value.unknownFieldSummary)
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
    value.length === 0 ||
    value.length > MAX_ARRAY_ITEMS ||
    value.some((item) => typeof item !== 'string' || item.length === 0 || item.length > 128) ||
    new Set(value).size !== value.length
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
  value: unknown,
  diagnosticRegistry?: readonly { readonly id: string; readonly code: string }[]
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
    if (!ids.ok) return ids
    const expectedCode: Record<Exclude<InfoJsonParseKind, 'parsed'>, string> = {
      malformed: 'MALFORMED_INFO_JSON',
      'duplicate-key': 'DUPLICATE_JSON_KEY',
      oversized: 'INFO_JSON_OVERSIZED'
    }
    if (diagnosticRegistry !== undefined) {
      const byId = new Map(diagnosticRegistry.map((diagnostic) => [diagnostic.id, diagnostic.code]))
      if (
        ids.value.some(
          (id) => byId.get(id) !== expectedCode[value.kind as Exclude<InfoJsonParseKind, 'parsed'>]
        )
      )
        return invalid(
          'INFO_JSON_DIAGNOSTIC_INVALID',
          ['diagnosticIds'],
          'Failed Info.json parser diagnostics must resolve to the expected code'
        )
    }
    return valid({
      kind: value.kind as Exclude<InfoJsonParseKind, 'parsed'>,
      diagnosticIds: ids.value
    })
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
  const unknownFieldObservation = value.projection.unknownFieldSummary
  return {
    kind: 'observed',
    parseKind: 'parsed',
    packageName: value.projection.packageName,
    installRule: value.projection.installRule,
    unknownFields:
      unknownFieldObservation.kind === 'observed'
        ? {
            kind: 'observed',
            fieldNames: unknownFieldObservation.fieldNames,
            fieldCount: unknownFieldObservation.fieldCount,
            preservedValueCount: unknownFieldObservation.preservedValueCount,
            truncated: unknownFieldObservation.truncated,
            rawDocumentDigest: unknownFieldObservation.rawDocumentDigest
          }
        : unknownFieldObservation
  }
}

export const hasNonCanonicalInstallRulesField = (value: InfoJsonProjection): boolean =>
  value.unknownFieldSummary.kind === 'observed' &&
  value.unknownFieldSummary.fieldNames.includes('InstallRules')

export const hasInstallRuleFieldContradiction = (value: InfoJsonProjection): boolean =>
  value.installRule.kind === 'present' &&
  value.unknownFieldSummary.kind === 'observed' &&
  value.unknownFieldSummary.fieldNames.includes('InstallRules')
