import { invoke } from '@tauri-apps/api/core'
import type { JSX } from 'react'
import { useState } from 'react'
import {
  parseWorkshopReport,
  workshopNoteLabel,
  workshopStatusLabel,
  type WorkshopReport
} from '../workshopContract.ts'
import { HelpTip } from './Guidance.tsx'

type State =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'result'; readonly report: WorkshopReport }
  | { readonly kind: 'failure'; readonly message: string }

export function WorkshopPanel({
  candidateRoot
}: {
  readonly candidateRoot: string | null
}): JSX.Element {
  const [state, setState] = useState<State>({ kind: 'idle' })
  return (
    <section className="workshop-panel" aria-labelledby="workshop-panel-title">
      <div className="section-heading">
        <div>
          <p className="section-kicker">Steam Workshop（読み取り専用）</p>
          <div className="heading-row">
            <h3 id="workshop-panel-title">Workshopパッケージとの対応</h3>
            <HelpTip topic="workshop" />
          </div>
        </div>
      </div>
      <p className="section-description">
        同じSteamライブラリのPalworld
        Workshopフォルダだけを読み取り、Info.jsonとインストール済みファイルの対応候補を表示します。
        WorkshopはSteamが管理するため、PalGuardは購読・解除・変更・削除を一切行いません。対応候補はファイル名とサイズ等の一致であり、所有関係の証明ではありません。
      </p>
      <button
        className="button button-secondary"
        type="button"
        disabled={candidateRoot === null || state.kind === 'loading'}
        onClick={() => {
          if (candidateRoot === null) return
          setState({ kind: 'loading' })
          void invoke<unknown>('correlate_workshop', { request: { candidateRoot } })
            .then((raw) => setState({ kind: 'result', report: parseWorkshopReport(raw) }))
            .catch((error: unknown) =>
              setState({
                kind: 'failure',
                message: error instanceof Error ? error.message : String(error)
              })
            )
        }}
      >
        Workshopとの対応を確認
      </button>
      {state.kind === 'loading' && <p>Workshopフォルダを読み取っています…</p>}
      {state.kind === 'failure' && <p>確認できません: {state.message}</p>}
      {state.kind === 'result' && (
        <div className="workshop-result" aria-live="polite">
          <p>
            結果:{' '}
            {state.report.status === 'OBSERVED'
              ? `${state.report.packages.length}件のフォルダを確認しました`
              : state.report.status === 'UNAVAILABLE'
                ? 'Workshopフォルダはありません'
                : state.report.status === 'UNSUPPORTED_LAYOUT'
                  ? 'このフォルダ構成には未対応です'
                  : '確認を安全に完了できませんでした'}
          </p>
          <p className="section-description">
            Workshopの管理方法:
            ユーザー操作のみ（USER_MEDIATED_ONLY）。Steamworksの購読APIはゲーム本体（Palworld）として動くアプリ専用のため、PalGuardは購読・購読解除を行わず、購読状態も読み取れません。
            各MODの公式ページを開き、Steamの画面で操作してください。解除後のファイル削除はSteam/ゲーム終了後に行われ、PalGuardは削除しません。
          </p>
          {state.report.diagnostics.length > 0 && (
            <ul>
              {state.report.diagnostics.map((code) => (
                <li key={code}>{workshopNoteLabel(code)}</li>
              ))}
            </ul>
          )}
          {state.report.packages.map((workshopPackage) => (
            <article className="workshop-package" key={workshopPackage.workshopId}>
              <h4>
                {workshopPackage.modName ?? workshopPackage.packageName ?? '名前不明'}{' '}
                <code>#{workshopPackage.workshopId}</code>
              </h4>
              <p>{workshopStatusLabel(workshopPackage.status)}</p>
              {workshopPackage.packageName !== null && (
                <p>
                  PackageName: <code>{workshopPackage.packageName}</code>
                  {workshopPackage.version !== null && <> · Version: {workshopPackage.version}</>} ·
                  種類: {workshopPackage.ruleTypes.join(', ')}
                </p>
              )}
              {workshopPackage.correlations.length > 0 && (
                <ul>
                  {workshopPackage.correlations.map((entry) => (
                    <li key={entry.relativePath}>
                      <code>{entry.relativePath}</code> ·{' '}
                      {entry.evidence === 'PAK_NAME_AND_SIZE_MATCH'
                        ? 'PAKのファイル名とサイズが一致（候補）'
                        : 'PackageNameと同名のフォルダ（候補）'}
                    </li>
                  ))}
                </ul>
              )}
              {workshopPackage.notes.length > 0 && (
                <ul>
                  {workshopPackage.notes.map((note) => (
                    <li key={note}>{workshopNoteLabel(note)}</li>
                  ))}
                </ul>
              )}
              <p className="section-description">管理権限: なし（Steam管理）</p>
              {workshopPackage.pageUrl !== '' && (
                <p>
                  <button
                    className="button button-secondary"
                    type="button"
                    onClick={() => {
                      void invoke<unknown>('open_workshop_item_page', {
                        request: { workshopId: workshopPackage.workshopId }
                      }).catch(() => undefined)
                    }}
                  >
                    Steamのページを開く（購読・購読解除はSteamで行います）
                  </button>{' '}
                  <code>{workshopPackage.pageUrl}</code>
                </p>
              )}
            </article>
          ))}
        </div>
      )}
    </section>
  )
}
