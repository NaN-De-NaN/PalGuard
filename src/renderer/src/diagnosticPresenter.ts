import { analyzeLoadOrder } from './loadOrderAnalysis.ts'

export interface InventoryItem {
  readonly id: string
  readonly technologyCandidate: string
  readonly relativePath: string
  readonly kind: string
  readonly validationState: string
  readonly evidenceSummary: string
  readonly diagnostics: readonly string[]
}

export interface RelationshipEvidence {
  readonly id: string
  readonly relation: string
  readonly sourceRef: string
  readonly targetRef: string
  readonly status: string
  readonly evidenceSummary: string
  readonly diagnostics: readonly string[]
}

export interface DetectorResult {
  readonly detector: string
  readonly status: 'complete' | 'incomplete' | 'failed' | 'unsupported'
  readonly items: readonly InventoryItem[]
  readonly diagnostics: readonly string[]
}

export interface InventoryResult {
  readonly complete: boolean
  readonly items: readonly InventoryItem[]
  readonly diagnostics: readonly string[]
  readonly detectors: readonly DetectorResult[]
  readonly relationships: readonly RelationshipEvidence[]
}

export interface Observation {
  readonly id: string
  readonly relativePath: string
  readonly kind: string
  readonly status: string
  readonly area: string
  readonly byteSize: number
}

export interface ScanResult {
  readonly version: string
  readonly target: string
  readonly rootIdentity?: string | null
  readonly complete: boolean
  readonly observations: readonly Observation[]
  readonly diagnostics: readonly string[]
  readonly limits: {
    readonly maxObservations: number
    readonly observationsReturned: number
  }
  readonly inventory: InventoryResult
}

export const technologyLabels: Readonly<Record<string, string>> = {
  'manual-pak': '手動 PAK',
  'logic-mod': 'LogicMods',
  ue4ss: 'UE4SS',
  lua: 'Lua',
  palSchema: 'PalSchema',
  palschema: 'PalSchema',
  workshop: 'Workshop MOD',
  unknown: '未分類'
}

export const statusLabels: Readonly<Record<string, string>> = {
  recognized: '認識済み',
  'structurally-observed': '構造を確認',
  malformed: '構成に問題あり',
  ambiguous: '判定保留',
  candidate: '候補',
  unknown: '未分類',
  unsupported: '未対応',
  observed: '観測済み'
}

export const relationshipLabels: Readonly<Record<string, string>> = {
  REQUIRES: '前提候補',
  OVERLAP_CANDIDATE: '重複・競合候補',
  UNRESOLVED_RELATION: '関係を確定できません',
  LOAD_ORDER_BEFORE: '明示されたロード順候補（前）',
  LOAD_ORDER_AFTER: '明示されたロード順候補（後）'
}

export const relationshipStatusLabels: Readonly<Record<string, string>> = {
  observed: '根拠を確認',
  missing: '必要候補を未確認',
  unresolved: '判定保留'
}

export interface PresentedDiagnostic {
  readonly code: string
  readonly title: string
  readonly description: string
  readonly action: string
  readonly tone: 'info' | 'attention' | 'problem'
}

export type RelationshipPresentationState = 'confirmed' | 'attention' | 'unconfirmed'

export interface PresentedRelationshipSummary {
  readonly key: string
  readonly relation: string
  readonly sourceLabel: string
  readonly targetLabel: string
  readonly state: RelationshipPresentationState
  readonly relationships: readonly RelationshipEvidence[]
}

export interface PresentedUnknownItemExplanation {
  readonly title: string
  readonly description: string
  readonly boundary: string
  readonly action: string
  readonly unverified: readonly string[]
  readonly evidenceNote: string
}

const diagnosticCopy: Readonly<Record<string, Omit<PresentedDiagnostic, 'code'>>> = {
  AMBIGUOUS: {
    title: '判定保留の候補があります',
    description: '複数の候補が観測されています。PalGuardはどれが正しいかを自動判定していません。',
    action: '候補を自動で選ばず、技術詳細で対象と根拠を確認してください。',
    tone: 'attention'
  },
  DUPLICATE_LOADER_CANDIDATE: {
    title: 'ローダー候補が複数見つかりました',
    description: '複数のローダーらしきファイルまたはレイアウトが観測されています。確認が必要です。',
    action: '候補を削除・置換せず、技術詳細でどの候補が観測されたか確認してください。',
    tone: 'attention'
  },
  MALFORMED_LAYOUT: {
    title: '構成に問題がある可能性があります',
    description: '期待されるディレクトリ構成の一部を確認できませんでした。自動修復は行いません。',
    action: '構成を変更せず、対象rootと技術詳細を確認してから必要なら再スキャンしてください。',
    tone: 'problem'
  },
  WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE: {
    title: 'Workshop MODの実体は未確認です',
    description: 'Palworldフォルダー外のWorkshop実体は、現在の読み取り範囲では確認していません。',
    action: 'この画面では変更せず、必要ならWorkshop側の管理状態を確認してください。',
    tone: 'info'
  },
  WORKSHOP_EXTERNAL_SCOPE_UNAVAILABLE: {
    title: '外部Workshop実体は現在観測されませんでした',
    description: 'Palworld用Workshop実体フォルダーは現在観測されませんでした。既存の結果は保持しています。',
    action: 'Workshopの有無をこの結果だけで判断せず、必要なら対象範囲を確認して再スキャンしてください。',
    tone: 'info'
  },
  UNKNOWN: {
    title: '未分類の候補があります',
    description: 'MODらしい観測ですが、現在の根拠だけでは対応技術を特定できません。',
    action: 'この項目だけを理由に変更・削除せず、技術詳細のパスと根拠を確認してください。',
    tone: 'attention'
  },
  MISSING_PREREQUISITE_CANDIDATE: {
    title: '必要な候補を確認できませんでした',
    description: '関連する前提ファイルが観測範囲にありません。実行可否は判定していません。',
    action: '前提ファイルを変更せず、対象rootと前提ツールの確認結果を確認してください。',
    tone: 'attention'
  },
  MANUAL_PAK_STATE_COLLISION_CANDIDATE: {
    title: '同じManual PAKの状態候補が重なっています',
    description:
      '同じManual PAK名について、有効状態候補と無効状態候補が同時に観測されています。PalGuardはどちらを使用すべきか自動では判断しません。',
    action: 'どちらを使うか自動で決めず、MOD候補一覧で対象ファイルの状態を確認してください。',
    tone: 'attention'
  },
  ORDER_CONSTRAINT_CYCLE: {
    title: '順序制約が循環しています',
    description: '順序制約が循環しており、相互に先行を要求する関係があるため、確定できる順序候補はありません。',
    action: 'ロード順を変更せず、依存・競合の根拠で循環している関係を確認してください。',
    tone: 'problem'
  },
  AUTO_RECOMMENDATION_BLOCKED: {
    title: '自動の順序候補を停止しました',
    description: '順序制約の循環を確認したため、自動で順序を決めていません。',
    action: '自動候補に従って変更せず、循環している関係の根拠を確認してください。',
    tone: 'problem'
  },
  LIMIT_EXCEEDED: {
    title: '観測上限に達しました',
    description: '一部の結果のみを表示しています。スキャンは成功扱いに変換されません。',
    action: '表示された結果だけで判断せず、対象範囲を確認してから再スキャンしてください。',
    tone: 'attention'
  }
}

function fallbackDiagnostic(code: string): Omit<PresentedDiagnostic, 'code'> {
  if (code.startsWith('DETECTOR_AREA_INCOMPLETE:')) {
    return {
      title: '一部の確認に失敗しました',
      description: '取得できた結果を表示しています。対象領域の一部は確認できませんでした。',
      action: '取得できた結果だけで変更を判断せず、対象範囲を確認してから再スキャンしてください。',
      tone: 'attention'
    }
  }
  return {
    title: '追加の確認が必要です',
    description: 'この診断の意味をPalGuardはまだ説明できません。技術コードを保持しています。',
    action: 'この診断だけを根拠に変更・削除せず、技術詳細を確認してください。',
    tone: 'info'
  }
}

export function presentDiagnostic(code: string): PresentedDiagnostic {
  return { code, ...(diagnosticCopy[code] ?? fallbackDiagnostic(code)) }
}

export function presentTechnology(value: string): string {
  return technologyLabels[value] ?? value
}

export function presentUnknownItemExplanation(
  item: InventoryItem
): PresentedUnknownItemExplanation | undefined {
  if (item.technologyCandidate !== 'unknown') return undefined
  return {
    title: '未分類',
    description: 'PalGuardでは、この項目の種類を特定できませんでした。',
    boundary: 'これは、異常・競合・破損・削除対象という判定ではありません。',
    action: 'この項目だけを理由にファイルを変更・削除する必要はありません。',
    unverified: ['ファイルの役割', '所有関係', '正常動作', '互換性'],
    evidenceNote: '観測されたパスや既存の根拠は技術詳細に保持しています。'
  }
}

export function presentInventoryItemMeaning(item: InventoryItem): string {
  const meanings: Readonly<Record<string, string>> = {
    recognized: '対応する候補として確認しました。',
    'structurally-observed': '構造上の根拠を確認した候補です。',
    malformed: '期待される構成と一致しない可能性があります。',
    ambiguous: '複数の解釈があり、判定を保留しています。',
    candidate: '候補として観測しましたが、確定判定ではありません。',
    unknown: '種類や役割を現在の根拠だけでは特定できません。',
    unsupported: '現在の対応範囲では確定できません。',
    observed: '読み取り範囲で存在を観測しました。'
  }
  return meanings[item.validationState] ?? '現在の根拠から状態を確定できません。'
}

export function presentInventoryItemAction(
  item: InventoryItem,
  hasPreview: boolean
): string {
  if (item.technologyCandidate === 'manual-pak' && hasPreview) {
    return '変更する場合は、下のPreviewで対象と変更内容を確認してください。'
  }
  return 'この結果だけを理由にファイルを変更・削除せず、詳細の根拠を確認してください。'
}

export function presentStatus(value: string): string {
  return statusLabels[value] ?? value
}

export function presentRelationshipRelation(value: string): string {
  return relationshipLabels[value] ?? value
}

export function presentRelationshipStatus(value: string): string {
  return relationshipStatusLabels[value] ?? value
}

function normalizedPath(value: string): string {
  return value.replaceAll('/', '\\').toLocaleLowerCase()
}

function basename(value: string): string {
  const segments = value.split(/[\\/]/)
  return segments[segments.length - 1] ?? value
}

function stripPakSuffix(value: string): string {
  return value.replace(/\.pak(?:\.disabled)?$/i, '')
}

export function presentInventoryItemName(item: InventoryItem): string {
  const path = item.relativePath.replaceAll('/', '\\')
  if (item.technologyCandidate === 'lua') {
    const match = path.match(/\\mods\\([^\\]+)\\scripts\\main\.lua$/i)
    if (match?.[1] !== undefined) return match[1]
  }
  if (item.technologyCandidate === 'ue4ss') return 'UE4SS'
  if (item.technologyCandidate === 'palschema') return 'PalSchema'
  if (item.technologyCandidate === 'manual-pak') return stripPakSuffix(basename(item.relativePath))
  return stripPakSuffix(basename(item.relativePath)) || presentTechnology(item.technologyCandidate)
}

function isUe4ssReference(value: string, item: InventoryItem | undefined): boolean {
  return (
    item?.technologyCandidate === 'ue4ss' ||
    normalizedPath(value).endsWith('\\ue4ss') ||
    normalizedPath(value).includes('\\ue4ss\\')
  )
}

export function presentRelationshipEndpoint(
  reference: string,
  items: readonly InventoryItem[]
): string {
  const item = items.find((candidate) => candidate.id === reference)
  if (item !== undefined) return presentInventoryItemName(item)
  const normalized = normalizedPath(reference)
  if (isUe4ssReference(reference, item)) return 'UE4SS'
  if (normalized.endsWith('\\membervariablelayout.ini')) return 'MemberVariableLayout.ini'
  return stripPakSuffix(basename(reference)) || '関係先候補'
}

function relationshipSourceItem(
  relationship: RelationshipEvidence,
  items: readonly InventoryItem[]
): InventoryItem | undefined {
  return items.find((item) => item.id === relationship.sourceRef)
}

function relationshipTargetItem(
  relationship: RelationshipEvidence,
  items: readonly InventoryItem[]
): InventoryItem | undefined {
  return items.find((item) => item.id === relationship.targetRef)
}

export function presentRelationshipConclusion(
  relationship: RelationshipEvidence,
  items: readonly InventoryItem[] = []
): string {
  const targetItem = relationshipTargetItem(relationship, items)
  if (relationship.relation === 'REQUIRES' && relationship.status === 'missing') {
    const target = presentRelationshipEndpoint(relationship.targetRef, items)
    return `${target}前提候補を確認できません`
  }
  if (relationship.relation === 'REQUIRES') {
    const target = isUe4ssReference(relationship.targetRef, targetItem)
      ? 'UE4SS'
      : presentRelationshipEndpoint(relationship.targetRef, items)
    return isUe4ssReference(relationship.targetRef, targetItem)
      ? `前提ツール候補: ${target}`
      : `前提候補: ${target}`
  }
  if (relationship.relation === 'OVERLAP_CANDIDATE') {
    return '重複候補として確認しました。判定は保留しています'
  }
  return '関係を確定できません'
}

export function presentRelationshipAssessment(
  relationship: RelationshipEvidence,
  items: readonly InventoryItem[] = []
): string {
  if (relationship.relation === 'OVERLAP_CANDIDATE') {
    return '同一スロットまたは重複候補として観測しました。判定は保留しています。'
  }
  if (relationship.relation === 'REQUIRES' && relationship.status === 'missing') {
    const source = presentRelationshipEndpoint(relationship.sourceRef, items)
    const target = presentRelationshipEndpoint(relationship.targetRef, items)
    if (source === 'PalSchema' && target === 'UE4SS') {
      return 'PalSchemaは確認できましたが、対応するcurrent UE4SS候補を確認できませんでした。壊れている・非互換とは判定していません。'
    }
    return `${source}の${target}前提候補を観測範囲で確認できませんでした。壊れている・非互換とは判定していません。`
  }
  if (relationship.relation === 'REQUIRES') {
    const sourceItem = relationshipSourceItem(relationship, items)
    const targetItem = relationshipTargetItem(relationship, items)
    if (sourceItem?.technologyCandidate === 'lua' && isUe4ssReference(relationship.targetRef, targetItem)) {
      return 'UE4SSの構造を確認しました。このLua MODとUE4SS候補が同じUE4SS環境内で確認されています。'
    }
    if (sourceItem?.technologyCandidate === 'palschema' && isUe4ssReference(relationship.targetRef, targetItem)) {
      return 'PalSchemaとcurrent UE4SS候補が確認されています。'
    }
  }
  if (relationship.relation === 'REQUIRES') {
    return '構造上の前提候補として観測しました。'
  }
  return '関係の意味を確定せず、判定を保留しています。'
}

export function presentRelationshipUnverified(relationship: RelationshipEvidence): string {
  if (relationship.relation === 'OVERLAP_CANDIDATE') {
    return 'どちらが正しいか、実行時状態、競合の勝者、所有関係、互換性、削除や自動修正の可否は未確認です。'
  }
  return '実際の読み込み、正常動作、互換性、ロード順の方向、所有関係、自動修正の可否は未確認です。'
}

export function presentRelationshipDirection(
  relationship: RelationshipEvidence,
  items: readonly InventoryItem[]
): string {
  const source = presentRelationshipEndpoint(relationship.sourceRef, items)
  const target = presentRelationshipEndpoint(relationship.targetRef, items)
  if (relationship.relation === 'LOAD_ORDER_AFTER') return `${target} → ${source}`
  if (
    relationship.relation === 'OVERLAP_CANDIDATE' ||
    relationship.relation === 'UNRESOLVED_RELATION'
  ) {
    return `${source} ↔ ${target}`
  }
  return `${source} → ${target}`
}

function relationshipPresentationState(
  relationships: readonly RelationshipEvidence[]
): RelationshipPresentationState {
  const statuses = new Set(relationships.map((relationship) => relationship.status))
  if (statuses.has('observed') && statuses.has('missing')) return 'attention'
  if (statuses.size === 1 && statuses.has('observed')) return 'confirmed'
  if (statuses.size === 1 && statuses.has('missing')) return 'unconfirmed'
  return 'attention'
}

export function presentRelationshipSummaries(
  relationships: readonly RelationshipEvidence[],
  items: readonly InventoryItem[]
): readonly PresentedRelationshipSummary[] {
  const groups = new Map<string, RelationshipEvidence[]>()
  for (const relationship of relationships) {
    const sourceLabel = presentRelationshipEndpoint(relationship.sourceRef, items)
    const targetLabel = presentRelationshipEndpoint(relationship.targetRef, items)
    const key = `${relationship.relation}\u0000${sourceLabel}\u0000${targetLabel}`
    const group = groups.get(key)
    if (group === undefined) {
      groups.set(key, [relationship])
    } else {
      group.push(relationship)
    }
  }

  return [...groups.entries()].map(([key, grouped]) => {
    const first = grouped[0]
    const sourceLabel = presentRelationshipEndpoint(first?.sourceRef ?? '', items)
    const targetLabel = presentRelationshipEndpoint(first?.targetRef ?? '', items)
    return {
      key,
      relation: first?.relation ?? '',
      sourceLabel,
      targetLabel,
      state: relationshipPresentationState(grouped),
      relationships: grouped
    }
  })
}

export function presentRelationshipStateLabel(
  state: RelationshipPresentationState
): string {
  if (state === 'confirmed') return '確認済み'
  if (state === 'unconfirmed') return '未確認'
  return '要確認'
}

function isMixedRelationshipSummary(summary: PresentedRelationshipSummary): boolean {
  return (
    summary.state === 'attention' &&
    summary.relationships.some((relationship) => relationship.status === 'observed') &&
    summary.relationships.some((relationship) => relationship.status === 'missing')
  )
}

export function presentRelationshipSummaryConclusion(
  summary: PresentedRelationshipSummary
): string {
  if (isMixedRelationshipSummary(summary)) {
    return '要確認 — 観測結果が一致していません'
  }
  if (summary.state === 'confirmed') return `${summary.targetLabel}との関係を確認しました`
  if (summary.state === 'unconfirmed') return `${summary.targetLabel}との関係を確認できません`
  return `${summary.targetLabel}との関係は要確認です`
}

export function presentRelationshipSummaryAssessment(
  summary: PresentedRelationshipSummary
): string {
  if (isMixedRelationshipSummary(summary)) {
    return `${summary.targetLabel}との関係について、確認できた情報と確認できなかった情報があります。`
  }
  if (summary.relation === 'OVERLAP_CANDIDATE') {
    return '重複候補として観測しました。競合かどうかは判定していません。'
  }
  if (summary.state === 'confirmed') {
    return '構造上の前提候補を観測しました。実行時の動作や互換性は判定していません。'
  }
  if (summary.state === 'unconfirmed') {
    return 'この観測範囲では必要候補を確認できませんでした。壊れている・非互換とは判定していません。'
  }
  return '関係の意味を確定せず、判定を保留しています。'
}

export function presentRelationshipSummaryAction(
  summary: PresentedRelationshipSummary
): string {
  if (summary.state === 'confirmed') {
    return 'この関係だけを理由に設定を変更する必要はありません。\n実際の読み込み、正常動作、互換性は別途未確認です。'
  }
  return 'この診断だけを根拠にMODやUE4SSを変更しないでください。\nまずPalGuardの観測結果を確認してください。'
}

export function presentRelationshipSummaryUnverified(
  summary: PresentedRelationshipSummary
): string {
  if (isMixedRelationshipSummary(summary)) {
    return '実際の読み込み、正常動作、互換性、ロード順は未確認です。'
  }
  return presentRelationshipUnverified(summary.relationships[0] ?? {
    id: summary.key,
    relation: summary.relation,
    sourceRef: summary.sourceLabel,
    targetRef: summary.targetLabel,
    status: 'unresolved',
    evidenceSummary: '',
    diagnostics: []
  })
}

export function inventoryEmptyMessage(totalItems: number, filteredItems: number): string {
  return totalItems === 0 && filteredItems === 0
    ? '対象範囲ではMOD候補が見つかりませんでした。'
    : '条件に一致する候補はありません。'
}

export function collectDiagnostics(result: ScanResult): readonly PresentedDiagnostic[] {
  const codes = [
    ...result.diagnostics,
    ...result.inventory.diagnostics,
    ...result.inventory.detectors.flatMap((detector) => detector.diagnostics),
    ...result.inventory.items.flatMap((item) => item.diagnostics),
    ...result.inventory.relationships.flatMap((relationship) => relationship.diagnostics),
    ...analyzeLoadOrder(result.inventory).diagnostics
  ]
  const unique = [...new Set(codes)]
  return unique.map(presentDiagnostic)
}

export function humanizeScanError(raw: string): {
  readonly code: string
  readonly message: string
} {
  const separator = raw.indexOf(':')
  const code = separator > 0 ? raw.slice(0, separator) : 'UNKNOWN_ERROR'
  const messages: Readonly<Record<string, string>> = {
    UNSUPPORTED_HOST: 'この環境は現在のPalGuard MVPの対応対象外です。',
    ROOT_VALIDATION_FAILED: '選択したフォルダーを安全にPalworldとして確認できませんでした。',
    INVALID_REQUEST: 'スキャン要求を確認できませんでした。',
    OBSERVATION_FAILED: '対象の読み取り中に確認できない状態が発生しました。'
  }
  return {
    code,
    message: messages[code] ?? (separator > 0 ? raw.slice(separator + 1).trim() : raw)
  }
}
