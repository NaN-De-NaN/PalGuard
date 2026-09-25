// Read-only Workshop correlation DTOs. Correlations are evidence only and
// never grant ownership or mutation authority.

export interface WorkshopCorrelation {
  readonly relativePath: string
  readonly itemId: string | null
  readonly evidence: 'PAK_NAME_AND_SIZE_MATCH' | 'PACKAGE_NAME_DIRECTORY_MATCH'
}

export type WorkshopPackageStatus =
  | 'CORRELATED_CANDIDATE'
  | 'NOT_DEPLOYED_OR_NOT_OBSERVED'
  | 'AMBIGUOUS_PACKAGE_NAME'
  | 'METADATA_INVALID'
  | 'NOT_A_PACKAGE'
  | 'UNREADABLE'

export interface WorkshopPackage {
  readonly workshopId: string
  readonly status: WorkshopPackageStatus
  readonly packageName: string | null
  readonly modName: string | null
  readonly version: string | null
  readonly ruleTypes: readonly string[]
  readonly serverRules: number
  readonly packagePakFiles: number
  readonly correlations: readonly WorkshopCorrelation[]
  readonly notes: readonly string[]
  readonly ownership: 'NOT_GRANTED'
  readonly pageUrl: string
  readonly management: 'USER_MEDIATED_ONLY'
}

export interface WorkshopReport {
  readonly status: 'OBSERVED' | 'UNAVAILABLE' | 'UNSUPPORTED_LAYOUT' | 'FAILED'
  readonly scope: string
  readonly packages: readonly WorkshopPackage[]
  readonly diagnostics: readonly string[]
  readonly mutation: 'NONE_STEAM_MANAGED_READ_ONLY'
  readonly management: {
    readonly mode: 'USER_MEDIATED_ONLY'
    readonly reason: 'STEAMWORKS_UGC_REQUIRES_OWNING_APP_CONTEXT'
    readonly subscriptionState: 'NOT_OBSERVABLE_WITHOUT_APP_CONTEXT'
    readonly userAction: 'OPEN_OFFICIAL_ITEM_PAGE'
  }
}

type JsonObject = Readonly<Record<string, unknown>>

function object(value: unknown): JsonObject {
  if (typeof value !== 'object' || value === null || Array.isArray(value))
    throw new Error('Workshop DTO is not an object.')
  return value as JsonObject
}

function exactKeys(value: JsonObject, keys: readonly string[]): void {
  const actual = Object.keys(value).sort()
  const expected = [...keys].sort()
  if (actual.length !== expected.length || actual.some((key, index) => key !== expected[index])) {
    throw new Error('Workshop DTO fields are unexpected.')
  }
}

function text(value: unknown): string {
  if (typeof value !== 'string' || value.length > 2048)
    throw new Error('Workshop DTO text is invalid.')
  return value
}

function nullableText(value: unknown): string | null {
  return value === null ? null : text(value)
}

function texts(value: unknown): readonly string[] {
  if (!Array.isArray(value) || value.length > 256) throw new Error('Workshop DTO list is invalid.')
  return value.map(text)
}

function count(value: unknown): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0)
    throw new Error('Workshop DTO number is invalid.')
  return value
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T {
  const candidate = text(value)
  if (!(allowed as readonly string[]).includes(candidate))
    throw new Error('Workshop DTO state is unexpected.')
  return candidate as T
}

/** Only the exact official item page for this ID is accepted (or empty). */
function officialPageUrl(value: unknown, workshopId: string): string {
  const url = text(value)
  if (
    url !== '' &&
    url !== `https://steamcommunity.com/sharedfiles/filedetails/?id=${workshopId}`
  ) {
    throw new Error('Workshop page URL is not the official item page.')
  }
  return url
}

function correlation(value: unknown): WorkshopCorrelation {
  const record = object(value)
  exactKeys(record, ['relativePath', 'itemId', 'evidence'])
  return {
    relativePath: text(record.relativePath),
    itemId: nullableText(record.itemId),
    evidence: oneOf(record.evidence, [
      'PAK_NAME_AND_SIZE_MATCH',
      'PACKAGE_NAME_DIRECTORY_MATCH'
    ] as const)
  }
}

function workshopPackage(value: unknown): WorkshopPackage {
  const record = object(value)
  exactKeys(record, [
    'workshopId',
    'status',
    'packageName',
    'modName',
    'version',
    'ruleTypes',
    'serverRules',
    'packagePakFiles',
    'correlations',
    'notes',
    'ownership',
    'pageUrl',
    'management'
  ])
  const workshopId = text(record.workshopId)
  if (!/^[0-9]{1,32}$/.test(workshopId)) throw new Error('Workshop ID is invalid.')
  if (!Array.isArray(record.correlations) || record.correlations.length > 256)
    throw new Error('Workshop correlations are invalid.')
  return {
    workshopId,
    status: oneOf(record.status, [
      'CORRELATED_CANDIDATE',
      'NOT_DEPLOYED_OR_NOT_OBSERVED',
      'AMBIGUOUS_PACKAGE_NAME',
      'METADATA_INVALID',
      'NOT_A_PACKAGE',
      'UNREADABLE'
    ] as const),
    packageName: nullableText(record.packageName),
    modName: nullableText(record.modName),
    version: nullableText(record.version),
    ruleTypes: texts(record.ruleTypes),
    serverRules: count(record.serverRules),
    packagePakFiles: count(record.packagePakFiles),
    correlations: record.correlations.map(correlation),
    notes: texts(record.notes),
    ownership: oneOf(record.ownership, ['NOT_GRANTED'] as const),
    pageUrl: officialPageUrl(record.pageUrl, workshopId),
    management: oneOf(record.management, ['USER_MEDIATED_ONLY'] as const)
  }
}

export function parseWorkshopReport(value: unknown): WorkshopReport {
  const record = object(value)
  exactKeys(record, ['status', 'scope', 'packages', 'diagnostics', 'mutation', 'management'])
  const management = object(record.management)
  exactKeys(management, ['mode', 'reason', 'subscriptionState', 'userAction'])
  if (!Array.isArray(record.packages) || record.packages.length > 128)
    throw new Error('Workshop packages are invalid.')
  return {
    status: oneOf(record.status, [
      'OBSERVED',
      'UNAVAILABLE',
      'UNSUPPORTED_LAYOUT',
      'FAILED'
    ] as const),
    scope: text(record.scope),
    packages: record.packages.map(workshopPackage),
    diagnostics: texts(record.diagnostics),
    mutation: oneOf(record.mutation, ['NONE_STEAM_MANAGED_READ_ONLY'] as const),
    management: {
      mode: oneOf(management.mode, ['USER_MEDIATED_ONLY'] as const),
      reason: oneOf(management.reason, ['STEAMWORKS_UGC_REQUIRES_OWNING_APP_CONTEXT'] as const),
      subscriptionState: oneOf(management.subscriptionState, [
        'NOT_OBSERVABLE_WITHOUT_APP_CONTEXT'
      ] as const),
      userAction: oneOf(management.userAction, ['OPEN_OFFICIAL_ITEM_PAGE'] as const)
    }
  }
}

export function workshopStatusLabel(status: WorkshopPackageStatus): string {
  return {
    CORRELATED_CANDIDATE: 'インストール済みファイルと対応する候補あり',
    NOT_DEPLOYED_OR_NOT_OBSERVED: '対応するファイルは見つかりません（未展開または未観測）',
    AMBIGUOUS_PACKAGE_NAME: '同じPackageNameが複数あり、判断できません',
    METADATA_INVALID: 'Info.jsonの内容を安全に解釈できません',
    NOT_A_PACKAGE: 'Info.jsonがないためMODパッケージとして扱いません',
    UNREADABLE: 'Info.jsonを読み取れません'
  }[status]
}

export function workshopNoteLabel(code: string): string {
  const labels: Readonly<Record<string, string>> = {
    PACKAGE_LISTING_INCOMPLETE:
      'パッケージ内の一部（リンク・深い階層・上限超過）は確認していません。',
    UNKNOWN_INSTALL_RULE_TYPE: '未知のInstallRule種別があります（実行はしません）。',
    UE4SS_CORE_PACKAGE: 'UE4SS本体のパッケージです。',
    DUPLICATE_PACKAGE_NAME:
      '同じPackageNameのパッケージが複数あります。公式ローダーでもどれが使われるかは保証されません。',
    INFO_JSON_MISSING: 'Info.jsonがありません。',
    INFO_JSON_UNREADABLE: 'Info.jsonを安全に読み取れません。',
    INFO_JSON_INVALID: 'Info.jsonが不正なJSONです（重複キーを含む）。',
    INFO_JSON_TOO_LARGE: 'Info.jsonが大きすぎます。',
    PACKAGE_NAME_INVALID: 'PackageNameが不正です。',
    INSTALL_RULE_INVALID: 'InstallRuleが不正または存在しません。',
    ROOT_NOT_IN_STEAMAPPS_COMMON:
      'Palworldフォルダが steamapps\\common 配下ではないため、同じSteamライブラリのWorkshopを特定できません。',
    WORKSHOP_SCOPE_NOT_FOUND: 'このSteamライブラリにPalworldのWorkshopフォルダはありません。',
    WORKSHOP_SCOPE_UNSAFE: 'Workshopフォルダがリンク等を含むため確認を停止しました。',
    WORKSHOP_SCOPE_UNREADABLE: 'Workshopフォルダを読み取れません。',
    WORKSHOP_LIMIT_EXCEEDED: 'Workshopパッケージが上限（128件）を超えたため確認を停止しました。',
    INVENTORY_INCOMPLETE: '検出が不完全なため、対応関係が欠けている可能性があります。'
  }
  return labels[code] ?? '確認できない理由があります。'
}
