import assert from 'node:assert/strict'
import test from 'node:test'
import {
  claimScan,
  consumeLaunch,
  createSyntheticIssuerContext,
  getAuthorityLifecycle,
  invalidateAuthority,
  isIssuedAuthority,
  issueValidatedObservationRoot,
  reserveLaunch,
  type RootIdentity,
  type SyntheticRootObservation
} from '../src/main/rootAuthorityIssuer.ts'

const id = (n: string): RootIdentity => ({
  volumeSerialNumber: '0123456789abcdef',
  fileId128: n.padStart(32, '0')
})
const makeObservation = (): SyntheticRootObservation => {
  const context = createSyntheticIssuerContext()
  const epoch = 'epoch-1'
  const root = id('1')
  const markers = {
    Pal: id('5'),
    'Pal\\Content': id('6'),
    'Pal\\Content\\Paks': id('2'),
    'Pal\\Binaries': id('8'),
    'Pal\\Binaries\\Win64': id('3')
  }
  const object = (
    identity: RootIdentity,
    locator?: string
  ): {
    readonly objectKind: string
    readonly reparse: 'absent'
    readonly identity: RootIdentity
    readonly volumeSerialNumber: string
    readonly epoch: string
    readonly locator?: string
  } => ({
    objectKind: 'directory',
    reparse: 'absent',
    identity,
    volumeSerialNumber: root.volumeSerialNumber,
    epoch,
    locator
  })
  const probes = [
    'PalServer.exe',
    'Mods\\Workshop',
    'Mods\\ManagedMods',
    'Content\\Pal\\Binaries\\WinGDK'
  ].map((relativePath) => ({
    relativePath,
    state: 'absent' as const,
    objectKind: 'none',
    reparse: 'absent' as const,
    epoch
  }))
  return {
    target: 'steam-client',
    candidate: { displayValue: 'D:\\Games\\Palworld', source: 'user-approved-root' },
    environment: {
      windowsVersion: 'Windows 11',
      architecture: 'x64',
      driveType: 'local-fixed',
      filesystem: 'NTFS',
      namespace: 'DOS',
      network: false,
      caseSensitive: false
    },
    pathEvidence: {
      namespace: 'DOS',
      drive: 'D:',
      components: ['Games', 'Palworld'],
      finalNameComponents: ['Games', 'Palworld'],
      finalNameAvailable: true,
      finalNameMatches: true,
      aliasSubstitution: false,
      unicodeAmbiguity: false
    },
    validationEpoch: epoch,
    root: object(root),
    ancestors: [object(id('4'), 'D:'), object(id('4'), 'Games')],
    requiredChains: {
      palContentPaks: {
        relativePath: 'Pal\\Content\\Paks',
        rootIdentity: root,
        sameRoot: true,
        components: [
          object(markers.Pal),
          object(markers['Pal\\Content']),
          object(markers['Pal\\Content\\Paks'])
        ]
      },
      palBinariesWin64: {
        relativePath: 'Pal\\Binaries\\Win64',
        rootIdentity: root,
        sameRoot: true,
        components: [
          object(markers.Pal),
          object(markers['Pal\\Binaries']),
          object(markers['Pal\\Binaries\\Win64'])
        ]
      }
    },
    contradictionProbes: probes,
    initialSnapshot: { epoch, root, markers },
    confirmationSnapshot: { epoch, root, markers },
    evidenceLevel: 'E1',
    complete: true,
    context
  }
}
const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null
const rejected = (
  observation: unknown,
  code: string,
  context: object = isObject(observation) && isObject(observation.context)
    ? observation.context
    : {}
): void => {
  const result = issueValidatedObservationRoot(observation, context)
  assert.equal(result.ok, false)
  if (!result.ok) assert.equal(result.error.code, code)
}

test('issues fresh opaque E1 authority with fresh approvedRootId', () => {
  const first = makeObservation()
  const second = makeObservation()
  const a = issueValidatedObservationRoot(first, first.context)
  const b = issueValidatedObservationRoot(second, second.context)
  assert.equal(a.ok, true)
  assert.equal(b.ok, true)
  if (!a.ok || !b.ok) return
  assert.notEqual(a.authority.approvedRootId, b.authority.approvedRootId)
  assert.equal('lifecycle' in a.authority, false)
  assert.equal(JSON.stringify(a.authority).includes('D:\\Games'), false)
  assert.equal(isIssuedAuthority(a.authority), true)
})
test('rejects all path families and final-name ambiguity without normalization', () => {
  for (const path of [
    '',
    'relative\\x',
    'D:\\x\\..\\y',
    'D:/x',
    '\\\\server\\x',
    '\\?\\D:\\x',
    'D:\\x\\',
    'D:\\x\\\\y',
    'D:\\x:ads',
    'D:\\CON',
    `D:\\${'x'.repeat(256)}`,
    'D:\\a\uD800'
  ]) {
    const o = makeObservation()
    const changed = { ...o, candidate: { ...o.candidate, displayValue: path } }
    rejected(changed, 'UNSAFE_PATH')
  }
  const o = makeObservation()
  rejected({ ...o, pathEvidence: { ...o.pathEvidence, aliasSubstitution: true } }, 'UNSAFE_PATH')
  rejected({ ...o, pathEvidence: { ...o.pathEvidence, unicodeAmbiguity: true } }, 'UNSAFE_PATH')
  const unicode = {
    ...o,
    candidate: { ...o.candidate, displayValue: 'D:\\Games\\Pál😀' },
    pathEvidence: {
      ...o.pathEvidence,
      components: ['Games', 'Pál😀'],
      finalNameComponents: ['Games', 'Pál😀']
    }
  }
  assert.equal(issueValidatedObservationRoot(unicode, unicode.context).ok, true)
  const caseOnly = {
    ...o,
    pathEvidence: { ...o.pathEvidence, finalNameComponents: ['games', 'PALWORLD'] }
  }
  assert.equal(issueValidatedObservationRoot(caseOnly, caseOnly.context).ok, true)
  rejected(
    { ...o, pathEvidence: { ...o.pathEvidence, components: ['Other', 'Palworld'] } },
    'UNSAFE_PATH'
  )
  rejected(
    { ...o, candidate: { ...o.candidate, displayValue: 'D:\\Games\\Palworld\\Extra' } },
    'UNSAFE_PATH'
  )
  rejected({ ...o, pathEvidence: { ...o.pathEvidence, finalNameAvailable: 'yes' } }, 'UNSAFE_PATH')
  rejected({ ...o, pathEvidence: { ...o.pathEvidence, finalNameMatches: 1 } }, 'UNSAFE_PATH')
  rejected({ ...o, pathEvidence: { ...o.pathEvidence, aliasSubstitution: 0 } }, 'UNSAFE_PATH')
})
test('rejects target/source, every unsupported environment tuple, and malformed evidence', () => {
  const o = makeObservation()
  rejected({ ...o, target: 'windows-dedicated-server' }, 'INVALID_INPUT')
  rejected({ ...o, candidate: { ...o.candidate, source: 'bad' } }, 'INVALID_INPUT')
  for (const environment of [
    { windowsVersion: 'Windows 10' },
    { architecture: 'arm64' },
    { driveType: 'network' },
    { filesystem: 'ReFS' },
    { namespace: 'UNC' },
    { network: true },
    { caseSensitive: true }
  ])
    rejected(
      { ...o, environment: { ...o.environment, ...environment } },
      environment.windowsVersion === 'Windows 10' ||
        environment.architecture === 'arm64' ||
        environment.driveType === 'network' ||
        environment.filesystem === 'ReFS' ||
        environment.namespace === 'UNC' ||
        environment.network ||
        environment.caseSensitive
        ? 'UNSUPPORTED_ENVIRONMENT'
        : 'INVALID_INPUT'
    )
  rejected(null, 'ISSUER_CONTEXT_MISMATCH')
  rejected({ context: o.context }, 'INVALID_INPUT')
  rejected({ ...o, context: { identity: {} } }, 'ISSUER_CONTEXT_MISMATCH')
})
test('rejects missing/wrong/reparse/unknown chain and ancestor evidence', () => {
  const o = makeObservation()
  rejected({ ...o, ancestors: [] }, 'MISSING_STRUCTURE')
  rejected({ ...o, ancestors: [{ ...o.root, objectKind: 'file' }] }, 'MISSING_STRUCTURE')
  rejected(
    {
      ...o,
      ancestors: o.ancestors.map((ancestor, index) =>
        index === 1 ? { ...ancestor, reparse: 'unknown' as const } : ancestor
      )
    },
    'REPARSE_INVOLVEMENT'
  )
  rejected({ ...o, root: { ...o.root, reparse: 'known' } }, 'REPARSE_INVOLVEMENT')
  rejected(
    { ...o, root: { ...o.root, volumeSerialNumber: 'fedcba9876543210' } },
    'IDENTITY_UNAVAILABLE'
  )
  rejected(
    { ...o, root: { ...o.root, identity: { fileId128: o.root.identity.fileId128 } } },
    'IDENTITY_UNAVAILABLE'
  )
  rejected(
    {
      ...o,
      requiredChains: {
        ...o.requiredChains,
        palContentPaks: { ...o.requiredChains.palContentPaks, components: [] }
      }
    },
    'MISSING_STRUCTURE'
  )
  rejected(
    {
      ...o,
      requiredChains: {
        ...o.requiredChains,
        palBinariesWin64: {
          ...o.requiredChains.palBinariesWin64,
          components: o.requiredChains.palBinariesWin64.components.map((component, i) =>
            i === 0 ? { ...component, objectKind: 'file' } : component
          )
        }
      }
    },
    'MISSING_STRUCTURE'
  )
  rejected(
    {
      ...o,
      requiredChains: {
        ...o.requiredChains,
        palContentPaks: {
          ...o.requiredChains.palContentPaks,
          components: o.requiredChains.palContentPaks.components.map((component, i) =>
            i === 1 ? { ...component, reparse: 'unknown' as const } : component
          )
        }
      }
    },
    'REPARSE_INVOLVEMENT'
  )
  rejected(
    {
      ...o,
      requiredChains: {
        ...o.requiredChains,
        palContentPaks: { ...o.requiredChains.palContentPaks, rootIdentity: id('77') }
      }
    },
    'IDENTITY_DRIFT'
  )
  rejected(
    {
      ...o,
      requiredChains: {
        ...o.requiredChains,
        palBinariesWin64: {
          ...o.requiredChains.palBinariesWin64,
          components: o.requiredChains.palBinariesWin64.components.map((component, i) =>
            i === 0 ? { ...component, identity: id('99') } : component
          )
        }
      }
    },
    'IDENTITY_DRIFT'
  )
})
test('rejects every contradiction probe unless exactly absent', () => {
  const o = makeObservation()
  for (let i = 0; i < o.contradictionProbes.length; i += 1) {
    const probes = o.contradictionProbes.map((probe, index) =>
      index === i ? { ...probe, state: 'present' as const, objectKind: 'directory' } : probe
    )
    rejected({ ...o, contradictionProbes: probes }, 'CONTRADICTORY_EVIDENCE')
  }
  rejected(
    {
      ...o,
      contradictionProbes: o.contradictionProbes.map((probe, i) =>
        i === 0 ? { ...probe, state: 'unknown' as const } : probe
      )
    },
    'CONTRADICTORY_EVIDENCE'
  )
  rejected(
    {
      ...o,
      contradictionProbes: o.contradictionProbes.map((probe, i) =>
        i === 0 ? { ...probe, identity: id('99') } : probe
      )
    },
    'CONTRADICTORY_EVIDENCE'
  )
})
test('rejects identity, volume, epoch, snapshot, evidence-level, and completeness drift', () => {
  const o = makeObservation()
  rejected({ ...o, root: { ...o.root, identity: id('99') } }, 'IDENTITY_DRIFT')
  rejected(
    {
      ...o,
      root: {
        ...o.root,
        identity: {
          volumeSerialNumber: '0000000000000000',
          fileId128: '00000000000000000000000000000000'
        }
      }
    },
    'IDENTITY_UNAVAILABLE'
  )
  rejected(
    {
      ...o,
      ancestors: o.ancestors.map((ancestor, index) =>
        index === 1 ? { ...ancestor, volumeSerialNumber: 'fedcba9876543210' } : ancestor
      )
    },
    'IDENTITY_UNAVAILABLE'
  )
  rejected({ ...o, validationEpoch: 'epoch-2' }, 'IDENTITY_DRIFT')
  rejected(
    {
      ...o,
      requiredChains: {
        ...o.requiredChains,
        palContentPaks: {
          ...o.requiredChains.palContentPaks,
          components: o.requiredChains.palContentPaks.components.map((component, i) =>
            i === 2 ? { ...component, identity: id('44') } : component
          )
        }
      }
    },
    'IDENTITY_DRIFT'
  )
  rejected(
    {
      ...o,
      requiredChains: {
        ...o.requiredChains,
        palContentPaks: {
          ...o.requiredChains.palContentPaks,
          components: o.requiredChains.palContentPaks.components.map((component, i) =>
            i === 2 ? { ...component, volumeSerialNumber: 'fedcba9876543210' } : component
          )
        }
      }
    },
    'IDENTITY_UNAVAILABLE'
  )
  rejected(
    {
      ...o,
      requiredChains: {
        ...o.requiredChains,
        palContentPaks: {
          ...o.requiredChains.palContentPaks,
          components: o.requiredChains.palContentPaks.components.map((component, i) =>
            i === 2
              ? {
                  ...component,
                  identity: {
                    volumeSerialNumber: '0000000000000000',
                    fileId128: '00000000000000000000000000000000'
                  }
                }
              : component
          )
        }
      }
    },
    'IDENTITY_UNAVAILABLE'
  )
  rejected(
    {
      ...o,
      confirmationSnapshot: {
        ...o.confirmationSnapshot,
        markers: { ...o.confirmationSnapshot.markers, 'Pal\\Content\\Paks': id('88') }
      }
    },
    'IDENTITY_DRIFT'
  )
  rejected({ ...o, evidenceLevel: 'E0' }, 'INCOMPLETE_OBSERVATION')
  rejected({ ...o, complete: false }, 'INCOMPLETE_OBSERVATION')
})
test('rejects forgery, copied id/path, wrong context, invalidation, and lifecycle reuse', () => {
  const o = makeObservation()
  const result = issueValidatedObservationRoot(o, o.context)
  assert.equal(result.ok, true)
  if (!result.ok) return
  const copy: unknown = JSON.parse(JSON.stringify(result.authority))
  assert.equal(isIssuedAuthority(copy), false)
  assert.equal(claimScan(copy, o.context).ok, false)
  const lookalike = { ...result.authority }
  assert.equal(isIssuedAuthority(lookalike), false)
  assert.equal(claimScan(lookalike, o.context).ok, false)
  assert.equal(claimScan(result.authority, createSyntheticIssuerContext()).ok, false)
  assert.equal(invalidateAuthority(result.authority, o.context).ok, true)
  assert.equal(claimScan(result.authority, o.context).ok, false)
  const fresh = issueValidatedObservationRoot(makeObservation(), o.context)
  assert.equal(fresh.ok, false)
  const again = issueValidatedObservationRoot(o, o.context)
  assert.equal(again.ok, true)
  if (!again.ok) return
  assert.equal(claimScan(again.authority, o.context).ok, true)
  assert.equal(claimScan(again.authority, o.context).ok, false)
  assert.equal(reserveLaunch(again.authority, o.context).ok, true)
  assert.equal(reserveLaunch(again.authority, o.context).ok, false)
  assert.equal(consumeLaunch(again.authority, o.context).ok, true)
  assert.equal(consumeLaunch(again.authority, o.context).ok, false)
  assert.equal(getAuthorityLifecycle(again.authority), 'launch-consumed')
})
