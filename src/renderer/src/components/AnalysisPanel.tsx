import { invoke } from '@tauri-apps/api/core'
import type { JSX } from 'react'
import { useMemo, useState } from 'react'
import type { InventoryResult, RelationshipEvidence } from '../diagnosticPresenter'
import {
  comparisonLabel,
  parseProfileComparison,
  type ProfileComparison
} from '../featurePackContract.ts'
import { refsForModName, simulateLoadOrder, type WhatIfEntry } from '../loadOrderAnalysis.ts'
import { parseProfileList, type ProfileList } from '../profileContract.ts'
import {
  buildRelationshipGraph,
  evidenceClassLabels,
  type EvidenceClass,
  type RelationshipGraph
} from '../safetyAnalysis.ts'
import { parseModsTxtView, type ModsTxtView } from '../ue4ssModsTxtContract.ts'

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

type Async<T> =
  | { readonly kind: 'idle' }
  | { readonly kind: 'loading' }
  | { readonly kind: 'result'; readonly value: T }
  | { readonly kind: 'failure'; readonly message: string }

/**
 * Comparison and what-if tools. Everything here is read-only analysis of
 * the current scan and PalGuard-owned profile records; no mutation command
 * is invoked and no result grants apply authority.
 */
export function AnalysisPanel({
  candidateRoot,
  inventory
}: {
  readonly candidateRoot: string | null
  readonly inventory: InventoryResult
}): JSX.Element {
  return (
    <section className="feature-panel" aria-labelledby="analysis-title">
      <div className="section-heading">
        <div>
          <p className="section-kicker">比較 / シミュレーション</p>
          <h2 id="analysis-title">比較・依存関係・ロード順の試算</h2>
        </div>
      </div>
      <p className="section-description">
        ここでは何も変更しません。実際に変更する場合は、既存の操作画面で改めてPreview → 承認 →
        バックアップ → 実行 → 検証を行います。
      </p>
      <ProfileCompareCard candidateRoot={candidateRoot} />
      <ConflictVisualizer inventory={inventory} />
      <LoadOrderWhatIf candidateRoot={candidateRoot} inventory={inventory} />
    </section>
  )
}

function ProfileCompareCard({
  candidateRoot
}: {
  readonly candidateRoot: string | null
}): JSX.Element {
  const [profiles, setProfiles] = useState<Async<ProfileList>>({ kind: 'idle' })
  const [left, setLeft] = useState<string>('current')
  const [right, setRight] = useState<string>('')
  const [result, setResult] = useState<Async<ProfileComparison>>({ kind: 'idle' })

  const load = (): void => {
    if (candidateRoot === null) return
    setProfiles({ kind: 'loading' })
    void invoke<unknown>('list_profiles', { request: { candidateRoot } })
      .then((raw) => {
        const value = parseProfileList(raw)
        setProfiles({ kind: 'result', value })
        if (value.profiles.length > 0) setRight(value.profiles[0].profileId)
      })
      .catch((error: unknown) => setProfiles({ kind: 'failure', message: message(error) }))
  }

  const compare = (): void => {
    if (candidateRoot === null || right === '') return
    setResult({ kind: 'loading' })
    void invoke<unknown>('compare_profiles', {
      request: {
        candidateRoot,
        leftProfileId: left === 'current' ? null : left,
        rightProfileId: right
      }
    })
      .then((raw) => setResult({ kind: 'result', value: parseProfileComparison(raw) }))
      .catch((error: unknown) => setResult({ kind: 'failure', message: message(error) }))
  }

  const options = profiles.kind === 'result' ? profiles.value.profiles : []
  return (
    <div className="feature-card">
      <h3>プロファイルの比較</h3>
      <p className="feature-note">
        「現在の状態 ↔ 保存したプロファイル」または「プロファイルA ↔
        B」の違いを表示します。プロファイルは変更しません。
      </p>
      <button
        className="button button-secondary"
        type="button"
        disabled={candidateRoot === null}
        onClick={load}
      >
        プロファイルを読み込む
      </button>
      {profiles.kind === 'failure' && (
        <p className="feature-warning">読み込めませんでした: {profiles.message}</p>
      )}
      {profiles.kind === 'result' && profiles.value.status === 'BLOCKED' && (
        <p className="feature-warning">
          プロファイルの記録を安全に読めませんでした: {profiles.value.blockers.join(', ')}
        </p>
      )}
      {options.length > 0 && (
        <div className="profile-actions">
          <label>
            A:{' '}
            <select value={left} onChange={(event) => setLeft(event.target.value)}>
              <option value="current">現在の状態（再スキャン）</option>
              {options.map((profile) => (
                <option key={profile.profileId} value={profile.profileId}>
                  {profile.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            B:{' '}
            <select value={right} onChange={(event) => setRight(event.target.value)}>
              {options.map((profile) => (
                <option key={profile.profileId} value={profile.profileId}>
                  {profile.name}
                </option>
              ))}
            </select>
          </label>
          <button className="button button-secondary" type="button" onClick={compare}>
            比較する
          </button>
        </div>
      )}
      {profiles.kind === 'result' && profiles.value.status === 'OK' && options.length === 0 && (
        <p className="feature-note">保存されたプロファイルがありません。</p>
      )}
      {result.kind === 'loading' && <p className="feature-note">比較しています…</p>}
      {result.kind === 'failure' && (
        <p className="feature-warning">比較できませんでした: {result.message}</p>
      )}
      {result.kind === 'result' && (
        <div className="feature-result">
          <h4>
            A: {result.value.leftName} ↔ B: {result.value.rightName}
          </h4>
          {result.value.status === 'INCOMPLETE' && (
            <p className="feature-warning">
              スキャンが完了していないため、現在の状態は一部しか見えていない可能性があります。
            </p>
          )}
          <table className="profile-changes">
            <thead>
              <tr>
                <th>PAK</th>
                <th>A</th>
                <th>B</th>
                <th>違い</th>
                <th>注意</th>
              </tr>
            </thead>
            <tbody>
              {result.value.rows.map((row) => (
                <tr key={row.slotRef}>
                  <td>
                    <code>{row.slotRef}</code>
                    {!row.installed && <div className="feature-note">現在は導入されていません</div>}
                  </td>
                  <td>{row.leftState}</td>
                  <td>{row.rightState}</td>
                  <td>{comparisonLabel(row.classification, result.value.leftKind)}</td>
                  <td>
                    {row.conflictCandidates.length > 0 && (
                      <span className="feature-warning">
                        競合候補・未判定の関係 {row.conflictCandidates.length}件
                      </span>
                    )}
                    {row.blockers.length > 0 && <code>{row.blockers.join(', ')}</code>}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="feature-note">
            この比較から直接は変更しません。プロファイルに合わせる場合は、上の「プロファイル」画面で差分Previewを作り、既存の承認フローで実行してください。
          </p>
        </div>
      )}
    </div>
  )
}

const EDGE_STYLE: Readonly<Record<EvidenceClass, { stroke: string; dash: string }>> = {
  confirmed: { stroke: '#8dd8b1', dash: '' },
  candidate: { stroke: '#f0c56e', dash: '6 4' },
  unresolved: { stroke: '#b9cafa', dash: '2 4' },
  missing: { stroke: '#f0b1b3', dash: '10 3 2 3' }
}
const MAX_SVG_NODES = 40

function GraphSvg({ graph }: { readonly graph: RelationshipGraph }): JSX.Element | null {
  if (graph.nodes.length === 0 || graph.nodes.length > MAX_SVG_NODES) return null
  const size = 520
  const center = size / 2
  const radius = graph.nodes.length === 1 ? 0 : center - 90
  const position = new Map(
    graph.nodes.map((node, index) => {
      const angle = (2 * Math.PI * index) / graph.nodes.length - Math.PI / 2
      return [
        node.ref,
        { x: center + radius * Math.cos(angle), y: center + radius * Math.sin(angle) }
      ]
    })
  )
  return (
    <svg
      className="graph-svg"
      viewBox={`0 0 ${size} ${size}`}
      role="img"
      aria-label="依存・競合の関係図"
    >
      <defs>
        <marker
          id="graph-arrow"
          viewBox="0 0 10 10"
          refX="9"
          refY="5"
          markerWidth="7"
          markerHeight="7"
          orient="auto"
        >
          <path d="M0,0 L10,5 L0,10 z" fill="#8fb3c9" />
        </marker>
      </defs>
      {graph.edges.map((edge, index) => {
        const from = position.get(edge.from)
        const to = position.get(edge.to)
        if (from === undefined || to === undefined) return null
        const style = EDGE_STYLE[edge.evidenceClass]
        return (
          <g key={`${edge.relationship.id}-${index}`}>
            <line
              x1={from.x}
              y1={from.y}
              x2={to.x}
              y2={to.y}
              stroke={style.stroke}
              strokeWidth={2}
              strokeDasharray={style.dash}
              markerEnd="url(#graph-arrow)"
            />
            <text
              x={(from.x + to.x) / 2}
              y={(from.y + to.y) / 2 - 4}
              fill={style.stroke}
              fontSize="10"
              textAnchor="middle"
            >
              {edge.label}
            </text>
          </g>
        )
      })}
      {graph.nodes.map((node) => {
        const point = position.get(node.ref)
        if (point === undefined) return null
        return (
          <g key={node.ref}>
            <circle
              cx={point.x}
              cy={point.y}
              r={7}
              fill={node.observed ? '#67c3e6' : '#0a1727'}
              stroke="#67c3e6"
              strokeWidth={2}
            />
            <text x={point.x} y={point.y + 20} fill="#d8e5ef" fontSize="10" textAnchor="middle">
              {node.label.length > 28 ? node.label.slice(0, 27) + '…' : node.label}
              {node.observed ? '' : '（未観測）'}
            </text>
          </g>
        )
      })}
    </svg>
  )
}

function ConflictVisualizer({ inventory }: { readonly inventory: InventoryResult }): JSX.Element {
  const graph = useMemo(() => buildRelationshipGraph(inventory), [inventory])
  return (
    <div className="feature-card">
      <h3>依存・競合の関係図</h3>
      <p className="feature-note">
        スキャンで見つかった関係の根拠を図にします。「候補」は競合と断定したものではなく、どちらを優先するかも自動では決めません。
      </p>
      {!graph.evidenceComplete && (
        <p className="feature-warning">
          スキャンが完了していないため、関係の一部が見えていない可能性があります。
        </p>
      )}
      {graph.noEvidence ? (
        <p className="feature-note">
          関係の根拠は観測されていません。これは「競合がない」ことを意味しません（PalGuardが根拠を見つけられなかっただけです）。
        </p>
      ) : (
        <>
          <ul className="graph-legend">
            {(Object.keys(EDGE_STYLE) as EvidenceClass[]).map((key) => (
              <li key={key} className={`graph-edge-${key}`}>
                {key === 'confirmed'
                  ? '実線'
                  : key === 'candidate'
                    ? '破線'
                    : key === 'unresolved'
                      ? '点線'
                      : '一点鎖線'}
                : {evidenceClassLabels[key]}
              </li>
            ))}
          </ul>
          <GraphSvg graph={graph} />
          {graph.nodes.length > MAX_SVG_NODES && (
            <p className="feature-note">項目が多いため図は省略し、一覧だけを表示します。</p>
          )}
          <ul className="profile-reasons">
            {graph.edges.map((edge, index) => (
              <li
                key={`${edge.relationship.id}-${index}`}
                className={`graph-edge-${edge.evidenceClass}`}
              >
                <code>{edge.from}</code> — {edge.label}（{evidenceClassLabels[edge.evidenceClass]}
                ）→ <code>{edge.to}</code>
                <RawEvidence relationship={edge.relationship} />
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  )
}

function RawEvidence({
  relationship
}: {
  readonly relationship: RelationshipEvidence
}): JSX.Element {
  return (
    <details className="feature-technical">
      <summary>根拠（raw evidence）</summary>
      <pre className="feature-raw">{JSON.stringify(relationship, null, 2)}</pre>
    </details>
  )
}

function LoadOrderWhatIf({
  candidateRoot,
  inventory
}: {
  readonly candidateRoot: string | null
  readonly inventory: InventoryResult
}): JSX.Element {
  const [view, setView] = useState<Async<ModsTxtView>>({ kind: 'idle' })
  const [order, setOrder] = useState<readonly string[]>([])

  const load = (): void => {
    if (candidateRoot === null) return
    setView({ kind: 'loading' })
    void invoke<unknown>('read_ue4ss_mods_txt', { request: { candidateRoot } })
      .then((raw) => {
        const value = parseModsTxtView(raw)
        setView({ kind: 'result', value })
        setOrder(value.entries.filter((entry) => entry.kind === 'mod').map((entry) => entry.name))
      })
      .catch((error: unknown) => setView({ kind: 'failure', message: message(error) }))
  }

  const move = (index: number, delta: number): void => {
    const target = index + delta
    if (target < 0 || target >= order.length) return
    const next = [...order]
    const [entry] = next.splice(index, 1)
    next.splice(target, 0, entry)
    setOrder(next)
  }

  const entries: WhatIfEntry[] = order.map((name) => ({
    key: name,
    refs: refsForModName(inventory, name)
  }))
  const simulation = simulateLoadOrder(inventory, entries)
  const original =
    view.kind === 'result'
      ? view.value.entries.filter((entry) => entry.kind === 'mod').map((entry) => entry.name)
      : []
  const changed = order.some((name, index) => original[index] !== name)

  return (
    <div className="feature-card">
      <h3>ロード順の試算（What-if）</h3>
      <p className="feature-note">
        UE4SSの mods.txt
        の並びを画面上だけで入れ替え、既知の順序の制約に反しないかを確認します。mods.txt
        は書き換えません。
      </p>
      <button
        className="button button-secondary"
        type="button"
        disabled={candidateRoot === null}
        onClick={load}
      >
        現在の並びを読み込む
      </button>
      {view.kind === 'failure' && (
        <p className="feature-warning">読み込めませんでした: {view.message}</p>
      )}
      {view.kind === 'result' && view.value.status === 'BLOCKED' && (
        <p className="feature-warning">
          mods.txt の並びを信頼できる形で読めないため、読み込んだ範囲だけで試算します（
          {view.value.blockers.join(', ')}）。
        </p>
      )}
      {view.kind === 'result' && order.length === 0 && (
        <p className="feature-note">並べ替えられるMODがありません。</p>
      )}
      {order.length > 0 && (
        <>
          <ol className="whatif-list">
            {order.map((name, index) => (
              <li key={name}>
                <span>{name}</span>
                <button
                  className="button button-secondary"
                  type="button"
                  disabled={index === 0}
                  onClick={() => move(index, -1)}
                  aria-label={`${name}を上へ`}
                >
                  ↑
                </button>
                <button
                  className="button button-secondary"
                  type="button"
                  disabled={index === order.length - 1}
                  onClick={() => move(index, 1)}
                  aria-label={`${name}を下へ`}
                >
                  ↓
                </button>
              </li>
            ))}
          </ol>
          <div className="feature-result">
            <p>
              既知の順序制約: {simulation.hardConstraintCount}件 · 満たしている:{' '}
              {simulation.satisfied.length}件 · 違反: {simulation.violations.length}件 ·
              この並びでは判定できない: {simulation.notEvaluated.length}件
            </p>
            {simulation.cycle && (
              <p className="feature-warning">制約が循環しているため、正しい順序を示せません。</p>
            )}
            {simulation.violations.map((constraint) => (
              <p key={constraint.id} className="feature-warning">
                違反: <code>{constraint.beforeRef}</code> は <code>{constraint.afterRef}</code>{' '}
                より先に必要です。
              </p>
            ))}
            {simulation.hardConstraintCount === 0 && (
              <p className="feature-note">
                順序の根拠は見つかっていません。どの並びが正しいかはPalGuardには分かりません（「問題ない」という意味ではありません）。
              </p>
            )}
            {simulation.multipleValidOrders && simulation.hardConstraintCount > 0 && (
              <p className="feature-note">
                制約を満たす並びは複数あり得ます。この並びが唯一の正解というわけではありません。
              </p>
            )}
            {simulation.unresolvedRelationshipIds.length > 0 && (
              <p className="feature-note">
                未判定の関係 {simulation.unresolvedRelationshipIds.length}件は判定に使っていません。
              </p>
            )}
            <p className="feature-note">
              {changed ? 'この並びは試算のみです。' : ''}
              実際に並びを変える場合は「UE4SS
              mods.txt」の画面で改めてPreviewを作り、承認してください。
            </p>
          </div>
        </>
      )}
    </div>
  )
}
