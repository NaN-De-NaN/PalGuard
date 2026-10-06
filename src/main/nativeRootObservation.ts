import {
  createSyntheticIssuerContext,
  type SyntheticIssuerContext,
  type SyntheticRootObservation,
  type SyntheticObjectEvidence,
  type SyntheticChainEvidence,
  type SyntheticContradictionProbe,
  type SyntheticSnapshot
} from './rootAuthorityIssuer.ts'
import { normalizeNativeHostTuple, type NativeHostTuple } from './nativeHostTuple.ts'
import type { UserSuppliedPathCandidate } from '../application/detectionContext'

export const NATIVE_ROOT_OBSERVATION_OPERATION = 'observe-windows-root' as const
const MAX_RESPONSE_BYTES = 1024 * 1024
const REQUEST_ID_PATTERN = /^[A-Za-z0-9._:-]{1,128}$/

export type NativeRootObservationFailureCode =
  | 'MALFORMED_RESPONSE'
  | 'RESPONSE_LIMIT_EXCEEDED'
  | 'RESPONSE_CORRELATION_FAILED'
  | 'HOST_TUPLE_UNSUPPORTED'
  | 'NATIVE_OBSERVATION_FAILED'
  | 'INVALID_CANDIDATE'
  | 'NATIVE_ERROR'
  | NativeRootObservationNativeErrorCode
export type NativeRootObservationNativeErrorCode =
  | 'INVALID_REQUEST'
  | 'REQUEST_TOO_LARGE'
  | 'UNSUPPORTED_PROTOCOL'
  | 'UNSUPPORTED_OPERATION'
  | 'NATIVE_OBSERVATION_FAILED'
  | 'RESPONSE_LIMIT_EXCEEDED'
  | 'INTERNAL_PROTOCOL_ERROR'
  | 'HOST_TUPLE_UNSUPPORTED'
  | 'REQUIRED_OBJECT_MISSING'
  | 'WRONG_OBJECT_KIND'
  | 'REPARSE_REJECTED'
  | 'UNSUPPORTED_FILESYSTEM'
  | 'UNSUPPORTED_VOLUME_TYPE'
  | 'CASE_SENSITIVE_STATE_REJECTED'
  | 'CASE_SENSITIVE_STATE_UNKNOWN'
  | 'IDENTITY_MISMATCH'
  | 'VOLUME_MISMATCH'
  | 'FINAL_NAME_CORRELATION_FAILED'
  | 'CONTRADICTION_PRESENT'
  | 'CONTRADICTION_QUERY_FAILED'
  | 'INITIAL_CONFIRMATION_DRIFT'
  | 'FIXTURE_CONTEXT_INVALID'
  | 'NATIVE_API_FAILURE'
  | 'NATIVE_VERSION_API_FAILED'
  | 'NATIVE_ARCHITECTURE_API_FAILED'
export type NativeRootObservationResult =
  | {
      readonly ok: true
      readonly observation: SyntheticRootObservation
      readonly context: SyntheticIssuerContext
      readonly host: NativeHostTuple
    }
  | {
      readonly ok: false
      readonly error: Readonly<{
        readonly code: NativeRootObservationFailureCode
        readonly detail: string
      }>
    }

type RecordValue = Record<string, unknown>
const isRecord = (value: unknown): value is RecordValue =>
  typeof value === 'object' && value !== null && !Array.isArray(value)
const exact = (value: RecordValue, keys: readonly string[]): boolean => {
  const actual = Object.keys(value).sort()
  const expected = [...keys].sort()
  return actual.length === expected.length && actual.every((key, index) => key === expected[index])
}
const failure = (
  code: NativeRootObservationFailureCode,
  detail: string
): NativeRootObservationResult => ({ ok: false, error: Object.freeze({ code, detail }) })
const identity = (
  value: unknown
): value is { readonly volumeSerialNumber: string; readonly fileId128: string } =>
  isRecord(value) &&
  exact(value, ['volumeSerialNumber', 'fileId128']) &&
  /^[0-9a-f]{16}$/.test(String(value.volumeSerialNumber)) &&
  /^[0-9a-f]{32}$/.test(String(value.fileId128)) &&
  !/^0+$/.test(String(value.volumeSerialNumber)) &&
  !/^0+$/.test(String(value.fileId128))
const safeString = (value: unknown, max = 256): value is string =>
  typeof value === 'string' && value.length > 0 && value.length <= max
const uint32 = (value: unknown): value is number =>
  typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= 0xffffffff
const sameIdentity = (
  left: { readonly volumeSerialNumber: string; readonly fileId128: string },
  right: { readonly volumeSerialNumber: string; readonly fileId128: string }
): boolean =>
  left.volumeSerialNumber === right.volumeSerialNumber && left.fileId128 === right.fileId128
const NATIVE_ERROR_CODES: ReadonlySet<NativeRootObservationNativeErrorCode> = new Set([
  'INVALID_REQUEST',
  'REQUEST_TOO_LARGE',
  'UNSUPPORTED_PROTOCOL',
  'UNSUPPORTED_OPERATION',
  'NATIVE_OBSERVATION_FAILED',
  'RESPONSE_LIMIT_EXCEEDED',
  'INTERNAL_PROTOCOL_ERROR',
  'HOST_TUPLE_UNSUPPORTED',
  'REQUIRED_OBJECT_MISSING',
  'WRONG_OBJECT_KIND',
  'REPARSE_REJECTED',
  'UNSUPPORTED_FILESYSTEM',
  'UNSUPPORTED_VOLUME_TYPE',
  'CASE_SENSITIVE_STATE_REJECTED',
  'CASE_SENSITIVE_STATE_UNKNOWN',
  'IDENTITY_MISMATCH',
  'VOLUME_MISMATCH',
  'FINAL_NAME_CORRELATION_FAILED',
  'CONTRADICTION_PRESENT',
  'CONTRADICTION_QUERY_FAILED',
  'INITIAL_CONFIRMATION_DRIFT',
  'FIXTURE_CONTEXT_INVALID',
  'NATIVE_API_FAILURE',
  'NATIVE_VERSION_API_FAILED',
  'NATIVE_ARCHITECTURE_API_FAILED'
])
const isNativeErrorCode = (value: unknown): value is NativeRootObservationNativeErrorCode =>
  typeof value === 'string' && NATIVE_ERROR_CODES.has(value as NativeRootObservationNativeErrorCode)

const parseJson = (
  input: string | Uint8Array
): NativeRootObservationResult | { readonly value: RecordValue } => {
  try {
    const text =
      typeof input === 'string' ? input : new TextDecoder('utf-8', { fatal: true }).decode(input)
    if (new TextEncoder().encode(text).byteLength > MAX_RESPONSE_BYTES)
      return failure('RESPONSE_LIMIT_EXCEEDED', 'response byte limit')
    if (text.trim() !== text) return failure('MALFORMED_RESPONSE', 'response framing')
    const value: unknown = JSON.parse(text)
    if (!isRecord(value) || JSON.stringify(value) !== text)
      return failure('MALFORMED_RESPONSE', 'canonical JSON')
    return { value }
  } catch {
    return failure('MALFORMED_RESPONSE', 'invalid UTF-8 or JSON')
  }
}

const mapObject = (value: unknown, epoch: string): SyntheticObjectEvidence | undefined => {
  if (
    !isRecord(value) ||
    !exact(value, [
      'locator',
      'objectKind',
      'reparse',
      'fileAttributes',
      'reparseTag',
      'identity',
      'volumeSerialNumber',
      'epoch'
    ]) ||
    !safeString(value.locator) ||
    value.objectKind !== 'directory' ||
    value.reparse !== 'absent' ||
    !uint32(value.fileAttributes) ||
    (value.fileAttributes & 16) !== 16 ||
    (value.fileAttributes & 0x400) !== 0 ||
    !uint32(value.reparseTag) ||
    value.reparseTag !== 0 ||
    !identity(value.identity) ||
    value.volumeSerialNumber !== value.identity.volumeSerialNumber ||
    value.epoch !== epoch
  )
    return undefined
  return {
    locator: value.locator,
    objectKind: 'directory',
    reparse: 'absent',
    identity: value.identity,
    volumeSerialNumber: value.volumeSerialNumber,
    epoch
  }
}
const mapSnapshot = (value: unknown): SyntheticSnapshot | undefined => {
  if (
    !isRecord(value) ||
    !exact(value, ['epoch', 'root', 'markers']) ||
    !safeString(value.epoch) ||
    !identity(value.root) ||
    !isRecord(value.markers)
  )
    return undefined
  const expected = [
    'Pal',
    'Pal\\Content',
    'Pal\\Content\\Paks',
    'Pal\\Binaries',
    'Pal\\Binaries\\Win64'
  ]
  const markers = value.markers
  if (!exact(markers, expected) || expected.some((key) => !identity(markers[key]))) return undefined
  return {
    epoch: value.epoch,
    root: value.root,
    markers: markers as Readonly<
      Record<string, { readonly volumeSerialNumber: string; readonly fileId128: string }>
    >
  }
}

export const parseNativeRootObservationResponse = (
  input: string | Uint8Array,
  expectedRequestId: string,
  expectedCandidate: UserSuppliedPathCandidate
): NativeRootObservationResult => {
  if (
    !REQUEST_ID_PATTERN.test(expectedRequestId) ||
    !isRecord(expectedCandidate) ||
    expectedCandidate.source !== 'user-approved-root' ||
    !safeString(expectedCandidate.displayValue, 256)
  )
    return failure('INVALID_CANDIDATE', 'candidate')
  const parsed = parseJson(input)
  if (!('value' in parsed)) return parsed
  const raw = parsed.value
  if (raw.status === 'error' || 'error' in raw) {
    if (
      !exact(raw, ['protocolVersion', 'requestId', 'operation', 'status', 'complete', 'error']) ||
      raw.protocolVersion !== 1 ||
      raw.requestId !== expectedRequestId ||
      raw.operation !== NATIVE_ROOT_OBSERVATION_OPERATION ||
      raw.status !== 'error' ||
      raw.complete !== false ||
      !isRecord(raw.error) ||
      !exact(raw.error, ['code'])
    )
      return failure('RESPONSE_CORRELATION_FAILED', 'error protocol shape')
    if (!isNativeErrorCode(raw.error.code))
      return failure('NATIVE_ERROR', 'unknown native error code')
    return failure(raw.error.code, 'native error')
  }
  if (
    !exact(raw, [
      'protocolVersion',
      'requestId',
      'operation',
      'status',
      'complete',
      'host',
      'rootLocator',
      'environment',
      'pathEvidence',
      'root',
      'ancestors',
      'requiredChains',
      'contradictionProbes',
      'initialSnapshot',
      'confirmationSnapshot',
      'evidenceLevel'
    ]) ||
    raw.protocolVersion !== 1 ||
    raw.requestId !== expectedRequestId ||
    raw.operation !== NATIVE_ROOT_OBSERVATION_OPERATION ||
    raw.status !== 'ok' ||
    raw.complete !== true ||
    raw.evidenceLevel !== 'E1' ||
    !isRecord(raw.host) ||
    !isRecord(raw.environment) ||
    !isRecord(raw.pathEvidence) ||
    !isRecord(raw.requiredChains)
  )
    return failure('RESPONSE_CORRELATION_FAILED', 'protocol shape')
  const nativeHost = raw.host
  const tuple = normalizeNativeHostTuple(nativeHost)
  if (!tuple.ok) return failure('HOST_TUPLE_UNSUPPORTED', 'invalid host tuple')
  if (
    tuple.classification !== 'WINDOWS_11_FAMILY_WORKSTATION_AMD64_CANDIDATE' ||
    tuple.tuple.majorVersion !== 10 ||
    tuple.tuple.minorVersion !== 0 ||
    tuple.tuple.buildNumber !== 26300 ||
    tuple.tuple.productType !== 'workstation' ||
    tuple.tuple.nativeMachine !== 'amd64'
  )
    return failure('HOST_TUPLE_UNSUPPORTED', 'exact B5 host tuple')
  if (
    !safeString(raw.rootLocator) ||
    raw.rootLocator.toUpperCase() !== expectedCandidate.displayValue.toUpperCase()
  )
    return failure('RESPONSE_CORRELATION_FAILED', 'root locator')
  const env = raw.environment
  if (
    !exact(env, [
      'windowsVersion',
      'architecture',
      'driveType',
      'filesystem',
      'namespace',
      'network',
      'caseSensitive'
    ]) ||
    env.windowsVersion !== 'Windows 11' ||
    env.architecture !== 'x64' ||
    env.driveType !== 'local-fixed' ||
    env.filesystem !== 'NTFS' ||
    env.namespace !== 'DOS' ||
    env.network !== false ||
    env.caseSensitive !== false
  )
    return failure('NATIVE_OBSERVATION_FAILED', 'environment')
  const candidateParts = expectedCandidate.displayValue.split('\\')
  const path = raw.pathEvidence
  const samePathComponents = (value: unknown): value is string[] =>
    Array.isArray(value) &&
    value.length === candidateParts.length - 1 &&
    value.every(
      (component, index) =>
        safeString(component, 255) &&
        component.toUpperCase() === candidateParts[index + 1].toUpperCase()
    )
  if (
    !exact(path, [
      'namespace',
      'drive',
      'components',
      'finalNameComponents',
      'finalNameAvailable',
      'finalNameMatches',
      'aliasSubstitution',
      'unicodeAmbiguity'
    ]) ||
    path.namespace !== 'DOS' ||
    path.drive !== expectedCandidate.displayValue.slice(0, 2).toUpperCase() ||
    !samePathComponents(path.components) ||
    !samePathComponents(path.finalNameComponents) ||
    path.finalNameAvailable !== true ||
    path.finalNameMatches !== true ||
    path.aliasSubstitution !== false ||
    path.unicodeAmbiguity !== false
  )
    return failure('NATIVE_OBSERVATION_FAILED', 'path evidence')
  const epoch =
    isRecord(raw.initialSnapshot) && safeString(raw.initialSnapshot.epoch)
      ? raw.initialSnapshot.epoch
      : ''
  const root = mapObject(raw.root, epoch)
  const ancestorsRaw = Array.isArray(raw.ancestors) ? raw.ancestors : []
  const mappedAncestors = ancestorsRaw.map((value) => mapObject(value, epoch))
  if (
    !root ||
    !epoch ||
    mappedAncestors.some((value): value is undefined => value === undefined) ||
    mappedAncestors.length !== candidateParts.length - 1
  )
    return failure('NATIVE_OBSERVATION_FAILED', 'root/ancestor evidence')
  const ancestors = mappedAncestors as SyntheticObjectEvidence[]
  const chain = (value: unknown, expectedPath: string): SyntheticChainEvidence | undefined => {
    if (
      !isRecord(value) ||
      !exact(value, ['relativePath', 'rootIdentity', 'sameRoot', 'components']) ||
      value.relativePath !== expectedPath ||
      value.sameRoot !== true ||
      !identity(value.rootIdentity) ||
      !Array.isArray(value.components) ||
      value.components.length !== 3
    )
      return undefined
    const components = value.components.map((entry) => mapObject(entry, epoch))
    if (components.some((entry): entry is undefined => entry === undefined)) return undefined
    return {
      relativePath: expectedPath,
      rootIdentity: value.rootIdentity,
      sameRoot: true,
      components: components as SyntheticObjectEvidence[]
    }
  }
  const chains = {
    palContentPaks: chain(raw.requiredChains.palContentPaks, 'Pal\\Content\\Paks'),
    palBinariesWin64: chain(raw.requiredChains.palBinariesWin64, 'Pal\\Binaries\\Win64')
  }
  if (!chains.palContentPaks || !chains.palBinariesWin64)
    return failure('NATIVE_OBSERVATION_FAILED', 'required chains')
  const palContentPaks = chains.palContentPaks
  const palBinariesWin64 = chains.palBinariesWin64
  if (!Array.isArray(raw.contradictionProbes) || raw.contradictionProbes.length !== 4)
    return failure('NATIVE_OBSERVATION_FAILED', 'contradiction probes')
  const probes: SyntheticContradictionProbe[] = []
  const probeNames = [
    'PalServer.exe',
    'Mods\\Workshop',
    'Mods\\ManagedMods',
    'Content\\Pal\\Binaries\\WinGDK'
  ]
  for (let index = 0; index < probeNames.length; index += 1) {
    const probe = raw.contradictionProbes[index]
    if (
      !isRecord(probe) ||
      !exact(probe, ['relativePath', 'state', 'objectKind', 'reparse', 'epoch']) ||
      probe.relativePath !== probeNames[index] ||
      probe.state !== 'absent' ||
      probe.objectKind !== 'none' ||
      probe.reparse !== 'absent' ||
      probe.epoch !== epoch
    )
      return failure('NATIVE_OBSERVATION_FAILED', 'contradiction probe')
    probes.push({
      relativePath: probeNames[index],
      state: 'absent',
      objectKind: 'none',
      reparse: 'absent',
      epoch
    })
  }
  const initialSnapshot = mapSnapshot(raw.initialSnapshot)
  const confirmationSnapshot = mapSnapshot(raw.confirmationSnapshot)
  if (
    !initialSnapshot ||
    !confirmationSnapshot ||
    initialSnapshot.epoch !== epoch ||
    confirmationSnapshot.epoch !== epoch
  )
    return failure('NATIVE_OBSERVATION_FAILED', 'snapshots')
  if (
    !sameIdentity(root.identity, initialSnapshot.root) ||
    !sameIdentity(root.identity, confirmationSnapshot.root) ||
    !sameIdentity(initialSnapshot.root, confirmationSnapshot.root)
  )
    return failure('NATIVE_OBSERVATION_FAILED', 'root snapshot drift')
  const chainMarkers = [
    palContentPaks.components[0],
    palContentPaks.components[1],
    palContentPaks.components[2],
    palBinariesWin64.components[1],
    palBinariesWin64.components[2]
  ]
  const markerNames = [
    'Pal',
    'Pal\\Content',
    'Pal\\Content\\Paks',
    'Pal\\Binaries',
    'Pal\\Binaries\\Win64'
  ]
  for (let index = 0; index < markerNames.length; index += 1) {
    const initialMarker = initialSnapshot.markers[markerNames[index]]
    const confirmationMarker = confirmationSnapshot.markers[markerNames[index]]
    if (
      !sameIdentity(initialMarker, confirmationMarker) ||
      !sameIdentity(initialMarker, chainMarkers[index].identity) ||
      initialMarker.volumeSerialNumber !== root.identity.volumeSerialNumber
    )
      return failure('NATIVE_OBSERVATION_FAILED', 'marker snapshot drift')
  }
  if (
    ancestors.some(
      (ancestor) => ancestor.volumeSerialNumber !== root.identity.volumeSerialNumber
    ) ||
    [...palContentPaks.components, ...palBinariesWin64.components].some(
      (component) => component.volumeSerialNumber !== root.identity.volumeSerialNumber
    )
  )
    return failure('NATIVE_OBSERVATION_FAILED', 'volume drift')
  const context = createSyntheticIssuerContext()
  const observation: SyntheticRootObservation = {
    target: 'steam-client',
    candidate: Object.freeze({
      displayValue: expectedCandidate.displayValue,
      source: 'user-approved-root'
    }),
    environment: {
      windowsVersion: 'Windows 11',
      architecture: 'x64',
      driveType: 'local-fixed',
      filesystem: 'NTFS',
      namespace: 'DOS',
      network: false,
      caseSensitive: false
    },
    pathEvidence: {
      namespace: 'DOS',
      drive: expectedCandidate.displayValue.slice(0, 2).toUpperCase(),
      components: candidateParts.slice(1),
      finalNameComponents: path.finalNameComponents as string[],
      finalNameAvailable: true,
      finalNameMatches: true,
      aliasSubstitution: false,
      unicodeAmbiguity: false
    },
    validationEpoch: epoch,
    root,
    ancestors: ancestors as SyntheticObjectEvidence[],
    requiredChains: { palContentPaks, palBinariesWin64 },
    contradictionProbes: probes,
    initialSnapshot,
    confirmationSnapshot,
    evidenceLevel: 'E1',
    complete: true,
    context
  }
  return { ok: true, observation, context, host: tuple.tuple }
}
