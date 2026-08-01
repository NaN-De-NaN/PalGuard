import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)))
const controllerPath = join(
  repositoryRoot,
  'prototype',
  'windows-primitive-p0',
  'lab',
  'Invoke-P1SyntheticLab.ps1'
)

test('P1 schema-object validation avoids Windows PowerShell JSON argv corruption', () => {
  const controller = readFileSync(controllerPath, 'utf8')

  assert.match(controller, /\[IO\.Path\]::GetTempPath\(\)/)
  assert.match(controller, /Write-P0CreateNewJson \$temporaryJson \$Value/)
  assert.match(controller, /Invoke-P1SchemaValidation \$SchemaPath \$temporaryJson/)
  assert.match(controller, /finally\{[\s\S]*Remove-Item -LiteralPath \$temporaryJson/)
  assert.doesNotMatch(
    controller,
    /P1SchemaObjectValidatorCode \$SchemaPath \$json \$script:P1ManifestSchemaPath/
  )
})