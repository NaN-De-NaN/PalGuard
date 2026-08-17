[CmdletBinding()]
param([ValidateSet('SelfTest')][string]$ProvisionerMode='SelfTest')
Set-StrictMode -Version 3.0
$ErrorActionPreference='Stop'

# The production controller imports only the function-only private core. This
# executable SelfTest wrapper runs the CLI in a child scope and cannot overwrite
# the parent controller's Mode, Stage, RunId, Operation, Result, Context, or Error.
$controller=Join-Path $PSScriptRoot 'Invoke-P0SyntheticLab.ps1'
& $controller -Mode ProvisioningSelfTest -Phase P2
