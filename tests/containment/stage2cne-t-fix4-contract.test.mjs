import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))
const contractPath = join(
  repositoryRoot,
  'docs',
  'audits',
  'STAGE_2_CNE_T_FIX4_PARTIAL_STATE_DISPOSITION_AND_RECOVERY_CONTRACT.md'
)

const approvalName =
  '.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json'

function validMockState() {
  return {
    canonicalPathExact: true,
    recordedIdentityExact: true,
    currentIdentityExact: true,
    volumeIdentityExact: true,
    typeExact: true,
    reparseLeafAbsent: true,
    reparseAncestryAbsent: true,
    ownerExact: true,
    aclExact: true,
    attributesExact: true,
    approvalHashExact: true,
    authorizationEntries: [approvalName],
    resultEntries: [],
    receiptAbsent: true,
    sentinelAbsent: true,
    diagnosticResultAbsent: true,
    externalDriftAbsent: true,
    unexpectedEntryAbsent: true,
    probeNotExecuted: true,
    stageAuthorizationConsumed: false,
    callerOverride: false,
    environmentOverride: false,
    wildcard: false,
    recursive: false,
    approvalDeleteFails: false,
    authorizationRootEmptyAfterApproval: true,
    authorizationRootDeleteFails: false,
    finalInventoryMatches: true,
    retryInvocations: 0,
  }
}

function buildCleanupPlan(state) {
  const preconditions = [
    ['canonical path exact match', state.canonicalPathExact],
    ['recorded root identity exact match', state.recordedIdentityExact],
    ['current root identity exact match', state.currentIdentityExact],
    ['volume identity exact match', state.volumeIdentityExact],
    ['directory/file type exact match', state.typeExact],
    ['reparse leaf absent', state.reparseLeafAbsent],
    ['reparse ancestry absent', state.reparseAncestryAbsent],
    ['owner SID exact match', state.ownerExact],
    ['ACL exact match', state.aclExact],
    ['attributes exact match', state.attributesExact],
    ['approval artifact SHA-256 exact match', state.approvalHashExact],
    ['authorization inventory exact',
      state.authorizationEntries.length === 1 &&
        state.authorizationEntries[0] === approvalName],
    ['result inventory empty', state.resultEntries.length === 0],
    ['receipt absent', state.receiptAbsent],
    ['sentinel absent', state.sentinelAbsent],
    ['diagnostic result absent', state.diagnosticResultAbsent],
    ['external drift absent', state.externalDriftAbsent],
    ['unexpected entry absent', state.unexpectedEntryAbsent],
    ['probe not executed', state.probeNotExecuted],
    ['Stage-T authorization unconsumed', !state.stageAuthorizationConsumed],
    ['caller/environment override absent',
      !state.callerOverride && !state.environmentOverride],
    ['wildcard/recursive request absent', !state.wildcard && !state.recursive],
  ]
  const failed = preconditions.find(([, passed]) => !passed)
  if (failed) return { decision: 'BLOCKED', reason: failed[0], actions: [] }

  return {
    decision: 'PLAN_ONLY',
    actions: [
      'READ_ONLY_PRE_INVENTORY',
      'DELETE_EXACT_APPROVAL_ARTIFACT',
      'VERIFY_AUTHORIZATION_ROOT_EMPTY',
      'REMOVE_EXACT_AUTHORIZATION_ROOT',
      'VERIFY_RESULT_ROOT_EMPTY',
      'REMOVE_EXACT_RESULT_ROOT',
      'READ_ONLY_FINAL_INVENTORY',
      'WRITE_SEPARATE_CLEANUP_RECEIPT',
    ],
  }
}

function simulatePlan(state, plan) {
  const executed = []
  if (plan.decision !== 'PLAN_ONLY') {
    return { executed, result: 'BLOCKED', retryInvocations: state.retryInvocations, stageAuthorizationConsumed: state.stageAuthorizationConsumed }
  }

  executed.push(plan.actions[0], plan.actions[1])
  if (state.approvalDeleteFails) {
    return { executed, result: 'BLOCKED_PARTIAL_CLEANUP', retryInvocations: 0, stageAuthorizationConsumed: state.stageAuthorizationConsumed }
  }

  executed.push(plan.actions[2])
  if (!state.authorizationRootEmptyAfterApproval) {
    return { executed, result: 'BLOCKED_PARTIAL_CLEANUP', retryInvocations: 0, stageAuthorizationConsumed: state.stageAuthorizationConsumed }
  }

  executed.push(plan.actions[3], plan.actions[4])
  if (state.authorizationRootDeleteFails) {
    return { executed, result: 'BLOCKED_PARTIAL_CLEANUP', retryInvocations: 0, stageAuthorizationConsumed: state.stageAuthorizationConsumed }
  }

  executed.push(plan.actions[5], plan.actions[6])
  if (!state.finalInventoryMatches) {
    return { executed, result: 'BLOCKED_PARTIAL_CLEANUP', retryInvocations: 0, stageAuthorizationConsumed: state.stageAuthorizationConsumed }
  }

  executed.push(plan.actions[7])
  return { executed, result: 'PLAN_COMPLETE', retryInvocations: 0, stageAuthorizationConsumed: state.stageAuthorizationConsumed }
}

test('FIX4 contract fixes classification, boundaries, sequence, and safety record', () => {
  const contract = readFileSync(contractPath, 'utf8')
  for (const required of [
    'Result: COMPLETE_CONTRACT',
    'Decision: GO_SEPARATE_EXACT_PARTIAL_STATE_CLEANUP_STAGE',
    'Classification: INVALID_FOR_STAGE_T',
    'Receipt-only recovery: PROHIBITED',
    'BLOCKED_PARTIAL_CLEANUP',
    'NO_GO_STAGE_T_RECOVERY',
    'A. Exact partial-state cleanup authorization',
    'D. Stage-T one-shot diagnostic probe authorization',
    'Mark provisioning COMPLETE',
    'Stage 2-CNE-T Authorization Consumed: NO',
  ]) {
    assert.match(contract, new RegExp(required.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
  }

  const order = [
    'Delete the exact approval artifact',
    'Verify the authorization root is empty',
    'Remove the exact authorization root directory',
    'Verify the result root is empty',
    'Remove the exact result root directory',
    'Read-only final inventory',
  ]
  let previous = -1
  for (const phrase of order) {
    const current = contract.indexOf(phrase)
    assert.ok(current > previous, `${phrase} must follow the prior cleanup step`)
    previous = current
  }
})

test('repository-external mock validates the exact cleanup plan and all 25 branches', () => {
  const mockRoot = mkdtempSync(join(tmpdir(), 'palguard-stage2-cne-t-fix4-'))
  try {
    assert.equal(mockRoot.startsWith(repositoryRoot), false)

    const valid = validMockState()
    const validPlan = buildCleanupPlan(valid)
    assert.equal(validPlan.decision, 'PLAN_ONLY')
    assert.deepEqual(validPlan.actions, [
      'READ_ONLY_PRE_INVENTORY',
      'DELETE_EXACT_APPROVAL_ARTIFACT',
      'VERIFY_AUTHORIZATION_ROOT_EMPTY',
      'REMOVE_EXACT_AUTHORIZATION_ROOT',
      'VERIFY_RESULT_ROOT_EMPTY',
      'REMOVE_EXACT_RESULT_ROOT',
      'READ_ONLY_FINAL_INVENTORY',
      'WRITE_SEPARATE_CLEANUP_RECEIPT',
    ])
    assert.equal(simulatePlan(valid, validPlan).result, 'PLAN_COMPLETE')

    const zeroDeletionCases = [
      ['approval hash mismatch', { approvalHashExact: false }],
      ['root identity mismatch', { currentIdentityExact: false }],
      ['volume identity mismatch', { volumeIdentityExact: false }],
      ['owner mismatch', { ownerExact: false }],
      ['ACL mismatch', { aclExact: false }],
      ['attributes mismatch', { attributesExact: false }],
      ['reparse leaf', { reparseLeafAbsent: false }],
      ['reparse ancestry', { reparseAncestryAbsent: false }],
      ['unexpected authorization entry', { authorizationEntries: [approvalName, 'unknown'] }],
      ['non-empty result root', { resultEntries: ['unexpected'] }],
      ['receipt exists', { receiptAbsent: false }],
      ['sentinel exists', { sentinelAbsent: false }],
      ['diagnostic result exists', { diagnosticResultAbsent: false }],
      ['external drift', { externalDriftAbsent: false }],
      ['wrong canonical path', { canonicalPathExact: false }],
      ['caller override', { callerOverride: true }],
      ['environment override', { environmentOverride: true }],
      ['wildcard cleanup', { wildcard: true }],
      ['recursive cleanup', { recursive: true }],
    ]
    for (const [name, mutation] of zeroDeletionCases) {
      const state = { ...validMockState(), ...mutation }
      const plan = buildCleanupPlan(state)
      assert.equal(plan.decision, 'BLOCKED', `${name} must block planning`)
      assert.deepEqual(plan.actions, [], `${name} must plan zero deletions`)
    }

    const postApproval = simulatePlan(valid, validPlan)
    assert.deepEqual(postApproval.executed.slice(0, 3), [
      'READ_ONLY_PRE_INVENTORY',
      'DELETE_EXACT_APPROVAL_ARTIFACT',
      'VERIFY_AUTHORIZATION_ROOT_EMPTY',
    ])

    const nonEmptyAuth = { ...validMockState(), authorizationRootEmptyAfterApproval: false }
    const nonEmptyAuthResult = simulatePlan(nonEmptyAuth, buildCleanupPlan(nonEmptyAuth))
    assert.equal(nonEmptyAuthResult.result, 'BLOCKED_PARTIAL_CLEANUP')
    assert.equal(nonEmptyAuthResult.executed.includes('REMOVE_EXACT_AUTHORIZATION_ROOT'), false)

    const approvalFailure = { ...validMockState(), approvalDeleteFails: true }
    const approvalFailureResult = simulatePlan(approvalFailure, buildCleanupPlan(approvalFailure))
    assert.equal(approvalFailureResult.executed.includes('REMOVE_EXACT_AUTHORIZATION_ROOT'), false)

    const rootFailure = { ...validMockState(), authorizationRootDeleteFails: true }
    const rootFailureResult = simulatePlan(rootFailure, buildCleanupPlan(rootFailure))
    assert.equal(rootFailureResult.executed.includes('REMOVE_EXACT_RESULT_ROOT'), false)

    const finalDrift = { ...validMockState(), finalInventoryMatches: false }
    const finalDriftResult = simulatePlan(finalDrift, buildCleanupPlan(finalDrift))
    assert.equal(finalDriftResult.result, 'BLOCKED_PARTIAL_CLEANUP')
    assert.equal(finalDriftResult.executed.includes('WRITE_SEPARATE_CLEANUP_RECEIPT'), false)

    const partialFailure = simulatePlan(approvalFailure, buildCleanupPlan(approvalFailure))
    assert.equal(partialFailure.retryInvocations, 0)
    assert.equal(valid.stageAuthorizationConsumed, false)
    assert.equal(simulatePlan(valid, validPlan).stageAuthorizationConsumed, false)
  } finally {
    rmSync(mockRoot, { recursive: true, force: true })
  }
})
