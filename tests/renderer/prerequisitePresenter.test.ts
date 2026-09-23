import assert from 'node:assert/strict'
import test from 'node:test'
import {
  prerequisiteCompatibilityLabel,
  prerequisiteComparisonLabel,
  prerequisiteInstalledLabel,
  prerequisiteManagementSourceLabel,
  prerequisiteManagementPresentation,
  normalizePrerequisiteManagementSource,
  prerequisiteBlockerPresentation,
  prerequisiteOperationLabel,
  prerequisiteAdoptionReadinessLabel,
  prerequisiteEditionLabel,
  prerequisiteOfficialPackageStatusLabel,
  prerequisiteTargetStatusLabel,
  prerequisiteUe4ssPrerequisiteLabel,
  prerequisiteVersionValueLabel,
  palschemaAdoptionAssessmentLabel,
  ue4ssAssessmentStatusLabel,
  shouldShowUe4ssAmbiguousCandidates,
  shouldShowUe4ssCompositeCorrelation,
  ue4ssCompositeCorrelationLabel,
  canManagePalSchema,
  palSchemaManagementBlockMessage,
  parseUe4ssRuntimeModuleEvidence,
  ue4ssRuntimeEvidenceMessage
} from '../../src/renderer/src/prerequisitePresenter.ts'

test('parses bounded runtime UE4SS evidence and fails closed on malformed DTOs', () => {
  const statuses = [
    'PROCESS_NOT_RUNNING',
    'CURRENT_CANDIDATE_OBSERVED',
    'LEGACY_CANDIDATE_OBSERVED',
    'BOTH_CANDIDATES_OBSERVED',
    'OTHER_UE4SS_PATH_OBSERVED',
    'UE4SS_MODULE_NOT_OBSERVED'
  ] as const
  assert.equal(parseUe4ssRuntimeModuleEvidence({ status: 'PROCESS_NOT_RUNNING', observedProcessCount: 0 }).status, 'PROCESS_NOT_RUNNING')
  for (const status of statuses.slice(1)) {
    assert.equal(parseUe4ssRuntimeModuleEvidence({ status, observedProcessCount: 1 }).status, status)
  }
  assert.equal(parseUe4ssRuntimeModuleEvidence({ status: 'UNVERIFIABLE', observedProcessCount: null }).status, 'UNVERIFIABLE')
  assert.equal(parseUe4ssRuntimeModuleEvidence({ status: 'CURRENT_CANDIDATE_OBSERVED', observedProcessCount: 9 }).status, 'UNVERIFIABLE')
  assert.equal(parseUe4ssRuntimeModuleEvidence({ status: 'PROCESS_NOT_RUNNING', observedProcessCount: 1 }).status, 'UNVERIFIABLE')
  assert.equal(parseUe4ssRuntimeModuleEvidence({ status: 'UNKNOWN', observedProcessCount: 1 }).status, 'UNVERIFIABLE')
  assert.equal(parseUe4ssRuntimeModuleEvidence({ status: 'LEGACY_CANDIDATE_OBSERVED', observedProcessCount: 1, path: 'C:\\other' }).status, 'UNVERIFIABLE')
  assert.equal(parseUe4ssRuntimeModuleEvidence(null).status, 'UNVERIFIABLE')
  assert.match(ue4ssRuntimeEvidenceMessage('CURRENT_CANDIDATE_OBSERVED'), /観測時点/)
  assert.match(ue4ssRuntimeEvidenceMessage('PROCESS_NOT_RUNNING'), /実行中ではない/)
})

test('presents PM-12C comparison and compatibility states without mutation language', () => {
  assert.equal(prerequisiteInstalledLabel('NOT_DETECTED'), '未検出')
  assert.equal(prerequisiteInstalledLabel('DETECTED_VERSION_UNKNOWN'), '検出済み / バージョン不明')
  assert.equal(prerequisiteComparisonLabel('CURRENT'), '最新版')
  assert.equal(prerequisiteComparisonLabel('UPDATE_AVAILABLE'), '更新があります')
  assert.equal(prerequisiteComparisonLabel('LATEST_UNKNOWN'), '確認できません')
  assert.equal(prerequisiteCompatibilityLabel('COMPATIBLE'), '互換性あり')
  assert.equal(prerequisiteCompatibilityLabel('COMPATIBILITY_MISMATCH'), '互換性不一致')
  assert.equal(prerequisiteCompatibilityLabel('COMPATIBILITY_UNKNOWN'), '互換性不明')
  assert.equal(prerequisiteManagementSourceLabel('EXTERNAL_OR_UNKNOWN'), '外部 / 所有元不明')
  assert.equal(prerequisiteManagementSourceLabel('NOT_DETECTED'), '未検出')
  assert.equal(canManagePalSchema('PALGUARD_MANAGED'), true)
  assert.equal(canManagePalSchema('EXTERNAL_OR_UNKNOWN'), false)
  assert.equal(
    palSchemaManagementBlockMessage('EXTERNAL_OR_UNKNOWN'),
    'PalGuard管理外または所有元不明です。更新するにはPalGuard管理への移行が必要です。'
  )
  assert.equal(palSchemaManagementBlockMessage('PALGUARD_MANAGED'), null)
})

test('explains management authority and next action without promoting ownership', () => {
  const external = prerequisiteManagementPresentation('EXTERNAL_OR_UNKNOWN')
  assert.equal(external.label, '外部 / 所有元不明')
  assert.match(external.explanation, /インストールしたことを確認できない/)
  assert.match(external.explanation, /更新する権限はありません/)
  assert.match(external.nextAction, /変更せず/)

  const managed = prerequisiteManagementPresentation('PALGUARD_MANAGED')
  assert.match(managed.nextAction, /Preview/)
  assert.match(managed.nextAction, /実環境への適用は.*行いません/)
  assert.equal(normalizePrerequisiteManagementSource('untrusted-value'), 'EXTERNAL_OR_UNKNOWN')
})

test('turns backend blocker codes into actionable Japanese without hiding raw identifiers', () => {
  const blocker = prerequisiteBlockerPresentation('UNKNOWN_UE4SS_CONTENT')
  assert.match(blocker.reason, /公式パッケージに含まれない/)
  assert.match(blocker.nextAction, /削除・置換せず/)
  assert.match(prerequisiteBlockerPresentation('future-code').reason, /安全条件/)
  assert.equal(prerequisiteOperationLabel('REPLACE'), '置換候補')
  assert.equal(ue4ssAssessmentStatusLabel('UE4SS_MANAGEMENT_ASSESSMENT_READY'), '更新Previewを確認できます')
})

test('shows UE4SS candidate details only for an ambiguous assessment with candidates', () => {
  const candidate = {
    rootRef: 'Pal\\Binaries\\Win64\\ue4ss',
    classification: 'current UE4SS layout candidate',
    evidence: ['Pal\\Binaries\\Win64\\ue4ss\\UE4SS.dll']
  }
  assert.equal(
    shouldShowUe4ssAmbiguousCandidates({
      blockers: ['DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE'],
      ambiguousCandidates: [candidate]
    }),
    true
  )
  assert.equal(
    shouldShowUe4ssAmbiguousCandidates({
      blockers: [],
      ambiguousCandidates: [candidate]
    }),
    false
  )
  assert.equal(
    shouldShowUe4ssAmbiguousCandidates({
      blockers: ['DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE'],
      ambiguousCandidates: []
    }),
    false
  )
})

test('shows composite correlation only for the bounded ambiguous candidate pair', () => {
  const candidate = {
    rootRef: 'Pal\\Binaries\\Win64',
    classification: 'legacy UE4SS layout candidate',
    evidence: ['Pal\\Binaries\\Win64\\UE4SS.dll']
  }
  assert.equal(
    shouldShowUe4ssCompositeCorrelation({
      ambiguousCandidates: [candidate],
      compositeLayoutCorrelation: {
        status: 'CORRELATED_SAME_BUILD',
        releaseTag: '2281fa31',
        evidence: []
      }
    }),
    true
  )
  assert.equal(ue4ssCompositeCorrelationLabel('CORRELATED_SAME_BUILD'), '同じ公式UE4SS buildとの一致を確認')
  assert.equal(ue4ssCompositeCorrelationLabel('UNRESOLVED'), '確認できません')
  assert.equal(
    shouldShowUe4ssCompositeCorrelation({
      ambiguousCandidates: [candidate],
      compositeLayoutCorrelation: {
        status: 'NOT_APPLICABLE',
        releaseTag: null,
        evidence: []
      }
    }),
    false
  )
})

test('keeps prerequisite raw values out of primary labels', () => {
  assert.equal(prerequisiteVersionValueLabel(null), '確認できません')
  assert.equal(prerequisiteVersionValueLabel('UNKNOWN'), '確認できません')
  assert.equal(prerequisiteVersionValueLabel('DETECTED_VERSION_UNKNOWN'), '確認できません')
  assert.equal(prerequisiteVersionValueLabel('2281fa31'), '2281fa31')
  assert.equal(prerequisiteTargetStatusLabel('CHANGE_REQUIRED'), '必要版との差分あり')
  assert.equal(prerequisiteOfficialPackageStatusLabel('UNKNOWN'), '確認できません')
  assert.equal(prerequisiteEditionLabel('UNKNOWN'), '構成を確認できません')
  assert.equal(
    prerequisiteUe4ssPrerequisiteLabel('UE4SS_PREREQUISITE_UNKNOWN'),
    '必要版を確認できません'
  )
  assert.equal(
    prerequisiteAdoptionReadinessLabel('PALSCHEMA_ADOPTION_BLOCKED'),
    '事前条件未成立'
  )
  assert.equal(
    palschemaAdoptionAssessmentLabel('NO_EXACT_RELEASE_MATCH'),
    '管理移行: 現在はできません'
  )
})
