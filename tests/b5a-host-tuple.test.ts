import assert from 'node:assert/strict'
import test from 'node:test'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import {
  NATIVE_HOST_TUPLE_OPERATION,
  normalizeNativeHostTuple,
  parseNativeHostTupleResponse,
  validateNativeHostTupleResponse
} from '../src/main/nativeHostTuple.ts'

const tuple = {
  majorVersion: 10,
  minorVersion: 0,
  buildNumber: 22631,
  productType: 'workstation' as const,
  nativeMachine: 'amd64' as const
}
const success = (host: unknown = tuple): string =>
  JSON.stringify({
    protocolVersion: 1,
    requestId: 'host-test-001',
    operation: NATIVE_HOST_TUPLE_OPERATION,
    status: 'ok',
    complete: true,
    host
  })
const error = (code: string): string =>
  JSON.stringify({
    protocolVersion: 1,
    requestId: 'host-test-001',
    operation: NATIVE_HOST_TUPLE_OPERATION,
    status: 'error',
    complete: false,
    error: { code }
  })

test('B5A helper schemas add one bounded host tuple operation with strict fields', () => {
  const request = JSON.parse(
    readFileSync(
      join('prototype', 'windows-primitive-p0', 'schemas', 'b1-helper-request.schema.json'),
      'utf8'
    )
  )
  const response = JSON.parse(
    readFileSync(
      join('prototype', 'windows-primitive-p0', 'schemas', 'b1-helper-response.schema.json'),
      'utf8'
    )
  )
  assert.deepEqual(request.properties.operation.enum, ['observe-directory', 'observe-host-tuple', 'observe-windows-root', 'observe-palworld-root', 'observe-palworld-workshop', 'observe-palworld-ue4ss-runtime'])
  assert.equal(response.oneOf.length, 11)
  const host = response.oneOf.find(
    (variant: { properties?: { operation?: { const?: string } } }) =>
      variant.properties?.operation?.const === NATIVE_HOST_TUPLE_OPERATION
  )
  assert.ok(host)
  assert.equal(host.additionalProperties, false)
})

test('B5A normalization separates raw observation from support classification', () => {
  const supportedShape = normalizeNativeHostTuple(tuple)
  assert.equal(supportedShape.ok, true)
  if (supportedShape.ok)
    assert.equal(supportedShape.classification, 'WINDOWS_11_FAMILY_WORKSTATION_AMD64_CANDIDATE')
  const preWindows11 = normalizeNativeHostTuple({ ...tuple, buildNumber: 19045 })
  assert.equal(preWindows11.ok, true)
  if (preWindows11.ok) assert.equal(preWindows11.classification, 'PRE_WINDOWS_11_WORKSTATION_AMD64')
  const server = normalizeNativeHostTuple({ ...tuple, productType: 'server' })
  assert.equal(server.ok, true)
  if (server.ok) assert.equal(server.classification, 'UNSUPPORTED_WINDOWS_SERVER')
  const arm64 = normalizeNativeHostTuple({ ...tuple, nativeMachine: 'arm64' })
  assert.equal(arm64.ok, true)
  if (arm64.ok) assert.equal(arm64.classification, 'UNSUPPORTED_NATIVE_ARCHITECTURE')
  const x86 = normalizeNativeHostTuple({ ...tuple, nativeMachine: 'x86' })
  assert.equal(x86.ok, true)
  if (x86.ok) assert.equal(x86.classification, 'UNSUPPORTED_NATIVE_ARCHITECTURE')
  for (const unknownTuple of [
    { ...tuple, productType: 'unknown' },
    { ...tuple, nativeMachine: 'unknown' },
    { ...tuple, majorVersion: 11 }
  ]) {
    const unknown = normalizeNativeHostTuple(unknownTuple)
    assert.equal(unknown.ok, true)
    if (unknown.ok) assert.equal(unknown.classification, 'UNKNOWN_HOST_TUPLE')
  }
})

test('B5A Main validator rejects spoofed, partial, invalid, and correlated responses', () => {
  const valid = parseNativeHostTupleResponse(success(), 'host-test-001')
  assert.equal(valid.ok, true)
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"majorVersion":10', '"majorVersion":-1'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"minorVersion":0', '"minorVersion":"0"'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"buildNumber":22631', '"buildNumber":4294967296'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"nativeMachine":"amd64"', '"nativeMachine":"x64"'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"productType":"workstation"', '"productType":"Windows 11"'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"complete":true', '"complete":false'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"protocolVersion":1', '"protocolVersion":2'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"requestId":"host-test-001"', '"requestId":"spoofed"'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(success().replace(',"host":{', ''), 'host-test-001').ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(success().replace('"minorVersion":0,', ''), 'host-test-001').ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"complete":true', '"complete":true,"extra":1'),
      'host-test-001'
    ).ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(
      success().replace('"host":{', '"host":{"extra":1,'),
      'host-test-001'
    ).ok,
    false
  )
  const duplicate = success().replace('"host":{', '"host":{"majorVersion":10,')
  assert.equal(parseNativeHostTupleResponse(duplicate, 'host-test-001').ok, false)
  assert.equal(parseNativeHostTupleResponse(success().slice(0, -1), 'host-test-001').ok, false)
  assert.equal(parseNativeHostTupleResponse(`${success()}\n`, 'host-test-001').ok, false)
  assert.equal(
    parseNativeHostTupleResponse(new Uint8Array([0xc3, 0x28]), 'host-test-001').ok,
    false
  )
  assert.equal(
    parseNativeHostTupleResponse(new Uint8Array(1024 * 1024 + 1), 'host-test-001').ok,
    false
  )
  assert.equal(
    validateNativeHostTupleResponse(JSON.parse(error('NATIVE_VERSION_API_FAILED')), 'host-test-001')
      .ok,
    false
  )
  assert.equal(
    validateNativeHostTupleResponse(
      JSON.parse(error('NATIVE_ARCHITECTURE_API_FAILED')),
      'host-test-001'
    ).ok,
    false
  )
})

test('B5A helper source uses the required native APIs and current process only', () => {
  const source = readFileSync(
    join('prototype', 'windows-primitive-p0', 'src', 'b1_main.cpp'),
    'utf8'
  )
  assert.match(source, /RtlGetVersion/)
  assert.match(source, /RTL_OSVERSIONINFOEXW/)
  assert.match(source, /IsWow64Process2/)
  assert.match(source, /GetCurrentProcess\(\)/)
  assert.match(source, /ErrorCode::NativeVersionApiFailed/)
  assert.match(source, /ErrorCode::NativeArchitectureApiFailed/)
  assert.doesNotMatch(source, /GetVersionEx\s*\(/)
  assert.doesNotMatch(source, /os\.release|PowerShell|ProductName/)
})
