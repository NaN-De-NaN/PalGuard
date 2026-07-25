import assert from 'node:assert/strict'
import test from 'node:test'
import { mapDetectedPackageToDto, mapDetectionResultToDto } from '../../src/shared/mappers'
import { validateDetectionResponseDto } from '../../src/shared/dtoValidators'
import { syntheticEvidenceRegistry, stage2bFixtures } from '../fixtures/synthetic/stage2bFixtures'
import { SnapshotValidationContext } from '../../src/shared/snapshot'

const contextFor = (fixture: (typeof stage2bFixtures)[number]): SnapshotValidationContext => ({
  packageObservationIds: fixture.input.packages.map((item) => item.observationId),
  diagnosticRegistry: fixture.diagnostics.map((item) => ({ id: item.id, code: item.code }))
})

test('mapper preserves authority, identity, evidence, states, and presence variants', () => {
  const source = stage2bFixtures[0]?.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  const fixture = stage2bFixtures[0]
  assert.notEqual(fixture, undefined)
  if (fixture === undefined) return
  const mapped = mapDetectedPackageToDto(source, syntheticEvidenceRegistry, contextFor(fixture))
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
  const fixture = stage2bFixtures.find((item) => item.fixtureId === 'F-05')
  assert.notEqual(fixture, undefined)
  if (fixture === undefined) return
  const mapped = mapDetectedPackageToDto(source, syntheticEvidenceRegistry, contextFor(fixture))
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
  const fixture = stage2bFixtures[0]
  assert.notEqual(fixture, undefined)
  if (fixture === undefined) return
  const mapped = mapDetectedPackageToDto(
    invalidSnapshot,
    syntheticEvidenceRegistry,
    contextFor(fixture)
  )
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

test('mapper rejects F-07 and F-11 when their required diagnostics are removed', () => {
  for (const fixtureId of ['F-07', 'F-11'] as const) {
    const fixture = stage2bFixtures.find((item) => item.fixtureId === fixtureId)
    assert.notEqual(fixture, undefined, fixtureId)
    if (fixture === undefined) continue
    const mapped = mapDetectionResultToDto(
      {
        kind: fixture.expectedDtoOutcome,
        packages: fixture.input.packages,
        diagnostics: [],
        evidenceRegistry: fixture.evidenceRegistry
      },
      '2026-07-23T00:00:00.000Z'
    )
    assert.equal(mapped.ok, false, fixtureId)
  }
})
