import { hasExactKeys, invalid, isPlainRecord, valid, ContractValidationResult } from './validation'

export interface KnownDigest {
  readonly kind: 'known'
  readonly algorithm: 'sha-256'
  readonly value: string
}

export type Digest = KnownDigest | { readonly kind: 'unknown' } | { readonly kind: 'not-observed' }

export const createKnownDigest = (value: string): ContractValidationResult<KnownDigest> =>
  /^[0-9a-f]{64}$/.test(value)
    ? valid({ kind: 'known', algorithm: 'sha-256', value })
    : invalid('DIGEST_INVALID', ['value'], 'Digest must be lowercase SHA-256 hexadecimal')

export const validateDigest = (value: unknown): ContractValidationResult<Digest> => {
  if (!isPlainRecord(value) || typeof value.kind !== 'string') {
    return invalid('DIGEST_INVALID', [], 'Digest must be a discriminated record')
  }
  if (value.kind === 'known') {
    if (!hasExactKeys(value, ['kind', 'algorithm', 'value'])) {
      return invalid('DIGEST_SHAPE_INVALID', [], 'Known digest has an unexpected field')
    }
    if (
      value.algorithm !== 'sha-256' ||
      typeof value.value !== 'string' ||
      !/^[0-9a-f]{64}$/.test(value.value)
    ) {
      return invalid('DIGEST_INVALID', [], 'Known digest must use lowercase SHA-256 hexadecimal')
    }
    return valid({ kind: 'known', algorithm: 'sha-256', value: value.value })
  }
  if (value.kind === 'unknown' || value.kind === 'not-observed') {
    return hasExactKeys(value, ['kind'])
      ? valid({ kind: value.kind })
      : invalid('DIGEST_SHAPE_INVALID', [], 'Absent digest variants cannot contain a value')
  }
  return invalid('DIGEST_KIND_UNKNOWN', ['kind'], 'Unknown digest variant')
}
