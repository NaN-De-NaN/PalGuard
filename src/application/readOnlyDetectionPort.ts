import { DetectionDiagnostic, EvidenceReference } from '../shared'
import { DetectedPackageSnapshot, DetectionContextSummary } from '../shared/snapshot'
import { DetectionContext, DetectionRequest } from './detectionContext'

export type DetectionResult =
  | {
      readonly kind: 'complete'
      readonly context: DetectionContextSummary
      readonly packages: readonly DetectedPackageSnapshot[]
      readonly diagnostics: readonly DetectionDiagnostic[]
      readonly evidenceRegistry?: readonly EvidenceReference[]
    }
  | {
      readonly kind: 'partial'
      readonly context: DetectionContextSummary
      readonly packages: readonly DetectedPackageSnapshot[]
      readonly diagnostics: readonly DetectionDiagnostic[]
      readonly evidenceRegistry?: readonly EvidenceReference[]
    }
  | {
      readonly kind: 'fatal'
      readonly context: DetectionContextSummary | null
      readonly packages: readonly []
      readonly diagnostics: readonly DetectionDiagnostic[]
      readonly evidenceRegistry?: readonly EvidenceReference[]
    }

export interface ReadOnlyDetectionPort {
  detect(request: DetectionRequest, context: DetectionContext): Promise<DetectionResult>
}
