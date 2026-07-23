import assert from 'node:assert/strict'
import test from 'node:test'
import { validateEvidenceReference, validateEvidenceRegistry } from '../../src/shared/evidence'

const specification = {
  kind: 'specification' as const,
  id: 'spec-1',
  specificationClass: 'OFFICIAL_CONFIRMED' as const,
  sourceRef: 'official-doc',
  detailKey: 'rule'
}
const runtime = {
  kind: 'runtime-observation' as const,
  id: 'runtime-1',
  observationKind: 'path-context' as const,
  observedAtUtc: '2026-07-23T00:00:00.000Z',
  sourceRef: 'synthetic-run',
  detailKey: 'path'
}

test('evidence variants require their own fields', () => {
  assert.equal(validateEvidenceReference(specification).ok, true)
  assert.equal(validateEvidenceReference(runtime).ok, true)
  assert.equal(
    validateEvidenceReference({
      kind: 'runtime-observation',
      id: 'runtime-2',
      observationKind: 'unknown',
      sourceRef: 'run',
      detailKey: 'missing-time'
    }).ok,
    false
  )
  assert.equal(validateEvidenceReference({ ...runtime, sourceRef: 'C:\\absolute\\path' }).ok, false)
})

test('evidence registry rejects duplicates, dangling endpoints, and wrong correlated kinds', () => {
  assert.equal(
    validateEvidenceRegistry([
      specification,
      runtime,
      {
        kind: 'correlated',
        id: 'corr-1',
        specificationEvidenceId: 'spec-1',
        runtimeEvidenceId: 'runtime-1',
        relationKey: 'rel',
        detailKey: 'correlation'
      }
    ]).ok,
    true
  )
  assert.equal(validateEvidenceRegistry([specification, specification]).ok, false)
  assert.equal(
    validateEvidenceRegistry([
      {
        kind: 'correlated',
        id: 'corr-1',
        specificationEvidenceId: 'missing',
        runtimeEvidenceId: 'runtime-1',
        relationKey: 'rel',
        detailKey: 'correlation'
      }
    ]).ok,
    false
  )
  assert.equal(
    validateEvidenceRegistry([
      specification,
      { ...runtime, id: 'corr-1' },
      {
        kind: 'correlated',
        id: 'corr-2',
        specificationEvidenceId: 'corr-1',
        runtimeEvidenceId: 'corr-1',
        relationKey: 'rel',
        detailKey: 'correlation'
      }
    ]).ok,
    false
  )
})
