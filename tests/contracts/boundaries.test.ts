import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import test from 'node:test'

const sourceFiles = (root: string): readonly string[] => {
  const entries = readdirSync(root, { withFileTypes: true })
  const files: string[] = []
  for (const entry of entries) {
    const path = join(root, entry.name)
    if (entry.isDirectory()) files.push(...sourceFiles(path))
    else if (entry.name.endsWith('.ts')) files.push(path)
  }
  return files
}

test('shared and application sources remain outside runtime and mutation boundaries', () => {
  const forbidden =
    /(?:from\s+|require\(|import\()["'](?:electron|react|react-dom|node:|fs|path|http|https|net)|ipcMain|ipcRenderer|contextBridge|scan-mods|toggle-mod|set-load-order|InstallPlan|DeploymentPlan|ExecutableInstallRule|ResolvedTarget|SafeTarget|JSON\.parse|\bany\b|@ts-ignore|unknown\s+as\s+/u
  const shared = sourceFiles(join(process.cwd(), 'src', 'shared'))
  const application = sourceFiles(join(process.cwd(), 'src', 'application'))
  assert.ok(shared.length > 0)
  assert.ok(application.length > 0)
  for (const file of [...shared, ...application])
    assert.doesNotMatch(readFileSync(file, 'utf8'), forbidden, file)
  assert.doesNotMatch(
    shared.map((file) => readFileSync(file, 'utf8')).join('\n'),
    /src\/application|src\\application/u
  )
})
