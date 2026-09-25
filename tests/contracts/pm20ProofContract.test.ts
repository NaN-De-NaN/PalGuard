import assert from 'node:assert/strict'
import test from 'node:test'
import {
  buildPm20RealUe4ssAuthorizationRequest,
  isPm20RealUe4ssProofPrepared,
  PM20_REAL_UE4SS_APPLY_ROOT
} from '../../src/renderer/src/pm20ProofContract'
import type { Ue4ssApplyResponse } from '../../src/renderer/src/prerequisitePresenter'

const REQUIRED_UE4SS = '2281fa31'
const ARCHIVE_SHA256 =
  'f7543d57f8fdf5eab3731ac52121e6e7ff142fb3bfa17156e931037d0e44875b'
const ADD_TARGETS = ['ue4ss\\UE4SS.dll', 'ue4ss\\UE4SS_SDK_Backends\\UE4SS.json']
const REPLACE_TARGETS = ['dwmapi.dll', 'ue4ss\\MemberVariableLayout.ini']

function preparedResponse(): Ue4ssApplyResponse {
  const operations = [
    {
      action: 'REPLACE' as const,
      relativePath: 'dwmapi.dll',
      currentSha256: '1'.repeat(64),
      targetSha256: '2'.repeat(64)
    },
    {
      action: 'REPLACE' as const,
      relativePath: 'ue4ss\\MemberVariableLayout.ini',
      currentSha256: '3'.repeat(64),
      targetSha256: '4'.repeat(64)
    },
    {
      action: 'ADD' as const,
      relativePath: 'ue4ss\\UE4SS.dll',
      currentSha256: null,
      targetSha256: '5'.repeat(64)
    },
    {
      action: 'ADD' as const,
      relativePath: 'ue4ss\\UE4SS_SDK_Backends\\UE4SS.json',
      currentSha256: null,
      targetSha256: '6'.repeat(64)
    }
  ]
  const freshAssessment = {
    schema: 'palguard.pm12g.ue4ss-management-assessment.v1',
    installed: {
      state: 'VERSION_KNOWN' as const,
      version: REQUIRED_UE4SS,
      evidence: []
    },
    targetRequiredUe4ss: REQUIRED_UE4SS,
    targetStatus: 'MATCH' as const,
    officialPackage: {
      status: 'VERIFIED' as const,
      repository: 'Okaetsu/RE-UE4SS',
      releaseId: 3,
      tag: REQUIRED_UE4SS,
      assetId: 4,
      assetName: 'UE4SS-Palworld.zip',
      officialDigest: null,
      archiveSha256: ARCHIVE_SHA256,
      namespace: 'UE4SS runtime archive',
      members: [],
      error: null
    },
    packageIdentity: {
      status: 'MATCH' as const,
      members: [],
      manifestIssues: [],
      evidenceIssues: [],
      placementQualification: null
    },
    managementSource: 'EXTERNAL_OR_UNKNOWN' as const,
    files: [],
    ambiguousCandidates: [],
    compositeLayoutCorrelation: {
      status: 'NOT_APPLICABLE' as const,
      releaseTag: null,
      legacyCoreQualification: {
        relativePath: 'UE4SS.dll',
        status: 'UNVERIFIABLE' as const,
        comparisonTargetTag: null
      },
      evidence: []
    },
    protectedContentCount: 0,
    unknownContentCount: 0,
    assessment: 'UE4SS_MANAGEMENT_ASSESSMENT_READY',
    blockers: [],
    applyAuthority: 'NOT_GRANTED',
    ownership: 'NOT_GRANTED',
    realEnvironmentWrites: 0
  }
  const plan = {
    schema: 'palguard.pm12h.ue4ss-update-plan.v1',
    selectedPalSchemaRelease: {
      releaseId: 1,
      tag: '0.6.71',
      requiredUe4ss: REQUIRED_UE4SS,
      assetId: 2,
      assetName: 'PalSchema_0.6.71.zip'
    },
    targetUe4ss: {
      releaseId: 3,
      tag: REQUIRED_UE4SS,
      assetId: 4,
      assetName: 'UE4SS-Palworld.zip',
      archiveSha256: ARCHIVE_SHA256,
      members: []
    },
    currentUe4ss: {
      rootRef: 'pal\\binaries\\win64\\ue4ss',
      installed: freshAssessment.installed,
      managementSource: 'EXTERNAL_OR_UNKNOWN',
      observedFileCount: 4
    },
    rootRef: PM20_REAL_UE4SS_APPLY_ROOT,
    rootIdentity: 'fresh-root-identity',
    planStatus: 'UE4SS_UPDATE_PLAN_READY' as const,
    operations,
    affectedTargets: [...ADD_TARGETS, ...REPLACE_TARGETS],
    backupCandidateRefs: REPLACE_TARGETS,
    protectedRefs: [],
    unknownRefs: [],
    expectedPostState: [],
    blockers: [],
    freshAssessment,
    applyAuthority: 'NOT_GRANTED',
    ownership: 'NOT_GRANTED',
    approvalTokenGenerated: false,
    transactionStarted: false,
    realEnvironmentWrites: 0
  }
  return {
    status: 'prepared',
    operationId: 'pm20-proof-operation',
    approvalRequired: true,
    approvalDigest: 'pm20-proof-approval',
    rootIdentity: 'fresh-root-identity',
    targetRelease: REQUIRED_UE4SS,
    targetAsset: 'UE4SS-Palworld.zip',
    targetArchiveSha256: ARCHIVE_SHA256,
    addTargets: ADD_TARGETS,
    replaceTargets: REPLACE_TARGETS,
    backupTargets: REPLACE_TARGETS,
    protectedRefs: [],
    unknownRefs: [],
    expectedPostState: [],
    plan,
    blockers: []
  }
}

function withFreshAssessment(
  response: Ue4ssApplyResponse,
  freshAssessment: NonNullable<Ue4ssApplyResponse['plan']>['freshAssessment']
): Ue4ssApplyResponse {
  if (response.plan === null) throw new Error('test response plan is required')
  return { ...response, plan: { ...response.plan, freshAssessment } }
}

function exactPretransitionResponse(): Ue4ssApplyResponse {
  const response = preparedResponse()
  if (response.plan === null) throw new Error('test response plan is required')
  return withFreshAssessment(response, {
    ...response.plan.freshAssessment,
    installed: {
      state: 'DETECTED_VERSION_UNKNOWN',
      version: null,
      evidence: ['bounded pre-transition evidence']
    },
    targetStatus: 'UNKNOWN',
    assessment: 'UNKNOWN',
    blockers: [
      'INSTALLED_UE4SS_VERSION_UNKNOWN',
      'UE4SS_TARGET_COMPARISON_UNKNOWN'
    ]
  })
}

test('keeps normal READY proof eligibility unchanged', () => {
  const response = preparedResponse()
  assert.equal(isPm20RealUe4ssProofPrepared(PM20_REAL_UE4SS_APPLY_ROOT, response), true)
  assert.deepEqual(buildPm20RealUe4ssAuthorizationRequest(PM20_REAL_UE4SS_APPLY_ROOT, response), {
    authorization: 'GO_PM20_REAL_UE4SS_APPLY_PROOF',
    candidateRoot: PM20_REAL_UE4SS_APPLY_ROOT,
    operationId: 'pm20-proof-operation',
    approvalDigest: 'pm20-proof-approval'
  })
})

test('accepts only the exact bounded pre-transition blocker pair', () => {
  const response = exactPretransitionResponse()
  assert.equal(isPm20RealUe4ssProofPrepared(PM20_REAL_UE4SS_APPLY_ROOT, response), true)

  const extraBlocker = withFreshAssessment(response, {
    ...response.plan!.freshAssessment,
    blockers: [
      'INSTALLED_UE4SS_VERSION_UNKNOWN',
      'UE4SS_TARGET_COMPARISON_UNKNOWN',
      'UNKNOWN_UE4SS_CONTENT'
    ]
  })
  assert.equal(isPm20RealUe4ssProofPrepared(PM20_REAL_UE4SS_APPLY_ROOT, extraBlocker), false)

  const wrongState = withFreshAssessment(response, {
    ...response.plan!.freshAssessment,
    targetStatus: 'MATCH',
    assessment: 'UNKNOWN'
  })
  assert.equal(isPm20RealUe4ssProofPrepared(PM20_REAL_UE4SS_APPLY_ROOT, wrongState), false)

  const unknownFile = withFreshAssessment(response, {
    ...response.plan!.freshAssessment,
    files: [
      {
        relativePath: 'ue4ss\\external.dll',
        classification: 'unknown/external content',
        packageMember: null,
        evidence: 'untrusted'
      }
    ]
  })
  assert.equal(isPm20RealUe4ssProofPrepared(PM20_REAL_UE4SS_APPLY_ROOT, unknownFile), false)
})
