import { invalid, isBoundedString, valid, ContractValidationResult } from './validation'

export type TargetKind = 'steam-client' | 'windows-dedicated-server'
export type PackageProvenance =
  | 'official-workshop'
  | 'manual-install'
  | 'external-loader'
  | 'unknown'
export type ModTechnology =
  | 'pak'
  | 'ue4ss-core'
  | 'lua'
  | 'logic-mod'
  | 'palschema-dependent'
  | 'unknown'

export const validateTargetKind = (value: unknown): ContractValidationResult<TargetKind> =>
  value === 'steam-client' || value === 'windows-dedicated-server'
    ? valid(value)
    : invalid('TARGET_INVALID', ['target'], 'Target must be explicit')

export const isPackageProvenance = (value: unknown): value is PackageProvenance =>
  value === 'official-workshop' ||
  value === 'manual-install' ||
  value === 'external-loader' ||
  value === 'unknown'

export const isModTechnology = (value: unknown): value is ModTechnology =>
  value === 'pak' ||
  value === 'ue4ss-core' ||
  value === 'lua' ||
  value === 'logic-mod' ||
  value === 'palschema-dependent' ||
  value === 'unknown'

export const validateDisplayValue = (value: unknown): ContractValidationResult<string> =>
  isBoundedString(value, 256)
    ? valid(value)
    : invalid(
        'DISPLAY_VALUE_INVALID',
        ['displayValue'],
        'Display value must be bounded and non-empty'
      )
