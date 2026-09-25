// Whole-MOD bundle DTOs. The backend owns all membership and authority
// decisions; these parsers only reject unexpected shapes and never widen state.

export interface ComponentFingerprint {
  readonly role: 'logic-mod-pak' | 'lua' | 'native'
  readonly relativePath: string
  readonly byteSize: number
  readonly sha256: string
}

export interface WholeModRegistrationPreview {
  readonly status: 'READY' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly anchor: ComponentFingerprint | null
  readonly companions: readonly ComponentFingerprint[]
  readonly membership: 'USER_DECLARED_EXACT_SET' | 'NOT_REGISTERED'
  readonly companionMutationAuthority: 'NOT_GRANTED'
  readonly approvalDigest: string | null
}

export interface WholeModRegistrationResult {
  readonly status: 'REGISTERED' | 'UNREGISTERED' | 'BLOCKED'
  readonly bundleId: string | null
  readonly blockers: readonly string[]
}

export interface WholeModOperation {
  readonly operation: 'enable' | 'disable' | 'update' | 'uninstall'
  readonly availability: 'USE_PAK_COMPONENT_TRANSACTION' | 'WHOLE_MOD_LIFECYCLE_PREVIEW' | 'BLOCKED'
  readonly reasons: readonly string[]
}

export interface WholeModBundle {
  readonly bundleId: string
  readonly status: 'REGISTERED' | 'STALE'
  readonly reasons: readonly string[]
  readonly anchor: ComponentFingerprint
  readonly currentAnchorPath: string | null
  readonly anchorState: 'enabled' | 'disabled' | 'unknown'
  readonly companions: readonly ComponentFingerprint[]
  readonly membership: 'USER_DECLARED_EXACT_SET'
  readonly companionMutationAuthority: 'NOT_GRANTED'
  readonly operations: readonly WholeModOperation[]
}

export interface WholeModBundleList {
  readonly status: 'OK' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly bundles: readonly WholeModBundle[]
}

type JsonObject = Readonly<Record<string, unknown>>

function object(value: unknown): JsonObject {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new Error('Whole-MOD DTO is not an object.')
  }
  return value as JsonObject
}

function exactKeys(value: JsonObject, keys: readonly string[]): void {
  const actual = Object.keys(value).sort()
  const expected = [...keys].sort()
  if (actual.length !== expected.length || actual.some((key, index) => key !== expected[index])) {
    throw new Error('Whole-MOD DTO fields are unexpected.')
  }
}

function text(value: unknown): string {
  if (typeof value !== 'string' || value.length > 2048)
    throw new Error('Whole-MOD DTO text is invalid.')
  return value
}

function nullableText(value: unknown): string | null {
  return value === null ? null : text(value)
}

function texts(value: unknown): readonly string[] {
  if (!Array.isArray(value) || value.length > 64) throw new Error('Whole-MOD DTO list is invalid.')
  return value.map(text)
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T {
  const candidate = text(value)
  if (!(allowed as readonly string[]).includes(candidate))
    throw new Error('Whole-MOD DTO state is unexpected.')
  return candidate as T
}

function fingerprint(value: unknown): ComponentFingerprint {
  const record = object(value)
  exactKeys(record, ['role', 'relativePath', 'byteSize', 'sha256'])
  const byteSize = record.byteSize
  if (typeof byteSize !== 'number' || !Number.isSafeInteger(byteSize) || byteSize < 0) {
    throw new Error('Whole-MOD component size is invalid.')
  }
  const sha256 = text(record.sha256)
  if (!/^[0-9a-f]{64}$/.test(sha256)) throw new Error('Whole-MOD component digest is invalid.')
  return {
    role: oneOf(record.role, ['logic-mod-pak', 'lua', 'native'] as const),
    relativePath: text(record.relativePath),
    byteSize,
    sha256
  }
}

function fingerprints(value: unknown): readonly ComponentFingerprint[] {
  if (!Array.isArray(value) || value.length > 16)
    throw new Error('Whole-MOD component list is invalid.')
  return value.map(fingerprint)
}

export function parseWholeModRegistrationPreview(value: unknown): WholeModRegistrationPreview {
  const record = object(value)
  exactKeys(record, [
    'status',
    'blockers',
    'anchor',
    'companions',
    'membership',
    'companionMutationAuthority',
    'approvalDigest'
  ])
  const status = oneOf(record.status, ['READY', 'BLOCKED'] as const)
  const approvalDigest = nullableText(record.approvalDigest)
  if ((status === 'READY') !== (approvalDigest !== null)) {
    throw new Error('Whole-MOD approval binding is inconsistent.')
  }
  return {
    status,
    blockers: texts(record.blockers),
    anchor: record.anchor === null ? null : fingerprint(record.anchor),
    companions: fingerprints(record.companions),
    membership: oneOf(record.membership, ['USER_DECLARED_EXACT_SET', 'NOT_REGISTERED'] as const),
    companionMutationAuthority: oneOf(record.companionMutationAuthority, ['NOT_GRANTED'] as const),
    approvalDigest
  }
}

export function parseWholeModRegistrationResult(value: unknown): WholeModRegistrationResult {
  const record = object(value)
  exactKeys(record, ['status', 'bundleId', 'blockers'])
  return {
    status: oneOf(record.status, ['REGISTERED', 'UNREGISTERED', 'BLOCKED'] as const),
    bundleId: nullableText(record.bundleId),
    blockers: texts(record.blockers)
  }
}

function operation(value: unknown): WholeModOperation {
  const record = object(value)
  exactKeys(record, ['operation', 'availability', 'reasons'])
  return {
    operation: oneOf(record.operation, ['enable', 'disable', 'update', 'uninstall'] as const),
    availability: oneOf(record.availability, [
      'USE_PAK_COMPONENT_TRANSACTION',
      'WHOLE_MOD_LIFECYCLE_PREVIEW',
      'BLOCKED'
    ] as const),
    reasons: texts(record.reasons)
  }
}

function bundle(value: unknown): WholeModBundle {
  const record = object(value)
  exactKeys(record, [
    'bundleId',
    'status',
    'reasons',
    'anchor',
    'currentAnchorPath',
    'anchorState',
    'companions',
    'membership',
    'companionMutationAuthority',
    'operations'
  ])
  if (!Array.isArray(record.operations) || record.operations.length > 8)
    throw new Error('Whole-MOD operations are invalid.')
  const status = oneOf(record.status, ['REGISTERED', 'STALE'] as const)
  const operations = record.operations.map(operation)
  if (status === 'STALE' && operations.some((entry) => entry.availability !== 'BLOCKED')) {
    throw new Error('A stale Whole-MOD bundle cannot offer operations.')
  }
  return {
    bundleId: text(record.bundleId),
    status,
    reasons: texts(record.reasons),
    anchor: fingerprint(record.anchor),
    currentAnchorPath: nullableText(record.currentAnchorPath),
    anchorState: oneOf(record.anchorState, ['enabled', 'disabled', 'unknown'] as const),
    companions: fingerprints(record.companions),
    membership: oneOf(record.membership, ['USER_DECLARED_EXACT_SET'] as const),
    companionMutationAuthority: oneOf(record.companionMutationAuthority, ['NOT_GRANTED'] as const),
    operations
  }
}

export function parseWholeModBundleList(value: unknown): WholeModBundleList {
  const record = object(value)
  exactKeys(record, ['status', 'blockers', 'bundles'])
  if (!Array.isArray(record.bundles) || record.bundles.length > 256)
    throw new Error('Whole-MOD bundle list is invalid.')
  return {
    status: oneOf(record.status, ['OK', 'BLOCKED'] as const),
    blockers: texts(record.blockers),
    bundles: record.bundles.map(bundle)
  }
}

export interface WholeModLifecyclePreview {
  readonly status: 'READY' | 'NO_CHANGE' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly action: 'enable' | 'disable'
  readonly pakAction: {
    readonly kind: 'LOGIC_MOD_PAK_ENABLE' | 'LOGIC_MOD_PAK_DISABLE'
    readonly sourceRef: string
    readonly destinationRef: string
  } | null
  readonly companionActions: readonly {
    readonly relativePath: string
    readonly role: string
    readonly modName: string
    readonly before: 'enabled' | 'disabled' | 'absent'
    readonly after: 'enabled' | 'disabled' | 'absent'
  }[]
  readonly modsTxtRef: string | null
  readonly backupTargets: readonly string[]
  readonly fileDeletion: 'NEVER'
  readonly approvalDigest: string | null
  readonly restartRequired: boolean
}

export interface WholeModLifecycleResult {
  readonly status: 'COMMITTED' | 'ROLLED_BACK' | 'RECOVERY_REQUIRED' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly configOperationId: string | null
  readonly pakStatus: string | null
  readonly restartRequired: boolean
}

function bool(value: unknown): boolean {
  if (typeof value !== 'boolean') throw new Error('Whole-MOD DTO flag is invalid.')
  return value
}

export function parseWholeModLifecyclePreview(value: unknown): WholeModLifecyclePreview {
  const record = object(value)
  exactKeys(record, [
    'status',
    'blockers',
    'action',
    'pakAction',
    'companionActions',
    'modsTxtRef',
    'backupTargets',
    'fileDeletion',
    'approvalDigest',
    'restartRequired'
  ])
  const status = oneOf(record.status, ['READY', 'NO_CHANGE', 'BLOCKED'] as const)
  const approvalDigest = nullableText(record.approvalDigest)
  if ((status === 'READY') !== (approvalDigest !== null))
    throw new Error('Whole-MOD lifecycle approval binding is inconsistent.')
  let pakAction: WholeModLifecyclePreview['pakAction'] = null
  if (record.pakAction !== null) {
    const pak = object(record.pakAction)
    exactKeys(pak, ['kind', 'sourceRef', 'destinationRef'])
    pakAction = {
      kind: oneOf(pak.kind, ['LOGIC_MOD_PAK_ENABLE', 'LOGIC_MOD_PAK_DISABLE'] as const),
      sourceRef: text(pak.sourceRef),
      destinationRef: text(pak.destinationRef)
    }
  }
  if (!Array.isArray(record.companionActions) || record.companionActions.length > 16)
    throw new Error('Whole-MOD companion actions are invalid.')
  const states = ['enabled', 'disabled', 'absent'] as const
  return {
    status,
    blockers: texts(record.blockers),
    action: oneOf(record.action, ['enable', 'disable'] as const),
    pakAction,
    companionActions: record.companionActions.map((entry) => {
      const action = object(entry)
      exactKeys(action, ['relativePath', 'role', 'modName', 'before', 'after'])
      return {
        relativePath: text(action.relativePath),
        role: text(action.role),
        modName: text(action.modName),
        before: oneOf(action.before, states),
        after: oneOf(action.after, states)
      }
    }),
    modsTxtRef: nullableText(record.modsTxtRef),
    backupTargets: texts(record.backupTargets),
    fileDeletion: oneOf(record.fileDeletion, ['NEVER'] as const),
    approvalDigest,
    restartRequired: bool(record.restartRequired)
  }
}

export function parseWholeModLifecycleResult(value: unknown): WholeModLifecycleResult {
  const record = object(value)
  exactKeys(record, ['status', 'blockers', 'configOperationId', 'pakStatus', 'restartRequired'])
  return {
    status: oneOf(record.status, [
      'COMMITTED',
      'ROLLED_BACK',
      'RECOVERY_REQUIRED',
      'BLOCKED'
    ] as const),
    blockers: texts(record.blockers),
    configOperationId: nullableText(record.configOperationId),
    pakStatus: nullableText(record.pakStatus),
    restartRequired: bool(record.restartRequired)
  }
}

export function wholeModReasonLabel(code: string): string {
  const [base, detail] = code.split(':', 2)
  const labels: Readonly<Record<string, string>> = {
    ANCHOR_NOT_FOUND_OR_NOT_DIRECT_CHILD: '対象のLogicMod PAKを安全に特定できません。',
    PAK_MANAGED_PROVENANCE_NOT_FOUND:
      'このPAKはPalGuardでインストールした記録がないため、管理登録できません。',
    PROVENANCE_DISCOVERY_BLOCKED: 'PalGuardの管理記録を安全に読み取れません。',
    INCOMPLETE_COMPANION_EVIDENCE: '検出が不完全なため、構成を確定できません。',
    AMBIGUOUS_UE4SS_ROOT: 'UE4SSの配置候補が複数あり、Lua/ネイティブ候補を絞れません。',
    AMBIGUOUS_COMPANION_CANDIDATE: '同じ種類の候補が複数あり、どれが対象か判断できません。',
    TOO_MANY_COMPANIONS: '選択した候補が多すぎます。',
    DUPLICATE_COMPANION_SELECTION: '同じ候補が重複して選ばれています。',
    COMPANION_NOT_A_CANDIDATE: '選択した項目は、このPAKの候補ではありません。',
    ROOT_IDENTITY_UNVERIFIED: 'Palworldフォルダの同一性を確認できません。',
    COMPONENT_EVIDENCE_UNAVAILABLE: '構成ファイルを読み取れませんでした。',
    ANCHOR_ALREADY_REGISTERED: 'このPAKはすでに管理bundleに登録されています。',
    COMPANION_ALREADY_REGISTERED: '選択した候補は別の管理bundleに登録済みです。',
    APPROVAL_STALE_OR_MISSING:
      'Preview後に状態が変わったか、承認が一致しません。もう一度Previewしてください。',
    METADATA_RECORD_EXISTS: '同じ登録記録がすでにあります。',
    METADATA_STATE_UNSAFE: 'PalGuardの記録フォルダを安全に使えません。',
    METADATA_WRITE_FAILED: '登録記録を書き込めませんでした。',
    METADATA_VERIFY_FAILED: '登録記録の検証に失敗しました。',
    BUNDLE_RECORD_CORRUPT: '登録記録が壊れているか改変されています。安全のため利用を停止しました。',
    BUNDLE_NOT_FOUND: '登録が見つかりません。',
    BUNDLE_NOT_VALID: '登録内容が現在の状態と一致しないため、操作できません。',
    ENABLED_TXT_BYPASSES_MODS_TXT:
      'このMODフォルダにenabled.txtがあり、mods.txtの設定が無視されるため変更できません。',
    COMPANION_OUTSIDE_AUTHORITY_ROOT:
      'Lua/ネイティブが、管理対象のUE4SS Modsフォルダの外にあります。',
    COMPANION_LAYOUT_UNSUPPORTED:
      'Lua/ネイティブの配置が公式の形（Scripts/main.lua または dlls/*.dll）ではありません。',
    COMPANION_MOD_FOLDER_NOT_OBSERVED: 'MODフォルダを確認できません。',
    UE4SS_ROOT_NOT_UNIQUE: 'UE4SSの配置が1つに定まりません。',
    OFFICIAL_LOADER_UE4SS_PRESENT:
      '公式MODローダーのUE4SSも存在し、どのmods.txtが使われるか確定できません。',
    CONTROLLING_MODS_TXT_REDIRECT:
      'UE4SS-settings.iniのControllingModsTxtで別のmods.txtが指定されています。',
    MULTIPLE_MODS_DIRECTORIES: 'UE4SS-settings.iniで複数のModsフォルダが設定されています。',
    UE4SS_LOG_MISSING:
      'UE4SS.logがありません。Palworldを一度起動してUE4SSが実際に使ったmods.txtを記録してから確認してください。',
    UE4SS_LOG_UNREADABLE: 'UE4SS.logを安全に読み取れません。',
    UE4SS_LOG_EVIDENCE_INCOMPLETE:
      '前回の起動記録（UE4SS.log）から、使われたmods.txtを特定できません。',
    UE4SS_MODS_PATHS_ACTIVE_IN_LAST_RUN: '前回の起動でUE4SS_MODS_PATHSが使われていました。',
    MULTIPLE_MODS_DIRECTORIES_IN_LAST_RUN: '前回の起動で複数のModsフォルダが使われていました。',
    LAST_RUN_MODS_DIRECTORY_MISMATCH:
      '前回の起動で使われたModsフォルダが、このmods.txtのフォルダと一致しません。',
    LAST_RUN_MODS_TXT_MISMATCH: '前回の起動で使われたmods.txtが、このmods.txtと一致しません。',
    MODS_FOLDER_PATH_REDIRECT:
      'UE4SS-settings.iniのModsFolderPathで別のModsフォルダが指定されています。',
    UE4SS_WORKING_DIRECTORY_REDIRECT:
      'UE4SSのゲーム別設定フォルダがあり、使われるModsフォルダが変わります。',
    UE4SS_MODS_PATHS_ENVIRONMENT_SET:
      '環境変数UE4SS_MODS_PATHSが設定されており、Modsフォルダを確定できません。',
    MODS_TXT_MISSING: 'mods.txtがありません（PalGuardは新規作成しません）。',
    MODS_TXT_DUPLICATE_ENTRY: 'mods.txtに同じMODの行が複数あります。',
    MODS_TXT_MALFORMED_LINE: 'mods.txtに解釈できない行があります。',
    MODS_TXT_ENCODING_UNSUPPORTED: 'mods.txtの文字コードに対応していません（UTF-8のみ）。',
    PAK_STEP_NOT_PREPARED: 'PAKの切り替えを準備できませんでした。',
    CONFIG_CHANGED_SINCE_PREVIEW:
      'Preview後に設定ファイルが変更されました。もう一度Previewしてください。',
    UNFINISHED_TRANSACTION_RECOVERY_REQUIRED: '未完了の変更があります。先に復旧してください。',
    WRITE_BLOCKED_GAME_RUNNING:
      'Palworld（またはサーバー）が起動中です。終了してから実行してください。',
    WRITE_BLOCKED_PROCESS_STATE_UNVERIFIED: 'Palworldが停止しているか確認できません。',
    INVALID_ACTION: '操作が不正です。',
    UNSUPPORTED_COMPANION_MUTATION:
      'Lua/ネイティブのファイル自体の更新・削除は未対応です（有効化/無効化はmods.txtで行えます）。',
    ALREADY_ENABLED: 'すでに有効です。',
    ALREADY_DISABLED: 'すでに無効です。',
    ROOT_IDENTITY_MISMATCH: '登録時と異なるPalworldフォルダです。',
    ANCHOR_MISSING: '登録したPAKが見つかりません。',
    ANCHOR_CHANGED: '登録したPAKの内容が変わりました（更新後は再登録が必要です）。',
    ANCHOR_STATE_AMBIGUOUS: '有効版と無効版のPAKが両方あり、状態を判断できません。',
    ANCHOR_UNREADABLE: '登録したPAKを読み取れません。',
    ANCHOR_PROVENANCE_NOT_FOUND: 'PAKのPalGuard管理記録が見つかりません。',
    COMPANION_CHANGED: '登録したcomponentの内容が変わりました。',
    COMPANION_MISSING: '登録したcomponentが見つかりません。',
    COMPANION_UNREADABLE: '登録したcomponentを読み取れません。'
  }
  const label = labels[base] ?? '確認できない理由があります。'
  return detail === undefined ? label : `${label}（${detail}）`
}

export function wholeModRoleLabel(role: ComponentFingerprint['role']): string {
  return role === 'logic-mod-pak'
    ? 'LogicMod PAK'
    : role === 'lua'
      ? 'Lua script'
      : 'ネイティブ(DLL)'
}

export function wholeModOperationLabel(operation: WholeModOperation['operation']): string {
  return { enable: '有効化', disable: '無効化', update: '更新', uninstall: 'アンインストール' }[
    operation
  ]
}
