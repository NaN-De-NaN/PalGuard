import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import {
  parseServerReport,
  parseServerTogglePreview,
  serverLabel
} from '../../src/renderer/src/dedicatedServerContract.ts'

const report = {
  status: 'OBSERVED',
  targetMode: 'DEDICATED_SERVER',
  blockers: [],
  settingsPresent: true,
  settings: { globalEnable: 'True', workshopRootDir: null, activeModList: ['Alpha'], issues: [] },
  workshopSource: 'C:\\Server\\Mods\\Workshop',
  workshopSourceKind: 'DEFAULT_MODS_WORKSHOP',
  packages: [
    {
      folderName: 'x',
      packageName: 'Alpha',
      modName: null,
      version: '1',
      ruleTypes: ['Lua'],
      serverRule: true,
      active: true,
      installManifestPresent: true,
      states: ['ACTIVE_DEPLOYED'],
      toggle: 'ACTIVE_MOD_LIST_PREVIEW'
    }
  ],
  activeWithoutPackage: [],
  officialUe4ssPresent: false,
  logicModFiles: 0,
  workshopPakEntries: 0,
  diagnostics: ['LAUNCH_OPTIONS_NOT_OBSERVED'],
  unsupported: ['SAVE_DATA']
}

test('server report is target-mode bound and strict', () => {
  assert.equal(parseServerReport(report).packages.length, 1)
  assert.throws(() => parseServerReport({ ...report, targetMode: 'STEAM_CLIENT' }))
  assert.throws(() =>
    parseServerReport({ ...report, packages: [{ ...report.packages[0], toggle: 'DELETE' }] })
  )
  assert.match(serverLabel('STEAM_CLIENT_ROOT_SELECTED'), /Steamクライアント/)
})

test('server toggle preview never removes Workshop sources and binds approval', () => {
  const preview = {
    status: 'READY',
    blockers: [],
    packageName: 'Alpha',
    action: 'disable',
    settingsRef: 'Mods\\PalModSettings.ini',
    lineChange: '- ActiveModList=Alpha',
    backupTargets: ['Mods\\PalModSettings.ini'],
    approvalDigest: 'd',
    restartRequired: true,
    sourceRemoval: 'NOT_PERFORMED'
  }
  assert.equal(parseServerTogglePreview(preview).status, 'READY')
  assert.throws(() => parseServerTogglePreview({ ...preview, sourceRemoval: 'PERFORMED' }))
  assert.throws(() => parseServerTogglePreview({ ...preview, approvalDigest: null }))
  const panel = readFileSync(
    new URL('../../src/renderer/src/components/DedicatedServerPanel.tsx', import.meta.url),
    'utf8'
  )
  assert.match(panel, /PalGuardは再起動しません/)
  assert.match(panel, /セーブデータへのアクセス/)
})
