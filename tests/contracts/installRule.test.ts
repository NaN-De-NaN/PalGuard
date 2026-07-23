import assert from 'node:assert/strict'
import test from 'node:test'
import {
  installRuleHasUnsupportedEntry,
  validateInstallRuleSummary
} from '../../src/shared/installRule'

const entry = {
  type: 'known-type' as const,
  declaredServerTarget: 'true' as const,
  targetCount: { kind: 'unknown' as const },
  rawEntryDigest: { kind: 'unknown' as const }
}

test('InstallRule is canonical, opaque, and non-executable', () => {
  const result = validateInstallRuleSummary({
    sourceField: 'InstallRule',
    ruleCount: 1,
    provenance: ['REPOSITORY_CONFIRMED'],
    entries: [entry]
  })
  assert.equal(result.ok, true)
  if (result.ok) assert.equal(installRuleHasUnsupportedEntry(result.value), false)
  assert.equal(
    validateInstallRuleSummary({
      sourceField: 'InstallRules',
      ruleCount: 1,
      provenance: ['UNKNOWN'],
      entries: [entry]
    }).ok,
    false
  )
  assert.equal(
    validateInstallRuleSummary({
      sourceField: 'InstallRule',
      ruleCount: 1,
      provenance: ['UNKNOWN'],
      entries: [{ ...entry, type: 'unknown-type' }]
    }).ok,
    true
  )
})
