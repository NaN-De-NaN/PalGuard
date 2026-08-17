import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))
const controllerPath = join(
  repositoryRoot,
  'prototype',
  'windows-primitive-p0',
  'lab',
  'Invoke-P2SyntheticLab.ps1'
)
const controller = readFileSync(controllerPath, 'utf8')

// eslint-disable-next-line @typescript-eslint/explicit-function-return-type
function slice(source, name, nextName) {
  const start = source.indexOf(`function ${name}`)
  assert.notEqual(start, -1, `${name} must exist`)
  const end = nextName ? source.indexOf(`function ${nextName}`, start) : source.length
  assert.notEqual(end, -1, `${nextName ?? 'end'} must follow ${name}`)
  return source.slice(start, end)
}

// eslint-disable-next-line @typescript-eslint/explicit-function-return-type
function quotedNames(source, pattern, label) {
  const match = source.match(pattern)
  assert.ok(match, `${label} exact property list must exist`)
  return [...match[1].matchAll(/'([^']+)'/g)].map((item) => item[1])
}

test('Stage-T consumption marker is fixed, separate, exact, and self-hashed', () => {
  const markerName =
    /P2DiagnosticConsumptionMarkerName="\.p2-cne-t-\$\(\$script:P2DiagnosticRunId\)-stage-2-cne-t-diagnostic\.consumed\.json"/
  assert.match(controller, markerName)

  const marker = slice(
    controller,
    'Assert-P2DiagnosticConsumptionMarker',
    'Read-P2DiagnosticConsumptionMarker'
  )
  const expected = [
    'schemaVersion',
    'stage',
    'operation',
    'authorizationKind',
    'authorizationId',
    'runId',
    'sourceManifestCanonicalSha256',
    'authorizationArtifactSha256',
    'expectedCallerSid',
    'approvalPath',
    'sentinelPath',
    'resultPath',
    'maximumExecutions',
    'consumedAtUtc',
    'artifactSha256'
  ]
  assert.equal(expected.length, 15)
  assert.equal(expected.slice(0, -1).length, 14)
  assert.equal(expected.at(-1), 'artifactSha256')
  assert.deepEqual(quotedNames(marker, /\$names=@\(([^)]*)\)/, 'consumption marker'), expected)

  const canonicalizer = slice(
    controller,
    'Get-P2DiagnosticConsumptionMarkerCanonicalObject',
    'Get-P2DiagnosticConsumptionMarkerCanonicalJson'
  )
  const canonicalNames = [...canonicalizer.matchAll(/([A-Za-z][A-Za-z0-9]*)=\$Marker\.\1/g)].map(
    (item) => item[1]
  )
  assert.deepEqual(canonicalNames, expected.slice(0, -1))
  assert.doesNotMatch(canonicalizer, /artifactSha256=\$Marker\.artifactSha256/)
  assert.match(controller, /Get-P2DiagnosticConsumptionMarkerCanonicalJson/)
  assert.match(controller, /FileMode\]::CreateNew/)
  assert.match(controller, /Flush\(\$true\)/)
  assert.match(controller, /AUTHORIZATION_ALREADY_CONSUMED/)
  assert.match(controller, /BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN/)
  assert.match(controller, /consumptionMarkerCreateAttempts\+\+/)
  assert.match(controller, /consumptionState='CONSUMED'/)
})

test('Production preflight gates replay before sentinel/result activity', () => {
  const outputContract = slice(
    controller,
    'Assert-P2DiagnosticOutputRootContract',
    'Assert-P2DiagnosticFixedContext'
  )
  const approval = outputContract.indexOf('Assert-P2DiagnosticApprovalArtifact')
  const marker = outputContract.indexOf('Assert-P2DiagnosticConsumptionMarkerAbsent')
  const sentinel = outputContract.indexOf('P2DiagnosticSentinelName')
  const result = outputContract.indexOf('Get-ChildItem -LiteralPath $Context.resultRoot')
  assert.ok(approval >= 0 && marker > approval && sentinel > marker && result > marker)
  assert.match(controller, /Read-P2DiagnosticConsumptionMarker/)
  assert.match(controller, /consumptionMarkerPublished/)
  assert.match(controller, /consumptionMarkerPath=\$fixed\.consumptionMarkerPath/)

  const reserve = slice(controller, 'Reserve-P2DiagnosticOneShot', 'New-P2DiagnosticTemporarySpec')
  assert.ok(
    reserve.indexOf('Publish-P2DiagnosticConsumptionMarker $Context') <
      reserve.indexOf('File]::Open')
  )
  assert.match(reserve, /oneShotCreateFailure/)
})

test('Approval binds both fresh authorization instance fields', () => {
  const builder = slice(
    controller,
    'New-P2DiagnosticApprovalArtifact',
    'Write-P2DiagnosticMockApprovalArtifact'
  )
  const validator = slice(
    controller,
    'Assert-P2DiagnosticApprovalArtifact',
    'Get-P2DiagnosticReceiptCanonicalObject'
  )
  assert.match(builder, /authorizationId=\$AuthorizationArtifact\.authorizationId/)
  assert.match(builder, /authorizationArtifactSha256=\$AuthorizationArtifact\.artifactSha256/)
  assert.match(validator, /authorizationId-cne\[string\]\$AuthorizationArtifact\.authorizationId/)
  assert.match(
    validator,
    /authorizationArtifactSha256-cne\[string\]\$AuthorizationArtifact\.artifactSha256/
  )
  assert.match(controller, /cross-instance approval rejected/)
  assert.match(controller, /cross-instance authorization hash rejected/)
})

test('Stage-T identity boundary rejects coercion and shape mutations', () => {
  const strict = slice(
    controller,
    'Assert-P2DiagnosticStrictIdentityShape',
    'Assert-P2DiagnosticAuthorizationTargetAbsent'
  )
  assert.match(
    strict,
    /Assert-P2ProvisioningExactProperties \$Identity @\('volumeSerialNumber','fileId128'\)/
  )
  assert.match(strict, /\$Identity\.volumeSerialNumber-isnot\[string\]/)
  assert.match(strict, /\$Identity\.fileId128-isnot\[string\]/)
  assert.match(strict, /volumeSerialNumber-cnotmatch'\^\[0-9a-f\]\{16\}\$'/)
  assert.match(strict, /fileId128-cnotmatch'\^\[0-9a-f\]\{32\}\$'/)
  assert.match(strict, /'0'\*16/)
  assert.match(strict, /'0'\*32/)

  const authorization = slice(
    controller,
    'Assert-P2DiagnosticAuthorizationArtifact',
    'Read-P2DiagnosticAuthorizationArtifact'
  )
  const approval = slice(
    controller,
    'Assert-P2DiagnosticApprovalArtifact',
    'Get-P2DiagnosticReceiptCanonicalObject'
  )
  for (const source of [authorization, approval]) {
    assert.match(source, /Assert-P2DiagnosticStrictIdentityShape \$.*authorizationRootIdentity/)
    assert.match(source, /Assert-P2DiagnosticStrictIdentityShape \$.*resultRootIdentity/)
  }
})

test('FIX2 leaves reprovisioning and result contracts distinct', () => {
  const reprovisioningApproval = readFileSync(
    join(
      repositoryRoot,
      'prototype',
      'windows-primitive-p0',
      'lab',
      'Invoke-P2ProvisioningCore.ps1'
    ),
    'utf8'
  )
  const stageApproval = slice(
    controller,
    'Assert-P2DiagnosticApprovalArtifact',
    'Get-P2DiagnosticReceiptCanonicalObject'
  )
  assert.equal(
    quotedNames(stageApproval, /\$approvalNames=@\(([^)]*)\)/, 'Stage-T approval').length,
    30
  )
  assert.equal(
    quotedNames(
      slice(
        reprovisioningApproval,
        'Assert-P2ProvisioningApprovalArtifact',
        'Publish-P2ProvisioningAtomicFile'
      ),
      /\$names=@\(([^)]*)\)/,
      'reprovisioning approval'
    ).length,
    38
  )
  assert.doesNotMatch(stageApproval, /executionMarkerFileSha256/)
})
