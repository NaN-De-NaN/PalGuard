// UE4SS mods.txt / config-edit DTOs. Authority and ordering decisions are
// made by the backend; these parsers only reject unexpected shapes.

export interface ModsTxtEntry {
  readonly lineNumber: number
  readonly name: string
  readonly enabled: boolean
  readonly kind: 'builtin' | 'keybinds' | 'mod'
  readonly installed: boolean
  readonly enabledTxt: boolean
  readonly reorderable: boolean
}

export interface ModsTxtView {
  readonly status: 'AUTHORITATIVE' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly modsTxtRef: string | null
  readonly entries: readonly ModsTxtEntry[]
  readonly loadOrderAuthority: 'UE4SS_MODS_TXT_ORDER'
}

export interface LoadOrderPreview {
  readonly status: 'READY' | 'NO_CHANGE' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly modsTxtRef: string | null
  readonly beforeOrder: readonly string[]
  readonly afterOrder: readonly string[]
  readonly backupTargets: readonly string[]
  readonly approvalDigest: string | null
  readonly restartRequired: boolean
}

export interface ConfigEditResult {
  readonly status: string
  readonly operationId: string | null
  readonly blockers: readonly string[]
  readonly restartRequired: boolean
}

export interface ConfigRecoveryList {
  readonly status: string
  readonly entries: readonly {
    readonly operationId: string
    readonly kind: string
    readonly targetRef: string
    readonly phase: string
    readonly linkedPak: boolean
  }[]
}

type JsonObject = Readonly<Record<string, unknown>>

function object(value: unknown): JsonObject {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new Error('mods.txt DTO is not an object.')
  }
  return value as JsonObject
}

function exactKeys(value: JsonObject, keys: readonly string[]): void {
  const actual = Object.keys(value).sort()
  const expected = [...keys].sort()
  if (actual.length !== expected.length || actual.some((key, index) => key !== expected[index])) {
    throw new Error('mods.txt DTO fields are unexpected.')
  }
}

function text(value: unknown): string {
  if (typeof value !== 'string' || value.length > 2048)
    throw new Error('mods.txt DTO text is invalid.')
  return value
}

function nullableText(value: unknown): string | null {
  return value === null ? null : text(value)
}

function texts(value: unknown): readonly string[] {
  if (!Array.isArray(value) || value.length > 512) throw new Error('mods.txt DTO list is invalid.')
  return value.map(text)
}

function bool(value: unknown): boolean {
  if (typeof value !== 'boolean') throw new Error('mods.txt DTO flag is invalid.')
  return value
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T {
  const candidate = text(value)
  if (!(allowed as readonly string[]).includes(candidate))
    throw new Error('mods.txt DTO state is unexpected.')
  return candidate as T
}

export function parseModsTxtView(value: unknown): ModsTxtView {
  const record = object(value)
  exactKeys(record, ['status', 'blockers', 'modsTxtRef', 'entries', 'loadOrderAuthority'])
  if (!Array.isArray(record.entries) || record.entries.length > 512)
    throw new Error('mods.txt entries are invalid.')
  return {
    status: oneOf(record.status, ['AUTHORITATIVE', 'BLOCKED'] as const),
    blockers: texts(record.blockers),
    modsTxtRef: nullableText(record.modsTxtRef),
    entries: record.entries.map((entry) => {
      const item = object(entry)
      exactKeys(item, [
        'lineNumber',
        'name',
        'enabled',
        'kind',
        'installed',
        'enabledTxt',
        'reorderable'
      ])
      const lineNumber = item.lineNumber
      if (typeof lineNumber !== 'number' || !Number.isSafeInteger(lineNumber) || lineNumber < 1) {
        throw new Error('mods.txt line number is invalid.')
      }
      const kind = oneOf(item.kind, ['builtin', 'keybinds', 'mod'] as const)
      const reorderable = bool(item.reorderable)
      if (reorderable && kind !== 'mod') throw new Error('Only mod entries can be reorderable.')
      return {
        lineNumber,
        name: text(item.name),
        enabled: bool(item.enabled),
        kind,
        installed: bool(item.installed),
        enabledTxt: bool(item.enabledTxt),
        reorderable
      }
    }),
    loadOrderAuthority: oneOf(record.loadOrderAuthority, ['UE4SS_MODS_TXT_ORDER'] as const)
  }
}

export function parseLoadOrderPreview(value: unknown): LoadOrderPreview {
  const record = object(value)
  exactKeys(record, [
    'status',
    'blockers',
    'modsTxtRef',
    'beforeOrder',
    'afterOrder',
    'backupTargets',
    'approvalDigest',
    'restartRequired'
  ])
  const status = oneOf(record.status, ['READY', 'NO_CHANGE', 'BLOCKED'] as const)
  const approvalDigest = nullableText(record.approvalDigest)
  if ((status === 'READY') !== (approvalDigest !== null))
    throw new Error('Load-order approval binding is inconsistent.')
  return {
    status,
    blockers: texts(record.blockers),
    modsTxtRef: nullableText(record.modsTxtRef),
    beforeOrder: texts(record.beforeOrder),
    afterOrder: texts(record.afterOrder),
    backupTargets: texts(record.backupTargets),
    approvalDigest,
    restartRequired: bool(record.restartRequired)
  }
}

export function parseConfigEditResult(value: unknown): ConfigEditResult {
  const record = object(value)
  exactKeys(record, ['status', 'operationId', 'blockers', 'restartRequired'])
  return {
    status: text(record.status),
    operationId: nullableText(record.operationId),
    blockers: texts(record.blockers),
    restartRequired: bool(record.restartRequired)
  }
}

export function parseConfigRecoveryList(value: unknown): ConfigRecoveryList {
  const record = object(value)
  exactKeys(record, ['status', 'entries'])
  if (!Array.isArray(record.entries) || record.entries.length > 256)
    throw new Error('Recovery entries are invalid.')
  return {
    status: text(record.status),
    entries: record.entries.map((entry) => {
      const item = object(entry)
      exactKeys(item, ['operationId', 'kind', 'targetRef', 'phase', 'linkedPak'])
      return {
        operationId: text(item.operationId),
        kind: text(item.kind),
        targetRef: text(item.targetRef),
        phase: text(item.phase),
        linkedPak: bool(item.linkedPak)
      }
    })
  }
}

/** Move one reorderable entry up (-1) or down (+1) within the reorderable list. */
export function moveEntry(
  order: readonly string[],
  name: string,
  delta: -1 | 1
): readonly string[] {
  const index = order.indexOf(name)
  const target = index + delta
  if (index < 0 || target < 0 || target >= order.length) return order
  const next = [...order]
  const moved = next[index]
  const swapped = next[target]
  if (moved === undefined || swapped === undefined) return order
  next[index] = swapped
  next[target] = moved
  return next
}
