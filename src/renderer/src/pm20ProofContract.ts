import type { Ue4ssApplyResponse } from './prerequisitePresenter'

export const PM20_REAL_UE4SS_APPLY_AUTHORIZATION = 'GO_PM20_REAL_UE4SS_APPLY_PROOF' as const
export const PM20_REAL_UE4SS_APPLY_ROOT = 'D:\\steam\\steamapps\\common\\Palworld' as const
const PM20_REAL_UE4SS_REQUIRED = '2281fa31'
const PM20_REAL_UE4SS_ARCHIVE_SHA256 =
  'f7543d57f8fdf5eab3731ac52121e6e7ff142fb3bfa17156e931037d0e44875b'
const PM20_REAL_UE4SS_ADD_TARGETS = [
  'ue4ss\\UE4SS.dll',
  'ue4ss\\UE4SS_SDK_Backends\\UE4SS.json'
] as const
const PM20_REAL_UE4SS_REPLACE_TARGETS = [
  'dwmapi.dll',
  'ue4ss\\MemberVariableLayout.ini'
] as const
const PM20_REAL_UE4SS_BACKUP_TARGETS = [
  'dwmapi.dll',
  'ue4ss\\MemberVariableLayout.ini'
] as const
const PM20_PRETRANSITION_BLOCKERS = [
  'INSTALLED_UE4SS_VERSION_UNKNOWN',
  'UE4SS_TARGET_COMPARISON_UNKNOWN'
] as const

export interface Pm20RealUe4ssAuthorizationRequest {
  readonly authorization: typeof PM20_REAL_UE4SS_APPLY_AUTHORIZATION
  readonly candidateRoot: typeof PM20_REAL_UE4SS_APPLY_ROOT
  readonly operationId: string
  readonly approvalDigest: string
}

function normalizedPaths(paths: readonly string[]): string[] {
  return paths.map((path) => path.replaceAll('/', '\\').toLocaleLowerCase()).sort()
}

function samePaths(left: readonly string[], right: readonly string[]): boolean {
  const normalizedLeft = normalizedPaths(left)
  const normalizedRight = normalizedPaths(right)
  return (
    normalizedLeft.length === normalizedRight.length &&
    normalizedLeft.every((path, index) => path === normalizedRight[index])
  )
}

function isProtectedPath(path: string): boolean {
  const folded = path.replaceAll('/', '\\').toLocaleLowerCase()
  const withoutRoot = folded.startsWith('ue4ss\\') ? folded.slice('ue4ss\\'.length) : folded
  return (
    withoutRoot === 'ue4ss-settings.ini' ||
    withoutRoot === 'mods.txt' ||
    withoutRoot === 'mods.json' ||
    withoutRoot === 'mods' ||
    withoutRoot.startsWith('mods\\')
  )
}

function operationPaths(
  response: Ue4ssApplyResponse,
  action: 'ADD' | 'REPLACE'
): string[] {
  if (response.plan === null) return []
  return normalizedPaths(
    response.plan.operations
      .filter((operation) => operation.action === action)
      .map((operation) => operation.relativePath)
  )
}

function exactPretransitionBlockers(blockers: readonly string[]): boolean {
  return (
    blockers.length === PM20_PRETRANSITION_BLOCKERS.length &&
    PM20_PRETRANSITION_BLOCKERS.every((allowed) => blockers.includes(allowed))
  )
}

function proofAssessmentIsEligible(
  plan: NonNullable<Ue4ssApplyResponse['plan']>
): boolean {
  const normalReady =
    plan.freshAssessment.assessment === 'UE4SS_MANAGEMENT_ASSESSMENT_READY' &&
    plan.freshAssessment.blockers.length === 0
  const pretransitionReady =
    plan.freshAssessment.installed.state === 'DETECTED_VERSION_UNKNOWN' &&
    plan.freshAssessment.targetStatus === 'UNKNOWN' &&
    plan.freshAssessment.assessment === 'UNKNOWN' &&
    exactPretransitionBlockers(plan.freshAssessment.blockers)

  return (
    (normalReady || pretransitionReady) &&
    plan.freshAssessment.unknownContentCount === 0 &&
    plan.freshAssessment.files.every(
      (file) => file.classification !== 'unknown/external content'
    )
  )
}

export function isPm20RealUe4ssProofPrepared(
  candidateRoot: string | null,
  response: Ue4ssApplyResponse
): boolean {
  if (
    candidateRoot !== PM20_REAL_UE4SS_APPLY_ROOT ||
    response.status !== 'prepared' ||
    !response.approvalRequired ||
    response.operationId === null ||
    response.approvalDigest === null ||
    response.rootIdentity === null ||
    response.plan === null
  ) {
    return false
  }

  const plan = response.plan
  const mutations = plan.operations.filter(
    (operation) => operation.action === 'ADD' || operation.action === 'REPLACE'
  )
  const exactAddTargets = normalizedPaths(PM20_REAL_UE4SS_ADD_TARGETS)
  const exactReplaceTargets = normalizedPaths(PM20_REAL_UE4SS_REPLACE_TARGETS)
  const exactBackupTargets = normalizedPaths(PM20_REAL_UE4SS_BACKUP_TARGETS)

  return (
    plan.rootRef === PM20_REAL_UE4SS_APPLY_ROOT &&
    plan.rootIdentity === response.rootIdentity &&
    plan.planStatus === 'UE4SS_UPDATE_PLAN_READY' &&
    plan.blockers.length === 0 &&
    plan.unknownRefs.length === 0 &&
    plan.applyAuthority === 'NOT_GRANTED' &&
    plan.ownership === 'NOT_GRANTED' &&
    !plan.approvalTokenGenerated &&
    !plan.transactionStarted &&
    plan.realEnvironmentWrites === 0 &&
    plan.selectedPalSchemaRelease?.requiredUe4ss === PM20_REAL_UE4SS_REQUIRED &&
    plan.targetUe4ss.tag === PM20_REAL_UE4SS_REQUIRED &&
    plan.targetUe4ss.archiveSha256 === PM20_REAL_UE4SS_ARCHIVE_SHA256 &&
    plan.freshAssessment.officialPackage.archiveSha256 === PM20_REAL_UE4SS_ARCHIVE_SHA256 &&
    proofAssessmentIsEligible(plan) &&
    plan.freshAssessment.applyAuthority === 'NOT_GRANTED' &&
    plan.freshAssessment.ownership === 'NOT_GRANTED' &&
    response.targetRelease === PM20_REAL_UE4SS_REQUIRED &&
    response.targetArchiveSha256 === PM20_REAL_UE4SS_ARCHIVE_SHA256 &&
    samePaths(response.addTargets, PM20_REAL_UE4SS_ADD_TARGETS) &&
    samePaths(response.replaceTargets, PM20_REAL_UE4SS_REPLACE_TARGETS) &&
    samePaths(response.backupTargets, exactBackupTargets) &&
    samePaths(operationPaths(response, 'ADD'), exactAddTargets) &&
    samePaths(operationPaths(response, 'REPLACE'), exactReplaceTargets) &&
    normalizedPaths(mutations.map((operation) => operation.relativePath)).every(
      (path) => !isProtectedPath(path)
    )
  )
}

export function buildPm20RealUe4ssAuthorizationRequest(
  candidateRoot: string | null,
  response: Ue4ssApplyResponse
): Pm20RealUe4ssAuthorizationRequest | null {
  if (!isPm20RealUe4ssProofPrepared(candidateRoot, response)) return null
  if (response.operationId === null || response.approvalDigest === null) return null
  return {
    authorization: PM20_REAL_UE4SS_APPLY_AUTHORIZATION,
    candidateRoot: PM20_REAL_UE4SS_APPLY_ROOT,
    operationId: response.operationId,
    approvalDigest: response.approvalDigest
  }
}
