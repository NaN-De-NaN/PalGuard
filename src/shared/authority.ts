import { invalid, isPlainRecord, valid, ContractValidationResult, hasExactKeys } from './validation'

export type DeploymentContext =
  | 'official-loader-destination'
  | 'steam-source-destination'
  | 'external-loader-destination'
  | 'not-observed'
  | 'unknown'
export type OwnershipEvidenceState =
  | 'steam-managed-source-observed'
  | 'official-loader-observed'
  | 'external-loader-observed'
  | 'user-supplied-root-only'
  | 'metadata-only'
  | 'insufficient'
  | 'conflicting'
  | 'unknown'
export type ExternalManagementAuthority =
  | 'steam'
  | 'official-loader'
  | 'external-loader'
  | 'operator'
  | 'unknown'
export type ExternalDeletionAuthority =
  | 'steam-or-platform-owner'
  | 'official-loader-or-operator'
  | 'external-loader-or-operator'
  | 'unknown'
export type PalGuardOperationAuthority = 'none'

export interface AuthoritySummary {
  readonly deploymentContext: DeploymentContext
  readonly ownershipEvidence: OwnershipEvidenceState
  readonly externalManagement: ExternalManagementAuthority
  readonly externalDeletion: ExternalDeletionAuthority
  readonly palguardOperation: PalGuardOperationAuthority
}

const deploymentContexts: readonly DeploymentContext[] = [
  'official-loader-destination',
  'steam-source-destination',
  'external-loader-destination',
  'not-observed',
  'unknown'
]
const ownershipStates: readonly OwnershipEvidenceState[] = [
  'steam-managed-source-observed',
  'official-loader-observed',
  'external-loader-observed',
  'user-supplied-root-only',
  'metadata-only',
  'insufficient',
  'conflicting',
  'unknown'
]
const managementAuthorities: readonly ExternalManagementAuthority[] = [
  'steam',
  'official-loader',
  'external-loader',
  'operator',
  'unknown'
]
const deletionAuthorities: readonly ExternalDeletionAuthority[] = [
  'steam-or-platform-owner',
  'official-loader-or-operator',
  'external-loader-or-operator',
  'unknown'
]

export const validateAuthoritySummary = (
  value: unknown
): ContractValidationResult<AuthoritySummary> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, [
      'deploymentContext',
      'ownershipEvidence',
      'externalManagement',
      'externalDeletion',
      'palguardOperation'
    ])
  ) {
    return invalid(
      'AUTHORITY_SHAPE_INVALID',
      [],
      'Authority summary must contain exactly five axes'
    )
  }
  if (!deploymentContexts.includes(value.deploymentContext as DeploymentContext)) {
    return invalid('AUTHORITY_INVALID', ['deploymentContext'], 'Unknown deployment context')
  }
  if (!ownershipStates.includes(value.ownershipEvidence as OwnershipEvidenceState)) {
    return invalid('AUTHORITY_INVALID', ['ownershipEvidence'], 'Unknown ownership state')
  }
  if (!managementAuthorities.includes(value.externalManagement as ExternalManagementAuthority)) {
    return invalid(
      'AUTHORITY_INVALID',
      ['externalManagement'],
      'Unknown external management authority'
    )
  }
  if (!deletionAuthorities.includes(value.externalDeletion as ExternalDeletionAuthority)) {
    return invalid('AUTHORITY_INVALID', ['externalDeletion'], 'Unknown external deletion authority')
  }
  if (value.palguardOperation !== 'none') {
    return invalid(
      'AUTHORITY_OPERATION_FORBIDDEN',
      ['palguardOperation'],
      'Stage 2-B permits only none'
    )
  }
  return valid({
    deploymentContext: value.deploymentContext as DeploymentContext,
    ownershipEvidence: value.ownershipEvidence as OwnershipEvidenceState,
    externalManagement: value.externalManagement as ExternalManagementAuthority,
    externalDeletion: value.externalDeletion as ExternalDeletionAuthority,
    palguardOperation: 'none'
  })
}
