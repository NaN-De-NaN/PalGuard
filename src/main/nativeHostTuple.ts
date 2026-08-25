const REQUEST_ID_PATTERN = /^[A-Za-z0-9._:-]{1,128}$/
const ERROR_CODES = new Set([
  'INVALID_REQUEST',
  'REQUEST_TOO_LARGE',
  'UNSUPPORTED_PROTOCOL',
  'UNSUPPORTED_OPERATION',
  'NATIVE_OBSERVATION_FAILED',
  'RESPONSE_LIMIT_EXCEEDED',
  'INTERNAL_PROTOCOL_ERROR',
  'NATIVE_VERSION_API_FAILED',
  'NATIVE_ARCHITECTURE_API_FAILED'
])

export const NATIVE_HOST_TUPLE_PROTOCOL_VERSION = 1 as const
export const NATIVE_HOST_TUPLE_OPERATION = 'observe-host-tuple' as const

export type NativeProductType = 'workstation' | 'server' | 'unknown'
export type NativeMachine = 'amd64' | 'arm64' | 'x86' | 'unknown'
export type NativeHostTuple = Readonly<{
  readonly majorVersion: number
  readonly minorVersion: number
  readonly buildNumber: number
  readonly productType: NativeProductType
  readonly nativeMachine: NativeMachine
}>
export type HostTupleSupportClassification =
  | 'WINDOWS_11_FAMILY_WORKSTATION_AMD64_CANDIDATE'
  | 'PRE_WINDOWS_11_WORKSTATION_AMD64'
  | 'UNSUPPORTED_WINDOWS_SERVER'
  | 'UNSUPPORTED_NATIVE_ARCHITECTURE'
  | 'UNKNOWN_HOST_TUPLE'
export type HostTupleFailureCode =
  | 'MALFORMED_RESPONSE'
  | 'RESPONSE_LIMIT_EXCEEDED'
  | 'RESPONSE_CORRELATION_FAILED'
  | 'NATIVE_VERSION_API_FAILED'
  | 'NATIVE_ARCHITECTURE_API_FAILED'
  | 'NATIVE_OBSERVATION_FAILED'
  | 'INVALID_NATIVE_TUPLE'
  | 'INTERNAL_PROTOCOL_ERROR'
export type HostTupleFailure = Readonly<{
  readonly code: HostTupleFailureCode
  readonly detail: string
}>
export type HostTupleResult =
  | {
      readonly ok: true
      readonly tuple: NativeHostTuple
      readonly classification: HostTupleSupportClassification
    }
  | { readonly ok: false; readonly error: HostTupleFailure }

type RecordValue = Record<string, unknown>
const isRecord = (value: unknown): value is RecordValue =>
  typeof value === 'object' && value !== null && !Array.isArray(value)
const hasExactKeys = (value: RecordValue, keys: readonly string[]): boolean => {
  const actual = Object.keys(value).sort()
  return (
    actual.length === keys.length && actual.every((key, index) => key === [...keys].sort()[index])
  )
}
const failure = (code: HostTupleFailureCode, detail: string): HostTupleResult => ({
  ok: false,
  error: Object.freeze({ code, detail })
})
const isBoundedInteger = (value: unknown, maximum: number): value is number =>
  typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 && value <= maximum

const classifyNativeHostTuple = (tuple: NativeHostTuple): HostTupleSupportClassification => {
  if (tuple.productType === 'server') return 'UNSUPPORTED_WINDOWS_SERVER'
  if (tuple.nativeMachine !== 'amd64') {
    return tuple.nativeMachine === 'unknown'
      ? 'UNKNOWN_HOST_TUPLE'
      : 'UNSUPPORTED_NATIVE_ARCHITECTURE'
  }
  if (tuple.productType === 'unknown') return 'UNKNOWN_HOST_TUPLE'
  if (tuple.majorVersion === 10 && tuple.minorVersion === 0) {
    return tuple.buildNumber >= 22000
      ? 'WINDOWS_11_FAMILY_WORKSTATION_AMD64_CANDIDATE'
      : 'PRE_WINDOWS_11_WORKSTATION_AMD64'
  }
  return 'UNKNOWN_HOST_TUPLE'
}

export const normalizeNativeHostTuple = (value: unknown): HostTupleResult => {
  if (
    !isRecord(value) ||
    !hasExactKeys(value, [
      'majorVersion',
      'minorVersion',
      'buildNumber',
      'productType',
      'nativeMachine'
    ])
  ) {
    return failure('INVALID_NATIVE_TUPLE', 'host tuple fields')
  }
  if (
    !isBoundedInteger(value.majorVersion, 65535) ||
    !isBoundedInteger(value.minorVersion, 65535) ||
    !isBoundedInteger(value.buildNumber, 0xffffffff)
  ) {
    return failure('INVALID_NATIVE_TUPLE', 'version range')
  }
  if (
    value.productType !== 'workstation' &&
    value.productType !== 'server' &&
    value.productType !== 'unknown'
  ) {
    return failure('INVALID_NATIVE_TUPLE', 'product type')
  }
  if (
    value.nativeMachine !== 'amd64' &&
    value.nativeMachine !== 'arm64' &&
    value.nativeMachine !== 'x86' &&
    value.nativeMachine !== 'unknown'
  ) {
    return failure('INVALID_NATIVE_TUPLE', 'native machine')
  }
  const tuple: NativeHostTuple = Object.freeze({
    majorVersion: value.majorVersion,
    minorVersion: value.minorVersion,
    buildNumber: value.buildNumber,
    productType: value.productType,
    nativeMachine: value.nativeMachine
  })
  return { ok: true, tuple, classification: classifyNativeHostTuple(tuple) }
}

const isValidErrorResponse = (value: RecordValue, expectedRequestId: string): boolean => {
  if (
    !hasExactKeys(value, [
      'protocolVersion',
      'requestId',
      'operation',
      'status',
      'complete',
      'error'
    ])
  )
    return false
  if (
    value.protocolVersion !== NATIVE_HOST_TUPLE_PROTOCOL_VERSION ||
    value.operation !== NATIVE_HOST_TUPLE_OPERATION ||
    value.status !== 'error' ||
    value.complete !== false ||
    value.requestId !== expectedRequestId
  )
    return false
  if (
    typeof value.requestId !== 'string' ||
    value.requestId.length > 128 ||
    (value.requestId.length > 0 && !REQUEST_ID_PATTERN.test(value.requestId)) ||
    !isRecord(value.error) ||
    !hasExactKeys(value.error, ['code']) ||
    typeof value.error.code !== 'string' ||
    !ERROR_CODES.has(value.error.code)
  )
    return false
  return true
}

export const validateNativeHostTupleResponse = (
  value: unknown,
  expectedRequestId: string
): HostTupleResult => {
  if (
    !isRecord(value) ||
    typeof expectedRequestId !== 'string' ||
    !REQUEST_ID_PATTERN.test(expectedRequestId)
  ) {
    return failure('MALFORMED_RESPONSE', 'response/request id')
  }
  if (isValidErrorResponse(value, expectedRequestId)) {
    const code = value.error as RecordValue
    const nativeCode = code.code
    if (
      nativeCode === 'NATIVE_VERSION_API_FAILED' ||
      nativeCode === 'NATIVE_ARCHITECTURE_API_FAILED' ||
      nativeCode === 'NATIVE_OBSERVATION_FAILED' ||
      nativeCode === 'INTERNAL_PROTOCOL_ERROR'
    ) {
      return failure(nativeCode, 'native helper error')
    }
    if (nativeCode === 'RESPONSE_LIMIT_EXCEEDED') return failure(nativeCode, 'response byte limit')
    return failure('MALFORMED_RESPONSE', `unexpected helper error: ${nativeCode}`)
  }
  if (
    !hasExactKeys(value, [
      'protocolVersion',
      'requestId',
      'operation',
      'status',
      'complete',
      'host'
    ]) ||
    value.protocolVersion !== NATIVE_HOST_TUPLE_PROTOCOL_VERSION ||
    value.requestId !== expectedRequestId ||
    value.operation !== NATIVE_HOST_TUPLE_OPERATION ||
    value.status !== 'ok' ||
    value.complete !== true
  ) {
    return failure('RESPONSE_CORRELATION_FAILED', 'protocol/version/operation/status')
  }
  if (!isRecord(value.host)) return failure('MALFORMED_RESPONSE', 'missing host tuple')
  const normalized = normalizeNativeHostTuple(value.host)
  return normalized.ok ? normalized : failure(normalized.error.code, normalized.error.detail)
}

export const parseNativeHostTupleResponse = (
  input: string | Uint8Array,
  expectedRequestId: string
): HostTupleResult => {
  try {
    const text =
      typeof input === 'string' ? input : new TextDecoder('utf-8', { fatal: true }).decode(input)
    const byteLength = new TextEncoder().encode(text).byteLength
    if (byteLength > 1024 * 1024) return failure('RESPONSE_LIMIT_EXCEEDED', 'response byte limit')
    if (text.trim() !== text) return failure('MALFORMED_RESPONSE', 'response framing')
    const value: unknown = JSON.parse(text)
    if (JSON.stringify(value) !== text)
      return failure('MALFORMED_RESPONSE', 'non-canonical or duplicate JSON')
    return validateNativeHostTupleResponse(value, expectedRequestId)
  } catch {
    return failure('MALFORMED_RESPONSE', 'invalid UTF-8 or JSON')
  }
}
