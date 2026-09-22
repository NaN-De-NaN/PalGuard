import assert from 'node:assert/strict'
import test from 'node:test'
import {
  collectDiagnostics,
  humanizeScanError,
  inventoryEmptyMessage,
  presentDiagnostic,
  presentInventoryItemAction,
  presentInventoryItemMeaning,
  presentInventoryItemName,
  presentRelationshipConclusion,
  presentRelationshipDirection,
  presentRelationshipEndpoint,
  presentRelationshipAssessment,
  presentRelationshipRelation,
  presentRelationshipStatus,
  presentRelationshipStateLabel,
  presentRelationshipSummaries,
  presentRelationshipSummaryAction,
  presentRelationshipSummaryAssessment,
  presentRelationshipSummaryConclusion,
  presentRelationshipUnverified,
  presentStatus,
  presentTechnology,
  presentUnknownItemExplanation,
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
      'WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE',
      'MANUAL_PAK_STATE_COLLISION_CANDIDATE'
    ]
  })
  const diagnostics = collectDiagnostics(result)
  assert.deepEqual(
    diagnostics.map((diagnostic) => diagnostic.code),
    result.diagnostics
  )
  assert.ok(diagnostics.every((diagnostic) => diagnostic.title.length > 0))
  assert.ok(diagnostics.some((diagnostic) => diagnostic.description.includes('Workshop')))
  assert.ok(
    diagnostics.some((diagnostic) => diagnostic.code === 'MANUAL_PAK_STATE_COLLISION_CANDIDATE')
  )
})

test('gives every diagnostic a read-only next action for the result card', () => {
  const codes = [
    'AMBIGUOUS',
    'DUPLICATE_LOADER_CANDIDATE',
    'MALFORMED_LAYOUT',
    'WORKSHOP_REAL_PATH_REQUIRES_NEW_READ_SCOPE',
    'WORKSHOP_EXTERNAL_SCOPE_UNAVAILABLE',
    'UNKNOWN',
    'MISSING_PREREQUISITE_CANDIDATE',
    'MANUAL_PAK_STATE_COLLISION_CANDIDATE',
    'ORDER_CONSTRAINT_CYCLE',
    'AUTO_RECOMMENDATION_BLOCKED',
    'LIMIT_EXCEEDED',
    'DETECTOR_AREA_INCOMPLETE:workshop'
  ]

  for (const code of codes) {
    const diagnostic = presentDiagnostic(code)
    assert.ok(diagnostic.title.length > 0)
    assert.ok(diagnostic.description.length > 0)
    assert.ok(diagnostic.action.length > 0)
    assert.doesNotMatch(
      diagnostic.action,
      /削除してください|変更してください|無効化してください|有効化してください|再インストールしてください/
    )
  }
})

test('gives inventory results a meaning and a bounded next action', () => {
  const item = {
    id: 'pak:example',
    technologyCandidate: 'manual-pak',
    relativePath: 'Pal\\Content\\Paks\\Example.pak',
    kind: 'file',
    validationState: 'recognized',
    evidenceSummary: 'observed',
    diagnostics: []
  } as const

  assert.match(presentInventoryItemMeaning(item), /候補として確認/)
  assert.match(presentInventoryItemAction(item, true), /Preview/)
  assert.match(presentInventoryItemAction(item, false), /変更・削除せず/)
  assert.doesNotMatch(
    presentInventoryItemAction(item, false),
    /削除してください|変更してください|無効化してください|有効化してください/
  )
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

test('explains unknown items without promoting path evidence into ownership or safety', () => {
  const item = {
    id: 'unknown:pal\\binaries\\win64\\ue4ss\\mods\\consolecommandsmod\\scripts\\set.lua',
    technologyCandidate: 'unknown',
    relativePath: 'Pal\\Binaries\\Win64\\UE4SS\\Mods\\ConsoleCommandsMod\\Scripts\\set.lua',
    kind: 'file',
    validationState: 'unknown',
    evidenceSummary: 'unknown candidate observed at bounded path',
    diagnostics: ['UNKNOWN']
  } as const

  const explanation = presentUnknownItemExplanation(item)
  assert.ok(explanation)
  assert.equal(explanation.title, '未分類')
  assert.match(explanation.description, /種類を特定できませんでした/)
  assert.match(explanation.boundary, /異常・競合・破損・削除対象という判定ではありません/)
  assert.match(explanation.action, /変更・削除する必要はありません/)
  assert.deepEqual(explanation.unverified, ['ファイルの役割', '所有関係', '正常動作', '互換性'])
  assert.match(explanation.evidenceNote, /技術詳細に保持/)
  const copy = Object.values(explanation).join(' ')
  assert.doesNotMatch(
    copy,
    /問題なし|安全です|正常です|互換です|競合なし|削除可能|不要ファイル|残骸|壊れている|再インストールしてください|削除してください|無効化してください|SAFE_TO_DELETE|SAFE|COMPATIBLE|NO_CONFLICT/
  )
  assert.doesNotMatch(copy, /ConsoleCommandsMod|補助ファイル|所有しています/)
  assert.equal(
    item.relativePath,
    'Pal\\Binaries\\Win64\\UE4SS\\Mods\\ConsoleCommandsMod\\Scripts\\set.lua'
  )
  assert.equal(
    item.id,
    'unknown:pal\\binaries\\win64\\ue4ss\\mods\\consolecommandsmod\\scripts\\set.lua'
  )
  assert.deepEqual(item.diagnostics, ['UNKNOWN'])
})

test('presents relationship classes and evidence states without conflict claims', () => {
  assert.equal(presentRelationshipRelation('REQUIRES'), '前提候補')
  assert.equal(presentRelationshipRelation('OVERLAP_CANDIDATE'), '重複・競合候補')
  assert.equal(presentRelationshipRelation('UNRESOLVED_RELATION'), '関係を確定できません')
  assert.equal(presentRelationshipRelation('LOAD_ORDER_BEFORE'), '明示されたロード順候補（前）')
  assert.equal(presentRelationshipStatus('observed'), '根拠を確認')
  assert.equal(presentRelationshipStatus('missing'), '必要候補を未確認')
  assert.equal(presentRelationshipStatus('unresolved'), '判定保留')
})

test('presents relationship assessment and unverified boundaries for human review', () => {
  const requires = {
    id: 'requires-1',
    relation: 'REQUIRES',
    sourceRef: 'lua:example',
    targetRef: 'ue4ss:current',
    status: 'observed',
    evidenceSummary: 'structural evidence',
    diagnostics: []
  } as const
  const collision = {
    ...requires,
    relation: 'OVERLAP_CANDIDATE',
    status: 'unresolved'
  } as const

  assert.match(presentRelationshipAssessment(requires), /前提候補/)
  assert.match(presentRelationshipUnverified(requires), /実際の読み込み/)
  assert.match(presentRelationshipAssessment(collision), /判定は保留/)
  assert.match(presentRelationshipUnverified(collision), /競合の勝者/)
})

test('presents deterministic human relationship labels from inventory items', () => {
  const items = [
    {
      id: 'lua:pal\\binaries\\win64\\ue4ss\\mods\\MonsterPouchAdjustment\\scripts\\main.lua',
      technologyCandidate: 'lua',
      relativePath: 'Pal\\Binaries\\Win64\\ue4ss\\Mods\\MonsterPouchAdjustment\\Scripts\\main.lua',
      kind: 'file',
      validationState: 'structurally-observed',
      evidenceSummary: 'observed',
      diagnostics: []
    },
    {
      id: 'ue4ss:pal\\binaries\\win64\\ue4ss',
      technologyCandidate: 'ue4ss',
      relativePath: 'Pal\\Binaries\\Win64\\ue4ss',
      kind: 'directory',
      validationState: 'structurally-observed',
      evidenceSummary: 'observed',
      diagnostics: []
    }
  ] as const
  const relationship = {
    id: 'requires:lua:ue4ss',
    relation: 'REQUIRES',
    sourceRef: items[0].id,
    targetRef: items[1].id,
    status: 'observed',
    evidenceSummary: 'backend English evidence',
    diagnostics: []
  } as const

  assert.equal(presentInventoryItemName(items[0]), 'MonsterPouchAdjustment')
  assert.equal(presentRelationshipEndpoint(relationship.targetRef, items), 'UE4SS')
  assert.equal(presentRelationshipConclusion(relationship, items), '前提ツール候補: UE4SS')
  assert.match(presentRelationshipAssessment(relationship, items), /UE4SSの構造を確認しました/)
  assert.equal(presentRelationshipDirection(relationship, items), 'MonsterPouchAdjustment → UE4SS')
})

test('explains a missing current UE4SS candidate without inferring incompatibility', () => {
  const palschema = {
    id: 'palschema:pal\\binaries\\win64\\ue4ss\\mods\\palschema',
    technologyCandidate: 'palschema',
    relativePath: 'Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema',
    kind: 'directory',
    validationState: 'structurally-observed',
    evidenceSummary: 'observed',
    diagnostics: []
  } as const
  const relationship = {
    id: 'requires:palschema:pal\\binaries\\win64\\ue4ss',
    relation: 'REQUIRES',
    sourceRef: palschema.id,
    targetRef: 'Pal\\Binaries\\Win64\\ue4ss',
    status: 'missing',
    evidenceSummary: 'backend English evidence',
    diagnostics: ['MISSING_PREREQUISITE_CANDIDATE']
  } as const

  assert.equal(presentRelationshipEndpoint(relationship.targetRef, [palschema]), 'UE4SS')
  assert.equal(presentRelationshipConclusion(relationship, [palschema]), 'UE4SS前提候補を確認できません')
  assert.match(
    presentRelationshipAssessment(relationship, [palschema]),
    /壊れている・非互換とは判定していません/
  )
})

test('groups matching observed and missing relationship evidence into one attention summary', () => {
  const items = [
    {
      id: 'palschema:item',
      technologyCandidate: 'palschema',
      relativePath: 'Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema',
      kind: 'directory',
      validationState: 'structurally-observed',
      evidenceSummary: 'observed',
      diagnostics: []
    }
  ] as const
  const relationships = [
    {
      id: 'observed',
      relation: 'REQUIRES',
      sourceRef: 'palschema:item',
      targetRef: 'Pal\\Binaries\\Win64\\ue4ss',
      status: 'observed',
      evidenceSummary: 'observed evidence',
      diagnostics: []
    },
    {
      id: 'missing',
      relation: 'REQUIRES',
      sourceRef: 'palschema:item',
      targetRef: 'UE4SS',
      status: 'missing',
      evidenceSummary: 'missing evidence',
      diagnostics: ['MISSING_PREREQUISITE_CANDIDATE']
    }
  ] as const

  const summaries = presentRelationshipSummaries(relationships, items)
  assert.equal(summaries.length, 1)
  const summary = summaries[0]
  assert.ok(summary)
  assert.equal(presentRelationshipStateLabel(summary.state), '要確認')
  assert.equal(presentRelationshipSummaryConclusion(summary), '要確認 — 観測結果が一致していません')
  assert.match(presentRelationshipSummaryAssessment(summary), /確認できた情報と確認できなかった情報/)
  assert.match(presentRelationshipSummaryAction(summary), /変更しないでください/)
  assert.deepEqual(summary.relationships, relationships)
})

test('keeps confirmed and unconfirmed states distinct and uses read-only next actions', () => {
  const relationships = [
    {
      id: 'confirmed',
      relation: 'REQUIRES',
      sourceRef: 'Lua',
      targetRef: 'UE4SS',
      status: 'observed',
      evidenceSummary: 'observed evidence',
      diagnostics: []
    },
    {
      id: 'unconfirmed',
      relation: 'REQUIRES',
      sourceRef: 'PalSchema',
      targetRef: 'UE4SS',
      status: 'missing',
      evidenceSummary: 'missing evidence',
      diagnostics: []
    }
  ] as const
  const summaries = presentRelationshipSummaries(relationships, [])
  assert.equal(summaries.length, 2)
  assert.equal(presentRelationshipStateLabel(summaries[0].state), '確認済み')
  assert.match(presentRelationshipSummaryAction(summaries[0]), /設定を変更する必要はありません/)
  assert.equal(presentRelationshipStateLabel(summaries[1].state), '未確認')
  assert.match(presentRelationshipSummaryAction(summaries[1]), /MODやUE4SSを変更しないでください/)
  for (const summary of summaries) {
    assert.doesNotMatch(presentRelationshipSummaryAction(summary), /削除|再インストール|順番に変更|修復/)
  }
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
          relation: 'LOAD_ORDER_AFTER',
          sourceRef: 'A',
          targetRef: 'B',
          status: 'observed',
          evidenceSummary: 'observed',
          diagnostics: []
        },
        {
          id: 'b-requires-a',
          relation: 'LOAD_ORDER_AFTER',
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
