import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import type { JSX } from 'react'
import { useState } from 'react'
import {
  parseServerReport,
  parseServerTogglePreview,
  serverLabel,
  type ServerReport,
  type ServerTogglePreview
} from '../dedicatedServerContract.ts'
import { parseConfigEditResult, type ConfigEditResult } from '../ue4ssModsTxtContract.ts'
import { HelpTip } from './Guidance.tsx'

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

function Codes({ codes }: { readonly codes: readonly string[] }): JSX.Element | null {
  if (codes.length === 0) return null
  return (
    <ul className="profile-reasons">
      {codes.map((code) => (
        <li key={code}>
          {serverLabel(code)}{' '}
          <details>
            <summary>技術詳細</summary>
            <code>{code}</code>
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
 * Windows専用サーバー。公式ガイドどおりMods\PalModSettings.iniのActiveModListだけを
 * Preview → 承認 → バックアップ → 変更 → 検証します。サーバーの起動・停止、Workshop
 * ソースや展開済みファイルの削除、セーブデータへのアクセスは行いません。
 */
export function DedicatedServerPanel(): JSX.Element {
  const [root, setRoot] = useState<string | null>(null)
  const [report, setReport] = useState<Async<ServerReport>>({ kind: 'idle' })
  const [preview, setPreview] = useState<Async<ServerTogglePreview>>({ kind: 'idle' })
  const [result, setResult] = useState<ConfigEditResult | null>(null)

  const scan = (serverRoot: string): void => {
    setReport({ kind: 'loading' })
    setPreview({ kind: 'idle' })
    void invoke<unknown>('scan_dedicated_server', { request: { serverRoot } })
      .then((raw) => setReport({ kind: 'result', value: parseServerReport(raw) }))
      .catch((error: unknown) =>
        setReport({ kind: 'failure', message: serverLabel(message(error)) })
      )
  }

  const prepare = (packageName: string, action: 'enable' | 'disable'): void => {
    if (root === null) return
    setPreview({ kind: 'loading' })
    setResult(null)
    void invoke<unknown>('prepare_server_mod_toggle', {
      request: { serverRoot: root, packageName, action }
    })
      .then((raw) => setPreview({ kind: 'result', value: parseServerTogglePreview(raw) }))
      .catch((error: unknown) =>
        setPreview({ kind: 'failure', message: serverLabel(message(error)) })
      )
  }

  return (
    <section className="target-card" aria-labelledby="server-title">
      <div className="target-card-heading">
        <div>
          <p className="section-kicker">対象</p>
          <div className="heading-row">
            <h2 id="server-title">Palworld 専用サーバー（Windows）</h2>
            <HelpTip topic="dedicatedServer" label="専用サーバーとは" />
            <HelpTip topic="activeModList" label="ActiveModListとは" />
          </div>
        </div>
        <span className={`connection-dot ${root === null ? 'connection-dot-muted' : ''}`}>
          {root === null ? '未選択' : '選択済み'}
        </span>
      </div>
      <div className="target-path" aria-label="選択中のサーバーフォルダー">
        <code>{root ?? 'PalServer.exe があるフォルダーを選択してください'}</code>
      </div>
      <p className="target-note">
        自分で専用サーバーを運用している人向けです。使っていない場合は上の「Steamクライアント」に戻ってください。
        Linux版の専用サーバーは公式にMOD対応していないため対象外です。変更後はサーバーの再起動が必要です（PalGuardは再起動しません）。
      </p>
      <div className="scan-actions">
        <button
          className="button button-secondary"
          type="button"
          onClick={() => {
            void open({
              directory: true,
              multiple: false,
              title: 'PalServer.exe があるフォルダーを選択'
            }).then((selected) => {
              if (typeof selected === 'string' && selected.length > 0) {
                setRoot(selected)
                scan(selected)
              }
            })
          }}
        >
          サーバーフォルダーを選択
        </button>
        <button
          className="button button-secondary"
          type="button"
          disabled={root === null || report.kind === 'loading'}
          onClick={() => {
            if (root !== null) scan(root)
          }}
        >
          再スキャン
        </button>
      </div>
      {report.kind === 'loading' && <p>サーバーのMOD設定を読み取っています…</p>}
      {report.kind === 'failure' && <p>確認できません: {report.message}</p>}
      {report.kind === 'result' && (
        <div className="profile-plan">
          <p>
            PalModSettings.ini: {report.value.settingsPresent ? 'あり' : 'なし'} · MOD全体:{' '}
            {report.value.settings?.globalEnable?.toLowerCase() === 'true'
              ? '有効'
              : '無効または未設定'}{' '}
            · Workshopの場所: <code>{report.value.workshopSource ?? '不明'}</code>
          </p>
          <p>
            展開済みLogicMods: {report.value.logicModFiles}件 · ~WorkshopMods:{' '}
            {report.value.workshopPakEntries}件 · 公式UE4SS:{' '}
            {report.value.officialUe4ssPresent ? 'あり' : 'なし'}
          </p>
          <Codes codes={[...report.value.blockers, ...report.value.diagnostics]} />
          {report.value.activeWithoutPackage.length > 0 && (
            <p>
              ActiveModListにあるがパッケージが見つからない:{' '}
              {report.value.activeWithoutPackage.map((name) => (
                <code key={name}>{name} </code>
              ))}
              （「無効化」で一覧から外せます）
            </p>
          )}
          <table className="profile-changes">
            <thead>
              <tr>
                <th>MOD</th>
                <th>状態</th>
                <th>サーバー対応</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {report.value.packages.map((serverPackage) => (
                <tr key={serverPackage.folderName}>
                  <td>
                    {serverPackage.modName ?? serverPackage.packageName ?? serverPackage.folderName}
                    <br />
                    <code>{serverPackage.packageName ?? serverPackage.folderName}</code>
                  </td>
                  <td>
                    {serverPackage.active ? '有効（ActiveModList）' : '無効'}
                    <Codes codes={serverPackage.states} />
                  </td>
                  <td>{serverPackage.serverRule ? 'あり（IsServer）' : 'なし'}</td>
                  <td>
                    {serverPackage.packageName !== null &&
                    serverPackage.toggle === 'ACTIVE_MOD_LIST_PREVIEW' ? (
                      <button
                        className="button button-secondary button-preview"
                        type="button"
                        onClick={() =>
                          prepare(
                            serverPackage.packageName ?? '',
                            serverPackage.active ? 'disable' : 'enable'
                          )
                        }
                      >
                        {serverPackage.active ? '無効化 Preview' : '有効化 Preview'}
                      </button>
                    ) : (
                      <span className="muted-note">利用できません（安全に変更できる条件を満たしていません）</span>
                    )}
                  </td>
                </tr>
              ))}
              {report.value.activeWithoutPackage.map((name) => (
                <tr key={'missing:' + name}>
                  <td>
                    <code>{name}</code>
                  </td>
                  <td>有効（パッケージ未確認）</td>
                  <td>不明</td>
                  <td>
                    <button
                      className="button button-secondary button-preview"
                      type="button"
                      onClick={() => prepare(name, 'disable')}
                    >
                      無効化 Preview
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          <details>
            <summary>PalGuardが行わないこと</summary>
            <p>
              サーバーの起動・停止・再起動、起動オプションの変更、Workshopソースや展開済みファイル・残留ファイルの削除、InstallRuleの実行、ActiveModListの並べ替え、セーブデータへのアクセス。
            </p>
          </details>
        </div>
      )}
      {preview.kind === 'loading' && <p>最新の設定を確認しています…</p>}
      {preview.kind === 'failure' && <p>Previewできません: {preview.message}</p>}
      {preview.kind === 'result' && (
        <div className="profile-plan" aria-live="polite">
          <p>
            {preview.value.packageName}: {preview.value.action === 'enable' ? '有効化' : '無効化'} ·{' '}
            {preview.value.status === 'READY'
              ? '実行できます'
              : preview.value.status === 'NO_CHANGE'
                ? '変更はありません'
                : '実行できません'}
          </p>
          <Codes codes={preview.value.blockers} />
          {preview.value.status === 'READY' && (
            <>
              <p>
                変更内容（{preview.value.settingsRef}）: <code>{preview.value.lineChange}</code>
              </p>
              <p>
                バックアップ対象: {preview.value.backupTargets.join(', ')} · Workshopソースの削除:
                行いません
              </p>
              <button
                className="button button-primary button-apply"
                type="button"
                onClick={() => {
                  const approvalDigest = preview.value.approvalDigest
                  const { packageName, action } = preview.value
                  setPreview({ kind: 'loading' })
                  void invoke<unknown>('execute_server_mod_toggle', {
                    request: { serverRoot: root, packageName, action, approvalDigest }
                  })
                    .then((raw) => {
                      setResult(parseConfigEditResult(raw))
                      setPreview({ kind: 'idle' })
                      if (root !== null) scan(root)
                    })
                    .catch((error: unknown) =>
                      setPreview({ kind: 'failure', message: serverLabel(message(error)) })
                    )
                }}
              >
                承認して変更する（サーバーは停止しておいてください）
              </button>
            </>
          )}
        </div>
      )}
      {result !== null && (
        <div className="profile-plan" aria-live="polite">
          <p>
            {result.status === 'COMMITTED'
              ? '変更しました。サーバーを再起動すると反映されます。'
              : '変更できませんでした。'}
          </p>
          <Codes codes={result.blockers} />
        </div>
      )}
    </section>
  )
}
