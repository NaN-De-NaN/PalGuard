import { FieldPresence, validateNumberPresence } from './metadataPresence'
import { ContractValidationResult, hasExactKeys, invalid, isPlainRecord, valid } from './validation'
import { Digest, validateDigest } from './digest'

export type InstallManifestObservation =
  | {
      readonly kind: 'observed-artifact'
      readonly schema: 'unknown'
      readonly manifestAuthorityKnowledge: 'unknown'
      readonly ownershipProof: 'unknown'
      readonly uninstallAuthority: 'unknown'
      readonly rollbackAuthority: 'unknown'
      readonly recoveryAuthority: 'unknown'
      readonly digest: Digest
      readonly byteSize: FieldPresence<number>
    }
  | { readonly kind: 'unknown' }
  | { readonly kind: 'not-observed' }

export const validateInstallManifestSummary = (
  value: unknown
): ContractValidationResult<InstallManifestObservation> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string') {
    return invalid(
      'INSTALL_MANIFEST_INVALID',
      [],
      'Install manifest observation must be discriminated'
    )
  }
  if (value.kind === 'unknown' || value.kind === 'not-observed') {
    return hasExactKeys(value, ['kind'])
      ? valid({ kind: value.kind })
      : invalid('INSTALL_MANIFEST_SHAPE_INVALID', [], 'Manifest absence variant has extra fields')
  }
  const expected = [
    'kind',
    'schema',
    'manifestAuthorityKnowledge',
    'ownershipProof',
    'uninstallAuthority',
    'rollbackAuthority',
    'recoveryAuthority',
    'digest',
    'byteSize'
  ]
  if (value.kind !== 'observed-artifact' || !hasExactKeys(value, expected)) {
    return invalid(
      'INSTALL_MANIFEST_SHAPE_INVALID',
      [],
      'Observed manifest has an unexpected field'
    )
  }
  if (
    value.schema !== 'unknown' ||
    value.manifestAuthorityKnowledge !== 'unknown' ||
    value.ownershipProof !== 'unknown' ||
    value.uninstallAuthority !== 'unknown' ||
    value.rollbackAuthority !== 'unknown' ||
    value.recoveryAuthority !== 'unknown'
  ) {
    return invalid(
      'INSTALL_MANIFEST_UNKNOWN_POLICY_INVALID',
      [],
      'Manifest unknown policy axes are fixed'
    )
  }
  const digest = validateDigest(value.digest)
  const byteSize = validateNumberPresence(value.byteSize)
  if (!digest.ok || !byteSize.ok)
    return invalid('INSTALL_MANIFEST_VALUE_INVALID', [], 'Manifest digest or size is invalid')
  return valid({
    kind: 'observed-artifact',
    schema: 'unknown',
    manifestAuthorityKnowledge: 'unknown',
    ownershipProof: 'unknown',
    uninstallAuthority: 'unknown',
    rollbackAuthority: 'unknown',
    recoveryAuthority: 'unknown',
    digest: digest.value,
    byteSize: byteSize.value
  })
}
