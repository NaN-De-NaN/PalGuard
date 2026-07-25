import assert from 'node:assert/strict'
import test from 'node:test'
import {
  infoJsonParseResultToSummary,
  validateInfoJsonProjection,
  validateFieldPresence,
  validateInfoJsonParseResult,
  validateUnknownFieldObservation,
  validateUnknownFieldSummary
} from '../../src/shared/metadata'

test('field presence preserves false, zero, and empty string as present values', () => {
  assert.equal(
    validateFieldPresence(
      { kind: 'present', value: false },
      (value): value is boolean => typeof value === 'boolean'
    ).ok,
    true
  )
  assert.equal(
    validateFieldPresence(
      { kind: 'present', value: 0 },
      (value): value is number => typeof value === 'number'
    ).ok,
    true
  )
  assert.equal(
    validateFieldPresence(
      { kind: 'present', value: '' },
      (value): value is string => typeof value === 'string'
    ).ok,
    true
  )
  assert.equal(
    validateFieldPresence(
      { kind: 'unknown', value: 0 },
      (value): value is number => typeof value === 'number'
    ).ok,
    false
  )
  assert.equal(
    validateFieldPresence(
      { kind: 'present' },
      (value): value is string => typeof value === 'string'
    ).ok,
    false
  )
})

test('synthetic parser results distinguish malformed, duplicate, oversized, and not-observed', () => {
  const projection = {
    packageName: { kind: 'present' as const, value: 'Example' },
    installRule: { kind: 'absent' as const },
    unknownFieldSummary: {
      kind: 'observed' as const,
      fieldNames: ['FutureField'],
      fieldCount: 1,
      preservedValueCount: 1,
      values: [{ name: 'FutureField', value: { nested: ['value', 1, true] } }],
      truncated: false,
      rawDocumentDigest: { kind: 'unknown' as const }
    }
  }
  assert.equal(validateInfoJsonParseResult({ kind: 'parsed', projection }).ok, true)
  assert.equal(
    validateInfoJsonParseResult({ kind: 'malformed', diagnosticIds: ['diag-malformed'] }).ok,
    true
  )
  assert.equal(
    validateInfoJsonParseResult({ kind: 'duplicate-key', diagnosticIds: ['diag-duplicate'] }).ok,
    true
  )
  assert.equal(
    validateInfoJsonParseResult({ kind: 'oversized', diagnosticIds: ['diag-oversized'] }).ok,
    true
  )
  assert.equal(validateInfoJsonParseResult({ kind: 'not-observed' }).ok, true)
  assert.equal(
    validateUnknownFieldSummary({
      kind: 'observed',
      fieldNames: ['FutureField'],
      fieldCount: 2,
      preservedValueCount: 1,
      truncated: false,
      rawDocumentDigest: { kind: 'unknown' }
    }).ok,
    false
  )
  assert.equal(
    validateInfoJsonProjection({
      packageName: { kind: 'present', value: 'Example' },
      installRule: { kind: 'absent' },
      unknownFieldSummary: {
        kind: 'observed',
        fieldNames: ['FutureField', 'FutureField'],
        fieldCount: 2,
        preservedValueCount: 2,
        values: [
          { name: 'FutureField', value: 'one' },
          { name: 'FutureField', value: 'two' }
        ],
        truncated: false,
        rawDocumentDigest: { kind: 'unknown' }
      }
    }).ok,
    false
  )
  const parsed = validateInfoJsonParseResult({
    kind: 'parsed',
    projection
  })
  assert.equal(parsed.ok, true)
  if (parsed.ok) {
    const summary = infoJsonParseResultToSummary(parsed.value)
    assert.equal(summary.kind, 'observed')
    if (summary.kind === 'observed') assert.equal('values' in summary.unknownFields, false)
  }
  assert.equal(
    validateInfoJsonProjection({
      ...projection,
      unknownFieldSummary: {
        ...projection.unknownFieldSummary,
        values: [{ name: 'FutureField', value: 'x'.repeat(513) }]
      }
    }).ok,
    false
  )
  assert.equal(
    validateInfoJsonProjection({
      ...projection,
      unknownFieldSummary: {
        ...projection.unknownFieldSummary,
        values: [{ name: 'FutureField', value: { [`k`.repeat(65)]: true } }]
      }
    }).ok,
    false
  )
  assert.equal(
    validateInfoJsonProjection({
      ...projection,
      unknownFieldSummary: {
        ...projection.unknownFieldSummary,
        values: [
          {
            name: 'FutureField',
            value: Object.fromEntries(
              Array.from({ length: 65 }, (_, index) => [`key-${index}`, index])
            )
          }
        ]
      }
    }).ok,
    false
  )
  assert.equal(
    validateInfoJsonParseResult({
      kind: 'parsed',
      projection: { ...projection, installRule: { kind: 'absent', value: null } }
    }).ok,
    false
  )
})

test('unknown-field observation accounting rejects mismatched preservation and truncation markers', () => {
  const base = {
    kind: 'observed' as const,
    fieldNames: ['FutureField', 'AnotherFutureField'],
    fieldCount: 2,
    preservedValueCount: 2,
    values: [
      { name: 'FutureField', value: 'one' },
      { name: 'AnotherFutureField', value: 'two' }
    ],
    truncated: false,
    rawDocumentDigest: { kind: 'unknown' as const }
  }
  assert.equal(validateUnknownFieldObservation(base).ok, true)
  assert.equal(validateUnknownFieldObservation({ ...base, preservedValueCount: 3 }).ok, false)
  assert.equal(
    validateUnknownFieldObservation({ ...base, preservedValueCount: 1, truncated: true }).ok,
    false
  )
  assert.equal(validateUnknownFieldObservation({ ...base, values: [base.values[0]] }).ok, false)
  assert.equal(
    validateUnknownFieldObservation({
      ...base,
      fieldCount: 3,
      truncated: false
    }).ok,
    false
  )
  assert.equal(
    validateUnknownFieldObservation({
      ...base,
      fieldNames: ['FutureField'],
      truncated: false
    }).ok,
    false
  )
  assert.equal(validateUnknownFieldObservation({ ...base, truncated: true }).ok, false)
})
