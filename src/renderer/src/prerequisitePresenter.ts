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
  readonly managementSource:
    | 'PALGUARD_MANAGED'
    | 'STEAM_WORKSHOP'
    | 'EXTERNAL_OR_UNKNOWN'
    | 'MANAGED_STATE_INVALID'
    | 'NOT_DETECTED'
  readonly files: readonly {
    readonly relativePath: string
    readonly classification:
      | 'official-package evidence'
      | 'protected mutable/user content'
      | 'unknown/external content'
    readonly packageMember: string | null
    readonly evidence: string
  }[]
  readonly protectedContentCount: number
  readonly unknownContentCount: number
  readonly assessment: string
  readonly blockers: readonly string[]
  readonly applyAuthority: string
  readonly ownership: string
  readonly realEnvironmentWrites: number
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

export function ue4ssUpdatePlanStatusLabel(status: Ue4ssUpdatePlanStatus): string {
  const labels: Readonly<Record<Ue4ssUpdatePlanStatus, string>> = {
    UE4SS_UPDATE_PLAN_READY: '確認可能な更新Preview',
    UE4SS_UPDATE_PLAN_NO_CHANGE: '変更不要',
    UE4SS_UPDATE_PLAN_BLOCKED: '安全条件未成立（ブロック）'
  }
  return labels[status]
}

export interface PrerequisiteVersionStatus {
  readonly component: string
  readonly managementSource:
    | 'PALGUARD_MANAGED'
    | 'STEAM_WORKSHOP'
    | 'EXTERNAL_OR_UNKNOWN'
    | 'MANAGED_STATE_INVALID'
    | 'NOT_DETECTED'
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
    ADOPTABLE_EXACT_MATCH: 'PalGuard管理へ移行可能',
    NO_EXACT_RELEASE_MATCH: '公式リリース完全一致なし',
    AMBIGUOUS_RELEASE_MATCH: '公式リリース候補が複数',
    UNSUPPORTED_EDITION: '非対応edition',
    WORKSHOP_MANAGED: 'Steam Workshop管理のため対象外',
    UNSAFE_TARGET: '安全性を確認できません',
    MANAGED_STATE_INVALID: '管理状態が不整合'
  }
  return labels[status]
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
  source: PrerequisiteVersionStatus['managementSource']
): string {
  const labels: Readonly<Record<PrerequisiteVersionStatus['managementSource'], string>> = {
    PALGUARD_MANAGED: 'PalGuard管理対象',
    STEAM_WORKSHOP: 'Steam Workshop',
    EXTERNAL_OR_UNKNOWN: '外部 / 所有元不明',
    MANAGED_STATE_INVALID: '管理状態が不整合',
    NOT_DETECTED: '未検出'
  }
  return labels[source]
}

export function canManagePalSchema(source: PrerequisiteVersionStatus['managementSource']): boolean {
  return source === 'PALGUARD_MANAGED'
}

export function palSchemaManagementBlockMessage(
  source: PrerequisiteVersionStatus['managementSource']
): string | null {
  return canManagePalSchema(source)
    ? null
    : 'PalGuard管理外または所有元不明です。更新するにはPalGuard管理への移行が必要です。'
}
