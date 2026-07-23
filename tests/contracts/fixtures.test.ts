import assert from 'node:assert/strict'
import test from 'node:test'
import { validateEvidenceRegistry } from '../../src/shared/evidence'
import { validateDetectionResponseDto } from '../../src/shared/dtoValidators'
import { validateDetectedPackageSnapshot } from '../../src/shared/snapshot'
import { stage2bFixtures } from '../fixtures/synthetic/stage2bFixtures'

test('F-01 through F-16 are present in order', () => {
  assert.equal(stage2bFixtures.length, 16)
  assert.deepEqual(
    stage2bFixtures.map((fixture) => fixture.fixtureId),
    Array.from({ length: 16 }, (_, index) => `F-${String(index + 1).padStart(2, '0')}`)
  )
})

for (const fixture of stage2bFixtures) {
  test(`${fixture.fixtureId} validates as an in-memory bounded contract fixture`, () => {
    assert.equal(validateEvidenceRegistry(fixture.evidenceRegistry).ok, true, fixture.fixtureId)
    assert.ok(fixture.input.parserResults.length > 0, fixture.fixtureId)
    assert.ok(fixture.expectedBlockedFacts.length > 0, fixture.fixtureId)
    assert.deepEqual(
      fixture.expectedDiagnosticCodes,
      fixture.diagnostics.map((diagnostic) => diagnostic.code),
      fixture.fixtureId
    )
    const packageObservationIds = fixture.input.packages.map(
      (packageSnapshot) => packageSnapshot.observationId
    )
    const diagnosticRegistry = fixture.diagnostics.map((diagnostic) => ({
      id: diagnostic.id,
      code: diagnostic.code
    }))
    for (const packageSnapshot of fixture.input.packages) {
      assert.equal(
        validateDetectedPackageSnapshot(packageSnapshot, fixture.evidenceRegistry, {
          packageObservationIds,
          diagnosticRegistry
        }).ok,
        true,
        fixture.fixtureId
      )
      assert.ok(['steam-client', 'windows-dedicated-server'].includes(packageSnapshot.target))
      assert.ok(packageSnapshot.provenance.length > 0)
      assert.equal(new Set(packageSnapshot.provenance).size, packageSnapshot.provenance.length)
      assert.ok(packageSnapshot.technology.length > 0)
      assert.equal(new Set(packageSnapshot.technology).size, packageSnapshot.technology.length)
      assert.ok(['stable', 'observation-only', 'ambiguous'].includes(packageSnapshot.identity.kind))
      assert.equal(Object.keys(packageSnapshot.authority).length, 5)
      assert.equal(packageSnapshot.authority.palguardOperation, 'none')
      assert.ok(
        packageSnapshot.evidenceIds.every((id) =>
          fixture.evidenceRegistry.some((entry) => entry.id === id)
        )
      )
      assert.ok(packageSnapshot.support.length > 0)
      assert.ok(packageSnapshot.validation.length > 0)
      assert.ok(packageSnapshot.availability.length > 0)
      assert.ok(packageSnapshot.lifecycle.length > 0)
      assert.ok(packageSnapshot.processRace.length > 0)
      for (const diagnosticId of packageSnapshot.diagnosticIds)
        assert.ok(
          fixture.diagnostics.some((diagnostic) => diagnostic.id === diagnosticId),
          fixture.fixtureId
        )
      if (packageSnapshot.infoJson.kind === 'parsed') {
        if (packageSnapshot.infoJson.projection.unknownFieldSummary.kind === 'observed') {
          assert.equal(
            packageSnapshot.infoJson.projection.unknownFieldSummary.values.length,
            packageSnapshot.infoJson.projection.unknownFieldSummary.preservedValueCount
          )
        }
      }
      for (const artifact of packageSnapshot.artifacts) {
        assert.ok(artifact.grouping.length > 0)
        assert.ok(artifact.memberCount >= artifact.memberDigests.length)
      }
      assert.equal(
        packageSnapshot.identity.kind === 'stable' &&
          packageSnapshot.identity.stableKey.includes('C:\\'),
        false
      )
    }
  })
}

test('fixture snapshots preserve the shared authority invariant', () => {
  for (const fixture of stage2bFixtures) {
    for (const packageSnapshot of fixture.input.packages) {
      assert.equal(packageSnapshot.authority.palguardOperation, 'none')
    }
  }
})

test('fixtures preserve dedicated failure facts', () => {
  const f04 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-04')
  assert.notEqual(f04, undefined)
  if (f04 !== undefined) {
    assert.deepEqual(
      f04.input.parserResults.map((result) => result.kind),
      ['malformed', 'duplicate-key']
    )
    assert.equal(f04.expectedDtoOutcome, 'partial')
  }
  const f13 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-13')
  assert.notEqual(f13, undefined)
  if (f13 !== undefined) assert.equal(f13.input.packages[0]?.availability, 'downloading')
})

test('snapshot identity invariants reject provenance, technology, and anchor digest contradictions', () => {
  const f02 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-02')
  assert.notEqual(f02, undefined)
  if (f02 === undefined) return
  const source = f02.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  assert.equal(
    validateDetectedPackageSnapshot(
      { ...source, provenance: ['official-workshop', 'manual-install'] },
      f02.evidenceRegistry,
      {
        packageObservationIds: f02.input.packages.map((item) => item.observationId),
        diagnosticRegistry: f02.diagnostics.map((item) => ({ id: item.id, code: item.code }))
      }
    ).ok,
    false
  )
  assert.equal(
    validateDetectedPackageSnapshot(
      { ...source, provenance: ['official-workshop', 'official-workshop'] },
      f02.evidenceRegistry
    ).ok,
    false
  )
  assert.equal(
    validateDetectedPackageSnapshot({ ...source, technology: ['pak', 'pak'] }, f02.evidenceRegistry)
      .ok,
    false
  )
  assert.equal(
    validateDetectedPackageSnapshot(
      {
        ...source,
        packageContentSnapshotDigest: {
          kind: 'known',
          algorithm: 'sha-256',
          value: 'a'.repeat(64)
        }
      },
      f02.evidenceRegistry
    ).ok,
    false
  )
})

test('nested diagnostics and dependency candidates must resolve to the result registries', () => {
  const f08 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-08')
  assert.notEqual(f08, undefined)
  if (f08 === undefined) return
  const source = f08.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  const context = {
    packageObservationIds: f08.input.packages.map((item) => item.observationId),
    diagnosticRegistry: f08.diagnostics.map((item) => ({ id: item.id, code: item.code }))
  }
  assert.equal(
    validateDetectedPackageSnapshot(
      {
        ...source,
        dependencies: [
          {
            ...source.dependencies[0],
            candidateObservationIds: ['missing-observation']
          }
        ]
      },
      f08.evidenceRegistry,
      context
    ).ok,
    false
  )
  assert.equal(
    validateDetectedPackageSnapshot(
      {
        ...source,
        dependencies: [
          {
            ...source.dependencies[0],
            diagnosticIds: ['missing-diagnostic']
          }
        ]
      },
      f08.evidenceRegistry,
      context
    ).ok,
    false
  )
})

test('timestamp validation rejects calendar-invalid UTC values', () => {
  const response = {
    contract: { name: 'palguard.read-only-detection', version: 1 },
    outcome: 'fatal',
    generatedAtUtc: '2026-02-31T00:00:00.000Z',
    evidenceRegistry: [],
    result: { kind: 'fatal', packages: [] },
    diagnostics: []
  }
  assert.equal(validateDetectionResponseDto(response).ok, false)
})
