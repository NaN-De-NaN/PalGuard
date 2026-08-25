import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('..', import.meta.url)))
const helperPath = join(
  repositoryRoot,
  'tmp',
  'windows-primitive-p0-build',
  'b1',
  'Release',
  'b1_helper.exe'
)
const request = '{"protocolVersion":1,"requestId":"host-test-001","operation":"observe-host-tuple"}'
const responseId = /^[A-Za-z0-9._:-]{1,128}$/

function run(input) {
  try {
    return spawnSync(helperPath, { cwd: repositoryRoot, input })
  } catch (error) {
    return { error }
  }
}

function skipWhenProcessLaunchIsBlocked(testContext, result) {
  if (result.error) {
    testContext.skip(
      `native process launch unavailable: ${result.error.code ?? result.error.message}`
    )
    return true
  }
  return false
}

function validateError(result, expectedCode, expectedOperation = 'observe-host-tuple') {
  const response = JSON.parse(result.stdout.toString('utf8'))
  assert.deepEqual(Object.keys(response).sort(), [
    'complete',
    'error',
    'operation',
    'protocolVersion',
    'requestId',
    'status'
  ])
  assert.equal(response.protocolVersion, 1)
  assert.match(response.requestId, responseId)
  assert.equal(response.operation, expectedOperation)
  assert.equal(response.status, 'error')
  assert.equal(response.complete, false)
  assert.deepEqual(Object.keys(response.error), ['code'])
  assert.equal(response.error.code, expectedCode)
}

test(
  'B5A helper emits one native host tuple with exact bounded fields',
  { skip: !existsSync(helperPath) },
  (testContext) => {
    const result = run(request)
    if (skipWhenProcessLaunchIsBlocked(testContext, result)) return
    assert.equal(result.status, 0)
    const response = JSON.parse(result.stdout.toString('utf8'))
    assert.deepEqual(Object.keys(response).sort(), [
      'complete',
      'host',
      'operation',
      'protocolVersion',
      'requestId',
      'status'
    ])
    assert.equal(response.protocolVersion, 1)
    assert.equal(response.requestId, 'host-test-001')
    assert.equal(response.operation, 'observe-host-tuple')
    assert.equal(response.status, 'ok')
    assert.equal(response.complete, true)
    assert.deepEqual(Object.keys(response.host).sort(), [
      'buildNumber',
      'majorVersion',
      'minorVersion',
      'nativeMachine',
      'productType'
    ])
    assert.ok(Number.isInteger(response.host.majorVersion) && response.host.majorVersion >= 0)
    assert.ok(Number.isInteger(response.host.minorVersion) && response.host.minorVersion >= 0)
    assert.ok(Number.isInteger(response.host.buildNumber) && response.host.buildNumber >= 0)
    assert.ok(['workstation', 'server', 'unknown'].includes(response.host.productType))
    assert.ok(['amd64', 'arm64', 'x86', 'unknown'].includes(response.host.nativeMachine))
    testContext.diagnostic(`observed host tuple: ${JSON.stringify(response.host)}`)
  }
)

test(
  'B5A host operation rejects malformed, duplicate, extra, and incomplete requests fail-closed',
  { skip: !existsSync(helperPath) },
  (testContext) => {
    const malformed = [
      ['{"protocolVersion":1,"requestId":"host-test-001"}', 'observe-directory'],
      [
        '{"protocolVersion":1,"requestId":"host-test-001","operation":"observe-host-tuple","extra":1}',
        'observe-host-tuple'
      ],
      [
        '{"protocolVersion":1,"requestId":"host-test-001","requestId":"other","operation":"observe-host-tuple"}',
        'observe-directory'
      ],
      [
        '{"protocolVersion":1,"requestId":"host-test-001","operation":"observe-host-tuple"}\n{"protocolVersion":1,"requestId":"second","operation":"observe-host-tuple"}',
        'observe-host-tuple'
      ]
    ]
    for (const [input, operation] of malformed) {
      const result = run(input)
      if (skipWhenProcessLaunchIsBlocked(testContext, result)) return
      validateError(result, 'INVALID_REQUEST', operation)
    }

    const wrongVersion = run(
      '{"protocolVersion":2,"requestId":"host-test-001","operation":"observe-host-tuple"}'
    )
    if (skipWhenProcessLaunchIsBlocked(testContext, wrongVersion)) return
    validateError(wrongVersion, 'UNSUPPORTED_PROTOCOL')
  }
)
