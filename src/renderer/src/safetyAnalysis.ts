// Pure, non-authoritative presentation logic for the Preflight Check and the
// Conflict Visualizer. Inputs are backend DTOs; outputs never claim that the
// game is safe, that no conflict exists, or that any change is authorized.

import type { InventoryResult, RelationshipEvidence, ScanResult } from './diagnosticPresenter'
import type { BackupBrowserView, CleanupPreview, SnapshotComparison } from './featurePackContract'
import { analyzeLoadOrder } from './loadOrderAnalysis.ts'

export type PreflightStatus =
  | 'NO_KNOWN_PALGUARD_BLOCKER'
  | 'ATTENTION'
  | 'PALGUARD_ACTION_BLOCKED'
  | 'CHECK_INCOMPLETE'

export interface PreflightFinding {
  readonly code: string
  /** `info` records an observed normal state and never changes the status. */
  readonly level: 'blocked' | 'incomplete' | 'attention' | 'info'
  readonly message: string
}

export interface PreflightResult {
  readonly status: PreflightStatus
  readonly findings: readonly PreflightFinding[]
  readonly caveat: string
}

export const PREFLIGHT_CAVEAT =
  'この確認はPalGuardが観測できた範囲の結果です。ゲームが正常に起動することや、MOD同士が競合しないことを保証するものではありません。'

export const preflightStatusLabels: Readonly<Record<PreflightStatus, string>> = {
  NO_KNOWN_PALGUARD_BLOCKER: 'PalGuardが把握している問題は見つかりませんでした',
  ATTENTION: '確認したほうがよい点があります',
  PALGUARD_ACTION_BLOCKED: '未完了の操作があります（PalGuardの変更操作は止まっています）',
  CHECK_INCOMPLETE: '確認が完了していません（判断に必要な情報が足りません）'
}

export interface PreflightInput {
  readonly scan: ScanResult
  readonly backups: BackupBrowserView | null
  readonly cleanup: CleanupPreview | null
  readonly knownGoodComparison: SnapshotComparison | null
}

export function buildPreflight(input: PreflightInput): PreflightResult {
  const findings: PreflightFinding[] = []
  const { scan } = input
  if (!scan.complete || !scan.inventory.complete) {
    findings.push({
      code: 'SCAN_INCOMPLETE',
      level: 'incomplete',
      message: 'スキャンが最後まで完了していません。見えていないMODがある可能性があります。'
    })
  }
  if (input.backups === null) {
    findings.push({
      code: 'RECOVERY_STATE_NOT_CHECKED',
      level: 'incomplete',
      message: 'バックアップ・未完了操作の状態を確認できていません。'
    })
  } else if (input.backups.status === 'BLOCKED') {
    findings.push({
      code: 'RECOVERY_STATE_UNREADABLE',
      level: 'blocked',
      message: 'PalGuardの操作記録を安全に読めませんでした。変更操作は止めたままにします。'
    })
  } else if (input.backups.recoveryRequired) {
    findings.push({
      code: 'PENDING_RECOVERY',
      level: 'blocked',
      message: '未完了（回復が必要）の操作記録があります。回復するまで新しい変更は行えません。'
    })
  } else if (
    input.backups.records.some(
      (record) => record.recordKind === 'malformed' || record.recordKind === 'unknown'
    )
  ) {
    findings.push({
      code: 'BACKUP_RECORD_UNREADABLE',
      level: 'attention',
      message: '読み取れない、またはPalGuardの形式ではない記録があります（削除はしません）。'
    })
  }
  const relationships = scan.inventory.relationships
  const missing = relationships.filter((r) => r.relation === 'REQUIRES' && r.status === 'missing')
  if (missing.length > 0) {
    findings.push({
      code: 'MISSING_PREREQUISITE_CANDIDATE',
      level: 'attention',
      message: `前提となるファイルが見つからない候補が${missing.length}件あります。`
    })
  }
  const overlaps = relationships.filter((r) => r.relation === 'OVERLAP_CANDIDATE')
  if (overlaps.length > 0) {
    findings.push({
      code: 'CONFLICT_CANDIDATE',
      level: 'attention',
      message: `重複・競合の可能性がある組み合わせが${overlaps.length}件あります（競合と断定はしていません）。`
    })
  }
  const unresolved = relationships.filter(
    (r) => r.relation !== 'OVERLAP_CANDIDATE' && r.status === 'unresolved'
  )
  if (unresolved.length > 0) {
    findings.push({
      code: 'UNRESOLVED_RELATION',
      level: 'attention',
      message: `関係を判定できていない組み合わせが${unresolved.length}件あります。`
    })
  }
  const diagnosticCodes = new Set([
    ...scan.diagnostics,
    ...scan.inventory.diagnostics,
    ...scan.inventory.detectors.flatMap((detector) => detector.diagnostics)
  ])
  if (diagnosticCodes.has('DUPLICATE_LOADER_CANDIDATE')) {
    findings.push({
      code: 'UE4SS_AMBIGUOUS',
      level: 'attention',
      message: 'UE4SSが複数の場所で見つかり、どれが使われるか判定できません。'
    })
  }
  if (analyzeLoadOrder(scan.inventory).diagnostics.includes('ORDER_CONSTRAINT_CYCLE')) {
    findings.push({
      code: 'ORDER_CONSTRAINT_CYCLE',
      level: 'attention',
      message: 'ロード順の制約が循環しています。'
    })
  }
  const unknownCount = scan.inventory.items.filter(
    (item) => item.technologyCandidate === 'unknown'
  ).length
  if (unknownCount > 0) {
    findings.push({
      code: 'UNKNOWN_ITEMS',
      level: 'attention',
      message: `種類を判定できないファイルが${unknownCount}件あります。`
    })
  }
  // A sub-check that failed, could not run, or returned an incomplete or
  // unsafe result never counts as "no blocker".
  if (input.cleanup === null) {
    findings.push({
      code: 'CLEANUP_CHECK_FAILED',
      level: 'incomplete',
      message: '整理候補（状態の重複など）の確認を実行できませんでした。'
    })
  } else if (input.cleanup.status !== 'PREVIEW') {
    findings.push({
      code: 'CLEANUP_CHECK_INCOMPLETE',
      level: 'incomplete',
      message: '整理候補の確認に必要な情報が揃っていません。'
    })
  }
  if (
    input.cleanup !== null &&
    input.cleanup.candidates.some((c) => c.classification === 'AMBIGUOUS')
  ) {
    findings.push({
      code: 'AMBIGUOUS_STATE',
      level: 'attention',
      message: '同じMODが有効/無効の両方の状態で見つかっています。'
    })
  }
  const comparison = input.knownGoodComparison
  if (comparison === null) {
    findings.push({
      code: 'KNOWN_GOOD_CHECK_FAILED',
      level: 'incomplete',
      message: '「正常だった状態」との比較を実行できませんでした。'
    })
  } else if (comparison.status === 'BLOCKED') {
    findings.push({
      code: 'KNOWN_GOOD_UNREADABLE',
      level: 'incomplete',
      message: '「正常だった状態」の記録を安全に読めなかったため、比較していません。'
    })
  } else if (comparison.status === 'CURRENT_SCAN_INCOMPLETE') {
    findings.push({
      code: 'KNOWN_GOOD_COMPARISON_INCOMPLETE',
      level: 'incomplete',
      message: '今回のスキャンが完了していないため、「正常だった状態」との比較は参考になりません。'
    })
  } else if (comparison.status === 'NO_BASELINE') {
    findings.push({
      code: 'KNOWN_GOOD_NOT_SAVED',
      level: 'info',
      message: '「正常だった状態」はまだ保存されていないため、比較は行っていません。'
    })
  } else if (comparison.added + comparison.removed + comparison.changed > 0) {
    findings.push({
      code: 'DRIFT_FROM_KNOWN_GOOD',
      level: 'attention',
      message: `「正常だった状態」から${comparison.added}件増加・${comparison.removed}件減少・${comparison.changed}件変化しています（原因は判定しません）。`
    })
  }
  const status: PreflightStatus = findings.some((f) => f.level === 'blocked')
    ? 'PALGUARD_ACTION_BLOCKED'
    : findings.some((f) => f.level === 'incomplete')
      ? 'CHECK_INCOMPLETE'
      : findings.some((f) => f.level === 'attention')
        ? 'ATTENTION'
        : 'NO_KNOWN_PALGUARD_BLOCKER'
  return { status, findings, caveat: PREFLIGHT_CAVEAT }
}

// ---------------------------------------------------------------------------
// Conflict Visualizer

export type EvidenceClass = 'confirmed' | 'candidate' | 'unresolved' | 'missing'

export interface GraphEdge {
  readonly relationship: RelationshipEvidence
  readonly from: string
  readonly to: string
  readonly evidenceClass: EvidenceClass
  readonly label: string
}

export interface RelationshipGraph {
  readonly nodes: readonly {
    readonly ref: string
    readonly label: string
    readonly observed: boolean
  }[]
  readonly edges: readonly GraphEdge[]
  /** True when no relationship evidence exists; this never means "no conflict". */
  readonly noEvidence: boolean
  readonly evidenceComplete: boolean
}

export const evidenceClassLabels: Readonly<Record<EvidenceClass, string>> = {
  confirmed: '根拠あり（構造上の関係を確認）',
  candidate: '候補（競合と断定していません）',
  unresolved: '未判定',
  missing: '前提が見つからない'
}

const relationLabels: Readonly<Record<string, string>> = {
  REQUIRES: '必要とする',
  OVERLAP_CANDIDATE: '重複・競合の候補',
  CONFLICT_CANDIDATE: '競合の候補',
  UNRESOLVED_RELATION: '関係が未判定',
  LOAD_ORDER_BEFORE: '先に読み込む',
  LOAD_ORDER_AFTER: '後に読み込む'
}

export function evidenceClassOf(relationship: RelationshipEvidence): EvidenceClass {
  if (
    relationship.relation === 'OVERLAP_CANDIDATE' ||
    relationship.relation === 'CONFLICT_CANDIDATE'
  ) {
    return 'candidate'
  }
  if (relationship.status === 'missing') return 'missing'
  if (relationship.relation === 'UNRESOLVED_RELATION' || relationship.status !== 'observed') {
    return 'unresolved'
  }
  return 'confirmed'
}

function shortLabel(ref: string): string {
  const leaf = ref.split(/[\\/]/).filter((part) => part.length > 0)
  const tail = leaf.slice(-2).join('\\')
  return tail.length > 0 ? tail : ref
}

export function buildRelationshipGraph(
  inventory: Pick<InventoryResult, 'items' | 'relationships' | 'complete'>
): RelationshipGraph {
  const observed = new Set(inventory.items.map((item) => item.id))
  const nodes = new Map<string, { ref: string; label: string; observed: boolean }>()
  const edges: GraphEdge[] = []
  for (const relationship of inventory.relationships) {
    for (const ref of [relationship.sourceRef, relationship.targetRef]) {
      if (!nodes.has(ref))
        nodes.set(ref, { ref, label: shortLabel(ref), observed: observed.has(ref) })
    }
    edges.push({
      relationship,
      from: relationship.sourceRef,
      to: relationship.targetRef,
      evidenceClass: evidenceClassOf(relationship),
      label: relationLabels[relationship.relation] ?? relationship.relation
    })
  }
  return {
    nodes: [...nodes.values()].sort((left, right) => left.ref.localeCompare(right.ref)),
    edges,
    noEvidence: edges.length === 0,
    evidenceComplete: inventory.complete
  }
}
