import { invoke } from '@tauri-apps/api/core'
import type { JSX } from 'react'
import { useState } from 'react'
import type { LogicModBundlePlan } from '../logicModBundleContract.ts'
import {
  parseWholeModBundleList,
  parseWholeModRegistrationPreview,
  parseWholeModRegistrationResult,
  wholeModOperationLabel,
  wholeModReasonLabel,
  wholeModRoleLabel,
  type ComponentFingerprint,
  type WholeModBundleList,
  type WholeModRegistrationPreview,
  type WholeModRegistrationResult
} from '../wholeModContract.ts'
import {
  parseWholeModLifecyclePreview,
  parseWholeModLifecycleResult,
  type WholeModBundle,
  type WholeModLifecyclePreview,
  type WholeModLifecycleResult
} from '../wholeModContract.ts'
import { HelpTip } from './Guidance.tsx'

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

function ComponentList({
  components
}: {
  readonly components: readonly ComponentFingerprint[]
}): JSX.Element {
  return (
    <ul className="whole-mod-components">
      {components.map((component) => (
        <li key={component.relativePath}>
          <strong>{wholeModRoleLabel(component.role)}</strong> <code>{component.relativePath}</code>
          <details>
            <summary>技術詳細</summary>
            <code>
              {component.byteSize} bytes · SHA-256 {component.sha256}
            </code>
          </details>
        </li>
      ))}
    </ul>
  )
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

type RegistrationState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'busy' }
  | { readonly kind: 'preview'; readonly preview: WholeModRegistrationPreview }
  | { readonly kind: 'result'; readonly result: WholeModRegistrationResult }
  | { readonly kind: 'failure'; readonly message: string }

/**
 * Explicit adoption: the user picks the exact companion set, previews the
 * fingerprints, and approves. Registration writes only PalGuard metadata.
 */
export function WholeModRegistration({
  candidateRoot,
  anchorItemId,
  plan,
  onRegistered
}: {
  readonly candidateRoot: string | null
  readonly anchorItemId: string
  readonly plan: LogicModBundlePlan
  readonly onRegistered: () => void
}): JSX.Element {
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set())
  const [state, setState] = useState<RegistrationState>({ kind: 'idle' })
  const candidates = [...plan.luaCandidates, ...plan.nativeCandidates]
  const request = (approvalDigest: string | null): Record<string, unknown> => ({
    candidateRoot,
    anchorItemId,
    companionItemIds: [...selected].sort(),
    ...(approvalDigest === null ? {} : { approvalDigest })
  })
  const toggle = (id: string): void => {
    setSelected((current) => {
      const next = new Set(current)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
    setState({ kind: 'idle' })
  }
  return (
    <section className="whole-mod-registration" aria-label="MOD全体の管理登録">
      <div className="heading-row">
        <h5>MOD全体として管理登録（任意）</h5>
        <HelpTip topic="wholeMod" />
      </div>
      <p className="section-description">
        同じMODだとあなたが判断した構成だけを選んで登録します。PalGuardは名前や配置だけで同じMODだと断定しません。
        登録はPalGuardの記録に保存されるだけで、ゲームフォルダのファイルは変更しません。
      </p>
      {candidates.length === 0 ? (
        <p>選択できる候補はありません。PAKだけの構成として登録できます。</p>
      ) : (
        <fieldset className="whole-mod-candidates">
          <legend>含める候補（候補 = 未確認の関連）</legend>
          {candidates.map((candidate) => (
            <label key={candidate.component.itemId}>
              <input
                type="checkbox"
                checked={selected.has(candidate.component.itemId)}
                onChange={() => toggle(candidate.component.itemId)}
              />{' '}
              <code>{candidate.component.relativePath}</code>
            </label>
          ))}
        </fieldset>
      )}
      <button
        className="button button-secondary button-preview"
        type="button"
        disabled={candidateRoot === null || state.kind === 'busy'}
        onClick={() => {
          setState({ kind: 'busy' })
          void invoke<unknown>('prepare_whole_mod_registration', { request: request(null) })
            .then((raw) =>
              setState({ kind: 'preview', preview: parseWholeModRegistrationPreview(raw) })
            )
            .catch((error: unknown) => setState({ kind: 'failure', message: message(error) }))
        }}
      >
        登録内容をPreview
      </button>
      {state.kind === 'busy' && <p>最新の状態を確認しています…</p>}
      {state.kind === 'failure' && <p>確認できません: {state.message}</p>}
      {state.kind === 'preview' && (
        <div className="whole-mod-preview" aria-live="polite">
          <p>判定: {state.preview.status === 'READY' ? '登録できます' : '登録できません'}</p>
          {state.preview.anchor !== null && (
            <ComponentList components={[state.preview.anchor, ...state.preview.companions]} />
          )}
          <Reasons reasons={state.preview.blockers} />
          <p>Lua/ネイティブcomponentの変更権限: なし（登録しても削除・無効化・移動はしません）</p>
          {state.preview.status === 'READY' && state.preview.approvalDigest !== null && (
            <button
              className="button button-primary button-record"
              type="button"
              onClick={() => {
                const digest = state.preview.approvalDigest
                setState({ kind: 'busy' })
                void invoke<unknown>('register_whole_mod_bundle', { request: request(digest) })
                  .then((raw) => {
                    const result = parseWholeModRegistrationResult(raw)
                    setState({ kind: 'result', result })
                    if (result.status === 'REGISTERED') onRegistered()
                  })
                  .catch((error: unknown) => setState({ kind: 'failure', message: message(error) }))
              }}
            >
              この構成で管理登録する
            </button>
          )}
        </div>
      )}
      {state.kind === 'result' && (
        <div className="whole-mod-preview" aria-live="polite">
          <p>
            {state.result.status === 'REGISTERED' ? '管理登録しました。' : '登録できませんでした。'}
          </p>
          <Reasons reasons={state.result.blockers} />
        </div>
      )}
    </section>
  )
}

type ListState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'result'; readonly list: WholeModBundleList }
  | { readonly kind: 'failure'; readonly message: string }

export function WholeModBundleListPanel({
  candidateRoot
}: {
  readonly candidateRoot: string | null
}): JSX.Element {
  const [state, setState] = useState<ListState>({ kind: 'idle' })
  const [notice, setNotice] = useState<string | null>(null)
  const [confirming, setConfirming] = useState<string | null>(null)
  const load = (): void => {
    if (candidateRoot === null) return
    setState({ kind: 'loading' })
    void invoke<unknown>('list_whole_mod_bundles', { request: { candidateRoot } })
      .then((raw) => setState({ kind: 'result', list: parseWholeModBundleList(raw) }))
      .catch((error: unknown) => setState({ kind: 'failure', message: message(error) }))
  }
  return (
    <section className="whole-mod-list" aria-labelledby="whole-mod-list-title">
      <div className="heading-row">
        <h3 id="whole-mod-list-title">MOD全体の管理（管理登録済みbundle）</h3>
        <HelpTip topic="wholeMod" label="MOD全体とは" />
        <HelpTip topic="luaNative" label="Lua/ネイティブMODとは" />
      </div>
      <p className="section-description">
        管理登録済み =
        あなたが明示登録した構成です。確認のたびにファイル内容を照合し、1つでも変わっていれば「要再確認」として操作を止めます。
      </p>
      <button
        className="button button-secondary"
        type="button"
        disabled={candidateRoot === null || state.kind === 'loading'}
        onClick={load}
      >
        管理bundleを確認
      </button>
      {notice !== null && <p>{notice}</p>}
      {state.kind === 'loading' && <p>登録内容と現在のファイルを照合しています…</p>}
      {state.kind === 'failure' && <p>確認できません: {state.message}</p>}
      {state.kind === 'result' && (
        <>
          <Reasons reasons={state.list.blockers} />
          {state.list.bundles.length === 0 && state.list.status === 'OK' && (
            <p>管理登録済みのbundleはありません。</p>
          )}
          {state.list.bundles.map((bundle) => (
            <article className="whole-mod-bundle" key={bundle.bundleId}>
              <h4>
                {bundle.anchor.relativePath.split(/[\\/]/).at(-1)}{' '}
                <span
                  className={'whole-mod-status whole-mod-status-' + bundle.status.toLowerCase()}
                >
                  {bundle.status === 'REGISTERED' ? '✓ 管理登録済み' : '! 要再確認（操作停止中）'}
                </span>
              </h4>
              <p>
                PAKの状態:{' '}
                {bundle.anchorState === 'enabled'
                  ? '有効'
                  : bundle.anchorState === 'disabled'
                    ? '無効'
                    : '未確認'}
              </p>
              <ComponentList components={[bundle.anchor, ...bundle.companions]} />
              <Reasons reasons={bundle.reasons} />
              <p>MOD全体の操作:</p>
              <ul className="whole-mod-operations">
                {bundle.operations.map((operation) => (
                  <li key={operation.operation}>
                    {wholeModOperationLabel(operation.operation)}:{' '}
                    {operation.availability === 'WHOLE_MOD_LIFECYCLE_PREVIEW'
                      ? 'Previewで内容を確認できます'
                      : operation.availability === 'USE_PAK_COMPONENT_TRANSACTION'
                        ? '利用可能（下の「LogicMod PAK componentごとの操作」でPreview → 承認して実行）'
                        : '停止中'}
                    <Reasons reasons={operation.reasons} />
                  </li>
                ))}
              </ul>
              <WholeModLifecycle candidateRoot={candidateRoot} bundle={bundle} onChanged={load} />
              {confirming === bundle.bundleId ? (
                <p>
                  管理登録を解除します。ゲームフォルダのファイルは変更されません。{' '}
                  <button
                    className="button button-secondary"
                    type="button"
                    onClick={() => {
                      if (candidateRoot === null) return
                      setConfirming(null)
                      void invoke<unknown>('unregister_whole_mod_bundle', {
                        request: { candidateRoot, bundleId: bundle.bundleId }
                      })
                        .then((raw) => {
                          const result = parseWholeModRegistrationResult(raw)
                          setNotice(
                            result.status === 'UNREGISTERED'
                              ? '登録を解除しました。'
                              : '登録を解除できませんでした: ' +
                                  result.blockers.map(wholeModReasonLabel).join(' ')
                          )
                          load()
                        })
                        .catch((error: unknown) =>
                          setNotice('登録を解除できませんでした: ' + message(error))
                        )
                    }}
                  >
                    解除する
                  </button>{' '}
                  <button
                    className="button button-secondary"
                    type="button"
                    onClick={() => setConfirming(null)}
                  >
                    やめる
                  </button>
                </p>
              ) : (
                <button
                  className="button button-secondary"
                  type="button"
                  onClick={() => setConfirming(bundle.bundleId)}
                >
                  登録を解除（ファイルは変更しません）
                </button>
              )}
            </article>
          ))}
        </>
      )}
    </section>
  )
}

type LifecycleState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'busy' }
  | { readonly kind: 'preview'; readonly preview: WholeModLifecyclePreview }
  | { readonly kind: 'result'; readonly result: WholeModLifecycleResult }
  | { readonly kind: 'failure'; readonly message: string }

const ENTRY_STATE_LABEL: Readonly<Record<'enabled' | 'disabled' | 'absent', string>> = {
  enabled: '有効',
  disabled: '無効',
  absent: '記載なし'
}

/**
 * MOD全体の有効化/無効化: PAK切替とUE4SS mods.txtの対象行だけを1つの操作として
 * Preview → 承認 → バックアップ → 実行 → 検証します。Lua/ネイティブのファイルは
 * 移動・削除しません。
 */
function WholeModLifecycle({
  candidateRoot,
  bundle,
  onChanged
}: {
  readonly candidateRoot: string | null
  readonly bundle: WholeModBundle
  readonly onChanged: () => void
}): JSX.Element | null {
  const [state, setState] = useState<LifecycleState>({ kind: 'idle' })
  if (bundle.status !== 'REGISTERED') return null
  const preview = (action: 'enable' | 'disable'): void => {
    if (candidateRoot === null) return
    setState({ kind: 'busy' })
    void invoke<unknown>('prepare_whole_mod_lifecycle', {
      request: { candidateRoot, bundleId: bundle.bundleId, action }
    })
      .then((raw) => setState({ kind: 'preview', preview: parseWholeModLifecyclePreview(raw) }))
      .catch((error: unknown) => setState({ kind: 'failure', message: message(error) }))
  }
  return (
    <div className="whole-mod-lifecycle">
      <button
        className="button button-secondary button-preview"
        type="button"
        disabled={state.kind === 'busy'}
        onClick={() => preview('enable')}
      >
        MOD全体を有効化 Preview
      </button>{' '}
      <button
        className="button button-secondary button-preview"
        type="button"
        disabled={state.kind === 'busy'}
        onClick={() => preview('disable')}
      >
        MOD全体を無効化 Preview
      </button>
      {state.kind === 'busy' && <p>最新の状態を確認しています…</p>}
      {state.kind === 'failure' && <p>確認できません: {state.message}</p>}
      {state.kind === 'preview' && (
        <div className="whole-mod-preview" aria-live="polite">
          <p>
            判定:{' '}
            {state.preview.status === 'READY'
              ? '実行できます'
              : state.preview.status === 'NO_CHANGE'
                ? '変更はありません（すでにその状態です）'
                : '実行できません'}
          </p>
          {state.preview.pakAction !== null && (
            <p>
              PAK: <code>{state.preview.pakAction.sourceRef}</code> →{' '}
              <code>{state.preview.pakAction.destinationRef}</code>
            </p>
          )}
          {state.preview.companionActions.length > 0 && (
            <>
              <p>UE4SS mods.txt（{state.preview.modsTxtRef ?? '変更なし'}）:</p>
              <ul>
                {state.preview.companionActions.map((action) => (
                  <li key={action.relativePath}>
                    <code>{action.modName}</code>: {ENTRY_STATE_LABEL[action.before]} →{' '}
                    {ENTRY_STATE_LABEL[action.after]}
                  </li>
                ))}
              </ul>
            </>
          )}
          {state.preview.backupTargets.length > 0 && (
            <p>
              バックアップ対象:{' '}
              {state.preview.backupTargets.map((target) => (
                <code key={target}>{target} </code>
              ))}
            </p>
          )}
          <p>Lua/ネイティブのファイル: 移動・削除しません（mods.txtの行だけを変更）</p>
          <Reasons reasons={state.preview.blockers} />
          {state.preview.status === 'READY' && state.preview.approvalDigest !== null && (
            <button
              className="button button-primary button-apply"
              type="button"
              onClick={() => {
                const approvalDigest = state.preview.approvalDigest
                const action = state.preview.action
                setState({ kind: 'busy' })
                void invoke<unknown>('execute_whole_mod_lifecycle', {
                  request: { candidateRoot, bundleId: bundle.bundleId, action, approvalDigest }
                })
                  .then((raw) => {
                    setState({ kind: 'result', result: parseWholeModLifecycleResult(raw) })
                    onChanged()
                  })
                  .catch((error: unknown) => setState({ kind: 'failure', message: message(error) }))
              }}
            >
              承認して実行する（Palworldは終了しておいてください）
            </button>
          )}
        </div>
      )}
      {state.kind === 'result' && (
        <div className="whole-mod-preview" aria-live="polite">
          <p>
            結果:{' '}
            {
              {
                COMMITTED: '完了しました。Palworldの次回起動から反映されます。',
                ROLLED_BACK: '失敗したため元に戻しました。',
                RECOVERY_REQUIRED:
                  '状態を確定できません。「未完了の設定変更」から復旧してください。',
                BLOCKED: '実行できませんでした。'
              }[state.result.status]
            }
          </p>
          <Reasons reasons={state.result.blockers} />
        </div>
      )}
    </div>
  )
}
