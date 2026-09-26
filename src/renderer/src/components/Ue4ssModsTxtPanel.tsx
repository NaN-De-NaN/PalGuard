import { invoke } from '@tauri-apps/api/core'
import type { JSX } from 'react'
import { useState } from 'react'
import {
  moveEntry,
  parseConfigEditResult,
  parseConfigRecoveryList,
  parseLoadOrderPreview,
  parseModsTxtView,
  type ConfigEditResult,
  type ConfigRecoveryList,
  type LoadOrderPreview,
  type ModsTxtView
} from '../ue4ssModsTxtContract.ts'
import { wholeModReasonLabel } from '../wholeModContract.ts'
import { HelpTip } from './Guidance.tsx'

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

function Reasons({ reasons }: { readonly reasons: readonly string[] }): JSX.Element | null {
  if (reasons.length === 0) return null
  return (
    <ul className="whole-mod-reasons">
      {reasons.map((reason) => (
        <li key={reason}>
          {wholeModReasonLabel(reason)}{' '}
          <details>
            <summary>技術詳細</summary>
            <code>{reason}</code>
          </details>
        </li>
      ))}
    </ul>
  )
}

type Async<T> =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'result'; readonly value: T }
  | { readonly kind: 'failure'; readonly message: string }

/**
 * UE4SS mods.txt の読み込み順。公式仕様でmods.txtの行順がロード順と定義されている
 * ため、ここだけ並べ替えを提供します。組み込みMOD・Keybinds・未インストール・
 * enabled.txtのMODは動かしません。
 */
export function Ue4ssModsTxtPanel({
  candidateRoot
}: {
  readonly candidateRoot: string | null
}): JSX.Element {
  const [view, setView] = useState<Async<ModsTxtView>>({ kind: 'idle' })
  const [order, setOrder] = useState<readonly string[]>([])
  const [preview, setPreview] = useState<Async<LoadOrderPreview>>({ kind: 'idle' })
  const [result, setResult] = useState<ConfigEditResult | null>(null)
  const [recovery, setRecovery] = useState<Async<ConfigRecoveryList>>({ kind: 'idle' })

  const load = (): void => {
    if (candidateRoot === null) return
    setView({ kind: 'loading' })
    setPreview({ kind: 'idle' })
    setResult(null)
    void invoke<unknown>('read_ue4ss_mods_txt', { request: { candidateRoot } })
      .then((raw) => {
        const parsed = parseModsTxtView(raw)
        setView({ kind: 'result', value: parsed })
        setOrder(parsed.entries.filter((entry) => entry.reorderable).map((entry) => entry.name))
      })
      .catch((error: unknown) => setView({ kind: 'failure', message: message(error) }))
  }

  const loadRecovery = (): void => {
    setRecovery({ kind: 'loading' })
    void invoke<unknown>('discover_config_edit_recovery')
      .then((raw) => setRecovery({ kind: 'result', value: parseConfigRecoveryList(raw) }))
      .catch((error: unknown) => setRecovery({ kind: 'failure', message: message(error) }))
  }

  return (
    <section className="profile-panel" aria-labelledby="ue4ss-mods-txt-title">
      <div className="section-heading">
        <div>
          <p className="section-kicker">UE4SS</p>
          <div className="heading-row">
            <h3 id="ue4ss-mods-txt-title">UE4SS mods.txt（Lua/ネイティブの有効状態と読み込み順）</h3>
            <HelpTip topic="loadOrder" label="読み込み順とは" />
            <HelpTip topic="recovery" label="復旧とは" />
          </div>
        </div>
      </div>
      <p className="section-description">
        UE4SSはmods.txtの上から順にMODを読み込みます（公式仕様）。PalGuardはmods.txtが1つに確定できる場合だけ、選んだMODの順番を入れ替えます。
        組み込みMOD・Keybinds・コメント・未知の行はそのまま残します。変更前にバックアップを取り、失敗したら元に戻します。
      </p>
      <div className="profile-actions">
        <button
          className="button button-secondary"
          type="button"
          disabled={candidateRoot === null || view.kind === 'loading'}
          onClick={load}
        >
          mods.txtを確認
        </button>
        <button
          className="button button-secondary"
          type="button"
          disabled={recovery.kind === 'loading'}
          onClick={loadRecovery}
        >
          未完了の設定変更を確認
        </button>
      </div>
      {view.kind === 'failure' && <p>確認できません: {view.message}</p>}
      {view.kind === 'result' && (
        <div className="profile-plan">
          <p>
            状態:{' '}
            {view.value.status === 'AUTHORITATIVE'
              ? `▶ 管理できます（${view.value.modsTxtRef ?? ''}）`
              : 'i 安全に管理できる根拠がそろわないため、読み取りのみです（故障ではありません）'}
          </p>
          <Reasons reasons={view.value.blockers} />
          {view.value.entries.length > 0 && (
            <ol className="profile-list">
              {view.value.entries.map((entry) => (
                <li key={entry.name}>
                  <code>{entry.name}</code> · {entry.enabled ? '有効' : '無効'}
                  {entry.kind === 'builtin' && ' · 組み込み（移動しません）'}
                  {entry.kind === 'keybinds' && ' · Keybinds（最後に固定）'}
                  {!entry.installed && entry.kind === 'mod' && ' · フォルダ未確認'}
                  {entry.enabledTxt && ' · enabled.txtあり（mods.txtを無視）'}
                </li>
              ))}
            </ol>
          )}
          {view.value.status === 'AUTHORITATIVE' && order.length >= 2 && (
            <>
              <p>並べ替え可能なMOD（上ほど先に読み込み）:</p>
              <ol className="profile-list">
                {order.map((name, index) => (
                  <li key={name}>
                    <code>{name}</code>{' '}
                    <button
                      className="button button-secondary button-icon"
                      type="button"
                      aria-label={name + ' を1つ上へ'}
                      disabled={index === 0}
                      onClick={() => {
                        setOrder(moveEntry(order, name, -1))
                        setPreview({ kind: 'idle' })
                      }}
                    >
                      ↑
                    </button>{' '}
                    <button
                      className="button button-secondary button-icon"
                      type="button"
                      aria-label={name + ' を1つ下へ'}
                      disabled={index === order.length - 1}
                      onClick={() => {
                        setOrder(moveEntry(order, name, 1))
                        setPreview({ kind: 'idle' })
                      }}
                    >
                      ↓
                    </button>
                  </li>
                ))}
              </ol>
              <button
                className="button button-secondary button-preview"
                type="button"
                disabled={candidateRoot === null || preview.kind === 'loading'}
                onClick={() => {
                  setPreview({ kind: 'loading' })
                  void invoke<unknown>('prepare_ue4ss_load_order', {
                    request: { candidateRoot, desiredOrder: order }
                  })
                    .then((raw) =>
                      setPreview({ kind: 'result', value: parseLoadOrderPreview(raw) })
                    )
                    .catch((error: unknown) =>
                      setPreview({ kind: 'failure', message: message(error) })
                    )
                }}
              >
                読み込み順をPreview
              </button>
            </>
          )}
        </div>
      )}
      {preview.kind === 'failure' && <p>Previewできません: {preview.message}</p>}
      {preview.kind === 'result' && (
        <div className="profile-plan" aria-live="polite">
          <p>
            判定:{' '}
            {preview.value.status === 'READY'
              ? '実行できます'
              : preview.value.status === 'NO_CHANGE'
                ? '変更はありません'
                : '実行できません'}
          </p>
          <Reasons reasons={preview.value.blockers} />
          {preview.value.status === 'READY' && (
            <>
              <p>変更前: {preview.value.beforeOrder.join(' → ')}</p>
              <p>変更後: {preview.value.afterOrder.join(' → ')}</p>
              <p>バックアップ対象: {preview.value.backupTargets.join(', ')}</p>
              <button
                className="button button-primary button-apply"
                type="button"
                onClick={() => {
                  const approvalDigest = preview.value.approvalDigest
                  setPreview({ kind: 'loading' })
                  void invoke<unknown>('execute_ue4ss_load_order', {
                    request: { candidateRoot, desiredOrder: order, approvalDigest }
                  })
                    .then((raw) => {
                      setResult(parseConfigEditResult(raw))
                      setPreview({ kind: 'idle' })
                    })
                    .catch((error: unknown) =>
                      setPreview({ kind: 'failure', message: message(error) })
                    )
                }}
              >
                承認して読み込み順を変更する（Palworldは終了しておいてください）
              </button>
            </>
          )}
        </div>
      )}
      {result !== null && (
        <div className="profile-plan" aria-live="polite">
          <p>
            {result.status === 'COMMITTED'
              ? '完了しました。Palworldの次回起動から反映されます。'
              : result.status === 'ROLLED_BACK'
                ? '変更前の状態に戻しました。'
                : '実行できませんでした。'}
          </p>
          <Reasons reasons={result.blockers} />
        </div>
      )}
      {recovery.kind === 'failure' && <p>確認できません: {recovery.message}</p>}
      {recovery.kind === 'result' && (
        <div className="profile-plan">
          {recovery.value.entries.length === 0 ? (
            <p>
              {recovery.value.status === 'NONE'
                ? '未完了の設定変更はありません。'
                : `記録を安全に読めません（${recovery.value.status}）。`}
            </p>
          ) : (
            <ul className="profile-list">
              {recovery.value.entries.map((entry) => (
                <li key={entry.operationId}>
                  <code>{entry.targetRef}</code> · 段階: {entry.phase}
                  {entry.linkedPak && ' · PAK切替と連動'}{' '}
                  <button
                    className="button button-primary button-apply"
                    type="button"
                    onClick={() => {
                      void invoke<unknown>('recover_config_edit', {
                        request: { operationId: entry.operationId, approved: true }
                      })
                        .then((raw) => {
                          setResult(parseConfigEditResult(raw))
                          loadRecovery()
                        })
                        .catch((error: unknown) =>
                          setRecovery({ kind: 'failure', message: message(error) })
                        )
                    }}
                  >
                    承認して復旧する
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
    </section>
  )
}
