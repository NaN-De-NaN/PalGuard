import { TargetKind } from '../shared/target'

export interface CancellationSignal {
  readonly isCancellationRequested: () => boolean
}

export interface DetectionContext {
  readonly target: TargetKind
  readonly approvedRootId: string
  readonly observationStartedAtUtc: string
  readonly cancellation: CancellationSignal
}

export interface UserSuppliedPathCandidate {
  readonly displayValue: string
  readonly source: 'user-approved-root'
}

export interface DetectionLimits {
  readonly maxInputBytes: number
  readonly maxJsonDepth: number
  readonly maxPackages: number
  readonly maxDiagnostics: number
}

export interface DetectionRequest {
  readonly requestId: string
  readonly target: TargetKind
  readonly approvedRoot: UserSuppliedPathCandidate
  readonly limits: DetectionLimits
}
