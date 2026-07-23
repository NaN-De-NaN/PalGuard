import assert from 'node:assert/strict'
import test from 'node:test'
import { validateAuthoritySummary } from '../../src/shared/authority'

test('authority preserves five independent axes and only none for PalGuard', () => {
  const authority = {
    deploymentContext: 'steam-source-destination',
    ownershipEvidence: 'steam-managed-source-observed',
    externalManagement: 'steam',
    externalDeletion: 'steam-or-platform-owner',
    palguardOperation: 'none'
  }
  assert.equal(validateAuthoritySummary(authority).ok, true)
  assert.equal(validateAuthoritySummary({ ...authority, palguardOperation: 'steam' }).ok, false)
  assert.equal(
    validateAuthoritySummary({
      ...authority,
      deploymentContext: 'official-loader-destination',
      ownershipEvidence: 'unknown'
    }).ok,
    true
  )
})
