import { ContractValidationResult, hasExactKeys, invalid, isPlainRecord, valid } from './validation'

export type FieldPresence<T> =
  | { readonly kind: 'present'; readonly value: T }
  | { readonly kind: 'absent' }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

export const present = <T>(value: T): FieldPresence<T> => ({ kind: 'present', value })
export const absent = <T = never>(): FieldPresence<T> => ({ kind: 'absent' })
export const unknownPresence = <T = never>(): FieldPresence<T> => ({ kind: 'unknown' })
export const notObserved = <T = never>(): FieldPresence<T> => ({ kind: 'not-observed' })

export const validateFieldPresence = <T>(
  value: unknown,
  validatePresent: (value: unknown) => value is T
): ContractValidationResult<FieldPresence<T>> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string') {
    return invalid('FIELD_PRESENCE_INVALID', [], 'Field presence must be a discriminated record')
  }
  if (value.kind === 'present') {
    if (!hasExactKeys(value, ['kind', 'value']) || !validatePresent(value.value)) {
      return invalid('FIELD_PRESENCE_INVALID', [], 'Present field must contain a valid value')
    }
    return valid({ kind: 'present', value: value.value })
  }
  if (value.kind === 'absent' || value.kind === 'unknown' || value.kind === 'not-observed') {
    return hasExactKeys(value, ['kind'])
      ? valid({ kind: value.kind })
      : invalid('FIELD_PRESENCE_SHAPE_INVALID', [], 'Absent field variants cannot contain a value')
  }
  return invalid('FIELD_PRESENCE_KIND_UNKNOWN', ['kind'], 'Unknown field presence variant')
}

export const validateStringPresence = (
  value: unknown
): ContractValidationResult<FieldPresence<string>> =>
  validateFieldPresence(
    value,
    (candidate): candidate is string => typeof candidate === 'string' && candidate.length > 0
  )

export const validateNumberPresence = (
  value: unknown
): ContractValidationResult<FieldPresence<number>> =>
  validateFieldPresence(
    value,
    (candidate): candidate is number =>
      typeof candidate === 'number' && Number.isSafeInteger(candidate) && candidate >= 0
  )
