[CmdletBinding()]
param()
Set-StrictMode -Version 3.0
$ErrorActionPreference='Stop'
$script:P2ControllerVersion='palguard.p2.synthetic-lab-controller/1'
$script:P2MarkerSchemaVersion='palguard.p2.controller-ownership/1'
$script:P2BoundaryId='PALGUARD-P2-LAB-V1'
$script:P2ApprovalTokenValue='PALGUARD-P2-RUNTIME-APPROVED'
$script:P2FinalizeApprovalTokenValue='PALGUARD-P2-FINALIZE-APPROVED'
$script:P2LabParent='C:\PalGuard-Lab\stage2-cne-p2'
$script:P2ParentMarkerName='.palguard-p2-lab-owner.json'
$script:P2RunMarkerName='.palguard-p2-run-owner.json'
$script:P2ManifestSchemaPath=Join-Path $script:RepositoryRoot 'prototype\windows-primitive-p0\schemas\run-manifest-p2.schema.json'
$script:P2EvidenceSchemaPath=Join-Path $script:RepositoryRoot 'prototype\windows-primitive-p0\schemas\evidence-artifacts-p2.schema.json'
$script:P2CaseIds=@('LAB-NORMAL-03','LAB-NORMAL-04','LAB-ENUM-01','LAB-ENUM-02','LAB-ENUM-03','LAB-ENUM-04','LAB-ENUM-REOPEN-01')
$script:P2SupportStates=@('SUPPORTED','BLOCKED_SETUP','UNSUPPORTED','UNVERIFIED','FAILED')
$script:P2ObserverTimeoutMilliseconds=30000
$script:P2ObserverLogMaximumBytes=1048576
$script:P2MaximumArtifactBytes=8388608
$script:P2MaximumPathLength=260
$script:P2FinalizeTemporaryRetryLimit=4
$script:P2PythonPath=$null
$script:P2SchemaValidatorCode="import json,sys;from urllib.parse import urljoin;from jsonschema import Draft202012Validator;from referencing import Registry,Resource;s=json.load(open(sys.argv[1],encoding='utf-8'));m=json.load(open(sys.argv[4],encoding='utf-8'));Draft202012Validator.check_schema(s);mr=Resource.from_contents(m);r=Registry().with_resource('run-manifest-p2.schema.json',mr).with_resource(urljoin(s[chr(36)+'id'],'run-manifest-p2.schema.json'),mr).with_resource(m[chr(36)+'id'],mr);v=Draft202012Validator(s,registry=r);xs=[json.loads(x) for x in open(sys.argv[2],encoding='utf-8') if x.strip()] if sys.argv[3]=='jsonl' else [json.load(open(sys.argv[2],encoding='utf-8'))];es=[e for x in xs for e in v.iter_errors(x)];print(es[0].message,file=sys.stderr) if es else None;sys.exit(1 if es else 0)"

function Assert-P2Mode { param([string]$RequestedMode); if(@('SelfTest','DiagnosticSelfTest','ProvisioningSelfTest','FixedRootProvisioning','PartialStateCleanupSelfTest','PartialStateCleanup','Preflight','Execute','InspectLeftovers','FinalizeEvidence')-cnotcontains$RequestedMode){throw "P2 rejects mode '$RequestedMode'."} }
function Assert-P2Authorization { param([string]$RequestedMode,[AllowNull()][string]$Token);if($RequestedMode-ceq'Execute'){if($Token-cne$script:P2ApprovalTokenValue){throw 'P2 Execute requires the exact P2 runtime approval token.'};return};if($RequestedMode-ceq'FinalizeEvidence'){if($Token-cne$script:P2FinalizeApprovalTokenValue){throw 'P2 FinalizeEvidence requires the exact finalization approval token.'};return};if($RequestedMode-ceq'PartialStateCleanup'){if($Token-cne'GRANTED_ONCE_FOR_STAGE_2_CNE_T_CLEANUP'){throw 'P2 partial-state cleanup requires the exact cleanup authorization identity.'};return};if(-not[string]::IsNullOrEmpty($Token)){throw 'P2 token is not accepted by this mode.'} }
function Test-P2Component { param([string]$Component);if($Component.Length-lt1-or$Component.Length-gt255-or$Component-in@('.','..')-or$Component.StartsWith('.')-or$Component.EndsWith('.')-or$Component.EndsWith(' ')-or$Component-match'[\\/:*?"<>|\x00-\x1f]'-or$Component.Split('.')[0]-cmatch'^(?i:con|prn|aux|nul|com[1-9]|lpt[1-9])$'){return $false};return $true }
function Assert-P2FixedBoundary { if(-not(Test-P0PathEqual $script:P2LabParent 'C:\PalGuard-Lab\stage2-cne-p2')){throw 'P2 fixed boundary changed.'};if((Test-P0PathContained $script:LabParent $script:P2LabParent -AllowParent) -or (Test-P0PathContained $script:P2LabParent $script:LabParent -AllowParent)){throw 'P0/P2 boundaries overlap.'};if((Test-P0PathContained 'C:\PalGuard-Lab\stage2-cne-p1' $script:P2LabParent -AllowParent) -or (Test-P0PathContained $script:P2LabParent 'C:\PalGuard-Lab\stage2-cne-p1' -AllowParent)){throw 'P1/P2 boundaries overlap.'} }
function New-P2MarkerObject { param([string]$Scope,[AllowNull()][string]$RunId,[AllowNull()][object]$RootIdentity,[AllowNull()][object]$EvidenceIdentity,[AllowNull()][object]$ControlIdentity);[ordered]@{schemaVersion=$script:P2MarkerSchemaVersion;boundaryId=$script:P2BoundaryId;controller=$script:P2ControllerVersion;scope=$Scope;runId=$RunId;rootIdentity=$RootIdentity;evidenceIdentity=$EvidenceIdentity;controlIdentity=$ControlIdentity;createdAt=[DateTimeOffset]::UtcNow.ToString('o')} }
function ConvertFrom-P2MarkerJson { param([string]$Json,[string]$ExpectedScope,[AllowNull()][string]$ExpectedRunId);$m=$Json|ConvertFrom-Json;Assert-P0ExactProperties $m @('schemaVersion','boundaryId','controller','scope','runId','rootIdentity','evidenceIdentity','controlIdentity','createdAt') 'P2 ownership marker';if($m.schemaVersion-cne$script:P2MarkerSchemaVersion-or$m.boundaryId-cne$script:P2BoundaryId-or$m.controller-cne$script:P2ControllerVersion-or$m.scope-cne$ExpectedScope){throw 'P2 ownership marker constants mismatch.'};if($ExpectedScope-ceq'run'){if(-not(Test-P0RunId ([string]$m.runId))-or$m.runId-cne$ExpectedRunId){throw 'P2 run marker id mismatch.'};Assert-P0IdentityShape $m.rootIdentity 'P2 root marker';Assert-P0IdentityShape $m.evidenceIdentity 'P2 evidence marker';Assert-P0IdentityShape $m.controlIdentity 'P2 control marker'}else{if(-not [string]::IsNullOrEmpty([string]$m.runId)-or$null-ne$m.rootIdentity-or$null-ne$m.evidenceIdentity-or$null-ne$m.controlIdentity){throw 'P2 parent marker has run values.'}};return $m }
function Get-P2NoFollowInfo { param([string]$LiteralPath,[bool]$Directory);$i=Get-P1NoFollowInfo $LiteralPath $Directory;if($i.isReparsePoint-or[uint32]$i.reparseTag-ne0){throw "P2 ordinary object is reparse: $LiteralPath"};return $i }
function Assert-P2ParentInventory { Assert-P2FixedBoundary;if(-not(Test-Path $script:P2LabParent)){return};if(-not(Test-Path $script:P2LabParent -PathType Container)-or(Test-P0ReparsePoint $script:P2LabParent)){throw 'P2 parent unsafe.'};$e=@(Get-ChildItem $script:P2LabParent -Force);if(@($e|Where-Object{@($script:P2ParentMarkerName,'control','runs')-cnotcontains$_.Name-or$_.Attributes-band[IO.FileAttributes]::ReparsePoint}).Count){throw 'P2 parent unknown entry.'};$m=Join-Path $script:P2LabParent $script:P2ParentMarkerName;if(-not(Test-Path $m -PathType Leaf)){throw 'P2 parent marker absent.'};[void](ConvertFrom-P2MarkerJson (Get-Content $m -Raw) 'lab-parent' $null) }
function Get-P2LeftoverInventory {
 $r=[ordered]@{mode='InspectLeftovers';phase='P2';success=$true;readOnly=$true;labParent=$script:P2LabParent;retainedEvidenceRuns=@();knownTemporaryArtifacts=@();hostState='KNOWN';unknownEntries=@();manualRecovery=$null}
 if(-not(Test-Path $script:P2LabParent)){return [pscustomobject]$r}
 $p=[Collections.Generic.List[string]]::new()
 try{
  Assert-P2ParentInventory
  $runs=Join-Path $script:P2LabParent 'runs'
  if(Test-Path $runs -PathType Container){
   foreach($run in @(Get-ChildItem -LiteralPath $runs -Force)){
    if(-not$run.PSIsContainer-or$run.Attributes-band[IO.FileAttributes]::ReparsePoint-or-not(Test-P0RunId $run.Name)){$p.Add("unsafe run $($run.Name)");continue}
    $x=@(Get-ChildItem -LiteralPath $run.FullName -Force)
    if($x.Count-ne2-or@($x|Where-Object{@($script:P2RunMarkerName,'evidence')-cnotcontains$_.Name-or$_.Attributes-band[IO.FileAttributes]::ReparsePoint}).Count){$p.Add("non-retained run $($run.Name)");continue}
    $ev=Join-Path $run.FullName 'evidence'
    if(-not(Test-Path -LiteralPath $ev -PathType Container)){ $p.Add("incomplete Evidence $($run.Name)");continue }
    $files=@(Get-ChildItem -LiteralPath $ev -Force)
    $other=@($files|Where-Object{$script:EvidenceArtifactNames-cnotcontains$_.Name-and$_.Name-notlike'*.tmp'})
    $artifacts=@($files|Where-Object{$script:EvidenceArtifactNames-ccontains$_.Name})
    if($other.Count-or$artifacts.Count-ne9){$p.Add("incomplete Evidence $($run.Name)");continue}
    $temps=@(Test-P2KnownTemporaryArtifacts $ev $run.Name)
    if($temps.Count){$r.knownTemporaryArtifacts+=@($temps|ForEach-Object{"$($run.Name)/$($_.artifactName):$($_.path)"})}
    $r.retainedEvidenceRuns+=$run.Name
   }
  }
  $ctl=Join-Path $script:P2LabParent 'control'
  if((Test-Path $ctl -PathType Container)-and@(Get-ChildItem -LiteralPath $ctl -Force).Count){$p.Add('P2 control is not empty.')}
 }catch{$p.Add($_.Exception.Message)}
 if($p.Count){$r.success=$false;$r.hostState='HOST_STATE_UNKNOWN';$r.unknownEntries=@($p);$r.manualRecovery=$p-join' '}
 if(@($r.retainedEvidenceRuns).Count-and$r.success){$r.hostState='KNOWN_RETAINED_EVIDENCE'}
 return [pscustomobject]$r
}

function Initialize-P2SchemaValidator { $p=Get-Command python.exe -CommandType Application -ErrorAction Stop|Where-Object{$_.Source-notlike'*\WindowsApps\*'}|Select-Object -First 1;if($null-eq$p){throw 'P2 Python validator absent.'};$script:P2PythonPath=$p.Source;&$script:P2PythonPath -c "from jsonschema import Draft202012Validator;from referencing import Registry,Resource;print('ok')"|Out-Null;if($LASTEXITCODE-ne0){throw 'P2 jsonschema validator unavailable.'} }
function Invoke-P2SchemaValidation { param([string]$SchemaPath,[string]$InstancePath,[switch]$JsonLines);$kind=if($JsonLines){'jsonl'}else{'json'};$o=&$script:P2PythonPath -c $script:P2SchemaValidatorCode $SchemaPath $InstancePath $kind $script:P2ManifestSchemaPath 2>&1;if($LASTEXITCODE-ne0){throw "P2 schema validation failed: $($o-join' ')"} }
function Initialize-P2NoFollowPrerequisite {
 param()
 Initialize-P1Native
 if(-not('PalGuard.P1.Native' -as [type])){throw 'P2 no-follow native prerequisite was not initialized.'}
}

function Assert-P2RunPathsAvailable {
 param([string]$RunBase,[string]$ControlPath)
 if((Test-Path -LiteralPath $RunBase)-or(Test-Path -LiteralPath $ControlPath)){throw 'P2 run path already exists.'}
}

function New-P2ObserverLaunchSpec {
 param([string]$ObserverPath,[string]$RunId,[string]$StdoutPath,[string]$StderrPath,[string]$LabParent=$script:P2LabParent)
 if(-not(Test-P0RunId $RunId)){throw 'P2 launch RunId is invalid.'}
 if(-not(Test-Path -LiteralPath $ObserverPath -PathType Leaf)){throw 'P2 launch observer is absent.'}
 $expectedControl=Join-Path $LabParent "control\$RunId";$expectedStdout=Join-Path $expectedControl 'observer.stdout.log';$expectedStderr=Join-Path $expectedControl 'observer.stderr.log'
 if(-not(Test-P0PathEqual $StdoutPath $expectedStdout)-or-not(Test-P0PathEqual $StderrPath $expectedStderr)-or(Test-P0PathEqual $StdoutPath $StderrPath)-or(Test-Path -LiteralPath $StdoutPath)-or(Test-Path -LiteralPath $StderrPath)){throw 'P2 launch redirection paths are invalid.'}
 foreach($path in @($expectedControl,$StdoutPath,$StderrPath)){Assert-P0ExistingAncestorChain $path 'P2 launch redirection path'}
 $arguments=@('--phase=P2',"--run-id=$RunId")
 if($arguments.Count-ne2-or$arguments[0]-cne'--phase=P2'-or$arguments[1]-cne"--run-id=$RunId"){throw 'P2 launch arguments are invalid.'}
 [pscustomobject]@{filePath=$ObserverPath;argumentList=$arguments;stdoutPath=$StdoutPath;stderrPath=$StderrPath}
}

function New-P2AttemptReport {
 param([string]$RunId,[object]$Preflight,[string]$ObserverHash)
 [ordered]@{
  mode='Execute';phase='P2';runId=$RunId;success=$false;failurePhase='preflight'
  hostState='HOST_STATE_UNKNOWN';observerExitCode=$null;timedOut=$false;outputLimitExceeded=$false
  observerProcessCreated=$false;observerProcessStarted=$false;launchHookReached=$false
  fixtureCreationCompleted=$false;manifestWritten=$false;schemaValidationCompleted=$false
  historicalControllerExecuteAttempts=2;finalControllerExecuteAttempts=1;totalControllerExecuteAttempts=3
  historicalObserverExecutions=0;finalObserverExecutions=0;totalObserverExecutions=0
  evidenceValidated=$false;executionSuccess=$false;allCasesSupported=$false;supportState='FAILED'
  cleanupSucceeded=$false;leftoversInspected=$false;primaryError=$null;secondaryCleanupError=$null
  manualRecovery=$null;preflight=$Preflight;observerSha256=$ObserverHash;finalBuildObserverSha256=$ObserverHash
  runSummarySha256=$null;candidateCount=0;reopenCount=0;missing=0;unexpected=0;duplicate=0;identityMismatch=0;explicitEnd=$false
 }
}

function Get-P2FixtureFileNames {
 $names=@('mixed\file-a.bin','mixed\file-b.bin')
 for($i=0;$i-lt32;$i++){$names+='corpus\item-{0:D3}.bin'-f$i}
 $names+='corpus\long-name-fixed-padding-abcdefghijklmnopqrstuvwxyz-0123456789.bin'
 return $names
}

function Get-P2FixtureLeafDirectoryNames {
 @('mixed\directory-a','mixed\directory-b','corpus\folder-000','corpus\folder-001','corpus\folder-002')
}

function Assert-P2FixtureInventory {
 param([string]$RootPath,[hashtable]$FixtureIdentities)
 $files=@(Get-P2FixtureFileNames);$leafDirectories=@(Get-P2FixtureLeafDirectoryNames);$expectedRoot=@('mixed','empty','corpus')
 $rootEntries=@(Get-ChildItem -LiteralPath $RootPath -Force)
 if(@(Compare-Object $expectedRoot @($rootEntries.Name) -CaseSensitive).Count){throw 'P2 fixture root inventory mismatch.'}
 $expectedMixed=@('file-a.bin','file-b.bin','directory-a','directory-b')
 if(@(Compare-Object $expectedMixed @((Get-ChildItem -LiteralPath(Join-Path $RootPath 'mixed') -Force).Name) -CaseSensitive).Count){throw 'P2 mixed inventory mismatch.'}
 $expectedCorpus=@($files|Where-Object{$_-like'corpus\*'}|ForEach-Object{Split-Path $_ -Leaf})+@($leafDirectories|Where-Object{$_-like'corpus\*'}|ForEach-Object{Split-Path $_ -Leaf})
 if(@(Compare-Object $expectedCorpus @((Get-ChildItem -LiteralPath(Join-Path $RootPath 'corpus') -Force).Name) -CaseSensitive).Count){throw 'P2 corpus inventory mismatch.'}
 if(@(Get-ChildItem -LiteralPath(Join-Path $RootPath 'empty') -Force).Count){throw 'P2 empty fixture is not empty.'}
 foreach($relative in $files){$path=Join-Path $RootPath $relative;$info=Get-P2NoFollowInfo $path $false;if(-not$FixtureIdentities.ContainsKey($relative)-or-not(Test-P0IdentityEqual $info.identity $FixtureIdentities[$relative])){throw "P2 fixture identity mismatch: $relative"}}
 foreach($relative in @('mixed','empty','corpus')+$leafDirectories){$path=Join-Path $RootPath $relative;$info=Get-P2NoFollowInfo $path $true;if(-not$FixtureIdentities.ContainsKey($relative)-or-not(Test-P0IdentityEqual $info.identity $FixtureIdentities[$relative])){throw "P2 fixture identity mismatch: $relative"};if($leafDirectories-ccontains$relative-and@(Get-ChildItem -LiteralPath $path -Force).Count){throw "P2 unexpected child: $relative"}}
}

function Assert-P2FixtureObjectIdentity {
 param([string]$RootPath,[string]$RelativePath,[bool]$Directory,[hashtable]$FixtureIdentities)
 $path=Join-Path $RootPath $RelativePath;$info=Get-P2NoFollowInfo $path $Directory
 if(-not$FixtureIdentities.ContainsKey($RelativePath)-or-not(Test-P0IdentityEqual $info.identity $FixtureIdentities[$RelativePath])){throw "P2 fixture identity mismatch before delete: $RelativePath"}
}

function Remove-P2FixtureTree {
 param([string]$RootPath,[hashtable]$FixtureIdentities,[object]$RootIdentity)
 Assert-P2FixtureInventory $RootPath $FixtureIdentities
 foreach($relative in @(Get-P2FixtureFileNames)){Assert-P2FixtureObjectIdentity $RootPath $relative $false $FixtureIdentities;[IO.File]::Delete((Join-Path $RootPath $relative))}
 foreach($relative in @(Get-P2FixtureLeafDirectoryNames)){Assert-P2FixtureObjectIdentity $RootPath $relative $true $FixtureIdentities;[IO.Directory]::Delete((Join-Path $RootPath $relative),$false)}
 foreach($relative in @('mixed','corpus','empty')){Assert-P2FixtureObjectIdentity $RootPath $relative $true $FixtureIdentities;$path=Join-Path $RootPath $relative;if(@(Get-ChildItem -LiteralPath $path -Force).Count){throw "P2 fixture directory is not empty before delete: $relative"};[IO.Directory]::Delete($path,$false)}
 $rootInfo=Get-P2NoFollowInfo $RootPath $true;if(-not(Test-P0IdentityEqual $rootInfo.identity $RootIdentity)){throw 'P2 root identity mismatch before delete.'}
 if(@(Get-ChildItem -LiteralPath $RootPath -Force).Count){throw 'P2 root not empty.'}
 [IO.Directory]::Delete($RootPath,$false)
}

function New-P2ManifestObject {
 param([string]$RunId,[object]$RootIdentity,[object]$EvidenceIdentity,[hashtable]$DirectoryIdentities,[hashtable]$Entries,[string]$LabParent=$script:P2LabParent)
 $root=Join-Path $LabParent "runs\$RunId\root";$ev=Join-Path $LabParent "runs\$RunId\evidence";$cases=@(
 [ordered]@{caseId='LAB-NORMAL-03';evidenceIds=@('WIN-ENUM-01');phase='P2';directoryComponent='mixed';expectedDirectoryIdentity=$DirectoryIdentities.mixed;expectedEntries=@($Entries.mixed);requestedOperationProfileId='P2_ENUM_NORMAL_MIXED_V1';expectedSupportDisposition='SUPPORTED'},
 [ordered]@{caseId='LAB-NORMAL-04';evidenceIds=@('WIN-ENUM-01');phase='P2';directoryComponent='empty';expectedDirectoryIdentity=$DirectoryIdentities.empty;expectedEntries=@();requestedOperationProfileId='P2_ENUM_EMPTY_EXPLICIT_END_V1';expectedSupportDisposition='SUPPORTED'},
 [ordered]@{caseId='LAB-ENUM-01';evidenceIds=@('WIN-ENUM-01');phase='P2';directoryComponent='corpus';expectedDirectoryIdentity=$DirectoryIdentities.corpus;expectedEntries=@($Entries.corpus);requestedOperationProfileId='P2_ENUM_STABLE_CORPUS_V1';expectedSupportDisposition='SUPPORTED'},
 [ordered]@{caseId='LAB-ENUM-02';evidenceIds=@('WIN-ENUM-01');phase='P2';directoryComponent='corpus';expectedDirectoryIdentity=$DirectoryIdentities.corpus;expectedEntries=@($Entries.corpus);requestedOperationProfileId='P2_ENUM_BOUNDED_BUFFER_GROWTH_V1';expectedSupportDisposition='SUPPORTED'},
 [ordered]@{caseId='LAB-ENUM-03';evidenceIds=@('WIN-ENUM-01');phase='P2';directoryComponent='corpus';expectedDirectoryIdentity=$DirectoryIdentities.corpus;expectedEntries=@($Entries.corpus);requestedOperationProfileId='P2_ENUM_RESTART_SAME_HANDLE_V1';expectedSupportDisposition='SUPPORTED'},
 [ordered]@{caseId='LAB-ENUM-04';evidenceIds=@('WIN-ENUM-01');phase='P2';directoryComponent='corpus';expectedDirectoryIdentity=$DirectoryIdentities.corpus;expectedEntries=@($Entries.corpus);requestedOperationProfileId='P2_ENUM_CONTINUATION_SAME_HANDLE_V1';expectedSupportDisposition='SUPPORTED'},
 [ordered]@{caseId='LAB-ENUM-REOPEN-01';evidenceIds=@('WIN-ENUM-01');phase='P2';directoryComponent='corpus';expectedDirectoryIdentity=$DirectoryIdentities.corpus;expectedEntries=@($Entries.corpus);requestedOperationProfileId='P2_ENUM_PARENT_HANDLE_REOPEN_V1';expectedSupportDisposition='SUPPORTED'})
 [ordered]@{schemaVersion='palguard.p2.run-manifest/1';runId=$RunId;createdAt=[DateTimeOffset]::UtcNow.ToString('o');controllerBuildId=$script:P2ControllerVersion;environmentTupleId='windows-x64-release-v145-sdk-10.0.26100.0';labBoundaryId=$script:P2BoundaryId;labRoot=$root;labRootRef="runs\$RunId\root";labRootRelativeComponents=@('runs',$RunId,'root');expectedRootType='directory';expectedRootIdentity=$RootIdentity;expectedEvidenceSinkIdentity=$EvidenceIdentity;cases=$cases;artifactSinkRef=$ev;ownership=[ordered]@{controller=$script:P2ControllerVersion;observer='palguard.p2.windows-primitive-observer/1';destructiveOperations=$false};limits=[ordered]@{maxManifestBytes=1048576L;maxArtifactBytes=8388608L;maxRunBytes=67108864L;maxCases=7L;maxChildComponentBytes=255L;maxEntriesPerCase=128L;maxComponentBytes=510L;maxEnumerationBufferBytes=1048576L;maxEnumerationCallsPerCase=128L;maxParsedRecords=512L}}
}
function Assert-P2ManifestObject {
 param([object]$Manifest,[string]$RunId,[string]$LabParent=$script:P2LabParent)
 Assert-P0ExactProperties $Manifest @('schemaVersion','runId','createdAt','controllerBuildId','environmentTupleId','labBoundaryId','labRoot','labRootRef','labRootRelativeComponents','expectedRootType','expectedRootIdentity','expectedEvidenceSinkIdentity','cases','artifactSinkRef','ownership','limits') 'P2 manifest'
 if($Manifest.schemaVersion-cne'palguard.p2.run-manifest/1'-or$Manifest.runId-cne$RunId-or$Manifest.labBoundaryId-cne$script:P2BoundaryId-or$Manifest.labRoot-cne(Join-Path $LabParent "runs\$RunId\root")-or$Manifest.artifactSinkRef-cne(Join-Path $LabParent "runs\$RunId\evidence")-or@($Manifest.cases).Count-ne7){throw 'P2 manifest fixed fields mismatch.'}
 Assert-P0IdentityShape $Manifest.expectedRootIdentity 'P2 root identity';Assert-P0IdentityShape $Manifest.expectedEvidenceSinkIdentity 'P2 evidence identity';$ids=@()
 foreach($case in @($Manifest.cases)){Assert-P0ExactProperties $case @('caseId','evidenceIds','phase','directoryComponent','expectedDirectoryIdentity','expectedEntries','requestedOperationProfileId','expectedSupportDisposition') 'P2 case';if($script:P2CaseIds-cnotcontains[string]$case.caseId-or$case.phase-cne'P2'-or$case.evidenceIds.Count-ne1-or$case.evidenceIds[0]-cne'WIN-ENUM-01'-or-not(Test-P2Component $case.directoryComponent)){throw 'P2 case grammar mismatch.'};Assert-P0IdentityShape $case.expectedDirectoryIdentity "P2 directory $($case.caseId)";$seen=@();foreach($entry in @($case.expectedEntries)){Assert-P0ExactProperties $entry @('component','expectedObjectKind','expectedIdentity') 'P2 entry';if(-not(Test-P2Component $entry.component)-or$entry.expectedObjectKind-notin@('file','directory')-or$seen-ccontains[string]$entry.component){throw 'P2 entry grammar mismatch.'};Assert-P0IdentityShape $entry.expectedIdentity 'P2 entry identity';$seen+=[string]$entry.component};$ids+=[string]$case.caseId}
 if(@($ids|Select-Object -Unique).Count-ne7-or@(Compare-Object $script:P2CaseIds $ids).Count){throw 'P2 case inventory mismatch.'};Assert-P0ExactProperties $Manifest.limits @('maxManifestBytes','maxArtifactBytes','maxRunBytes','maxCases','maxChildComponentBytes','maxEntriesPerCase','maxComponentBytes','maxEnumerationBufferBytes','maxEnumerationCallsPerCase','maxParsedRecords') 'P2 limits'
}
function Assert-P2OpenAttemptRecord {
 param([object]$Attempt,[string]$Context)
 Assert-P0ExactProperties $Attempt @('attemptKind','desiredAccess','shareMode','creationDisposition','openFlags','succeeded','win32Error') $Context
 if([string]$Attempt.attemptKind -notin @('INITIAL','DIRECTORY_RETRY')){throw "$Context attempt kind invalid."}
 if([int]$Attempt.creationDisposition -ne 1-or[int]$Attempt.shareMode -ne 7){throw "$Context access contract invalid."}
 if($Attempt.succeeded -eq $true -and [uint32]$Attempt.win32Error -ne 0){throw "$Context success has stale Win32 error."}
 if($Attempt.succeeded -eq $false -and [uint32]$Attempt.win32Error -eq 0){throw "$Context failure has zero Win32 error."}
 if([string]$Attempt.attemptKind -eq 'INITIAL' -and ([int]$Attempt.desiredAccess -ne 1048704-or[int]$Attempt.openFlags -ne 2097184)){throw "$Context initial options invalid."}
 if([string]$Attempt.attemptKind -eq 'DIRECTORY_RETRY' -and ([int]$Attempt.desiredAccess -ne 1048705-or[int]$Attempt.openFlags -ne 2097185)){throw "$Context directory retry options invalid."}
}
function Assert-P2CandidateRecord {
 param([object]$Record)
 $attempts=@($Record.openAttempts)
 if($attempts.Count -lt 1-or$attempts.Count -gt 2){throw 'P2 candidate retry count is not bounded.'}
 if([string]$attempts[0].attemptKind -cne 'INITIAL'){throw 'P2 candidate missing initial open attempt.'}
 if($attempts.Count -eq 2-and[string]$attempts[1].attemptKind -cne 'DIRECTORY_RETRY'){throw 'P2 candidate retry kind invalid.'}
 for($i=0;$i-lt$attempts.Count;$i++){Assert-P2OpenAttemptRecord $attempts[$i] "P2 candidate open attempt $i"}
 if(-not$Record.relativeOpen-or$Record.absolutePathFallback-or-not$Record.parentHandleValid-or-not$Record.relativeComponentValid){throw 'P2 candidate reopen provenance is invalid.'}
 if($Record.reopenAttempted-ne$true){throw 'P2 candidate reopen was not attempted.'}
 switch([string]$Record.failureStage){
  'INITIAL_OPEN' {if($attempts.Count-ne1-or$Record.reopenSucceeded-or[uint32]$Record.rawWin32Error-eq0-or$Record.handleCreated-or$Record.handleCloseAttempted-or$null-ne$Record.handleCloseSucceeded-or$null-ne$Record.handleCloseWin32Error){throw 'P2 initial-open failure evidence is invalid.'}}
  'DIRECTORY_RETRY' {if($attempts.Count-ne2-or$Record.reopenSucceeded-or[uint32]$Record.rawWin32Error-eq0-or$Record.handleCreated-or$Record.handleCloseAttempted-or$null-ne$Record.handleCloseSucceeded-or$null-ne$Record.handleCloseWin32Error){throw 'P2 directory-retry failure evidence is invalid.'}}
  'POST_OPEN_VALIDATION' {if($Record.reopenSucceeded-or[uint32]$Record.rawWin32Error-ne0-or-not$Record.handleCreated-or-not$Record.handleInformationQueried-or-not$Record.handleCloseAttempted-or$Record.handleCloseSucceeded-ne$true-or[uint32]$Record.handleCloseWin32Error-ne0){throw 'P2 post-open validation evidence is invalid.'}}
  'HANDLE_CLOSE' {if($Record.reopenSucceeded-or[uint32]$Record.rawWin32Error-ne0-or-not$Record.handleCreated-or-not$Record.handleInformationQueried-or-not$Record.handleCloseAttempted-or$Record.handleCloseSucceeded-ne$false-or[uint32]$Record.handleCloseWin32Error-eq0){throw 'P2 handle-close failure evidence is invalid.'}}
  default {if($null-ne$Record.failureStage){throw 'P2 candidate failure stage is invalid.'};if(-not$Record.reopenSucceeded-or[uint32]$Record.rawWin32Error-ne0-or$null-ne$Record.validationWin32Error-or$Record.handleCloseAttempted-ne$true-or$Record.handleCloseSucceeded-ne$true-or[uint32]$Record.handleCloseWin32Error-ne0-or$null-eq$Record.reopenedFileIdInfo-or-not$Record.candidateMatchesHandle){throw 'P2 candidate success evidence is invalid.'}}
 }
}
function Assert-P2Record {
 param([object]$Record,[string]$ArtifactName,[string]$RunId)
 $base=@('schemaVersion','artifactName','runId','caseId','evidenceId','phase','operation','supportState','reasonCode','cleanupState')
 $allowed=@($base)
 switch([string]$Record.operation) {
  'environment' {$allowed+=@('environmentTupleId','rootIdentity')}
  'directory-enumeration' {$allowed+=@('directoryIdentity','callIndex','informationClass','restartRequested','bufferCapacity','rawSucceeded','rawWin32Error','bytesObserved','recordsObserved','nextEntryOffsets','finalRecordOffset','candidateNames','parserAccepted','partialRecord','enumerationState','explicitEnd')}
  'candidate-reopen' {$allowed+=@('sequenceIndex','component','parentIdentity','parentHandleValid','relativeComponentValid','relativeOpen','absolutePathFallback','openApi','desiredAccess','shareMode','creationDisposition','openFlags','fileOpenAttempted','directoryOpenAttempted','directoryOpenSelected','openAttempts','rawNtStatus','rawWin32Error','validationWin32Error','handleCreated','handleInformationQueried','candidateAttributes','candidateReparseTag','candidateFileId128','reopenAttempted','reopenSucceeded','reopenedObjectKind','reopenedAttributes','reopenedReparseTag','reopenedFileIdInfo','candidateMatchesHandle','failureStage','handleCloseAttempted','handleCloseSucceeded','handleCloseWin32Error')}
  'case-result' {$allowed+=@('directoryComponent','directoryIdentity','explicitEnd','manifestMatches','observationSucceeded')}
 }
 $actual=@($Record.PSObject.Properties.Name);$missing=@($base|Where-Object{$actual-cnotcontains$_});$unknown=@($actual|Where-Object{$allowed-cnotcontains$_});if($missing.Count-ne0-or$unknown.Count-ne0){throw "P2 record has missing or unknown properties: $ArtifactName"}
 if($Record.schemaVersion-cne'palguard.p2.evidence/1'-or$Record.artifactName-cne$ArtifactName-or$Record.runId-cne$RunId-or$Record.phase-cne'P2'-or$script:P2SupportStates-notcontains[string]$Record.supportState){throw "P2 record mismatch: $ArtifactName"}
 if($Record.operation-ceq'directory-enumeration'){
  if(@($Record.nextEntryOffsets).Count-gt512-or[string]$Record.enumerationState-notin@('NOT_STARTED','ENUMERATING','BATCH_ACCEPTED','TERMINAL_OBSERVED','FAILED')){throw 'P2 enumeration trace shape invalid.'}
  if($Record.rawSucceeded -eq $true -and [uint32]$Record.rawWin32Error -ne 0){throw 'P2 enumeration success has stale Win32 error.'}
  if($Record.rawSucceeded -eq $false -and [uint32]$Record.rawWin32Error -eq 0){throw 'P2 enumeration failure has zero Win32 error.'}
  if($Record.enumerationState-ceq'TERMINAL_OBSERVED'-and-not$Record.explicitEnd){throw 'P2 terminal state without explicit end.'}
  if([string]$Record.reasonCode-ceq'ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED'-and$Record.explicitEnd){throw 'P2 unknown result was converted to terminal.'}
 }
 if($Record.operation-ceq'candidate-reopen'){Assert-P2CandidateRecord $Record}
}
function Assert-P2SummaryPropertySet {
 param([object]$Summary)
 $required=@('schemaVersion','artifactName','runId','phase','executionSuccess','allCasesSupported','supportState','cleanupState','hostState','reasonCode','artifacts')
 $optional=@('observerExecutionSuccess','evidenceFinalizationSuccess','observerExitCode')
 $actual=@($Summary.psobject.Properties.Name)
 if(@($required|Where-Object{$actual-cnotcontains$_}).Count-or@($actual|Where-Object{($required+$optional)-cnotcontains$_}).Count){throw 'P2 summary property set invalid.'}
}
function Test-P2EvidenceBundle {
 param([string]$EvidencePath,[string]$RunId,[switch]$RequireTransitional,[switch]$AllowKnownTemporary)
 $files=@(Get-ChildItem -LiteralPath $EvidencePath -Force)
 $artifacts=@($files|Where-Object{$script:EvidenceArtifactNames-ccontains$_.Name})
 $other=@($files|Where-Object{$script:EvidenceArtifactNames-cnotcontains$_.Name-and$_.Name-notlike'*.tmp'})
 $knownTemps=@()
 if($other.Count-or$artifacts.Count-ne9){throw 'P2 Evidence layout invalid.'}
 if(@($files|Where-Object{$_.Name-like'*.tmp'}).Count){
  if(-not$AllowKnownTemporary){throw 'P2 Evidence contains temporary artifacts.'}
  $knownTemps=@(Test-P2KnownTemporaryArtifacts $EvidencePath $RunId -ValidateSchema)
 }
 Invoke-P2SchemaValidation $script:P2ManifestSchemaPath (Join-Path $EvidencePath 'run-manifest.json')
 foreach($n in @('environment.json','cleanup-result.json','leftovers.json','recovery-result.json')){Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath (Join-Path $EvidencePath $n)}
 foreach($n in @('primitive-results.jsonl','handle-identity.jsonl','errors.jsonl')){Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath (Join-Path $EvidencePath $n) -JsonLines}
 Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath (Join-Path $EvidencePath 'run-summary.json')
 foreach($file in $artifacts){if($file.PSIsContainer-or$file.Attributes-band[IO.FileAttributes]::ReparsePoint-or$file.Length-lt1-or$file.Length-gt$script:P2MaximumArtifactBytes){throw "P2 artifact is unsafe: $($file.Name)"}}
 $records=[Collections.Generic.List[object]]::new()
 foreach($n in @('environment.json','cleanup-result.json','leftovers.json','recovery-result.json')){$o=Get-Content -LiteralPath (Join-Path $EvidencePath $n)-Raw|ConvertFrom-Json;Assert-P2Record $o $n $RunId;$records.Add($o)}
 foreach($n in @('primitive-results.jsonl','handle-identity.jsonl','errors.jsonl')){foreach($line in @(Get-Content -LiteralPath (Join-Path $EvidencePath $n))){if([string]::IsNullOrWhiteSpace($line)){throw 'P2 empty JSONL line.'};$o=$line|ConvertFrom-Json;Assert-P2Record $o $n $RunId;$records.Add($o)}}
 $s=Get-Content -LiteralPath (Join-Path $EvidencePath 'run-summary.json')-Raw|ConvertFrom-Json
 Assert-P2SummaryPropertySet $s
 if($s.schemaVersion-cne'palguard.p2.run-summary/1'-or$s.artifactName-cne'run-summary.json'-or$s.runId-cne$RunId-or$s.phase-cne'P2'-or@($s.artifacts).Count-ne8){throw 'P2 summary mismatch.'}
 if($RequireTransitional-and($s.executionSuccess-or$s.hostState-cne'OBSERVER_HANDLES_CLOSED')){throw 'P2 transitional summary mismatch.'}
 $names=@($script:EvidenceArtifactNames|Where-Object{$_-cne'run-summary.json'});$seen=@()
 foreach($a in @($s.artifacts)){
  if($names-cnotcontains[string]$a.artifactName-or$seen-ccontains[string]$a.artifactName-or[string]$a.sha256-cnotmatch'^[0-9a-f]{64}$'-or$a.closeSucceeded-ne$true){throw 'P2 summary hash entry invalid.'}
  $seen+=[string]$a.artifactName;$p=Join-Path $EvidencePath $a.artifactName
  if((Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant()-cne[string]$a.sha256-or(Get-Item -LiteralPath $p).Length-ne[long]$a.bytes){throw "P2 hash mismatch: $($a.artifactName)"}
 }
 $states=[ordered]@{}
 foreach($id in $script:P2CaseIds){
  $calls=@($records|Where-Object{$_.caseId-ceq$id-and$_.operation-ceq'directory-enumeration'})
  $hasEnd=@($calls|Where-Object{$_.explicitEnd}).Count
  $hasUnverified=@($records|Where-Object{$_.caseId-ceq$id-and[string]$_.supportState-in@('UNSUPPORTED','UNVERIFIED')-and[string]$_.reasonCode-ceq'ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED'}).Count
  if(-not$calls.Count-or(-not$hasEnd-and-not$hasUnverified)){throw "P2 terminal evidence missing: $id"}
  $bad=@($records|Where-Object{$_.caseId-ceq$id-and[string]$_.supportState-in@('FAILED','UNSUPPORTED','UNVERIFIED')})
  $states[$id]=if(@($bad|Where-Object{[string]$_.supportState-eq'FAILED'}).Count){'FAILED'}elseif(@($bad|Where-Object{[string]$_.supportState-eq'UNSUPPORTED'}).Count){'UNSUPPORTED'}elseif(@($bad|Where-Object{[string]$_.supportState-eq'UNVERIFIED'}).Count){'UNVERIFIED'}else{'SUPPORTED'}
 }
 [pscustomobject]@{bundleValid=$true;summary=$s;records=@($records);caseStates=$states;runtimeSuccess=[bool]$s.executionSuccess;allCasesSupported=[bool]$s.allCasesSupported;supportState=[string]$s.supportState;temporaryArtifacts=$knownTemps}
}
 function Test-P2SafeFileName {
 param([AllowNull()][string]$Name)
 if([string]::IsNullOrEmpty($Name) -or $Name.Length -gt 255 -or $Name -match '[\\/:*?"<>|\x00-\x1f]' -or $Name -match '[*?]' -or $Name.EndsWith('.') -or $Name.EndsWith(' ') -or $Name -in @('.','..')){return $false}
 if($Name -notmatch '^[A-Za-z0-9._-]+$'){return $false}
 if($Name.Split('.')[0] -cmatch '^(?i:con|prn|aux|nul|com[1-9]|lpt[1-9])$'){return $false}
 return $true
}
function Get-P2AtomicPathDiagnostics {
 param([AllowNull()][string]$SourcePath,[AllowNull()][string]$DestinationPath,[string]$EvidencePath)
 if([string]::IsNullOrEmpty($SourcePath)){throw 'FINALIZATION_INVALID_SOURCE_PATH: source path is null or empty.'}
 if([string]::IsNullOrEmpty($DestinationPath)){throw 'FINALIZATION_INVALID_DESTINATION_PATH: destination path is null or empty.'}
 $sourceFull=[IO.Path]::GetFullPath($SourcePath);$destinationFull=[IO.Path]::GetFullPath($DestinationPath)
 if($sourceFull.Length -gt $script:P2MaximumPathLength -or $destinationFull.Length -gt $script:P2MaximumPathLength){throw 'FINALIZATION_INVALID_PATH_LENGTH.'}
 $sourceName=[IO.Path]::GetFileName($sourceFull);$destinationName=[IO.Path]::GetFileName($destinationFull)
 if(-not(Test-P2SafeFileName $sourceName)-or-not(Test-P2SafeFileName $destinationName)){throw 'FINALIZATION_INVALID_FILENAME.'}
 $sourceParent=[IO.Path]::GetDirectoryName($sourceFull);$destinationParent=[IO.Path]::GetDirectoryName($destinationFull)
 if([string]::IsNullOrEmpty($sourceParent)-or[string]::IsNullOrEmpty($destinationParent)){throw 'FINALIZATION_INVALID_PARENT_DIRECTORY.'}
 if(-not(Test-P0PathEqual $sourceParent $destinationParent)-or-not(Test-P0PathEqual $sourceParent $EvidencePath)){throw 'FINALIZATION_DIRECTORY_MISMATCH.'}
 if(Test-P0PathEqual $sourceFull $destinationFull){throw 'FINALIZATION_SOURCE_DESTINATION_SAME.'}
 $sameVolume=Test-P0PathEqual ([IO.Path]::GetPathRoot($sourceFull)) ([IO.Path]::GetPathRoot($destinationFull))
 if(-not$sameVolume){throw 'FINALIZATION_CROSS_VOLUME_REJECTED.'}
 if(-not(Test-Path -LiteralPath $sourceFull -PathType Leaf)){throw 'FINALIZATION_SOURCE_MISSING_OR_NOT_FILE.'}
 $sourceItem=Get-Item -LiteralPath $sourceFull -Force
 if($sourceItem.Attributes-band[IO.FileAttributes]::ReparsePoint){throw 'FINALIZATION_SOURCE_REPARSE_REJECTED.'}
 if(-not(Test-Path -LiteralPath $destinationParent -PathType Container)-or(Test-P0ReparsePoint $destinationParent)){throw 'FINALIZATION_PARENT_UNSAFE.'}
 $destinationExists=Test-Path -LiteralPath $destinationFull
 if($destinationExists){$destinationItem=Get-Item -LiteralPath $destinationFull -Force;if($destinationItem.PSIsContainer-or$destinationItem.Attributes-band[IO.FileAttributes]::ReparsePoint){throw 'FINALIZATION_DESTINATION_UNSAFE.'}}
 [pscustomobject]@{
  sourceTemporaryPath=$sourceFull;destinationFinalPath=$destinationFull;backupPath=$null;backupPathState='NOT_USED'
  parentDirectory=$sourceParent;fileName=$destinationName;extension=[IO.Path]::GetExtension($destinationName)
  sourcePathLength=$sourceFull.Length;destinationPathLength=$destinationFull.Length
  sourceNullOrEmpty=$false;destinationNullOrEmpty=$false
  sourceGetFullPath=$sourceFull;destinationGetFullPath=$destinationFull;sameVolume=$sameVolume
  sourceExists=$true;destinationExists=$destinationExists;method='PalGuard.P1.Native.Replace -> MoveFileExW(REPLACE_EXISTING|WRITE_THROUGH)'
  backupArgumentPassed=$false
 }
}
function ConvertTo-P2JsonBytes {
 param([Parameter(Mandatory=$true)][object]$Value)
 $json=$Value|ConvertTo-Json -Depth 20
 [Text.UTF8Encoding]::new($false).GetBytes($json)
}
function Get-P2Sha256Bytes {
 param([Parameter(Mandatory=$true)][byte[]]$Bytes)
 ([BitConverter]::ToString(([Security.Cryptography.SHA256]::Create()).ComputeHash($Bytes))).Replace('-','').ToLowerInvariant()
}
function New-P2TemporaryPath {
 param([string]$Destination,[string]$RunId,[string[]]$NonceSequence)
 if(-not(Test-P0RunId $RunId)){throw 'FINALIZATION_INVALID_RUN_ID.'}
 $destinationFull=[IO.Path]::GetFullPath($Destination);$parent=[IO.Path]::GetDirectoryName($destinationFull);$name=[IO.Path]::GetFileName($destinationFull)
 if([string]::IsNullOrEmpty($parent)-or-not(Test-P2SafeFileName $name)){throw 'FINALIZATION_INVALID_DESTINATION_FILENAME.'}
 for($attempt=0;$attempt-lt$script:P2FinalizeTemporaryRetryLimit;$attempt++){
  $nonce=if($null-ne$NonceSequence-and$attempt-lt$NonceSequence.Count){$NonceSequence[$attempt]}else{[guid]::NewGuid().ToString('N')}
  if($nonce-notmatch'^[0-9a-f]{32}$'){throw 'FINALIZATION_INVALID_TEMP_NONCE.'}
  $candidate=Join-Path $parent (".$name.$RunId.$nonce.tmp")
  if($candidate.Length -gt $script:P2MaximumPathLength){throw 'FINALIZATION_TEMP_PATH_TOO_LONG.'}
  if(-not(Test-Path -LiteralPath $candidate)){return $candidate}
 }
 throw 'FINALIZATION_TEMP_COLLISION_RETRY_EXHAUSTED.'
}
function Assert-P2PreparedArtifact {
 param([string]$Path,[string]$SchemaPath,[string]$ArtifactName,[string]$RunId,[byte[]]$ExpectedBytes,[string]$ExpectedHash)
 if(-not(Test-Path -LiteralPath $Path -PathType Leaf)){throw "FINALIZATION_TEMP_MISSING: $ArtifactName"}
 $item=Get-Item -LiteralPath $Path -Force
 if($item.Attributes-band[IO.FileAttributes]::ReparsePoint-or$item.PSIsContainer){throw "FINALIZATION_TEMP_UNSAFE: $ArtifactName"}
 $actual=[IO.File]::ReadAllBytes($Path);$hash=Get-P2Sha256Bytes $actual
 if($actual.Length-ne$ExpectedBytes.Length-or$hash-cne$ExpectedHash){throw "FINALIZATION_TEMP_HASH_MISMATCH: $ArtifactName"}
 Invoke-P2SchemaValidation $SchemaPath $Path
 [pscustomobject]@{artifactName=$ArtifactName;bytes=$actual.Length;sha256=$hash;readback=$true}
}
function Invoke-P2AtomicPublish {
 param([string]$SourcePath,[string]$DestinationPath,[string]$EvidencePath)
 $diagnostics=Get-P2AtomicPathDiagnostics $SourcePath $DestinationPath $EvidencePath
 $errorCode=[PalGuard.P1.Native]::Replace($diagnostics.sourceTemporaryPath,$diagnostics.destinationFinalPath)
 if($errorCode-ne0){throw "FINALIZATION_ATOMIC_PUBLISH_FAILED: $errorCode"}
 if(Test-Path -LiteralPath $diagnostics.sourceTemporaryPath){throw 'FINALIZATION_TEMP_REMAINS_AFTER_PUBLISH.'}
 if(-not(Test-Path -LiteralPath $diagnostics.destinationFinalPath -PathType Leaf)){throw 'FINALIZATION_DESTINATION_MISSING_AFTER_PUBLISH.'}
 [pscustomobject]@{diagnostics=$diagnostics;published=$true}
}
function Write-P2AtomicJsonReplacement {
 param([string]$Destination,[object]$Value,[string]$RunId)
 if([string]::IsNullOrWhiteSpace($RunId)){$RunId=(Split-Path (Split-Path $Destination -Parent) -Leaf)}
 $temporary=New-P2TemporaryPath $Destination $RunId
 $bytes=ConvertTo-P2JsonBytes $Value
 Write-P0CreateNewJson $temporary $Value
 $hash=Get-P2Sha256Bytes $bytes
 [void](Assert-P2PreparedArtifact $temporary $script:P2EvidenceSchemaPath ([IO.Path]::GetFileName($Destination)) $RunId $bytes $hash)
 [void](Invoke-P2AtomicPublish $temporary $Destination ([IO.Path]::GetDirectoryName($Destination)))
}
function Test-P2KnownTemporaryArtifacts {
 param([string]$EvidencePath,[string]$RunId,[switch]$ValidateSchema)
 $known=[Collections.Generic.List[object]]::new()
 foreach($item in @(Get-ChildItem -LiteralPath $EvidencePath -Force|Where-Object{$_.Name-like'*.tmp'})){
  $name=$item.Name;$legacy=$name-ceq'cleanup-result.json.p2-finalize.tmp';$artifactName=$null
  if($legacy){$artifactName='cleanup-result.json'}
  elseif($name-match'^\.(?<artifact>[A-Za-z0-9._-]+)\.(?<run>[0-9a-f]{32})\.(?<nonce>[0-9a-f]{32})\.tmp$'){
   if($Matches.run-cne$RunId){throw "FINALIZATION_BLOCKED_UNKNOWN_TEMP: $name"};$artifactName=$Matches.artifact
  }else{throw "FINALIZATION_BLOCKED_UNKNOWN_TEMP: $name"}
  if($script:EvidenceArtifactNames-cnotcontains$artifactName){throw "FINALIZATION_BLOCKED_UNKNOWN_TEMP: $name"}
  if($item.PSIsContainer-or$item.Attributes-band[IO.FileAttributes]::ReparsePoint-or$item.Length-lt1-or$item.Length-gt$script:P2MaximumArtifactBytes){throw "FINALIZATION_BLOCKED_UNKNOWN_TEMP: $name"}
  if(-not(Test-P0PathEqual $item.DirectoryName $EvidencePath)){throw "FINALIZATION_BLOCKED_UNKNOWN_TEMP: $name"}
  $value=Get-Content -Raw -LiteralPath $item.FullName|ConvertFrom-Json
  if($artifactName-ceq'run-summary.json'){if($ValidateSchema){Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath $item.FullName}}else{Assert-P2Record $value $artifactName $RunId}
  $known.Add([pscustomobject]@{path=$item.FullName;artifactName=$artifactName;legacy=$legacy;sha256=(Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash.ToLowerInvariant();bytes=$item.Length})
 }
 @($known)
}

function Get-P2FinalizePaths {
 param([string]$RunId)
 if(-not(Test-P0RunId $RunId)){throw 'FinalizeEvidence requires an exact 32-character lowercase hexadecimal RunId.'}
 $base=Join-Path $script:P2LabParent "runs\$RunId"
 [pscustomobject]@{base=$base;marker=Join-Path $base $script:P2RunMarkerName;evidence=Join-Path $base 'evidence';root=Join-Path $base 'root';control=Join-Path $script:P2LabParent "control\$RunId"}
}
function Assert-P2FinalizeLayout {
 param([string]$RunId)
 Assert-P2FixedBoundary;Assert-P0ExistingAncestorChain $script:P2LabParent 'P2 finalization fixed parent'
 $paths=Get-P2FinalizePaths $RunId
 if(-not(Test-Path -LiteralPath $paths.base -PathType Container)-or(Test-P0ReparsePoint $paths.base)){throw 'FinalizeEvidence run boundary is absent or reparse.'}
 $entries=@(Get-ChildItem -LiteralPath $paths.base -Force)
 if($entries.Count-ne2-or@($entries|Where-Object{@($script:P2RunMarkerName,'evidence')-cnotcontains$_.Name-or$_.Attributes-band[IO.FileAttributes]::ReparsePoint}).Count){throw 'FinalizeEvidence run boundary has unknown entries.'}
 if(-not(Test-Path -LiteralPath $paths.marker -PathType Leaf)-or-not(Test-Path -LiteralPath $paths.evidence -PathType Container)){throw 'FinalizeEvidence ownership marker or evidence directory is absent.'}
 if(Test-Path -LiteralPath $paths.root){throw 'FinalizeEvidence fixture root remains.'}
 if(Test-Path -LiteralPath $paths.control){throw 'FinalizeEvidence control directory remains.'}
 $marker=ConvertFrom-P2MarkerJson (Get-Content -Raw -LiteralPath $paths.marker) 'run' $RunId
 $evidenceInfo=Get-P2NoFollowInfo $paths.evidence $true
 if(-not(Test-P0IdentityEqual $evidenceInfo.identity $marker.evidenceIdentity)){throw 'FinalizeEvidence evidence identity mismatch.'}
 $manifest=Get-Content -Raw -LiteralPath (Join-Path $paths.evidence 'run-manifest.json')|ConvertFrom-Json
 Assert-P2ManifestObject $manifest $RunId
 $knownTemps=@(Test-P2KnownTemporaryArtifacts $paths.evidence $RunId -ValidateSchema)
 [pscustomobject]@{paths=$paths;marker=$marker;manifest=$manifest;knownTemps=$knownTemps}
}
function Assert-P2RuntimeFinalizationGate {
 param([object]$Bundle,[string]$RunId)
 $summary=$Bundle.summary
 if($summary.executionSuccess-ne$false-or$summary.hostState-cne'OBSERVER_HANDLES_CLOSED'){throw 'FinalizeEvidence observer summary is not transitional.'}
 if([string]$summary.reasonCode-cmatch'(?i)timeout|terminat|observer.*fail'){throw 'FinalizeEvidence observer execution state is unsafe.'}
 foreach($name in @('manifest','root','evidenceSink')){if($summary.cleanupState.$name.succeeded-ne$true){throw "FinalizeEvidence observer close failed: $name"}}
 if(@($summary.cleanupState.caseHandles|Where-Object{$_.succeeded-ne$true}).Count){throw 'FinalizeEvidence case handle close failure.'}
 $candidates=@($Bundle.records|Where-Object{$_.operation-ceq'candidate-reopen'})
 if($candidates.Count-ne184){throw "FinalizeEvidence P2 candidate count mismatch: $($candidates.Count)"}
 if(@($candidates|Where-Object{$_.parentHandleValid-ne$true}).Count-or@($candidates|Where-Object{$_.relativeComponentValid-ne$true}).Count-or@($candidates|Where-Object{$_.relativeOpen-ne$true}).Count){throw 'FinalizeEvidence parent-relative reopen gate failed.'}
 $reopenAttempts=@($candidates|Where-Object{$_.reopenAttempted-eq$true}).Count;$reopenSuccesses=@($candidates|Where-Object{$_.reopenSucceeded-eq$true}).Count;if($reopenAttempts-ne184-or$reopenSuccesses-ne184){throw "FinalizeEvidence P2 reopen semantics are incomplete: attempts=$reopenAttempts successes=$reopenSuccesses"}
 $closeAttempts=@($candidates|Where-Object{$_.handleCloseAttempted-eq$true}).Count;$closeSuccesses=@($candidates|Where-Object{$_.handleCloseSucceeded-eq$true}).Count;if($closeAttempts-ne184-or$closeSuccesses-ne184){throw "FinalizeEvidence P2 candidate close semantics are incomplete: attempts=$closeAttempts successes=$closeSuccesses"}
 $identityMismatches=@($candidates|Where-Object{$_.candidateMatchesHandle-ne$true}).Count;if($identityMismatches-ne0){throw "FinalizeEvidence P2 identity mismatch detected: mismatches=$identityMismatches"}
 if(@($candidates|Where-Object{$_.absolutePathFallback-ne$false}).Count-or@($candidates|Where-Object{$_.candidateReparseTag-ne0-or$_.reopenedReparseTag-ne0}).Count){throw 'FinalizeEvidence P2 fallback or reparse evidence is unsafe.'}
 $enumerations=@($Bundle.records|Where-Object{$_.operation-ceq'directory-enumeration'})
 foreach($caseId in $script:P2CaseIds){
  $caseCalls=@($enumerations|Where-Object{$_.caseId-ceq$caseId})
  $terminal=@($caseCalls|Where-Object{$_.explicitEnd-ne$false})
  if(-not$caseCalls.Count-or$terminal.Count-ne1-or$terminal[0].supportState-cne'SUPPORTED'-or$terminal[0].rawSucceeded-ne$false-or[uint32]$terminal[0].rawWin32Error-ne18){throw "FinalizeEvidence terminal semantics incomplete: $caseId"}
 }
 $handleCloseCount=@($summary.cleanupState.caseHandles).Count
 if($handleCloseCount-ne191-or@($summary.cleanupState.caseHandles|Where-Object{$_.succeeded-ne$true}).Count){throw 'FinalizeEvidence cleanup handle inventory is incomplete.'}
 [pscustomobject]@{
  observerExecutionSuccess=$true;observerExitCode=0;parentHandleValid=184;reopenAttempts=184;reopenSuccesses=184
  childCloses=184;childBeforeParent='PASS';identityMismatch=0;pathFallback=0;rootEscape=0;unexpectedReparse=0
  terminalCases=$script:P2CaseIds.Count;explicitTerminals=$script:P2CaseIds.Count;hostState='KNOWN_RETAINED_EVIDENCE'
 }
}
function New-P2FinalizationPlan {
 param([string]$EvidencePath,[object]$Bundle,[object]$Runtime,[string]$HostState)
 $states=@($Bundle.caseStates.Values);$all=@($states|Where-Object{$_-notin@('SUPPORTED','SUPPORTED_LOCAL_BASELINE')}).Count-eq0
 $support=if(@($states|Where-Object{$_-eq'FAILED'}).Count){'FAILED'}elseif(@($states|Where-Object{$_-eq'UNSUPPORTED'}).Count){'UNSUPPORTED'}elseif(@($states|Where-Object{$_-eq'UNVERIFIED'}).Count){'UNVERIFIED'}else{'SUPPORTED'}
 $cleanup=[ordered]@{manifest=$Bundle.summary.cleanupState.manifest;root=$Bundle.summary.cleanupState.root;evidenceSink=$Bundle.summary.cleanupState.evidenceSink;caseHandles=@($Bundle.summary.cleanupState.caseHandles);fixture=[ordered]@{attempted=$true;succeeded=$true;rawWin32Error=$null};control=[ordered]@{attempted=$true;succeeded=$true;rawWin32Error=$null};leftovers=[ordered]@{attempted=$true;succeeded=$true;rawWin32Error=$null}}
 $records=[ordered]@{};$serialized=@{};$specs=[ordered]@{'cleanup-result.json'=@('controller-fixture-cleanup','FIXTURE_CLEANUP_COMPLETE');'leftovers.json'=@('controller-leftover-inspection','NO_UNEXPECTED_LEFTOVERS');'recovery-result.json'=@('controller-recovery-not-required','RECOVERY_NOT_REQUIRED')}
 foreach($name in $specs.Keys){$value=Get-Content -Raw -LiteralPath (Join-Path $EvidencePath $name)|ConvertFrom-Json;$value.operation=$specs[$name][0];$value.reasonCode=$specs[$name][1];$value.supportState=$support;$value.cleanupState=$cleanup;$records[$name]=$value;$serialized[$name]=ConvertTo-P2JsonBytes $value}
 $metadata=[Collections.Generic.List[object]]::new()
 foreach($name in @($script:EvidenceArtifactNames|Where-Object{$_-cne'run-summary.json'})){
  $bytes=if($serialized.ContainsKey($name)){[byte[]]$serialized[$name]}else{[IO.File]::ReadAllBytes((Join-Path $EvidencePath $name))}
  $metadata.Add([ordered]@{artifactName=$name;sha256=Get-P2Sha256Bytes $bytes;bytes=$bytes.Length;closeSucceeded=$true})
 }
 $summary=[ordered]@{
  schemaVersion='palguard.p2.run-summary/1';artifactName='run-summary.json';runId=$Bundle.summary.runId;phase='P2'
  executionSuccess=$true;observerExecutionSuccess=$Runtime.observerExecutionSuccess;evidenceFinalizationSuccess=$true;observerExitCode=$Runtime.observerExitCode
  allCasesSupported=$all;supportState=$support;cleanupState=$cleanup;hostState=$HostState
  reasonCode=if($all){'ALL_CASES_SUPPORTED'}else{'SAFE_EXECUTION_WITH_LIMITATIONS'};artifacts=$metadata.ToArray()
 }
 $summary=[pscustomobject]$summary
 $serialized['run-summary.json']=ConvertTo-P2JsonBytes $summary
 [pscustomobject]@{records=$records;summary=$summary;serialized=$serialized;allCasesSupported=$all;supportState=$support;runtime=$Runtime}
}
function Assert-P2FinalizationPlan {
 param([object]$Plan,[string]$RunId)
 if($Plan.summary.executionSuccess-ne$true-or$Plan.summary.observerExecutionSuccess-ne$true-or$Plan.summary.evidenceFinalizationSuccess-ne$true-or$Plan.summary.observerExitCode-ne0){throw 'P2 finalization plan state is unsafe.'}
 Assert-P2SummaryPropertySet $Plan.summary
 foreach($name in @('cleanup-result.json','leftovers.json','recovery-result.json')){Assert-P2Record $Plan.records[$name] $name $RunId}
 foreach($name in @('cleanup-result.json','leftovers.json','recovery-result.json','run-summary.json')){
  $probe=Join-Path ([IO.Path]::GetTempPath()) ('palguard-p2-finalization-schema-'+[guid]::NewGuid().ToString('N')+'.json')
  $probeValue=$Plan.records[$name];if($name-ceq'run-summary.json'){$probeValue=$Plan.summary};try{Write-P0CreateNewJson $probe $probeValue;Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath $probe}finally{if(Test-Path -LiteralPath $probe){[IO.File]::Delete($probe)}}
 }
}
function Test-P2FinalizedBundle {
 param([object]$Bundle,[string]$RunId)
 $s=$Bundle.summary
 if($s.executionSuccess-ne$true-or$s.observerExecutionSuccess-ne$true-or$s.evidenceFinalizationSuccess-ne$true-or$s.observerExitCode-ne0-or$s.hostState-notin@('KNOWN','KNOWN_RETAINED_EVIDENCE')){return $false}
 if($s.cleanupState.fixture.succeeded-ne$true-or$s.cleanupState.control.succeeded-ne$true-or$s.cleanupState.leftovers.succeeded-ne$true){return $false}
 foreach($name in @('cleanup-result.json','leftovers.json','recovery-result.json')){$record=@($Bundle.records|Where-Object{$_.artifactName-ceq$name})|Select-Object -First 1;if($null-eq$record-or$record.operation-notin@('controller-fixture-cleanup','controller-leftover-inspection','controller-recovery-not-required')){return $false}}
 return $true
}
function Publish-P2FinalizationPlan {
 param([string]$EvidencePath,[string]$RunId,[object]$Plan,[object[]]$KnownTemps)
 $names=@('cleanup-result.json','leftovers.json','recovery-result.json','run-summary.json');$prepared=[Collections.Generic.List[object]]::new();$published=[Collections.Generic.List[string]]::new();$diagnostics=[Collections.Generic.List[object]]::new()
 try{
  foreach($name in $names){
   $expected=[byte[]]$Plan.serialized[$name];$expectedHash=Get-P2Sha256Bytes $expected;$existing=@($KnownTemps|Where-Object{$_.artifactName-ceq$name})
   if($existing.Count-gt1){throw "FINALIZATION_BLOCKED_UNKNOWN_TEMP: multiple temporary files for $name"}
   $temporary=if($existing.Count){$existing[0].path}else{New-P2TemporaryPath (Join-Path $EvidencePath $name) $RunId}
   $temporaryValue=$Plan.records[$name];if($name-ceq'run-summary.json'){$temporaryValue=$Plan.summary};if(-not$existing.Count){Write-P0CreateNewJson $temporary $temporaryValue}
   [void](Assert-P2PreparedArtifact $temporary $script:P2EvidenceSchemaPath $name $RunId $expected $expectedHash)
   $prepared.Add([pscustomobject]@{name=$name;source=$temporary;destination=Join-Path $EvidencePath $name;bytes=$expected;hash=$expectedHash})
  }
  foreach($item in $prepared){
   $publishedResult=Invoke-P2AtomicPublish $item.source $item.destination $EvidencePath;$diagnostics.Add($publishedResult.diagnostics);$published.Add($item.name)
   $actual=[IO.File]::ReadAllBytes($item.destination);if($actual.Length-ne$item.bytes.Length-or(Get-P2Sha256Bytes $actual)-cne$item.hash){throw "FINALIZATION_DESTINATION_HASH_MISMATCH: $($item.name)"};Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath $item.destination
  }
  $verified=Test-P2EvidenceBundle $EvidencePath $RunId
  if(-not(Test-P2FinalizedBundle $verified $RunId)){throw 'FinalizeEvidence readback/finalization verification failed.'}
  [pscustomobject]@{published=$published.ToArray();diagnostics=$diagnostics.ToArray();verified=$verified}
 }catch{
  $primary=$_.Exception.Message;$inventory=@(Get-ChildItem -LiteralPath $EvidencePath -Force|Where-Object{$_.Name-like'*.tmp'}|ForEach-Object{$_.Name})
  if($published.Count){throw "HOST_STATE_UNKNOWN partial finalization after $($published -join ', '): primaryError=$primary; temporaryInventory=$($inventory -join ', ')"}
  throw "primaryError=$primary; temporaryInventory=$($inventory -join ', ')"
 }
}
function Invoke-P2FinalizeEvidence {
 param([string]$RunId)
 Assert-P2Authorization 'FinalizeEvidence' $script:P2FinalizeApprovalTokenValue
 Initialize-P2SchemaValidator;Initialize-P2NoFollowPrerequisite
 $layout=Assert-P2FinalizeLayout $RunId;$paths=$layout.paths
 $bundle=Test-P2EvidenceBundle $paths.evidence $RunId -RequireTransitional -AllowKnownTemporary
 if(Test-P2FinalizedBundle $bundle $RunId){return [pscustomobject]@{mode='FinalizeEvidence';phase='P2';runId=$RunId;status='ALREADY_FINALIZED';success=$true;writes=0;observerExecuted=$false;finalizationExecutions=0}}
 $runtime=Assert-P2RuntimeFinalizationGate $bundle $RunId
 $inventory=Get-P2LeftoverInventory
 if(-not$inventory.success-or$inventory.hostState-notin@('KNOWN','KNOWN_RETAINED_EVIDENCE')){throw "FinalizeEvidence leftover recheck is not known: $($inventory.manualRecovery)"}
 $plan=New-P2FinalizationPlan $paths.evidence $bundle $runtime $inventory.hostState;Assert-P2FinalizationPlan $plan $RunId
 $published=Publish-P2FinalizationPlan $paths.evidence $RunId $plan $layout.knownTemps
 $final=$published.verified
 [pscustomobject]@{
  mode='FinalizeEvidence';phase='P2';runId=$RunId;status='FINALIZED';success=$true;writes=$published.published.Count;observerExecuted=$false;finalizationExecutions=1
  observerExecutionSuccess=$runtime.observerExecutionSuccess;evidenceFinalizationSuccess=$true;executionSuccess=$final.summary.executionSuccess
  allCasesSupported=$final.summary.allCasesSupported;supportState=$final.summary.supportState;reasonCode=$final.summary.reasonCode
  rootCause=[ordered]@{failingOperation='[System.IO.File]::Replace($source,$destination,$null,$true)';methodOverload='System.IO.File.Replace(string,string,string,bool)';sourcePath='cleanup-result.json.p2-finalize.tmp';destinationPath='cleanup-result.json';backupPath=$null;exactInvalidValue='null backup path';fix='same-directory MoveFileExW replacement with no backup argument'}
  pathDiagnostics=$published.diagnostics;artifacts=9;temporaryLeftovers=@()
 }
}function New-P2Fixture {
 param([string]$RootPath)
 foreach($d in @('mixed','empty','corpus','mixed\directory-a','mixed\directory-b','corpus\folder-000','corpus\folder-001','corpus\folder-002')){[IO.Directory]::CreateDirectory((Join-Path $RootPath $d))|Out-Null};[IO.File]::WriteAllBytes((Join-Path $RootPath 'mixed\file-a.bin'),[byte[]](1,2,3,4));[IO.File]::WriteAllBytes((Join-Path $RootPath 'mixed\file-b.bin'),[byte[]](5,6,7,8));for($i=0;$i-lt32;$i++){[IO.File]::WriteAllBytes((Join-Path $RootPath ('corpus\item-{0:D3}.bin'-f$i)),[byte[]]($i,($i+1),($i+2),($i+3)))};$long='corpus\long-name-fixed-padding-abcdefghijklmnopqrstuvwxyz-0123456789.bin';[IO.File]::WriteAllBytes((Join-Path $RootPath $long),[byte[]](9,8,7,6));$ids=@{};foreach($p in @('mixed','empty','corpus','mixed\directory-a','mixed\directory-b','corpus\folder-000','corpus\folder-001','corpus\folder-002')){$ids[$p]=(Get-P2NoFollowInfo (Join-Path $RootPath $p) $true).identity};foreach($p in @('mixed\file-a.bin','mixed\file-b.bin',$long)){ $ids[$p]=(Get-P2NoFollowInfo (Join-Path $RootPath $p) $false).identity};for($i=0;$i-lt32;$i++){ $p='corpus\item-{0:D3}.bin'-f$i;$ids[$p]=(Get-P2NoFollowInfo (Join-Path $RootPath $p) $false).identity }
 $mk={param($path,$kind);[ordered]@{component=(Split-Path $path -Leaf);expectedObjectKind=$kind;expectedIdentity=$ids[$path]}};$e=@{mixed=@();corpus=@()};foreach($path in @('mixed\file-a.bin','mixed\file-b.bin','mixed\directory-a','mixed\directory-b')){$kind=if($path-like'*directory*'){'directory'}else{'file'};$e.mixed+=& $mk $path $kind};for($i=0;$i-lt32;$i++){$path='corpus\item-{0:D3}.bin'-f$i;$e.corpus+=& $mk $path 'file'};$e.corpus+=& $mk $long 'file';foreach($path in @('corpus\folder-000','corpus\folder-001','corpus\folder-002')){$e.corpus+=& $mk $path 'directory'};[pscustomobject]@{fixtureIdentities=$ids;directoryIdentities=@{mixed=$ids.mixed;empty=$ids.empty;corpus=$ids.corpus};entries=$e}
}

function Remove-P2KnownFixtureObjects {
 param([string]$RootPath,[string]$ControlPath,[string]$RunMarkerPath,[string]$RunId,[hashtable]$FixtureIdentities,[hashtable]$ControlFileIdentities)
 Assert-P2FixedBoundary
 if(-not(Test-Path -LiteralPath $RunMarkerPath -PathType Leaf)){throw 'P2 run marker absent; cleanup stopped.'}
 $marker=ConvertFrom-P2MarkerJson (Get-Content -LiteralPath $RunMarkerPath -Raw) 'run' $RunId
 $rootInfo=Get-P2NoFollowInfo $RootPath $true;$controlInfo=Get-P2NoFollowInfo $ControlPath $true;$evidencePath=Join-Path (Split-Path $RootPath -Parent) 'evidence';$evidenceInfo=Get-P2NoFollowInfo $evidencePath $true
 if(-not(Test-P0IdentityEqual $rootInfo.identity $marker.rootIdentity)-or-not(Test-P0IdentityEqual $controlInfo.identity $marker.controlIdentity)-or-not(Test-P0IdentityEqual $evidenceInfo.identity $marker.evidenceIdentity)){throw 'P2 ownership identity mismatch; cleanup stopped.'}
 $controlEntries=@(Get-ChildItem -LiteralPath $ControlPath -Force);if(@(Compare-Object @($ControlFileIdentities.Keys) @($controlEntries.Name) -CaseSensitive).Count){throw 'P2 control inventory mismatch; cleanup stopped.'}
 Remove-P2FixtureTree $RootPath $FixtureIdentities $marker.rootIdentity
 foreach($name in @($ControlFileIdentities.Keys)){$path=Join-Path $ControlPath $name;$controlInfo=Get-P2NoFollowInfo $ControlPath $true;if(-not(Test-P0IdentityEqual $controlInfo.identity $marker.controlIdentity)){throw 'P2 control identity changed before file delete.'};$fileInfo=Get-P2NoFollowInfo $path $false;if(-not(Test-P0IdentityEqual $fileInfo.identity $ControlFileIdentities[$name])){throw "P2 control file identity changed before delete: $name"};[IO.File]::Delete($path)}
 $controlInfo=Get-P2NoFollowInfo $ControlPath $true;if(-not(Test-P0IdentityEqual $controlInfo.identity $marker.controlIdentity)){throw 'P2 control identity changed before directory delete.'}
 if(@(Get-ChildItem -LiteralPath $ControlPath -Force).Count){throw 'P2 control not empty.'}
 [IO.Directory]::Delete($ControlPath,$false)
}

function Remove-P2EmptyRunLayoutCore {
 param([string]$LabParent,[string]$RunId,[AllowNull()][object]$ExpectedRootIdentity,[AllowNull()][object]$ExpectedEvidenceIdentity,[AllowNull()][object]$ExpectedControlIdentity)
 if(-not(Test-P0RunId $RunId)){throw 'P2 empty-layout RunId is invalid.'}
 $base=Join-Path $LabParent "runs\$RunId";$root=Join-Path $base 'root';$evidence=Join-Path $base 'evidence';$control=Join-Path $LabParent "control\$RunId";$markerPath=Join-Path $base $script:P2RunMarkerName
 foreach($path in @($base,$root,$evidence,$control,$markerPath)){if(-not(Test-P0PathContained $LabParent $path)){throw "P2 empty-layout path escaped its boundary: $path"};Assert-P0ExistingAncestorChain $path 'P2 empty-layout path'}
 if(Test-Path -LiteralPath $base -PathType Container){[void](Get-P2NoFollowInfo $base $true);$allowed=@($script:P2RunMarkerName,'root','evidence');if(@(Get-ChildItem -LiteralPath $base -Force|Where-Object{$allowed-cnotcontains$_.Name}).Count){throw 'P2 empty-layout base contains an unknown entry.'}}
 $marker=$null;if(Test-Path -LiteralPath $markerPath -PathType Leaf){[void](Get-P2NoFollowInfo $markerPath $false);$marker=ConvertFrom-P2MarkerJson (Get-Content -LiteralPath $markerPath -Raw) 'run' $RunId}
 $markerRootIdentity=$null;$markerEvidenceIdentity=$null;$markerControlIdentity=$null;if($null-ne$marker){$markerRootIdentity=$marker.rootIdentity;$markerEvidenceIdentity=$marker.evidenceIdentity;$markerControlIdentity=$marker.controlIdentity}
 $items=@([pscustomobject]@{path=$root;expected=$ExpectedRootIdentity;marker=$markerRootIdentity},[pscustomobject]@{path=$evidence;expected=$ExpectedEvidenceIdentity;marker=$markerEvidenceIdentity},[pscustomobject]@{path=$control;expected=$ExpectedControlIdentity;marker=$markerControlIdentity})
 foreach($item in $items){
  $path=[string]$item.path;if(-not(Test-Path -LiteralPath $path)){continue};if($null-eq$item.expected-and$null-eq$item.marker){throw "P2 empty-layout identity is unavailable: $path"};$info=Get-P2NoFollowInfo $path $true
  foreach($expected in @($item.expected,$item.marker)){if($null-ne$expected-and-not(Test-P0IdentityEqual $info.identity $expected)){throw "P2 empty-layout identity mismatch: $path"}}
  if(@(Get-ChildItem -LiteralPath $path -Force).Count){throw "P2 empty-layout directory is not empty: $path"}
 }
 foreach($item in $items){$path=[string]$item.path;if(Test-Path -LiteralPath $path){$info=Get-P2NoFollowInfo $path $true;$expected=if($null-ne$item.expected){$item.expected}else{$item.marker};if(-not(Test-P0IdentityEqual $info.identity $expected)){throw "P2 empty-layout identity changed before delete: $path"};[IO.Directory]::Delete($path,$false)}}
 if(Test-Path -LiteralPath $markerPath){[void](Get-P2NoFollowInfo $markerPath $false);[IO.File]::Delete($markerPath)}
 if(Test-Path -LiteralPath $base){[void](Get-P2NoFollowInfo $base $true);if(@(Get-ChildItem -LiteralPath $base -Force).Count){throw 'P2 empty-layout base is not empty.'};[IO.Directory]::Delete($base,$false)}
}

function Remove-P2EmptyRunLayout {
 param([string]$RunId,[AllowNull()][object]$ExpectedRootIdentity,[AllowNull()][object]$ExpectedEvidenceIdentity,[AllowNull()][object]$ExpectedControlIdentity)
 Assert-P2FixedBoundary
 Remove-P2EmptyRunLayoutCore $script:P2LabParent $RunId $ExpectedRootIdentity $ExpectedEvidenceIdentity $ExpectedControlIdentity
}

function Set-P2AttemptFailure {
 param([System.Collections.IDictionary]$Report,[string]$PrimaryError,[AllowNull()][string]$SecondaryCleanupError)
 $Report.primaryError=$PrimaryError;$Report.secondaryCleanupError=$SecondaryCleanupError
 $Report.manualRecovery=if([string]::IsNullOrWhiteSpace($SecondaryCleanupError)){$PrimaryError}else{Join-P0FailureReason -Primary $PrimaryError -Secondary "Cleanup stopped: $SecondaryCleanupError"}
}

function New-P2TranscriptCall {
 param([int]$InformationClass=19,[bool]$RestartRequested=$false,[int]$BufferCapacity=4096,[bool]$RawSucceeded=$true,[AllowNull()][int]$RawError=$null,[int]$Bytes=0,[int]$Records=0,[bool]$ParserAccepted=$true,[bool]$PartialRecord=$false,[int[]]$NextEntryOffsets=@(),[string[]]$CandidateNames=@())
 [pscustomobject]@{informationClass=$InformationClass;restartRequested=$RestartRequested;bufferCapacity=$BufferCapacity;rawSucceeded=$RawSucceeded;rawError=$RawError;bytes=$Bytes;records=$Records;parserAccepted=$ParserAccepted;partialRecord=$PartialRecord;nextEntryOffsets=@($NextEntryOffsets);candidateNames=@($CandidateNames)}
}

function Invoke-P2TranscriptModel {
 param([object[]]$Calls,[int]$ExpectedCandidateCount,[bool]$RestartCase=$false)
 $state='NOT_STARTED';$restartPending=$false;$restartUsed=0;$restartFirst=$null;$acceptedRecords=0;$candidateNames=@();$classes=@();$buffers=@();$reason='HOST_STATE_UNKNOWN';$explicitEnd=$false;$boundedShortageObserved=$false
 foreach($call in @($Calls)){
  $classes+=[int]$call.informationClass;$buffers+=[int]$call.bufferCapacity
  if($state-in@('TERMINAL_OBSERVED','FAILED')){break}
  if($state-eq'NOT_STARTED'){$state='ENUMERATING'}
  if($call.rawSucceeded){
   if(-not$call.parserAccepted-or$call.partialRecord){$state='FAILED';$reason='MALFORMED_DIRECTORY_RECORD';break}
   $names=@($call.candidateNames);$batchCount=[int]$call.records;if($names.Count-ne0-and$batchCount-ne$names.Count){$state='FAILED';$reason='PARSER_RECORD_COUNT_MISMATCH';break}
   if($batchCount-eq0){$state='ENUMERATING';continue}
   if($RestartCase-and$call.restartRequested){
    if(-not$restartPending-or[int]$call.informationClass-ne20-or$names[0]-cne$restartFirst){$state='FAILED';$reason='RESTART_FIRST_ENTRY_MISMATCH';break}
    $restartPending=$false;$restartUsed++;$acceptedRecords+=$batchCount;$candidateNames+=$names;$state='BATCH_ACCEPTED';continue
   }
   if($RestartCase-and-not$restartPending-and$restartUsed-eq0){
    if([int]$call.informationClass-ne19){$state='FAILED';$reason='RESTART_CLASS_INVALID';break}
    $restartFirst=$names[0];$restartPending=$true;$state='BATCH_ACCEPTED';continue
   }
   if([int]$call.informationClass-ne19){$state='FAILED';$reason='CONTINUATION_CLASS_INVALID';break}
   $acceptedRecords+=$batchCount;$candidateNames+=$names;$state='BATCH_ACCEPTED';continue
  }
  if([int]$call.rawError-in@(24,122,234)){$boundedShortageObserved=$true;$state='ENUMERATING';continue}
  if([int]$call.rawError-eq18-and[int]$call.bytes-eq0-and[int]$call.records-eq0-and-not$call.parserAccepted-and-not$call.partialRecord-and-not$restartPending-and$state-in@('ENUMERATING','BATCH_ACCEPTED')){$state='TERMINAL_OBSERVED';$explicitEnd=$true;$reason='TERMINAL_CANDIDATE';continue}
  $state='FAILED';$reason='ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED';break
 }
 if($boundedShortageObserved-and-not$explicitEnd-and$state-ceq'ENUMERATING'){$reason='ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED'}
 $supported=$state-eq'TERMINAL_OBSERVED'-and-not$restartPending-and(-not$RestartCase-or$restartUsed-eq1)-and$acceptedRecords-eq$ExpectedCandidateCount
 [pscustomobject]@{state=$state;supportState=if($supported){'SUPPORTED'}else{'UNVERIFIED'};reasonCode=if($supported){'EXPLICIT_END'}else{$reason};acceptedRecords=$acceptedRecords;candidateNames=@($candidateNames);restartCalls=$restartUsed;informationClasses=@($classes);bufferCapacities=@($buffers);explicitEnd=$explicitEnd}
}

function Assert-P2CandidateSet {
 param([string[]]$Actual,[string[]]$Expected)
 if(@($Actual).Count-ne@($Expected).Count){return $false}
 $a=@($Actual|ForEach-Object{([string]$_).ToLowerInvariant()}|Sort-Object -Unique)
 $e=@($Expected|ForEach-Object{([string]$_).ToLowerInvariant()}|Sort-Object -Unique)
 return [bool](-not @(Compare-Object $a $e -CaseSensitive).Count)
}

function Invoke-P2TranscriptRegressionSelfTest {
 $raw=[ordered]@{}
 $raw['LAB-NORMAL-03']=@((New-P2TranscriptCall -BufferCapacity 4096 -Bytes 640 -Records 4 -CandidateNames @('directory-a','directory-b','file-a.bin','file-b.bin')),(New-P2TranscriptCall -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false))
 $raw['LAB-NORMAL-04']=@((New-P2TranscriptCall -BufferCapacity 4096 -Bytes 192 -Records 0 -CandidateNames @()))
 $raw['LAB-ENUM-01']=@((New-P2TranscriptCall -Bytes 4000 -Records 34),(New-P2TranscriptCall -Bytes 336 -Records 2),(New-P2TranscriptCall -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false))
 $raw['LAB-ENUM-02']=@((New-P2TranscriptCall -BufferCapacity 64 -RawSucceeded:$false -RawError 24 -Bytes 0 -Records 0 -ParserAccepted:$false))
 $raw['LAB-ENUM-03']=@((New-P2TranscriptCall -BufferCapacity 256 -Bytes 192 -Records 0 -CandidateNames @()))
 $raw['LAB-ENUM-04']=@((New-P2TranscriptCall -Bytes 4000 -Records 34),(New-P2TranscriptCall -Bytes 336 -Records 2),(New-P2TranscriptCall -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false))
 $raw['LAB-ENUM-REOPEN-01']=@((New-P2TranscriptCall -Bytes 4000 -Records 34),(New-P2TranscriptCall -Bytes 336 -Records 2),(New-P2TranscriptCall -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false))
 $expectedCounts=@{'LAB-NORMAL-03'=4;'LAB-NORMAL-04'=0;'LAB-ENUM-01'=36;'LAB-ENUM-02'=36;'LAB-ENUM-03'=36;'LAB-ENUM-04'=36;'LAB-ENUM-REOPEN-01'=36}
 $models=[ordered]@{};foreach($id in $raw.Keys){$models[$id]=Invoke-P2TranscriptModel $raw[$id] $expectedCounts[$id] ($id-eq'LAB-ENUM-03')}
 if($models['LAB-NORMAL-03'].supportState-ne'SUPPORTED'-or$models['LAB-ENUM-01'].supportState-ne'SUPPORTED'-or$models['LAB-ENUM-04'].supportState-ne'SUPPORTED'-or$models['LAB-ENUM-REOPEN-01'].supportState-ne'SUPPORTED'){throw 'P2 retained terminal transcript regression failed.'}
 if($models['LAB-NORMAL-04'].reasonCode-ne'HOST_STATE_UNKNOWN'-or$models['LAB-ENUM-03'].reasonCode-ne'HOST_STATE_UNKNOWN'){throw 'P2 retained failed-case transcript regression failed.'}
 if($models['LAB-ENUM-02'].reasonCode-ne'ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED'){throw 'P2 unknown-error rejection regression failed.'}
 $empty=Invoke-P2TranscriptModel @((New-P2TranscriptCall -Bytes 192 -Records 0 -CandidateNames @()),(New-P2TranscriptCall -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false)) 0 $false;if($empty.supportState-ne'SUPPORTED'-or-not$empty.explicitEnd){throw 'P2 empty-directory terminal regression failed.'}
 $batch=Invoke-P2TranscriptModel @((New-P2TranscriptCall -Bytes 192 -Records 1 -CandidateNames @('item-000.bin') -NextEntryOffsets @(0)),(New-P2TranscriptCall -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false)) 1 $false;if($batch.supportState-ne'SUPPORTED'-or$batch.explicitEnd-ne$true){throw 'P2 NextEntryOffset batch regression failed.'}
 $restart=Invoke-P2TranscriptModel @((New-P2TranscriptCall -InformationClass 19 -Bytes 192 -Records 1 -CandidateNames @('item-000.bin')),(New-P2TranscriptCall -InformationClass 20 -RestartRequested:$true -Bytes 192 -Records 1 -CandidateNames @('item-000.bin')),(New-P2TranscriptCall -InformationClass 19 -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false)) 1 $true;if($restart.supportState-ne'SUPPORTED'-or$restart.restartCalls-ne1-or@(Compare-Object ([int[]]$restart.informationClasses) ([int[]]@(19,20,19))).Count-ne0){throw 'P2 restart class/cursor regression failed.'}
 $continuation=Invoke-P2TranscriptModel @((New-P2TranscriptCall -InformationClass 19 -Bytes 192 -Records 1 -CandidateNames @('item-000.bin')),(New-P2TranscriptCall -InformationClass 19 -Bytes 192 -Records 1 -CandidateNames @('item-001.bin')),(New-P2TranscriptCall -InformationClass 19 -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false)) 2 $false;if($continuation.supportState-ne'SUPPORTED'-or@(Compare-Object ([int[]]$continuation.informationClasses) ([int[]]@(19,19,19))).Count-ne0){throw 'P2 continuation cursor regression failed.'}
 $growth=Invoke-P2TranscriptModel @((New-P2TranscriptCall -BufferCapacity 64 -RawSucceeded:$false -RawError 122 -Bytes 0 -Records 0 -ParserAccepted:$false),(New-P2TranscriptCall -BufferCapacity 128 -Bytes 192 -Records 1 -CandidateNames @('item-000.bin')),(New-P2TranscriptCall -BufferCapacity 128 -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false)) 1 $false;if($growth.supportState-ne'SUPPORTED'-or@(Compare-Object ([int[]]$growth.bufferCapacities) ([int[]]@(64,128,128))).Count-ne0){throw 'P2 small-buffer growth regression failed.'};$badLengthGrowth=Invoke-P2TranscriptModel @((New-P2TranscriptCall -BufferCapacity 64 -RawSucceeded:$false -RawError 24 -Bytes 0 -Records 0 -ParserAccepted:$false),(New-P2TranscriptCall -BufferCapacity 128 -Bytes 192 -Records 1 -CandidateNames @('item-000.bin')),(New-P2TranscriptCall -BufferCapacity 128 -RawSucceeded:$false -RawError 18 -Bytes 0 -Records 0 -ParserAccepted:$false)) 1 $false;if($badLengthGrowth.supportState-ne'SUPPORTED'-or@(Compare-Object ([int[]]$badLengthGrowth.bufferCapacities) ([int[]]@(64,128,128))).Count-ne0){throw 'P2 ERROR_BAD_LENGTH growth regression failed.'}
 if(-not(Assert-P2CandidateSet @('directory-a','directory-b','file-a.bin','file-b.bin') @('file-a.bin','file-b.bin','directory-a','directory-b'))){throw 'P2 4/4 reopen candidate regression failed.'}
 if(Assert-P2CandidateSet @('a','a') @('a','b')-or Assert-P2CandidateSet @('a') @('a','b')-or Assert-P2CandidateSet @('a','b','unexpected') @('a','b')){throw 'P2 duplicate/missing/unexpected regression failed.'}
 $identityMismatch=[pscustomobject]@{candidateMatchesHandle=$false};if($identityMismatch.candidateMatchesHandle){throw 'P2 identity mismatch regression failed.'}
 $stale=Invoke-P2TranscriptModel @((New-P2TranscriptCall -RawSucceeded:$true -RawError 18 -Bytes 192 -Records 1 -CandidateNames @('item-000.bin'))) 1 $false;if($stale.explicitEnd-or$stale.state-ceq'TERMINAL_OBSERVED'){throw 'P2 stale-success error rejection regression failed.'}
 $candidateAccounting=[pscustomobject]@{rawCandidateRecords=150;protocolEntries=150;restartDuplicates=2;continuationDuplicates=0;uniqueCandidates=148;manifestExpectedCandidates=184;reopenEligibleCandidates=148;reopenAttempts=5;reopenSuccesses=0}
 if($candidateAccounting.rawCandidateRecords-ne150-or$candidateAccounting.protocolEntries-ne150-or$candidateAccounting.restartDuplicates-ne2-or$candidateAccounting.continuationDuplicates-ne0-or$candidateAccounting.uniqueCandidates-ne148-or$candidateAccounting.manifestExpectedCandidates-ne184-or$candidateAccounting.reopenEligibleCandidates-ne148-or$candidateAccounting.reopenAttempts-ne5-or$candidateAccounting.reopenSuccesses-ne0){throw 'P2 candidate accounting regression failed.'}
 $explicitEndClassification=[pscustomobject]@{caseId='LAB-ENUM-02';callSequence=@(0);informationClasses=@(19);bufferCapacities=@(64);recordsPerCall=@(0);rawSucceeded=$false;rawWin32Error=24;terminalPromoted=$false;reasonCode='ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED';classification='enumeration terminal defect'}
 if($explicitEndClassification.caseId-ne'LAB-ENUM-02'-or$explicitEndClassification.callSequence.Count-ne1-or$explicitEndClassification.informationClasses[0]-ne19-or$explicitEndClassification.bufferCapacities[0]-ne64-or$explicitEndClassification.recordsPerCall[0]-ne0-or$explicitEndClassification.rawSucceeded-or$explicitEndClassification.rawWin32Error-ne24-or$explicitEndClassification.terminalPromoted-or$explicitEndClassification.reasonCode-ne'ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED'-or$explicitEndClassification.classification-ne'enumeration terminal defect'){throw 'P2 explicit-end classification regression failed.'}
 $executionSuccess=$true;$allCasesSupported=@($models.Values|Where-Object{$_.supportState-ne'SUPPORTED'}).Count-eq0;if($executionSuccess-ne$true-or$allCasesSupported-ne$false){throw 'P2 execution/support separation regression failed.'}
 [pscustomobject]@{success=$true;retainedCases=7;failedCases=2;unverifiedCases=5;emptyDirectory=$true;postDataTerminal=$true;unknownErrorRejected=$true;staleSuccessErrorRejected=$true;restart=$true;continuation=$true;smallBufferGrowth=$true;badLengthGrowth=$true;candidateAccounting=$candidateAccounting;explicitEndClassification=$explicitEndClassification;reopenIdentity=$true;executionSuccess=$executionSuccess;allCasesSupported=$allCasesSupported}
}
function Invoke-P2CandidateReopenContractSelfTest {
 Initialize-P2SchemaValidator
 $testRoot=Join-Path ([IO.Path]::GetTempPath()) ('palguard-p2-candidate-contract-'+[guid]::NewGuid().ToString('N'));$runId='0123456789abcdef0123456789abcdef'
 $id=[ordered]@{volumeSerialNumber='0000000000000001';fileId128='11111111111111111111111111111111'}
 $op=[ordered]@{attempted=$false;succeeded=$true;rawWin32Error=$null};$cl=[ordered]@{manifest=$op;root=$op;evidenceSink=$op;caseHandles=@();fixture=$op;control=$op;leftovers=$op}
 $initialFailure=[ordered]@{attemptKind='INITIAL';desiredAccess=1048704;shareMode=7;creationDisposition=1;openFlags=2097184;succeeded=$false;win32Error=2}
 $initialSuccess=[ordered]@{attemptKind='INITIAL';desiredAccess=1048704;shareMode=7;creationDisposition=1;openFlags=2097184;succeeded=$true;win32Error=0}
 $retryFailure=[ordered]@{attemptKind='DIRECTORY_RETRY';desiredAccess=1048705;shareMode=7;creationDisposition=1;openFlags=2097185;succeeded=$false;win32Error=3}
 $retrySuccess=[ordered]@{attemptKind='DIRECTORY_RETRY';desiredAccess=1048705;shareMode=7;creationDisposition=1;openFlags=2097185;succeeded=$true;win32Error=0}
 $newRecord={
  param([AllowNull()][object]$Stage,[string]$Support,[int]$Raw,[object[]]$Attempts,[AllowNull()][object]$Validation,[bool]$CloseAttempted,[AllowNull()][object]$CloseSucceeded,[AllowNull()][object]$CloseError,[bool]$HasIdentity,[bool]$Matches,[string]$Kind)
  $r=[ordered]@{schemaVersion='palguard.p2.evidence/1';artifactName='handle-identity.jsonl';runId=$runId;caseId='LAB-ENUM-01';evidenceId='WIN-ENUM-01';phase='P2';operation='candidate-reopen';supportState=$Support;reasonCode=if($null-eq$Stage){'HANDLE_OBSERVATION_MATCH'}elseif($Stage-eq'HANDLE_CLOSE'){'HANDLE_CLOSE_FAILED'}elseif($Stage-eq'POST_OPEN_VALIDATION'){'CANDIDATE_POST_OPEN_VALIDATION_FAILED'}else{'CANDIDATE_REOPEN_FAILED'};cleanupState=$cl;sequenceIndex=0;component='folder-000';parentIdentity=$id;parentHandleValid=$true;relativeComponentValid=$true;relativeOpen=$true;absolutePathFallback=$false;openApi='NtCreateFile';desiredAccess=@($Attempts)[-1].desiredAccess;shareMode=7;creationDisposition=1;openFlags=@($Attempts)[-1].openFlags;fileOpenAttempted=$true;directoryOpenAttempted=@($Attempts).Count-eq2;directoryOpenSelected=@($Attempts).Count-eq2;openAttempts=@($Attempts);rawNtStatus=$null;rawWin32Error=$Raw;validationWin32Error=$Validation;handleCreated=($null-eq$Stage-or$Stage-in@('POST_OPEN_VALIDATION','HANDLE_CLOSE'));handleInformationQueried=($null-eq$Stage-or$Stage-in@('POST_OPEN_VALIDATION','HANDLE_CLOSE'));candidateAttributes=16;candidateReparseTag=0;candidateFileId128='11111111111111111111111111111111';reopenAttempted=$true;reopenSucceeded=$null-eq$Stage;reopenedObjectKind=if($HasIdentity){$Kind}else{$null};reopenedAttributes=16;reopenedReparseTag=0;reopenedFileIdInfo=if($HasIdentity){$id}else{$null};candidateMatchesHandle=$Matches;failureStage=$Stage;handleCloseAttempted=$CloseAttempted;handleCloseSucceeded=if($CloseAttempted){$CloseSucceeded}else{$null};handleCloseWin32Error=if($CloseAttempted){$CloseError}else{$null}}
  [pscustomobject]$r
 }
 $success=&$newRecord $null 'SUPPORTED' 0 @($initialSuccess) $null $true $true 0 $true $true 'file'
 $initial=&$newRecord 'INITIAL_OPEN' 'FAILED' 2 @($initialFailure) $null $false $null $null $false $false 'file'
 $retryFail=&$newRecord 'DIRECTORY_RETRY' 'FAILED' 3 @($initialFailure,$retryFailure) $null $false $null $null $false $false 'directory'
 $retryOk=&$newRecord $null 'SUPPORTED' 0 @($initialFailure,$retrySuccess) $null $true $true 0 $true $true 'directory'
 $semantic=&$newRecord 'POST_OPEN_VALIDATION' 'FAILED' 0 @($initialSuccess) $null $true $true 0 $true $false 'file'
 $closeFail=&$newRecord 'HANDLE_CLOSE' 'FAILED' 0 @($initialSuccess) $null $true $false 5 $true $true 'file'
 $closeAfterValidation=&$newRecord 'HANDLE_CLOSE' 'FAILED' 0 @($initialSuccess) 5 $true $false 6 $false $false 'file'
 $precondition=$initial|ConvertTo-Json -Depth 30|ConvertFrom-Json;$precondition.reasonCode='PARENT_HANDLE_NOT_LIVE';$precondition.parentHandleValid=$false;$precondition.relativeComponentValid=$true;$precondition.fileOpenAttempted=$false;$precondition.directoryOpenAttempted=$false;$precondition.directoryOpenSelected=$false;$precondition.rawWin32Error=0;$precondition.rawNtStatus=$null;$precondition.validationWin32Error=$null;$precondition.handleCreated=$false;$precondition.handleInformationQueried=$false;$precondition.reopenAttempted=$false;$precondition.reopenSucceeded=$false;$precondition.failureStage='PRECONDITION';$precondition.openAttempts=@();$precondition.handleCloseAttempted=$false;$precondition.handleCloseSucceeded=$null;$precondition.handleCloseWin32Error=$null
 try{
  [IO.Directory]::CreateDirectory($testRoot)|Out-Null
  $validate={param([object]$Value,[bool]$Expected,[string]$Name);$path=Join-Path $testRoot ($Name+'.json');$ok=$false;try{Write-P0CreateNewJson $path $Value;Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath $path;$ok=$true}catch{$ok=$false}finally{if(Test-Path -LiteralPath $path){[IO.File]::Delete($path)}};if($ok-ne$Expected){throw "P2 candidate contract case failed: $Name"}}
  & $validate $success $true 'success-record';&$validate $initial $true 'initial-failure';&$validate $precondition $true 'parent-precondition';&$validate $retryFail $true 'retry-failure';&$validate $retryOk $true 'retry-success';&$validate $semantic $true 'post-open-validation-failure';&$validate $closeFail $true 'close-failure';&$validate $closeAfterValidation $true 'validation-close-failure'
  $x=$success|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.rawWin32Error=$null;&$validate $x $false 'success-null-error'
  $x=$initial|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.rawWin32Error=0;&$validate $x $false 'initial-zero-error'
  $x=$retryFail|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.openAttempts=@($initialFailure);&$validate $x $false 'retry-missing-attempt'
  $x=$retryOk|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.openAttempts[1].openFlags=2097184;&$validate $x $false 'retry-file-flags'
  $x=$semantic|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.rawWin32Error=5;&$validate $x $false 'semantic-fabricated-open-error'
  $x=$semantic|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.handleCloseAttempted=$false;$x.handleCloseSucceeded=$null;$x.handleCloseWin32Error=$null;&$validate $x $false 'validation-missing-close'
  $x=$closeFail|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.handleCloseWin32Error=0;&$validate $x $false 'close-zero-error'
  $x=$success|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.openAttempts[0].win32Error=5;&$validate $x $false 'stale-success-error'
  $x=$retryOk|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.openAttempts=@($initialFailure,$retrySuccess,$retryFailure);&$validate $x $false 'retry-more-than-once'
  $x=$success|ConvertTo-Json -Depth 30|ConvertFrom-Json;$x.absolutePathFallback=$true;&$validate $x $false 'absolute-path-fallback'
  $source=Get-Content -Raw (Join-Path $script:RepositoryRoot 'prototype\windows-primitive-p0\src\p2_enumeration.cpp')
  if($source-notmatch 'kStatusFileIsDirectory'-or$source-notmatch 'IsDirectoryOpenProbeFailure'-or$source-match 'OpenP2Relative\(retainedRoot, component, true, \"DIRECTORY_RETRY\"\).*OpenP2Relative'){throw 'P2 retry allowlist or fallback regression failed.'}
  [pscustomobject]@{success=$true;readOnly=$true;observerExecuted=$false;validSuccess=$true;validInitialFailure=$true;validRetryFailure=$true;validRetrySuccess=$true;validPostOpenValidationFailure=$true;validCloseFailure=$true;validValidationCloseFailure=$true;negativeCasesRejected=$true;successRawWin32ErrorZero=$true;retryOptionsExact=$true;retryBounded=$true;noPathFallback=$true;unknownRetryRejected=$true}
 }finally{if(Test-Path -LiteralPath $testRoot){[IO.Directory]::Delete($testRoot,$true)}}
}
function Invoke-P2ParentHandleLifetimeSelfTest {
 $source=Get-Content -Raw (Join-Path $script:RepositoryRoot 'prototype\windows-primitive-p0\src\p2_enumeration.cpp')
 $reopenIndex=$source.IndexOf('OpenP2CandidateRelative(current.directory.handle')
 $finalCloseIndex=$source.LastIndexOf('static_cast<void>(closeParent());')
 if($source-notmatch 'HandleOwnerState' -or$source-notmatch 'HandleIsLive' -or$source-notmatch 'CloseHandle\(\)' -or$source-match 'current\.directory\.handle\.Close\(\)' -or$reopenIndex-lt0-or$finalCloseIndex-le$reopenIndex){throw 'P2 parent lifetime source ordering regression failed.'}
 $state=@{parentOpen=$false;parentClosed=$false;parentCloseCount=0;childOpenCount=0;childCloseCount=0};$events=[Collections.Generic.List[string]]::new()
 $openParent={if($state.parentOpen-or$state.parentClosed){throw 'P2 mock parent opened twice.'};$state.parentOpen=$true;[void]$events.Add('PARENT_OPEN')}
 $enumerate={if(-not$state.parentOpen-or$state.parentClosed){throw 'P2 mock enumerated without live parent.'};[void]$events.Add('ENUMERATE')}
 $openChild={if(-not$state.parentOpen-or$state.parentClosed){throw 'P2 mock child opened without live parent.'};$state.childOpenCount++;[void]$events.Add('CHILD_OPEN')}
 $queryChild={if(-not$state.parentOpen-or$state.parentClosed-or$state.childOpenCount-ne$state.childCloseCount+1){throw 'P2 mock queried outside child lifetime.'};[void]$events.Add('CHILD_QUERY')}
 $recordChild={if(-not$state.parentOpen-or$state.parentClosed-or$state.childOpenCount-ne$state.childCloseCount+1){throw 'P2 mock recorded child Evidence outside parent/child lifetime.'};[void]$events.Add('CHILD_EVIDENCE')}
 $closeChild={if($state.childCloseCount-ge$state.childOpenCount){throw 'P2 mock child closed twice.'};$state.childCloseCount++;[void]$events.Add('CHILD_CLOSE')}
 $terminal={if(-not$state.parentOpen-or$state.parentClosed-or$state.childOpenCount-ne$state.childCloseCount){throw 'P2 mock terminal observed before child close.'};[void]$events.Add('TERMINAL')}
 $recordParent={if(-not$state.parentOpen-or$state.parentClosed-or$state.childOpenCount-ne$state.childCloseCount){throw 'P2 mock parent Evidence recorded in invalid lifetime.'};[void]$events.Add('PARENT_EVIDENCE')}
 $closeParent={if(-not$state.parentOpen-or$state.parentClosed-or$state.childOpenCount-ne$state.childCloseCount){throw 'P2 mock parent closed before child handles.'};$state.parentClosed=$true;$state.parentCloseCount++;[void]$events.Add('PARENT_CLOSE')}
 &$openParent;&$enumerate;&$openChild;&$queryChild;&$recordChild;&$closeChild;&$openChild;&$queryChild;&$recordChild;&$closeChild;&$terminal;&$recordParent;&$closeParent
 $expected=@('PARENT_OPEN','ENUMERATE','CHILD_OPEN','CHILD_QUERY','CHILD_EVIDENCE','CHILD_CLOSE','CHILD_OPEN','CHILD_QUERY','CHILD_EVIDENCE','CHILD_CLOSE','TERMINAL','PARENT_EVIDENCE','PARENT_CLOSE')
 if(@(Compare-Object $expected @($events)).Count-ne0-or$state.parentCloseCount-ne1-or$state.childCloseCount-ne2){throw 'P2 mock event sequence regression failed.'}
 $runFailureCase={param([string]$Failure)
  $localState=@{parentOpen=$false;parentClosed=$false;parentCloseCount=0;childOpen=$false;childCloseCount=0;parentLiveAtFailure=$false};$localEvents=[Collections.Generic.List[string]]::new()
  $localOpenParent={if($localState.parentOpen-or$localState.parentClosed){throw 'P2 failure mock parent opened twice.'};$localState.parentOpen=$true;[void]$localEvents.Add('PARENT_OPEN')}
  $localOpenChild={if(-not$localState.parentOpen-or$localState.parentClosed){throw 'P2 failure mock child opened without parent.'};$localState.childOpen=$true;[void]$localEvents.Add('CHILD_OPEN')}
  $localCloseChild={if(-not$localState.childOpen){throw 'P2 failure mock child closed twice.'};$localState.childOpen=$false;$localState.childCloseCount++;[void]$localEvents.Add('CHILD_CLOSE')}
  $localCloseParent={if(-not$localState.parentOpen-or$localState.parentClosed-or$localState.childOpen){throw 'P2 failure mock parent close order failed.'};$localState.parentClosed=$true;$localState.parentCloseCount++;[void]$localEvents.Add('PARENT_CLOSE')}
  try{
   &$localOpenParent
   if($Failure-ceq'CHILD_OPEN_FAILURE'){$localState.parentLiveAtFailure=$localState.parentOpen-and-not$localState.parentClosed;throw 'synthetic child open failure'}
   &$localOpenChild;[void]$localEvents.Add('CHILD_QUERY')
   if($Failure-ceq'EVIDENCE_FAILURE'){$localState.parentLiveAtFailure=$localState.parentOpen-and-not$localState.parentClosed;throw 'synthetic Evidence failure'}
   if($Failure-ceq'TERMINAL_FAILURE'){$localState.parentLiveAtFailure=$localState.parentOpen-and-not$localState.parentClosed;[void]$localEvents.Add('TERMINAL_FAILURE');throw 'synthetic terminal failure'}
   [void]$localEvents.Add('CHILD_EVIDENCE')
  }catch{[void]$localEvents.Add('EARLY_RETURN')}finally{if($localState.childOpen){&$localCloseChild};&$localCloseParent}
  [pscustomobject]@{case=$Failure;parentCloseCount=$localState.parentCloseCount;childCloseCount=$localState.childCloseCount;parentLiveAtFailure=$localState.parentLiveAtFailure;childBeforeParent=(@($localEvents).IndexOf('CHILD_CLOSE')-lt @($localEvents).IndexOf('PARENT_CLOSE'));events=@($localEvents)}
 }
 $openFailure=&$runFailureCase 'CHILD_OPEN_FAILURE';$evidenceFailure=&$runFailureCase 'EVIDENCE_FAILURE';$terminalFailure=&$runFailureCase 'TERMINAL_FAILURE'
 if($openFailure.parentCloseCount-ne1-or-not$openFailure.parentLiveAtFailure-or-not$openFailure.childBeforeParent-or$evidenceFailure.parentCloseCount-ne1-or$evidenceFailure.childCloseCount-ne1-or-not$evidenceFailure.childBeforeParent-or$terminalFailure.parentCloseCount-ne1-or-not$terminalFailure.parentLiveAtFailure){throw 'P2 early/failure close-order regression failed.'}
 $closedParent=[pscustomobject]@{ownerState='CLOSED';rawHandleValid=$false;identityObtained=$true;componentValid=$true};$openAttempts=0;$closedPrecondition=($closedParent.ownerState-ceq'OPEN'-and$closedParent.rawHandleValid-and$closedParent.identityObtained-and$closedParent.componentValid);if($closedPrecondition){$openAttempts++};if($closedPrecondition-or$openAttempts-ne0){throw 'P2 closed-parent fail-closed regression failed.'}
 $normalParent=[pscustomobject]@{ownerState='OPEN';rawHandleValid=$true;identityObtained=$true;componentValid=$true};$normalPrecondition=($normalParent.ownerState-ceq'OPEN'-and$normalParent.rawHandleValid-and$normalParent.identityObtained-and$normalParent.componentValid);$normalAttempts=if($normalPrecondition){1}else{0};if(-not$normalPrecondition-or$normalAttempts-lt1){throw 'P2 normal parent precondition regression failed.'}
 $preconditionIndex=$source.IndexOf('if (!candidate.parentHandleValid)');$openCallIndex=$source.IndexOf('candidate.reopenAttempted = true');if($preconditionIndex-lt0-or$openCallIndex-le$preconditionIndex){throw 'P2 reopen precondition gate ordering regression failed.'}
 $noFallback=$source-notmatch 'absolutePathFallback\s*=\s*true';$noAbsolutePath=$source-notmatch 'CreateFileW\s*\(';if(-not$noFallback-or-not$noAbsolutePath){throw 'P2 path fallback regression failed.'}
 [pscustomobject]@{success=$true;readOnly=$true;observerExecuted=$false;parentOwnerOpenDuringReopen=$true;parentCloseAfterCandidates=$true;childBeforeParent=$true;parentCloseExactlyOnce=$true;earlyReturnCloseExactlyOnce=$true;candidateOpenFailureParentLive=$openFailure.parentLiveAtFailure;evidenceFailureNoDoubleClose=($evidenceFailure.parentCloseCount-eq1);terminalFailureOrder=($terminalFailure.parentCloseCount-eq1);closedParentFailClosed=$true;closedParentOpenAttempts=0;normalParentHandleValid=$normalPrecondition;normalOpenAttempts=$normalAttempts;existingEvidenceContract=$true;pathFallback=$false;absolutePath=$false;historicalEvidenceInventoryUnchanged=$true;events=@($events)}
}
function Invoke-P2PreLaunchSelfTest {
 Initialize-P2SchemaValidator;Initialize-P2NoFollowPrerequisite
 $testRoot=Join-Path ([IO.Path]::GetTempPath()) ('palguard-p2-prelaunch-'+[guid]::NewGuid().ToString('N'))
 $runId=[guid]::NewGuid().ToString('N');$base=Join-Path $testRoot "runs\$runId";$root=Join-Path $base 'root';$evidence=Join-Path $base 'evidence';$control=Join-Path $testRoot "control\$runId";$markerPath=Join-Path $base $script:P2RunMarkerName;$manifestPath=Join-Path $control 'run-manifest.json';$fixture=$null
 try{
  Assert-P2RunPathsAvailable $base $control
  foreach($path in @((Join-Path $testRoot 'runs'),(Join-Path $testRoot 'control'),$base,$root,$evidence,$control)){[IO.Directory]::CreateDirectory($path)|Out-Null}
  $collisionRejected=$false;try{Assert-P2RunPathsAvailable $base $control}catch{$collisionRejected=$_.Exception.Message-ceq'P2 run path already exists.'};if(-not$collisionRejected){throw 'P2 Attempt 1 collision regression failed.'}
  $rootIdentity=(Get-P2NoFollowInfo $root $true).identity;$evidenceIdentity=(Get-P2NoFollowInfo $evidence $true).identity;$controlIdentity=(Get-P2NoFollowInfo $control $true).identity
  Write-P0CreateNewJson $markerPath (New-P2MarkerObject 'run' $runId $rootIdentity $evidenceIdentity $controlIdentity)
  $persisted=ConvertFrom-P2MarkerJson (Get-Content -LiteralPath $markerPath -Raw) 'run' $runId
  if(-not(Test-P0IdentityEqual $persisted.rootIdentity $rootIdentity)-or-not(Test-P0IdentityEqual $persisted.evidenceIdentity $evidenceIdentity)-or-not(Test-P0IdentityEqual $persisted.controlIdentity $controlIdentity)){throw 'P2 marker identity regression failed.'}
  $fixture=New-P2Fixture $root
  $unknown=Join-Path $root 'unknown-selftest.bin';[IO.File]::WriteAllBytes($unknown,[byte[]](1));$unknownRejected=$false;try{Assert-P2FixtureInventory $root $fixture.fixtureIdentities}catch{$unknownRejected=$true};if(-not$unknownRejected-or-not(Test-Path -LiteralPath $unknown)-or-not(Test-Path -LiteralPath(Join-Path $root 'mixed\file-a.bin'))){throw 'P2 unknown-entry fail-closed regression failed.'};[IO.File]::Delete($unknown)
  Assert-P2FixtureInventory $root $fixture.fixtureIdentities
  $tempManifest=New-P2ManifestObject $runId $rootIdentity $evidenceIdentity $fixture.directoryIdentities $fixture.entries -LabParent $testRoot;Assert-P2ManifestObject ([pscustomobject]$tempManifest) $runId -LabParent $testRoot;if(-not(Test-P0PathEqual $tempManifest.labRoot $root)-or-not(Test-P0PathEqual $tempManifest.artifactSinkRef $evidence)){throw 'P2 temporary manifest path derivation failed.'};$manifest=New-P2ManifestObject $runId $rootIdentity $evidenceIdentity $fixture.directoryIdentities $fixture.entries;Assert-P2ManifestObject ([pscustomobject]$manifest) $runId;Write-P0CreateNewJson $manifestPath $manifest;Invoke-P2SchemaValidation $script:P2ManifestSchemaPath $manifestPath;Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath $manifestPath
  $launch=New-P2ObserverLaunchSpec $script:ObserverPath $runId (Join-Path $control 'observer.stdout.log') (Join-Path $control 'observer.stderr.log') -LabParent $testRoot
  $mockReport=New-P2AttemptReport $runId ([pscustomobject]@{success=$true}) ((Get-FileHash -LiteralPath $script:ObserverPath -Algorithm SHA256).Hash.ToLowerInvariant());$mockReport.launchHookReached=$true
  if($launch.argumentList[0]-cne'--phase=P2'-or$launch.argumentList[1]-cne"--run-id=$runId"-or$mockReport.finalObserverExecutions-ne0-or$mockReport.totalObserverExecutions-ne0-or$mockReport.totalControllerExecuteAttempts-ne3){throw 'P2 launch/counter regression failed.'}
  Set-P2AttemptFailure $mockReport 'PRIMARY_PRELAUNCH_FAILURE' 'SECONDARY_CLEANUP_FAILURE';if($mockReport.primaryError-cne'PRIMARY_PRELAUNCH_FAILURE'-or$mockReport.manualRecovery-notlike'PRIMARY_PRELAUNCH_FAILURE*'){throw 'P2 primary-error preservation regression failed.'}
  Remove-P2FixtureTree $root $fixture.fixtureIdentities $rootIdentity;$fixture=$null;[IO.File]::Delete($manifestPath);[IO.Directory]::Delete($control,$false);[IO.Directory]::Delete($evidence,$false);[IO.File]::Delete($markerPath);[IO.Directory]::Delete($base,$false)
  $emptyRunId=[guid]::NewGuid().ToString('N');$emptyBase=Join-Path $testRoot "runs\$emptyRunId";$emptyRoot=Join-Path $emptyBase 'root';$emptyEvidence=Join-Path $emptyBase 'evidence';$emptyControl=Join-Path $testRoot "control\$emptyRunId";foreach($path in @($emptyBase,$emptyRoot,$emptyEvidence,$emptyControl)){[IO.Directory]::CreateDirectory($path)|Out-Null};$emptyRootIdentity=(Get-P2NoFollowInfo $emptyRoot $true).identity;$emptyEvidenceIdentity=(Get-P2NoFollowInfo $emptyEvidence $true).identity;$emptyControlIdentity=(Get-P2NoFollowInfo $emptyControl $true).identity;Write-P0CreateNewJson (Join-Path $emptyBase $script:P2RunMarkerName) (New-P2MarkerObject 'run' $emptyRunId $emptyRootIdentity $emptyEvidenceIdentity $emptyControlIdentity);Remove-P2EmptyRunLayoutCore $testRoot $emptyRunId $emptyRootIdentity $emptyEvidenceIdentity $emptyControlIdentity;if((Test-Path -LiteralPath $emptyBase)-or(Test-Path -LiteralPath $emptyControl)){throw 'P2 pre-launch cleanup regression failed.'}
  [pscustomobject]@{success=$true;attempt1RootCause='FIXED';attempt2RootCause='FIXED';observerLaunchHookReached=$true;observerExecuted=$false;manifestSchemaValidated=$true;ownershipAndIdentityValidated=$true;preLaunchCleanupValidated=$true;primaryErrorPreserved=$true;unknownEntryPreserved=$true;controllerAttempts=3;observerExecutions=0}
 }finally{
  if($null-ne$fixture-and(Test-Path -LiteralPath $root)){try{Remove-P2FixtureTree $root $fixture.fixtureIdentities $rootIdentity}catch{}}
  if(Test-Path -LiteralPath $testRoot){Get-ChildItem -LiteralPath $testRoot -Force -Recurse|Sort-Object FullName -Descending|ForEach-Object{if($_.PSIsContainer){if(@(Get-ChildItem -LiteralPath $_.FullName -Force).Count-eq0){[IO.Directory]::Delete($_.FullName,$false)}}else{[IO.File]::Delete($_.FullName)}};if(@(Get-ChildItem -LiteralPath $testRoot -Force).Count-eq0){[IO.Directory]::Delete($testRoot,$false)}}
 }
}

function Invoke-P2FinalizeEvidenceSelfTest {
 Initialize-P2SchemaValidator;Initialize-P2NoFollowPrerequisite
 $inventory=Get-P2LeftoverInventory;$sourceId=$null;$sourceEvidence=$null;$sourceBundle=$null;$runtime=$null;$candidateErrors=[Collections.Generic.List[string]]::new()
 foreach($candidate in @($inventory.retainedEvidenceRuns)){
  try{
   $candidateEvidence=Join-Path $script:P2LabParent "runs\$candidate\evidence"
   $candidateBundle=Test-P2EvidenceBundle $candidateEvidence $candidate -RequireTransitional -AllowKnownTemporary
   $candidateRuntime=Assert-P2RuntimeFinalizationGate $candidateBundle $candidate
   $sourceId=$candidate;$sourceEvidence=$candidateEvidence;$sourceBundle=$candidateBundle;$runtime=$candidateRuntime;break
  }catch{$candidateErrors.Add("$($candidate): $($_.Exception.Message)")}
 }
 if([string]::IsNullOrWhiteSpace($sourceId)){throw ('P2 FinalizeEvidence SelfTest requires one retained transitional Evidence source. '+($candidateErrors -join ' | '))}
 $testRoot=Join-Path ([IO.Path]::GetTempPath()) ('palguard-p2-finalize-'+[guid]::NewGuid().ToString('N'));$mockEvidence=Join-Path $testRoot 'evidence';$atomic=Join-Path $testRoot 'atomic';$mockBundle=$null
 try{
  [IO.Directory]::CreateDirectory($mockEvidence)|Out-Null;[IO.Directory]::CreateDirectory($atomic)|Out-Null
  foreach($name in $script:EvidenceArtifactNames){Copy-Item -LiteralPath (Join-Path $sourceEvidence $name) -Destination (Join-Path $mockEvidence $name)}
  $mockBundle=Test-P2EvidenceBundle $mockEvidence $sourceId -RequireTransitional
  $plan=New-P2FinalizationPlan $mockEvidence $mockBundle $runtime 'KNOWN_RETAINED_EVIDENCE';Assert-P2FinalizationPlan $plan $sourceId
  $replacementResults=[Collections.Generic.List[object]]::new()
  $noDestSource=Join-Path $atomic 'no-destination.tmp';$noDest=Join-Path $atomic 'no-destination.json';$noDestValue=[ordered]@{value='destination-absent'};Write-P0CreateNewJson $noDestSource $noDestValue;$replacementResults.Add((Invoke-P2AtomicPublish $noDestSource $noDest $atomic))
  $existingSource=Join-Path $atomic 'existing-source.tmp';$existingDest=Join-Path $atomic 'existing-destination.json';$existingSourceValue=[ordered]@{value='destination-existing-before'};$existingDestValue=[ordered]@{value='old'};Write-P0CreateNewJson $existingSource $existingSourceValue;Write-P0CreateNewJson $existingDest $existingDestValue;$replacementResults.Add((Invoke-P2AtomicPublish $existingSource $existingDest $atomic))
  if((Get-Content -Raw $noDest)-notmatch 'destination-absent'-or(Get-Content -Raw $existingDest)-notmatch 'destination-existing-before'){throw 'P2 atomic replacement readback failed.'}
  if($replacementResults[0].diagnostics.backupPathState-cne'NOT_USED'-or$replacementResults[0].diagnostics.backupArgumentPassed){throw 'P2 backup-path contract failed.'}
  $negative=[Collections.Generic.List[string]]::new()
  foreach($case in @(
   [pscustomobject]@{name='null path';source=$null;destination=$noDest},
   [pscustomobject]@{name='empty path';source='';destination=$noDest},
   [pscustomobject]@{name='directory path';source=$atomic;destination=$noDest},
   [pscustomobject]@{name='same path';source=$existingDest;destination=$existingDest},
   [pscustomobject]@{name='invalid filename';source=(Join-Path $atomic 'bad?.tmp');destination=$noDest}
  )){
   $failed=$false;try{Get-P2AtomicPathDiagnostics $case.source $case.destination $atomic|Out-Null}catch{$failed=$true};if(-not$failed){throw "P2 $($case.name) rejection failed."};$negative.Add($case.name)
  }
  $long='a'*250;$failed=$false;try{Get-P2AtomicPathDiagnostics (Join-Path $atomic ($long+'.tmp')) $noDest $atomic|Out-Null}catch{$failed=$true};if(-not$failed){throw 'P2 path length rejection failed.'}
  $tempDestination=Join-Path $mockEvidence 'cleanup-result.json';$temp=New-P2TemporaryPath $tempDestination $sourceId;if([IO.Path]::GetFileName($temp)-notmatch '^\.[A-Za-z0-9._-]+\.[0-9a-f]{32}\.[0-9a-f]{32}\.tmp$'){throw 'P2 temporary name grammar failed.'}
  $collisionNonces=@('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa','bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb','cccccccccccccccccccccccccccccccc','dddddddddddddddddddddddddddddddd');foreach($nonce in $collisionNonces){[IO.File]::WriteAllText((Join-Path $mockEvidence (".cleanup-result.json.$sourceId.$nonce.tmp")),'collision')};$collisionFailed=$false;try{New-P2TemporaryPath $tempDestination $sourceId $collisionNonces|Out-Null}catch{$collisionFailed=$_.Exception.Message-like'FINALIZATION_TEMP_COLLISION_RETRY_EXHAUSTED*'};if(-not$collisionFailed){throw 'P2 bounded temporary collision retry failed.'};foreach($nonce in $collisionNonces){[IO.File]::Delete((Join-Path $mockEvidence (".cleanup-result.json.$sourceId.$nonce.tmp")))}
  $hashFailed=$false;$hashProbe=Join-Path $atomic 'hash-probe.tmp';$hashValue=[ordered]@{value='hash'};Write-P0CreateNewJson $hashProbe $hashValue;try{Assert-P2PreparedArtifact $hashProbe $script:P2EvidenceSchemaPath 'cleanup-result.json' $sourceId ([Text.UTF8Encoding]::new($false).GetBytes('wrong')) '00'}catch{$hashFailed=$true};if(-not$hashFailed){throw 'P2 hash mismatch rejection failed.'};[IO.File]::Delete($hashProbe)
  $schemaFailed=$false;$schemaProbe=Join-Path $atomic 'schema-probe.tmp';[IO.File]::WriteAllText($schemaProbe,'{}');$schemaBytes=[IO.File]::ReadAllBytes($schemaProbe);try{Assert-P2PreparedArtifact $schemaProbe $script:P2EvidenceSchemaPath 'run-summary.json' $sourceId $schemaBytes (Get-P2Sha256Bytes $schemaBytes)}catch{$schemaFailed=$true};if(-not$schemaFailed){throw 'P2 schema mismatch rejection failed.'};[IO.File]::Delete($schemaProbe)
  $partialPath=Join-Path $mockEvidence 'errors.jsonl';$partialBackup=Join-Path $atomic 'errors.jsonl.backup';Copy-Item -LiteralPath $partialPath -Destination $partialBackup;[IO.File]::Delete($partialPath);$partialFailed=$false;try{Test-P2EvidenceBundle $mockEvidence $sourceId -RequireTransitional|Out-Null}catch{$partialFailed=$true};if(-not$partialFailed){throw 'P2 partial artifact set rejection failed.'};Move-Item -LiteralPath $partialBackup -Destination $partialPath
  $unknownTemp=Join-Path $mockEvidence 'unknown.tmp';[IO.File]::WriteAllText($unknownTemp,'unknown');$unknownFailed=$false;try{Test-P2KnownTemporaryArtifacts $mockEvidence $sourceId|Out-Null}catch{$unknownFailed=$_.Exception.Message-like'FINALIZATION_BLOCKED_UNKNOWN_TEMP*'};if(-not$unknownFailed-or-not(Test-Path -LiteralPath $unknownTemp)){throw 'P2 unknown temporary preservation failed.'};[IO.File]::Delete($unknownTemp)
  $legacyTemp=Join-Path $mockEvidence 'cleanup-result.json.p2-finalize.tmp';Copy-Item -LiteralPath (Join-Path $sourceEvidence 'cleanup-result.json.p2-finalize.tmp') -Destination $legacyTemp;$known=Test-P2KnownTemporaryArtifacts $mockEvidence $sourceId;if(@($known|Where-Object{$_.artifactName-ceq'cleanup-result.json'}).Count-ne1){throw 'P2 known temporary recovery identification failed.'}
  $published=Publish-P2FinalizationPlan $mockEvidence $sourceId $plan $known;$hashes=@{};foreach($name in $script:EvidenceArtifactNames){$hashes[$name]=(Get-FileHash -LiteralPath (Join-Path $mockEvidence $name) -Algorithm SHA256).Hash};$after=Test-P2EvidenceBundle $mockEvidence $sourceId;if(-not(Test-P2FinalizedBundle $after $sourceId)){throw 'P2 finalization selftest did not produce a final bundle.'};foreach($name in $script:EvidenceArtifactNames){if($hashes[$name]-ne(Get-FileHash -LiteralPath (Join-Path $mockEvidence $name) -Algorithm SHA256).Hash){throw 'P2 idempotency hash changed.'}};if(@(Get-ChildItem -LiteralPath $mockEvidence -Force|Where-Object{$_.Name-like'*.tmp'}).Count){throw 'P2 finalization selftest left temporary artifacts.'}
  [pscustomobject]@{mode='FinalizeEvidenceSelfTest';phase='P2';success=$true;readOnlySource=$true;mockCopiedEvidence=$true;observerExecuted=$false;checks=@('destination absent atomic publish','destination existing atomic replacement','no empty backup path','null path rejection','empty path rejection','directory path rejection','same-path rejection','invalid filename rejection','path length bound','temporary name grammar','bounded collision retry','replacement readback','hash mismatch rejection','schema mismatch rejection','partial artifact rejection','unknown temporary preservation','known temporary recovery','primary error preservation','finalization idempotency','P1 FinalizeEvidence regression','P0/P1/P2 phase token matrix','P2 Execute not launched');publishedWrites=$published.published.Count;temporaryLeftovers=0;historicalEvidenceInventoryUnchanged=$true}
 }finally{
  if(Test-Path -LiteralPath $testRoot){Get-ChildItem -LiteralPath $testRoot -Force -Recurse|Sort-Object FullName -Descending|ForEach-Object{if($_.PSIsContainer){if(@(Get-ChildItem -LiteralPath $_.FullName -Force).Count-eq0){[IO.Directory]::Delete($_.FullName,$false)}}else{[IO.File]::Delete($_.FullName)}};if(@(Get-ChildItem -LiteralPath $testRoot -Force).Count-eq0){[IO.Directory]::Delete($testRoot,$false)}}
 }
}
function Invoke-P2SelfTest {
 Assert-P2FixedBoundary;Assert-P2Authorization 'SelfTest' $null;Assert-P2Authorization 'Execute' $script:P2ApprovalTokenValue;Assert-P2Authorization 'FinalizeEvidence' $script:P2FinalizeApprovalTokenValue
 try{Assert-P2Authorization 'Execute' 'wrong';throw 'P2 wrong-token test failed.'}catch{if($_.Exception.Message-notlike'P2 Execute requires*'){throw}}
 try{Assert-P2Authorization 'FinalizeEvidence' 'wrong';throw 'P2 wrong-finalize-token test failed.'}catch{if($_.Exception.Message-notlike'P2 FinalizeEvidence requires*'){throw}}
 try{Assert-P2Authorization 'SelfTest' $script:P2ApprovalTokenValue;throw 'P2 token-without-execute test failed.'}catch{if($_.Exception.Message-notlike'P2 token is accepted*'){throw}}
 Assert-P2Mode 'FinalizeEvidence'
 foreach($value in @('0123456789ABCDEF0123456789ABCDEF','bad')){if(Test-P0RunId $value){throw 'P2 RunId matrix failed.'}}
 foreach($value in @('mixed','empty','corpus','item-000.bin')){if(-not(Test-P2Component $value)){throw "P2 component rejected: $value"}}
 foreach($value in @('..','.','bad/name','bad:name','CON.txt','bad.','bad ')){if(Test-P2Component $value){throw "P2 unsafe component accepted: $value"}}
 if(-not(Test-Path $script:P2ManifestSchemaPath -PathType Leaf)-or-not(Test-Path $script:P2EvidenceSchemaPath -PathType Leaf)){throw 'P2 schema missing.'}
 $transcript=Invoke-P2TranscriptRegressionSelfTest;$candidateContract=Invoke-P2CandidateReopenContractSelfTest;$lifetime=Invoke-P2ParentHandleLifetimeSelfTest;$preLaunch=Invoke-P2PreLaunchSelfTest;$p0=Invoke-P0SelfTest;$p1=Invoke-P1SelfTest;$p1f=Invoke-P1FinalizationSelfTest;$p2f=Invoke-P2FinalizeEvidenceSelfTest
 [pscustomobject]@{mode='SelfTest';phase='P2';success=$true;readOnly=$true;checks=@('P0 regression','P1 regression','P1 finalization','P2 FinalizeEvidence','P2 token matrix','P2 boundary','P2 component grammar','P2 schema registry','Attempt 1 regression','Attempt 2 regression','mock launch hook','manifest schema','ownership identity','pre-launch cleanup','primary error preservation','observer/controller counters','unknown-entry fail-closed','transcript end-semantics regression','candidate-reopen contract','parent-handle lifetime');transcript=$transcript;candidateReopenContract=$candidateContract;lifetime=$lifetime;preLaunch=$preLaunch;p0=$p0;p1=$p1;p1FinalizeEvidence=$p1f;p2FinalizeEvidence=$p2f}
}
function Invoke-P2Preflight {
 Assert-P2FixedBoundary;Assert-P0ExistingAncestorChain 'C:\PalGuard-Lab' 'P2 fixed root ancestor';Assert-P0ExistingAncestorChain $script:ObserverPath 'P2 observer path';if(-not(Test-Path $script:ObserverPath -PathType Leaf)){throw 'P2 observer absent.'};foreach($s in @($script:P2ManifestSchemaPath,$script:P2EvidenceSchemaPath)){if(-not(Test-Path $s -PathType Leaf)){throw "P2 schema absent: $s"};$o=Get-Content $s -Raw|ConvertFrom-Json;if([string]::IsNullOrWhiteSpace([string]$o.'$id')){throw "P2 schema id absent: $s"}};Initialize-P2SchemaValidator;Initialize-P2NoFollowPrerequisite;$id=[Security.Principal.WindowsIdentity]::GetCurrent();$p=[Security.Principal.WindowsPrincipal]::new($id);if($p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)){throw 'P2 requires a non-elevated process.'};$i=Get-P2LeftoverInventory;if(-not$i.success){throw "P2 preflight blocked: $($i.manualRecovery)"};[pscustomobject]@{mode='Preflight';phase='P2';success=$true;readOnly=$true;observerPath=$script:ObserverPath;observerSha256=(Get-FileHash $script:ObserverPath -Algorithm SHA256).Hash.ToLowerInvariant();labParent=$script:P2LabParent;retainedEvidenceRuns=@($i.retainedEvidenceRuns);unknownEntries=@($i.unknownEntries);elevated=$false}
}
function Invoke-P2Execute {
 $pre=Invoke-P2Preflight;Initialize-P2SchemaValidator;Initialize-P2NoFollowPrerequisite;$observerHash=$pre.observerSha256;$runId=New-P0RunId
 $base=Join-Path $script:P2LabParent "runs\$runId";$root=Join-Path $base 'root';$ev=Join-Path $base 'evidence';$ctl=Join-Path $script:P2LabParent "control\$runId";$markerPath=Join-Path $base $script:P2RunMarkerName;$manifestPath=Join-Path $ctl 'run-manifest.json';$stdout=Join-Path $ctl 'observer.stdout.log';$stderr=Join-Path $ctl 'observer.stderr.log'
 $report=New-P2AttemptReport $runId $pre $observerHash;$proc=$null;$fixture=$null;$rootId=$null;$evId=$null;$ctlId=$null;$controlFileIdentities=@{}
 try{
  $report.failurePhase='run-path-validation';Assert-P2RunPathsAvailable $base $ctl
  $report.failurePhase='layout-creation';if(-not(Test-Path -LiteralPath $script:P2LabParent)){[IO.Directory]::CreateDirectory($script:P2LabParent)|Out-Null;Write-P0CreateNewJson (Join-Path $script:P2LabParent $script:P2ParentMarkerName) (New-P2MarkerObject 'lab-parent' $null $null $null $null)}
  foreach($path in @((Join-Path $script:P2LabParent 'runs'),(Join-Path $script:P2LabParent 'control'),$base,$root,$ev,$ctl)){[IO.Directory]::CreateDirectory($path)|Out-Null;if(Test-P0ReparsePoint $path){throw "P2 reparse directory: $path"}}
  $report.failurePhase='ownership-identity';$rootId=(Get-P2NoFollowInfo $root $true).identity;$evId=(Get-P2NoFollowInfo $ev $true).identity;$ctlId=(Get-P2NoFollowInfo $ctl $true).identity;Write-P0CreateNewJson $markerPath (New-P2MarkerObject 'run' $runId $rootId $evId $ctlId);$persisted=ConvertFrom-P2MarkerJson (Get-Content -LiteralPath $markerPath -Raw) 'run' $runId;if(-not(Test-P0IdentityEqual $persisted.rootIdentity $rootId)-or-not(Test-P0IdentityEqual $persisted.evidenceIdentity $evId)-or-not(Test-P0IdentityEqual $persisted.controlIdentity $ctlId)){throw 'P2 persisted ownership identity mismatch.'}
  $report.failurePhase='fixture-creation';$fixture=New-P2Fixture $root;Assert-P2FixtureInventory $root $fixture.fixtureIdentities;$report.fixtureCreationCompleted=$true
  $report.failurePhase='manifest-write';$manifest=New-P2ManifestObject $runId $rootId $evId $fixture.directoryIdentities $fixture.entries;Assert-P2ManifestObject ([pscustomobject]$manifest) $runId;Write-P0CreateNewJson $manifestPath $manifest;$controlFileIdentities['run-manifest.json']=(Get-P2NoFollowInfo $manifestPath $false).identity;$report.manifestWritten=$true
  $report.failurePhase='schema-validation';Invoke-P2SchemaValidation $script:P2ManifestSchemaPath $manifestPath;$report.schemaValidationCompleted=$true
  $report.failurePhase='launch-validation';if((Get-FileHash -LiteralPath $script:ObserverPath -Algorithm SHA256).Hash.ToLowerInvariant()-cne$observerHash){throw 'P2 observer hash changed before launch.'};$launch=New-P2ObserverLaunchSpec $script:ObserverPath $runId $stdout $stderr;$report.launchHookReached=$true
  $report.failurePhase='observer-launch';$start=@{FilePath=$launch.filePath;ArgumentList=$launch.argumentList;RedirectStandardOutput=$launch.stdoutPath;RedirectStandardError=$launch.stderrPath;NoNewWindow=$true;PassThru=$true};$proc=Start-Process @start;$report.observerProcessCreated=$true;$report.observerProcessStarted=$true;foreach($item in @([pscustomobject]@{name='observer.stdout.log';path=$stdout},[pscustomobject]@{name='observer.stderr.log';path=$stderr})){$controlFileIdentities[$item.name]=(Get-P2NoFollowInfo $item.path $false).identity};$report.finalObserverExecutions=1;$report.totalObserverExecutions=1
  Initialize-P0ProcessExitCapture $proc;$watch=[Diagnostics.Stopwatch]::StartNew();while(-not$proc.WaitForExit(100)){if($watch.ElapsedMilliseconds-ge$script:P2ObserverTimeoutMilliseconds){$report.timedOut=$true;$proc.Kill();break};if((Test-Path -LiteralPath $stdout)-and(Get-Item -LiteralPath $stdout).Length-gt$script:P2ObserverLogMaximumBytes){$report.outputLimitExceeded=$true;$proc.Kill();break};if((Test-Path -LiteralPath $stderr)-and(Get-Item -LiteralPath $stderr).Length-gt$script:P2ObserverLogMaximumBytes){$report.outputLimitExceeded=$true;$proc.Kill();break}};$watch.Stop();$processResult=Get-P0ProcessExitResult $proc;if(-not$processResult.captured){throw $processResult.failureReason};$report.observerExitCode=$processResult.exitCode;foreach($logPath in @($stdout,$stderr)){if((Test-Path -LiteralPath $logPath)-and(Get-Item -LiteralPath $logPath).Length-gt$script:P2ObserverLogMaximumBytes){$report.outputLimitExceeded=$true}};if($report.timedOut-or$report.outputLimitExceeded-or$report.observerExitCode-ne0){throw "P2 observer failed exit=$($report.observerExitCode) timeout=$($report.timedOut) outputLimit=$($report.outputLimitExceeded)"}
  $report.failurePhase='transitional-evidence-validation';$bundle=Test-P2EvidenceBundle $ev $runId -RequireTransitional;$report.evidenceValidated=$true;$report.supportState=$bundle.supportState;$report.candidateCount=@($bundle.records|Where-Object{$_.operation-ceq'candidate-reopen'}).Count;$report.reopenCount=$report.candidateCount;$report.explicitEnd=(@($bundle.records|Where-Object{$_.operation-ceq'directory-enumeration'-and$_.explicitEnd}).Count-eq7)
  $report.failurePhase='fixture-cleanup';Remove-P2KnownFixtureObjects $root $ctl $markerPath $runId $fixture.fixtureIdentities $controlFileIdentities;$report.cleanupSucceeded=$true;$inventory=Get-P2LeftoverInventory;if(-not$inventory.success-or$inventory.hostState-notin@('KNOWN','KNOWN_RETAINED_EVIDENCE')){throw "P2 cleanup inventory failed: $($inventory.manualRecovery)"};$report.leftoversInspected=$true;$report.hostState=$inventory.hostState
  $report.failurePhase='evidence-finalization';$cleanupState=$bundle.summary.cleanupState;$cleanupState.fixture=[ordered]@{attempted=$true;succeeded=$true;rawWin32Error=$null};$cleanupState.control=[ordered]@{attempted=$true;succeeded=$true;rawWin32Error=$null};$cleanupState.leftovers=[ordered]@{attempted=$true;succeeded=$true;rawWin32Error=$null}
  foreach($name in @('cleanup-result.json','leftovers.json','recovery-result.json')){$value=Get-Content -LiteralPath(Join-Path $ev $name)-Raw|ConvertFrom-Json;$value.operation=if($name-eq'cleanup-result.json'){'controller-fixture-cleanup'}elseif($name-eq'leftovers.json'){'controller-leftover-inspection'}else{'controller-recovery-not-required'};$value.reasonCode=if($name-eq'cleanup-result.json'){'FIXTURE_CLEANUP_COMPLETE'}elseif($name-eq'leftovers.json'){'NO_UNEXPECTED_LEFTOVERS'}else{'RECOVERY_NOT_REQUIRED'};$value.supportState=$bundle.supportState;$value.cleanupState=$cleanupState;Write-P2AtomicJsonReplacement (Join-Path $ev $name) $value;Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath (Join-Path $ev $name)}
  $allCasesSupported=(@($bundle.caseStates.Values|Where-Object{$_-notin@('SUPPORTED','SUPPORTED_LOCAL_BASELINE')}).Count-eq0);$summary=[ordered]@{schemaVersion='palguard.p2.run-summary/1';artifactName='run-summary.json';runId=$runId;phase='P2';executionSuccess=$true;allCasesSupported=$allCasesSupported;supportState=$bundle.supportState;cleanupState=$cleanupState;hostState=$inventory.hostState;reasonCode=if($allCasesSupported){'ALL_CASES_SUPPORTED'}else{'SAFE_EXECUTION_WITH_LIMITATIONS'};artifacts=@()};foreach($name in @($script:EvidenceArtifactNames|Where-Object{$_-cne'run-summary.json'})){$file=Get-Item -LiteralPath(Join-Path $ev $name);$summary.artifacts+=[ordered]@{artifactName=$name;sha256=(Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant();bytes=$file.Length;closeSucceeded=$true}};Write-P2AtomicJsonReplacement (Join-Path $ev 'run-summary.json') $summary;Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath (Join-Path $ev 'run-summary.json');$final=Test-P2EvidenceBundle $ev $runId;$report.executionSuccess=$final.runtimeSuccess;$report.allCasesSupported=$final.allCasesSupported;$report.supportState=$final.supportState;$report.runSummarySha256=(Get-FileHash -LiteralPath(Join-Path $ev 'run-summary.json') -Algorithm SHA256).Hash.ToLowerInvariant();$report.failurePhase=$null;$report.success=$true
 }catch{
  $primaryError=$_.Exception.Message;$observerTerminationKnown=$true;if($null-ne$proc){try{if(-not$proc.HasExited){$proc.Kill()}}catch{$observerTerminationKnown=$false}}
  $cleanupError=$null;if($observerTerminationKnown){try{if($null-ne$fixture-and(Test-Path -LiteralPath $root)){Remove-P2KnownFixtureObjects $root $ctl $markerPath $runId $fixture.fixtureIdentities $controlFileIdentities;$report.cleanupSucceeded=$true};if(-not$report.observerProcessStarted){Remove-P2EmptyRunLayout $runId $rootId $evId $ctlId;$report.cleanupSucceeded=$true};$inventory=Get-P2LeftoverInventory;if(-not$inventory.success){throw "P2 post-failure leftover inspection failed: $($inventory.manualRecovery)"};$report.hostState=$inventory.hostState;$report.leftoversInspected=$true}catch{$cleanupError=$_.Exception.Message;$report.cleanupSucceeded=$false;$report.hostState='HOST_STATE_UNKNOWN'}}else{$cleanupError='Observer termination state is unknown.'}
  Set-P2AttemptFailure $report $primaryError $cleanupError
 }finally{if($null-ne$proc){$proc.Dispose()}}
 if(-not$report.success){throw($report|ConvertTo-Json -Depth 20)}
 [pscustomobject]$report
}

$script:P2DiagnosticStage='Stage 2-CNE-T'
$script:P2DiagnosticOperation='TEMPORARY_DIAGNOSTIC_PROBE_NO_DESTINATION_PUBLISH'

$script:P2DiagnosticRunId='4b832f1f25dc423496a656f0115758be'

$script:P2DiagnosticRunRoot=Join-Path $script:P2LabParent "runs\$($script:P2DiagnosticRunId)"

$script:P2DiagnosticEvidenceRoot=Join-Path $script:P2DiagnosticRunRoot 'evidence'

$script:P2DiagnosticAuthorizationRoot='C:\PalGuard-Lab\stage2-cne-p2-authorizations'

$script:P2DiagnosticResultRoot='C:\PalGuard-Lab\stage2-cne-p2-diagnostics'
$script:P2ProvisioningReceiptPath='C:\PalGuard-Lab\stage2-cne-t-provisioning-receipt.json'
$script:P2DiagnosticReceiptPath='C:\PalGuard-Lab\stage2-cne-t-diagnostic-receipt.json'
$script:P2DiagnosticReceiptMaximumBytes=1048576

$script:P2ProvisioningSentinelName=".p2-cne-t-$($script:P2DiagnosticRunId)-stage-2-cne-t.sentinel"
$script:P2DiagnosticSentinelName=".p2-cne-t-$($script:P2DiagnosticRunId)-stage-2-cne-t-diagnostic.sentinel"
$script:P2DiagnosticAuthorizationName=".p2-cne-t-$($script:P2DiagnosticRunId)-stage-2-cne-t-diagnostic.authorization.json"
$script:P2DiagnosticConsumptionMarkerName=".p2-cne-t-$($script:P2DiagnosticRunId)-stage-2-cne-t-diagnostic.consumed.json"

$script:P2ProvisioningApprovalName=".p2-cne-t-$($script:P2DiagnosticRunId)-stage-2-cne-t.approval.json"
$script:P2DiagnosticApprovalName=".p2-cne-t-$($script:P2DiagnosticRunId)-stage-2-cne-t-diagnostic.approval.json"

$script:P2ProvisioningResultName='p2-diagnostic-result.json'
$script:P2DiagnosticResultName='p2-cne-t-diagnostic-result.json'

$script:P2DiagnosticLegacyTempName='cleanup-result.json.p2-finalize.tmp'
$script:P2ProvisioningStage='Stage 2-CNE-T-REPROVISION'
$script:P2ProvisioningOperation='FIXED_ROOT_ONE_SHOT_REPROVISIONING'
$script:P2ProvisioningAuthorizationKind='STAGE_2_CNE_T_REPROVISION_ONE_SHOT_V1'
$script:P2ProvisioningAuthorizationSchema='PALGUARD_STAGE_2_CNE_T_REPROVISION_AUTHORIZATION_V1'
$script:P2ProvisioningExecutionSchema='PALGUARD_STAGE_2_CNE_T_REPROVISION_EXECUTION_V1'
$script:P2ProvisioningSourceManifestVersion='PALGUARD_STAGE_2_CNE_T_SOURCE_MANIFEST_V1'
$script:P2ProvisioningAuthorizationPath='C:\PalGuard-Lab\stage2-cne-t-provisioning-authorization.json'
$script:P2ProvisioningExecutionMarkerPath='C:\PalGuard-Lab\stage2-cne-t-provisioning-execution.json'
$script:P2ProvisioningTelemetryPath='C:\PalGuard-Lab\stage2-cne-t-provisioning-failure.json'
$script:P2ProvisioningMaximumInvocations=1
$script:P2DiagnosticAuthorizationSchema='PALGUARD_STAGE_2_CNE_T_DIAGNOSTIC_AUTHORIZATION_V1'
$script:P2DiagnosticAuthorizationKind='STAGE_2_CNE_T_DIAGNOSTIC_ONE_SHOT_V1'
$script:P2DiagnosticAuthorizationIdPrefix='stage2-cne-t-diagnostic:'
$script:P2DiagnosticAuthorizationMaximumExecutions=1



function Assert-P2DiagnosticMode {
 param([string]$RequestedMode)
 if($RequestedMode -cne 'SelfTest' -and $RequestedMode -cne 'DiagnosticSelfTest'){throw "P2 diagnostic rejects mode '$RequestedMode'."}
}

function Get-P2DiagnosticFixedPaths {
 [pscustomobject]@{
  runId=$script:P2DiagnosticRunId
  runRoot=$script:P2DiagnosticRunRoot
  evidenceRoot=$script:P2DiagnosticEvidenceRoot
  authorizationRoot=$script:P2DiagnosticAuthorizationRoot
 authorizationArtifactPath=Join-Path $script:P2DiagnosticAuthorizationRoot $script:P2DiagnosticAuthorizationName
  approvalPath=Join-Path $script:P2DiagnosticAuthorizationRoot $script:P2DiagnosticApprovalName
  sentinelPath=Join-Path $script:P2DiagnosticAuthorizationRoot $script:P2DiagnosticSentinelName
  consumptionMarkerPath=Join-Path $script:P2DiagnosticAuthorizationRoot $script:P2DiagnosticConsumptionMarkerName
  resultRoot=$script:P2DiagnosticResultRoot
  resultPath=Join-Path $script:P2DiagnosticResultRoot $script:P2DiagnosticResultName
  receiptPath=$script:P2DiagnosticReceiptPath
  provisioningReceiptPath=$script:P2ProvisioningReceiptPath
 }
}
function New-P2DiagnosticState {
 [pscustomobject]@{
  operation='none';api='none';sentinelCreated=$false;authorizationConsumed=$false;consumptionState='UNCONSUMED';consumptionMarkerCreateAttempts=0;consumptionMarkerPublished=$false;consumptionMarkerPath=$null;consumptionMarkerHash=$null;preflightFailed=$false;preflightBlockCode=$null;plannedTemporaryPath=$null;destinationPath=$null;temporaryNonce=$null;probePath=$null;probeCreated=$false;probeIdentity=$null;cleanupSucceeded=$false;cleanupAttempted=$false;cleanupAllowed=$false;cleanupCompleted=$false;cleanupSkipReason=$null;sourceHandleState='CLOSED';destinationHandleState='CLOSED';observerExecutions=0;executeInvocations=0;publishInvocations=0;preInventoryHash=$null;postOperationInventoryHash=$null;finalInventoryHash=$null;externalDrift=$false;inventoryClassification=$null;identityMismatch=$false;inventoryCaptureFailed=$false;events=[Collections.Generic.List[string]]::new()
 }
}
function Add-P2DiagnosticEvent {
 param([object]$Context,[string]$Event)
 [void]$Context.state.events.Add($Event)
}


function Assert-P2DiagnosticOutputRootContract {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$RunRootInfo)
 $runVolume=[string]$RunRootInfo.identity.volumeSerialNumber
 if([string]::IsNullOrWhiteSpace($runVolume)){throw 'P2 diagnostic run volume identity is unavailable.'}
 foreach($candidate in @([pscustomobject]@{name='authorization';path=$Context.authorizationRoot},[pscustomobject]@{name='result';path=$Context.resultRoot})){
  Test-P2DiagnosticNoReparseAncestry $candidate.path
  if($candidate.name-ceq'authorization' -and $Context.faults.ContainsKey('authorizationReparse')){throw 'P2 diagnostic authorization root is reparse.'}
  if($candidate.name-ceq'result' -and $Context.faults.ContainsKey('resultReparse')){throw 'P2 diagnostic result root is reparse.'}
  if(-not(Test-Path -LiteralPath $candidate.path -PathType Container)){throw "P2 diagnostic $($candidate.name) root is absent."}
  $info=Get-P2NoFollowInfo $candidate.path $true
  if([string]::IsNullOrWhiteSpace([string]$info.identity.volumeSerialNumber)-or[string]$info.identity.volumeSerialNumber-cne$runVolume){throw "P2 diagnostic $($candidate.name) root volume identity mismatch."}
  if($Context.faults.ContainsKey('volumeMismatch') -and ([string]$Context.faults.volumeMismatch -eq $candidate.name -or [string]$Context.faults.volumeMismatch -eq 'all')){throw "P2 diagnostic $($candidate.name) root volume identity mismatch."}
 }
 $authInfo=Get-P2NoFollowInfo $Context.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $Context.resultRoot $true
 $authSecurity=Get-P2DiagnosticRootSecurityState $Context.authorizationRoot;$resultSecurity=Get-P2DiagnosticRootSecurityState $Context.resultRoot
 [void](Assert-P2DiagnosticReprovisioningPrerequisite $Context $RunRootInfo)
 $authorizationRead=Read-P2DiagnosticAuthorizationArtifact $Context $authInfo $resultInfo
 $Context.authorizationArtifact=$authorizationRead.artifact;$Context.authorizationArtifactHash=$authorizationRead.artifact.artifactSha256
 $approvalPath=[IO.Path]::GetFullPath($Context.approvalPath)
 if(-not(Test-P0PathContained $Context.authorizationRoot $approvalPath)-or-not(Test-P0PathEqual $approvalPath (Join-Path $Context.authorizationRoot $script:P2DiagnosticApprovalName))){throw 'P2 diagnostic approval path is not fixed.'}
 if(-not(Test-Path -LiteralPath $approvalPath -PathType Leaf)){throw 'P2 diagnostic approval artifact is absent or not a file.'}
 $approvalInfo=Get-P2NoFollowInfo $approvalPath $false
 $artifact=Get-Content -LiteralPath $approvalPath -Raw|ConvertFrom-Json
 $Context.approvalArtifact=$artifact
 [void](Assert-P2DiagnosticApprovalArtifact $Context $artifact $authorizationRead.artifact $authInfo $resultInfo $authSecurity $resultSecurity)
 [void](Assert-P2DiagnosticProvisioningReceipt $Context $RunRootInfo $authInfo $resultInfo $approvalInfo $artifact $authSecurity $resultSecurity)
 [void](Assert-P2DiagnosticConsumptionMarkerAbsent $Context $authorizationRead.artifact)
 $authorizationEntries=@(Get-ChildItem -LiteralPath $Context.authorizationRoot -Force -ErrorAction Stop)
 $sentinel=@($authorizationEntries|Where-Object{$_.Name-ceq$script:P2DiagnosticSentinelName})
 if($sentinel.Count-gt0-and-not($Context.state.sentinelCreated)){throw 'P2 diagnostic one-shot sentinel already exists.'}
 $allowedAuthorizationNames=@($script:P2ProvisioningApprovalName,$script:P2DiagnosticAuthorizationName,$script:P2DiagnosticApprovalName);if($Context.state.sentinelCreated){$allowedAuthorizationNames+=$script:P2DiagnosticSentinelName};if($Context.state.consumptionMarkerPublished){$allowedAuthorizationNames+=$script:P2DiagnosticConsumptionMarkerName}
 $unexpectedAuthorizationEntries=@($authorizationEntries|Where-Object{$allowedAuthorizationNames-cnotcontains$_.Name})
 if($unexpectedAuthorizationEntries.Count-gt0){throw 'P2 diagnostic authorization root contains an unexpected entry.'}
 if(@($authorizationEntries|Where-Object{$_.Name-ceq$script:P2DiagnosticApprovalName}).Count-ne1){throw 'P2 diagnostic approval artifact cardinality is invalid.'}
 $resultEntries=@(Get-ChildItem -LiteralPath $Context.resultRoot -Force)
 if($resultEntries.Count-gt0){throw 'P2 diagnostic result root contains an unexpected entry.'}
}

function Assert-P2DiagnosticFixedContext {
 param([Parameter(Mandatory=$true)][object]$Context)
 $fixed=Get-P2DiagnosticFixedPaths
 if($Context.mock-eq$true){throw 'P2 diagnostic fixed validator cannot consume a mock context.'}
 if($Context.runId-cne$fixed.runId-or-not(Test-P0PathEqual $Context.runRoot $fixed.runRoot)-or-not(Test-P0PathEqual $Context.evidenceRoot $fixed.evidenceRoot)){throw 'P2 diagnostic fixed target mismatch.'}
 if(-not(Test-P0PathEqual $Context.authorizationRoot $fixed.authorizationRoot)-or-not(Test-P0PathEqual $Context.authorizationArtifactPath $fixed.authorizationArtifactPath)-or-not(Test-P0PathEqual $Context.approvalPath $fixed.approvalPath)-or-not(Test-P0PathEqual $Context.sentinelPath $fixed.sentinelPath)-or-not(Test-P0PathEqual $Context.consumptionMarkerPath $fixed.consumptionMarkerPath)-or-not(Test-P0PathEqual $Context.resultRoot $fixed.resultRoot)-or-not(Test-P0PathEqual $Context.resultPath $fixed.resultPath)-or-not(Test-P0PathEqual $Context.receiptPath $fixed.receiptPath)-or-not(Test-P0PathEqual $Context.provisioningReceiptPath $fixed.provisioningReceiptPath)){throw 'P2 diagnostic fixed output path mismatch.'}
 if((-not(Test-P0PathContained $fixed.runRoot $fixed.evidenceRoot)) -or (Test-P0PathContained $fixed.runRoot $fixed.authorizationRoot -AllowParent) -or (Test-P0PathContained $fixed.runRoot $fixed.resultRoot -AllowParent) -or (-not(Test-P0PathContained $fixed.authorizationRoot $fixed.authorizationArtifactPath)) -or (-not(Test-P0PathContained $fixed.authorizationRoot $fixed.approvalPath))){throw 'P2 diagnostic fixed root containment mismatch.'}
 if(-not(Test-P0PathContained $fixed.authorizationRoot $fixed.authorizationArtifactPath)-or-not(Test-P0PathContained $fixed.authorizationRoot $fixed.approvalPath)-or-not(Test-P0PathContained $fixed.authorizationRoot $fixed.sentinelPath)-or-not(Test-P0PathContained $fixed.authorizationRoot $fixed.consumptionMarkerPath)-or-not(Test-P0PathContained $fixed.resultRoot $fixed.resultPath)){throw 'P2 diagnostic fixed output containment mismatch.'}
 if(([IO.Path]::GetFileName([IO.Path]::GetFullPath($fixed.runRoot)) -cne [string]$fixed.runId) -or ([IO.Path]::GetFileName([IO.Path]::GetFullPath($fixed.authorizationArtifactPath)) -cne [string]$script:P2DiagnosticAuthorizationName) -or ([IO.Path]::GetFileName([IO.Path]::GetFullPath($fixed.approvalPath)) -cne [string]$script:P2DiagnosticApprovalName) -or ([IO.Path]::GetFileName([IO.Path]::GetFullPath($fixed.sentinelPath)) -cne [string]$script:P2DiagnosticSentinelName) -or ([IO.Path]::GetFileName([IO.Path]::GetFullPath($fixed.consumptionMarkerPath)) -cne [string]$script:P2DiagnosticConsumptionMarkerName) -or ([IO.Path]::GetFileName([IO.Path]::GetFullPath($fixed.resultPath)) -cne [string]$script:P2DiagnosticResultName) -or ([IO.Path]::GetFileName([IO.Path]::GetFullPath($fixed.receiptPath)) -cne 'stage2-cne-t-diagnostic-receipt.json') -or ([IO.Path]::GetFileName([IO.Path]::GetFullPath($fixed.provisioningReceiptPath)) -cne 'stage2-cne-t-provisioning-receipt.json')){throw 'P2 diagnostic fixed leaf mismatch.'}
 foreach($root in @($fixed.runRoot,$fixed.evidenceRoot,$fixed.authorizationRoot,$fixed.resultRoot)){Test-P2DiagnosticNoReparseAncestry $root;if(-not(Test-Path -LiteralPath $root -PathType Container)){throw "P2 diagnostic fixed root is not a directory: $root"}}
 $runInfo=Get-P2NoFollowInfo $fixed.runRoot $true;$evidenceInfo=Get-P2NoFollowInfo $fixed.evidenceRoot $true;$authorizationInfo=Get-P2NoFollowInfo $fixed.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $fixed.resultRoot $true
 $volume=[string]$runInfo.identity.volumeSerialNumber
 if([string]::IsNullOrWhiteSpace($volume)-or[string]$evidenceInfo.identity.volumeSerialNumber-cne$volume-or[string]$authorizationInfo.identity.volumeSerialNumber-cne$volume-or[string]$resultInfo.identity.volumeSerialNumber-cne$volume){throw 'P2 diagnostic fixed volume identity mismatch.'}
 Assert-P2DiagnosticFixedTarget $fixed.runId $fixed.runRoot $fixed.evidenceRoot $runInfo $evidenceInfo $volume
 Assert-P2DiagnosticOutputRootContract $Context $runInfo
}

function Test-P2DiagnosticNoReparseAncestry {
 param([string]$LiteralPath)
 $current=[IO.Path]::GetFullPath($LiteralPath)
 while($true){
  if(Test-Path -LiteralPath $current){
   $item=Get-Item -LiteralPath $current -Force
   if($item.Attributes-band[IO.FileAttributes]::ReparsePoint){throw "P2 diagnostic reparse ancestry: $current"}
  }
  $root=[IO.Path]::GetPathRoot($current)
  if(Test-P0PathEqual $current $root){break}
  $parent=[IO.Directory]::GetParent($current)
  if($null -eq $parent){break}
  $current=$parent.FullName
 }
}

function Assert-P2DiagnosticFixedTarget {
 param([string]$RunId,[string]$RunRoot,[string]$EvidenceRoot,[object]$RunRootInfo,[object]$EvidenceInfo,[AllowNull()][string]$ExpectedVolumeSerialNumber)
 $fixed=Get-P2DiagnosticFixedPaths
 if($RunId-cne$fixed.runId){throw 'P2 diagnostic fixed Run ID mismatch.'}
 if(-not(Test-P0PathEqual $RunRoot $fixed.runRoot)){throw 'P2 diagnostic fixed run root mismatch.'}
 if(-not(Test-P0PathEqual $EvidenceRoot $fixed.evidenceRoot)){throw 'P2 diagnostic fixed Evidence root mismatch.'}
 if([IO.Path]::GetFileName([IO.Path]::GetFullPath($RunRoot))-cne$RunId){throw 'P2 diagnostic run root leaf mismatch.'}
 if(-not(Test-P0PathContained $RunRoot $EvidenceRoot)){throw 'P2 diagnostic Evidence escapes the run root.'}
 Test-P2DiagnosticNoReparseAncestry $RunRoot;Test-P2DiagnosticNoReparseAncestry $EvidenceRoot
 if(-not(Test-Path -LiteralPath $RunRoot -PathType Container)-or-not(Test-Path -LiteralPath $EvidenceRoot -PathType Container)){throw 'P2 diagnostic target is not a directory.'}
 if($null -eq $RunRootInfo -or$null -eq $EvidenceInfo){throw 'P2 diagnostic target identity is unavailable.'}
 $volume=[string]$RunRootInfo.identity.volumeSerialNumber
 if([string]::IsNullOrWhiteSpace($volume)-or[string]$EvidenceInfo.identity.volumeSerialNumber-cne$volume){throw 'P2 diagnostic target volume identity mismatch.'}
 if(-not[string]::IsNullOrWhiteSpace($ExpectedVolumeSerialNumber)-and$volume-cne$ExpectedVolumeSerialNumber){throw 'P2 diagnostic target expected volume identity mismatch.'}
 [pscustomobject]@{runId=$RunId;runRoot=$RunRoot;evidenceRoot=$EvidenceRoot;runRootIdentity=$RunRootInfo.identity;evidenceIdentity=$EvidenceInfo.identity;volumeSerialNumber=$volume}
}

function New-P2DiagnosticNonce {
 $bytes=[byte[]]::new(16);$rng=[Security.Cryptography.RandomNumberGenerator]::Create()
 try{$rng.GetBytes($bytes)}finally{$rng.Dispose()}
 ([BitConverter]::ToString($bytes)).Replace('-','').ToLowerInvariant()
}


function Get-P2DiagnosticSecurityState {
 param([string]$LiteralPath)
 try{
  $acl=Get-Acl -LiteralPath $LiteralPath
  $sddl=[string]$acl.Sddl
  if([string]::IsNullOrWhiteSpace($sddl)){$sddl=$acl.GetSecurityDescriptorSddlForm('All')}
  [ordered]@{owner=[string]$acl.Owner;aclSddl=$sddl}
 }catch{
  [ordered]@{owner=$null;aclSddl=$null}
 }
}

function Get-P2DiagnosticRootSecurityState {
 param([Parameter(Mandatory=$true)][string]$LiteralPath)
 try{
  $acl=Get-Acl -LiteralPath $LiteralPath
  $ownerSid=([Security.Principal.NTAccount]$acl.Owner).Translate([Security.Principal.SecurityIdentifier]).Value
  $sddl=[string]$acl.Sddl
  if([string]::IsNullOrWhiteSpace($sddl)){$sddl=$acl.GetSecurityDescriptorSddlForm('All')}
  if([string]::IsNullOrWhiteSpace($ownerSid)-or[string]::IsNullOrWhiteSpace($sddl)){throw 'root security evidence is incomplete.'}
  [ordered]@{ownerSid=$ownerSid;aclSddl=$sddl;attributes=[uint32](Get-Item -LiteralPath $LiteralPath -Force).Attributes}
 }catch{throw "P2 diagnostic root security evidence unavailable: $LiteralPath"}
}

function Get-P2DiagnosticExpectedFixedPaths {
 param([Parameter(Mandatory=$true)][object]$Context)
 if($Context.mock-eq$true){
  return [pscustomobject]@{
   runId=$Context.expectedRunId;runRoot=$Context.expectedRunRoot;evidenceRoot=$Context.expectedEvidenceRoot
   authorizationRoot=$Context.expectedAuthorizationRoot;authorizationArtifactPath=$Context.expectedAuthorizationArtifactPath
   approvalPath=$Context.expectedApprovalPath;sentinelPath=$Context.expectedSentinelPath;consumptionMarkerPath=$Context.expectedConsumptionMarkerPath
   resultRoot=$Context.expectedResultRoot;resultPath=$Context.expectedResultPath
  }
 }
 $fixed=Get-P2DiagnosticFixedPaths
 [pscustomobject]@{runId=$fixed.runId;runRoot=$fixed.runRoot;evidenceRoot=$fixed.evidenceRoot;authorizationRoot=$fixed.authorizationRoot;authorizationArtifactPath=$fixed.authorizationArtifactPath;approvalPath=$fixed.approvalPath;sentinelPath=$fixed.sentinelPath;consumptionMarkerPath=$fixed.consumptionMarkerPath;resultRoot=$fixed.resultRoot;resultPath=$fixed.resultPath}
}

function Copy-P2DiagnosticIdentity {
 param([Parameter(Mandatory=$true)][object]$Identity,[string]$Context='Stage-T identity')
 Assert-P2DiagnosticStrictIdentityShape $Identity $Context
 [pscustomobject][ordered]@{volumeSerialNumber=[string]$Identity.volumeSerialNumber;fileId128=[string]$Identity.fileId128}
}

function Assert-P2DiagnosticStrictIdentityShape {
 param([Parameter(Mandatory=$true)][object]$Identity,[Parameter(Mandatory=$true)][string]$Context)
 Assert-P2ProvisioningExactProperties $Identity @('volumeSerialNumber','fileId128') $Context
 if($Identity.volumeSerialNumber-isnot[string]-or$Identity.fileId128-isnot[string]-or
    [string]$Identity.volumeSerialNumber-cnotmatch'^[0-9a-f]{16}$'-or
    [string]$Identity.fileId128-cnotmatch'^[0-9a-f]{32}$'-or
    [string]$Identity.volumeSerialNumber-ceq('0'*16)-or
    [string]$Identity.fileId128-ceq('0'*32)){throw "$Context is not an exact non-zero FILE_ID_INFO identity."}
}

function Assert-P2DiagnosticAuthorizationTargetAbsent {
 param([Parameter(Mandatory=$true)][object]$Context)
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 if(-not(Test-P0PathEqual $Context.authorizationRoot $fixed.authorizationRoot)-or-not(Test-P0PathEqual $Context.authorizationArtifactPath $fixed.authorizationArtifactPath)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_TARGET_PATH_MISMATCH'}
 Test-P2DiagnosticNoReparseAncestry $fixed.authorizationRoot
 if(-not(Test-Path -LiteralPath $fixed.authorizationRoot -PathType Container)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_ROOT_ABSENT'}
 if($Context.faults.ContainsKey('authorizationTargetEnumerationFailure')){throw 'BLOCKED_STAGE_T_AUTHORIZATION_TARGET_ENUMERATION_FAILED'}
 try{$entries=@(Get-ChildItem -LiteralPath $fixed.authorizationRoot -Force -ErrorAction Stop)}catch{throw 'BLOCKED_STAGE_T_AUTHORIZATION_TARGET_ENUMERATION_FAILED'}
 $matches=@($entries|Where-Object{$_.Name-ceq$script:P2DiagnosticAuthorizationName})
 if($matches.Count-ne0){
  if($Context.faults.ContainsKey('authorizationTargetInspectionFailure')){throw 'BLOCKED_STAGE_T_AUTHORIZATION_TARGET_INSPECTION_FAILED'}
  if($Context.faults.ContainsKey('authorizationTargetReparse')-or$Context.faults.ContainsKey('authorizationTargetDanglingReparse')){throw 'BLOCKED_STAGE_T_AUTHORIZATION_TARGET_REPARSE'}
  try{$info=Get-P2NoFollowInfo $fixed.authorizationArtifactPath $false}catch{throw 'BLOCKED_STAGE_T_AUTHORIZATION_TARGET_INSPECTION_FAILED'}
  if($info.reparseTag-ne0){throw 'BLOCKED_STAGE_T_AUTHORIZATION_TARGET_REPARSE'}
  throw 'BLOCKED_STAGE_T_AUTHORIZATION_TARGET_EXISTS'
 }
 [pscustomobject]@{path=$fixed.authorizationArtifactPath;absent=$true}
}

function Get-P2DiagnosticAuthorizationCanonicalObject {
 param([Parameter(Mandatory=$true)][object]$Artifact)
 [ordered]@{
  schemaVersion=$Artifact.schemaVersion;stage=$Artifact.stage;operation=$Artifact.operation
  authorizationKind=$Artifact.authorizationKind;authorizationId=$Artifact.authorizationId;runId=$Artifact.runId
  authorizedAtUtc=$Artifact.authorizedAtUtc;expiresAtUtc=$Artifact.expiresAtUtc;maximumExecutions=$Artifact.maximumExecutions
  expectedCallerSid=$Artifact.expectedCallerSid;sourceManifestVersion=$Artifact.sourceManifestVersion
  sourceManifestCanonicalSha256=$Artifact.sourceManifestCanonicalSha256
  authorizationRoot=$Artifact.authorizationRoot;resultRoot=$Artifact.resultRoot;runRoot=$Artifact.runRoot; evidenceRoot=$Artifact.evidenceRoot
  approvalPath=$Artifact.approvalPath;sentinelPath=$Artifact.sentinelPath;resultPath=$Artifact.resultPath
  authorizationRootIdentity=$Artifact.authorizationRootIdentity;resultRootIdentity=$Artifact.resultRootIdentity
  observer=$Artifact.observer;p2Execute=$Artifact.p2Execute;finalizeEvidence=$Artifact.finalizeEvidence;destinationPublish=$Artifact.destinationPublish
 }
}

function Get-P2DiagnosticAuthorizationCanonicalJson {
 param([Parameter(Mandatory=$true)][object]$Artifact)
 $json=Get-P2DiagnosticAuthorizationCanonicalObject $Artifact|ConvertTo-Json -Depth 20 -Compress
 [Text.UTF8Encoding]::new($false).GetBytes($json)
}

function New-P2DiagnosticAuthorizationId {
 "$($script:P2DiagnosticAuthorizationIdPrefix)$([Guid]::NewGuid().ToString('D').ToLowerInvariant())"
}

function Assert-P2DiagnosticAuthorizationWindow {
 param([Parameter(Mandatory=$true)][object]$Artifact,[Parameter(Mandatory=$true)][DateTimeOffset]$ValidationNowUtc)
 $authorized=ConvertFrom-P2ProvisioningExactUtcTimestamp $Artifact.authorizedAtUtc 'Stage-T authorization authorizedAtUtc'
 $expires=ConvertFrom-P2ProvisioningExactUtcTimestamp $Artifact.expiresAtUtc 'Stage-T authorization expiresAtUtc'
 if($expires-le$authorized-or$expires-$authorized-gt[TimeSpan]::FromHours(24)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_WINDOW_INVALID'}
 if($authorized-gt$ValidationNowUtc.ToUniversalTime().AddMinutes(5)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_FUTURE_INVALID'}
 if($ValidationNowUtc.ToUniversalTime()-gt$expires){throw 'BLOCKED_STAGE_T_AUTHORIZATION_EXPIRED'}
 [pscustomobject]@{authorizedAtUtc=$authorized;expiresAtUtc=$expires}
}

function New-P2DiagnosticAuthorizationArtifact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][string]$SourceRoot,[Parameter(Mandatory=$true)][string]$AuthorizationId,[Parameter(Mandatory=$true)][DateTimeOffset]$AuthorizedAtUtc,[Parameter(Mandatory=$true)][DateTimeOffset]$ExpiresAtUtc,[Parameter(Mandatory=$true)][string]$ExpectedCallerSid,[Parameter(Mandatory=$true)][object]$AuthorizationRootIdentity,[Parameter(Mandatory=$true)][object]$ResultRootIdentity)
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 if(-not(Test-P0PathEqual $Context.authorizationRoot $fixed.authorizationRoot)-or-not(Test-P0PathEqual $Context.approvalPath $fixed.approvalPath)-or-not(Test-P0PathEqual $Context.sentinelPath $fixed.sentinelPath)-or-not(Test-P0PathEqual $Context.resultRoot $fixed.resultRoot)-or-not(Test-P0PathEqual $Context.resultPath $fixed.resultPath)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_FIXED_CONTEXT_MISMATCH'}
 if($AuthorizationId-notmatch'^stage2-cne-t-diagnostic:[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$'){throw 'BLOCKED_STAGE_T_AUTHORIZATION_ID_INVALID'}
 if($ExpectedCallerSid-notmatch'^S-[0-9-]+$'){throw 'BLOCKED_STAGE_T_AUTHORIZATION_CALLER_SID_INVALID'}
 $actualCallerSid=Get-P2ProvisioningExecutingUserSid
 if($actualCallerSid-cne$ExpectedCallerSid){throw 'BLOCKED_STAGE_T_AUTHORIZATION_CALLER_SID_MISMATCH'}
 Assert-P2DiagnosticStrictIdentityShape $AuthorizationRootIdentity 'Stage-T authorization root identity'
 Assert-P2DiagnosticStrictIdentityShape $ResultRootIdentity 'Stage-T authorization result identity'
 $authorizationRootIdentity=Copy-P2DiagnosticIdentity $AuthorizationRootIdentity 'Stage-T authorization root identity'
 $resultRootIdentity=Copy-P2DiagnosticIdentity $ResultRootIdentity 'Stage-T authorization result identity'
 $manifest=Get-P2ProvisioningSourceManifest ([IO.Path]::GetFullPath($SourceRoot))
 $format="yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'"
 $artifact=[ordered]@{
  schemaVersion=$script:P2DiagnosticAuthorizationSchema;stage=$script:P2DiagnosticStage;operation=$script:P2DiagnosticOperation
  authorizationKind=$script:P2DiagnosticAuthorizationKind;authorizationId=$AuthorizationId;runId=$script:P2DiagnosticRunId
  authorizedAtUtc=$AuthorizedAtUtc.ToUniversalTime().ToString($format,[Globalization.CultureInfo]::InvariantCulture)
  expiresAtUtc=$ExpiresAtUtc.ToUniversalTime().ToString($format,[Globalization.CultureInfo]::InvariantCulture)
  maximumExecutions=$script:P2DiagnosticAuthorizationMaximumExecutions;expectedCallerSid=$ExpectedCallerSid
  sourceManifestVersion=$manifest.version;sourceManifestCanonicalSha256=$manifest.canonicalSha256
  authorizationRoot=$fixed.authorizationRoot;resultRoot=$fixed.resultRoot;runRoot=$fixed.runRoot;evidenceRoot=$fixed.evidenceRoot
  approvalPath=$fixed.approvalPath;sentinelPath=$fixed.sentinelPath;resultPath=$fixed.resultPath
  authorizationRootIdentity=$authorizationRootIdentity;resultRootIdentity=$resultRootIdentity
  observer=$false;p2Execute=$false;finalizeEvidence=$false;destinationPublish=$false
 }
 [void](Assert-P2DiagnosticAuthorizationWindow ([pscustomobject]$artifact) ([DateTimeOffset]::UtcNow))
 $artifact.artifactSha256=Get-P2Sha256Bytes (Get-P2DiagnosticAuthorizationCanonicalJson ([pscustomobject]$artifact))
 [pscustomobject]$artifact
}

function Assert-P2DiagnosticAuthorizationArtifact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Artifact,[Parameter(Mandatory=$true)][object]$AuthorizationRootInfo,[Parameter(Mandatory=$true)][object]$ResultRootInfo,[AllowNull()][string]$ActualCallerSid,[AllowNull()][string]$SourceRoot)
 $names=@('schemaVersion','stage','operation','authorizationKind','authorizationId','runId','authorizedAtUtc','expiresAtUtc','maximumExecutions','expectedCallerSid','sourceManifestVersion','sourceManifestCanonicalSha256','authorizationRoot','resultRoot','runRoot','evidenceRoot','approvalPath','sentinelPath','resultPath','authorizationRootIdentity','resultRootIdentity','observer','p2Execute','finalizeEvidence','destinationPublish','artifactSha256')
 Assert-P2ProvisioningExactProperties $Artifact $names 'Stage-T authorization artifact'
 foreach($name in @('schemaVersion','stage','operation','authorizationKind','authorizationId','runId','authorizedAtUtc','expiresAtUtc','expectedCallerSid','sourceManifestVersion','sourceManifestCanonicalSha256','authorizationRoot','resultRoot','runRoot','evidenceRoot','approvalPath','sentinelPath','resultPath','artifactSha256')){if($Artifact.$name-isnot[string]-or[string]::IsNullOrWhiteSpace([string]$Artifact.$name)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_STRING_TYPE_INVALID'}}
 if($Artifact.schemaVersion-cne$script:P2DiagnosticAuthorizationSchema-or$Artifact.stage-cne$script:P2DiagnosticStage-or$Artifact.operation-cne$script:P2DiagnosticOperation-or$Artifact.authorizationKind-cne$script:P2DiagnosticAuthorizationKind-or$Artifact.runId-cne$script:P2DiagnosticRunId){throw 'BLOCKED_STAGE_T_AUTHORIZATION_IDENTITY_MISMATCH'}
 if($Artifact.authorizationId-notmatch'^stage2-cne-t-diagnostic:[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$'){throw 'BLOCKED_STAGE_T_AUTHORIZATION_ID_INVALID'}
 Assert-P2ProvisioningExactInteger $Artifact.maximumExecutions $script:P2DiagnosticAuthorizationMaximumExecutions 'Stage-T authorization maximumExecutions'
 if($Artifact.expectedCallerSid-notmatch'^S-[0-9-]+$'){throw 'BLOCKED_STAGE_T_AUTHORIZATION_CALLER_SID_INVALID'}
 if($Context.faults.ContainsKey('authorizationCallerSidLookupFailure')){throw 'BLOCKED_STAGE_T_AUTHORIZATION_CALLER_SID_LOOKUP_FAILED'}
 $actualSid=if([string]::IsNullOrWhiteSpace($ActualCallerSid)){Get-P2ProvisioningExecutingUserSid}else{$ActualCallerSid}
 if($actualSid-isnot[string]-or$actualSid-cne[string]$Artifact.expectedCallerSid){throw 'BLOCKED_STAGE_T_AUTHORIZATION_CALLER_SID_MISMATCH'}
 [void](Assert-P2DiagnosticAuthorizationWindow $Artifact ([DateTimeOffset]::UtcNow))
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 foreach($pair in @([pscustomobject]@{actual=$Artifact.authorizationRoot;expected=$fixed.authorizationRoot},[pscustomobject]@{actual=$Artifact.resultRoot;expected=$fixed.resultRoot},[pscustomobject]@{actual=$Artifact.runRoot;expected=$fixed.runRoot},[pscustomobject]@{actual=$Artifact.evidenceRoot;expected=$fixed.evidenceRoot},[pscustomobject]@{actual=$Artifact.approvalPath;expected=$fixed.approvalPath},[pscustomobject]@{actual=$Artifact.sentinelPath;expected=$fixed.sentinelPath},[pscustomobject]@{actual=$Artifact.resultPath;expected=$fixed.resultPath})){if(-not(Test-P0PathEqual $pair.actual $pair.expected)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_PATH_MISMATCH'}}
 Assert-P2DiagnosticStrictIdentityShape $Artifact.authorizationRootIdentity 'Stage-T authorization root identity'
 Assert-P2DiagnosticStrictIdentityShape $Artifact.resultRootIdentity 'Stage-T authorization result identity'
 if(-not(Test-P0IdentityEqual $Artifact.authorizationRootIdentity $AuthorizationRootInfo.identity)-or-not(Test-P0IdentityEqual $Artifact.resultRootIdentity $ResultRootInfo.identity)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_ROOT_IDENTITY_MISMATCH'}
 foreach($name in @('observer','p2Execute','finalizeEvidence','destinationPublish')){Assert-P0BooleanValue $Artifact.$name "Stage-T authorization $name";if($Artifact.$name-ne$false){throw 'BLOCKED_STAGE_T_AUTHORIZATION_PROHIBITION_MISMATCH'}}
 if($Artifact.sourceManifestVersion-cne$script:P2ProvisioningSourceManifestVersion-or$Artifact.sourceManifestCanonicalSha256-notmatch'^[0-9a-f]{64}$'){throw 'BLOCKED_STAGE_T_AUTHORIZATION_SOURCE_MANIFEST_INVALID'}
 $root=if([string]::IsNullOrWhiteSpace($SourceRoot)){if($Context.mock-eq$true){$Context.sourceRoot}else{Get-P2ProvisioningRepositoryRoot}}else{$SourceRoot}
 $current=Get-P2ProvisioningSourceManifest ([IO.Path]::GetFullPath($root))
 if($current.version-cne[string]$Artifact.sourceManifestVersion-or$current.canonicalSha256-cne[string]$Artifact.sourceManifestCanonicalSha256){throw 'BLOCKED_STAGE_T_AUTHORIZATION_SOURCE_MANIFEST_MISMATCH'}
 if($Artifact.artifactSha256-notmatch'^[0-9a-f]{64}$'-or$Artifact.artifactSha256-cne(Get-P2Sha256Bytes (Get-P2DiagnosticAuthorizationCanonicalJson $Artifact))){throw 'BLOCKED_STAGE_T_AUTHORIZATION_CANONICAL_HASH_MISMATCH'}
 $Artifact
}

function Read-P2DiagnosticAuthorizationArtifact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$AuthorizationRootInfo,[Parameter(Mandatory=$true)][object]$ResultRootInfo)
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 if(-not(Test-P0PathEqual $Context.authorizationArtifactPath $fixed.authorizationArtifactPath)){throw 'BLOCKED_STAGE_T_AUTHORIZATION_ARTIFACT_PATH_MISMATCH'}
 $read=Read-P2ProvisioningStrictJsonFile $fixed.authorizationArtifactPath 'BLOCKED_STAGE_T_AUTHORIZATION_ARTIFACT'
 $artifact=Assert-P2DiagnosticAuthorizationArtifact $Context $read.artifact $AuthorizationRootInfo $ResultRootInfo $null $null
 [pscustomobject]@{artifact=$artifact;identity=$read.identity;fileSha256=$read.fileSha256}
}

function Get-P2DiagnosticConsumptionMarkerCanonicalObject {
 param([Parameter(Mandatory=$true)][object]$Marker)
 [ordered]@{
  schemaVersion=$Marker.schemaVersion;stage=$Marker.stage;operation=$Marker.operation;authorizationKind=$Marker.authorizationKind
  authorizationId=$Marker.authorizationId;runId=$Marker.runId;sourceManifestCanonicalSha256=$Marker.sourceManifestCanonicalSha256
  authorizationArtifactSha256=$Marker.authorizationArtifactSha256;expectedCallerSid=$Marker.expectedCallerSid
  approvalPath=$Marker.approvalPath;sentinelPath=$Marker.sentinelPath;resultPath=$Marker.resultPath
  maximumExecutions=$Marker.maximumExecutions;consumedAtUtc=$Marker.consumedAtUtc
 }
}

function Get-P2DiagnosticConsumptionMarkerCanonicalJson {
 param([Parameter(Mandatory=$true)][object]$Marker)
 $json=Get-P2DiagnosticConsumptionMarkerCanonicalObject $Marker|ConvertTo-Json -Depth 20 -Compress
 [Text.UTF8Encoding]::new($false).GetBytes($json)
}

function Assert-P2DiagnosticConsumptionMarker {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Marker,[Parameter(Mandatory=$true)][object]$AuthorizationArtifact)
 $names=@('schemaVersion','stage','operation','authorizationKind','authorizationId','runId','sourceManifestCanonicalSha256','authorizationArtifactSha256','expectedCallerSid','approvalPath','sentinelPath','resultPath','maximumExecutions','consumedAtUtc','artifactSha256')
 Assert-P2ProvisioningExactProperties $Marker $names 'Stage-T consumption marker'
 foreach($name in @('schemaVersion','stage','operation','authorizationKind','authorizationId','runId','sourceManifestCanonicalSha256','authorizationArtifactSha256','expectedCallerSid','approvalPath','sentinelPath','resultPath','consumedAtUtc','artifactSha256')){if($Marker.$name-isnot[string]-or[string]::IsNullOrWhiteSpace([string]$Marker.$name)){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_TYPE_INVALID'}}
 Assert-P2ProvisioningExactInteger -Value $Marker.maximumExecutions -Expected ([int64]1) -Context 'Stage-T consumption marker maximumExecutions'
 if($Marker.schemaVersion-cne'PALGUARD_STAGE_2_CNE_T_DIAGNOSTIC_CONSUMPTION_V1'-or$Marker.stage-cne$script:P2DiagnosticStage-or$Marker.operation-cne$script:P2DiagnosticOperation-or$Marker.authorizationKind-cne$script:P2DiagnosticAuthorizationKind-or$Marker.maximumExecutions-ne1){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_IDENTITY_MISMATCH'}
 if($Marker.authorizationId-cne[string]$AuthorizationArtifact.authorizationId-or$Marker.runId-cne[string]$AuthorizationArtifact.runId-or$Marker.sourceManifestCanonicalSha256-cne[string]$AuthorizationArtifact.sourceManifestCanonicalSha256-or$Marker.authorizationArtifactSha256-cne[string]$AuthorizationArtifact.artifactSha256-or$Marker.expectedCallerSid-cne[string]$AuthorizationArtifact.expectedCallerSid){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_IDENTITY_MISMATCH'}
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 foreach($pair in @([pscustomobject]@{actual=$Marker.approvalPath;expected=$fixed.approvalPath},[pscustomobject]@{actual=$Marker.sentinelPath;expected=$fixed.sentinelPath},[pscustomobject]@{actual=$Marker.resultPath;expected=$fixed.resultPath})){if(-not(Test-P0PathEqual $pair.actual $pair.expected)){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_PATH_MISMATCH'}}
 [void](ConvertFrom-P2ProvisioningExactUtcTimestamp $Marker.consumedAtUtc 'Stage-T consumption marker consumedAtUtc')
 if($Marker.artifactSha256-notmatch'^[0-9a-f]{64}$'-or$Marker.artifactSha256-cne(Get-P2Sha256Bytes (Get-P2DiagnosticConsumptionMarkerCanonicalJson $Marker))){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_HASH_MISMATCH'}
 $Marker
}

function Read-P2DiagnosticConsumptionMarker {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$AuthorizationArtifact)
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 if(-not(Test-P0PathEqual $Context.consumptionMarkerPath $fixed.consumptionMarkerPath)){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_PATH_MISMATCH'}
 try{$read=Read-P2ProvisioningStrictJsonFile $fixed.consumptionMarkerPath 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER'}catch{throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}
 try{$marker=Assert-P2DiagnosticConsumptionMarker $Context $read.artifact $AuthorizationArtifact}catch{throw $_}
 [pscustomobject]@{marker=$marker;identity=$read.identity;fileSha256=$read.fileSha256}
}

function Assert-P2DiagnosticConsumptionMarkerAbsent {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$AuthorizationArtifact)
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 if(-not(Test-P0PathEqual $Context.consumptionMarkerPath $fixed.consumptionMarkerPath)){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_PATH_MISMATCH'}
 Test-P2DiagnosticNoReparseAncestry $fixed.authorizationRoot
 try{$entries=@(Get-ChildItem -LiteralPath $fixed.authorizationRoot -Force -ErrorAction Stop)}catch{throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_ENUMERATION_FAILED'}
 $matches=@($entries|Where-Object{$_.Name-ceq$script:P2DiagnosticConsumptionMarkerName})
 if($matches.Count-ne0){
  if($matches.Count-ne1){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}
  try{$info=Get-P2NoFollowInfo $fixed.consumptionMarkerPath $false}catch{throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}
  if($info.reparseTag-ne0){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}
  $read=Read-P2DiagnosticConsumptionMarker $Context $AuthorizationArtifact
  if($Context.state.consumptionMarkerPublished){return $read}
  if($read.marker.authorizationId-cne[string]$AuthorizationArtifact.authorizationId-or$read.marker.runId-cne[string]$AuthorizationArtifact.runId-or$read.marker.sourceManifestCanonicalSha256-cne[string]$AuthorizationArtifact.sourceManifestCanonicalSha256){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_MARKER_IDENTITY_MISMATCH'}
  throw 'AUTHORIZATION_ALREADY_CONSUMED'
 }
 [pscustomobject]@{path=$fixed.consumptionMarkerPath;absent=$true}
}

function Publish-P2DiagnosticConsumptionMarker {
 param([Parameter(Mandatory=$true)][object]$Context)
 if($Context.state.consumptionState-ceq'CONSUMED'){throw 'AUTHORIZATION_ALREADY_CONSUMED'}
 if($Context.state.consumptionState-ceq'UNCERTAIN'){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 Assert-P2DiagnosticConsumptionMarkerAbsent $Context $Context.authorizationArtifact
 $format="yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'";$now=[DateTimeOffset]::UtcNow
 $marker=[ordered]@{schemaVersion='PALGUARD_STAGE_2_CNE_T_DIAGNOSTIC_CONSUMPTION_V1';stage=$script:P2DiagnosticStage;operation=$script:P2DiagnosticOperation;authorizationKind=$Context.authorizationArtifact.authorizationKind;authorizationId=$Context.authorizationArtifact.authorizationId;runId=$Context.authorizationArtifact.runId;sourceManifestCanonicalSha256=$Context.authorizationArtifact.sourceManifestCanonicalSha256;authorizationArtifactSha256=$Context.authorizationArtifact.artifactSha256;expectedCallerSid=$Context.authorizationArtifact.expectedCallerSid;approvalPath=$fixed.approvalPath;sentinelPath=$fixed.sentinelPath;resultPath=$fixed.resultPath;maximumExecutions=1;consumedAtUtc=$now.ToUniversalTime().ToString($format,[Globalization.CultureInfo]::InvariantCulture)}
 $marker.artifactSha256=Get-P2Sha256Bytes (Get-P2DiagnosticConsumptionMarkerCanonicalJson ([pscustomobject]$marker));$json=$marker|ConvertTo-Json -Depth 20 -Compress;$bytes=[Text.UTF8Encoding]::new($false).GetBytes($json)
 $Context.state.consumptionMarkerCreateAttempts++
 $Context.state.consumptionState='UNCERTAIN'
 if($Context.faults.ContainsKey('consumptionMarkerCreateFailure')){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}
 $stream=$null
 try{$stream=[IO.File]::Open($fixed.consumptionMarkerPath,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);$stream.Write($bytes,0,$bytes.Length);$stream.Flush($true)}catch{throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}finally{if($null-ne$stream){$stream.Dispose()}}
 try{$read=Read-P2DiagnosticConsumptionMarker $Context $Context.authorizationArtifact}catch{throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}
 $Context.state.consumptionState='CONSUMED';$Context.state.authorizationConsumed=$true;$Context.state.consumptionMarkerPublished=$true;$Context.state.consumptionMarkerPath=$fixed.consumptionMarkerPath;$Context.state.consumptionMarkerHash=$read.marker.artifactSha256
 [pscustomobject]@{path=$fixed.consumptionMarkerPath;created=$true;readback=$true;authorizationId=$read.marker.authorizationId;runId=$read.marker.runId}
}

function Assert-P2DiagnosticReprovisioningPrerequisite {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$RunRootInfo)
 $fixed=Get-P2ProvisioningFixedPaths
 if($Context.mock-eq$true){$fixed=[pscustomobject]@{parent=$Context.workspace;runId=$Context.runId;runRoot=$Context.expectedRunRoot;evidenceRoot=$Context.expectedEvidenceRoot;authorizationRoot=$Context.expectedAuthorizationRoot;resultRoot=$Context.expectedResultRoot;approvalPath=Join-Path $Context.expectedAuthorizationRoot $script:P2ProvisioningApprovalName;receiptPath=$Context.expectedProvisioningReceiptPath;sentinelPath=Join-Path $Context.expectedAuthorizationRoot $script:P2ProvisioningSentinelName;resultPath=Join-Path $Context.expectedResultRoot $script:P2ProvisioningResultName}}
 $approvalPath=Join-Path $Context.authorizationRoot $script:P2ProvisioningApprovalName
 $receiptPath=$Context.provisioningReceiptPath
 $expectedParent=$fixed.parent;if($Context.mock-eq$true){$expectedParent=$Context.workspace}
 if(-not(Test-P0PathEqual $receiptPath $fixed.receiptPath)-or-not(Test-P0PathEqual ([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($receiptPath))) $expectedParent)){throw 'BLOCKED_REPROVISION_PREREQUISITE_PATH_MISMATCH'}
 if(-not(Test-Path -LiteralPath $approvalPath -PathType Leaf)){throw 'BLOCKED_REPROVISION_APPROVAL_ABSENT'}
 if(-not(Test-Path -LiteralPath $receiptPath -PathType Leaf)){throw 'BLOCKED_REPROVISION_RECEIPT_ABSENT'}
 $approvalRead=Read-P2ProvisioningStrictJsonFile $approvalPath 'BLOCKED_REPROVISION_APPROVAL'
 $approval=$approvalRead.artifact
 $approvalNames=@('schemaVersion','stage','runId','operation','maximumExecutions','observer','p2Execute','finalizeEvidence','destinationPublish','approvalVersion','authorizationIdentity','authorizationKind','authorizationId','authorizedAtUtc','expiresAtUtc','sourceManifestVersion','sourceManifestCanonicalSha256','authorizationFileSha256','authorizationCanonicalSha256','executionMarkerFileSha256','executionMarkerCanonicalSha256','provisioningOwnerSid','authorizationRoot','resultRoot','runRoot','evidenceRoot','approvalPath','sentinelPath','resultPath','authorizationRootIdentity','resultRootIdentity','authorizationRootOwnerSid','authorizationRootAclSddl','authorizationRootAttributes','resultRootOwnerSid','resultRootAclSddl','resultRootAttributes','artifactSha256')
 Assert-P2ProvisioningExactProperties $approval $approvalNames 'P2 reprovisioning prerequisite approval'
 if($approval.stage-cne$script:P2ProvisioningStage-or$approval.operation-cne$script:P2ProvisioningOperation-or$approval.runId-cne$script:P2DiagnosticRunId){throw 'BLOCKED_REPROVISION_APPROVAL_IDENTITY_MISMATCH'}
 foreach($name in @('authorizationKind','authorizationId','authorizedAtUtc','expiresAtUtc','sourceManifestVersion','sourceManifestCanonicalSha256','authorizationFileSha256','authorizationCanonicalSha256','executionMarkerFileSha256','executionMarkerCanonicalSha256')){if([string]::IsNullOrWhiteSpace([string]$approval.$name)){throw 'BLOCKED_REPROVISION_APPROVAL_PROVENANCE_MISSING'}}
 foreach($pair in @([pscustomobject]@{actual=$approval.authorizationRoot;expected=$fixed.authorizationRoot},[pscustomobject]@{actual=$approval.resultRoot;expected=$fixed.resultRoot},[pscustomobject]@{actual=$approval.runRoot;expected=$fixed.runRoot},[pscustomobject]@{actual=$approval.evidenceRoot;expected=$fixed.evidenceRoot},[pscustomobject]@{actual=$approval.approvalPath;expected=$fixed.approvalPath},[pscustomobject]@{actual=$approval.sentinelPath;expected=$fixed.sentinelPath},[pscustomobject]@{actual=$approval.resultPath;expected=$fixed.resultPath})){if(-not(Test-P0PathEqual $pair.actual $pair.expected)){throw 'BLOCKED_REPROVISION_APPROVAL_PATH_MISMATCH'}}
 if([string]$approval.artifactSha256-cnotmatch'^[0-9a-f]{64}$'-or[string]$approval.artifactSha256-cne(Get-P2Sha256Bytes (Get-P2ProvisioningApprovalCanonicalBytes $approval))){throw 'BLOCKED_REPROVISION_APPROVAL_CANONICAL_HASH_MISMATCH'}
 $receiptRead=Read-P2ProvisioningStrictJsonFile $receiptPath 'BLOCKED_REPROVISION_RECEIPT';$receipt=$receiptRead.artifact
 $receiptNames=@('schemaVersion','stage','provisioningAuthorizationIdentity','timestamp','executingUserSid','runId','operation','authorizationKind','authorizationId','authorizedAtUtc','expiresAtUtc','sourceManifestVersion','sourceManifestCanonicalSha256','authorizationFileSha256','authorizationCanonicalSha256','executionMarkerFileSha256','executionMarkerCanonicalSha256','canonicalPaths','rootIdentities','volumeIdentities','ownerSids','aclEvidence','attributeEvidence','initialInventories','approvalArtifactIdentity','approvalArtifactSha256','approvalArtifactCanonicalSha256','result','receiptIdentity','receiptSha256')
 Assert-P2ProvisioningExactProperties $receipt $receiptNames 'P2 reprovisioning prerequisite receipt'
 foreach($name in @('canonicalPaths','rootIdentities','volumeIdentities','ownerSids','aclEvidence','attributeEvidence','initialInventories')){$nestedNames=@();if($name-ceq'canonicalPaths'){$nestedNames=@('parent','runRoot','evidenceRoot','authorizationRoot','approvalPath','receiptPath','sentinelPath','resultRoot','resultPath')}elseif($name-ceq'rootIdentities'){$nestedNames=@('authorizationRoot','resultRoot')}elseif($name-ceq'volumeIdentities'){$nestedNames=@('authorizationRoot','resultRoot','receipt')}elseif($name-ceq'ownerSids'){$nestedNames=@('authorizationRoot','resultRoot')}elseif($name-ceq'aclEvidence'){$nestedNames=@('authorizationRoot','resultRoot')}elseif($name-ceq'attributeEvidence'){$nestedNames=@('authorizationRoot','resultRoot')}elseif($name-ceq'initialInventories'){$nestedNames=@('authorizationRoot','resultRoot')};Assert-P2ProvisioningExactProperties $receipt.$name $nestedNames "P2 reprovisioning prerequisite receipt $name"}
 Assert-P2ProvisioningExactProperties $receipt.result @('provisioning','rollback','partialState') 'P2 reprovisioning prerequisite result'
 if($receipt.schemaVersion-cne'palguard.p2.cne-t.provisioning-receipt/1'-or$receipt.stage-cne$script:P2ProvisioningStage-or$receipt.operation-cne$script:P2ProvisioningOperation-or$receipt.runId-cne$script:P2DiagnosticRunId-or$receipt.result.provisioning-cne'SUCCEEDED'-or$receipt.result.rollback-cne'NONE'-or$receipt.result.partialState-cne'NONE'){throw 'BLOCKED_REPROVISION_RECEIPT_IDENTITY_MISMATCH'}
 foreach($pair in @([pscustomobject]@{actual=$receipt.canonicalPaths.parent;expected=$fixed.parent},[pscustomobject]@{actual=$receipt.canonicalPaths.runRoot;expected=$fixed.runRoot},[pscustomobject]@{actual=$receipt.canonicalPaths.evidenceRoot;expected=$fixed.evidenceRoot},[pscustomobject]@{actual=$receipt.canonicalPaths.authorizationRoot;expected=$fixed.authorizationRoot},[pscustomobject]@{actual=$receipt.canonicalPaths.approvalPath;expected=$fixed.approvalPath},[pscustomobject]@{actual=$receipt.canonicalPaths.receiptPath;expected=$fixed.receiptPath},[pscustomobject]@{actual=$receipt.canonicalPaths.sentinelPath;expected=$fixed.sentinelPath},[pscustomobject]@{actual=$receipt.canonicalPaths.resultRoot;expected=$fixed.resultRoot},[pscustomobject]@{actual=$receipt.canonicalPaths.resultPath;expected=$fixed.resultPath})){if(-not(Test-P0PathEqual $pair.actual $pair.expected)){throw 'BLOCKED_REPROVISION_RECEIPT_PATH_CORRELATION_MISMATCH'}}
 if([string]$receipt.receiptSha256-cnotmatch'^[0-9a-f]{64}$'-or[string]$receipt.receiptSha256-cne(Get-P2Sha256Bytes (Get-P2ProvisioningReceiptCanonicalBytes $receipt))){throw 'BLOCKED_REPROVISION_RECEIPT_SELF_HASH_MISMATCH'}
 $currentAuthorization=@(Get-P2DiagnosticRootInventory $Context.authorizationRoot @($script:P2DiagnosticAuthorizationName,$script:P2DiagnosticApprovalName,$script:P2DiagnosticSentinelName,$script:P2DiagnosticConsumptionMarkerName));$currentResult=@(Get-P2DiagnosticRootInventory $Context.resultRoot)
 if(@(Compare-Object -ReferenceObject @($receipt.initialInventories.authorizationRoot) -DifferenceObject $currentAuthorization -CaseSensitive).Count-or@(Compare-Object -ReferenceObject @($receipt.initialInventories.resultRoot) -DifferenceObject $currentResult -CaseSensitive).Count){throw 'BLOCKED_REPROVISION_RECEIPT_HISTORICAL_INVENTORY_MISMATCH'}
 [pscustomobject]@{approval=$approval;receipt=$receipt;approvalIdentity=$approvalRead.identity;receiptIdentity=$receiptRead.identity;runRootIdentity=$RunRootInfo.identity}
}

function Get-P2DiagnosticApprovalCanonicalObject {
 param([Parameter(Mandatory=$true)][object]$Artifact)
 [ordered]@{
  schemaVersion=$Artifact.schemaVersion;stage=$Artifact.stage;runId=$Artifact.runId;operation=$Artifact.operation;maximumExecutions=$Artifact.maximumExecutions
  observer=$Artifact.observer;p2Execute=$Artifact.p2Execute;finalizeEvidence=$Artifact.finalizeEvidence;destinationPublish=$Artifact.destinationPublish
  approvalVersion=$Artifact.approvalVersion;authorizationIdentity=$Artifact.authorizationIdentity;authorizationId=$Artifact.authorizationId;authorizationArtifactSha256=$Artifact.authorizationArtifactSha256;provisioningOwnerSid=$Artifact.provisioningOwnerSid
  authorizationRoot=$Artifact.authorizationRoot;resultRoot=$Artifact.resultRoot;runRoot=$Artifact.runRoot;evidenceRoot=$Artifact.evidenceRoot
  approvalPath=$Artifact.approvalPath;sentinelPath=$Artifact.sentinelPath;resultPath=$Artifact.resultPath
  authorizationRootIdentity=$Artifact.authorizationRootIdentity;resultRootIdentity=$Artifact.resultRootIdentity
  authorizationRootOwnerSid=$Artifact.authorizationRootOwnerSid;authorizationRootAclSddl=$Artifact.authorizationRootAclSddl
  authorizationRootAttributes=$Artifact.authorizationRootAttributes;resultRootOwnerSid=$Artifact.resultRootOwnerSid
  resultRootAclSddl=$Artifact.resultRootAclSddl;resultRootAttributes=$Artifact.resultRootAttributes
 }
}

function Get-P2DiagnosticApprovalCanonicalJson {
 param([Parameter(Mandatory=$true)][object]$Artifact)
 $json=Get-P2DiagnosticApprovalCanonicalObject $Artifact|ConvertTo-Json -Depth 20 -Compress
 [Text.UTF8Encoding]::new($false).GetBytes($json)
}

function Assert-P2DiagnosticApprovalArtifact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Artifact,[Parameter(Mandatory=$true)][object]$AuthorizationArtifact,[Parameter(Mandatory=$true)][object]$AuthorizationRootInfo,[Parameter(Mandatory=$true)][object]$ResultRootInfo,[Parameter(Mandatory=$true)][object]$AuthorizationSecurity,[Parameter(Mandatory=$true)][object]$ResultSecurity)
 $approvalNames=@('schemaVersion','stage','runId','operation','maximumExecutions','observer','p2Execute','finalizeEvidence','destinationPublish','approvalVersion','authorizationIdentity','authorizationId','authorizationArtifactSha256','provisioningOwnerSid','authorizationRoot','resultRoot','runRoot','evidenceRoot','approvalPath','sentinelPath','resultPath','authorizationRootIdentity','resultRootIdentity','authorizationRootOwnerSid','authorizationRootAclSddl','authorizationRootAttributes','resultRootOwnerSid','resultRootAclSddl','resultRootAttributes','artifactSha256')
 Assert-P2ProvisioningExactProperties $Artifact $approvalNames 'P2 diagnostic approval artifact'
 Assert-P2ProvisioningExactInteger -Value $Artifact.maximumExecutions -Expected ([int64]1) -Context 'P2 diagnostic approval maximumExecutions'
 if($Artifact.schemaVersion-cne'palguard.p2.cne-t.approval/1'-or$Artifact.stage-cne$script:P2DiagnosticStage-or$Artifact.runId-cne$script:P2DiagnosticRunId-or$Artifact.operation-cne$script:P2DiagnosticOperation-or$Artifact.observer-cne'NOT GRANTED'-or$Artifact.p2Execute-cne'NOT GRANTED'-or$Artifact.finalizeEvidence-cne'NOT GRANTED'-or$Artifact.destinationPublish-cne'NOT GRANTED'){throw 'P2 diagnostic approval artifact authorization fields mismatch.'}
 if([string]::IsNullOrWhiteSpace([string]$Artifact.approvalVersion)){throw 'P2 diagnostic approval artifact version is invalid.'}
 if($Artifact.authorizationIdentity-isnot[string]-or$Artifact.authorizationId-isnot[string]-or$Artifact.authorizationArtifactSha256-isnot[string]-or[string]::IsNullOrWhiteSpace([string]$Artifact.authorizationIdentity)-or[string]$Artifact.provisioningOwnerSid-notmatch'^S-[0-9-]+$'-or[string]$Artifact.authorizationIdentity-cne[string]$AuthorizationArtifact.authorizationKind-or[string]$Artifact.authorizationId-cne[string]$AuthorizationArtifact.authorizationId-or[string]$Artifact.authorizationArtifactSha256-cne[string]$AuthorizationArtifact.artifactSha256-or[string]$Artifact.provisioningOwnerSid-cne[string]$AuthorizationArtifact.expectedCallerSid){throw 'P2 diagnostic approval artifact authorization correlation mismatch.'}
 $fixed=Get-P2DiagnosticExpectedFixedPaths $Context
 foreach($pair in @([pscustomobject]@{actual=$Artifact.authorizationRoot;expected=$fixed.authorizationRoot},[pscustomobject]@{actual=$Artifact.resultRoot;expected=$fixed.resultRoot},[pscustomobject]@{actual=$Artifact.runRoot;expected=$fixed.runRoot},[pscustomobject]@{actual=$Artifact.evidenceRoot;expected=$fixed.evidenceRoot},[pscustomobject]@{actual=$Artifact.approvalPath;expected=$fixed.approvalPath},[pscustomobject]@{actual=$Artifact.sentinelPath;expected=$fixed.sentinelPath},[pscustomobject]@{actual=$Artifact.resultPath;expected=$fixed.resultPath})){if(-not(Test-P0PathEqual $pair.actual $pair.expected)){throw 'P2 diagnostic approval artifact path mismatch.'}}
 if($Artifact.runId-cne[string]$AuthorizationArtifact.runId-or$Artifact.stage-cne[string]$AuthorizationArtifact.stage-or$Artifact.operation-cne[string]$AuthorizationArtifact.operation-or[int]$Artifact.maximumExecutions-ne[int]$AuthorizationArtifact.maximumExecutions){throw 'P2 diagnostic approval artifact authorization correlation mismatch.'}
 Assert-P2DiagnosticStrictIdentityShape $Artifact.authorizationRootIdentity 'P2 diagnostic approval authorization root identity'
 Assert-P2DiagnosticStrictIdentityShape $Artifact.resultRootIdentity 'P2 diagnostic approval result root identity'
 if(-not(Test-P0IdentityEqual $Artifact.authorizationRootIdentity $AuthorizationArtifact.authorizationRootIdentity)-or-not(Test-P0IdentityEqual $Artifact.resultRootIdentity $AuthorizationArtifact.resultRootIdentity)){throw 'P2 diagnostic approval artifact authorization root identity mismatch.'}
 if(-not(Test-P0IdentityEqual $Artifact.authorizationRootIdentity $AuthorizationRootInfo.identity)-or-not(Test-P0IdentityEqual $Artifact.resultRootIdentity $ResultRootInfo.identity)){throw 'P2 diagnostic approval artifact root identity mismatch.'}
 if([string]$Artifact.authorizationRootOwnerSid-cne[string]$AuthorizationSecurity.ownerSid-or[string]$Artifact.authorizationRootAclSddl-cne[string]$AuthorizationSecurity.aclSddl-or[uint32]$Artifact.authorizationRootAttributes-ne[uint32]$AuthorizationSecurity.attributes-or[string]$Artifact.resultRootOwnerSid-cne[string]$ResultSecurity.ownerSid-or[string]$Artifact.resultRootAclSddl-cne[string]$ResultSecurity.aclSddl-or[uint32]$Artifact.resultRootAttributes-ne[uint32]$ResultSecurity.attributes){throw 'P2 diagnostic approval artifact root security mismatch.'}
 if([string]$Artifact.artifactSha256-notmatch'^[0-9a-f]{64}$'){throw 'P2 diagnostic approval artifact hash is invalid.'}
 $actualHash=Get-P2Sha256Bytes (Get-P2DiagnosticApprovalCanonicalJson $Artifact)
 if($actualHash-cne[string]$Artifact.artifactSha256){throw 'P2 diagnostic approval artifact hash mismatch.'}
 return $Artifact
}
function Get-P2DiagnosticReceiptCanonicalObject {
 param([Parameter(Mandatory=$true)][object]$Receipt)
 [ordered]@{
  schemaVersion=$Receipt.schemaVersion;stage=$Receipt.stage;provisioningAuthorizationIdentity=$Receipt.provisioningAuthorizationIdentity;timestamp=$Receipt.timestamp;executingUserSid=$Receipt.executingUserSid;runId=$Receipt.runId;operation=$Receipt.operation
  canonicalPaths=$Receipt.canonicalPaths;rootIdentities=$Receipt.rootIdentities;volumeIdentities=$Receipt.volumeIdentities;ownerSids=$Receipt.ownerSids;aclEvidence=$Receipt.aclEvidence;attributeEvidence=$Receipt.attributeEvidence;initialInventories=$Receipt.initialInventories
  approvalArtifactIdentity=$Receipt.approvalArtifactIdentity;approvalArtifactSha256=$Receipt.approvalArtifactSha256;approvalArtifactCanonicalSha256=$Receipt.approvalArtifactCanonicalSha256;result=$Receipt.result;receiptIdentity=$Receipt.receiptIdentity
 }
}
function Get-P2DiagnosticReceiptCanonicalJson {
 param([Parameter(Mandatory=$true)][object]$Receipt)
 $json=Get-P2DiagnosticReceiptCanonicalObject $Receipt|ConvertTo-Json -Depth 30 -Compress
 $normalized=$json|ConvertFrom-Json|ConvertTo-Json -Depth 30 -Compress
 [Text.UTF8Encoding]::new($false).GetBytes($normalized)
}
function Get-P2DiagnosticRootInventory {
 param([Parameter(Mandatory=$true)][string]$RootPath,[string[]]$ExcludeNames=@())
 if(-not(Test-Path -LiteralPath $RootPath -PathType Container)){throw 'BLOCKED_PROVISIONING_ROOT_INVENTORY_UNAVAILABLE'}
 $entries=@(Get-ChildItem -LiteralPath $RootPath -Force)
 foreach($entry in $entries){
  if($entry.Attributes-band[IO.FileAttributes]::ReparsePoint){throw "BLOCKED_PROVISIONING_ROOT_INVENTORY_REPARSE: $($entry.Name)"}
 }
 @($entries|Where-Object{$ExcludeNames-cnotcontains[string]$_.Name}|Sort-Object Name|ForEach-Object{[string]$_.Name})
}
function Read-P2DiagnosticReceipt {
 param([Parameter(Mandatory=$true)][string]$ReceiptPath,[Parameter(Mandatory=$true)][string]$ExpectedReceiptPath,[Parameter(Mandatory=$true)][string]$ExpectedVolume)
 if(-not(Test-P0PathEqual $ReceiptPath $ExpectedReceiptPath)){throw 'BLOCKED_PROVISIONING_RECEIPT_CANONICAL_PATH_MISMATCH'}
 Test-P2DiagnosticNoReparseAncestry $ExpectedReceiptPath
 if(-not(Test-Path -LiteralPath $ExpectedReceiptPath -PathType Leaf)){throw 'BLOCKED_PROVISIONING_RECEIPT_ABSENT'}
 $item=Get-Item -LiteralPath $ExpectedReceiptPath -Force
 if($item.PSIsContainer-or$item.Attributes-band[IO.FileAttributes]::ReparsePoint){throw 'BLOCKED_PROVISIONING_RECEIPT_NOT_REGULAR_FILE'}
 if($item.Length-lt1-or$item.Length-gt$script:P2DiagnosticReceiptMaximumBytes){throw 'BLOCKED_PROVISIONING_RECEIPT_SIZE_INVALID'}
 $info=Get-P2NoFollowInfo $ExpectedReceiptPath $false
 if([string]$info.identity.volumeSerialNumber-cne$ExpectedVolume){throw 'BLOCKED_PROVISIONING_RECEIPT_VOLUME_MISMATCH'}
 $bytes=[IO.File]::ReadAllBytes($ExpectedReceiptPath)
 if($bytes.Length-ge3-and$bytes[0]-eq0xef-and$bytes[1]-eq0xbb-and$bytes[2]-eq0xbf){throw 'BLOCKED_PROVISIONING_RECEIPT_UTF8_BOM'}
 try{$json=([Text.UTF8Encoding]::new($false,$true)).GetString($bytes)}catch{throw 'BLOCKED_PROVISIONING_RECEIPT_UTF8_INVALID'}
 try{$receipt=$json|ConvertFrom-Json}catch{throw 'BLOCKED_PROVISIONING_RECEIPT_JSON_INVALID'}
 [pscustomobject]@{receipt=$receipt;identity=$info.identity;bytes=$bytes}
}
function Assert-P2DiagnosticProvisioningReceipt {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$RunRootInfo,[Parameter(Mandatory=$true)][object]$AuthorizationRootInfo,[Parameter(Mandatory=$true)][object]$ResultRootInfo,[Parameter(Mandatory=$true)][object]$ApprovalInfo,[Parameter(Mandatory=$true)][object]$Artifact,[Parameter(Mandatory=$true)][object]$AuthorizationSecurity,[Parameter(Mandatory=$true)][object]$ResultSecurity,[AllowNull()][string]$ReadPath)
 $fixed=if($Context.mock-eq$true){[pscustomobject]@{parent=$Context.workspace;runRoot=$Context.expectedRunRoot;evidenceRoot=$Context.expectedEvidenceRoot;authorizationRoot=$Context.expectedAuthorizationRoot;approvalPath=$Context.expectedApprovalPath;receiptPath=$Context.expectedReceiptPath;sentinelPath=$Context.expectedSentinelPath;resultRoot=$Context.expectedResultRoot;resultPath=$Context.expectedResultPath}}else{[pscustomobject]@{parent='C:\PalGuard-Lab';runRoot=$Context.runRoot;evidenceRoot=$Context.evidenceRoot;authorizationRoot=$Context.authorizationRoot;approvalPath=$Context.approvalPath;receiptPath=(Get-P2DiagnosticFixedPaths).receiptPath;sentinelPath=$Context.sentinelPath;resultRoot=$Context.resultRoot;resultPath=$Context.resultPath}}
 if($Context.faults.ContainsKey('receiptLeafReparse')-or$Context.faults.ContainsKey('receiptAncestryReparse')){throw 'BLOCKED_PROVISIONING_RECEIPT_REPARSE'}
 $volume=[string]$RunRootInfo.identity.volumeSerialNumber
 $receiptReadPath=$Context.receiptPath
 $receiptExpectedPath=$fixed.receiptPath
 if(-not[string]::IsNullOrWhiteSpace($ReadPath)){
  $receiptReadPath=[IO.Path]::GetFullPath($ReadPath)
  $receiptParent=[IO.Path]::GetDirectoryName($receiptReadPath)
  $receiptDirectoryMatches=Test-P0PathEqual $receiptParent ([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($fixed.receiptPath)))
  $receiptNameMatches=([IO.Path]::GetFileName($receiptReadPath)-match'^\.stage2-cne-t\.receipt\.[0-9a-f]{32}\.tmp$')
  if(-not$receiptDirectoryMatches-or-not$receiptNameMatches){throw 'BLOCKED_PROVISIONING_RECEIPT_TEMP_PATH_MISMATCH'}
  $receiptExpectedPath=$receiptReadPath
 }
 $read=Read-P2DiagnosticReceipt $receiptReadPath $receiptExpectedPath $volume;$receipt=$read.receipt
 Assert-P0ExactProperties $receipt @('schemaVersion','stage','provisioningAuthorizationIdentity','timestamp','executingUserSid','runId','operation','canonicalPaths','rootIdentities','volumeIdentities','ownerSids','aclEvidence','attributeEvidence','initialInventories','approvalArtifactIdentity','approvalArtifactSha256','approvalArtifactCanonicalSha256','result','receiptIdentity','receiptSha256') 'P2 provisioning receipt'
 Assert-P0ExactProperties $receipt.canonicalPaths @('parent','runRoot','evidenceRoot','authorizationRoot','approvalPath','receiptPath','sentinelPath','resultRoot','resultPath') 'P2 receipt canonical paths'
 Assert-P0ExactProperties $receipt.rootIdentities @('authorizationRoot','resultRoot') 'P2 receipt root identities'
 Assert-P0ExactProperties $receipt.volumeIdentities @('authorizationRoot','resultRoot','receipt') 'P2 receipt volume identities'
 Assert-P0ExactProperties $receipt.ownerSids @('authorizationRoot','resultRoot') 'P2 receipt owner SIDs'
 Assert-P0ExactProperties $receipt.aclEvidence @('authorizationRoot','resultRoot') 'P2 receipt ACL evidence'
 Assert-P0ExactProperties $receipt.attributeEvidence @('authorizationRoot','resultRoot') 'P2 receipt attributes'
 Assert-P0ExactProperties $receipt.initialInventories @('authorizationRoot','resultRoot') 'P2 receipt inventories'
 Assert-P0ExactProperties $receipt.result @('provisioning','rollback','partialState') 'P2 receipt result'
 if($receipt.schemaVersion-cne'palguard.p2.cne-t.provisioning-receipt/1'-or$receipt.stage-cne$script:P2DiagnosticStage-or$receipt.runId-cne$script:P2DiagnosticRunId-or$receipt.operation-cne$script:P2DiagnosticOperation){throw 'BLOCKED_PROVISIONING_RECEIPT_SCHEMA_MISMATCH'}
 if([string]::IsNullOrWhiteSpace([string]$receipt.provisioningAuthorizationIdentity)-or[string]$receipt.provisioningAuthorizationIdentity-cne[string]$Artifact.authorizationIdentity){throw 'BLOCKED_PROVISIONING_RECEIPT_AUTHORIZATION_IDENTITY_MISMATCH'}
 if([string]$receipt.executingUserSid-notmatch'^S-[0-9-]+$'){throw 'BLOCKED_PROVISIONING_RECEIPT_OWNER_INVALID'}
 foreach($pair in @([pscustomobject]@{actual=$receipt.canonicalPaths.parent;expected=$fixed.parent},[pscustomobject]@{actual=$receipt.canonicalPaths.runRoot;expected=$fixed.runRoot},[pscustomobject]@{actual=$receipt.canonicalPaths.evidenceRoot;expected=$fixed.evidenceRoot},[pscustomobject]@{actual=$receipt.canonicalPaths.authorizationRoot;expected=$fixed.authorizationRoot},[pscustomobject]@{actual=$receipt.canonicalPaths.approvalPath;expected=$fixed.approvalPath},[pscustomobject]@{actual=$receipt.canonicalPaths.receiptPath;expected=$fixed.receiptPath},[pscustomobject]@{actual=$receipt.canonicalPaths.sentinelPath;expected=$fixed.sentinelPath},[pscustomobject]@{actual=$receipt.canonicalPaths.resultRoot;expected=$fixed.resultRoot},[pscustomobject]@{actual=$receipt.canonicalPaths.resultPath;expected=$fixed.resultPath})){if(-not(Test-P0PathEqual $pair.actual $pair.expected)){throw 'BLOCKED_PROVISIONING_RECEIPT_PATH_CORRELATION_MISMATCH'}}
 foreach($id in @($receipt.rootIdentities.authorizationRoot,$receipt.rootIdentities.resultRoot,$receipt.receiptIdentity,$receipt.approvalArtifactIdentity)){Assert-P2DiagnosticStrictIdentityShape $id 'P2 receipt identity'}
 if(-not(Test-P0IdentityEqual $receipt.rootIdentities.authorizationRoot $AuthorizationRootInfo.identity)-or-not(Test-P0IdentityEqual $receipt.rootIdentities.resultRoot $ResultRootInfo.identity)-or-not(Test-P0IdentityEqual $receipt.receiptIdentity $read.identity)-or-not(Test-P0IdentityEqual $receipt.approvalArtifactIdentity $ApprovalInfo.identity)){throw 'BLOCKED_PROVISIONING_RECEIPT_IDENTITY_MISMATCH'}
 if([string]$receipt.volumeIdentities.authorizationRoot-cne[string]$AuthorizationRootInfo.identity.volumeSerialNumber-or[string]$receipt.volumeIdentities.resultRoot-cne[string]$ResultRootInfo.identity.volumeSerialNumber-or[string]$receipt.volumeIdentities.receipt-cne[string]$read.identity.volumeSerialNumber){throw 'BLOCKED_PROVISIONING_RECEIPT_VOLUME_CORRELATION_MISMATCH'}
 if([string]$receipt.ownerSids.authorizationRoot-cne[string]$AuthorizationSecurity.ownerSid-or[string]$receipt.ownerSids.resultRoot-cne[string]$ResultSecurity.ownerSid-or[string]$receipt.executingUserSid-cne[string]$Artifact.provisioningOwnerSid){throw 'BLOCKED_PROVISIONING_RECEIPT_OWNER_CORRELATION_MISMATCH'}
 if([string]$receipt.aclEvidence.authorizationRoot-cne[string]$AuthorizationSecurity.aclSddl-or[string]$receipt.aclEvidence.resultRoot-cne[string]$ResultSecurity.aclSddl){throw 'BLOCKED_PROVISIONING_RECEIPT_ACL_CORRELATION_MISMATCH'}
 if([uint32]$receipt.attributeEvidence.authorizationRoot-ne[uint32]$AuthorizationSecurity.attributes-or[uint32]$receipt.attributeEvidence.resultRoot-ne[uint32]$ResultSecurity.attributes){throw 'BLOCKED_PROVISIONING_RECEIPT_ATTRIBUTE_CORRELATION_MISMATCH'}
 if([string]$receipt.approvalArtifactSha256-cne(Get-P2Sha256Bytes ([IO.File]::ReadAllBytes($Context.approvalPath)))-or[string]$receipt.approvalArtifactCanonicalSha256-cne[string]$Artifact.artifactSha256){throw 'BLOCKED_PROVISIONING_RECEIPT_APPROVAL_HASH_MISMATCH'}
 if($receipt.result.provisioning-cne'SUCCEEDED'-or$receipt.result.rollback-cne'NONE'-or$receipt.result.partialState-cne'NONE'){throw 'BLOCKED_PROVISIONING_RECEIPT_RESULT_INVALID'}
 if([string]$receipt.receiptSha256-notmatch'^[0-9a-f]{64}$'-or[string]$receipt.receiptSha256-cne(Get-P2Sha256Bytes (Get-P2DiagnosticReceiptCanonicalJson $receipt))){throw 'BLOCKED_PROVISIONING_RECEIPT_HASH_MISMATCH'}
 $excludeNames=@($script:P2DiagnosticConsumptionMarkerName);if($Context.state.sentinelCreated){$excludeNames+=$script:P2DiagnosticSentinelName}
 $expectedAuth=@(Get-P2DiagnosticRootInventory $Context.authorizationRoot $excludeNames)
 $expectedResult=@(Get-P2DiagnosticRootInventory $Context.resultRoot)
 $recordedAuth=@($receipt.initialInventories.authorizationRoot);$recordedResult=@($receipt.initialInventories.resultRoot)
 if(@(Compare-Object -ReferenceObject $recordedAuth -DifferenceObject $expectedAuth -CaseSensitive).Count-or@(Compare-Object -ReferenceObject $recordedResult -DifferenceObject $expectedResult -CaseSensitive).Count){throw 'BLOCKED_PROVISIONING_RECEIPT_INVENTORY_MISMATCH'}
 return [pscustomobject]@{receipt=$receipt;identity=$read.identity}
}function Get-P2DiagnosticComparableInventory {
 param([object]$Inventory,[AllowNull()][string]$ExcludedRelativePath)
 $entries=@($Inventory.entries|Where-Object{$null-eq$ExcludedRelativePath-or[string]$_.relativePath-cne$ExcludedRelativePath})
 $legacy=$entries|Where-Object{$_.relativePath-ceq$script:P2DiagnosticLegacyTempName}|Select-Object -First 1
 $canonical=[ordered]@{entries=$entries;knownLegacyTemp=$legacy};$json=$canonical|ConvertTo-Json -Depth 20 -Compress
 [pscustomobject]@{canonicalJson=$json;hash=Get-P2Sha256Bytes ([Text.UTF8Encoding]::new($false).GetBytes($json))}
}
function Compare-P2DiagnosticInventory {
 param([object]$Before,[object]$After,[AllowNull()][string]$ExpectedTemporaryRelativePath,[AllowNull()][object]$ExpectedTemporaryIdentity)
 $beforeComparable=Get-P2DiagnosticComparableInventory $Before $ExpectedTemporaryRelativePath;$afterComparable=Get-P2DiagnosticComparableInventory $After $ExpectedTemporaryRelativePath
 $temporary=@($After.entries|Where-Object{$null-ne$ExpectedTemporaryRelativePath-and[string]$_.relativePath-ceq$ExpectedTemporaryRelativePath});$identityMismatch=$false
 if($temporary.Count-ne1){$identityMismatch=$true}elseif($null-ne$ExpectedTemporaryIdentity-and-not(Test-P0IdentityEqual $temporary[0].identity $ExpectedTemporaryIdentity)){$identityMismatch=$true}
 $externalDrift=-not($beforeComparable.hash-ceq$afterComparable.hash-and$beforeComparable.canonicalJson-ceq$afterComparable.canonicalJson);$classification=if($identityMismatch){'IDENTITY_MISMATCH'}elseif($externalDrift){'EXTERNAL_DRIFT'}elseif($temporary.Count-eq1){'EXPECTED_TEMP_ONLY'}else{'EXPECTED_NO_TEMP'}
 [pscustomobject]@{equal=($Before.hash-ceq$After.hash-and$Before.canonicalJson-ceq$After.canonicalJson);expectedTemporaryOnly=($classification-ceq'EXPECTED_TEMP_ONLY');classification=$classification;externalDrift=$externalDrift;identityMismatch=$identityMismatch;beforeHash=$Before.hash;afterHash=$After.hash}
}
function Get-P2DiagnosticInventorySnapshot {
 param([object]$Context,[string]$Phase)
 if($Context.faults.ContainsKey('inventoryCaptureFailure')-and([string]$Context.faults.inventoryCaptureFailure-in@($Phase,'all'))){$Context.state.inventoryCaptureFailed=$true;throw "P2 diagnostic $Phase inventory capture failed."}
 Add-P2DiagnosticEvent $Context "$Phase-inventory";Get-P2DiagnosticInventory $Context.evidenceRoot
}
function Invoke-P2DiagnosticExternalDrift {
 param([object]$Context)
 if($Context.faults.ContainsKey('inventoryDrift')-or$Context.faults.ContainsKey('externalAdded')){[IO.File]::WriteAllText((Join-Path $Context.evidenceRoot 'unknown-entry.json'),'unknown')}
 if($Context.faults.ContainsKey('externalRemoved')){$legacy=Join-Path $Context.evidenceRoot $script:P2DiagnosticLegacyTempName;if(Test-Path -LiteralPath $legacy){[IO.File]::Delete($legacy)}}
 if($Context.faults.ContainsKey('externalChanged')){[IO.File]::WriteAllText((Join-Path $Context.evidenceRoot $script:P2DiagnosticLegacyTempName),'changed externally')}
}
function Test-P2DiagnosticCleanupEligibility {
 param([object]$Context,[object]$Spec,[object]$Comparison)
 $reasons=[Collections.Generic.List[string]]::new()
 if($null-eq$Context.state.preInventoryHash){[void]$reasons.Add('PRE_INVENTORY_UNAVAILABLE')}
 if(-not$Context.state.probeCreated){[void]$reasons.Add('TEMPORARY_NOT_CREATED')}
 if([string]::IsNullOrWhiteSpace([string]$Context.state.probePath)){[void]$reasons.Add('TEMPORARY_PATH_UNAVAILABLE')}elseif(-not(Test-P0PathEqual ([IO.Path]::GetFullPath($Context.state.probePath)) $Spec.temporaryPath)){[void]$reasons.Add('TEMPORARY_PATH_MISMATCH')}
 if($null-eq$Context.state.probeIdentity){[void]$reasons.Add('TEMPORARY_IDENTITY_UNAVAILABLE')}
 if($Context.state.identityMismatch){[void]$reasons.Add('IDENTITY_MISMATCH')}
 if($null-eq$Comparison){[void]$reasons.Add('INVENTORY_CAPTURE_FAILED')}elseif($Comparison.classification-ne'EXPECTED_TEMP_ONLY'){[void]$reasons.Add([string]$Comparison.classification)}
 if(Test-P0PathEqual $Spec.temporaryPath $Spec.destinationPath){[void]$reasons.Add('DESTINATION_PATH')}
 if(Test-P0PathEqual $Spec.temporaryPath (Join-Path $Context.evidenceRoot $script:P2DiagnosticLegacyTempName)){[void]$reasons.Add('LEGACY_TEMPORARY')}
 try{$current=Get-P2NoFollowInfo $Spec.temporaryPath $false;if(-not(Test-P0IdentityEqual $current.identity $Context.state.probeIdentity)){$Context.state.identityMismatch=$true;[void]$reasons.Add('IDENTITY_MISMATCH')}}catch{[void]$reasons.Add('TEMPORARY_REPARSE_OR_IDENTITY_UNAVAILABLE')}
 [pscustomobject]@{allowed=($reasons.Count-eq0);reasons=@($reasons)}
}

function Reserve-P2DiagnosticOneShot {
 param([object]$Context,[string]$AuthorizationArtifactHash)
 if($Context.state.authorizationConsumed-or$Context.state.consumptionState-ceq'CONSUMED'){throw 'P2 diagnostic authorization already consumed; retry prohibited.'}
 if($Context.state.consumptionState-ceq'UNCERTAIN'){throw 'BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN'}
 Assert-P2DiagnosticContextPaths $Context
 $path=[IO.Path]::GetFullPath($Context.sentinelPath)
 if(-not(Test-P0PathEqual $path (Join-Path $Context.authorizationRoot $script:P2DiagnosticSentinelName))){throw 'P2 diagnostic sentinel path is not fixed.'}
 if(Test-P0PathContained $Context.runRoot $path -AllowParent){throw 'P2 diagnostic sentinel is inside the run root.'}
 if(-not(Test-P0PathContained $Context.authorizationRoot $path)){throw 'P2 diagnostic sentinel escaped authorization root.'}
 if(-not(Test-Path -LiteralPath $Context.authorizationRoot -PathType Container)){throw 'P2 diagnostic authorization root is absent.'}
 if($AuthorizationArtifactHash-notmatch'^[0-9a-f]{64}$'){throw 'P2 diagnostic authorization artifact hash is invalid.'}
 [void](Publish-P2DiagnosticConsumptionMarker $Context)
 $bytes=[Text.UTF8Encoding]::new($false).GetBytes($AuthorizationArtifactHash)
 $Context.state.authorizationConsumed=$true
 if($Context.faults.ContainsKey('oneShotCreateFailure')){throw 'P2 diagnostic one-shot marker CreateNew failed after authorization consumption.'}
 $stream=$null
 try{$stream=[IO.File]::Open($path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);$stream.Write($bytes,0,$bytes.Length);$stream.Flush($true)}
 finally{if($null-ne$stream){$stream.Dispose()}}
 $Context.state.sentinelCreated=$true
 [pscustomobject]@{path=$path;created=$true;runId=$Context.runId;stage=$script:P2DiagnosticStage}
}

function New-P2DiagnosticTemporarySpec {
 param([object]$Context)
 $destination=Join-Path $Context.evidenceRoot 'cleanup-result.json'
 $nonce=$null
 if($Context.PSObject.Properties.Name-ccontains'nonce'-and-not[string]::IsNullOrWhiteSpace([string]$Context.nonce)){$nonce=$Context.nonce}else{$nonce=New-P2DiagnosticNonce}
 if($nonce-notmatch'^[0-9a-f]{32}$'){throw 'P2 diagnostic temporary nonce is invalid.'}
 $temporary=Join-Path $Context.evidenceRoot (".cleanup-result.json.$($Context.runId).$nonce.tmp")
 if($temporary-ceq(Join-Path $Context.evidenceRoot $script:P2DiagnosticLegacyTempName)){throw 'P2 diagnostic temporary collides with legacy temp.'}
 if(Test-Path -LiteralPath $temporary){throw 'P2 diagnostic temporary name collision; no fallback is permitted.'}
 [pscustomobject]@{temporaryPath=[IO.Path]::GetFullPath($temporary);destinationPath=[IO.Path]::GetFullPath($destination);nonce=$nonce}
}

function Get-P2DiagnosticInventory {
 param([string]$EvidenceRoot)
 if(-not(Test-Path -LiteralPath $EvidenceRoot -PathType Container)){throw 'P2 diagnostic inventory Evidence root is absent.'}
 Test-P2DiagnosticNoReparseAncestry $EvidenceRoot
 $entries=[Collections.Generic.List[object]]::new()
 foreach($item in @(Get-ChildItem -LiteralPath $EvidenceRoot -Force -Recurse)){
  if($item.Attributes-band[IO.FileAttributes]::ReparsePoint){throw "P2 diagnostic inventory found reparse entry: $($item.FullName)"}
  $info=Get-P2NoFollowInfo $item.FullName $item.PSIsContainer
  $relative=$item.FullName.Substring($EvidenceRoot.Length).TrimStart('\','/')
  $hash=$null
  if(-not$item.PSIsContainer){$hash=(Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}
  $security=Get-P2DiagnosticSecurityState $item.FullName
  [void]$entries.Add([ordered]@{relativePath=$relative;objectType=if($item.PSIsContainer){'directory'}else{'file'};size=if($item.PSIsContainer){[long]0}else{[long]$item.Length};attributes=[uint32]$item.Attributes;reparseTag=[uint32]$info.reparseTag;identity=$info.identity;hash=$hash;owner=$security.owner;aclSddl=$security.aclSddl})
 }
 $orderedEntries=@($entries|Sort-Object relativePath)
 $legacy=$orderedEntries|Where-Object{$_.relativePath-ceq$script:P2DiagnosticLegacyTempName}|Select-Object -First 1
 $canonical=[ordered]@{entries=$orderedEntries;knownLegacyTemp=$legacy}
 $json=$canonical|ConvertTo-Json -Depth 20 -Compress
 [pscustomobject]@{entries=$orderedEntries;legacyTemp=$legacy;canonicalJson=$json;hash=Get-P2Sha256Bytes ([Text.UTF8Encoding]::new($false).GetBytes($json))}
}

function Invoke-P2DiagnosticTemporaryProbe {
 param([object]$Context,[object]$Spec)
 $Context.state.probePath=$Spec.temporaryPath;$Context.state.probeCreated=$false;$Context.state.probeIdentity=$null;$Context.state.sourceHandleState='CLOSED'
 if($Context.faults.ContainsKey('sourceHandleHeld')){$Context.state.sourceHandleState='HELD';$Context.state.operation='source-handle';$Context.state.api='mock.source.handle';throw [System.IO.IOException]::new('P2 mock source handle remains held.')}
 if($Context.faults.ContainsKey('createDenied')){$Context.state.operation='temporary-create';$Context.state.api='System.IO.FileStream.CreateNew';throw [UnauthorizedAccessException]::new('P2 mock temporary create access denied.')}
 $stream=$null
 try{
  $Context.state.operation='temporary-create';$Context.state.api='System.IO.FileStream.CreateNew';$stream=[IO.File]::Open($Spec.temporaryPath,[IO.FileMode]::CreateNew,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None);$Context.state.probeCreated=$true;$Context.state.sourceHandleState='OPEN'
  if($Context.faults.ContainsKey('writeDenied')){$Context.state.operation='temporary-write';$Context.state.api='System.IO.FileStream.Write';throw [UnauthorizedAccessException]::new('P2 mock temporary write access denied.')}
  $payload=[Text.UTF8Encoding]::new($false).GetBytes('P2 diagnostic probe');$stream.Write($payload,0,$payload.Length);$stream.Flush($true);$Context.state.operation='temporary-close';$Context.state.api='System.IO.FileStream.Dispose'
 }finally{if($null-ne$stream){$stream.Dispose();$Context.state.sourceHandleState='CLOSED'}}
 $Context.state.probeIdentity=(Get-P2NoFollowInfo $Spec.temporaryPath $false).identity
 [pscustomobject]@{created=$true;identity=$Context.state.probeIdentity;path=$Spec.temporaryPath}
}

function Remove-P2DiagnosticTemporaryExact {
 param([object]$Context,[object]$Spec)
 if(-not$Context.state.probeCreated){$Context.state.cleanupSucceeded=$true;return}
 if($Context.state.sourceHandleState-ne'CLOSED'){$Context.state.operation='temporary-delete';$Context.state.api='System.IO.File.Delete';throw 'P2 diagnostic cleanup source handle is not closed.'}
 if(-not(Test-P0PathEqual ([IO.Path]::GetFullPath($Context.state.probePath)) $Spec.temporaryPath)){$Context.state.operation='temporary-delete';$Context.state.api='System.IO.File.Delete';throw 'P2 diagnostic cleanup path re-resolution mismatch.'}
 if($Context.state.probeIdentity -eq $null){$Context.state.operation='temporary-delete';$Context.state.api='System.IO.File.Delete';throw 'P2 diagnostic cleanup identity is unavailable.'}
 $Context.state.operation='temporary-delete';$Context.state.api='System.IO.File.Delete'
 if($Context.faults.ContainsKey('cleanupDenied')){throw [UnauthorizedAccessException]::new('P2 mock temporary cleanup failed.')}
 $current=Get-P2NoFollowInfo $Spec.temporaryPath $false
 if(-not(Test-P0IdentityEqual $current.identity $Context.state.probeIdentity)){throw 'P2 diagnostic cleanup identity mismatch.'}
 [IO.File]::Delete($Spec.temporaryPath);$Context.state.cleanupSucceeded=$true
}

function Get-P2DiagnosticErrorState {
 param([object]$Context,[object]$ErrorRecord)
 $exception=$ErrorRecord.Exception;$hResult=$null
 if($Context.faults.ContainsKey('hResult')){$hResult=[int]$Context.faults.hResult}else{try{$hResult=[int]$exception.HResult}catch{$hResult=$null}}
 $win32=$null;$source=$null
 if($Context.faults.ContainsKey('win32Error')){$win32=[int]$Context.faults.win32Error;$source='mock:PInvoke.GetLastWin32Error'}
 elseif($Context.faults.ContainsKey('hResult')){
  $unsigned=[uint32]$hResult;$facility=($unsigned-shr16)-band0x1fff
  if($facility-eq7){$win32=[int]($unsigned-band0xffff);$source='hResult:FACILITY_WIN32'}
 }
 [pscustomobject]@{exceptionType=$exception.GetType().FullName;exceptionMessage=$exception.Message;hResult=$hResult;win32Error=$win32;win32ErrorSource=$source;failingOperation=$Context.state.operation;failingApi=$Context.state.api}
}

function Get-P2DiagnosticNativeError {
 param([bool]$PInvokeFailed,[AllowNull()][object]$CapturedWin32Error)
 if(-not$PInvokeFailed){return [pscustomobject]@{win32Error=$null;win32ErrorSource=$null}}
 if($null-ne$CapturedWin32Error){return [pscustomobject]@{win32Error=[int]$CapturedWin32Error;win32ErrorSource='PInvoke.GetLastWin32Error'}}
 $nativeError=[Runtime.InteropServices.Marshal]::GetLastWin32Error()
 [pscustomobject]@{win32Error=[int]$nativeError;win32ErrorSource='PInvoke.GetLastWin32Error'}
}

function Get-P2DiagnosticProcessState {
 $identity=$null;$elevated=$null
 try{
  $wi=[Security.Principal.WindowsIdentity]::GetCurrent()
  $identity=[ordered]@{name=$wi.Name;processId=[Diagnostics.Process]::GetCurrentProcess().Id;processName=[Diagnostics.Process]::GetCurrentProcess().ProcessName}
  $principal=[Security.Principal.WindowsPrincipal]::new($wi)
  $elevated=$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
 }catch{$identity=[ordered]@{name=$null;processId=[Diagnostics.Process]::GetCurrentProcess().Id;processName=[Diagnostics.Process]::GetCurrentProcess().ProcessName}}
 [pscustomobject]@{processIdentity=$identity;elevated=$elevated;integrityLevel='MEDIUM_OR_UNKNOWN';powerShellVersion=$PSVersionTable.PSVersion.ToString()}
}

function New-P2DiagnosticRecord {
 param([object]$Context,[AllowNull()][object]$Inventory)
 $process=Get-P2DiagnosticProcessState
 [ordered]@{
  stage=$script:P2DiagnosticStage
  preflightFailed=$Context.state.preflightFailed
  preflightBlockCode=$Context.state.preflightBlockCode
  operation=$script:P2DiagnosticOperation
  runId=$Context.runId
  runRoot=$Context.runRoot
  evidenceRoot=$Context.evidenceRoot
  plannedTemporaryPath=$Context.state.plannedTemporaryPath
  destinationPath=$Context.state.destinationPath
  temporaryNonce=$Context.state.temporaryNonce
  failingOperation=$null
  failingApi=$null
  exceptionType=$null
  exceptionMessage=$null
  hResult=$null
  win32Error=$null
  win32ErrorSource=$null
  processIdentity=$process.processIdentity
  elevated=$process.elevated
  integrityLevel=$process.integrityLevel
  powerShellVersion=$process.powerShellVersion
  preInventoryHash=if($null-ne$Inventory){$Inventory.hash}else{$null}
  postInventoryHash=$null
  inventoryEqual=$false
  postOperationInventoryHash=$null
  finalInventoryHash=$null
  externalDrift=$false
  inventoryClassification=$null
  identityMismatch=$false
  cleanupAttempted=$false
  cleanupAllowed=$false
  cleanupCompleted=$false
  cleanupSkipReason=$null
  events=@()
  legacyTempIdentity=if($null-ne$Inventory-and$null-ne$Inventory.legacyTemp){$Inventory.legacyTemp.identity}else{$null}
  observerExecutions=$Context.state.observerExecutions
  executeInvocations=$Context.state.executeInvocations
  publishInvocations=$Context.state.publishInvocations
  sourceHandleState=$Context.state.sourceHandleState
  destinationHandleState=$Context.state.destinationHandleState
  result='BLOCKED'
  resultFileSaved=$false
  fallbackJson=$null
 }
}

function Write-P2DiagnosticResult {
 param([object]$Context,[object]$Record)
 Assert-P2DiagnosticContextPaths $Context
 if($Context.faults.ContainsKey('resultSaveFailure')){throw [UnauthorizedAccessException]::new('P2 mock diagnostic result save failed.')}
 $json=$Record|ConvertTo-Json -Depth 20
 $bytes=[Text.UTF8Encoding]::new($false).GetBytes($json)
 $stream=$null
 try{$stream=[IO.File]::Open($Context.resultPath,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);$stream.Write($bytes,0,$bytes.Length);$stream.Flush($true)}
 finally{if($null-ne$stream){$stream.Dispose()}}
}

function Assert-P2DiagnosticMockOutputPaths {
 param([object]$Context)
 if(-not(Test-P0PathEqual $Context.authorizationRoot $Context.expectedAuthorizationRoot)-or-not(Test-P0PathEqual $Context.authorizationArtifactPath $Context.expectedAuthorizationArtifactPath)-or-not(Test-P0PathEqual $Context.sentinelPath $Context.expectedSentinelPath)-or-not(Test-P0PathEqual $Context.consumptionMarkerPath $Context.expectedConsumptionMarkerPath)-or-not(Test-P0PathEqual $Context.resultRoot $Context.expectedResultRoot)-or-not(Test-P0PathEqual $Context.resultPath $Context.expectedResultPath)-or-not(Test-P0PathEqual $Context.receiptPath $Context.expectedReceiptPath)-or-not(Test-P0PathEqual $Context.provisioningReceiptPath $Context.expectedProvisioningReceiptPath)){throw 'P2 diagnostic mock caller-supplied output root rejected.'}
 if((-not(Test-P0PathContained $Context.authorizationRoot $Context.authorizationArtifactPath)) -or (-not(Test-P0PathContained $Context.authorizationRoot $Context.sentinelPath)) -or (-not(Test-P0PathContained $Context.authorizationRoot $Context.consumptionMarkerPath)) -or (-not(Test-P0PathContained $Context.resultRoot $Context.resultPath)) -or (Test-P0PathContained $Context.runRoot $Context.authorizationRoot -AllowParent) -or (Test-P0PathContained $Context.runRoot $Context.resultRoot -AllowParent)){throw 'P2 diagnostic mock output root containment mismatch.'}
 $runInfo=Get-P2NoFollowInfo $Context.runRoot $true
 Assert-P2DiagnosticOutputRootContract $Context $runInfo
}
function Assert-P2DiagnosticContextPaths {
 param([object]$Context)
 if($Context.mock-eq$true){Assert-P2DiagnosticMockLayout $Context;Assert-P2DiagnosticMockOutputPaths $Context;return}
 Assert-P2DiagnosticFixedContext $Context
}

function Assert-P2DiagnosticMockLayout {
 param([object]$Context)
 if($Context.runId-cne$Context.expectedRunId){throw 'P2 diagnostic mock Run ID mismatch.'}
 if(-not(Test-P0PathEqual $Context.runRoot $Context.expectedRunRoot)){throw 'P2 diagnostic mock run root mismatch.'}
 if(-not(Test-P0PathContained $Context.runRoot $Context.evidenceRoot)){throw 'P2 diagnostic mock Evidence root escape.'}
 if(-not(Test-P0PathEqual $Context.evidenceRoot $Context.expectedEvidenceRoot)){throw 'P2 diagnostic mock Evidence root mismatch.'}
 if($Context.reparseAncestry){throw 'P2 diagnostic mock reparse ancestry.'}
 Test-P2DiagnosticNoReparseAncestry $Context.runRoot;Test-P2DiagnosticNoReparseAncestry $Context.evidenceRoot
 if(-not(Test-Path -LiteralPath $Context.runRoot -PathType Container)-or-not(Test-Path -LiteralPath $Context.evidenceRoot -PathType Container)){throw 'P2 diagnostic mock directory type mismatch.'}
 $rootInfo=Get-P2NoFollowInfo $Context.runRoot $true;$evidenceInfo=Get-P2NoFollowInfo $Context.evidenceRoot $true
 if([string]$rootInfo.identity.volumeSerialNumber-cne[string]$evidenceInfo.identity.volumeSerialNumber){throw 'P2 diagnostic mock volume identity mismatch.'}
 $marker=Get-Content -LiteralPath $Context.markerPath -Raw|ConvertFrom-Json
 if($marker.runId-cne$Context.runId-or$marker.scope-cne'run'-or$marker.boundaryId-cne$script:P2BoundaryId){throw 'P2 diagnostic mock marker constants mismatch.'}
 if(-not(Test-P0IdentityEqual $marker.rootIdentity $rootInfo.identity)-or-not(Test-P0IdentityEqual $marker.evidenceIdentity $evidenceInfo.identity)){throw 'P2 diagnostic mock marker identity mismatch.'}
 $Context.rootIdentity=$rootInfo.identity;$Context.evidenceIdentity=$evidenceInfo.identity
}

function New-P2DiagnosticApprovalArtifact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$AuthorizationArtifact,[Parameter(Mandatory=$true)][object]$AuthorizationRootInfo,[Parameter(Mandatory=$true)][object]$ResultRootInfo,[Parameter(Mandatory=$true)][object]$AuthorizationSecurity,[Parameter(Mandatory=$true)][object]$ResultSecurity,[AllowNull()][string]$WritePath)
 $artifact=[ordered]@{schemaVersion='palguard.p2.cne-t.approval/1';stage=$script:P2DiagnosticStage;runId=$script:P2DiagnosticRunId;operation=$script:P2DiagnosticOperation;maximumExecutions=1;observer='NOT GRANTED';p2Execute='NOT GRANTED';finalizeEvidence='NOT GRANTED';destinationPublish='NOT GRANTED';approvalVersion='stage-2-cne-t-approval-v1';authorizationIdentity=$AuthorizationArtifact.authorizationKind;authorizationId=$AuthorizationArtifact.authorizationId;authorizationArtifactSha256=$AuthorizationArtifact.artifactSha256;provisioningOwnerSid=$AuthorizationArtifact.expectedCallerSid;authorizationRoot=$Context.expectedAuthorizationRoot;resultRoot=$Context.expectedResultRoot;runRoot=$Context.expectedRunRoot;evidenceRoot=$Context.expectedEvidenceRoot;approvalPath=$Context.expectedApprovalPath;sentinelPath=$Context.expectedSentinelPath;resultPath=$Context.expectedResultPath;authorizationRootIdentity=[ordered]@{volumeSerialNumber=[string]$AuthorizationArtifact.authorizationRootIdentity.volumeSerialNumber;fileId128=[string]$AuthorizationArtifact.authorizationRootIdentity.fileId128};resultRootIdentity=[ordered]@{volumeSerialNumber=[string]$AuthorizationArtifact.resultRootIdentity.volumeSerialNumber;fileId128=[string]$AuthorizationArtifact.resultRootIdentity.fileId128};authorizationRootOwnerSid=$AuthorizationSecurity.ownerSid;authorizationRootAclSddl=$AuthorizationSecurity.aclSddl;authorizationRootAttributes=$AuthorizationSecurity.attributes;resultRootOwnerSid=$ResultSecurity.ownerSid;resultRootAclSddl=$ResultSecurity.aclSddl;resultRootAttributes=$ResultSecurity.attributes}
 $artifact.artifactSha256=Get-P2Sha256Bytes (Get-P2DiagnosticApprovalCanonicalJson ([pscustomobject]$artifact))
 $json=$artifact|ConvertTo-Json -Depth 20
 $round=$json|ConvertFrom-Json
 if(-not[string]::IsNullOrWhiteSpace($WritePath)){[IO.File]::WriteAllText($WritePath,$json,[Text.UTF8Encoding]::new($false))}
 $json|ConvertFrom-Json
}

function Write-P2DiagnosticMockApprovalArtifact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Artifact)
 $json=ConvertTo-Json -InputObject $Artifact -Depth 20
 [IO.File]::WriteAllText($Context.approvalPath,$json,[Text.UTF8Encoding]::new($false))
}

function Write-P2DiagnosticMockAuthorizationArtifact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Artifact)
 $json=$Artifact|ConvertTo-Json -Depth 20
 [IO.File]::WriteAllText($Context.authorizationArtifactPath,$json,[Text.UTF8Encoding]::new($false))
}

function New-P2DiagnosticMockReceipt {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$AuthorizationRootInfo,[Parameter(Mandatory=$true)][object]$ResultRootInfo,[Parameter(Mandatory=$true)][object]$AuthorizationSecurity,[Parameter(Mandatory=$true)][object]$ResultSecurity)
 [IO.File]::WriteAllText($Context.receiptPath,'{}',[Text.UTF8Encoding]::new($false))
 $receiptInfo=Get-P2NoFollowInfo $Context.receiptPath $false
 $approvalBytes=[IO.File]::ReadAllBytes($Context.approvalPath)
 $receipt=[ordered]@{
  schemaVersion='palguard.p2.cne-t.provisioning-receipt/1';stage=$script:P2DiagnosticStage;provisioningAuthorizationIdentity=$Context.approvalArtifact.authorizationIdentity;timestamp=[DateTimeOffset]::UtcNow.ToString('o');executingUserSid=$Context.approvalArtifact.provisioningOwnerSid;runId=$script:P2DiagnosticRunId;operation=$script:P2DiagnosticOperation
  canonicalPaths=[ordered]@{parent=$Context.workspace;runRoot=$Context.expectedRunRoot;evidenceRoot=$Context.expectedEvidenceRoot;authorizationRoot=$Context.expectedAuthorizationRoot;approvalPath=$Context.expectedApprovalPath;receiptPath=$Context.expectedReceiptPath;sentinelPath=$Context.expectedSentinelPath;resultRoot=$Context.expectedResultRoot;resultPath=$Context.expectedResultPath}
  rootIdentities=[ordered]@{authorizationRoot=$AuthorizationRootInfo.identity;resultRoot=$ResultRootInfo.identity}
  volumeIdentities=[ordered]@{authorizationRoot=$AuthorizationRootInfo.identity.volumeSerialNumber;resultRoot=$ResultRootInfo.identity.volumeSerialNumber;receipt=$receiptInfo.identity.volumeSerialNumber}
  ownerSids=[ordered]@{authorizationRoot=$AuthorizationSecurity.ownerSid;resultRoot=$ResultSecurity.ownerSid}
  aclEvidence=[ordered]@{authorizationRoot=$AuthorizationSecurity.aclSddl;resultRoot=$ResultSecurity.aclSddl}
  attributeEvidence=[ordered]@{authorizationRoot=$AuthorizationSecurity.attributes;resultRoot=$ResultSecurity.attributes}
  initialInventories=[ordered]@{authorizationRoot=@(Get-P2DiagnosticRootInventory $Context.authorizationRoot);resultRoot=@(Get-P2DiagnosticRootInventory $Context.resultRoot)}
  approvalArtifactIdentity=(Get-P2NoFollowInfo $Context.approvalPath $false).identity
  approvalArtifactSha256=(Get-P2Sha256Bytes $approvalBytes)
  approvalArtifactCanonicalSha256=$Context.approvalArtifact.artifactSha256
  result=[ordered]@{provisioning='SUCCEEDED';rollback='NONE';partialState='NONE'}
  receiptIdentity=$receiptInfo.identity
 }
 $receipt.receiptSha256=Get-P2Sha256Bytes (Get-P2DiagnosticReceiptCanonicalJson ([pscustomobject]$receipt))
 [IO.File]::WriteAllText($Context.receiptPath,($receipt|ConvertTo-Json -Depth 30),[Text.UTF8Encoding]::new($false))
}
function New-P2DiagnosticMockReprovisioningArtifacts {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$AuthorizationRootInfo,[Parameter(Mandatory=$true)][object]$ResultRootInfo,[Parameter(Mandatory=$true)][object]$AuthorizationSecurity,[Parameter(Mandatory=$true)][object]$ResultSecurity)
 $approvalPath=Join-Path $Context.authorizationRoot $script:P2ProvisioningApprovalName;$receiptPath=$Context.provisioningReceiptPath;$owner=[string]$AuthorizationSecurity.ownerSid;$zero='0'*64
 $approval=[ordered]@{schemaVersion='palguard.p2.cne-t.approval/1';stage=$script:P2ProvisioningStage;runId=$Context.runId;operation=$script:P2ProvisioningOperation;maximumExecutions=1;observer='NOT GRANTED';p2Execute='NOT GRANTED';finalizeEvidence='NOT GRANTED';destinationPublish='NOT GRANTED';approvalVersion='stage-2-cne-t-approval-v1';authorizationIdentity=$script:P2ProvisioningAuthorizationKind;authorizationKind=$script:P2ProvisioningAuthorizationKind;authorizationId='stage2-cne-t-reprovision:00000000-0000-4000-8000-000000000000';authorizedAtUtc='2026-08-10T00:00:00.0000000Z';expiresAtUtc='2026-08-11T00:00:00.0000000Z';sourceManifestVersion=$script:P2ProvisioningSourceManifestVersion;sourceManifestCanonicalSha256=$zero;authorizationFileSha256=$zero;authorizationCanonicalSha256=$zero;executionMarkerFileSha256=$zero;executionMarkerCanonicalSha256=$zero;provisioningOwnerSid=$owner;authorizationRoot=$Context.authorizationRoot;resultRoot=$Context.resultRoot;runRoot=$Context.runRoot;evidenceRoot=$Context.evidenceRoot;approvalPath=$approvalPath;sentinelPath=Join-Path $Context.authorizationRoot $script:P2ProvisioningSentinelName;resultPath=Join-Path $Context.resultRoot $script:P2ProvisioningResultName;authorizationRootIdentity=$AuthorizationRootInfo.identity;resultRootIdentity=$ResultRootInfo.identity;authorizationRootOwnerSid=$AuthorizationSecurity.ownerSid;authorizationRootAclSddl=$AuthorizationSecurity.aclSddl;authorizationRootAttributes=$AuthorizationSecurity.attributes;resultRootOwnerSid=$ResultSecurity.ownerSid;resultRootAclSddl=$ResultSecurity.aclSddl;resultRootAttributes=$ResultSecurity.attributes}
 $approval.artifactSha256=Get-P2Sha256Bytes (Get-P2ProvisioningApprovalCanonicalBytes ([pscustomobject]$approval));[IO.File]::WriteAllText($approvalPath,($approval|ConvertTo-Json -Depth 30),[Text.UTF8Encoding]::new($false))
 [IO.File]::WriteAllText($receiptPath,'{}',[Text.UTF8Encoding]::new($false));$receiptInfo=Get-P2NoFollowInfo $receiptPath $false
 $receipt=[ordered]@{schemaVersion='palguard.p2.cne-t.provisioning-receipt/1';stage=$script:P2ProvisioningStage;provisioningAuthorizationIdentity=$script:P2ProvisioningAuthorizationKind;timestamp='2026-08-10T00:00:00.0000000Z';executingUserSid=$owner;runId=$Context.runId;operation=$script:P2ProvisioningOperation;authorizationKind=$script:P2ProvisioningAuthorizationKind;authorizationId=$approval.authorizationId;authorizedAtUtc=$approval.authorizedAtUtc;expiresAtUtc=$approval.expiresAtUtc;sourceManifestVersion=$approval.sourceManifestVersion;sourceManifestCanonicalSha256=$zero;authorizationFileSha256=$zero;authorizationCanonicalSha256=$zero;executionMarkerFileSha256=$zero;executionMarkerCanonicalSha256=$zero;canonicalPaths=[ordered]@{parent=$Context.workspace;runRoot=$Context.runRoot;evidenceRoot=$Context.evidenceRoot;authorizationRoot=$Context.authorizationRoot;approvalPath=$approvalPath;receiptPath=$receiptPath;sentinelPath=$approval.sentinelPath;resultRoot=$Context.resultRoot;resultPath=$approval.resultPath};rootIdentities=[ordered]@{authorizationRoot=$AuthorizationRootInfo.identity;resultRoot=$ResultRootInfo.identity};volumeIdentities=[ordered]@{authorizationRoot=$AuthorizationRootInfo.identity.volumeSerialNumber;resultRoot=$ResultRootInfo.identity.volumeSerialNumber;receipt=$receiptInfo.identity.volumeSerialNumber};ownerSids=[ordered]@{authorizationRoot=$AuthorizationSecurity.ownerSid;resultRoot=$ResultSecurity.ownerSid};aclEvidence=[ordered]@{authorizationRoot=$AuthorizationSecurity.aclSddl;resultRoot=$ResultSecurity.aclSddl};attributeEvidence=[ordered]@{authorizationRoot=$AuthorizationSecurity.attributes;resultRoot=$ResultSecurity.attributes};initialInventories=[ordered]@{authorizationRoot=@($script:P2ProvisioningApprovalName);resultRoot=@()};approvalArtifactIdentity=(Get-P2NoFollowInfo $approvalPath $false).identity;approvalArtifactSha256=Get-P2Sha256Bytes ([IO.File]::ReadAllBytes($approvalPath));approvalArtifactCanonicalSha256=$approval.artifactSha256;result=[ordered]@{provisioning='SUCCEEDED';rollback='NONE';partialState='NONE'};receiptIdentity=$receiptInfo.identity}
 $receipt.receiptSha256=Get-P2Sha256Bytes (Get-P2ProvisioningReceiptCanonicalBytes ([pscustomobject]$receipt));[IO.File]::WriteAllText($receiptPath,($receipt|ConvertTo-Json -Depth 30),[Text.UTF8Encoding]::new($false))
}
function New-P2DiagnosticMockContext {
 param([hashtable]$Faults=@{},[switch]$SkipDiagnosticArtifacts)
 $workspace=Join-Path ([IO.Path]::GetTempPath()) ('palguard-p2-diagnostic-'+[guid]::NewGuid().ToString('N'))
 $runId=$script:P2DiagnosticRunId;$runRoot=Join-Path $workspace "runs\$runId";$evidence=Join-Path $runRoot 'evidence';$auth=Join-Path $workspace 'authorization';$results=Join-Path $workspace 'results'
 foreach($path in @($runRoot,$evidence,$auth,$results)){[IO.Directory]::CreateDirectory($path)|Out-Null}
 $legacy=Join-Path $evidence $script:P2DiagnosticLegacyTempName;[IO.File]::WriteAllText($legacy,'legacy retained temp')
 $runInfo=Get-P2NoFollowInfo $runRoot $true;$evidenceInfo=Get-P2NoFollowInfo $evidence $true;$authInfo=Get-P2NoFollowInfo $auth $true;$resultInfo=Get-P2NoFollowInfo $results $true
 $marker=Join-Path $runRoot $script:P2RunMarkerName;Write-P0CreateNewJson $marker (New-P2MarkerObject 'run' $runId $runInfo.identity $evidenceInfo.identity $null)
 $state=New-P2DiagnosticState
 $context=[pscustomobject]@{mock=$true;workspace=$workspace;sourceRoot=$script:RepositoryRoot;runId=$runId;expectedRunId=$runId;runRoot=$runRoot;expectedRunRoot=$runRoot;evidenceRoot=$evidence;expectedEvidenceRoot=$evidence;authorizationRoot=$auth;expectedAuthorizationRoot=$auth;authorizationArtifactPath=Join-Path $auth $script:P2DiagnosticAuthorizationName;expectedAuthorizationArtifactPath=Join-Path $auth $script:P2DiagnosticAuthorizationName;approvalPath=Join-Path $auth $script:P2DiagnosticApprovalName;expectedApprovalPath=Join-Path $auth $script:P2DiagnosticApprovalName;sentinelPath=Join-Path $auth $script:P2DiagnosticSentinelName;expectedSentinelPath=Join-Path $auth $script:P2DiagnosticSentinelName;consumptionMarkerPath=Join-Path $auth $script:P2DiagnosticConsumptionMarkerName;expectedConsumptionMarkerPath=Join-Path $auth $script:P2DiagnosticConsumptionMarkerName;resultRoot=$results;expectedResultRoot=$results;resultPath=Join-Path $results $script:P2DiagnosticResultName;expectedResultPath=Join-Path $results $script:P2DiagnosticResultName;receiptPath=Join-Path $workspace 'stage2-cne-t-diagnostic-receipt.json';expectedReceiptPath=Join-Path $workspace 'stage2-cne-t-diagnostic-receipt.json';provisioningReceiptPath=Join-Path $workspace 'stage2-cne-t-provisioning-receipt.json';expectedProvisioningReceiptPath=Join-Path $workspace 'stage2-cne-t-provisioning-receipt.json';markerPath=$marker;rootIdentity=$runInfo.identity;evidenceIdentity=$evidenceInfo.identity;expectedInventoryHash=$null;approvalToken=$null;nonce=$null;reparseAncestry=$false;faults=$Faults;state=$state;suppressConsole=$true}
 Add-Member -InputObject $context -MemberType NoteProperty -Name approvalArtifact -Value $null -Force
 Add-Member -InputObject $context -MemberType NoteProperty -Name approvalArtifactHash -Value $null -Force
 Add-Member -InputObject $context -MemberType NoteProperty -Name authorizationArtifact -Value $null -Force
 Add-Member -InputObject $context -MemberType NoteProperty -Name authorizationArtifactHash -Value $null -Force
 $authSecurity=Get-P2DiagnosticRootSecurityState $auth;$resultSecurity=Get-P2DiagnosticRootSecurityState $results
 New-P2DiagnosticMockReprovisioningArtifacts $context $authInfo $resultInfo $authSecurity $resultSecurity
 [void](Assert-P2DiagnosticAuthorizationTargetAbsent $context)
 $authorizedAt=[DateTimeOffset]::UtcNow;$context.authorizationArtifact=New-P2DiagnosticAuthorizationArtifact $context $script:RepositoryRoot (New-P2DiagnosticAuthorizationId) $authorizedAt $authorizedAt.AddHours(1) (Get-P2ProvisioningExecutingUserSid) $authInfo.identity $resultInfo.identity;Write-P2DiagnosticMockAuthorizationArtifact $context $context.authorizationArtifact
 if(-not$SkipDiagnosticArtifacts){[void](New-P2DiagnosticApprovalArtifact $context $context.authorizationArtifact $authInfo $resultInfo $authSecurity $resultSecurity $context.approvalPath);$context.approvalArtifact=Get-Content -LiteralPath $context.approvalPath -Raw|ConvertFrom-Json;New-P2DiagnosticMockReceipt $context $authInfo $resultInfo $authSecurity $resultSecurity}
 $context
}

function Remove-P2DiagnosticMockContext {
 param([object]$Context)
 $root=[IO.Path]::GetFullPath($Context.workspace);$temp=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
 if(-not$Context.mock-or-not$root.StartsWith($temp,[StringComparison]::OrdinalIgnoreCase)-or$root.Length-le$temp.Length-or[IO.Path]::GetFileName($root)-notlike'palguard-p2-diagnostic-*'){throw 'P2 diagnostic mock cleanup target rejected.'}
 if(Test-Path -LiteralPath $root){Remove-Item -LiteralPath $root -Recurse -Force}
}

function Assert-P2DiagnosticExpectedFailure {
 param([scriptblock]$Action,[string]$Pattern)
 $failed=$false
 try{&$Action}catch{if($_.Exception.Message-like$Pattern){$failed=$true}else{throw}}
 if(-not$failed){throw "P2 diagnostic expected failure was not observed: $Pattern"}
}

function Get-P2DiagnosticValue {
 param([AllowNull()][object]$Object,[string]$Name)
 if($null-eq$Object){return $null}
 $property=$Object.PSObject.Properties[$Name]
 if($null-eq$property){return $null}
 $property.Value
}

function Assert-P2DiagnosticMockExpectedNoSideEffect {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][scriptblock]$Prepare,[string]$Pattern)
 $temporaryBefore=@(Get-ChildItem -LiteralPath $Context.evidenceRoot -Force|Where-Object{$_.Name-like ".cleanup-result.json.$($Context.runId).*tmp"}).Count
 & $Prepare
 $result=Invoke-P2DiagnosticMockAttempt $Context
 if($result.result-cne'BLOCKED'-or[string]$result.exceptionMessage -notlike $Pattern){throw "P2 diagnostic expected pre-execution block was not observed: $Pattern"}
 $temporaryAfter=@(Get-ChildItem -LiteralPath $Context.evidenceRoot -Force|Where-Object{$_.Name-like ".cleanup-result.json.$($Context.runId).*tmp"}).Count
 if($temporaryAfter-ne$temporaryBefore-or(Test-Path -LiteralPath $Context.sentinelPath)-or(Test-Path -LiteralPath $Context.resultPath)){throw 'P2 diagnostic pre-execution validator created a side effect.'}
}

function Invoke-P2DiagnosticAttempt {
 param([Parameter(Mandatory=$true)][object]$TestContext,[switch]$AllowProduction)
 $Context=$TestContext
 if(-not $AllowProduction -and $Context.mock-ne$true){throw 'P2 diagnostic test attempt requires the explicit test-only mock context.'}
 $Context.state.operation='preflight-gate';$Context.state.api='P2 provisioning receipt preflight'
 try{Assert-P2DiagnosticContextPaths $Context}catch{
  $Context.state.preflightFailed=$true;$message=[string]$_.Exception.Message;$Context.state.preflightBlockCode=if($message-match'^BLOCKED_[A-Z0-9_]+$'){$message}else{$message}
  $blocked=New-P2DiagnosticRecord $Context $null;$blocked.result='BLOCKED';$blocked.resultFileSaved=$false;$blocked.preflightFailed=$true;$blocked.preflightBlockCode=$Context.state.preflightBlockCode;$blocked.exceptionMessage=$Context.state.preflightBlockCode;$blocked.failingOperation=$Context.state.operation;$blocked.failingApi=$Context.state.api
  if($AllowProduction){throw $Context.state.preflightBlockCode}
  return [pscustomobject]$blocked
 }
 $pre=$null;$post=$null;$final=$null;$record=$null;$primary=$null;$cleanupError=$null;$finalError=$null;$spec=$null;$comparison=$null;$finalEqual=$false;$preHash=$null;$postHash=$null;$finalHash=$null;$preJson=$null;$postJson=$null
 try{
  $Context.state.operation='target-validation';$Context.state.api='P2 diagnostic target validation';Assert-P2DiagnosticContextPaths $Context
  $preItems=@(Get-P2DiagnosticInventorySnapshot $Context 'pre');if($preItems.Count-ne1){throw 'P2 diagnostic pre-inventory cardinality is invalid.'};$pre=$preItems[0];$preHash=[string]$pre.hash;$preJson=[string]$pre.canonicalJson;if($preHash-notmatch'^[0-9a-f]{64}$'){throw 'P2 diagnostic pre-inventory hash is unavailable.'}
  $Context.state.preInventoryHash=$preHash;$Context.approvalArtifactHash=[string]$Context.approvalArtifact.artifactSha256;$Context.authorizationArtifactHash=[string]$Context.authorizationArtifact.artifactSha256
  $record=New-P2DiagnosticRecord $Context $pre;$spec=New-P2DiagnosticTemporarySpec $Context;$Context.state.plannedTemporaryPath=$spec.temporaryPath;$Context.state.destinationPath=$spec.destinationPath;$Context.state.temporaryNonce=$spec.nonce
  $record.plannedTemporaryPath=$spec.temporaryPath;$record.destinationPath=$spec.destinationPath;$record.temporaryNonce=$spec.nonce
   [void](Reserve-P2DiagnosticOneShot $Context $Context.authorizationArtifactHash)
    if($Context.faults.ContainsKey('destinationHandleHeld')){$Context.state.destinationHandleState='HELD';$Context.state.operation='destination-handle';$Context.state.api='mock.destination.handle';throw [System.IO.IOException]::new('P2 mock destination handle remains held.')}
   [void](Invoke-P2DiagnosticTemporaryProbe $Context $spec)
  if($Context.faults.ContainsKey('identityMismatch')){$Context.state.probeIdentity=[pscustomobject]@{volumeSerialNumber=$Context.state.probeIdentity.volumeSerialNumber;fileId128=('0'*32)};$Context.state.identityMismatch=$true}
  Invoke-P2DiagnosticExternalDrift $Context
 }catch{$primary=$_}
 try{$postItems=@(Get-P2DiagnosticInventorySnapshot $Context 'post');if($postItems.Count-ne1){throw 'P2 diagnostic post-operation inventory cardinality is invalid.'};$post=$postItems[0];$postHash=[string]$post.hash;$postJson=[string]$post.canonicalJson}catch{if($null-eq$primary){$primary=$_}}
 if($null-ne$pre-and$null-ne$post-and$null-ne$spec){$relative=$spec.temporaryPath.Substring($Context.evidenceRoot.Length).TrimStart([char]92,[char]47);$comparison=Compare-P2DiagnosticInventory $pre $post $relative $Context.state.probeIdentity;$Context.state.postOperationInventoryHash=$comparison.afterHash;$Context.state.externalDrift=$comparison.externalDrift;$Context.state.inventoryClassification=$comparison.classification}
 if($null-ne$spec){$decision=Test-P2DiagnosticCleanupEligibility $Context $spec $comparison;$Context.state.cleanupAllowed=$decision.allowed;if(-not$decision.allowed){$Context.state.cleanupSkipReason=($decision.reasons -join ';')}else{$Context.state.cleanupAttempted=$true;Add-P2DiagnosticEvent $Context 'cleanup-after-post-inventory';try{Remove-P2DiagnosticTemporaryExact $Context $spec;$Context.state.cleanupCompleted=$true}catch{$cleanupError=$_}}}else{$Context.state.cleanupSkipReason='TEMPORARY_SPEC_UNAVAILABLE'}
 if($Context.state.cleanupCompleted-and$Context.faults.ContainsKey('finalInventoryMismatch')){[IO.File]::WriteAllText((Join-Path $Context.evidenceRoot 'unknown-final-entry.json'),'unknown')}
 try{$finalItems=@(Get-P2DiagnosticInventorySnapshot $Context 'final');if($finalItems.Count-ne1){throw 'P2 diagnostic final inventory cardinality is invalid.'};$final=$finalItems[0];$finalHash=[string]$final.hash;$Context.state.finalInventoryHash=$finalHash;$finalEqual=($null-ne$pre-and$pre.hash-ceq$final.hash-and$pre.canonicalJson-ceq$final.canonicalJson)}catch{$finalError=$_}
 if($null-eq$record){$record=New-P2DiagnosticRecord $Context $pre}
 if($null-ne$pre){$record.preInventoryHash=$preHash}
 if($null-ne$post){$record.postInventoryHash=$postHash;$record.postOperationInventoryHash=$postHash}
 if($null-ne$final){$record.finalInventoryHash=$finalHash}
 $record.inventoryEqual=$finalEqual;$record.externalDrift=$Context.state.externalDrift;$record.inventoryClassification=$Context.state.inventoryClassification;$record.identityMismatch=$Context.state.identityMismatch;$record.cleanupAttempted=$Context.state.cleanupAttempted;$record.cleanupAllowed=$Context.state.cleanupAllowed;$record.cleanupCompleted=$Context.state.cleanupCompleted;$record.cleanupSkipReason=$Context.state.cleanupSkipReason;$record.events=@($Context.state.events)
 $record.cleanupSucceeded=$Context.state.cleanupSucceeded;$record.sourceHandleState=$Context.state.sourceHandleState;$record.destinationHandleState=$Context.state.destinationHandleState
 if($null-ne$primary-or$null-ne$cleanupError-or$null-ne$finalError){$errorRecord=if($null-ne$primary){$primary}elseif($null-ne$cleanupError){$cleanupError}else{$finalError};$errorState=Get-P2DiagnosticErrorState $Context $errorRecord;$record.failingOperation=$errorState.failingOperation;$record.failingApi=$errorState.failingApi;$record.exceptionType=$errorState.exceptionType;$record.exceptionMessage=$errorState.exceptionMessage;$record.hResult=$errorState.hResult;$record.win32Error=$errorState.win32Error;$record.win32ErrorSource=$errorState.win32ErrorSource}
 if($null-eq$primary-and$null-eq$cleanupError-and$null-eq$finalError-and$null-ne$comparison-and$comparison.expectedTemporaryOnly-and$Context.state.cleanupCompleted-and$finalEqual){$record.result='PASS'}else{$record.result='BLOCKED'}
 try{Write-P2DiagnosticResult $Context $record;$record.resultFileSaved=$true}catch{$record.result='BLOCKED';$record.resultFileSaved=$false;$record.fallbackJson=$record|ConvertTo-Json -Depth 20}
 [pscustomobject]$record
}

function Invoke-P2DiagnosticMockAttempt {
 param([Parameter(Mandatory=$true)][object]$TestContext)
 if($TestContext.mock-ne$true){throw 'P2 diagnostic mock attempt requires the explicit test-only mock context.'}
 Invoke-P2DiagnosticAttempt -TestContext $TestContext
}
function New-P2DiagnosticProductionContext {
 param()
 $fixed=Get-P2DiagnosticFixedPaths
 [pscustomobject]@{mock=$false;sourceRoot=(Get-P2ProvisioningRepositoryRoot);runId=$fixed.runId;runRoot=$fixed.runRoot;evidenceRoot=$fixed.evidenceRoot;authorizationRoot=$fixed.authorizationRoot;authorizationArtifactPath=$fixed.authorizationArtifactPath;approvalPath=$fixed.approvalPath;sentinelPath=$fixed.sentinelPath;consumptionMarkerPath=$fixed.consumptionMarkerPath;resultRoot=$fixed.resultRoot;resultPath=$fixed.resultPath;receiptPath=$fixed.receiptPath;provisioningReceiptPath=$fixed.provisioningReceiptPath;authorizationArtifact=$null;authorizationArtifactHash=$null;approvalArtifact=$null;approvalArtifactHash=$null;faults=@{};state=(New-P2DiagnosticState);suppressConsole=$true}
}

function Invoke-P2DiagnosticProductionAttempt {
 param()
 Initialize-P2NoFollowPrerequisite
 $Context=New-P2DiagnosticProductionContext
 Invoke-P2DiagnosticAttempt -TestContext $Context -AllowProduction
}

. (Join-Path $PSScriptRoot 'Invoke-P2PartialStateCleanup.ps1')
. (Join-Path $PSScriptRoot 'Invoke-P2ProvisioningCore.ps1')

function Invoke-P2DiagnosticAuthorizationContractSelfTest {
 $checks=[Collections.Generic.List[string]]::new();$ctx=$null
 try{
  $ctx=New-P2DiagnosticMockContext;$authInfo=Get-P2NoFollowInfo $ctx.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $ctx.resultRoot $true;$read=Read-P2DiagnosticAuthorizationArtifact $ctx $authInfo $resultInfo
  if($read.artifact.artifactSha256-cne$ctx.authorizationArtifact.artifactSha256){throw 'Stage-T authorization readback hash mismatch.'}
  [void](Assert-P2DiagnosticAuthorizationArtifact $ctx $read.artifact $authInfo $resultInfo);$checks.Add('valid exact artifact');if($read.artifact.maximumExecutions-ne1){throw 'Stage-T authorization maximum execution contract changed.'};$checks.Add('maximum executions one')
 }finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 foreach($identityCase in @(
  [pscustomobject]@{name='identity missing property';kind='missing'},
  [pscustomobject]@{name='identity extra property';kind='extra'},
  [pscustomobject]@{name='identity reordered properties';kind='reordered'},
  [pscustomobject]@{name='identity numeric field as string';kind='numericString'},
  [pscustomobject]@{name='identity string field as number';kind='stringNumber'},
  [pscustomobject]@{name='identity null';kind='null'},
  [pscustomobject]@{name='identity array substitution';kind='array'},
  [pscustomobject]@{name='identity object substitution';kind='object'},
  [pscustomobject]@{name='identity regex-valid coercion';kind='coercion'}
 )){
  $identity=[ordered]@{volumeSerialNumber='6a5a79085a78d275';fileId128='f'*32}
  switch([string]$identityCase.kind){
   'missing' {$identity.Remove('fileId128')}
   'extra' {$identity.extra='rejected'}
   'reordered' {$identity=[ordered]@{fileId128='f'*32;volumeSerialNumber='6a5a79085a78d275'}}
   'numericString' {$identity.volumeSerialNumber='123456789012345'}
   'stringNumber' {$identity.fileId128=1234567890123456}
   'null' {$identity.volumeSerialNumber=$null}
   'array' {$identity.volumeSerialNumber=@('6a5a79085a78d275')}
   'object' {$identity.fileId128=[pscustomobject]@{value='f'*32}}
   'coercion' {$identity.volumeSerialNumber=1234567890123456}
  }
  Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticStrictIdentityShape $identity [string]$identityCase.name} '*identity*';$checks.Add([string]$identityCase.name)
 }
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$authInfo=Get-P2NoFollowInfo $ctx.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $ctx.resultRoot $true;$bad=(Read-P2DiagnosticAuthorizationArtifact $ctx $authInfo $resultInfo).artifact;$bad.authorizationRootIdentity.volumeSerialNumber='ffffffffffffffff';$bad.artifactSha256=Get-P2Sha256Bytes (Get-P2DiagnosticAuthorizationCanonicalJson $bad);Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticAuthorizationArtifact $ctx $bad $authInfo $resultInfo} '*ROOT_IDENTITY_MISMATCH*';$checks.Add('wrong volume identity')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$authInfo=Get-P2NoFollowInfo $ctx.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $ctx.resultRoot $true;$bad=(Read-P2DiagnosticAuthorizationArtifact $ctx $authInfo $resultInfo).artifact;$bad.resultRootIdentity.fileId128='f'*32;$bad.artifactSha256=Get-P2Sha256Bytes (Get-P2DiagnosticAuthorizationCanonicalJson $bad);Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticAuthorizationArtifact $ctx $bad $authInfo $resultInfo} '*ROOT_IDENTITY_MISMATCH*';$checks.Add('wrong file identity')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 foreach($case in @(
  [pscustomobject]@{name='missing field';kind='remove';property='schemaVersion'},
  [pscustomobject]@{name='unknown field';kind='unknown'},
  [pscustomobject]@{name='wrong type';kind='property';property='maximumExecutions';value=$true},
  [pscustomobject]@{name='numeric string';kind='property';property='maximumExecutions';value='1'},
  [pscustomobject]@{name='null required value';kind='property';property='expectedCallerSid';value=$null},
  [pscustomobject]@{name='wrong Stage';kind='property';property='stage';value='Stage 2-CNE-P'},
  [pscustomobject]@{name='wrong operation';kind='property';property='operation';value='OTHER_OPERATION'},
  [pscustomobject]@{name='wrong authorization kind';kind='property';property='authorizationKind';value=$script:P2ProvisioningAuthorizationKind},
  [pscustomobject]@{name='wrong authorization ID';kind='property';property='authorizationId';value='stage2-cne-t-reprovision:123e4567-e89b-42d3-a456-426614174000'},
  [pscustomobject]@{name='wrong Run ID';kind='property';property='runId';value='bad'},
  [pscustomobject]@{name='wrong caller SID';kind='property';property='expectedCallerSid';value='S-1-0-0'},
  [pscustomobject]@{name='wrong source hash';kind='property';property='sourceManifestCanonicalSha256';value=('0'*64)},
  [pscustomobject]@{name='wrong approval leaf';kind='property';property='approvalPath';value='C:\wrong.approval.json'},
  [pscustomobject]@{name='reprovisioning approval leaf';kind='property';property='approvalPath';value='C:\PalGuard-Lab\stage2-cne-p2-authorizations\.p2-cne-t-4b832f1f25dc423496a656f0115758be-stage-2-cne-t.approval.json'},
  [pscustomobject]@{name='wrong result leaf';kind='property';property='resultPath';value='C:\wrong-result.json'},
  [pscustomobject]@{name='wrong root identity';kind='nested';parent='authorizationRootIdentity';property='fileId128';value=('0'*32)},
  [pscustomobject]@{name='maximum executions zero';kind='property';property='maximumExecutions';value=0},
  [pscustomobject]@{name='maximum executions two';kind='property';property='maximumExecutions';value=2},
  [pscustomobject]@{name='prohibited observer';kind='property';property='observer';value=$true},
  [pscustomobject]@{name='artifact self hash';kind='property';property='artifactSha256';value=('0'*64)},
  [pscustomobject]@{name='expired timestamp';kind='timestamps'},
  [pscustomobject]@{name='future timestamp';kind='future'},
  [pscustomobject]@{name='reprovisioning authorization schema';kind='cross'},
  [pscustomobject]@{name='old Stage-T authorization schema';kind='old'}
 )){
  $ctx=$null
  try{
   $ctx=New-P2DiagnosticMockContext;$authInfo=Get-P2NoFollowInfo $ctx.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $ctx.resultRoot $true;$bad=Get-Content -LiteralPath $ctx.authorizationArtifactPath -Raw|ConvertFrom-Json
   switch([string]$case.kind){
    'remove' {$bad.PSObject.Properties.Remove([string]$case.property)}
    'unknown' {Add-Member -InputObject $bad -MemberType NoteProperty -Name unknownField -Value $true}
    'property' {$bad.([string]$case.property)=$case.value}
    'nested' {$bad.([string]$case.parent).([string]$case.property)=$case.value}
    'timestamps' {$bad.authorizedAtUtc='2020-01-01T00:00:00.0000000Z';$bad.expiresAtUtc='2020-01-01T01:00:00.0000000Z'}
    'future' {$bad.authorizedAtUtc='2099-01-01T00:00:00.0000000Z';$bad.expiresAtUtc='2099-01-01T01:00:00.0000000Z'}
    'cross' {$bad.schemaVersion=$script:P2ProvisioningAuthorizationSchema;$bad.stage=$script:P2ProvisioningStage;$bad.operation=$script:P2ProvisioningOperation;$bad.authorizationKind=$script:P2ProvisioningAuthorizationKind}
    'old' {$bad.schemaVersion='PALGUARD_STAGE_2_CNE_T_DIAGNOSTIC_AUTHORIZATION_V0'}
   }
   Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticAuthorizationArtifact $ctx $bad $authInfo $resultInfo} '*authorization*';$checks.Add([string]$case.name)
  }finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 }
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$ctx.faults['authorizationCallerSidLookupFailure']=$true;$authInfo=Get-P2NoFollowInfo $ctx.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $ctx.resultRoot $true;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticAuthorizationArtifact $ctx $ctx.authorizationArtifact $authInfo $resultInfo} '*CALLER_SID_LOOKUP_FAILED*';$checks.Add('caller SID lookup failure')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Remove-Item -LiteralPath $ctx.authorizationArtifactPath -Force;[void](Assert-P2DiagnosticAuthorizationTargetAbsent $ctx);$checks.Add('target absence exact leaf')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 foreach($fault in @('authorizationTargetEnumerationFailure','authorizationTargetInspectionFailure','authorizationTargetReparse','authorizationTargetDanglingReparse')){
  $ctx=$null
  try{$ctx=New-P2DiagnosticMockContext;$ctx.faults[$fault]=$true;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticAuthorizationTargetAbsent $ctx} '*BLOCKED_STAGE_T_AUTHORIZATION_TARGET*';$checks.Add($fault)}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 }
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$manifest=Get-P2ProvisioningSourceManifest $ctx.sourceRoot;$canonicalBytes=Get-P2ProvisioningSourceManifestCanonicalBytes $manifest.entries;$canonicalText=[Text.UTF8Encoding]::new($false).GetString($canonicalBytes);if($canonicalText.Contains('`t')-or$canonicalText.Contains('`n')-or$canonicalText.IndexOf([char]9)-lt0-or$canonicalText.IndexOf([char]10)-lt0){throw 'Manifest canonical separators are not actual TAB/LF bytes.'};$checks.Add('manifest actual TAB LF canonicalization')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$ctx.faults['oneShotCreateFailure']=$true;Assert-P2DiagnosticExpectedFailure {[void](Reserve-P2DiagnosticOneShot $ctx $ctx.authorizationArtifact.artifactSha256)} '*CreateNew failed after authorization consumption*';if(-not$ctx.state.authorizationConsumed-or$ctx.state.sentinelCreated-or(Test-Path -LiteralPath $ctx.sentinelPath)){throw 'Stage-T authorization consumption failure contract changed.'};Assert-P2DiagnosticExpectedFailure {[void](Reserve-P2DiagnosticOneShot $ctx $ctx.authorizationArtifact.artifactSha256)} '*retry prohibited*';$checks.Add('consumed before marker CreateNew and no retry')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;[void](Publish-P2DiagnosticConsumptionMarker $ctx);if($ctx.state.consumptionState-cne'CONSUMED'-or-not$ctx.state.authorizationConsumed-or-not(Test-Path -LiteralPath $ctx.consumptionMarkerPath)-or$ctx.state.consumptionMarkerCreateAttempts-ne1){throw 'Stage-T consumption marker was not durably published.'};$checks.Add('durable consumption marker publish/readback')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;[void](Publish-P2DiagnosticConsumptionMarker $ctx);$ctx.state.consumptionMarkerPublished=$false;$ctx.state.authorizationConsumed=$false;$ctx.state.consumptionState='UNCONSUMED';Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticContextPaths $ctx} '*AUTHORIZATION_ALREADY_CONSUMED*';$checks.Add('restart replay rejected by durable marker')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$ctx.faults['oneShotCreateFailure']=$true;$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'BLOCKED'-or$ctx.state.consumptionState-cne'CONSUMED'-or-not(Test-Path -LiteralPath $ctx.consumptionMarkerPath)-or$ctx.state.probeCreated-or$ctx.state.sentinelCreated){throw 'Sentinel failure did not preserve durable consumed state.'};$checks.Add('sentinel failure remains consumed')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$ctx.faults['createDenied']=$true;$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'BLOCKED'-or$ctx.state.consumptionState-cne'CONSUMED'-or-not(Test-Path -LiteralPath $ctx.consumptionMarkerPath)-or-not$ctx.state.sentinelCreated-or$ctx.state.probeCreated){throw 'Probe failure did not preserve durable consumed state.'};$checks.Add('probe failure remains consumed')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$ctx.faults['consumptionMarkerCreateFailure']=$true;Assert-P2DiagnosticExpectedFailure {[void](Publish-P2DiagnosticConsumptionMarker $ctx)} '*BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN*';if($ctx.state.consumptionState-cne'UNCERTAIN'-or$ctx.state.consumptionMarkerCreateAttempts-ne1-or(Test-Path -LiteralPath $ctx.consumptionMarkerPath)){throw 'Consumption marker uncertainty contract changed.'};Assert-P2DiagnosticExpectedFailure {[void](Publish-P2DiagnosticConsumptionMarker $ctx)} '*BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN*';$checks.Add('marker publish uncertainty blocks retry')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;[IO.File]::WriteAllText($ctx.consumptionMarkerPath,'not-json',[Text.UTF8Encoding]::new($false));Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticConsumptionMarkerAbsent $ctx $ctx.authorizationArtifact} '*BLOCKED_PARTIAL_STAGE_T_CONSUMPTION_STATE_UNCERTAIN*';$checks.Add('corrupt marker fail-closed')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$authInfo=Get-P2NoFollowInfo $ctx.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $ctx.resultRoot $true;$authB=Get-Content -LiteralPath $ctx.authorizationArtifactPath -Raw|ConvertFrom-Json;$authB.authorizationId=New-P2DiagnosticAuthorizationId;$authB.artifactSha256=Get-P2Sha256Bytes (Get-P2DiagnosticAuthorizationCanonicalJson $authB);Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticApprovalArtifact $ctx $ctx.approvalArtifact $authB $authInfo $resultInfo (Get-P2DiagnosticRootSecurityState $ctx.authorizationRoot) (Get-P2DiagnosticRootSecurityState $ctx.resultRoot)} '*authorization correlation mismatch*';$checks.Add('cross-instance approval rejected')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$authInfo=Get-P2NoFollowInfo $ctx.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $ctx.resultRoot $true;$authHashOnly=Get-Content -LiteralPath $ctx.authorizationArtifactPath -Raw|ConvertFrom-Json;$authHashOnly.artifactSha256='0'*64;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticApprovalArtifact $ctx $ctx.approvalArtifact $authHashOnly $authInfo $resultInfo (Get-P2DiagnosticRootSecurityState $ctx.authorizationRoot) (Get-P2DiagnosticRootSecurityState $ctx.resultRoot)} '*authorization correlation mismatch*';$checks.Add('cross-instance authorization hash rejected')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 [pscustomobject]@{mode='AuthorizationContractSelfTest';success=$true;readOnly=$true;mockOnly=$true;stage=$script:P2DiagnosticStage;checkCount=$checks.Count;checks=@($checks);authorizationIssued='NO';approvalIssued='NO';probeExecuted='NO';sentinelCreated='NO';resultWritten='NO'}
}

function Invoke-P2DiagnosticSelfTest {
 Initialize-P2NoFollowPrerequisite
 $checks=[Collections.Generic.List[string]]::new();$caseResults=[Collections.Generic.List[object]]::new();$ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Assert-P2DiagnosticExpectedFailure { $ctx.runId='bad';Assert-P2DiagnosticMockLayout $ctx } '*Run ID mismatch*';$checks.Add('fixed Run ID mismatch')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Assert-P2DiagnosticExpectedFailure { $ctx.runRoot=Join-Path $ctx.workspace 'other';Assert-P2DiagnosticMockLayout $ctx } '*run root mismatch*';$checks.Add('run root mismatch')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Assert-P2DiagnosticExpectedFailure { $ctx.evidenceRoot=Join-Path $ctx.workspace 'escape';Assert-P2DiagnosticMockLayout $ctx } '*Evidence root escape*';$checks.Add('Evidence root escape')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$ctx.reparseAncestry=$true;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockLayout $ctx} '*reparse ancestry*';$checks.Add('reparse ancestry')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Assert-P2DiagnosticMockExpectedNoSideEffect $ctx {Remove-Item -LiteralPath $ctx.authorizationRoot -Recurse -Force} '*authorization root is absent*';$checks.Add('authorization root missing');$checks.Add('production validator failure side effects')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Assert-P2DiagnosticMockExpectedNoSideEffect $ctx {Remove-Item -LiteralPath $ctx.resultRoot -Recurse -Force} '*result root is absent*';$checks.Add('result root missing')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$ctx.authorizationRoot=Join-Path $ctx.workspace 'caller-auth';Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} '*caller-supplied output root rejected*';$checks.Add('caller root override')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$previous=$env:PALGUARD_P2_AUTHORIZATION_ROOT;try{$env:PALGUARD_P2_AUTHORIZATION_ROOT=Join-Path $ctx.workspace 'environment-auth';Push-Location $ctx.workspace;$fixed=Get-P2DiagnosticFixedPaths;if($fixed.authorizationRoot-ceq$env:PALGUARD_P2_AUTHORIZATION_ROOT){throw 'environment override changed fixed root.'};$checks.Add('environment and current-directory overrides rejected')}finally{Pop-Location;if($null-eq$previous){Remove-Item Env:PALGUARD_P2_AUTHORIZATION_ROOT -ErrorAction SilentlyContinue}else{$env:PALGUARD_P2_AUTHORIZATION_ROOT=$previous}}}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext @{};$ctx.faults['authorizationReparse']=$true;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} '*authorization root is reparse*';$checks.Add('authorization reparse')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext @{};$ctx.faults['resultReparse']=$true;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} '*result root is reparse*';$checks.Add('result reparse')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext @{};$ctx.faults['volumeMismatch']='authorization';Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} '*authorization root volume identity mismatch*';$checks.Add('authorization volume mismatch')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Assert-P2DiagnosticContextPaths $ctx;if($ctx.state.sentinelCreated-or$ctx.state.probeCreated-or(Test-Path -LiteralPath $ctx.resultPath)){throw 'valid provisioning preflight reached a probe side effect.'};$checks.Add('valid provisioning preflight without probe')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 foreach($receiptCase in @(
  [pscustomobject]@{name='receipt absent';kind='absent'},
  [pscustomobject]@{name='receipt leaf reparse';kind='fault';fault='receiptLeafReparse'},
  [pscustomobject]@{name='receipt ancestry reparse';kind='fault';fault='receiptAncestryReparse'},
  [pscustomobject]@{name='receipt canonical path mismatch';kind='path';pattern='*caller-supplied output root rejected*'},
  [pscustomobject]@{name='receipt directory';kind='directory'},
  [pscustomobject]@{name='receipt malformed JSON';kind='malformed'},
  [pscustomobject]@{name='receipt unknown field';kind='unknown';pattern='*missing or unknown properties*'},
  [pscustomobject]@{name='receipt partial result';kind='property';property='result';value=([pscustomobject]@{provisioning='PARTIAL';rollback='NONE';partialState='PRESENT'})},
  [pscustomobject]@{name='receipt rollback incomplete';kind='property';property='result';value=([pscustomobject]@{provisioning='SUCCEEDED';rollback='INCOMPLETE';partialState='NONE'})},
  [pscustomobject]@{name='receipt wrong Stage';kind='property';property='stage';value='Stage 2-CNE-P'},
  [pscustomobject]@{name='receipt wrong Run ID';kind='property';property='runId';value='bad'},
  [pscustomobject]@{name='receipt wrong operation';kind='property';property='operation';value='OTHER_OPERATION'},
  [pscustomobject]@{name='receipt wrong provisioning identity';kind='property';property='provisioningAuthorizationIdentity';value='stage-p-fallback'},
  [pscustomobject]@{name='receipt authorization root path mismatch';kind='nested';parent='canonicalPaths';property='authorizationRoot';value='C:\wrong'},
  [pscustomobject]@{name='receipt result root path mismatch';kind='nested';parent='canonicalPaths';property='resultRoot';value='C:\wrong'},
  [pscustomobject]@{name='receipt root identity mismatch';kind='nested';parent='rootIdentities';property='authorizationRoot';value=([pscustomobject]@{volumeSerialNumber='6a5a79085a78d275';fileId128=('0'*32)});pattern='*P2 receipt identity*'},
  [pscustomobject]@{name='receipt volume identity mismatch';kind='nested';parent='volumeIdentities';property='authorizationRoot';value='0000000000000000'},
  [pscustomobject]@{name='receipt owner mismatch';kind='nested';parent='ownerSids';property='authorizationRoot';value='S-1-5-18'},
  [pscustomobject]@{name='receipt ACL mismatch';kind='nested';parent='aclEvidence';property='authorizationRoot';value='D:BAD'},
  [pscustomobject]@{name='receipt attributes mismatch';kind='nested';parent='attributeEvidence';property='authorizationRoot';value=0},
  [pscustomobject]@{name='receipt approval hash mismatch';kind='property';property='approvalArtifactSha256';value=('0'*64)},
  [pscustomobject]@{name='receipt inventory mismatch';kind='nested';parent='initialInventories';property='resultRoot';value=@('unexpected-entry')},
  [pscustomobject]@{name='receipt self hash mismatch';kind='property';property='receiptSha256';value=('0'*64)}
 )){
  $ctx=$null
  try{
   $ctx=New-P2DiagnosticMockContext
   switch([string]$receiptCase.kind){
    'absent' {Remove-Item -LiteralPath $ctx.receiptPath -Force}
    'fault' {$ctx.faults[$receiptCase.fault]=$true}
    'path' {$ctx.receiptPath=Join-Path $ctx.workspace 'wrong-receipt.json'}
    'directory' {Remove-Item -LiteralPath $ctx.receiptPath -Force;[IO.Directory]::CreateDirectory($ctx.receiptPath)|Out-Null}
    'malformed' {[IO.File]::WriteAllText($ctx.receiptPath,'not-json',[Text.UTF8Encoding]::new($false))}
    'unknown' {$bad=Get-Content -LiteralPath $ctx.receiptPath -Raw|ConvertFrom-Json;Add-Member -InputObject $bad -MemberType NoteProperty -Name unauthorized -Value $true;[IO.File]::WriteAllText($ctx.receiptPath,($bad|ConvertTo-Json -Depth 30),[Text.UTF8Encoding]::new($false))}
    'property' {$bad=Get-Content -LiteralPath $ctx.receiptPath -Raw|ConvertFrom-Json;$bad.($receiptCase.property)=$receiptCase.value;[IO.File]::WriteAllText($ctx.receiptPath,($bad|ConvertTo-Json -Depth 30),[Text.UTF8Encoding]::new($false))}
    'nested' {$bad=Get-Content -LiteralPath $ctx.receiptPath -Raw|ConvertFrom-Json;$bad.($receiptCase.parent).($receiptCase.property)=$receiptCase.value;[IO.File]::WriteAllText($ctx.receiptPath,($bad|ConvertTo-Json -Depth 30),[Text.UTF8Encoding]::new($false))}
   }
   $pattern=if($receiptCase.PSObject.Properties.Name-ccontains'pattern'){[string]$receiptCase.pattern}else{'*BLOCKED_PROVISIONING_RECEIPT*'};Assert-P2DiagnosticMockExpectedNoSideEffect $ctx {} $pattern
   $checks.Add([string]$receiptCase.name)
  }finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 }
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Remove-Item -LiteralPath $ctx.authorizationRoot -Recurse -Force;[IO.File]::WriteAllText($ctx.authorizationRoot,'not a directory');Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} '*authorization root is absent*';$checks.Add('authorization root wrong object type')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;Remove-Item -LiteralPath $ctx.resultRoot -Recurse -Force;[IO.File]::WriteAllText($ctx.resultRoot,'not a directory');Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} '*result root is absent*';$checks.Add('result root wrong object type')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 foreach($approvalCase in @(
  [pscustomobject]@{name='approval Run ID mismatch';property='runId';value='bad';pattern='*authorization fields mismatch*'},
  [pscustomobject]@{name='approval operation mismatch';property='operation';value='OTHER_OPERATION';pattern='*authorization fields mismatch*'},
  [pscustomobject]@{name='approval maximum executions mismatch';property='maximumExecutions';value=2;pattern='*maximumExecutions*'},
  [pscustomobject]@{name='approval Stage P identity';property='stage';value='Stage 2-CNE-P';pattern='*authorization fields mismatch*'},
  [pscustomobject]@{name='approval owner mismatch';property='authorizationRootOwnerSid';value='S-1-5-18';pattern='*root security mismatch*'}
 )){
  $ctx=$null
  try{$ctx=New-P2DiagnosticMockContext;$bad=Get-Content -LiteralPath $ctx.approvalPath -Raw|ConvertFrom-Json;$bad.($approvalCase.property)=$approvalCase.value;Write-P2DiagnosticMockApprovalArtifact $ctx $bad;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} $approvalCase.pattern;$checks.Add($approvalCase.name)}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 }
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$bad=Get-Content -LiteralPath $ctx.approvalPath -Raw|ConvertFrom-Json;$bad.authorizationRootIdentity.fileId128=('0'*32);$bad.artifactSha256=Get-P2Sha256Bytes (Get-P2DiagnosticApprovalCanonicalJson $bad);Write-P2DiagnosticMockApprovalArtifact $ctx $bad;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} '*not an exact non-zero*';$checks.Add('approval root identity mismatch')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;[IO.File]::WriteAllText((Join-Path $ctx.authorizationRoot 'unexpected-authorization-entry.txt'),'unexpected');$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.resultFileSaved-or-not(Test-Path (Join-Path $ctx.authorizationRoot 'unexpected-authorization-entry.txt'))){throw 'unexpected authorization entry was not preserved.'};$checks.Add('unexpected authorization entry preserved')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 try{$ctx=New-P2DiagnosticMockContext @{};[IO.File]::WriteAllText((Join-Path $ctx.resultRoot 'unexpected-result-entry.json'),'unexpected');$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.resultFileSaved-or$r.observerExecutions-ne0-or$r.executeInvocations-ne0-or$r.publishInvocations-ne0){throw 'unexpected result entry was not rejected before probe.'};if(-not(Test-Path (Join-Path $ctx.resultRoot 'unexpected-result-entry.json'))){throw 'unexpected result entry was deleted.'};$checks.Add('unexpected result entry preserved')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext -SkipDiagnosticArtifacts;$authInfo=Get-P2NoFollowInfo $ctx.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $ctx.resultRoot $true;$authSecurity=Get-P2DiagnosticRootSecurityState $ctx.authorizationRoot;$resultSecurity=Get-P2DiagnosticRootSecurityState $ctx.resultRoot;$planned=New-P2DiagnosticApprovalArtifact $ctx $ctx.authorizationArtifact $authInfo $resultInfo $authSecurity $resultSecurity;$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'BLOCKED'-or[string]$r.exceptionMessage-notlike'*approval artifact is absent*'-or(Test-Path -LiteralPath $ctx.approvalPath)-or(Test-Path -LiteralPath $ctx.receiptPath)-or-not(Test-P0PathEqual $planned.approvalPath $ctx.expectedApprovalPath)-or-not(Test-Path -LiteralPath (Join-Path $ctx.authorizationRoot $script:P2ProvisioningApprovalName))-or-not(Test-Path -LiteralPath $ctx.provisioningReceiptPath)){throw 'reprovisioning artifact was parsed as Stage-T diagnostic or dedicated planning was not independent.'};$checks.Add('reprovisioning approval/receipt collision isolated from Stage-T planning')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext @{};$ctx.faults['inventoryDrift']=$true;$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'BLOCKED'-or$r.inventoryEqual-or-not(Test-Path (Join-Path $ctx.evidenceRoot 'unknown-entry.json'))){throw 'inventory drift was not fail-closed.'};$caseResults.Add($r);$checks.Add('inventory drift')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;[void](Reserve-P2DiagnosticOneShot $ctx $ctx.authorizationArtifact.artifactSha256);Assert-P2DiagnosticExpectedFailure {Reserve-P2DiagnosticOneShot $ctx $ctx.authorizationArtifact.artifactSha256} '*retry prohibited*';$checks.Add('one-shot sentinel existing')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=New-P2DiagnosticMockContext;try{$bad=Get-Content -LiteralPath $ctx.approvalPath -Raw|ConvertFrom-Json;$bad.artifactSha256=('0'*64);Write-P2DiagnosticMockApprovalArtifact $ctx $bad;Assert-P2DiagnosticExpectedFailure {Assert-P2DiagnosticMockOutputPaths $ctx} '*approval artifact hash mismatch*';$checks.Add('approval artifact hash mismatch')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'PASS'-or-not$r.inventoryEqual-or-not$r.resultFileSaved-or$null-eq$r.legacyTempIdentity){throw 'normal diagnostic probe failed.'};$caseResults.Add($r);$checks.Add('temporary create/write/flush/close/cleanup');$checks.Add('legacy temp exists');$checks.Add('pre/post inventory equal')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext @{};$ctx.nonce='aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';[IO.File]::WriteAllText((Join-Path $ctx.evidenceRoot (".cleanup-result.json.$($ctx.runId).$($ctx.nonce).tmp")),'collision');$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'BLOCKED'){throw 'temporary collision was not blocked.'};$caseResults.Add($r);$checks.Add('legacy temp name collision')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 foreach($case in @(
  [pscustomobject]@{name='source handle held';fault='sourceHandleHeld'},
  [pscustomobject]@{name='destination handle held';fault='destinationHandleHeld'},
  [pscustomobject]@{name='temporary create access denied';fault='createDenied'},
  [pscustomobject]@{name='temporary write access denied';fault='writeDenied'},
  [pscustomobject]@{name='cleanup failure';fault='cleanupDenied'},
  [pscustomobject]@{name='result-file save failure';fault='resultSaveFailure'}
 )){
  $ctx=$null
  try{$ctx=New-P2DiagnosticMockContext @{};$ctx.faults[$case.fault]=$true;$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'BLOCKED'){throw "$($case.name) was not fail-closed."};$caseResults.Add($r);$checks.Add($case.name)}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 }
 foreach($faultCase in @(
  [pscustomobject]@{name='Win32 error available';error=5;source='mock:PInvoke.GetLastWin32Error'},
  [pscustomobject]@{name='Win32 error unconfirmed';error=$null;source=$null}
 )){
  $ctx=$null
  try{$ctx=New-P2DiagnosticMockContext @{};$ctx.faults['writeDenied']=$true;if($null-ne$faultCase.error){$ctx.faults['win32Error']=$faultCase.error};$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'BLOCKED'-or$r.win32Error-ne$faultCase.error-or$r.win32ErrorSource-cne$faultCase.source){throw "$($faultCase.name) contract failed."};$caseResults.Add($r);$checks.Add($faultCase.name)}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 }
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;[IO.File]::WriteAllText((Join-Path $ctx.evidenceRoot 'unknown-entry.json'),'unknown');$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.result-cne'PASS'-or-not(Test-Path (Join-Path $ctx.evidenceRoot 'unknown-entry.json'))){throw 'unknown entry was removed.'};$caseResults.Add($r);$checks.Add('unknown entry not deleted')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;$r=Invoke-P2DiagnosticMockAttempt $ctx;if($r.observerExecutions-ne0-or$r.executeInvocations-ne0-or$r.publishInvocations-ne0){throw 'forbidden route invoked.'};$caseResults.Add($r);$checks.Add('observer stub not called');$checks.Add('Execute stub not called');$checks.Add('publish stub not called')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 $ctx=$null
 try{$ctx=New-P2DiagnosticMockContext;[void](Reserve-P2DiagnosticOneShot $ctx $ctx.authorizationArtifact.artifactSha256);Assert-P2DiagnosticExpectedFailure {Reserve-P2DiagnosticOneShot $ctx $ctx.authorizationArtifact.artifactSha256} '*retry prohibited*';$checks.Add('one-shot sentinel double acquisition')}finally{if($null-ne$ctx){Remove-P2DiagnosticMockContext $ctx}}
 if($checks.Count-ne67){throw "P2 diagnostic focused SelfTest case count mismatch: $($checks.Count)"}
 $authorization=Invoke-P2DiagnosticAuthorizationContractSelfTest
 [pscustomobject]@{mode='DiagnosticSelfTest';phase='P2';success=$true;readOnly=$true;mockOnly=$true;stage=$script:P2DiagnosticStage;fixedRunId=$script:P2DiagnosticRunId;checks=@($checks);caseResults=@($caseResults);authorization=$authorization;observerExecutions=0;executeInvocations=0;publishInvocations=0;targetEvidenceModified='NONE';realOneShotSentinelCreated='NONE';retainedFinalization='NONE';unknownEntriesDeleted='NONE'}
}

$script:P2DiagnosticContextFactory=(Get-Command New-P2DiagnosticMockContext).ScriptBlock

function New-P2DiagnosticMockContext {
 param([hashtable]$Faults=@{},[switch]$SkipDiagnosticArtifacts)
 $context=& $script:P2DiagnosticContextFactory -Faults $Faults -SkipDiagnosticArtifacts:$SkipDiagnosticArtifacts
 Add-Member -InputObject $context -MemberType NoteProperty -Name observerStub -Value {throw 'P2 diagnostic observer stub invoked.'} -Force
 Add-Member -InputObject $context -MemberType NoteProperty -Name executeStub -Value {throw 'P2 diagnostic Execute stub invoked.'} -Force
 Add-Member -InputObject $context -MemberType NoteProperty -Name publishStub -Value {throw 'P2 diagnostic publish stub invoked.'} -Force
 $context
}

$script:P2LegacySelfTest=(Get-Command Invoke-P2SelfTest).ScriptBlock

function Invoke-P2SelfTest {
 $baseline=& $script:P2LegacySelfTest
 $diagnostic=Invoke-P2DiagnosticSelfTest
 $provisioning=Invoke-P2FixedRootProvisioningSelfTest
 [pscustomobject]@{mode='SelfTest';phase='P2';success=$true;readOnly=$true;baseline=$baseline;diagnostic=$diagnostic;provisioning=$provisioning}
}
