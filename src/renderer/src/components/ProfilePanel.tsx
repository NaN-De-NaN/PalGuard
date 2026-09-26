import { invoke } from '@tauri-apps/api/core'
import type { JSX } from 'react'
import { useId, useState } from 'react'
import {
  currentProfileEntries,
  parseProfileList,
  parseProfilePlan,
  parseProfileWriteResult,
  profileOperationLabel,
  profileReasonLabel,
  type ProfileEntry,
  type ProfileList,
  type ProfilePlan
} from '../profileContract.ts'
import { HelpTip } from './Guidance.tsx'

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

function Reasons({ reasons }: { readonly reasons: readonly string[] }): JSX.Element | null {
  if (reasons.length === 0) return null
  return (
    <ul className="profile-reasons">
      {reasons.map((reason) => (
        <li key={reason}>
          {profileReasonLabel(reason)}{' '}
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
 * Profiles describe a desired enabled/disabled state. The plan is a preview
 * only: PalGuard hands the item ids to the existing approval-bound operations.
 */
export function ProfilePanel({
  candidateRoot,
  items,
  onHandoffManualPakBatch
}: {
  readonly candidateRoot: string | null
  readonly items: readonly {
    readonly technologyCandidate: string
    readonly relativePath: string
    readonly kind: string
  }[]
  readonly onHandoffManualPakBatch: (
    action: 'enable' | 'disable',
    itemIds: readonly string[]
  ) => void
}): JSX.Element {
  const [list, setList] = useState<Async<ProfileList>>({ kind: 'idle' })
  const [plan, setPlan] = useState<Async<ProfilePlan>>({ kind: 'idle' })
  const [draft, setDraft] = useState<readonly ProfileEntry[] | null>(null)
  const [name, setName] = useState('')
  const [notice, setNotice] = useState<string | null>(null)
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null)
  const nameId = useId()
  const nameHintId = useId()

  const load = (): void => {
    if (candidateRoot === null) return
    setList({ kind: 'loading' })
    void invoke<unknown>('list_profiles', { request: { candidateRoot } })
      .then((raw) => setList({ kind: 'result', value: parseProfileList(raw) }))
      .catch((error: unknown) => setList({ kind: 'failure', message: message(error) }))
  }

  const save = (): void => {
    if (candidateRoot === null || draft === null) return
    void invoke<unknown>('save_profile', { request: { candidateRoot, name, entries: draft } })
      .then((raw) => {
        const result = parseProfileWriteResult(raw)
        if (result.status === 'SAVED') {
          setNotice('プロファイルを保存しました（MODファイルは変更していません）。')
          setDraft(null)
          setName('')
          load()
        } else {
          setNotice('保存できませんでした: ' + result.blockers.map(profileReasonLabel).join(' '))
        }
      })
      .catch((error: unknown) => setNotice('保存できませんでした: ' + message(error)))
  }

  return (
    <section className="profile-panel" aria-labelledby="profile-panel-title">
      <div className="section-heading">
        <div>
          <p className="section-kicker">構成の計画</p>
          <div className="heading-row">
            <h3 id="profile-panel-title">プロファイル（望む有効/無効の状態）</h3>
            <HelpTip topic="profile" />
          </div>
        </div>
      </div>
      <p className="section-description">
        プロファイルは「どのPAKを有効/無効にしたいか」の記録です。現在の状態との差分と、必要な操作・バックアップ対象をPreviewします。
        プロファイル自体はファイルを変更しません。実際の変更は既存の操作画面で、Preview → 承認 →
        バックアップ → 実行 → 検証の順に行います。 読み込み順（load
        order）の変更は1.0では未対応で、競合の勝者も自動では決めません。
      </p>
      <div className="profile-actions">
        <button
          className="button button-secondary"
          type="button"
          disabled={candidateRoot === null || list.kind === 'loading'}
          onClick={load}
        >
          プロファイル一覧を表示
        </button>
        <button
          className="button button-secondary"
          type="button"
          disabled={candidateRoot === null}
          onClick={() => {
            setDraft(currentProfileEntries(items))
            setNotice(null)
          }}
        >
          現在の状態から新しいプロファイルを作る
        </button>
      </div>
      {notice !== null && <p aria-live="polite">{notice}</p>}
      {draft !== null && (
        <div className="profile-draft">
          <div className="form-field">
            <label className="form-label" htmlFor={nameId}>
              プロファイル名<span className="form-required">必須</span>
            </label>
            <input
              id={nameId}
              className="text-input"
              type="text"
              value={name}
              maxLength={64}
              placeholder="例: 通常プレイ用、軽量構成"
              aria-describedby={nameHintId}
              onChange={(event) => setName(event.target.value)}
            />
            <p className="form-hint" id={nameHintId}>
              この「MODの組み合わせ」に付ける名前です（64文字まで）。MODのファイル名ではありません。保存してもMODファイルは変更しません。
            </p>
          </div>
          <p className="form-hint">下の一覧で、PAKごとに「有効にしたい / 無効にしたい」を選んでください。</p>
          {draft.length === 0 ? (
            <p>保存できるPAKがありません（有効版と無効版が両方あるPAKは除外しています）。</p>
          ) : (
            <ul>
              {draft.map((entry, index) => (
                <li key={entry.slotRef}>
                  <code>{entry.slotRef}</code>{' '}
                  <select
                    className="select-input"
                    value={entry.desired}
                    aria-label={entry.slotRef + ' の望む状態'}
                    onChange={(event) => {
                      const desired = event.target.value === 'disabled' ? 'disabled' : 'enabled'
                      setDraft(
                        draft.map((value, position) =>
                          position === index ? { ...value, desired } : value
                        )
                      )
                    }}
                  >
                    <option value="enabled">有効にしたい</option>
                    <option value="disabled">無効にしたい</option>
                  </select>
                </li>
              ))}
            </ul>
          )}
          <div className="profile-actions">
            <button
              className="button button-primary"
              type="button"
              disabled={draft.length === 0 || name.trim().length === 0}
              onClick={save}
            >
              プロファイルを保存する
            </button>
            <button className="button button-secondary" type="button" onClick={() => setDraft(null)}>
              やめる
            </button>
          </div>
          {draft.length > 0 && name.trim().length === 0 && (
            <p className="action-disabled-reason">→ 保存するには、プロファイル名を入力してください。</p>
          )}
        </div>
      )}
      {list.kind === 'failure' && <p>一覧を取得できません: {list.message}</p>}
      {list.kind === 'result' && (
        <>
          <Reasons reasons={list.value.blockers} />
          {list.value.profiles.length === 0 && list.value.status === 'OK' && (
            <p>保存済みプロファイルはありません。</p>
          )}
          <ul className="profile-list">
            {list.value.profiles.map((profile) => (
              <li key={profile.profileId}>
                <strong>{profile.name}</strong>（{profile.entryCount}件）{' '}
                <button
                  className="button button-secondary button-preview"
                  type="button"
                  disabled={plan.kind === 'loading'}
                  onClick={() => {
                    if (candidateRoot === null) return
                    setPlan({ kind: 'loading' })
                    void invoke<unknown>('plan_profile', {
                      request: { candidateRoot, profileId: profile.profileId }
                    })
                      .then((raw) => setPlan({ kind: 'result', value: parseProfilePlan(raw) }))
                      .catch((error: unknown) =>
                        setPlan({ kind: 'failure', message: message(error) })
                      )
                  }}
                >
                  差分をPreview
                </button>{' '}
                {confirmDelete === profile.profileId ? (
                  <>
                    <button
                      className="button button-danger"
                      type="button"
                      onClick={() => {
                        if (candidateRoot === null) return
                        setConfirmDelete(null)
                        void invoke<unknown>('delete_profile', {
                          request: { candidateRoot, profileId: profile.profileId }
                        })
                          .then((raw) => {
                            const result = parseProfileWriteResult(raw)
                            setNotice(
                              result.status === 'DELETED'
                                ? 'プロファイルを削除しました。'
                                : '削除できませんでした: ' +
                                    result.blockers.map(profileReasonLabel).join(' ')
                            )
                            load()
                          })
                          .catch((error: unknown) =>
                            setNotice('削除できませんでした: ' + message(error))
                          )
                      }}
                    >
                      プロファイルを削除する（MODファイルは変更しません）
                    </button>{' '}
                    <button
                      className="button button-secondary"
                      type="button"
                      onClick={() => setConfirmDelete(null)}
                    >
                      やめる
                    </button>
                  </>
                ) : (
                  <button
                    className="button button-secondary"
                    type="button"
                    onClick={() => setConfirmDelete(profile.profileId)}
                  >
                    削除
                  </button>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
      {plan.kind === 'loading' && <p>最新の状態をスキャンして差分を計算しています…</p>}
      {plan.kind === 'failure' && <p>差分を計算できません: {plan.message}</p>}
      {plan.kind === 'result' && (
        <ProfilePlanView plan={plan.value} onHandoffManualPakBatch={onHandoffManualPakBatch} />
      )}
    </section>
  )
}

function ProfilePlanView({
  plan,
  onHandoffManualPakBatch
}: {
  readonly plan: ProfilePlan
  readonly onHandoffManualPakBatch: (
    action: 'enable' | 'disable',
    itemIds: readonly string[]
  ) => void
}): JSX.Element {
  const statusLabel =
    plan.status === 'READY_FOR_PREVIEW'
      ? '▶ 変更が必要です（下の操作でPreviewして実行）'
      : plan.status === 'NO_CHANGES'
        ? '✓ 現在の状態はプロファイルと一致しています'
        : '⛔ 安全に進められない項目があります（停止中）'
  return (
    <div className="profile-plan" aria-live="polite">
      <h4>「{plan.profileName}」との差分</h4>
      <p>
        判定: {statusLabel} · 一致 {plan.unchangedCount}件 · 変更/確認 {plan.changes.length}件
      </p>
      <Reasons reasons={plan.blockers} />
      {plan.changes.length > 0 && (
        <table className="profile-changes">
          <thead>
            <tr>
              <th>PAK</th>
              <th>現在</th>
              <th>望む状態</th>
              <th>必要な操作</th>
              <th>理由・注意</th>
            </tr>
          </thead>
          <tbody>
            {plan.changes.map((change) => (
              <tr key={change.slotRef}>
                <td>
                  <code>{change.slotRef}</code>
                </td>
                <td>
                  {
                    {
                      enabled: '有効',
                      disabled: '無効',
                      'not-installed': '未インストール',
                      collision: '両方あり'
                    }[change.currentState]
                  }
                </td>
                <td>{change.desiredState === 'enabled' ? '有効' : '無効'}</td>
                <td>{profileOperationLabel(change.operation)}</td>
                <td>
                  <Reasons reasons={[...change.blockers, ...change.warnings]} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {plan.backupTargets.length > 0 && (
        <details open>
          <summary>実行時にバックアップされる対象（{plan.backupTargets.length}件）</summary>
          <ul>
            {plan.backupTargets.map((target) => (
              <li key={target}>
                <code>{target}</code>
              </li>
            ))}
          </ul>
        </details>
      )}
      {plan.unlistedRefs.length > 0 && (
        <details>
          <summary>プロファイルにないPAK（変更しません・{plan.unlistedRefs.length}件）</summary>
          <ul>
            {plan.unlistedRefs.map((ref) => (
              <li key={ref}>
                <code>{ref}</code>
              </li>
            ))}
          </ul>
        </details>
      )}
      <details>
        <summary>依存・競合の診断</summary>
        <p>確認できた依存関係: {plan.diagnostics.dependencyObserved}件</p>
        <p>
          見つからない前提MOD:{' '}
          {plan.diagnostics.missingPrerequisites.length === 0
            ? 'なし'
            : plan.diagnostics.missingPrerequisites.join(', ')}
        </p>
        <p>競合候補（勝者は決めません）: {plan.diagnostics.conflictCandidates.length}件</p>
        <p>未解決の関係: {plan.diagnostics.unresolvedRelations.length}件</p>
        <p>
          読み込み順:
          現在の順序は未観測です。変更は1.0では未対応で、強い根拠のある制約だけを表示します。
        </p>
      </details>
      {plan.status === 'READY_FOR_PREVIEW' && plan.blockers.length === 0 && (
        <>
          <div className="profile-actions">
            {plan.handoff.manualPakBatchEnable.length > 0 && (
              <button
                className="button button-secondary"
                type="button"
                onClick={() => onHandoffManualPakBatch('enable', plan.handoff.manualPakBatchEnable)}
              >
                Manual PAK {plan.handoff.manualPakBatchEnable.length}件を有効化の選択に反映
              </button>
            )}
            {plan.handoff.manualPakBatchDisable.length > 0 && (
              <button
                className="button button-secondary"
                type="button"
                onClick={() =>
                  onHandoffManualPakBatch('disable', plan.handoff.manualPakBatchDisable)
                }
              >
                Manual PAK {plan.handoff.manualPakBatchDisable.length}件を無効化の選択に反映
              </button>
            )}
          </div>
          {(plan.handoff.manualPakBatchEnable.length > 0 ||
            plan.handoff.manualPakBatchDisable.length > 0) && (
            <p className="section-description">
              反映後、「Manual PAK
              操作」でPreviewを確認し、承認してから実行してください。反映だけでは何も変更されません。
            </p>
          )}
          {plan.handoff.logicModToggles.length > 0 && (
            <p className="section-description">
              LogicMod PAK {plan.handoff.logicModToggles.length}件は「LogicMod PAK
              componentごとの操作」で1件ずつPreview → 承認して実行してください。
            </p>
          )}
        </>
      )}
    </div>
  )
}
