export type PrerequisiteInstalledState =
  | 'NOT_DETECTED'
  | 'DETECTED_VERSION_UNKNOWN'
  | 'VERSION_KNOWN'

export type PrerequisiteComparisonStatus =
  | 'CURRENT'
  | 'UPDATE_AVAILABLE'
  | 'VERSION_UNKNOWN'
  | 'LATEST_UNKNOWN'

export type PrerequisiteCompatibilityStatus =
  | 'COMPATIBLE'
  | 'COMPATIBILITY_MISMATCH'
  | 'COMPATIBILITY_UNKNOWN'

export type PrerequisiteManagementSource =
  | 'PALGUARD_MANAGED'
  | 'STEAM_WORKSHOP'
  | 'EXTERNAL_OR_UNKNOWN'
  | 'MANAGED_STATE_INVALID'
  | 'NOT_DETECTED'

export type Ue4ssRuntimeEvidenceStatus =
  | 'PROCESS_NOT_RUNNING'
  | 'CURRENT_CANDIDATE_OBSERVED'
  | 'LEGACY_CANDIDATE_OBSERVED'
  | 'BOTH_CANDIDATES_OBSERVED'
  | 'OTHER_UE4SS_PATH_OBSERVED'
  | 'UE4SS_MODULE_NOT_OBSERVED'
  | 'UNVERIFIABLE'

export interface Ue4ssRuntimeModuleEvidence {
  readonly status: Ue4ssRuntimeEvidenceStatus
  readonly observedProcessCount: number | null
}

const unverifiableUe4ssRuntimeEvidence: Ue4ssRuntimeModuleEvidence = {
  status: 'UNVERIFIABLE',
  observedProcessCount: null
}

function isUe4ssRuntimeEvidenceStatus(value: unknown): value is Ue4ssRuntimeEvidenceStatus {
  return (
    value === 'PROCESS_NOT_RUNNING' ||
    value === 'CURRENT_CANDIDATE_OBSERVED' ||
    value === 'LEGACY_CANDIDATE_OBSERVED' ||
    value === 'BOTH_CANDIDATES_OBSERVED' ||
    value === 'OTHER_UE4SS_PATH_OBSERVED' ||
    value === 'UE4SS_MODULE_NOT_OBSERVED' ||
    value === 'UNVERIFIABLE'
  )
}

export function parseUe4ssRuntimeModuleEvidence(value: unknown): Ue4ssRuntimeModuleEvidence {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    return unverifiableUe4ssRuntimeEvidence
  }
  if (
    Object.keys(value).length !== 2 ||
    !('status' in value) ||
    !('observedProcessCount' in value) ||
    !Object.prototype.hasOwnProperty.call(value, 'status') ||
    !Object.prototype.hasOwnProperty.call(value, 'observedProcessCount') ||
    !isUe4ssRuntimeEvidenceStatus(value.status)
  ) {
    return unverifiableUe4ssRuntimeEvidence
  }
  const status = value.status
  const processCount = value.observedProcessCount
  if (
    processCount !== null &&
    (typeof processCount !== 'number' || !Number.isInteger(processCount) || processCount < 0 || processCount > 8)
  ) {
    return unverifiableUe4ssRuntimeEvidence
  }
  if (status === 'UNVERIFIABLE') {
    return { status, observedProcessCount: typeof processCount === 'number' ? processCount : null }
  }
  if (status === 'PROCESS_NOT_RUNNING' && processCount === 0) return { status, observedProcessCount: 0 }
  if (
    status !== 'PROCESS_NOT_RUNNING' &&
    typeof processCount === 'number' &&
    processCount > 0
  ) {
    return { status, observedProcessCount: processCount }
  }
  return unverifiableUe4ssRuntimeEvidence
}

export function ue4ssRuntimeEvidenceMessage(status: Ue4ssRuntimeEvidenceStatus): string {
  const messages: Readonly<Record<Ue4ssRuntimeEvidenceStatus, string>> = {
    PROCESS_NOT_RUNNING: 'Palworldが実行中ではないためruntime module evidenceはありません。',
    CURRENT_CANDIDATE_OBSERVED:
      '観測時点で、実行中のPalworld processからcurrent candidate pathのUE4SS.dllがmoduleとして観測されました。',
    LEGACY_CANDIDATE_OBSERVED:
      '観測時点で、実行中のPalworld processからlegacy candidate pathのUE4SS.dllがmoduleとして観測されました。',
    BOTH_CANDIDATES_OBSERVED:
      '観測時点で、2つのcandidate pathのUE4SS.dllがmoduleとして観測されました。',
    OTHER_UE4SS_PATH_OBSERVED:
      'UE4SS.dllは観測されましたが、選択中rootの2つのcandidate pathとは一致しませんでした。',
    UE4SS_MODULE_NOT_OBSERVED:
      'Palworld processは観測されましたが、UE4SS.dll moduleは観測されませんでした。',
    UNVERIFIABLE: 'runtime module evidenceを安全に確認できませんでした。'
  }
  return messages[status]
}

export interface PrerequisiteManagementPresentation {
  readonly label: string
  readonly explanation: string
  readonly nextAction: string
}

export interface PrerequisiteVersionReport {
  readonly status: string
  readonly writeCapability: string
  readonly checkedAtUtc: string
  readonly items: readonly PrerequisiteVersionStatus[]
  readonly diagnostics: readonly string[]
}

export interface Ue4ssManagementAssessment {
  readonly schema: string
  readonly installed: {
    readonly state: PrerequisiteInstalledState
    readonly version: string | null
    readonly evidence: readonly string[]
  }
  readonly targetRequiredUe4ss: string | null
  readonly targetStatus: 'MATCH' | 'CHANGE_REQUIRED' | 'UNKNOWN'
  readonly officialPackage: {
    readonly status: 'VERIFIED' | 'UNKNOWN'
    readonly repository: string
    readonly releaseId: number | null
    readonly tag: string | null
    readonly assetId: number | null
    readonly assetName: string | null
    readonly officialDigest: string | null
    readonly archiveSha256: string | null
    readonly namespace: string
    readonly members: readonly {
      readonly relativePath: string
      readonly entryType: string
      readonly uncompressedSize: number
      readonly sha256: string
    }[]
    readonly error: string | null
  }
  readonly packageIdentity: {
    readonly status: 'MATCH' | 'MISMATCH' | 'UNVERIFIABLE'
    readonly members: readonly {
      readonly relativePath: string
      readonly status: string
    }[]
    readonly manifestIssues: readonly {
      readonly relativePath: string
      readonly status: string
    }[]
    readonly evidenceIssues: readonly string[]
    readonly placementQualification: {
      readonly relativePath: string
      readonly currentPlacement: string
      readonly legacyPlacement: string
      readonly functionalRole: string
      readonly sdkGeneratorMeaning: string
      readonly loaderRuntimeImpact: string
    } | null
  }
  readonly managementSource: PrerequisiteManagementSource
  readonly files: readonly {
    readonly relativePath: string
    readonly classification:
      | 'official-package evidence'
      | 'protected mutable/user content'
      | 'unknown/external content'
    readonly packageMember: string | null
    readonly evidence: string
  }[]
  readonly ambiguousCandidates: readonly {
    readonly rootRef: string
    readonly classification: string
    readonly evidence: readonly string[]
  }[]
  readonly compositeLayoutCorrelation: {
    readonly status: 'NOT_APPLICABLE' | 'UNRESOLVED' | 'CORRELATED_SAME_BUILD'
    readonly releaseTag: string | null
    readonly legacyCoreQualification: {
      readonly relativePath: string
      readonly status:
        | 'MATCH_OFFICIAL_CORE'
        | 'SIZE_MISMATCH_OFFICIAL_CORE'
        | 'DIGEST_MISMATCH_OFFICIAL_CORE'
        | 'READ_FAILED'
        | 'UNVERIFIABLE'
      readonly comparisonTargetTag: string | null
    }
    readonly evidence: readonly string[]
  }
  readonly protectedContentCount: number
  readonly unknownContentCount: number
  readonly assessment: string
  readonly blockers: readonly string[]
  readonly applyAuthority: string
  readonly ownership: string
  readonly realEnvironmentWrites: number
}

export function shouldShowUe4ssAmbiguousCandidates(
  assessment: Pick<Ue4ssManagementAssessment, 'blockers' | 'ambiguousCandidates'>
): boolean {
  return (
    assessment.blockers.includes('DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE') &&
    assessment.ambiguousCandidates.length > 0
  )
}

export function shouldShowUe4ssCompositeCorrelation(
  assessment: Pick<Ue4ssManagementAssessment, 'ambiguousCandidates' | 'compositeLayoutCorrelation'>
): boolean {
  return (
    assessment.ambiguousCandidates.length > 0 &&
    assessment.compositeLayoutCorrelation.status !== 'NOT_APPLICABLE'
  )
}

export function ue4ssCompositeCorrelationLabel(
  status: Ue4ssManagementAssessment['compositeLayoutCorrelation']['status']
): string {
  return status === 'CORRELATED_SAME_BUILD'
    ? '同じ公式UE4SS buildとの一致を確認'
    : '確認できません'
}

export type Ue4ssUpdatePlanStatus =
  | 'UE4SS_UPDATE_PLAN_READY'
  | 'UE4SS_UPDATE_PLAN_NO_CHANGE'
  | 'UE4SS_UPDATE_PLAN_BLOCKED'

export interface Ue4ssUpdatePlan {
  readonly schema: string
  readonly selectedPalSchemaRelease: {
    readonly releaseId: number
    readonly tag: string
    readonly requiredUe4ss: string
    readonly assetId: number
    readonly assetName: string
  } | null
  readonly targetUe4ss: {
    readonly releaseId: number | null
    readonly tag: string | null
    readonly assetId: number | null
    readonly assetName: string | null
    readonly archiveSha256: string | null
    readonly members: readonly {
      readonly relativePath: string
      readonly entryType: string
      readonly uncompressedSize: number
      readonly sha256: string
    }[]
  }
  readonly currentUe4ss: {
    readonly rootRef: string
    readonly installed: Ue4ssManagementAssessment['installed']
    readonly managementSource: string
    readonly observedFileCount: number
  }
  readonly rootRef: string
  readonly rootIdentity: string | null
  readonly planStatus: Ue4ssUpdatePlanStatus
  readonly operations: readonly {
    readonly action:
      | 'KEEP'
      | 'ADD'
      | 'REPLACE'
      | 'PRESERVE_PROTECTED'
      | 'PRESERVE_UNKNOWN'
    readonly relativePath: string
    readonly currentSha256: string | null
    readonly targetSha256: string | null
  }[]
  readonly affectedTargets: readonly string[]
  readonly backupCandidateRefs: readonly string[]
  readonly protectedRefs: readonly string[]
  readonly unknownRefs: readonly string[]
  readonly expectedPostState: readonly {
    readonly relativePath: string
    readonly state: string
    readonly sha256: string | null
  }[]
  readonly blockers: readonly string[]
  readonly freshAssessment: Ue4ssManagementAssessment
  readonly applyAuthority: string
  readonly ownership: string
  readonly approvalTokenGenerated: boolean
  readonly transactionStarted: boolean
  readonly realEnvironmentWrites: number
}

export interface Ue4ssApplyResponse {
  readonly status: string
  readonly operationId: string | null
  readonly approvalRequired: boolean
  readonly approvalDigest: string | null
  readonly rootIdentity: string | null
  readonly targetRelease: string | null
  readonly targetAsset: string | null
  readonly targetArchiveSha256: string | null
  readonly addTargets: readonly string[]
  readonly replaceTargets: readonly string[]
  readonly backupTargets: readonly string[]
  readonly protectedRefs: readonly string[]
  readonly unknownRefs: readonly string[]
  readonly expectedPostState: readonly {
    readonly relativePath: string
    readonly state: string
    readonly sha256: string | null
  }[]
  readonly plan: Ue4ssUpdatePlan | null
  readonly blockers: readonly string[]
}

export function ue4ssUpdatePlanStatusLabel(status: Ue4ssUpdatePlanStatus): string {
  const labels: Readonly<Record<Ue4ssUpdatePlanStatus, string>> = {
    UE4SS_UPDATE_PLAN_READY: '確認可能な更新Preview',
    UE4SS_UPDATE_PLAN_NO_CHANGE: '変更不要',
    UE4SS_UPDATE_PLAN_BLOCKED: '安全条件未成立（ブロック）'
  }
  return labels[status]
}

export function ue4ssAssessmentStatusLabel(status: string): string {
  const labels: Readonly<Record<string, string>> = {
    UE4SS_MANAGEMENT_ASSESSMENT_READY: '更新Previewを確認できます',
    UNKNOWN: '状態を確認できません',
    BLOCKED: '更新条件未成立',
    PALSCHEMA_ADOPTION_BLOCKED: '現在はPalGuard管理へ移行できません'
  }
  return labels[status] ?? '更新条件を確認できません'
}

export function prerequisiteVersionValueLabel(value: string | null): string {
  if (
    value === null ||
    value === 'UNKNOWN' ||
    value === 'VERSION_UNKNOWN' ||
    value === 'DETECTED_VERSION_UNKNOWN'
  ) {
    return '確認できません'
  }
  return value
}

export function prerequisiteTargetStatusLabel(status: Ue4ssManagementAssessment['targetStatus']): string {
  const labels: Readonly<Record<Ue4ssManagementAssessment['targetStatus'], string>> = {
    MATCH: '必要版と一致',
    CHANGE_REQUIRED: '必要版との差分あり',
    UNKNOWN: '比較できません'
  }
  return labels[status]
}

export function prerequisiteOfficialPackageStatusLabel(
  status: Ue4ssManagementAssessment['officialPackage']['status']
): string {
  return status === 'VERIFIED' ? '検証済み' : '確認できません'
}

export interface PrerequisiteVersionStatus {
  readonly component: string
  readonly managementSource: PrerequisiteManagementSource
  readonly installed: {
    readonly state: PrerequisiteInstalledState
    readonly version: string | null
    readonly evidence: readonly string[]
  }
  readonly upstream: {
    readonly status: 'AVAILABLE' | 'UNKNOWN'
    readonly releaseId: number | null
    readonly tag: string | null
    readonly name: string | null
    readonly publishedAt: string | null
    readonly runtimeAsset: { readonly name: string; readonly size: number } | null
    readonly releaseCatalog: readonly PalSchemaReleaseEvidence[]
    readonly error: string | null
  }
  readonly comparisonStatus: PrerequisiteComparisonStatus
  readonly compatibilityStatus: PrerequisiteCompatibilityStatus
  readonly requiredUe4ss: string | null
  readonly evidence: readonly string[]
}

export interface PalSchemaReleaseEvidence {
  readonly repository: string
  readonly releaseId: number
  readonly tag: string
  readonly requiredUe4ss: string | null
  readonly publishedAt: string | null
  readonly draft: boolean
  readonly prerelease: boolean
  readonly asset: {
    readonly assetId: number
    readonly name: string
    readonly size: number
    readonly digest: string | null
    readonly downloadUrl: string
  } | null
}

export type PalSchemaAdoptionStatus =
  | 'ADOPTABLE_EXACT_MATCH'
  | 'NO_EXACT_RELEASE_MATCH'
  | 'AMBIGUOUS_RELEASE_MATCH'
  | 'UNSUPPORTED_EDITION'
  | 'WORKSHOP_MANAGED'
  | 'UNSAFE_TARGET'
  | 'MANAGED_STATE_INVALID'

export interface PalSchemaAdoptionPlan {
  readonly schema: string
  readonly operationId: string
  readonly installationRootIdentity: string | null
  readonly palschemaRootIdentity: string | null
  readonly currentManagementSource: string
  readonly postAdoptionManagementSource: string
  readonly status: PalSchemaAdoptionStatus
  readonly edition: 'REGULAR' | 'DEV' | 'UNKNOWN'
  readonly matchedRelease: {
    readonly releaseId: number
    readonly tag: string
    readonly assetId: number
    readonly assetName: string
    readonly assetSha256: string
  } | null
  readonly managedFiles: readonly {
    readonly relativePath: string
    readonly size: number
    readonly sha256: string
  }[]
  readonly protectedPrefixes: readonly string[]
  readonly protectedFiles: readonly string[]
  readonly unknownBlockingFiles: readonly string[]
  readonly baselineBackupTargets: readonly string[]
  readonly runtimeState: string
  readonly requiredUe4ss: string | null
  readonly installedUe4ss: {
    readonly state: PrerequisiteInstalledState
    readonly version: string | null
    readonly evidence: readonly string[]
  }
  readonly ue4ssPrerequisite:
    | 'UE4SS_PREREQUISITE_MATCH'
    | 'UE4SS_PREREQUISITE_MISMATCH'
    | 'UE4SS_PREREQUISITE_UNKNOWN'
    | 'UE4SS_NOT_DETECTED'
  readonly adoptionReadiness:
    | 'PALSCHEMA_ADOPTION_PREREQUISITES_READY'
    | 'PALSCHEMA_ADOPTION_BLOCKED'
  readonly approvalRequired: boolean
  readonly blockers: readonly string[]
}

export function palschemaAdoptionStatusLabel(status: PalSchemaAdoptionStatus): string {
  const labels: Readonly<Record<PalSchemaAdoptionStatus, string>> = {
    ADOPTABLE_EXACT_MATCH: '管理移行の条件を確認済み（読み取りのみ）',
    NO_EXACT_RELEASE_MATCH: '公式リリース完全一致なし',
    AMBIGUOUS_RELEASE_MATCH: '公式リリース候補が複数',
    UNSUPPORTED_EDITION: '対応外の構成',
    WORKSHOP_MANAGED: 'Steam Workshop管理のため対象外',
    UNSAFE_TARGET: '安全性を確認できません',
    MANAGED_STATE_INVALID: '管理状態が不整合'
  }
  return labels[status]
}

export function palschemaAdoptionAssessmentLabel(status: PalSchemaAdoptionStatus): string {
  return status === 'ADOPTABLE_EXACT_MATCH'
    ? '管理移行の条件を確認しました（読み取りのみ）'
    : '管理移行: 現在はできません'
}

export function prerequisiteEditionLabel(edition: PalSchemaAdoptionPlan['edition']): string {
  const labels: Readonly<Record<PalSchemaAdoptionPlan['edition'], string>> = {
    REGULAR: '通常版',
    DEV: '開発版',
    UNKNOWN: '構成を確認できません'
  }
  return labels[edition]
}

export function prerequisiteUe4ssPrerequisiteLabel(
  status: PalSchemaAdoptionPlan['ue4ssPrerequisite']
): string {
  const labels: Readonly<Record<PalSchemaAdoptionPlan['ue4ssPrerequisite'], string>> = {
    UE4SS_PREREQUISITE_MATCH: '必要版と一致',
    UE4SS_PREREQUISITE_MISMATCH: '必要版と不一致',
    UE4SS_PREREQUISITE_UNKNOWN: '必要版を確認できません',
    UE4SS_NOT_DETECTED: '必要なUE4SSは未検出'
  }
  return labels[status]
}

export function prerequisiteAdoptionReadinessLabel(
  readiness: PalSchemaAdoptionPlan['adoptionReadiness']
): string {
  return readiness === 'PALSCHEMA_ADOPTION_PREREQUISITES_READY'
    ? '事前条件を確認済み（読み取りのみ）'
    : '事前条件未成立'
}

export function prerequisiteInstalledLabel(state: PrerequisiteInstalledState): string {
  const labels: Readonly<Record<PrerequisiteInstalledState, string>> = {
    NOT_DETECTED: '未検出',
    DETECTED_VERSION_UNKNOWN: '検出済み / バージョン不明',
    VERSION_KNOWN: '検出済み'
  }
  return labels[state]
}

export function prerequisiteComparisonLabel(status: PrerequisiteComparisonStatus): string {
  const labels: Readonly<Record<PrerequisiteComparisonStatus, string>> = {
    CURRENT: '最新版',
    UPDATE_AVAILABLE: '更新があります',
    VERSION_UNKNOWN: '確認できません',
    LATEST_UNKNOWN: '確認できません'
  }
  return labels[status]
}

export function prerequisiteCompatibilityLabel(
  status: PrerequisiteCompatibilityStatus
): string {
  const labels: Readonly<Record<PrerequisiteCompatibilityStatus, string>> = {
    COMPATIBLE: '互換性あり',
    COMPATIBILITY_MISMATCH: '互換性不一致',
    COMPATIBILITY_UNKNOWN: '互換性不明'
  }
  return labels[status]
}

export function prerequisiteManagementSourceLabel(
  source: PrerequisiteManagementSource
): string {
  return prerequisiteManagementPresentation(source).label
}

export function normalizePrerequisiteManagementSource(source: string): PrerequisiteManagementSource {
  switch (source) {
    case 'PALGUARD_MANAGED':
    case 'STEAM_WORKSHOP':
    case 'EXTERNAL_OR_UNKNOWN':
    case 'MANAGED_STATE_INVALID':
    case 'NOT_DETECTED':
      return source
    default:
      return 'EXTERNAL_OR_UNKNOWN'
  }
}

export function prerequisiteManagementPresentation(
  source: PrerequisiteManagementSource
): PrerequisiteManagementPresentation {
  const presentations: Readonly<
    Record<PrerequisiteManagementSource, PrerequisiteManagementPresentation>
  > = {
    PALGUARD_MANAGED: {
      label: 'PalGuard管理対象',
      explanation: 'PalGuardが管理した記録と、現在の対象状態を確認できます。',
      nextAction: '既存の更新計画基盤でPreviewを確認できます。実環境への適用はこの画面では行いません。'
    },
    STEAM_WORKSHOP: {
      label: 'Steam Workshop管理',
      explanation: 'Steam Workshop由来の管理状態です。PalGuardの更新権限は付与しません。',
      nextAction: 'この画面では変更せず、必要ならWorkshop側の更新手段を確認してください。'
    },
    EXTERNAL_OR_UNKNOWN: {
      label: '外部 / 所有元不明',
      explanation: 'PalGuardがインストールしたことを確認できないため、現在このファイルを更新する権限はありません。',
      nextAction: 'ファイルを変更せず、PalGuard管理へ移行できる条件を読み取りのみで確認してください。'
    },
    MANAGED_STATE_INVALID: {
      label: '管理状態を確認できません',
      explanation: 'PalGuardの管理記録と現在のファイル状態が一致しないため、更新権限を付与しません。',
      nextAction: 'この状態では更新せず、再スキャンして管理記録と対象状態を確認してください。'
    },
    NOT_DETECTED: {
      label: '未検出',
      explanation: '対象を検出できないため、更新対象とは判断できません。',
      nextAction: '対象を変更せず、Palworldの選択先と検出範囲を確認してください。'
    }
  }
  return presentations[source]
}

export function canManagePalSchema(source: PrerequisiteManagementSource): boolean {
  return source === 'PALGUARD_MANAGED'
}

export function palSchemaManagementBlockMessage(
  source: PrerequisiteManagementSource
): string | null {
  return canManagePalSchema(source)
    ? null
    : 'PalGuard管理外または所有元不明です。更新するにはPalGuard管理への移行が必要です。'
}

export interface PrerequisiteBlockerPresentation {
  readonly reason: string
  readonly nextAction: string
}

export function prerequisiteBlockerPresentation(code: string): PrerequisiteBlockerPresentation {
  const presentations: Readonly<Record<string, PrerequisiteBlockerPresentation>> = {
    UNKNOWN: {
      reason: '更新計画の安全条件を確認できません。',
      nextAction: '不明な状態のまま更新せず、技術詳細を確認して再スキャンしてください。'
    },
    PALSCHEMA_ADOPTION_BLOCKED: {
      reason: '現在のPalSchemaはPalGuard管理へ移行できる条件を満たしていません。',
      nextAction: '条件が確認できるまで、管理移行や更新を行いません。'
    },
    TARGET_PALSCHEMA_RELEASE_UNKNOWN: {
      reason: '選択したPalSchemaの公式リリースを一意に確認できません。',
      nextAction: '公式リリース候補を再確認し、確定できる候補だけをPreviewしてください。'
    },
    TARGET_REQUIRED_UE4SS_UNKNOWN: {
      reason: '選択したPalSchemaが必要とするUE4SSの版を確認できません。',
      nextAction: '必要版が確定するまで更新計画を確定しません。'
    },
    OFFICIAL_RUNTIME_PACKAGE_UNKNOWN: {
      reason: '対象UE4SSの公式パッケージを検証できません。',
      nextAction: '公式パッケージの取得・digest・archive検証が成立するまで更新しません。'
    },
    OFFICIAL_UE4SS_TARGET_UNKNOWN: {
      reason: '選択した必要版に対応するUE4SS公式パッケージを確認できません。',
      nextAction: '対象版が確定するまで更新計画を確定しません。'
    },
    INSTALLED_UE4SS_VERSION_UNKNOWN: {
      reason: '現在のUE4SS版を確定できません。',
      nextAction: '版が確定するまで現在と更新先の比較を行いません。'
    },
    UE4SS_TARGET_COMPARISON_UNKNOWN: {
      reason: '現在のUE4SSと必要版の比較結果を確定できません。',
      nextAction: '現在版と必要版の両方が確認できるまで更新しません。'
    },
    DUPLICATE_OR_AMBIGUOUS_UE4SS_LOADER_SOURCE: {
      reason: 'UE4SSの候補が複数または曖昧で、対象を一つに確定できません。',
      nextAction: '候補を自動選択せず、対象が一つに確定するまで更新しません。'
    },
    UNKNOWN_UE4SS_CONTENT: {
      reason: '公式パッケージに含まれないUE4SS内のファイルを確認しました。',
      nextAction: '不明なファイルを削除・置換せず、そのまま保護して更新を止めます。'
    },
    FRESH_SCAN_INCOMPLETE: {
      reason: '更新計画に必要な最新スキャンが完了していません。',
      nextAction: '対象を変更せず、完全な再スキャンを行ってください。'
    },
    CURRENT_UE4SS_FILE_CHANGED_DURING_PREVIEW: {
      reason: 'Preview中に現在のUE4SSファイルが変化しました。',
      nextAction: '古いPreviewを破棄し、再スキャンしてから確認してください。'
    },
    CURRENT_UE4SS_FILE_HASH_UNKNOWN: {
      reason: '現在のUE4SSファイルのdigestを確認できません。',
      nextAction: 'digestが確認できるまで対象ファイルを変更しません。'
    },
    UNSAFE_UE4SS_ROOT_MAPPING: {
      reason: 'UE4SSの対象パスを安全なルート内へ対応付けできません。',
      nextAction: 'パスを自動補正せず、更新計画を止めます。'
    },
    UNSAFE_UE4SS_CURRENT_MAPPING: {
      reason: '現在のUE4SSファイルを安全に対象付けできません。',
      nextAction: 'パスを自動補正せず、更新計画を止めます。'
    },
    UNSAFE_UE4SS_TARGET_MEMBER: {
      reason: '公式パッケージ内に安全に扱えない対象エントリがあります。',
      nextAction: 'そのエントリを展開・置換せず、更新計画を止めます。'
    },
    ADOPTION_BLOCKED_STEAM_WORKSHOP: {
      reason: 'Steam Workshop管理の対象と確認されたため、PalGuard管理へ移行しません。',
      nextAction: 'この状態では変更せず、Workshop側の管理を確認してください。'
    },
    PALSCHEMA_EXACT_OFFICIAL_RELEASE_UNKNOWN: {
      reason: '現在のPalSchemaと一致する公式リリースを確認できません。',
      nextAction: '一致が確認できるまで管理移行・更新を行いません。'
    },
    PALSCHEMA_REQUIRED_UE4SS_UNKNOWN: {
      reason: 'PalSchemaが必要とするUE4SS版が不明です。',
      nextAction: '必要版が確認できるまで管理移行・更新を行いません。'
    },
    UE4SS_PREREQUISITE_MISMATCH: {
      reason: '現在のUE4SSがPalSchemaの必要版と一致しません。',
      nextAction: 'UE4SSの更新Previewで対象と差分を確認してください。'
    },
    UE4SS_PREREQUISITE_UNKNOWN: {
      reason: 'UE4SSの必要版との一致を確認できません。',
      nextAction: '現在版と必要版が確定するまで変更しません。'
    },
    UE4SS_NOT_DETECTED: {
      reason: '必要なUE4SSを検出できません。',
      nextAction: '対象を変更せず、UE4SSの検出状態を確認してください。'
    },
    UNKNOWN_PACKAGE_NAMESPACE_COLLISION: {
      reason: '公式パッケージと判定できないファイルが同じ範囲にあります。',
      nextAction: '不明なファイルを削除・置換せず、管理移行を止めます。'
    },
    ROOT_OR_PALSCHEMA_IDENTITY_UNVERIFIED: {
      reason: 'PalworldまたはPalSchemaの対象identityを確認できません。',
      nextAction: '対象を変更せず、再スキャンでidentityを確認してください。'
    },
    RUNTIME_RUNNING: {
      reason: 'Palworldまたは関連runtimeが動作中です。',
      nextAction: 'runtimeを停止してから、必要なら再スキャンしてください。'
    },
    RUNTIME_STATE_UNKNOWN: {
      reason: 'runtimeが停止していることを確認できません。',
      nextAction: '状態が確認できるまで変更しません。'
    }
  }
  return (
    presentations[code] ?? {
      reason: '更新計画の安全条件を満たしていません。',
      nextAction: 'この状態では更新せず、技術詳細の理由を確認して再スキャンしてください。'
    }
  )
}

export function prerequisiteOperationLabel(action: Ue4ssUpdatePlan['operations'][number]['action']): string {
  const labels: Readonly<Record<typeof action, string>> = {
    KEEP: '変更なし',
    ADD: '追加候補',
    REPLACE: '置換候補',
    PRESERVE_PROTECTED: '保護して維持',
    PRESERVE_UNKNOWN: '不明として維持'
  }
  return labels[action]
}
