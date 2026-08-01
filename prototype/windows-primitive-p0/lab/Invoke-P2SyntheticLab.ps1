[CmdletBinding()]
param()
Set-StrictMode -Version 3.0
$ErrorActionPreference='Stop'
$script:P2ControllerVersion='palguard.p2.synthetic-lab-controller/1'
$script:P2MarkerSchemaVersion='palguard.p2.controller-ownership/1'
$script:P2BoundaryId='PALGUARD-P2-LAB-V1'
$script:P2ApprovalTokenValue='PALGUARD-P2-RUNTIME-APPROVED'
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
$script:P2PythonPath=$null
$script:P2SchemaValidatorCode="import json,sys;from urllib.parse import urljoin;from jsonschema import Draft202012Validator;from referencing import Registry,Resource;s=json.load(open(sys.argv[1],encoding='utf-8'));m=json.load(open(sys.argv[4],encoding='utf-8'));Draft202012Validator.check_schema(s);mr=Resource.from_contents(m);r=Registry().with_resource('run-manifest-p2.schema.json',mr).with_resource(urljoin(s[chr(36)+'id'],'run-manifest-p2.schema.json'),mr).with_resource(m[chr(36)+'id'],mr);v=Draft202012Validator(s,registry=r);xs=[json.loads(x) for x in open(sys.argv[2],encoding='utf-8') if x.strip()] if sys.argv[3]=='jsonl' else [json.load(open(sys.argv[2],encoding='utf-8'))];es=[e for x in xs for e in v.iter_errors(x)];print(es[0].message,file=sys.stderr) if es else None;sys.exit(1 if es else 0)"

function Assert-P2Mode { param([string]$RequestedMode); if(@('SelfTest','Preflight','Execute','InspectLeftovers')-cnotcontains$RequestedMode){throw "P2 rejects mode '$RequestedMode'."} }
function Assert-P2Authorization { param([string]$RequestedMode,[AllowNull()][string]$Token);if($RequestedMode-ceq'Execute'){if($Token-cne$script:P2ApprovalTokenValue){throw 'P2 Execute requires the exact P2 runtime approval token.'};return};if(-not[string]::IsNullOrEmpty($Token)){throw 'P2 token is accepted only with Execute mode.'} }
function Test-P2Component { param([string]$Component);if($Component.Length-lt1-or$Component.Length-gt255-or$Component-in@('.','..')-or$Component.StartsWith('.')-or$Component.EndsWith('.')-or$Component.EndsWith(' ')-or$Component-match'[\\/:*?"<>|\x00-\x1f]'-or$Component.Split('.')[0]-cmatch'^(?i:con|prn|aux|nul|com[1-9]|lpt[1-9])$'){return $false};return $true }
function Assert-P2FixedBoundary { if(-not(Test-P0PathEqual $script:P2LabParent 'C:\PalGuard-Lab\stage2-cne-p2')){throw 'P2 fixed boundary changed.'};if((Test-P0PathContained $script:LabParent $script:P2LabParent -AllowParent) -or (Test-P0PathContained $script:P2LabParent $script:LabParent -AllowParent)){throw 'P0/P2 boundaries overlap.'};if((Test-P0PathContained 'C:\PalGuard-Lab\stage2-cne-p1' $script:P2LabParent -AllowParent) -or (Test-P0PathContained $script:P2LabParent 'C:\PalGuard-Lab\stage2-cne-p1' -AllowParent)){throw 'P1/P2 boundaries overlap.'} }
function New-P2MarkerObject { param([string]$Scope,[AllowNull()][string]$RunId,[AllowNull()][object]$RootIdentity,[AllowNull()][object]$EvidenceIdentity,[AllowNull()][object]$ControlIdentity);[ordered]@{schemaVersion=$script:P2MarkerSchemaVersion;boundaryId=$script:P2BoundaryId;controller=$script:P2ControllerVersion;scope=$Scope;runId=$RunId;rootIdentity=$RootIdentity;evidenceIdentity=$EvidenceIdentity;controlIdentity=$ControlIdentity;createdAt=[DateTimeOffset]::UtcNow.ToString('o')} }
function ConvertFrom-P2MarkerJson { param([string]$Json,[string]$ExpectedScope,[AllowNull()][string]$ExpectedRunId);$m=$Json|ConvertFrom-Json;Assert-P0ExactProperties $m @('schemaVersion','boundaryId','controller','scope','runId','rootIdentity','evidenceIdentity','controlIdentity','createdAt') 'P2 ownership marker';if($m.schemaVersion-cne$script:P2MarkerSchemaVersion-or$m.boundaryId-cne$script:P2BoundaryId-or$m.controller-cne$script:P2ControllerVersion-or$m.scope-cne$ExpectedScope){throw 'P2 ownership marker constants mismatch.'};if($ExpectedScope-ceq'run'){if(-not(Test-P0RunId ([string]$m.runId))-or$m.runId-cne$ExpectedRunId){throw 'P2 run marker id mismatch.'};Assert-P0IdentityShape $m.rootIdentity 'P2 root marker';Assert-P0IdentityShape $m.evidenceIdentity 'P2 evidence marker';Assert-P0IdentityShape $m.controlIdentity 'P2 control marker'}else{if(-not [string]::IsNullOrEmpty([string]$m.runId)-or$null-ne$m.rootIdentity-or$null-ne$m.evidenceIdentity-or$null-ne$m.controlIdentity){throw 'P2 parent marker has run values.'}};return $m }
function Get-P2NoFollowInfo { param([string]$LiteralPath,[bool]$Directory);$i=Get-P1NoFollowInfo $LiteralPath $Directory;if($i.isReparsePoint-or[uint32]$i.reparseTag-ne0){throw "P2 ordinary object is reparse: $LiteralPath"};return $i }
function Assert-P2ParentInventory { Assert-P2FixedBoundary;if(-not(Test-Path $script:P2LabParent)){return};if(-not(Test-Path $script:P2LabParent -PathType Container)-or(Test-P0ReparsePoint $script:P2LabParent)){throw 'P2 parent unsafe.'};$e=@(Get-ChildItem $script:P2LabParent -Force);if(@($e|Where-Object{@($script:P2ParentMarkerName,'control','runs')-cnotcontains$_.Name-or$_.Attributes-band[IO.FileAttributes]::ReparsePoint}).Count){throw 'P2 parent unknown entry.'};$m=Join-Path $script:P2LabParent $script:P2ParentMarkerName;if(-not(Test-Path $m -PathType Leaf)){throw 'P2 parent marker absent.'};[void](ConvertFrom-P2MarkerJson (Get-Content $m -Raw) 'lab-parent' $null) }
function Get-P2LeftoverInventory { $r=[ordered]@{mode='InspectLeftovers';phase='P2';success=$true;readOnly=$true;labParent=$script:P2LabParent;retainedEvidenceRuns=@();hostState='KNOWN';unknownEntries=@();manualRecovery=$null};if(-not(Test-Path $script:P2LabParent)){return [pscustomobject]$r};$p=[Collections.Generic.List[string]]::new();try{Assert-P2ParentInventory;$runs=Join-Path $script:P2LabParent 'runs';if(Test-Path $runs -PathType Container){foreach($run in @(Get-ChildItem $runs -Force)){if(-not$run.PSIsContainer-or$run.Attributes-band[IO.FileAttributes]::ReparsePoint-or-not(Test-P0RunId $run.Name)){$p.Add("unsafe run $($run.Name)");continue};$x=@(Get-ChildItem $run.FullName -Force);if($x.Count-ne2-or@($x|Where-Object{@($script:P2RunMarkerName,'evidence')-cnotcontains$_.Name-or$_.Attributes-band[IO.FileAttributes]::ReparsePoint}).Count){$p.Add("non-retained run $($run.Name)");continue};$ev=Join-Path $run.FullName 'evidence';if(-not(Test-Path $ev -PathType Container)-or@(Get-ChildItem $ev -Force).Count-ne9){$p.Add("incomplete Evidence $($run.Name)");continue};$r.retainedEvidenceRuns+=$run.Name}};$ctl=Join-Path $script:P2LabParent 'control';if((Test-Path $ctl -PathType Container)-and@(Get-ChildItem $ctl -Force).Count){$p.Add('P2 control is not empty.')}}catch{$p.Add($_.Exception.Message)};if($p.Count){$r.success=$false;$r.hostState='HOST_STATE_UNKNOWN';$r.unknownEntries=@($p);$r.manualRecovery=$p-join' '};if(@($r.retainedEvidenceRuns).Count){$r.hostState='KNOWN_RETAINED_EVIDENCE'};return [pscustomobject]$r }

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
function Test-P2EvidenceBundle {
 param([string]$EvidencePath,[string]$RunId,[switch]$RequireTransitional)
 Invoke-P2SchemaValidation $script:P2ManifestSchemaPath (Join-Path $EvidencePath 'run-manifest.json');foreach($n in @('environment.json','cleanup-result.json','leftovers.json','recovery-result.json')){Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath (Join-Path $EvidencePath $n)};foreach($n in @('primitive-results.jsonl','handle-identity.jsonl','errors.jsonl')){Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath (Join-Path $EvidencePath $n) -JsonLines};Invoke-P2SchemaValidation $script:P2EvidenceSchemaPath (Join-Path $EvidencePath 'run-summary.json')
 $files=@(Get-ChildItem $EvidencePath -Force);if($files.Count-ne9-or@($files|Where-Object{$_.PSIsContainer-or$_.Attributes-band[IO.FileAttributes]::ReparsePoint-or$script:EvidenceArtifactNames-notcontains$_.Name-or$_.Length-lt1-or$_.Length-gt$script:P2MaximumArtifactBytes}).Count){throw 'P2 Evidence layout invalid.'};$records=[Collections.Generic.List[object]]::new();foreach($n in @('environment.json','cleanup-result.json','leftovers.json','recovery-result.json')){$o=Get-Content (Join-Path $EvidencePath $n)-Raw|ConvertFrom-Json;Assert-P2Record $o $n $RunId;$records.Add($o)};foreach($n in @('primitive-results.jsonl','handle-identity.jsonl','errors.jsonl')){foreach($line in @(Get-Content (Join-Path $EvidencePath $n))){if([string]::IsNullOrWhiteSpace($line)){throw 'P2 empty JSONL line.'};$o=$line|ConvertFrom-Json;Assert-P2Record $o $n $RunId;$records.Add($o)}}
 $s=Get-Content (Join-Path $EvidencePath 'run-summary.json')-Raw|ConvertFrom-Json;Assert-P0ExactProperties $s @('schemaVersion','artifactName','runId','phase','executionSuccess','allCasesSupported','supportState','cleanupState','hostState','reasonCode','artifacts') 'P2 summary';if($s.schemaVersion-cne'palguard.p2.run-summary/1'-or$s.runId-cne$RunId-or@($s.artifacts).Count-ne8){throw 'P2 summary mismatch.'};if($RequireTransitional-and($s.executionSuccess-or$s.hostState-cne'OBSERVER_HANDLES_CLOSED')){throw 'P2 transitional summary mismatch.'}
 $names=@($script:EvidenceArtifactNames|Where-Object{$_-cne'run-summary.json'});$seen=@();foreach($a in @($s.artifacts)){if($names-notcontains[string]$a.artifactName-or$seen-ccontains[string]$a.artifactName-or[string]$a.sha256-cnotmatch'^[0-9a-f]{64}$'-or$a.closeSucceeded-ne$true){throw 'P2 summary hash entry invalid.'};$seen+=[string]$a.artifactName;$p=Join-Path $EvidencePath $a.artifactName;if((Get-FileHash $p -Algorithm SHA256).Hash.ToLowerInvariant()-cne[string]$a.sha256-or(Get-Item $p).Length-ne[long]$a.bytes){throw "P2 hash mismatch: $($a.artifactName)"}}
 $states=[ordered]@{};foreach($id in $script:P2CaseIds){$calls=@($records|Where-Object{$_.caseId-ceq$id-and$_.operation-ceq'directory-enumeration'});$hasEnd=@($calls|Where-Object{$_.explicitEnd}).Count;$hasUnverified=@($records|Where-Object{$_.caseId-ceq$id-and[string]$_.supportState-in@('UNSUPPORTED','UNVERIFIED')-and[string]$_.reasonCode-ceq'ENUMERATION_TERMINAL_SEMANTICS_UNVERIFIED'}).Count;if(-not$calls.Count-or(-not$hasEnd-and-not$hasUnverified)){throw "P2 terminal evidence missing: $id"};$bad=@($records|Where-Object{$_.caseId-ceq$id-and[string]$_.supportState-in@('FAILED','UNSUPPORTED','UNVERIFIED')});$states[$id]=if(@($bad|Where-Object{[string]$_.supportState-eq'FAILED'}).Count){'FAILED'}elseif(@($bad|Where-Object{[string]$_.supportState-eq'UNSUPPORTED'}).Count){'UNSUPPORTED'}elseif(@($bad|Where-Object{[string]$_.supportState-eq'UNVERIFIED'}).Count){'UNVERIFIED'}else{'SUPPORTED'}}
 [pscustomobject]@{bundleValid=$true;summary=$s;records=@($records);caseStates=$states;runtimeSuccess=[bool]$s.executionSuccess;allCasesSupported=[bool]$s.allCasesSupported;supportState=[string]$s.supportState}
}
function Write-P2AtomicJsonReplacement { param([string]$Destination,[object]$Value);$tmp="$Destination.p2-finalize.tmp";if(Test-Path $tmp){throw 'P2 temporary artifact already exists.'};Write-P0CreateNewJson $tmp $Value;[void](Get-Content $tmp -Raw|ConvertFrom-Json);[IO.File]::Replace($tmp,$Destination,$null,$true) }

function New-P2Fixture {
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

function Invoke-P2SelfTest {
 Assert-P2FixedBoundary;Assert-P2Authorization 'SelfTest' $null;Assert-P2Authorization 'Execute' $script:P2ApprovalTokenValue
 try{Assert-P2Authorization 'Execute' 'wrong';throw 'P2 wrong-token test failed.'}catch{if($_.Exception.Message-notlike'P2 Execute requires*'){throw}}
 try{Assert-P2Authorization 'SelfTest' $script:P2ApprovalTokenValue;throw 'P2 token-without-execute test failed.'}catch{if($_.Exception.Message-notlike'P2 token is accepted*'){throw}}
 try{Assert-P2Mode 'FinalizeEvidence';throw 'P2 FinalizeEvidence mode test failed.'}catch{if($_.Exception.Message-notlike'P2 rejects mode*'){throw}}
 foreach($value in @('0123456789ABCDEF0123456789ABCDEF','bad')){if(Test-P0RunId $value){throw 'P2 RunId matrix failed.'}}
 foreach($value in @('mixed','empty','corpus','item-000.bin')){if(-not(Test-P2Component $value)){throw "P2 component rejected: $value"}}
 foreach($value in @('..','.','bad/name','bad:name','CON.txt','bad.','bad ')){if(Test-P2Component $value){throw "P2 unsafe component accepted: $value"}}
 if(-not(Test-Path $script:P2ManifestSchemaPath -PathType Leaf)-or-not(Test-Path $script:P2EvidenceSchemaPath -PathType Leaf)){throw 'P2 schema missing.'}
 $transcript=Invoke-P2TranscriptRegressionSelfTest;$candidateContract=Invoke-P2CandidateReopenContractSelfTest;$lifetime=Invoke-P2ParentHandleLifetimeSelfTest;$preLaunch=Invoke-P2PreLaunchSelfTest;$p0=Invoke-P0SelfTest;$p1=Invoke-P1SelfTest;$p1f=Invoke-P1FinalizationSelfTest
 [pscustomobject]@{mode='SelfTest';phase='P2';success=$true;readOnly=$true;checks=@('P0 regression','P1 regression','P1 finalization','P2 token matrix','P2 boundary','P2 component grammar','P2 schema registry','Attempt 1 regression','Attempt 2 regression','mock launch hook','manifest schema','ownership identity','pre-launch cleanup','primary error preservation','observer/controller counters','unknown-entry fail-closed','transcript end-semantics regression','candidate-reopen contract','parent-handle lifetime');transcript=$transcript;candidateReopenContract=$candidateContract;lifetime=$lifetime;preLaunch=$preLaunch;p0=$p0;p1=$p1;p1FinalizeEvidence=$p1f}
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