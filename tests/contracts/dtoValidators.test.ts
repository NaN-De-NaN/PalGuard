import assert from 'node:assert/strict'
import test from 'node:test'
import { validateDetectionResponseDto } from '../../src/shared/dtoValidators'
import { mapDetectionResultToDto } from '../../src/shared/mappers'
import { syntheticEvidenceRegistry, stage2bFixtures } from '../fixtures/synthetic/stage2bFixtures'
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

test('all fixture responses map to bounded DTOs with explicit outcome', () => {
  for (const fixture of stage2bFixtures) {
    const mapped = mapDetectionResultToDto(
      {
        kind: fixture.expectedDtoOutcome,
        packages: fixture.input.packages,
        diagnostics: fixture.diagnostics
      },
      syntheticEvidenceRegistry,
      '2026-07-23T00:00:00.000Z'
    )
    assert.equal(mapped.ok, true, fixture.fixtureId)
    if (mapped.ok) {
      assert.equal(mapped.value.outcome, fixture.expectedDtoOutcome)
      assert.equal(mapped.value.result.kind, fixture.expectedDtoOutcome)
      assert.equal(validateDetectionResponseDto(mapped.value).ok, true, fixture.fixtureId)
    }
  }
})

test('UTF-8 response sizing handles ASCII, Japanese, emoji, and lone surrogates', () => {
  assert.equal(utf8ByteLength('PalGuard'), 8)
  assert.equal(utf8ByteLength('日本'), 6)
  assert.equal(utf8ByteLength('😀'), 4)
  assert.equal(utf8ByteLength('\uD83D\uDE00'), 4)
  assert.equal(utf8ByteLength('\uD800'), 3)
  assert.equal(utf8ByteLength('\uDC00'), 3)
})
