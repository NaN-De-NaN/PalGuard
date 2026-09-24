export interface LogicModBundleComponent {
  readonly itemId: string
  readonly relativePath: string
  readonly componentKind: string
  readonly enabledState: string
  readonly managedAuthority: string
  readonly mutationAuthority: string
}

export interface LogicModBundleCandidate {
  readonly component: LogicModBundleComponent
  readonly relationship: string
  readonly evidence: string
}

export interface LogicModBundlePlan {
  readonly status: string
  readonly anchor: LogicModBundleComponent | null
  readonly luaCandidates: readonly LogicModBundleCandidate[]
  readonly nativeCandidates: readonly LogicModBundleCandidate[]
  readonly unresolvedReasons: readonly string[]
  readonly affectedCandidateRefs: readonly string[]
  readonly applyAvailable: false
}

function record(value: unknown): Record<string, unknown> | null {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null
}

function component(value: unknown): LogicModBundleComponent | null {
  const object = record(value)
  if (object === null || typeof object.itemId !== 'string' || typeof object.relativePath !== 'string' ||
      typeof object.componentKind !== 'string' || typeof object.enabledState !== 'string' ||
      typeof object.managedAuthority !== 'string' || typeof object.mutationAuthority !== 'string') return null
  return {
    itemId: object.itemId,
    relativePath: object.relativePath,
    componentKind: object.componentKind,
    enabledState: object.enabledState,
    managedAuthority: object.managedAuthority,
    mutationAuthority: object.mutationAuthority
  }
}

function candidates(value: unknown): readonly LogicModBundleCandidate[] | null {
  if (!Array.isArray(value)) return null
  const parsed: LogicModBundleCandidate[] = []
  for (const entry of value) {
    const object = record(entry)
    const parsedComponent = object === null ? null : component(object.component)
    if (object === null || parsedComponent === null || typeof object.relationship !== 'string' || typeof object.evidence !== 'string') return null
    parsed.push({ component: parsedComponent, relationship: object.relationship, evidence: object.evidence })
  }
  return parsed
}

export function parseLogicModBundlePlan(value: unknown, expectedAnchorId: string): LogicModBundlePlan {
  const object = record(value)
  if (object === null || typeof object.status !== 'string' || object.applyAvailable !== false ||
      !Array.isArray(object.unresolvedReasons) || !object.unresolvedReasons.every((x) => typeof x === 'string') ||
      !Array.isArray(object.affectedCandidateRefs) || !object.affectedCandidateRefs.every((x) => typeof x === 'string')) {
    throw new Error('LogicMod bundle plan DTO is invalid or Apply was unexpectedly available.')
  }
  const anchor = object.anchor === null ? null : component(object.anchor)
  const luaCandidates = candidates(object.luaCandidates)
  const nativeCandidates = candidates(object.nativeCandidates)
  if ((object.anchor !== null && anchor === null) || luaCandidates === null || nativeCandidates === null ||
      (anchor !== null && anchor.itemId !== expectedAnchorId)) {
    throw new Error('LogicMod bundle plan does not match the selected PAK anchor.')
  }
  return {
    status: object.status,
    anchor,
    luaCandidates,
    nativeCandidates,
    unresolvedReasons: object.unresolvedReasons as string[],
    affectedCandidateRefs: object.affectedCandidateRefs as string[],
    applyAvailable: false
  }
}

export function logicModBundleBlockerLabel(code: string): string {
  const labels: Readonly<Record<string, string>> = {
    PAK_MANAGED_PROVENANCE_NOT_FOUND: 'このPAKのPalGuard管理 provenance を確認できません。',
    PROVENANCE_DISCOVERY_BLOCKED: 'PalGuardの管理記録を安全に確認できません。',
    INCOMPLETE_COMPANION_EVIDENCE: '検出情報が不完全なため、companion候補をすべて確認できません。',
    AMBIGUOUS_UE4SS_ROOT: 'UE4SSの配置候補が複数あり、対象を絞れません。',
    AMBIGUOUS_COMPANION_CANDIDATE: '同名companion候補が複数あり、対象を絞れません。',
    COMPANION_AUTHORITY_NOT_GRANTED: 'companionの管理権限がありません。',
    WHOLE_MOD_RELATIONSHIP_UNRESOLVED: 'companionとの所属関係を確認できません。',
    ANCHOR_NOT_FOUND_OR_NOT_DIRECT_CHILD: '対象PAKを安全に特定できません。'
  }
  return labels[code] ?? '構成を確認できない理由があります。'
}
