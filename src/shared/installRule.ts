import { MAX_ARRAY_ITEMS } from './contractConstants'
import { validateDigest, Digest } from './digest'
import { SpecificationEvidenceClass } from './evidence'
import {
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isNonNegativeSafeInteger,
  isPlainRecord,
  valid
} from './validation'
import { FieldPresence, validateFieldPresence } from './metadataPresence'

export interface InstallRuleObservation {
  readonly sourceField: 'InstallRule'
  readonly ruleCount: number
  readonly provenance: readonly SpecificationEvidenceClass[]
  readonly entries: readonly InstallRuleEntrySummary[]
}

export interface InstallRuleEntrySummary {
  readonly type: 'known-type' | 'unknown-type' | 'not-observed'
  readonly declaredServerTarget: 'true' | 'false' | 'absent' | 'unknown'
  readonly targetCount: FieldPresence<number>
  readonly rawEntryDigest: Digest
}

const ruleTypes = ['known-type', 'unknown-type', 'not-observed'] as const
const serverTargets = ['true', 'false', 'absent', 'unknown'] as const
const specClasses: readonly SpecificationEvidenceClass[] = [
  'OFFICIAL_CONFIRMED',
  'REPOSITORY_CONFIRMED',
  'TOOL_REPOSITORY_CONFIRMED',
  'COMMUNITY_REPORTED',
  'INFERRED',
  'UNKNOWN',
  'UNRESOLVED_CONTRADICTION'
]

export const validateInstallRuleEntrySummary = (
  value: unknown
): ContractValidationResult<InstallRuleEntrySummary> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, ['type', 'declaredServerTarget', 'targetCount', 'rawEntryDigest'])
  ) {
    return invalid(
      'INSTALL_RULE_ENTRY_SHAPE_INVALID',
      [],
      'InstallRule entry summary has an unexpected field'
    )
  }
  if (
    !ruleTypes.includes(value.type as (typeof ruleTypes)[number]) ||
    !serverTargets.includes(value.declaredServerTarget as (typeof serverTargets)[number])
  ) {
    return invalid('INSTALL_RULE_ENTRY_INVALID', [], 'InstallRule entry discriminant is unknown')
  }
  const targetCount = validateFieldPresence(value.targetCount, isNonNegativeSafeInteger)
  if (
    !targetCount.ok ||
    (targetCount.ok &&
      targetCount.value.kind === 'present' &&
      targetCount.value.value > MAX_ARRAY_ITEMS)
  ) {
    return invalid(
      'INSTALL_RULE_TARGET_COUNT_INVALID',
      ['targetCount'],
      'InstallRule target count is invalid or exceeds the bound'
    )
  }
  const digest = validateDigest(value.rawEntryDigest)
  if (!digest.ok) {
    return invalid(
      'INSTALL_RULE_DIGEST_INVALID',
      ['rawEntryDigest'],
      'InstallRule entry digest is invalid'
    )
  }
  return valid({
    type: value.type as (typeof ruleTypes)[number],
    declaredServerTarget: value.declaredServerTarget as (typeof serverTargets)[number],
    targetCount: targetCount.value,
    rawEntryDigest: digest.value
  })
}

export const validateInstallRuleSummary = (
  value: unknown
): ContractValidationResult<InstallRuleObservation> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, ['sourceField', 'ruleCount', 'provenance', 'entries'])
  ) {
    return invalid(
      'INSTALL_RULE_SHAPE_INVALID',
      [],
      'InstallRule observation has an unexpected field'
    )
  }
  if (
    value.sourceField !== 'InstallRule' ||
    !isNonNegativeSafeInteger(value.ruleCount) ||
    !Array.isArray(value.entries) ||
    value.entries.length > MAX_ARRAY_ITEMS ||
    value.ruleCount !== value.entries.length
  ) {
    return invalid('INSTALL_RULE_INVALID', [], 'InstallRule source/count/entries are invalid')
  }
  if (
    !Array.isArray(value.provenance) ||
    value.provenance.length > specClasses.length ||
    value.provenance.some((item) => !specClasses.includes(item as SpecificationEvidenceClass))
  ) {
    return invalid(
      'INSTALL_RULE_PROVENANCE_INVALID',
      ['provenance'],
      'InstallRule provenance is invalid'
    )
  }
  const entries: InstallRuleEntrySummary[] = []
  for (let index = 0; index < value.entries.length; index += 1) {
    const entry = validateInstallRuleEntrySummary(value.entries[index])
    if (!entry.ok) {
      return {
        ok: false,
        issues: entry.issues.map((issue) => ({ ...issue, path: ['entries', index, ...issue.path] }))
      }
    }
    entries.push(entry.value)
  }
  return valid({
    sourceField: 'InstallRule',
    ruleCount: value.ruleCount,
    provenance: value.provenance as readonly SpecificationEvidenceClass[],
    entries
  })
}

export const installRuleHasUnsupportedEntry = (value: InstallRuleObservation): boolean =>
  value.entries.some((entry) => entry.type === 'unknown-type')
