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

export interface PrerequisiteVersionStatus {
  readonly component: string
  readonly managementSource:
    | 'PALGUARD_MANAGED'
    | 'STEAM_WORKSHOP'
    | 'EXTERNAL_OR_UNKNOWN'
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
