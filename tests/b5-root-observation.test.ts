import assert from 'node:assert/strict'
import test from 'node:test'
import {
  issueValidatedObservationRoot,
  type RootIdentity,
  type SyntheticObjectEvidence,
  type SyntheticSnapshot
} from '../src/main/rootAuthorityIssuer.ts'
import { parseNativeRootObservationResponse } from '../src/main/nativeRootObservation.ts'

const candidate = {
  displayValue: 'C:\\PalGuard\\approved-root',
  source: 'user-approved-root' as const
}
const id = (hex: string): RootIdentity => ({
  volumeSerialNumber: '0123456789abcdef',
  fileId128: hex.padStart(32, '0')
})
const object = (
  name: string,
  identity: RootIdentity,
  epoch = 'b5-pass-epoch-1'
): SyntheticObjectEvidence & { readonly fileAttributes: number; readonly reparseTag: number } => ({
  locator: name,
  objectKind: 'directory',
  reparse: 'absent',
  fileAttributes: 16,
  reparseTag: 0,
  identity,
  volumeSerialNumber: identity.volumeSerialNumber,
  epoch
})
const snapshot = (
  root: RootIdentity,
  markers: Record<string, RootIdentity>
): SyntheticSnapshot => ({
  epoch: 'b5-pass-epoch-1',
  root,
  markers
})

const nativeResponse = (): string => {
  const root = id('1')
  const markers = {
    Pal: id('5'),
    'Pal\\Content': id('6'),
    'Pal\\Content\\Paks': id('2'),
    'Pal\\Binaries': id('8'),
    'Pal\\Binaries\\Win64': id('3')
  }
  const pal = [
    object('Pal', markers.Pal),
    object('Pal\\Content', markers['Pal\\Content']),
    object('Pal\\Content\\Paks', markers['Pal\\Content\\Paks'])
  ]
  const win = [
    object('Pal', markers.Pal),
    object('Pal\\Binaries', markers['Pal\\Binaries']),
    object('Pal\\Binaries\\Win64', markers['Pal\\Binaries\\Win64'])
  ]
  const probes = [
    'PalServer.exe',
    'Mods\\Workshop',
    'Mods\\ManagedMods',
    'Content\\Pal\\Binaries\\WinGDK'
  ].map((relativePath) => ({
    relativePath,
    state: 'absent',
    objectKind: 'none',
    reparse: 'absent',
    epoch: 'b5-pass-epoch-1'
  }))
  const body = {
    protocolVersion: 1,
    requestId: 'b5-test-001',
    operation: 'observe-windows-root',
    status: 'ok',
    complete: true,
    host: {
      majorVersion: 10,
      minorVersion: 0,
      buildNumber: 26300,
      productType: 'workstation',
      nativeMachine: 'amd64'
    },
    rootLocator: candidate.displayValue,
    environment: {
      windowsVersion: 'Windows 11',
      architecture: 'x64',
      driveType: 'local-fixed',
      filesystem: 'NTFS',
      namespace: 'DOS',
      network: false,
      caseSensitive: false
    },
    pathEvidence: {
      namespace: 'DOS',
      drive: 'C:',
      components: ['PalGuard', 'approved-root'],
      finalNameComponents: ['PalGuard', 'approved-root'],
      finalNameAvailable: true,
      finalNameMatches: true,
      aliasSubstitution: false,
      unicodeAmbiguity: false
    },
    root: object(candidate.displayValue, root),
    ancestors: [object('C:', id('4')), object('PalGuard', id('4'))],
    requiredChains: {
      palContentPaks: {
        relativePath: 'Pal\\Content\\Paks',
        rootIdentity: root,
        sameRoot: true,
        components: pal
      },
      palBinariesWin64: {
        relativePath: 'Pal\\Binaries\\Win64',
        rootIdentity: root,
        sameRoot: true,
        components: win
      }
    },
    contradictionProbes: probes,
    initialSnapshot: snapshot(root, markers),
    confirmationSnapshot: snapshot(root, markers),
    evidenceLevel: 'E1'
  }
  return JSON.stringify(body)
}

test('B5 adapter validates B5A tuple, creates Main-owned context, and remains B4-compatible', () => {
  const result = parseNativeRootObservationResponse(nativeResponse(), 'b5-test-001', candidate)
  assert.equal(result.ok, true)
  if (!result.ok) return
  const issued = issueValidatedObservationRoot(result.observation, result.context)
  assert.equal(issued.ok, true)
  if (issued.ok) {
    assert.equal(issued.authority.evidenceCeiling, 'E1')
    assert.equal(issued.authority.steamProvenance, 'UNKNOWN')
    assert.equal(issued.authority.ownership, 'UNKNOWN')
  }
})

test('B5 adapter rejects malformed response, unsupported tuple, and helper-supplied locator drift', () => {
  const valid = nativeResponse()
  assert.equal(parseNativeRootObservationResponse(`${valid}\n`, 'b5-test-001', candidate).ok, false)
  const unsupported = valid.replace('26300', '26200')
  assert.equal(parseNativeRootObservationResponse(unsupported, 'b5-test-001', candidate).ok, false)
  const drifted = valid.replace('C:\\\\PalGuard', 'D:\\\\PalGuard')
  assert.equal(parseNativeRootObservationResponse(drifted, 'b5-test-001', candidate).ok, false)
})

test('B5 adapter rejects identity, object-kind, reparse, final-name, and snapshot drift', () => {
  const mutate = (change: (value: Record<string, unknown>) => void): boolean => {
    const value = JSON.parse(nativeResponse()) as Record<string, unknown>
    change(value)
    return parseNativeRootObservationResponse(JSON.stringify(value), 'b5-test-001', candidate).ok
  }
  assert.equal(
    mutate((value) => ((value.root as Record<string, unknown>).objectKind = 'file')),
    false
  )
  assert.equal(
    mutate((value) => ((value.root as Record<string, unknown>).reparse = 'known')),
    false
  )
  assert.equal(
    mutate((value) => ((value.pathEvidence as Record<string, unknown>).finalNameMatches = false)),
    false
  )
  assert.equal(
    mutate(
      (value) =>
        (((value.root as Record<string, unknown>).identity as Record<string, unknown>).fileId128 =
          '2'.padStart(32, '0'))
    ),
    false
  )
  const drifted = JSON.parse(nativeResponse()) as Record<string, unknown>
  ;(
    (drifted.confirmationSnapshot as Record<string, unknown>).root as Record<string, unknown>
  ).fileId128 = '2'.padStart(32, '0')
  const parsed = parseNativeRootObservationResponse(
    JSON.stringify(drifted),
    'b5-test-001',
    candidate
  )
  assert.equal(parsed.ok, false)
})

test('B5 adapter rejects strict framing, extra fields, partial errors, and oversize responses', () => {
  const valid = nativeResponse()
  const response = JSON.parse(valid) as Record<string, unknown>
  assert.equal(
    parseNativeRootObservationResponse(
      valid.replace(
        '"requestId":"b5-test-001"',
        '"requestId":"b5-test-001","requestId":"duplicate"'
      ),
      'b5-test-001',
      candidate
    ).ok,
    false
  )
  assert.equal(
    parseNativeRootObservationResponse(
      JSON.stringify({ ...response, extra: true }),
      'b5-test-001',
      candidate
    ).ok,
    false
  )
  assert.equal(
    parseNativeRootObservationResponse(
      JSON.stringify({
        ...response,
        status: 'error',
        complete: false,
        error: { code: 'NATIVE_API_FAILURE' }
      }),
      'b5-test-001',
      candidate
    ).ok,
    false
  )
  assert.equal(parseNativeRootObservationResponse(`${valid}\n`, 'b5-test-001', candidate).ok, false)
  assert.equal(
    parseNativeRootObservationResponse(
      `${valid}${' '.repeat(1024 * 1024)}`,
      'b5-test-001',
      candidate
    ).ok,
    false
  )
  assert.equal(
    parseNativeRootObservationResponse(
      JSON.stringify({ ...response, operation: 'observe-host-tuple' }),
      'b5-test-001',
      candidate
    ).ok,
    false
  )
})

test('B5 adapter preserves every allowed native error code without issuing evidence', () => {
  const allowedCodes = [
    'INVALID_REQUEST',
    'REQUEST_TOO_LARGE',
    'UNSUPPORTED_PROTOCOL',
    'UNSUPPORTED_OPERATION',
    'NATIVE_OBSERVATION_FAILED',
    'RESPONSE_LIMIT_EXCEEDED',
    'INTERNAL_PROTOCOL_ERROR',
    'HOST_TUPLE_UNSUPPORTED',
    'REQUIRED_OBJECT_MISSING',
    'WRONG_OBJECT_KIND',
    'REPARSE_REJECTED',
    'UNSUPPORTED_FILESYSTEM',
    'UNSUPPORTED_VOLUME_TYPE',
    'CASE_SENSITIVE_STATE_REJECTED',
    'CASE_SENSITIVE_STATE_UNKNOWN',
    'IDENTITY_MISMATCH',
    'VOLUME_MISMATCH',
    'FINAL_NAME_CORRELATION_FAILED',
    'CONTRADICTION_PRESENT',
    'CONTRADICTION_QUERY_FAILED',
    'INITIAL_CONFIRMATION_DRIFT',
    'FIXTURE_CONTEXT_INVALID',
    'NATIVE_API_FAILURE',
    'NATIVE_VERSION_API_FAILED',
    'NATIVE_ARCHITECTURE_API_FAILED'
  ] as const
  const errorResponse = (code: unknown): string =>
    JSON.stringify({
      protocolVersion: 1,
      requestId: 'fix1-repro',
      operation: 'observe-windows-root',
      status: 'error',
      complete: false,
      error: { code }
    })
  for (const code of allowedCodes) {
    const result = parseNativeRootObservationResponse(errorResponse(code), 'fix1-repro', candidate)
    assert.equal(result.ok, false)
    if (!result.ok) assert.equal(result.error.code, code)
  }
  const malformed = [
    errorResponse('UNKNOWN_CODE'),
    errorResponse(undefined),
    errorResponse(42),
    errorResponse('REQUIRED_OBJECT_MISSING').replace(
      '"error":{"code":"REQUIRED_OBJECT_MISSING"}',
      '"error":{}'
    ),
    errorResponse('REQUIRED_OBJECT_MISSING').replace(
      '"error":{"code":"REQUIRED_OBJECT_MISSING"}',
      '"error":{"code":"REQUIRED_OBJECT_MISSING","extra":true}'
    ),
    errorResponse('REQUIRED_OBJECT_MISSING').replace('"complete":false', '"complete":true'),
    errorResponse('REQUIRED_OBJECT_MISSING').replace('"status":"error"', '"status":"ok"'),
    errorResponse('REQUIRED_OBJECT_MISSING').replace(
      '"operation":"observe-windows-root"',
      '"operation":"observe-host-tuple"'
    ),
    errorResponse('REQUIRED_OBJECT_MISSING').replace(
      '"requestId":"fix1-repro"',
      '"requestId":"other"'
    ),
    errorResponse('REQUIRED_OBJECT_MISSING').replace(
      '"requestId":"fix1-repro"',
      '"requestId":"fix1-repro","requestId":"duplicate"'
    ),
    errorResponse('REQUIRED_OBJECT_MISSING').replace(
      '"code":"REQUIRED_OBJECT_MISSING"',
      '"code":"REQUIRED_OBJECT_MISSING","code":"duplicate"'
    ),
    errorResponse('REQUIRED_OBJECT_MISSING').replace(
      '"complete":false',
      '"complete":false,"extra":true'
    ),
    `${errorResponse('REQUIRED_OBJECT_MISSING')} `,
    `${errorResponse('REQUIRED_OBJECT_MISSING')}${'x'.repeat(1024 * 1024)}`,
    new Uint8Array([0x7b, 0x22, 0xff, 0x7d])
  ]
  for (const value of malformed) {
    const result = parseNativeRootObservationResponse(value, 'fix1-repro', candidate)
    assert.equal(result.ok, false)
    if (!result.ok) assert.notEqual(result.error.code, 'REQUIRED_OBJECT_MISSING')
  }
  const mixed = JSON.parse(nativeResponse()) as Record<string, unknown>
  mixed.status = 'error'
  mixed.complete = false
  mixed.error = { code: 'REQUIRED_OBJECT_MISSING' }
  const mixedResult = parseNativeRootObservationResponse(
    JSON.stringify(mixed),
    'b5-test-001',
    candidate
  )
  assert.equal(mixedResult.ok, false)
  if (!mixedResult.ok) assert.equal(mixedResult.error.code, 'RESPONSE_CORRELATION_FAILED')
})
