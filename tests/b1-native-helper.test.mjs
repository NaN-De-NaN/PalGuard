/* eslint-disable @typescript-eslint/explicit-function-return-type */
import assert from 'node:assert/strict'
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { spawnSync } from 'node:child_process'
import { TextDecoder } from 'node:util'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('..', import.meta.url)))
const helperPath = join(repositoryRoot, 'tmp', 'windows-primitive-p0-build', 'b1', 'Release', 'b1_helper.exe')
const fixtureParent = join(repositoryRoot, 'tmp', 'b1-native-helper-fixture')
const requestSchemaPath = join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'schemas', 'b1-helper-request.schema.json')
const responseSchemaPath = join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'schemas', 'b1-helper-response.schema.json')
const errorCodes = new Set([
  'INVALID_REQUEST',
  'REQUEST_TOO_LARGE',
  'UNSUPPORTED_PROTOCOL',
  'UNSUPPORTED_OPERATION',
  'INVALID_ROOT_CONTEXT',
  'ROOT_OBSERVATION_FAILED',
  'ENUMERATION_FAILED',
  'ENUMERATION_LIMIT_EXCEEDED',
  'NATIVE_API_FAILURE',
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
  'FIXTURE_CONTEXT_INVALID',
  'NATIVE_OBSERVATION_FAILED',
  'RESPONSE_LIMIT_EXCEEDED',
  'INTERNAL_PROTOCOL_ERROR',
  'NATIVE_VERSION_API_FAILED',
  'NATIVE_ARCHITECTURE_API_FAILED'
])
const requestIdPattern = /^[A-Za-z0-9._:-]{1,128}$/
const utf8Decoder = new TextDecoder('utf-8', { fatal: true })

function exactKeys(value, keys) {
  assert.equal(typeof value, 'object')
  assert.notEqual(value, null)
  assert.deepEqual(Object.keys(value).sort(), [...keys].sort())
}

function validateRequestId(value, expectedRequestId, allowEmpty) {
  assert.equal(typeof value, 'string')
  assert.ok(value.length <= 128)
  if (expectedRequestId !== undefined) assert.equal(value, expectedRequestId)
  if (value.length === 0) {
    assert.equal(allowEmpty, true)
    return
  }
  assert.match(value, requestIdPattern)
}

function assertUint(value, maximum) {
  assert.equal(typeof value, 'number')
  assert.ok(Number.isInteger(value))
  assert.ok(value >= 0)
  assert.ok(value <= maximum)
}

function decodeTrustedResponse(bytes) {
  assert.equal(Buffer.isBuffer(bytes), true)
  assert.ok(bytes.byteLength <= 1024 * 1024, 'response byte limit')
  const text = utf8Decoder.decode(bytes)
  const response = JSON.parse(text)
  assert.deepEqual(bytes, Buffer.from(JSON.stringify(response), 'utf8'), 'canonical UTF-8 response rejects duplicate keys and non-canonical framing')
  return response
}

function validateError(bytes, expectedRequestId, expectedCode, expectedOperation = 'observe-directory') {
  const response = decodeTrustedResponse(bytes)
  exactKeys(response, ['protocolVersion', 'requestId', 'operation', 'status', 'complete', 'error'])
  assert.equal(response.protocolVersion, 1)
  validateRequestId(response.requestId, expectedRequestId, expectedRequestId === '')
  assert.equal(response.operation, expectedOperation)
  assert.equal(response.status, 'error')
  assert.equal(response.complete, false)
  exactKeys(response.error, ['code'])
  assert.equal(typeof response.error.code, 'string')
  assert.equal(errorCodes.has(response.error.code), true)
  if (expectedCode !== undefined) assert.equal(response.error.code, expectedCode)
  return response
}

function validateSuccess(bytes, expectedRequestId) {
  const response = decodeTrustedResponse(bytes)
  exactKeys(response, ['protocolVersion', 'requestId', 'operation', 'status', 'complete', 'root', 'entries'])
  assert.equal(response.protocolVersion, 1)
  validateRequestId(response.requestId, expectedRequestId, false)
  assert.equal(response.operation, 'observe-directory')
  assert.equal(response.status, 'ok')
  assert.equal(response.complete, true)
  exactKeys(response.root, ['objectKind', 'fileAttributes', 'reparseTag', 'identity', 'identityStable'])
  assert.equal(response.root.objectKind, 'directory')
  assertUint(response.root.fileAttributes, 0xffffffff)
  assertUint(response.root.reparseTag, 0xffffffff)
  exactKeys(response.root.identity, ['volumeSerialNumber', 'fileId128'])
  assert.match(response.root.identity.volumeSerialNumber, /^[0-9a-f]{16}$/)
  assert.match(response.root.identity.fileId128, /^[0-9a-f]{32}$/)
  assert.equal(response.root.identityStable, true)
  assert.ok(Array.isArray(response.entries) && response.entries.length <= 128)
  for (const entry of response.entries) {
    exactKeys(entry, ['name', 'objectKind', 'fileAttributes', 'reparseTag', 'candidateFileId128', 'parentHandleValid', 'reopenAttempted', 'reopenSucceeded', 'candidateMatchesHandle', 'childClosed', 'pathFallback'])
    assert.equal(entry.parentHandleValid, true)
    assert.equal(entry.reopenAttempted, true)
    assert.equal(entry.reopenSucceeded, true)
    assert.equal(entry.candidateMatchesHandle, true)
    assert.equal(entry.childClosed, true)
    assert.equal(entry.pathFallback, false)
    assert.equal(typeof entry.name, 'string')
    assert.ok(entry.name.length >= 1 && entry.name.length <= 255)
    assert.equal(entry.name.includes('\\'), false)
    assert.equal(entry.name.includes('/'), false)
    assert.equal(typeof entry.objectKind, 'string')
    assert.ok(entry.objectKind === 'file' || entry.objectKind === 'directory')
    assertUint(entry.fileAttributes, 0xffffffff)
    assertUint(entry.reparseTag, 0xffffffff)
    assert.match(entry.candidateFileId128, /^[0-9a-f]{32}$/)
  }
  return response
}

function runHelper(input, rootComponent) {
  try {
    return spawnSync(helperPath, {
      cwd: repositoryRoot,
      input,
      env: { ...process.env, PALGUARD_B1_SYNTHETIC_ROOT_COMPONENT: rootComponent }
    })
  } catch (error) {
    return { error }
  }
}

function skipWhenProcessLaunchIsBlocked(testContext, result) {
  if (result.error) {
    testContext.skip(`native process launch unavailable: ${result.error.code ?? result.error.message}`)
    return true
  }
  return false
}

test('B1 schemas are Draft 2020-12 and strict at both boundaries', () => {
  const requestSchema = JSON.parse(readFileSync(requestSchemaPath, 'utf8'))
  const responseSchema = JSON.parse(readFileSync(responseSchemaPath, 'utf8'))
  assert.equal(requestSchema.$schema, 'https://json-schema.org/draft/2020-12/schema')
  assert.equal(responseSchema.$schema, 'https://json-schema.org/draft/2020-12/schema')
  assert.equal(requestSchema.additionalProperties, false)
  assert.deepEqual(requestSchema.properties.operation.enum, [
    'observe-directory',
    'observe-host-tuple',
    'observe-windows-root',
    'observe-palworld-root',
    'observe-palworld-workshop',
    'observe-palworld-ue4ss-runtime'
  ])
  assert.deepEqual(requestSchema.allOf[0].then.required, ['candidateRoot'])
  assert.deepEqual(requestSchema.allOf[0].else.not.required, ['candidateRoot'])
  assert.equal(responseSchema.oneOf.length, 11)
  for (const variant of responseSchema.oneOf) assert.equal(variant.additionalProperties, false)
  const b5Success = responseSchema.oneOf.find((variant) => (variant.properties?.operation?.const === 'observe-windows-root' || variant.properties?.operation?.enum?.includes('observe-windows-root')) && variant.properties?.status?.const === 'ok')
  const b5Error = responseSchema.oneOf.find((variant) => variant.properties?.operation?.const === 'observe-windows-root' && variant.properties?.status?.const === 'error')
  const realRootError = responseSchema.oneOf.find((variant) => variant.properties?.operation?.const === 'observe-palworld-root' && variant.properties?.status?.const === 'error')
  const workshopSuccess = responseSchema.oneOf.find((variant) => variant.properties?.operation?.const === 'observe-palworld-workshop' && variant.properties?.status?.const === 'ok')
  const workshopError = responseSchema.oneOf.find((variant) => variant.properties?.operation?.const === 'observe-palworld-workshop' && variant.properties?.status?.const === 'error')
  const runtimeSuccess = responseSchema.oneOf.find((variant) => variant.properties?.operation?.const === 'observe-palworld-ue4ss-runtime' && variant.properties?.status?.const === 'ok')
  const runtimeError = responseSchema.oneOf.find((variant) => variant.properties?.operation?.const === 'observe-palworld-ue4ss-runtime' && variant.properties?.status?.const === 'error')
  assert.ok(b5Success)
  assert.ok(b5Error)
  assert.ok(realRootError)
  assert.ok(workshopSuccess)
  assert.ok(workshopError)
  assert.ok(runtimeSuccess)
  assert.ok(runtimeError)
  assert.deepEqual(runtimeSuccess.required, ['protocolVersion', 'requestId', 'operation', 'status', 'complete', 'rootLocator', 'observedProcessCount', 'modulePaths'])
  assert.equal(runtimeSuccess.properties.observedProcessCount.maximum, 8)
  assert.equal(runtimeSuccess.properties.modulePaths.maxItems, 16)
  assert.deepEqual(b5Success.allOf[0].then.required, ['initialEntries', 'confirmationEntries'])
  assert.deepEqual(b5Success.properties.initialEntries.required, [
    'contentPaks',
    'binariesWin64',
    'modPaths',
    'areaFailures'
  ])
  assert.match(
    'Pal\\Content\\Paks\\actual.pak',
    new RegExp(responseSchema.$defs.b5Entry.properties.relativePath.pattern)
  )
  const modPathPattern = new RegExp(
    responseSchema.$defs.b5ModEntry.properties.relativePath.pattern
  )
  for (const path of [
    'Pal\\Content\\Paks\\LogicMods\\logic.pak.disabled',
    'Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini',
    'Pal\\Binaries\\Win64\\Mods\\Example\\Scripts\\main.lua',
    'Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods\\items'
  ]) {
    assert.match(path, modPathPattern)
  }
  for (const path of [
    'Pal\\Saved\\SaveGames\\user.sav',
    'Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\arbitrary\\deep',
    'Pal\\Binaries\\Win64\\ue4ss\\Mods\\Example\\arbitrary\\deep\\file.lua'
  ]) {
    assert.doesNotMatch(path, modPathPattern)
  }
  const areaFailurePattern = new RegExp(
    responseSchema.$defs.b5AreaFailure.properties.relativePath.pattern
  )
  assert.match('Pal\\Content\\Paks', areaFailurePattern)
  assert.match('Pal\\Binaries\\Win64\\ue4ss\\Mods', areaFailurePattern)
  assert.doesNotMatch('Pal\\Saved\\SaveGames', areaFailurePattern)
  assert.deepEqual(b5Success.required, ['protocolVersion', 'requestId', 'operation', 'status', 'complete', 'host', 'rootLocator', 'environment', 'pathEvidence', 'root', 'ancestors', 'requiredChains', 'contradictionProbes', 'initialSnapshot', 'confirmationSnapshot', 'evidenceLevel'])
  assert.deepEqual(b5Error.required, ['protocolVersion', 'requestId', 'operation', 'status', 'complete', 'error'])
})

test('B1 runtime operation returns only bounded Palworld and UE4SS module evidence', { skip: !existsSync(helperPath) }, (testContext) => {
  const selectedRoot = 'C:\\PalGuardRuntimeEvidenceTest'
  const result = runHelper(JSON.stringify({
    protocolVersion: 1,
    requestId: 'pm31-runtime-001',
    operation: 'observe-palworld-ue4ss-runtime',
    candidateRoot: selectedRoot
  }), 'synthetic-root')
  if (skipWhenProcessLaunchIsBlocked(testContext, result)) return
  assert.equal(result.status, 0)
  const response = decodeTrustedResponse(result.stdout)
  if (response.status === 'error') {
    validateError(result.stdout, 'pm31-runtime-001', undefined, 'observe-palworld-ue4ss-runtime')
    return
  }
  assert.deepEqual(Object.keys(response).sort(), [
    'complete', 'modulePaths', 'observedProcessCount', 'operation', 'protocolVersion',
    'requestId', 'rootLocator', 'status'
  ].sort())
  assert.equal(response.protocolVersion, 1)
  assert.equal(response.requestId, 'pm31-runtime-001')
  assert.equal(response.operation, 'observe-palworld-ue4ss-runtime')
  assert.equal(response.status, 'ok')
  assert.equal(response.complete, true)
  assert.equal(response.rootLocator, selectedRoot)
  assert.ok(Number.isInteger(response.observedProcessCount) && response.observedProcessCount >= 0 && response.observedProcessCount <= 8)
  assert.ok(Array.isArray(response.modulePaths) && response.modulePaths.length <= 16)
  for (const path of response.modulePaths) {
    assert.equal(typeof path, 'string')
    assert.ok(path.length > 0 && path.length <= 258)
  }
  assert.equal('processes' in response, false)
  assert.equal('modules' in response, false)
  assert.equal('pid' in response, false)
})

test('B1 response validator rejects untrusted malformed, correlated, and partial responses', () => {
  const validError = '{"protocolVersion":1,"requestId":"id","operation":"observe-directory","status":"error","complete":false,"error":{"code":"INVALID_REQUEST"}}'
  validateError(Buffer.from(validError, 'utf8'), 'id', 'INVALID_REQUEST')
  for (const invalid of [
    '{',
    validError.replace('"requestId":"id"', '"requestId":"other"'),
    validError.replace('"operation":"observe-directory"', '"operation":"other"'),
    validError.replace('"protocolVersion":1', '"protocolVersion":2'),
    validError.replace('"complete":false', '"complete":true'),
    validError.replace('"requestId":"id"', '"requestId":"id","requestId":"id"'),
    validError.replace('"code":"INVALID_REQUEST"', '"code":"INVALID_REQUEST","code":"INVALID_REQUEST"'),
    validError.replace('"error":{"code":"INVALID_REQUEST"}}', '"error":{"code":"UNKNOWN"}}'),
    validError.replace('"error":{"code":"INVALID_REQUEST"}}', '"error":{}}'),
    validError.replace('"error":{"code":"INVALID_REQUEST"}}', '"error":{"code":"INVALID_REQUEST"},"extra":true}'),
    validError.replace('"error":{"code":"INVALID_REQUEST"}}', '"root":{},"entries":[]}')
  ]) assert.throws(() => validateError(Buffer.from(invalid, 'utf8'), 'id'))
  assert.throws(() => validateError(Buffer.alloc(1024 * 1024 + 1), 'id'))

  const validSuccess = JSON.stringify({
    protocolVersion: 1,
    requestId: 'id',
    operation: 'observe-directory',
    status: 'ok',
    complete: true,
    root: { objectKind: 'directory', fileAttributes: 16, reparseTag: 0, identity: { volumeSerialNumber: '0000000000000001', fileId128: '0'.repeat(32) }, identityStable: true },
    entries: []
  })
  validateSuccess(Buffer.from(validSuccess, 'utf8'), 'id')
  for (const invalid of [
    validSuccess.replace('"entries":[]', ''),
    validSuccess.replace('"status":"ok"', '"status":"error"'),
    validSuccess.replace('"complete":true', '"complete":false'),
    validSuccess.replace('"root":{"objectKind":"directory"', '"root":{"objectKind":"other"'),
    validSuccess.replace('"volumeSerialNumber":"0000000000000001"', '"volumeSerialNumber":"1"'),
    validSuccess.replace('"fileAttributes":16', '"fileAttributes":-1'),
    validSuccess.replace('"identityStable":true', '"identityStable":false'),
    validSuccess.replace('"identityStable":true', '"identityStable":true,"identityStable":true'),
    validSuccess.replace('"entries":[]', '"entries":[],"extra":true')
  ]) assert.throws(() => validateSuccess(Buffer.from(invalid, 'utf8'), 'id'))

  const invalidUtf8Entry = {
    protocolVersion: 1,
    requestId: 'id',
    operation: 'observe-directory',
    status: 'ok',
    complete: true,
    root: { objectKind: 'directory', fileAttributes: 16, reparseTag: 0, identity: { volumeSerialNumber: '0000000000000001', fileId128: '0'.repeat(32) }, identityStable: true },
    entries: [{ name: 'alpha', objectKind: 'file', fileAttributes: 32, reparseTag: 0, candidateFileId128: '1'.repeat(32), parentHandleValid: true, reopenAttempted: true, reopenSucceeded: true, candidateMatchesHandle: true, childClosed: true, pathFallback: false }]
  }
  const validEntryBytes = Buffer.from(JSON.stringify(invalidUtf8Entry), 'utf8')
  const marker = Buffer.from('"name":"alpha"', 'utf8')
  const markerOffset = validEntryBytes.indexOf(marker)
  assert.ok(markerOffset >= 0)
  const invalidUtf8Bytes = Buffer.concat([
    validEntryBytes.subarray(0, markerOffset),
    Buffer.from('"name":"', 'utf8'),
    Buffer.from([0xc3, 0x28]),
    Buffer.from('"', 'utf8'),
    validEntryBytes.subarray(markerOffset + marker.length)
  ])
  assert.throws(() => validateSuccess(invalidUtf8Bytes, 'id'))
})

test('B1 helper rejects malformed, bounded, and strictly typed requests fail-closed', { skip: !existsSync(helperPath) }, (testContext) => {
  const root = join(fixtureParent, 'synthetic-root')
  mkdirSync(root, { recursive: true })
  try {
    const malformed = runHelper('{', 'synthetic-root')
    if (skipWhenProcessLaunchIsBlocked(testContext, malformed)) return
    validateError(malformed.stdout, '', 'INVALID_REQUEST')
    const oversized = runHelper('x'.repeat(64 * 1024 + 1), 'synthetic-root')
    validateError(oversized.stdout, '', 'REQUEST_TOO_LARGE')
    const requests = [
      ['', '', 'INVALID_REQUEST'],
      ['{"', '', 'INVALID_REQUEST'],
      ['{"requestId":"id","operation":"observe-directory"}', 'id', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"operation":"observe-directory"}', '', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"requestId":"id"}', 'id', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"requestId":"bad id","operation":"observe-directory"}', '', 'INVALID_REQUEST'],
      ['{"requestId":"id","protocolVersion":"1","operation":"observe-directory"}', 'id', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"requestId":5,"operation":"observe-directory"}', '', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"requestId":"id","operation":5}', 'id', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"requestId":"id","operation":"observe-directory","extra":1}', 'id', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"requestId":"id","operation":"observe-palworld-root"}', 'id', 'INVALID_REQUEST', 'observe-palworld-root'],
      ['{"protocolVersion":1,"requestId":"id","operation":"observe-directory","candidateRoot":"C:\\\\Palworld"}', 'id', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"requestId":"id","operation":"observe-palworld-root","candidateRoot":"C:\\\\Palworld","candidateRoot":"D:\\\\Palworld"}', 'id', 'INVALID_REQUEST', 'observe-palworld-root'],
      ['{"protocolVersion":2,"requestId":"id","operation":"observe-directory"}', 'id', 'UNSUPPORTED_PROTOCOL'],
      ['{"protocolVersion":1,"requestId":"id","operation":"other"}', 'id', 'UNSUPPORTED_OPERATION'],
      ['{"protocolVersion":1,"requestId":"id","requestId":"other","operation":"observe-directory"}', 'id', 'INVALID_REQUEST'],
      ['{"protocolVersion":1,"requestId":"id","operation":"observe-directory"}\n{"protocolVersion":1,"requestId":"second","operation":"observe-directory"}', 'id', 'INVALID_REQUEST'],
      ['{"protocolVersion":01,"requestId":"id","operation":"observe-directory"}', '', 'INVALID_REQUEST']
    ]
    for (const [input, requestId, code, operation] of requests) {
      validateError(runHelper(input, 'synthetic-root').stdout, requestId, code, operation)
    }
  } finally {
    rmSync(fixtureParent, { recursive: true, force: true })
  }
})

test('B1 helper observes a synthetic direct-child root and proves bounded reopen evidence', { skip: !existsSync(helperPath) }, (testContext) => {
  const root = join(fixtureParent, 'synthetic-root')
  mkdirSync(root, { recursive: true })
  writeFileSync(join(root, 'alpha.txt'), 'synthetic')
  mkdirSync(join(root, 'nested'), { recursive: true })
  try {
    const result = runHelper('{"protocolVersion":1,"requestId":"b1-test-001","operation":"observe-directory"}', 'synthetic-root')
    if (skipWhenProcessLaunchIsBlocked(testContext, result)) return
    assert.equal(result.status, 0)
    const response = validateSuccess(result.stdout, 'b1-test-001')
    assert.deepEqual(response.entries.map((entry) => entry.name).sort(), ['alpha.txt', 'nested'])
  } finally {
    rmSync(fixtureParent, { recursive: true, force: true })
  }
})

test('PM-2A derives the same-library Workshop scope and observes direct children only', { skip: !existsSync(helperPath) }, (testContext) => {
  const selectedRoot = join(fixtureParent, 'SteamLibrary', 'steamapps', 'common', 'Palworld')
  const workshopRoot = join(fixtureParent, 'SteamLibrary', 'steamapps', 'workshop', 'content', '1623730')
  mkdirSync(selectedRoot, { recursive: true })
  mkdirSync(join(workshopRoot, '1234567890', 'nested'), { recursive: true })
  mkdirSync(join(workshopRoot, '2345678901'), { recursive: true })
  writeFileSync(join(workshopRoot, 'README.txt'), 'synthetic')
  try {
    const result = runHelper(JSON.stringify({
      protocolVersion: 1,
      requestId: 'pm2a-derived-001',
      operation: 'observe-palworld-workshop',
      candidateRoot: selectedRoot
    }), 'synthetic-root')
    if (skipWhenProcessLaunchIsBlocked(testContext, result)) return
    assert.equal(result.status, 0)
    const response = JSON.parse(result.stdout.toString('utf8'))
    assert.equal(response.status, 'ok')
    assert.equal(response.operation, 'observe-palworld-workshop')
    assert.equal(response.complete, true)
    assert.equal(response.rootLocator, selectedRoot)
    assert.deepEqual(response.scope, {
      relativePath: 'steamapps\\workshop\\content\\1623730',
      appId: '1623730',
      status: 'observed',
      entries: response.scope.entries
    })
    assert.deepEqual(
      response.scope.entries.map((entry) => [entry.name, entry.objectKind]).sort(),
      [['1234567890', 'directory'], ['2345678901', 'directory'], ['README.txt', 'file']]
    )
    assert.equal(response.scope.entries.some((entry) => entry.name === 'nested'), false)
    for (const entry of response.scope.entries) {
      assert.equal(entry.parentHandleValid, true)
      assert.equal(entry.reopenAttempted, true)
      assert.equal(entry.reopenSucceeded, true)
      assert.equal(entry.candidateMatchesHandle, true)
      assert.equal(entry.childClosed, true)
      assert.equal(entry.pathFallback, false)
    }
  } finally {
    rmSync(fixtureParent, { recursive: true, force: true })
  }
})

test('PM-2A keeps invalid root relationships and missing Workshop roots explicit', { skip: !existsSync(helperPath) }, (testContext) => {
  const selectedRoot = join(fixtureParent, 'SteamLibrary', 'steamapps', 'common', 'Palworld')
  mkdirSync(selectedRoot, { recursive: true })
  try {
    const invalid = runHelper(JSON.stringify({
      protocolVersion: 1,
      requestId: 'pm2a-wrong-root-001',
      operation: 'observe-palworld-workshop',
      candidateRoot: join(fixtureParent, 'Random', 'Palworld')
    }), 'synthetic-root')
    if (skipWhenProcessLaunchIsBlocked(testContext, invalid)) return
    validateError(invalid.stdout, 'pm2a-wrong-root-001', 'FIXTURE_CONTEXT_INVALID', 'observe-palworld-workshop')

    const missing = runHelper(JSON.stringify({
      protocolVersion: 1,
      requestId: 'pm2a-missing-001',
      operation: 'observe-palworld-workshop',
      candidateRoot: selectedRoot
    }), 'synthetic-root')
    const missingResponse = JSON.parse(missing.stdout.toString('utf8'))
    assert.equal(missingResponse.status, 'ok')
    assert.equal(missingResponse.complete, true)
    assert.equal(missingResponse.scope.status, 'unavailable')
    assert.deepEqual(missingResponse.scope.entries, [])
  } finally {
    rmSync(fixtureParent, { recursive: true, force: true })
  }
})

test('PM-2A Workshop observation fails closed at the shared 128-entry bound', { skip: !existsSync(helperPath) }, (testContext) => {
  const selectedRoot = join(fixtureParent, 'SteamLibrary', 'steamapps', 'common', 'Palworld')
  const workshopRoot = join(fixtureParent, 'SteamLibrary', 'steamapps', 'workshop', 'content', '1623730')
  mkdirSync(selectedRoot, { recursive: true })
  mkdirSync(workshopRoot, { recursive: true })
  for (let index = 0; index < 129; index += 1) mkdirSync(join(workshopRoot, String(1000000000 + index)))
  try {
    const result = runHelper(JSON.stringify({
      protocolVersion: 1,
      requestId: 'pm2a-limit-001',
      operation: 'observe-palworld-workshop',
      candidateRoot: selectedRoot
    }), 'synthetic-root')
    if (skipWhenProcessLaunchIsBlocked(testContext, result)) return
    validateError(result.stdout, 'pm2a-limit-001', 'ENUMERATION_LIMIT_EXCEEDED', 'observe-palworld-workshop')
  } finally {
    rmSync(fixtureParent, { recursive: true, force: true })
  }
})

test('B1 helper rejects missing and invalid test-only bootstrap roots', { skip: !existsSync(helperPath) }, (testContext) => {
  const missing = runHelper('{"protocolVersion":1,"requestId":"missing-root","operation":"observe-directory"}', undefined)
  if (skipWhenProcessLaunchIsBlocked(testContext, missing)) return
  validateError(missing.stdout, 'missing-root', 'INVALID_ROOT_CONTEXT')
  mkdirSync(fixtureParent, { recursive: true })
  try {
    const result = runHelper('{"protocolVersion":1,"requestId":"invalid-root","operation":"observe-directory"}', 'does-not-exist')
    if (skipWhenProcessLaunchIsBlocked(testContext, result)) return
    const response = validateError(result.stdout, 'invalid-root', 'ROOT_OBSERVATION_FAILED')
    assert.equal(response.error.code, 'ROOT_OBSERVATION_FAILED')
  } finally {
    rmSync(fixtureParent, { recursive: true, force: true })
  }
})

test('B1 helper rejects a synthetic root exceeding MAX_ENTRIES without partial success', { skip: !existsSync(helperPath) }, (testContext) => {
  const root = join(fixtureParent, 'limit-root')
  mkdirSync(root, { recursive: true })
  for (let index = 0; index < 129; index += 1) writeFileSync(join(root, `entry-${String(index).padStart(3, '0')}`), '')
  try {
    const result = runHelper('{"protocolVersion":1,"requestId":"limit-129","operation":"observe-directory"}', 'limit-root')
    if (skipWhenProcessLaunchIsBlocked(testContext, result)) return
    const response = validateError(result.stdout, 'limit-129', 'ENUMERATION_LIMIT_EXCEEDED')
    assert.equal(response.status, 'error')
    assert.equal(response.complete, false)
    assert.equal(Object.hasOwn(response, 'entries'), false)
  } finally {
    rmSync(fixtureParent, { recursive: true, force: true })
  }
})

test('B1 bounded enumeration source seam rejects empty-success batches and excess calls', () => {
  const source = readFileSync(join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'src', 'p2_enumeration.cpp'), 'utf8')
  assert.match(source, /enumerationCalls\s*>=\s*kP2MaximumEnumerationCallsPerCase/)
  assert.match(source, /if \(batch\.empty\(\)\) \{[\s\S]*?ArtifactIncomplete/)
})

test('B1 fixed bootstrap source validates every ancestor with no-follow handles', () => {
  const source = readFileSync(join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'src', 'b1_main.cpp'), 'utf8')
  assert.match(source, /ValidateFixedAncestorChain/)
  assert.match(source, /FILE_FLAG_OPEN_REPARSE_POINT/)
  assert.match(source, /QueryFileIdInfoTwice/)
  assert.match(source, /bootstrapParent\.Close\(\)/)
})
