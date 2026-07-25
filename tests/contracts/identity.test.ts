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

test('stable key encoding is injective across delimiter-bearing identity components', () => {
  const left = {
    ...workshopCandidate,
    components: {
      ...workshopCandidate.components,
      observationRootId: 'root|left',
      workshopAppId: 'app:item',
      workshopItemId: 'item|left'
    },
    anchor: {
      kind: 'workshop-item' as const,
      workshopAppId: 'app:item',
      workshopItemId: 'item|left'
    }
  }
  const right = {
    ...workshopCandidate,
    components: {
      ...workshopCandidate.components,
      observationRootId: 'root|left',
      workshopAppId: 'app',
      workshopItemId: 'item:item|left'
    },
    anchor: {
      kind: 'workshop-item' as const,
      workshopAppId: 'app',
      workshopItemId: 'item:item|left'
    }
  }
  const leftKey = createStablePackageKey(left)
  const rightKey = createStablePackageKey(right)
  assert.equal(leftKey.ok, true)
  assert.equal(rightKey.ok, true)
  if (leftKey.ok && rightKey.ok) assert.notEqual(leftKey.value, rightKey.value)
})

test('stable key constructor and validator share the 512-character bound', () => {
  const longCandidate: PackageIdentityCandidate = {
    components: {
      ...workshopCandidate.components,
      observationRootId: 'r'.repeat(48)
    },
    anchor: {
      kind: 'workshop-item',
      workshopAppId: '1623730',
      workshopItemId: 'item-a'
    }
  }
  const key = createStablePackageKey(longCandidate)
  assert.equal(key.ok, true)
  if (!key.ok) return
  assert.equal(
    validatePackageIdentity({ kind: 'stable', stableKey: key.value, candidate: longCandidate }).ok,
    true
  )
  assert.equal(
    validatePackageIdentity({
      kind: 'stable',
      stableKey: `${key.value}x`,
      candidate: longCandidate
    }).ok,
    false
  )

  const overBoundCandidate: PackageIdentityCandidate = {
    components: {
      ...longCandidate.components,
      observationRootId: 'r'.repeat(128),
      declaredPackageName: 'n'.repeat(128)
    },
    anchor: {
      kind: 'workshop-item',
      workshopAppId: '1623730',
      workshopItemId: 'item-a'
    }
  }
  assert.equal(createStablePackageKey(overBoundCandidate).ok, false)
})

test('identity rejects anchors on observation-only candidates and unsafe directory evidence', () => {
  assert.notEqual(workshopCandidate.anchor, undefined)
  if (workshopCandidate.anchor === undefined) return
  assert.equal(
    validatePackageIdentity({
      kind: 'observation-only',
      observationId: 'obs-anchor',
      candidate: workshopCandidate
    }).ok,
    false
  )
  for (const directory of [
    '.',
    '..',
    'a/../b',
    '/absolute',
    '//unc/share',
    'C:relative',
    'C:/absolute',
    'a\\b',
    'a//b',
    'a/\u0000b'
  ]) {
    const candidate: PackageIdentityCandidate = {
      components: {
        ...workshopCandidate.components,
        packageDirectoryEvidence: directory
      },
      anchor: workshopCandidate.anchor
    }
    assert.equal(createStablePackageKey(candidate).ok, false, directory)
  }
})
