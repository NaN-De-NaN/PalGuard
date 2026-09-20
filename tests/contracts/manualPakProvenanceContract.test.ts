import assert from 'node:assert/strict'
import test from 'node:test'
import {
  parseCommittedManualPakInstallCandidates,
  type CommittedManualPakInstallCandidate
} from '../../src/renderer/src/manualPakProvenanceContract'

function candidate(index: number, source: 'pm12a' | 'pm14'): CommittedManualPakInstallCandidate {
  return {
    provenanceRef: source === 'pm14' ? `pm14-batch-install-a-0#${index}` : `pm12-install-a-${index}`,
    operationId: source === 'pm14' ? 'pm14-batch-install-a-0' : `pm12-install-a-${index}`,
    provenanceSource: source,
    targetRef: `Pal\\Content\\Paks\\Managed${index}.pak`,
    targetBasename: `Managed${index}.pak`,
    committedStatus: 'committed',
    rootIdentity: 'root-identity',
    paksIdentity: 'paks-identity',
    targetIdentity: 'target-identity',
    targetSize: 12,
    targetSha256: 'a'.repeat(64)
  }
}

test('committed provenance DTO accepts PM-12A and PM-14 candidates', () => {
  const parsed = parseCommittedManualPakInstallCandidates([candidate(0, 'pm12a'), candidate(1, 'pm14')])
  assert.equal(parsed.length, 2)
  assert.equal(parsed[1]?.provenanceSource, 'pm14')
})

test('inventory-like or non-committed DTOs are rejected', () => {
  assert.throws(() =>
    parseCommittedManualPakInstallCandidates([
      { ...candidate(0, 'pm14'), committedStatus: 'prepared' }
    ])
  )
  assert.throws(() =>
    parseCommittedManualPakInstallCandidates([
      { ...candidate(0, 'pm14'), provenanceRef: 'inventory:manual-pak:Managed0.pak' }
    ])
  )
})

test('duplicate provenance or target bindings fail closed', () => {
  assert.throws(() =>
    parseCommittedManualPakInstallCandidates([candidate(0, 'pm14'), candidate(0, 'pm14')])
  )
  assert.throws(() =>
    parseCommittedManualPakInstallCandidates([
      candidate(0, 'pm12a'),
      { ...candidate(1, 'pm14'), targetRef: candidate(0, 'pm12a').targetRef }
    ])
  )
})
