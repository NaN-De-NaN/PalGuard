/* eslint-disable @typescript-eslint/explicit-function-return-type */

import assert from 'node:assert/strict'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { extname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))

function readRepositoryFile(relativePath) {
  return readFileSync(join(repositoryRoot, relativePath), 'utf8')
}

function collectJavaScriptFiles(directory) {
  if (!existsSync(directory)) return []

  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const entryPath = join(directory, entry.name)
    if (entry.isDirectory()) return collectJavaScriptFiles(entryPath)
    return ['.js', '.mjs', '.cjs'].includes(extname(entry.name)) ? [entryPath] : []
  })
}

test('main process is static and contains the required Electron security boundary', () => {
  const main = readRepositoryFile('src/main/index.ts')

  assert.doesNotMatch(main, /(?:from|require\()\s*["']\.\/ipc["']/)
  assert.doesNotMatch(main, /\b(registerIpcHandlers|ipcMain)\b/)
  assert.doesNotMatch(main, /shell\.openExternal|\bpreload\s*:/)
  assert.doesNotMatch(main, /from\s*["'](?:node:)?(?:fs|fs\/promises|path|http|https|net)["']/)

  for (const setting of [
    'nodeIntegration: false',
    'contextIsolation: true',
    'sandbox: true',
    'webSecurity: true',
    'webviewTag: false'
  ]) {
    assert.match(main, new RegExp(setting.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
  }

  assert.match(main, /setWindowOpenHandler[\s\S]*action: 'deny'/)
  assert.match(main, /will-navigate[\s\S]*preventDefault/)
  assert.match(main, /will-attach-webview[\s\S]*preventDefault/)
  assert.match(main, /setPermissionRequestHandler[\s\S]*callback\(false\)/)
  assert.match(main, /setPermissionCheckHandler\(\(\) => false\)/)
})

test('main uses a development-only local renderer URL and preserves production file loading', () => {
  const main = readRepositoryFile('src/main/index.ts')

  assert.match(main, /if \(!is\.dev\) return undefined/)
  assert.match(main, /process\.env\['ELECTRON_RENDERER_URL'\]/)
  assert.match(main, /void mainWindow\.loadURL\(rendererDevUrl\)/)
  assert.match(main, /void mainWindow\.loadFile\(`\$\{__dirname\}\/\.\.\/renderer\/index\.html`\)/)
  assert.match(main, /url\.startsWith\('file:\/\/'\)/)
  assert.match(main, /new URL\(url\)\.origin === new URL\(referenceUrl\)\.origin/)
  assert.match(main, /will-navigate[\s\S]*getURL\(\)[\s\S]*rendererDevUrl/)
  assert.doesNotMatch(main, /shell\.openExternal/)
})

test('preload is side-effect-free and exposes no renderer bridge', () => {
  const preload = readRepositoryFile('src/preload/index.ts')
  const preloadTypes = readRepositoryFile('src/preload/index.d.ts')

  assert.equal(preload.trim(), 'export {}')
  assert.doesNotMatch(
    preload,
    /(?:import|require|contextBridge|ipcRenderer|electronAPI|window\.(?:electron|api))/
  )
  assert.doesNotMatch(preloadTypes, /(?:ElectronAPI|interface Window|\belectron\b|\bapi\b)/)
})

test('renderer entry point reaches only the static containment screen', () => {
  const app = readRepositoryFile('src/renderer/src/App.tsx')
  const containment = readRepositoryFile('src/renderer/src/components/EmergencyContainment.tsx')
  const environment = readRepositoryFile('src/renderer/src/env.d.ts')

  assert.match(app, /EmergencyContainment/)
  assert.doesNotMatch(
    app,
    /(?:ModList|Logs|Settings|UpdateNotification|Versions|useStore|window\.|fetch\(|localStorage|sessionStorage)/
  )
  assert.doesNotMatch(environment, /(?:interface Window|\belectron\b|\bapi\b|IAPI)/)
  assert.doesNotMatch(
    containment,
    /(?:window\.|fetch\(|localStorage|sessionStorage|<a\b|https?:\/\/|disabled\s*=)/
  )

  for (const text of [
    'PalGuard 緊急安全モード',
    'Palworldのインストール先、MOD、PAK、ログ、セーブデータ、設定ファイル',
    'v1.2.1を使ってファイルを変更しないでください',
    'PalGuard Emergency Safety Mode',
    'Palworld installation, MODs, PAKs, logs, save data, or configuration files',
    'Do not use v1.2.1 to modify files'
  ]) {
    assert.match(containment, new RegExp(text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
  }
})

test('document language metadata is initialized and synchronized with the selected language', () => {
  const html = readRepositoryFile('src/renderer/index.html')
  const containment = readRepositoryFile('src/renderer/src/components/EmergencyContainment.tsx')

  assert.match(html, /<html\s+lang="ja">/)
  assert.match(containment, /type Language = 'ja' \| 'en'/)
  assert.match(
    containment,
    /useEffect\(\(\) => \{[\s\S]*document\.documentElement\.lang = language[\s\S]*\}, \[language\]\)/
  )
})

test('renderer CSP denies network, frames, objects, and form submissions', () => {
  const html = readRepositoryFile('src/renderer/index.html')
  for (const directive of [
    "default-src 'self'",
    "script-src 'self'",
    "object-src 'none'",
    "base-uri 'none'",
    "frame-src 'none'",
    "form-action 'none'",
    "connect-src 'none'"
  ]) {
    assert.match(html, new RegExp(directive.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
  }
})

test('built Main and Preload bundles contain no privileged legacy entry points', () => {
  const mainPreloadBundleFiles = [
    ...collectJavaScriptFiles(join(repositoryRoot, 'out/main')),
    ...collectJavaScriptFiles(join(repositoryRoot, 'out/preload'))
  ]
  const rendererBundleFiles = collectJavaScriptFiles(join(repositoryRoot, 'out/renderer'))
  assert.ok(
    mainPreloadBundleFiles.length > 0,
    'Build Main/Preload bundles before running containment tests'
  )
  assert.ok(
    rendererBundleFiles.length > 0,
    'Build the Renderer bundle before running containment tests'
  )

  const forbiddenChannels = [
    'select-folder',
    'get-settings',
    'check-updates',
    'scan-mods',
    'read-logs',
    'reset-load-order',
    'scan-conflicts',
    'toggle-mod',
    'set-load-order'
  ]
  const forbiddenMainPreloadStrings = [
    'ipcRenderer',
    'electronAPI',
    'shell.openExternal',
    'Pal/Content/Paks',
    'mods.txt',
    'UE4SS.log',
    'Pal/Saved'
  ]

  for (const bundleFile of [...mainPreloadBundleFiles, ...rendererBundleFiles]) {
    const bundle = readFileSync(bundleFile, 'utf8')
    for (const forbiddenString of forbiddenChannels) {
      assert.equal(
        bundle.includes(forbiddenString),
        false,
        `${forbiddenString} found in ${bundleFile}`
      )
    }
  }

  for (const bundleFile of mainPreloadBundleFiles) {
    const bundle = readFileSync(bundleFile, 'utf8')
    for (const forbiddenString of forbiddenMainPreloadStrings) {
      assert.equal(
        bundle.includes(forbiddenString),
        false,
        `${forbiddenString} found in ${bundleFile}`
      )
    }
  }
})
