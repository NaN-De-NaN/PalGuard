import assert from 'node:assert/strict'
import test from 'node:test'
import { validateEvidenceRegistry } from '../../src/shared/evidence'
import { validateDetectionResponseDto } from '../../src/shared/dtoValidators'
import {
  validateDetectedPackageSnapshot,
  validateSnapshotValidationContext
} from '../../src/shared/snapshot'
import { SnapshotValidationContext } from '../../src/shared/snapshot'
import { stage2bFixtures } from '../fixtures/synthetic/stage2bFixtures'

const contextFor = (fixture: (typeof stage2bFixtures)[number]): SnapshotValidationContext => ({
  packageObservationIds: fixture.input.packages.map((item) => item.observationId),
  diagnosticRegistry: fixture.diagnostics.map((item) => ({ id: item.id, code: item.code }))
})

test('SnapshotValidationContext rejects duplicate, unknown, overwritten, and unbounded entries', () => {
  const base = {
    packageObservationIds: ['obs-context'],
    diagnosticRegistry: [{ id: 'diag-context', code: 'MALFORMED_INFO_JSON' }]
  }
  assert.equal(
    validateSnapshotValidationContext(
      {
        ...base,
        diagnosticRegistry: [
          { id: 'diag-context', code: 'MALFORMED_INFO_JSON' },
          { id: 'diag-context', code: 'DUPLICATE_JSON_KEY' }
        ]
      },
      'obs-context'
    ).ok,
    false,
    'duplicate diagnostic IDs cannot be overwritten by array order'
  )
  assert.equal(
    validateSnapshotValidationContext(
      { ...base, diagnosticRegistry: [{ id: 'diag-context', code: 'UNKNOWN_CODE' }] },
      'obs-context'
    ).ok,
    false,
    'unknown diagnostic codes are rejected'
  )
  assert.equal(
    validateSnapshotValidationContext(
      { ...base, packageObservationIds: ['obs-context', 'obs-context'] },
      'obs-context'
    ).ok,
    false,
    'duplicate package observation IDs are rejected'
  )
  assert.equal(
    validateSnapshotValidationContext(
      { ...base, diagnosticRegistry: [{ id: 'a'.repeat(129), code: 'MALFORMED_INFO_JSON' }] },
      'obs-context'
    ).ok,
    false,
    'diagnostic IDs are bounded'
  )
  assert.equal(
    validateSnapshotValidationContext(base, 'missing-observation').ok,
    false,
    'current observation must be present in the context'
  )
  assert.equal(
    validateSnapshotValidationContext({ ...base, extra: true }, 'obs-context').ok,
    false,
    'context extra fields are rejected'
  )
})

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
    const diagnosticCodeById = new Map(
      fixture.diagnostics.map((diagnostic) => [diagnostic.id, diagnostic.code])
    )
    const observedFacts = fixture.input.packages.map((packageSnapshot) => ({
      observationId: packageSnapshot.observationId,
      target: packageSnapshot.target,
      provenance: packageSnapshot.provenance,
      technology: packageSnapshot.technology,
      identityKind: packageSnapshot.identity.kind,
      authority: packageSnapshot.authority,
      support: packageSnapshot.support,
      validation: packageSnapshot.validation,
      availability: packageSnapshot.availability,
      lifecycle: packageSnapshot.lifecycle,
      processRace: packageSnapshot.processRace,
      infoJsonKind: packageSnapshot.infoJson.kind,
      artifactGroupings: packageSnapshot.artifacts.map((artifact) => artifact.grouping),
      diagnosticCodes: packageSnapshot.diagnosticIds.map((id) => {
        const code = diagnosticCodeById.get(id)
        if (code === undefined) throw new Error(`Missing diagnostic ${id}`)
        return code
      })
    }))
    assert.deepEqual(observedFacts, fixture.expectedPackageFacts, fixture.fixtureId)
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
      f02.evidenceRegistry,
      contextFor(f02)
    ).ok,
    false
  )
  assert.equal(
    validateDetectedPackageSnapshot(
      { ...source, technology: ['pak', 'pak'] },
      f02.evidenceRegistry,
      contextFor(f02)
    ).ok,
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
      f02.evidenceRegistry,
      contextFor(f02)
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

test('snapshot validation requires a diagnostic registry and resolves package diagnostics', () => {
  const f02 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-02')
  assert.notEqual(f02, undefined)
  if (f02 === undefined) return
  const source = f02.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  assert.equal(
    validateDetectedPackageSnapshot(source, f02.evidenceRegistry, {
      packageObservationIds: f02.input.packages.map((item) => item.observationId),
      diagnosticRegistry: []
    }).ok,
    false
  )
})

test('F-06 preserves plural-only InstallRules and rejects canonical/plural contradiction without its diagnostic', () => {
  const f06 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-06')
  const f14 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-14')
  assert.notEqual(f06, undefined)
  assert.notEqual(f14, undefined)
  if (f06 === undefined || f14 === undefined) return
  const source = f06.input.packages[0]
  const canonicalSource = f14.input.packages[0]
  assert.notEqual(source, undefined)
  assert.notEqual(canonicalSource, undefined)
  if (source === undefined || canonicalSource === undefined) return
  assert.equal(source.infoJson.kind, 'parsed')
  if (source.infoJson.kind !== 'parsed' || canonicalSource.infoJson.kind !== 'parsed') return
  assert.deepEqual(source.infoJson.projection.installRule, { kind: 'absent' })
  assert.equal(source.infoJson.projection.unknownFieldSummary.kind, 'observed')
  if (source.infoJson.projection.unknownFieldSummary.kind !== 'observed') return
  assert.deepEqual(source.infoJson.projection.unknownFieldSummary.fieldNames, ['InstallRules'])
  assert.deepEqual(
    f06.diagnostics.map((diagnostic) => diagnostic.code),
    ['NON_CANONICAL_INSTALL_RULE_FIELD', 'INSTALL_RULE_SCHEMA_UNKNOWN']
  )

  const contradiction = {
    ...source,
    infoJson: {
      kind: 'parsed' as const,
      projection: {
        ...source.infoJson.projection,
        installRule: canonicalSource.infoJson.projection.installRule
      }
    },
    diagnosticIds: ['diag-f06-rule', 'diag-f06-schema', 'diag-f06-contradiction']
  }
  const context = {
    packageObservationIds: f06.input.packages.map((item) => item.observationId),
    diagnosticRegistry: [
      ...f06.diagnostics.map((diagnostic) => ({ id: diagnostic.id, code: diagnostic.code })),
      { id: 'diag-f06-contradiction', code: 'CONTRADICTORY_EVIDENCE' as const }
    ]
  }
  assert.equal(
    validateDetectedPackageSnapshot(contradiction, f06.evidenceRegistry, {
      ...context,
      diagnosticRegistry: context.diagnosticRegistry.filter(
        (diagnostic) => diagnostic.code !== 'CONTRADICTORY_EVIDENCE'
      )
    }).ok,
    false
  )
  assert.equal(
    validateDetectedPackageSnapshot(contradiction, f06.evidenceRegistry, context).ok,
    true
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
