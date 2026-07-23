import { MAX_DEPENDENCIES, MAX_EVIDENCE_IDS_PER_SUBJECT } from './contractConstants'
import {
  ContractValidationResult,
  hasExactKeys,
  invalid,
  isBoundedIdentifier,
  isPlainRecord,
  valid
} from './validation'

export type DependencyObservationState =
  | 'declared'
  | 'duplicate-declaration'
  | 'missing-candidate'
  | 'ambiguous-candidate'
  | 'cycle-candidate'
  | 'unsupported-constraint'
  | 'incomplete-graph'
  | 'unknown'

export interface DependencyObservation {
  readonly declaredName: string
  readonly state: DependencyObservationState
  readonly candidateObservationIds: readonly string[]
  readonly diagnosticIds: readonly string[]
}

const states: readonly DependencyObservationState[] = [
  'declared',
  'duplicate-declaration',
  'missing-candidate',
  'ambiguous-candidate',
  'cycle-candidate',
  'unsupported-constraint',
  'incomplete-graph',
  'unknown'
]

export const validateDependencyObservation = (
  value: unknown
): ContractValidationResult<DependencyObservation> => {
  if (
    !isPlainRecord(value) ||
    !hasExactKeys(value, ['declaredName', 'state', 'candidateObservationIds', 'diagnosticIds'])
  ) {
    return invalid('DEPENDENCY_SHAPE_INVALID', [], 'Dependency observation has an unexpected field')
  }
  if (
    !isBoundedIdentifier(value.declaredName) ||
    !states.includes(value.state as DependencyObservationState)
  ) {
    return invalid('DEPENDENCY_INVALID', [], 'Dependency name or state is invalid')
  }
  if (
    !Array.isArray(value.candidateObservationIds) ||
    value.candidateObservationIds.length > MAX_EVIDENCE_IDS_PER_SUBJECT ||
    value.candidateObservationIds.some((id) => !isBoundedIdentifier(id))
  ) {
    return invalid(
      'DEPENDENCY_CANDIDATE_INVALID',
      [],
      'Dependency candidates are invalid or exceed the bound'
    )
  }
  if (
    !Array.isArray(value.diagnosticIds) ||
    value.diagnosticIds.length > MAX_EVIDENCE_IDS_PER_SUBJECT ||
    value.diagnosticIds.some((id) => !isBoundedIdentifier(id))
  ) {
    return invalid(
      'DEPENDENCY_DIAGNOSTIC_INVALID',
      [],
      'Dependency diagnostics are invalid or exceed the bound'
    )
  }
  return valid({
    declaredName: value.declaredName,
    state: value.state as DependencyObservationState,
    candidateObservationIds: value.candidateObservationIds,
    diagnosticIds: value.diagnosticIds
  })
}

export const validateDependencies = (
  value: unknown
): ContractValidationResult<readonly DependencyObservation[]> => {
  if (!Array.isArray(value) || value.length > MAX_DEPENDENCIES)
    return invalid('DEPENDENCY_LIMIT_EXCEEDED', [], 'Dependency count exceeds its bound')
  const dependencies: DependencyObservation[] = []
  for (let index = 0; index < value.length; index += 1) {
    const dependency = validateDependencyObservation(value[index])
    if (!dependency.ok)
      return {
        ok: false,
        issues: dependency.issues.map((issue) => ({ ...issue, path: [index, ...issue.path] }))
      }
    dependencies.push(dependency.value)
  }
  return valid(dependencies)
}
