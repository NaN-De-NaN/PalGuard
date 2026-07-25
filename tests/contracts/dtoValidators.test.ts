import assert from 'node:assert/strict'
import test from 'node:test'
import {
  validateDetectedPackageDto,
  isDetectionResponseDto,
  validateDetectionResponseDto
} from '../../src/shared/dtoValidators'
import { mapDetectionResultToDto } from '../../src/shared/mappers'
import { validateDetectedPackageSnapshot } from '../../src/shared/snapshot'
import { DetectedPackageDto, DetectionResponseDto } from '../../src/shared/dto'
import { stage2bFixtures } from '../fixtures/synthetic/stage2bFixtures'
import { utf8ByteLength } from '../../src/shared/validation'

const responseFor = (fixture: (typeof stage2bFixtures)[number]): DetectionResponseDto => {
  const mapped = mapDetectionResultToDto(
    {
      kind: fixture.expectedDtoOutcome,
      packages: fixture.input.packages,
      diagnostics: fixture.diagnostics,
      evidenceRegistry: fixture.evidenceRegistry
    },
    '2026-07-23T00:00:00.000Z'
  )
  assert.equal(mapped.ok, true, fixture.fixtureId)
  if (!mapped.ok) throw new Error(`Fixture ${fixture.fixtureId} did not map`)
  return mapped.value
}

test('DTO envelope rejects outcome mismatch, fatal packages, unsupported version, and extra fields', () => {
  const base = {
    contract: { name: 'palguard.read-only-detection', version: 1 },
    outcome: 'fatal',
    generatedAtUtc: '2026-07-23T00:00:00.000Z',
    evidenceRegistry: [],
    result: { kind: 'fatal', packages: [] },
    diagnostics: []
  }
  assert.equal(validateDetectionResponseDto(base).ok, true)
  assert.equal(validateDetectionResponseDto({ ...base, outcome: 'complete' }).ok, false)
  assert.equal(
    validateDetectionResponseDto({
      ...base,
      contract: { name: 'palguard.read-only-detection', version: 2 }
    }).ok,
    false
  )
  assert.equal(
    validateDetectionResponseDto({ ...base, result: { kind: 'fatal', packages: [{}] } }).ok,
    false
  )
  assert.equal(validateDetectionResponseDto({ ...base, extra: true }).ok, false)
})

test('DTO type guard delegates to the complete validator', () => {
  assert.equal(isDetectionResponseDto({ contract: {}, result: {} }), false)
  assert.equal(
    isDetectionResponseDto({
      contract: { name: 'palguard.read-only-detection', version: 1 },
      outcome: 'fatal',
      generatedAtUtc: '2026-07-23T00:00:00.000Z',
      evidenceRegistry: [],
      result: { kind: 'fatal', packages: [] },
      diagnostics: []
    }),
    true
  )
})

test('all fixture responses map to bounded DTOs with explicit outcome', () => {
  for (const fixture of stage2bFixtures) {
    const mapped = mapDetectionResultToDto(
      {
        kind: fixture.expectedDtoOutcome,
        packages: fixture.input.packages,
        diagnostics: fixture.diagnostics,
        evidenceRegistry: fixture.evidenceRegistry
      },
      '2026-07-23T00:00:00.000Z'
    )
    assert.equal(mapped.ok, true, fixture.fixtureId)
    if (mapped.ok) {
      assert.equal(mapped.value.outcome, fixture.expectedDtoOutcome)
      assert.equal(mapped.value.result.kind, fixture.expectedDtoOutcome)
      assert.equal(validateDetectionResponseDto(mapped.value).ok, true, fixture.fixtureId)
      for (const packageDto of mapped.value.result.packages) {
        if (packageDto.infoJsonSummary.kind !== 'observed') continue
        if (packageDto.infoJsonSummary.parseKind !== 'parsed') {
          assert.notEqual(packageDto.infoJsonSummary.packageName.kind, 'present', fixture.fixtureId)
          assert.notEqual(packageDto.infoJsonSummary.installRule.kind, 'present', fixture.fixtureId)
          assert.notEqual(
            packageDto.infoJsonSummary.unknownFields.kind,
            'observed',
            fixture.fixtureId
          )
        }
      }
    }
  }
})

test('DTO response rejects duplicate package observation IDs and dangling package diagnostics', () => {
  const fixture = stage2bFixtures[0]
  assert.notEqual(fixture, undefined)
  if (fixture === undefined) return
  const source = fixture.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  const mapped = mapDetectionResultToDto(
    {
      kind: 'complete',
      packages: [source, source],
      diagnostics: [],
      evidenceRegistry: fixture.evidenceRegistry
    },
    '2026-07-23T00:00:00.000Z'
  )
  assert.equal(mapped.ok, false)
  const dangling = mapDetectionResultToDto(
    {
      kind: 'partial',
      packages: [{ ...source, diagnosticIds: ['missing-diagnostic'] }],
      diagnostics: [],
      evidenceRegistry: fixture.evidenceRegistry
    },
    '2026-07-23T00:00:00.000Z'
  )
  assert.equal(dangling.ok, false)
})

test('failed Info.json diagnostics require the matching top-level code', () => {
  const fixture = stage2bFixtures.find((item) => item.fixtureId === 'F-04')
  assert.notEqual(fixture, undefined)
  if (fixture === undefined) return
  const source = fixture.input.packages[0]
  assert.notEqual(source, undefined)
  if (source === undefined) return
  const context = {
    packageObservationIds: fixture.input.packages.map((item) => item.observationId),
    diagnosticRegistry: fixture.diagnostics.map((item) => ({ id: item.id, code: item.code }))
  }
  const missing = mapDetectionResultToDto(
    {
      kind: 'partial',
      packages: [{ ...source, infoJson: { kind: 'malformed', diagnosticIds: [] } }],
      diagnostics: fixture.diagnostics,
      evidenceRegistry: fixture.evidenceRegistry
    },
    '2026-07-23T00:00:00.000Z'
  )
  assert.equal(missing.ok, false)
  const wrongCode = mapDetectionResultToDto(
    {
      kind: 'partial',
      packages: [
        {
          ...source,
          infoJson: { kind: 'malformed', diagnosticIds: ['diag-f04-duplicate'] },
          diagnosticIds: ['diag-f04-duplicate']
        }
      ],
      diagnostics: fixture.diagnostics,
      evidenceRegistry: fixture.evidenceRegistry
    },
    '2026-07-23T00:00:00.000Z'
  )
  assert.equal(wrongCode.ok, false)
  assert.equal(validateDetectedPackageSnapshot(source, fixture.evidenceRegistry, context).ok, true)
})

test('DTO required diagnostics resolve by package ID, code, and subject', () => {
  const f04 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-04')
  const f06 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-06')
  const f07 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-07')
  const f11 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-11')
  assert.notEqual(f04, undefined)
  assert.notEqual(f06, undefined)
  assert.notEqual(f07, undefined)
  assert.notEqual(f11, undefined)
  if (f04 === undefined || f06 === undefined || f07 === undefined || f11 === undefined) return

  const malformedResponse = responseFor(f04)
  if (malformedResponse.result.kind !== 'partial') return
  const malformedPackage = malformedResponse.result.packages[0]
  assert.notEqual(malformedPackage, undefined)
  if (malformedPackage === undefined) return
  assert.equal(
    validateDetectionResponseDto({
      ...malformedResponse,
      result: {
        kind: 'partial',
        packages: [
          {
            ...malformedPackage,
            diagnosticIds: ['diag-f04-duplicate']
          },
          malformedResponse.result.packages[1]
        ]
      }
    }).ok,
    false,
    'malformed Info.json cannot be satisfied by a different diagnostic code'
  )
  assert.equal(
    validateDetectionResponseDto({
      ...malformedResponse,
      diagnostics: malformedResponse.diagnostics.map((diagnostic) =>
        diagnostic.id === 'diag-f04-malformed'
          ? { ...diagnostic, subjectRef: 'obs-f04-duplicate' }
          : diagnostic
      )
    }).ok,
    false,
    'required diagnostics must point to the package observation'
  )
  assert.equal(
    validateDetectionResponseDto({
      ...malformedResponse,
      result: {
        kind: 'partial',
        packages: [{ ...malformedPackage, diagnosticIds: [] }, malformedResponse.result.packages[1]]
      }
    }).ok,
    false,
    'malformed Info.json requires a diagnostic'
  )

  const installRulesResponse = responseFor(f06)
  if (installRulesResponse.result.kind !== 'partial') return
  assert.equal(
    validateDetectionResponseDto({
      ...installRulesResponse,
      result: {
        kind: 'partial',
        packages: [{ ...installRulesResponse.result.packages[0], diagnosticIds: [] }]
      }
    }).ok,
    false,
    'non-canonical InstallRules requires diagnostics'
  )

  const unknownRuleResponse = responseFor(f07)
  if (unknownRuleResponse.result.kind !== 'partial') return
  assert.equal(
    validateDetectionResponseDto({
      ...unknownRuleResponse,
      result: {
        kind: 'partial',
        packages: [{ ...unknownRuleResponse.result.packages[0], diagnosticIds: [] }]
      }
    }).ok,
    false,
    'unknown InstallRule type requires diagnostics'
  )

  const manifestResponse = responseFor(f11)
  if (manifestResponse.result.kind !== 'partial') return
  assert.equal(
    validateDetectionResponseDto({
      ...manifestResponse,
      result: {
        kind: 'partial',
        packages: [{ ...manifestResponse.result.packages[0], diagnosticIds: [] }]
      }
    }).ok,
    false,
    'observed manifest requires diagnostics'
  )
})

test('malformed DTO summaries cannot retain present metadata', () => {
  const fixture = stage2bFixtures.find((item) => item.fixtureId === 'F-04')
  assert.notEqual(fixture, undefined)
  if (fixture === undefined) return
  const mapped = mapDetectionResultToDto(
    {
      kind: 'partial',
      packages: fixture.input.packages,
      diagnostics: fixture.diagnostics,
      evidenceRegistry: fixture.evidenceRegistry
    },
    '2026-07-23T00:00:00.000Z'
  )
  assert.equal(mapped.ok, true)
  if (!mapped.ok || mapped.value.result.kind !== 'partial') return
  const packageDto = mapped.value.result.packages[0]
  assert.notEqual(packageDto, undefined)
  if (packageDto === undefined) return
  const invalidSummary = {
    ...packageDto,
    infoJsonSummary: {
      kind: 'observed' as const,
      parseKind: 'malformed' as const,
      packageName: { kind: 'present' as const, value: 'should-not-pass' },
      installRule: { kind: 'unknown' as const },
      unknownFields: { kind: 'unknown' as const }
    }
  }
  assert.equal(
    validateDetectionResponseDto({
      ...mapped.value,
      result: { kind: 'partial', packages: [invalidSummary] }
    }).ok,
    false
  )
})

test('DTO collections and identity/provenance summaries reject contradictions', () => {
  const f01 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-01')
  const f02 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-02')
  const f14 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-14')
  assert.notEqual(f01, undefined)
  assert.notEqual(f02, undefined)
  assert.notEqual(f14, undefined)
  if (f01 === undefined || f02 === undefined || f14 === undefined) return
  const mapPackage = (fixture: typeof f01): DetectedPackageDto => {
    const mapped = mapDetectionResultToDto(
      {
        kind: fixture.expectedDtoOutcome,
        packages: fixture.input.packages,
        diagnostics: fixture.diagnostics,
        evidenceRegistry: fixture.evidenceRegistry
      },
      '2026-07-23T00:00:00.000Z'
    )
    assert.equal(mapped.ok, true, fixture.fixtureId)
    if (!mapped.ok || mapped.value.result.kind === 'fatal') throw new Error('Fixture did not map')
    const packageDto = mapped.value.result.packages[0]
    if (packageDto === undefined) throw new Error('Fixture package is missing')
    return packageDto
  }
  const packageDto = mapPackage(f01)
  const serverPackageDto = mapPackage(f02)
  const rulePackageDto = mapPackage(f14)
  const validate = (candidate: unknown): boolean =>
    validateDetectedPackageDto(candidate, f01.evidenceRegistry).ok

  assert.equal(
    validate({ ...packageDto, provenance: ['official-workshop', 'official-workshop'] }),
    false
  )
  assert.equal(validate({ ...packageDto, technology: ['pak', 'pak'] }), false)
  assert.equal(
    validate({
      ...packageDto,
      evidenceIds: [packageDto.evidenceIds[0], packageDto.evidenceIds[0]]
    }),
    false
  )
  assert.equal(validate({ ...packageDto, diagnosticIds: ['diag-f01', 'diag-f01'] }), false)
  assert.equal(
    validate({ ...packageDto, provenance: ['official-workshop', 'manual-install'] }),
    false
  )
  assert.equal(validate({ ...packageDto, provenance: ['manual-install'] }), false)
  assert.equal(
    validate({
      ...packageDto,
      identitySummary: {
        ...packageDto.identitySummary,
        packageName: { kind: 'present', value: 'DifferentName' }
      }
    }),
    false
  )
  assert.equal(
    validate({
      ...packageDto,
      identitySummary: {
        ...packageDto.identitySummary,
        workshopItemId: { kind: 'present', value: 'different-workshop-item' }
      }
    }),
    false
  )
  assert.equal(
    validate({
      ...packageDto,
      identitySummary: { ...packageDto.identitySummary, infoJsonDigest: { kind: 'unknown' } }
    }),
    false
  )
  assert.equal(
    validate({
      ...serverPackageDto,
      identitySummary: {
        ...serverPackageDto.identitySummary,
        packageContentSnapshotDigest: { kind: 'known', algorithm: 'sha-256', value: 'a'.repeat(64) }
      }
    }),
    false
  )
  assert.equal(
    validate({
      ...packageDto,
      infoJsonSummary: {
        ...packageDto.infoJsonSummary,
        packageName: { kind: 'present', value: 'DifferentName' }
      }
    }),
    false
  )
  assert.equal(validate({ ...rulePackageDto, installRuleSummary: { kind: 'absent' } }), false)
})

test('ambiguous DTOs preserve candidate-specific identity values as unknown', () => {
  const fixture = stage2bFixtures.find((item) => item.fixtureId === 'F-03')
  assert.notEqual(fixture, undefined)
  if (fixture === undefined) return
  const sourceA = fixture.input.packages[0]
  const sourceB = fixture.input.packages[1]
  assert.notEqual(sourceA, undefined)
  assert.notEqual(sourceB, undefined)
  if (sourceA === undefined || sourceB === undefined) return
  if (sourceA.identity.kind !== 'stable' || sourceB.identity.kind !== 'stable') return
  const mapped = mapDetectionResultToDto(
    {
      kind: fixture.expectedDtoOutcome,
      packages: [
        {
          ...sourceA,
          identity: {
            kind: 'ambiguous',
            candidates: [sourceA.identity.candidate, sourceB.identity.candidate],
            diagnosticIds: ['diag-f03-name-a']
          },
          provenance: ['official-workshop'],
          diagnosticIds: ['diag-f03-name-a']
        }
      ],
      diagnostics: fixture.diagnostics,
      evidenceRegistry: fixture.evidenceRegistry
    },
    '2026-07-23T00:00:00.000Z'
  )
  assert.equal(mapped.ok, true)
  if (!mapped.ok || mapped.value.result.kind === 'fatal') return
  const packageDto = mapped.value.result.packages[0]
  assert.notEqual(packageDto, undefined)
  if (packageDto === undefined) return
  assert.deepEqual(packageDto.identitySummary.packageName, { kind: 'unknown' })
  assert.deepEqual(packageDto.identitySummary.workshopItemId, { kind: 'unknown' })
  assert.deepEqual(packageDto.identitySummary.infoJsonDigest, { kind: 'unknown' })
  assert.equal(validateDetectionResponseDto(mapped.value).ok, true)
  assert.equal(
    validateDetectionResponseDto({
      ...mapped.value,
      result: {
        kind: 'partial',
        packages: [
          {
            ...packageDto,
            identitySummary: {
              ...packageDto.identitySummary,
              packageName: { kind: 'present', value: 'SharedName' }
            }
          }
        ]
      }
    }).ok,
    false
  )
})

test('UTF-8 response sizing handles ASCII, Japanese, emoji, and lone surrogates', () => {
  assert.equal(utf8ByteLength('PalGuard'), 8)
  assert.equal(utf8ByteLength('日本'), 6)
  assert.equal(utf8ByteLength('😀'), 4)
  assert.equal(utf8ByteLength('\uD83D\uDE00'), 4)
  assert.equal(utf8ByteLength('\uD800'), 3)
  assert.equal(utf8ByteLength('\uDC00'), 3)
})
