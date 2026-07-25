import { ArtifactGroupObservation, ArtifactGroupingState } from '../../../src/shared/artifacts'
import { AuthoritySummary } from '../../../src/shared/authority'
import { DependencyObservation } from '../../../src/shared/dependencies'
import {
  DetectionDiagnostic,
  DIAGNOSTIC_DEFINITIONS,
  DiagnosticCode
} from '../../../src/shared/diagnostics'
import { KnownDigest } from '../../../src/shared/digest'
import { EvidenceReference } from '../../../src/shared/evidence'
import {
  PackageIdentity,
  PackageIdentityCandidate,
  createStablePackageKey
} from '../../../src/shared/identity'
import { InstallManifestObservation } from '../../../src/shared/installManifest'
import {
  InfoJsonParseResult,
  InfoJsonProjection,
  UnknownFieldEntry
} from '../../../src/shared/metadata'
import { DetectedPackageSnapshot } from '../../../src/shared/snapshot'
import {
  AvailabilityState,
  LifecycleObservation,
  ProcessRaceState,
  SupportState,
  ValidationState
} from '../../../src/shared/state'
import { ModTechnology, PackageProvenance, TargetKind } from '../../../src/shared/target'
import { FieldPresence } from '../../../src/shared/metadataPresence'

export interface SyntheticFixtureInput {
  readonly parserResults: readonly InfoJsonParseResult[]
  readonly packages: readonly DetectedPackageSnapshot[]
}

export interface ExpectedPackageFacts {
  readonly observationId: string
  readonly target: TargetKind
  readonly provenance: readonly PackageProvenance[]
  readonly technology: readonly ModTechnology[]
  readonly identityKind: PackageIdentity['kind']
  readonly authority: AuthoritySummary
  readonly support: SupportState
  readonly validation: ValidationState
  readonly availability: AvailabilityState
  readonly lifecycle: LifecycleObservation
  readonly processRace: ProcessRaceState
  readonly infoJsonKind: InfoJsonParseResult['kind']
  readonly artifactGroupings: readonly ArtifactGroupingState[]
  readonly diagnosticCodes: readonly DiagnosticCode[]
}

export interface SyntheticFixture {
  readonly fixtureId: string
  readonly description: string
  readonly input: SyntheticFixtureInput
  readonly evidenceRegistry: readonly EvidenceReference[]
  readonly diagnostics: readonly DetectionDiagnostic[]
  readonly expectedDtoOutcome: 'complete' | 'partial' | 'fatal'
  readonly expectedDiagnosticCodes: readonly DiagnosticCode[]
  readonly expectedBlockedFacts: readonly string[]
  readonly expectedPackageFacts: readonly ExpectedPackageFacts[]
}

const digest = (character: string): KnownDigest => ({
  kind: 'known',
  algorithm: 'sha-256',
  value: character.repeat(64)
})
const knownDigestA = digest('a')
const knownDigestB = digest('b')
const unknownDigest = { kind: 'unknown' } as const

export const syntheticEvidenceRegistry: readonly EvidenceReference[] = [
  {
    kind: 'specification',
    id: 'spec-stage2b',
    specificationClass: 'REPOSITORY_CONFIRMED',
    sourceRef: 'stage2b-contract',
    detailKey: 'synthetic-fixture'
  },
  {
    kind: 'runtime-observation',
    id: 'runtime-stage2b',
    observationKind: 'user-approved-root',
    observedAtUtc: '2026-07-23T00:00:00.000Z',
    sourceRef: 'synthetic-observation',
    detailKey: 'fixture-input'
  },
  {
    kind: 'runtime-observation',
    id: 'runtime-f01-workshop',
    observationKind: 'workshop-item-id',
    observedAtUtc: '2026-07-23T00:00:00.000Z',
    sourceRef: 'synthetic-workshop-observation',
    detailKey: 'f01-workshop-item'
  },
  {
    kind: 'runtime-observation',
    id: 'runtime-f01-steam',
    observationKind: 'steam-api-observation',
    observedAtUtc: '2026-07-23T00:00:00.000Z',
    sourceRef: 'synthetic-steam-observation',
    detailKey: 'f01-authority'
  },
  {
    kind: 'correlated',
    id: 'corr-stage2b',
    specificationEvidenceId: 'spec-stage2b',
    runtimeEvidenceId: 'runtime-stage2b',
    relationKey: 'fixture-contract',
    detailKey: 'synthetic-correlation'
  }
]

const presentString = (value: string): FieldPresence<string> => ({ kind: 'present', value })
const observedUnknownFields = (
  fieldNames: readonly string[] = [],
  values: readonly UnknownFieldEntry[] = fieldNames.map((name) => ({
    name,
    value: { kind: 'unknown-field-placeholder' }
  }))
): InfoJsonProjection['unknownFieldSummary'] => ({
  kind: 'observed',
  fieldNames,
  fieldCount: fieldNames.length,
  preservedValueCount: values.length,
  values,
  truncated: false,
  rawDocumentDigest: unknownDigest
})

const baseRule = (): InfoJsonProjection['installRule'] => ({ kind: 'absent' })
const baseProjection = (
  packageName: string,
  installRule = baseRule(),
  unknownFields: InfoJsonProjection['unknownFieldSummary'] = observedUnknownFields()
): InfoJsonProjection => ({
  packageName: presentString(packageName),
  installRule,
  unknownFieldSummary: unknownFields
})
const parsedInfo = (
  packageName: string,
  installRule = baseRule(),
  unknownFields?: InfoJsonProjection['unknownFieldSummary']
): InfoJsonParseResult => ({
  kind: 'parsed',
  projection: baseProjection(packageName, installRule, unknownFields ?? observedUnknownFields())
})

const baseAuthority: AuthoritySummary = {
  deploymentContext: 'unknown',
  ownershipEvidence: 'unknown',
  externalManagement: 'unknown',
  externalDeletion: 'unknown',
  palguardOperation: 'none'
}
const baseArtifact: ArtifactGroupObservation = {
  grouping: 'package-associated-opaque-artifact',
  memberCount: 1,
  memberDigests: [knownDigestA]
}
const baseManifest: InstallManifestObservation = { kind: 'not-observed' }

const candidate = (
  target: TargetKind,
  provenance: PackageProvenance,
  id: string,
  packageName: string,
  options: {
    readonly withWorkshop?: boolean
    readonly directory?: string
    readonly contentDigest?: KnownDigest
  } = {}
): PackageIdentityCandidate => {
  const components = {
    target,
    provenance,
    observationRootId: `root-${id}`,
    ...(options.withWorkshop === true
      ? { workshopAppId: '1623730', workshopItemId: `item-${id}` }
      : {}),
    ...(options.directory === undefined ? {} : { packageDirectoryEvidence: options.directory }),
    declaredPackageName: packageName,
    infoJsonDigest: knownDigestA
  }
  if (options.withWorkshop === true) {
    return {
      components,
      anchor: { kind: 'workshop-item', workshopAppId: '1623730', workshopItemId: `item-${id}` }
    }
  }
  if (options.contentDigest !== undefined && options.directory !== undefined) {
    return {
      components,
      anchor: {
        kind: 'content-and-directory',
        contentSnapshotDigest: options.contentDigest,
        packageDirectoryEvidence: options.directory
      }
    }
  }
  return { components }
}

const stableIdentity = (candidateValue: PackageIdentityCandidate): PackageIdentity => {
  if (candidateValue.anchor === undefined)
    throw new Error('Synthetic stable fixture requires an anchor')
  const key = createStablePackageKey(candidateValue)
  if (!key.ok) throw new Error('Synthetic stable key construction failed')
  return {
    kind: 'stable',
    stableKey: key.value,
    candidate: candidateValue as PackageIdentityCandidate & {
      readonly anchor: NonNullable<PackageIdentityCandidate['anchor']>
    }
  }
}

const observationIdentity = (
  id: string,
  candidateValue: PackageIdentityCandidate
): PackageIdentity => ({ kind: 'observation-only', observationId: id, candidate: candidateValue })
const ambiguousIdentity = (
  candidates: readonly PackageIdentityCandidate[],
  diagnosticIds: readonly string[]
): PackageIdentity => ({ kind: 'ambiguous', candidates, diagnosticIds })

interface SnapshotOverrides {
  readonly identity?: PackageIdentity
  readonly target?: TargetKind
  readonly provenance?: readonly PackageProvenance[]
  readonly technology?: readonly ModTechnology[]
  readonly packageContentSnapshotDigest?: DetectedPackageSnapshot['packageContentSnapshotDigest']
  readonly infoJson?: InfoJsonParseResult
  readonly installManifest?: InstallManifestObservation
  readonly authority?: AuthoritySummary
  readonly support?: DetectedPackageSnapshot['support']
  readonly validation?: DetectedPackageSnapshot['validation']
  readonly availability?: DetectedPackageSnapshot['availability']
  readonly lifecycle?: DetectedPackageSnapshot['lifecycle']
  readonly processRace?: DetectedPackageSnapshot['processRace']
  readonly artifacts?: readonly ArtifactGroupObservation[]
  readonly dependencies?: readonly DependencyObservation[]
  readonly evidenceIds?: readonly string[]
  readonly diagnosticIds?: readonly string[]
}

const snapshot = (
  id: string,
  packageName: string,
  overrides: SnapshotOverrides = {}
): DetectedPackageSnapshot => {
  const target = overrides.target ?? 'steam-client'
  return {
    observationId: id,
    identity:
      overrides.identity ??
      stableIdentity(
        candidate(target, 'official-workshop', id, packageName, { withWorkshop: true })
      ),
    target,
    provenance: overrides.provenance ?? ['official-workshop'],
    technology: overrides.technology ?? ['pak'],
    packageContentSnapshotDigest: overrides.packageContentSnapshotDigest ?? knownDigestA,
    infoJson: overrides.infoJson ?? parsedInfo(packageName),
    installManifest: overrides.installManifest ?? baseManifest,
    authority: overrides.authority ?? baseAuthority,
    support: overrides.support ?? 'supported',
    validation: overrides.validation ?? 'valid-looking',
    availability: overrides.availability ?? 'available',
    lifecycle: overrides.lifecycle ?? 'subscribed',
    processRace: overrides.processRace ?? 'stable',
    artifacts: overrides.artifacts ?? [baseArtifact],
    dependencies: overrides.dependencies ?? [],
    evidenceIds: overrides.evidenceIds ?? ['runtime-stage2b'],
    diagnosticIds: overrides.diagnosticIds ?? []
  }
}

const diagnostic = (id: string, code: DiagnosticCode, subjectRef: string): DetectionDiagnostic => {
  const definition = DIAGNOSTIC_DEFINITIONS[code]
  return {
    id,
    code,
    severity: definition.severity,
    scope: code.startsWith('DEPENDENCY')
      ? 'dependency'
      : code.includes('INFO_JSON') || code.includes('INSTALL_RULE')
        ? 'metadata'
        : 'package',
    subjectRef,
    evidenceIds: ['runtime-stage2b'],
    userMessageKey: definition.userMessageKey,
    technicalDetail: `synthetic:${id}`,
    blockingEffect: definition.blockingEffect
  }
}

const fixture = (
  fixtureId: string,
  description: string,
  packages: readonly DetectedPackageSnapshot[],
  diagnostics: readonly DetectionDiagnostic[],
  expectedDtoOutcome: SyntheticFixture['expectedDtoOutcome'],
  expectedBlockedFacts: readonly string[]
): Omit<SyntheticFixture, 'expectedPackageFacts'> => ({
  fixtureId,
  description,
  input: { parserResults: packages.map((item) => item.infoJson), packages },
  evidenceRegistry: syntheticEvidenceRegistry,
  diagnostics,
  expectedDtoOutcome,
  expectedDiagnosticCodes: diagnostics.map((item) => item.code),
  expectedBlockedFacts
})

const f01 = fixture(
  'F-01',
  'valid-looking client Workshop package',
  [
    snapshot('obs-f01', 'ClientExample', {
      authority: {
        deploymentContext: 'steam-source-destination',
        ownershipEvidence: 'steam-managed-source-observed',
        externalManagement: 'steam',
        externalDeletion: 'steam-or-platform-owner',
        palguardOperation: 'none'
      },
      evidenceIds: ['runtime-stage2b', 'runtime-f01-workshop', 'runtime-f01-steam']
    })
  ],
  [],
  'complete',
  ['mutation-authority']
)
const f02 = fixture(
  'F-02',
  'valid-looking Windows dedicated-server package',
  [
    snapshot('obs-f02', 'ServerExample', {
      target: 'windows-dedicated-server',
      identity: stableIdentity(
        candidate('windows-dedicated-server', 'official-workshop', 'f02', 'ServerExample', {
          directory: 'Mods/Workshop/server-example',
          contentDigest: knownDigestB
        })
      ),
      packageContentSnapshotDigest: knownDigestB,
      authority: { ...baseAuthority, deploymentContext: 'official-loader-destination' },
      installManifest: {
        kind: 'observed-artifact',
        schema: 'unknown',
        manifestAuthorityKnowledge: 'unknown',
        ownershipProof: 'unknown',
        uninstallAuthority: 'unknown',
        rollbackAuthority: 'unknown',
        recoveryAuthority: 'unknown',
        digest: unknownDigest,
        byteSize: { kind: 'present', value: 120 }
      },
      diagnosticIds: ['diag-f02-schema', 'diag-f02-authority']
    })
  ],
  [
    diagnostic('diag-f02-schema', 'INSTALL_MANIFEST_SCHEMA_UNKNOWN', 'obs-f02'),
    diagnostic('diag-f02-authority', 'INSTALL_MANIFEST_AUTHORITY_UNKNOWN', 'obs-f02')
  ],
  'complete',
  ['mutation-authority', 'target-inference']
)
const f03 = fixture(
  'F-03',
  'duplicate PackageName across different packages',
  [
    snapshot('obs-f03-a', 'SharedName', {
      identity: stableIdentity(
        candidate('steam-client', 'official-workshop', 'f03-a', 'SharedName', {
          withWorkshop: true
        })
      ),
      diagnosticIds: ['diag-f03-name-a']
    }),
    snapshot('obs-f03-b', 'SharedName', {
      identity: stableIdentity(
        candidate('steam-client', 'official-workshop', 'f03-b', 'SharedName', {
          withWorkshop: true
        })
      ),
      diagnosticIds: ['diag-f03-name-b']
    })
  ],
  [
    diagnostic('diag-f03-name-a', 'PACKAGE_NAME_AMBIGUOUS', 'obs-f03-a'),
    diagnostic('diag-f03-name-b', 'PACKAGE_NAME_AMBIGUOUS', 'obs-f03-b')
  ],
  'partial',
  ['package-name-winner', 'merge', 'deduplication']
)
const f04a = snapshot('obs-f04-malformed', 'MalformedExample', {
  infoJson: { kind: 'malformed', diagnosticIds: ['diag-f04-malformed'] },
  validation: 'malformed',
  diagnosticIds: ['diag-f04-malformed']
})
const f04b = snapshot('obs-f04-duplicate', 'DuplicateExample', {
  infoJson: { kind: 'duplicate-key', diagnosticIds: ['diag-f04-duplicate'] },
  validation: 'malformed',
  diagnosticIds: ['diag-f04-duplicate']
})
const f04 = fixture(
  'F-04',
  'malformed and duplicate-key synthetic parser results',
  [f04a, f04b],
  [
    diagnostic('diag-f04-malformed', 'MALFORMED_INFO_JSON', 'obs-f04-malformed'),
    diagnostic('diag-f04-duplicate', 'DUPLICATE_JSON_KEY', 'obs-f04-duplicate')
  ],
  'partial',
  ['empty-success-fallback', 'last-write-wins', 'metadata-classification']
)
const f05 = fixture(
  'F-05',
  'unknown Info.json fields',
  [
    snapshot('obs-f05', 'UnknownFields', {
      infoJson: parsedInfo(
        'UnknownFields',
        baseRule(),
        observedUnknownFields(
          ['FutureField', 'AnotherFutureField'],
          [
            { name: 'FutureField', value: { nested: ['preserved', 1, true] } },
            { name: 'AnotherFutureField', value: { enabled: false } }
          ]
        )
      )
    })
  ],
  [],
  'complete',
  ['unknown-field-preservation']
)
const f06 = fixture(
  'F-06',
  'non-canonical InstallRules field',
  [
    snapshot('obs-f06', 'LegacyRuleField', {
      infoJson: parsedInfo('LegacyRuleField', baseRule(), observedUnknownFields(['InstallRules'])),
      diagnosticIds: ['diag-f06-rule', 'diag-f06-schema']
    })
  ],
  [
    diagnostic('diag-f06-rule', 'NON_CANONICAL_INSTALL_RULE_FIELD', 'obs-f06'),
    diagnostic('diag-f06-schema', 'INSTALL_RULE_SCHEMA_UNKNOWN', 'obs-f06')
  ],
  'partial',
  ['InstallRules-alias', 'rule-execution']
)
const unknownRule = {
  kind: 'present' as const,
  value: {
    sourceField: 'InstallRule' as const,
    ruleCount: 1,
    provenance: ['UNKNOWN' as const],
    entries: [
      {
        type: 'unknown-type' as const,
        declaredServerTarget: 'true' as const,
        targetCount: { kind: 'unknown' as const },
        rawEntryDigest: unknownDigest
      }
    ]
  }
}
const f07 = fixture(
  'F-07',
  'unknown InstallRule type',
  [
    snapshot('obs-f07', 'UnknownRule', {
      target: 'windows-dedicated-server',
      infoJson: parsedInfo('UnknownRule', unknownRule),
      diagnosticIds: ['diag-f07-unsupported', 'diag-f07-schema']
    })
  ],
  [
    diagnostic('diag-f07-unsupported', 'INSTALL_RULE_UNSUPPORTED', 'obs-f07'),
    diagnostic('diag-f07-schema', 'INSTALL_RULE_SCHEMA_UNKNOWN', 'obs-f07')
  ],
  'partial',
  ['target-path-resolution', 'rule-execution', 'target-inference']
)
const f08 = fixture(
  'F-08',
  'ambiguous dependency declaration',
  [
    snapshot('obs-f08', 'DependencySource', {
      dependencies: [
        {
          declaredName: 'Core',
          state: 'ambiguous-candidate',
          candidateObservationIds: ['obs-core-a', 'obs-core-b'],
          diagnosticIds: ['diag-f08-dependency']
        }
      ],
      diagnosticIds: ['diag-f08-dependency', 'diag-f08-name']
    }),
    snapshot('obs-core-a', 'Core'),
    snapshot('obs-core-b', 'Core')
  ],
  [
    diagnostic('diag-f08-dependency', 'DEPENDENCY_AMBIGUOUS', 'obs-f08'),
    diagnostic('diag-f08-name', 'PACKAGE_NAME_AMBIGUOUS', 'obs-f08')
  ],
  'partial',
  ['dependency-selection', 'version-satisfaction', 'install-order']
)
const f09 = fixture(
  'F-09',
  'unsupported utoc/ucas container observation',
  [
    snapshot('obs-f09', 'ContainerGroup', {
      technology: ['unknown'],
      artifacts: [
        {
          grouping: 'unsupported-container-group',
          memberCount: 2,
          memberDigests: [knownDigestA, knownDigestB]
        }
      ],
      diagnosticIds: ['diag-f09-artifact']
    })
  ],
  [diagnostic('diag-f09-artifact', 'UNSUPPORTED_ARTIFACT', 'obs-f09')],
  'partial',
  ['IoStore-parsing', 'individual-archive-management', 'ownership-classification']
)
const f10 = fixture(
  'F-10',
  'loose manual PAK with unknown ownership',
  [
    snapshot('obs-f10', 'ManualPak', {
      identity: observationIdentity(
        'obs-f10',
        candidate('steam-client', 'manual-install', 'f10', 'ManualPak', {
          directory: 'manual-example.pak'
        })
      ),
      provenance: ['manual-install'],
      technology: ['pak'],
      authority: {
        deploymentContext: 'unknown',
        ownershipEvidence: 'user-supplied-root-only',
        externalManagement: 'external-loader',
        externalDeletion: 'external-loader-or-operator',
        palguardOperation: 'none'
      },
      artifacts: [
        {
          grouping: 'loose-manual-artifact',
          memberCount: 1,
          memberDigests: [knownDigestA]
        }
      ],
      diagnosticIds: ['diag-f10-owner', 'diag-f10-artifact']
    })
  ],
  [
    diagnostic('diag-f10-owner', 'OWNERSHIP_UNKNOWN', 'obs-f10'),
    diagnostic('diag-f10-artifact', 'UNSUPPORTED_ARTIFACT', 'obs-f10')
  ],
  'partial',
  ['Workshop-ownership', 'pak-parsing', 'delete']
)
const f11 = fixture(
  'F-11',
  'observed InstallManifest with unknown schema',
  [
    snapshot('obs-f11', 'ManifestObserved', {
      target: 'windows-dedicated-server',
      installManifest: {
        kind: 'observed-artifact',
        schema: 'unknown',
        manifestAuthorityKnowledge: 'unknown',
        ownershipProof: 'unknown',
        uninstallAuthority: 'unknown',
        rollbackAuthority: 'unknown',
        recoveryAuthority: 'unknown',
        digest: unknownDigest,
        byteSize: { kind: 'present', value: 120 }
      },
      authority: { ...baseAuthority, deploymentContext: 'official-loader-destination' },
      diagnosticIds: ['diag-f11-schema', 'diag-f11-authority']
    })
  ],
  [
    diagnostic('diag-f11-schema', 'INSTALL_MANIFEST_SCHEMA_UNKNOWN', 'obs-f11'),
    diagnostic('diag-f11-authority', 'INSTALL_MANIFEST_AUTHORITY_UNKNOWN', 'obs-f11')
  ],
  'partial',
  ['manifest-authority', 'rollback', 'uninstall']
)
const f12Candidates = [
  candidate('steam-client', 'official-workshop', 'f12', 'Residual', { withWorkshop: true }),
  candidate('steam-client', 'unknown', 'f12-residual', 'Residual', {
    directory: 'residual-candidate'
  })
]
const f12 = fixture(
  'F-12',
  'unsubscribed residual candidate',
  [
    snapshot('obs-f12', 'Residual', {
      identity: ambiguousIdentity(f12Candidates, ['diag-f12-owner']),
      provenance: ['official-workshop', 'unknown'],
      lifecycle: 'unsubscribed-residual',
      authority: { ...baseAuthority, ownershipEvidence: 'conflicting' },
      diagnosticIds: ['diag-f12-owner']
    })
  ],
  [diagnostic('diag-f12-owner', 'OWNERSHIP_UNKNOWN', 'obs-f12')],
  'partial',
  ['stable-key', 'cleanup', 'delete']
)
const f13 = fixture(
  'F-13',
  'downloading/updating package',
  [
    snapshot('obs-f13', 'Updating', {
      availability: 'downloading',
      processRace: 'update-in-progress',
      packageContentSnapshotDigest: unknownDigest,
      diagnosticIds: ['diag-f13-unstable']
    })
  ],
  [diagnostic('diag-f13-unstable', 'PACKAGE_STATE_UNSTABLE', 'obs-f13')],
  'partial',
  ['stable-snapshot', 'content-dependent-parsing', 'mutation']
)
const f14Rule = {
  kind: 'present' as const,
  value: {
    sourceField: 'InstallRule' as const,
    ruleCount: 1,
    provenance: ['REPOSITORY_CONFIRMED' as const],
    entries: [
      {
        type: 'known-type' as const,
        declaredServerTarget: 'true' as const,
        targetCount: { kind: 'unknown' as const },
        rawEntryDigest: unknownDigest
      }
    ]
  }
}
const f14 = fixture(
  'F-14',
  'client/server target mismatch',
  [
    snapshot('obs-f14', 'ServerDeclaration', {
      target: 'steam-client',
      infoJson: parsedInfo('ServerDeclaration', f14Rule),
      diagnosticIds: ['diag-f14-target']
    })
  ],
  [diagnostic('diag-f14-target', 'TARGET_MISMATCH', 'obs-f14')],
  'partial',
  ['target-auto-correction', 'IsServer-target-authority']
)
const f15 = fixture(
  'F-15',
  'contradictory evidence',
  [
    snapshot('obs-f15', 'Contradiction', {
      identity: ambiguousIdentity(
        [
          candidate('steam-client', 'official-workshop', 'f15-a', 'Contradiction', {
            withWorkshop: true
          }),
          candidate('steam-client', 'manual-install', 'f15-b', 'Contradiction', {
            directory: 'conflicting-observation',
            contentDigest: knownDigestB
          })
        ],
        ['diag-f15-contradiction', 'diag-f15-collision']
      ),
      provenance: ['official-workshop', 'manual-install'],
      authority: { ...baseAuthority, ownershipEvidence: 'conflicting' },
      diagnosticIds: ['diag-f15-contradiction', 'diag-f15-collision']
    })
  ],
  [
    diagnostic('diag-f15-contradiction', 'CONTRADICTORY_EVIDENCE', 'obs-f15'),
    diagnostic('diag-f15-collision', 'PACKAGE_IDENTITY_COLLISION', 'obs-f15')
  ],
  'partial',
  ['identity-winner', 'ownership-upgrade', 'merge', 'mutation']
)
const f16 = fixture(
  'F-16',
  'completely unknown artifact',
  [
    snapshot('obs-f16', 'UnknownArtifact', {
      identity: observationIdentity(
        'obs-f16',
        candidate('windows-dedicated-server', 'unknown', 'f16', 'UnknownArtifact', {
          directory: 'unknown-artifact'
        })
      ),
      target: 'windows-dedicated-server',
      provenance: ['unknown'],
      technology: ['unknown'],
      packageContentSnapshotDigest: { kind: 'not-observed' },
      infoJson: { kind: 'not-observed' },
      authority: baseAuthority,
      support: 'unknown',
      validation: 'not-observed',
      availability: 'unknown',
      lifecycle: 'not-observed',
      processRace: 'unknown',
      artifacts: [
        {
          grouping: 'ownership-unknown-artifact',
          memberCount: 1,
          memberDigests: [{ kind: 'not-observed' }]
        }
      ],
      diagnosticIds: ['diag-f16-artifact', 'diag-f16-owner']
    })
  ],
  [
    diagnostic('diag-f16-artifact', 'UNSUPPORTED_ARTIFACT', 'obs-f16'),
    diagnostic('diag-f16-owner', 'OWNERSHIP_UNKNOWN', 'obs-f16')
  ],
  'partial',
  ['stable-key', 'metadata-classification', 'ownership', 'all-mutation']
)

const expectedFacts = (
  observationId: string,
  target: TargetKind,
  provenance: readonly PackageProvenance[],
  technology: readonly ModTechnology[],
  identityKind: PackageIdentity['kind'],
  authority: AuthoritySummary,
  support: SupportState,
  validation: ValidationState,
  availability: AvailabilityState,
  lifecycle: LifecycleObservation,
  processRace: ProcessRaceState,
  infoJsonKind: InfoJsonParseResult['kind'],
  artifactGroupings: readonly ArtifactGroupingState[],
  diagnosticCodes: readonly DiagnosticCode[]
): ExpectedPackageFacts => ({
  observationId,
  target,
  provenance,
  technology,
  identityKind,
  authority,
  support,
  validation,
  availability,
  lifecycle,
  processRace,
  infoJsonKind,
  artifactGroupings,
  diagnosticCodes
})

const expectedPackageFactsByFixture: Readonly<Record<string, readonly ExpectedPackageFacts[]>> = {
  'F-01': [
    expectedFacts(
      'obs-f01',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      {
        deploymentContext: 'steam-source-destination',
        ownershipEvidence: 'steam-managed-source-observed',
        externalManagement: 'steam',
        externalDeletion: 'steam-or-platform-owner',
        palguardOperation: 'none'
      },
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      []
    )
  ],
  'F-02': [
    expectedFacts(
      'obs-f02',
      'windows-dedicated-server',
      ['official-workshop'],
      ['pak'],
      'stable',
      { ...baseAuthority, deploymentContext: 'official-loader-destination' },
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['INSTALL_MANIFEST_SCHEMA_UNKNOWN', 'INSTALL_MANIFEST_AUTHORITY_UNKNOWN']
    )
  ],
  'F-03': [
    expectedFacts(
      'obs-f03-a',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['PACKAGE_NAME_AMBIGUOUS']
    ),
    expectedFacts(
      'obs-f03-b',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['PACKAGE_NAME_AMBIGUOUS']
    )
  ],
  'F-04': [
    expectedFacts(
      'obs-f04-malformed',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'malformed',
      'available',
      'subscribed',
      'stable',
      'malformed',
      ['package-associated-opaque-artifact'],
      ['MALFORMED_INFO_JSON']
    ),
    expectedFacts(
      'obs-f04-duplicate',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'malformed',
      'available',
      'subscribed',
      'stable',
      'duplicate-key',
      ['package-associated-opaque-artifact'],
      ['DUPLICATE_JSON_KEY']
    )
  ],
  'F-05': [
    expectedFacts(
      'obs-f05',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      []
    )
  ],
  'F-06': [
    expectedFacts(
      'obs-f06',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['NON_CANONICAL_INSTALL_RULE_FIELD', 'INSTALL_RULE_SCHEMA_UNKNOWN']
    )
  ],
  'F-07': [
    expectedFacts(
      'obs-f07',
      'windows-dedicated-server',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['INSTALL_RULE_UNSUPPORTED', 'INSTALL_RULE_SCHEMA_UNKNOWN']
    )
  ],
  'F-08': [
    expectedFacts(
      'obs-f08',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['DEPENDENCY_AMBIGUOUS', 'PACKAGE_NAME_AMBIGUOUS']
    ),
    expectedFacts(
      'obs-core-a',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      []
    ),
    expectedFacts(
      'obs-core-b',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      []
    )
  ],
  'F-09': [
    expectedFacts(
      'obs-f09',
      'steam-client',
      ['official-workshop'],
      ['unknown'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['unsupported-container-group'],
      ['UNSUPPORTED_ARTIFACT']
    )
  ],
  'F-10': [
    expectedFacts(
      'obs-f10',
      'steam-client',
      ['manual-install'],
      ['pak'],
      'observation-only',
      {
        deploymentContext: 'unknown',
        ownershipEvidence: 'user-supplied-root-only',
        externalManagement: 'external-loader',
        externalDeletion: 'external-loader-or-operator',
        palguardOperation: 'none'
      },
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['loose-manual-artifact'],
      ['OWNERSHIP_UNKNOWN', 'UNSUPPORTED_ARTIFACT']
    )
  ],
  'F-11': [
    expectedFacts(
      'obs-f11',
      'windows-dedicated-server',
      ['official-workshop'],
      ['pak'],
      'stable',
      { ...baseAuthority, deploymentContext: 'official-loader-destination' },
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['INSTALL_MANIFEST_SCHEMA_UNKNOWN', 'INSTALL_MANIFEST_AUTHORITY_UNKNOWN']
    )
  ],
  'F-12': [
    expectedFacts(
      'obs-f12',
      'steam-client',
      ['official-workshop', 'unknown'],
      ['pak'],
      'ambiguous',
      { ...baseAuthority, ownershipEvidence: 'conflicting' },
      'supported',
      'valid-looking',
      'available',
      'unsubscribed-residual',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['OWNERSHIP_UNKNOWN']
    )
  ],
  'F-13': [
    expectedFacts(
      'obs-f13',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'downloading',
      'subscribed',
      'update-in-progress',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['PACKAGE_STATE_UNSTABLE']
    )
  ],
  'F-14': [
    expectedFacts(
      'obs-f14',
      'steam-client',
      ['official-workshop'],
      ['pak'],
      'stable',
      baseAuthority,
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['TARGET_MISMATCH']
    )
  ],
  'F-15': [
    expectedFacts(
      'obs-f15',
      'steam-client',
      ['official-workshop', 'manual-install'],
      ['pak'],
      'ambiguous',
      { ...baseAuthority, ownershipEvidence: 'conflicting' },
      'supported',
      'valid-looking',
      'available',
      'subscribed',
      'stable',
      'parsed',
      ['package-associated-opaque-artifact'],
      ['CONTRADICTORY_EVIDENCE', 'PACKAGE_IDENTITY_COLLISION']
    )
  ],
  'F-16': [
    expectedFacts(
      'obs-f16',
      'windows-dedicated-server',
      ['unknown'],
      ['unknown'],
      'observation-only',
      baseAuthority,
      'unknown',
      'not-observed',
      'unknown',
      'not-observed',
      'unknown',
      'not-observed',
      ['ownership-unknown-artifact'],
      ['UNSUPPORTED_ARTIFACT', 'OWNERSHIP_UNKNOWN']
    )
  ]
}

const rawStage2bFixtures: readonly Omit<SyntheticFixture, 'expectedPackageFacts'>[] = [
  f01,
  f02,
  f03,
  f04,
  f05,
  f06,
  f07,
  f08,
  f09,
  f10,
  f11,
  f12,
  f13,
  f14,
  f15,
  f16
]

export const stage2bFixtures: readonly SyntheticFixture[] = rawStage2bFixtures.map((item) => {
  const facts = expectedPackageFactsByFixture[item.fixtureId]
  if (facts === undefined) throw new Error(`Missing expected package facts for ${item.fixtureId}`)
  return { ...item, expectedPackageFacts: facts }
})
