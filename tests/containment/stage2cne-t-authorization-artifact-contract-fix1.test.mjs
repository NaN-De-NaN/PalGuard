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
function assignedNames(source, label) {
  const match = source.match(/\$names=@\(([^)]*)\)/)
  assert.ok(match, `${label} exact property list must exist`)
  return [...match[1].matchAll(/'([^']+)'/g)].map((item) => item[1])
}

test('Stage-T authorization uses a dedicated fixed leaf and exact schema', () => {
  const validator = slice(
    controller,
    'Assert-P2DiagnosticAuthorizationArtifact',
    'Read-P2DiagnosticAuthorizationArtifact'
  )
  const expected = [
    'schemaVersion',
    'stage',
    'operation',
    'authorizationKind',
    'authorizationId',
    'runId',
    'authorizedAtUtc',
    'expiresAtUtc',
    'maximumExecutions',
    'expectedCallerSid',
    'sourceManifestVersion',
    'sourceManifestCanonicalSha256',
    'authorizationRoot',
    'resultRoot',
    'runRoot',
    'evidenceRoot',
    'approvalPath',
    'sentinelPath',
    'resultPath',
    'authorizationRootIdentity',
    'resultRootIdentity',
    'observer',
    'p2Execute',
    'finalizeEvidence',
    'destinationPublish',
    'artifactSha256'
  ]
  assert.deepEqual(assignedNames(validator, 'Stage-T authorization'), expected)
  assert.match(
    controller,
    /\$script:P2DiagnosticAuthorizationName="\.p2-cne-t-\$\(\$script:P2DiagnosticRunId\)-stage-2-cne-t-diagnostic\.authorization\.json"/
  )
  assert.match(
    controller,
    /authorizationArtifactPath=Join-Path \$script:P2DiagnosticAuthorizationRoot/
  )
  assert.doesNotMatch(
    controller,
    /P2DiagnosticAuthorizationPath='C:\\PalGuard-Lab\\stage2-cne-t-provisioning-authorization\.json'/
  )
})

test('Stage-T authorization validation is strict and independently rebinds source and caller', () => {
  const validator = slice(
    controller,
    'Assert-P2DiagnosticAuthorizationArtifact',
    'Read-P2DiagnosticAuthorizationArtifact'
  )
  assert.match(validator, /Assert-P2ProvisioningExactProperties/)
  assert.match(validator, /Assert-P2ProvisioningExactInteger\s+\$Artifact\.maximumExecutions/)
  assert.match(validator, /Assert-P0BooleanValue\s+\$Artifact\.\$name/)
  assert.match(validator, /Get-P2ProvisioningSourceManifest/)
  assert.match(validator, /Get-P2DiagnosticAuthorizationCanonicalJson/)
  assert.match(validator, /Get-P2ProvisioningExecutingUserSid/)
  assert.match(validator, /authorizationCallerSidLookupFailure/)
  assert.match(validator, /artifactSha256-notmatch'\^\[0-9a-f\]\{64\}\$'/)
  assert.match(controller, /P2DiagnosticAuthorizationKind='STAGE_2_CNE_T_DIAGNOSTIC_ONE_SHOT_V1'/)
  assert.match(controller, /P2DiagnosticAuthorizationIdPrefix='stage2-cne-t-diagnostic:'/)
})

test('Dedicated authorization target absence is no-follow and fail-closed', () => {
  const target = slice(
    controller,
    'Assert-P2DiagnosticAuthorizationTargetAbsent',
    'Get-P2DiagnosticAuthorizationCanonicalObject'
  )
  assert.match(target, /Get-ChildItem[\s\S]*-ErrorAction Stop/)
  assert.match(target, /Get-P2NoFollowInfo/)
  assert.match(target, /authorizationTargetEnumerationFailure/)
  assert.match(target, /authorizationTargetInspectionFailure/)
  assert.match(target, /authorizationTargetReparse/)
  assert.match(target, /BLOCKED_STAGE_T_AUTHORIZATION_TARGET_EXISTS/)
})

test('Authorization correlates to the exact 30-field Stage-T approval and durable one-shot marker', () => {
  const approval = slice(
    controller,
    'Assert-P2DiagnosticApprovalArtifact',
    'Get-P2DiagnosticReceiptCanonicalObject'
  )
  const reserve = slice(controller, 'Reserve-P2DiagnosticOneShot', 'New-P2DiagnosticTemporarySpec')
  const attempt = slice(controller, 'Invoke-P2DiagnosticAttempt', 'Invoke-P2DiagnosticMockAttempt')
  assert.match(approval, /\$AuthorizationArtifact/)
  assert.match(
    approval,
    /authorizationIdentity-cne\[string\]\$AuthorizationArtifact\.authorizationKind/
  )
  assert.match(
    approval,
    /provisioningOwnerSid-cne\[string\]\$AuthorizationArtifact\.expectedCallerSid/
  )
  assert.match(approval, /authorizationId-cne\[string\]\$AuthorizationArtifact\.authorizationId/)
  assert.match(
    approval,
    /authorizationArtifactSha256-cne\[string\]\$AuthorizationArtifact\.artifactSha256/
  )
  assert.match(approval, /Artifact\.runId-cne\[string\]\$AuthorizationArtifact\.runId/)
  assert.match(
    approval,
    /authorizationRootIdentity.*AuthorizationArtifact\.authorizationRootIdentity/
  )
  assert.match(reserve, /\$Context\.state\.authorizationConsumed=\$true/)
  assert.match(reserve, /authorization already consumed; retry prohibited/)
  assert.ok(reserve.indexOf('authorizationConsumed=$true') < reserve.indexOf('File]::Open'))
  assert.match(reserve, /oneShotCreateFailure/)
  assert.match(reserve, /Publish-P2DiagnosticConsumptionMarker \$Context/)
  assert.match(controller, /P2DiagnosticConsumptionMarkerName/)
  assert.match(controller, /AUTHORIZATION_ALREADY_CONSUMED/)
  assert.match(controller, /BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN/)
  assert.match(
    attempt,
    /Reserve-P2DiagnosticOneShot \$Context \$Context\.authorizationArtifactHash/
  )
  assert.match(
    controller,
    /authorizationArtifactHash=\[string\]\$Context\.authorizationArtifact\.artifactSha256/
  )
})

test('Production diagnostic context remains fixed and writer-free', () => {
  const production = slice(
    controller,
    'New-P2DiagnosticProductionContext',
    'Invoke-P2DiagnosticProductionAttempt'
  )
  assert.match(production, /Get-P2DiagnosticFixedPaths/)
  assert.match(production, /Get-P2ProvisioningRepositoryRoot/)
  assert.doesNotMatch(production, /WriteAllText|CreateDirectory|Remove-Item|Move-Item/)
})
