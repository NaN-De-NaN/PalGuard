[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Mode,

    [Parameter()]
    [string]$ApprovalToken,

    [Parameter()]
    [string]$Phase = 'P0',

    [Parameter()]
    [string]$RunId
)

Set-StrictMode -Version 3.0
$ErrorActionPreference = 'Stop'

$script:ControllerVersion = 'palguard.p0.synthetic-lab-controller/1'
$script:MarkerSchemaVersion = 'palguard.p0.controller-ownership/1'
$script:BoundaryId = 'PALGUARD-P0-LAB-V1'
$script:ApprovalTokenValue = 'PALGUARD-P0-RUNTIME-APPROVED'
$script:LabParent = 'C:\PalGuard-Lab\stage2-cne-p0'
$script:ParentMarkerName = '.palguard-p0-lab-owner.json'
$script:RunMarkerName = '.palguard-p0-run-owner.json'
$script:ObserverLogMaximumBytes = 1048576
$script:FixtureChildName = 'normal-child'
$script:CaseId = 'LAB-NORMAL-01'
$script:ObserverTimeoutMilliseconds = 30000
$script:AllowedModes = @('SelfTest', 'DiagnosticSelfTest', 'ProvisioningSelfTest', 'FixedRootProvisioning', 'PartialStateCleanupSelfTest', 'PartialStateCleanup', 'Preflight', 'Execute', 'InspectLeftovers', 'FinalizeEvidence')
$script:AllowedEvidenceIds = @('WIN-ROOT-01', 'WIN-OPEN-01', 'WIN-ID-01')
$script:EvidenceArtifactNames = @(
    'run-manifest.json',
    'environment.json',
    'primitive-results.jsonl',
    'handle-identity.jsonl',
    'errors.jsonl',
    'cleanup-result.json',
    'leftovers.json',
    'recovery-result.json',
    'run-summary.json'
)
$script:ControlFileNames = @(
    'run-manifest.json',
    'observer.stdout.log',
    'observer.stderr.log'
)
$script:RepositoryRoot = [System.IO.Path]::GetFullPath(
    [System.IO.Path]::Combine($PSScriptRoot, '..', '..', '..')
)
$script:ObserverPath = [System.IO.Path]::Combine(
    $script:RepositoryRoot,
    'tmp',
    'windows-primitive-p0-build',
    'bin',
    'Release',
    'p0_observer.exe'
)
$script:ManifestSchemaPath = [System.IO.Path]::Combine(
    $script:RepositoryRoot,
    'prototype',
    'windows-primitive-p0',
    'schemas',
    'run-manifest.schema.json'
)
$script:EvidenceSchemaPath = [System.IO.Path]::Combine(
    $script:RepositoryRoot,
    'prototype',
    'windows-primitive-p0',
    'schemas',
    'evidence-artifacts.schema.json'
)

function Get-P0CanonicalPath {
    param([Parameter(Mandatory = $true)][string]$Path)

    $fullPath = [System.IO.Path]::GetFullPath($Path)
    $root = [System.IO.Path]::GetPathRoot($fullPath)
    if (-not [string]::Equals($fullPath, $root, [System.StringComparison]::OrdinalIgnoreCase)) {
        $fullPath = $fullPath.TrimEnd(
            [System.IO.Path]::DirectorySeparatorChar,
            [System.IO.Path]::AltDirectorySeparatorChar
        )
    }
    return $fullPath
}

function Test-P0PathEqual {
    param(
        [Parameter(Mandatory = $true)][string]$Left,
        [Parameter(Mandatory = $true)][string]$Right
    )

    return [string]::Equals(
        (Get-P0CanonicalPath -Path $Left),
        (Get-P0CanonicalPath -Path $Right),
        [System.StringComparison]::OrdinalIgnoreCase
    )
}

function Test-P0PathContained {
    param(
        [Parameter(Mandatory = $true)][string]$Parent,
        [Parameter(Mandatory = $true)][string]$Candidate,
        [switch]$AllowParent
    )

    $canonicalParent = Get-P0CanonicalPath -Path $Parent
    $canonicalCandidate = Get-P0CanonicalPath -Path $Candidate
    if (Test-P0PathEqual -Left $canonicalParent -Right $canonicalCandidate) {
        return $AllowParent.IsPresent
    }
    $prefix = $canonicalParent + [System.IO.Path]::DirectorySeparatorChar
    return $canonicalCandidate.StartsWith($prefix, [System.StringComparison]::OrdinalIgnoreCase)
}

function Assert-P0Mode {
    param([Parameter(Mandatory = $true)][string]$RequestedMode)

    if ($script:AllowedModes -cnotcontains $RequestedMode) {
        throw "Unknown mode '$RequestedMode'."
    }
}

function Assert-P0Authorization {
    param(
        [Parameter(Mandatory = $true)][string]$RequestedMode,
        [AllowNull()][string]$Token
    )

    if ($RequestedMode -ceq 'Execute') {
        if ($Token -cne $script:ApprovalTokenValue) {
            throw 'Execute requires the exact runtime approval token.'
        }
        return
    }
    if (-not [string]::IsNullOrEmpty($Token)) {
        throw 'ApprovalToken is accepted only with Execute mode.'
    }
}

function Test-P0RunId {
    param([Parameter(Mandatory = $true)][string]$RunId)

    return $RunId -cmatch '^[0-9a-f]{32}$'
}

function New-P0RunId {
    return [System.Guid]::NewGuid().ToString('N').ToLowerInvariant()
}

function Assert-P0ExactProperties {
    param(
        [Parameter(Mandatory = $true)][object]$Object,
        [Parameter(Mandatory = $true)][string[]]$Names,
        [Parameter(Mandatory = $true)][string]$Context
    )

    $actual = if ($Object -is [System.Collections.IDictionary]) {
        @($Object.Keys)
    }
    else {
        @($Object.PSObject.Properties.Name)
    }
    $missing = @($Names | Where-Object { $actual -cnotcontains $_ })
    $unknown = @($actual | Where-Object { $Names -cnotcontains $_ })
    if ($missing.Count -ne 0 -or $unknown.Count -ne 0) {
        throw "$Context has missing or unknown properties."
    }
}


function Assert-P0StringValue {
    param(
        [AllowNull()][object]$Value,
        [Parameter(Mandatory = $true)][string]$Context,
        [int]$MinimumLength = 1,
        [int]$MaximumLength = 128
    )

    if ($Value -isnot [string] -or
        $Value.Length -lt $MinimumLength -or
        $Value.Length -gt $MaximumLength) {
        throw "$Context is not a bounded string."
    }
}

function Assert-P0BooleanValue {
    param(
        [AllowNull()][object]$Value,
        [Parameter(Mandatory = $true)][string]$Context
    )

    if ($Value -isnot [bool]) {
        throw "$Context is not a JSON boolean."
    }
}

function Assert-P0NullableInteger {
    param(
        [AllowNull()][object]$Value,
        [Parameter(Mandatory = $true)][string]$Context,
        [switch]$NonNegative
    )

    if ($null -eq $Value) {
        return
    }
    if ($Value -is [bool] -or $Value -isnot [System.ValueType]) {
        throw "$Context is not a JSON integer or null."
    }
    $converted = 0L
    if (-not [long]::TryParse([string]$Value, [ref]$converted)) {
        throw "$Context is not a JSON integer or null."
    }
    if ($NonNegative -and $converted -lt 0) {
        throw "$Context must be non-negative."
    }
}

function Assert-P0CloseResult {
    param(
        [Parameter(Mandatory = $true)][object]$CloseResult,
        [Parameter(Mandatory = $true)][string]$Context
    )

    Assert-P0ExactProperties -Object $CloseResult -Names @(
        'attempted',
        'succeeded',
        'rawWin32Error'
    ) -Context $Context
    Assert-P0BooleanValue -Value $CloseResult.attempted -Context "$Context attempted"
    Assert-P0BooleanValue -Value $CloseResult.succeeded -Context "$Context succeeded"
    Assert-P0NullableInteger -Value $CloseResult.rawWin32Error -Context "$Context rawWin32Error" -NonNegative
}

function Assert-P0CleanupState {
    param(
        [Parameter(Mandatory = $true)][object]$CleanupState,
        [Parameter(Mandatory = $true)][string]$Context,
        [switch]$RequireSuccess
    )

    Assert-P0ExactProperties -Object $CleanupState -Names @(
        'manifest',
        'root',
        'child',
        'evidenceSink'
    ) -Context $Context
    foreach ($name in @('manifest', 'root', 'child', 'evidenceSink')) {
        $closeResult = $CleanupState.$name
        Assert-P0CloseResult -CloseResult $closeResult -Context "$Context $name"
        if ($RequireSuccess -and
            ($closeResult.attempted -ne $true -or $closeResult.succeeded -ne $true)) {
            throw "$Context does not prove successful cleanup for $name."
        }
    }
}

function Assert-P0TagObservation {
    param(
        [AllowNull()][object]$TagObservation,
        [Parameter(Mandatory = $true)][string]$Context
    )

    if ($null -eq $TagObservation) {
        return
    }
    Assert-P0ExactProperties -Object $TagObservation -Names @(
        'fileAttributes',
        'reparseTag',
        'isDirectory',
        'isReparsePoint'
    ) -Context $Context
    Assert-P0NullableInteger -Value $TagObservation.fileAttributes -Context "$Context fileAttributes" -NonNegative
    if ($null -eq $TagObservation.fileAttributes -or $null -eq $TagObservation.reparseTag) {
        throw "$Context requires integer tag fields."
    }
    Assert-P0NullableInteger -Value $TagObservation.reparseTag -Context "$Context reparseTag" -NonNegative
    Assert-P0BooleanValue -Value $TagObservation.isDirectory -Context "$Context isDirectory"
    Assert-P0BooleanValue -Value $TagObservation.isReparsePoint -Context "$Context isReparsePoint"
}

function Assert-P0IdentityPair {
    param(
        [AllowNull()][object]$IdentityPair,
        [Parameter(Mandatory = $true)][string]$Context
    )

    if ($null -eq $IdentityPair) {
        return
    }
    Assert-P0ExactProperties -Object $IdentityPair -Names @(
        'success',
        'identical',
        'first',
        'second'
    ) -Context $Context
    Assert-P0BooleanValue -Value $IdentityPair.success -Context "$Context success"
    Assert-P0BooleanValue -Value $IdentityPair.identical -Context "$Context identical"
    if ($IdentityPair.success -ne $true) {
        throw "$Context success must be true when the identity pair is present."
    }
    Assert-P0IdentityShape -Identity $IdentityPair.first -Context "$Context first identity"
    Assert-P0IdentityShape -Identity $IdentityPair.second -Context "$Context second identity"
}
function Assert-P0IdentityShape {
    param(
        [Parameter(Mandatory = $true)][object]$Identity,
        [Parameter(Mandatory = $true)][string]$Context
    )

    Assert-P0ExactProperties -Object $Identity -Names @(
        'volumeSerialNumber',
        'fileId128'
    ) -Context $Context
    if ([string]$Identity.volumeSerialNumber -cnotmatch '^[0-9a-f]{16}$' -or
        [string]$Identity.fileId128 -cnotmatch '^[0-9a-f]{32}$' -or
        [string]$Identity.volumeSerialNumber -ceq '0000000000000000' -or
        [string]$Identity.fileId128 -ceq '00000000000000000000000000000000') {
        throw "$Context is not a non-zero FILE_ID_INFO identity."
    }
}

function Test-P0IdentityEqual {
    param(
        [Parameter(Mandatory = $true)][object]$Left,
        [Parameter(Mandatory = $true)][object]$Right
    )

    return (
        [string]$Left.volumeSerialNumber -ceq [string]$Right.volumeSerialNumber -and
        [string]$Left.fileId128 -ceq [string]$Right.fileId128
    )
}

function New-P0MarkerObject {
    param(
        [Parameter(Mandatory = $true)][ValidateSet('lab-parent', 'run')]
        [string]$Scope,
        [AllowNull()][object]$RunId,
        [AllowNull()][object]$RootIdentity,
        [AllowNull()][object]$EvidenceIdentity,
        [AllowNull()][object]$ControlIdentity
    )

    return [ordered]@{
        schemaVersion = $script:MarkerSchemaVersion
        boundaryId = $script:BoundaryId
        controller = $script:ControllerVersion
        scope = $Scope
        runId = $RunId
        rootIdentity = $RootIdentity
        evidenceIdentity = $EvidenceIdentity
        controlIdentity = $ControlIdentity
    }
}

function ConvertFrom-P0MarkerJson {
    param(
        [Parameter(Mandatory = $true)][string]$Json,
        [Parameter(Mandatory = $true)][ValidateSet('lab-parent', 'run')]
        [string]$ExpectedScope,
        [AllowNull()][string]$ExpectedRunId
    )

    $marker = $Json | ConvertFrom-Json
    Assert-P0ExactProperties -Object $marker -Names @(
        'schemaVersion',
        'boundaryId',
        'controller',
        'scope',
        'runId',
        'rootIdentity',
        'evidenceIdentity',
        'controlIdentity'
    ) -Context 'Ownership marker'

    if ($marker.schemaVersion -cne $script:MarkerSchemaVersion -or
        $marker.boundaryId -cne $script:BoundaryId -or
        $marker.controller -cne $script:ControllerVersion -or
        $marker.scope -cne $ExpectedScope) {
        throw 'Ownership marker constants do not match.'
    }

    if ($ExpectedScope -ceq 'lab-parent') {
        if ($null -ne $marker.runId -or
            $null -ne $marker.rootIdentity -or
            $null -ne $marker.evidenceIdentity -or
            $null -ne $marker.controlIdentity) {
            throw 'Lab parent marker contains run-owned values.'
        }
    }
    else {
        if (-not (Test-P0RunId -RunId ([string]$marker.runId)) -or
            $marker.runId -cne $ExpectedRunId) {
            throw 'Run marker runId does not match.'
        }
        Assert-P0IdentityShape -Identity $marker.rootIdentity -Context 'Run marker root identity'
        Assert-P0IdentityShape -Identity $marker.evidenceIdentity -Context 'Run marker evidence identity'
        Assert-P0IdentityShape -Identity $marker.controlIdentity -Context 'Run marker control identity'
    }
    return $marker
}

function New-P0ManifestObject {
    param(
        [Parameter(Mandatory = $true)][string]$RunId,
        [Parameter(Mandatory = $true)][object]$RootIdentity,
        [Parameter(Mandatory = $true)][object]$EvidenceIdentity
    )

    if (-not (Test-P0RunId -RunId $RunId)) {
        throw 'Manifest builder received an invalid run ID.'
    }
    Assert-P0IdentityShape -Identity $RootIdentity -Context 'Manifest root identity'
    Assert-P0IdentityShape -Identity $EvidenceIdentity -Context 'Manifest evidence identity'

    $rootPath = Join-Path $script:LabParent "runs\$RunId\root"
    $evidencePath = Join-Path $script:LabParent "runs\$RunId\evidence"
    return [ordered]@{
        schemaVersion = 'palguard.p0.run-manifest/1'
        runId = $RunId
        createdAt = [DateTime]::UtcNow.ToString('o')
        controllerBuildId = $script:ControllerVersion
        environmentTupleId = 'windows-x64-p0-runtime-review'
        labBoundaryId = $script:BoundaryId
        labRoot = $rootPath
        labRootRef = "runs\$RunId\root"
        labRootRelativeComponents = @('runs', $RunId, 'root')
        expectedRootType = 'directory'
        expectedRootIdentity = $RootIdentity
        cases = @(
            [ordered]@{
                caseId = $script:CaseId
                evidenceIds = @($script:AllowedEvidenceIds)
                phase = 'P0'
                childComponent = $script:FixtureChildName
                expectedObjectKind = 'directory'
                requestedOperationProfileId = 'P0_CHILD_OPEN_V1'
                expectedSupportDisposition = 'SUPPORTED'
            }
        )
        expectedEvidenceSinkIdentity = $EvidenceIdentity
        artifactSinkRef = $evidencePath
        ownership = [ordered]@{
            controller = $script:ControllerVersion
            observer = 'palguard.p0.windows-primitive-observer/1'
            destructiveOperations = $false
        }
        limits = [ordered]@{
            maxManifestBytes = 1048576
            maxArtifactBytes = 8388608
            maxRunBytes = 67108864
            maxCases = 1
            maxChildComponentBytes = 255
        }
    }
}

function Assert-P0ManifestObject {
    param(
        [Parameter(Mandatory = $true)][object]$Manifest,
        [Parameter(Mandatory = $true)][string]$ExpectedRunId
    )

    Assert-P0ExactProperties -Object $Manifest -Names @(
        'schemaVersion',
        'runId',
        'createdAt',
        'controllerBuildId',
        'environmentTupleId',
        'labBoundaryId',
        'labRoot',
        'labRootRef',
        'labRootRelativeComponents',
        'expectedRootType',
        'expectedRootIdentity',
        'cases',
        'expectedEvidenceSinkIdentity',
        'artifactSinkRef',
        'ownership',
        'limits'
    ) -Context 'Run manifest'

    Assert-P0StringValue -Value $Manifest.createdAt -Context 'Run manifest createdAt' -MaximumLength 128
    Assert-P0StringValue -Value $Manifest.controllerBuildId -Context 'Run manifest controllerBuildId' -MaximumLength 128
    Assert-P0StringValue -Value $Manifest.environmentTupleId -Context 'Run manifest environmentTupleId' -MaximumLength 128
    if (-not (Test-P0RunId -RunId ([string]$Manifest.runId)) -or
        $Manifest.schemaVersion -cne 'palguard.p0.run-manifest/1' -or
        $Manifest.runId -cne $ExpectedRunId -or
        $Manifest.labBoundaryId -cne $script:BoundaryId -or
        $Manifest.expectedRootType -cne 'directory' -or
        $Manifest.labRoot -cne (Join-Path $script:LabParent "runs\$ExpectedRunId\root") -or
        $Manifest.labRootRef -cne "runs\$ExpectedRunId\root" -or
        $Manifest.artifactSinkRef -cne (Join-Path $script:LabParent "runs\$ExpectedRunId\evidence")) {
        throw 'Run manifest fixed values do not match.'
    }
    $components = @($Manifest.labRootRelativeComponents)
    if ($components.Count -ne 3 -or
        $components[0] -cne 'runs' -or
        $components[1] -cne $ExpectedRunId -or
        $components[2] -cne 'root') {
        throw 'Run manifest relative root components do not match.'
    }

    if (@($Manifest.cases).Count -ne 1) {
        throw 'Run manifest must contain exactly one case.'
    }
    $manifestCase = @($Manifest.cases)[0]
    Assert-P0ExactProperties -Object $manifestCase -Names @(
        'caseId',
        'evidenceIds',
        'phase',
        'childComponent',
        'expectedObjectKind',
        'requestedOperationProfileId',
        'expectedSupportDisposition'
    ) -Context 'Run manifest case'
    if ($manifestCase.caseId -cne $script:CaseId -or
        $manifestCase.phase -cne 'P0' -or
        $manifestCase.childComponent -cne $script:FixtureChildName -or
        $manifestCase.expectedObjectKind -cne 'directory' -or
        $manifestCase.requestedOperationProfileId -cne 'P0_CHILD_OPEN_V1' -or
        $manifestCase.expectedSupportDisposition -cne 'SUPPORTED') {
        throw 'Run manifest case values do not match.'
    }
    $caseEvidenceIds = @($manifestCase.evidenceIds)
    if ($caseEvidenceIds.Count -ne 3 -or
        @($caseEvidenceIds | Select-Object -Unique).Count -ne 3 -or
        @(Compare-Object -ReferenceObject $script:AllowedEvidenceIds -DifferenceObject $caseEvidenceIds).Count -ne 0) {
        throw 'Run manifest evidence IDs do not match.'
    }

    Assert-P0IdentityShape -Identity $Manifest.expectedRootIdentity -Context 'Manifest root identity'
    Assert-P0IdentityShape -Identity $Manifest.expectedEvidenceSinkIdentity -Context 'Manifest evidence identity'

    Assert-P0ExactProperties -Object $Manifest.ownership -Names @(
        'controller',
        'observer',
        'destructiveOperations'
    ) -Context 'Run manifest ownership'
    Assert-P0StringValue -Value $Manifest.ownership.controller -Context 'Run manifest ownership controller' -MaximumLength 128
    Assert-P0StringValue -Value $Manifest.ownership.observer -Context 'Run manifest ownership observer' -MaximumLength 128
    Assert-P0BooleanValue -Value $Manifest.ownership.destructiveOperations -Context 'Run manifest destructiveOperations'
    if ($Manifest.ownership.destructiveOperations -ne $false) {
        throw 'Run manifest cannot authorize destructive observer operations.'
    }

    Assert-P0ExactProperties -Object $Manifest.limits -Names @(
        'maxManifestBytes',
        'maxArtifactBytes',
        'maxRunBytes',
        'maxCases',
        'maxChildComponentBytes'
    ) -Context 'Run manifest limits'
    $expectedLimits = [ordered]@{
        maxManifestBytes = 1048576L
        maxArtifactBytes = 8388608L
        maxRunBytes = 67108864L
        maxCases = 1L
        maxChildComponentBytes = 255L
    }
    foreach ($name in $expectedLimits.Keys) {
        Assert-P0NullableInteger -Value $Manifest.limits.$name -Context "Run manifest limit $name" -NonNegative
        if ([long]$Manifest.limits.$name -ne $expectedLimits[$name]) {
            throw "Run manifest limit does not match: $name"
        }
    }
}
function Get-P0CleanupAllowlist {
    param([Parameter(Mandatory = $true)][string]$RunId)

    if (-not (Test-P0RunId -RunId $RunId)) {
        throw 'Cleanup allowlist received an invalid run ID.'
    }
    return [ordered]@{
        controlFiles = @($script:ControlFileNames)
        runFiles = @($script:RunMarkerName)
        rootEntries = @($script:FixtureChildName)
        evidenceFiles = @($script:EvidenceArtifactNames)
    }
}

function Test-P0ReparsePoint {
    param([Parameter(Mandatory = $true)][string]$LiteralPath)

    $item = Get-Item -LiteralPath $LiteralPath -Force
    return [bool]($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint)
}

function Assert-P0ExistingAncestorChain {
    param(
        [Parameter(Mandatory = $true)][string]$LiteralPath,
        [Parameter(Mandatory = $true)][string]$Context
    )

    $canonical = Get-P0CanonicalPath -Path $LiteralPath
    $root = [System.IO.Path]::GetPathRoot($canonical)
    $current = $root
    $relative = $canonical.Substring($root.Length)
    foreach ($component in @($relative.Split(@('\', '/'), [System.StringSplitOptions]::RemoveEmptyEntries))) {
        $current = Join-Path $current $component
        if (-not (Test-Path -LiteralPath $current)) {
            continue
        }
        if (Test-P0ReparsePoint -LiteralPath $current) {
            throw "$Context contains a reparse ancestor: $current"
        }
    }
}

function Read-P0BoundedUtf8File {
    param(
        [Parameter(Mandatory = $true)][string]$LiteralPath,
        [Parameter(Mandatory = $true)][int]$MaximumBytes
    )

    $stream = [System.IO.File]::Open(
        $LiteralPath,
        [System.IO.FileMode]::Open,
        [System.IO.FileAccess]::Read,
        [System.IO.FileShare]::ReadWrite
    )
    try {
        $length = [int][Math]::Min($stream.Length, [long]$MaximumBytes)
        $buffer = [byte[]]::new($length)
        $read = $stream.Read($buffer, 0, $length)
        return [System.Text.Encoding]::UTF8.GetString($buffer, 0, $read)
    }
    finally {
        $stream.Dispose()
    }
}

function Assert-P0FixedBoundary {
    $forbidden = @(
        'C:\',
        $env:SystemRoot,
        $env:ProgramFiles,
        $env:ProgramData,
        [Environment]::GetFolderPath([Environment+SpecialFolder]::UserProfile),
        [Environment]::GetFolderPath([Environment+SpecialFolder]::Desktop),
        [Environment]::GetFolderPath([Environment+SpecialFolder]::MyDocuments),
        [Environment]::GetFolderPath([Environment+SpecialFolder]::LocalApplicationData),
        [Environment]::GetFolderPath([Environment+SpecialFolder]::ApplicationData),
        $script:RepositoryRoot
    ) | Where-Object { -not [string]::IsNullOrWhiteSpace($_) }

    foreach ($path in $forbidden) {
        if ((Test-P0PathContained -Parent $path -Candidate $script:LabParent -AllowParent) -or
            (Test-P0PathContained -Parent $script:LabParent -Candidate $path -AllowParent)) {
            throw "Fixed lab parent overlaps a forbidden root: $path"
        }
    }
    if ($script:LabParent.IndexOf('Palworld', [System.StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $script:LabParent.IndexOf('Steam', [System.StringComparison]::OrdinalIgnoreCase) -ge 0) {
        throw 'Fixed lab parent contains a prohibited product path name.'
    }
}

function Read-P0JsonFile {
    param([Parameter(Mandatory = $true)][string]$LiteralPath)

    return (Get-Content -LiteralPath $LiteralPath -Raw) | ConvertFrom-Json
}
function Initialize-P0ProcessExitCapture {
    param([Parameter(Mandatory = $true)][object]$Process)

    try {
        # Start-Process -PassThru can return a Process whose exit-code state is
        # not initialized until the native handle is requested.
        [void]$Process.Handle
    }
    catch {
        throw "Observer process handle capture failed: $($_.Exception.Message)"
    }
}

function Get-P0ProcessExitResult {
    param([Parameter(Mandatory = $true)][object]$Process)

    try {
        [void]$Process.WaitForExit()
        if (-not $Process.HasExited) {
            throw 'The observer process did not report an exited state after WaitForExit.'
        }
        $exitCode = $Process.ExitCode
        if ($null -eq $exitCode -or $exitCode -isnot [int]) {
            throw 'The observer process returned no integer exit code.'
        }
        return [pscustomobject]@{
            captured = $true
            exitCode = [int]$exitCode
            failureReason = $null
        }
    }
    catch {
        return [pscustomobject]@{
            captured = $false
            exitCode = $null
            failureReason = "Observer exit code capture failed: $($_.Exception.Message)"
        }
    }
}

function Join-P0FailureReason {
    param(
        [Parameter(Mandatory = $true)][string]$Primary,
        [Parameter(Mandatory = $true)][string]$Secondary
    )

    return "$Primary $Secondary"
}

function Test-P0RuntimeResultContract {
    param([Parameter(Mandatory = $true)][object]$Report)

    return (
        $null -ne $Report.observerExitCode -and
        $Report.observerExitCode -eq 0 -and
        $Report.timedOut -eq $false -and
        $Report.outputLimitExceeded -eq $false -and
        $Report.evidenceValidated -eq $true -and
        $Report.evidenceRuntimeSuccess -eq $true -and
        $Report.cleanupSucceeded -eq $true -and
        $Report.leftoversInspected -eq $true -and
        $Report.hostState -in @('KNOWN', 'KNOWN_RETAINED_EVIDENCE')
    )
}

function Resolve-P0PostCleanupHostState {
    param([Parameter(Mandatory = $true)][object]$Inventory)

    if ($Inventory.success -ne $true -or
        $Inventory.hostState -notin @('KNOWN', 'KNOWN_RETAINED_EVIDENCE')) {
        throw "Post-cleanup inventory did not prove a known host state. $($Inventory.manualRecovery)"
    }
    return [string]$Inventory.hostState
}


function Assert-P0ParentInventory {
    if ((Test-Path -LiteralPath $script:LabParent) -and
        -not (Test-Path -LiteralPath $script:LabParent -PathType Container)) {
        throw 'Fixed lab parent exists with a non-directory type.'
    }
    if (-not (Test-Path -LiteralPath $script:LabParent -PathType Container)) {
        return
    }
    if (Test-P0ReparsePoint -LiteralPath $script:LabParent) {
        throw 'Fixed lab parent is a reparse point.'
    }

    $markerPath = Join-Path $script:LabParent $script:ParentMarkerName
    $knownParentEntries = @($script:ParentMarkerName, 'control', 'runs')
    $entries = @(Get-ChildItem -LiteralPath $script:LabParent -Force)
    $unknown = @($entries | Where-Object { $knownParentEntries -cnotcontains $_.Name })
    if ($unknown.Count -ne 0) {
        throw "Existing lab parent contains unknown entries: $($unknown.Name -join ', ')"
    }
    $markerEntries = @($entries | Where-Object { $_.Name -ceq $script:ParentMarkerName })
    if ($markerEntries.Count -ne 1 -or $markerEntries[0].PSIsContainer) {
        throw 'Existing lab parent lacks a regular-file ownership marker.'
    }
    foreach ($entry in $entries) {
        if ($entry.Name -ne $script:ParentMarkerName -and
            -not $entry.PSIsContainer) {
            throw "Known lab parent entry is not a directory: $($entry.Name)"
        }
        if ($entry.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
            throw "Lab parent entry is a reparse point: $($entry.Name)"
        }
    }
    [void](ConvertFrom-P0MarkerJson -Json (Get-Content -LiteralPath $markerPath -Raw) -ExpectedScope 'lab-parent' -ExpectedRunId $null)
}

function Invoke-P0SelfTest {
    $checks = [System.Collections.Generic.List[string]]::new()
    if ($PSVersionTable.PSEdition -notin @('Desktop', 'Core') -or $PSVersionTable.PSVersion.Major -lt 5) {
        throw 'PowerShell 5.1 or later is required.'
    }
    $checks.Add("PowerShell $($PSVersionTable.PSEdition) $($PSVersionTable.PSVersion)")
    if ($PSVersionTable.PSEdition -eq 'Core' -and -not $IsWindows) {
        throw 'Windows is required.'
    }
    if (-not [Environment]::Is64BitOperatingSystem) {
        throw 'Windows x64 is required.'
    }
    $checks.Add('Windows x64')

    Assert-P0FixedBoundary
    if (-not (Test-P0PathEqual -Left $script:LabParent -Right 'C:\PalGuard-Lab\stage2-cne-p0')) {
        throw 'Fixed lab parent changed.'
    }
    if (-not (Test-P0PathContained -Parent $script:LabParent -Candidate 'C:\PalGuard-Lab\stage2-cne-p0\runs\abc')) {
        throw 'Path containment helper rejected a valid child.'
    }
    if (Test-P0PathContained -Parent $script:LabParent -Candidate 'C:\PalGuard-Lab\stage2-cne-p0-escape') {
        throw 'Path containment helper accepted a sibling prefix.'
    }
    $checks.Add('Fixed constants and canonical containment')

    $validRunId = '0123456789abcdef0123456789abcdef'
    if (-not (Test-P0RunId -RunId $validRunId) -or
        (Test-P0RunId -RunId '0123456789ABCDEF0123456789ABCDEF') -or
        (Test-P0RunId -RunId '../0123456789abcdef0123456789a')) {
        throw 'Run ID validator failed.'
    }
    $checks.Add('Run ID validator')

    $identity = [pscustomobject]@{
        volumeSerialNumber = '0000000000000001'
        fileId128 = '00000000000000000000000000000001'
    }
    $manifest = New-P0ManifestObject -RunId $validRunId -RootIdentity $identity -EvidenceIdentity $identity
    Assert-P0ManifestObject -Manifest ([pscustomobject]$manifest) -ExpectedRunId $validRunId
    $checks.Add('Manifest object builder')

    $parentMarker = New-P0MarkerObject -Scope 'lab-parent' -RunId $null -RootIdentity $null -EvidenceIdentity $null -ControlIdentity $null
    [void](ConvertFrom-P0MarkerJson -Json ($parentMarker | ConvertTo-Json -Depth 8 -Compress) -ExpectedScope 'lab-parent' -ExpectedRunId $null)
    $runMarker = New-P0MarkerObject -Scope 'run' -RunId $validRunId -RootIdentity $identity -EvidenceIdentity $identity -ControlIdentity $identity
    [void](ConvertFrom-P0MarkerJson -Json ($runMarker | ConvertTo-Json -Depth 8 -Compress) -ExpectedScope 'run' -ExpectedRunId $validRunId)
    $checks.Add('Ownership marker schema parser')

    $allowlist = Get-P0CleanupAllowlist -RunId $validRunId
    if (@($allowlist.controlFiles).Count -ne 3 -or
        @($allowlist.runFiles).Count -ne 1 -or
        @($allowlist.rootEntries).Count -ne 1 -or
        @($allowlist.evidenceFiles).Count -ne 9 -or
        @($allowlist.evidenceFiles | Select-Object -Unique).Count -ne 9) {
        throw 'Cleanup or artifact allowlist is invalid.'
    }
    $checks.Add('Cleanup and Evidence filename allowlists')

    if ($script:ObserverTimeoutMilliseconds -ne 30000 -or
        $script:ObserverLogMaximumBytes -ne 1048576) {
        throw 'Observer timeout or log limit changed.'
    }
    $booleanRejected = $false
    try {
        Assert-P0BooleanValue -Value 'false' -Context 'SelfTest boolean rejection'
    }
    catch {
        $booleanRejected = $true
    }
    if (-not $booleanRejected) {
        throw 'JSON boolean type rejection failed.'
    }
    $checks.Add('Timeout, log limit, and strict JSON boolean')
    foreach ($exitCode in @(0, 7)) {
        $mockProcess = [pscustomobject]@{
            Handle = [IntPtr]1
            HasExited = $true
            ExitCode = [int]$exitCode
        }
        $mockProcess | Add-Member -MemberType ScriptMethod -Name WaitForExit -Value {}
        Initialize-P0ProcessExitCapture -Process $mockProcess
        $processResult = Get-P0ProcessExitResult -Process $mockProcess
        if ($processResult.captured -ne $true -or
            $processResult.exitCode -ne $exitCode -or
            $null -ne $processResult.failureReason) {
            throw "Process exit result did not preserve exit code $exitCode."
        }
    }
    $missingExitCodeProcess = [pscustomobject]@{
        Handle = [IntPtr]1
        HasExited = $true
        ExitCode = $null
    }
    $missingExitCodeProcess | Add-Member -MemberType ScriptMethod -Name WaitForExit -Value {}
    $missingExitCodeResult = Get-P0ProcessExitResult -Process $missingExitCodeProcess
    if ($missingExitCodeResult.captured -ne $false -or
        $null -ne $missingExitCodeResult.exitCode -or
        [string]::IsNullOrWhiteSpace([string]$missingExitCodeResult.failureReason)) {
        throw 'Process exit result did not preserve an exit-code capture failure reason.'
    }
    $checks.Add('Process exit result contract')

    $runtimeReport = [pscustomobject]@{
        observerExitCode = 0
        timedOut = $false
        outputLimitExceeded = $false
        evidenceValidated = $true
        evidenceRuntimeSuccess = $true
        cleanupSucceeded = $true
        leftoversInspected = $true
        hostState = 'KNOWN_RETAINED_EVIDENCE'
    }
    if (-not (Test-P0RuntimeResultContract -Report $runtimeReport)) {
        throw 'Complete runtime result contract was rejected.'
    }
    foreach ($missingCondition in @(
        'observerExitCode',
        'timedOut',
        'outputLimitExceeded',
        'evidenceValidated',
        'evidenceRuntimeSuccess',
        'cleanupSucceeded',
        'leftoversInspected',
        'hostState'
    )) {
        $candidate = $runtimeReport.PSObject.Copy()
        switch ($missingCondition) {
            'observerExitCode' { $candidate.observerExitCode = 7 }
            'timedOut' { $candidate.timedOut = $true }
            'outputLimitExceeded' { $candidate.outputLimitExceeded = $true }
            'evidenceValidated' { $candidate.evidenceValidated = $false }
            'evidenceRuntimeSuccess' { $candidate.evidenceRuntimeSuccess = $false }
            'cleanupSucceeded' { $candidate.cleanupSucceeded = $false }
            'leftoversInspected' { $candidate.leftoversInspected = $false }
            'hostState' { $candidate.hostState = 'HOST_STATE_UNKNOWN' }
        }
        if (Test-P0RuntimeResultContract -Report $candidate) {
            throw "Runtime result contract accepted missing condition '$missingCondition'."
        }
    }
    $resolvedHostState = Resolve-P0PostCleanupHostState -Inventory ([pscustomobject]@{
        success = $true
        hostState = 'KNOWN_RETAINED_EVIDENCE'
        manualRecovery = $null
    })
    if ($resolvedHostState -cne 'KNOWN_RETAINED_EVIDENCE') {
        throw 'Post-cleanup host state did not preserve the inspected value.'
    }
    $primaryFailure = 'Primary observer failure.'
    $combinedFailure = Join-P0FailureReason -Primary $primaryFailure -Secondary 'Cleanup stopped: secondary failure.'
    if (-not $combinedFailure.StartsWith($primaryFailure, [System.StringComparison]::Ordinal)) {
        throw 'Cleanup failure replaced the primary failure.'
    }
    $checks.Add('Runtime success, host-state, and primary failure contracts')


    $approvalRejected = $false
    try {
        Assert-P0Authorization -RequestedMode 'Execute' -Token 'wrong-token'
    }
    catch {
        $approvalRejected = $true
    }
    if (-not $approvalRejected) {
        throw 'Approval token rejection failed.'
    }
    Assert-P0Authorization -RequestedMode 'Execute' -Token $script:ApprovalTokenValue
    $unknownModeRejected = $false
    try {
        Assert-P0Mode -RequestedMode 'Unknown'
    }
    catch {
        $unknownModeRejected = $true
    }
    if (-not $unknownModeRejected) {
        throw 'Unknown mode rejection failed.'
    }
    $checks.Add('Approval token and unknown mode rejection')

    [pscustomobject]@{
        mode = 'SelfTest'
        success = $true
        readOnly = $true
        checks = @($checks)
    }
}

function Invoke-P0Preflight {
    if ($PSVersionTable.PSEdition -eq 'Core' -and -not $IsWindows) {
        throw 'Preflight requires Windows.'
    }
    if (-not [Environment]::Is64BitOperatingSystem) {
        throw 'Preflight requires Windows x64.'
    }
    Assert-P0FixedBoundary

    Assert-P0ExistingAncestorChain -LiteralPath $script:LabParent -Context 'Fixed lab parent'
    Assert-P0ExistingAncestorChain -LiteralPath $script:ObserverPath -Context 'Observer path'
    if (-not (Test-Path -LiteralPath $script:RepositoryRoot -PathType Container)) {
        throw 'Repository root does not exist.'
    }
    if (-not (Test-Path -LiteralPath $script:ObserverPath -PathType Leaf)) {
        throw 'Observer executable is absent; preflight is fail-closed.'
    }
    $observerHash = (Get-FileHash -LiteralPath $script:ObserverPath -Algorithm SHA256).Hash.ToLowerInvariant()

    $schemas = [ordered]@{}
    foreach ($schemaPath in @($script:ManifestSchemaPath, $script:EvidenceSchemaPath)) {
        if (-not (Test-Path -LiteralPath $schemaPath -PathType Leaf)) {
            throw "Required schema is absent: $schemaPath"
        }
        $schema = Read-P0JsonFile -LiteralPath $schemaPath
        if ([string]::IsNullOrWhiteSpace([string]$schema.'$id')) {
            throw "Schema has no id: $schemaPath"
        }
        $schemas[[System.IO.Path]::GetFileName($schemaPath)] = [string]$schema.'$id'
    }

    Assert-P0ParentInventory
    $leftoverState = Get-P0LeftoverInventory
    if (-not $leftoverState.success) {
        throw "Preflight blocked by prior-run leftovers. $($leftoverState.manualRecovery)"
    }

    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = [Security.Principal.WindowsPrincipal]::new($identity)
    $isAdministrator = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    if ($isAdministrator) {
        throw 'P0 requires a non-elevated process; preflight will not continue as administrator.'
    }

    [pscustomobject]@{
        mode = 'Preflight'
        success = $true
        readOnly = $true
        repositoryRoot = $script:RepositoryRoot
        observerPath = $script:ObserverPath
        observerSha256 = $observerHash
        schemas = $schemas
        labParent = $script:LabParent
        labParentExists = (Test-Path -LiteralPath $script:LabParent -PathType Container)
        elevated = $false
    }
}

function Get-P0LeftoverInventory {
    $result = [ordered]@{
        mode = 'InspectLeftovers'
        success = $true
        readOnly = $true
        labParent = $script:LabParent
        labParentExists = (Test-Path -LiteralPath $script:LabParent -PathType Container)
        hostState = 'KNOWN'
        entries = @()
        retainedEvidenceRuns = @()
        manualRecovery = $null
    }
    if (-not $result.labParentExists) {
        return [pscustomobject]$result
    }

    $inventory = [System.Collections.Generic.List[object]]::new()
    $problems = [System.Collections.Generic.List[string]]::new()
    try {
        Assert-P0ExistingAncestorChain -LiteralPath $script:LabParent -Context 'Fixed lab parent'
        $parentItem = Get-Item -LiteralPath $script:LabParent -Force
        if ($parentItem.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
            $problems.Add('The fixed lab parent is a reparse point.')
        }
        else {
            $pending = [System.Collections.Generic.Stack[string]]::new()
            foreach ($child in @(Get-ChildItem -LiteralPath $script:LabParent -Force)) {
                $pending.Push($child.FullName)
            }
            while ($pending.Count -ne 0) {
                $path = $pending.Pop()
                $item = Get-Item -LiteralPath $path -Force
                $isReparse = [bool]($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint)
                $inventory.Add([pscustomobject]@{
                    path = $item.FullName
                    type = $(if ($item.PSIsContainer) { 'directory' } else { 'file' })
                    reparse = $isReparse
                })
                if ($isReparse) {
                    $problems.Add("Reparse point detected: $($item.FullName)")
                    continue
                }
                if ($item.PSIsContainer) {
                    foreach ($child in @(Get-ChildItem -LiteralPath $item.FullName -Force)) {
                        $pending.Push($child.FullName)
                    }
                }
            }
        }
        try {
            Assert-P0ParentInventory
        }
        catch {
            $problems.Add($_.Exception.Message)
        }
    }
    catch {
        $problems.Add($_.Exception.Message)
    }

    $result.entries = @($inventory)
    $retainedState = Test-P0RetainedEvidenceLayout
    if ($problems.Count -ne 0 -or -not $retainedState.success) {
        $result.success = $false
        $result.hostState = 'HOST_STATE_UNKNOWN'
        $details = @($problems) + @($retainedState.problems)
        $result.manualRecovery = "Inspect only '$($script:LabParent)' without following reparses. $($details -join ' ') Automatic cleanup was not attempted."
    }
    else {
        $result.retainedEvidenceRuns = @($retainedState.runIds)
        if (@($retainedState.runIds).Count -ne 0) {
            $result.hostState = 'KNOWN_RETAINED_EVIDENCE'
        }
    }
    return [pscustomobject]$result
}
function Initialize-P0NativeIdentity {
    if ('PalGuard.P0.NativeIdentity' -as [type]) {
        return
    }
    Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;

namespace PalGuard.P0
{
    public static class NativeIdentity
    {
        [StructLayout(LayoutKind.Sequential)]
        private struct FILE_ID_128
        {
            [MarshalAs(UnmanagedType.ByValArray, SizeConst = 16)]
            public byte[] Identifier;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct FILE_ID_INFO
        {
            public ulong VolumeSerialNumber;
            public FILE_ID_128 FileId;
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        private static extern IntPtr CreateFileW(
            string fileName, uint desiredAccess, uint shareMode, IntPtr securityAttributes,
            uint creationDisposition, uint flagsAndAttributes, IntPtr templateFile);

        [DllImport("kernel32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetFileInformationByHandleEx(
            IntPtr file, int informationClass, out FILE_ID_INFO information, uint bufferSize);

        [DllImport("kernel32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool CloseHandle(IntPtr handle);

        public static string[] Query(string path)
        {
            const uint FILE_READ_ATTRIBUTES = 0x80;
            const uint FILE_SHARE_ALL = 0x7;
            const uint OPEN_EXISTING = 3;
            const uint FILE_FLAG_BACKUP_SEMANTICS = 0x02000000;
            const uint FILE_FLAG_OPEN_REPARSE_POINT = 0x00200000;
            IntPtr invalid = new IntPtr(-1);
            IntPtr handle = CreateFileW(
                path, FILE_READ_ATTRIBUTES, FILE_SHARE_ALL, IntPtr.Zero, OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT, IntPtr.Zero);
            if (handle == invalid)
            {
                throw new Win32Exception(Marshal.GetLastWin32Error(), "CreateFileW failed.");
            }
            try
            {
                FILE_ID_INFO information;
                if (!GetFileInformationByHandleEx(
                    handle, 18, out information, (uint)Marshal.SizeOf(typeof(FILE_ID_INFO))))
                {
                    throw new Win32Exception(
                        Marshal.GetLastWin32Error(), "GetFileInformationByHandleEx(FileIdInfo) failed.");
                }
                return new string[] {
                    information.VolumeSerialNumber.ToString("x16"),
                    BitConverter.ToString(information.FileId.Identifier).Replace("-", "").ToLowerInvariant()
                };
            }
            finally
            {
                if (!CloseHandle(handle))
                {
                    throw new Win32Exception(Marshal.GetLastWin32Error(), "CloseHandle failed.");
                }
            }
        }
    }
}
'@
}

function Get-P0FileIdentity {
    param([Parameter(Mandatory = $true)][string]$LiteralPath)

    $values = [PalGuard.P0.NativeIdentity]::Query($LiteralPath)
    $identity = [pscustomobject]@{
        volumeSerialNumber = $values[0]
        fileId128 = $values[1]
    }
    Assert-P0IdentityShape -Identity $identity -Context "Identity for $LiteralPath"
    return $identity
}

function Write-P0CreateNewJson {
    param(
        [Parameter(Mandatory = $true)][string]$LiteralPath,
        [Parameter(Mandatory = $true)][object]$Value
    )

    $json = $Value | ConvertTo-Json -Depth 20
    $utf8 = [System.Text.UTF8Encoding]::new($false)
    $stream = [System.IO.FileStream]::new(
        $LiteralPath,
        [System.IO.FileMode]::CreateNew,
        [System.IO.FileAccess]::Write,
        [System.IO.FileShare]::None
    )
    try {
        $bytes = $utf8.GetBytes($json)
        $stream.Write($bytes, 0, $bytes.Length)
        $stream.Flush($true)
    }
    finally {
        $stream.Dispose()
    }
}

function Assert-P0EvidenceRecord {
    param(
        [Parameter(Mandatory = $true)][object]$Record,
        [Parameter(Mandatory = $true)][string]$ArtifactName,
        [Parameter(Mandatory = $true)][string]$RunId
    )

    Assert-P0ExactProperties -Object $Record -Names @(
        'schemaVersion',
        'artifactName',
        'runId',
        'caseId',
        'evidenceId',
        'phase',
        'operation',
        'requestedOperation',
        'attempted',
        'observedSuccess',
        'supportState',
        'rawWin32Error',
        'rawNtStatus',
        'rawIoStatus',
        'cleanupWin32Error',
        'cleanupNtStatus',
        'tagObservation',
        'handleIdentity',
        'cleanupState',
        'reasonCode'
    ) -Context "Evidence record in $ArtifactName"
    if ($Record.schemaVersion -cne 'palguard.p0.evidence/2' -or
        $Record.artifactName -cne $ArtifactName -or
        $Record.runId -cne $RunId -or
        $Record.caseId -cne $script:CaseId -or
        $Record.phase -cne 'P0' -or
        $script:AllowedEvidenceIds -cnotcontains [string]$Record.evidenceId -or
        @('SUPPORTED', 'REJECTED', 'UNSUPPORTED', 'UNVERIFIED', 'FAILED') -cnotcontains [string]$Record.supportState) {
        throw "Evidence record contract mismatch in $ArtifactName."
    }
    Assert-P0StringValue -Value $Record.operation -Context "$ArtifactName operation" -MaximumLength 128
    Assert-P0StringValue -Value $Record.requestedOperation -Context "$ArtifactName requestedOperation" -MaximumLength 128
    Assert-P0StringValue -Value $Record.reasonCode -Context "$ArtifactName reasonCode" -MaximumLength 128
    Assert-P0BooleanValue -Value $Record.attempted -Context "$ArtifactName attempted"
    Assert-P0BooleanValue -Value $Record.observedSuccess -Context "$ArtifactName observedSuccess"
    Assert-P0NullableInteger -Value $Record.rawWin32Error -Context "$ArtifactName rawWin32Error" -NonNegative
    Assert-P0NullableInteger -Value $Record.rawNtStatus -Context "$ArtifactName rawNtStatus"
    Assert-P0NullableInteger -Value $Record.rawIoStatus -Context "$ArtifactName rawIoStatus"
    Assert-P0NullableInteger -Value $Record.cleanupWin32Error -Context "$ArtifactName cleanupWin32Error" -NonNegative
    Assert-P0NullableInteger -Value $Record.cleanupNtStatus -Context "$ArtifactName cleanupNtStatus"
    Assert-P0TagObservation -TagObservation $Record.tagObservation -Context "$ArtifactName tagObservation"
    Assert-P0IdentityPair -IdentityPair $Record.handleIdentity -Context "$ArtifactName handleIdentity"
    Assert-P0CleanupState -CleanupState $Record.cleanupState -Context "$ArtifactName cleanupState"
}
function Test-P0EvidenceBundle {
    param(
        [Parameter(Mandatory = $true)][string]$EvidencePath,
        [Parameter(Mandatory = $true)][string]$RunId
    )

    $entries = @(Get-ChildItem -LiteralPath $EvidencePath -Force)
    $runBytes = 0L
    foreach ($entry in $entries) {
        if ($entry.PSIsContainer -or
            ($entry.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -or
            $script:EvidenceArtifactNames -cnotcontains $entry.Name) {
            throw "Unknown or unsafe Evidence artifact: $($entry.Name)"
        }
        if ($entry.Length -lt 1 -or $entry.Length -gt 8388608) {
            throw "Evidence artifact size is outside the fixed limit: $($entry.Name)"
        }
        $runBytes += $entry.Length
    }
    if ($runBytes -gt 67108864) {
        throw 'Evidence bundle exceeds the fixed run byte limit.'
    }
    $actualNames = @($entries.Name)
    $missing = @($script:EvidenceArtifactNames | Where-Object { $actualNames -cnotcontains $_ })
    if ($missing.Count -ne 0 -or $entries.Count -ne 9) {
        throw "Evidence bundle is incomplete: $($missing -join ', ')"
    }

    $records = [System.Collections.Generic.List[object]]::new()
    foreach ($name in @('environment.json', 'cleanup-result.json', 'leftovers.json', 'recovery-result.json')) {
        $record = Read-P0JsonFile -LiteralPath (Join-Path $EvidencePath $name)
        Assert-P0EvidenceRecord -Record $record -ArtifactName $name -RunId $RunId
        $records.Add($record)
    }
    foreach ($name in @('primitive-results.jsonl', 'handle-identity.jsonl', 'errors.jsonl')) {
        $lines = @(Get-Content -LiteralPath (Join-Path $EvidencePath $name))
        if ($lines.Count -eq 0) {
            throw "JSONL artifact is empty: $name"
        }
        foreach ($line in $lines) {
            if ([string]::IsNullOrWhiteSpace($line)) {
                throw "JSONL artifact contains an empty line: $name"
            }
            $record = $line | ConvertFrom-Json
            Assert-P0EvidenceRecord -Record $record -ArtifactName $name -RunId $RunId
            $records.Add($record)
        }
    }

    $manifestCopy = Read-P0JsonFile -LiteralPath (Join-Path $EvidencePath 'run-manifest.json')
    Assert-P0ManifestObject -Manifest $manifestCopy -ExpectedRunId $RunId

    $summary = Read-P0JsonFile -LiteralPath (Join-Path $EvidencePath 'run-summary.json')
    Assert-P0ExactProperties -Object $summary -Names @(
        'schemaVersion',
        'artifactName',
        'runId',
        'caseId',
        'phase',
        'success',
        'supportState',
        'cleanupState',
        'artifacts',
        'reasonCode'
    ) -Context 'Run summary'
    if ($summary.schemaVersion -cne 'palguard.p0.run-summary/1' -or
        $summary.artifactName -cne 'run-summary.json' -or
        $summary.runId -cne $RunId -or
        $summary.caseId -cne $script:CaseId -or
        $summary.phase -cne 'P0' -or
        @('SUPPORTED', 'REJECTED', 'UNSUPPORTED', 'UNVERIFIED', 'FAILED') -cnotcontains [string]$summary.supportState) {
        throw 'Run summary fixed fields do not match.'
    }
    Assert-P0BooleanValue -Value $summary.success -Context 'Run summary success'
    Assert-P0StringValue -Value $summary.reasonCode -Context 'Run summary reasonCode' -MaximumLength 128
    Assert-P0CleanupState -CleanupState $summary.cleanupState -Context 'Run summary cleanupState' -RequireSuccess:$summary.success

    $expectedHashedArtifacts = @($script:EvidenceArtifactNames | Where-Object { $_ -cne 'run-summary.json' })
    $summaryArtifacts = @($summary.artifacts)
    if ($summaryArtifacts.Count -ne 8) {
        throw 'Run summary must contain eight artifact hashes.'
    }
    foreach ($artifact in $summaryArtifacts) {
        Assert-P0ExactProperties -Object $artifact -Names @(
            'artifactName',
            'sha256',
            'bytes',
            'closeSucceeded'
        ) -Context 'Run summary artifact hash'
        Assert-P0BooleanValue -Value $artifact.closeSucceeded -Context 'Run summary closeSucceeded'
        Assert-P0NullableInteger -Value $artifact.bytes -Context 'Run summary artifact bytes' -NonNegative
        if ($expectedHashedArtifacts -cnotcontains [string]$artifact.artifactName -or
            [string]$artifact.sha256 -cnotmatch '^[0-9a-f]{64}$' -or
            [long]$artifact.bytes -lt 1 -or
            [long]$artifact.bytes -gt 8388608 -or
            $artifact.closeSucceeded -ne $true) {
            throw 'Run summary contains an invalid artifact hash entry.'
        }
        $artifactPath = Join-Path $EvidencePath ([string]$artifact.artifactName)
        $actualHash = (Get-FileHash -LiteralPath $artifactPath -Algorithm SHA256).Hash.ToLowerInvariant()
        $actualBytes = (Get-Item -LiteralPath $artifactPath).Length
        if ($actualHash -cne [string]$artifact.sha256 -or
            $actualBytes -ne [long]$artifact.bytes) {
            throw "Artifact hash or byte count mismatch: $($artifact.artifactName)"
        }
    }
    $summaryNames = @($summaryArtifacts.artifactName)
    if (@($summaryNames | Select-Object -Unique).Count -ne 8 -or
        @(Compare-Object -ReferenceObject $expectedHashedArtifacts -DifferenceObject $summaryNames).Count -ne 0) {
        throw 'Run summary artifact hash allowlist does not match.'
    }

    if ($summary.success -eq $true) {
        if ($summary.supportState -cne 'SUPPORTED') {
            throw 'Run summary promotes a non-SUPPORTED state to success.'
        }
        $nonPassingRecords = @($records | Where-Object {
            $_.supportState -cne 'SUPPORTED' -or $_.observedSuccess -ne $true
        })
        if ($nonPassingRecords.Count -ne 0) {
            throw 'Run summary promotes a non-passing Evidence record to success.'
        }
    }
    if ($summary.supportState -in @('UNSUPPORTED', 'UNVERIFIED') -and $summary.success -eq $true) {
        throw 'UNSUPPORTED or UNVERIFIED cannot be promoted to success.'
    }
    return [pscustomobject]@{
        bundleValid = $true
        runtimeSuccess = $summary.success
        supportState = $summary.supportState
        reasonCode = $summary.reasonCode
    }
}
function Test-P0RetainedEvidenceLayout {
    $problems = [System.Collections.Generic.List[string]]::new()
    $runIds = [System.Collections.Generic.List[string]]::new()
    $controlParent = Join-Path $script:LabParent 'control'
    $runsParent = Join-Path $script:LabParent 'runs'
    try {
        if (Test-Path -LiteralPath $controlParent) {
            if (-not (Test-Path -LiteralPath $controlParent -PathType Container) -or
                (Test-P0ReparsePoint -LiteralPath $controlParent) -or
                @(Get-ChildItem -LiteralPath $controlParent -Force).Count -ne 0) {
                throw 'Control parent is not an empty ordinary directory.'
            }
        }
        if (-not (Test-Path -LiteralPath $runsParent)) {
            return [pscustomobject]@{ success = $true; runIds = @(); problems = @() }
        }
        if (-not (Test-Path -LiteralPath $runsParent -PathType Container) -or
            (Test-P0ReparsePoint -LiteralPath $runsParent)) {
            throw 'Runs parent is not an ordinary directory.'
        }
        foreach ($runEntry in @(Get-ChildItem -LiteralPath $runsParent -Force)) {
            if (-not $runEntry.PSIsContainer -or
                ($runEntry.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -or
                -not (Test-P0RunId -RunId $runEntry.Name)) {
                throw "Unknown run entry: $($runEntry.FullName)"
            }
            $runId = $runEntry.Name
            $markerPath = Join-Path $runEntry.FullName $script:RunMarkerName
            $evidencePath = Join-Path $runEntry.FullName 'evidence'
            $children = @(Get-ChildItem -LiteralPath $runEntry.FullName -Force)
            $unknownChildren = @($children | Where-Object {
                @($script:RunMarkerName, 'evidence') -cnotcontains $_.Name -or
                ($_.Name -ceq $script:RunMarkerName -and $_.PSIsContainer) -or
                ($_.Name -ceq 'evidence' -and -not $_.PSIsContainer) -or
                ($_.Attributes -band [System.IO.FileAttributes]::ReparsePoint)
            })
            if ($children.Count -ne 2 -or $unknownChildren.Count -ne 0) {
                throw "Run is not in retained Evidence form: $runId"
            }
            $marker = ConvertFrom-P0MarkerJson -Json (Get-Content -LiteralPath $markerPath -Raw) -ExpectedScope 'run' -ExpectedRunId $runId
            $bundle = Test-P0EvidenceBundle -EvidencePath $evidencePath -RunId $runId
            if (-not $bundle.bundleValid) {
                throw "Retained Evidence validation failed: $runId"
            }
            $manifest = Read-P0JsonFile -LiteralPath (Join-Path $evidencePath 'run-manifest.json')
            if (-not (Test-P0IdentityEqual -Left $marker.rootIdentity -Right $manifest.expectedRootIdentity) -or
                -not (Test-P0IdentityEqual -Left $marker.evidenceIdentity -Right $manifest.expectedEvidenceSinkIdentity)) {
                throw "Retained Evidence marker identity mismatch: $runId"
            }
            $runIds.Add($runId)
        }
    }
    catch {
        $problems.Add($_.Exception.Message)
    }
    return [pscustomobject]@{
        success = ($problems.Count -eq 0)
        runIds = @($runIds)
        problems = @($problems)
    }
}

function Remove-P0KnownRunObjects {
    param(
        [Parameter(Mandatory = $true)][string]$RunId,
        [Parameter(Mandatory = $true)][object]$RunMarker
    )

    $runBase = Join-Path $script:LabParent "runs\$RunId"
    $rootPath = Join-Path $runBase 'root'
    $evidencePath = Join-Path $runBase 'evidence'
    $controlPath = Join-Path $script:LabParent "control\$RunId"
    $childPath = Join-Path $rootPath $script:FixtureChildName
    $markerPath = Join-Path $runBase $script:RunMarkerName

    foreach ($path in @($runBase, $rootPath, $evidencePath, $controlPath, $childPath, $markerPath)) {
        if (-not (Test-P0PathContained -Parent $script:LabParent -Candidate $path)) {
            throw "Cleanup path escaped the fixed boundary: $path"
        }
        if ((Test-Path -LiteralPath $path) -and (Test-P0ReparsePoint -LiteralPath $path)) {
            throw "Cleanup stopped at a reparse point: $path"
        }
    }
    foreach ($requiredDirectory in @($runBase, $rootPath, $evidencePath, $controlPath)) {
        if (-not (Test-Path -LiteralPath $requiredDirectory -PathType Container)) {
            throw "Cleanup stopped because a required directory is absent: $requiredDirectory"
        }
    }
    if (-not (Test-Path -LiteralPath $markerPath -PathType Leaf)) {
        throw 'Cleanup stopped because the run ownership marker is absent.'
    }

    $persistedMarker = ConvertFrom-P0MarkerJson -Json (Get-Content -LiteralPath $markerPath -Raw) -ExpectedScope 'run' -ExpectedRunId $RunId
    if (-not (Test-P0IdentityEqual -Left $persistedMarker.rootIdentity -Right $RunMarker.rootIdentity) -or
        -not (Test-P0IdentityEqual -Left $persistedMarker.evidenceIdentity -Right $RunMarker.evidenceIdentity) -or
        -not (Test-P0IdentityEqual -Left $persistedMarker.controlIdentity -Right $RunMarker.controlIdentity)) {
        throw 'Cleanup stopped because the persisted ownership marker changed.'
    }
    $currentRootIdentity = Get-P0FileIdentity -LiteralPath $rootPath
    $currentEvidenceIdentity = Get-P0FileIdentity -LiteralPath $evidencePath
    $currentControlIdentity = Get-P0FileIdentity -LiteralPath $controlPath
    if (-not (Test-P0IdentityEqual -Left $currentRootIdentity -Right $RunMarker.rootIdentity) -or
        -not (Test-P0IdentityEqual -Left $currentEvidenceIdentity -Right $RunMarker.evidenceIdentity) -or
        -not (Test-P0IdentityEqual -Left $currentControlIdentity -Right $RunMarker.controlIdentity)) {
        throw 'Cleanup stopped because a run identity changed.'
    }

    $runEntries = @(Get-ChildItem -LiteralPath $runBase -Force)
    $unknownRunEntries = @($runEntries | Where-Object {
        @($script:RunMarkerName, 'root', 'evidence') -cnotcontains $_.Name -or
        ($_.Name -ceq $script:RunMarkerName -and $_.PSIsContainer) -or
        ($_.Name -in @('root', 'evidence') -and -not $_.PSIsContainer) -or
        ($_.Attributes -band [System.IO.FileAttributes]::ReparsePoint)
    })
    $rootEntries = @(Get-ChildItem -LiteralPath $rootPath -Force)
    $unknownRootEntries = @($rootEntries | Where-Object {
        $_.Name -cne $script:FixtureChildName -or
        -not $_.PSIsContainer -or
        ($_.Attributes -band [System.IO.FileAttributes]::ReparsePoint)
    })
    $controlEntries = @(Get-ChildItem -LiteralPath $controlPath -Force)
    $unknownControlEntries = @($controlEntries | Where-Object {
        $script:ControlFileNames -cnotcontains $_.Name -or
        $_.PSIsContainer -or
        ($_.Attributes -band [System.IO.FileAttributes]::ReparsePoint)
    })
    $evidenceEntries = @(Get-ChildItem -LiteralPath $evidencePath -Force)
    $unknownEvidenceEntries = @($evidenceEntries | Where-Object {
        $_.PSIsContainer -or
        ($_.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -or
        $script:EvidenceArtifactNames -cnotcontains $_.Name
    })
    if ($unknownRunEntries.Count -ne 0 -or
        $unknownRootEntries.Count -ne 0 -or
        $unknownControlEntries.Count -ne 0 -or
        $unknownEvidenceEntries.Count -ne 0) {
        throw 'Cleanup stopped before deletion because an unknown entry exists.'
    }
    foreach ($entry in @($runEntries + $rootEntries + $controlEntries)) {
        if ($entry.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
            throw "Cleanup stopped before deletion at a reparse entry: $($entry.FullName)"
        }
    }
    if (Test-Path -LiteralPath $childPath -PathType Container) {
        if (@(Get-ChildItem -LiteralPath $childPath -Force).Count -ne 0) {
            throw 'Cleanup stopped because the fixture child is not empty.'
        }
    }
    elseif (Test-Path -LiteralPath $childPath) {
        throw 'Cleanup stopped because the fixture child has an unexpected type.'
    }

    if (Test-Path -LiteralPath $childPath -PathType Container) {
        Remove-Item -LiteralPath $childPath
    }
    if (@(Get-ChildItem -LiteralPath $rootPath -Force).Count -ne 0) {
        throw 'Cleanup stopped because the root is not empty.'
    }
    Remove-Item -LiteralPath $rootPath

    foreach ($name in $script:ControlFileNames) {
        $path = Join-Path $controlPath $name
        if (Test-Path -LiteralPath $path -PathType Leaf) {
            Remove-Item -LiteralPath $path
        }
    }
    if (@(Get-ChildItem -LiteralPath $controlPath -Force).Count -ne 0) {
        throw 'Cleanup stopped because the control directory is not empty.'
    }
    Remove-Item -LiteralPath $controlPath
}

function Assert-P0PostCleanupState {
    param(
        [Parameter(Mandatory = $true)][string]$RunId,
        [Parameter(Mandatory = $true)][object]$RunMarker,
        [switch]$RequireCompleteEvidence
    )

    $runBase = Join-Path $script:LabParent "runs\$RunId"
    $rootPath = Join-Path $runBase 'root'
    $evidencePath = Join-Path $runBase 'evidence'
    $controlPath = Join-Path $script:LabParent "control\$RunId"
    $markerPath = Join-Path $runBase $script:RunMarkerName
    if ((Test-Path -LiteralPath $rootPath) -or (Test-Path -LiteralPath $controlPath)) {
        throw 'Post-cleanup inspection found fixture or control leftovers.'
    }
    if (-not (Test-Path -LiteralPath $runBase -PathType Container) -or
        -not (Test-Path -LiteralPath $evidencePath -PathType Container) -or
        -not (Test-Path -LiteralPath $markerPath -PathType Leaf)) {
        throw 'Post-cleanup inspection cannot prove retained Evidence ownership.'
    }
    $runEntries = @(Get-ChildItem -LiteralPath $runBase -Force)
    $unknownRunEntries = @($runEntries | Where-Object {
        @($script:RunMarkerName, 'evidence') -cnotcontains $_.Name -or
        ($_.Attributes -band [System.IO.FileAttributes]::ReparsePoint)
    })
    if ($runEntries.Count -ne 2 -or $unknownRunEntries.Count -ne 0) {
        throw 'Post-cleanup inspection found unknown run entries.'
    }
    $persistedMarker = ConvertFrom-P0MarkerJson -Json (Get-Content -LiteralPath $markerPath -Raw) -ExpectedScope 'run' -ExpectedRunId $RunId
    $currentEvidenceIdentity = Get-P0FileIdentity -LiteralPath $evidencePath
    if (-not (Test-P0IdentityEqual -Left $persistedMarker.evidenceIdentity -Right $RunMarker.evidenceIdentity) -or
        -not (Test-P0IdentityEqual -Left $currentEvidenceIdentity -Right $RunMarker.evidenceIdentity)) {
        throw 'Post-cleanup inspection found an Evidence identity mismatch.'
    }
    $evidenceEntries = @(Get-ChildItem -LiteralPath $evidencePath -Force)
    $unknownEvidence = @($evidenceEntries | Where-Object {
        $_.PSIsContainer -or
        ($_.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -or
        $script:EvidenceArtifactNames -cnotcontains $_.Name
    })
    if ($unknownEvidence.Count -ne 0) {
        throw 'Post-cleanup inspection found unknown Evidence entries.'
    }
    if ($RequireCompleteEvidence) {
        $names = @($evidenceEntries.Name)
        if ($evidenceEntries.Count -ne 9 -or
            @($script:EvidenceArtifactNames | Where-Object { $names -cnotcontains $_ }).Count -ne 0) {
            throw 'Post-cleanup inspection found incomplete retained Evidence.'
        }
    }
}
function Invoke-P0Execute {
    $preflight = Invoke-P0Preflight
    Initialize-P0NativeIdentity
    $observerIdentity = Get-P0FileIdentity -LiteralPath $script:ObserverPath
    $observerHash = (Get-FileHash -LiteralPath $script:ObserverPath -Algorithm SHA256).Hash.ToLowerInvariant()

    $runId = New-P0RunId
    if (-not (Test-P0RunId -RunId $runId)) {
        throw 'Generated run ID is invalid.'
    }
    $runBase = Join-Path $script:LabParent "runs\$runId"
    $rootPath = Join-Path $runBase 'root'
    $evidencePath = Join-Path $runBase 'evidence'
    $controlPath = Join-Path $script:LabParent "control\$runId"
    $manifestPath = Join-Path $controlPath 'run-manifest.json'
    $stdoutPath = Join-Path $controlPath 'observer.stdout.log'
    $stderrPath = Join-Path $controlPath 'observer.stderr.log'

    $report = [ordered]@{
        mode = 'Execute'
        runId = $runId
        success = $false
        hostState = 'KNOWN'
        observerExitCode = $null
        timedOut = $false
        outputLimitExceeded = $false
        observerStdout = $null
        observerStderr = $null
        evidenceValidated = $false
        evidenceRuntimeSuccess = $false
        cleanupSucceeded = $false
        leftoversInspected = $false
        manualRecovery = $null
        preflight = $preflight
    }

    $process = $null
    $runMarker = $null
    try {
        if ((Test-Path -LiteralPath $runBase) -or (Test-Path -LiteralPath $controlPath)) {
            throw 'Generated run path already exists.'
        }

        $report.hostState = 'HOST_STATE_UNKNOWN'
        Assert-P0ExistingAncestorChain -LiteralPath $script:LabParent -Context 'Fixed lab parent'
        if (-not (Test-Path -LiteralPath $script:LabParent)) {
            [void][System.IO.Directory]::CreateDirectory($script:LabParent)
            $parentMarker = New-P0MarkerObject -Scope 'lab-parent' -RunId $null -RootIdentity $null -EvidenceIdentity $null -ControlIdentity $null
            Write-P0CreateNewJson -LiteralPath (Join-Path $script:LabParent $script:ParentMarkerName) -Value $parentMarker
        }
        Assert-P0ParentInventory

        foreach ($directory in @(
            (Join-Path $script:LabParent 'runs'),
            (Join-Path $script:LabParent 'control'),
            $runBase,
            $rootPath,
            $evidencePath,
            $controlPath
        )) {
            if (-not (Test-Path -LiteralPath $directory)) {
                [void][System.IO.Directory]::CreateDirectory($directory)
            }
            if (Test-P0ReparsePoint -LiteralPath $directory) {
                throw "Created or existing directory is a reparse point: $directory"
            }
        }

        $rootIdentity = Get-P0FileIdentity -LiteralPath $rootPath
        $evidenceIdentity = Get-P0FileIdentity -LiteralPath $evidencePath
        $controlIdentity = Get-P0FileIdentity -LiteralPath $controlPath
        $runMarkerObject = New-P0MarkerObject -Scope 'run' -RunId $runId -RootIdentity $rootIdentity -EvidenceIdentity $evidenceIdentity -ControlIdentity $controlIdentity
        $runMarkerPath = Join-Path $runBase $script:RunMarkerName
        Write-P0CreateNewJson -LiteralPath $runMarkerPath -Value $runMarkerObject
        $runMarker = ConvertFrom-P0MarkerJson -Json (Get-Content -LiteralPath $runMarkerPath -Raw) -ExpectedScope 'run' -ExpectedRunId $runId

        $childPath = Join-Path $rootPath $script:FixtureChildName
        [void][System.IO.Directory]::CreateDirectory($childPath)
        if (Test-P0ReparsePoint -LiteralPath $childPath) {
            throw 'Fixture child unexpectedly became a reparse point.'
        }

        $manifestRootIdentity = Get-P0FileIdentity -LiteralPath $rootPath
        $manifestEvidenceIdentity = Get-P0FileIdentity -LiteralPath $evidencePath
        if (-not (Test-P0IdentityEqual -Left $manifestRootIdentity -Right $runMarker.rootIdentity) -or
            -not (Test-P0IdentityEqual -Left $manifestEvidenceIdentity -Right $runMarker.evidenceIdentity)) {
            throw 'Root or Evidence identity changed between ownership marking and manifest generation.'
        }

        $manifest = New-P0ManifestObject -RunId $runId -RootIdentity $manifestRootIdentity -EvidenceIdentity $manifestEvidenceIdentity
        Assert-P0ManifestObject -Manifest ([pscustomobject]$manifest) -ExpectedRunId $runId
        Write-P0CreateNewJson -LiteralPath $manifestPath -Value $manifest

        Assert-P0ExistingAncestorChain -LiteralPath $script:ObserverPath -Context 'Observer path before launch'
        $launchIdentity = Get-P0FileIdentity -LiteralPath $script:ObserverPath
        $launchHash = (Get-FileHash -LiteralPath $script:ObserverPath -Algorithm SHA256).Hash.ToLowerInvariant()
        if (-not (Test-P0IdentityEqual -Left $launchIdentity -Right $observerIdentity) -or
            $launchHash -cne $observerHash -or
            $launchHash -cne $preflight.observerSha256) {
            throw 'Observer identity or SHA-256 changed after preflight.'
        }

        $process = Start-Process -FilePath $script:ObserverPath `
            -ArgumentList @("--run-id=$runId") `
            -RedirectStandardOutput $stdoutPath `
            -RedirectStandardError $stderrPath `
            -NoNewWindow `
            -PassThru
        Initialize-P0ProcessExitCapture -Process $process
        $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
        while (-not $process.WaitForExit(100)) {
            if ($stopwatch.ElapsedMilliseconds -ge $script:ObserverTimeoutMilliseconds) {
                $report.timedOut = $true
                $process.Kill()
                break
            }
            foreach ($logPath in @($stdoutPath, $stderrPath)) {
                if ((Test-Path -LiteralPath $logPath -PathType Leaf) -and
                    (Get-Item -LiteralPath $logPath).Length -gt $script:ObserverLogMaximumBytes) {
                    $report.outputLimitExceeded = $true
                    $process.Kill()
                    break
                }
            }
            if ($report.outputLimitExceeded) {
                break
            }
        }
        $stopwatch.Stop()
        $processResult = Get-P0ProcessExitResult -Process $process
        if ($processResult.captured) {
            $report.observerExitCode = $processResult.exitCode
        }
        else {
            throw $processResult.failureReason
        }
        foreach ($logPath in @($stdoutPath, $stderrPath)) {
            if ((Get-Item -LiteralPath $logPath).Length -gt $script:ObserverLogMaximumBytes) {
                $report.outputLimitExceeded = $true
            }
        }
        $report.observerStdout = Read-P0BoundedUtf8File -LiteralPath $stdoutPath -MaximumBytes $script:ObserverLogMaximumBytes
        $report.observerStderr = Read-P0BoundedUtf8File -LiteralPath $stderrPath -MaximumBytes $script:ObserverLogMaximumBytes

        $evidenceError = $null
        $bundleResult = $null
        try {
            $bundleResult = Test-P0EvidenceBundle -EvidencePath $evidencePath -RunId $runId
            $report.evidenceValidated = $bundleResult.bundleValid
            $report.evidenceRuntimeSuccess = $bundleResult.runtimeSuccess
        }
        catch {
            $evidenceError = $_.Exception.Message
        }
        if ($report.timedOut) {
            throw "Observer timed out and was terminated. Evidence validation: $evidenceError"
        }
        if ($report.outputLimitExceeded) {
            throw "Observer exceeded the output limit and was terminated. Evidence validation: $evidenceError"
        }
        if ($report.observerExitCode -ne 0) {
            throw "Observer failed with exit code $($report.observerExitCode). Evidence validation: $evidenceError"
        }
        if ($null -ne $evidenceError) {
            throw "Evidence validation failed: $evidenceError"
        }
        if (-not $bundleResult.runtimeSuccess) {
            throw "Evidence run summary did not report success: $($bundleResult.supportState) / $($bundleResult.reasonCode)"
        }

        Remove-P0KnownRunObjects -RunId $runId -RunMarker $runMarker
        $report.cleanupSucceeded = $true
        Assert-P0PostCleanupState -RunId $runId -RunMarker $runMarker -RequireCompleteEvidence
        $report.hostState = Resolve-P0PostCleanupHostState -Inventory (Get-P0LeftoverInventory)
        $report.leftoversInspected = $true
        $report.success = Test-P0RuntimeResultContract -Report ([pscustomobject]$report)
        if (-not $report.success) {
            throw 'Controller runtime success conditions were not all satisfied.'
        }
    }
    catch {
        $report.manualRecovery = $_.Exception.Message
        $observerTerminationKnown = $true
        if ($null -ne $process) {
            try {
                if (-not $process.HasExited) {
                    $process.Kill()
                }
            }
            catch {
                $report.manualRecovery = Join-P0FailureReason `
                    -Primary $report.manualRecovery `
                    -Secondary "Observer termination check failed: $($_.Exception.Message)"
                $observerTerminationKnown = $false
            }
            if ($observerTerminationKnown -and $null -eq $report.observerExitCode) {
                $processResult = Get-P0ProcessExitResult -Process $process
                if ($processResult.captured) {
                    $report.observerExitCode = $processResult.exitCode
                }
                else {
                    $report.manualRecovery = Join-P0FailureReason `
                        -Primary $report.manualRecovery `
                        -Secondary $processResult.failureReason
                }
            }
        }
        if ($observerTerminationKnown -and $null -ne $runMarker) {
            try {
                Remove-P0KnownRunObjects -RunId $runId -RunMarker $runMarker
                $report.cleanupSucceeded = $true
                Assert-P0PostCleanupState -RunId $runId -RunMarker $runMarker
                $report.hostState = Resolve-P0PostCleanupHostState -Inventory (Get-P0LeftoverInventory)
                $report.leftoversInspected = $true
            }
            catch {
                $report.cleanupSucceeded = $false
                $report.hostState = 'HOST_STATE_UNKNOWN'
                $report.manualRecovery = Join-P0FailureReason `
                    -Primary $report.manualRecovery `
                    -Secondary "Cleanup stopped: $($_.Exception.Message)"
            }
        }
    }
    finally {
        if ($null -ne $process) {
            $process.Dispose()
        }
    }

    if (-not $report.success) {
        throw ($report | ConvertTo-Json -Depth 12)
    }
    return [pscustomobject]$report
}
. (Join-Path $PSScriptRoot 'Invoke-P1SyntheticLab.ps1')
. (Join-Path $PSScriptRoot 'Invoke-P2SyntheticLab.ps1')

Assert-P0Mode -RequestedMode $Mode
if ($Phase -ceq 'P2') {
    Assert-P2Mode -RequestedMode $Mode
}
if ($Mode -ceq 'FinalizeEvidence') {
    if (@('P1', 'P2') -cnotcontains $Phase -or [string]::IsNullOrWhiteSpace($RunId) -or -not (Test-P0RunId -RunId $RunId)) {
        [Console]::Error.WriteLine('FinalizeEvidence requires Phase P1 or P2 and an exact 32-character lowercase hexadecimal RunId.')
        exit 1
    }
} elseif (-not [string]::IsNullOrWhiteSpace($RunId)) {
    [Console]::Error.WriteLine('RunId is accepted only with FinalizeEvidence.')
    exit 1
}
if (@('P0', 'P1', 'P2') -cnotcontains $Phase) {
    [Console]::Error.WriteLine("Unknown phase '$Phase'.")
    exit 1
}
if ($Mode -ceq 'DiagnosticSelfTest' -and $Phase -cne 'P2') {
    [Console]::Error.WriteLine('DiagnosticSelfTest is available only for Phase P2.')
    exit 1
}
if (@('ProvisioningSelfTest', 'FixedRootProvisioning') -ccontains $Mode -and $Phase -cne 'P2') {
    [Console]::Error.WriteLine("$Mode is available only for Phase P2.")
    exit 1
}
if (@('PartialStateCleanupSelfTest', 'PartialStateCleanup') -ccontains $Mode -and $Phase -cne 'P2') {
    [Console]::Error.WriteLine("$Mode is available only for Phase P2.")
    exit 1
}
if ($Phase -ceq 'P0') {
    Assert-P0Authorization -RequestedMode $Mode -Token $ApprovalToken
}
elseif ($Phase -ceq 'P1') {
    Assert-P1Authorization -RequestedMode $Mode -Token $ApprovalToken
}
else {
    Assert-P2Authorization -RequestedMode $Mode -Token $ApprovalToken
}

try {
    $result = if ($Phase -ceq 'P0') {
        switch -CaseSensitive ($Mode) {
            'SelfTest' { Invoke-P0SelfTest; break }
            'Preflight' { Invoke-P0Preflight; break }
            'Execute' { Invoke-P0Execute; break }
            'InspectLeftovers' { Get-P0LeftoverInventory; break }
        }
    }
    elseif ($Phase -ceq 'P1') {
        switch -CaseSensitive ($Mode) {
            'SelfTest' { Invoke-P1SelfTest; break }
            'Preflight' { Invoke-P1Preflight; break }
            'Execute' { Invoke-P1Execute; break }
            'InspectLeftovers' { Get-P1LeftoverInventory; break }
            'FinalizeEvidence' { Invoke-P1FinalizeEvidence -RunId $RunId; break }
        }
    }
    else {
        switch -CaseSensitive ($Mode) {
            'SelfTest' { Invoke-P2SelfTest; break }
            'DiagnosticSelfTest' { Invoke-P2DiagnosticSelfTest; break }
            'ProvisioningSelfTest' { Invoke-P2FixedRootProvisioningSelfTest; break }
            'FixedRootProvisioning' { Invoke-P2FixedRootProvisioningProductionAttempt; break }
            'PartialStateCleanupSelfTest' { Invoke-P2PartialStateCleanupSelfTest; break }
            'PartialStateCleanup' { Invoke-P2PartialStateCleanupProductionAttempt; break }
            'Preflight' { Invoke-P2Preflight; break }
            'Execute' { Invoke-P2Execute; break }
            'InspectLeftovers' { Get-P2LeftoverInventory; break }
            'FinalizeEvidence' { Invoke-P2FinalizeEvidence -RunId $RunId; break }
        }
    }
    $result | ConvertTo-Json -Depth 20
}
catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
}
