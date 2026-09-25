// Copies the built read-only native helper into the Tauri sidecar location.
// Tauri bundles `binaries/b1_helper-<target-triple>.exe` next to PalGuard.exe
// as `b1_helper.exe`, which is where the backend resolves it at runtime.
import { createHash } from 'node:crypto'
import { copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const source = join(root, 'tmp', 'windows-primitive-p0-build', 'b1', 'Release', 'b1_helper.exe')
const destination = join(root, 'src-tauri', 'binaries', 'b1_helper-x86_64-pc-windows-msvc.exe')

if (process.platform !== 'win32') {
  console.error('The native helper is Windows-only. Build the release on Windows x64.')
  process.exit(1)
}
if (!existsSync(source) || !lstatSync(source).isFile()) {
  console.error(`Native helper not found: ${source}`)
  console.error(
    'Build prototype\\windows-primitive-p0\\b1_helper.vcxproj (Release|x64) first. See docs/RELEASE_CHECKLIST.md.'
  )
  process.exit(1)
}
mkdirSync(dirname(destination), { recursive: true })
copyFileSync(source, destination)
const digest = createHash('sha256').update(readFileSync(destination)).digest('hex')
console.log(`Staged native helper: ${destination}`)
console.log(`SHA-256: ${digest}`)
