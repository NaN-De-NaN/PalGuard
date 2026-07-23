import {
  MAX_ARRAY_ITEMS,
  MAX_DETAIL_KEY_LENGTH,
  MAX_ID_LENGTH,
  MAX_SOURCE_REF_LENGTH,
  MAX_TECHNICAL_DETAIL_LENGTH
} from './contractConstants'

export interface ContractValidationIssue {
  readonly code: string
  readonly path: readonly (string | number)[]
  readonly detail: string
}

export type ContractValidationResult<T> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly issues: readonly ContractValidationIssue[] }

export const valid = <T>(value: T): ContractValidationResult<T> => ({ ok: true, value })

export const invalid = (
  code: string,
  path: readonly (string | number)[],
  detail: string
): ContractValidationResult<never> => ({
  ok: false,
  issues: [{ code, path, detail }]
})

export const withPath = (
  result: ContractValidationResult<unknown>,
  path: readonly (string | number)[]
): ContractValidationResult<never> => {
  if (result.ok) {
    return invalid('INTERNAL_VALIDATION_RESULT', path, 'Unexpected successful result')
  }
  return {
    ok: false,
    issues: result.issues.map((issue) => ({
      ...issue,
      path: [...path, ...issue.path]
    }))
  }
}

export const isPlainRecord = (value: unknown): value is Record<string, unknown> => {
  if (typeof value !== 'object' || value === null) {
    return false
  }
  const prototype = Object.getPrototypeOf(value)
  return prototype === Object.prototype || prototype === null
}

export const hasExactKeys = (value: Record<string, unknown>, keys: readonly string[]): boolean => {
  const expected = new Set(keys)
  const actual = Object.keys(value)
  return actual.length === keys.length && actual.every((key) => expected.has(key))
}

export const hasKeysAtMost = (value: Record<string, unknown>, keys: readonly string[]): boolean => {
  const allowed = new Set(keys)
  return Object.keys(value).every((key) => allowed.has(key))
}

export const isBoundedString = (value: unknown, maxLength: number): value is string =>
  typeof value === 'string' && value.length > 0 && value.length <= maxLength

export const isBoundedIdentifier = (value: unknown): value is string =>
  isBoundedString(value, MAX_ID_LENGTH)

export const isBoundedSourceRef = (value: unknown): value is string =>
  isBoundedString(value, MAX_SOURCE_REF_LENGTH) && !/^(?:[A-Za-z]:[\\/]|[\\/]{1,2})/.test(value)

export const isBoundedDetailKey = (value: unknown): value is string =>
  isBoundedString(value, MAX_DETAIL_KEY_LENGTH)

export const isBoundedTechnicalDetail = (value: unknown): value is string =>
  typeof value === 'string' && value.length <= MAX_TECHNICAL_DETAIL_LENGTH

export const isSafeInteger = (value: unknown): value is number =>
  typeof value === 'number' && Number.isSafeInteger(value)

export const isNonNegativeSafeInteger = (value: unknown): value is number =>
  isSafeInteger(value) && value >= 0

export const isPositiveSafeInteger = (value: unknown): value is number =>
  isSafeInteger(value) && value > 0

export const isUtcTimestamp = (value: unknown): value is string =>
  typeof value === 'string' &&
  value.length <= 64 &&
  /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{3})?Z$/.test(value) &&
  (() => {
    const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.(\d{3}))?Z$/.exec(value)
    if (match === null) return false
    const year = Number(match[1])
    const month = Number(match[2])
    const day = Number(match[3])
    const hour = Number(match[4])
    const minute = Number(match[5])
    const second = Number(match[6])
    const millisecond = Number(match[7] ?? '0')
    const parsed = new Date(Date.UTC(year, month - 1, day, hour, minute, second, millisecond))
    return (
      parsed.getUTCFullYear() === year &&
      parsed.getUTCMonth() === month - 1 &&
      parsed.getUTCDate() === day &&
      parsed.getUTCHours() === hour &&
      parsed.getUTCMinutes() === minute &&
      parsed.getUTCSeconds() === second &&
      parsed.getUTCMilliseconds() === millisecond
    )
  })()

export const isArrayWithin = (
  value: unknown,
  maxItems = MAX_ARRAY_ITEMS
): value is readonly unknown[] => Array.isArray(value) && value.length <= maxItems

export const utf8ByteLength = (value: string): number => {
  let bytes = 0
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index)
    if (code >= 0xd800 && code <= 0xdbff) {
      const next = value.charCodeAt(index + 1)
      if (next >= 0xdc00 && next <= 0xdfff) {
        bytes += 4
        index += 1
      } else {
        bytes += 3
      }
    } else if (code >= 0xdc00 && code <= 0xdfff) {
      bytes += 3
    } else if (code <= 0x7f) {
      bytes += 1
    } else if (code <= 0x7ff) {
      bytes += 2
    } else {
      bytes += 3
    }
  }
  return bytes
}

export const pathFor = (
  path: readonly (string | number)[],
  key: string | number
): readonly (string | number)[] => [...path, key]
