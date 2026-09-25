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
  assert.doesNotMatch(main, /from\s*["'](?:node:)?(?:fs|fs\/promises|http|https|net)["']/)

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
  assert.match(main, /import \{ join \} from 'node:path'/)
  assert.match(main, /import \{ pathToFileURL \} from 'node:url'/)
  assert.match(main, /const rendererHtmlPath = join\(__dirname, '\.\.\/renderer\/index\.html'\)/)
  assert.match(main, /const rendererFileUrl = pathToFileURL\(rendererHtmlPath\)\.href/)
  assert.match(main, /void mainWindow\.loadURL\(rendererDevUrl\)/)
  assert.match(main, /void mainWindow\.loadFile\(rendererHtmlPath\)/)
  assert.match(main, /target\.protocol !== 'file:'/)
  assert.match(main, /target\.hostname !== ''/)
  assert.match(main, /target\.hash = ''/)
  assert.match(main, /target\.origin === allowedDevelopmentOrigin/)
  assert.match(main, /url\.username !== ''/)
  assert.match(main, /url\.password !== ''/)
  assert.doesNotMatch(main, /origin === new URL\(referenceUrl\)\.origin/)
  assert.match(main, /will-navigate[\s\S]*allowedDevelopmentOrigin[\s\S]*rendererFileUrl/)
  assert.doesNotMatch(main, /Pal\/Content\/Paks|mods\.txt|UE4SS\.log|Pal\/Saved/)
  assert.doesNotMatch(main, /shell\.openExternal/)
})

function isAllowedNavigation(targetUrl, allowedDevelopmentOrigin, allowedProductionUrl) {
  const httpProtocols = new Set(['http:', 'https:'])
  const loopbackHosts = new Set(['localhost', '127.0.0.1', '::1'])
  const isLoopbackHost = (hostname) =>
    loopbackHosts.has(hostname.toLowerCase().replace(/^\[|\]$/g, ''))

  try {
    const target = new URL(targetUrl)

    if (allowedDevelopmentOrigin) {
      if (
        !httpProtocols.has(target.protocol) ||
        !isLoopbackHost(target.hostname) ||
        target.username !== '' ||
        target.password !== ''
      ) {
        return false
      }
      return target.origin === allowedDevelopmentOrigin
    }

    const production = new URL(allowedProductionUrl)
    if (
      production.protocol !== 'file:' ||
      production.hostname !== '' ||
      production.username !== '' ||
      production.password !== '' ||
      production.port !== '' ||
      target.protocol !== 'file:' ||
      target.hostname !== '' ||
      target.username !== '' ||
      target.password !== '' ||
      target.port !== ''
    ) {
      return false
    }

    if (/^file:\/\/[^/?#]+/i.test(targetUrl.trim())) return false

    target.hash = ''
    return target.href === production.href
  } catch {
    return false
  }
}

test('navigation policy accepts only the verified production file or development origin', () => {
  const productionUrl = 'file:///C:/PalGuard/out/renderer/index.html'
  const allowedCases = [
    [productionUrl, undefined, 'production index.html'],
    [`${productionUrl}#section`, undefined, 'production fragment'],
    ['http://localhost:5173/next', 'http://localhost:5173', 'localhost same origin'],
    ['https://localhost:5173/next', 'https://localhost:5173', 'HTTPS localhost same origin'],
    ['http://127.0.0.1:5173/next', 'http://127.0.0.1:5173', 'IPv4 loopback same origin'],
    ['http://[::1]:5173/next', 'http://[::1]:5173', 'IPv6 loopback same origin']
  ]

  for (const [targetUrl, developmentOrigin, label] of allowedCases) {
    assert.equal(
      isAllowedNavigation(targetUrl, developmentOrigin, productionUrl),
      true,
      `expected allowed: ${label}`
    )
  }

  const rejectedCases = [
    ['data:text/html,<script>alert(1)</script>', undefined, 'data URL'],
    ['javascript:alert(1)', undefined, 'javascript URL'],
    ['about:blank', undefined, 'about URL'],
    ['file://server/share/index.html', undefined, 'UNC file URL'],
    ['file://localhost/C:/PalGuard/out/renderer/index.html', undefined, 'localhost file authority'],
    ['file:///C:/PalGuard/out/renderer/other.html', undefined, 'sibling file'],
    ['file:///C:/PalGuard/out/index.html', undefined, 'parent directory file'],
    ['http://localhost:5174/next', 'http://localhost:5173', 'different port'],
    ['http://localhost.example.com/next', 'http://localhost:5173', 'lookalike hostname'],
    ['http://192.168.0.10:5173/next', 'http://localhost:5173', 'LAN address'],
    ['https://example.com/', 'http://localhost:5173', 'external HTTPS'],
    ['http://user:password@localhost:5173/next', 'http://localhost:5173', 'credentials'],
    ['not a URL', 'http://localhost:5173', 'malformed URL']
  ]

  for (const [targetUrl, developmentOrigin, label] of rejectedCases) {
    assert.equal(
      isAllowedNavigation(targetUrl, developmentOrigin, productionUrl),
      false,
      `expected rejected: ${label}`
    )
  }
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

test('Tauri renderer exposes bounded scan and report export operations only', () => {
  const app = readRepositoryFile('src/renderer/src/App.tsx')
  const css = readRepositoryFile('src/renderer/src/assets/main.css')
  const environment = readRepositoryFile('src/renderer/src/env.d.ts')

  assert.match(app, /from '@tauri-apps\/api\/core'/)
  assert.match(app, /from '@tauri-apps\/plugin-dialog'/)
  assert.match(app, /open\(\{[\s\S]*directory: true,[\s\S]*multiple: false/)
  assert.match(app, /invoke<ScanResult>\('scan_steam_client'/)
  assert.match(app, /invoke<PrerequisiteVersionReport>\('check_prerequisite_versions'/)
  assert.match(app, /invoke<Ue4ssManagementAssessment>\('assess_ue4ss_management'/)
  assert.match(app, /invoke<\{ readonly filename: string \}>\('export_diagnostic_report'/)
  assert.match(
    app,
    /className="button button-secondary manual-pak-batch-select-button"[\s\S]*複数PAKを選択/
  )
  assert.match(app, /multiple: true[\s\S]*一括インストールするManual PAKを選択/)
  assert.match(app, /setManualPakBatchInstallSources\(selected\)/)
  assert.match(app, /manualPakBatchInstallSources\.length}件選択中（2〜64件）/)
  assert.match(app, /function ManualPakTargetRoot\([\s\S]*root \?\? 'Palworldフォルダーを選択してください'/)
  assert.match(app, /<ManualPakTargetRoot root=\{candidateRoot\} \/>/)
  assert.match(app, /<ManualPakTargetRoot root=\{candidateRoot\} label="書き込み先" \/>/)
  assert.match(app, /manual-pak-real-write-warning[\s\S]*このPalworld環境へ実際にPAKを書き込みます。[\s\S]*candidateRoot/)
  assert.match(app, /className="button button-primary manual-pak-real-write-button"[\s\S]*この\{manualPakBatchInstallState\.response\.selectedCount\}件をインストールする/)
  const buttonTags = [...app.matchAll(/<button\b[^>]*>/g)].map(([tag]) => tag)
  assert.ok(buttonTags.length > 0)
  assert.ok(buttonTags.every((tag) => /\bclassName=/.test(tag)))
  assert.match(app, /className="button button-danger manual-pak-real-write-button"[\s\S]*アンインストールする/)
  assert.match(app, /manual-pak-real-write-warning[\s\S]*UE4SS本体ファイルをPalworld環境へ書き込みます/)
  assert.match(css, /button:not\(:disabled\)\s*\{\s*cursor:\s*pointer;/)
  assert.match(css, /button:disabled\s*\{\s*cursor:\s*not-allowed;/)
  assert.match(css, /\.button-danger\s*\{/)
  assert.match(css, /\.manual-pak-target-root\s*\{/)
  assert.match(app, /request:\s*\{\s*candidateRoot\s*\}/)
  assert.match(app, /Palworld is stopped/)
  assert.match(app, /Steam is not updating or installing Palworld/)
  assert.match(app, /kind: 'idle'/)
  assert.match(app, /kind: 'loading'/)
  assert.match(app, /kind: 'success'/)
  assert.match(app, /kind: 'failure'/)
  assert.match(app, /setPrerequisiteState\(\{ kind: 'loading' \}\)/)
  assert.match(app, /setPrerequisiteState\(\{ kind: 'failure', message: errorMessage\(error\) \}\)/)
  assert.match(app, /disabled=\{prerequisiteState\.kind === 'loading'\}/)
  assert.match(app, /window\.localStorage\.getItem\(LAST_PALWORLD_ROOT_STORAGE_KEY\)/)
  assert.match(app, /window\.localStorage\.setItem\(LAST_PALWORLD_ROOT_STORAGE_KEY, candidateRoot\)/)
  assert.doesNotMatch(
    app,
    /(?:@tauri-apps\/plugin-(?:fs|shell|process)|ModList|Logs|Settings|UpdateNotification|Versions|useStore|window\.(?!localStorage)|fetch\(|sessionStorage)/
  )
  assert.doesNotMatch(environment, /(?:interface Window|\belectron\b|\bapi\b|IAPI)/)
})

test('Tauri backend keeps MVP-3 filesystem authority fixed, bounded, and read-only', () => {
  const backend = readRepositoryFile('src-tauri/src/lib.rs')
  const prerequisite = readRepositoryFile('src-tauri/src/prerequisite.rs')
  // Test fixtures may create/remove synthetic files; only runtime code is a write surface.
  const ue4ssManagement = readRepositoryFile('src-tauri/src/ue4ss_management.rs').split('#[cfg(test)]\nmod tests')[0]
  const inventory = readRepositoryFile('src-tauri/src/inventory.rs')
  const runtime = backend.split('#[cfg(test)]')[0]
  const cargo = readRepositoryFile('src-tauri/Cargo.toml')
  assert.match(runtime, /MVP1_FIXTURE_LOCATOR: &str = "repo:\/\/fixtures\/mvp1-steam-client"/)
  assert.match(runtime, /candidate_root\.len\(\) > 32_768/)
  assert.match(runtime, /observe-palworld-root/)
  assert.match(runtime, /const DEFAULT_MAX_OBSERVATIONS: usize = 128/)
  assert.match(runtime, /const MAX_DIRECTORY_ENTRIES_PER_AREA: usize = 64/)
  assert.match(runtime, /FILE_ATTRIBUTE_REPARSE_POINT/)
  assert.match(runtime, /fs::symlink_metadata\(path\)/)
  assert.match(runtime, /canonical_candidate\.starts_with\(&canonical_root\)/)
  assert.match(runtime, /confirmed_directory != directory/)
  assert.match(runtime, /fs::read_dir\(&directory\)/)
  assert.match(runtime, /generate_handler!\[[\s\S]*scan_steam_client_command,[\s\S]*export_diagnostic_report_command/)
  assert.match(runtime, /check_prerequisite_versions_command/)
  assert.match(runtime, /assess_ue4ss_management_command/)
  assert.match(prerequisite, /api\.github\.com\/repos\/Okaetsu\/PalSchema\/releases\/latest/)
  assert.match(prerequisite, /api\.github\.com\/repos\/Okaetsu\/RE-UE4SS\/releases\/latest/)
  assert.match(ue4ssManagement, /inspect_bounded_archive_entries/)
  assert.match(ue4ssManagement, /real_environment_writes: 0/)
  assert.match(cargo, /reqwest\s*=\s*\{[^\n]*features\s*=\s*\[\"rustls\"\]/)
  assert.doesNotMatch(cargo, /rustls-no-provider/)
  assert.doesNotMatch(prerequisite, /CryptoProvider|install_default/)
  assert.doesNotMatch(runtime, /fetch_url|check_github_repo|download_asset/)
  assert.match(runtime, /app_data_dir\(\)/)
  assert.match(runtime, /REPORT_DIRECTORY: &str = "reports"/)
  assert.match(runtime, /MAX_REPORT_CONTENT_BYTES/)
  assert.match(runtime, /create_new\(true\)/)
  assert.doesNotMatch(runtime, /(?:fs::write|File::create|remove_file|remove_dir|fs::rename)/)
  assert.doesNotMatch(ue4ssManagement, /(?:fs::write|File::create|remove_file|remove_dir|fs::rename)/)
  assert.doesNotMatch(runtime, /(?:Pal\\\\Saved|SaveGames)/)
  assert.doesNotMatch(inventory, /(?:Pal\\\\Saved|SaveGames|fs::|std::process|Command::new)/)
  assert.match(cargo, /tauri-plugin-dialog/)
})

test('1.0 Whole-MOD, profile, and Workshop surfaces never mutate MOD or Steam content', () => {
  const runtime = (path) => readRepositoryFile(path).split('#[cfg(test)]')[0]
  const wholeMod = runtime('src-tauri/src/whole_mod.rs')
  const profiles = runtime('src-tauri/src/profiles.rs')
  const workshop = runtime('src-tauri/src/workshop.rs')
  const metadata = runtime('src-tauri/src/app_metadata.rs')
  // Workshop's single process launch opens the backend-built official item page.
  assert.equal((workshop.match(/Command::new/g) ?? []).length, 1)
  assert.match(workshop, /Command::new\("explorer\.exe"\)\s*\.arg\(url\)/)
  assert.match(workshop, /item_page_url\(&request\.workshop_id\)/)
  for (const source of [wholeMod, profiles, workshop, metadata]) {
    // No Steam impersonation or Steam metadata mutation vectors.
    assert.doesNotMatch(source, /(?:steam_appid|SteamAPI_Init|SubscribeItem|appmanifest|appworkshop_|\.acf\b)/)
  }
  assert.doesNotMatch(workshop, /(?:fs::write|File::create|remove_file|remove_dir|fs::rename)/)
  for (const source of [wholeMod, profiles, metadata]) {
    assert.doesNotMatch(source, /(?:fs::write|File::create|remove_file|remove_dir|fs::rename|Command::new|std::process)/)
    assert.doesNotMatch(source, /(?:Pal\\\\Saved|SaveGames)/)
  }
  // Only PalGuard app-data metadata is written, create-new and verified.
  assert.match(metadata, /app_data_dir\(\)/)
  assert.match(metadata, /create_new\(true\)/)
  assert.doesNotMatch(workshop, /(?:write_new_record|OpenOptions|create_new)/)
  assert.match(workshop, /NONE_STEAM_MANAGED_READ_ONLY/)
  assert.match(wholeMod, /UNSUPPORTED_COMPANION_MUTATION/)
  assert.match(profiles, /UNSUPPORTED_IN_1_0/)
  // Dedicated server: ActiveModList only, never saves, sources, or process control.
  const server = runtime('src-tauri/src/dedicated_server.rs')
  assert.doesNotMatch(server, /(?:fs::write|File::create|remove_file|remove_dir|fs::rename|Command::new|std::process)/)
  assert.match(server, /config_edit::apply/)
  assert.match(server, /SAVE_DATA/)
  // A WorkshopRootDir string is never read authority outside approved roots.
  assert.match(server, /EXTERNAL_WORKSHOP_ROOT_REQUIRES_EXPLICIT_APPROVAL/)
  // mods.txt authority needs last-run UE4SS.log evidence, not PalGuard's env.
  const modsTxt = runtime('src-tauri/src/ue4ss_mods_txt.rs')
  assert.match(modsTxt, /runtime_log_blockers\(/)
  assert.match(modsTxt, /UE4SS_LOG_EVIDENCE_INCOMPLETE/)
  assert.match(modsTxt, /MODS_FOLDER_PATH_REDIRECT/)
  const configEdit = runtime('src-tauri/src/config_edit.rs')
  assert.doesNotMatch(configEdit, /(?:remove_dir|Command::new|std::process)/)
  // The only removals are this operation's own temp/next files.
  assert.equal((configEdit.match(/remove_file/g) ?? []).length, 3)
  // Unknown bundle state must block profile plans instead of reading as "no bundles".
  assert.match(profiles, /WHOLE_MOD_STATE_UNAVAILABLE/)
  assert.doesNotMatch(wholeMod, /unwrap_or_default\(\)/)
})

test('1.0 renderer panels have no filesystem, shell, network, or browser-storage authority', () => {
  for (const path of [
    'src/renderer/src/components/WholeModPanel.tsx',
    'src/renderer/src/components/ProfilePanel.tsx',
    'src/renderer/src/components/WorkshopPanel.tsx',
    'src/renderer/src/components/Ue4ssModsTxtPanel.tsx',
    'src/renderer/src/components/DedicatedServerPanel.tsx',
    'src/renderer/src/dedicatedServerContract.ts',
    'src/renderer/src/ue4ssModsTxtContract.ts',
    'src/renderer/src/wholeModContract.ts',
    'src/renderer/src/profileContract.ts',
    'src/renderer/src/workshopContract.ts'
  ]) {
    assert.doesNotMatch(
      readRepositoryFile(path),
      /(?:@tauri-apps\/plugin-(?:fs|shell|process)|window\.|fetch\(|sessionStorage|localStorage|dangerouslySetInnerHTML)/
    )
  }
})

test('release builds use only the bundled native helper sidecar', () => {
  const runtime = readRepositoryFile('src-tauri/src/lib.rs').split('#[cfg(test)]')[0]
  assert.match(runtime, /cfg!\(debug_assertions\) && dev_helper\.exists\(\)/)
  const release = JSON.parse(readRepositoryFile('src-tauri/tauri.windows-release.conf.json'))
  assert.deepEqual(release.bundle.externalBin, ['binaries/b1_helper'])
  assert.equal(release.bundle.windows.nsis.installMode, 'currentUser')
})

test('Windows dev launcher scopes Cargo PATH to npm tauri:dev and forwards its exit code', () => {
  const launcher = readRepositoryFile('dev-tauri.bat')

  assert.match(launcher, /@echo off/)
  assert.match(launcher, /setlocal/)
  assert.match(launcher, /cd \/d "%~dp0"/)
  assert.match(launcher, /set "PATH=%USERPROFILE%\\.cargo\\bin;%PATH%"/)
  assert.match(launcher, /npm run tauri:dev/)
  assert.match(launcher, /exit \/b %ERRORLEVEL%/)
  assert.doesNotMatch(launcher, /(?:setx|reg(?:istry)?\s|rustup\s|npm install|PowerShell)/i)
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
  const tauri = JSON.parse(readRepositoryFile('src-tauri/tauri.conf.json'))
  assert.doesNotMatch(html, /Content-Security-Policy/)
  for (const directive of [
    "default-src 'self'",
    "style-src 'self' 'unsafe-inline'",
    "script-src 'self'",
    "object-src 'none'",
    "base-uri 'none'",
    "frame-src 'none'",
    "form-action 'none'",
    "connect-src 'none'"
  ]) {
    assert.match(tauri.app.security.csp, new RegExp(directive.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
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
