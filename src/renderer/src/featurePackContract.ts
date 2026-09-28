// DTO parsers for the Safety Center / comparison feature pack. Every backend
// response is validated for shape before use; authority decisions stay in the
// backend and none of these values grants write, restore, or delete power.

type JsonObject = Readonly<Record<string, unknown>>

function object(value: unknown, label: string): JsonObject {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new Error(`${label} is not an object.`)
  }
  return value as JsonObject
}

function exactKeys(value: JsonObject, keys: readonly string[], label: string): void {
  const actual = Object.keys(value).sort()
  const expected = [...keys].sort()
  if (actual.length !== expected.length || actual.some((key, index) => key !== expected[index])) {
    throw new Error(`${label} fields are unexpected.`)
  }
}

function text(value: unknown, max = 2048): string {
  if (typeof value !== 'string' || value.length > max) throw new Error('DTO text is invalid.')
  return value
}

function nullableText(value: unknown): string | null {
  return value === null ? null : text(value)
}

function texts(value: unknown, max = 1024): readonly string[] {
  if (!Array.isArray(value) || value.length > max) throw new Error('DTO list is invalid.')
  return value.map((entry) => text(entry))
}

function bool(value: unknown): boolean {
  if (typeof value !== 'boolean') throw new Error('DTO flag is invalid.')
  return value
}

function count(value: unknown): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) {
    throw new Error('DTO number is invalid.')
  }
  return value
}

function nullableCount(value: unknown): number | null {
  return value === null ? null : count(value)
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T {
  const candidate = text(value)
  if (!(allowed as readonly string[]).includes(candidate))
    throw new Error('DTO state is unexpected.')
  return candidate as T
}

function list<T>(value: unknown, parse: (entry: unknown) => T, max = 1024): readonly T[] {
  if (!Array.isArray(value) || value.length > max) throw new Error('DTO list is invalid.')
  return value.map(parse)
}

// ---------------------------------------------------------------------------
// Update Checker

export type UpdateStatus =
  | 'UP_TO_DATE'
  | 'UPDATE_AVAILABLE'
  | 'CHECK_FAILED'
  | 'UNSUPPORTED_VERSION'

export interface UpdateCheckResult {
  readonly status: UpdateStatus
  readonly currentVersion: string
  readonly latestVersion: string | null
  readonly latestTag: string | null
  readonly publishedAt: string | null
  readonly releasePageAvailable: boolean
  readonly reason: string | null
  readonly installAuthority: 'NONE_NOTIFY_ONLY'
}

export function parseUpdateCheck(value: unknown): UpdateCheckResult {
  const record = object(value, 'Update check')
  exactKeys(
    record,
    [
      'status',
      'currentVersion',
      'latestVersion',
      'latestTag',
      'publishedAt',
      'releasePageAvailable',
      'reason',
      'installAuthority'
    ],
    'Update check'
  )
  return {
    status: oneOf(record.status, [
      'UP_TO_DATE',
      'UPDATE_AVAILABLE',
      'CHECK_FAILED',
      'UNSUPPORTED_VERSION'
    ] as const),
    currentVersion: text(record.currentVersion, 64),
    latestVersion: nullableText(record.latestVersion),
    latestTag: nullableText(record.latestTag),
    publishedAt: nullableText(record.publishedAt),
    releasePageAvailable: bool(record.releasePageAvailable),
    reason: nullableText(record.reason),
    installAuthority: oneOf(record.installAuthority, ['NONE_NOTIFY_ONLY'] as const)
  }
}

export const updateStatusLabels: Readonly<Record<UpdateStatus, string>> = {
  UP_TO_DATE: '最新版を使用しています',
  UPDATE_AVAILABLE: '新しいバージョンがあります',
  CHECK_FAILED: '確認できませんでした（PalGuardの他の機能はそのまま使えます）',
  UNSUPPORTED_VERSION: 'バージョン形式を比較できませんでした'
}

// ---------------------------------------------------------------------------
// Scan snapshots (History / Known-good / Post-update)

export interface SnapshotSummary {
  readonly snapshotId: string
  readonly kind: 'history' | 'known-good'
  readonly palguardVersion: string
  readonly createdAtUnix: number
  readonly itemCount: number
  readonly relationshipCount: number
}

function parseSnapshotSummary(value: unknown): SnapshotSummary {
  const record = object(value, 'Snapshot')
  exactKeys(
    record,
    ['snapshotId', 'kind', 'palguardVersion', 'createdAtUnix', 'itemCount', 'relationshipCount'],
    'Snapshot'
  )
  return {
    snapshotId: text(record.snapshotId, 128),
    kind: oneOf(record.kind, ['history', 'known-good'] as const),
    palguardVersion: text(record.palguardVersion, 64),
    createdAtUnix: count(record.createdAtUnix),
    itemCount: count(record.itemCount),
    relationshipCount: count(record.relationshipCount)
  }
}

export interface SnapshotList {
  readonly status: 'OK' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly snapshots: readonly SnapshotSummary[]
}

export function parseSnapshotList(value: unknown): SnapshotList {
  const record = object(value, 'Snapshot list')
  exactKeys(record, ['status', 'blockers', 'snapshots'], 'Snapshot list')
  return {
    status: oneOf(record.status, ['OK', 'BLOCKED'] as const),
    blockers: texts(record.blockers),
    snapshots: list(record.snapshots, parseSnapshotSummary, 256)
  }
}

export interface SnapshotWrite {
  readonly status: 'RECORDED' | 'NOT_RECORDED'
  readonly snapshot: SnapshotSummary | null
  readonly blockers: readonly string[]
}

export function parseSnapshotWrite(value: unknown): SnapshotWrite {
  const record = object(value, 'Snapshot write')
  exactKeys(record, ['status', 'snapshot', 'blockers'], 'Snapshot write')
  const status = oneOf(record.status, ['RECORDED', 'NOT_RECORDED'] as const)
  const snapshot = record.snapshot === null ? null : parseSnapshotSummary(record.snapshot)
  if ((status === 'RECORDED') !== (snapshot !== null))
    throw new Error('Snapshot write is inconsistent.')
  return { status, snapshot, blockers: texts(record.blockers) }
}

export type ChangeKind = 'ADDED' | 'REMOVED' | 'CHANGED' | 'UNCHANGED'
const CHANGES = ['ADDED', 'REMOVED', 'CHANGED', 'UNCHANGED'] as const

export interface ItemDifference {
  readonly itemRef: string
  readonly technology: string
  readonly change: ChangeKind
  readonly beforeState: string | null
  readonly afterState: string | null
  readonly loaderOrPrerequisite: boolean
  readonly newlyAmbiguous: boolean
}

export interface RelationshipDifference {
  readonly relationshipRef: string
  readonly relation: string
  readonly change: ChangeKind
  readonly beforeStatus: string | null
  readonly afterStatus: string | null
}

export interface SnapshotComparison {
  readonly status: 'COMPARED' | 'CURRENT_SCAN_INCOMPLETE' | 'NO_BASELINE' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly baseline: SnapshotSummary | null
  readonly currentComplete: boolean
  readonly rootIdentityChanged: boolean
  readonly palguardVersionChanged: boolean
  readonly items: readonly ItemDifference[]
  readonly relationships: readonly RelationshipDifference[]
  readonly added: number
  readonly removed: number
  readonly changed: number
  readonly unchanged: number
  readonly causeDetermined: false
}

export function parseSnapshotComparison(value: unknown): SnapshotComparison {
  const record = object(value, 'Snapshot comparison')
  exactKeys(
    record,
    [
      'status',
      'blockers',
      'baseline',
      'currentComplete',
      'rootIdentityChanged',
      'palguardVersionChanged',
      'items',
      'relationships',
      'added',
      'removed',
      'changed',
      'unchanged',
      'causeDetermined'
    ],
    'Snapshot comparison'
  )
  if (record.causeDetermined !== false) throw new Error('A comparison must not determine a cause.')
  return {
    status: oneOf(record.status, [
      'COMPARED',
      'CURRENT_SCAN_INCOMPLETE',
      'NO_BASELINE',
      'BLOCKED'
    ] as const),
    blockers: texts(record.blockers),
    baseline: record.baseline === null ? null : parseSnapshotSummary(record.baseline),
    currentComplete: bool(record.currentComplete),
    rootIdentityChanged: bool(record.rootIdentityChanged),
    palguardVersionChanged: bool(record.palguardVersionChanged),
    items: list(
      record.items,
      (entry) => {
        const item = object(entry, 'Item difference')
        exactKeys(
          item,
          [
            'itemRef',
            'technology',
            'change',
            'beforeState',
            'afterState',
            'loaderOrPrerequisite',
            'newlyAmbiguous'
          ],
          'Item difference'
        )
        return {
          itemRef: text(item.itemRef),
          technology: text(item.technology, 64),
          change: oneOf(item.change, CHANGES),
          beforeState: nullableText(item.beforeState),
          afterState: nullableText(item.afterState),
          loaderOrPrerequisite: bool(item.loaderOrPrerequisite),
          newlyAmbiguous: bool(item.newlyAmbiguous)
        }
      },
      1024
    ),
    relationships: list(
      record.relationships,
      (entry) => {
        const relation = object(entry, 'Relationship difference')
        exactKeys(
          relation,
          ['relationshipRef', 'relation', 'change', 'beforeStatus', 'afterStatus'],
          'Relationship difference'
        )
        return {
          relationshipRef: text(relation.relationshipRef),
          relation: text(relation.relation, 64),
          change: oneOf(relation.change, CHANGES),
          beforeStatus: nullableText(relation.beforeStatus),
          afterStatus: nullableText(relation.afterStatus)
        }
      },
      1024
    ),
    added: count(record.added),
    removed: count(record.removed),
    changed: count(record.changed),
    unchanged: count(record.unchanged),
    causeDetermined: false
  }
}

export const changeLabels: Readonly<Record<ChangeKind, string>> = {
  ADDED: '前回から増えた',
  REMOVED: '前回から減った',
  CHANGED: '内容が変わった',
  UNCHANGED: '変化なし'
}

// ---------------------------------------------------------------------------
// Backup Browser

export interface BackupRecord {
  readonly recordKind: 'record' | 'namespace' | 'malformed' | 'unknown'
  readonly namespace: string
  readonly operation: string
  readonly recordId: string
  readonly timestampUnix: number | null
  readonly targetMatch: 'THIS_TARGET' | 'OTHER_TARGET' | 'NOT_RECORDED'
  readonly targetRefs: readonly string[]
  readonly backupSize: number | null
  readonly backupSha256: string | null
  readonly phase: string
  readonly recoveryRequired: boolean
  readonly entryCount: number | null
  readonly reasons: readonly string[]
}

export interface BackupBrowserView {
  readonly status: 'NO_STATE' | 'OK' | 'ATTENTION' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly recoveryRequired: boolean
  readonly records: readonly BackupRecord[]
  readonly restoreAuthority: 'NONE'
  readonly deleteAuthority: 'NONE'
}

export function parseBackupBrowser(value: unknown): BackupBrowserView {
  const record = object(value, 'Backup browser')
  exactKeys(
    record,
    ['status', 'blockers', 'recoveryRequired', 'records', 'restoreAuthority', 'deleteAuthority'],
    'Backup browser'
  )
  return {
    status: oneOf(record.status, ['NO_STATE', 'OK', 'ATTENTION', 'BLOCKED'] as const),
    blockers: texts(record.blockers),
    recoveryRequired: bool(record.recoveryRequired),
    records: list(
      record.records,
      (entry) => {
        const item = object(entry, 'Backup record')
        exactKeys(
          item,
          [
            'recordKind',
            'namespace',
            'operation',
            'recordId',
            'timestampUnix',
            'targetMatch',
            'targetRefs',
            'backupSize',
            'backupSha256',
            'phase',
            'recoveryRequired',
            'entryCount',
            'reasons'
          ],
          'Backup record'
        )
        return {
          recordKind: oneOf(item.recordKind, [
            'record',
            'namespace',
            'malformed',
            'unknown'
          ] as const),
          namespace: text(item.namespace, 128),
          operation: text(item.operation, 128),
          recordId: text(item.recordId, 256),
          timestampUnix: nullableCount(item.timestampUnix),
          targetMatch: oneOf(item.targetMatch, [
            'THIS_TARGET',
            'OTHER_TARGET',
            'NOT_RECORDED'
          ] as const),
          targetRefs: texts(item.targetRefs, 8),
          backupSize: nullableCount(item.backupSize),
          backupSha256: nullableText(item.backupSha256),
          phase: text(item.phase, 64),
          recoveryRequired: bool(item.recoveryRequired),
          entryCount: nullableCount(item.entryCount),
          reasons: texts(item.reasons, 16)
        }
      },
      512
    ),
    restoreAuthority: oneOf(record.restoreAuthority, ['NONE'] as const),
    deleteAuthority: oneOf(record.deleteAuthority, ['NONE'] as const)
  }
}

// ---------------------------------------------------------------------------
// Safe Cleanup Preview

export type CleanupClassification =
  | 'PALGUARD_MANAGED'
  | 'EXTERNAL_OR_UNKNOWN'
  | 'UNSUPPORTED'
  | 'AMBIGUOUS'

export interface CleanupCandidate {
  readonly itemRef: string
  readonly relativePath: string
  readonly classification: CleanupClassification
  readonly reasons: readonly string[]
  readonly provenanceRef: string | null
  readonly cleanupRecommended: false
}

export interface CleanupPreview {
  readonly status: 'PREVIEW' | 'INCOMPLETE' | 'BLOCKED'
  readonly blockers: readonly string[]
  readonly candidates: readonly CleanupCandidate[]
  readonly applyAuthority: 'NONE_PREVIEW_ONLY'
}

export function parseCleanupPreview(value: unknown): CleanupPreview {
  const record = object(value, 'Cleanup preview')
  exactKeys(record, ['status', 'blockers', 'candidates', 'applyAuthority'], 'Cleanup preview')
  return {
    status: oneOf(record.status, ['PREVIEW', 'INCOMPLETE', 'BLOCKED'] as const),
    blockers: texts(record.blockers),
    candidates: list(
      record.candidates,
      (entry) => {
        const item = object(entry, 'Cleanup candidate')
        exactKeys(
          item,
          [
            'itemRef',
            'relativePath',
            'classification',
            'reasons',
            'provenanceRef',
            'cleanupRecommended'
          ],
          'Cleanup candidate'
        )
        if (item.cleanupRecommended !== false) throw new Error('Cleanup must never be recommended.')
        return {
          itemRef: text(item.itemRef),
          relativePath: text(item.relativePath),
          classification: oneOf(item.classification, [
            'PALGUARD_MANAGED',
            'EXTERNAL_OR_UNKNOWN',
            'UNSUPPORTED',
            'AMBIGUOUS'
          ] as const),
          reasons: texts(item.reasons, 16),
          provenanceRef: nullableText(item.provenanceRef),
          cleanupRecommended: false as const
        }
      },
      512
    ),
    applyAuthority: oneOf(record.applyAuthority, ['NONE_PREVIEW_ONLY'] as const)
  }
}

export const cleanupClassificationLabels: Readonly<Record<CleanupClassification, string>> = {
  PALGUARD_MANAGED: 'PalGuardが導入した記録あり',
  EXTERNAL_OR_UNKNOWN: '外部または不明（整理の対象にしません）',
  UNSUPPORTED: '未対応の種類（判定しません）',
  AMBIGUOUS: '判定保留（状態が重複・競合候補）'
}

// ---------------------------------------------------------------------------
// Support pack

export interface SupportPackResult {
  readonly filename: string
  readonly files: readonly string[]
}

export function parseSupportPack(value: unknown): SupportPackResult {
  const record = object(value, 'Support pack')
  exactKeys(record, ['filename', 'files'], 'Support pack')
  const filename = text(record.filename, 256)
  if (!/^palguard-support-pack-[0-9]+-[0-9]+-[0-9]+\.zip$/.test(filename)) {
    throw new Error('Support pack filename is unexpected.')
  }
  return { filename, files: texts(record.files, 8) }
}

// ---------------------------------------------------------------------------
// Profile Compare

export type ComparisonClassification =
  | 'UNCHANGED'
  | 'DESIRED_STATE_DIFFERS'
  | 'ONLY_IN_LEFT'
  | 'ONLY_IN_RIGHT'
  | 'BLOCKED'

export interface ProfileComparisonRow {
  readonly slotRef: string
  readonly leftState: string
  readonly rightState: string
  readonly leftTechnology: string | null
  readonly rightTechnology: string | null
  readonly classification: ComparisonClassification
  readonly installed: boolean
  readonly conflictCandidates: readonly string[]
  readonly blockers: readonly string[]
}

export interface ProfileComparison {
  readonly status: 'COMPARED' | 'INCOMPLETE'
  readonly blockers: readonly string[]
  readonly leftKind: 'current' | 'profile'
  readonly leftName: string
  readonly rightName: string
  readonly rows: readonly ProfileComparisonRow[]
  readonly mutationAuthority: 'NONE_READ_ONLY'
}

export function parseProfileComparison(value: unknown): ProfileComparison {
  const record = object(value, 'Profile comparison')
  exactKeys(
    record,
    ['status', 'blockers', 'leftKind', 'leftName', 'rightName', 'rows', 'mutationAuthority'],
    'Profile comparison'
  )
  return {
    status: oneOf(record.status, ['COMPARED', 'INCOMPLETE'] as const),
    blockers: texts(record.blockers),
    leftKind: oneOf(record.leftKind, ['current', 'profile'] as const),
    leftName: text(record.leftName, 256),
    rightName: text(record.rightName, 256),
    rows: list(
      record.rows,
      (entry) => {
        const row = object(entry, 'Comparison row')
        exactKeys(
          row,
          [
            'slotRef',
            'leftState',
            'rightState',
            'leftTechnology',
            'rightTechnology',
            'classification',
            'installed',
            'conflictCandidates',
            'blockers'
          ],
          'Comparison row'
        )
        return {
          slotRef: text(row.slotRef),
          leftState: text(row.leftState, 32),
          rightState: text(row.rightState, 32),
          leftTechnology: nullableText(row.leftTechnology),
          rightTechnology: nullableText(row.rightTechnology),
          classification: oneOf(row.classification, [
            'UNCHANGED',
            'DESIRED_STATE_DIFFERS',
            'ONLY_IN_LEFT',
            'ONLY_IN_RIGHT',
            'BLOCKED'
          ] as const),
          installed: bool(row.installed),
          conflictCandidates: texts(row.conflictCandidates, 64),
          blockers: texts(row.blockers, 16)
        }
      },
      1024
    ),
    mutationAuthority: oneOf(record.mutationAuthority, ['NONE_READ_ONLY'] as const)
  }
}

/** Beginner-facing label; `left` is the current state or profile A. */
export function comparisonLabel(
  classification: ComparisonClassification,
  leftKind: 'current' | 'profile'
): string {
  switch (classification) {
    case 'UNCHANGED':
      return '同じ'
    case 'DESIRED_STATE_DIFFERS':
      return '有効/無効が違う'
    case 'ONLY_IN_LEFT':
      return leftKind === 'current' ? 'プロファイルに未記載（unlisted）' : 'Aにだけある'
    case 'ONLY_IN_RIGHT':
      return leftKind === 'current' ? '導入されていない（missing）' : 'Bにだけある'
    case 'BLOCKED':
      return '比較できない（状態の重複・種類の不一致）'
  }
}

export function formatUnixTime(value: number | null): string {
  if (value === null || value === 0) return '時刻不明'
  return new Date(value * 1000).toLocaleString('ja-JP')
}
