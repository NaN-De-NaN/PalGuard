import { CONTRACT_NAME, CONTRACT_VERSION } from './contractVersion'
import { AuthoritySummary } from './authority'
import { EvidenceReference, EvidenceRegistryId } from './evidence'
import { PackageIdentity } from './identity'
import { FieldPresence, InfoJsonSummary } from './metadata'
import { InstallRuleObservation } from './installRule'
import { InstallManifestObservation } from './installManifest'
import { DiagnosticCode, DiagnosticBlockingEffect, DiagnosticSeverity } from './diagnostics'
import {
  AvailabilityState,
  LifecycleObservation,
  ProcessRaceState,
  SupportState,
  ValidationState
} from './state'
import { ModTechnology, PackageProvenance, TargetKind } from './target'
import { Digest } from './digest'

export interface DetectionResponseDto {
  readonly contract: {
    readonly name: typeof CONTRACT_NAME
    readonly version: typeof CONTRACT_VERSION
  }
  readonly outcome: 'complete' | 'partial' | 'fatal'
  readonly generatedAtUtc: string
  readonly evidenceRegistry: readonly EvidenceReference[]
  readonly result: DetectionResultDto
  readonly diagnostics: readonly DetectionDiagnosticDto[]
}

export type EvidenceReferenceDto = EvidenceReference
export type PackageIdentityDto = PackageIdentity
export type AuthoritySummaryDto = AuthoritySummary

export type DetectionResultDto =
  | { readonly kind: 'complete'; readonly packages: readonly DetectedPackageDto[] }
  | { readonly kind: 'partial'; readonly packages: readonly DetectedPackageDto[] }
  | { readonly kind: 'fatal'; readonly packages: readonly [] }

export interface DetectedPackageDto {
  readonly observationId: string
  readonly displayReference: string
  readonly target: TargetKind
  readonly provenance: readonly PackageProvenance[]
  readonly technology: readonly ModTechnology[]
  readonly identity: PackageIdentityDto
  readonly authoritySummary: AuthoritySummaryDto
  readonly evidenceIds: readonly EvidenceRegistryId[]
  readonly state: {
    readonly support: SupportState
    readonly validation: ValidationState
    readonly availability: AvailabilityState
    readonly lifecycle: LifecycleObservation
    readonly processRace: ProcessRaceState
  }
  readonly identitySummary: {
    readonly packageName: FieldPresence<string>
    readonly workshopItemId: FieldPresence<string>
    readonly infoJsonDigest: Digest
    readonly packageContentSnapshotDigest: Digest
  }
  readonly infoJsonSummary: InfoJsonSummary
  readonly installRuleSummary: FieldPresence<InstallRuleObservation>
  readonly installManifestSummary: InstallManifestObservation
  readonly artifactGroupCount: number
  readonly dependencyCount: number
  readonly diagnosticIds: readonly string[]
}

export interface DetectionDiagnosticDto {
  readonly id: string
  readonly code: DiagnosticCode
  readonly severity: DiagnosticSeverity
  readonly scope: string
  readonly subjectRef: string
  readonly evidenceIds: readonly EvidenceRegistryId[]
  readonly userMessageKey: string
  readonly technicalDetail: string
  readonly blockingEffect: DiagnosticBlockingEffect
}

export const isDetectionResponseDto = (value: unknown): value is DetectionResponseDto =>
  typeof value === 'object' && value !== null && 'contract' in value && 'result' in value
