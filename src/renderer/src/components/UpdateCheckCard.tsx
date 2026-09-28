import { invoke } from '@tauri-apps/api/core'
import type { JSX } from 'react'
import { useState } from 'react'
import {
  parseUpdateCheck,
  updateStatusLabels,
  type UpdateCheckResult
} from '../featurePackContract.ts'

/**
 * Manual PalGuard update check. It only reports; nothing is downloaded,
 * installed, or executed. A failure never blocks the rest of PalGuard.
 */
export function UpdateCheckCard(): JSX.Element {
  const [state, setState] = useState<
    | { readonly kind: 'idle' | 'loading' }
    | { readonly kind: 'result'; readonly value: UpdateCheckResult }
    | { readonly kind: 'failure' }
  >({ kind: 'idle' })
  const [openError, setOpenError] = useState(false)

  const check = (): void => {
    setState({ kind: 'loading' })
    setOpenError(false)
    void invoke<unknown>('check_palguard_update')
      .then((raw) => setState({ kind: 'result', value: parseUpdateCheck(raw) }))
      .catch(() => setState({ kind: 'failure' }))
  }

  const open = (tag: string): void => {
    void invoke<unknown>('open_palguard_release_page', { request: { tag } }).catch(() =>
      setOpenError(true)
    )
  }

  return (
    <div className="update-check" aria-live="polite">
      <button
        className="button button-secondary"
        type="button"
        disabled={state.kind === 'loading'}
        onClick={check}
      >
        {state.kind === 'loading' ? '確認中…' : 'PalGuardの更新を確認'}
      </button>
      {state.kind === 'failure' && <span>{updateStatusLabels.CHECK_FAILED}</span>}
      {state.kind === 'result' && (
        <span>
          {updateStatusLabels[state.value.status]}（現在 v{state.value.currentVersion}
          {state.value.latestVersion !== null && ` / 公開中 v${state.value.latestVersion}`}）
          {state.value.status === 'UPDATE_AVAILABLE' &&
            state.value.releasePageAvailable &&
            state.value.latestTag !== null && (
              <>
                {' '}
                <button
                  className="button button-primary"
                  type="button"
                  onClick={() => open(state.value.latestTag ?? '')}
                >
                  公式のリリースページを開く
                </button>
              </>
            )}
        </span>
      )}
      {openError && <span>ブラウザーを開けませんでした。</span>}
      <small>自動でダウンロード・インストールはしません。</small>
    </div>
  )
}
