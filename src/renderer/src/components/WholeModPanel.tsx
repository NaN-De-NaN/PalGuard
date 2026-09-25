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
      <h5>MOD全体として管理登録（任意）</h5>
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
        className="button button-secondary"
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
              className="button"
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
      <h3 id="whole-mod-list-title">MOD全体の管理（管理登録済みbundle）</h3>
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
                  {bundle.status === 'REGISTERED' ? '管理登録済み' : '要再確認'}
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
                    {operation.availability === 'USE_PAK_COMPONENT_TRANSACTION'
                      ? '利用可能（下の「LogicMod PAK componentごとの操作」でPreview → 承認して実行）'
                      : '停止中'}
                    <Reasons
                      reasons={operation.reasons.filter((reason) => !reason.startsWith('ALREADY_'))}
                    />
                  </li>
                ))}
              </ul>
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
