function ConvertTo-P2ProvisioningCollection {
 param([AllowNull()][object]$Value)
 if($null-eq$Value){return @()}
 @($Value)
}

function Assert-P2ProvisioningExactInteger {
 param([AllowNull()][object]$Value,[int64]$Expected,[string]$Context)
 $type=if($null-eq$Value){$null}else{$Value.GetType()}
 $integralTypes=[System.Type[]]@([byte],[sbyte],[int16],[uint16],[int32],[uint32],[int64],[uint64])
 if($null -eq $type -or -not ($integralTypes -contains $type) -or [int64]$Value -ne $Expected){throw "$Context must be the exact integral JSON number $Expected."}
}

function Get-P2ProvisioningArrayHash {
 param([AllowNull()][object]$Value)
 $items=@(ConvertTo-P2ProvisioningCollection $Value)
 $json=ConvertTo-Json -InputObject $items -Depth 20 -Compress
 Get-P2Sha256Bytes ([Text.UTF8Encoding]::new($false).GetBytes([string]$json))
}

function Get-P2ProvisioningFixedPaths {
 $authorizationRoot=$script:P2DiagnosticAuthorizationRoot
 $resultRoot=$script:P2DiagnosticResultRoot
 [pscustomobject]@{
  parent='C:\PalGuard-Lab';runId=$script:P2DiagnosticRunId;runRoot=$script:P2DiagnosticRunRoot;evidenceRoot=$script:P2DiagnosticEvidenceRoot
  authorizationRoot=$authorizationRoot;resultRoot=$resultRoot;approvalPath=Join-Path $authorizationRoot $script:P2ProvisioningApprovalName
  receiptPath=$script:P2ProvisioningReceiptPath;sentinelPath=Join-Path $authorizationRoot $script:P2ProvisioningSentinelName;resultPath=Join-Path $resultRoot $script:P2ProvisioningResultName
  authorizationArtifactPath=$script:P2ProvisioningAuthorizationPath;executionMarkerPath=$script:P2ProvisioningExecutionMarkerPath
  telemetryPath=$script:P2ProvisioningTelemetryPath
 }
}

function New-P2ProvisioningState {
 [pscustomobject]@{
  stage=$script:P2ProvisioningStage;authorizationKind=$script:P2ProvisioningAuthorizationKind;authorizationId=$null
  timestamp=[DateTimeOffset]::UtcNow.ToString('o');currentPhase=$null;currentOperation=$null
  phaseHistory=[Collections.Generic.List[object]]::new();invocationPosition=1;writeCount=0
  authorizationConsumed=$false;executionMarkerCreateAttempts=0
  firstWriteReached=$false;firstWritePath=$null;executionMarkerCreated=$false;executionMarkerValidated=$false;sentinelCreated=$false
  authorizationRootCreated=$false;resultRootCreated=$false;approvalTempWritten=$false;approvalPublished=$false
  approvalReadbackCompleted=$false;receiptBuilt=$false;receiptTempWritten=$false;receiptPublished=$false
  receiptReadbackCompleted=$false;crossCorrelationCompleted=$false;completionRecorded=$false;temporaryPath=$null
  temporaryNonce=$null;authorizationArtifactIdentity=$null;authorizationFileSha256=$null;authorizationCanonicalSha256=$null;executionMarkerFileSha256=$null;executionMarkerCanonicalSha256=$null
  rootIdentities=[ordered]@{};refreshedRootIdentities=[ordered]@{};currentInventories=[ordered]@{}
  inventoryHashes=[ordered]@{};remainingObjects=@();temporaryArtifacts=@();failureStateStatus='unavailable'
  identityRefreshCompleted=$false;authorizationRootInventoryRefreshCompleted=$false
  resultRootInventoryRefreshCompleted=$false;remainingObjectCaptureCompleted=$false
  temporaryArtifactCaptureCompleted=$false
 }
}

function Set-P2ProvisioningPhase {
 param([object]$Context,[string]$Phase,[string]$Operation)
 $Context.state.currentPhase=$Phase;$Context.state.currentOperation=$Operation
 [void]$Context.state.phaseHistory.Add([pscustomobject]@{phase=$Phase;operation=$Operation;startedAt=[DateTimeOffset]::UtcNow.ToString('o')})
}

function Test-P2ProvisioningFault {
 param([object]$Context,[string]$Name,[string]$Message)
 if($Context.faults.ContainsKey($Name)){
  $failure=[IO.IOException]::new($Message)
  if($Context.faults.ContainsKey('nativeErrorCode')){$failure.Data['NativeErrorCode']=$Context.faults.nativeErrorCode}
  throw $failure
 }
}

function Get-P2ProvisioningExecutingUserSid {
 $identity=[Security.Principal.WindowsIdentity]::GetCurrent()
 try{
  if($null-eq$identity.User-or[string]::IsNullOrWhiteSpace([string]$identity.User.Value)){throw 'Provisioning executing user SID is unavailable.'}
  [string]$identity.User.Value
 }finally{$identity.Dispose()}
}

function Write-P2ProvisioningCreateNewBytes {
 param([string]$Path,[byte[]]$Bytes)
 $stream=[IO.FileStream]::new($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{$stream.Write($Bytes,0,$Bytes.Length);$stream.Flush($true)}finally{$stream.Dispose()}
}

function Write-P2ProvisioningReplaceBytes {
 param([string]$Path,[byte[]]$Bytes)
 $stream=[IO.FileStream]::new($Path,[IO.FileMode]::Open,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{$stream.SetLength(0);$stream.Write($Bytes,0,$Bytes.Length);$stream.Flush($true)}finally{$stream.Dispose()}
}

function ConvertTo-P2ProvisioningJsonBytes {
 param([object]$Value,[int]$Depth=40)
 [Text.UTF8Encoding]::new($false).GetBytes([string]($Value|ConvertTo-Json -Depth $Depth))
}

function Assert-P2ProvisioningExactProperties {
 param([object]$Object,[string[]]$Names,[string]$Context)
 Assert-P0ExactProperties $Object $Names $Context
 $actual=if($Object-is[Collections.IDictionary]){@($Object.Keys)}else{@($Object.PSObject.Properties.Name)}
 if($actual.Count-ne$Names.Count){throw "$Context property order is invalid."}
 for($index=0;$index-lt$Names.Count;$index++){
  if([string]$actual[$index]-cne$Names[$index]){throw "$Context property order is invalid."}
 }
}

function Assert-P2ProvisioningNoDuplicateJsonProperties {
 param([string]$Json,[string]$Context)
 $stack=[Collections.Generic.List[object]]::new();$length=$Json.Length;$index=0
 while($index-lt$length){
  $character=$Json[$index]
  if($character-ceq'{' ){
   [void]$stack.Add([pscustomobject]@{kind='object';names=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)})
  }elseif($character-ceq'['){
   [void]$stack.Add([pscustomobject]@{kind='array';names=$null})
  }elseif($character-ceq'}'-or$character-ceq']'){
   if($stack.Count-gt0){$stack.RemoveAt($stack.Count-1)}
  }elseif($character-ceq'"'){
   $start=$index;$index++;$escaped=$false
   while($index-lt$length){
    $current=$Json[$index]
    if($escaped){$escaped=$false}
    elseif($current-ceq'\'){$escaped=$true}
    elseif($current-ceq'"'){break}
    $index++
   }
   if($index-ge$length){throw "$Context JSON string is unterminated."}
   $next=$index+1
   while($next-lt$length-and[char]::IsWhiteSpace($Json[$next])){$next++}
   if($next-lt$length-and$Json[$next]-ceq':'){
    if($stack.Count-eq0-or$stack[$stack.Count-1].kind-cne'object'){throw "$Context JSON property is outside an object."}
    $rawName=$Json.Substring($start,$index-$start+1)
    try{$name=[string]($rawName|ConvertFrom-Json)}catch{throw "$Context JSON property name is invalid."}
    if(-not$stack[$stack.Count-1].names.Add($name)){throw "$Context contains a duplicate JSON property: $name"}
   }
  }
  $index++
 }
}

function Read-P2ProvisioningStrictJsonFile {
 param([string]$Path,[string]$Context,[int64]$MaximumBytes=1048576)
 Test-P2DiagnosticNoReparseAncestry $Path
 if(-not(Test-Path -LiteralPath $Path -PathType Leaf)){throw "$Context is absent."}
 $item=Get-Item -LiteralPath $Path -Force
 if($item.PSIsContainer-or$item.Attributes-band[IO.FileAttributes]::ReparsePoint-or$item.Length-lt1-or$item.Length-gt$MaximumBytes){throw "$Context is not a valid regular file."}
 $info=Get-P2NoFollowInfo $Path $false;$bytes=[IO.File]::ReadAllBytes($Path)
 if($bytes.Length-ge3-and$bytes[0]-eq0xef-and$bytes[1]-eq0xbb-and$bytes[2]-eq0xbf){throw "$Context contains a UTF-8 BOM."}
 try{$json=([Text.UTF8Encoding]::new($false,$true)).GetString($bytes)}catch{throw "$Context is not strict UTF-8."}
 Assert-P2ProvisioningNoDuplicateJsonProperties $json $Context
 try{
  $convertCommand=Get-Command ConvertFrom-Json
  if($convertCommand.Parameters.ContainsKey('DateKind')){$artifact=$json|ConvertFrom-Json -DateKind String}
  else{$artifact=$json|ConvertFrom-Json}
 }catch{throw "$Context is not valid JSON."}
 [pscustomobject]@{artifact=$artifact;identity=$info.identity;bytes=$bytes;fileSha256=(Get-P2Sha256Bytes $bytes)}
}

function Get-P2ProvisioningSourceManifestPaths {
 @(
  'prototype/windows-primitive-p0/lab/Invoke-P0SyntheticLab.ps1',
  'prototype/windows-primitive-p0/lab/Invoke-P1SyntheticLab.ps1',
  'prototype/windows-primitive-p0/lab/Invoke-P2OfflineProvisioner.ps1',
  'prototype/windows-primitive-p0/lab/Invoke-P2PartialStateCleanup.ps1',
  'prototype/windows-primitive-p0/lab/Invoke-P2ProvisioningCore.ps1',
  'prototype/windows-primitive-p0/lab/Invoke-P2SyntheticLab.ps1'
 )
}

function Get-P2ProvisioningRepositoryRoot {
 [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\..'))
}

function Get-P2ProvisioningSourceManifestCanonicalBytes {
 param([object[]]$Entries)
 $builder=[Text.StringBuilder]::new()
 foreach($entry in $Entries){[void]$builder.Append([string]$entry.path);[void]$builder.Append("`t");[void]$builder.Append([string]$entry.sha256);[void]$builder.Append("`n")}
 [Text.UTF8Encoding]::new($false).GetBytes($builder.ToString())
}

function Get-P2ProvisioningSourceManifest {
 param([string]$SourceRoot)
 $root=[IO.Path]::GetFullPath($SourceRoot)
 if(-not(Test-Path -LiteralPath $root -PathType Container)){throw 'BLOCKED_REPROVISION_SOURCE_ROOT_INVALID'}
 Test-P2DiagnosticNoReparseAncestry $root
 $entries=[Collections.Generic.List[object]]::new()
 foreach($relativePath in @(Get-P2ProvisioningSourceManifestPaths)){
  $nativeRelative=$relativePath.Replace('/',[IO.Path]::DirectorySeparatorChar)
  $path=[IO.Path]::GetFullPath((Join-Path $root $nativeRelative))
  if(-not$path.StartsWith($root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'BLOCKED_REPROVISION_SOURCE_PATH_ESCAPE'}
  Test-P2DiagnosticNoReparseAncestry $path
  if(-not(Test-Path -LiteralPath $path -PathType Leaf)){throw "BLOCKED_REPROVISION_SOURCE_FILE_ABSENT: $relativePath"}
  $item=Get-Item -LiteralPath $path -Force
  if($item.PSIsContainer-or$item.Attributes-band[IO.FileAttributes]::ReparsePoint){throw "BLOCKED_REPROVISION_SOURCE_FILE_INVALID: $relativePath"}
  [void]$entries.Add([pscustomobject][ordered]@{path=$relativePath;sha256=(Get-P2Sha256Bytes ([IO.File]::ReadAllBytes($path)))})
 }
 $canonicalBytes=Get-P2ProvisioningSourceManifestCanonicalBytes @($entries)
 [pscustomobject][ordered]@{version=$script:P2ProvisioningSourceManifestVersion;algorithm='SHA-256';entries=@($entries);canonicalSha256=(Get-P2Sha256Bytes $canonicalBytes)}
}

function Assert-P2ProvisioningSourceManifestShape {
 param([object]$Manifest)
 Assert-P2ProvisioningExactProperties $Manifest @('version','algorithm','entries','canonicalSha256') 'P2 reprovision source manifest'
 if($Manifest.version-cne$script:P2ProvisioningSourceManifestVersion-or$Manifest.algorithm-cne'SHA-256'){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_IDENTITY_MISMATCH'}
 $entries=@($Manifest.entries);$paths=@(Get-P2ProvisioningSourceManifestPaths)
 if($entries.Count-ne$paths.Count){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_ENTRY_COUNT_MISMATCH'}
 $seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
 for($index=0;$index-lt$paths.Count;$index++){
  $entry=$entries[$index];Assert-P2ProvisioningExactProperties $entry @('path','sha256') 'P2 reprovision source manifest entry'
  if($entry.path-isnot[string]-or[string]$entry.path-cne$paths[$index]){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_PATH_MISMATCH'}
  if(-not$seen.Add([string]$entry.path)){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_DUPLICATE'}
  if($entry.sha256-isnot[string]-or[string]$entry.sha256-cnotmatch'^[0-9a-f]{64}$'){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_HASH_INVALID'}
 }
 if($Manifest.canonicalSha256-isnot[string]-or[string]$Manifest.canonicalSha256-cnotmatch'^[0-9a-f]{64}$'){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_CANONICAL_HASH_INVALID'}
 $canonical=Get-P2Sha256Bytes (Get-P2ProvisioningSourceManifestCanonicalBytes $entries)
 if($canonical-cne[string]$Manifest.canonicalSha256){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_CANONICAL_HASH_MISMATCH'}
}

function Assert-P2ProvisioningCurrentSourceManifest {
 param([object]$Expected,[string]$SourceRoot)
 Assert-P2ProvisioningSourceManifestShape $Expected
 $actual=Get-P2ProvisioningSourceManifest $SourceRoot
 if($actual.canonicalSha256-cne[string]$Expected.canonicalSha256){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_CURRENT_HASH_MISMATCH'}
 for($index=0;$index-lt$actual.entries.Count;$index++){
  if($actual.entries[$index].path-cne[string]$Expected.entries[$index].path-or$actual.entries[$index].sha256-cne[string]$Expected.entries[$index].sha256){throw 'BLOCKED_REPROVISION_SOURCE_MANIFEST_CURRENT_FILE_MISMATCH'}
 }
 $actual
}

function ConvertFrom-P2ProvisioningExactUtcTimestamp {
 param([object]$Value,[string]$Context)
 if($Value-isnot[string]){throw "$Context must be a string."}
 $format="yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'";$parsed=[DateTimeOffset]::MinValue
 $styles=[Globalization.DateTimeStyles]::AssumeUniversal-bor[Globalization.DateTimeStyles]::AdjustToUniversal
 if(-not[DateTimeOffset]::TryParseExact([string]$Value,$format,[Globalization.CultureInfo]::InvariantCulture,$styles,[ref]$parsed)-or$parsed.Offset-ne[TimeSpan]::Zero-or$parsed.ToString($format,[Globalization.CultureInfo]::InvariantCulture)-cne[string]$Value){throw "$Context is not an exact UTC timestamp."}
 $parsed
}

function Assert-P2ProvisioningAuthorizationWindow {
 param([object]$Authorization,[DateTimeOffset]$ValidationNowUtc)
 $authorized=ConvertFrom-P2ProvisioningExactUtcTimestamp $Authorization.authorizedAtUtc 'P2 reprovision authorizedAtUtc'
 $expires=ConvertFrom-P2ProvisioningExactUtcTimestamp $Authorization.expiresAtUtc 'P2 reprovision expiresAtUtc'
 if($expires-le$authorized-or$expires-$authorized-gt[TimeSpan]::FromHours(24)){throw 'BLOCKED_REPROVISION_AUTHORIZATION_WINDOW_INVALID'}
 if($authorized-gt$ValidationNowUtc.AddMinutes(5)){throw 'BLOCKED_REPROVISION_AUTHORIZATION_FUTURE_INVALID'}
 if($ValidationNowUtc-gt$expires){throw 'BLOCKED_REPROVISION_AUTHORIZATION_EXPIRED'}
 [pscustomobject]@{authorizedAtUtc=$authorized;expiresAtUtc=$expires}
}

function Get-P2ProvisioningFixedPathIdentitiesCanonicalObject {
 param([object]$Paths)
 [ordered]@{
  parent=$Paths.parent;runRoot=$Paths.runRoot;evidenceRoot=$Paths.evidenceRoot
  authorizationRoot=$Paths.authorizationRoot;resultRoot=$Paths.resultRoot;approvalPath=$Paths.approvalPath
  receiptPath=$Paths.receiptPath;sentinelPath=$Paths.sentinelPath;resultPath=$Paths.resultPath
  authorizationArtifactPath=$Paths.authorizationArtifactPath;executionMarkerPath=$Paths.executionMarkerPath
  telemetryPath=$Paths.telemetryPath
 }
}

function Get-P2ProvisioningSourceManifestCanonicalObject {
 param([object]$Manifest)
 $entries=[Collections.Generic.List[object]]::new()
 foreach($entry in @($Manifest.entries)){[void]$entries.Add([ordered]@{path=$entry.path;sha256=$entry.sha256})}
 [ordered]@{version=$Manifest.version;algorithm=$Manifest.algorithm;entries=@($entries);canonicalSha256=$Manifest.canonicalSha256}
}

function Get-P2ProvisioningAuthorizationCanonicalObject {
 param([object]$Authorization)
 [ordered]@{
  schema=$Authorization.schema;stage=$Authorization.stage;operation=$Authorization.operation
  authorizationKind=$Authorization.authorizationKind;authorizationId=$Authorization.authorizationId;runId=$Authorization.runId
  authorizedAtUtc=$Authorization.authorizedAtUtc;expiresAtUtc=$Authorization.expiresAtUtc
  maximumInvocations=$Authorization.maximumInvocations;automaticRetryAllowed=$Authorization.automaticRetryAllowed
  manualRetryAllowed=$Authorization.manualRetryAllowed;automaticCleanupAllowed=$Authorization.automaticCleanupAllowed
  receiptOnlyRecoveryAllowed=$Authorization.receiptOnlyRecoveryAllowed;stageTProbeAllowed=$Authorization.stageTProbeAllowed
  observerAllowed=$Authorization.observerAllowed;p2ExecuteAllowed=$Authorization.p2ExecuteAllowed
  finalizeEvidenceAllowed=$Authorization.finalizeEvidenceAllowed;destinationPublishAllowed=$Authorization.destinationPublishAllowed
  sourceManifest=(Get-P2ProvisioningSourceManifestCanonicalObject $Authorization.sourceManifest)
  fixedPathIdentities=(Get-P2ProvisioningFixedPathIdentitiesCanonicalObject $Authorization.fixedPathIdentities)
  expectedCallerSid=$Authorization.expectedCallerSid
 }
}

function Get-P2ProvisioningAuthorizationCanonicalBytes {
 param([object]$Authorization)
 $json=Get-P2ProvisioningAuthorizationCanonicalObject $Authorization|ConvertTo-Json -Depth 40 -Compress
 [Text.UTF8Encoding]::new($false).GetBytes([string]$json)
}

function New-P2ProvisioningAuthorizationArtifact {
 param([object]$Context,[string]$SourceRoot,[string]$AuthorizationId,[DateTimeOffset]$AuthorizedAtUtc,[DateTimeOffset]$ExpiresAtUtc)
 $format="yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'"
 $artifact=[ordered]@{
  schema=$script:P2ProvisioningAuthorizationSchema;stage=$script:P2ProvisioningStage;operation=$script:P2ProvisioningOperation
  authorizationKind=$script:P2ProvisioningAuthorizationKind;authorizationId=$AuthorizationId;runId=$script:P2DiagnosticRunId
  authorizedAtUtc=$AuthorizedAtUtc.ToUniversalTime().ToString($format,[Globalization.CultureInfo]::InvariantCulture)
  expiresAtUtc=$ExpiresAtUtc.ToUniversalTime().ToString($format,[Globalization.CultureInfo]::InvariantCulture)
  maximumInvocations=1;automaticRetryAllowed=$false;manualRetryAllowed=$false;automaticCleanupAllowed=$false
  receiptOnlyRecoveryAllowed=$false;stageTProbeAllowed=$false;observerAllowed=$false;p2ExecuteAllowed=$false
  finalizeEvidenceAllowed=$false;destinationPublishAllowed=$false
  sourceManifest=(Get-P2ProvisioningSourceManifest $SourceRoot)
  fixedPathIdentities=(Get-P2ProvisioningFixedPathIdentitiesCanonicalObject $Context)
  expectedCallerSid=(Get-P2ProvisioningExecutingUserSid)
 }
 $artifact.authorizationCanonicalSha256=Get-P2Sha256Bytes (Get-P2ProvisioningAuthorizationCanonicalBytes ([pscustomobject]$artifact))
 [pscustomobject]$artifact
}

function Resolve-P2ProvisioningInvocationInputs {
 param([object]$Context,[AllowNull()][string]$SourceRoot,[AllowNull()][object]$ValidationNowUtc)
 if($Context.mock-eq$true){
  if($Context.productionPathTest-ne$true){throw 'P2 reprovision test context is not isolated.'}
  if([string]::IsNullOrWhiteSpace($SourceRoot)){throw 'P2 reprovision test source root is required.'}
  $resolvedSource=[IO.Path]::GetFullPath($SourceRoot);$expectedSource=[IO.Path]::GetFullPath($Context.sourceRoot)
  if(-not(Test-P0PathEqual $resolvedSource $expectedSource)){throw 'P2 reprovision test source root mismatch.'}
  if($ValidationNowUtc-isnot[DateTimeOffset]){throw 'P2 reprovision test validation clock is required.'}
  return [pscustomobject]@{sourceRoot=$resolvedSource;validationNowUtc=([DateTimeOffset]$ValidationNowUtc).ToUniversalTime()}
 }
 if(-not[string]::IsNullOrEmpty($SourceRoot)-or$null-ne$ValidationNowUtc){throw 'P2 reprovision production overrides are prohibited.'}
 [pscustomobject]@{sourceRoot=(Get-P2ProvisioningRepositoryRoot);validationNowUtc=[DateTimeOffset]::UtcNow}
}

function Assert-P2ProvisioningFixedContext {
 param([object]$Context,[string]$SourceRoot)
 if($Context.mock-eq$true){
  $workspace=[IO.Path]::GetFullPath($Context.workspace);$temporary=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
  if(-not$workspace.StartsWith($temporary,[StringComparison]::OrdinalIgnoreCase)-or[IO.Path]::GetFileName($workspace)-notlike'palguard-stage2-cne-t-reprovision-*'){throw 'P2 reprovision test workspace is not repository-external.'}
  $source=[IO.Path]::GetFullPath($SourceRoot)
  if(-not$source.StartsWith($workspace.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)-or-not(Test-P0PathEqual $source $Context.sourceRoot)){throw 'P2 reprovision test source fixture is not isolated.'}
 }else{
  $fixed=Get-P2ProvisioningFixedPaths
  foreach($name in @('parent','runRoot','evidenceRoot','authorizationRoot','resultRoot','approvalPath','receiptPath','sentinelPath','resultPath','authorizationArtifactPath','executionMarkerPath','telemetryPath')){
   if(-not(Test-P0PathEqual ([string]$Context.$name) ([string]$fixed.$name))){throw "P2 reprovision fixed context mismatch: $name"}
  }
  if(-not(Test-P0PathEqual $SourceRoot (Get-P2ProvisioningRepositoryRoot))){throw 'P2 reprovision production source root mismatch.'}
 }
 foreach($pair in @(
  [pscustomobject]@{actual=$Context.runId;expected=$script:P2DiagnosticRunId;path=$false},
  [pscustomobject]@{actual=$Context.runRoot;expected=$Context.expectedRunRoot;path=$true},
  [pscustomobject]@{actual=$Context.evidenceRoot;expected=$Context.expectedEvidenceRoot;path=$true},
  [pscustomobject]@{actual=$Context.authorizationRoot;expected=$Context.expectedAuthorizationRoot;path=$true},
  [pscustomobject]@{actual=$Context.resultRoot;expected=$Context.expectedResultRoot;path=$true},
  [pscustomobject]@{actual=$Context.approvalPath;expected=$Context.expectedApprovalPath;path=$true},
  [pscustomobject]@{actual=$Context.receiptPath;expected=$Context.expectedReceiptPath;path=$true},
  [pscustomobject]@{actual=$Context.sentinelPath;expected=$Context.expectedSentinelPath;path=$true},
  [pscustomobject]@{actual=$Context.resultPath;expected=$Context.expectedResultPath;path=$true},
  [pscustomobject]@{actual=$Context.executionMarkerPath;expected=$Context.expectedExecutionMarkerPath;path=$true},
  [pscustomobject]@{actual=$Context.telemetryPath;expected=$Context.expectedTelemetryPath;path=$true}
  )){
  $equal=if($pair.path){Test-P0PathEqual ([string]$pair.actual) ([string]$pair.expected)}else{[string]$pair.actual-ceq[string]$pair.expected}
  if(-not$equal){throw 'P2 reprovision fixed-equivalent context mismatch.'}
 }
 if((-not(Test-P0PathEqual ([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($Context.authorizationRoot))) $Context.parent))-or(-not(Test-P0PathEqual ([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($Context.resultRoot))) $Context.parent))){throw 'P2 reprovision roots are not fixed direct children.'}
 foreach($path in @($Context.authorizationArtifactPath,$Context.receiptPath,$Context.executionMarkerPath,$Context.telemetryPath)){
  if(-not(Test-P0PathEqual ([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($path))) $Context.parent)){throw 'P2 reprovision control artifact escapes the fixed parent.'}
 }
 if(-not(Test-P0PathContained $Context.authorizationRoot $Context.approvalPath)-or-not(Test-P0PathContained $Context.authorizationRoot $Context.sentinelPath)-or-not(Test-P0PathContained $Context.resultRoot $Context.resultPath)){throw 'P2 reprovision artifact containment mismatch.'}
 foreach($path in @($Context.parent,$Context.runRoot,$Context.evidenceRoot)){Test-P2DiagnosticNoReparseAncestry $path}
 $parentInfo=Get-P2NoFollowInfo $Context.parent $true
 $runInfo=Get-P2NoFollowInfo $Context.runRoot $true
 $evidenceInfo=Get-P2NoFollowInfo $Context.evidenceRoot $true
 if(-not$parentInfo.isDirectory-or-not$runInfo.isDirectory-or-not$evidenceInfo.isDirectory){throw 'P2 reprovision fixed context directory type is invalid.'}
 foreach($info in @($parentInfo,$runInfo,$evidenceInfo)){
  if([string]$info.identity.volumeSerialNumber-cne[string]$parentInfo.identity.volumeSerialNumber){throw 'P2 reprovision fixed context volume identity mismatch.'}
 }
}

function Read-P2ProvisioningAuthorization {
 param([object]$Context,[DateTimeOffset]$ValidationNowUtc)
 if(-not(Test-P0PathEqual $Context.authorizationArtifactPath $Context.expectedAuthorizationArtifactPath)){throw 'P2 reprovision authorization path is not fixed.'}
 try{$read=Read-P2ProvisioningStrictJsonFile $Context.authorizationArtifactPath 'BLOCKED_REPROVISION_AUTHORIZATION'}catch{throw $_}
 $authorization=$read.artifact
 $names=@('schema','stage','operation','authorizationKind','authorizationId','runId','authorizedAtUtc','expiresAtUtc','maximumInvocations','automaticRetryAllowed','manualRetryAllowed','automaticCleanupAllowed','receiptOnlyRecoveryAllowed','stageTProbeAllowed','observerAllowed','p2ExecuteAllowed','finalizeEvidenceAllowed','destinationPublishAllowed','sourceManifest','fixedPathIdentities','expectedCallerSid','authorizationCanonicalSha256')
 Assert-P2ProvisioningExactProperties $authorization $names 'P2 reprovision authorization'
 Assert-P2ProvisioningExactProperties $authorization.fixedPathIdentities @('parent','runRoot','evidenceRoot','authorizationRoot','resultRoot','approvalPath','receiptPath','sentinelPath','resultPath','authorizationArtifactPath','executionMarkerPath','telemetryPath') 'P2 reprovision fixed path identities'
 if($authorization.schema-isnot[string]-or$authorization.schema-cne$script:P2ProvisioningAuthorizationSchema-or$authorization.stage-isnot[string]-or$authorization.stage-cne$script:P2ProvisioningStage-or$authorization.operation-isnot[string]-or$authorization.operation-cne$script:P2ProvisioningOperation-or$authorization.authorizationKind-isnot[string]-or$authorization.authorizationKind-cne$script:P2ProvisioningAuthorizationKind-or$authorization.runId-isnot[string]-or$authorization.runId-cne$script:P2DiagnosticRunId){throw 'BLOCKED_REPROVISION_AUTHORIZATION_IDENTITY_MISMATCH'}
 if($authorization.authorizationId-isnot[string]-or[string]$authorization.authorizationId-cnotmatch'^stage2-cne-t-reprovision:[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$'){throw 'BLOCKED_REPROVISION_AUTHORIZATION_ID_INVALID'}
 Assert-P2ProvisioningExactInteger $authorization.maximumInvocations 1 'P2 reprovision authorization maximumInvocations'
 foreach($name in @('automaticRetryAllowed','manualRetryAllowed','automaticCleanupAllowed','receiptOnlyRecoveryAllowed','stageTProbeAllowed','observerAllowed','p2ExecuteAllowed','finalizeEvidenceAllowed','destinationPublishAllowed')){
  if($authorization.$name-isnot[bool]-or$authorization.$name){throw "BLOCKED_REPROVISION_AUTHORIZATION_SCOPE_INVALID: $name"}
 }
 Assert-P2ProvisioningSourceManifestShape $authorization.sourceManifest
 [void](Assert-P2ProvisioningAuthorizationWindow $authorization $ValidationNowUtc)
 foreach($name in @('parent','runRoot','evidenceRoot','authorizationRoot','resultRoot','approvalPath','receiptPath','sentinelPath','resultPath','authorizationArtifactPath','executionMarkerPath','telemetryPath')){
  if($authorization.fixedPathIdentities.$name-isnot[string]-or-not(Test-P0PathEqual ([string]$authorization.fixedPathIdentities.$name) ([string]$Context.$name))){throw 'BLOCKED_REPROVISION_AUTHORIZATION_PATH_MISMATCH'}
 }
 if($authorization.expectedCallerSid-isnot[string]-or[string]$authorization.expectedCallerSid-cnotmatch'^S-[0-9-]+$'-or[string]$authorization.expectedCallerSid-cne(Get-P2ProvisioningExecutingUserSid)){throw 'BLOCKED_REPROVISION_AUTHORIZATION_CALLER_SID_MISMATCH'}
 $canonicalSha256=Get-P2Sha256Bytes (Get-P2ProvisioningAuthorizationCanonicalBytes $authorization)
 if($authorization.authorizationCanonicalSha256-isnot[string]-or[string]$authorization.authorizationCanonicalSha256-cnotmatch'^[0-9a-f]{64}$'-or[string]$authorization.authorizationCanonicalSha256-cne$canonicalSha256){throw 'BLOCKED_REPROVISION_AUTHORIZATION_CANONICAL_HASH_MISMATCH'}
 [pscustomobject]@{artifact=$authorization;identity=$read.identity;fileSha256=$read.fileSha256;canonicalSha256=$canonicalSha256}
}

function Assert-P2ProvisioningTargetAbsence {
 param([object]$Context)
 $inventory=@(
  [pscustomobject]@{label='authorizationRoot';path=$Context.authorizationRoot;parent=$Context.parent;parentTarget=$null},
  [pscustomobject]@{label='resultRoot';path=$Context.resultRoot;parent=$Context.parent;parentTarget=$null},
  [pscustomobject]@{label='executionMarkerPath';path=$Context.executionMarkerPath;parent=$Context.parent;parentTarget=$null},
  [pscustomobject]@{label='receiptPath';path=$Context.receiptPath;parent=$Context.parent;parentTarget=$null},
  [pscustomobject]@{label='telemetryPath';path=$Context.telemetryPath;parent=$Context.parent;parentTarget=$null},
  [pscustomobject]@{label='approvalPath';path=$Context.approvalPath;parent=$Context.authorizationRoot;parentTarget=$Context.authorizationRoot},
  [pscustomobject]@{label='sentinelPath';path=$Context.sentinelPath;parent=$Context.authorizationRoot;parentTarget=$Context.authorizationRoot},
  [pscustomobject]@{label='resultPath';path=$Context.resultPath;parent=$Context.resultRoot;parentTarget=$Context.resultRoot}
 )
 $parentLeaves=@($inventory|Where-Object{$null-eq$_.parentTarget})
 $receiptTemporaryPattern='^\.stage2-cne-t\.receipt\.[0-9a-f]{32}\.tmp$'
 Assert-P2ProvisioningFixedParentLeavesAbsent $Context $Context.parent $parentLeaves @([pscustomobject]@{label='receipt temporary artifact';pattern=$receiptTemporaryPattern})
 $provenAbsent=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
 foreach($leaf in $parentLeaves){[void]$provenAbsent.Add([IO.Path]::GetFullPath([string]$leaf.path))}
 foreach($leaf in @($inventory|Where-Object{$null-ne$_.parentTarget})){
  if(-not$provenAbsent.Contains([IO.Path]::GetFullPath([string]$leaf.parentTarget))){
   Assert-P2ProvisioningFixedParentLeavesAbsent $Context $leaf.parent @($leaf) @()
  }
  [void]$provenAbsent.Add([IO.Path]::GetFullPath([string]$leaf.path))
 }
}

function Assert-P2ProvisioningFixedParentLeavesAbsent {
 param([object]$Context,[string]$ParentPath,[object[]]$Leaves,[object[]]$Patterns)
 $parent=[IO.Path]::GetFullPath($ParentPath)
 try{
  $parentInfo=Get-P2NoFollowInfo $parent $true
  if(-not$parentInfo.isDirectory){throw 'fixed target parent is not a directory'}
  Test-P2ProvisioningFault $Context 'targetParentEnumeration' 'Injected provisioning target-parent enumeration failure.'
  $entries=@(Get-ChildItem -LiteralPath $parent -Force -ErrorAction Stop)
 }catch{throw "BLOCKED_REPROVISION_TARGET_PARENT_INSPECTION_FAILED: $parent / $($_.Exception.Message)"}
 foreach($entry in $entries){
  if($entry.Attributes-band[IO.FileAttributes]::ReparsePoint){
   try{[void](Get-P1NoFollowInfo ([string]$entry.FullName) (([uint32]$entry.Attributes-band[uint32][IO.FileAttributes]::Directory)-ne0))}
   catch{throw "BLOCKED_REPROVISION_TARGET_PARENT_ENTRY_INSPECTION_FAILED: $parent / $($_.Exception.Message)"}
   throw "BLOCKED_REPROVISION_TARGET_PARENT_REPARSE_ENTRY: $($entry.FullName)"
  }
 }
 foreach($leaf in $Leaves){
  $leafName=[IO.Path]::GetFileName([string]$leaf.path)
  $matches=@($entries|Where-Object{[string]::Equals([string]$_.Name,$leafName,[StringComparison]::OrdinalIgnoreCase)})
  if($matches.Count-eq0){continue}
  if($matches.Count-ne1-or[string]$matches[0].Name-cne$leafName){throw "BLOCKED_REPROVISION_TARGET_AMBIGUOUS: $($leaf.path)"}
  $entry=$matches[0]
  try{
   Test-P2ProvisioningFault $Context 'targetLeafInspection' 'Injected provisioning target-leaf inspection failure.'
   $isDirectory=(([uint32]$entry.Attributes-band[uint32][IO.FileAttributes]::Directory)-ne0)
   $info=Get-P1NoFollowInfo ([string]$entry.FullName) $isDirectory
   if($null-eq$info.identity-or$null-eq$info.fileAttributes-or$null-eq$info.reparseTag){throw 'target leaf no-follow inspection was incomplete'}
  }catch{throw "BLOCKED_REPROVISION_TARGET_LEAF_INSPECTION_FAILED: $($leaf.path) / $($_.Exception.Message)"}
  throw "BLOCKED_REPROVISION_TARGET_ALREADY_EXISTS: $($leaf.path)"
 }
 foreach($pattern in $Patterns){
  $matches=@($entries|Where-Object{[regex]::IsMatch([string]$_.Name,[string]$pattern.pattern,[Text.RegularExpressions.RegexOptions]::IgnoreCase-bor[Text.RegularExpressions.RegexOptions]::CultureInvariant)})
  if($matches.Count-eq0){continue}
  foreach($entry in $matches){
   try{
    Test-P2ProvisioningFault $Context 'targetLeafInspection' 'Injected provisioning target-leaf inspection failure.'
    $isDirectory=(([uint32]$entry.Attributes-band[uint32][IO.FileAttributes]::Directory)-ne0)
    $info=Get-P1NoFollowInfo ([string]$entry.FullName) $isDirectory
    if($null-eq$info.identity-or$null-eq$info.fileAttributes-or$null-eq$info.reparseTag){throw 'target temporary no-follow inspection was incomplete'}
   }catch{throw "BLOCKED_REPROVISION_TARGET_LEAF_INSPECTION_FAILED: $($entry.FullName) / $($_.Exception.Message)"}
  }
  throw "BLOCKED_REPROVISION_TARGET_TEMPORARY_ALREADY_EXISTS: $parent / $($pattern.label)"
 }
}

function Get-P2ProvisioningExecutionMarkerCanonicalObject {
 param([object]$Marker)
 [ordered]@{
  schema=$Marker.schema;stage=$Marker.stage;operation=$Marker.operation;authorizationKind=$Marker.authorizationKind
  authorizationId=$Marker.authorizationId;runId=$Marker.runId;callerSid=$Marker.callerSid
  authorizedAtUtc=$Marker.authorizedAtUtc;expiresAtUtc=$Marker.expiresAtUtc
  sourceManifest=[ordered]@{version=$Marker.sourceManifest.version;canonicalSha256=$Marker.sourceManifest.canonicalSha256}
  sourceManifestEntryCount=$Marker.sourceManifestEntryCount;authorizationFileSha256=$Marker.authorizationFileSha256
  authorizationCanonicalSha256=$Marker.authorizationCanonicalSha256;maximumInvocations=$Marker.maximumInvocations
  invocationOrdinal=$Marker.invocationOrdinal;automaticRetryAllowed=$Marker.automaticRetryAllowed
  manualRetryAllowed=$Marker.manualRetryAllowed;automaticCleanupAllowed=$Marker.automaticCleanupAllowed
  stageTProbeAllowed=$Marker.stageTProbeAllowed;createdAtUtc=$Marker.createdAtUtc
 }
}

function Get-P2ProvisioningExecutionMarkerCanonicalBytes {
 param([object]$Marker)
 [Text.UTF8Encoding]::new($false).GetBytes([string](Get-P2ProvisioningExecutionMarkerCanonicalObject $Marker|ConvertTo-Json -Depth 20 -Compress))
}

function New-P2ProvisioningExecutionMarkerArtifact {
 param([object]$AuthorizationRead,[string]$CallerSid)
 $authorization=$AuthorizationRead.artifact;$format="yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'"
 [pscustomobject][ordered]@{
  schema=$script:P2ProvisioningExecutionSchema;stage=$script:P2ProvisioningStage;operation=$script:P2ProvisioningOperation
  authorizationKind=$authorization.authorizationKind;authorizationId=$authorization.authorizationId;runId=$authorization.runId
  callerSid=$CallerSid;authorizedAtUtc=$authorization.authorizedAtUtc;expiresAtUtc=$authorization.expiresAtUtc
  sourceManifest=[ordered]@{version=$authorization.sourceManifest.version;canonicalSha256=$authorization.sourceManifest.canonicalSha256}
  sourceManifestEntryCount=@($authorization.sourceManifest.entries).Count;authorizationFileSha256=$AuthorizationRead.fileSha256
  authorizationCanonicalSha256=$AuthorizationRead.canonicalSha256;maximumInvocations=1;invocationOrdinal=1
  automaticRetryAllowed=$false;manualRetryAllowed=$false;automaticCleanupAllowed=$false;stageTProbeAllowed=$false
  createdAtUtc=[DateTimeOffset]::UtcNow.ToString($format,[Globalization.CultureInfo]::InvariantCulture)
 }
}

function Assert-P2ProvisioningExecutionMarkerArtifact {
 param([object]$Marker,[object]$AuthorizationRead,[string]$CallerSid)
 $names=@('schema','stage','operation','authorizationKind','authorizationId','runId','callerSid','authorizedAtUtc','expiresAtUtc','sourceManifest','sourceManifestEntryCount','authorizationFileSha256','authorizationCanonicalSha256','maximumInvocations','invocationOrdinal','automaticRetryAllowed','manualRetryAllowed','automaticCleanupAllowed','stageTProbeAllowed','createdAtUtc')
 Assert-P2ProvisioningExactProperties $Marker $names 'P2 reprovision execution marker'
 Assert-P2ProvisioningExactProperties $Marker.sourceManifest @('version','canonicalSha256') 'P2 reprovision execution marker source manifest'
 $authorization=$AuthorizationRead.artifact
 if($Marker.schema-cne$script:P2ProvisioningExecutionSchema-or$Marker.stage-cne$script:P2ProvisioningStage-or$Marker.operation-cne$script:P2ProvisioningOperation-or$Marker.authorizationKind-cne$authorization.authorizationKind-or$Marker.authorizationId-cne$authorization.authorizationId-or$Marker.runId-cne$authorization.runId-or$Marker.callerSid-cne$CallerSid-or$Marker.authorizedAtUtc-cne$authorization.authorizedAtUtc-or$Marker.expiresAtUtc-cne$authorization.expiresAtUtc){throw 'BLOCKED_REPROVISION_EXECUTION_MARKER_CORRELATION_MISMATCH'}
 if($Marker.sourceManifest.version-cne$authorization.sourceManifest.version-or$Marker.sourceManifest.canonicalSha256-cne$authorization.sourceManifest.canonicalSha256){throw 'BLOCKED_REPROVISION_EXECUTION_MARKER_MANIFEST_MISMATCH'}
 Assert-P2ProvisioningExactInteger $Marker.sourceManifestEntryCount ([int64]@($authorization.sourceManifest.entries).Count) 'P2 reprovision execution marker sourceManifestEntryCount'
 if($Marker.authorizationFileSha256-cne$AuthorizationRead.fileSha256-or$Marker.authorizationCanonicalSha256-cne$AuthorizationRead.canonicalSha256){throw 'BLOCKED_REPROVISION_EXECUTION_MARKER_AUTHORIZATION_HASH_MISMATCH'}
 Assert-P2ProvisioningExactInteger $Marker.maximumInvocations 1 'P2 reprovision execution marker maximumInvocations'
 Assert-P2ProvisioningExactInteger $Marker.invocationOrdinal 1 'P2 reprovision execution marker invocationOrdinal'
 foreach($name in @('automaticRetryAllowed','manualRetryAllowed','automaticCleanupAllowed','stageTProbeAllowed')){if($Marker.$name-isnot[bool]-or$Marker.$name){throw "BLOCKED_REPROVISION_EXECUTION_MARKER_SCOPE_INVALID: $name"}}
 [void](ConvertFrom-P2ProvisioningExactUtcTimestamp $Marker.createdAtUtc 'P2 reprovision execution marker createdAtUtc')
}
function Read-P2ProvisioningExecutionMarker {
 param([object]$Context,[object]$AuthorizationRead)
 $read=Read-P2ProvisioningStrictJsonFile $Context.executionMarkerPath 'BLOCKED_REPROVISION_EXECUTION_MARKER'
 $callerSid=Get-P2ProvisioningExecutingUserSid
 Assert-P2ProvisioningExecutionMarkerArtifact $read.artifact $AuthorizationRead $callerSid
 $canonicalSha256=Get-P2Sha256Bytes (Get-P2ProvisioningExecutionMarkerCanonicalBytes $read.artifact)
 [pscustomobject]@{artifact=$read.artifact;identity=$read.identity;fileSha256=$read.fileSha256;canonicalSha256=$canonicalSha256}
}


function Write-P2ProvisioningExecutionMarker {
 param([object]$Context,[object]$AuthorizationRead)
 $callerSid=Get-P2ProvisioningExecutingUserSid;$marker=New-P2ProvisioningExecutionMarkerArtifact $AuthorizationRead $callerSid
 Test-P2ProvisioningFault $Context 'executionMarkerCreate' 'Injected execution-marker CreateNew failure.'
 $bytes=ConvertTo-P2ProvisioningJsonBytes $marker;$stream=$null
 try{
  $stream=[IO.FileStream]::new($Context.executionMarkerPath,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
  $Context.state.writeCount++;$Context.state.firstWriteReached=$true;$Context.state.firstWritePath=$Context.executionMarkerPath;$Context.state.executionMarkerCreated=$true
  Test-P2ProvisioningFault $Context 'executionMarkerWrite' 'Injected execution-marker write failure.'
  $stream.Write($bytes,0,$bytes.Length);$stream.Flush($true)
 }finally{if($null-ne$stream){$stream.Dispose()}}
 $Context.state.executionMarkerValidated=$true
 Read-P2ProvisioningExecutionMarker $Context $AuthorizationRead
}
function Get-P2ProvisioningRootState {
 param([string]$Path,[string]$ExpectedVolume)
 Test-P2DiagnosticNoReparseAncestry $Path
 if(-not(Test-Path -LiteralPath $Path -PathType Container)){throw "P2 provisioning root is absent: $Path"}
 $info=Get-P2NoFollowInfo $Path $true
 if([string]$info.identity.volumeSerialNumber-cne$ExpectedVolume){throw 'P2 provisioning root volume identity mismatch.'}
 $security=Get-P2DiagnosticRootSecurityState $Path;$inventory=@(Get-P2DiagnosticRootInventory $Path)
 [pscustomobject]@{info=$info;security=$security;inventory=@($inventory);inventoryHash=(Get-P2ProvisioningArrayHash $inventory)}
}

function Get-P2ProvisioningApprovalCanonicalObject {
 param([object]$Artifact)
 [ordered]@{
  schemaVersion=$Artifact.schemaVersion;stage=$Artifact.stage;runId=$Artifact.runId;operation=$Artifact.operation;maximumExecutions=$Artifact.maximumExecutions
  observer=$Artifact.observer;p2Execute=$Artifact.p2Execute;finalizeEvidence=$Artifact.finalizeEvidence;destinationPublish=$Artifact.destinationPublish
  approvalVersion=$Artifact.approvalVersion;authorizationIdentity=$Artifact.authorizationIdentity
  authorizationKind=$Artifact.authorizationKind;authorizationId=$Artifact.authorizationId;authorizedAtUtc=$Artifact.authorizedAtUtc;expiresAtUtc=$Artifact.expiresAtUtc
  sourceManifestVersion=$Artifact.sourceManifestVersion;sourceManifestCanonicalSha256=$Artifact.sourceManifestCanonicalSha256
  authorizationFileSha256=$Artifact.authorizationFileSha256;authorizationCanonicalSha256=$Artifact.authorizationCanonicalSha256
  executionMarkerFileSha256=$Artifact.executionMarkerFileSha256;executionMarkerCanonicalSha256=$Artifact.executionMarkerCanonicalSha256
  provisioningOwnerSid=$Artifact.provisioningOwnerSid;authorizationRoot=$Artifact.authorizationRoot;resultRoot=$Artifact.resultRoot
  runRoot=$Artifact.runRoot;evidenceRoot=$Artifact.evidenceRoot;approvalPath=$Artifact.approvalPath;sentinelPath=$Artifact.sentinelPath;resultPath=$Artifact.resultPath
  authorizationRootIdentity=$Artifact.authorizationRootIdentity;resultRootIdentity=$Artifact.resultRootIdentity
  authorizationRootOwnerSid=$Artifact.authorizationRootOwnerSid;authorizationRootAclSddl=$Artifact.authorizationRootAclSddl
  authorizationRootAttributes=$Artifact.authorizationRootAttributes;resultRootOwnerSid=$Artifact.resultRootOwnerSid
  resultRootAclSddl=$Artifact.resultRootAclSddl;resultRootAttributes=$Artifact.resultRootAttributes
 }
}

function Get-P2ProvisioningApprovalCanonicalBytes {
 param([object]$Artifact)
 [Text.UTF8Encoding]::new($false).GetBytes([string](Get-P2ProvisioningApprovalCanonicalObject $Artifact|ConvertTo-Json -Depth 30 -Compress))
}

function New-P2ProvisioningApprovalArtifact {
 param([object]$Context,[object]$AuthorizationRootState,[object]$ResultRootState,[object]$AuthorizationRead,[object]$MarkerRead)
 $authorization=$AuthorizationRead.artifact
 $artifact=[ordered]@{
  schemaVersion='palguard.p2.cne-t.approval/1';stage=$script:P2ProvisioningStage;runId=$authorization.runId;operation=$script:P2ProvisioningOperation
  maximumExecutions=1;observer='NOT GRANTED';p2Execute='NOT GRANTED';finalizeEvidence='NOT GRANTED';destinationPublish='NOT GRANTED'
  approvalVersion='stage-2-cne-t-approval-v1';authorizationIdentity=$authorization.authorizationKind
  authorizationKind=$authorization.authorizationKind;authorizationId=$authorization.authorizationId
  authorizedAtUtc=$authorization.authorizedAtUtc;expiresAtUtc=$authorization.expiresAtUtc
  sourceManifestVersion=$authorization.sourceManifest.version;sourceManifestCanonicalSha256=$authorization.sourceManifest.canonicalSha256
  authorizationFileSha256=$AuthorizationRead.fileSha256;authorizationCanonicalSha256=$AuthorizationRead.canonicalSha256
  executionMarkerFileSha256=$MarkerRead.fileSha256;executionMarkerCanonicalSha256=$MarkerRead.canonicalSha256
  provisioningOwnerSid=(Get-P2ProvisioningExecutingUserSid)
  authorizationRoot=$Context.authorizationRoot;resultRoot=$Context.resultRoot;runRoot=$Context.runRoot;evidenceRoot=$Context.evidenceRoot
  approvalPath=$Context.approvalPath;sentinelPath=$Context.sentinelPath;resultPath=$Context.resultPath
  authorizationRootIdentity=$AuthorizationRootState.info.identity;resultRootIdentity=$ResultRootState.info.identity
  authorizationRootOwnerSid=$AuthorizationRootState.security.ownerSid;authorizationRootAclSddl=$AuthorizationRootState.security.aclSddl
  authorizationRootAttributes=$AuthorizationRootState.security.attributes;resultRootOwnerSid=$ResultRootState.security.ownerSid
  resultRootAclSddl=$ResultRootState.security.aclSddl;resultRootAttributes=$ResultRootState.security.attributes
 }
 $artifact.artifactSha256=Get-P2Sha256Bytes (Get-P2ProvisioningApprovalCanonicalBytes ([pscustomobject]$artifact))
 [pscustomobject]$artifact
}

function Assert-P2ProvisioningApprovalArtifact {
 param([object]$Context,[object]$Artifact,[object]$AuthorizationRootState,[object]$ResultRootState,[object]$AuthorizationRead,[object]$MarkerRead)
 $names=@('schemaVersion','stage','runId','operation','maximumExecutions','observer','p2Execute','finalizeEvidence','destinationPublish','approvalVersion','authorizationIdentity','authorizationKind','authorizationId','authorizedAtUtc','expiresAtUtc','sourceManifestVersion','sourceManifestCanonicalSha256','authorizationFileSha256','authorizationCanonicalSha256','executionMarkerFileSha256','executionMarkerCanonicalSha256','provisioningOwnerSid','authorizationRoot','resultRoot','runRoot','evidenceRoot','approvalPath','sentinelPath','resultPath','authorizationRootIdentity','resultRootIdentity','authorizationRootOwnerSid','authorizationRootAclSddl','authorizationRootAttributes','resultRootOwnerSid','resultRootAclSddl','resultRootAttributes','artifactSha256')
 Assert-P2ProvisioningExactProperties $Artifact $names 'P2 reprovision approval artifact'
 $authorization=$AuthorizationRead.artifact
 if($Artifact.schemaVersion-cne'palguard.p2.cne-t.approval/1'-or$Artifact.stage-cne$script:P2ProvisioningStage-or$Artifact.runId-cne$authorization.runId-or$Artifact.operation-cne$script:P2ProvisioningOperation-or$Artifact.observer-cne'NOT GRANTED'-or$Artifact.p2Execute-cne'NOT GRANTED'-or$Artifact.finalizeEvidence-cne'NOT GRANTED'-or$Artifact.destinationPublish-cne'NOT GRANTED'){throw 'BLOCKED_REPROVISION_APPROVAL_IDENTITY_MISMATCH'}
 Assert-P2ProvisioningExactInteger $Artifact.maximumExecutions 1 'P2 reprovision approval maximumExecutions'
 if($Artifact.authorizationIdentity-cne$authorization.authorizationKind-or$Artifact.authorizationKind-cne$authorization.authorizationKind-or$Artifact.authorizationId-cne$authorization.authorizationId-or$Artifact.authorizedAtUtc-cne$authorization.authorizedAtUtc-or$Artifact.expiresAtUtc-cne$authorization.expiresAtUtc-or$Artifact.sourceManifestVersion-cne$authorization.sourceManifest.version-or$Artifact.sourceManifestCanonicalSha256-cne$authorization.sourceManifest.canonicalSha256){throw 'BLOCKED_REPROVISION_APPROVAL_AUTHORIZATION_CORRELATION_MISMATCH'}
 if($Artifact.authorizationFileSha256-cne$AuthorizationRead.fileSha256-or$Artifact.authorizationCanonicalSha256-cne$AuthorizationRead.canonicalSha256-or$Artifact.executionMarkerFileSha256-cne$MarkerRead.fileSha256-or$Artifact.executionMarkerCanonicalSha256-cne$MarkerRead.canonicalSha256){throw 'BLOCKED_REPROVISION_APPROVAL_UPSTREAM_HASH_MISMATCH'}
 if($Artifact.provisioningOwnerSid-cne$authorization.expectedCallerSid){throw 'BLOCKED_REPROVISION_APPROVAL_OWNER_MISMATCH'}
 foreach($name in @('authorizationRoot','resultRoot','runRoot','evidenceRoot','approvalPath','sentinelPath','resultPath')){if(-not(Test-P0PathEqual ([string]$Artifact.$name) ([string]$Context.$name))){throw 'BLOCKED_REPROVISION_APPROVAL_PATH_MISMATCH'}}
 if(-not(Test-P0IdentityEqual $Artifact.authorizationRootIdentity $AuthorizationRootState.info.identity)-or-not(Test-P0IdentityEqual $Artifact.resultRootIdentity $ResultRootState.info.identity)){throw 'BLOCKED_REPROVISION_APPROVAL_ROOT_IDENTITY_MISMATCH'}
 if($Artifact.authorizationRootOwnerSid-cne$AuthorizationRootState.security.ownerSid-or$Artifact.authorizationRootAclSddl-cne$AuthorizationRootState.security.aclSddl-or[uint32]$Artifact.authorizationRootAttributes-ne[uint32]$AuthorizationRootState.security.attributes-or$Artifact.resultRootOwnerSid-cne$ResultRootState.security.ownerSid-or$Artifact.resultRootAclSddl-cne$ResultRootState.security.aclSddl-or[uint32]$Artifact.resultRootAttributes-ne[uint32]$ResultRootState.security.attributes){throw 'BLOCKED_REPROVISION_APPROVAL_ROOT_SECURITY_MISMATCH'}
 if($Artifact.artifactSha256-isnot[string]-or[string]$Artifact.artifactSha256-cnotmatch'^[0-9a-f]{64}$'-or$Artifact.artifactSha256-cne(Get-P2Sha256Bytes (Get-P2ProvisioningApprovalCanonicalBytes $Artifact))){throw 'BLOCKED_REPROVISION_APPROVAL_CANONICAL_HASH_MISMATCH'}
 $Artifact
}
function Publish-P2ProvisioningAtomicFile {
 param([object]$Context,[string]$TemporaryPath,[string]$DestinationPath,[object]$ExpectedIdentity,[scriptblock]$Validate,[string]$FaultName)
 $temporary=[IO.Path]::GetFullPath($TemporaryPath);$destination=[IO.Path]::GetFullPath($DestinationPath)
 if(-not(Test-P0PathEqual ([IO.Path]::GetDirectoryName($temporary)) ([IO.Path]::GetDirectoryName($destination)))){throw 'P2 provisioning atomic publish is not same-directory.'}
 if(Test-Path -LiteralPath $destination){throw 'P2 provisioning atomic publish target already exists.'}
 if(-not(Test-Path -LiteralPath $temporary -PathType Leaf)){throw 'P2 provisioning atomic publish temporary artifact is absent.'}
 & $Validate
 $current=Get-P2NoFollowInfo $temporary $false
 if(-not(Test-P0IdentityEqual $current.identity $ExpectedIdentity)){throw 'P2 provisioning atomic publish temporary identity changed.'}
 if(Test-Path -LiteralPath $destination){throw 'P2 provisioning atomic publish target appeared.'}
 Test-P2ProvisioningFault $Context $FaultName "Injected $FaultName failure."
 [IO.File]::Move($temporary,$destination)
 if((Test-Path -LiteralPath $temporary)-or-not(Test-Path -LiteralPath $destination -PathType Leaf)){throw 'P2 provisioning atomic publish state is invalid.'}
 $published=Get-P2NoFollowInfo $destination $false
 if(-not(Test-P0IdentityEqual $published.identity $ExpectedIdentity)){throw 'P2 provisioning published identity mismatch.'}
 $published
}

function Get-P2ProvisioningReceiptCanonicalObject {
 param([object]$Receipt)
 [ordered]@{
  schemaVersion=$Receipt.schemaVersion;stage=$Receipt.stage;provisioningAuthorizationIdentity=$Receipt.provisioningAuthorizationIdentity
  timestamp=$Receipt.timestamp;executingUserSid=$Receipt.executingUserSid;runId=$Receipt.runId;operation=$Receipt.operation
  authorizationKind=$Receipt.authorizationKind;authorizationId=$Receipt.authorizationId;authorizedAtUtc=$Receipt.authorizedAtUtc;expiresAtUtc=$Receipt.expiresAtUtc
  sourceManifestVersion=$Receipt.sourceManifestVersion;sourceManifestCanonicalSha256=$Receipt.sourceManifestCanonicalSha256
  authorizationFileSha256=$Receipt.authorizationFileSha256;authorizationCanonicalSha256=$Receipt.authorizationCanonicalSha256
  executionMarkerFileSha256=$Receipt.executionMarkerFileSha256;executionMarkerCanonicalSha256=$Receipt.executionMarkerCanonicalSha256
  canonicalPaths=$Receipt.canonicalPaths;rootIdentities=$Receipt.rootIdentities;volumeIdentities=$Receipt.volumeIdentities
  ownerSids=$Receipt.ownerSids;aclEvidence=$Receipt.aclEvidence;attributeEvidence=$Receipt.attributeEvidence
  initialInventories=$Receipt.initialInventories;approvalArtifactIdentity=$Receipt.approvalArtifactIdentity
  approvalArtifactSha256=$Receipt.approvalArtifactSha256;approvalArtifactCanonicalSha256=$Receipt.approvalArtifactCanonicalSha256
  result=$Receipt.result;receiptIdentity=$Receipt.receiptIdentity
 }
}

function Get-P2ProvisioningReceiptCanonicalBytes {
 param([object]$Receipt)
 [Text.UTF8Encoding]::new($false).GetBytes([string](Get-P2ProvisioningReceiptCanonicalObject $Receipt|ConvertTo-Json -Depth 40 -Compress))
}

function New-P2ProvisioningReceipt {
 param([object]$Context,[object]$AuthorizationRootState,[object]$ResultRootState,[object]$ApprovalInfo,[object]$ApprovalArtifact,[object]$ReceiptIdentity,[object]$AuthorizationRead,[object]$MarkerRead)
 $authorization=$AuthorizationRead.artifact
 $authorizationInventory=@(Get-P2DiagnosticRootInventory $Context.authorizationRoot)
 $resultInventory=@(Get-P2DiagnosticRootInventory $Context.resultRoot)
 $receipt=[ordered]@{
  schemaVersion='palguard.p2.cne-t.provisioning-receipt/1';stage=$script:P2ProvisioningStage
  provisioningAuthorizationIdentity=$authorization.authorizationKind;timestamp=[DateTimeOffset]::UtcNow.ToString('o')
  executingUserSid=(Get-P2ProvisioningExecutingUserSid);runId=$authorization.runId;operation=$script:P2ProvisioningOperation
  authorizationKind=$authorization.authorizationKind;authorizationId=$authorization.authorizationId
  authorizedAtUtc=$authorization.authorizedAtUtc;expiresAtUtc=$authorization.expiresAtUtc
  sourceManifestVersion=$authorization.sourceManifest.version;sourceManifestCanonicalSha256=$authorization.sourceManifest.canonicalSha256
  authorizationFileSha256=$AuthorizationRead.fileSha256;authorizationCanonicalSha256=$AuthorizationRead.canonicalSha256
  executionMarkerFileSha256=$MarkerRead.fileSha256;executionMarkerCanonicalSha256=$MarkerRead.canonicalSha256
  canonicalPaths=[ordered]@{
   parent=$Context.parent;runRoot=$Context.runRoot;evidenceRoot=$Context.evidenceRoot
   authorizationRoot=$Context.authorizationRoot;approvalPath=$Context.approvalPath;receiptPath=$Context.receiptPath
   sentinelPath=$Context.sentinelPath;resultRoot=$Context.resultRoot;resultPath=$Context.resultPath
  }
  rootIdentities=[ordered]@{authorizationRoot=$AuthorizationRootState.info.identity;resultRoot=$ResultRootState.info.identity}
  volumeIdentities=[ordered]@{
   authorizationRoot=$AuthorizationRootState.info.identity.volumeSerialNumber
   resultRoot=$ResultRootState.info.identity.volumeSerialNumber
   receipt=$ReceiptIdentity.volumeSerialNumber
  }
  ownerSids=[ordered]@{authorizationRoot=$AuthorizationRootState.security.ownerSid;resultRoot=$ResultRootState.security.ownerSid}
  aclEvidence=[ordered]@{authorizationRoot=$AuthorizationRootState.security.aclSddl;resultRoot=$ResultRootState.security.aclSddl}
  attributeEvidence=[ordered]@{authorizationRoot=$AuthorizationRootState.security.attributes;resultRoot=$ResultRootState.security.attributes}
  initialInventories=[ordered]@{authorizationRoot=@($authorizationInventory);resultRoot=@($resultInventory)}
  approvalArtifactIdentity=$ApprovalInfo.identity;approvalArtifactSha256=(Get-P2Sha256Bytes ([IO.File]::ReadAllBytes($Context.approvalPath)))
  approvalArtifactCanonicalSha256=$ApprovalArtifact.artifactSha256
  result=[ordered]@{provisioning='SUCCEEDED';rollback='NONE';partialState='NONE'};receiptIdentity=$ReceiptIdentity
 }
 $receipt.receiptSha256=Get-P2Sha256Bytes (Get-P2ProvisioningReceiptCanonicalBytes ([pscustomobject]$receipt))
 [pscustomobject]$receipt
}

function Assert-P2ProvisioningReceipt {
 param([object]$Context,[object]$RunInfo,[object]$AuthorizationRootState,[object]$ResultRootState,[object]$ApprovalInfo,[object]$ApprovalArtifact,[object]$AuthorizationRead,[object]$MarkerRead,[AllowNull()][string]$ReadPath)
 $path=if([string]::IsNullOrWhiteSpace($ReadPath)){$Context.receiptPath}else{[IO.Path]::GetFullPath($ReadPath)}
 if(-not[string]::IsNullOrWhiteSpace($ReadPath)){
  $receiptDirectoryMatches=Test-P0PathEqual ([IO.Path]::GetDirectoryName($path)) ([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($Context.receiptPath)))
  $receiptNameMatches=([IO.Path]::GetFileName($path)-match'^\.stage2-cne-t\.receipt\.[0-9a-f]{32}\.tmp$')
  if(-not$receiptDirectoryMatches-or-not$receiptNameMatches){throw 'BLOCKED_REPROVISION_RECEIPT_TEMP_PATH_MISMATCH'}
 }elseif(-not(Test-P0PathEqual $path $Context.expectedReceiptPath)){throw 'BLOCKED_REPROVISION_RECEIPT_PATH_MISMATCH'}
 $read=Read-P2ProvisioningStrictJsonFile $path 'BLOCKED_REPROVISION_RECEIPT';$receipt=$read.artifact
 $names=@('schemaVersion','stage','provisioningAuthorizationIdentity','timestamp','executingUserSid','runId','operation','authorizationKind','authorizationId','authorizedAtUtc','expiresAtUtc','sourceManifestVersion','sourceManifestCanonicalSha256','authorizationFileSha256','authorizationCanonicalSha256','executionMarkerFileSha256','executionMarkerCanonicalSha256','canonicalPaths','rootIdentities','volumeIdentities','ownerSids','aclEvidence','attributeEvidence','initialInventories','approvalArtifactIdentity','approvalArtifactSha256','approvalArtifactCanonicalSha256','result','receiptIdentity','receiptSha256')
 Assert-P2ProvisioningExactProperties $receipt $names 'P2 reprovision receipt'
 Assert-P2ProvisioningExactProperties $receipt.canonicalPaths @('parent','runRoot','evidenceRoot','authorizationRoot','approvalPath','receiptPath','sentinelPath','resultRoot','resultPath') 'P2 reprovision receipt paths'
 Assert-P2ProvisioningExactProperties $receipt.rootIdentities @('authorizationRoot','resultRoot') 'P2 reprovision receipt root identities'
 Assert-P2ProvisioningExactProperties $receipt.volumeIdentities @('authorizationRoot','resultRoot','receipt') 'P2 reprovision receipt volume identities'
 Assert-P2ProvisioningExactProperties $receipt.ownerSids @('authorizationRoot','resultRoot') 'P2 reprovision receipt owner SIDs'
 Assert-P2ProvisioningExactProperties $receipt.aclEvidence @('authorizationRoot','resultRoot') 'P2 reprovision receipt ACL evidence'
 Assert-P2ProvisioningExactProperties $receipt.attributeEvidence @('authorizationRoot','resultRoot') 'P2 reprovision receipt attributes'
 Assert-P2ProvisioningExactProperties $receipt.initialInventories @('authorizationRoot','resultRoot') 'P2 reprovision receipt inventories'
 Assert-P2ProvisioningExactProperties $receipt.result @('provisioning','rollback','partialState') 'P2 reprovision receipt result'
 $authorization=$AuthorizationRead.artifact
 if($receipt.schemaVersion-cne'palguard.p2.cne-t.provisioning-receipt/1'-or$receipt.stage-cne$script:P2ProvisioningStage-or$receipt.runId-cne$authorization.runId-or$receipt.operation-cne$script:P2ProvisioningOperation-or$receipt.provisioningAuthorizationIdentity-cne$authorization.authorizationKind){throw 'BLOCKED_REPROVISION_RECEIPT_IDENTITY_MISMATCH'}
 if($receipt.authorizationKind-cne$authorization.authorizationKind-or$receipt.authorizationId-cne$authorization.authorizationId-or$receipt.authorizedAtUtc-cne$authorization.authorizedAtUtc-or$receipt.expiresAtUtc-cne$authorization.expiresAtUtc-or$receipt.sourceManifestVersion-cne$authorization.sourceManifest.version-or$receipt.sourceManifestCanonicalSha256-cne$authorization.sourceManifest.canonicalSha256){throw 'BLOCKED_REPROVISION_RECEIPT_AUTHORIZATION_CORRELATION_MISMATCH'}
 if($receipt.authorizationFileSha256-cne$AuthorizationRead.fileSha256-or$receipt.authorizationCanonicalSha256-cne$AuthorizationRead.canonicalSha256-or$receipt.executionMarkerFileSha256-cne$MarkerRead.fileSha256-or$receipt.executionMarkerCanonicalSha256-cne$MarkerRead.canonicalSha256){throw 'BLOCKED_REPROVISION_RECEIPT_UPSTREAM_HASH_MISMATCH'}
 if($receipt.executingUserSid-cne$authorization.expectedCallerSid){throw 'BLOCKED_REPROVISION_RECEIPT_CALLER_MISMATCH'}
 foreach($name in @('parent','runRoot','evidenceRoot','authorizationRoot','approvalPath','receiptPath','sentinelPath','resultRoot','resultPath')){if(-not(Test-P0PathEqual ([string]$receipt.canonicalPaths.$name) ([string]$Context.$name))){throw 'BLOCKED_REPROVISION_RECEIPT_PATH_CORRELATION_MISMATCH'}}
 foreach($identity in @($receipt.rootIdentities.authorizationRoot,$receipt.rootIdentities.resultRoot,$receipt.receiptIdentity,$receipt.approvalArtifactIdentity)){Assert-P0IdentityShape $identity 'P2 reprovision receipt identity'}
 if(-not(Test-P0IdentityEqual $receipt.rootIdentities.authorizationRoot $AuthorizationRootState.info.identity)-or-not(Test-P0IdentityEqual $receipt.rootIdentities.resultRoot $ResultRootState.info.identity)-or-not(Test-P0IdentityEqual $receipt.receiptIdentity $read.identity)-or-not(Test-P0IdentityEqual $receipt.approvalArtifactIdentity $ApprovalInfo.identity)){throw 'BLOCKED_REPROVISION_RECEIPT_ARTIFACT_IDENTITY_MISMATCH'}
 if($receipt.volumeIdentities.authorizationRoot-cne$AuthorizationRootState.info.identity.volumeSerialNumber-or$receipt.volumeIdentities.resultRoot-cne$ResultRootState.info.identity.volumeSerialNumber-or$receipt.volumeIdentities.receipt-cne$read.identity.volumeSerialNumber-or$receipt.volumeIdentities.receipt-cne$RunInfo.identity.volumeSerialNumber){throw 'BLOCKED_REPROVISION_RECEIPT_VOLUME_CORRELATION_MISMATCH'}
 if($receipt.ownerSids.authorizationRoot-cne$AuthorizationRootState.security.ownerSid-or$receipt.ownerSids.resultRoot-cne$ResultRootState.security.ownerSid-or$receipt.executingUserSid-cne$ApprovalArtifact.provisioningOwnerSid){throw 'BLOCKED_REPROVISION_RECEIPT_OWNER_CORRELATION_MISMATCH'}
 if($receipt.aclEvidence.authorizationRoot-cne$AuthorizationRootState.security.aclSddl-or$receipt.aclEvidence.resultRoot-cne$ResultRootState.security.aclSddl-or[uint32]$receipt.attributeEvidence.authorizationRoot-ne[uint32]$AuthorizationRootState.security.attributes-or[uint32]$receipt.attributeEvidence.resultRoot-ne[uint32]$ResultRootState.security.attributes){throw 'BLOCKED_REPROVISION_RECEIPT_SECURITY_CORRELATION_MISMATCH'}
 if($receipt.approvalArtifactSha256-cne(Get-P2Sha256Bytes ([IO.File]::ReadAllBytes($Context.approvalPath)))-or$receipt.approvalArtifactCanonicalSha256-cne$ApprovalArtifact.artifactSha256){throw 'BLOCKED_REPROVISION_RECEIPT_APPROVAL_HASH_MISMATCH'}
 if($receipt.result.provisioning-cne'SUCCEEDED'-or$receipt.result.rollback-cne'NONE'-or$receipt.result.partialState-cne'NONE'){throw 'BLOCKED_REPROVISION_RECEIPT_RESULT_INVALID'}
 if($receipt.receiptSha256-isnot[string]-or[string]$receipt.receiptSha256-cnotmatch'^[0-9a-f]{64}$'-or$receipt.receiptSha256-cne(Get-P2Sha256Bytes (Get-P2ProvisioningReceiptCanonicalBytes $receipt))){throw 'BLOCKED_REPROVISION_RECEIPT_SELF_HASH_MISMATCH'}
 $expectedAuthorization=@(Get-P2DiagnosticRootInventory $Context.authorizationRoot);$expectedResult=@(Get-P2DiagnosticRootInventory $Context.resultRoot)
 if(@(Compare-Object -ReferenceObject @($receipt.initialInventories.authorizationRoot) -DifferenceObject $expectedAuthorization -CaseSensitive).Count-or@(Compare-Object -ReferenceObject @($receipt.initialInventories.resultRoot) -DifferenceObject $expectedResult -CaseSensitive).Count){throw 'BLOCKED_REPROVISION_RECEIPT_INVENTORY_MISMATCH'}
 [pscustomobject]@{receipt=$receipt;identity=$read.identity;fileSha256=$read.fileSha256}
}
function New-P2ProvisioningFailure {
 param([object]$Context,[object]$ErrorRecord)
 $nativeCode=$null
 if($null-ne$ErrorRecord.Exception-and$ErrorRecord.Exception.Data.Contains('NativeErrorCode')){$nativeCode=$ErrorRecord.Exception.Data['NativeErrorCode']}
 [ordered]@{
  stage=$script:P2ProvisioningStage;authorizationKind=$script:P2ProvisioningAuthorizationKind;authorizationId=$Context.state.authorizationId
  timestamp=$Context.state.timestamp;exactPhase=$Context.state.currentPhase;exactOperation=$Context.state.currentOperation
  exceptionType=$ErrorRecord.Exception.GetType().FullName;exceptionMessage=[string]$ErrorRecord.Exception.Message
  powershellScriptStackTrace=[string]$ErrorRecord.ScriptStackTrace
  invocationPosition=if($null-ne$ErrorRecord.InvocationInfo){[string]$ErrorRecord.InvocationInfo.PositionMessage}else{$null}
  nativeWin32ErrorCode=$nativeCode;nativeWin32ErrorPresent=($null-ne$nativeCode)
  temporaryPath=$Context.state.temporaryPath;temporaryNonce=$Context.state.temporaryNonce
 }
}

function Update-P2ProvisioningFailureState {
 param([object]$Context)
 $Context.state.failureStateStatus='partial'
 $identities=[ordered]@{}
 Test-P2ProvisioningFault $Context 'identityRefresh' 'Injected failure-state identity refresh failure.'
 foreach($entry in @([pscustomobject]@{name='authorizationRoot';path=$Context.authorizationRoot},[pscustomobject]@{name='resultRoot';path=$Context.resultRoot})){
  if(Test-Path -LiteralPath $entry.path -PathType Container){$identities[$entry.name]=(Get-P2NoFollowInfo $entry.path $true).identity}
 }
 $Context.state.refreshedRootIdentities=$identities;$Context.state.rootIdentities=$identities
 $Context.state.identityRefreshCompleted=$true

 $inventories=[ordered]@{};$hashes=[ordered]@{}
 Test-P2ProvisioningFault $Context 'authorizationRootInventoryRefresh' 'Injected authorization-root inventory refresh failure.'
 if(Test-Path -LiteralPath $Context.authorizationRoot -PathType Container){
  Test-P2ProvisioningFault $Context 'authorizationRootEnumeration' 'Injected authorization-root enumeration failure.'
  $authorizationEntries=@(Get-ChildItem -LiteralPath $Context.authorizationRoot -Force -ErrorAction Stop)
  foreach($entry in $authorizationEntries){if($entry.Attributes-band[IO.FileAttributes]::ReparsePoint){throw "BLOCKED_PROVISIONING_ROOT_INVENTORY_REPARSE: $($entry.Name)"}}
  $authorizationItems=@($authorizationEntries|Sort-Object Name|ForEach-Object{[string]$_.Name})
  $inventories.authorizationRoot=@($authorizationItems);$hashes.authorizationRoot=Get-P2ProvisioningArrayHash $authorizationItems
 }
 $Context.state.currentInventories=$inventories;$Context.state.inventoryHashes=$hashes
 $Context.state.authorizationRootInventoryRefreshCompleted=$true

 Test-P2ProvisioningFault $Context 'resultRootInventoryRefresh' 'Injected result-root inventory refresh failure.'
 if(Test-Path -LiteralPath $Context.resultRoot -PathType Container){
  Test-P2ProvisioningFault $Context 'resultRootEnumeration' 'Injected result-root enumeration failure.'
  $resultEntries=@(Get-ChildItem -LiteralPath $Context.resultRoot -Force -ErrorAction Stop)
  foreach($entry in $resultEntries){if($entry.Attributes-band[IO.FileAttributes]::ReparsePoint){throw "BLOCKED_PROVISIONING_ROOT_INVENTORY_REPARSE: $($entry.Name)"}}
  $resultItems=@($resultEntries|Sort-Object Name|ForEach-Object{[string]$_.Name})
  $inventories.resultRoot=@($resultItems);$hashes.resultRoot=Get-P2ProvisioningArrayHash $resultItems
 }
 $Context.state.currentInventories=$inventories;$Context.state.inventoryHashes=$hashes
 $Context.state.resultRootInventoryRefreshCompleted=$true

 Test-P2ProvisioningFault $Context 'remainingObjectCapture' 'Injected remaining-object capture failure.'
 $remaining=[Collections.Generic.List[string]]::new()
 foreach($path in @($Context.executionMarkerPath,$Context.authorizationRoot,$Context.resultRoot,$Context.approvalPath,$Context.receiptPath,$Context.telemetryPath)){
  if(Test-Path -LiteralPath $path){[void]$remaining.Add([IO.Path]::GetFullPath($path))}
 }
 foreach($root in @($Context.authorizationRoot,$Context.resultRoot)){
  if(Test-Path -LiteralPath $root -PathType Container){
   Test-P2ProvisioningFault $Context 'remainingObjectEnumeration' 'Injected remaining-object enumeration failure.'
   $rootItems=@(Get-ChildItem -LiteralPath $root -Force -ErrorAction Stop)
   foreach($item in $rootItems){[void]$remaining.Add([string]$item.FullName)}
  }
 }
 $Context.state.remainingObjects=@($remaining|Select-Object -Unique)
 $Context.state.remainingObjectCaptureCompleted=$true

 Test-P2ProvisioningFault $Context 'temporaryArtifactCapture' 'Injected temporary-artifact capture failure.'
 $temporaries=[Collections.Generic.List[string]]::new()
 foreach($root in @($Context.parent,$Context.authorizationRoot)){
  if(Test-Path -LiteralPath $root -PathType Container){
   Test-P2ProvisioningFault $Context 'temporaryArtifactEnumeration' 'Injected temporary-artifact enumeration failure.'
   $rootItems=@(Get-ChildItem -LiteralPath $root -Force -ErrorAction Stop)
   foreach($item in @($rootItems|Where-Object{$_.Name-match'^\.stage2-cne-t\.(approval|receipt)\.[0-9a-f]{32}\.tmp$'})){[void]$temporaries.Add([string]$item.FullName)}
  }
 }
 $Context.state.temporaryArtifacts=@($temporaries|Select-Object -Unique)
 $Context.state.temporaryArtifactCaptureCompleted=$true;$Context.state.failureStateStatus='complete'
}

function Get-P2ProvisioningTelemetrySnapshot {
 param([object]$Context,[object]$PrimaryFailure)
 [ordered]@{
  schemaVersion='palguard.p2.cne-t.provisioning-failure/1';stage=$script:P2ProvisioningStage
  authorizationKind=$script:P2ProvisioningAuthorizationKind;authorizationId=$Context.state.authorizationId;timestamp=$Context.state.timestamp
  exactPhase=$Context.state.currentPhase;exactOperation=$Context.state.currentOperation
  primaryFailure=$PrimaryFailure;telemetryFailure=$null;invocationPosition=$Context.state.invocationPosition
  temporaryPath=$Context.state.temporaryPath;temporaryNonce=$Context.state.temporaryNonce
  firstWriteReached=$Context.state.firstWriteReached;executionMarkerCreated=$Context.state.executionMarkerCreated
  executionMarkerValidated=$Context.state.executionMarkerValidated;authorizationRootCreated=$Context.state.authorizationRootCreated
  resultRootCreated=$Context.state.resultRootCreated;approvalTempWritten=$Context.state.approvalTempWritten
  approvalPublished=$Context.state.approvalPublished;approvalReadbackCompleted=$Context.state.approvalReadbackCompleted
  receiptBuilt=$Context.state.receiptBuilt;receiptTempWritten=$Context.state.receiptTempWritten
  receiptPublished=$Context.state.receiptPublished;receiptReadbackCompleted=$Context.state.receiptReadbackCompleted
  crossCorrelationCompleted=$Context.state.crossCorrelationCompleted;completionRecorded=$Context.state.completionRecorded
  refreshedRootIdentities=$Context.state.refreshedRootIdentities;refreshedInventories=$Context.state.currentInventories
  inventoryHashes=$Context.state.inventoryHashes;remainingObjects=@($Context.state.remainingObjects)
  temporaryArtifacts=@($Context.state.temporaryArtifacts);failureState=$Context.state.failureStateStatus
  refreshCompletion=[ordered]@{
   identities=$Context.state.identityRefreshCompleted
   authorizationRootInventory=$Context.state.authorizationRootInventoryRefreshCompleted
   resultRootInventory=$Context.state.resultRootInventoryRefreshCompleted
   remainingObjects=$Context.state.remainingObjectCaptureCompleted
   temporaryArtifacts=$Context.state.temporaryArtifactCaptureCompleted
  }
  overallPartialState='BLOCKED_PARTIAL_REPROVISIONING'
  automaticCleanup=$false;automaticRollback=$false;retry='NO'
 }
}

function Write-P2ProvisioningFailureTelemetry {
 param([object]$Context,[byte[]]$Bytes)
 Write-P2ProvisioningCreateNewBytes $Context.telemetryPath $Bytes
 $Context.state.writeCount++
 $Context.telemetryPath
}

function New-P2ProvisioningContextObject {
 param([bool]$Mock,[bool]$ProductionPathTest,[AllowNull()][string]$Workspace,[AllowNull()][string]$SourceRoot,[AllowNull()][object]$ValidationNowUtc,[object]$Paths,[hashtable]$Faults)
 [pscustomobject]@{
  mock=$Mock;productionPathTest=$ProductionPathTest;workspace=$Workspace;sourceRoot=$SourceRoot;validationNowUtc=$ValidationNowUtc
  parent=$Paths.parent;runId=$Paths.runId;runRoot=$Paths.runRoot;evidenceRoot=$Paths.evidenceRoot
  authorizationRoot=$Paths.authorizationRoot;resultRoot=$Paths.resultRoot;approvalPath=$Paths.approvalPath;receiptPath=$Paths.receiptPath
  sentinelPath=$Paths.sentinelPath;resultPath=$Paths.resultPath;authorizationArtifactPath=$Paths.authorizationArtifactPath
  executionMarkerPath=$Paths.executionMarkerPath;telemetryPath=$Paths.telemetryPath
  expectedRunRoot=$Paths.runRoot;expectedEvidenceRoot=$Paths.evidenceRoot;expectedAuthorizationRoot=$Paths.authorizationRoot
  expectedResultRoot=$Paths.resultRoot;expectedApprovalPath=$Paths.approvalPath;expectedReceiptPath=$Paths.receiptPath
  expectedSentinelPath=$Paths.sentinelPath;expectedResultPath=$Paths.resultPath
  expectedAuthorizationArtifactPath=$Paths.authorizationArtifactPath;expectedExecutionMarkerPath=$Paths.executionMarkerPath
  expectedTelemetryPath=$Paths.telemetryPath;authorizationKind=$script:P2ProvisioningAuthorizationKind
  faults=$Faults;state=(New-P2ProvisioningState)
 }
}

function New-P2FixedRootProvisioningProductionContext {
 $paths=Get-P2ProvisioningFixedPaths
 New-P2ProvisioningContextObject $false $false $null $null $null $paths @{}
}

function New-P2ProvisioningTestContext {
 param([hashtable]$Faults=@{},[switch]$SkipAuthorization,[AllowNull()][object]$ValidationNowUtc)
 if($null-eq$ValidationNowUtc){$ValidationNowUtc=[DateTimeOffset]::UtcNow}
 if($ValidationNowUtc-isnot[DateTimeOffset]){throw 'P2 reprovision test clock must be DateTimeOffset.'}
 $workspace=Join-Path ([IO.Path]::GetTempPath()) ('palguard-stage2-cne-t-reprovision-'+[guid]::NewGuid().ToString('N'))
 [IO.Directory]::CreateDirectory($workspace)|Out-Null
 $sourceRoot=Join-Path $workspace 'source-fixture';[IO.Directory]::CreateDirectory($sourceRoot)|Out-Null
 $repositoryRoot=Get-P2ProvisioningRepositoryRoot
 foreach($relativePath in @(Get-P2ProvisioningSourceManifestPaths)){
  $nativeRelative=$relativePath.Replace('/',[IO.Path]::DirectorySeparatorChar);$destination=Join-Path $sourceRoot $nativeRelative
  [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($destination))|Out-Null
  [IO.File]::Copy((Join-Path $repositoryRoot $nativeRelative),$destination,$false)
 }
 $runRoot=Join-Path $workspace ('runs\'+$script:P2DiagnosticRunId);$evidenceRoot=Join-Path $runRoot 'evidence'
 [IO.Directory]::CreateDirectory($evidenceRoot)|Out-Null
 $authorizationRoot=Join-Path $workspace 'stage2-cne-p2-authorizations';$resultRoot=Join-Path $workspace 'stage2-cne-p2-diagnostics'
 $paths=[pscustomobject]@{
  parent=$workspace;runId=$script:P2DiagnosticRunId;runRoot=$runRoot;evidenceRoot=$evidenceRoot
  authorizationRoot=$authorizationRoot;resultRoot=$resultRoot;approvalPath=Join-Path $authorizationRoot $script:P2ProvisioningApprovalName
  receiptPath=Join-Path $workspace 'stage2-cne-t-provisioning-receipt.json';sentinelPath=Join-Path $authorizationRoot $script:P2ProvisioningSentinelName
  resultPath=Join-Path $resultRoot $script:P2ProvisioningResultName;authorizationArtifactPath=Join-Path $workspace 'stage2-cne-t-provisioning-authorization.json'
  executionMarkerPath=Join-Path $workspace 'stage2-cne-t-provisioning-execution.json';telemetryPath=Join-Path $workspace 'stage2-cne-t-provisioning-failure.json'
 }
 $context=New-P2ProvisioningContextObject $true $true $workspace $sourceRoot $ValidationNowUtc $paths $Faults
 if(-not$SkipAuthorization){
  $authorizationId='stage2-cne-t-reprovision:'+([guid]::NewGuid().ToString().ToLowerInvariant())
  $artifact=New-P2ProvisioningAuthorizationArtifact $context $sourceRoot $authorizationId ([DateTimeOffset]$ValidationNowUtc) ([DateTimeOffset]$ValidationNowUtc).AddHours(1)
  Write-P2ProvisioningCreateNewBytes $context.authorizationArtifactPath (ConvertTo-P2ProvisioningJsonBytes $artifact)
 }
 $context
}

function Remove-P2ProvisioningTestContext {
 param([object]$Context)
 $root=[IO.Path]::GetFullPath($Context.workspace);$temporary=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
 if(-not$Context.mock-or-not$Context.productionPathTest-or-not$root.StartsWith($temporary,[StringComparison]::OrdinalIgnoreCase)-or[IO.Path]::GetFileName($root)-notlike'palguard-stage2-cne-t-reprovision-*'){throw 'P2 reprovision test cleanup target rejected.'}
 if(Test-Path -LiteralPath $root){Remove-Item -LiteralPath $root -Recurse -Force}
}

function Set-P2ProvisioningTestAuthorization {
 param([object]$Context,[scriptblock]$Mutate,[switch]$SkipCanonicalRefresh)
 $artifact=(Read-P2ProvisioningStrictJsonFile $Context.authorizationArtifactPath 'P2 reprovision test authorization').artifact
 & $Mutate $artifact|Out-Null
 if(-not$SkipCanonicalRefresh){$artifact.authorizationCanonicalSha256=Get-P2Sha256Bytes (Get-P2ProvisioningAuthorizationCanonicalBytes $artifact)}
 Write-P2ProvisioningReplaceBytes $Context.authorizationArtifactPath (ConvertTo-P2ProvisioningJsonBytes $artifact)
}

function Copy-P2ProvisioningTestArtifact {
 param([object]$Artifact,[int]$Depth=40)
 $json=$Artifact|ConvertTo-Json -Depth $Depth
 $convertCommand=Get-Command ConvertFrom-Json
 if($convertCommand.Parameters.ContainsKey('DateKind')){return $json|ConvertFrom-Json -DateKind String}
 $json|ConvertFrom-Json
}

function Invoke-P2ProvisioningTestCore {
 param([object]$Context)
 Invoke-P2FixedRootProvisioningCore -Context $Context -SourceRoot $Context.sourceRoot -ValidationNowUtc $Context.validationNowUtc
}
function Invoke-P2FixedRootProvisioningCore {
 param([object]$Context,[AllowNull()][string]$SourceRoot,[AllowNull()][object]$ValidationNowUtc)
 $Context.state=New-P2ProvisioningState
 $primaryFailure=$null;$telemetryFailure=$null;$telemetryPath=$null;$failureSnapshot=$null;$overall='BLOCKED_PARTIAL_REPROVISIONING'
 try{
  $inputs=Resolve-P2ProvisioningInvocationInputs $Context $SourceRoot $ValidationNowUtc
  Set-P2ProvisioningPhase $Context 'FIXED_CONTEXT_CONSTRUCTED' 'construct fixed production constants and invocation context'

  Set-P2ProvisioningPhase $Context 'AUTHORIZATION_VALIDATED' 'validate fixed one-shot provisioning authorization'
  Test-P2ProvisioningFault $Context 'authorizationValidated' 'Injected provisioning authorization validation failure.'
  $authorizationRead=Read-P2ProvisioningAuthorization $Context $inputs.validationNowUtc
  $Context.state.authorizationArtifactIdentity=$authorizationRead.identity
  $Context.state.authorizationFileSha256=$authorizationRead.fileSha256
  $Context.state.authorizationCanonicalSha256=$authorizationRead.canonicalSha256
  $Context.state.authorizationId=$authorizationRead.artifact.authorizationId

  Set-P2ProvisioningPhase $Context 'FIXED_CONTEXT_VALIDATED' 'validate fixed production context roots and identities'
  Test-P2ProvisioningFault $Context 'preflight' 'Injected provisioning preflight failure.'
  Assert-P2ProvisioningFixedContext $Context $inputs.sourceRoot
  $runInfo=Get-P2NoFollowInfo $Context.runRoot $true
  $volume=[string]$runInfo.identity.volumeSerialNumber
  if([string]::IsNullOrWhiteSpace($volume)){throw 'P2 provisioning reference volume identity is unavailable.'}

  Set-P2ProvisioningPhase $Context 'TARGET_ABSENCE_VALIDATED' 'validate fixed targets and prior execution artifacts are absent'
  Test-P2ProvisioningFault $Context 'targetAbsence' 'Injected provisioning target-absence failure.'
  Assert-P2ProvisioningTargetAbsence $Context

  Set-P2ProvisioningPhase $Context 'OFFLINE_GATES_VALIDATED' 'complete all read-only pre-marker gates'
  Set-P2ProvisioningPhase $Context 'SOURCE_MANIFEST_REVALIDATED' 'recalculate the six-file source manifest immediately before marker phase'
  [void](Assert-P2ProvisioningCurrentSourceManifest $authorizationRead.artifact.sourceManifest $inputs.sourceRoot)

  Set-P2ProvisioningPhase $Context 'MARKER_CREATE_ATTEMPT' 'consume authorization immediately before the single execution marker CreateNew attempt'
  $Context.state.authorizationConsumed=$true;$Context.state.executionMarkerCreateAttempts++
  $markerRead=Write-P2ProvisioningExecutionMarker $Context $authorizationRead
  $Context.state.executionMarkerFileSha256=$markerRead.fileSha256
  $Context.state.executionMarkerCanonicalSha256=$markerRead.canonicalSha256
  Set-P2ProvisioningPhase $Context 'EXECUTION_MARKER_VALIDATE' 'validate the persisted one-shot reprovision execution marker'
  Test-P2ProvisioningFault $Context 'executionMarkerValidate' 'Injected execution-marker validation failure.'
  if(-not$Context.state.executionMarkerValidated){throw 'P2 reprovision execution marker was not validated.'}

  Set-P2ProvisioningPhase $Context 'AUTHORIZATION_ROOT_CREATE' 'create the fixed authorization root'
  Test-P2ProvisioningFault $Context 'authorizationRootCreate' 'Injected authorization-root creation failure.'
  [IO.Directory]::CreateDirectory($Context.authorizationRoot)|Out-Null
  $Context.state.authorizationRootCreated=$true;$Context.state.writeCount++

  Set-P2ProvisioningPhase $Context 'AUTHORIZATION_ROOT_VALIDATE' 'validate fixed authorization-root identity security and inventory'
  Test-P2ProvisioningFault $Context 'authorizationRootValidate' 'Injected authorization-root validation failure.'
  $authorizationRootState=Get-P2ProvisioningRootState $Context.authorizationRoot $volume
  if($authorizationRootState.inventory.Count-ne0){throw 'P2 provisioning authorization root is not empty after creation.'}

  Set-P2ProvisioningPhase $Context 'RESULT_ROOT_CREATE' 'create the fixed result root'
  Test-P2ProvisioningFault $Context 'resultRootCreate' 'Injected result-root creation failure.'
  [IO.Directory]::CreateDirectory($Context.resultRoot)|Out-Null
  $Context.state.resultRootCreated=$true;$Context.state.writeCount++

  Set-P2ProvisioningPhase $Context 'RESULT_ROOT_VALIDATE' 'validate fixed result-root identity security and empty inventory'
  Test-P2ProvisioningFault $Context 'resultRootValidate' 'Injected result-root validation failure.'
  $resultRootState=Get-P2ProvisioningRootState $Context.resultRoot $volume
  if($resultRootState.inventory.Count-ne0){throw 'P2 provisioning result root is not empty after creation.'}
  $Context.state.rootIdentities=[ordered]@{authorizationRoot=$authorizationRootState.info.identity;resultRoot=$resultRootState.info.identity}

  Set-P2ProvisioningPhase $Context 'APPROVAL_TEMP_WRITE' 'build validate and flush the production approval temporary artifact'
  Test-P2ProvisioningFault $Context 'approvalTempWrite' 'Injected approval temporary-write failure.'
  $approval=New-P2ProvisioningApprovalArtifact $Context $authorizationRootState $resultRootState $authorizationRead $markerRead
  $approvalNonce=[guid]::NewGuid().ToString('N')
  $approvalTemp=Join-Path $Context.authorizationRoot ('.stage2-cne-t.approval.'+$approvalNonce+'.tmp')
  $Context.state.temporaryNonce=$approvalNonce;$Context.state.temporaryPath=$approvalTemp
  Write-P2ProvisioningCreateNewBytes $approvalTemp (ConvertTo-P2ProvisioningJsonBytes $approval)
  $Context.state.writeCount++;$Context.state.approvalTempWritten=$true
  $approvalTempInfo=Get-P2NoFollowInfo $approvalTemp $false
  $validateApproval={
   $candidate=(Read-P2ProvisioningStrictJsonFile $approvalTemp 'BLOCKED_REPROVISION_APPROVAL_TEMP').artifact
   [void](Assert-P2ProvisioningApprovalArtifact $Context $candidate $authorizationRootState $resultRootState $authorizationRead $markerRead)
  }

  Set-P2ProvisioningPhase $Context 'APPROVAL_PUBLISH' 'atomically publish the validated production approval artifact'
  $approvalPublishedInfo=Publish-P2ProvisioningAtomicFile $Context $approvalTemp $Context.approvalPath $approvalTempInfo.identity $validateApproval 'approvalPublish'
  $Context.state.approvalPublished=$true

  Set-P2ProvisioningPhase $Context 'APPROVAL_READBACK' 'strictly read back the published production approval artifact'
  Test-P2ProvisioningFault $Context 'approvalReadback' 'Injected approval readback failure.'
  $approvalReadback=(Read-P2ProvisioningStrictJsonFile $Context.approvalPath 'BLOCKED_REPROVISION_APPROVAL').artifact
  $Context.state.approvalReadbackCompleted=$true

  Set-P2ProvisioningPhase $Context 'APPROVAL_VALIDATE' 'validate reprovision approval and upstream provenance'
  Test-P2ProvisioningFault $Context 'approvalValidate' 'Injected approval validation failure.'
  [void](Assert-P2ProvisioningApprovalArtifact $Context $approvalReadback $authorizationRootState $resultRootState $authorizationRead $markerRead)
  if(-not(Test-P0IdentityEqual $approvalPublishedInfo.identity (Get-P2NoFollowInfo $Context.approvalPath $false).identity)){throw 'P2 reprovision approval readback identity mismatch.'}

  Set-P2ProvisioningPhase $Context 'RECEIPT_TEMP_WRITE' 'create and flush a same-directory receipt temporary artifact'
  Test-P2ProvisioningFault $Context 'receiptTempWrite' 'Injected receipt temporary-write failure.'
  $receiptNonce=[guid]::NewGuid().ToString('N')
  $receiptTemp=Join-Path $Context.parent ('.stage2-cne-t.receipt.'+$receiptNonce+'.tmp')
  $Context.state.temporaryNonce=$receiptNonce;$Context.state.temporaryPath=$receiptTemp
  Write-P2ProvisioningCreateNewBytes $receiptTemp ([Text.UTF8Encoding]::new($false).GetBytes('{}'))
  $Context.state.writeCount++
  $receiptTempInfo=Get-P2NoFollowInfo $receiptTemp $false

  Set-P2ProvisioningPhase $Context 'RECEIPT_BUILD' 'build the production provisioning receipt with its stable temporary identity'
  Test-P2ProvisioningFault $Context 'receiptBuild' 'Injected receipt-build failure.'
  $approvalInfo=Get-P2NoFollowInfo $Context.approvalPath $false
  $receipt=New-P2ProvisioningReceipt $Context $authorizationRootState $resultRootState $approvalInfo $approvalReadback $receiptTempInfo.identity $authorizationRead $markerRead
  Write-P2ProvisioningReplaceBytes $receiptTemp (ConvertTo-P2ProvisioningJsonBytes $receipt)
  $Context.state.receiptBuilt=$true;$Context.state.receiptTempWritten=$true
  $validateReceipt={
   [void](Assert-P2ProvisioningReceipt $Context $runInfo $authorizationRootState $resultRootState $approvalInfo $approvalReadback $authorizationRead $markerRead -ReadPath $receiptTemp)
  }

  Set-P2ProvisioningPhase $Context 'RECEIPT_PUBLISH' 'atomically publish the validated production provisioning receipt'
  $receiptPublishedInfo=Publish-P2ProvisioningAtomicFile $Context $receiptTemp $Context.receiptPath $receiptTempInfo.identity $validateReceipt 'receiptPublish'
  $Context.state.receiptPublished=$true

  Set-P2ProvisioningPhase $Context 'RECEIPT_READBACK' 'strictly read back the published production provisioning receipt'
  Test-P2ProvisioningFault $Context 'receiptReadback' 'Injected receipt readback failure.'
  [void](Read-P2ProvisioningStrictJsonFile $Context.receiptPath 'BLOCKED_REPROVISION_RECEIPT')
  $Context.state.receiptReadbackCompleted=$true

  Set-P2ProvisioningPhase $Context 'RECEIPT_VALIDATE' 'validate receipt readback and the full provenance chain'
  Test-P2ProvisioningFault $Context 'receiptValidate' 'Injected receipt validation failure.'
  $validatedReceipt=Assert-P2ProvisioningReceipt $Context $runInfo $authorizationRootState $resultRootState $approvalInfo $approvalReadback $authorizationRead $markerRead
  if(-not(Test-P0IdentityEqual $receiptPublishedInfo.identity $validatedReceipt.identity)){throw 'P2 reprovision receipt readback identity mismatch.'}


  $authorizationFinal=Read-P2ProvisioningAuthorization $Context $inputs.validationNowUtc
  if($authorizationFinal.fileSha256-cne$authorizationRead.fileSha256-or$authorizationFinal.canonicalSha256-cne$authorizationRead.canonicalSha256-or-not(Test-P0IdentityEqual $authorizationFinal.identity $authorizationRead.identity)){throw 'BLOCKED_REPROVISION_FINAL_AUTHORIZATION_READBACK_MISMATCH'}
  $markerFinal=Read-P2ProvisioningExecutionMarker $Context $authorizationFinal
  if($markerFinal.fileSha256-cne$markerRead.fileSha256-or$markerFinal.canonicalSha256-cne$markerRead.canonicalSha256-or-not(Test-P0IdentityEqual $markerFinal.identity $markerRead.identity)){throw 'BLOCKED_REPROVISION_FINAL_MARKER_READBACK_MISMATCH'}
  $approvalFinal=Read-P2ProvisioningStrictJsonFile $Context.approvalPath 'BLOCKED_REPROVISION_FINAL_APPROVAL'
  [void](Assert-P2ProvisioningApprovalArtifact $Context $approvalFinal.artifact $authorizationRootState $resultRootState $authorizationFinal $markerFinal)
  if($validatedReceipt.receipt.approvalArtifactSha256-cne$approvalFinal.fileSha256){throw 'BLOCKED_REPROVISION_FINAL_APPROVAL_READBACK_MISMATCH'}
  Set-P2ProvisioningPhase $Context 'CROSS_ARTIFACT_CORRELATION' 'correlate authorization marker approval roots and receipt'
  Test-P2ProvisioningFault $Context 'correlation' 'Injected receipt correlation failure.'
  if($validatedReceipt.receipt.authorizationId-cne$authorizationRead.artifact.authorizationId-or$validatedReceipt.receipt.authorizationFileSha256-cne$markerRead.artifact.authorizationFileSha256-or$validatedReceipt.receipt.executionMarkerCanonicalSha256-cne$approvalReadback.executionMarkerCanonicalSha256-or$validatedReceipt.receipt.approvalArtifactCanonicalSha256-cne$approvalReadback.artifactSha256-or-not(Test-P0IdentityEqual $validatedReceipt.receipt.rootIdentities.authorizationRoot $authorizationRootState.info.identity)-or-not(Test-P0IdentityEqual $validatedReceipt.receipt.rootIdentities.resultRoot $resultRootState.info.identity)){throw 'P2 reprovision cross-artifact correlation failed.'}
  $Context.state.crossCorrelationCompleted=$true
  Set-P2ProvisioningPhase $Context 'COMPLETE' 'record completion only after receipt validation and cross-correlation'
  Test-P2ProvisioningFault $Context 'completion' 'Injected completion-state failure.'
  $Context.state.completionRecorded=$true;$Context.state.temporaryPath=$null;$Context.state.temporaryNonce=$null
  $overall='COMPLETE'
 }catch{
  $primaryFailure=New-P2ProvisioningFailure $Context $_
  $overall=if($Context.state.authorizationConsumed-and-not$Context.state.executionMarkerCreated){'BLOCKED_PARTIAL_REPROVISIONING_NO_DURABLE_MARKER'}else{'BLOCKED_PARTIAL_REPROVISIONING'}
 }

 if($null-ne$primaryFailure){
  $secondaryFailureStage='REFRESH'
  try{
   Update-P2ProvisioningFailureState $Context
   $secondaryFailureStage='SNAPSHOT'
   Test-P2ProvisioningFault $Context 'snapshotConstruction' 'Injected failure telemetry snapshot construction failure.'
   $failureSnapshot=Get-P2ProvisioningTelemetrySnapshot $Context $primaryFailure
   if($Context.state.executionMarkerCreated){
    $secondaryFailureStage='SERIALIZE'
    Test-P2ProvisioningFault $Context 'telemetrySerialize' 'Injected telemetry serialization failure.'
    $serializedTelemetry=ConvertTo-P2ProvisioningJsonBytes ([pscustomobject]$failureSnapshot) 50
    $secondaryFailureStage='WRITE'
    Test-P2ProvisioningFault $Context 'telemetryWrite' 'Injected telemetry write failure.'
    $telemetryPath=Write-P2ProvisioningFailureTelemetry $Context $serializedTelemetry
   }
  }catch{
   $secondaryError=$_
   if($secondaryFailureStage-ceq'SNAPSHOT'){$Context.state.failureStateStatus='partial'}
   try{
    Test-P2ProvisioningFault $Context 'telemetryFailureCapture' 'Injected telemetry-failure capture failure.'
    $telemetryFailure=New-P2ProvisioningFailure $Context $secondaryError
    $telemetryFailure['failureStage']=$secondaryFailureStage
   }catch{
    $captureError=$_;$secondaryNativeCode=$null;$captureNativeCode=$null
    if($null-ne$secondaryError.Exception-and$secondaryError.Exception.Data.Contains('NativeErrorCode')){$secondaryNativeCode=$secondaryError.Exception.Data['NativeErrorCode']}
    if($null-ne$captureError.Exception-and$captureError.Exception.Data.Contains('NativeErrorCode')){$captureNativeCode=$captureError.Exception.Data['NativeErrorCode']}
    $telemetryFailure=[ordered]@{
     failureStage=$secondaryFailureStage;exceptionType=$secondaryError.Exception.GetType().FullName
     exceptionMessage=[string]$secondaryError.Exception.Message;powershellScriptStackTrace=[string]$secondaryError.ScriptStackTrace
     invocationPosition=if($null-ne$secondaryError.InvocationInfo){[string]$secondaryError.InvocationInfo.PositionMessage}else{$null}
     nativeWin32ErrorCode=$secondaryNativeCode;nativeWin32ErrorPresent=($null-ne$secondaryNativeCode)
     captureFailure=[ordered]@{
      exceptionType=$captureError.Exception.GetType().FullName;exceptionMessage=[string]$captureError.Exception.Message
      powershellScriptStackTrace=[string]$captureError.ScriptStackTrace
      invocationPosition=if($null-ne$captureError.InvocationInfo){[string]$captureError.InvocationInfo.PositionMessage}else{$null}
      nativeWin32ErrorCode=$captureNativeCode;nativeWin32ErrorPresent=($null-ne$captureNativeCode)
     }
    }
   }
  }
 }
 $complete=($overall-ceq'COMPLETE')
 [pscustomobject]@{
  success=$complete;complete=$complete;result=$overall;stage=$script:P2ProvisioningStage;phase=$Context.state.currentPhase;operation=$Context.state.currentOperation
  primaryFailure=$primaryFailure;telemetryFailure=$telemetryFailure;telemetryPath=$telemetryPath;failureSnapshot=$failureSnapshot
  failureState=if($null-eq$primaryFailure){$null}else{$Context.state.failureStateStatus}
  retryAllowed=$false;automaticCleanupAttempted=$false
  retryInvocations=0;retry='NO';automaticCleanup=$false;automaticRollback=$false
  authorizationConsumed=$Context.state.authorizationConsumed;provisioningAuthorizationConsumed=$Context.state.authorizationConsumed;stageAuthorizationConsumed=$false
  realProvisioningExecuted=(-not$Context.mock-and$Context.state.firstWriteReached)
  probeExecuted=$false;observerExecutions=0;executeInvocations=0;finalizeEvidenceInvocations=0;publishInvocations=0
  phaseHistory=@($Context.state.phaseHistory);state=$Context.state
 }
}

function Invoke-P2FixedRootProvisioningProductionAttempt {
 param()
 Initialize-P2NoFollowPrerequisite
 $Context=New-P2FixedRootProvisioningProductionContext
 Invoke-P2FixedRootProvisioningCore -Context $Context
}
function Invoke-P2FixedRootProvisioningSelfTest {
 Initialize-P2NoFollowPrerequisite
 $checks=[Collections.Generic.List[string]]::new();$ctx=$null
 $convertJsonValue={
 param([string]$Json)
  $convertCommand=Get-Command ConvertFrom-Json
  $wrapped='{"value":'+$Json+'}'
  if($convertCommand.Parameters.ContainsKey('DateKind')){$parsed=ConvertFrom-Json -InputObject $wrapped -DateKind String}else{$parsed=ConvertFrom-Json -InputObject $wrapped}
  [pscustomobject]@{value=$parsed.value}
 }
 foreach($field in @('sourceManifestEntryCount','maximumExecutions')){
  foreach($case in @(
   [pscustomobject]@{name='integer';json='6';accepted=$true},
   [pscustomobject]@{name='string';json='"6"';accepted=$false},
   [pscustomobject]@{name='double';json='6.0';accepted=$false},
   [pscustomobject]@{name='exponent';json='6e0';accepted=$false},
   [pscustomobject]@{name='boolean';json='true';accepted=$false},
   [pscustomobject]@{name='null';json='null';accepted=$false},
   [pscustomobject]@{name='array';json='[6]';accepted=$false},
   [pscustomobject]@{name='object';json='{"value":6}';accepted=$false}
  )){
   $value=(& $convertJsonValue $case.json).value;$rejected=$false
   try{Assert-P2ProvisioningExactInteger $value 6 "P2 strict integer $field $($case.name)"}catch{$rejected=$true}
   if($rejected-ne(-not$case.accepted)){throw "P2 strict integer case failed: $field / $($case.name)"}
   [void]$checks.Add("strict-integer:${field}:$($case.name)")
  }
 }
 foreach($case in @(
  [pscustomobject]@{name='empty';value=@();count=0},
  [pscustomobject]@{name='scalar';value='one';count=1},
  [pscustomobject]@{name='array';value=@('one','two');count=2},
  [pscustomobject]@{name='null';value=$null;count=0}
 )){
  if(@(ConvertTo-P2ProvisioningCollection $case.value).Count-ne$case.count){throw "Provisioning collection normalization failed: $($case.name)"}
  [void]$checks.Add("collection:$($case.name)")
 }

 try{
  $ctx=New-P2ProvisioningTestContext -SkipAuthorization
  [IO.Directory]::CreateDirectory($ctx.authorizationRoot)|Out-Null
  [IO.Directory]::CreateDirectory($ctx.resultRoot)|Out-Null
  Update-P2ProvisioningFailureState $ctx
  if($ctx.state.failureStateStatus-cne'complete'-or-not$ctx.state.authorizationRootInventoryRefreshCompleted-or-not$ctx.state.resultRootInventoryRefreshCompleted-or@($ctx.state.currentInventories.authorizationRoot).Count-ne0-or@($ctx.state.currentInventories.resultRoot).Count-ne0){throw 'Normal empty inventory was not distinguished from enumeration failure.'}
  [void]$checks.Add('authorization-root-empty-inventory-complete');[void]$checks.Add('result-root-empty-inventory-complete')

  Write-P2ProvisioningCreateNewBytes (Join-Path $ctx.authorizationRoot 'authorization-one.txt') ([byte[]]@(1))
  Write-P2ProvisioningCreateNewBytes (Join-Path $ctx.resultRoot 'result-one.txt') ([byte[]]@(1))
  Write-P2ProvisioningCreateNewBytes (Join-Path $ctx.resultRoot 'result-two.txt') ([byte[]]@(2))
  $ctx.state=New-P2ProvisioningState
  Update-P2ProvisioningFailureState $ctx
  if($ctx.state.failureStateStatus-cne'complete'-or@($ctx.state.currentInventories.authorizationRoot).Count-ne1-or[string]$ctx.state.currentInventories.authorizationRoot[0]-cne'authorization-one.txt'){throw 'Authorization-root scalar inventory normalization failed.'}
  if(@($ctx.state.currentInventories.resultRoot).Count-ne2-or@($ctx.state.currentInventories.resultRoot)[0]-cne'result-one.txt'-or@($ctx.state.currentInventories.resultRoot)[1]-cne'result-two.txt'){throw 'Result-root multiple inventory normalization failed.'}
  [void]$checks.Add('authorization-root-one-entry-complete');[void]$checks.Add('result-root-multiple-entries-complete')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 $ctx=$null

 try{
  $ctx=New-P2ProvisioningTestContext
  $success=Invoke-P2ProvisioningTestCore $ctx
  if(-not$success.success-or-not($success.complete-is[bool])-or-not$success.complete-or$success.result-cne'COMPLETE'-or-not$success.state.receiptPublished-or-not$success.state.receiptReadbackCompleted-or-not$success.state.crossCorrelationCompleted-or-not$success.state.completionRecorded){throw ('Valid production-path provisioning did not complete after receipt validation: '+($success|ConvertTo-Json -Depth 12 -Compress))}
  if(-not(Test-P0PathEqual $success.state.firstWritePath $ctx.executionMarkerPath)-or$success.stageAuthorizationConsumed-or$success.probeExecuted){throw 'Production-path one-shot or Stage-T separation failed.'}
  [void]$checks.Add('valid-production-entry-call-graph');[void]$checks.Add('empty-result-root');[void]$checks.Add('execution-marker-is-first-write')
  [void]$checks.Add('approval-production-validator');[void]$checks.Add('receipt-production-validator');[void]$checks.Add('no-stage-t-authorization-consumption')
  if(-not$success.authorizationConsumed-or$success.state.executionMarkerCreateAttempts-ne1){throw 'Successful marker creation did not consume authorization exactly once.'}
  [void]$checks.Add('marker-success-consumes-authorization');[void]$checks.Add('single-marker-create-attempt')

  $authorizationRead=Read-P2ProvisioningAuthorization $ctx $ctx.validationNowUtc
  $reorderedAuthorization=[ordered]@{}
  $authorizationNames=@($authorizationRead.artifact.PSObject.Properties.Name)
  for($index=$authorizationNames.Count-1;$index-ge0;$index--){$name=$authorizationNames[$index];$reorderedAuthorization[$name]=$authorizationRead.artifact.$name}
  $reorderedAuthorization.sourceManifest=[pscustomobject][ordered]@{canonicalSha256=$authorizationRead.artifact.sourceManifest.canonicalSha256;entries=$authorizationRead.artifact.sourceManifest.entries;algorithm=$authorizationRead.artifact.sourceManifest.algorithm;version=$authorizationRead.artifact.sourceManifest.version}
  $fixed=$authorizationRead.artifact.fixedPathIdentities
  $reorderedAuthorization.fixedPathIdentities=[pscustomobject][ordered]@{telemetryPath=$fixed.telemetryPath;executionMarkerPath=$fixed.executionMarkerPath;authorizationArtifactPath=$fixed.authorizationArtifactPath;resultPath=$fixed.resultPath;sentinelPath=$fixed.sentinelPath;receiptPath=$fixed.receiptPath;approvalPath=$fixed.approvalPath;resultRoot=$fixed.resultRoot;authorizationRoot=$fixed.authorizationRoot;evidenceRoot=$fixed.evidenceRoot;runRoot=$fixed.runRoot;parent=$fixed.parent}
  $reorderedHash=Get-P2Sha256Bytes (Get-P2ProvisioningAuthorizationCanonicalBytes ([pscustomobject]$reorderedAuthorization))
  if($reorderedHash-cne$authorizationRead.canonicalSha256){throw 'Authorization canonical hash changed with property insertion order.'}
  [void]$checks.Add('authorization-canonical-property-order-independent')
  $markerStrict=Read-P2ProvisioningStrictJsonFile $ctx.executionMarkerPath 'P2 reprovision test marker'
  $markerRead=[pscustomobject]@{artifact=$markerStrict.artifact;identity=$markerStrict.identity;fileSha256=$markerStrict.fileSha256;canonicalSha256=(Get-P2Sha256Bytes (Get-P2ProvisioningExecutionMarkerCanonicalBytes $markerStrict.artifact))}
  $callerSid=Get-P2ProvisioningExecutingUserSid
  foreach($markerCase in @(
   [pscustomobject]@{name='marker-missing-field';kind='missing';property='callerSid';value=$null},
   [pscustomobject]@{name='marker-extra-field';kind='extra';property='unexpected';value=$true},
   [pscustomobject]@{name='marker-authorization-id-mismatch';kind='value';property='authorizationId';value='stage2-cne-t-reprovision:123e4567-e89b-42d3-a456-426614174000'},
   [pscustomobject]@{name='marker-authorization-file-hash-mismatch';kind='value';property='authorizationFileSha256';value=('0'*64)},
   [pscustomobject]@{name='marker-authorization-canonical-hash-mismatch';kind='value';property='authorizationCanonicalSha256';value=('0'*64)},
   [pscustomobject]@{name='marker-timestamp-mismatch';kind='value';property='authorizedAtUtc';value='2026-08-06T00:00:00.0000000Z'}
  )){
   $badMarker=Copy-P2ProvisioningTestArtifact $markerRead.artifact
   if($markerCase.kind-ceq'missing'){$badMarker.PSObject.Properties.Remove($markerCase.property)}
   elseif($markerCase.kind-ceq'extra'){Add-Member -InputObject $badMarker -MemberType NoteProperty -Name $markerCase.property -Value $markerCase.value}
   else{$badMarker.($markerCase.property)=$markerCase.value}
   $markerFailurePattern=if($markerCase.kind-in@('missing','extra')){'*missing or unknown properties*'}else{'*BLOCKED_REPROVISION*'}
   Assert-P2DiagnosticExpectedFailure {Assert-P2ProvisioningExecutionMarkerArtifact $badMarker $authorizationRead $callerSid} $markerFailurePattern
   [void]$checks.Add($markerCase.name)
  }
  $badMarker=Copy-P2ProvisioningTestArtifact $markerRead.artifact;$badMarker.sourceManifest.canonicalSha256=('0'*64)
  Assert-P2DiagnosticExpectedFailure {Assert-P2ProvisioningExecutionMarkerArtifact $badMarker $authorizationRead $callerSid} '*BLOCKED_REPROVISION*';[void]$checks.Add('marker-manifest-hash-mismatch')

  $runInfo=Get-P2NoFollowInfo $ctx.runRoot $true;$volume=[string]$runInfo.identity.volumeSerialNumber
  $authorizationRootState=Get-P2ProvisioningRootState $ctx.authorizationRoot $volume;$resultRootState=Get-P2ProvisioningRootState $ctx.resultRoot $volume
  $approvalInfo=Get-P2NoFollowInfo $ctx.approvalPath $false;$approvalArtifact=(Read-P2ProvisioningStrictJsonFile $ctx.approvalPath 'P2 reprovision test approval').artifact
  foreach($approvalCase in @(
   [pscustomobject]@{name='approval-authorization-file-hash-mismatch';property='authorizationFileSha256';value=('0'*64)},
   [pscustomobject]@{name='approval-authorization-canonical-hash-mismatch';property='authorizationCanonicalSha256';value=('0'*64)},
   [pscustomobject]@{name='approval-marker-file-hash-mismatch';property='executionMarkerFileSha256';value=('0'*64)},
   [pscustomobject]@{name='approval-marker-canonical-hash-mismatch';property='executionMarkerCanonicalSha256';value=('0'*64)},
   [pscustomobject]@{name='approval-manifest-hash-mismatch';property='sourceManifestCanonicalSha256';value=('0'*64)},
   [pscustomobject]@{name='approval-authorized-timestamp-mismatch';property='authorizedAtUtc';value='2026-08-06T00:00:00.0000000Z'},
   [pscustomobject]@{name='approval-expiry-timestamp-mismatch';property='expiresAtUtc';value='2026-08-06T01:00:00.0000000Z'}
  )){
   $badApproval=Copy-P2ProvisioningTestArtifact $approvalArtifact;$badApproval.($approvalCase.property)=$approvalCase.value
   $badApproval.artifactSha256=Get-P2Sha256Bytes (Get-P2ProvisioningApprovalCanonicalBytes $badApproval)
   Assert-P2DiagnosticExpectedFailure {Assert-P2ProvisioningApprovalArtifact $ctx $badApproval $authorizationRootState $resultRootState $authorizationRead $markerRead} '*BLOCKED_REPROVISION*'
   [void]$checks.Add($approvalCase.name)
  }

  $receiptBytes=[IO.File]::ReadAllBytes($ctx.receiptPath);$receiptArtifact=(Read-P2ProvisioningStrictJsonFile $ctx.receiptPath 'P2 reprovision test receipt').artifact
  foreach($receiptCase in @(
   [pscustomobject]@{name='receipt-authorization-file-hash-mismatch';property='authorizationFileSha256';value=('0'*64)},
   [pscustomobject]@{name='receipt-authorization-canonical-hash-mismatch';property='authorizationCanonicalSha256';value=('0'*64)},
   [pscustomobject]@{name='receipt-marker-file-hash-mismatch';property='executionMarkerFileSha256';value=('0'*64)},
   [pscustomobject]@{name='receipt-marker-canonical-hash-mismatch';property='executionMarkerCanonicalSha256';value=('0'*64)},
   [pscustomobject]@{name='receipt-approval-file-hash-mismatch';property='approvalArtifactSha256';value=('0'*64)},
   [pscustomobject]@{name='receipt-approval-canonical-hash-mismatch';property='approvalArtifactCanonicalSha256';value=('0'*64)},
   [pscustomobject]@{name='receipt-manifest-hash-mismatch';property='sourceManifestCanonicalSha256';value=('0'*64)},
   [pscustomobject]@{name='receipt-authorized-timestamp-mismatch';property='authorizedAtUtc';value='2026-08-06T00:00:00.0000000Z'},
   [pscustomobject]@{name='receipt-expiry-timestamp-mismatch';property='expiresAtUtc';value='2026-08-06T01:00:00.0000000Z'}
  )){
   try{
    $badReceipt=Copy-P2ProvisioningTestArtifact $receiptArtifact;$badReceipt.($receiptCase.property)=$receiptCase.value
    $badReceipt.receiptSha256=Get-P2Sha256Bytes (Get-P2ProvisioningReceiptCanonicalBytes $badReceipt)
    Write-P2ProvisioningReplaceBytes $ctx.receiptPath (ConvertTo-P2ProvisioningJsonBytes $badReceipt)
    Assert-P2DiagnosticExpectedFailure {Assert-P2ProvisioningReceipt $ctx $runInfo $authorizationRootState $resultRootState $approvalInfo $approvalArtifact $authorizationRead $markerRead} '*BLOCKED_REPROVISION*'
    [void]$checks.Add($receiptCase.name)
   }finally{Write-P2ProvisioningReplaceBytes $ctx.receiptPath $receiptBytes}
  }
  $second=Invoke-P2ProvisioningTestCore $ctx
  if($second.result-cne'BLOCKED_PARTIAL_REPROVISIONING'-or$second.state.writeCount-ne0-or[string]$second.primaryFailure.exceptionMessage-notlike'*TARGET_ALREADY_EXISTS*'){throw 'Second provisioning invocation was not refused.'}
  [void]$checks.Add('second-invocation-refused')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 try{
  $ctx=New-P2ProvisioningTestContext -SkipAuthorization
  $result=Invoke-P2ProvisioningTestCore $ctx
  if($result.result-cne'BLOCKED_PARTIAL_REPROVISIONING'-or$result.state.writeCount-ne0-or$result.state.firstWriteReached){throw 'Missing authorization reached a write.'}
  [void]$checks.Add('missing-authorization-write-zero')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 foreach($case in @(
  [pscustomobject]@{name='old-schema';mutate={param($a)$a.schema='palguard.p2.cne-t.provisioning-authorization/1'}},
  [pscustomobject]@{name='old-stage';mutate={param($a)$a.stage='Stage 2-CNE-T-PROVISION-FIX2'}},
  [pscustomobject]@{name='old-operation';mutate={param($a)$a.operation='TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH'}},
  [pscustomobject]@{name='old-authorization-kind';mutate={param($a)$a.authorizationKind='STAGE_2_CNE_T_PROVISION_FIX2_ONE_SHOT'}},
  [pscustomobject]@{name='wrong-run-id';mutate={param($a)$a.runId='bad'}},
  [pscustomobject]@{name='wrong-authorization-id-prefix';mutate={param($a)$a.authorizationId='wrong:123e4567-e89b-42d3-a456-426614174000'}},
  [pscustomobject]@{name='uppercase-authorization-id';mutate={param($a)$a.authorizationId='stage2-cne-t-reprovision:123E4567-E89B-42D3-A456-426614174000'}},
  [pscustomobject]@{name='non-v4-authorization-id';mutate={param($a)$a.authorizationId='stage2-cne-t-reprovision:123e4567-e89b-12d3-a456-426614174000'}},
  [pscustomobject]@{name='authorization-id-braces';mutate={param($a)$a.authorizationId='stage2-cne-t-reprovision:{123e4567-e89b-42d3-a456-426614174000}'}},
  [pscustomobject]@{name='authorization-id-whitespace';mutate={param($a)$a.authorizationId=' stage2-cne-t-reprovision:123e4567-e89b-42d3-a456-426614174000'}},
  [pscustomobject]@{name='authorization-id-suffix';mutate={param($a)$a.authorizationId='stage2-cne-t-reprovision:123e4567-e89b-42d3-a456-426614174000x'}},
  [pscustomobject]@{name='maximum-invocations-not-one';mutate={param($a)$a.maximumInvocations=2}},
  [pscustomobject]@{name='automatic-retry-granted';mutate={param($a)$a.automaticRetryAllowed=$true}},
  [pscustomobject]@{name='manual-retry-granted';mutate={param($a)$a.manualRetryAllowed=$true}},
  [pscustomobject]@{name='automatic-cleanup-granted';mutate={param($a)$a.automaticCleanupAllowed=$true}},
  [pscustomobject]@{name='receipt-only-recovery-granted';mutate={param($a)$a.receiptOnlyRecoveryAllowed=$true}},
  [pscustomobject]@{name='stage-t-probe-granted';mutate={param($a)$a.stageTProbeAllowed=$true}},
  [pscustomobject]@{name='observer-granted';mutate={param($a)$a.observerAllowed=$true}},
  [pscustomobject]@{name='p2-execute-granted';mutate={param($a)$a.p2ExecuteAllowed=$true}},
  [pscustomobject]@{name='finalize-evidence-granted';mutate={param($a)$a.finalizeEvidenceAllowed=$true}},
  [pscustomobject]@{name='destination-publish-granted';mutate={param($a)$a.destinationPublishAllowed=$true}}
  )){
  $ctx=$null
  try{
   $ctx=New-P2ProvisioningTestContext
   Set-P2ProvisioningTestAuthorization $ctx $case.mutate
   $result=Invoke-P2ProvisioningTestCore $ctx
   if($result.result-cne'BLOCKED_PARTIAL_REPROVISIONING'-or$result.state.writeCount-ne0-or$result.state.firstWriteReached){throw "Authorization case reached a write: $($case.name)"}
   [void]$checks.Add($case.name)
  }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 $assertPreMarkerRejection={
  param([object]$TestContext,[string]$CaseName)
  $blocked=Invoke-P2ProvisioningTestCore $TestContext
  if($blocked.success-or$blocked.state.writeCount-ne0-or$blocked.state.authorizationConsumed-or$blocked.state.executionMarkerCreateAttempts-ne0){throw "Pre-marker rejection boundary failed: $CaseName"}
  [void]$checks.Add($CaseName)
 }

 foreach($targetCase in @(
  [pscustomobject]@{name='target-regular-file';kind='file'},
  [pscustomobject]@{name='target-directory';kind='directory'},
  [pscustomobject]@{name='target-leaf-inspection-failure';kind='fault-leaf'},
  [pscustomobject]@{name='target-parent-enumeration-failure';kind='fault-parent'},
  [pscustomobject]@{name='target-file-symlink-existing';kind='file-link-existing'},
  [pscustomobject]@{name='target-file-symlink-dangling';kind='file-link-dangling'},
  [pscustomobject]@{name='target-directory-symlink-existing';kind='directory-link-existing'},
  [pscustomobject]@{name='target-directory-symlink-dangling';kind='directory-link-dangling'},
  [pscustomobject]@{name='target-junction';kind='junction'}
 )){
  $ctx=$null
  try{
   $faults=@{}
   if($targetCase.kind-ceq'fault-leaf'){$faults['targetLeafInspection']=$true}
   if($targetCase.kind-ceq'fault-parent'){$faults['targetParentEnumeration']=$true}
   $ctx=New-P2ProvisioningTestContext $faults;$target=$ctx.executionMarkerPath;$setupError=0
   switch($targetCase.kind){
    'file' {Write-P2ProvisioningCreateNewBytes $target ([byte[]]@(1))}
    'directory' {[IO.Directory]::CreateDirectory($target)|Out-Null}
    'fault-leaf' {Write-P2ProvisioningCreateNewBytes $target ([byte[]]@(1))}
    'fault-parent' {}
    'file-link-existing' {$linkTarget=Join-Path $ctx.workspace 'file-link-target';Write-P2ProvisioningCreateNewBytes $linkTarget ([byte[]]@(1));$setupError=[PalGuard.P1.Native]::CreateLink($target,$linkTarget,$false)}
    'file-link-dangling' {$setupError=[PalGuard.P1.Native]::CreateLink($target,(Join-Path $ctx.workspace 'missing-file-target'),$false)}
    'directory-link-existing' {$linkTarget=Join-Path $ctx.workspace 'directory-link-target';[IO.Directory]::CreateDirectory($linkTarget)|Out-Null;$setupError=[PalGuard.P1.Native]::CreateLink($target,$linkTarget,$true)}
    'directory-link-dangling' {$setupError=[PalGuard.P1.Native]::CreateLink($target,(Join-Path $ctx.workspace 'missing-directory-target'),$true)}
    'junction' {$linkTarget=Join-Path $ctx.workspace 'junction-target';[IO.Directory]::CreateDirectory($linkTarget)|Out-Null;try{[void](New-Item -ItemType Junction -Path $target -Target $linkTarget -ErrorAction Stop)}catch{$setupError=1}}
   }
   if($setupError-ne0){[void]$checks.Add("$($targetCase.name):BLOCKED_SETUP");continue}
   & $assertPreMarkerRejection $ctx $targetCase.name
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 $ctx=$null
 try{
  $ctx=New-P2ProvisioningTestContext;$evidenceTarget=Join-Path $ctx.workspace 'evidence-reparse-target';[IO.Directory]::CreateDirectory($evidenceTarget)|Out-Null
  [IO.Directory]::Delete($ctx.evidenceRoot,$false);$setupError=[PalGuard.P1.Native]::CreateLink($ctx.evidenceRoot,$evidenceTarget,$true)
  if($setupError-ne0){[void]$checks.Add('evidence-root-reparse:BLOCKED_SETUP')}
  else{
   $blocked=Invoke-P2ProvisioningTestCore $ctx
   if($blocked.success-or$blocked.state.writeCount-ne0-or$blocked.state.authorizationConsumed-or$blocked.state.executionMarkerCreateAttempts-ne0){throw 'Evidence-root reparse was not rejected before the marker phase.'}
   [void]$checks.Add('evidence-root-reparse')
  }
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 foreach($schemaCase in @(
  [pscustomobject]@{name='authorization-missing-field';kind='missing'},
  [pscustomobject]@{name='authorization-extra-field';kind='extra'},
  [pscustomobject]@{name='authorization-duplicate-field';kind='duplicate'}
 )){
  $ctx=$null
  try{
   $ctx=New-P2ProvisioningTestContext
   if($schemaCase.kind-ceq'duplicate'){
    $json=Get-Content -LiteralPath $ctx.authorizationArtifactPath -Raw
    $duplicate=([regex]'^\s*\{').Replace($json,'{"schema":"duplicate",',1)
    Write-P2ProvisioningReplaceBytes $ctx.authorizationArtifactPath ([Text.UTF8Encoding]::new($false).GetBytes($duplicate))
   }else{
    $artifact=Copy-P2ProvisioningTestArtifact ((Read-P2ProvisioningStrictJsonFile $ctx.authorizationArtifactPath 'P2 reprovision schema test').artifact)
    if($schemaCase.kind-ceq'missing'){$artifact.PSObject.Properties.Remove('observerAllowed')}
    else{Add-Member -InputObject $artifact -MemberType NoteProperty -Name unexpected -Value $true;$artifact.authorizationCanonicalSha256=Get-P2Sha256Bytes (Get-P2ProvisioningAuthorizationCanonicalBytes $artifact)}
    Write-P2ProvisioningReplaceBytes $ctx.authorizationArtifactPath (ConvertTo-P2ProvisioningJsonBytes $artifact)
   }
   & $assertPreMarkerRejection $ctx $schemaCase.name
  }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 $timestampFormat="yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'"
 foreach($timestampCase in @(
  [pscustomobject]@{name='timestamp-five-minute-future-accepted';authorizedOffset=[TimeSpan]::FromMinutes(5);window=[TimeSpan]::FromHours(1)},
  [pscustomobject]@{name='timestamp-24-hour-window-accepted';authorizedOffset=[TimeSpan]::Zero;window=[TimeSpan]::FromHours(24)}
 )){
  $ctx=$null
  try{
   $ctx=New-P2ProvisioningTestContext;$authorized=$ctx.validationNowUtc.Add($timestampCase.authorizedOffset);$expires=$authorized.Add($timestampCase.window)
   Set-P2ProvisioningTestAuthorization $ctx {param($a)$a.authorizedAtUtc=$authorized.ToString($timestampFormat,[Globalization.CultureInfo]::InvariantCulture);$a.expiresAtUtc=$expires.ToString($timestampFormat,[Globalization.CultureInfo]::InvariantCulture)}
   $accepted=Invoke-P2ProvisioningTestCore $ctx
   if(-not$accepted.success){throw "Valid timestamp case was rejected: $($timestampCase.name) / $($accepted.primaryFailure.exceptionMessage)"}
   [void]$checks.Add($timestampCase.name)
  }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 foreach($timestampCase in @(
  [pscustomobject]@{name='timestamp-more-than-five-minutes-future-rejected';kind='future'},
  [pscustomobject]@{name='timestamp-expired-rejected';kind='expired'},
  [pscustomobject]@{name='timestamp-more-than-24-hours-rejected';kind='long'},
  [pscustomobject]@{name='timestamp-offset-rejected';kind='offset'},
  [pscustomobject]@{name='timestamp-local-rejected';kind='local'},
  [pscustomobject]@{name='timestamp-short-fraction-rejected';kind='short'},
  [pscustomobject]@{name='timestamp-long-fraction-rejected';kind='longFraction'},
  [pscustomobject]@{name='timestamp-lowercase-z-rejected';kind='lowerZ'}
 )){
  $ctx=$null
  try{
   $ctx=New-P2ProvisioningTestContext;$now=[DateTimeOffset]$ctx.validationNowUtc
   $authorized=$now;$expires=$now.AddHours(1)
   switch($timestampCase.kind){
    'future' {$authorized=$now.AddMinutes(5).AddTicks(1);$expires=$authorized.AddHours(1)}
    'expired' {$authorized=$now.AddHours(-2);$expires=$now.AddHours(-1)}
    'long' {$expires=$now.AddHours(24).AddTicks(1)}
   }
   $authorizedText=$authorized.ToString($timestampFormat,[Globalization.CultureInfo]::InvariantCulture);$expiresText=$expires.ToString($timestampFormat,[Globalization.CultureInfo]::InvariantCulture)
   switch($timestampCase.kind){
    'offset' {$authorizedText=$authorized.ToString("yyyy-MM-dd'T'HH:mm:ss.fffffffzzz",[Globalization.CultureInfo]::InvariantCulture)}
    'local' {$authorizedText=$authorized.ToString("yyyy-MM-dd'T'HH:mm:ss.fffffff",[Globalization.CultureInfo]::InvariantCulture)}
    'short' {$authorizedText=$authorizedText-replace'\dZ$','Z'}
    'longFraction' {$authorizedText=$authorizedText.Replace('Z','0Z')}
    'lowerZ' {$authorizedText=$authorizedText.Replace('Z','z')}
   }
   Set-P2ProvisioningTestAuthorization $ctx {param($a)$a.authorizedAtUtc=$authorizedText;$a.expiresAtUtc=$expiresText}
   & $assertPreMarkerRejection $ctx $timestampCase.name
  }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 foreach($manifestCase in @(
  [pscustomobject]@{name='manifest-missing-entry';mutate={param($a)$a.sourceManifest.entries=@($a.sourceManifest.entries|Select-Object -First 5)}},
  [pscustomobject]@{name='manifest-extra-entry';mutate={param($a)$a.sourceManifest.entries=@($a.sourceManifest.entries)+@([pscustomobject][ordered]@{path='extra.ps1';sha256=('0'*64)})}},
  [pscustomobject]@{name='manifest-duplicate-entry';mutate={param($a)$entries=@($a.sourceManifest.entries);$entries[5]=Copy-P2ProvisioningTestArtifact $entries[0];$a.sourceManifest.entries=$entries}},
  [pscustomobject]@{name='manifest-order-violation';mutate={param($a)$entries=@($a.sourceManifest.entries);$first=$entries[0];$entries[0]=$entries[1];$entries[1]=$first;$a.sourceManifest.entries=$entries}},
  [pscustomobject]@{name='manifest-uppercase-hash';mutate={param($a)$a.sourceManifest.entries[0].sha256=$a.sourceManifest.entries[0].sha256.ToUpperInvariant()}},
  [pscustomobject]@{name='manifest-canonical-hash-mismatch';mutate={param($a)$a.sourceManifest.canonicalSha256=('0'*64)}}
 )){
  $ctx=$null
  try{$ctx=New-P2ProvisioningTestContext;Set-P2ProvisioningTestAuthorization $ctx $manifestCase.mutate;& $assertPreMarkerRejection $ctx $manifestCase.name}
  finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 foreach($relativePath in @(Get-P2ProvisioningSourceManifestPaths)){
  $ctx=$null
  try{
   $ctx=New-P2ProvisioningTestContext;$nativeRelative=$relativePath.Replace('/',[IO.Path]::DirectorySeparatorChar)
   [IO.File]::AppendAllText((Join-Path $ctx.sourceRoot $nativeRelative),'mutation',[Text.UTF8Encoding]::new($false))
   & $assertPreMarkerRejection $ctx ('manifest-file-mutation:'+([IO.Path]::GetFileName($relativePath)))
  }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 try{
  $ctx=New-P2ProvisioningTestContext @{executionMarkerCreate=$true}
  $result=Invoke-P2ProvisioningTestCore $ctx
  if($result.result-cne'BLOCKED_PARTIAL_REPROVISIONING_NO_DURABLE_MARKER'-or-not$result.authorizationConsumed-or$result.state.executionMarkerCreateAttempts-ne1-or$result.state.writeCount-ne0-or$result.retryInvocations-ne0-or(Test-Path -LiteralPath $ctx.executionMarkerPath)){throw 'CreateNew failure did not preserve consumed no-durable-marker state.'}
  [void]$checks.Add('marker-create-failure-consumes-authorization');[void]$checks.Add('marker-create-failure-attempt-once');[void]$checks.Add('marker-create-failure-no-retry')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 try{
  $ctx=New-P2ProvisioningTestContext
  Write-P2ProvisioningCreateNewBytes $ctx.executionMarkerPath ([Text.UTF8Encoding]::new($false).GetBytes('existing'))
  $result=Invoke-P2ProvisioningTestCore $ctx
  if($result.state.writeCount-ne0-or[string]$result.primaryFailure.exceptionMessage-notlike'*TARGET_ALREADY_EXISTS*'){throw 'Existing execution marker was not fail-closed.'}
  [void]$checks.Add('existing-execution-marker-refused')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 try{
  $ctx=New-P2ProvisioningTestContext @{executionMarkerWrite=$true}
  $result=Invoke-P2ProvisioningTestCore $ctx;$ctx.faults=@{}
  $retry=Invoke-P2ProvisioningTestCore $ctx
  if(-not$result.provisioningAuthorizationConsumed-or$result.state.executionMarkerValidated-or-not$result.state.firstWriteReached-or$retry.state.writeCount-ne0-or[string]$retry.primaryFailure.exceptionMessage-notlike'*TARGET_ALREADY_EXISTS*'){throw 'Partial execution-marker write did not permanently consume provisioning authorization.'}
  [void]$checks.Add('execution-marker-partial-write-consumes')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 try{
  $ctx=New-P2ProvisioningTestContext
  [IO.Directory]::CreateDirectory($ctx.authorizationRoot)|Out-Null
  $result=Invoke-P2ProvisioningTestCore $ctx
  if($result.state.writeCount-ne0-or[string]$result.primaryFailure.exceptionMessage-notlike'*TARGET_ALREADY_EXISTS*'){throw 'Existing root was not fail-closed.'}
  [void]$checks.Add('existing-root-refused')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 foreach($faultCase in @(
  [pscustomobject]@{name='approval-publish-failure';fault='approvalPublish'},
  [pscustomobject]@{name='approval-readback-failure';fault='approvalReadback'},
  [pscustomobject]@{name='receipt-publish-failure';fault='receiptPublish'},
  [pscustomobject]@{name='receipt-readback-failure';fault='receiptReadback'},
  [pscustomobject]@{name='receipt-correlation-failure';fault='correlation'}
  )){
  $ctx=$null
  try{
   $faults=@{};$faults[$faultCase.fault]=$true;$ctx=New-P2ProvisioningTestContext $faults
   $result=Invoke-P2ProvisioningTestCore $ctx
   if($result.result-cne'BLOCKED_PARTIAL_REPROVISIONING'-or$result.state.completionRecorded-or$result.retryInvocations-ne0-or$result.automaticCleanup-or$result.automaticRollback){throw "Failure boundary was not fail-closed: $($faultCase.name)"}
   if(-not$result.state.executionMarkerCreated){throw "Failure did not preserve one-shot consumption: $($faultCase.name)"}
   [void]$checks.Add($faultCase.name)
   if($faultCase.fault-ceq'approvalPublish'){
    if(-not(Test-Path -LiteralPath $result.state.temporaryPath)){throw 'Approval publish failure automatically cleaned its temporary artifact.'}
    [void]$checks.Add('no-automatic-cleanup')
   }
  }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 try{
  $ctx=New-P2ProvisioningTestContext @{receiptPublish=$true}
  $first=Invoke-P2ProvisioningTestCore $ctx;$ctx.faults=@{}
  $retry=Invoke-P2ProvisioningTestCore $ctx
  if($first.result-cne'BLOCKED_PARTIAL_REPROVISIONING'-or$retry.state.writeCount-ne0-or[string]$retry.primaryFailure.exceptionMessage-notlike'*TARGET_ALREADY_EXISTS*'){throw 'Failure retry was not refused.'}
  $telemetry=Get-Content -LiteralPath $first.telemetryPath -Raw|ConvertFrom-Json
  if(@($telemetry.remainingObjects).Count-lt1-or@($telemetry.temporaryArtifacts).Count-lt1){throw 'Remaining objects were not persisted before telemetry serialization.'}
  [void]$checks.Add('failure-retry-refused');[void]$checks.Add('remaining-objects-persisted')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 $assertSecondaryFailure={
  param([object]$Result,[string]$ExpectedStage,[string]$CaseName)
  if($Result.success-or-not($Result.complete-is[bool])-or$Result.complete-or$Result.result-cne'BLOCKED_PARTIAL_REPROVISIONING'-or$null-eq$Result.primaryFailure-or$null-eq$Result.telemetryFailure){throw "Structured secondary failure result is incomplete: $CaseName"}
  if([string]$Result.primaryFailure.exceptionType-cne'System.IO.IOException'-or[string]$Result.primaryFailure.exceptionMessage-cne'Injected receiptPublish failure.'-or[string]$Result.primaryFailure.exactPhase-cne'RECEIPT_PUBLISH'-or[string]$Result.primaryFailure.exactOperation-cne'atomically publish the validated production provisioning receipt'-or[string]::IsNullOrWhiteSpace([string]$Result.primaryFailure.powershellScriptStackTrace)-or-not$Result.primaryFailure.nativeWin32ErrorPresent-or[int]$Result.primaryFailure.nativeWin32ErrorCode-ne1234){throw "Primary failure changed: $CaseName"}
  if([string]$Result.telemetryFailure.failureStage-cne$ExpectedStage){throw "Secondary failure stage mismatch: $CaseName"}
  if($Result.retryAllowed-or$Result.retryInvocations-ne0-or$Result.automaticCleanupAttempted-or$Result.automaticCleanup-or$Result.state.completionRecorded){throw "Secondary failure escaped the fail-closed result contract: $CaseName"}
 }

 foreach($faultCase in @(
  [pscustomobject]@{name='identity-refresh-failure';fault='identityRefresh';stage='REFRESH';completed='identityRefreshCompleted'},
  [pscustomobject]@{name='authorization-inventory-refresh-failure';fault='authorizationRootInventoryRefresh';stage='REFRESH';completed='authorizationRootInventoryRefreshCompleted'},
  [pscustomobject]@{name='result-inventory-refresh-failure';fault='resultRootInventoryRefresh';stage='REFRESH';completed='resultRootInventoryRefreshCompleted'},
  [pscustomobject]@{name='remaining-object-capture-failure';fault='remainingObjectCapture';stage='REFRESH';completed='remainingObjectCaptureCompleted'},
  [pscustomobject]@{name='temporary-artifact-capture-failure';fault='temporaryArtifactCapture';stage='REFRESH';completed='temporaryArtifactCaptureCompleted'},
  [pscustomobject]@{name='authorization-root-enumeration-failure';fault='authorizationRootEnumeration';stage='REFRESH';completed='authorizationRootInventoryRefreshCompleted'},
  [pscustomobject]@{name='result-root-enumeration-failure';fault='resultRootEnumeration';stage='REFRESH';completed='resultRootInventoryRefreshCompleted'},
  [pscustomobject]@{name='remaining-object-enumeration-failure';fault='remainingObjectEnumeration';stage='REFRESH';completed='remainingObjectCaptureCompleted'},
  [pscustomobject]@{name='temporary-artifact-enumeration-failure';fault='temporaryArtifactEnumeration';stage='REFRESH';completed='temporaryArtifactCaptureCompleted'},
  [pscustomobject]@{name='snapshot-construction-failure';fault='snapshotConstruction';stage='SNAPSHOT';completed=$null}
  )){
  $ctx=$null
  try{
   $faults=@{receiptPublish=$true;nativeErrorCode=1234};$faults[$faultCase.fault]=$true
   $ctx=New-P2ProvisioningTestContext $faults
   $result=Invoke-P2ProvisioningTestCore $ctx
   & $assertSecondaryFailure $result $faultCase.stage $faultCase.name
   if($result.failureState-cne'partial'-or$null-ne$result.failureSnapshot){throw "Partial failure state was not retained: $($faultCase.name)"}
   if($null-ne$faultCase.completed-and$result.state.($faultCase.completed)){throw "Failed refresh step was marked complete: $($faultCase.name)"}
   [void]$checks.Add($faultCase.name)
  }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}
 }

 try{
  $ctx=New-P2ProvisioningTestContext @{receiptPublish=$true;telemetrySerialize=$true;nativeErrorCode=1234}
  $result=Invoke-P2ProvisioningTestCore $ctx
  & $assertSecondaryFailure $result 'SERIALIZE' 'telemetry-serialization-failure'
  if($result.failureState-cne'complete'-or$null-eq$result.failureSnapshot){throw 'Telemetry serialization failure lost the complete failure snapshot.'}
  [void]$checks.Add('telemetry-serialization-failure-separated')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 try{
  $ctx=New-P2ProvisioningTestContext @{receiptPublish=$true;telemetryWrite=$true;nativeErrorCode=1234}
  $result=Invoke-P2ProvisioningTestCore $ctx
  & $assertSecondaryFailure $result 'WRITE' 'telemetry-write-failure'
  if($result.failureState-cne'complete'-or$null-eq$result.failureSnapshot){throw 'Telemetry write failure lost the complete failure snapshot.'}
  [void]$checks.Add('telemetry-write-failure-separated');[void]$checks.Add('primary-error-preserved')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 try{
  $ctx=New-P2ProvisioningTestContext @{receiptPublish=$true;identityRefresh=$true;telemetryFailureCapture=$true;nativeErrorCode=1234}
  $result=Invoke-P2ProvisioningTestCore $ctx
  & $assertSecondaryFailure $result 'REFRESH' 'combined-secondary-failure'
  if($null-eq$result.telemetryFailure.captureFailure-or[string]$result.telemetryFailure.exceptionMessage-notlike'*identity refresh*'-or[string]$result.telemetryFailure.captureFailure.exceptionMessage-notlike'*telemetry-failure capture*'){throw 'Combined secondary failure did not retain the best available failure details.'}
  [void]$checks.Add('combined-secondary-failure-preserved')
 }finally{if($null-ne$ctx){Remove-P2ProvisioningTestContext $ctx}}

 [pscustomobject]@{
  mode='ProvisioningSelfTest';stage=$script:P2ProvisioningStage;success=$true;readOnlyProduction=$true
  productionEntry='FixedRootProvisioning';productionCallGraphValidated=$true;repositoryExternalMock=$true
  powershellCompatibility=@('5.1','7');checks=@($checks);checkCount=$checks.Count
  realProvisioningExecuted=$false;authorizationRootCreated=$false;resultRootCreated=$false
  approvalArtifactCreated=$false;provisioningReceiptCreated=$false;probeExecuted=$false;sentinelCreated=$false
  stageAuthorizationConsumed=$false;observerExecutions=0;executeInvocations=0;finalizeEvidenceInvocations=0
  publishInvocations=0;targetEvidenceModified='NONE';realEnvironmentWrites='NONE'
 }
}
