import assert from 'node:assert/strict'
import test from 'node:test'
import { mapDetectedPackageToDto } from '../../src/shared/mappers'
import { validateDetectionResponseDto } from '../../src/shared/dtoValidators'
import { syntheticEvidenceRegistry, stage2bFixtures } from '../fixtures/synthetic/stage2bFixtures'

test('mapper preserves authority, identity, evidence, states, and presence variants', () => {
  const source = stage2bFixtures[0]?.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  const mapped = mapDetectedPackageToDto(source, syntheticEvidenceRegistry)
  assert.equal(mapped.ok, true)
  if (!mapped.ok) return
  assert.equal(mapped.value.authoritySummary.palguardOperation, 'none')
  assert.equal(mapped.value.identity.kind, 'stable')
  assert.deepEqual(mapped.value.evidenceIds, ['runtime-stage2b'])
  assert.equal(mapped.value.identitySummary.packageContentSnapshotDigest.kind, 'known')
  assert.equal(mapped.value.installRuleSummary.kind, 'absent')
})

test('mapper rejects invalid snapshots instead of manufacturing success', () => {
  const source = stage2bFixtures[0]?.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  const invalidSnapshot = {
    ...source,
    authority: { ...source.authority, palguardOperation: 'steam' }
  }
  const mapped = mapDetectedPackageToDto(invalidSnapshot, syntheticEvidenceRegistry)
  assert.equal(mapped.ok, false)
  const response = validateDetectionResponseDto({
    contract: { name: 'palguard.read-only-detection', version: 1 },
    outcome: 'complete',
    generatedAtUtc: '2026-07-23T00:00:00.000Z',
    evidenceRegistry: syntheticEvidenceRegistry,
    result: { kind: 'complete', packages: [] },
    diagnostics: []
  })
  assert.equal(response.ok, true)
})
