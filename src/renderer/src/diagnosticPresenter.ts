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
  OVERLAP_CANDIDATE: '重複・競合候補の根拠',
  UNRESOLVED_RELATION: '関係を確定できません'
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
  readonly tone: 'info' | 'attention' | 'problem'
}

const diagnosticCopy: Readonly<Record<string, Omit<PresentedDiagnostic, 'code'>>> = {
  AMBIGUOUS: {
    title: '判定保留の候補があります',
    description: '複数の候補が観測されています。PalGuardはどれが正しいかを自動判定していません。',
    tone: 'attention'
  },
  DUPLICATE_LOADER_CANDIDATE: {
    title: 'ローダー候補が複数見つかりました',
    description: '複数のローダーらしきファイルまたはレイアウトが観測されています。確認が必要です。',
    tone: 'attention'
  },
  MALFORMED_LAYOUT: {
    title: '構成に問題がある可能性があります',
    description: '期待されるディレクトリ構成の一部を確認できませんでした。自動修復は行いません。',
    tone: 'problem'
  },
  WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE: {
    title: 'Workshop MODの実体は未確認です',
    description: 'Palworldフォルダー外のWorkshop実体は、現在の読み取り範囲では確認していません。',
    tone: 'info'
  },
  WORKSHOP_EXTERNAL_SCOPE_UNAVAILABLE: {
    title: '外部Workshop実体は現在観測されませんでした',
    description: 'Palworld用Workshop実体フォルダーは現在観測されませんでした。既存の結果は保持しています。',
    tone: 'info'
  },
  UNKNOWN: {
    title: '未分類の候補があります',
    description: 'MODらしい観測ですが、現在の根拠だけでは対応技術を特定できません。',
    tone: 'attention'
  },
  MISSING_PREREQUISITE_CANDIDATE: {
    title: '必要な候補を確認できませんでした',
    description: '関連する前提ファイルが観測範囲にありません。実行可否は判定していません。',
    tone: 'attention'
  },
  ORDER_CONSTRAINT_CYCLE: {
    title: '順序制約が循環しています',
    description: '順序制約が循環しており、相互に先行を要求する関係があるため、確定できる順序候補はありません。',
    tone: 'problem'
  },
  AUTO_RECOMMENDATION_BLOCKED: {
    title: '自動の順序候補を停止しました',
    description: '順序制約の循環を確認したため、自動で順序を決めていません。',
    tone: 'problem'
  },
  LIMIT_EXCEEDED: {
    title: '観測上限に達しました',
    description: '一部の結果のみを表示しています。スキャンは成功扱いに変換されません。',
    tone: 'attention'
  }
}

function fallbackDiagnostic(code: string): Omit<PresentedDiagnostic, 'code'> {
  if (code.startsWith('DETECTOR_AREA_INCOMPLETE:')) {
    return {
      title: '一部の確認に失敗しました',
      description: '取得できた結果を表示しています。対象領域の一部は確認できませんでした。',
      tone: 'attention'
    }
  }
  return {
    title: '追加の確認が必要です',
    description: 'この診断の意味をPalGuardはまだ説明できません。技術コードを保持しています。',
    tone: 'info'
  }
}

export function presentDiagnostic(code: string): PresentedDiagnostic {
  return { code, ...(diagnosticCopy[code] ?? fallbackDiagnostic(code)) }
}

export function presentTechnology(value: string): string {
  return technologyLabels[value] ?? value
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
