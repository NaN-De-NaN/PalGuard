import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))
const labRoot = join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'lab')
const wrapper = readFileSync(join(labRoot, 'Invoke-P2OfflineProvisioner.ps1'), 'utf8')
const core = readFileSync(join(labRoot, 'Invoke-P2ProvisioningCore.ps1'), 'utf8')

test('offline provisioner wrapper runs production-path SelfTest in a child scope', () => {
  assert.match(wrapper, /\$ProvisionerMode='SelfTest'/)
  assert.doesNotMatch(wrapper, /\$Mode\s*=/)
  assert.match(wrapper, /Invoke-P0SyntheticLab\.ps1/)
  assert.match(wrapper, /-Mode ProvisioningSelfTest -Phase P2/)
  assert.doesNotMatch(wrapper, /function ConvertTo-P2ProvisioningCollection/)
})

test('function-only private core owns shared production and mock contract logic', () => {
  assert.match(core, /function ConvertTo-P2ProvisioningCollection/)
  assert.match(core, /function Invoke-P2FixedRootProvisioningCore/)
  assert.match(core, /function Invoke-P2FixedRootProvisioningProductionAttempt/)
  assert.match(core, /function Invoke-P2FixedRootProvisioningSelfTest/)
  assert.match(core, /repository-external/)
  assert.match(core, /@\(Get-P2DiagnosticRootInventory/)
  assert.doesNotMatch(core, /^param\(/m)
  assert.doesNotMatch(core, /if\(\$MyInvocation\.InvocationName/)
})

test('FIX1 regression fields remain covered by repaired failure telemetry', () => {
  for (const field of [
    'primaryFailure',
    'telemetryFailure',
    'exactPhase',
    'exactOperation',
    'exceptionType',
    'exceptionMessage',
    'powershellScriptStackTrace',
    'invocationPosition',
    'nativeWin32ErrorCode',
    'temporaryPath',
    'temporaryNonce',
    'firstWriteReached',
    'approvalPublished',
    'receiptPublished',
    'receiptReadbackCompleted',
    'crossCorrelationCompleted',
    'completionRecorded',
    'refreshedRootIdentities',
    'refreshedInventories',
    'inventoryHashes',
    'remainingObjects',
    'failureState',
    'refreshCompletion',
    'identityRefreshCompleted',
    'authorizationRootInventoryRefreshCompleted',
    'resultRootInventoryRefreshCompleted',
    'remainingObjectCaptureCompleted',
    'temporaryArtifactCaptureCompleted',
    'overallPartialState'
  ]) {
    assert.match(core, new RegExp(field))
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
  assert.match(core, /automaticCleanup=\$false/)
  assert.match(core, /automaticRollback=\$false/)
  assert.match(core, /stageAuthorizationConsumed=\$false/)
  assert.match(core, /success=\$complete;complete=\$complete/)
})
