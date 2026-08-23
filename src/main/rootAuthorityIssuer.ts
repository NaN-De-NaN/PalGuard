import { randomUUID } from 'node:crypto'
import type { UserSuppliedPathCandidate } from '../application/detectionContext'

export const ROOT_POLICY_VERSION = 'B3-E1-v2'
export const SUPPORTED_ROOT_CLASSIFICATION = 'SUPPORTED_STEAM_CLIENT_ROOT'
export const EVIDENCE_CEILING = 'E1'
export type RootAuthorityFailureCode =
  | 'INVALID_INPUT'
  | 'UNSUPPORTED_ENVIRONMENT'
  | 'UNSAFE_PATH'
  | 'REPARSE_INVOLVEMENT'
  | 'MISSING_STRUCTURE'
  | 'CONTRADICTORY_EVIDENCE'
  | 'IDENTITY_UNAVAILABLE'
  | 'IDENTITY_DRIFT'
  | 'INCOMPLETE_OBSERVATION'
  | 'STALE_AUTHORITY'
  | 'AUTHORITY_REUSE'
  | 'ISSUER_CONTEXT_MISMATCH'
export type RootAuthorityFailure = Readonly<{
  readonly code: RootAuthorityFailureCode
  readonly detail: string
}>
export type RootAuthorityResult =
  | { readonly ok: true; readonly authority: ValidatedObservationRoot }
  | { readonly ok: false; readonly error: RootAuthorityFailure }
export type AuthorityLifecycle =
  | 'issued'
  | 'scan-claimed'
  | 'launch-reserved'
  | 'launch-consumed'
  | 'invalidated'
export type SyntheticIssuerContext = object
export type RootIdentity = Readonly<{
  readonly volumeSerialNumber: string
  readonly fileId128: string
}>
export type ReparseEvidence = 'absent' | 'known' | 'unknown'
export type ProbeState = 'absent' | 'present' | 'unknown'
export type SyntheticPathEvidence = Readonly<{
  readonly namespace: string
  readonly drive: string
  readonly components: readonly string[]
  readonly finalNameComponents: readonly string[]
  readonly finalNameAvailable: boolean
  readonly finalNameMatches: boolean
  readonly aliasSubstitution: boolean
  readonly unicodeAmbiguity: boolean
}>
export type SyntheticEnvironment = Readonly<{
  readonly windowsVersion: string
  readonly architecture: string
  readonly driveType: string
  readonly filesystem: string
  readonly namespace: string
  readonly network: boolean
  readonly caseSensitive: boolean
}>
export type SyntheticObjectEvidence = Readonly<{
  readonly locator?: string
  readonly objectKind: string
  readonly reparse: ReparseEvidence
  readonly identity: RootIdentity
  readonly volumeSerialNumber: string
  readonly epoch: string
}>
export type SyntheticChainEvidence = Readonly<{
  readonly relativePath: string
  readonly rootIdentity: RootIdentity
  readonly components: readonly SyntheticObjectEvidence[]
  readonly sameRoot: boolean
}>
export type SyntheticContradictionProbe = Readonly<{
  readonly relativePath: string
  readonly state: ProbeState
  readonly objectKind: string
  readonly reparse: ReparseEvidence
  readonly identity?: RootIdentity
  readonly volumeSerialNumber?: string
  readonly epoch?: string
}>
export type SyntheticSnapshot = Readonly<{
  readonly epoch: string
  readonly root: RootIdentity
  readonly markers: Readonly<Record<string, RootIdentity>>
}>
export type SyntheticRootObservation = Readonly<{
  readonly target: string
  readonly candidate: UserSuppliedPathCandidate
  readonly environment: SyntheticEnvironment
  readonly pathEvidence: SyntheticPathEvidence
  readonly validationEpoch: string
  readonly root: SyntheticObjectEvidence
  readonly ancestors: readonly SyntheticObjectEvidence[]
  readonly requiredChains: Readonly<{
    readonly palContentPaks: SyntheticChainEvidence
    readonly palBinariesWin64: SyntheticChainEvidence
  }>
  readonly contradictionProbes: readonly SyntheticContradictionProbe[]
  readonly initialSnapshot: SyntheticSnapshot
  readonly confirmationSnapshot: SyntheticSnapshot
  readonly evidenceLevel: string
  readonly complete: boolean
  readonly context: SyntheticIssuerContext
}>
export type ValidatedObservationRoot = Readonly<{
  readonly approvedRootId: string
  readonly target: 'steam-client'
  readonly policyVersion: typeof ROOT_POLICY_VERSION
  readonly classification: typeof SUPPORTED_ROOT_CLASSIFICATION
  readonly evidenceCeiling: typeof EVIDENCE_CEILING
  readonly rootIdentity: RootIdentity
  readonly markerIdentities: Readonly<Record<string, RootIdentity>>
  readonly steamProvenance: 'UNKNOWN'
  readonly ownership: 'UNKNOWN'
}>
type AuthorityState = {
  readonly context: SyntheticIssuerContext
  readonly canonicalLocator: string
  readonly validationEpoch: string
  readonly environment: SyntheticEnvironment
  readonly rootIdentity: RootIdentity
  readonly markerIdentities: Readonly<Record<string, RootIdentity>>
  lifecycle: AuthorityLifecycle
}
const authorityStates = new WeakMap<object, AuthorityState>()
const issuerContexts = new WeakSet<object>()
export const createSyntheticIssuerContext = (): SyntheticIssuerContext =>
  (() => {
    const context = Object.freeze({})
    issuerContexts.add(context)
    return context
  })()
const failure = (code: RootAuthorityFailureCode, detail: string): RootAuthorityResult => ({
  ok: false,
  error: Object.freeze({ code, detail })
})
const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null
const isIdentity = (value: unknown): value is RootIdentity =>
  isRecord(value) &&
  typeof value.volumeSerialNumber === 'string' &&
  typeof value.fileId128 === 'string' &&
  /^[0-9a-f]{16}$/.test(value.volumeSerialNumber) &&
  /^[0-9a-f]{32}$/.test(value.fileId128) &&
  !/^0+$/.test(value.volumeSerialNumber) &&
  !/^0+$/.test(value.fileId128)
const sameIdentity = (left: RootIdentity, right: RootIdentity): boolean =>
  left.volumeSerialNumber === right.volumeSerialNumber && left.fileId128 === right.fileId128
const frozenIdentity = (identity: RootIdentity): RootIdentity =>
  Object.freeze({ volumeSerialNumber: identity.volumeSerialNumber, fileId128: identity.fileId128 })
const isSafeDosPath = (value: string): boolean => {
  if (value.length === 0 || value.length > 256 || !/^[A-Za-z]:\\[^\\/]+(?:\\[^\\/]+)*$/.test(value))
    return false
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index)
    if (code >= 0xd800 && code <= 0xdbff) {
      if (
        index + 1 >= value.length ||
        value.charCodeAt(index + 1) < 0xdc00 ||
        value.charCodeAt(index + 1) > 0xdfff
      )
        return false
      index += 1
    } else if (code >= 0xdc00 && code <= 0xdfff) return false
  }
  return value
    .slice(3)
    .split('\\')
    .every(
      (component) =>
        component.length > 0 &&
        component.length <= 255 &&
        component !== '.' &&
        component !== '..' &&
        !/[<>"|?*]/.test(component) &&
        ![...component].some((character) => character.charCodeAt(0) < 0x20) &&
        !/[ .]$/.test(component) &&
        !/^(?:con|prn|aux|nul|clock\$|conin\$|conout\$|com[1-9]|lpt[1-9]|com[¹²³]|lpt[¹²³])(?:\..*)?$/i.test(
          component
        ) &&
        !component.includes(':')
    )
}
const validateObject = (
  object: SyntheticObjectEvidence,
  epoch: string,
  volume: string,
  detail: string
): RootAuthorityFailure | undefined => {
  if (object.objectKind !== 'directory') return { code: 'MISSING_STRUCTURE', detail }
  if (object.reparse !== 'absent') return { code: 'REPARSE_INVOLVEMENT', detail }
  if (!isIdentity(object.identity) || object.volumeSerialNumber !== volume)
    return { code: 'IDENTITY_UNAVAILABLE', detail }
  if (object.identity.volumeSerialNumber !== object.volumeSerialNumber)
    return { code: 'IDENTITY_UNAVAILABLE', detail }
  if (object.epoch !== epoch) return { code: 'IDENTITY_DRIFT', detail }
  return undefined
}
const sameMarkers = (
  left: Readonly<Record<string, RootIdentity>>,
  right: Readonly<Record<string, RootIdentity>>
): boolean => {
  const keys = Object.keys(left)
  return (
    keys.length === Object.keys(right).length &&
    keys.every(
      (key) =>
        right[key] !== undefined &&
        isIdentity(left[key]) &&
        isIdentity(right[key]) &&
        sameIdentity(left[key], right[key])
    )
  )
}
const isSyntheticObservation = (value: unknown): value is SyntheticRootObservation =>
  isRecord(value)
const isIssuerContext = (value: unknown): value is SyntheticIssuerContext =>
  isRecord(value) && issuerContexts.has(value)

export const issueValidatedObservationRoot = (
  observation: unknown,
  issuerContext: unknown
): RootAuthorityResult => {
  try {
    if (
      !isSyntheticObservation(observation) ||
      !isIssuerContext(issuerContext) ||
      observation.context !== issuerContext
    )
      return failure('ISSUER_CONTEXT_MISMATCH', 'issuer context')
    if (
      observation.target !== 'steam-client' ||
      observation.candidate.source !== 'user-approved-root'
    )
      return failure('INVALID_INPUT', 'target/source')
    if (
      typeof observation.candidate.displayValue !== 'string' ||
      !isSafeDosPath(observation.candidate.displayValue)
    )
      return failure('UNSAFE_PATH', 'candidate path')
    const env = observation.environment
    if (
      env.windowsVersion !== 'Windows 11' ||
      env.architecture !== 'x64' ||
      env.driveType !== 'local-fixed' ||
      env.filesystem !== 'NTFS' ||
      env.namespace !== 'DOS' ||
      env.network !== false ||
      env.caseSensitive !== false
    )
      return failure('UNSUPPORTED_ENVIRONMENT', 'environment tuple')
    const path = observation.pathEvidence
    const candidatePathComponents = observation.candidate.displayValue.slice(3).split('\\')
    if (
      path.namespace !== 'DOS' ||
      path.drive !== observation.candidate.displayValue.slice(0, 2).toUpperCase() ||
      path.finalNameAvailable !== true ||
      path.finalNameMatches !== true ||
      path.aliasSubstitution !== false ||
      path.unicodeAmbiguity !== false ||
      path.components.length === 0 ||
      path.components.length !== candidatePathComponents.length ||
      path.components.length !== path.finalNameComponents.length ||
      path.components.some((component, index) => component !== candidatePathComponents[index]) ||
      path.finalNameComponents.some(
        (component, index) => component.toUpperCase() !== path.components[index].toUpperCase()
      )
    )
      return failure('UNSAFE_PATH', 'final-name/path evidence')
    if (
      typeof observation.validationEpoch !== 'string' ||
      observation.validationEpoch.length === 0 ||
      observation.evidenceLevel !== 'E1' ||
      observation.complete !== true
    )
      return failure('INCOMPLETE_OBSERVATION', 'epoch/evidence completeness')
    const rootFailure = validateObject(
      observation.root,
      observation.validationEpoch,
      observation.root.volumeSerialNumber,
      'root'
    )
    if (rootFailure) return failure(rootFailure.code, rootFailure.detail)
    if (observation.root.volumeSerialNumber !== observation.root.identity.volumeSerialNumber)
      return failure('IDENTITY_UNAVAILABLE', 'root volume identity')
    const candidateParts = observation.candidate.displayValue.split('\\')
    const expectedAncestors = [candidateParts[0], ...candidateParts.slice(1, -1)]
    if (observation.ancestors.length !== expectedAncestors.length)
      return failure('MISSING_STRUCTURE', 'ancestors')
    for (let ancestorIndex = 0; ancestorIndex < observation.ancestors.length; ancestorIndex += 1) {
      const ancestor = observation.ancestors[ancestorIndex]
      if (ancestor.locator !== expectedAncestors[ancestorIndex])
        return failure('MISSING_STRUCTURE', 'ancestor locator')
      const ancestorFailure = validateObject(
        ancestor,
        observation.validationEpoch,
        observation.root.volumeSerialNumber,
        'ancestor'
      )
      if (ancestorFailure) return failure(ancestorFailure.code, ancestorFailure.detail)
    }
    const chains = [
      observation.requiredChains.palContentPaks,
      observation.requiredChains.palBinariesWin64
    ]
    const expected = ['Pal\\Content\\Paks', 'Pal\\Binaries\\Win64']
    for (let index = 0; index < chains.length; index += 1) {
      const chain = chains[index]
      if (
        chain.relativePath !== expected[index] ||
        chain.sameRoot !== true ||
        chain.components.length !== 3
      )
        return failure('MISSING_STRUCTURE', expected[index])
      if (
        !isIdentity(chain.rootIdentity) ||
        !sameIdentity(chain.rootIdentity, observation.root.identity)
      )
        return failure('IDENTITY_DRIFT', expected[index])
      for (const component of chain.components) {
        const componentFailure = validateObject(
          component,
          observation.validationEpoch,
          observation.root.volumeSerialNumber,
          expected[index]
        )
        if (componentFailure) return failure(componentFailure.code, componentFailure.detail)
      }
    }
    const probes = [
      'PalServer.exe',
      'Mods\\Workshop',
      'Mods\\ManagedMods',
      'Content\\Pal\\Binaries\\WinGDK'
    ]
    if (observation.contradictionProbes.length !== probes.length)
      return failure('INCOMPLETE_OBSERVATION', 'contradiction probes')
    for (let index = 0; index < probes.length; index += 1) {
      const probe = observation.contradictionProbes[index]
      if (
        probe.relativePath !== probes[index] ||
        probe.state !== 'absent' ||
        probe.objectKind !== 'none' ||
        probe.reparse !== 'absent' ||
        probe.epoch !== observation.validationEpoch ||
        probe.identity !== undefined ||
        probe.volumeSerialNumber !== undefined
      )
        return failure('CONTRADICTORY_EVIDENCE', probes[index])
    }
    if (
      observation.initialSnapshot.epoch !== observation.validationEpoch ||
      observation.confirmationSnapshot.epoch !== observation.validationEpoch ||
      !isIdentity(observation.initialSnapshot.root) ||
      !isIdentity(observation.confirmationSnapshot.root) ||
      !sameIdentity(observation.initialSnapshot.root, observation.confirmationSnapshot.root) ||
      !sameMarkers(observation.initialSnapshot.markers, observation.confirmationSnapshot.markers)
    )
      return failure('IDENTITY_DRIFT', 'snapshots')
    if (!sameIdentity(observation.initialSnapshot.root, observation.root.identity))
      return failure('IDENTITY_DRIFT', 'root snapshot')
    const markerNames = ['Pal\\Content\\Paks', 'Pal\\Binaries\\Win64']
    const allNames = ['Pal', 'Pal\\Content', 'Pal\\Binaries', ...markerNames]
    if (
      Object.keys(observation.initialSnapshot.markers).sort().join('|') !==
        [...allNames].sort().join('|') ||
      Object.keys(observation.confirmationSnapshot.markers).sort().join('|') !==
        [...allNames].sort().join('|')
    )
      return failure('INCOMPLETE_OBSERVATION', 'marker snapshots')
    for (const name of allNames) {
      if (
        !sameIdentity(
          observation.initialSnapshot.markers[name],
          observation.confirmationSnapshot.markers[name]
        )
      )
        return failure('IDENTITY_DRIFT', name)
    }
    if (
      !sameIdentity(observation.initialSnapshot.markers.Pal, chains[0].components[0].identity) ||
      !sameIdentity(chains[0].components[0].identity, chains[1].components[0].identity)
    )
      return failure('IDENTITY_DRIFT', 'shared Pal')
    if (
      !sameIdentity(
        observation.initialSnapshot.markers[markerNames[0]],
        chains[0].components[2].identity
      ) ||
      !sameIdentity(
        observation.initialSnapshot.markers[markerNames[1]],
        chains[1].components[2].identity
      )
    )
      return failure('IDENTITY_DRIFT', 'marker correlation')
    if (
      !sameIdentity(
        observation.initialSnapshot.markers['Pal\\Content'],
        chains[0].components[1].identity
      ) ||
      !sameIdentity(
        observation.initialSnapshot.markers['Pal\\Binaries'],
        chains[1].components[1].identity
      )
    )
      return failure('IDENTITY_DRIFT', 'marker correlation')
    const markerIdentities = Object.freeze({
      Pal: frozenIdentity(chains[0].components[0].identity),
      'Pal\\Content': frozenIdentity(chains[0].components[1].identity),
      [markerNames[0]]: frozenIdentity(chains[0].components[2].identity),
      'Pal\\Binaries': frozenIdentity(chains[1].components[1].identity),
      [markerNames[1]]: frozenIdentity(chains[1].components[2].identity)
    })
    const authority = Object.freeze({
      approvedRootId: randomUUID(),
      target: 'steam-client' as const,
      policyVersion: ROOT_POLICY_VERSION,
      classification: SUPPORTED_ROOT_CLASSIFICATION,
      evidenceCeiling: EVIDENCE_CEILING,
      rootIdentity: frozenIdentity(observation.root.identity),
      markerIdentities,
      steamProvenance: 'UNKNOWN' as const,
      ownership: 'UNKNOWN' as const
    })
    authorityStates.set(authority, {
      context: issuerContext,
      canonicalLocator: `${path.drive}\\${path.finalNameComponents.join('\\')}`,
      validationEpoch: observation.validationEpoch,
      environment: Object.freeze({ ...env }),
      rootIdentity: frozenIdentity(observation.root.identity),
      markerIdentities,
      lifecycle: 'issued'
    })
    return { ok: true, authority }
  } catch {
    return failure('INVALID_INPUT', 'malformed observation')
  }
}
const transition = (
  authority: unknown,
  context: unknown,
  expected: AuthorityLifecycle,
  next: AuthorityLifecycle
): RootAuthorityResult => {
  if (!isIssuedAuthority(authority)) return failure('STALE_AUTHORITY', 'unissued authority')
  if (!isIssuerContext(context)) return failure('ISSUER_CONTEXT_MISMATCH', 'issuer context')
  const state = authorityStates.get(authority)
  if (!state) return failure('STALE_AUTHORITY', 'unissued authority')
  if (state.context !== context) return failure('ISSUER_CONTEXT_MISMATCH', 'issuer context')
  if (state.lifecycle === 'invalidated') return failure('STALE_AUTHORITY', 'invalidated authority')
  if (state.lifecycle !== expected) return failure('AUTHORITY_REUSE', `expected ${expected}`)
  state.lifecycle = next
  return { ok: true, authority }
}
export const claimScan = (authority: unknown, context: unknown): RootAuthorityResult =>
  transition(authority, context, 'issued', 'scan-claimed')
export const reserveLaunch = (authority: unknown, context: unknown): RootAuthorityResult =>
  transition(authority, context, 'scan-claimed', 'launch-reserved')
export const consumeLaunch = (authority: unknown, context: unknown): RootAuthorityResult =>
  transition(authority, context, 'launch-reserved', 'launch-consumed')
export const invalidateAuthority = (authority: unknown, context: unknown): RootAuthorityResult => {
  if (!isIssuedAuthority(authority)) return failure('STALE_AUTHORITY', 'unissued authority')
  if (!isIssuerContext(context)) return failure('ISSUER_CONTEXT_MISMATCH', 'issuer context')
  const state = authorityStates.get(authority)
  if (!state) return failure('STALE_AUTHORITY', 'unissued authority')
  if (state.context !== context) return failure('ISSUER_CONTEXT_MISMATCH', 'issuer context')
  state.lifecycle = 'invalidated'
  return { ok: true, authority }
}
export const isIssuedAuthority = (value: unknown): value is ValidatedObservationRoot =>
  typeof value === 'object' && value !== null && authorityStates.has(value)
export const getAuthorityLifecycle = (authority: unknown): AuthorityLifecycle | undefined =>
  isIssuedAuthority(authority) ? authorityStates.get(authority)?.lifecycle : undefined
