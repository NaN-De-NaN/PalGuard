import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import type { JSX } from 'react'
import { useState } from 'react'

type Observation = {
  readonly id: string
  readonly relativePath: string
  readonly kind: string
  readonly status: string
  readonly area: string
  readonly byteSize: number
}

type ScanResult = {
  readonly version: string
  readonly target: string
  readonly complete: boolean
  readonly observations: readonly Observation[]
  readonly diagnostics: readonly string[]
  readonly limits: {
    readonly maxObservations: number
    readonly observationsReturned: number
  }
}

type ScanViewState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'success'; readonly result: ScanResult }
  | { readonly kind: 'failure'; readonly message: string }

function errorMessage(error: unknown): string {
  if (typeof error === 'string') return error
  if (error instanceof Error) return error.message
  return 'The backend rejected the scan without a readable error.'
}

function App(): JSX.Element {
  const [state, setState] = useState<ScanViewState>({ kind: 'idle' })
  const [candidateRoot, setCandidateRoot] = useState<string | null>(null)
  const [palworldStopped, setPalworldStopped] = useState(false)
  const [steamIdle, setSteamIdle] = useState(false)

  const chooseRoot = async (): Promise<void> => {
    const selected = await open({ directory: true, multiple: false, title: 'Select the Palworld Steam client root' })
    if (typeof selected === 'string') {
      setCandidateRoot(selected)
      setState({ kind: 'idle' })
    }
  }

  const scan = async (): Promise<void> => {
    if (candidateRoot === null || !palworldStopped || !steamIdle) return
    setState({ kind: 'loading' })
    try {
      const result = await invoke<ScanResult>('scan_steam_client', {
        request: { candidateRoot }
      })
      setState({ kind: 'success', result })
    } catch (error: unknown) {
      setState({ kind: 'failure', message: errorMessage(error) })
    }
  }

  const result = state.kind === 'success' ? state.result : undefined

  return (
    <main className="scan-app" aria-labelledby="scan-title">
      <header className="scan-header">
        <div>
            <p className="scan-eyebrow">PalGuard · Tauri 2 · MVP-2</p>
          <h1 id="scan-title">Read-only Steam client scan</h1>
          <p className="scan-lede">
            Select the Palworld Steam client root for a bounded, read-only scan. PalGuard never
            writes, deletes, moves, or renames target files.
          </p>
        </div>
        <span className="scan-safety-badge">READ ONLY</span>
      </header>

      <section className="scan-card" aria-labelledby="target-title">
        <div className="scan-card-heading">
          <div>
            <p className="scan-label">Explicit user-selected root</p>
            <h2 id="target-title">Palworld Steam client</h2>
          </div>
          <code>{candidateRoot ?? 'No root selected'}</code>
        </div>
        <p className="scan-note">
          The Rust backend treats this locator as untrusted and accepts only the current supported
          Windows host, local fixed NTFS volume, and approved Pal directories.
        </p>
        <div className="scan-actions">
          <button className="scan-button scan-button-secondary" type="button" onClick={chooseRoot} disabled={state.kind === 'loading'}>
            {candidateRoot === null ? 'Choose Palworld root' : 'Change root'}
          </button>
          <button className="scan-button" type="button" disabled={state.kind === 'loading' || candidateRoot === null || !palworldStopped || !steamIdle} onClick={scan}>
          {state.kind === 'loading'
            ? 'Scanning…'
            : state.kind === 'success'
              ? 'Rescan root'
              : 'Scan read-only'}
          </button>
        </div>
        <fieldset className="scan-confirmations">
          <legend>Before scanning</legend>
          <label><input type="checkbox" checked={palworldStopped} onChange={(event) => setPalworldStopped(event.target.checked)} /> Palworld is stopped</label>
          <label><input type="checkbox" checked={steamIdle} onChange={(event) => setSteamIdle(event.target.checked)} /> Steam is not updating or installing Palworld</label>
          <small>PalGuard does not terminate processes or control Steam.</small>
        </fieldset>
      </section>

      <section className={`scan-status scan-status-${state.kind}`} aria-live="polite">
        {state.kind === 'idle' && <p>Idle — choose a root and confirm both pre-scan conditions.</p>}
        {state.kind === 'loading' && (
          <p>
            Loading — observing only direct children of Pal/Content/Paks and Pal/Binaries/Win64…
          </p>
        )}
        {state.kind === 'failure' && (
          <div>
            <strong>Scan failed</strong>
            <p>{state.message}</p>
          </div>
        )}
        {result !== undefined && (
          <div>
            <div className="scan-result-summary">
              <strong>Scan complete</strong>
              <span>{result.observations.length} bounded observations</span>
              <span>contract {result.version}</span>
            </div>
            {result.observations.length === 0 ? (
              <p>No observations were returned.</p>
            ) : (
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
            )}
            <details>
              <summary>View returned ScanResult DTO</summary>
              <pre>{JSON.stringify(result, null, 2)}</pre>
            </details>
          </div>
        )}
      </section>
    </main>
  )
}

export default App
