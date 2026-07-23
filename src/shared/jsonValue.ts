import { MAX_ARRAY_ITEMS, MAX_JSON_DEPTH } from './contractConstants'
import { ContractValidationResult, invalid, isPlainRecord, valid } from './validation'

export type JsonPrimitive = string | number | boolean | null
export type JsonValue = JsonPrimitive | readonly JsonValue[] | { readonly [key: string]: JsonValue }

export const isJsonValue = (value: unknown, depth = 0): value is JsonValue => {
  if (depth > MAX_JSON_DEPTH) {
    return false
  }
  if (value === null || typeof value === 'string' || typeof value === 'boolean') {
    return true
  }
  if (typeof value === 'number') {
    return Number.isFinite(value)
  }
  if (Array.isArray(value)) {
    return value.length <= MAX_ARRAY_ITEMS && value.every((item) => isJsonValue(item, depth + 1))
  }
  return isPlainRecord(value) && Object.values(value).every((item) => isJsonValue(item, depth + 1))
}

export const validateJsonValue = (value: unknown): ContractValidationResult<JsonValue> =>
  isJsonValue(value)
    ? valid(value)
    : invalid('JSON_VALUE_INVALID', [], 'Value is not a bounded JSON value')
