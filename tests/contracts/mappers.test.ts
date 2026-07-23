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
  assert.deepEqual(mapped.value.evidenceIds, [
    'runtime-stage2b',
    'runtime-f01-workshop',
    'runtime-f01-steam'
  ])
  assert.equal(mapped.value.identitySummary.packageContentSnapshotDigest.kind, 'known')
  assert.equal(mapped.value.installRuleSummary.kind, 'absent')
})

test('mapper projects bounded unknown values into summary counts without exposing values', () => {
  const source = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-05')?.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  assert.equal(source.infoJson.kind, 'parsed')
  if (source.infoJson.kind !== 'parsed') return
  assert.equal(source.infoJson.projection.unknownFieldSummary.kind, 'observed')
  if (source.infoJson.projection.unknownFieldSummary.kind !== 'observed') return
  assert.equal(source.infoJson.projection.unknownFieldSummary.values.length, 2)
  const mapped = mapDetectedPackageToDto(source, syntheticEvidenceRegistry)
  assert.equal(mapped.ok, true)
  if (!mapped.ok) return
  assert.equal(mapped.value.infoJsonSummary.kind, 'observed')
  if (mapped.value.infoJsonSummary.kind !== 'observed') return
  assert.equal('values' in mapped.value.infoJsonSummary.unknownFields, false)
  assert.equal(mapped.value.infoJsonSummary.unknownFields.kind, 'observed')
  if (mapped.value.infoJsonSummary.unknownFields.kind !== 'observed') return
  assert.equal(mapped.value.infoJsonSummary.unknownFields.preservedValueCount, 2)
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
