// Profile / desired-state DTOs. Planning and authority are backend-owned; a
// plan never applies anything and only hands item ids to existing previews.

export interface ProfileEntry {
  readonly slotRef: string
  readonly technology: 'manual-pak' | 'logic-mod'
  readonly desired: 'enabled' | 'disabled'
}

export interface ProfileSummary {
  readonly profileId: string
  readonly name: string
  readonly entryCount: number
  readonly createdAtUnix: number
}

export interface ProfileList {
  readonly status: 'OK' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly profiles: readonly ProfileSummary[]
}

export interface ProfileWriteResult {
  readonly status: 'SAVED' | 'DELETED' | 'BLOCKED'
  readonly profileId: string | null
  readonly blockers: readonly string[]
}

export interface PlannedChange {
  readonly slotRef: string
  readonly technology: string
  readonly itemId: string | null
  readonly currentState: 'enabled' | 'disabled' | 'not-installed' | 'collision'
  readonly desiredState: 'enabled' | 'disabled'
  readonly operation:
    | 'MANUAL_PAK_ENABLE'
    | 'MANUAL_PAK_DISABLE'
    | 'LOGIC_MOD_PAK_ENABLE'
    | 'LOGIC_MOD_PAK_DISABLE'
    | 'UNSUPPORTED'
  readonly currentRef: string | null
  readonly resultRef: string | null
  readonly backupTarget: string | null
  readonly blockers: readonly string[]
  readonly warnings: readonly string[]
}

export interface ProfilePlan {
  readonly status: 'NO_CHANGES' | 'READY_FOR_PREVIEW' | 'BLOCKED'
  readonly profileId: string
  readonly profileName: string
  readonly blockers: readonly string[]
  readonly changes: readonly PlannedChange[]
  readonly unchangedCount: number
  readonly unlistedRefs: readonly string[]
  readonly backupTargets: readonly string[]
  readonly diagnostics: {
    readonly dependencyObserved: number
    readonly missingPrerequisites: readonly string[]
    readonly conflictCandidates: readonly string[]
    readonly unresolvedRelations: readonly string[]
  }
  readonly loadOrder: {
    readonly currentOrder: 'NOT_OBSERVED'
    readonly mutation: 'UNSUPPORTED_IN_1_0'
    readonly recommendation: 'HARD_CONSTRAINTS_ONLY'
  }
  readonly handoff: {
    readonly manualPakBatchEnable: readonly string[]
    readonly manualPakBatchDisable: readonly string[]
    readonly logicModToggles: readonly string[]
  }
  readonly applyAuthority: 'NONE_USE_EXISTING_PREVIEW_AND_APPROVAL'
}

type JsonObject = Readonly<Record<string, unknown>>

function object(value: unknown): JsonObject {
  if (typeof value !== 'object' || value === null || Array.isArray(value))
    throw new Error('Profile DTO is not an object.')
  return value as JsonObject
}

function exactKeys(value: JsonObject, keys: readonly string[]): void {
  const actual = Object.keys(value).sort()
  const expected = [...keys].sort()
  if (actual.length !== expected.length || actual.some((key, index) => key !== expected[index])) {
    throw new Error('Profile DTO fields are unexpected.')
  }
}

function text(value: unknown): string {
  if (typeof value !== 'string' || value.length > 2048)
    throw new Error('Profile DTO text is invalid.')
  return value
}

function nullableText(value: unknown): string | null {
  return value === null ? null : text(value)
}

function texts(value: unknown, max = 1024): readonly string[] {
  if (!Array.isArray(value) || value.length > max) throw new Error('Profile DTO list is invalid.')
  return value.map(text)
}

function count(value: unknown): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0)
    throw new Error('Profile DTO number is invalid.')
  return value
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T {
  const candidate = text(value)
  if (!(allowed as readonly string[]).includes(candidate))
    throw new Error('Profile DTO state is unexpected.')
  return candidate as T
}

export function parseProfileList(value: unknown): ProfileList {
  const record = object(value)
  exactKeys(record, ['status', 'blockers', 'profiles'])
  if (!Array.isArray(record.profiles) || record.profiles.length > 256)
    throw new Error('Profile list is invalid.')
  return {
    status: oneOf(record.status, ['OK', 'BLOCKED'] as const),
    blockers: texts(record.blockers),
    profiles: record.profiles.map((entry) => {
      const profile = object(entry)
      exactKeys(profile, ['profileId', 'name', 'entryCount', 'createdAtUnix'])
      return {
        profileId: text(profile.profileId),
        name: text(profile.name),
        entryCount: count(profile.entryCount),
        createdAtUnix: count(profile.createdAtUnix)
      }
    })
  }
}

export function parseProfileWriteResult(value: unknown): ProfileWriteResult {
  const record = object(value)
  exactKeys(record, ['status', 'profileId', 'blockers'])
  return {
    status: oneOf(record.status, ['SAVED', 'DELETED', 'BLOCKED'] as const),
    profileId: nullableText(record.profileId),
    blockers: texts(record.blockers)
  }
}

function change(value: unknown): PlannedChange {
  const record = object(value)
  exactKeys(record, [
    'slotRef',
    'technology',
    'itemId',
    'currentState',
    'desiredState',
    'operation',
    'currentRef',
    'resultRef',
    'backupTarget',
    'blockers',
    'warnings'
  ])
  const parsed: PlannedChange = {
    slotRef: text(record.slotRef),
    technology: text(record.technology),
    itemId: nullableText(record.itemId),
    currentState: oneOf(record.currentState, [
      'enabled',
      'disabled',
      'not-installed',
      'collision'
    ] as const),
    desiredState: oneOf(record.desiredState, ['enabled', 'disabled'] as const),
    operation: oneOf(record.operation, [
      'MANUAL_PAK_ENABLE',
      'MANUAL_PAK_DISABLE',
      'LOGIC_MOD_PAK_ENABLE',
      'LOGIC_MOD_PAK_DISABLE',
      'UNSUPPORTED'
    ] as const),
    currentRef: nullableText(record.currentRef),
    resultRef: nullableText(record.resultRef),
    backupTarget: nullableText(record.backupTarget),
    blockers: texts(record.blockers),
    warnings: texts(record.warnings)
  }
  if (
    parsed.blockers.length > 0 &&
    (parsed.operation !== 'UNSUPPORTED' || parsed.backupTarget !== null)
  ) {
    throw new Error('A blocked profile change cannot carry an operation.')
  }
  return parsed
}

export function parseProfilePlan(value: unknown): ProfilePlan {
  const record = object(value)
  exactKeys(record, [
    'status',
    'profileId',
    'profileName',
    'blockers',
    'changes',
    'unchangedCount',
    'unlistedRefs',
    'backupTargets',
    'diagnostics',
    'loadOrder',
    'handoff',
    'applyAuthority'
  ])
  if (!Array.isArray(record.changes) || record.changes.length > 512)
    throw new Error('Profile changes are invalid.')
  const diagnostics = object(record.diagnostics)
  exactKeys(diagnostics, [
    'dependencyObserved',
    'missingPrerequisites',
    'conflictCandidates',
    'unresolvedRelations'
  ])
  const loadOrder = object(record.loadOrder)
  exactKeys(loadOrder, ['currentOrder', 'mutation', 'recommendation'])
  const handoff = object(record.handoff)
  exactKeys(handoff, ['manualPakBatchEnable', 'manualPakBatchDisable', 'logicModToggles'])
  const status = oneOf(record.status, ['NO_CHANGES', 'READY_FOR_PREVIEW', 'BLOCKED'] as const)
  const blockers = texts(record.blockers)
  const handoffCount = [
    handoff.manualPakBatchEnable,
    handoff.manualPakBatchDisable,
    handoff.logicModToggles
  ]
    .map((value) => texts(value).length)
    .reduce((sum, value) => sum + value, 0)
  if (
    (blockers.length > 0 || status !== 'READY_FOR_PREVIEW') &&
    (handoffCount > 0 || texts(record.backupTargets).length > 0)
  ) {
    throw new Error('A blocked profile plan cannot hand off operations.')
  }
  return {
    status,
    profileId: text(record.profileId),
    profileName: text(record.profileName),
    blockers,
    changes: record.changes.map(change),
    unchangedCount: count(record.unchangedCount),
    unlistedRefs: texts(record.unlistedRefs),
    backupTargets: texts(record.backupTargets),
    diagnostics: {
      dependencyObserved: count(diagnostics.dependencyObserved),
      missingPrerequisites: texts(diagnostics.missingPrerequisites),
      conflictCandidates: texts(diagnostics.conflictCandidates),
      unresolvedRelations: texts(diagnostics.unresolvedRelations)
    },
    loadOrder: {
      currentOrder: oneOf(loadOrder.currentOrder, ['NOT_OBSERVED'] as const),
      mutation: oneOf(loadOrder.mutation, ['UNSUPPORTED_IN_1_0'] as const),
      recommendation: oneOf(loadOrder.recommendation, ['HARD_CONSTRAINTS_ONLY'] as const)
    },
    handoff: {
      manualPakBatchEnable: texts(handoff.manualPakBatchEnable),
      manualPakBatchDisable: texts(handoff.manualPakBatchDisable),
      logicModToggles: texts(handoff.logicModToggles)
    },
    applyAuthority: oneOf(record.applyAuthority, [
      'NONE_USE_EXISTING_PREVIEW_AND_APPROVAL'
    ] as const)
  }
}

/** Current PAK slots derived from scan items (enabled-form slot reference). */
export function currentProfileEntries(
  items: readonly {
    readonly technologyCandidate: string
    readonly relativePath: string
    readonly kind: string
  }[]
): readonly ProfileEntry[] {
  const entries = new Map<string, ProfileEntry>()
  for (const item of items) {
    if (
      (item.technologyCandidate !== 'manual-pak' && item.technologyCandidate !== 'logic-mod') ||
      item.kind.toLocaleLowerCase() === 'directory'
    )
      continue
    const path = item.relativePath.replaceAll('/', '\\')
    const lower = path.toLocaleLowerCase()
    const disabled = lower.endsWith('.pak.disabled')
    if (!disabled && !lower.endsWith('.pak')) continue
    const slotRef = disabled ? path.slice(0, -'.disabled'.length) : path
    const key = slotRef.toLocaleLowerCase()
    if (entries.has(key)) {
      entries.delete(key) // collision: never guess a desired state
      continue
    }
    entries.set(key, {
      slotRef,
      technology: item.technologyCandidate === 'logic-mod' ? 'logic-mod' : 'manual-pak',
      desired: disabled ? 'disabled' : 'enabled'
    })
  }
  return [...entries.values()].sort((a, b) => a.slotRef.localeCompare(b.slotRef))
}

export function profileReasonLabel(code: string): string {
  const [base, detail] = code.split(':', 2)
  const labels: Readonly<Record<string, string>> = {
    INVENTORY_INCOMPLETE: '検出が不完全なため、差分を確定できません。再スキャンしてください。',
    NOT_INSTALLED: '現在インストールされていません（プロファイルからのインストールは行いません）。',
    STATE_COLLISION: '有効版と無効版が両方あり、どちらが正しいか判断できません。',
    UNSUPPORTED_LOCATION: 'この場所のPAKはPalGuardの有効化/無効化の対象外です。',
    TECHNOLOGY_MISMATCH: '保存時と種類が異なります。',
    WHOLE_MOD_STATE_UNAVAILABLE:
      'MOD全体（bundle）の登録状態を安全に確認できないため、プロファイルの操作を停止しました。',
    WHOLE_MOD_COMPANION_UNSUPPORTED:
      'Lua/ネイティブを含む管理bundleのPAKです。分断を防ぐため、「MOD全体を有効化/無効化」から操作してください。',
    CONFLICT_CANDIDATE_UNRESOLVED: '競合候補があります。どちらを優先するかはPalGuardは決めません。',
    REQUIRED_BY: 'ほかの項目がこれを必要としている可能性があります。',
    PROFILE_NAME_INVALID: 'プロファイル名を1〜64文字で入力してください。',
    PROFILE_ENTRY_COUNT_INVALID: '保存できる項目がありません。',
    PROFILE_ENTRY_INVALID: '保存できない項目が含まれています。',
    PROFILE_ENTRY_DUPLICATE: '同じPAKが重複しています。',
    PROFILE_RECORD_CORRUPT:
      'プロファイル記録が壊れているか改変されています。安全のため利用を停止しました。',
    PROFILE_NOT_FOUND: 'プロファイルが見つかりません。',
    METADATA_STATE_UNSAFE: 'PalGuardの記録フォルダを安全に使えません。',
    METADATA_RECORD_EXISTS: '同じ記録がすでにあります。',
    METADATA_WRITE_FAILED: '記録を書き込めませんでした。'
  }
  const label = labels[base] ?? '確認できない理由があります。'
  return detail === undefined ? label : `${label}（${detail}）`
}

export function profileOperationLabel(operation: PlannedChange['operation']): string {
  return {
    MANUAL_PAK_ENABLE: 'Manual PAKを有効化',
    MANUAL_PAK_DISABLE: 'Manual PAKを無効化',
    LOGIC_MOD_PAK_ENABLE: 'LogicMod PAKを有効化',
    LOGIC_MOD_PAK_DISABLE: 'LogicMod PAKを無効化',
    UNSUPPORTED: '実行できません'
  }[operation]
}
