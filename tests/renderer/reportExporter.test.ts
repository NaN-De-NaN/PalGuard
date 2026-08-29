import assert from 'node:assert/strict'
import test from 'node:test'
import {
  createDiagnosticReportModel,
  DIAGNOSTIC_REPORT_VERSION,
  renderDiagnosticReportJson,
  renderDiagnosticReportMarkdown
} from '../../src/renderer/src/reportExporter.ts'
import type { ScanResult } from '../../src/renderer/src/diagnosticPresenter.ts'

function fixture(): ScanResult {
  return {
    version: 'mvp3.scan-result.v1',
    target: 'C:\\Palworld\\SteamLibrary',
    complete: false,
    diagnostics: ['UNKNOWN', 'UNSUPPORTED', 'C:\\private\\authority-token'],
    limits: { maxObservations: 128, observationsReturned: 1 },
    observations: [
      {
        id: 'obs-content-paks-0',
        relativePath: 'Pal\\Content\\Paks\\mystery.pak',
        kind: 'pak',
        status: 'observed',
        area: 'content-paks',
        byteSize: 42
      }
    ],
    inventory: {
      complete: false,
      diagnostics: ['MALFORMED', 'DETECTOR_AREA_INCOMPLETE:Pal\\Binaries'],
      items: [
        {
          id: 'unknown:pal\\content\\paks\\mystery.pak',
          technologyCandidate: 'unknown',
          relativePath: 'Pal\\Content\\Paks\\mystery.pak',
          kind: 'pak',
          validationState: 'unknown',
          evidenceSummary: 'candidate observed at C:\\Palworld\\private\\mystery.pak',
          diagnostics: ['UNKNOWN']
        }
      ],
      relationships: [
        {
          id: 'requires:palschema:pal\\binaries\\win64\\ue4ss:layout',
          relation: 'REQUIRES',
          sourceRef: 'palschema:pal\\binaries\\win64\\ue4ss\\mods\\palschema',
          targetRef: 'Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini',
          status: 'observed',
          evidenceSummary:
            'bounded relationship evidence observed at C:\\Palworld\\private\\relationship',
          diagnostics: ['MISSING_PREREQUISITE_CANDIDATE']
        }
      ],
      detectors: [
        {
          detector: 'workshop',
          status: 'unsupported',
          items: [],
          diagnostics: ['UNSUPPORTED']
        }
      ]
    }
  }
}

test('maps the bounded scan result into both report formats', () => {
  const result = fixture()
  const model = createDiagnosticReportModel(result, '2026-08-29T00:00:00.000Z')
  const json = renderDiagnosticReportJson(result, '2026-08-29T00:00:00.000Z')
  const markdown = renderDiagnosticReportMarkdown(result, '2026-08-29T00:00:00.000Z')

  assert.equal(model.reportVersion, DIAGNOSTIC_REPORT_VERSION)
  assert.equal(model.generatedAtUtc, '2026-08-29T00:00:00.000Z')
  const exported = JSON.parse(json) as {
    scan: {
      inventory: {
        items: readonly { validationState: string }[]
        relationships: readonly [
          {
            id: string
            relation: string
            status: string
            sourceRef: string
            targetRef: string
            evidenceSummary: string
            diagnostics: readonly string[]
          }
        ]
      }
    }
  }
  assert.equal(exported.scan.inventory.items[0].validationState, 'unknown')
  assert.deepEqual(exported.scan.inventory.relationships[0], {
    id: 'requires:palschema:pal\\binaries\\win64\\ue4ss:layout',
    relation: 'REQUIRES',
    status: 'observed',
    sourceRef: 'palschema:pal\\binaries\\win64\\ue4ss\\mods\\palschema',
    targetRef: 'Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini',
    evidenceSummary: 'bounded relationship evidence observed at [absolute path redacted]',
    diagnostics: ['MISSING_PREREQUISITE_CANDIDATE']
  })
  assert.match(markdown, /# PalGuard Diagnostic Report/)
  assert.match(markdown, /mystery\.pak/)
  assert.match(markdown, /content-paks/)
  assert.match(markdown, /UNSUPPORTED/)
  assert.match(markdown, /Detector Status/)
  assert.match(markdown, /Observations/)
  assert.match(markdown, /## Relationships/)
  assert.match(markdown, /Relation:/)
  assert.match(markdown, /Status:/)
  assert.match(markdown, /Source:/)
  assert.match(markdown, /Target:/)
  assert.match(markdown, /Evidence:/)
  assert.match(markdown, /Diagnostics:/)
  assert.match(markdown, /MemberVariableLayout\.ini/)
  assert.match(markdown, /observed diagnostic evidence only/)
})

test('keeps the report authority ceiling and redacts absolute paths', () => {
  const serialized = JSON.stringify(createDiagnosticReportModel(fixture(), '2026-08-29T00:00:00.000Z'))

  assert.doesNotMatch(serialized, /candidateRoot|rootLocator|authorityToken|saveData/i)
  assert.doesNotMatch(serialized, /C:\\\\Palworld|C:\\\\private/)
  assert.match(serialized, /absolute path redacted/)
  assert.match(serialized, /Pal\\\\Content\\\\Paks\\\\mystery\.pak/)
  assert.match(serialized, /bounded relationship evidence/)
})
