import { MAX_ARTIFACT_GROUPS, MAX_ARTIFACT_MEMBERS } from './contractConstants'
import { validateDigest, Digest } from './digest'
import {
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isNonNegativeSafeInteger,
  isPlainRecord,
  valid
} from './validation'

export type ArtifactGroupingState =
  | 'package-associated-opaque-artifact'
  | 'loose-manual-artifact'
  | 'game-owned-candidate'
  | 'ownership-unknown-artifact'
  | 'unsupported-container-group'
  | 'incomplete-ambiguous-grouping'

export interface ArtifactGroupObservation {
  readonly grouping: ArtifactGroupingState
  readonly memberCount: number
  readonly memberDigests: readonly Digest[]
}

const groupings: readonly ArtifactGroupingState[] = [
  'package-associated-opaque-artifact',
  'loose-manual-artifact',
  'game-owned-candidate',
  'ownership-unknown-artifact',
  'unsupported-container-group',
  'incomplete-ambiguous-grouping'
]

export const validateArtifactGroupObservation = (
  value: unknown
): ContractValidationResult<ArtifactGroupObservation> => {
  if (!isPlainRecord(value) || !hasExactKeys(value, ['grouping', 'memberCount', 'memberDigests'])) {
    return invalid('ARTIFACT_GROUP_SHAPE_INVALID', [], 'Artifact group has an unexpected field')
  }
  if (
    !groupings.includes(value.grouping as ArtifactGroupingState) ||
    !isNonNegativeSafeInteger(value.memberCount) ||
    value.memberCount > MAX_ARTIFACT_MEMBERS ||
    !Array.isArray(value.memberDigests) ||
    value.memberDigests.length > MAX_ARTIFACT_MEMBERS ||
    value.memberDigests.length > value.memberCount
  ) {
    return invalid('ARTIFACT_GROUP_INVALID', [], 'Artifact group bounds or grouping are invalid')
  }
  const digests: Digest[] = []
  for (let index = 0; index < value.memberDigests.length; index += 1) {
    const digest = validateDigest(value.memberDigests[index])
    if (!digest.ok)
      return invalid(
        'ARTIFACT_DIGEST_INVALID',
        ['memberDigests', index],
        'Artifact member digest is invalid'
      )
    digests.push(digest.value)
  }
  return valid({
    grouping: value.grouping as ArtifactGroupingState,
    memberCount: value.memberCount,
    memberDigests: digests
  })
}

export const validateArtifactGroups = (
  value: unknown
): ContractValidationResult<readonly ArtifactGroupObservation[]> => {
  if (!Array.isArray(value) || value.length > MAX_ARTIFACT_GROUPS)
    return invalid('ARTIFACT_GROUP_LIMIT_EXCEEDED', [], 'Artifact group count exceeds its bound')
  const groups: ArtifactGroupObservation[] = []
  for (let index = 0; index < value.length; index += 1) {
    const group = validateArtifactGroupObservation(value[index])
    if (!group.ok)
      return {
        ok: false,
        issues: group.issues.map((issue) => ({ ...issue, path: [index, ...issue.path] }))
      }
    groups.push(group.value)
  }
  return valid(groups)
}
