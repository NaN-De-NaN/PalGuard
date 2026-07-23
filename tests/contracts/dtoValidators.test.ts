import assert from 'node:assert/strict'
import test from 'node:test'
import {
  isDetectionResponseDto,
  validateDetectionResponseDto
} from '../../src/shared/dtoValidators'
import { mapDetectionResultToDto } from '../../src/shared/mappers'
import { validateDetectedPackageSnapshot } from '../../src/shared/snapshot'
import { stage2bFixtures } from '../fixtures/synthetic/stage2bFixtures'
import { utf8ByteLength } from '../../src/shared/validation'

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

test('UTF-8 response sizing handles ASCII, Japanese, emoji, and lone surrogates', () => {
  assert.equal(utf8ByteLength('PalGuard'), 8)
  assert.equal(utf8ByteLength('日本'), 6)
  assert.equal(utf8ByteLength('😀'), 4)
  assert.equal(utf8ByteLength('\uD83D\uDE00'), 4)
  assert.equal(utf8ByteLength('\uD800'), 3)
  assert.equal(utf8ByteLength('\uDC00'), 3)
})
