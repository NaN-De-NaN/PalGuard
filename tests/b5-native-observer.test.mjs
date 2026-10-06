/* eslint-disable @typescript-eslint/explicit-function-return-type */
import assert from 'node:assert/strict'
import {
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  realpathSync,
  rmdirSync,
  statSync,
  symlinkSync,
  unlinkSync,
  writeFileSync
} from 'node:fs'
import { join, resolve } from 'node:path'
import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import test from 'node:test'
import { issueValidatedObservationRoot } from '../src/main/rootAuthorityIssuer.ts'
import { parseNativeRootObservationResponse } from '../src/main/nativeRootObservation.ts'

const repositoryRoot = resolve(fileURLToPath(new URL('..', import.meta.url)))
const helperPath = join(
  repositoryRoot,
  'tmp',
  'windows-primitive-p0-build',
  'b1',
  'Release',
  'b1_helper.exe'
)
const fixtureContainer = join(repositoryRoot, 'tmp', 'b5-native-observer-fixture')
const fixtureRoot = join(repositoryRoot, 'tmp', 'b5-native-observer-fixture', 'approved-root')
const realScanContainer = join(repositoryRoot, 'tmp', 'mvp2-real-root-fixture')
const realScanRoot = join(realScanContainer, 'selected-root')
const request = '{"protocolVersion":1,"requestId":"b5-test-001","operation":"observe-windows-root"}'

const inventory = (root) => {
  const entries = []
  const visit = (directory) => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const absolute = join(directory, entry.name)
      entries.push(absolute.slice(root.length + 1))
      if (entry.isDirectory()) visit(absolute)
    }
  }
  visit(root)
  return entries.sort()
}
const expectedInventory = [
  'Pal',
  'Pal\\Binaries',
  'Pal\\Binaries\\Win64',
  'Pal\\Content',
  'Pal\\Content\\Paks'
]
const assertOwnedInventory = (root) => {
  assert.deepEqual(inventory(root), expectedInventory)
  for (const relative of expectedInventory) {
    const absolute = join(root, ...relative.split('\\'))
    const item = lstatSync(absolute, { bigint: true })
    assert.equal(item.isDirectory(), true)
    assert.equal(item.isSymbolicLink(), false)
    assert.equal(item.isFile(), false)
  }
}
const removeOwnedFixture = (root) => {
  assertOwnedInventory(root)
  rmdirSync(join(root, 'Pal', 'Binaries', 'Win64'))
  rmdirSync(join(root, 'Pal', 'Binaries'))
  rmdirSync(join(root, 'Pal', 'Content', 'Paks'))
  rmdirSync(join(root, 'Pal', 'Content'))
  rmdirSync(join(root, 'Pal'))
  rmdirSync(root)
  assert.equal(existsSync(root), false)
}

test('B5 native operation emits bounded success and distinguishes missing markers', (context) => {
  if (!existsSync(helperPath)) {
    context.skip('B1 helper is not built')
    return
  }
  if (existsSync(fixtureRoot)) {
    context.skip('fixture already exists; refusing to mutate an unknown fixture')
    return
  }
  if (existsSync(fixtureContainer) && readdirSync(fixtureContainer).length !== 0) {
    context.skip('fixture container has unknown leftovers; refusing to mutate it')
    return
  }
  mkdirSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'), { recursive: true })
  mkdirSync(join(fixtureRoot, 'Pal', 'Binaries', 'Win64'), { recursive: true })
  const fixtureParentReal = realpathSync(join(repositoryRoot, 'tmp'))
  const fixtureRootReal = realpathSync(fixtureRoot)
  assert.equal(
    fixtureRootReal
      .toLowerCase()
      .startsWith(`${fixtureParentReal.toLowerCase()}\\b5-native-observer-fixture\\`),
    true
  )
  const recordedRootStat = statSync(fixtureRoot, { bigint: true })
  const recordedRootIdentity = { dev: recordedRootStat.dev, ino: recordedRootStat.ino }
  const run = () => spawnSync(helperPath, { cwd: repositoryRoot, input: request, encoding: 'utf8' })
  try {
    const positive = run()
    if (positive.error) {
      context.skip(`native launch unavailable: ${positive.error.code ?? positive.error.message}`)
      return
    }
    assert.equal(positive.status, 0)
    const response = JSON.parse(positive.stdout)
    assert.equal(response.status, 'ok')
    assert.equal(response.operation, 'observe-windows-root')
    assert.equal(response.complete, true)
    assert.equal(response.host.buildNumber, 26300)
    assert.equal(response.host.nativeMachine, 'amd64')
    assert.equal(response.environment.filesystem, 'NTFS')
    assert.equal(response.environment.driveType, 'local-fixed')
    assert.equal(response.pathEvidence.finalNameMatches, true)
    assert.equal(response.contradictionProbes.length, 4)
    assert.equal(response.initialSnapshot.epoch, response.confirmationSnapshot.epoch)
    const adapted = parseNativeRootObservationResponse(positive.stdout, 'b5-test-001', {
      displayValue: response.rootLocator,
      source: 'user-approved-root'
    })
    assert.equal(adapted.ok, true)
    if (adapted.ok) {
      const issued = issueValidatedObservationRoot(adapted.observation, adapted.context)
      assert.equal(issued.ok, true)
      if (issued.ok) {
        assert.equal(issued.authority.evidenceCeiling, 'E1')
        assert.equal(issued.authority.steamProvenance, 'UNKNOWN')
        assert.equal(issued.authority.ownership, 'UNKNOWN')
      }
    }
    const nativeRootIdentity = response.root.identity
    rmdirSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'))
    writeFileSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'), 'owned test marker')
    const wrongKind = run()
    assert.equal(JSON.parse(wrongKind.stdout).error.code, 'WRONG_OBJECT_KIND')
    unlinkSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'))
    mkdirSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'), { recursive: true })
    writeFileSync(join(fixtureRoot, 'PalServer.exe'), 'owned contradiction')
    const contradiction = run()
    assert.equal(JSON.parse(contradiction.stdout).error.code, 'CONTRADICTION_PRESENT')
    unlinkSync(join(fixtureRoot, 'PalServer.exe'))
    writeFileSync(join(fixtureRoot, 'Mods'), 'wrong intermediate kind')
    const contradictionQuery = run()
    assert.equal(JSON.parse(contradictionQuery.stdout).error.code, 'CONTRADICTION_QUERY_FAILED')
    unlinkSync(join(fixtureRoot, 'Mods'))
    rmdirSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'))
    let reparseCreated = false
    try {
      symlinkSync(
        join(fixtureRoot, 'Pal', 'Binaries', 'Win64'),
        join(fixtureRoot, 'Pal', 'Content', 'Paks'),
        'junction'
      )
      reparseCreated = true
    } catch (error) {
      assert.ok(error && typeof error === 'object')
    }
    if (reparseCreated) {
      const reparse = run()
      assert.equal(JSON.parse(reparse.stdout).error.code, 'REPARSE_REJECTED')
      unlinkSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'))
    }
    mkdirSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'), { recursive: true })
    const confirmation = JSON.parse(run().stdout)
    assert.equal(confirmation.status, 'ok')
    assert.deepEqual(confirmation.root.identity, nativeRootIdentity)
    rmdirSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'))
    const missing = run()
    assert.equal(JSON.parse(missing.stdout).error.code, 'REQUIRED_OBJECT_MISSING')
    mkdirSync(join(fixtureRoot, 'Pal', 'Content', 'Paks'), { recursive: true })
  } finally {
    assert.equal(
      realpathSync(fixtureRoot)
        .toLowerCase()
        .startsWith(`${fixtureParentReal.toLowerCase()}\\b5-native-observer-fixture\\`),
      true
    )
    const currentRootStat = statSync(fixtureRoot, { bigint: true })
    assert.deepEqual({ dev: currentRootStat.dev, ino: currentRootStat.ino }, recordedRootIdentity)
    removeOwnedFixture(fixtureRoot)
    assert.deepEqual(readdirSync(fixtureContainer), [])
    rmdirSync(fixtureContainer)
    assert.equal(existsSync(fixtureContainer), false)
  }
})

test('MVP-2 real-root operation returns stable handle-bound direct-child entries', (context) => {
  if (!existsSync(helperPath)) {
    context.skip('B1 helper is not built')
    return
  }
  if (existsSync(realScanContainer)) {
    context.skip('MVP-2 fixture already exists; refusing to mutate an unknown fixture')
    return
  }
  mkdirSync(join(realScanRoot, 'Pal', 'Content', 'Paks'), { recursive: true })
  mkdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64'), { recursive: true })
  mkdirSync(join(realScanRoot, 'Pal', 'Content', 'Paks', 'LogicMods'), { recursive: true })
  mkdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'Mods', 'LuaExample', 'Scripts'), {
    recursive: true
  })
  mkdirSync(
    join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'Mods', 'PalSchema', 'mods'),
    { recursive: true }
  )
  mkdirSync(
    join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'Mods', 'PalSchema', 'mods', 'items'),
    { recursive: true }
  )
  mkdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'UE4SS_SDK_Backends'), {
    recursive: true
  })
  mkdirSync(
    join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'UE4SS_SDK_Backends'),
    { recursive: true }
  )
  writeFileSync(join(realScanRoot, 'Pal', 'Content', 'Paks', 'actual.pak'), 'pak')
  writeFileSync(
    join(realScanRoot, 'Pal', 'Content', 'Paks', 'LogicMods', 'logic.pak.disabled'),
    'logic'
  )
  writeFileSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'loader.dll'), 'dll')
  writeFileSync(
    join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'Mods', 'LuaExample', 'Scripts', 'main.lua'),
    'return true'
  )
  writeFileSync(
    join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'MemberVariableLayout.ini'),
    'layout'
  )
  writeFileSync(
    join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'UE4SS_SDK_Backends', 'UE4SS.json'),
    '{"legacy":true}'
  )
  writeFileSync(
    join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'UE4SS_SDK_Backends', 'UE4SS.json'),
    '{"current":true}'
  )
  writeFileSync(
    join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'UE4SS_SDK_Backends', 'unrelated.json'),
    '{"unrelated":true}'
  )
  const selectedRoot = realpathSync(realScanRoot)
  const realRequest = JSON.stringify({
    protocolVersion: 1,
    requestId: 'mvp2-real-test-001',
    operation: 'observe-palworld-root',
    candidateRoot: selectedRoot
  })
  try {
    const result = spawnSync(helperPath, {
      cwd: repositoryRoot,
      input: realRequest,
      encoding: 'utf8'
    })
    if (result.error?.code === 'EPERM') {
      context.skip('native process launch blocked by host sandbox')
      return
    }
    assert.equal(result.status, 0)
    const response = JSON.parse(result.stdout)
    assert.equal(response.status, 'ok')
    assert.equal(response.complete, true)
    assert.equal(response.operation, 'observe-palworld-root')
    assert.equal(response.rootLocator, selectedRoot)
    assert.deepEqual(response.contradictionProbes, [])
    assert.deepEqual(response.initialEntries, response.confirmationEntries)
    assert.deepEqual(
      response.initialEntries.contentPaks.map((entry) => entry.relativePath),
      ['Pal\\Content\\Paks\\LogicMods', 'Pal\\Content\\Paks\\actual.pak']
    )
    assert.deepEqual(
      response.initialEntries.binariesWin64.map((entry) => entry.relativePath),
      [
        'Pal\\Binaries\\Win64\\Mods',
        'Pal\\Binaries\\Win64\\UE4SS_SDK_Backends',
        'Pal\\Binaries\\Win64\\loader.dll',
        'Pal\\Binaries\\Win64\\ue4ss'
      ]
    )
    assert.deepEqual(response.initialEntries.areaFailures, [])
    assert.deepEqual(
      response.initialEntries.modPaths.map((entry) => entry.relativePath),
      [
        'Pal\\Binaries\\Win64\\Mods\\LuaExample',
        'Pal\\Binaries\\Win64\\Mods\\LuaExample\\Scripts',
        'Pal\\Binaries\\Win64\\Mods\\LuaExample\\Scripts\\main.lua',
        'Pal\\Binaries\\Win64\\UE4SS_SDK_Backends\\UE4SS.json',
        'Pal\\Binaries\\Win64\\ue4ss\\MemberVariableLayout.ini',
        'Pal\\Binaries\\Win64\\ue4ss\\Mods',
        'Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema',
        'Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods',
        'Pal\\Binaries\\Win64\\ue4ss\\Mods\\PalSchema\\mods\\items',
        'Pal\\Binaries\\Win64\\ue4ss\\UE4SS_SDK_Backends',
        'Pal\\Binaries\\Win64\\ue4ss\\UE4SS_SDK_Backends\\UE4SS.json',
        'Pal\\Content\\Paks\\LogicMods\\logic.pak.disabled'
      ]
    )
    assert.equal(
      response.initialEntries.modPaths.some((entry) =>
        entry.relativePath.endsWith('UE4SS_SDK_Backends\\unrelated.json')
      ),
      false
    )
    for (const entry of [
      ...response.initialEntries.contentPaks,
      ...response.initialEntries.binariesWin64,
      ...response.initialEntries.modPaths
    ]) {
      assert.ok(entry.objectKind === 'file' || entry.objectKind === 'directory')
      assert.ok(entry.byteSize >= 0)
      assert.ok(entry.lastWriteTimeUtcFileTime > 0)
      assert.match(entry.identity.volumeSerialNumber, /^(?!0{16}$)[0-9a-f]{16}$/)
      assert.match(entry.identity.fileId128, /^(?!0{32}$)[0-9a-f]{32}$/)
    }

    for (let index = 0; index < 129; index += 1) {
      writeFileSync(
        join(realScanRoot, 'Pal', 'Content', 'Paks', 'LogicMods', `bounded-${index}.pak`),
        'x'
      )
    }
    const isolated = JSON.parse(
      spawnSync(helperPath, {
        cwd: repositoryRoot,
        input: realRequest,
        encoding: 'utf8'
      }).stdout
    )
    assert.equal(isolated.status, 'ok')
    assert.equal(isolated.complete, true)
    assert.deepEqual(isolated.initialEntries.modPaths, isolated.confirmationEntries.modPaths)
    assert.deepEqual(isolated.initialEntries.areaFailures, [
      {
        detector: 'logic-mod',
        relativePath: 'Pal\\Content\\Paks\\LogicMods',
        code: 'NATIVE_API_FAILURE'
      }
    ])
    assert.ok(
      isolated.initialEntries.modPaths.some(
        (entry) => entry.relativePath === 'Pal\\Binaries\\Win64\\Mods\\LuaExample'
      )
    )
    for (let index = 0; index < 129; index += 1) {
      unlinkSync(join(realScanRoot, 'Pal', 'Content', 'Paks', 'LogicMods', `bounded-${index}.pak`))
    }

    for (let index = 0; index < 129; index += 1) {
      writeFileSync(
        join(realScanRoot, 'Pal', 'Content', 'Paks', `direct-bounded-${index}.pak`),
        'x'
      )
    }
    const directAreaIsolated = JSON.parse(
      spawnSync(helperPath, {
        cwd: repositoryRoot,
        input: realRequest,
        encoding: 'utf8'
      }).stdout
    )
    assert.equal(directAreaIsolated.status, 'ok')
    assert.equal(directAreaIsolated.complete, true)
    assert.deepEqual(directAreaIsolated.initialEntries.contentPaks, [])
    assert.ok(directAreaIsolated.initialEntries.binariesWin64.length > 0)
    assert.deepEqual(
      directAreaIsolated.initialEntries.areaFailures.map((failure) => [
        failure.detector,
        failure.relativePath
      ]),
      [
        ['logic-mod', 'Pal\\Content\\Paks'],
        ['manual-pak', 'Pal\\Content\\Paks']
      ]
    )
    assert.ok(
      directAreaIsolated.initialEntries.modPaths.some(
        (entry) => entry.relativePath === 'Pal\\Binaries\\Win64\\Mods\\LuaExample'
      )
    )
    for (let index = 0; index < 129; index += 1) {
      unlinkSync(join(realScanRoot, 'Pal', 'Content', 'Paks', `direct-bounded-${index}.pak`))
    }
  } finally {
    for (let index = 0; index < 129; index += 1) {
      const bounded = join(
        realScanRoot,
        'Pal',
        'Content',
        'Paks',
        'LogicMods',
        `bounded-${index}.pak`
      )
      if (existsSync(bounded)) unlinkSync(bounded)
      const directBounded = join(
        realScanRoot,
        'Pal',
        'Content',
        'Paks',
        `direct-bounded-${index}.pak`
      )
      if (existsSync(directBounded)) unlinkSync(directBounded)
    }
    unlinkSync(join(realScanRoot, 'Pal', 'Content', 'Paks', 'LogicMods', 'logic.pak.disabled'))
    rmdirSync(join(realScanRoot, 'Pal', 'Content', 'Paks', 'LogicMods'))
    unlinkSync(join(realScanRoot, 'Pal', 'Content', 'Paks', 'actual.pak'))
    unlinkSync(
      join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'Mods', 'LuaExample', 'Scripts', 'main.lua')
    )
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'Mods', 'LuaExample', 'Scripts'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'Mods', 'LuaExample'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'Mods'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'Mods', 'PalSchema', 'mods', 'items'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'Mods', 'PalSchema', 'mods'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'Mods', 'PalSchema'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'Mods'))
    unlinkSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'MemberVariableLayout.ini'))
    unlinkSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'UE4SS_SDK_Backends', 'UE4SS.json'))
    unlinkSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'UE4SS_SDK_Backends', 'UE4SS.json'))
    unlinkSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'UE4SS_SDK_Backends', 'unrelated.json'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'UE4SS_SDK_Backends'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss', 'UE4SS_SDK_Backends'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'ue4ss'))
    unlinkSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64', 'loader.dll'))
    rmdirSync(join(realScanRoot, 'Pal', 'Content', 'Paks'))
    rmdirSync(join(realScanRoot, 'Pal', 'Content'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries', 'Win64'))
    rmdirSync(join(realScanRoot, 'Pal', 'Binaries'))
    rmdirSync(join(realScanRoot, 'Pal'))
    rmdirSync(realScanRoot)
    rmdirSync(realScanContainer)
  }
})

test('B5 native source uses parent-relative no-follow and separate passes', () => {
  const source =
    readFileSync(
      join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'src', 'b5_observation.cpp'),
      'utf8'
    ) +
    readFileSync(
      join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'src', 'p0_root_open.cpp'),
      'utf8'
    ) +
    readFileSync(
      join(repositoryRoot, 'prototype', 'windows-primitive-p0', 'src', 'p0_root_open.hpp'),
      'utf8'
    )
  assert.match(source, /NtCreateFile/)
  assert.match(source, /OBJ_DONT_REPARSE/)
  assert.match(source, /FILE_OPEN_REPARSE_POINT/)
  assert.match(source, /kChildObjectAttributes|OBJ_DONT_REPARSE/)
  assert.match(source, /CompareStringOrdinal/)
  assert.match(source, /ObservePass\(fixture,initial/)
  assert.match(source, /ObservePass\(fixture,confirmation/)
  assert.doesNotMatch(source, /RtlGetVersion|IsWow64Process2/)
})
