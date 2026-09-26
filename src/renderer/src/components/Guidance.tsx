import type { JSX } from 'react'
import { useId, useState } from 'react'
import { HELP_TOPICS, type HelpTopicId } from '../helpContent.ts'

/**
 * Small presentational helpers for beginner guidance. They only render text;
 * every safety decision stays with the backend and the existing panels.
 */

/** `?` button that expands a short explanation inline, below its row. */
export function HelpTip({
  topic,
  label = 'ヘルプ'
}: {
  readonly topic: HelpTopicId
  readonly label?: string
}): JSX.Element {
  const [open, setOpen] = useState(false)
  const panelId = useId()
  const help = HELP_TOPICS[topic]
  return (
    <>
      <button
        className="help-trigger"
        type="button"
        aria-expanded={open}
        aria-controls={panelId}
        aria-label={`「${help.title}」の説明を${open ? '閉じる' : '開く'}`}
        onClick={() => setOpen((value) => !value)}
      >
        <span aria-hidden="true">?</span>
        <span className="help-trigger-label">{open ? `閉じる（${help.title}）` : label}</span>
      </button>
      {open && (
        <div className="help-panel" id={panelId} role="note" aria-label={`${help.title}の説明`}>
          <p className="help-panel-title">{help.title}</p>
          <dl>
            <div>
              <dt>これは何？</dt>
              <dd>{help.what}</dd>
            </div>
            <div>
              <dt>いつ使う？</dt>
              <dd>{help.when}</dd>
            </div>
            <div>
              <dt>PalGuardがすること</dt>
              <dd>{help.does}</dd>
            </div>
            <div>
              <dt>PalGuardがしないこと</dt>
              <dd>{help.doesNot}</dd>
            </div>
          </dl>
          <p className="help-panel-manual">
            詳しくは同梱の利用マニュアル（docs/PALGUARD_USER_MANUAL.html）「{help.manualSection}」
          </p>
        </div>
      )}
    </>
  )
}

/**
 * Plain-language wrapper for backend blocker codes. The codes stay available
 * as technical details; the wording never claims a cause the backend did not
 * report.
 */
export function BlockerNote({
  codes
}: {
  readonly codes: readonly string[]
}): JSX.Element | null {
  if (codes.length === 0) return null
  return (
    <div className="blocker-note" role="status">
      <p>
        <span className="status-chip status-chip-blocked">
          <span aria-hidden="true">⛔</span> 停止中
        </span>{' '}
        安全に進められる根拠がそろわないため、この操作は実行できません。故障とは限りません。
      </p>
      <div className="heading-row">
        <HelpTip topic="blocked" label="停止中とは" />
      </div>
      <details className="technical-details">
        <summary>技術詳細（停止理由のコード {codes.length}件）</summary>
        <ul>
          {codes.map((code) => (
            <li key={code}>
              <code>{code}</code>
            </li>
          ))}
        </ul>
      </details>
    </div>
  )
}

type StepState = 'done' | 'current' | 'upcoming'

/** Four-step first-use path with the current step highlighted. */
export function FirstUseSteps({
  rootSelected,
  confirmed,
  scanned
}: {
  readonly rootSelected: boolean
  readonly confirmed: boolean
  readonly scanned: boolean
}): JSX.Element {
  const done = [rootSelected, confirmed, scanned, false]
  const firstOpen = done.findIndex((value) => !value)
  const steps = [
    { title: 'フォルダーを選ぶ', detail: 'Palworldが入っているフォルダー' },
    { title: 'スキャン前の確認', detail: 'Palworldを終了し、2つにチェック' },
    { title: 'スキャンする', detail: '読み取りだけ。何も変更しません' },
    { title: '結果を確認する', detail: '「次にやること」から見る' }
  ]
  return (
    <ol className="first-use-steps" aria-label="使い方の流れ">
      {steps.map((step, index) => {
        const state: StepState =
          done[index] === true ? 'done' : index === firstOpen ? 'current' : 'upcoming'
        return (
          <li
            key={step.title}
            className={`first-use-step first-use-step-${state}`}
            aria-current={state === 'current' ? 'step' : undefined}
          >
            <span className="first-use-step-mark" aria-hidden="true">
              {state === 'done' ? '✓' : index + 1}
            </span>
            <span>
              <strong>{step.title}</strong>
              <small>
                {state === 'done' ? '完了' : state === 'current' ? '今ここ · ' : ''}
                {state === 'done' ? '' : step.detail}
              </small>
            </span>
          </li>
        )
      })}
    </ol>
  )
}

const STATUS_LEGEND = [
  { tone: 'ok', icon: '✓', label: '確認済み', text: '根拠を確認できました。' },
  { tone: 'info', icon: 'i', label: '情報・読み取りのみ', text: '表示するだけで、PalGuardは変更しません。' },
  { tone: 'attention', icon: '!', label: '要確認', text: '問題の可能性があります。内容を読んでください。' },
  { tone: 'action', icon: '▶', label: '操作できる', text: 'Previewを作れます。Preview自体は何も変更しません。' },
  { tone: 'blocked', icon: '⛔', label: '停止中', text: '安全に判断できないため止めています。故障とは限りません。' },
  { tone: 'unknown', icon: '?', label: '未確認', text: '確かめられていません。「問題なし」という意味ではありません。' }
] as const

/** Collapsible legend for the status vocabulary. */
export function StatusLegend(): JSX.Element {
  return (
    <details className="status-legend">
      <summary>表示の見方（記号とラベルの意味）</summary>
      <ul>
        {STATUS_LEGEND.map((entry) => (
          <li key={entry.tone}>
            <span className={`status-chip status-chip-${entry.tone}`}>
              <span aria-hidden="true">{entry.icon}</span> {entry.label}
            </span>
            <span>{entry.text}</span>
          </li>
        ))}
        <li>
          <span className="status-chip status-chip-action">Preview</span>
          <span>「まだ変更しません」。変更内容を確認するだけです。</span>
        </li>
        <li>
          <span className="status-chip status-chip-apply">承認して実行</span>
          <span>「実際に変更します」。バックアップしてから変更し、結果を検証します。</span>
        </li>
      </ul>
    </details>
  )
}
