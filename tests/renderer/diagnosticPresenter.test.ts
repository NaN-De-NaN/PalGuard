import assert from 'node:assert/strict'
import test from 'node:test'
import {
  collectDiagnostics,
  humanizeScanError,
  inventoryEmptyMessage,
  presentRelationshipRelation,
  presentRelationshipStatus,
  presentStatus,
  presentTechnology,
  type ScanResult
} from '../../src/renderer/src/diagnosticPresenter.ts'

function fixture(overrides: Partial<ScanResult> = {}): ScanResult {
  return {
    version: 'mvp3.scan-result.v1',
    target: 'C:\\Palworld',
    complete: true,
    observations: [],
    diagnostics: [],
    limits: { maxObservations: 128, observationsReturned: 0 },
    inventory: { complete: true, items: [], diagnostics: [], detectors: [], relationships: [] },
    ...overrides
  }
}

test('presents all important diagnostic states without dropping technical codes', () => {
  const result = fixture({
    diagnostics: [
      'AMBIGUOUS',
      'DUPLICATE_LOADER_CANDIDATE',
      'MALFORMED_LAYOUT',
      'UNKNOWN',
      'WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE'
    ]
  })
  const diagnostics = collectDiagnostics(result)
  assert.deepEqual(
    diagnostics.map((diagnostic) => diagnostic.code),
    result.diagnostics
  )
  assert.ok(diagnostics.every((diagnostic) => diagnostic.title.length > 0))
  assert.ok(diagnostics.some((diagnostic) => diagnostic.description.includes('Workshop')))
})

test('keeps an empty successful scan distinct from a partial or failed scan', () => {
  const result = fixture()
  assert.equal(result.complete, true)
  assert.equal(result.inventory.complete, true)
  assert.deepEqual(collectDiagnostics(result), [])
  assert.equal(
    inventoryEmptyMessage(result.inventory.items.length, result.inventory.items.length),
    '対象範囲ではMOD候補が見つかりませんでした。'
  )
  assert.equal(inventoryEmptyMessage(1, 0), '条件に一致する候補はありません。')
  assert.deepEqual(humanizeScanError('UNEXPECTED_NATIVE_ERROR: helper stopped'), {
    code: 'UNEXPECTED_NATIVE_ERROR',
    message: 'helper stopped'
  })
})

test('collects detector and item diagnostics once for partial results', () => {
  const result = fixture({
    complete: false,
    diagnostics: ['LIMIT_EXCEEDED'],
    inventory: {
      complete: false,
      diagnostics: ['MALFORMED_LAYOUT'],
      detectors: [
        {
          detector: 'workshop',
          status: 'unsupported',
          items: [],
          diagnostics: ['WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE']
        }
      ],
      items: [
        {
          id: 'mystery',
          technologyCandidate: 'unknown',
          relativePath: 'Pal\\Content\\Paks\\mystery.pak',
          kind: 'file',
          validationState: 'unknown',
          evidenceSummary: 'candidate',
          diagnostics: ['UNKNOWN']
        }
      ],
      relationships: []
    }
  })
  const codes = collectDiagnostics(result).map((diagnostic) => diagnostic.code)
  assert.deepEqual(codes, [
    'LIMIT_EXCEEDED',
    'MALFORMED_LAYOUT',
    'WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE',
    'UNKNOWN'
  ])
})

test('translates technology, status, and backend errors for the UI', () => {
  assert.equal(presentTechnology('manual-pak'), '手動 PAK')
  assert.equal(presentTechnology('unknown'), '未分類')
  assert.equal(presentStatus('structurally-observed'), '構造を確認')
  assert.deepEqual(humanizeScanError('ROOT_VALIDATION_FAILED: unsafe root'), {
    code: 'ROOT_VALIDATION_FAILED',
    message: '選択したフォルダーを安全にPalworldとして確認できませんでした。'
  })
})

test('presents relationship classes and evidence states without conflict claims', () => {
  assert.equal(presentRelationshipRelation('REQUIRES'), '前提候補')
  assert.equal(presentRelationshipRelation('OVERLAP_CANDIDATE'), '重複・競合候補の根拠')
  assert.equal(presentRelationshipRelation('UNRESOLVED_RELATION'), '関係を確定できません')
  assert.equal(presentRelationshipStatus('observed'), '根拠を確認')
  assert.equal(presentRelationshipStatus('missing'), '必要候補を未確認')
  assert.equal(presentRelationshipStatus('unresolved'), '判定保留')
})

test('presents derived load-order cycle diagnostics with explanatory copy', () => {
  const result = fixture({
    inventory: {
      complete: true,
      diagnostics: [],
      detectors: [],
      items: [
        {
          id: 'A',
          technologyCandidate: 'unknown',
          relativePath: 'A.pak',
          kind: 'pak',
          validationState: 'observed',
          evidenceSummary: 'observed',
          diagnostics: []
        },
        {
          id: 'B',
          technologyCandidate: 'unknown',
          relativePath: 'B.pak',
          kind: 'pak',
          validationState: 'observed',
          evidenceSummary: 'observed',
          diagnostics: []
        }
      ],
      relationships: [
        {
          id: 'a-requires-b',
          relation: 'REQUIRES',
          sourceRef: 'A',
          targetRef: 'B',
          status: 'observed',
          evidenceSummary: 'observed',
          diagnostics: []
        },
        {
          id: 'b-requires-a',
          relation: 'REQUIRES',
          sourceRef: 'B',
          targetRef: 'A',
          status: 'observed',
          evidenceSummary: 'observed',
          diagnostics: []
        }
      ]
    }
  })

  const diagnostics = collectDiagnostics(result)
  assert.deepEqual(
    diagnostics.map((diagnostic) => diagnostic.code),
    ['ORDER_CONSTRAINT_CYCLE', 'AUTO_RECOMMENDATION_BLOCKED']
  )
  assert.match(diagnostics[0].description, /循環/)
  assert.match(diagnostics[1].description, /自動で順序を決めていません/)
})
