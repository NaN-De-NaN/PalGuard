import type {
  DetectorResult,
  InventoryItem,
  Observation,
  RelationshipEvidence,
  ScanResult
} from './diagnosticPresenter'
import { analyzeLoadOrder, type LoadOrderAnalysis } from './loadOrderAnalysis.ts'

export const DIAGNOSTIC_REPORT_VERSION = 'palguard.diagnostic-report.v1'

const SAFETY_NOTICE =
  'This report records observed diagnostic evidence only. It does not establish MOD ownership, runtime enablement, compatibility certainty, safe-to-delete authority, or mutation authorization.'

export interface DiagnosticReportModel {
  readonly reportVersion: typeof DIAGNOSTIC_REPORT_VERSION
  readonly generatedAtUtc: string
  readonly scan: {
    readonly version: string
    readonly target: string
    readonly complete: boolean
    readonly observations: readonly Observation[]
    readonly diagnostics: readonly string[]
    readonly limits: ScanResult['limits']
    readonly inventory: {
      readonly complete: boolean
      readonly items: readonly InventoryItem[]
      readonly diagnostics: readonly string[]
      readonly detectors: readonly DetectorResult[]
      readonly relationships: readonly RelationshipEvidence[]
      readonly loadOrderAnalysis: LoadOrderAnalysis
    }
  }
  readonly safetyNotice: string
}

function redactAbsolutePaths(value: string): string {
  return value
    .replace(/(?:[A-Za-z]:[\\/]|\\\\)[^"'<>|`\r\n;,)\]]*/g, '[absolute path redacted]')
    .replace(
      /(^|[\s([{])\/(?:Users|home|var|tmp|mnt|opt|private|Volumes|Applications)(?:[\\/][^"'<>|`\r\n;,)\]]*)*/gi,
      '$1[absolute path redacted]'
    )
}

function redact(value: string): string {
  return redactAbsolutePaths(value)
}

function redactItem(item: InventoryItem): InventoryItem {
  return {
    id: redact(item.id),
    technologyCandidate: redact(item.technologyCandidate),
    relativePath: redact(item.relativePath),
    kind: redact(item.kind),
    validationState: redact(item.validationState),
    evidenceSummary: redact(item.evidenceSummary),
    diagnostics: item.diagnostics.map(redact)
  }
}

function redactDetector(detector: DetectorResult): DetectorResult {
  return {
    detector: redact(detector.detector),
    status: detector.status,
    items: detector.items.map(redactItem),
    diagnostics: detector.diagnostics.map(redact)
  }
}

function redactRelationship(relationship: RelationshipEvidence): RelationshipEvidence {
  return {
    id: redact(relationship.id),
    relation: redact(relationship.relation),
    sourceRef: redact(relationship.sourceRef),
    targetRef: redact(relationship.targetRef),
    status: redact(relationship.status),
    evidenceSummary: redact(relationship.evidenceSummary),
    diagnostics: relationship.diagnostics.map(redact)
  }
}

function redactObservation(observation: Observation): Observation {
  return {
    id: redact(observation.id),
    relativePath: redact(observation.relativePath),
    kind: redact(observation.kind),
    status: redact(observation.status),
    area: redact(observation.area),
    byteSize: observation.byteSize
  }
}

function redactLoadOrderAnalysis(analysis: LoadOrderAnalysis): LoadOrderAnalysis {
  return {
    currentOrderStatus: analysis.currentOrderStatus,
    hardConstraints: analysis.hardConstraints.map((constraint) => ({
      id: redact(constraint.id),
      beforeRef: redact(constraint.beforeRef),
      afterRef: redact(constraint.afterRef),
      relationshipId: redact(constraint.relationshipId),
      evidenceSummary: redact(constraint.evidenceSummary)
    })),
    unresolvedRelationshipIds: analysis.unresolvedRelationshipIds.map(redact),
    orderCandidate: analysis.orderCandidate.map(redact),
    multipleValidOrders: analysis.multipleValidOrders,
    diagnostics: analysis.diagnostics.map(redact)
  }
}

export function createDiagnosticReportModel(
  result: ScanResult,
  generatedAtUtc = new Date().toISOString()
): DiagnosticReportModel {
  const loadOrderAnalysis = analyzeLoadOrder(result.inventory)
  return {
    reportVersion: DIAGNOSTIC_REPORT_VERSION,
    generatedAtUtc,
    scan: {
      version: redact(result.version),
      target: redact(result.target),
      complete: result.complete,
      observations: result.observations.map(redactObservation),
      diagnostics: result.diagnostics.map(redact),
      limits: { ...result.limits },
      inventory: {
        complete: result.inventory.complete,
        items: result.inventory.items.map(redactItem),
        diagnostics: result.inventory.diagnostics.map(redact),
        detectors: result.inventory.detectors.map(redactDetector),
        relationships: result.inventory.relationships.map(redactRelationship),
        loadOrderAnalysis: redactLoadOrderAnalysis(loadOrderAnalysis)
      }
    },
    safetyNotice: SAFETY_NOTICE
  }
}

function markdownInline(value: string): string {
  return value.replace(/`/g, '\\`').replace(/\r?\n/g, ' ')
}

function markdownCode(value: string): string {
  return `\`${markdownInline(value)}\``
}

function markdownList(values: readonly string[]): string {
  return values.length === 0 ? '- なし' : values.map((value) => `- ${markdownInline(value)}`).join('\n')
}

function renderInventoryItem(item: InventoryItem): string {
  return [
    `### ${markdownInline(item.id)}`,
    '',
    `- Technology: ${markdownCode(item.technologyCandidate)}`,
    `- State: ${markdownCode(item.validationState)}`,
    `- Location: ${markdownCode(item.relativePath)}`,
    `- Kind: ${markdownCode(item.kind)}`,
    `- Evidence: ${markdownInline(item.evidenceSummary)}`,
    '- Diagnostics:',
    markdownList(item.diagnostics),
    ''
  ].join('\n')
}

function renderRelationship(relationship: RelationshipEvidence): string {
  return [
    `### ${markdownInline(relationship.id)}`,
    '',
    `- Relation: ${markdownCode(relationship.relation)}`,
    `- Status: ${markdownCode(relationship.status)}`,
    `- Source: ${markdownCode(relationship.sourceRef)}`,
    `- Target: ${markdownCode(relationship.targetRef)}`,
    `- Evidence: ${markdownInline(relationship.evidenceSummary)}`,
    '- Diagnostics:',
    markdownList(relationship.diagnostics),
    ''
  ].join('\n')
}

function renderLoadOrderAnalysis(analysis: LoadOrderAnalysis): string {
  const constraints = analysis.hardConstraints.length
    ? analysis.hardConstraints
        .map(
          (constraint) =>
            `- ${markdownCode(constraint.beforeRef)} before ${markdownCode(constraint.afterRef)} (${markdownCode(constraint.relationshipId)}): ${markdownInline(constraint.evidenceSummary)}`
        )
        .join('\n')
    : '- なし'
  const candidate = analysis.orderCandidate.length
    ? analysis.orderCandidate.map((itemId, index) => `${index + 1}. ${markdownCode(itemId)}`).join('\n')
    : '- なし'

  return [
    '## Load Order Analysis',
    '',
    `- Current order status: ${markdownCode(analysis.currentOrderStatus)}`,
    `- Hard constraints: ${analysis.hardConstraints.length}`,
    `- Unresolved relationship IDs: ${analysis.unresolvedRelationshipIds.length}`,
    `- Multiple valid orders: ${analysis.multipleValidOrders}`,
    '',
    '### Hard constraints',
    '',
    constraints,
    '',
    '### Unresolved relationship IDs',
    '',
    markdownList(analysis.unresolvedRelationshipIds),
    '',
    '### Order candidate',
    '',
    candidate,
    '',
    '### Diagnostics',
    '',
    markdownList(analysis.diagnostics),
    ''
  ].join('\n')
}

export function renderDiagnosticReportMarkdown(
  result: ScanResult,
  generatedAtUtc?: string
): string {
  const model = createDiagnosticReportModel(result, generatedAtUtc)
  const { scan } = model
  const status = scan.complete && scan.inventory.complete ? 'complete' : 'partial'
  const detectors = scan.inventory.detectors.length
    ? scan.inventory.detectors
        .map(
          (detector) =>
            `- ${markdownCode(detector.detector)}: ${markdownCode(detector.status)} (${detector.items.length} items)\n  Diagnostics:\n${markdownList(detector.diagnostics)}`
        )
        .join('\n')
    : '- なし'
  const observations = scan.observations.length
    ? scan.observations
        .map(
          (observation) =>
            `- ${markdownCode(observation.id)}: ${markdownCode(observation.relativePath)} — ${markdownCode(observation.kind)}, ${markdownCode(observation.status)}, ${markdownCode(observation.area)}, ${observation.byteSize} bytes`
        )
        .join('\n')
    : '- なし'

  return [
    '# PalGuard Diagnostic Report',
    '',
    `Generated: ${markdownCode(model.generatedAtUtc)}`,
    `Target: ${markdownCode(scan.target)}`,
    `Status: ${markdownCode(status)}`,
    '',
    '## Summary',
    '',
    `- Report version: ${markdownCode(model.reportVersion)}`,
    `- Scan result version: ${markdownCode(scan.version)}`,
    `- Complete: ${scan.complete}`,
    `- Inventory complete: ${scan.inventory.complete}`,
    `- Inventory items: ${scan.inventory.items.length}`,
    `- Observations: ${scan.limits.observationsReturned} / ${scan.limits.maxObservations}`,
    '',
    '## Diagnostics',
    '',
    markdownList(scan.diagnostics),
    '',
    '### Inventory diagnostics',
    '',
    markdownList(scan.inventory.diagnostics),
    '',
    '## Inventory',
    '',
    scan.inventory.items.length
      ? scan.inventory.items.map(renderInventoryItem).join('\n')
      : '- なし\n',
    '## Relationships',
    '',
    scan.inventory.relationships.length
      ? scan.inventory.relationships.map(renderRelationship).join('\n')
      : '- なし\n',
    renderLoadOrderAnalysis(model.scan.inventory.loadOrderAnalysis),
    '## Detector Status',
    '',
    detectors,
    '',
    '## Observations',
    '',
    observations,
    '',
    '## Safety Notice',
    '',
    model.safetyNotice,
    ''
  ].join('\n')
}

export function renderDiagnosticReportJson(result: ScanResult, generatedAtUtc?: string): string {
  return `${JSON.stringify(createDiagnosticReportModel(result, generatedAtUtc), null, 2)}\n`
}
