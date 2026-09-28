import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import type { JSX } from 'react'
import { useEffect, useMemo, useRef, useState } from 'react'
import {
  collectDiagnostics,
  humanizeScanError,
  inventoryEmptyMessage,
  presentDiagnostic,
  presentInventoryItemAction,
  presentInventoryItemMeaning,
  presentRelationshipDirection,
  presentRelationshipEndpoint,
  presentRelationshipStateLabel,
  presentRelationshipSummaries,
  presentRelationshipSummaryAction,
  presentRelationshipSummaryAssessment,
  presentRelationshipSummaryConclusion,
  presentRelationshipSummaryUnverified,
  presentStatus,
  presentTechnology,
  presentUnknownItemExplanation,
  type DetectorResult,
  type InventoryItem,
  type ScanResult
} from './diagnosticPresenter'
import { renderDiagnosticReportJson, renderDiagnosticReportMarkdown } from './reportExporter'
import { analyzeLoadOrder } from './loadOrderAnalysis.ts'
import { createManualPakDisablePlan, type ManualPakDisablePlan } from './manualPakDisablePlan.ts'
import { createManualPakEnablePlan, type ManualPakEnablePlan } from './manualPakEnablePlan.ts'
import {
  parseManualPakWriteResponse,
  type ManualPakWriteResponse
} from './manualPakWriteContract.ts'
import {
  parseManualPakBatchResponse,
  type ManualPakBatchResponse
} from './manualPakBatchContract.ts'
import {
  parseManualPakInstallResponse,
  type ManualPakInstallResponse
} from './manualPakInstallContract.ts'
import {
  parseLogicModInstallResponse,
  type LogicModInstallResponse
} from './logicModInstallContract.ts'
import {
  parseLogicModToggleResponse,
  type LogicModToggleResponse
} from './logicModToggleContract.ts'
import {
  parseLogicModUninstallResponse,
  type LogicModUninstallResponse
} from './logicModUninstallContract.ts'
import {
  parseLogicModUpdateResponse,
  type LogicModUpdateResponse
} from './logicModUpdateContract.ts'
import {
  logicModBundleBlockerLabel,
  parseLogicModBundlePlan,
  type LogicModBundlePlan
} from './logicModBundleContract.ts'
import { WholeModBundleListPanel, WholeModRegistration } from './components/WholeModPanel.tsx'
import { ProfilePanel } from './components/ProfilePanel.tsx'
import { WorkshopPanel } from './components/WorkshopPanel.tsx'
import { Ue4ssModsTxtPanel } from './components/Ue4ssModsTxtPanel.tsx'
import { DedicatedServerPanel } from './components/DedicatedServerPanel.tsx'
import { SafetyCenterPanel } from './components/SafetyCenterPanel.tsx'
import { AnalysisPanel } from './components/AnalysisPanel.tsx'
import { UpdateCheckCard } from './components/UpdateCheckCard.tsx'
import { BlockerNote, FirstUseSteps, HelpTip, StatusLegend } from './components/Guidance.tsx'
import {
  parseManualPakBatchInstallResponse,
  type ManualPakBatchInstallResponse
} from './manualPakBatchInstallContract.ts'
import {
  parseManualPakUninstallResponse,
  type ManualPakUninstallResponse
} from './manualPakUninstallContract.ts'
import {
  parseManualPakBatchUninstallResponse,
  parseManualPakBatchUninstallRecoveryCandidate,
  type ManualPakBatchUninstallResponse
} from './manualPakBatchUninstallContract.ts'
import {
  parseUe4ssRecoveryResponse,
  type Ue4ssRecoveryResponse
} from './ue4ssRecoveryContract.ts'
import {
  parseCommittedManualPakInstallCandidates,
  type CommittedManualPakInstallCandidate
} from './manualPakProvenanceContract.ts'
import {
  prerequisiteCompatibilityLabel,
  prerequisiteComparisonLabel,
  prerequisiteInstalledLabel,
  prerequisiteManagementSourceLabel,
  prerequisiteManagementPresentation,
  normalizePrerequisiteManagementSource,
  prerequisiteBlockerPresentation,
  prerequisiteOperationLabel,
  prerequisiteAdoptionReadinessLabel,
  prerequisiteEditionLabel,
  prerequisiteOfficialPackageStatusLabel,
  prerequisiteTargetStatusLabel,
  prerequisiteUe4ssPrerequisiteLabel,
  prerequisiteVersionValueLabel,
  shouldShowUe4ssAmbiguousCandidates,
  shouldShowUe4ssCompositeCorrelation,
  palschemaAdoptionStatusLabel,
  palschemaAdoptionAssessmentLabel,
  parseUe4ssRuntimeModuleEvidence,
  ue4ssCompositeCorrelationLabel,
  ue4ssAssessmentStatusLabel,
  ue4ssUpdatePlanStatusLabel,
  ue4ssRuntimeEvidenceMessage,
  type Ue4ssApplyResponse,
  type PalSchemaAdoptionPlan,
  type PalSchemaReleaseEvidence,
  type PrerequisiteVersionReport,
  type Ue4ssManagementAssessment,
  type Ue4ssRuntimeModuleEvidence,
  type Ue4ssUpdatePlan
} from './prerequisitePresenter.ts'
import {
  buildPm20RealUe4ssAuthorizationRequest,
  isPm20RealUe4ssProofPrepared
} from './pm20ProofContract.ts'

type ScanViewState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'success'; readonly result: ScanResult }
  | { readonly kind: 'failure'; readonly rawMessage: string }

type ReportFormat = 'markdown' | 'json'

const LAST_PALWORLD_ROOT_STORAGE_KEY = 'palguard.lastPalworldRoot'

type ReportExportState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'saving'; readonly format: ReportFormat }
  | { readonly kind: 'success'; readonly filename: string }
  | { readonly kind: 'failure' }

type PrerequisiteViewState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'success'; readonly report: PrerequisiteVersionReport }
  | { readonly kind: 'failure'; readonly message: string }

type Ue4ssAssessmentViewState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'success'; readonly assessment: Ue4ssManagementAssessment }
  | { readonly kind: 'failure'; readonly message: string }

type Ue4ssRuntimeEvidenceViewState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading'; readonly root: string }
  | {
      readonly kind: 'success'
      readonly root: string
      readonly evidence: Ue4ssRuntimeModuleEvidence
      readonly observedAt: string
    }

type PalSchemaCatalogViewState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'success'; readonly releases: readonly PalSchemaReleaseEvidence[] }
  | { readonly kind: 'failure'; readonly message: string }

type PalSchemaAdoptionViewState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'success'; readonly plan: PalSchemaAdoptionPlan }
  | { readonly kind: 'failure'; readonly message: string }

type Ue4ssUpdatePlanViewState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'success'; readonly plan: Ue4ssUpdatePlan }
  | { readonly kind: 'failure'; readonly message: string }

type Ue4ssProofAuthorizationState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'authorizing' }
  | { readonly kind: 'authorized' }
  | { readonly kind: 'failure'; readonly message: string }

type DiagnosticTone = 'info' | 'attention' | 'problem'

type ManualPakWriteUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'prepared'; readonly response: ManualPakWriteResponse }
  | { readonly kind: 'executing' }
  | { readonly kind: 'result'; readonly response: ManualPakWriteResponse }
  | { readonly kind: 'failure'; readonly message: string }

type ManualPakPlan = ManualPakDisablePlan | ManualPakEnablePlan

type ManualPakBatchUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: ManualPakBatchResponse }
  | { readonly kind: 'result'; readonly response: ManualPakBatchResponse }
  | { readonly kind: 'failure'; readonly message: string }

type ManualPakInstallUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: ManualPakInstallResponse }
  | { readonly kind: 'result'; readonly response: ManualPakInstallResponse }
  | { readonly kind: 'failure'; readonly message: string }

type LogicModInstallUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: LogicModInstallResponse }
  | { readonly kind: 'result'; readonly response: LogicModInstallResponse }
  | { readonly kind: 'failure'; readonly message: string }

type LogicModToggleUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: LogicModToggleResponse }
  | { readonly kind: 'result'; readonly response: LogicModToggleResponse }
  | { readonly kind: 'failure'; readonly message: string }

type LogicModUninstallUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: LogicModUninstallResponse }
  | { readonly kind: 'result'; readonly response: LogicModUninstallResponse }
  | { readonly kind: 'failure'; readonly message: string }

type LogicModUpdateUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: LogicModUpdateResponse }
  | { readonly kind: 'result'; readonly response: LogicModUpdateResponse }
  | { readonly kind: 'failure'; readonly message: string }

type LogicModBundleUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'result'; readonly plan: LogicModBundlePlan }
  | { readonly kind: 'failure'; readonly message: string }

type ManualPakBatchInstallUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: ManualPakBatchInstallResponse }
  | { readonly kind: 'result'; readonly response: ManualPakBatchInstallResponse }
  | { readonly kind: 'failure'; readonly message: string }

type ManualPakUninstallUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: ManualPakUninstallResponse }
  | { readonly kind: 'result'; readonly response: ManualPakUninstallResponse }
  | { readonly kind: 'failure'; readonly message: string }

type ManualPakBatchUninstallUiState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'preparing' }
  | { readonly kind: 'executing'; readonly response: ManualPakBatchUninstallResponse }
  | { readonly kind: 'result'; readonly response: ManualPakBatchUninstallResponse }
  | { readonly kind: 'failure'; readonly message: string }

type ManualPakBatchUninstallRecoveryDiscoveryState =
  | { readonly kind: 'idle' | 'loading' }
  | { readonly kind: 'success'; readonly candidate: ManualPakBatchUninstallResponse | null }
  | { readonly kind: 'failure'; readonly message: string }

type ManualPakProvenanceDiscoveryState =
  | { readonly kind: 'idle' | 'loading' }
  | { readonly kind: 'success'; readonly candidates: readonly CommittedManualPakInstallCandidate[] }
  | { readonly kind: 'failure'; readonly message: string }

type Ue4ssRecoveryDiscoveryState =
  | { readonly kind: 'idle' | 'loading' }
  | { readonly kind: 'success'; readonly response: Ue4ssRecoveryResponse }
  | { readonly kind: 'failure'; readonly message: string }

function isBatchEligible(item: InventoryItem, action: 'disable' | 'enable'): boolean {
  if (item.technologyCandidate !== 'manual-pak') return false
  const normalized = item.relativePath.replaceAll('/', '\\')
  const prefix = 'Pal\\Content\\Paks\\'
  if (!normalized.toLocaleLowerCase().startsWith(prefix.toLocaleLowerCase())) return false
  const name = normalized.slice(prefix.length)
  if (name.length === 0 || name.includes('\\')) return false
  if (name.toLocaleLowerCase().startsWith('pal-windows.pak')) return false
  return action === 'disable'
    ? name.toLocaleLowerCase().endsWith('.pak') &&
        !name.toLocaleLowerCase().endsWith('.pak.disabled')
    : name.toLocaleLowerCase().endsWith('.pak.disabled') &&
        !name.toLocaleLowerCase().endsWith('.pak.disabled.disabled')
}

function logicModToggleAction(item: InventoryItem): 'enable' | 'disable' | null {
  if (item.technologyCandidate !== 'logic-mod' || item.kind.toLocaleLowerCase() === 'directory') {
    return null
  }
  const path = item.relativePath.replaceAll('/', '\\')
  const prefix = 'Pal\\Content\\Paks\\LogicMods\\'
  if (!path.toLocaleLowerCase().startsWith(prefix.toLocaleLowerCase())) return null
  const leaf = path.slice(prefix.length)
  if (leaf.length === 0 || leaf.includes('\\') || leaf.includes('/')) return null
  const lower = leaf.toLocaleLowerCase()
  if (lower.endsWith('.pak.disabled') && !lower.slice(0, -'.disabled'.length).endsWith('.disabled')) {
    return 'enable'
  }
  if (lower.endsWith('.pak')) return 'disable'
  return null
}

function errorMessage(error: unknown): string {
  if (typeof error === 'string') return error
  if (error instanceof Error) return error.message
  return 'The backend rejected the scan without a readable error.'
}

function reportFormatLabel(format: ReportFormat): string {
  return format === 'markdown' ? 'Markdown' : 'JSON'
}

function detectorLabel(detector: string): string {
  return presentTechnology(detector)
}

function detectorStatusLabel(status: DetectorResult['status']): string {
  const labels: Readonly<Record<DetectorResult['status'], string>> = {
    complete: '確認完了',
    incomplete: '一部未確認',
    failed: '確認失敗',
    unsupported: '未対応範囲'
  }
  return labels[status]
}

function diagnosticToneClass(tone: DiagnosticTone): string {
  return `diagnostic diagnostic-${tone}`
}

function ManualPakTargetRoot({
  root,
  label = 'インストール先 Palworld'
}: {
  readonly root: string | null
  readonly label?: string
}): JSX.Element {
  return (
    <div className="manual-pak-target-root" aria-label={label}>
      <span className="manual-pak-target-root-label">{label}</span>
      <code>{root ?? 'Palworldフォルダーを選択してください'}</code>
    </div>
  )
}

function ManualPakPlanPreview({
  plan,
  writeState,
  onPrepare,
  onExecute
}: {
  readonly plan: ManualPakPlan
  readonly writeState: ManualPakWriteUiState
  readonly onPrepare: () => void
  readonly onExecute: (operationId: string) => void
}): JSX.Element {
  const operation = plan.operations[0]
  const enable = plan.kind === 'MANUAL_PAK_ENABLE_RENAME_PREVIEW'
  const supportedRootPak =
    operation !== undefined &&
    (enable
      ? /^Pal\\Content\\Paks\\[^\\/]+\.pak\.disabled$/i.test(operation.fromRef) &&
        !operation.fromRef.toLocaleLowerCase().endsWith('pal-windows.pak.disabled')
      : /^Pal\\Content\\Paks\\[^\\/]+\.pak$/i.test(operation.fromRef) &&
        !operation.fromRef.toLocaleLowerCase().endsWith('pal-windows.pak'))
  const [approved, setApproved] = useState(false)
  const authoritative =
    writeState.kind === 'prepared' || writeState.kind === 'result' ? writeState.response : undefined
  const recoveryCompleted = authoritative?.status === 'recovery-completed'
  return (
    <aside className={`manual-pak-plan manual-pak-plan-${plan.previewStatus}`}>
      <div className="manual-pak-plan-heading">
        <div>
          <p className="section-kicker">変更プラン — Preview（まだ変更しません）</p>
          <h3>{enable ? '有効化プランの確認' : '変更内容のプレビュー'}</h3>
        </div>
        <span
          className={`status-chip ${plan.previewStatus === 'ready' ? 'status-chip-action' : 'status-chip-blocked'}`}
        >
          {plan.previewStatus === 'ready' ? '▶ 確認可能' : '⛔ 停止中'}
        </span>
      </div>
      <dl className="manual-pak-plan-details">
        <div>
          <dt>現在</dt>
          <dd>{plan.currentState.sourceRef ?? '未確認'}</dd>
        </div>
        <div>
          <dt>希望状態候補</dt>
          <dd>{plan.desiredState.destinationRef ?? '未確認'}</dd>
        </div>
        <div>
          <dt>予定操作</dt>
          <dd>{operation?.kind ?? 'なし（ブロック）'}</dd>
        </div>
        <div>
          <dt>影響対象</dt>
          <dd>
            {plan.affectedTargets.length === 0 ? (
              '未確定'
            ) : (
              <ul>
                {plan.affectedTargets.map((target) => (
                  <li key={target}>{target}</li>
                ))}
              </ul>
            )}
          </dd>
        </div>
        <div>
          <dt>Backup候補</dt>
          <dd>{plan.backupCandidateRefs.join('、') || '未確定'}</dd>
        </div>
        <div>
          <dt>期待されるfilesystem状態</dt>
          <dd>
            source: {plan.expectedPostState.source} · destination:{' '}
            {plan.expectedPostState.destination}
          </dd>
        </div>
        <div>
          <dt>Runtime state</dt>
          <dd>未確認</dd>
        </div>
        <div>
          <dt>Ownership</dt>
          <dd>未確認</dd>
        </div>
        <div>
          <dt>適用権限</dt>
          <dd>false</dd>
        </div>
      </dl>
      {plan.blockers.length > 0 && (
        <div className="manual-pak-plan-blockers">
          <strong>停止理由（安全のため止めています。故障とは限りません）</strong>
          <ul>
            {plan.blockers.map((blocker) => (
              <li key={blocker.code}>
                {blocker.summary} <code>{blocker.code}</code>
              </li>
            ))}
          </ul>
        </div>
      )}
      <p className="manual-pak-plan-safety">
        これは変更内容の確認（Preview）です。この画面ではまだ何も変更しません。
        誰が入れたMODか（Ownership）や、ゲーム内で効くか（Runtime effect）は未確認です。
      </p>
      <p className="manual-pak-plan-safety">
        「実行前確認へ」を押すと、PalGuard本体が最新の状態を読み直してから最終確認を表示します（この時点でもまだ変更しません）。
      </p>
      {supportedRootPak && writeState.kind === 'idle' && (
        <button className="button button-secondary button-preview" type="button" onClick={onPrepare}>
          実行前確認へ
        </button>
      )}
      {supportedRootPak && writeState.kind === 'preparing' && (
        <p className="manual-pak-plan-safety">backendで実行前確認を準備しています…</p>
      )}
      {authoritative !== undefined && (
        <div className="manual-pak-authoritative" aria-live="polite">
          <strong>
            {authoritative.status === 'recovery-required'
              ? '前回の変更が完了していません'
              : recoveryCompleted
                ? '以前の未完了操作を復旧しました。'
                : '実行前の最終確認（PalGuard本体で再確認済み）'}
          </strong>
          {recoveryCompleted && (
            <p className="manual-pak-plan-safety">
              状態が変わった可能性があるため再スキャンしてください。
            </p>
          )}
          <dl className="manual-pak-plan-details">
            <div>
              <dt>対象</dt>
              <dd>{authoritative.sourceRef ?? '未確認'}</dd>
            </div>
            <div>
              <dt>変更後</dt>
              <dd>{authoritative.destinationRef ?? '未確認'}</dd>
            </div>
            <div>
              <dt>Ownership</dt>
              <dd>未確認</dd>
            </div>
            <div>
              <dt>Runtime effect</dt>
              <dd>未確認</dd>
            </div>
            <div>
              <dt>Backup</dt>
              <dd>実行前にPalGuardが作成・検証します</dd>
            </div>
          </dl>
          {writeState.kind === 'result' && (
            <div
              className={`manual-pak-write-result manual-pak-write-result-${authoritative.status}`}
            >
              <strong>
                {authoritative.status === 'committed'
                  ? '✓ 変更をコミットしました'
                  : authoritative.status === 'rolled-back'
                    ? '変更をロールバックしました'
                    : authoritative.status === 'recovery-required'
                      ? '復旧が必要です'
                      : authoritative.status === 'recovery-completed'
                        ? '復旧が完了しました'
                        : '変更できませんでした'}
              </strong>
              <p>Transaction: {authoritative.status.toUpperCase()}</p>
            </div>
          )}
          {!recoveryCompleted &&
            authoritative.approvalRequired &&
            authoritative.operationId !== null && (
              <>
                <p className="manual-pak-real-write-warning">
                  ⚠ 承認するとPalworldのPAKファイル名を変更します。表示された1件だけが対象です。
                </p>
                <label className="manual-pak-approval">
                  <input
                    type="checkbox"
                    checked={approved}
                    onChange={(event) => setApproved(event.target.checked)}
                  />
                  表示された1件だけをファイル名変更することを確認しました
                </label>
                {!approved && (
                  <p className="action-disabled-reason">
                    → 実行ボタンは、上の確認にチェックすると押せるようになります。
                  </p>
                )}
                <button
                  className="button button-primary button-apply"
                  type="button"
                  disabled={!approved || writeState.kind === 'executing'}
                  onClick={() => {
                    if (authoritative.operationId !== null) onExecute(authoritative.operationId)
                  }}
                >
                  この1件をファイル名変更する
                </button>
              </>
            )}
          {writeState.kind === 'executing' && (
            <p className="manual-pak-plan-safety">実行・検証中です…</p>
          )}
          <BlockerNote codes={authoritative.blockers} />
        </div>
      )}
      {writeState.kind === 'failure' && (
        <p className="manual-pak-plan-safety">実行前確認に失敗しました: {writeState.message}</p>
      )}
    </aside>
  )
}

function InventoryRow({
  item,
  selectable,
  selected,
  onSelect,
  canPreview,
  previewPlan,
  onPreview,
  writeState,
  onPrepare,
  onExecute
}: {
  readonly item: InventoryItem
  readonly selectable: boolean
  readonly selected: boolean
  readonly onSelect: () => void
  readonly canPreview: boolean
  readonly previewPlan: ManualPakPlan | undefined
  readonly onPreview: () => void
  readonly writeState: ManualPakWriteUiState
  readonly onPrepare: () => void
  readonly onExecute: (operationId: string) => void
}): JSX.Element {
  const itemDiagnostics = item.diagnostics.map(presentDiagnostic)
  const unknownExplanation = presentUnknownItemExplanation(item)
  const itemMeaning = presentInventoryItemMeaning(item)
  const itemAction = presentInventoryItemAction(item, canPreview)
  return (
    <li className="inventory-row">
      <div className="inventory-row-main">
        <div className="inventory-row-title">
          {selectable && (
            <input
              type="checkbox"
              aria-label={`${item.id}を選択`}
              checked={selected}
              onChange={onSelect}
            />
          )}
          <strong>{unknownExplanation?.title ?? item.id}</strong>
          {unknownExplanation === undefined && (
            <span className="technology-pill">{presentTechnology(item.technologyCandidate)}</span>
          )}
        </div>
        {unknownExplanation === undefined && (
          <span className={`status-pill status-${item.validationState}`}>
            {presentStatus(item.validationState)}
          </span>
        )}
      </div>
      <div className="inventory-guidance">
        <p>
          <strong>結果:</strong>{' '}
          {unknownExplanation === undefined ? presentStatus(item.validationState) : '未分類の候補'}
        </p>
        <p>
          <strong>意味:</strong>{' '}
          {unknownExplanation?.description ?? itemMeaning}
        </p>
        {unknownExplanation !== undefined && (
          <p className="inventory-guidance-boundary">{unknownExplanation.boundary}</p>
        )}
        <p>
          <strong>今すること:</strong> {unknownExplanation?.action ?? itemAction}
        </p>
        {unknownExplanation !== undefined && (
          <>
            <p>
              <strong>まだ分からないこと:</strong> {unknownExplanation.unverified.join(' / ')}
            </p>
            <p className="unknown-item-evidence-note">{unknownExplanation.evidenceNote}</p>
          </>
        )}
      </div>
      <code className="inventory-path">{item.relativePath}</code>
      {canPreview && (
        <button
          className="button button-secondary manual-pak-preview-button button-preview"
          type="button"
          onClick={onPreview}
        >
          {item.relativePath.toLocaleLowerCase().endsWith('.pak.disabled')
            ? '有効化プランを確認'
            : '無効化プランを確認'}
        </button>
      )}
      {itemDiagnostics.length > 0 && (
        <div className="inventory-row-diagnostics">
          {itemDiagnostics.map((diagnostic) => (
            <span key={`${item.id}-${diagnostic.code}`} className="inline-diagnostic">
              {diagnostic.title}
            </span>
          ))}
        </div>
      )}
      <details className="item-details">
        <summary>{unknownExplanation === undefined ? '詳細を見る' : '▶ 詳細を見る'}</summary>
        <dl>
          <div>
            <dt>観測ID</dt>
            <dd>
              <code>{item.id}</code>
            </dd>
          </div>
          <div>
            <dt>技術コード</dt>
            <dd>{item.technologyCandidate}</dd>
          </div>
          <div>
            <dt>判定コード</dt>
            <dd>{item.validationState}</dd>
          </div>
          <div>
            <dt>観測種別</dt>
            <dd>{item.kind}</dd>
          </div>
          <div>
            <dt>根拠</dt>
            <dd>{item.evidenceSummary}</dd>
          </div>
          {itemDiagnostics.length > 0 && (
            <div>
              <dt>関連する診断</dt>
              <dd>
                {itemDiagnostics.map((diagnostic) => (
                  <span key={`${item.id}-detail-${diagnostic.code}`} className="detail-diagnostic">
                    {diagnostic.title} <code>{diagnostic.code}</code>
                  </span>
                ))}
              </dd>
            </div>
          )}
        </dl>
      </details>
      {previewPlan !== undefined && (
        <ManualPakPlanPreview
          plan={previewPlan}
          writeState={writeState}
          onPrepare={onPrepare}
          onExecute={onExecute}
        />
      )}
    </li>
  )
}

function ManualPakBatchControls({
  action,
  selectedIds,
  eligibleItems,
  state,
  onActionChange,
  onSelectAll,
  onClear,
  onPrepare,
  onExecute
}: {
  readonly action: 'disable' | 'enable'
  readonly selectedIds: ReadonlySet<string>
  readonly eligibleItems: readonly InventoryItem[]
  readonly state: ManualPakBatchUiState
  readonly onActionChange: (action: 'disable' | 'enable') => void
  readonly onSelectAll: () => void
  readonly onClear: () => void
  readonly onPrepare: (selectionMode: 'selected' | 'allEligible') => void
  readonly onExecute: (operationId: string) => void
}): JSX.Element {
  const response =
    state.kind === 'preparing' || state.kind === 'executing' || state.kind === 'result'
      ? state.kind === 'preparing'
        ? undefined
        : state.response
      : undefined
  const canPrepare = eligibleItems.length > 0 && selectedIds.size > 0 && state.kind === 'idle'
  return (
    <section className="manual-pak-batch" aria-labelledby="manual-pak-batch-title">
      <div className="section-heading">
        <div>
          <p className="section-kicker">Manual PAK 操作</p>
          <div className="heading-row"><h3 id="manual-pak-batch-title">1件・複数件を安全に操作</h3><HelpTip topic="manualPak" /></div>
        </div>
        <span className="inventory-result-count">対象 {eligibleItems.length}件</span>
      </div>
      <p className="section-description">
        ここから先は実際のMOD状態を変更する操作です。Previewと確認を行ってから実行します。
      </p>
      <div className="manual-pak-batch-actions">
        <button
          className={`button ${action === 'disable' ? 'button-primary' : 'button-secondary'}`}
          type="button"
          onClick={() => onActionChange('disable')}
        >
          無効化するMODを選ぶ
        </button>
        <button
          className={`button ${action === 'enable' ? 'button-primary' : 'button-secondary'}`}
          type="button"
          onClick={() => onActionChange('enable')}
        >
          有効化するMODを選ぶ
        </button>
        <button
          className="button button-secondary"
          type="button"
          onClick={onSelectAll}
          disabled={eligibleItems.length === 0 || state.kind !== 'idle'}
        >
          eligibleな全てを選択
        </button>
        <button
          className="button button-secondary"
          type="button"
          onClick={onClear}
          disabled={state.kind !== 'idle'}
        >
          選択解除
        </button>
      </div>
      <p className="manual-pak-batch-count">
        選択中: {selectedIds.size}件 · 方向: {action === 'disable' ? '無効化' : '有効化'}
      </p>
      {canPrepare && (
        <button
          className="button button-secondary"
          type="button"
          onClick={() => onPrepare('selected')}
        >
          {selectedIds.size}件の{action === 'disable' ? '無効化' : '有効化'}プランを確認
        </button>
      )}
      {eligibleItems.length > 0 &&
        state.kind === 'idle' &&
        selectedIds.size === eligibleItems.length && (
          <button
            className="button button-secondary button-preview"
            type="button"
            onClick={() => onPrepare('allEligible')}
          >
            eligibleな全件のプランを確認
          </button>
        )}
      {state.kind === 'preparing' && (
        <p className="manual-pak-plan-safety">backend authoritative previewを準備しています…</p>
      )}
      {response !== undefined && (
        <div className="manual-pak-batch-preview" aria-live="polite">
          <strong>
            {response.status === 'legacy-close-plan'
              ? '旧形式の未完了記録を安全に閉じます'
              : response.status === 'recovery-required'
                ? '復旧が必要です'
                : 'backend authoritative batch preview'}
          </strong>
          <p>
            {response.selectedCount}件 · {response.direction === 'disable' ? '無効化' : '有効化'} ·
            適用済み {response.appliedCount}件
          </p>
          <ul>
            {response.targets.map((target) => (
              <li key={`${target.sourceRef}-${target.destinationRef}`}>
                <code>
                  {target.sourceRef} → {target.destinationRef}
                </code>
              </li>
            ))}
          </ul>
          {response.approvalRequired && response.operationId !== null && (
            <>
              {response.actionKind !== 'legacy-close' && (
                <p className="manual-pak-real-write-warning">
                  ⚠ 承認するとPalworldのPAKファイル名を変更します。表示された対象だけを変更します。
                </p>
              )}
              <button
                className={`button ${response.actionKind === 'legacy-close' ? 'button-secondary' : 'button-primary manual-pak-real-write-button'}`}
                type="button"
                onClick={() => {
                  if (response.operationId !== null) onExecute(response.operationId)
                }}
                disabled={state.kind === 'executing'}
              >
                {response.actionKind === 'legacy-close'
                  ? '旧記録を安全に閉じる'
                  : '表示された' + response.selectedCount + '件だけを変更する'}
              </button>
            </>
          )}
          {state.kind === 'executing' && (
            <p className="manual-pak-plan-safety">
              {response.actionKind === 'legacy-close'
                ? '旧journalの再検証とclose marker作成中です…'
                : 'Backup・適用・検証中です…'}
            </p>
          )}
          {state.kind === 'result' &&
            response.status !== 'prepared' &&
            response.status !== 'legacy-close-plan' && (
            <p className={`manual-pak-write-result manual-pak-write-result-${response.status}`}>
              {response.status === 'committed'
                ? `✓ ${response.selectedCount}件を${response.direction === 'disable' ? '無効化' : '有効化'}しました。Transaction: COMMITTED`
                : response.status === 'legacy-closed'
                  ? '旧形式の未完了記録を閉じました。対象ファイルは変更していません。'
                : response.status === 'rolled-back'
                  ? '変更はロールバックされました。'
                  : response.status === 'recovery-completed'
                    ? '復旧が完了しました。再スキャンしてください。'
                    : response.status === 'recovery-required'
                      ? '復旧が必要です。成功として扱っていません。'
                      : '変更は完了していません。'}
            </p>
          )}
          {response.blockers.length > 0 && (
            <div className="manual-pak-plan-blockers">
              <ul>
                {response.blockers.map((blocker) => (
                  <li key={blocker}>{blocker}</li>
                ))}
              </ul>
            </div>
          )}
        </div>
      )}
      {state.kind === 'failure' && (
        <p className="manual-pak-write-result manual-pak-write-result-blocked">
          実行に失敗しました: {state.message}
        </p>
      )}
    </section>
  )
}

function DiagnosticCard({ code }: { readonly code: string }): JSX.Element {
  const diagnostic = presentDiagnostic(code)
  return (
    <li className={diagnosticToneClass(diagnostic.tone)}>
      <div className="diagnostic-heading">
        <span className="diagnostic-mark" aria-hidden="true">
          {diagnostic.tone === 'problem' ? '!' : diagnostic.tone === 'attention' ? '△' : 'i'}
        </span>
        <strong>結果: {diagnostic.title}</strong>
      </div>
      <p className="diagnostic-meaning">
        <strong>意味:</strong> {diagnostic.description}
      </p>
      <p className="diagnostic-action">
        <strong>今すること:</strong> {diagnostic.action}
      </p>
      <code>{diagnostic.code}</code>
    </li>
  )
}

function RelationshipRow({
  summary,
  items
}: {
  readonly summary: ReturnType<typeof presentRelationshipSummaries>[number]
  readonly items: readonly InventoryItem[]
}): JSX.Element {
  const relationship = summary.relationships[0]
  const heading =
    summary.relation === 'REQUIRES'
      ? summary.sourceLabel
      : relationship === undefined
        ? `${summary.sourceLabel} ↔ ${summary.targetLabel}`
        : presentRelationshipDirection(relationship, items)
  const stateClass = `relationship-state-${summary.state}`
  return (
    <li className="relationship-row">
      <div className="relationship-row-heading">
        <strong>{heading}</strong>
        <span className={`status-pill ${stateClass}`}>
          {presentRelationshipStateLabel(summary.state)}
        </span>
      </div>
      <p className="relationship-conclusion">
        <strong>結果:</strong> {presentRelationshipSummaryConclusion(summary)}
      </p>
      <p className="relationship-reason">
        <strong>意味:</strong> {presentRelationshipSummaryAssessment(summary)}
      </p>
      <p className="relationship-action">
        <strong>今すること:</strong>{' '}
        {presentRelationshipSummaryAction(summary).split('\n').map((line, index) => (
          <span key={line}>
            {index > 0 && <br />}
            {line}
          </span>
        ))}
      </p>
      <p className="relationship-unverified">
        <strong>まだ分からないこと:</strong> {presentRelationshipSummaryUnverified(summary)}
      </p>
      <details className="relationship-technical-details">
        <summary>▶ 技術詳細を見る ({summary.relationships.length}件)</summary>
        {summary.relationships.map((relationshipDetail) => (
          <dl className="relationship-details" key={relationshipDetail.id}>
            <div>
              <dt>関係</dt>
              <dd>{relationshipDetail.relation}</dd>
            </div>
            <div>
              <dt>状態</dt>
              <dd>{relationshipDetail.status}</dd>
            </div>
            <div>
              <dt>From</dt>
              <dd><code>{relationshipDetail.sourceRef}</code></dd>
            </div>
            <div>
              <dt>To</dt>
              <dd><code>{relationshipDetail.targetRef}</code></dd>
            </div>
            <div>
              <dt>根拠</dt>
              <dd>{relationshipDetail.evidenceSummary}</dd>
            </div>
            <div>
              <dt>関係ID</dt>
              <dd><code>{relationshipDetail.id}</code></dd>
            </div>
            {relationshipDetail.diagnostics.length > 0 && (
              <div>
                <dt>関連診断</dt>
                <dd>{relationshipDetail.diagnostics.join(', ')}</dd>
              </div>
            )}
          </dl>
        ))}
      </details>
    </li>
  )
}

function FailureState({ rawMessage }: { readonly rawMessage: string }): JSX.Element {
  const error = humanizeScanError(rawMessage)
  return (
    <div className="failure-state">
      <div className="failure-heading">
        <span className="diagnostic-mark" aria-hidden="true">
          !
        </span>
        <div>
          <p className="section-kicker">スキャン結果</p>
          <h2>スキャンできませんでした</h2>
        </div>
      </div>
      <p>{error.message}</p>
      <details>
        <summary>技術情報を表示</summary>
        <code>{error.code}</code>
        <pre>{rawMessage}</pre>
      </details>
    </div>
  )
}

function App(): JSX.Element {
  const [state, setState] = useState<ScanViewState>({ kind: 'idle' })
  const [targetMode, setTargetMode] = useState<'client' | 'server'>('client')
  const [candidateRoot, setCandidateRoot] = useState<string | null>(() => {
    const storedRoot = window.localStorage.getItem(LAST_PALWORLD_ROOT_STORAGE_KEY)
    return storedRoot !== null && storedRoot.length > 0 ? storedRoot : null
  })
  const [palworldStopped, setPalworldStopped] = useState(false)
  const [steamIdle, setSteamIdle] = useState(false)
  const [technologyFilter, setTechnologyFilter] = useState('all')
  const [attentionOnly, setAttentionOnly] = useState(false)
  const [query, setQuery] = useState('')
  const [reportExport, setReportExport] = useState<ReportExportState>({ kind: 'idle' })
  const [prerequisiteState, setPrerequisiteState] = useState<PrerequisiteViewState>({ kind: 'idle' })
  const [ue4ssAssessmentState, setUe4ssAssessmentState] = useState<Ue4ssAssessmentViewState>({
    kind: 'idle'
  })
  const [ue4ssRuntimeEvidenceState, setUe4ssRuntimeEvidenceState] =
    useState<Ue4ssRuntimeEvidenceViewState>({ kind: 'idle' })
  const [palSchemaCatalogState, setPalSchemaCatalogState] = useState<PalSchemaCatalogViewState>({
    kind: 'idle'
  })
  const [selectedPalSchemaReleaseId, setSelectedPalSchemaReleaseId] = useState<number | null>(null)
  const [palSchemaAdoptionState, setPalSchemaAdoptionState] = useState<PalSchemaAdoptionViewState>({
    kind: 'idle'
  })
  const [ue4ssUpdatePlanState, setUe4ssUpdatePlanState] = useState<Ue4ssUpdatePlanViewState>({
    kind: 'idle'
  })
  const [ue4ssApplyState, setUe4ssApplyState] = useState<
    | { readonly kind: 'idle' }
    | { readonly kind: 'preparing' }
    | { readonly kind: 'prepared' | 'result'; readonly response: Ue4ssApplyResponse }
    | { readonly kind: 'failure'; readonly message: string }
  >({ kind: 'idle' })
  const [ue4ssProofAuthorizationState, setUe4ssProofAuthorizationState] =
    useState<Ue4ssProofAuthorizationState>({ kind: 'idle' })
  const [ue4ssApplyApproved, setUe4ssApplyApproved] = useState(false)
  const [ue4ssRecoveryState, setUe4ssRecoveryState] =
    useState<Ue4ssRecoveryDiscoveryState>({ kind: 'idle' })
  const [ue4ssRecoveryApproved, setUe4ssRecoveryApproved] = useState(false)
  const [previewItemId, setPreviewItemId] = useState<string | null>(null)
  const [manualPakWriteStates, setManualPakWriteStates] = useState<
    ReadonlyMap<string, ManualPakWriteUiState>
  >(new Map())
  const [manualPakBatchAction, setManualPakBatchAction] = useState<'disable' | 'enable'>('disable')
  const [manualPakBatchSelectedIds, setManualPakBatchSelectedIds] = useState<ReadonlySet<string>>(
    new Set()
  )
  const [manualPakBatchState, setManualPakBatchState] = useState<ManualPakBatchUiState>({
    kind: 'idle'
  })
  const [manualPakInstallSource, setManualPakInstallSource] = useState<string | null>(null)
  const [manualPakInstallState, setManualPakInstallState] = useState<ManualPakInstallUiState>({
    kind: 'idle'
  })
  const [logicModInstallSource, setLogicModInstallSource] = useState<string | null>(null)
  const [logicModInstallState, setLogicModInstallState] = useState<LogicModInstallUiState>({
    kind: 'idle'
  })
  const [logicModToggleStates, setLogicModToggleStates] = useState<
    ReadonlyMap<string, LogicModToggleUiState>
  >(new Map())
  const [logicModUninstallStates, setLogicModUninstallStates] = useState<
    ReadonlyMap<string, LogicModUninstallUiState>
  >(new Map())
  const [logicModUpdateStates, setLogicModUpdateStates] = useState<
    ReadonlyMap<string, LogicModUpdateUiState>
  >(new Map())
  const [logicModBundleStates, setLogicModBundleStates] = useState<ReadonlyMap<string, LogicModBundleUiState>>(new Map())
  const logicModBundleGeneration = useRef(0)
  const [wholeModRefreshKey, setWholeModRefreshKey] = useState(0)
  const invalidateLogicModBundleAssessments = (): void => {
    logicModBundleGeneration.current += 1
    setLogicModBundleStates(new Map())
  }
  const [logicModUpdateRecoveryState, setLogicModUpdateRecoveryState] =
    useState<LogicModUpdateUiState>({ kind: 'idle' })
  const [manualPakBatchInstallSources, setManualPakBatchInstallSources] = useState<readonly string[]>([])
  const [manualPakBatchInstallState, setManualPakBatchInstallState] =
    useState<ManualPakBatchInstallUiState>({ kind: 'idle' })
  const [manualPakUninstallState, setManualPakUninstallState] =
    useState<ManualPakUninstallUiState>({ kind: 'idle' })
  const [manualPakBatchUninstallRefs, setManualPakBatchUninstallRefs] = useState<ReadonlySet<string>>(
    new Set()
  )
  const [manualPakBatchUninstallApproved, setManualPakBatchUninstallApproved] = useState(false)
  const [manualPakBatchUninstallState, setManualPakBatchUninstallState] =
    useState<ManualPakBatchUninstallUiState>({ kind: 'idle' })
  const [manualPakBatchUninstallRecoveryState, setManualPakBatchUninstallRecoveryState] =
    useState<ManualPakBatchUninstallRecoveryDiscoveryState>({ kind: 'idle' })
  const [manualPakProvenanceDiscoveryState, setManualPakProvenanceDiscoveryState] =
    useState<ManualPakProvenanceDiscoveryState>({ kind: 'idle' })
  const [recentManualPakOperations, setRecentManualPakOperations] = useState<
    readonly { time: string; direction: string; count: number; status: string }[]
  >([])

  useEffect(() => {
    if (candidateRoot === null || candidateRoot === 'repo://fixtures/mvp1-steam-client') {
      setLogicModUpdateRecoveryState({ kind: 'idle' })
      return
    }
    let active = true
    setLogicModUpdateRecoveryState({ kind: 'preparing' })
    void invoke<unknown>('discover_logic_mod_update_recovery', {
      request: { candidateRoot }
    })
      .then((raw) => parseLogicModUpdateResponse(raw))
      .then((response) => {
        if (!active) return
        setLogicModUpdateRecoveryState(
          response.status === 'clear' ? { kind: 'idle' } : { kind: 'result', response }
        )
      })
      .catch((error: unknown) => {
        if (active) {
          setLogicModUpdateRecoveryState({ kind: 'failure', message: errorMessage(error) })
        }
      })
    return () => {
      active = false
    }
  }, [candidateRoot])

  const discoverManualPakProvenance = async (root: string): Promise<void> => {
    setManualPakProvenanceDiscoveryState({ kind: 'loading' })
    try {
      const raw = await invoke<unknown>('list_committed_manual_pak_installs', {
        request: { candidateRoot: root }
      })
      setManualPakProvenanceDiscoveryState({
        kind: 'success',
        candidates: parseCommittedManualPakInstallCandidates(raw)
      })
    } catch (error: unknown) {
      setManualPakProvenanceDiscoveryState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const discoverManualPakBatchUninstallRecovery = async (root: string): Promise<void> => {
    setManualPakBatchUninstallRecoveryState({ kind: 'loading' })
    try {
      const raw = await invoke<unknown>('discover_manual_pak_batch_uninstall_recovery', {
        request: { candidateRoot: root }
      })
      setManualPakBatchUninstallRecoveryState({
        kind: 'success',
        candidate: parseManualPakBatchUninstallRecoveryCandidate(raw)
      })
    } catch (error: unknown) {
      setManualPakBatchUninstallRecoveryState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const discoverUe4ssRecovery = async (root: string): Promise<void> => {
    setUe4ssRecoveryState({ kind: 'loading' })
    setUe4ssRecoveryApproved(false)
    try {
      const raw = await invoke<unknown>('discover_ue4ss_recovery', {
        request: { candidateRoot: root }
      })
      setUe4ssRecoveryState({
        kind: 'success',
        response: parseUe4ssRecoveryResponse(raw)
      })
    } catch (error: unknown) {
      setUe4ssRecoveryState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const recoverUe4ssTransaction = async (): Promise<void> => {
    if (
      candidateRoot === null ||
      ue4ssRecoveryState.kind !== 'success' ||
      ue4ssRecoveryState.response.operationId === null ||
      ue4ssRecoveryState.response.approvalDigest === null ||
      !ue4ssRecoveryApproved
    ) {
      return
    }
    try {
      const raw = await invoke<unknown>('recover_ue4ss_transaction', {
        request: {
          candidateRoot,
          operationId: ue4ssRecoveryState.response.operationId,
          approved: true,
          approvalDigest: ue4ssRecoveryState.response.approvalDigest
        }
      })
      setUe4ssRecoveryState({
        kind: 'success',
        response: parseUe4ssRecoveryResponse(raw)
      })
      setUe4ssRecoveryApproved(false)
    } catch (error: unknown) {
      setUe4ssRecoveryState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const chooseRoot = async (): Promise<void> => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: 'Palworldフォルダーを選択'
      })
      if (typeof selected === 'string') {
        setCandidateRoot(selected)
        invalidateLogicModBundleAssessments()
        setState({ kind: 'idle' })
        setReportExport({ kind: 'idle' })
        setPrerequisiteState({ kind: 'idle' })
        setUe4ssAssessmentState({ kind: 'idle' })
        setUe4ssRuntimeEvidenceState({ kind: 'idle' })
        setPalSchemaAdoptionState({ kind: 'idle' })
        setUe4ssUpdatePlanState({ kind: 'idle' })
        setUe4ssApplyState({ kind: 'idle' })
        setUe4ssProofAuthorizationState({ kind: 'idle' })
        setUe4ssRecoveryState({ kind: 'idle' })
        setUe4ssRecoveryApproved(false)
        setPreviewItemId(null)
        setManualPakWriteStates(new Map())
        setManualPakBatchSelectedIds(new Set())
        setManualPakBatchState({ kind: 'idle' })
        setManualPakInstallSource(null)
        setManualPakInstallState({ kind: 'idle' })
        setLogicModInstallSource(null)
        setLogicModInstallState({ kind: 'idle' })
        setLogicModToggleStates(new Map())
        setLogicModUninstallStates(new Map())
        setLogicModUpdateStates(new Map())
        setLogicModUpdateRecoveryState({ kind: 'idle' })
        setManualPakBatchInstallSources([])
        setManualPakBatchInstallState({ kind: 'idle' })
        setManualPakUninstallState({ kind: 'idle' })
        setManualPakBatchUninstallRecoveryState({ kind: 'idle' })
        setManualPakProvenanceDiscoveryState({ kind: 'idle' })
      }
    } catch (error: unknown) {
      setState({ kind: 'failure', rawMessage: errorMessage(error) })
    }
  }

  const scan = async (): Promise<void> => {
    if (candidateRoot === null || !palworldStopped || !steamIdle || state.kind === 'loading') return
    setUe4ssRuntimeEvidenceState({ kind: 'idle' })
    setState({ kind: 'loading' })
    try {
      const result = await invoke<ScanResult>('scan_steam_client', { request: { candidateRoot } })
      invalidateLogicModBundleAssessments()
      try {
        window.localStorage.setItem(LAST_PALWORLD_ROOT_STORAGE_KEY, candidateRoot)
      } catch {
        // A preference write failure must not change the authoritative scan result.
      }
      setTechnologyFilter('all')
      setAttentionOnly(false)
      setQuery('')
      setReportExport({ kind: 'idle' })
      setPrerequisiteState({ kind: 'loading' })
      setUe4ssAssessmentState({ kind: 'loading' })
      setPalSchemaCatalogState({ kind: 'idle' })
      setSelectedPalSchemaReleaseId(null)
      setPalSchemaAdoptionState({ kind: 'idle' })
      setUe4ssUpdatePlanState({ kind: 'idle' })
      setUe4ssApplyState({ kind: 'idle' })
      setUe4ssProofAuthorizationState({ kind: 'idle' })
      setUe4ssRecoveryState({ kind: 'loading' })
      setUe4ssRecoveryApproved(false)
      setPreviewItemId(null)
      setManualPakWriteStates(new Map())
      setManualPakBatchSelectedIds(new Set())
      setManualPakBatchState({ kind: 'idle' })
      setManualPakInstallSource(null)
      setManualPakInstallState({ kind: 'idle' })
      setLogicModInstallSource(null)
      setLogicModInstallState({ kind: 'idle' })
      setLogicModToggleStates(new Map())
      setLogicModUninstallStates(new Map())
      setManualPakBatchInstallSources([])
      setManualPakBatchInstallState({ kind: 'idle' })
      setManualPakUninstallState({ kind: 'idle' })
      setManualPakBatchUninstallRefs(new Set())
      setManualPakBatchUninstallApproved(false)
      setManualPakBatchUninstallState({ kind: 'idle' })
      setManualPakBatchUninstallRecoveryState({ kind: 'loading' })
      setManualPakProvenanceDiscoveryState({ kind: 'loading' })
      setState({ kind: 'success', result })
      void discoverManualPakProvenance(candidateRoot)
      void discoverManualPakBatchUninstallRecovery(candidateRoot)
      void discoverUe4ssRecovery(candidateRoot)
      void checkPrerequisiteReleaseMetadata(candidateRoot)
      void assessUe4ssManagement(candidateRoot)
    } catch (error: unknown) {
      setState({ kind: 'failure', rawMessage: errorMessage(error) })
    }
  }

  const checkPrerequisiteReleaseMetadata = async (root: string): Promise<void> => {
    setPrerequisiteState({ kind: 'loading' })
    try {
      const report = await invoke<PrerequisiteVersionReport>('check_prerequisite_versions', {
        request: { candidateRoot: root }
      })
      const palSchema = report.items.find((item) => item.component === 'PalSchema')
      setSelectedPalSchemaReleaseId((current) =>
        current ?? palSchema?.upstream.releaseCatalog[0]?.releaseId ?? null
      )
      setPrerequisiteState({ kind: 'success', report })
    } catch (error: unknown) {
      setPrerequisiteState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const assessUe4ssManagement = async (root: string): Promise<void> => {
    setUe4ssAssessmentState({ kind: 'loading' })
    try {
      const assessment = await invoke<Ue4ssManagementAssessment>('assess_ue4ss_management', {
        request: { candidateRoot: root }
      })
      setUe4ssAssessmentState({ kind: 'success', assessment })
    } catch (error: unknown) {
      setUe4ssAssessmentState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const observeUe4ssRuntimeEvidence = async (root: string): Promise<void> => {
    if (ue4ssRuntimeEvidenceState.kind === 'loading') return
    setUe4ssRuntimeEvidenceState({ kind: 'loading', root })
    try {
      const raw = await invoke<unknown>('observe_ue4ss_runtime_evidence', {
        request: { candidateRoot: root }
      })
      setUe4ssRuntimeEvidenceState({
        kind: 'success',
        root,
        evidence: parseUe4ssRuntimeModuleEvidence(raw),
        observedAt: new Date().toLocaleString('ja-JP')
      })
    } catch {
      setUe4ssRuntimeEvidenceState({
        kind: 'success',
        root,
        evidence: parseUe4ssRuntimeModuleEvidence({
          status: 'UNVERIFIABLE',
          observedProcessCount: null
        }),
        observedAt: new Date().toLocaleString('ja-JP')
      })
    }
  }

  const loadPalSchemaReleases = async (): Promise<void> => {
    if (palSchemaCatalogState.kind === 'loading') return
    setPalSchemaCatalogState({ kind: 'loading' })
    try {
      const releases = await invoke<readonly PalSchemaReleaseEvidence[]>('list_palschema_releases')
      setPalSchemaCatalogState({ kind: 'success', releases })
      setSelectedPalSchemaReleaseId(releases[0]?.releaseId ?? null)
      setUe4ssUpdatePlanState({ kind: 'idle' })
      setUe4ssApplyState({ kind: 'idle' })
      setUe4ssProofAuthorizationState({ kind: 'idle' })
    } catch (error: unknown) {
      setPalSchemaCatalogState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const assessPalSchemaAdoption = async (root: string): Promise<void> => {
    if (palSchemaAdoptionState.kind === 'loading') return
    setPalSchemaAdoptionState({ kind: 'loading' })
    try {
      const plan = await invoke<PalSchemaAdoptionPlan>('assess_palschema_adoption', {
        request: { candidateRoot: root }
      })
      setPalSchemaAdoptionState({ kind: 'success', plan })
    } catch (error: unknown) {
      setPalSchemaAdoptionState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const previewUe4ssUpdatePlan = async (root: string, releaseId: number): Promise<void> => {
    setUe4ssUpdatePlanState({ kind: 'loading' })
    setUe4ssApplyState({ kind: 'idle' })
    setUe4ssProofAuthorizationState({ kind: 'idle' })
    setUe4ssApplyApproved(false)
    try {
      const plan = await invoke<Ue4ssUpdatePlan>('preview_ue4ss_update_plan', {
        request: { candidateRoot: root, selectedPalSchemaReleaseId: releaseId }
      })
      setUe4ssUpdatePlanState({ kind: 'success', plan })
    } catch (error: unknown) {
      setUe4ssUpdatePlanState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareUe4ssUpdate = async (): Promise<void> => {
    if (
      candidateRoot === null ||
      selectedPalSchemaReleaseId === null ||
      ue4ssUpdatePlanState.kind !== 'success' ||
      !ue4ssApplyApproved
    ) {
      return
    }
    setUe4ssApplyState({ kind: 'preparing' })
    setUe4ssProofAuthorizationState({ kind: 'idle' })
    try {
      const response = await invoke<Ue4ssApplyResponse>('prepare_ue4ss_update', {
        request: {
          candidateRoot,
          selectedPalSchemaReleaseId,
          approved: true
        }
      })
      setUe4ssApplyState({ kind: 'prepared', response })
    } catch (error: unknown) {
      setUe4ssApplyState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const authorizePm20RealUe4ssApply = async (): Promise<void> => {
    if (candidateRoot === null || ue4ssApplyState.kind !== 'prepared') return
    const request = buildPm20RealUe4ssAuthorizationRequest(
      candidateRoot,
      ue4ssApplyState.response
    )
    if (request === null) return

    setUe4ssProofAuthorizationState({ kind: 'authorizing' })
    try {
      await invoke<Ue4ssApplyResponse>('authorize_pm20_real_ue4ss_apply_proof', { request })
      setUe4ssProofAuthorizationState({ kind: 'authorized' })
    } catch (error: unknown) {
      setUe4ssProofAuthorizationState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeUe4ssUpdate = async (): Promise<void> => {
    if (ue4ssApplyState.kind !== 'prepared') return
    const isSyntheticFixture = candidateRoot === 'repo://fixtures/mvp1-steam-client'
    if (
      !isSyntheticFixture &&
      (ue4ssProofAuthorizationState.kind !== 'authorized' ||
        !isPm20RealUe4ssProofPrepared(candidateRoot, ue4ssApplyState.response))
    ) {
      return
    }
    const response = ue4ssApplyState.response
    if (response.operationId === null || response.approvalDigest === null) return
    setUe4ssProofAuthorizationState({ kind: 'idle' })
    try {
      const result = await invoke<Ue4ssApplyResponse>('execute_ue4ss_update', {
        request: {
          operationId: response.operationId,
          approved: true,
          approvalDigest: response.approvalDigest
        }
      })
      setUe4ssApplyState({ kind: 'result', response: result })
    } catch (error: unknown) {
      setUe4ssApplyState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const setManualPakWriteState = (itemId: string, next: ManualPakWriteUiState): void => {
    setManualPakWriteStates((current) => {
      const updated = new Map(current)
      updated.set(itemId, next)
      return updated
    })
  }

  const prepareManualPakWrite = async (
    itemId: string,
    planKind: ManualPakPlan['kind']
  ): Promise<void> => {
    if (candidateRoot === null) return
    setManualPakWriteState(itemId, { kind: 'preparing' })
    try {
      const command =
        planKind === 'MANUAL_PAK_ENABLE_RENAME_PREVIEW'
          ? 'prepare_manual_pak_enable'
          : 'prepare_manual_pak_disable'
      const raw = await invoke<unknown>(command, {
        request: { candidateRoot, selectedItemId: itemId }
      })
      const response = parseManualPakWriteResponse(raw)
      setManualPakWriteState(itemId, { kind: 'prepared', response })
    } catch (error: unknown) {
      setManualPakWriteState(itemId, { kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeManualPakWrite = async (
    itemId: string,
    operationId: string,
    planKind: ManualPakPlan['kind']
  ): Promise<void> => {
    setManualPakWriteState(itemId, { kind: 'executing' })
    try {
      const command =
        planKind === 'MANUAL_PAK_ENABLE_RENAME_PREVIEW'
          ? 'execute_manual_pak_enable'
          : 'execute_manual_pak_disable'
      const raw = await invoke<unknown>(command, {
        request: { operationId, approved: true }
      })
      const response = parseManualPakWriteResponse(raw)
      setManualPakWriteState(itemId, { kind: 'result', response })
    } catch (error: unknown) {
      setManualPakWriteState(itemId, { kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareManualPakBatch = async (
    selectionMode: 'selected' | 'allEligible'
  ): Promise<void> => {
    if (candidateRoot === null || state.kind !== 'success' || manualPakBatchState.kind !== 'idle')
      return
    setManualPakBatchState({ kind: 'preparing' })
    try {
      const raw = await invoke<unknown>('prepare_manual_pak_batch', {
        request: {
          candidateRoot,
          selectedItemIds: selectionMode === 'allEligible' ? [] : [...manualPakBatchSelectedIds],
          requestedAction: manualPakBatchAction,
          selectionMode
        }
      })
      setManualPakBatchState({ kind: 'result', response: parseManualPakBatchResponse(raw) })
    } catch (error: unknown) {
      setManualPakBatchState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeManualPakBatch = async (operationId: string): Promise<void> => {
    if (manualPakBatchState.kind !== 'result') return
    const preview = manualPakBatchState.response
    setManualPakBatchState({ kind: 'executing', response: preview })
    try {
      const raw = await invoke<unknown>('execute_manual_pak_batch', {
        request: { operationId, approved: true, approvalDigest: preview.approvalDigest ?? '' }
      })
      const response = parseManualPakBatchResponse(raw)
      setManualPakBatchState({ kind: 'result', response })
      if (response.status !== 'prepared' && response.status !== 'blocked') {
        setRecentManualPakOperations((current) =>
          [
            {
              time: new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }),
              direction: response.direction === 'disable' ? '無効化' : '有効化',
              count: response.selectedCount,
              status: response.status
            },
            ...current
          ].slice(0, 5)
        )
      }
    } catch (error: unknown) {
      setManualPakBatchState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const chooseManualPakInstallSource = async (): Promise<void> => {
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        title: 'インストールするManual PAKを選択',
        filters: [{ name: 'PAK', extensions: ['pak'] }]
      })
      if (typeof selected === 'string') {
        setManualPakInstallSource(selected)
        setManualPakInstallState({ kind: 'idle' })
      }
    } catch (error: unknown) {
      setManualPakInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareManualPakInstall = async (): Promise<void> => {
    if (candidateRoot === null || manualPakInstallSource === null) return
    setManualPakInstallState({ kind: 'preparing' })
    try {
      const raw = await invoke<unknown>('prepare_manual_pak_install', {
        request: { candidateRoot, sourcePath: manualPakInstallSource }
      })
      setManualPakInstallState({ kind: 'result', response: parseManualPakInstallResponse(raw) })
    } catch (error: unknown) {
      setManualPakInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeManualPakInstall = async (operationId: string): Promise<void> => {
    if (manualPakInstallState.kind !== 'result') return
    const preview = manualPakInstallState.response
    setManualPakInstallState({ kind: 'executing', response: preview })
    try {
      const raw = await invoke<unknown>('execute_manual_pak_install', {
        request: { operationId, approved: true }
      })
      setManualPakInstallState({ kind: 'result', response: parseManualPakInstallResponse(raw) })
    } catch (error: unknown) {
      setManualPakInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const chooseLogicModInstallSource = async (): Promise<void> => {
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        title: 'インストールするLogicModを選択',
        filters: [{ name: 'PAK', extensions: ['pak'] }]
      })
      if (typeof selected === 'string') {
        setLogicModInstallSource(selected)
        setLogicModInstallState({ kind: 'idle' })
      }
    } catch (error: unknown) {
      setLogicModInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareLogicModInstall = async (): Promise<void> => {
    if (candidateRoot === null || logicModInstallSource === null) return
    setLogicModInstallState({ kind: 'preparing' })
    try {
      const raw = await invoke<unknown>('prepare_logic_mod_install', {
        request: { candidateRoot, sourcePath: logicModInstallSource }
      })
      setLogicModInstallState({ kind: 'result', response: parseLogicModInstallResponse(raw) })
    } catch (error: unknown) {
      setLogicModInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeLogicModInstall = async (operationId: string): Promise<void> => {
    if (logicModInstallState.kind !== 'result') return
    const preview = logicModInstallState.response
    setLogicModInstallState({ kind: 'executing', response: preview })
    try {
      const raw = await invoke<unknown>('execute_logic_mod_install', {
        request: { operationId, approved: true }
      })
      setLogicModInstallState({ kind: 'result', response: parseLogicModInstallResponse(raw) })
    } catch (error: unknown) {
      setLogicModInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareLogicModToggle = async (
    item: InventoryItem,
    action: 'enable' | 'disable'
  ): Promise<void> => {
    if (candidateRoot === null) return
    setLogicModToggleStates((current) => new Map(current).set(item.id, { kind: 'preparing' }))
    try {
      const raw = await invoke<unknown>('prepare_logic_mod_toggle', {
        request: { candidateRoot, selectedItemId: item.id, requestedAction: action }
      })
      setLogicModToggleStates((current) =>
        new Map(current).set(item.id, { kind: 'result', response: parseLogicModToggleResponse(raw) })
      )
    } catch (error: unknown) {
      setLogicModToggleStates((current) =>
        new Map(current).set(item.id, { kind: 'failure', message: errorMessage(error) })
      )
    }
  }

  const executeLogicModToggle = async (itemId: string, operationId: string): Promise<void> => {
    const currentState = logicModToggleStates.get(itemId)
    if (currentState?.kind !== 'result') return
    const preview = currentState.response
    setLogicModToggleStates((current) =>
      new Map(current).set(itemId, { kind: 'executing', response: preview })
    )
    try {
      const raw = await invoke<unknown>('execute_logic_mod_toggle', {
        request: { operationId, approved: true }
      })
      setLogicModToggleStates((current) =>
        new Map(current).set(itemId, { kind: 'result', response: parseLogicModToggleResponse(raw) })
      )
    } catch (error: unknown) {
      setLogicModToggleStates((current) =>
        new Map(current).set(itemId, { kind: 'failure', message: errorMessage(error) })
      )
    }
  }

  const prepareLogicModUninstall = async (item: InventoryItem): Promise<void> => {
    if (candidateRoot === null) return
    setLogicModUninstallStates((current) =>
      new Map(current).set(item.id, { kind: 'preparing' })
    )
    try {
      const raw = await invoke<unknown>('prepare_logic_mod_uninstall', {
        request: { candidateRoot, selectedItemId: item.id }
      })
      setLogicModUninstallStates((current) =>
        new Map(current).set(item.id, {
          kind: 'result',
          response: parseLogicModUninstallResponse(raw)
        })
      )
    } catch (error: unknown) {
      setLogicModUninstallStates((current) =>
        new Map(current).set(item.id, { kind: 'failure', message: errorMessage(error) })
      )
    }
  }

  const executeLogicModUninstall = async (itemId: string, operationId: string): Promise<void> => {
    const currentState = logicModUninstallStates.get(itemId)
    if (currentState?.kind !== 'result') return
    const preview = currentState.response
    setLogicModUninstallStates((current) =>
      new Map(current).set(itemId, { kind: 'executing', response: preview })
    )
    try {
      const raw = await invoke<unknown>('execute_logic_mod_uninstall', {
        request: {
          operationId,
          approved: true,
          approvalDigest: preview.approvalDigest ?? ''
        }
      })
      setLogicModUninstallStates((current) =>
        new Map(current).set(itemId, {
          kind: 'result',
          response: parseLogicModUninstallResponse(raw)
        })
      )
    } catch (error: unknown) {
      setLogicModUninstallStates((current) =>
        new Map(current).set(itemId, { kind: 'failure', message: errorMessage(error) })
      )
    }
  }

  const prepareLogicModUpdate = async (item: InventoryItem, sourcePath: string): Promise<void> => {
    if (candidateRoot === null) return
    setLogicModUpdateStates((current) =>
      new Map(current).set(item.id, { kind: 'preparing' })
    )
    try {
      const raw = await invoke<unknown>('prepare_logic_mod_update', {
        request: { candidateRoot, selectedItemId: item.id, sourcePath }
      })
      setLogicModUpdateStates((current) =>
        new Map(current).set(item.id, {
          kind: 'result',
          response: parseLogicModUpdateResponse(raw)
        })
      )
    } catch (error: unknown) {
      setLogicModUpdateStates((current) =>
        new Map(current).set(item.id, { kind: 'failure', message: errorMessage(error) })
      )
    }
  }

  const chooseLogicModUpdateSource = async (item: InventoryItem): Promise<void> => {
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        title: '同名のLogicMod PAK component更新元を選択',
        filters: [{ name: 'PAK', extensions: ['pak'] }]
      })
      if (typeof selected === 'string') {
        await prepareLogicModUpdate(item, selected)
      }
    } catch (error: unknown) {
      setLogicModUpdateStates((current) =>
        new Map(current).set(item.id, { kind: 'failure', message: errorMessage(error) })
      )
    }
  }

  const executeLogicModUpdate = async (itemId: string, operationId: string): Promise<void> => {
    const currentState = logicModUpdateStates.get(itemId)
    if (currentState?.kind !== 'result') return
    const preview = currentState.response
    setLogicModUpdateStates((current) =>
      new Map(current).set(itemId, { kind: 'executing', response: preview })
    )
    try {
      const raw = await invoke<unknown>('execute_logic_mod_update', {
        request: { operationId, approved: true }
      })
      const response = parseLogicModUpdateResponse(raw)
      setLogicModUpdateStates((current) =>
        new Map(current).set(itemId, { kind: 'result', response })
      )
      if (response.status === 'recovery-required') {
        setLogicModUpdateRecoveryState({ kind: 'result', response })
      }
    } catch (error: unknown) {
      setLogicModUpdateStates((current) =>
        new Map(current).set(itemId, { kind: 'failure', message: errorMessage(error) })
      )
    }
  }

  const prepareLogicModUpdateRecovery = async (operationId: string): Promise<void> => {
    if (candidateRoot === null) return
    setLogicModUpdateRecoveryState({ kind: 'preparing' })
    try {
      const raw = await invoke<unknown>('prepare_logic_mod_update_recovery', {
        request: { candidateRoot, operationId }
      })
      setLogicModUpdateRecoveryState({
        kind: 'result',
        response: parseLogicModUpdateResponse(raw)
      })
    } catch (error: unknown) {
      setLogicModUpdateRecoveryState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeLogicModUpdateRecovery = async (operationId: string): Promise<void> => {
    if (logicModUpdateRecoveryState.kind !== 'result') return
    const preview = logicModUpdateRecoveryState.response
    setLogicModUpdateRecoveryState({ kind: 'executing', response: preview })
    try {
      const raw = await invoke<unknown>('execute_logic_mod_update', {
        request: { operationId, approved: true }
      })
      setLogicModUpdateRecoveryState({
        kind: 'result',
        response: parseLogicModUpdateResponse(raw)
      })
    } catch (error: unknown) {
      setLogicModUpdateRecoveryState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const chooseManualPakBatchInstallSources = async (): Promise<void> => {
    try {
      const selected = await open({
        directory: false,
        multiple: true,
        title: '一括インストールするManual PAKを選択',
        filters: [{ name: 'PAK', extensions: ['pak'] }]
      })
      if (Array.isArray(selected) && selected.every((path): path is string => typeof path === 'string')) {
        setManualPakBatchInstallSources(selected)
        setManualPakBatchInstallState({ kind: 'idle' })
      }
    } catch (error: unknown) {
      setManualPakBatchInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareManualPakBatchInstall = async (): Promise<void> => {
    if (candidateRoot === null || manualPakBatchInstallSources.length < 2) return
    setManualPakBatchInstallState({ kind: 'preparing' })
    try {
      const raw = await invoke<unknown>('prepare_manual_pak_batch_install', {
        request: { candidateRoot, sourcePaths: [...manualPakBatchInstallSources] }
      })
      setManualPakBatchInstallState({
        kind: 'result',
        response: parseManualPakBatchInstallResponse(raw)
      })
    } catch (error: unknown) {
      setManualPakBatchInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeManualPakBatchInstall = async (operationId: string): Promise<void> => {
    if (manualPakBatchInstallState.kind !== 'result') return
    const preview = manualPakBatchInstallState.response
    setManualPakBatchInstallState({ kind: 'executing', response: preview })
    try {
      const raw = await invoke<unknown>('execute_manual_pak_batch_install', {
        request: {
          operationId,
          approved: true,
          approvalDigest: preview.approvalDigest ?? ''
        }
      })
      setManualPakBatchInstallState({
        kind: 'result',
        response: parseManualPakBatchInstallResponse(raw)
      })
    } catch (error: unknown) {
      setManualPakBatchInstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareManualPakBatchUninstall = async (): Promise<void> => {
    if (manualPakBatchUninstallRefs.size < 2 || manualPakBatchUninstallState.kind !== 'idle') return
    setManualPakBatchUninstallState({ kind: 'preparing' })
    setManualPakBatchUninstallApproved(false)
    try {
      const raw = await invoke<unknown>('prepare_manual_pak_batch_uninstall', {
        request: { managedInstallRefs: [...manualPakBatchUninstallRefs] }
      })
      setManualPakBatchUninstallState({
        kind: 'result',
        response: parseManualPakBatchUninstallResponse(raw)
      })
    } catch (error: unknown) {
      setManualPakBatchUninstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareManualPakBatchUninstallRecovery = async (): Promise<void> => {
    if (
      candidateRoot === null ||
      manualPakBatchUninstallState.kind !== 'idle' ||
      manualPakBatchUninstallRecoveryState.kind !== 'success' ||
      manualPakBatchUninstallRecoveryState.candidate === null
    ) {
      return
    }
    const candidate = manualPakBatchUninstallRecoveryState.candidate
    if (candidate.targets.length < 2 || candidate.targets.length > 64) return
    if (!confirm('この未完了操作を安全に終了します。')) return
    setManualPakBatchUninstallState({ kind: 'preparing' })
    setManualPakBatchUninstallApproved(false)
    try {
      const raw = await invoke<unknown>('prepare_manual_pak_batch_uninstall', {
        request: { managedInstallRefs: candidate.targets.map((target) => target.provenanceRef) }
      })
      setManualPakBatchUninstallState({
        kind: 'result',
        response: parseManualPakBatchUninstallResponse(raw)
      })
    } catch (error: unknown) {
      setManualPakBatchUninstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeManualPakBatchUninstall = async (operationId: string): Promise<void> => {
    if (manualPakBatchUninstallState.kind !== 'result') return
    const preview = manualPakBatchUninstallState.response
    setManualPakBatchUninstallState({ kind: 'executing', response: preview })
    try {
      const raw = await invoke<unknown>('execute_manual_pak_batch_uninstall', {
        request: {
          operationId,
          approved: true,
          approvalDigest: preview.approvalDigest ?? ''
        }
      })
      const response = parseManualPakBatchUninstallResponse(raw)
      setManualPakBatchUninstallState({ kind: 'result', response })
      if (
        preview.actionKind === 'batch-uninstall-recovery' &&
        response.status === 'recovery-completed' &&
        candidateRoot !== null
      ) {
        void discoverManualPakBatchUninstallRecovery(candidateRoot)
        void discoverManualPakProvenance(candidateRoot)
      }
    } catch (error: unknown) {
      setManualPakBatchUninstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const prepareManualPakUninstall = async (): Promise<void> => {
    if (
      manualPakInstallState.kind !== 'result' ||
      manualPakInstallState.response.status !== 'committed' ||
      manualPakInstallState.response.operationId === null
    ) {
      return
    }
    setManualPakUninstallState({ kind: 'preparing' })
    try {
      const raw = await invoke<unknown>('prepare_manual_pak_uninstall', {
        request: { installOperationId: manualPakInstallState.response.operationId }
      })
      setManualPakUninstallState({
        kind: 'result',
        response: parseManualPakUninstallResponse(raw)
      })
    } catch (error: unknown) {
      setManualPakUninstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const executeManualPakUninstall = async (operationId: string): Promise<void> => {
    if (manualPakUninstallState.kind !== 'result') return
    const preview = manualPakUninstallState.response
    setManualPakUninstallState({ kind: 'executing', response: preview })
    try {
      const raw = await invoke<unknown>('execute_manual_pak_uninstall', {
        request: {
          operationId,
          approved: true,
          approvalDigest: preview.approvalDigest ?? ''
        }
      })
      setManualPakUninstallState({
        kind: 'result',
        response: parseManualPakUninstallResponse(raw)
      })
    } catch (error: unknown) {
      setManualPakUninstallState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const result = state.kind === 'success' ? state.result : undefined
  const loadOrderAnalysis = useMemo(
    () => (result === undefined ? undefined : analyzeLoadOrder(result.inventory)),
    [result]
  )
  const relationshipSummaries = useMemo(
    () =>
      result === undefined
        ? []
        : presentRelationshipSummaries(result.inventory.relationships, result.inventory.items),
    [result]
  )
  const attentionRelationshipSummaries = useMemo(
    () => relationshipSummaries.filter((summary) => summary.state !== 'confirmed'),
    [relationshipSummaries]
  )
  const routineRelationshipSummaries = useMemo(
    () => relationshipSummaries.filter((summary) => summary.state === 'confirmed'),
    [relationshipSummaries]
  )
  const unresolvedRelationships =
    result === undefined || loadOrderAnalysis === undefined
      ? []
      : loadOrderAnalysis.unresolvedRelationshipIds.map((relationshipId) =>
          result.inventory.relationships.find((relationship) => relationship.id === relationshipId)
        )

  const exportReport = async (format: ReportFormat): Promise<void> => {
    if (result === undefined || reportExport.kind === 'saving') return
    setReportExport({ kind: 'saving', format })
    const content =
      format === 'markdown'
        ? renderDiagnosticReportMarkdown(result)
        : renderDiagnosticReportJson(result)
    try {
      const response = await invoke<{ readonly filename: string }>('export_diagnostic_report', {
        request: { format, content }
      })
      setReportExport({ kind: 'success', filename: response.filename })
    } catch {
      setReportExport({ kind: 'failure' })
    }
  }

  const diagnostics = useMemo(
    () => (result === undefined ? [] : collectDiagnostics(result)),
    [result]
  )
  const technologies = useMemo(
    () =>
      result === undefined
        ? []
        : [...new Set(result.inventory.items.map((item) => item.technologyCandidate))].sort(),
    [result]
  )
  const filteredItems = useMemo(() => {
    if (result === undefined) return []
    const normalizedQuery = query.trim().toLocaleLowerCase()
    return result.inventory.items.filter((item) => {
      const matchesTechnology =
        technologyFilter === 'all' || item.technologyCandidate === technologyFilter
      const matchesAttention = !attentionOnly || item.diagnostics.length > 0
      const matchesQuery =
        normalizedQuery.length === 0 ||
        [
          item.id,
          item.relativePath,
          item.evidenceSummary,
          presentTechnology(item.technologyCandidate)
        ]
          .join(' ')
          .toLocaleLowerCase()
          .includes(normalizedQuery)
      return matchesTechnology && matchesAttention && matchesQuery
    })
  }, [attentionOnly, query, result, technologyFilter])
  const isDefaultInventoryView =
    query.trim().length === 0 && technologyFilter === 'all' && !attentionOnly
  const attentionItems = useMemo(
    () => filteredItems.filter((item) => item.diagnostics.length > 0),
    [filteredItems]
  )
  const routineItems = useMemo(
    () => filteredItems.filter((item) => item.diagnostics.length === 0),
    [filteredItems]
  )
  const categoryCounts = useMemo(() => {
    const counts = new Map<string, number>()
    result?.inventory.items.forEach((item) =>
      counts.set(item.technologyCandidate, (counts.get(item.technologyCandidate) ?? 0) + 1)
    )
    return counts
  }, [result])
  const isPartial = result !== undefined && (!result.complete || !result.inventory.complete)
  const ue4ssRecoveryNeedsAttention =
    ue4ssRecoveryState.kind === 'failure' ||
    (ue4ssRecoveryState.kind === 'success' &&
      ue4ssRecoveryState.response.status !== 'none' &&
      ue4ssRecoveryState.response.status !== 'recovery-completed')
  const manualPakPlans = useMemo((): ReadonlyMap<string, ManualPakPlan> => {
    if (result === undefined) return new Map()
    return new Map(
      result.inventory.items.map((item) => {
        const isDisabled = item.relativePath.toLocaleLowerCase().endsWith('.pak.disabled')
        const plan = isDisabled
          ? createManualPakEnablePlan(result, item.id)
          : createManualPakDisablePlan(result, item.id)
        return [item.id, plan] as const
      })
    )
  }, [result])
  const manualPakBatchEligibleItems = useMemo(
    () =>
      result === undefined
        ? []
        : result.inventory.items.filter((item) => isBatchEligible(item, manualPakBatchAction)),
    [manualPakBatchAction, result]
  )
  const manualPakBatchUninstallCandidates =
    manualPakProvenanceDiscoveryState.kind === 'success'
      ? manualPakProvenanceDiscoveryState.candidates
      : []
  const manualPakBatchUninstallRecoveryCandidate =
    manualPakBatchUninstallRecoveryState.kind === 'success'
      ? manualPakBatchUninstallRecoveryState.candidate
      : null
  const toggleManualPakBatchSelection = (itemId: string): void => {
    setManualPakBatchSelectedIds((current) => {
      const next = new Set(current)
      if (next.has(itemId)) next.delete(itemId)
      else if (next.size < 64) next.add(itemId)
      return next
    })
  }
  const selectAllManualPakBatchItems = (): void => {
    setManualPakBatchSelectedIds(
      new Set(manualPakBatchEligibleItems.slice(0, 64).map((item) => item.id))
    )
  }

  const pm20ProofPrepared =
    ue4ssApplyState.kind === 'prepared' &&
    isPm20RealUe4ssProofPrepared(candidateRoot, ue4ssApplyState.response)
  const renderInventoryItem = (item: InventoryItem): JSX.Element => {
    const plan = manualPakPlans.get(item.id)
    return (
      <InventoryRow
        key={item.id}
        item={item}
        selectable={manualPakBatchEligibleItems.some((eligible) => eligible.id === item.id)}
        selected={manualPakBatchSelectedIds.has(item.id)}
        onSelect={() => toggleManualPakBatchSelection(item.id)}
        canPreview={plan?.currentState.sourceRef !== null && plan !== undefined}
        previewPlan={previewItemId === item.id ? plan : undefined}
        onPreview={() => setPreviewItemId(item.id)}
        writeState={manualPakWriteStates.get(item.id) ?? { kind: 'idle' }}
        onPrepare={() => {
          if (plan !== undefined) {
            void prepareManualPakWrite(item.id, plan.kind)
          }
        }}
        onExecute={(operationId) => {
          if (plan !== undefined) {
            void executeManualPakWrite(item.id, operationId, plan.kind)
          }
        }}
      />
    )
  }

  return (
    <main className="scan-app" aria-labelledby="scan-title">
      <header className="scan-header">
        <div>
          <p className="scan-eyebrow">PalGuard · Safe MOD Manager</p>
          <h1 id="scan-title">Palworld MOD 診断・管理</h1>
          <p className="scan-lede">
            スキャンは読み取り専用です。変更は、Preview → 承認 → バックアップ → 実行 → 検証
            の順でだけ行います。セーブデータは変更しません。
          </p>
        </div>
        <span className="scan-safety-badge">
          <span aria-hidden="true">🛡</span> 変更は承認制
        </span>
      </header>

      <UpdateCheckCard />

      <nav className="target-mode-switch" aria-label="対象の種類">
        <button
          className={`button ${targetMode === 'client' ? 'button-primary' : 'button-secondary'}`}
          type="button"
          aria-pressed={targetMode === 'client'}
          onClick={() => setTargetMode('client')}
        >
          Steamクライアント（自分のPCのPalworld）
        </button>
        <button
          className={`button ${targetMode === 'server' ? 'button-primary' : 'button-secondary'}`}
          type="button"
          aria-pressed={targetMode === 'server'}
          onClick={() => setTargetMode('server')}
        >
          専用サーバー（PalServer）
        </button>
        <span className="target-mode-current">
          現在の対象: {targetMode === 'client' ? 'Steamクライアント' : '専用サーバー'}
        </span>
      </nav>

      {targetMode === 'server' ? (
        <DedicatedServerPanel />
      ) : (
        <>
      <FirstUseSteps
        rootSelected={candidateRoot !== null}
        confirmed={palworldStopped && steamIdle}
        scanned={result !== undefined}
      />
      <section className="target-card" aria-labelledby="target-title">
        <div className="target-card-heading">
          <div>
            <p className="section-kicker">対象</p>
            <div className="heading-row">
              <h2 id="target-title">Palworld Steamクライアント</h2>
              <HelpTip topic="scan" />
            </div>
          </div>
          <span
            className={`connection-dot ${candidateRoot === null ? 'connection-dot-muted' : ''}`}
          >
            {candidateRoot === null ? '未選択' : '選択済み'}
          </span>
        </div>
        <div className="target-path" aria-label="選択中のPalworldフォルダー">
          <code>{candidateRoot ?? 'Palworldフォルダーを選択してください'}</code>
        </div>
        <p className="target-note">
          例: <code>C:\Program Files (x86)\Steam\steamapps\common\Palworld</code>
          （Palworld.exe があるフォルダー）。選んだフォルダーはPalGuard本体（バックエンド）で検証され、決められた範囲だけを読み取ります。
        </p>
        <div className="scan-actions">
          <button
            className="button button-secondary"
            type="button"
            onClick={chooseRoot}
            disabled={state.kind === 'loading'}
          >
            {candidateRoot === null ? 'フォルダーを選択' : 'フォルダーを変更'}
          </button>
          <button
            className="button button-primary"
            type="button"
            disabled={
              state.kind === 'loading' || candidateRoot === null || !palworldStopped || !steamIdle
            }
            onClick={scan}
          >
            {state.kind === 'loading'
              ? 'スキャン中…'
              : result === undefined
                ? 'スキャン'
                : '再スキャン'}
          </button>
        </div>
        {state.kind !== 'loading' && (candidateRoot === null || !palworldStopped || !steamIdle) && (
          <p className="action-disabled-reason" aria-live="polite">
            <span aria-hidden="true">→</span>{' '}
            {candidateRoot === null
              ? 'スキャンするには、先に「フォルダーを選択」でPalworldのフォルダーを選んでください。'
              : 'スキャンするには、下の「スキャン前の確認」の2項目にチェックを入れてください。'}
          </p>
        )}
        <fieldset className="scan-confirmations">
          <legend>スキャン前の確認</legend>
          <label aria-label="Palworld is stopped">
            <input
              type="checkbox"
              checked={palworldStopped}
              onChange={(event) => setPalworldStopped(event.target.checked)}
            />
            Palworldを終了している
          </label>
          <label aria-label="Steam is not updating or installing Palworld">
            <input
              type="checkbox"
              checked={steamIdle}
              onChange={(event) => setSteamIdle(event.target.checked)}
            />
            SteamがPalworldを更新・インストールしていない
          </label>
          <small>PalGuardがプロセスを終了したり、Steamを操作したりすることはありません。</small>
        </fieldset>
      </section>

      <section className={`scan-status scan-status-${state.kind}`} aria-live="polite">
        {state.kind === 'idle' && (
          <div className="empty-state">
            <span className="empty-state-icon" aria-hidden="true">
              ◎
            </span>
            <div>
              <h2>スキャンを始めましょう</h2>
              <p>Palworldフォルダーを選択し、スキャン前の確認を済ませてください。</p>
            </div>
          </div>
        )}
        {state.kind === 'loading' && (
          <div className="progress-state">
            <span className="spinner" aria-hidden="true" />
            <div>
              <h2>スキャン中…</h2>
              <p>承認済みの範囲を読み取っています。対象ファイルは変更しません。</p>
            </div>
          </div>
        )}
        {state.kind === 'failure' && <FailureState rawMessage={state.rawMessage} />}

        {result !== undefined && (
          <div className="result-content">
            <div className="result-banner">
              <div>
                <p className="section-kicker">最終スキャン結果</p>
                <h2>{isPartial ? '一部の確認に失敗しました' : 'スキャン完了'}</h2>
                {isPartial && <p>取得できた結果を表示しています。未確認の範囲があります。</p>}
              </div>
              <div className="result-meta">
                <strong>{result.inventory.items.length}</strong>
                <span>MOD候補</span>
                <small>
                  {result.observations.length} observations · {result.version}
                </small>
              </div>
            </div>

            <section className="scan-guidance" aria-labelledby="scan-guidance-title">
              <div className="scan-guidance-heading">
                <div>
                  <p className="section-kicker">案内</p>
                  <div className="heading-row"><h2 id="scan-guidance-title">スキャン結果と次にやること</h2><HelpTip topic="status" /></div>
                </div>
                <span className="scan-guidance-badge">読み取り結果</span>
              </div>
              <p className="scan-guidance-intro">
                今回の読み取り結果をまとめました。必要な項目だけ、下の案内から確認できます。
              </p>
              <div className="scan-guidance-status" aria-live="polite">
                {isPartial && (
                  <p className="scan-guidance-status-attention">
                    <strong>要確認:</strong> 一部の確認に失敗しました。取得できた結果を表示しています。{' '}
                    <a href="#diagnostics-title">確認ポイントを見る</a>
                  </p>
                )}
                {ue4ssRecoveryNeedsAttention && (
                  <p className="scan-guidance-status-attention">
                    <strong>{ue4ssRecoveryState.kind === 'failure' ? '要確認' : '要対応'}:</strong>{' '}
                    {ue4ssRecoveryState.kind === 'failure'
                      ? 'UE4SSの更新状態を安全に確認できません。'
                      : '未完了のUE4SS更新があります。'}{' '}
                    <a href="#ue4ss-recovery-title">UE4SSの安全確認を見る</a>
                  </p>
                )}
                {!isPartial && !ue4ssRecoveryNeedsAttention && diagnostics.length === 0 && (
                  <p className="scan-guidance-status-clear">
                    現在の読み取り範囲で追加の確認ポイントはありません。
                  </p>
                )}
                {!isPartial && !ue4ssRecoveryNeedsAttention && diagnostics.length > 0 && (
                  <p className="scan-guidance-status-attention">
                    <strong>要確認:</strong> 確認ポイントがあります。{' '}
                    <a href="#diagnostics-title">確認ポイントを見る</a>
                  </p>
                )}
              </div>
              <StatusLegend />
              <div className="scan-guidance-next">
                <h3>次にやること</h3>
                <nav aria-label="スキャン結果の主な確認先">
                  <a className="button button-secondary" href="#inventory-title">
                    MOD候補を確認する
                  </a>
                  <a className="button button-secondary" href="#diagnostics-title">
                    確認ポイントを見る
                  </a>
                  <a className="button button-secondary" href="#relationships-title">
                    依存・競合の根拠を見る
                  </a>
                </nav>
              </div>
            </section>

            <section className="report-export" aria-labelledby="report-export-title">
              <div>
                <p className="section-kicker">レポート</p>
                <h2 id="report-export-title">診断結果を保存</h2>
                <p className="section-description">
                  現在表示している読み取り結果を、あとで見返せるファイルとして保存します。
                </p>
              </div>
              <div className="report-export-actions">
                <button
                  className="button button-secondary"
                  type="button"
                  onClick={() => void exportReport('markdown')}
                  disabled={reportExport.kind === 'saving'}
                >
                  {reportExport.kind === 'saving' && reportExport.format === 'markdown'
                    ? '保存中…'
                    : 'Markdownレポートを保存'}
                </button>
                <button
                  className="button button-secondary"
                  type="button"
                  onClick={() => void exportReport('json')}
                  disabled={reportExport.kind === 'saving'}
                >
                  {reportExport.kind === 'saving' && reportExport.format === 'json'
                    ? '保存中…'
                    : 'JSONレポートを保存'}
                </button>
              </div>
              <p className="report-export-status" aria-live="polite">
                {reportExport.kind === 'success' && (
                  <span className="report-export-success">
                    保存しました: {reportExport.filename}
                  </span>
                )}
                {reportExport.kind === 'failure' && (
                  <span className="report-export-failure">レポートを保存できませんでした</span>
                )}
                {reportExport.kind === 'saving' && (
                  <span className="report-export-saving">
                    {reportFormatLabel(reportExport.format)}を保存しています…
                  </span>
                )}
              </p>
            </section>

            <SafetyCenterPanel
              key={'safety-center:' + (candidateRoot ?? '')}
              candidateRoot={candidateRoot}
              result={result}
            />

            <section className="summary-section" aria-labelledby="summary-title">
              <div className="section-heading">
                <div>
                  <p className="section-kicker">概要</p>
                  <h2 id="summary-title">スキャン結果の概要</h2>
                </div>
                <span className={`result-state ${isPartial ? 'result-state-partial' : ''}`}>
                  {isPartial ? '部分結果' : '確認完了'}
                </span>
              </div>
              <p className="section-description">
                PalGuardが今回見つけたMODや関連ファイルの候補数です。ここでは全体像を確認できます。
              </p>
              <div className="summary-grid">
                <div className="summary-total">
                  <strong>{result.inventory.items.length}</strong>
                  <span>候補 合計</span>
                </div>
                {technologies.map((technology) => (
                  <div className="summary-stat" key={technology}>
                    <strong>{categoryCounts.get(technology) ?? 0}</strong>
                    <span>{presentTechnology(technology)}</span>
                  </div>
                ))}
              </div>
            </section>

            <section className="prerequisite-section ue4ss-recovery-section" aria-labelledby="ue4ss-recovery-title">
              <div className="section-heading">
                <div>
                  <p className="section-kicker">UE4SSの安全確認</p>
                  <div className="heading-row"><h2 id="ue4ss-recovery-title">未完了のUE4SS更新</h2><HelpTip topic="recovery" /></div>
                </div>
              </div>
              <p className="section-description">
                UE4SSの更新が途中で止まっていないか確認する場所です。{ue4ssRecoveryState.kind === 'success' &&
                  ue4ssRecoveryState.response.status === 'none'
                  ? '未完了の更新がなければ、通常ここで操作する必要はありません。'
                  : '表示された状態と技術詳細を確認してから判断してください。'}
              </p>
              {ue4ssRecoveryState.kind === 'loading' && (
                <p className="prerequisite-note">未完了のUE4SS更新を確認しています…</p>
              )}
              {ue4ssRecoveryState.kind === 'failure' && (
                <div className="prerequisite-error">
                  未完了のUE4SS更新を安全に確認できません。操作はブロックされています。
                  <details className="prerequisite-technical-details">
                    <summary>技術詳細</summary>
                    <code>{ue4ssRecoveryState.message}</code>
                  </details>
                </div>
              )}
              {ue4ssRecoveryState.kind === 'success' &&
                (ue4ssRecoveryState.response.status === 'none' ? (
                  <p className="prerequisite-note">未完了のUE4SS更新はありません。</p>
                ) : (
                  <aside className="manual-pak-recovery-entry" aria-labelledby="ue4ss-recovery-entry-title">
                    <h3 id="ue4ss-recovery-entry-title">
                      {ue4ssRecoveryState.response.status === 'recovery-completed'
                        ? 'UE4SS更新を安全に終了しました'
                        : '未完了のUE4SS更新があります'}
                    </h3>
                    {ue4ssRecoveryState.response.status === 'recovery-completed' ? (
                      <p>対象は更新前の状態へ戻りました。再スキャンしてください。</p>
                    ) : (
                      <>
                        <p>
                          PalGuardの再起動・中断後に残った更新を、確認できる対象だけ安全に終了します。
                          Real UE4SS Applyはこの画面から解禁されません。
                        </p>
                        <dl className="prerequisite-details">
                          <div>
                            <dt>対象root</dt>
                            <dd><code>{ue4ssRecoveryState.response.rootRef ?? '確認できません'}</code></dd>
                          </div>
                          <div>
                            <dt>transaction phase</dt>
                            <dd><code>{ue4ssRecoveryState.response.phase ?? '確認できません'}</code></dd>
                          </div>
                          <div>
                            <dt>対象件数</dt>
                            <dd>{ue4ssRecoveryState.response.targetCount}件</dd>
                          </div>
                          <div>
                            <dt>ADD / REPLACE</dt>
                            <dd>
                              {ue4ssRecoveryState.response.addTargets.length}件 /{' '}
                              {ue4ssRecoveryState.response.replaceTargets.length}件
                            </dd>
                          </div>
                        </dl>
                        <details className="manual-pak-recovery-details">
                          <summary>対象とBackupの詳細</summary>
                          <p>ADD: {ue4ssRecoveryState.response.addTargets.join('、') || 'なし'}</p>
                          <p>REPLACE: {ue4ssRecoveryState.response.replaceTargets.join('、') || 'なし'}</p>
                          <p>Backup: {ue4ssRecoveryState.response.backupTargets.join('、') || 'なし'}</p>
                        </details>
                        {ue4ssRecoveryState.response.status === 'blocked' ? (
                          <p className="prerequisite-error">別の未完了操作または安全確認不足のためブロックされています。</p>
                        ) : (
                          <>
                            <label className="manual-pak-approval">
                              <input
                                type="checkbox"
                                checked={ue4ssRecoveryApproved}
                                onChange={(event) => setUe4ssRecoveryApproved(event.target.checked)}
                              />{' '}
                              表示されたUE4SS更新を安全に終了することを確認しました
                            </label>
                            <button
                              className="button button-danger manual-pak-recovery-entry-button"
                              type="button"
                              disabled={!ue4ssRecoveryApproved}
                              onClick={() => void recoverUe4ssTransaction()}
                            >
                              未完了のUE4SS更新を安全に終了
                            </button>
                          </>
                        )}
                      </>
                    )}
                    {ue4ssRecoveryState.response.blockers.length > 0 && (
                      <details className="prerequisite-technical-details">
                        <summary>技術詳細</summary>
                        <code>{ue4ssRecoveryState.response.blockers.join(', ')}</code>
                      </details>
                    )}
                  </aside>
                ))}
            </section>

            <section className="prerequisite-section" aria-labelledby="prerequisite-title">
              <div className="section-heading">
                <div>
                  <p className="section-kicker">前提ツール</p>
                  <div className="heading-row"><h2 id="prerequisite-title">前提ツール</h2><HelpTip topic="ue4ss" /></div>
                </div>
                <button
                  className="button button-secondary"
                  type="button"
                  onClick={() =>
                    candidateRoot !== null && void checkPrerequisiteReleaseMetadata(candidateRoot)
                  }
                  disabled={prerequisiteState.kind === 'loading'}
                >
                  {prerequisiteState.kind === 'loading' ? '確認中…' : '最新版を確認'}
                </button>
              </div>
              <p className="section-description">
                MODの動作に関係するUE4SSやPalSchemaなどの状態を確認します。「不明」は故障を意味せず、PalGuardが確定できていない状態です。
              </p>
              {prerequisiteState.kind === 'idle' || prerequisiteState.kind === 'loading' ? (
                <p className="prerequisite-note">
                  {prerequisiteState.kind === 'loading'
                    ? '公式リリース情報を確認しています…'
                    : '公式リリース情報は未確認です。'}
                </p>
              ) : prerequisiteState.kind === 'failure' ? (
                <div className="prerequisite-error">
                  前提ツールの確認に失敗しました。状態は不明として扱います。
                  <details className="prerequisite-technical-details">
                    <summary>技術詳細</summary>
                    <code>{prerequisiteState.message}</code>
                  </details>
                </div>
              ) : (
                <>
                  <p className="prerequisite-note">
                    ここでは前提ツールの状態と、既存の確認処理が作成する更新Previewだけを確認できます。
                    ブロックは故障ではなく、安全条件が未成立という意味です。Previewは実環境を変更せず、この画面では更新を適用しません。
                  </p>
                  <div className="prerequisite-list">
                    {prerequisiteState.report.items.map((item) => (
                      <article className="prerequisite-card" key={item.component}>
                        <div className="prerequisite-card-heading">
                          <h3>{item.component}</h3>
                          <span className="technology-pill">
                            {prerequisiteManagementSourceLabel(item.managementSource)}
                          </span>
                        </div>
                        <dl className="prerequisite-details">
                          <div>
                            <dt>検出状態 / 版</dt>
                            <dd>
                              {item.installed.version ?? prerequisiteInstalledLabel(item.installed.state)}
                            </dd>
                          </div>
                          <div>
                            <dt>最新版候補</dt>
                            <dd>{item.upstream.tag ?? '確認できません'}</dd>
                          </div>
                          <div>
                            <dt>更新判定</dt>
                            <dd>{prerequisiteComparisonLabel(item.comparisonStatus)}</dd>
                          </div>
                          <div>
                            <dt>互換性</dt>
                            <dd>{prerequisiteCompatibilityLabel(item.compatibilityStatus)}</dd>
                          </div>
                          <div>
                            <dt>管理状態</dt>
                            <dd>{prerequisiteManagementPresentation(item.managementSource).label}</dd>
                          </div>
                          {item.requiredUe4ss !== null && (
                            <div>
                              <dt>必要なUE4SS</dt>
                              <dd><code>{prerequisiteVersionValueLabel(item.requiredUe4ss)}</code></dd>
                            </div>
                          )}
                        </dl>
                        <div className="prerequisite-authority">
                          <strong>
                            管理状態: {prerequisiteManagementPresentation(item.managementSource).label}
                          </strong>
                          <p>{prerequisiteManagementPresentation(item.managementSource).explanation}</p>
                          <p>
                            <strong>今すること:</strong>{' '}
                            {prerequisiteManagementPresentation(item.managementSource).nextAction}
                          </p>
                        </div>
                        {item.upstream.error !== null && (
                          <div className="prerequisite-error">
                            最新版を確認できません。状態は不明として扱います。
                            <details className="prerequisite-technical-details">
                              <summary>技術詳細</summary>
                              <code>{item.upstream.error}</code>
                            </details>
                          </div>
                        )}
                        <details className="prerequisite-technical-details">
                          <summary>技術詳細（authority / evidence）</summary>
                          <p>
                            authority: <code>{item.managementSource}</code>
                          </p>
                          <ul className="prerequisite-evidence">
                            {[...item.installed.evidence, ...item.evidence].slice(0, 6).map((evidence) => (
                              <li key={evidence}>{evidence}</li>
                            ))}
                          </ul>
                        </details>
                        <p className="prerequisite-update-state">
                          <strong>更新:</strong>{' '}
                          {item.managementSource === 'PALGUARD_MANAGED'
                            ? '既存の更新計画基盤でPreviewを確認できます。実環境への適用は未公開です。'
                            : '現在PalGuardからは更新できません。管理状態が確認できるまで変更しません。'}
                        </p>
                        {item.component === 'UE4SS for Palworld' && item.upstream.runtimeAsset !== null && (
                          <p className="prerequisite-asset">
                            UE4SSの更新候補パッケージ:{' '}
                            <code>{item.upstream.runtimeAsset.name}</code>
                          </p>
                        )}
                        {item.component === 'PalSchema' && (
                          <div className="palschema-version-transition">
                            <p className="prerequisite-causal-note">
                              選択したPalSchemaが必要とするUE4SSとの差を確認するため、更新Previewを作成できます。
                              ここで確認するだけで、実環境は変更しません。
                            </p>
                            <div className="palschema-version-actions">
                              <button
                                className="button button-secondary"
                                type="button"
                                onClick={() =>
                                  candidateRoot !== null && void assessPalSchemaAdoption(candidateRoot)
                                }
                                disabled={
                                  candidateRoot === null || palSchemaAdoptionState.kind === 'loading'
                                }
                              >
                                {palSchemaAdoptionState.kind === 'loading'
                                  ? '管理移行できるか確認中…'
                                  : 'PalGuard管理へ移行できるか確認（読み取りのみ）'}
                              </button>
                              <button
                                className="button button-secondary"
                                type="button"
                                onClick={() => void loadPalSchemaReleases()}
                                disabled={palSchemaCatalogState.kind === 'loading'}
                              >
                                {palSchemaCatalogState.kind === 'loading'
                                  ? '候補取得中…'
                                  : '別のバージョンを選択'}
                              </button>
                            </div>
                            {palSchemaAdoptionState.kind === 'failure' && (
                              <div className="prerequisite-error">
                                管理移行できるかの読み取り確認に失敗しました。
                                <details className="prerequisite-technical-details">
                                  <summary>技術詳細</summary>
                                  <code>{palSchemaAdoptionState.message}</code>
                                </details>
                              </div>
                            )}
                            {palSchemaAdoptionState.kind === 'success' && (
                              <div className="palschema-adoption-preview">
                                <dl className="prerequisite-details">
                                  <div>
                                    <dt>現在</dt>
                                    <dd>
                                      {item.installed.version ?? prerequisiteInstalledLabel(item.installed.state)}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>更新先候補</dt>
                                    <dd>
                                      {palSchemaAdoptionState.plan.matchedRelease?.tag ??
                                        item.upstream.tag ??
                                        '確認できません'}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>対象パッケージ</dt>
                                    <dd>
                                      {palSchemaAdoptionState.plan.matchedRelease?.assetName ??
                                        item.upstream.runtimeAsset?.name ??
                                        '確認できません'}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>管理状態</dt>
                                    <dd>
                                      {prerequisiteManagementSourceLabel(
                                        normalizePrerequisiteManagementSource(
                                          palSchemaAdoptionState.plan.currentManagementSource
                                        )
                                      )}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>構成</dt>
                                    <dd>{prerequisiteEditionLabel(palSchemaAdoptionState.plan.edition)}</dd>
                                  </div>
                                  <div>
                                    <dt>判定</dt>
                                    <dd>{palschemaAdoptionStatusLabel(palSchemaAdoptionState.plan.status)}</dd>
                                  </div>
                                  <div>
                                    <dt>管理対象</dt>
                                    <dd>{palSchemaAdoptionState.plan.managedFiles.length}件</dd>
                                  </div>
                                  <div>
                                    <dt>Backup候補</dt>
                                    <dd>{palSchemaAdoptionState.plan.baselineBackupTargets.length}件</dd>
                                  </div>
                                  <div>
                                    <dt>保護対象</dt>
                                    <dd>
                                      {palSchemaAdoptionState.plan.protectedFiles.length}件
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>必要なUE4SS</dt>
                                    <dd>
                                      {prerequisiteVersionValueLabel(
                                        palSchemaAdoptionState.plan.requiredUe4ss
                                      )}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>UE4SS状態</dt>
                                    <dd>
                                      {palSchemaAdoptionState.plan.installedUe4ss.version ??
                                        prerequisiteInstalledLabel(
                                          palSchemaAdoptionState.plan.installedUe4ss.state
                                        )}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>前提条件の判定</dt>
                                    <dd>
                                      {prerequisiteUe4ssPrerequisiteLabel(
                                        palSchemaAdoptionState.plan.ue4ssPrerequisite
                                      )}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>確認結果</dt>
                                    <dd>
                                      {prerequisiteAdoptionReadinessLabel(
                                        palSchemaAdoptionState.plan.adoptionReadiness
                                      )}
                                    </dd>
                                  </div>
                                </dl>
                                <p className="prerequisite-assessment-summary">
                                  {palschemaAdoptionAssessmentLabel(
                                    palSchemaAdoptionState.plan.status
                                  )}
                                </p>
                                {palSchemaAdoptionState.plan.matchedRelease !== null && (
                                  <p className="prerequisite-note">
                                    検出したバージョン: {palSchemaAdoptionState.plan.matchedRelease.tag}（公式の通常版と完全一致）
                                  </p>
                                )}
                                {palSchemaAdoptionState.plan.blockers.length > 0 && (
                                  <div className="prerequisite-blockers">
                                    <strong>更新できない理由</strong>
                                    <ul>
                                      {palSchemaAdoptionState.plan.blockers.map((blocker) => {
                                        const explanation = prerequisiteBlockerPresentation(blocker)
                                        return (
                                          <li key={blocker}>
                                            <span>{explanation.reason}</span>
                                            <small>今すること: {explanation.nextAction}</small>
                                          </li>
                                        )
                                      })}
                                    </ul>
                                  </div>
                                )}
                                <p className="prerequisite-note">
                                  この画面は読み取り確認とPreviewのみです。実環境への更新・移行はこの画面から行えません。
                                </p>
                                <details className="prerequisite-technical-details">
                                  <summary>技術詳細（authority / evidence）</summary>
                                  <p>
                                    current authority: <code>{palSchemaAdoptionState.plan.currentManagementSource}</code>
                                    {' · '}post-adoption authority:{' '}
                                    <code>{palSchemaAdoptionState.plan.postAdoptionManagementSource}</code>
                                  </p>
                                  <p>
                                    edition: <code>{palSchemaAdoptionState.plan.edition}</code>
                                    {' · '}runtime: <code>{palSchemaAdoptionState.plan.runtimeState}</code>
                                  </p>
                                  <p>
                                    ue4ss prerequisite: <code>{palSchemaAdoptionState.plan.ue4ssPrerequisite}</code>
                                    {' · '}adoption readiness:{' '}
                                    <code>{palSchemaAdoptionState.plan.adoptionReadiness}</code>
                                  </p>
                                  <p>
                                    protected prefixes: <code>{palSchemaAdoptionState.plan.protectedPrefixes.join(', ')}</code>
                                  </p>
                                  <p>
                                    blockers: <code>{palSchemaAdoptionState.plan.blockers.join(', ') || 'NONE'}</code>
                                  </p>
                                </details>
                              </div>
                            )}
                            {(palSchemaCatalogState.kind === 'success' ||
                              item.upstream.releaseCatalog.length > 0) && (
                              <>
                                <label className="palschema-version-selector">
                                  <span>対象リリース</span>
                                  <select
                                    value={
                                      selectedPalSchemaReleaseId ??
                                      (palSchemaCatalogState.kind === 'success'
                                        ? palSchemaCatalogState.releases[0]?.releaseId ?? ''
                                        : item.upstream.releaseCatalog[0]?.releaseId ?? '')
                                    }
                                    onChange={(event) => {
                                      setSelectedPalSchemaReleaseId(
                                        event.target.value.length > 0
                                          ? Number(event.target.value)
                                          : null
                                      )
                                      setUe4ssUpdatePlanState({ kind: 'idle' })
                                    }}
                                  >
                                    {(palSchemaCatalogState.kind === 'success'
                                      ? palSchemaCatalogState.releases
                                      : item.upstream.releaseCatalog
                                    ).map((release) => (
                                      <option key={release.releaseId} value={release.releaseId}>
                                        {release.tag} · {release.asset?.name ?? 'パッケージ情報なし'}
                                      </option>
                                    ))}
                                  </select>
                                </label>
                                <button
                                  className="button button-secondary button-preview"
                                  type="button"
                                  onClick={() =>
                                    candidateRoot !== null &&
                                    selectedPalSchemaReleaseId !== null &&
                                    void previewUe4ssUpdatePlan(
                                      candidateRoot,
                                      selectedPalSchemaReleaseId
                                    )
                                  }
                                  disabled={
                                    candidateRoot === null ||
                                    selectedPalSchemaReleaseId === null ||
                                    ue4ssUpdatePlanState.kind === 'loading'
                                  }
                                >
                                  {ue4ssUpdatePlanState.kind === 'loading'
                                    ? '必要なUE4SSの更新Previewを確認中…'
                                    : '必要なUE4SSの更新Previewを確認'}
                                </button>
                              </>
                            )}
                            {palSchemaCatalogState.kind === 'failure' && (
                              <div className="prerequisite-error">
                                リリース候補を取得できませんでした。状態は不明として扱います。
                                <details className="prerequisite-technical-details">
                                  <summary>技術詳細</summary>
                                  <code>{palSchemaCatalogState.message}</code>
                                </details>
                              </div>
                            )}
                            {ue4ssUpdatePlanState.kind === 'failure' && (
                              <div className="prerequisite-error">
                                このPalSchemaに必要なUE4SSとの差を確認しましたが、現在は更新計画を確定できません。
                                <details className="prerequisite-technical-details">
                                  <summary>技術詳細</summary>
                                  <code>{ue4ssUpdatePlanState.message}</code>
                                </details>
                              </div>
                            )}
                            {ue4ssUpdatePlanState.kind === 'success' && (
                              <article className="palschema-adoption-preview" aria-label="UE4SS更新Preview">
                                <div className="prerequisite-card-heading">
                                  <h3>UE4SS更新Preview（PalSchemaの必要版に基づく）</h3>
                                  <span className="technology-pill">
                                    {ue4ssUpdatePlanStatusLabel(
                                      ue4ssUpdatePlanState.plan.planStatus
                                    )}
                                  </span>
                                </div>
                                <dl className="prerequisite-details">
                                  <div>
                                    <dt>現在の前提</dt>
                                    <dd>
                                      {ue4ssUpdatePlanState.plan.selectedPalSchemaRelease?.tag ??
                                        '確認できません'}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>必要なUE4SS</dt>
                                    <dd>
                                      {ue4ssUpdatePlanState.plan.selectedPalSchemaRelease
                                        ?.requiredUe4ss ?? '確認できません'}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>更新先パッケージ</dt>
                                    <dd>
                                      {ue4ssUpdatePlanState.plan.targetUe4ss.assetName ??
                                        ue4ssUpdatePlanState.plan.targetUe4ss.tag ??
                                        '確認できません'}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>現在のUE4SS</dt>
                                    <dd>
                                      {ue4ssUpdatePlanState.plan.currentUe4ss.installed.version ??
                                        prerequisiteInstalledLabel(
                                          ue4ssUpdatePlanState.plan.currentUe4ss.installed.state
                                        )}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>管理状態</dt>
                                    <dd>
                                      {prerequisiteManagementSourceLabel(
                                        normalizePrerequisiteManagementSource(
                                          ue4ssUpdatePlanState.plan.currentUe4ss.managementSource
                                        )
                                      )}
                                    </dd>
                                  </div>
                                  <div>
                                    <dt>対象ファイル</dt>
                                    <dd>{ue4ssUpdatePlanState.plan.affectedTargets.length}件</dd>
                                  </div>
                                  <div>
                                    <dt>Backup対象</dt>
                                    <dd>{ue4ssUpdatePlanState.plan.backupCandidateRefs.length}件</dd>
                                  </div>
                                  <div>
                                    <dt>UE4SS root identity</dt>
                                    <dd><code>{ue4ssUpdatePlanState.plan.rootIdentity ?? '確認できません'}</code></dd>
                                  </div>
                                  <div>
                                    <dt>事前条件</dt>
                                    <dd>
                                      {ue4ssUpdatePlanState.plan.blockers.length === 0
                                        ? '成立（Previewのみ）'
                                        : '未成立'}
                                    </dd>
                                  </div>
                                </dl>
                                <ul className="prerequisite-evidence">
                                  {ue4ssUpdatePlanState.plan.operations.map((operation) => (
                                    <li key={`${operation.action}:${operation.relativePath}`}>
                                      <strong>{prerequisiteOperationLabel(operation.action)}</strong>{' '}
                                      {operation.relativePath}
                                    </li>
                                  ))}
                                </ul>
                                <p className="prerequisite-note">
                                  保護して維持する対象: {ue4ssUpdatePlanState.plan.protectedRefs.length}件
                                  {' · '}確認できないため維持する対象: {ue4ssUpdatePlanState.plan.unknownRefs.length}件
                                </p>
                                {ue4ssUpdatePlanState.plan.planStatus === 'UE4SS_UPDATE_PLAN_READY' && (
                                  <div className="manual-pak-approval">
                                    <label>
                                      <input
                                        type="checkbox"
                                        checked={ue4ssApplyApproved}
                                        disabled={ue4ssApplyState.kind === 'preparing' || ue4ssApplyState.kind === 'prepared'}
                                        onChange={(event) => setUe4ssApplyApproved(event.target.checked)}
                                      />{' '}
                                      表示されたUE4SSのADD / REPLACE・Backup対象を確認し、この1回の更新を明示承認します
                                    </label>
                                    <p>
                                      UE4SS本体ファイルだけを変更します。Mods/**、設定、mods.txt / mods.json、不明な内容は変更しません。
                                    </p>
                                    <p className="manual-pak-real-write-warning">
                                      ⚠ 実行するとUE4SS本体ファイルをPalworld環境へ書き込みます。
                                    </p>
                                    {ue4ssApplyState.kind === 'prepared' && pm20ProofPrepared && (
                                      <div className="manual-pak-approval">
                                        <button
                                          className="button button-danger manual-pak-real-write-button button-no-caption"
                                          type="button"
                                          disabled={
                                            ue4ssProofAuthorizationState.kind === 'authorizing' ||
                                            ue4ssProofAuthorizationState.kind === 'authorized' ||
                                            !palworldStopped ||
                                            !steamIdle
                                          }
                                          onClick={() => void authorizePm20RealUe4ssApply()}
                                        >
                                          {ue4ssProofAuthorizationState.kind === 'authorizing'
                                            ? 'PM-20 実環境適用Proofを承認中…'
                                            : ue4ssProofAuthorizationState.kind === 'authorized'
                                              ? 'PM-20 実環境適用Proofを承認済み'
                                              : 'PM-20 実環境適用Proofを承認'}
                                        </button>
                                        {ue4ssProofAuthorizationState.kind === 'authorized' && (
                                          <p>Proof承認済み。UE4SSを更新する操作は別途必要です。</p>
                                        )}
                                        {ue4ssProofAuthorizationState.kind === 'failure' && (
                                          <p>{ue4ssProofAuthorizationState.message}</p>
                                        )}
                                      </div>
                                    )}
                                    {ue4ssApplyState.kind === 'prepared' &&
                                      (candidateRoot === 'repo://fixtures/mvp1-steam-client' ||
                                        (pm20ProofPrepared &&
                                          ue4ssProofAuthorizationState.kind === 'authorized')) && (
                                      <button
                                        className="button button-danger manual-pak-real-write-button"
                                        type="button"
                                        disabled={
                                          !palworldStopped ||
                                          !steamIdle
                                        }
                                        onClick={() => void executeUe4ssUpdate()}
                                      >
                                        UE4SSを更新
                                      </button>
                                    )}
                                    {ue4ssApplyState.kind !== 'prepared' && ue4ssApplyState.kind !== 'result' && (
                                      <button
                                        className="button button-secondary"
                                        type="button"
                                        disabled={
                                          !ue4ssApplyApproved ||
                                          ue4ssApplyState.kind === 'preparing' ||
                                          ue4ssUpdatePlanState.plan.rootIdentity === null ||
                                          !palworldStopped ||
                                          !steamIdle
                                        }
                                        onClick={() => void prepareUe4ssUpdate()}
                                      >
                                        {ue4ssApplyState.kind === 'preparing' ? '更新を準備中…' : 'このPreviewを承認して準備'}
                                      </button>
                                    )}
                                    {ue4ssApplyState.kind === 'prepared' && (
                                      <p>operation-bound approvalを発行しました。内容が変わった場合は実行せず再Previewしてください。</p>
                                    )}
                                    {ue4ssApplyState.kind === 'result' && (
                                      <>
                                        <p>更新結果: {ue4ssApplyState.response.status} · 次回Scanで状態を確認してください。</p>
                                        {ue4ssApplyState.response.status === 'blocked' &&
                                          ue4ssApplyState.response.blockers.length > 0 && (
                                            <div className="prerequisite-blockers">
                                              <strong>停止理由</strong>
                                              <ul>
                                                {ue4ssApplyState.response.blockers.map((blocker) => (
                                                  <li key={blocker}>{blocker}</li>
                                                ))}
                                              </ul>
                                            </div>
                                          )}
                                      </>
                                    )}
                                    {candidateRoot !== 'repo://fixtures/mvp1-steam-client' &&
                                      !pm20ProofPrepared && (
                                      <p>このStageでは実PalworldへのUE4SS Applyは未承認です。Real Applyは別途明示承認が必要です。</p>
                                    )}
                                    {pm20ProofPrepared &&
                                      ue4ssProofAuthorizationState.kind !== 'authorized' && (
                                        <p>PM-20 exact proofを確認後、専用ボタンで明示承認してください。</p>
                                      )}
                                    {(!palworldStopped || !steamIdle) && (
                                      <p>Palworld停止中・Steamの更新/インストール待機中を確認するまでApply準備は無効です。</p>
                                    )}
                                    {ue4ssApplyState.kind === 'failure' && <p>{ue4ssApplyState.message}</p>}
                                  </div>
                                )}
                                {ue4ssUpdatePlanState.plan.blockers.length > 0 && (
                                  <div className="prerequisite-blockers">
                                    <strong>更新計画を確定できない理由</strong>
                                    <ul>
                                      {ue4ssUpdatePlanState.plan.blockers.map((blocker) => {
                                        const explanation = prerequisiteBlockerPresentation(blocker)
                                        return (
                                          <li key={blocker}>
                                            <span>{explanation.reason}</span>
                                            <small>今すること: {explanation.nextAction}</small>
                                          </li>
                                        )
                                      })}
                                    </ul>
                                  </div>
                                )}
                                <p className="prerequisite-note">
                                  このPalSchemaに必要なUE4SSとの差を確認しました。Previewで示す変更候補は、公式ファイルを更新先パッケージへ合わせ、保護・確認できない内容を維持する想定です。
                                  runtime互換性はこの画面では確認しません。実環境への適用は未公開です。
                                </p>
                                <details className="prerequisite-technical-details">
                                  <summary>技術詳細（authority / transaction / evidence）</summary>
                                  <p>
                                    plan: <code>{ue4ssUpdatePlanState.plan.planStatus}</code>
                                    {' · '}apply authority:{' '}
                                    <code>{ue4ssUpdatePlanState.plan.applyAuthority}</code>
                                    {' · '}ownership: <code>{ue4ssUpdatePlanState.plan.ownership}</code>
                                  </p>
                                  <p>
                                    approval token: <code>{String(ue4ssUpdatePlanState.plan.approvalTokenGenerated)}</code>
                                    {' · '}transaction started:{' '}
                                    <code>{String(ue4ssUpdatePlanState.plan.transactionStarted)}</code>
                                    {' · '}real writes: <code>{ue4ssUpdatePlanState.plan.realEnvironmentWrites}</code>
                                  </p>
                                  <p>
                                    blockers: <code>{ue4ssUpdatePlanState.plan.blockers.join(', ') || 'NONE'}</code>
                                  </p>
                                  {ue4ssUpdatePlanState.plan.freshAssessment.officialPackage.error !== null && (
                                    <p>
                                      公式UE4SSパッケージ確認: 失敗
                                      {' · '}内部理由: {ue4ssUpdatePlanState.plan.freshAssessment.officialPackage.error}
                                    </p>
                                  )}
                                </details>
                              </article>
                            )}
                          </div>
                        )}
                      </article>
                    ))}
                  </div>
                  <div className="prerequisite-blockers" aria-live="polite">
                    <strong>実行時のUE4SS候補</strong>
                    <p>実行中のPalworld processから、UE4SS.dllのruntime evidenceを確認します。</p>
                    <button
                      className="button button-secondary"
                      type="button"
                      disabled={candidateRoot === null || ue4ssRuntimeEvidenceState.kind === 'loading'}
                      onClick={() => {
                        if (candidateRoot !== null) void observeUe4ssRuntimeEvidence(candidateRoot)
                      }}
                    >
                      {ue4ssRuntimeEvidenceState.kind === 'loading' ? '確認中…' : '実行時情報を確認'}
                    </button>
                    {ue4ssRuntimeEvidenceState.kind === 'success' &&
                      ue4ssRuntimeEvidenceState.root === candidateRoot && (
                        <>
                          <p>
                            <code>{ue4ssRuntimeEvidenceState.evidence.status}</code>
                            {ue4ssRuntimeEvidenceState.evidence.observedProcessCount !== null && (
                              <> · Palworld process: {ue4ssRuntimeEvidenceState.evidence.observedProcessCount}件</>
                            )}
                          </p>
                          <p>{ue4ssRuntimeEvidenceMessage(ue4ssRuntimeEvidenceState.evidence.status)}</p>
                          <small>観測時刻: {ue4ssRuntimeEvidenceState.observedAt}</small>
                        </>
                      )}
                    {ue4ssRuntimeEvidenceState.kind === 'loading' &&
                      ue4ssRuntimeEvidenceState.root === candidateRoot && (
                        <p>対象rootを確認し、限定したruntime module evidenceを取得しています。</p>
                      )}
                    <p>
                      この情報は観測時点のruntime evidenceです。恒久的なActive Root、ownership、Apply Authorityは確定しません。
                    </p>
                  </div>
                  {ue4ssAssessmentState.kind === 'failure' && (
                    <div className="prerequisite-error">
                      UE4SSの管理状態を読み取り確認できませんでした。状態は不明として扱います。
                      <details className="prerequisite-technical-details">
                        <summary>技術詳細</summary>
                        <code>{ue4ssAssessmentState.message}</code>
                      </details>
                    </div>
                  )}
                  {ue4ssAssessmentState.kind === 'success' && (
                    <article className="prerequisite-card" aria-label="UE4SS管理状態の読み取り確認">
                      <div className="prerequisite-card-heading">
                        <h3>UE4SSの管理状態</h3>
                        <span className="technology-pill">
                          {ue4ssAssessmentStatusLabel(ue4ssAssessmentState.assessment.assessment)}
                        </span>
                      </div>
                      <dl className="prerequisite-details">
                        <div>
                          <dt>検出状態 / 版</dt>
                          <dd>
                            {ue4ssAssessmentState.assessment.installed.version ??
                              prerequisiteInstalledLabel(ue4ssAssessmentState.assessment.installed.state)}
                          </dd>
                        </div>
                        <div>
                          <dt>必要版</dt>
                          <dd>
                            {prerequisiteVersionValueLabel(
                              ue4ssAssessmentState.assessment.targetRequiredUe4ss
                            )}
                          </dd>
                        </div>
                        <div>
                          <dt>必要版との比較</dt>
                          <dd>
                            {prerequisiteTargetStatusLabel(
                              ue4ssAssessmentState.assessment.targetStatus
                            )}
                          </dd>
                        </div>
                        <div>
                          <dt>公式パッケージ</dt>
                          <dd>
                            {prerequisiteOfficialPackageStatusLabel(
                              ue4ssAssessmentState.assessment.officialPackage.status
                            )}{' '}
                            {ue4ssAssessmentState.assessment.officialPackage.assetName ?? ''}
                          </dd>
                        </div>
                        <div>
                          <dt>パッケージID</dt>
                          <dd>{ue4ssAssessmentState.assessment.packageIdentity.status}</dd>
                        </div>
                        <div>
                          <dt>管理状態</dt>
                          <dd>
                            {prerequisiteManagementSourceLabel(
                              ue4ssAssessmentState.assessment.managementSource
                            )}
                          </dd>
                        </div>
                        <div>
                          <dt>保護 / 不明な内容</dt>
                          <dd>
                            {ue4ssAssessmentState.assessment.protectedContentCount} /{' '}
                            {ue4ssAssessmentState.assessment.unknownContentCount}
                          </dd>
                        </div>
                        <div>
                          <dt>更新</dt>
                          <dd>
                            {ue4ssAssessmentState.assessment.assessment ===
                            'UE4SS_MANAGEMENT_ASSESSMENT_READY'
                              ? '既存のUE4SS更新Previewを確認できます（適用不可）'
                              : '現在PalGuardからは更新できません'}
                          </dd>
                        </div>
                      </dl>
                      {ue4ssAssessmentState.assessment.packageIdentity.members.length > 0 && (
                        <div className="prerequisite-blockers">
                          <strong>公式パッケージmemberの比較</strong>
                          <ul className="prerequisite-evidence">
                            {ue4ssAssessmentState.assessment.packageIdentity.members.map((member) => (
                              <li key={member.relativePath}>
                                <code>{member.relativePath}</code> · <code>{member.status}</code>
                              </li>
                            ))}
                          </ul>
                        </div>
                      )}
                      {ue4ssAssessmentState.assessment.packageIdentity.placementQualification && (
                        <div className="prerequisite-blockers">
                          <strong>UE4SS.jsonの配置と役割</strong>
                          <dl>
                            <div>
                              <dt>公式配置</dt>
                              <dd>
                                <code>{ue4ssAssessmentState.assessment.packageIdentity.placementQualification.relativePath}</code>
                                {' · '}
                                <code>{ue4ssAssessmentState.assessment.packageIdentity.placementQualification.currentPlacement}</code>
                              </dd>
                            </div>
                            <div>
                              <dt>既知の旧配置</dt>
                              <dd>
                                <code>{ue4ssAssessmentState.assessment.packageIdentity.placementQualification.legacyPlacement}</code>
                              </dd>
                            </div>
                            <div>
                              <dt>役割</dt>
                              <dd>SDK Generatorのbackend定義</dd>
                            </div>
                          </dl>
                          <p>
                            UE4SSにはbuilt-in backendが組み込まれており、SDK Generatorはこの設定ファイルがなくても動作できます。
                            この欠落だけではUE4SS loader/runtimeの故障や非互換性は確認されていません。
                          </p>
                          <p>
                            {ue4ssAssessmentState.assessment.packageIdentity.status === 'MATCH'
                              ? '検証済み公式パッケージのidentity memberは一致しています。'
                              : ue4ssAssessmentState.assessment.packageIdentity.status === 'MISMATCH'
                                ? '検証済み公式パッケージのidentity memberは一致していません。'
                                : '検証済み公式パッケージとのidentity比較を確定できません。'}{' '}
                            旧配置の結果だけではPackage Identity判定は変更されません。
                          </p>
                        </div>
                      )}
                      {ue4ssAssessmentState.assessment.packageIdentity.manifestIssues.length > 0 && (
                        <div className="prerequisite-blockers">
                          <strong>公式パッケージmanifestの確認結果</strong>
                          <ul className="prerequisite-evidence">
                            {ue4ssAssessmentState.assessment.packageIdentity.manifestIssues.map((issue, index) => (
                              <li key={`${issue.relativePath}:${issue.status}:${index}`}>
                                <code>{issue.relativePath}</code> · <code>{issue.status}</code>
                              </li>
                            ))}
                          </ul>
                        </div>
                      )}
                      {ue4ssAssessmentState.assessment.packageIdentity.evidenceIssues.length > 0 && (
                        <p className="prerequisite-note">
                          確認できない理由:{' '}
                          {ue4ssAssessmentState.assessment.packageIdentity.evidenceIssues.join(', ')}
                        </p>
                      )}
                      {ue4ssAssessmentState.assessment.blockers.length > 0 && (
                        <div className="prerequisite-blockers">
                          <strong>更新できない理由</strong>
                          <ul>
                            {ue4ssAssessmentState.assessment.blockers.map((blocker) => {
                              const explanation = prerequisiteBlockerPresentation(blocker)
                              return (
                                <li key={blocker}>
                                  <span>{explanation.reason}</span>
                                  <small>今すること: {explanation.nextAction}</small>
                                </li>
                              )
                            })}
                          </ul>
                        </div>
                      )}
                      {shouldShowUe4ssAmbiguousCandidates(ue4ssAssessmentState.assessment) && (
                        <div className="prerequisite-blockers">
                          <strong>UE4SS候補を複数検出しました</strong>
                          <p>
                            複数候補があるため、現在使用されているUE4SSをPalGuardは一つに確定していません。
                          </p>
                          <ul>
                            {ue4ssAssessmentState.assessment.ambiguousCandidates.map((candidate, index) => (
                              <li key={candidate.rootRef}>
                                <span>
                                  候補 {index + 1} · 場所: <code>{candidate.rootRef}</code>
                                </span>
                                <small>種類: {candidate.classification}</small>
                                <small>
                                  根拠:
                                  {candidate.evidence.length > 0 ? (
                                    <ul>
                                      {candidate.evidence.map((evidence) => (
                                        <li key={evidence}>{evidence}</li>
                                      ))}
                                    </ul>
                                  ) : (
                                    ' 観測されたmarkerはありません。'
                                  )}
                                </small>
                              </li>
                            ))}
                          </ul>
                          <small>
                            今すること: ファイルを変更せず候補と根拠を確認してください。PalGuardは候補を自動選択・削除・無効化しません。
                          </small>
                        </div>
                      )}
                      {shouldShowUe4ssCompositeCorrelation(ue4ssAssessmentState.assessment) && (
                        <div className="prerequisite-blockers">
                          <strong>候補間の相関</strong>
                          <p>
                            {ue4ssCompositeCorrelationLabel(
                              ue4ssAssessmentState.assessment.compositeLayoutCorrelation.status
                            )}
                          </p>
                          {ue4ssAssessmentState.assessment.compositeLayoutCorrelation.status ===
                          'CORRELATED_SAME_BUILD' ? (
                            <>
                              <p>
                                両方のUE4SS.dllが同じ公式buildのSHA-256と一致しました。
                              </p>
                              <p>実際に使用されているrootは確定していません。</p>
                            </>
                          ) : (
                            <>
                              <p>候補間の相関は確認できません（UNRESOLVED）。</p>
                              <section>
                                <strong>旧配置のUE4SS core candidate</strong>
                                <p>
                                  場所:{' '}
                                  <code>
                                    {ue4ssAssessmentState.assessment.compositeLayoutCorrelation.legacyCoreQualification.relativePath}
                                  </code>
                                </p>
                                <p>
                                  比較: <code>{ue4ssAssessmentState.assessment.compositeLayoutCorrelation.legacyCoreQualification.status}</code>
                                  {ue4ssAssessmentState.assessment.compositeLayoutCorrelation.legacyCoreQualification.comparisonTargetTag &&
                                    ` · verified official release ${ue4ssAssessmentState.assessment.compositeLayoutCorrelation.legacyCoreQualification.comparisonTargetTag}`}
                                </p>
                                <p>
                                  意味:{' '}
                                  {ue4ssAssessmentState.assessment.compositeLayoutCorrelation.legacyCoreQualification.status ===
                                  'SIZE_MISMATCH_OFFICIAL_CORE' ||
                                  ue4ssAssessmentState.assessment.compositeLayoutCorrelation.legacyCoreQualification.status ===
                                  'DIGEST_MISMATCH_OFFICIAL_CORE'
                                    ? '検証済み公式releaseのUE4SS.dllと同一バイナリではありません。'
                                    : ue4ssAssessmentState.assessment.compositeLayoutCorrelation.legacyCoreQualification.status ===
                                        'MATCH_OFFICIAL_CORE'
                                      ? '検証済み公式UE4SS coreと同一バイナリです。'
                                      : ue4ssAssessmentState.assessment.compositeLayoutCorrelation.legacyCoreQualification.status ===
                                          'READ_FAILED'
                                        ? 'ファイルを読み取れず、比較できませんでした。'
                                        : '比較対象を安全に確定できず、比較できませんでした。'}
                                </p>
                                <p>
                                  この比較だけではversion、由来、正常性、使用中かどうか、削除可能かどうかは判断していません。
                                </p>
                              </section>
                            </>
                          )}
                          <details className="prerequisite-technical-details">
                            <summary>相関の技術詳細</summary>
                            <ul className="prerequisite-evidence">
                              {ue4ssAssessmentState.assessment.compositeLayoutCorrelation.evidence.map(
                                (evidence) => (
                                  <li key={evidence}>{evidence}</li>
                                )
                              )}
                            </ul>
                          </details>
                        </div>
                      )}
                      <p className="prerequisite-note">
                        UE4SS固有の管理状態と、PalSchemaが必要とする版の判定は別々に表示しています。
                        この画面は読み取り確認とPreviewのみで、実環境への更新は行いません。
                      </p>
                      <details className="prerequisite-technical-details">
                        <summary>技術詳細（authority / evidence）</summary>
                        <p>
                          assessment: <code>{ue4ssAssessmentState.assessment.assessment}</code>
                          {' · '}target status: <code>{ue4ssAssessmentState.assessment.targetStatus}</code>
                        </p>
                        <p>
                          authority: <code>{ue4ssAssessmentState.assessment.applyAuthority}</code>
                          {' · '}ownership: <code>{ue4ssAssessmentState.assessment.ownership}</code>
                          {' · '}real writes:{' '}
                          <code>{ue4ssAssessmentState.assessment.realEnvironmentWrites}</code>
                        </p>
                        <ul className="prerequisite-evidence">
                          {ue4ssAssessmentState.assessment.installed.evidence.slice(0, 6).map((evidence) => (
                            <li key={evidence}>{evidence}</li>
                          ))}
                        </ul>
                        <p>
                          blockers: <code>{ue4ssAssessmentState.assessment.blockers.join(', ') || 'NONE'}</code>
                        </p>
                      </details>
                    </article>
                  )}
                </>
              )}
            </section>

            <section className="diagnostics-section" aria-labelledby="diagnostics-title">
              <div className="section-heading">
                <div>
                  <p className="section-kicker">確認ポイント</p>
                  <h2 id="diagnostics-title">確認ポイント</h2>
                </div>
                <span
                  className={`diagnostic-count ${diagnostics.length === 0 ? 'diagnostic-count-clear' : ''}`}
                >
                  {diagnostics.length === 0 ? '追加の確認ポイントなし' : `${diagnostics.length}件`}
                </span>
              </div>
              <p className="section-description">
                今回のスキャンで、人が確認した方がよい情報をまとめています。自動修正は行いません。
              </p>
              {diagnostics.length === 0 ? (
                <p className="section-clear">現在の読み取り範囲で追加の確認ポイントはありません。</p>
              ) : (
                <ul className="diagnostic-list">
                  {diagnostics.map((diagnostic) => (
                    <DiagnosticCard key={diagnostic.code} code={diagnostic.code} />
                  ))}
                </ul>
              )}
            </section>

            <section className="relationships-section" aria-labelledby="relationships-title">
              <div className="section-heading">
                <div>
                  <p className="section-kicker">根拠情報</p>
                  <h2 id="relationships-title">依存・競合の根拠</h2>
                </div>
                <span className="relationship-count">
                  {relationshipSummaries.length}件 / 根拠 {result.inventory.relationships.length}件
                </span>
              </div>
              <p className="section-description">
                MOD同士に関係がある可能性を示す観測情報です。表示が0件でも「依存・競合なし」とは断定できません。
              </p>
              {result.inventory.relationships.length === 0 ? (
                <p className="section-clear">
                  関係が表示されていないことは、依存関係や競合が存在しないことを意味しません。
                </p>
              ) : (
                <>
                  {attentionRelationshipSummaries.length > 0 && (
                    <>
                      <h3 className="result-group-heading">
                        要確認の関係{' '}
                        <span className="result-group-count">
                          {attentionRelationshipSummaries.length}件
                        </span>
                      </h3>
                      <ul className="relationship-list">
                        {attentionRelationshipSummaries.map((summary) => (
                          <RelationshipRow
                            key={summary.key}
                            summary={summary}
                            items={result.inventory.items}
                          />
                        ))}
                      </ul>
                    </>
                  )}
                  {routineRelationshipSummaries.length > 0 && (
                    <details className="collapsed-result-group">
                      <summary>
                        確認済みの関係 {routineRelationshipSummaries.length}件を見る
                      </summary>
                      <ul className="relationship-list">
                        {routineRelationshipSummaries.map((summary) => (
                          <RelationshipRow
                            key={summary.key}
                            summary={summary}
                            items={result.inventory.items}
                          />
                        ))}
                      </ul>
                    </details>
                  )}
                </>
              )}
              <p className="relationship-safety-note">
                表示内容は観測された関係の根拠です。自動修正は行わず、勝者・互換性・実行時状態は確定していません。
              </p>
            </section>

            {loadOrderAnalysis !== undefined && (
              <section className="load-order-section" aria-labelledby="load-order-title">
                <div className="section-heading">
                  <div>
                    <p className="section-kicker">ロード順</p>
                    <div className="heading-row"><h2 id="load-order-title">ロード順診断</h2><HelpTip topic="loadOrder" /></div>
                  </div>
                  <span className="relationship-count">
                    {loadOrderAnalysis.hardConstraints.length}件の制約
                  </span>
                </div>
                <p className="section-description">
                  確認できた根拠からロード順に関する候補を表示します。未検証の勝者や安全な順序を自動確定しません。
                </p>
                <p className="load-order-status">
                  <strong>結果:</strong> 状態は未確認
                  <br />
                  現在の実ロード順: <strong>未観測</strong>
                </p>
                <p className="load-order-warning">
                  <strong>意味:</strong> 現在の証拠だけではロード順の良否を判定できません。
                </p>
                <p className="relationship-action load-order-action">
                  <strong>今すること:</strong> この診断だけを根拠にロード順を変更しないでください。
                </p>
                <div className="summary-grid load-order-summary">
                  <div>
                    <strong>{loadOrderAnalysis.hardConstraints.length}</strong>
                    <span>確定できる順序制約</span>
                  </div>
                  <div>
                    <strong>{loadOrderAnalysis.unresolvedRelationshipIds.length}</strong>
                    <span>未解決の関係</span>
                  </div>
                </div>

                {loadOrderAnalysis.diagnostics.length > 0 && (
                  <ul className="diagnostic-list load-order-diagnostics">
                    {loadOrderAnalysis.diagnostics.map((diagnostic) => (
                      <DiagnosticCard key={diagnostic} code={diagnostic} />
                    ))}
                  </ul>
                )}

                {loadOrderAnalysis.hardConstraints.length > 0 &&
                  loadOrderAnalysis.diagnostics.length === 0 && (
                    <>
                      <h3 className="load-order-subheading">確定できる順序制約</h3>
                      <ul className="relationship-list load-order-constraint-list">
                        {loadOrderAnalysis.hardConstraints.map((constraint) => {
                          const relationship = result.inventory.relationships.find(
                            (candidate) => candidate.id === constraint.relationshipId
                          )
                          return (
                          <li className="relationship-row" key={constraint.relationshipId}>
                            <div className="relationship-row-heading">
                              <strong>{
                                relationship === undefined
                                  ? `${presentRelationshipEndpoint(constraint.beforeRef, result.inventory.items)} → ${presentRelationshipEndpoint(constraint.afterRef, result.inventory.items)}`
                                  : presentRelationshipDirection(relationship, result.inventory.items)
                              }</strong>
                              <span className="status-pill relationship-status-observed">
                                確認済み
                              </span>
                            </div>
                            <p className="relationship-reason">
                              <strong>意味:</strong> 明示された順序方向の候補です。
                            </p>
                            <p className="relationship-action">
                              <strong>今すること:</strong> この候補だけを根拠にロード順を変更せず、技術詳細を確認してください。
                            </p>
                            {relationship !== undefined && (
                              <details className="relationship-technical-details">
                                <summary>▶ 技術詳細を見る</summary>
                                <dl className="relationship-details">
                                  <div>
                                    <dt>関係</dt>
                                    <dd>{relationship.relation}</dd>
                                  </div>
                                  <div>
                                    <dt>状態</dt>
                                    <dd>{relationship.status}</dd>
                                  </div>
                                  <div>
                                    <dt>From</dt>
                                    <dd><code>{relationship.sourceRef}</code></dd>
                                  </div>
                                  <div>
                                    <dt>To</dt>
                                    <dd><code>{relationship.targetRef}</code></dd>
                                  </div>
                                  <div>
                                    <dt>根拠</dt>
                                    <dd>{relationship.evidenceSummary}</dd>
                                  </div>
                                  <div>
                                    <dt>関係ID</dt>
                                    <dd><code>{relationship.id}</code></dd>
                                  </div>
                                  {relationship.diagnostics.length > 0 && (
                                    <div>
                                      <dt>関連診断</dt>
                                      <dd>{relationship.diagnostics.join(', ')}</dd>
                                    </div>
                                  )}
                                </dl>
                              </details>
                            )}
                          </li>
                          )
                        })}
                      </ul>
                      <h3 className="load-order-subheading">制約から導ける順序候補</h3>
                      <ol className="load-order-candidate">
                        {loadOrderAnalysis.orderCandidate.map((itemId) => (
                          <li key={itemId}>
                            {presentRelationshipEndpoint(itemId, result.inventory.items)}
                          </li>
                        ))}
                      </ol>
                      {loadOrderAnalysis.multipleValidOrders && (
                        <p className="load-order-warning">
                          複数の有効な順序があります。表示順は候補の1つで、唯一の正解ではありません。
                        </p>
                      )}
                    </>
                  )}

                {loadOrderAnalysis.hardConstraints.length === 0 &&
                  loadOrderAnalysis.diagnostics.length === 0 && (
                    <p className="section-clear">
                      現在の証拠から順序方向を確定できる関係はありません。これは「問題なし」や「競合なし」を意味しません。
                    </p>
                  )}
                {loadOrderAnalysis.diagnostics.includes('ORDER_CONSTRAINT_CYCLE') && (
                  <p className="load-order-warning">
                    順序制約が循環しているため、自動候補を提示できません。
                  </p>
                )}
                {loadOrderAnalysis.unresolvedRelationshipIds.length > 0 && (
                  <div className="load-order-unresolved">
                    <h3 className="load-order-subheading">
                      未解決の関係 {loadOrderAnalysis.unresolvedRelationshipIds.length}件
                    </h3>
                    <ul>
                      {unresolvedRelationships.map((relationship, index) => (
                        <li key={relationship?.id ?? loadOrderAnalysis.unresolvedRelationshipIds[index]}>
                          {relationship === undefined
                            ? '関係先候補を確認できません'
                            : presentRelationshipDirection(relationship, result.inventory.items)}
                        </li>
                      ))}
                    </ul>
                    <details className="relationship-technical-details">
                      <summary>▶ 技術詳細を見る</summary>
                      <ul>
                        {loadOrderAnalysis.unresolvedRelationshipIds.map((relationshipId) => (
                          <li key={relationshipId}><code>{relationshipId}</code></li>
                        ))}
                      </ul>
                    </details>
                  </div>
                )}
                <p className="relationship-safety-note">
                  この候補は明示された方向性の根拠に参加する項目だけを対象にしています。前提候補の関係だけでは順序を決めません。PalGuardは現在の実ロード順を観測していません。
                </p>
              </section>
            )}

            <section className="inventory-section" aria-labelledby="inventory-title">
              <div className="section-heading inventory-heading">
                <div>
                  <p className="section-kicker">検出結果</p>
                  <div className="heading-row"><h2 id="inventory-title">MOD候補一覧</h2><HelpTip topic="managed" label="管理済み/管理外とは" /></div>
                </div>
                <span className="inventory-result-count">
                  {filteredItems.length} / {result.inventory.items.length}
                </span>
              </div>
              <p className="section-description">
                PalGuardが今回検出したMOD・関連ファイル候補です。各項目の詳細から、検出根拠や現在の状態を確認できます。
              </p>
              <div className="inventory-controls" aria-label="検出結果の絞り込み">
                <label className="search-field">
                  <span>検索</span>
                  <input
                    type="search"
                    value={query}
                    onChange={(event) => setQuery(event.target.value)}
                    placeholder="名前・パスを検索"
                  />
                </label>
                <label className="filter-field">
                  <span>技術</span>
                  <select
                    value={technologyFilter}
                    onChange={(event) => setTechnologyFilter(event.target.value)}
                  >
                    <option value="all">すべて</option>
                    {technologies.map((technology) => (
                      <option value={technology} key={technology}>
                        {presentTechnology(technology)}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="attention-toggle">
                  <input
                    type="checkbox"
                    checked={attentionOnly}
                    onChange={(event) => setAttentionOnly(event.target.checked)}
                  />
                  注意のみ
                </label>
              </div>
              {logicModUpdateRecoveryState.kind === 'preparing' && (
                <section className="manual-pak-install logic-mod-recovery-card" aria-labelledby="logic-mod-update-recovery-title">
                  <div className="heading-row"><h3 id="logic-mod-update-recovery-title">LogicMod更新の復旧</h3><HelpTip topic="recovery" /></div>
                  <p>durable update transactionのrecovery stateを確認中…</p>
                </section>
              )}
              {logicModUpdateRecoveryState.kind === 'failure' && (
                <section className="manual-pak-install logic-mod-recovery-card" aria-labelledby="logic-mod-update-recovery-title">
                  <div className="heading-row"><h3 id="logic-mod-update-recovery-title">LogicMod更新の復旧</h3><HelpTip topic="recovery" /></div>
                  <p>recovery stateを確認できませんでした: {logicModUpdateRecoveryState.message}</p>
                </section>
              )}
              {(logicModUpdateRecoveryState.kind === 'result' ||
                logicModUpdateRecoveryState.kind === 'executing') &&
                logicModUpdateRecoveryState.response.status !== 'clear' && (
                  <section className="manual-pak-install logic-mod-recovery-card" aria-labelledby="logic-mod-update-recovery-title">
                    <div className="heading-row"><h3 id="logic-mod-update-recovery-title">LogicMod更新の復旧</h3><HelpTip topic="recovery" /></div>
                    <p>Current target: <code>{logicModUpdateRecoveryState.response.currentRef ?? '—'}</code></p>
                    <p>Current state: {logicModUpdateRecoveryState.response.currentState ?? '—'}</p>
                    <p>New source: <code>{logicModUpdateRecoveryState.response.sourceRef ?? '—'}</code></p>
                    <p>Backup planned: {logicModUpdateRecoveryState.response.backupPlanned ? 'yes' : 'no'}</p>
                    <p>Managed authority: {logicModUpdateRecoveryState.response.managedAuthority}</p>
                    {logicModUpdateRecoveryState.response.blockers.length > 0 && (
                      <BlockerNote codes={logicModUpdateRecoveryState.response.blockers} />
                    )}
                    {logicModUpdateRecoveryState.response.status === 'recovery-required' &&
                      !logicModUpdateRecoveryState.response.approvalRequired &&
                      logicModUpdateRecoveryState.response.operationId !== null && (
                        <button
                          className="button button-secondary"
                          type="button"
                          disabled={candidateRoot === null}
                          onClick={() =>
                            void prepareLogicModUpdateRecovery(
                              logicModUpdateRecoveryState.response.operationId ?? ''
                            )
                          }
                        >
                          Recovery対象を確認
                        </button>
                      )}
                    {logicModUpdateRecoveryState.response.approvalRequired &&
                      logicModUpdateRecoveryState.response.operationId !== null && (
                        <>
                          <p className="manual-pak-real-write-warning">
                            ⚠ 明示承認後、検証済みbackupとidentityを使い旧PAK componentへ復旧します。
                          </p>
                          <button
                            className="button button-primary manual-pak-real-write-button"
                            type="button"
                            disabled={logicModUpdateRecoveryState.kind === 'executing'}
                            onClick={() =>
                              void executeLogicModUpdateRecovery(
                                logicModUpdateRecoveryState.response.operationId ?? ''
                              )
                            }
                          >
                            LogicMod更新を復旧する
                          </button>
                        </>
                      )}
                    <p>Status: {logicModUpdateRecoveryState.response.status}</p>
                  </section>
                )}
              <Ue4ssModsTxtPanel key={'mods-txt:' + (candidateRoot ?? '')} candidateRoot={candidateRoot} />
              <WholeModBundleListPanel key={'whole-mod-' + String(wholeModRefreshKey) + ':' + (candidateRoot ?? '')} candidateRoot={candidateRoot} />
              <section className="logic-mod-operations" aria-labelledby="logic-mod-operations-title">
                <div className="heading-row"><h3 id="logic-mod-operations-title">LogicMod PAK componentごとの操作</h3><HelpTip topic="logicMod" label="LogicModとは" /><HelpTip topic="preview" label="Previewとは" /><HelpTip topic="approval" label="承認して実行とは" /></div>
                <p className="section-description">componentごとに状態と操作をまとめています。管理状態はPreviewで確認できます。</p>
                <div className="logic-mod-component-list">
                  {result.inventory.items
                    .filter((item) => item.technologyCandidate === 'logic-mod' && item.kind.toLocaleLowerCase() !== 'directory')
                    .map((item) => {
                      const toggleAction = logicModToggleAction(item)
                      const toggleState = logicModToggleStates.get(item.id) ?? ({ kind: 'idle' } as const)
                      const updateState = logicModUpdateStates.get(item.id) ?? ({ kind: 'idle' } as const)
                      const uninstallState = logicModUninstallStates.get(item.id) ?? ({ kind: 'idle' } as const)
                      const toggle = toggleState.kind === 'result' || toggleState.kind === 'executing' ? toggleState.response : undefined
                      const update = updateState.kind === 'result' || updateState.kind === 'executing' ? updateState.response : undefined
                      const uninstall = uninstallState.kind === 'result' || uninstallState.kind === 'executing' ? uninstallState.response : undefined
                      const filename = item.relativePath.split(/[\\/]/).at(-1) ?? item.relativePath
                      const committedToggleState = toggle?.status === 'committed'
                        ? toggle.actionKind === 'logic-mod-pak-disable' ? 'disabled' : 'enabled'
                        : null
                      const state = committedToggleState ?? update?.currentState ?? (filename.toLocaleLowerCase().endsWith('.pak.disabled') ? 'disabled' : 'enabled')
                      const availableToggleAction = committedToggleState === 'disabled'
                        ? 'enable'
                        : committedToggleState === 'enabled' ? 'disable' : toggleAction
                      const authority = update?.managedAuthority ?? uninstall?.deleteAuthority ?? null
                      const bundleState = logicModBundleStates.get(item.id) ?? ({ kind: 'idle' } as const)
                      return (
                        <article className="logic-mod-component-card" key={item.id}>
                          <header className="logic-mod-component-heading">
                            <div>
                              <h4>{filename}</h4>
                              <code>{item.relativePath}</code>
                            </div>
                            <div className="logic-mod-component-badges">
                              <span className={'logic-mod-state-badge logic-mod-state-' + state}>{state === 'disabled' ? '無効' : '有効'}</span>
                              <span className="logic-mod-managed-status">
                                {authority === 'PalGuard-managed exact provenance' || authority === 'PalGuard-managed exact install provenance'
                                  ? 'PalGuard管理済み'
                                  : authority === 'not granted' ? '管理権限なし' : '管理状態未確認'}
                              </span>
                            </div>
                          </header>
                          <section className="logic-mod-bundle-preview" aria-label="MOD全体の構成">
                            <button className="button button-secondary" type="button"
                              disabled={candidateRoot === null || bundleState.kind === 'loading'}
                              onClick={() => {
                                if (candidateRoot === null) return
                                const requestGeneration = logicModBundleGeneration.current
                                setLogicModBundleStates((current) => new Map(current).set(item.id, { kind: 'loading' }))
                                void invoke<unknown>('assess_logic_mod_bundle', {
                                  request: { candidateRoot, selectedItemId: item.id }
                                }).then((raw) => {
                                  if (requestGeneration !== logicModBundleGeneration.current) return
                                  const plan = parseLogicModBundlePlan(raw, item.id)
                                  setLogicModBundleStates((current) => new Map(current).set(item.id, { kind: 'result', plan }))
                                }).catch((error: unknown) => {
                                  if (requestGeneration !== logicModBundleGeneration.current) return
                                  setLogicModBundleStates((current) => new Map(current).set(item.id, { kind: 'failure', message: errorMessage(error) }))
                                })
                              }}>
                              MOD全体の構成を確認
                            </button>
                            {bundleState.kind === 'loading' && <p>bounded inventoryと管理記録を確認しています…</p>}
                            {bundleState.kind === 'failure' && <p>構成を確認できません: {bundleState.message}</p>}
                            {bundleState.kind === 'result' && <div className="logic-mod-bundle-result" aria-live="polite">
                              <h5>LogicMod構成の確認</h5>
                              <p>PAK: <code>{bundleState.plan.anchor?.relativePath ?? item.relativePath}</code> · 状態: {bundleState.plan.anchor?.enabledState === 'disabled' ? '無効' : '有効'} · PalGuard管理: {bundleState.plan.anchor?.managedAuthority === 'PALGUARD_MANAGED_EXACT_PROVENANCE' ? 'はい' : 'いいえ'}</p>
                              <p>Lua companion候補:</p>
                              {bundleState.plan.luaCandidates.length === 0 ? <p>未観測（存在しないことの証明ではありません）</p> : <ul>{bundleState.plan.luaCandidates.map((candidate) => <li key={candidate.component.itemId}><code>{candidate.component.relativePath}</code> · 関係: {candidate.relationship === 'SAME_NAME_BUNDLE_CANDIDATE' ? '名前と配置から同一MOD候補' : '要確認'} · PalGuard管理: いいえ<p>{candidate.evidence}</p></li>)}</ul>}
                              <p>ネイティブコンポーネント候補:</p>
{bundleState.plan.nativeCandidates.length === 0 ? <p>未確認の候補なし（存在しないことの証明ではありません）</p> : <ul>{bundleState.plan.nativeCandidates.map((candidate) => <li key={candidate.component.itemId}><code>{candidate.component.relativePath}</code> · 関係: 同じMODの候補です。所有関係とruntime loadingは未確認です。 · PalGuard管理: いいえ<p>{candidate.evidence}</p></li>)}</ul>}
                              <p>MOD全体の自動判定: しません（名前・配置は候補の根拠にすぎません）</p>
                              {bundleState.plan.unresolvedReasons.length > 0 && <><p>理由:</p><ul>{bundleState.plan.unresolvedReasons.map((reason) => <li key={reason}>{logicModBundleBlockerLabel(reason)} <details><summary>技術詳細</summary><code>{reason}</code></details></li>)}</ul></>}
                              <p>将来の影響候補: {bundleState.plan.affectedCandidateRefs.map((path) => <code key={path}>{path} </code>)}</p>
                              <p>Apply: unavailable</p>
                              <WholeModRegistration candidateRoot={candidateRoot} anchorItemId={item.id} plan={bundleState.plan}
                                onRegistered={() => setWholeModRefreshKey((value) => value + 1)} />
                            </div>}
                          </section>
                          <div className="logic-mod-action-groups">
                            <section className="logic-mod-action-group" aria-label="有効化・無効化">
                              <h5>有効化・無効化</h5>
                              {availableToggleAction === null
                                ? <p>このcomponentでは利用できません。</p>
                                : <>
                                    <button className="button button-secondary button-preview" type="button"
                                      disabled={candidateRoot === null || toggleState.kind === 'preparing' || toggleState.kind === 'executing'}
                                      onClick={() => void prepareLogicModToggle(item, availableToggleAction)}>
                                      {availableToggleAction === 'enable' ? '有効化 Preview' : '無効化 Preview'}
                                    </button>
                                    {toggleState.kind === 'failure' && <p>Previewに失敗しました: {toggleState.message}</p>}
                                    {toggle !== undefined && <>
                                      <p>状態: {toggle.status}</p>
                                      <BlockerNote codes={toggle.blockers} />
                                      <details className="logic-mod-preview-extra">
                                        <summary>Previewの詳細</summary>
                                        <p>対象: <code>{toggle.sourceRef ?? '—'}</code></p>
                                        <p>変更先: <code>{toggle.destinationRef ?? '—'}</code></p>
                                        <p>SHA-256: <code>{toggle.sourceSha256 ?? '—'}</code></p>
                                      </details>
                                      {toggle.approvalRequired && toggle.operationId !== null &&
                                        <button className="button button-secondary button-apply" type="button"
                                          disabled={toggleState.kind === 'executing'}
                                          onClick={() => void executeLogicModToggle(item.id, toggle.operationId ?? '')}>
                                          {toggle.status === 'recovery-required' ? '切り替えを復旧する' : toggle.actionKind === 'logic-mod-pak-enable' ? '有効化する' : '無効化する'}
                                        </button>}
                                    </>}
                                  </>}
                            </section>
                            <section className="logic-mod-action-group logic-mod-action-update" aria-label="更新">
                              <h5>更新</h5>
                              <button className="button button-primary button-preview" type="button"
                                disabled={candidateRoot === null || updateState.kind === 'preparing' || updateState.kind === 'executing' || update?.approvalRequired === true}
                                onClick={() => void chooseLogicModUpdateSource(item)}>
                                同名PAKのUpdate Preview
                              </button>
                              {updateState.kind === 'failure' && <p>Previewに失敗しました: {updateState.message}</p>}
                              {update !== undefined && <>
                                <p>管理状態: {update.managedAuthority === 'PalGuard-managed exact provenance' ? 'PalGuard管理済み' : '管理権限なし'}</p>
                                <p>現在の状態: {update.currentState === 'disabled' ? '無効' : update.currentState === 'enabled' ? '有効' : '未確認'}</p>
                                <p>更新元: <code>{update.sourceRef ?? '—'}</code></p>
                                <p>バックアップ予定: {update.backupPlanned ? 'あり' : 'なし'} / 処理状態: {update.status}</p>
                                <BlockerNote codes={update.blockers} />
                                <details className="logic-mod-preview-extra">
                                  <summary>Previewの詳細</summary>
                                  <p>現在の対象: <code>{update.currentRef ?? '—'}</code></p>
                                  <p>管理上のPAK名: <code>{update.logicalDestinationRef ?? '—'}</code></p>
                                  <p>現在のサイズ: {update.currentSize ?? '—'} bytes</p>
                                  <p>現在のSHA-256: <code>{update.currentSha256 ?? '—'}</code></p>
                                  <p>更新元サイズ: {update.sourceSize ?? '—'} bytes</p>
                                  <p>更新元SHA-256: <code>{update.sourceSha256 ?? '—'}</code></p>
                                </details>
                                {update.approvalRequired && update.operationId !== null && <>
                                  <p className="manual-pak-real-write-warning">承認後、このcomponentだけを更新し、現在の状態を維持します。</p>
                                  <button className="button button-primary manual-pak-real-write-button" type="button"
                                    disabled={updateState.kind === 'executing'}
                                    onClick={() => void executeLogicModUpdate(item.id, update.operationId ?? '')}>
                                    {update.status === 'recovery-required' ? 'Updateを復旧する' : 'このLogicMod PAK componentを更新する'}
                                  </button>
                                </>}
                              </>}
                            </section>
                            <section className="logic-mod-action-group" aria-label="アンインストール">
                              <h5>アンインストール</h5>
                              <button className="button button-secondary button-preview" type="button"
                                disabled={candidateRoot === null || uninstallState.kind === 'preparing' || uninstallState.kind === 'executing'}
                                onClick={() => void prepareLogicModUninstall(item)}>
                                アンインストール Preview
                              </button>
                              {uninstallState.kind === 'failure' && <p>Previewに失敗しました: {uninstallState.message}</p>}
                              {uninstall !== undefined && <>
                                <p>管理状態: {uninstall.deleteAuthority === 'PalGuard-managed exact install provenance' ? 'PalGuard管理済み' : '管理権限なし'}</p>
                                <p>現在の状態: {uninstall.currentState === 'disabled suffix observed' ? '無効' : uninstall.currentState === 'active' ? '有効' : '未確認'}</p>
                                <p>バックアップ予定: {uninstall.backupPlanned ? 'あり' : 'なし'} / 処理状態: {uninstall.status}</p>
                                <BlockerNote codes={uninstall.blockers} />
                                <details className="logic-mod-preview-extra">
                                  <summary>Previewの詳細</summary>
                                  <p>対象: <code>{uninstall.targetRef ?? '—'}</code></p>
                                  <p>PM-33 install transaction: <code>{uninstall.installOperationId ?? '—'}</code></p>
                                  <p>サイズ: {uninstall.targetSize ?? '—'} bytes</p>
                                  <p>SHA-256: <code>{uninstall.targetSha256 ?? '—'}</code></p>
                                </details>
                                {uninstall.approvalRequired && uninstall.operationId !== null &&
                                  <button className="button button-danger manual-pak-real-write-button" type="button"
                                    disabled={uninstallState.kind === 'executing'}
                                    onClick={() => void executeLogicModUninstall(item.id, uninstall.operationId ?? '')}>
                                    {uninstall.status === 'recovery-required' ? 'アンインストールを復旧する' : 'このLogicModをアンインストールする'}
                                  </button>}
                              </>}
                            </section>
                          </div>
                        </article>
                      )
                    })}
                </div>
              </section>
              <section className="logic-mod-install-card" aria-labelledby="logic-mod-install-title">
                <div className="heading-row"><h3 id="logic-mod-install-title">LogicMod PAK componentをインストール</h3><HelpTip topic="logicMod" /></div>
                <p className="section-description">
                  外部の単一PAK componentをLogicModsへ追加します。Previewの内容を確認し、明示承認してから実行してください。
                </p>
                <div className="manual-pak-install-actions">
                  <button
                    className="button button-secondary"
                    type="button"
                    onClick={() => void chooseLogicModInstallSource()}
                  >
                    LogicMod PAK componentを選択
                  </button>
                  {logicModInstallSource !== null && <code>{logicModInstallSource}</code>}
                  <button
                    className="button button-secondary button-preview"
                    type="button"
                    disabled={logicModInstallSource === null || logicModInstallState.kind === 'preparing'}
                    onClick={() => void prepareLogicModInstall()}
                  >
                    Preview
                  </button>
                </div>
                {logicModInstallState.kind === 'preparing' && <p>検証中…</p>}
                {logicModInstallState.kind === 'failure' && <p>{logicModInstallState.message}</p>}
                {(logicModInstallState.kind === 'result' ||
                  logicModInstallState.kind === 'executing') && (
                  <div className="manual-pak-install-preview">
                    <p>Source: <code>{logicModInstallState.response.sourceRef ?? '—'}</code></p>
                    <p>Destination: <code>{logicModInstallState.response.destinationRef ?? '—'}</code></p>
                    <p>Size: {logicModInstallState.response.sourceSize ?? '—'} bytes</p>
                    <p>SHA-256: <code>{logicModInstallState.response.sourceSha256 ?? '—'}</code></p>
                    <p>Ownership: {logicModInstallState.response.ownership}</p>
                    <p>Runtime effect: {logicModInstallState.response.runtimeEffect}</p>
                    <p>Compatibility: {logicModInstallState.response.compatibility}</p>
                    {logicModInstallState.response.blockers.length > 0 && (
                      <BlockerNote codes={logicModInstallState.response.blockers} />
                    )}
                    {logicModInstallState.response.approvalRequired &&
                      logicModInstallState.response.operationId !== null && (
                        <>
                          <p className="manual-pak-real-write-warning">
                            ⚠ この操作はLogicModsへの書き込みまたは未完了transactionの回復を行います。
                          </p>
                          <button
                            className="button button-primary manual-pak-real-write-button"
                            type="button"
                            disabled={logicModInstallState.kind === 'executing'}
                            onClick={() =>
                              void executeLogicModInstall(
                                logicModInstallState.response.operationId ?? ''
                              )
                            }
                          >
                            {logicModInstallState.response.status === 'recovery-required'
                              ? 'リカバリーを承認して実行する'
                              : 'このLogicMod PAK componentをインストールする'}
                          </button>
                        </>
                      )}
                    {logicModInstallState.response.status === 'committed' && (
                      <p>
                        Transaction committed（ownership / runtime effect / compatibility: UNVERIFIED）
                      </p>
                    )}
                    <p>Status: {logicModInstallState.response.status}</p>
                  </div>
                )}
              </section>
              <section className="manual-pak-install" aria-labelledby="manual-pak-install-title">
                <p className="section-kicker">Manual PAK 操作</p>
                <div className="heading-row"><h3 id="manual-pak-install-title">Manual PAKを選択してインストール</h3><HelpTip topic="manualPak" label="Manual PAKとは" /><HelpTip topic="preview" label="Previewとは" /><HelpTip topic="approval" label="承認して実行とは" /><HelpTip topic="backup" label="バックアップとは" /></div>
                <p className="section-description">
                  ここから先は実際のMOD状態を変更する操作です。Previewと確認を行ってから実行します。
                </p>
                <div className="manual-pak-install-actions">
                  <button
                    className="button button-secondary"
                    type="button"
                    onClick={() => void chooseManualPakInstallSource()}
                  >
                    Manual PAKを選択
                  </button>
                  {manualPakInstallSource !== null && <code>{manualPakInstallSource}</code>}
                  <button
                    className="button button-secondary button-preview"
                    type="button"
                    disabled={manualPakInstallSource === null || manualPakInstallState.kind === 'preparing'}
                    onClick={() => void prepareManualPakInstall()}
                  >
                    Preview
                  </button>
                </div>
                {manualPakInstallState.kind === 'preparing' && <p>検証中…</p>}
                {manualPakInstallState.kind === 'failure' && <p>{manualPakInstallState.message}</p>}
                {(manualPakInstallState.kind === 'result' || manualPakInstallState.kind === 'executing') && (
                  <div className="manual-pak-install-preview">
                    <p>Destination: <code>{manualPakInstallState.response.destinationRef ?? '—'}</code></p>
                    <p>Size: {manualPakInstallState.response.sourceSize ?? '—'} bytes</p>
                    <p>SHA-256: <code>{manualPakInstallState.response.sourceSha256 ?? '—'}</code></p>
                    {manualPakInstallState.response.blockers.length > 0 && (
                      <BlockerNote codes={manualPakInstallState.response.blockers} />
                    )}
                    {manualPakInstallState.response.approvalRequired &&
                      manualPakInstallState.response.operationId !== null && (
                        <>
                          <p className="manual-pak-real-write-warning">
                            ⚠ 承認するとPalworldのPAKフォルダへこの1件を書き込みます。
                          </p>
                          <button
                            className="button button-primary manual-pak-real-write-button"
                            type="button"
                            disabled={manualPakInstallState.kind === 'executing'}
                            onClick={() => void executeManualPakInstall(manualPakInstallState.response.operationId ?? '')}
                          >
                            この1件をインストールする
                          </button>
                        </>
                      )}
                    {manualPakInstallState.response.status === 'committed' && (
                      <>
                        <p>
                          Installed by this PalGuard transaction（package ownership / runtime effect /
                          compatibility: UNVERIFIED）
                        </p>
                        <button
                          className="button button-secondary button-preview"
                          type="button"
                          disabled={manualPakUninstallState.kind === 'preparing'}
                          onClick={() => void prepareManualPakUninstall()}
                        >
                          Uninstall Preview
                        </button>
                      </>
                    )}
                    <p>Status: {manualPakInstallState.response.status}</p>
                    {manualPakUninstallState.kind === 'preparing' && <p>Uninstall対象を再検証中…</p>}
                    {manualPakUninstallState.kind === 'failure' && (
                      <p>{manualPakUninstallState.message}</p>
                    )}
                    {(manualPakUninstallState.kind === 'result' ||
                      manualPakUninstallState.kind === 'executing') && (
                      <div className="manual-pak-uninstall-preview">
                        <p>
                          Operation: <strong>UNINSTALL</strong>
                        </p>
                        <p>
                          対象: <code>{manualPakUninstallState.response.targetRef ?? '—'}</code>
                        </p>
                        <p>
                          Backup: {manualPakUninstallState.response.backupPlanned ? 'あり' : '未確定'} ·
                          Rollback: {manualPakUninstallState.response.rollbackPossible ? '可能' : '不可'}
                        </p>
                        {manualPakUninstallState.response.blockers.length > 0 && (
                          <BlockerNote codes={manualPakUninstallState.response.blockers} />
                        )}
                        {manualPakUninstallState.response.approvalRequired &&
                          manualPakUninstallState.response.operationId !== null && (
                            <>
                              <p className="manual-pak-real-write-warning">
                                ⚠ 承認するとPalworldのPAKフォルダからこの1件を削除します。
                              </p>
                              <button
                                className="button button-danger manual-pak-real-write-button"
                                type="button"
                                disabled={manualPakUninstallState.kind === 'executing'}
                                onClick={() =>
                                  void executeManualPakUninstall(
                                    manualPakUninstallState.response.operationId ?? ''
                                  )
                                }
                              >
                                この1件をアンインストールする
                              </button>
                            </>
                          )}
                        {manualPakUninstallState.response.status === 'committed' && (
                          <p>Uninstall完了。rescan required（backup/journalは保持）</p>
                        )}
                        <p>Status: {manualPakUninstallState.response.status}</p>
                      </div>
                    )}
                  </div>
                )}
              </section>
              <section className="manual-pak-install" aria-labelledby="manual-pak-batch-install-title">
                <p className="section-kicker">Manual PAK 操作（複数）</p>
                <div className="heading-row"><h3 id="manual-pak-batch-install-title">複数のManual PAKを一括インストール</h3><HelpTip topic="manualPak" /></div>
                <p className="section-description">
                  複数のファイルをまとめて変更する操作です。対象とPreviewを確認してから実行します。
                </p>
                <ManualPakTargetRoot root={candidateRoot} />
                <div className="manual-pak-install-actions">
                  <button
                    className="button button-secondary manual-pak-batch-select-button"
                    type="button"
                    onClick={() => void chooseManualPakBatchInstallSources()}
                  >
                    複数PAKを選択
                  </button>
                  <span>{manualPakBatchInstallSources.length}件選択中（2〜64件）</span>
                  <button
                    className="button button-secondary button-preview"
                    type="button"
                    disabled={
                      manualPakBatchInstallSources.length < 2 ||
                      manualPakBatchInstallState.kind === 'preparing'
                    }
                    onClick={() => void prepareManualPakBatchInstall()}
                  >
                    Preview
                  </button>
                </div>
                <p className="manual-pak-batch-selection-hint">
                  ファイル選択画面ではCtrlまたはShiftで2件以上を選択できます。
                </p>
                {manualPakBatchInstallState.kind === 'preparing' && <p>一括対象を検証中…</p>}
                {manualPakBatchInstallState.kind === 'failure' && (
                  <p>{manualPakBatchInstallState.message}</p>
                )}
                {(manualPakBatchInstallState.kind === 'result' ||
                  manualPakBatchInstallState.kind === 'executing') && (
                  <div className="manual-pak-install-preview">
                    <ManualPakTargetRoot root={candidateRoot} label="書き込み先" />
                    <p>
                      対象: {manualPakBatchInstallState.response.selectedCount}件 · Backup:{' '}
                      {manualPakBatchInstallState.response.backupVerifiedCount}件 · Published:{' '}
                      {manualPakBatchInstallState.response.publishedCount}件
                    </p>
                    <ul>
                      {manualPakBatchInstallState.response.targets.map((target) => (
                        <li key={`${target.sourceRef}-${target.destinationRef}`}>
                          <code>{target.sourceRef}</code> → <code>{target.destinationRef}</code>
                        </li>
                      ))}
                    </ul>
                    {manualPakBatchInstallState.response.blockers.length > 0 && (
                      <BlockerNote codes={manualPakBatchInstallState.response.blockers} />
                    )}
                    {manualPakBatchInstallState.response.approvalRequired &&
                      manualPakBatchInstallState.response.operationId !== null &&
                      manualPakBatchInstallState.response.approvalDigest !== null && (
                        <>
                          <p className="manual-pak-real-write-warning">
                            ⚠ このPalworld環境へ実際にPAKを書き込みます。書き込み先:{' '}
                            <code>{candidateRoot ?? '未選択'}</code>
                          </p>
                          <button
                            className="button button-primary manual-pak-real-write-button"
                            type="button"
                            disabled={manualPakBatchInstallState.kind === 'executing'}
                            onClick={() =>
                              void executeManualPakBatchInstall(
                                manualPakBatchInstallState.response.operationId ?? ''
                              )
                            }
                          >
                            この{manualPakBatchInstallState.response.selectedCount}件をインストールする
                          </button>
                        </>
                      )}
                    {manualPakBatchInstallState.response.status === 'committed' && (
                      <p>一括インストール完了。fresh rescan required（backup/journalは保持）</p>
                    )}
                    {manualPakBatchInstallState.response.status === 'recovery-required' && (
                      <p>Recovery required。解決するまで他のmutationはブロックされます。</p>
                    )}
                    <p>Status: {manualPakBatchInstallState.response.status}</p>
                  </div>
                )}
              </section>
              <section className="manual-pak-install" aria-labelledby="manual-pak-batch-uninstall-title">
                <p className="section-kicker">Manual PAK 操作（管理済み対象）</p>
                <div className="heading-row"><h3 id="manual-pak-batch-uninstall-title">PalGuard管理済みManual PAKを一括アンインストール</h3><HelpTip topic="managed" /></div>
                <p className="section-description">
                  PalGuardが管理済みと確認できた対象だけを扱います。Previewと明示的な確認なしには変更しません。
                </p>
                <p className="manual-pak-plan-safety">
                  選択できるのは、この画面で確認できるPM-12A/PM-14 committed provenanceだけです。
                  inventory・ファイル名・.pak.disabledは削除権限になりません。
                </p>
                {manualPakBatchUninstallRecoveryState.kind === 'loading' && (
                  <p>未完了の操作を確認中…</p>
                )}
                {manualPakBatchUninstallRecoveryState.kind === 'failure' && (
                  <p>未完了の操作を安全に確認できません: {manualPakBatchUninstallRecoveryState.message}</p>
                )}
                {manualPakBatchUninstallRecoveryCandidate !== null &&
                  manualPakBatchUninstallState.kind === 'idle' && (
                    <aside className="manual-pak-recovery-entry" aria-labelledby="manual-pak-recovery-title">
                      <h4 id="manual-pak-recovery-title">未完了の操作があります</h4>
                      <p>前回のアンインストール操作が途中で終了しました。</p>
                      <p>現在の操作を続行せず、安全に終了できます。</p>
                      <ManualPakTargetRoot root={candidateRoot} label="対象root" />
                      <p>対象: {manualPakBatchUninstallRecoveryCandidate.selectedCount}件</p>
                      {manualPakBatchUninstallRecoveryCandidate.deletedCount === 0 && (
                        <p className="manual-pak-recovery-evidence">対象ファイルはまだ削除されていません。</p>
                      )}
                      <details className="manual-pak-recovery-details">
                        <summary>技術詳細を見る</summary>
                        <p>
                          状態: <code>{manualPakBatchUninstallRecoveryCandidate.status}</code> · 操作ID:{' '}
                          <code>{manualPakBatchUninstallRecoveryCandidate.operationId}</code>
                        </p>
                      </details>
                      <button
                        className="button button-danger manual-pak-recovery-entry-button"
                        type="button"
                        onClick={() => void prepareManualPakBatchUninstallRecovery()}
                      >
                        未完了の操作を安全に終了
                      </button>
                    </aside>
                  )}
                {manualPakProvenanceDiscoveryState.kind === 'loading' ? (
                  <p>committed install provenanceを再取得中…</p>
                ) : manualPakProvenanceDiscoveryState.kind === 'failure' ? (
                  <p>committed install provenanceを安全に列挙できません: {manualPakProvenanceDiscoveryState.message}</p>
                ) : manualPakBatchUninstallCandidates.length === 0 ? (
                  <p>committedな管理済みinstallがありません。</p>
                ) : (
                  <>
                    <fieldset>
                      <legend>managed installs（2〜64件）</legend>
                      {manualPakBatchUninstallCandidates.map((candidate) => (
                        <label className="manual-pak-selection-option" key={candidate.provenanceRef}>
                          <input
                            type="checkbox"
                            checked={manualPakBatchUninstallRefs.has(candidate.provenanceRef)}
                            disabled={manualPakBatchUninstallState.kind !== 'idle'}
                            onChange={() => {
                              setManualPakBatchUninstallRefs((current) => {
                                const next = new Set(current)
                                if (next.has(candidate.provenanceRef)) next.delete(candidate.provenanceRef)
                                else if (next.size < 64) next.add(candidate.provenanceRef)
                                return next
                              })
                            }}
                          />{' '}
                          {candidate.provenanceSource === 'pm14' ? 'PM-14' : 'PM-12A'} · {candidate.targetRef}
                        </label>
                      ))}
                    </fieldset>
                    <p>選択中: {manualPakBatchUninstallRefs.size}件</p>
                    <button
                      className="button button-secondary button-preview"
                      type="button"
                      disabled={
                        manualPakBatchUninstallRefs.size < 2 ||
                        manualPakBatchUninstallState.kind !== 'idle'
                      }
                      onClick={() => void prepareManualPakBatchUninstall()}
                    >
                      Preview
                    </button>
                  </>
                )}
                {manualPakBatchUninstallState.kind === 'preparing' && <p>exact対象を再検証中…</p>}
                {manualPakBatchUninstallState.kind === 'failure' && (
                  <p>{manualPakBatchUninstallState.message}</p>
                )}
                {(manualPakBatchUninstallState.kind === 'result' ||
                  manualPakBatchUninstallState.kind === 'executing') && (
                  <div className="manual-pak-install-preview">
                    <p>
                      対象: {manualPakBatchUninstallState.response.selectedCount}件 · Backup:{' '}
                      {manualPakBatchUninstallState.response.backupVerifiedCount}件 · Deleted:{' '}
                      {manualPakBatchUninstallState.response.deletedCount}件
                    </p>
                    <ul>
                      {manualPakBatchUninstallState.response.targets.map((target) => (
                        <li key={target.provenanceRef}>
                          <code>{target.provenanceRef}</code> → <code>{target.targetRef}</code> ·{' '}
                          {target.targetSize} bytes · <code>{target.targetSha256}</code> · Backup予定:{' '}
                          {target.backupPlanned ? 'あり' : '未確定'}
                        </li>
                      ))}
                    </ul>
                    {manualPakBatchUninstallState.response.blockers.length > 0 && (
                      <BlockerNote codes={manualPakBatchUninstallState.response.blockers} />
                    )}
                    {manualPakBatchUninstallState.response.actionKind === 'batch-uninstall-recovery'
                      ? manualPakBatchUninstallState.response.approvalRequired &&
                        manualPakBatchUninstallState.response.operationId !== null &&
                        manualPakBatchUninstallState.response.approvalDigest !== null && (
                          <>
                            {manualPakBatchUninstallState.response.status === 'recovery-required' && (
                              <>
                                <p className="manual-pak-real-write-warning">
                                  ⚠ 現在の対象とrootを再検証したうえで、この未完了操作を安全に終了します。
                                </p>
                                <label className="manual-pak-approval">
                                  <input
                                    type="checkbox"
                                    checked={manualPakBatchUninstallApproved}
                                    onChange={(event) => setManualPakBatchUninstallApproved(event.target.checked)}
                                  />{' '}
                                  表示された未完了操作を安全に終了することを確認しました
                                </label>
                                <button
                                  className="button button-danger manual-pak-recovery-action-button"
                                  type="button"
                                  disabled={!manualPakBatchUninstallApproved || manualPakBatchUninstallState.kind === 'executing'}
                                  onClick={() =>
                                    void executeManualPakBatchUninstall(
                                      manualPakBatchUninstallState.response.operationId ?? ''
                                    )
                                  }
                                >
                                  未完了の操作を安全に終了
                                </button>
                              </>
                            )}
                          </>
                        )
                      : manualPakBatchUninstallState.response.approvalRequired &&
                        manualPakBatchUninstallState.response.operationId !== null &&
                        manualPakBatchUninstallState.response.approvalDigest !== null && (
                          <>
                            <p className="manual-pak-real-write-warning">
                              ⚠ 承認するとPalworldのPAKフォルダから表示された対象を削除します。
                            </p>
                            <label className="manual-pak-approval">
                              <input
                                type="checkbox"
                                checked={manualPakBatchUninstallApproved}
                                onChange={(event) => setManualPakBatchUninstallApproved(event.target.checked)}
                              />{' '}
                              表示されたexact対象全件をbackup後に削除することを確認しました
                            </label>
                            <button
                              className="button button-danger manual-pak-real-write-button"
                              type="button"
                              disabled={!manualPakBatchUninstallApproved || manualPakBatchUninstallState.kind === 'executing'}
                              onClick={() =>
                                void executeManualPakBatchUninstall(
                                  manualPakBatchUninstallState.response.operationId ?? ''
                                )
                              }
                            >
                              exact対象を明示Approvalして実行
                            </button>
                          </>
                        )}
                    {manualPakBatchUninstallState.response.actionKind === 'batch-uninstall-recovery' &&
                      manualPakBatchUninstallState.response.status === 'recovery-completed' && (
                        <p className="manual-pak-recovery-completed">
                          未完了の操作を安全に終了しました。再スキャンしてください。
                        </p>
                      )}
                    {(manualPakBatchUninstallState.response.status === 'committed' ||
                      manualPakBatchUninstallState.response.status === 'rolled-back' ||
                      manualPakBatchUninstallState.response.status === 'recovery-completed') && (
                      <p>完了後はfresh rescan required。backup/journalは保持されます。</p>
                    )}
                    <p>Status: {manualPakBatchUninstallState.response.status}</p>
                  </div>
                )}
              </section>
              <WorkshopPanel key={'workshop:' + (candidateRoot ?? '')} candidateRoot={candidateRoot} />
              <ProfilePanel
                key={'profiles:' + (candidateRoot ?? '')}
                candidateRoot={candidateRoot}
                items={result.inventory.items}
                onHandoffManualPakBatch={(action, itemIds) => {
                  setManualPakBatchAction(action)
                  setManualPakBatchSelectedIds(new Set(itemIds))
                  setManualPakBatchState({ kind: 'idle' })
                }}
              />
              <AnalysisPanel
                key={'analysis:' + (candidateRoot ?? '')}
                candidateRoot={candidateRoot}
                inventory={result.inventory}
              />
              {result.complete && result.inventory.complete && (
                <ManualPakBatchControls
                  action={manualPakBatchAction}
                  selectedIds={manualPakBatchSelectedIds}
                  eligibleItems={manualPakBatchEligibleItems}
                  state={manualPakBatchState}
                  onActionChange={(action) => {
                    setManualPakBatchAction(action)
                    setManualPakBatchSelectedIds(new Set())
                    setManualPakBatchState({ kind: 'idle' })
                  }}
                  onSelectAll={selectAllManualPakBatchItems}
                  onClear={() => setManualPakBatchSelectedIds(new Set())}
                  onPrepare={(selectionMode) => void prepareManualPakBatch(selectionMode)}
                  onExecute={(operationId) => void executeManualPakBatch(operationId)}
                />
              )}
              {recentManualPakOperations.length > 0 && (
                <section className="recent-operations" aria-labelledby="recent-operations-title">
                  <h3 id="recent-operations-title">最近の操作</h3>
                  <p className="section-description">
                    この画面で最近行ったManual PAK操作の記録です。完了や状態を振り返るために使います。
                  </p>
                  <ul>
                    {recentManualPakOperations.map((operation, index) => (
                      <li key={`${operation.time}-${operation.direction}-${index}`}>
                        {operation.time} · {operation.direction} · {operation.count}件 ·{' '}
                        {operation.status.toUpperCase()}
                      </li>
                    ))}
                  </ul>
                </section>
              )}
              {filteredItems.length === 0 ? (
                <p className="inventory-empty">
                  {inventoryEmptyMessage(result.inventory.items.length, filteredItems.length)}
                </p>
              ) : isDefaultInventoryView ? (
                <>
                  {attentionItems.length > 0 && (
                    <>
                      <h3 className="result-group-heading">
                        要確認の候補{' '}
                        <span className="result-group-count">{attentionItems.length}件</span>
                      </h3>
                      <ul className="inventory-list">{attentionItems.map(renderInventoryItem)}</ul>
                    </>
                  )}
                  {routineItems.length > 0 && (
                    <details className="collapsed-result-group">
                      <summary>その他の候補 {routineItems.length}件を見る</summary>
                      <ul className="inventory-list">{routineItems.map(renderInventoryItem)}</ul>
                    </details>
                  )}
                </>
              ) : (
                <ul className="inventory-list">
                  {filteredItems.map(renderInventoryItem)}
                </ul>
              )}
            </section>

            <details className="detector-details">
              <summary>検出器の状態（技術情報）</summary>
              <ul className="detector-list">
                {result.inventory.detectors.map((detector) => (
                  <li key={detector.detector}>
                    <span>{detectorLabel(detector.detector)}</span>
                    <small>
                      {detectorStatusLabel(detector.status)} · {detector.items.length}件
                    </small>
                  </li>
                ))}
              </ul>
            </details>
            <details className="observations-details">
              <summary>観測の根拠（{result.observations.length}件）</summary>
              <ul className="observation-list">
                {result.observations.map((observation) => (
                  <li key={observation.id}>
                    <span>{observation.relativePath}</span>
                    <small>
                      {observation.kind} · {observation.status} · {observation.byteSize} bytes
                    </small>
                  </li>
                ))}
              </ul>
            </details>
          </div>
        )}
      </section>
        </>
      )}
      <footer className="scan-footer">
        スキャンは読み取り専用 · 変更は承認した操作だけ · セーブデータは変更しません
      </footer>
    </main>
  )
}

export default App
