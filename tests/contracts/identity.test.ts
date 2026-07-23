import assert from 'node:assert/strict'
import test from 'node:test'
import {
  validatePackageIdentity,
  createStablePackageKey,
  PackageIdentityCandidate
} from '../../src/shared/identity'

const digest = { kind: 'known' as const, algorithm: 'sha-256' as const, value: 'a'.repeat(64) }
const workshopCandidate: PackageIdentityCandidate = {
  components: {
    target: 'steam-client',
    provenance: 'official-workshop',
    observationRootId: 'root-a',
    workshopAppId: '1623730',
    workshopItemId: 'item-a',
    declaredPackageName: 'Name',
    infoJsonDigest: digest
  },
  anchor: { kind: 'workshop-item', workshopAppId: '1623730', workshopItemId: 'item-a' }
}

test('identity supports stable, observation-only, and ambiguous forms', () => {
  const key = createStablePackageKey(workshopCandidate)
  assert.equal(key.ok, true)
  if (!key.ok) return
  assert.match(key.value, /^palguard-id-v1\|/)
  assert.equal(
    validatePackageIdentity({ kind: 'stable', stableKey: key.value, candidate: workshopCandidate })
      .ok,
    true
  )
  assert.equal(
    validatePackageIdentity({
      kind: 'observation-only',
      observationId: 'obs-1',
      candidate: {
        components: {
          target: 'steam-client',
          provenance: 'unknown',
          observationRootId: 'root-a',
          declaredPackageName: 'Name',
          infoJsonDigest: { kind: 'unknown' }
        }
      }
    }).ok,
    true
  )
  const manualCandidate: PackageIdentityCandidate = {
    components: { ...workshopCandidate.components, provenance: 'manual-install' }
  }
  assert.equal(
    validatePackageIdentity({
      kind: 'ambiguous',
      candidates: [workshopCandidate, manualCandidate],
      diagnosticIds: ['diag-1']
    }).ok,
    true
  )
})

test('identity rejects PackageName-only, absolute-path-only, unknown digest anchors, and mismatched keys', () => {
  const packageNameOnly: PackageIdentityCandidate = {
    components: {
      target: 'steam-client',
      provenance: 'unknown',
      observationRootId: 'root',
      declaredPackageName: 'Name',
      infoJsonDigest: { kind: 'unknown' }
    }
  }
  assert.equal(createStablePackageKey(packageNameOnly).ok, false)
  assert.equal(
    validatePackageIdentity({
      kind: 'observation-only',
      observationId: 'obs-absolute',
      candidate: {
        components: {
          target: 'steam-client',
          provenance: 'manual-install',
          observationRootId: 'root',
          packageDirectoryEvidence: 'C:\\mods',
          infoJsonDigest: { kind: 'unknown' }
        }
      }
    }).ok,
    false
  )
  assert.equal(
    validatePackageIdentity({ kind: 'stable', stableKey: 'wrong', candidate: workshopCandidate })
      .ok,
    false
  )
})
