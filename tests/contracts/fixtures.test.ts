import assert from 'node:assert/strict'
import test from 'node:test'
import { validateEvidenceRegistry } from '../../src/shared/evidence'
import { validateDetectedPackageSnapshot } from '../../src/shared/snapshot'
import { stage2bFixtures } from '../fixtures/synthetic/stage2bFixtures'

test('F-01 through F-16 are present in order', () => {
  assert.equal(stage2bFixtures.length, 16)
  assert.deepEqual(
    stage2bFixtures.map((fixture) => fixture.fixtureId),
    Array.from({ length: 16 }, (_, index) => `F-${String(index + 1).padStart(2, '0')}`)
  )
})

for (const fixture of stage2bFixtures) {
  test(`${fixture.fixtureId} validates as an in-memory bounded contract fixture`, () => {
    assert.equal(validateEvidenceRegistry(fixture.evidenceRegistry).ok, true, fixture.fixtureId)
    assert.ok(fixture.input.parserResults.length > 0, fixture.fixtureId)
    assert.ok(fixture.expectedBlockedFacts.length > 0, fixture.fixtureId)
    for (const packageSnapshot of fixture.input.packages) {
      assert.equal(
        validateDetectedPackageSnapshot(packageSnapshot, fixture.evidenceRegistry).ok,
        true,
        fixture.fixtureId
      )
      assert.equal(packageSnapshot.authority.palguardOperation, 'none')
      assert.equal(
        packageSnapshot.identity.kind === 'stable' &&
          packageSnapshot.identity.stableKey.includes('C:\\'),
        false
      )
    }
  })
}

test('fixture snapshots preserve the shared authority invariant', () => {
  for (const fixture of stage2bFixtures) {
    for (const packageSnapshot of fixture.input.packages) {
      assert.equal(packageSnapshot.authority.palguardOperation, 'none')
    }
  }
})

test('fixtures preserve dedicated failure facts', () => {
  const f04 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-04')
  assert.notEqual(f04, undefined)
  if (f04 !== undefined) {
    assert.deepEqual(
      f04.input.parserResults.map((result) => result.kind),
      ['malformed', 'duplicate-key']
    )
    assert.equal(f04.expectedDtoOutcome, 'partial')
  }
  const f13 = stage2bFixtures.find((fixture) => fixture.fixtureId === 'F-13')
  assert.notEqual(f13, undefined)
  if (f13 !== undefined) assert.equal(f13.input.packages[0]?.availability, 'downloading')
})
