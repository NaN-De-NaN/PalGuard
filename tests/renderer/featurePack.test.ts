import assert from 'node:assert/strict'
import test from 'node:test'
import type { ScanResult } from '../../src/renderer/src/diagnosticPresenter.ts'
import {
  parseBackupBrowser,
  parseCleanupPreview,
  parseSnapshotComparison,
  parseSupportPack,
  parseUpdateCheck
} from '../../src/renderer/src/featurePackContract.ts'
import { buildPreflight } from '../../src/renderer/src/safetyAnalysis.ts'

function scan(overrides: Partial<ScanResult> = {}): ScanResult {
  return {
    version: 'mvp3.scan-result.v1',
    target: 'steam-client',
    rootIdentity: null,
    complete: true,
    observations: [],
    diagnostics: [],
    limits: { maxObservations: 128, observationsReturned: 0 },
    inventory: { complete: true, items: [], diagnostics: [], detectors: [], relationships: [] },
    ...overrides
  }
}

const cleanBackups = parseBackupBrowser({
  status: 'OK',
  blockers: [],
  recoveryRequired: false,
  records: [],
  restoreAuthority: 'NONE',
  deleteAuthority: 'NONE'
})

test('update check parser rejects install authority and unknown fields', () => {
  const valid = {
    status: 'UPDATE_AVAILABLE',
    currentVersion: '2.0.0',
    latestVersion: '2.1.0',
    latestTag: 'v2.1.0',
    publishedAt: null,
    releasePageAvailable: true,
    reason: null,
    installAuthority: 'NONE_NOTIFY_ONLY'
  }
  assert.equal(parseUpdateCheck(valid).status, 'UPDATE_AVAILABLE')
  assert.throws(() => parseUpdateCheck({ ...valid, installAuthority: 'AUTO_INSTALL' }))
  assert.throws(() => parseUpdateCheck({ ...valid, downloadUrl: 'https://x' }))
})

test('comparison parser refuses a determined cause', () => {
  const base = {
    status: 'COMPARED',
    blockers: [],
    baseline: null,
    currentComplete: true,
    rootIdentityChanged: false,
    palguardVersionChanged: false,
    items: [],
    relationships: [],
    added: 0,
    removed: 0,
    changed: 0,
    unchanged: 0,
    causeDetermined: false
  }
  assert.equal(parseSnapshotComparison(base).status, 'COMPARED')
  assert.throws(() => parseSnapshotComparison({ ...base, causeDetermined: true }))
})

test('cleanup and backup parsers refuse any apply/restore/delete authority', () => {
  const candidate = {
    itemRef: 'a',
    relativePath: 'Pal\\a.pak.disabled',
    classification: 'EXTERNAL_OR_UNKNOWN',
    reasons: [],
    provenanceRef: null,
    cleanupRecommended: false
  }
  const preview = { status: 'PREVIEW', blockers: [], candidates: [candidate], applyAuthority: 'NONE_PREVIEW_ONLY' }
  assert.equal(parseCleanupPreview(preview).candidates.length, 1)
  assert.throws(() =>
    parseCleanupPreview({ ...preview, candidates: [{ ...candidate, cleanupRecommended: true }] })
  )
  assert.throws(() => parseCleanupPreview({ ...preview, applyAuthority: 'DELETE' }))
  assert.throws(() =>
    parseBackupBrowser({
      status: 'OK',
      blockers: [],
      recoveryRequired: false,
      records: [],
      restoreAuthority: 'RESTORE',
      deleteAuthority: 'NONE'
    })
  )
  assert.equal(parseSupportPack({ filename: 'palguard-support-pack-1-0-0.zip', files: [] }).files.length, 0)
  assert.throws(() => parseSupportPack({ filename: '../x.zip', files: [] }))
})

test('preflight never claims more than no known PalGuard blocker', () => {
  const clean = buildPreflight({ scan: scan(), backups: cleanBackups, cleanup: null, knownGoodComparison: null })
  assert.equal(clean.status, 'NO_KNOWN_PALGUARD_BLOCKER')
  assert.match(clean.caveat, /保証するものではありません/)
  assert.equal(
    buildPreflight({ scan: scan(), backups: null, cleanup: null, knownGoodComparison: null }).status,
    'CHECK_INCOMPLETE'
  )
  assert.equal(
    buildPreflight({ scan: scan({ complete: false }), backups: cleanBackups, cleanup: null, knownGoodComparison: null })
      .status,
    'CHECK_INCOMPLETE'
  )
  assert.equal(
    buildPreflight({
      scan: scan(),
      backups: { ...cleanBackups, status: 'ATTENTION', recoveryRequired: true },
      cleanup: null,
      knownGoodComparison: null
    }).status,
    'PALGUARD_ACTION_BLOCKED'
  )
  const withOverlap = scan({
    inventory: {
      complete: true,
      items: [],
      diagnostics: [],
      detectors: [],
      relationships: [
        {
          id: 'o',
          relation: 'OVERLAP_CANDIDATE',
          sourceRef: 'a',
          targetRef: 'b',
          status: 'unresolved',
          evidenceSummary: '',
          diagnostics: []
        }
      ]
    }
  })
  const attention = buildPreflight({ scan: withOverlap, backups: cleanBackups, cleanup: null, knownGoodComparison: null })
  assert.equal(attention.status, 'ATTENTION')
  assert.ok(attention.findings.some((finding) => finding.code === 'CONFLICT_CANDIDATE'))
})
