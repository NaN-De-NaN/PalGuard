// Dedicated-server DTOs. Root validation, INI parsing, and authority live in
// the backend; these parsers only reject unexpected shapes.

export interface ServerPackage {
  readonly folderName: string
  readonly packageName: string | null
  readonly modName: string | null
  readonly version: string | null
  readonly ruleTypes: readonly string[]
  readonly serverRule: boolean
  readonly active: boolean
  readonly installManifestPresent: boolean
  readonly states: readonly string[]
  readonly toggle: 'ACTIVE_MOD_LIST_PREVIEW' | 'BLOCKED'
}

export interface ServerReport {
  readonly status: 'OBSERVED' | 'BLOCKED'
  readonly targetMode: 'DEDICATED_SERVER'
  readonly blockers: readonly string[]
  readonly settingsPresent: boolean
  readonly settings: {
    readonly globalEnable: string | null
    readonly workshopRootDir: string | null
    readonly activeModList: readonly string[]
    readonly issues: readonly string[]
  } | null
  readonly workshopSource: string | null
  readonly workshopSourceKind:
    | 'DEFAULT_MODS_WORKSHOP'
    | 'CONFIGURED_WORKSHOP_ROOT_DIR_IN_SERVER_ROOT'
    | 'CONFIGURED_WORKSHOP_ROOT_DIR_STEAM_LIBRARY'
    | null
  readonly packages: readonly ServerPackage[]
  readonly activeWithoutPackage: readonly string[]
  readonly officialUe4ssPresent: boolean
  readonly logicModFiles: number
  readonly workshopPakEntries: number
  readonly diagnostics: readonly string[]
  readonly unsupported: readonly string[]
}

export interface ServerTogglePreview {
  readonly status: 'READY' | 'NO_CHANGE' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly packageName: string
  readonly action: 'enable' | 'disable'
  readonly settingsRef: string
  readonly lineChange: string | null
  readonly backupTargets: readonly string[]
  readonly approvalDigest: string | null
  readonly restartRequired: boolean
  readonly sourceRemoval: 'NOT_PERFORMED'
}

type JsonObject = Readonly<Record<string, unknown>>

function object(value: unknown): JsonObject {
  if (typeof value !== 'object' || value === null || Array.isArray(value))
    throw new Error('Server DTO is not an object.')
  return value as JsonObject
}

function exactKeys(value: JsonObject, keys: readonly string[]): void {
  const actual = Object.keys(value).sort()
  const expected = [...keys].sort()
  if (actual.length !== expected.length || actual.some((key, index) => key !== expected[index])) {
    throw new Error('Server DTO fields are unexpected.')
  }
}

function text(value: unknown): string {
  if (typeof value !== 'string' || value.length > 4096)
    throw new Error('Server DTO text is invalid.')
  return value
}

function nullableText(value: unknown): string | null {
  return value === null ? null : text(value)
}

function texts(value: unknown): readonly string[] {
  if (!Array.isArray(value) || value.length > 1024) throw new Error('Server DTO list is invalid.')
  return value.map(text)
}

function bool(value: unknown): boolean {
  if (typeof value !== 'boolean') throw new Error('Server DTO flag is invalid.')
  return value
}

function count(value: unknown): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0)
    throw new Error('Server DTO number is invalid.')
  return value
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T {
  const candidate = text(value)
  if (!(allowed as readonly string[]).includes(candidate))
    throw new Error('Server DTO state is unexpected.')
  return candidate as T
}

function serverPackage(value: unknown): ServerPackage {
  const record = object(value)
  exactKeys(record, [
    'folderName',
    'packageName',
    'modName',
    'version',
    'ruleTypes',
    'serverRule',
    'active',
    'installManifestPresent',
    'states',
    'toggle'
  ])
  return {
    folderName: text(record.folderName),
    packageName: nullableText(record.packageName),
    modName: nullableText(record.modName),
    version: nullableText(record.version),
    ruleTypes: texts(record.ruleTypes),
    serverRule: bool(record.serverRule),
    active: bool(record.active),
    installManifestPresent: bool(record.installManifestPresent),
    states: texts(record.states),
    toggle: oneOf(record.toggle, ['ACTIVE_MOD_LIST_PREVIEW', 'BLOCKED'] as const)
  }
}

export function parseServerReport(value: unknown): ServerReport {
  const record = object(value)
  exactKeys(record, [
    'status',
    'targetMode',
    'blockers',
    'settingsPresent',
    'settings',
    'workshopSource',
    'workshopSourceKind',
    'packages',
    'activeWithoutPackage',
    'officialUe4ssPresent',
    'logicModFiles',
    'workshopPakEntries',
    'diagnostics',
    'unsupported'
  ])
  let settings: ServerReport['settings'] = null
  if (record.settings !== null) {
    const item = object(record.settings)
    exactKeys(item, ['globalEnable', 'workshopRootDir', 'activeModList', 'issues'])
    settings = {
      globalEnable: nullableText(item.globalEnable),
      workshopRootDir: nullableText(item.workshopRootDir),
      activeModList: texts(item.activeModList),
      issues: texts(item.issues)
    }
  }
  if (!Array.isArray(record.packages) || record.packages.length > 256)
    throw new Error('Server packages are invalid.')
  return {
    status: oneOf(record.status, ['OBSERVED', 'BLOCKED'] as const),
    targetMode: oneOf(record.targetMode, ['DEDICATED_SERVER'] as const),
    blockers: texts(record.blockers),
    settingsPresent: bool(record.settingsPresent),
    settings,
    workshopSource: nullableText(record.workshopSource),
    workshopSourceKind:
      record.workshopSourceKind === null
        ? null
        : oneOf(record.workshopSourceKind, [
            'DEFAULT_MODS_WORKSHOP',
            'CONFIGURED_WORKSHOP_ROOT_DIR_IN_SERVER_ROOT',
            'CONFIGURED_WORKSHOP_ROOT_DIR_STEAM_LIBRARY'
          ] as const),
    packages: record.packages.map(serverPackage),
    activeWithoutPackage: texts(record.activeWithoutPackage),
    officialUe4ssPresent: bool(record.officialUe4ssPresent),
    logicModFiles: count(record.logicModFiles),
    workshopPakEntries: count(record.workshopPakEntries),
    diagnostics: texts(record.diagnostics),
    unsupported: texts(record.unsupported)
  }
}

export function parseServerTogglePreview(value: unknown): ServerTogglePreview {
  const record = object(value)
  exactKeys(record, [
    'status',
    'blockers',
    'packageName',
    'action',
    'settingsRef',
    'lineChange',
    'backupTargets',
    'approvalDigest',
    'restartRequired',
    'sourceRemoval'
  ])
  const status = oneOf(record.status, ['READY', 'NO_CHANGE', 'BLOCKED'] as const)
  const approvalDigest = nullableText(record.approvalDigest)
  if ((status === 'READY') !== (approvalDigest !== null))
    throw new Error('Server approval binding is inconsistent.')
  return {
    status,
    blockers: texts(record.blockers),
    packageName: text(record.packageName),
    action: oneOf(record.action, ['enable', 'disable'] as const),
    settingsRef: text(record.settingsRef),
    lineChange: nullableText(record.lineChange),
    backupTargets: texts(record.backupTargets),
    approvalDigest,
    restartRequired: bool(record.restartRequired),
    sourceRemoval: oneOf(record.sourceRemoval, ['NOT_PERFORMED'] as const)
  }
}

export function serverLabel(code: string): string {
  const [base, detail] = code.split(':', 2)
  const labels: Readonly<Record<string, string>> = {
    SERVER_ROOT_INVALID: 'フォルダの指定が正しくありません。',
    SERVER_ROOT_UNSAFE_OR_MISSING: 'フォルダが存在しないか、リンク等を含むため使えません。',
    AMBIGUOUS_TARGET_ROOT:
      'PalServer.exeとPalworld.exeが両方あり、クライアントかサーバーか判断できません。',
    STEAM_CLIENT_ROOT_SELECTED:
      'これはSteamクライアントのフォルダです。「Steamクライアント」を選んでください。',
    NOT_A_DEDICATED_SERVER_ROOT:
      'PalServer.exeが見つかりません。専用サーバーのフォルダを選んでください。',
    SETTINGS_NOT_GENERATED_YET:
      'Mods\\PalModSettings.iniがまだありません（サーバーを一度起動すると作成されます）。',
    SETTINGS_ENCODING_UNSUPPORTED:
      'PalModSettings.iniの文字コードに対応していません（UTF-8のみ）。',
    SETTINGS_SECTION_MISSING: '[PalModSettings]セクションがありません。',
    SETTINGS_SECTION_DUPLICATE: '[PalModSettings]セクションが複数あります。',
    SETTING_DUPLICATE: '同じ設定が複数行あり、どちらが使われるか判断できません。',
    ACTIVE_MOD_LIST_DUPLICATE: 'ActiveModListに同じMODが複数あります。',
    EXTERNAL_WORKSHOP_ROOT_REQUIRES_EXPLICIT_APPROVAL:
      'WorkshopRootDirがサーバーフォルダ（または同じSteamライブラリのWorkshop）の外を指しています。設定値だけを根拠に外部フォルダは読みません。',
    WORKSHOP_ROOT_DIR_UNSUPPORTED: 'WorkshopRootDirの値を安全に扱えません。',
    WORKSHOP_SOURCE_NOT_FOUND: 'Workshopフォルダが見つかりません。',
    LAUNCH_OPTIONS_NOT_OBSERVED:
      '起動オプション（-workshopdir など）はPalGuardから見えません。指定している場合は別のフォルダが使われます。',
    NO_SERVER_INSTALL_RULE:
      'サーバー用のInstallRule（IsServer）がありません。サーバーでは動かない可能性があります。',
    AMBIGUOUS_PACKAGE_NAME:
      '同じPackageNameのMODが複数あります（どれが使われるか保証されません）。',
    GLOBAL_MODS_DISABLED: 'bGlobalEnableModがTrueではないため、MODは全体で無効です。',
    RESTART_REQUIRED_TO_DEPLOY: 'サーバーの再起動で展開されます（まだ展開記録がありません）。',
    DISABLED_PENDING_RESTART_OR_RESIDUE:
      '無効ですが展開記録が残っています（再起動待ち、または残留）。PalGuardは削除しません。',
    ACTIVE_DEPLOYED: '有効・展開記録あり。',
    PACKAGE_NOT_FOUND: 'Workshopフォルダにこのパッケージがありません。',
    ROOT_IDENTITY_UNVERIFIED: 'フォルダの同一性を確認できません。',
    APPROVAL_STALE_OR_MISSING: 'Preview後に状態が変わりました。もう一度Previewしてください。',
    WRITE_BLOCKED_GAME_RUNNING:
      'サーバー（またはPalworld）が起動中です。停止してから実行してください。',
    WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED: 'サーバーが停止しているか確認できません。',
    UNFINISHED_TRANSACTION_RECOVERY_REQUIRED: '未完了の変更があります。先に復旧してください。',
    CONFIG_CHANGED_SINCE_PREVIEW: 'Preview後にPalModSettings.iniが変更されました。',
    INFO_JSON_MISSING: 'Info.jsonがありません。',
    INFO_JSON_INVALID: 'Info.jsonが不正です。',
    INVALID_REQUEST: '要求が不正です。'
  }
  const label = labels[base] ?? '確認できない理由があります。'
  return detail === undefined ? label : `${label}（${detail}）`
}
