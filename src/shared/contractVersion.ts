export const CONTRACT_NAME = 'palguard.read-only-detection' as const
export const CONTRACT_VERSION = 1 as const

export interface ContractDescriptor {
  readonly name: typeof CONTRACT_NAME
  readonly version: typeof CONTRACT_VERSION
}
