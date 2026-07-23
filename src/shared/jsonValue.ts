import {
  MAX_ARRAY_ITEMS,
  MAX_UNKNOWN_FIELD_OBJECT_KEY_LENGTH,
  MAX_UNKNOWN_FIELD_OBJECT_PROPERTY_COUNT,
  MAX_UNKNOWN_FIELD_VALUE_DEPTH,
  MAX_UNKNOWN_FIELD_VALUE_NODES,
  MAX_UNKNOWN_FIELD_VALUE_STRING_LENGTH
} from './contractConstants'
import { ContractValidationResult, invalid, isPlainRecord, valid } from './validation'

export type JsonPrimitive = string | number | boolean | null
export type JsonValue = JsonPrimitive | readonly JsonValue[] | { readonly [key: string]: JsonValue }

const inspectJsonValue = (
  value: unknown,
  depth: number,
  state: { nodes: number }
): value is JsonValue => {
  state.nodes += 1
  if (state.nodes > MAX_UNKNOWN_FIELD_VALUE_NODES || depth > MAX_UNKNOWN_FIELD_VALUE_DEPTH)
    return false
  if (value === null || typeof value === 'boolean') return true
  if (typeof value === 'string') return value.length <= MAX_UNKNOWN_FIELD_VALUE_STRING_LENGTH
  if (typeof value === 'number') return Number.isFinite(value)
  if (Array.isArray(value)) {
    return (
      value.length <= MAX_ARRAY_ITEMS &&
      value.every((item) => inspectJsonValue(item, depth + 1, state))
    )
  }
  if (!isPlainRecord(value) || Object.keys(value).length > MAX_UNKNOWN_FIELD_OBJECT_PROPERTY_COUNT)
    return false
  return Object.keys(value).every(
    (key) =>
      key.length <= MAX_UNKNOWN_FIELD_OBJECT_KEY_LENGTH &&
      inspectJsonValue(value[key], depth + 1, state)
  )
}

export const isJsonValue = (value: unknown): value is JsonValue =>
  inspectJsonValue(value, 0, { nodes: 0 })

export const validateJsonValue = (value: unknown): ContractValidationResult<JsonValue> =>
  isJsonValue(value)
    ? valid(value)
    : invalid('JSON_VALUE_INVALID', [], 'Value is not a bounded JSON value')
