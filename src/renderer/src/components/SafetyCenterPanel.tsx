import { invoke } from '@tauri-apps/api/core'
import type { JSX } from 'react'
import { useState } from 'react'
import type { ScanResult } from '../diagnosticPresenter'
import {
  changeLabels,
  cleanupClassificationLabels,
  formatUnixTime,
  parseBackupBrowser,
  parseCleanupPreview,
  parseSnapshotComparison,
  parseSnapshotList,
  parseSnapshotWrite,
  parseSupportPack,
  type BackupBrowserView,
  type CleanupPreview,
  type SnapshotComparison,
  type SnapshotList
} from '../featurePackContract.ts'
import { renderDiagnosticReportJson, renderDiagnosticReportMarkdown } from '../reportExporter.ts'
import { buildPreflight, preflightStatusLabels, type PreflightResult } from '../safetyAnalysis.ts'

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

type Async<T> =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'result'; readonly value: T }
  | { readonly kind: 'failure'; readonly message: string }

function Technical({ codes }: { readonly codes: readonly string[] }): JSX.Element | null {
  if (codes.length === 0) return null
  return (
    <details className="feature-technical">
      <summary>技術詳細</summary>
      <code>{codes.join(', ')}</code>
    </details>
  )
}

export function ComparisonView({
  comparison,
  heading
}: {
  readonly comparison: SnapshotComparison
  readonly heading: string
}): JSX.Element {
  if (comparison.status === 'NO_BASELINE') {
    return (
      <p className="feature-note">比較できる記録がまだありません。先に状態を記録してください。</p>
    )
  }
  if (comparison.status === 'BLOCKED') {
    return (
      <div className="feature-warning">
        <p>記録を安全に読めなかったため比較しませんでした（記録は削除・変更していません）。</p>
        <Technical codes={comparison.blockers} />
      </div>
    )
  }
  const changed = comparison.items.filter((item) => item.change !== 'UNCHANGED')
  const unchanged = comparison.items.filter((item) => item.change === 'UNCHANGED')
  const loader = changed.filter((item) => item.loaderOrPrerequisite)
  const ambiguous = comparison.items.filter((item) => item.newlyAmbiguous)
  const relationChanges = comparison.relationships.filter((r) => r.change !== 'UNCHANGED')
  return (
    <div className="feature-result">
      <h4>{heading}</h4>
      <p className="feature-note">
        比較元:{' '}
        {comparison.baseline === null ? '-' : formatUnixTime(comparison.baseline.createdAtUnix)}
        {comparison.baseline?.kind === 'known-good' ? '（正常だった状態）' : '（履歴）'}
      </p>
      {!comparison.currentComplete && (
        <p className="feature-warning">
          今回のスキャンが完了していないため、「減った」と表示されたものは見えていないだけの可能性があります（確認できない）。
        </p>
      )}
      <ul className="feature-counts">
        <li>
          {changeLabels.ADDED}: {comparison.added}件
        </li>
        <li>
          {changeLabels.REMOVED}: {comparison.removed}件
        </li>
        <li>
          {changeLabels.CHANGED}: {comparison.changed}件
        </li>
        <li>
          {changeLabels.UNCHANGED}: {comparison.unchanged}件
        </li>
      </ul>
      {comparison.rootIdentityChanged && (
        <p className="feature-warning">
          フォルダーの識別情報が記録時と異なります（再インストール等の可能性。原因は判定しません）。
        </p>
      )}
      {loader.length > 0 && (
        <p className="feature-warning">
          UE4SS / PalSchema など前提となる仕組みに {loader.length}件の違いがあります。
        </p>
      )}
      {ambiguous.length > 0 && (
        <p className="feature-warning">
          新しく「判定できない・不明」になった項目が {ambiguous.length}件あります。
        </p>
      )}
      {changed.length > 0 && (
        <table className="profile-changes">
          <thead>
            <tr>
              <th>違い</th>
              <th>項目</th>
              <th>前 → 今</th>
            </tr>
          </thead>
          <tbody>
            {changed.map((item) => (
              <tr key={item.itemRef}>
                <td>{changeLabels[item.change]}</td>
                <td>
                  <code>{item.itemRef}</code>
                </td>
                <td>
                  {item.beforeState ?? '-'} → {item.afterState ?? '-'}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {relationChanges.length > 0 && (
        <details>
          <summary>依存・競合の根拠の違い {relationChanges.length}件</summary>
          <ul className="profile-reasons">
            {relationChanges.map((relation) => (
              <li key={relation.relationshipRef}>
                {changeLabels[relation.change]} · {relation.relation} ·{' '}
                {relation.beforeStatus ?? '-'} → {relation.afterStatus ?? '-'}{' '}
                <code>{relation.relationshipRef}</code>
              </li>
            ))}
          </ul>
        </details>
      )}
      {unchanged.length > 0 && (
        <details>
          <summary>変化なし {unchanged.length}件</summary>
          <ul className="profile-reasons">
            {unchanged.map((item) => (
              <li key={item.itemRef}>
                <code>{item.itemRef}</code>
              </li>
            ))}
          </ul>
        </details>
      )}
      <p className="feature-note">
        違いが見つかっても、その原因（ゲームの更新など）はPalGuardは判定しません。自動で元に戻すこともしません。
      </p>
    </div>
  )
}

/**
 * History / Known-good / Post-update, Backup Browser, Cleanup Preview,
 * Preflight and the support pack. Every action here reads the Palworld
 * target only; writes go to PalGuard's own app-data metadata or reports.
 */
export function SafetyCenterPanel({
  candidateRoot,
  result
}: {
  readonly candidateRoot: string | null
  readonly result: ScanResult
}): JSX.Element {
  const [snapshots, setSnapshots] = useState<Async<SnapshotList>>({ kind: 'idle' })
  const [comparison, setComparison] = useState<
    Async<{ heading: string; value: SnapshotComparison }>
  >({
    kind: 'idle'
  })
  const [notice, setNotice] = useState<string | null>(null)
  const [backups, setBackups] = useState<Async<BackupBrowserView>>({ kind: 'idle' })
  const [cleanup, setCleanup] = useState<Async<CleanupPreview>>({ kind: 'idle' })
  const [preflight, setPreflight] = useState<Async<PreflightResult>>({ kind: 'idle' })
  const [pack, setPack] = useState<Async<string>>({ kind: 'idle' })
  const request = candidateRoot === null ? null : { candidateRoot }

  const loadSnapshots = (): void => {
    if (request === null) return
    setSnapshots({ kind: 'loading' })
    void invoke<unknown>('list_scan_snapshots', { request })
      .then((raw) => setSnapshots({ kind: 'result', value: parseSnapshotList(raw) }))
      .catch((error: unknown) => setSnapshots({ kind: 'failure', message: message(error) }))
  }

  const record = (kind: 'history' | 'known-good'): void => {
    if (request === null) return
    setNotice(null)
    void invoke<unknown>('record_scan_snapshot', { request: { ...request, kind } })
      .then((raw) => {
        const write = parseSnapshotWrite(raw)
        if (write.status === 'RECORDED') {
          setNotice(
            kind === 'known-good'
              ? '「正常だった状態」として記録しました。これはバックアップではなく、比較専用の記録です。'
              : '現在の状態を履歴に記録しました（MODファイルは変更していません）。'
          )
          loadSnapshots()
        } else if (write.blockers.includes('SCAN_INCOMPLETE')) {
          setNotice(
            'スキャンが完了していないため記録しませんでした。不完全な状態を正常として保存することはできません。'
          )
        } else if (write.blockers.includes('SNAPSHOT_HISTORY_FULL')) {
          setNotice('履歴の保存数が上限に達しました。PalGuardは古い記録を自動削除しません。')
        } else {
          setNotice('記録できませんでした: ' + write.blockers.join(', '))
        }
      })
      .catch((error: unknown) => setNotice('記録できませんでした: ' + message(error)))
  }

  const compare = (
    baseline: 'latest-history' | 'latest-known-good' | 'snapshot',
    heading: string,
    snapshotId?: string
  ): Promise<SnapshotComparison | null> => {
    if (request === null) return Promise.resolve(null)
    setComparison({ kind: 'loading' })
    return invoke<unknown>('compare_scan_snapshot', {
      request: { ...request, baseline, snapshotId: snapshotId ?? null }
    })
      .then((raw) => {
        const value = parseSnapshotComparison(raw)
        setComparison({ kind: 'result', value: { heading, value } })
        return value
      })
      .catch((error: unknown) => {
        setComparison({ kind: 'failure', message: message(error) })
        return null
      })
  }

  const postUpdateCheck = async (): Promise<void> => {
    const knownGood = await compare(
      'latest-known-good',
      'ゲーム更新後チェック（正常だった状態と比較）'
    )
    if (knownGood !== null && knownGood.status === 'NO_BASELINE') {
      await compare('latest-history', 'ゲーム更新後チェック（直近の履歴と比較）')
    }
  }

  const loadBackups = (): Promise<BackupBrowserView | null> => {
    if (request === null) return Promise.resolve(null)
    setBackups({ kind: 'loading' })
    return invoke<unknown>('browse_palguard_backups', { request })
      .then((raw) => {
        const value = parseBackupBrowser(raw)
        setBackups({ kind: 'result', value })
        return value
      })
      .catch((error: unknown) => {
        setBackups({ kind: 'failure', message: message(error) })
        return null
      })
  }

  const loadCleanup = (): Promise<CleanupPreview | null> => {
    if (request === null) return Promise.resolve(null)
    setCleanup({ kind: 'loading' })
    return invoke<unknown>('preview_cleanup_candidates', { request })
      .then((raw) => {
        const value = parseCleanupPreview(raw)
        setCleanup({ kind: 'result', value })
        return value
      })
      .catch((error: unknown) => {
        setCleanup({ kind: 'failure', message: message(error) })
        return null
      })
  }

  const runPreflight = async (): Promise<void> => {
    setPreflight({ kind: 'loading' })
    const [backupView, cleanupView, knownGood] = await Promise.all([
      loadBackups(),
      loadCleanup(),
      request === null
        ? Promise.resolve(null)
        : invoke<unknown>('compare_scan_snapshot', {
            request: { ...request, baseline: 'latest-known-good', snapshotId: null }
          })
            .then(parseSnapshotComparison)
            .catch(() => null)
    ])
    setPreflight({
      kind: 'result',
      value: buildPreflight({
        scan: result,
        backups: backupView,
        cleanup: cleanupView,
        knownGoodComparison: knownGood
      })
    })
  }

  const exportPack = (): void => {
    setPack({ kind: 'loading' })
    const comparisonJson =
      comparison.kind === 'result' ? JSON.stringify(comparison.value.value, null, 2) : null
    void invoke<unknown>('export_support_pack', {
      request: {
        summaryMarkdown: renderDiagnosticReportMarkdown(result),
        diagnosticsJson: renderDiagnosticReportJson(result),
        comparisonJson
      }
    })
      .then((raw) => setPack({ kind: 'result', value: parseSupportPack(raw).filename }))
      .catch((error: unknown) => setPack({ kind: 'failure', message: message(error) }))
  }

  const busy = candidateRoot === null
  return (
    <section className="feature-panel" aria-labelledby="safety-center-title">
      <div className="section-heading">
        <div>
          <p className="section-kicker">履歴 / 安全確認</p>
          <h2 id="safety-center-title">状態の記録と安全確認</h2>
        </div>
      </div>
      <p className="section-description">
        ここでの操作はPalworldのフォルダーを読み取るだけです。記録はPalGuard専用のデータ領域にだけ保存し、MOD・ゲーム・セーブデータは変更しません。
      </p>

      <div className="feature-card">
        <h3>起動前チェック</h3>
        <p className="feature-note">
          Palworldを起動する前に、PalGuardが把握している問題がないかをまとめて確認します。
        </p>
        <button
          className="button button-primary"
          type="button"
          disabled={busy || preflight.kind === 'loading'}
          onClick={() => void runPreflight()}
        >
          {preflight.kind === 'loading' ? '確認中…' : '起動前チェックを実行'}
        </button>
        {preflight.kind === 'result' && (
          <div className={`feature-result preflight-${preflight.value.status.toLowerCase()}`}>
            <p className="feature-status">{preflightStatusLabels[preflight.value.status]}</p>
            <ul className="profile-reasons">
              {preflight.value.findings.map((finding) => (
                <li key={finding.code}>
                  {finding.message} <Technical codes={[finding.code]} />
                </li>
              ))}
            </ul>
            <p className="feature-note">{preflight.value.caveat}</p>
          </div>
        )}
      </div>

      <div className="feature-card">
        <h3>状態の履歴・「正常だった状態」</h3>
        <div className="profile-actions">
          <button
            className="button button-secondary"
            type="button"
            disabled={busy}
            onClick={() => record('history')}
          >
            今の状態を履歴に記録
          </button>
          <button
            className="button button-secondary"
            type="button"
            disabled={busy}
            onClick={() => record('known-good')}
          >
            正常だった状態として保存
          </button>
          <button
            className="button button-secondary"
            type="button"
            disabled={busy}
            onClick={() => void compare('latest-history', '前回の記録との違い')}
          >
            前回の記録と比べる
          </button>
          <button
            className="button button-secondary"
            type="button"
            disabled={busy}
            onClick={() => void postUpdateCheck()}
          >
            ゲーム更新後チェック
          </button>
          <button
            className="button button-secondary"
            type="button"
            disabled={busy}
            onClick={loadSnapshots}
          >
            記録の一覧
          </button>
        </div>
        <p className="feature-note">
          「正常だった状態」は比較のための記録です。バックアップではなく、そこへ自動で戻す機能もありません。比較するときは毎回スキャンし直します。
        </p>
        {notice !== null && (
          <p className="feature-notice" aria-live="polite">
            {notice}
          </p>
        )}
        {snapshots.kind === 'failure' && (
          <p className="feature-warning">一覧を読めませんでした: {snapshots.message}</p>
        )}
        {snapshots.kind === 'result' && snapshots.value.status === 'BLOCKED' && (
          <div className="feature-warning">
            <p>
              記録を安全に読めませんでした。壊れた記録があると一覧を表示しません（削除もしません）。
            </p>
            <Technical codes={snapshots.value.blockers} />
          </div>
        )}
        {snapshots.kind === 'result' && snapshots.value.status === 'OK' && (
          <ul className="profile-list">
            {snapshots.value.snapshots.length === 0 && <li>記録はまだありません。</li>}
            {snapshots.value.snapshots.map((snapshot) => (
              <li key={snapshot.snapshotId}>
                {formatUnixTime(snapshot.createdAtUnix)} ·{' '}
                {snapshot.kind === 'known-good' ? '正常だった状態' : '履歴'} · {snapshot.itemCount}
                件 · v{snapshot.palguardVersion}{' '}
                <button
                  className="button button-secondary"
                  type="button"
                  onClick={() => void compare('snapshot', 'この記録との違い', snapshot.snapshotId)}
                >
                  今と比べる
                </button>
              </li>
            ))}
          </ul>
        )}
        {comparison.kind === 'loading' && (
          <p className="feature-note">スキャンして比較しています…</p>
        )}
        {comparison.kind === 'failure' && (
          <p className="feature-warning">比較できませんでした: {comparison.message}</p>
        )}
        {comparison.kind === 'result' && (
          <ComparisonView comparison={comparison.value.value} heading={comparison.value.heading} />
        )}
      </div>

      <div className="feature-card">
        <h3>バックアップと操作記録</h3>
        <p className="feature-note">
          PalGuardが変更操作のときに作ったバックアップと記録の一覧です。ここから復元・削除はできません。
        </p>
        <button
          className="button button-secondary"
          type="button"
          disabled={busy || backups.kind === 'loading'}
          onClick={() => void loadBackups()}
        >
          一覧を表示
        </button>
        {backups.kind === 'failure' && (
          <p className="feature-warning">読めませんでした: {backups.message}</p>
        )}
        {backups.kind === 'result' && <BackupTable view={backups.value} />}
      </div>

      <div className="feature-card">
        <h3>整理候補のプレビュー</h3>
        <p className="feature-note">
          整理（削除など）の候補になり得るものを表示するだけです。PalGuardが導入した記録で確認できたものだけを「PalGuardが導入」と呼び、それ以外は整理を勧めません。この画面から削除・移動はできません。
        </p>
        <button
          className="button button-secondary"
          type="button"
          disabled={busy || cleanup.kind === 'loading'}
          onClick={() => void loadCleanup()}
        >
          プレビューを表示
        </button>
        {cleanup.kind === 'failure' && (
          <p className="feature-warning">表示できませんでした: {cleanup.message}</p>
        )}
        {cleanup.kind === 'result' && (
          <div className="feature-result">
            {cleanup.value.status === 'INCOMPLETE' && (
              <div className="feature-warning">
                <p>判断に必要な情報が揃っていません。表示は参考です。</p>
                <Technical codes={cleanup.value.blockers} />
              </div>
            )}
            {cleanup.value.candidates.length === 0 ? (
              <p className="feature-note">候補はありません。</p>
            ) : (
              <table className="profile-changes">
                <thead>
                  <tr>
                    <th>ファイル</th>
                    <th>分類</th>
                    <th>理由</th>
                  </tr>
                </thead>
                <tbody>
                  {cleanup.value.candidates.map((candidate) => (
                    <tr key={candidate.itemRef}>
                      <td>
                        <code>{candidate.relativePath}</code>
                      </td>
                      <td>{cleanupClassificationLabels[candidate.classification]}</td>
                      <td>
                        <code>{candidate.reasons.join(', ')}</code>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
            <p className="feature-note">
              PalGuardが導入したものを外す場合も、既存のアンインストール画面（Preview → 承認 →
              バックアップ → 実行 → 検証）を使います。
            </p>
          </div>
        )}
      </div>

      <div className="feature-card">
        <h3>サポート用診断パック</h3>
        <p className="feature-note">
          質問・不具合報告のために、診断結果（summary.md /
          diagnostics.json）をZIPにまとめます。セーブデータ、MODファイルの中身、PCのフォルダーの場所（絶対パス）、認証情報は含めません。
          {comparison.kind === 'result' && ' 直前の比較結果（comparison.json）も含めます。'}
        </p>
        <button
          className="button button-secondary"
          type="button"
          disabled={pack.kind === 'loading'}
          onClick={exportPack}
        >
          {pack.kind === 'loading' ? '作成中…' : 'サポート用診断パックを保存'}
        </button>
        {pack.kind === 'result' && (
          <p className="report-export-success">
            保存しました: {pack.value}（PalGuardのreportsフォルダー）
          </p>
        )}
        {pack.kind === 'failure' && (
          <p className="feature-warning">作成できませんでした: {pack.message}</p>
        )}
      </div>
    </section>
  )
}

function BackupTable({ view }: { readonly view: BackupBrowserView }): JSX.Element {
  if (view.status === 'NO_STATE')
    return <p className="feature-note">PalGuardの操作記録はまだありません。</p>
  if (view.status === 'BLOCKED') {
    return (
      <div className="feature-warning">
        <p>操作記録を安全に読めませんでした。PalGuardの変更操作は止めたままにします。</p>
        <Technical codes={view.blockers} />
      </div>
    )
  }
  const kindLabel = (kind: string): string =>
    kind === 'record'
      ? '記録'
      : kind === 'namespace'
        ? '操作ごとの記録領域'
        : kind === 'malformed'
          ? '読み取れない記録'
          : 'PalGuardの記録ではない可能性'
  const targetLabel = (match: string): string =>
    match === 'THIS_TARGET'
      ? 'このフォルダー'
      : match === 'OTHER_TARGET'
        ? '別のフォルダー'
        : '記録なし'
  return (
    <div className="feature-result">
      {view.recoveryRequired && (
        <p className="feature-warning">
          未完了（回復が必要）の操作があります。各操作画面の「回復」から完了させてください。
        </p>
      )}
      <table className="profile-changes">
        <thead>
          <tr>
            <th>操作</th>
            <th>日時</th>
            <th>対象</th>
            <th>バックアップ</th>
            <th>状態</th>
          </tr>
        </thead>
        <tbody>
          {view.records.map((record) => (
            <tr key={`${record.namespace}:${record.recordId}`}>
              <td>
                {record.operation}
                <br />
                <small>{kindLabel(record.recordKind)}</small>
              </td>
              <td>{formatUnixTime(record.timestampUnix)}</td>
              <td>
                {targetLabel(record.targetMatch)}
                {record.targetRefs.map((ref) => (
                  <div key={ref}>
                    <code>{ref}</code>
                  </div>
                ))}
              </td>
              <td>
                {record.backupSize !== null && <div>{record.backupSize} bytes</div>}
                {record.backupSha256 !== null && <code>{record.backupSha256.slice(0, 16)}…</code>}
                {record.backupSize === null && record.backupSha256 === null && '-'}
              </td>
              <td>
                {record.phase}
                {record.recoveryRequired && <div className="feature-warning">回復が必要</div>}
                {record.entryCount !== null && <div>{record.entryCount}件</div>}
                <Technical codes={record.reasons} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
