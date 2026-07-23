import { invalid, valid, ContractValidationResult } from './validation'

export type SupportState = 'supported' | 'unsupported' | 'unknown' | 'not-applicable'
export type ValidationState = 'valid-looking' | 'malformed' | 'unknown' | 'not-observed'
export type AvailabilityState =
  | 'available'
  | 'downloading'
  | 'updating'
  | 'unavailable'
  | 'unknown'
  | 'not-observed'
export type LifecycleObservation =
  | 'subscribed'
  | 'unsubscribed-residual'
  | 'deployed-observed'
  | 'residual-candidate'
  | 'unknown'
  | 'not-observed'
export type ProcessRaceState =
  | 'stable'
  | 'process-running'
  | 'update-in-progress'
  | 'unstable'
  | 'unknown'
  | 'not-applicable'

const states = {
  support: ['supported', 'unsupported', 'unknown', 'not-applicable'] as const,
  validation: ['valid-looking', 'malformed', 'unknown', 'not-observed'] as const,
  availability: [
    'available',
    'downloading',
    'updating',
    'unavailable',
    'unknown',
    'not-observed'
  ] as const,
  lifecycle: [
    'subscribed',
    'unsubscribed-residual',
    'deployed-observed',
    'residual-candidate',
    'unknown',
    'not-observed'
  ] as const,
  process: [
    'stable',
    'process-running',
    'update-in-progress',
    'unstable',
    'unknown',
    'not-applicable'
  ] as const
}

const validateState = <T extends string>(
  value: unknown,
  allowed: readonly T[],
  axis: string
): ContractValidationResult<T> =>
  allowed.includes(value as T)
    ? valid(value as T)
    : invalid('STATE_INVALID', [axis], `Unknown ${axis} state`)

export const validateSupportState = (value: unknown): ContractValidationResult<SupportState> =>
  validateState(value, states.support, 'support')
export const validateValidationState = (
  value: unknown
): ContractValidationResult<ValidationState> =>
  validateState(value, states.validation, 'validation')
export const validateAvailabilityState = (
  value: unknown
): ContractValidationResult<AvailabilityState> =>
  validateState(value, states.availability, 'availability')
export const validateLifecycleObservation = (
  value: unknown
): ContractValidationResult<LifecycleObservation> =>
  validateState(value, states.lifecycle, 'lifecycle')
export const validateProcessRaceState = (
  value: unknown
): ContractValidationResult<ProcessRaceState> => validateState(value, states.process, 'processRace')
