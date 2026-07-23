import assert from 'node:assert/strict'
import test from 'node:test'
import { validateDigest } from '../../src/shared/digest'

const rejected = (value: unknown): void => {
  const result = validateDigest(value)
  assert.equal(result.ok, false)
}

test('digest accepts only canonical lowercase SHA-256', () => {
  const result = validateDigest({ kind: 'known', algorithm: 'sha-256', value: 'a'.repeat(64) })
  assert.equal(result.ok, true)
  if (result.ok && result.value.kind === 'known') assert.equal(result.value.value, 'a'.repeat(64))
  rejected({ kind: 'known', algorithm: 'sha-256', value: 'A'.repeat(64) })
  rejected({ kind: 'known', algorithm: 'sha-256', value: 'a'.repeat(63) })
  rejected({ kind: 'known', algorithm: 'sha-256', value: 'g'.repeat(64) })
  rejected({ kind: 'known', algorithm: 'md5', value: 'a'.repeat(64) })
})

test('digest absence variants cannot carry values or null', () => {
  rejected({ kind: 'unknown', value: '' })
  rejected({ kind: 'not-observed', value: null })
  rejected(null)
})
