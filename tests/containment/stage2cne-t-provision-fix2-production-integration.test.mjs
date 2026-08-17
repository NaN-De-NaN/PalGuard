import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))
const labRoot = join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'lab')
const cli = readFileSync(join(labRoot, 'Invoke-P0SyntheticLab.ps1'), 'utf8')
const controller = readFileSync(join(labRoot, 'Invoke-P2SyntheticLab.ps1'), 'utf8')
const core = readFileSync(join(labRoot, 'Invoke-P2ProvisioningCore.ps1'), 'utf8')
const wrapper = readFileSync(join(labRoot, 'Invoke-P2OfflineProvisioner.ps1'), 'utf8')

// eslint-disable-next-line @typescript-eslint/explicit-function-return-type
const functionSlice = (source, name, nextName) => {
  const start = source.indexOf('function ' + name)
  assert.notEqual(start, -1, name + ' must exist')
  const end = nextName ? source.indexOf('function ' + nextName, start) : source.length
  assert.notEqual(end, -1, (nextName ?? 'end') + ' must follow ' + name)
  return source.slice(start, end)
}

test('production provisioning dispatch is explicit and preserves CLI modes', () => {
  assert.match(cli, /'ProvisioningSelfTest' \{ Invoke-P2FixedRootProvisioningSelfTest; break \}/)
  assert.match(
    cli,
    /'FixedRootProvisioning' \{ Invoke-P2FixedRootProvisioningProductionAttempt; break \}/
  )
  assert.match(cli, /'DiagnosticSelfTest' \{ Invoke-P2DiagnosticSelfTest; break \}/)
  assert.match(controller, /\. \(Join-Path \$PSScriptRoot 'Invoke-P2ProvisioningCore\.ps1'\)/)
  assert.doesNotMatch(
    controller,
    /\. \(Join-Path \$PSScriptRoot 'Invoke-P2OfflineProvisioner\.ps1'\)/
  )
  assert.match(
    wrapper,
    /param\(\[ValidateSet\('SelfTest'\)\]\[string\]\$ProvisionerMode='SelfTest'\)/
  )
  assert.doesNotMatch(wrapper, /\$Mode\s*=/)
  assert.match(wrapper, /& \$controller -Mode ProvisioningSelfTest -Phase P2/)
})

test('fixed production entry has no caller, test, source-root, or clock override', () => {
  const entry = functionSlice(
    core,
    'Invoke-P2FixedRootProvisioningProductionAttempt',
    'Invoke-P2FixedRootProvisioningSelfTest'
  )
  assert.match(entry, /function Invoke-P2FixedRootProvisioningProductionAttempt \{\s+param\(\)/)
  assert.match(entry, /\$Context=New-P2FixedRootProvisioningProductionContext/)
  assert.match(entry, /Invoke-P2FixedRootProvisioningCore -Context \$Context/)
  assert.doesNotMatch(
    entry,
    /mock|test|sourceRoot|validationNow|\$env:|Get-Location|GetCurrentDirectory|SelfTestContext/
  )
  assert.doesNotMatch(
    core,
    /\$script:P2ProvisioningSelfTestContext|Invoke-P2ProvisioningProductionPathTestEntry/
  )
  assert.match(
    core,
    /Invoke-P2FixedRootProvisioningCore -Context \$Context -SourceRoot \$Context\.sourceRoot -ValidationNowUtc \$Context\.validationNowUtc/
  )
  assert.match(core, /repository-external/)
})

test('authorization manifest is revalidated and consumed at the single marker attempt', () => {
  const attempt = functionSlice(
    core,
    'Invoke-P2FixedRootProvisioningCore',
    'Invoke-P2FixedRootProvisioningProductionAttempt'
  )
  const authorization = attempt.indexOf(
    "Set-P2ProvisioningPhase $Context 'AUTHORIZATION_VALIDATED'"
  )
  const absence = attempt.indexOf("Set-P2ProvisioningPhase $Context 'TARGET_ABSENCE_VALIDATED'")
  const manifest = attempt.indexOf("Set-P2ProvisioningPhase $Context 'SOURCE_MANIFEST_REVALIDATED'")
  const marker = attempt.indexOf("Set-P2ProvisioningPhase $Context 'MARKER_CREATE_ATTEMPT'")
  const consumed = attempt.indexOf('$Context.state.authorizationConsumed=$true', marker)
  const create = attempt.indexOf(
    'Write-P2ProvisioningExecutionMarker $Context $authorizationRead',
    consumed
  )
  const root = attempt.indexOf("Set-P2ProvisioningPhase $Context 'AUTHORIZATION_ROOT_CREATE'")

  assert.ok(authorization >= 0 && absence > authorization && manifest > absence)
  assert.ok(marker > manifest && consumed > marker && create > consumed && root > create)
  assert.equal(
    (attempt.match(/Write-P2ProvisioningExecutionMarker \$Context \$authorizationRead/g) ?? [])
      .length,
    1
  )
  assert.match(core, /maximumInvocations=1/)
  for (const flag of [
    'automaticRetryAllowed',
    'manualRetryAllowed',
    'automaticCleanupAllowed',
    'receiptOnlyRecoveryAllowed',
    'stageTProbeAllowed',
    'observerAllowed',
    'p2ExecuteAllowed',
    'finalizeEvidenceAllowed',
    'destinationPublishAllowed'
  ]) {
    assert.match(core, new RegExp(flag))
  }
  assert.match(core, /FileMode\]::CreateNew/)
  assert.match(core, /BLOCKED_PARTIAL_REPROVISIONING_NO_DURABLE_MARKER/)
})

test('integer fields are validated by the JSON-converted CLR type before comparison', () => {
  const integerValidator = functionSlice(
    core,
    'Assert-P2ProvisioningExactInteger',
    'Get-P2ProvisioningArrayHash'
  )
  assert.match(integerValidator, /GetType\(\)/)
  assert.match(
    integerValidator,
    /\[byte\].*\[sbyte\].*\[int16\].*\[uint16\].*\[int32\].*\[uint32\].*\[int64\].*\[uint64\]/s
  )
  assert.doesNotMatch(integerValidator, /\[decimal\]|\[double\]|\[float\]/)
  assert.match(core, /Assert-P2ProvisioningExactInteger \$Marker\.sourceManifestEntryCount/)
  assert.match(core, /Assert-P2ProvisioningExactInteger \$Artifact\.maximumExecutions/)
  for (const jsonCase of ['"6"', '6.0', '6e0', 'true', 'null', '[6]', '{"value":6}']) {
    assert.match(core, new RegExp(jsonCase.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
  }
  assert.doesNotMatch(
    functionSlice(
      core,
      'Assert-P2ProvisioningExecutionMarkerArtifact',
      'Read-P2ProvisioningExecutionMarker'
    ),
    /\[int64\]\$Marker\.(sourceManifestEntryCount|maximumInvocations|invocationOrdinal)/
  )
  assert.doesNotMatch(
    functionSlice(
      core,
      'Assert-P2ProvisioningApprovalArtifact',
      'Publish-P2ProvisioningAtomicFile'
    ),
    /\[int64\]\$Artifact\.maximumExecutions/
  )
})

test('fixed target absence is parent-enumerated and no-follow, including dangling reparses', () => {
  const targetAbsence = functionSlice(
    core,
    'Assert-P2ProvisioningTargetAbsence',
    'Assert-P2ProvisioningFixedParentLeavesAbsent'
  )
  const leafInspection = functionSlice(
    core,
    'Assert-P2ProvisioningFixedParentLeavesAbsent',
    'Get-P2ProvisioningExecutionMarkerCanonicalObject'
  )
  assert.doesNotMatch(targetAbsence, /Test-Path/)
  assert.match(targetAbsence, /approvalPath/)
  assert.match(targetAbsence, /receiptPath/)
  assert.match(targetAbsence, /executionMarkerPath/)
  assert.match(targetAbsence, /sentinelPath/)
  assert.match(targetAbsence, /resultPath/)
  assert.match(targetAbsence, /telemetryPath/)
  assert.match(targetAbsence, /receiptTemporaryPattern/)
  assert.match(leafInspection, /Get-P2NoFollowInfo \$parent \$true/)
  assert.match(leafInspection, /Get-ChildItem -LiteralPath \$parent -Force -ErrorAction Stop/)
  assert.match(leafInspection, /Get-P1NoFollowInfo/)
  assert.match(leafInspection, /targetParentEnumeration/)
  assert.match(leafInspection, /targetLeafInspection/)
  assert.match(leafInspection, /OrdinalIgnoreCase/)
  assert.doesNotMatch(leafInspection, /-ErrorAction\s+(?:SilentlyContinue|Ignore)/)
  assert.match(core, /\$evidenceInfo=Get-P2NoFollowInfo \$Context\.evidenceRoot \$true/)
})

test('authorization validation precedes fixed-context, target, manifest, and marker phases', () => {
  const attempt = functionSlice(
    core,
    'Invoke-P2FixedRootProvisioningCore',
    'Invoke-P2FixedRootProvisioningProductionAttempt'
  )
  const authorization = attempt.indexOf(
    "Set-P2ProvisioningPhase $Context 'AUTHORIZATION_VALIDATED'"
  )
  const fixed = attempt.indexOf("Set-P2ProvisioningPhase $Context 'FIXED_CONTEXT_VALIDATED'")
  const target = attempt.indexOf("Set-P2ProvisioningPhase $Context 'TARGET_ABSENCE_VALIDATED'")
  const manifest = attempt.indexOf("Set-P2ProvisioningPhase $Context 'SOURCE_MANIFEST_REVALIDATED'")
  const marker = attempt.indexOf("Set-P2ProvisioningPhase $Context 'MARKER_CREATE_ATTEMPT'")
  assert.ok(authorization >= 0)
  assert.ok(fixed > authorization)
  assert.ok(target > fixed)
  assert.ok(manifest > target)
  assert.ok(marker > manifest)
  assert.match(core, /Assert-P2ProvisioningFixedContext \$Context \$inputs\.sourceRoot/)
})

test('reprovision approval and receipt use atomic validation, readback, and provenance correlation', () => {
  const attempt = functionSlice(
    core,
    'Invoke-P2FixedRootProvisioningCore',
    'Invoke-P2FixedRootProvisioningProductionAttempt'
  )
  const phases = [
    'APPROVAL_TEMP_WRITE',
    'APPROVAL_PUBLISH',
    'APPROVAL_READBACK',
    'APPROVAL_VALIDATE',
    'RECEIPT_TEMP_WRITE',
    'RECEIPT_BUILD',
    'RECEIPT_PUBLISH',
    'RECEIPT_READBACK',
    'RECEIPT_VALIDATE',
    'CROSS_ARTIFACT_CORRELATION',
    'COMPLETE'
  ]
  let previous = -1
  for (const phase of phases) {
    const current = attempt.indexOf("'" + phase + "'")
    assert.ok(current > previous, phase + ' must follow the prior phase')
    previous = current
  }
  assert.match(core, /Assert-P2ProvisioningApprovalArtifact/)
  assert.match(core, /Assert-P2ProvisioningReceipt/)
  assert.match(core, /Get-P2ProvisioningReceiptCanonicalBytes/)
  assert.doesNotMatch(
    core,
    /Assert-P2DiagnosticApprovalArtifact|Assert-P2DiagnosticProvisioningReceipt/
  )
  assert.match(core, /authorizationFileSha256.*authorizationCanonicalSha256/)
  assert.match(core, /\[IO\.File\]::Move\(\$temporary,\$destination\)/)
  assert.match(core, /same-directory/)
  assert.match(core, /target already exists/)
  assert.match(core, /published identity mismatch/)
  assert.doesNotMatch(
    core,
    /Invoke-P2DiagnosticProductionAttempt|Invoke-P2DiagnosticTemporaryProbe|Reserve-P2DiagnosticOneShot|Start-Process|Invoke-P2Execute|Invoke-P2FinalizeEvidence/
  )
})

test('failure telemetry protects primary failure across every secondary stage', () => {
  const attempt = functionSlice(
    core,
    'Invoke-P2FixedRootProvisioningCore',
    'Invoke-P2FixedRootProvisioningProductionAttempt'
  )
  const orderedBoundary = [
    "$secondaryFailureStage='REFRESH'",
    'Update-P2ProvisioningFailureState $Context',
    "$secondaryFailureStage='SNAPSHOT'",
    'Get-P2ProvisioningTelemetrySnapshot $Context $primaryFailure',
    "$secondaryFailureStage='SERIALIZE'",
    'ConvertTo-P2ProvisioningJsonBytes',
    "$secondaryFailureStage='WRITE'",
    'Write-P2ProvisioningFailureTelemetry $Context $serializedTelemetry'
  ]
  let previous = -1
  for (const operation of orderedBoundary) {
    const current = attempt.indexOf(operation, previous + 1)
    assert.ok(current > previous, operation + ' must be inside the ordered secondary boundary')
    previous = current
  }
  assert.ok(attempt.indexOf('$secondaryError=$_') > previous)
  for (const contract of [
    'failureStage=$secondaryFailureStage',
    'captureFailure=[ordered]@{',
    'failureSnapshot=$failureSnapshot',
    'failureState=if($null-eq$primaryFailure)',
    'retryAllowed=$false',
    'automaticCleanupAttempted=$false'
  ]) {
    assert.ok(attempt.includes(contract), contract + ' must remain in the structured result')
  }

  for (const fault of [
    'identityRefresh',
    'authorizationRootInventoryRefresh',
    'resultRootInventoryRefresh',
    'remainingObjectCapture',
    'temporaryArtifactCapture',
    'snapshotConstruction',
    'telemetrySerialize',
    'telemetryWrite',
    'telemetryFailureCapture'
  ]) {
    assert.match(core, new RegExp(fault))
  }

  for (const field of [
    'primaryFailure',
    'telemetryFailure',
    'exactPhase',
    'exactOperation',
    'invocationPosition',
    'nativeWin32ErrorCode',
    'temporaryPath',
    'temporaryNonce',
    'firstWriteReached',
    'executionMarkerCreated',
    'authorizationRootCreated',
    'resultRootCreated',
    'approvalPublished',
    'receiptPublished',
    'refreshedRootIdentities',
    'refreshedInventories',
    'remainingObjects',
    'temporaryArtifacts',
    'failureStateStatus',
    'identityRefreshCompleted',
    'authorizationRootInventoryRefreshCompleted',
    'resultRootInventoryRefreshCompleted',
    'remainingObjectCaptureCompleted',
    'temporaryArtifactCaptureCompleted',
    'refreshCompletion',
    'overallPartialState'
  ]) {
    assert.match(core, new RegExp(field))
  }
  assert.ok(core.includes('automaticCleanup=$false'))
  assert.ok(core.includes('automaticRollback=$false'))
  assert.ok(core.includes("retry='NO'"))
})

test('failure-state enumeration is terminating and completion is explicit', () => {
  const refresh = functionSlice(
    core,
    'Update-P2ProvisioningFailureState',
    'Get-P2ProvisioningTelemetrySnapshot'
  )
  const attempt = functionSlice(
    core,
    'Invoke-P2FixedRootProvisioningCore',
    'Invoke-P2FixedRootProvisioningProductionAttempt'
  )

  assert.doesNotMatch(refresh, /-ErrorAction\s+(?:SilentlyContinue|Ignore)/)
  assert.equal(
    [...refresh.matchAll(/Get-ChildItem[^\r\n]*-ErrorAction Stop/g)].length,
    4,
    'authorization, result, remaining-object, and temporary-artifact enumeration must stop'
  )
  for (const fault of [
    'authorizationRootEnumeration',
    'resultRootEnumeration',
    'remainingObjectEnumeration',
    'temporaryArtifactEnumeration'
  ]) {
    assert.match(refresh, new RegExp(fault))
  }
  assert.match(attempt, /success=\$complete;complete=\$complete/)
})
