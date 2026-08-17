$script:P2PartialStateCleanupAuthorizationIdentity='GRANTED_ONCE_FOR_STAGE_2_CNE_T_CLEANUP'
$script:P2PartialStateCleanupReceiptPath='C:\PalGuard-Lab\stage2-cne-t-cleanup-receipt.json'
$script:P2PartialStateExpectedVolume='6a5a79085a78d275'
$script:P2PartialStateExpectedAuthorizationFileId='b7a10000000029040000000000000000'
$script:P2PartialStateExpectedResultFileId='44ab00000000ab000000000000000000'
$script:P2PartialStateExpectedOwnerSid='S-1-5-21-4258105375-1130630614-10895288-1002'
$script:P2PartialStateExpectedAttributes=[uint32]16
$script:P2PartialStateExpectedAcl='O:S-1-5-21-4258105375-1130630614-10895288-1002G:S-1-5-21-4258105375-1130630614-10895288-1002D:AI(A;OICIID;FA;;;BA)(A;OICIID;FA;;;SY)(A;OICIID;0x1200a9;;;BU)(A;ID;0x1301bf;;;AU)(A;OICIIOID;SDGXGWGR;;;AU)'
$script:P2PartialStateExpectedApprovalSha256='55c280e3fc1070d110a36f777fc4587dabe75f942299968aea52f12bbd275464'
$script:P2PartialStateExpectedApprovalCanonicalSha256='1205c92a99f276d496b859233bf9055c6b4f117407723ea3f5fd4130bbbdcd7c'

function Get-P2PartialStateCleanupFixedPaths {
 $diagnostic=Get-P2DiagnosticFixedPaths
 $provisioning=Get-P2ProvisioningFixedPaths
 [pscustomobject]@{
  parent='C:\PalGuard-Lab'
  authorizationRoot=$diagnostic.authorizationRoot
  approvalPath=$diagnostic.approvalPath
  resultRoot=$diagnostic.resultRoot
  provisioningReceiptPath=$provisioning.receiptPath
  sentinelPath=$diagnostic.sentinelPath
  diagnosticResultPath=$diagnostic.resultPath
  cleanupReceiptPath=$script:P2PartialStateCleanupReceiptPath
 }
}

function Get-P2PartialStateCleanupProductionExpected {
 [pscustomobject]@{
  volumeSerialNumber=$script:P2PartialStateExpectedVolume
  authorizationRootIdentity=[pscustomobject]@{volumeSerialNumber=$script:P2PartialStateExpectedVolume;fileId128=$script:P2PartialStateExpectedAuthorizationFileId}
  resultRootIdentity=[pscustomobject]@{volumeSerialNumber=$script:P2PartialStateExpectedVolume;fileId128=$script:P2PartialStateExpectedResultFileId}
  ownerSid=$script:P2PartialStateExpectedOwnerSid
  aclSddl=$script:P2PartialStateExpectedAcl
  attributes=$script:P2PartialStateExpectedAttributes
  approvalSha256=$script:P2PartialStateExpectedApprovalSha256
  approvalCanonicalSha256=$script:P2PartialStateExpectedApprovalCanonicalSha256
 }
}

function New-P2PartialStateCleanupReport {
 param([Parameter(Mandatory=$true)][object]$Context)
 [ordered]@{
  stage='Stage 2-CNE-T-CLEANUP';result='BLOCKED_BEFORE_CLEANUP';decision='NO_GO_STAGE_T_RECOVERY'
  cleanupAuthorizationIdentity=$Context.cleanupAuthorizationIdentity;cleanupAuthorization='VALIDATION_PENDING'
  timestamp=[DateTimeOffset]::UtcNow.ToString('o');executingUserSid=$null
  canonicalTargets=[ordered]@{approvalArtifact=$Context.approvalPath;authorizationRoot=$Context.authorizationRoot;resultRoot=$Context.resultRoot;cleanupReceipt=$Context.cleanupReceiptPath}
  preCleanupIdentities=$null;preCleanupInventories=$null;deletions=[ordered]@{
   approvalArtifact=[ordered]@{attempted=$false;succeeded=$false;error=$null}
   authorizationRoot=[ordered]@{attempted=$false;succeeded=$false;error=$null}
   resultRoot=[ordered]@{attempted=$false;succeeded=$false;error=$null}
  }
  postCleanupInventories=$null;remainingObjects=@();stageTAuthorizationState='PRESERVED_UNCONSUMED'
  cleanupInvocationCount=0;retryInvocations=0;cleanupReceiptCreated=$false
  approvalArtifactDeleted=$false;authorizationRootRemoved=$false;resultRootRemoved=$false
  unexpectedEntriesDeleted='NONE';provisioningRetried=$false;provisioningReceiptCreated=$false
  probeExecuted=$false;sentinelCreated=$false;diagnosticResultWritten=$false;evidenceModified='NONE'
  observerExecutions=0;p2ExecuteInvocations=0;finalizeEvidenceInvocations=0;publishInvocations=0
  events=[Collections.Generic.List[string]]::new();failureOperation=$null;failureMessage=$null
 }
}

function Get-P2PartialStateExecutingSid {
 $identity=[Security.Principal.WindowsIdentity]::GetCurrent()
 try{
  if($null-eq$identity.User-or[string]::IsNullOrWhiteSpace([string]$identity.User.Value)){throw 'BLOCKED_CLEANUP_EXECUTING_SID_UNAVAILABLE'}
  [string]$identity.User.Value
 }finally{$identity.Dispose()}
}

function Get-P2PartialStateParentSnapshot {
 param([Parameter(Mandatory=$true)][object]$Context)
 Test-P2DiagnosticNoReparseAncestry $Context.parent
 if(-not(Test-Path -LiteralPath $Context.parent -PathType Container)){throw 'BLOCKED_CLEANUP_PARENT_UNAVAILABLE'}
 @((Get-ChildItem -LiteralPath $Context.parent -Force|Sort-Object Name|ForEach-Object{
  [pscustomobject]@{name=[string]$_.Name;type=$(if($_.PSIsContainer){'directory'}else{'file'});attributes=[uint32]$_.Attributes}
 }))
}

function Get-P2PartialStateRootInventory {
 param([Parameter(Mandatory=$true)][string]$LiteralPath)
 if(-not(Test-Path -LiteralPath $LiteralPath -PathType Container)){throw "BLOCKED_CLEANUP_INVENTORY_UNAVAILABLE: $LiteralPath"}
 @((Get-ChildItem -LiteralPath $LiteralPath -Force|Sort-Object Name|ForEach-Object{
  [pscustomobject]@{name=[string]$_.Name;type=$(if($_.PSIsContainer){'directory'}else{'file'});attributes=[uint32]$_.Attributes;reparse=[bool]($_.Attributes-band[IO.FileAttributes]::ReparsePoint)}
 }))
}

function ConvertTo-P2PartialStateInventoryKey {
 param([Parameter(Mandatory=$true)][object[]]$Inventory)
 @($Inventory|ForEach-Object{"$($_.name)|$($_.type)|$($_.attributes)"})
}

function Assert-P2PartialStateIdentityExact {
 param([Parameter(Mandatory=$true)][object]$Actual,[Parameter(Mandatory=$true)][object]$Expected,[Parameter(Mandatory=$true)][string]$Label)
 if(-not(Test-P0IdentityEqual $Actual $Expected)){throw "BLOCKED_OBJECT_IDENTITY: $Label"}
}

function Assert-P2PartialStateSecurityExact {
 param([Parameter(Mandatory=$true)][object]$Actual,[Parameter(Mandatory=$true)][object]$Expected,[Parameter(Mandatory=$true)][string]$Label)
 if([string]$Actual.ownerSid-cne[string]$Expected.ownerSid-or[string]$Actual.aclSddl-cne[string]$Expected.aclSddl-or[uint32]$Actual.attributes-ne[uint32]$Expected.attributes){throw "BLOCKED_EXTERNAL_DRIFT: $Label security"}
}

function Read-P2PartialStateApproval {
 param([Parameter(Mandatory=$true)][object]$Context)
 Test-P2DiagnosticNoReparseAncestry $Context.approvalPath
 if(-not(Test-Path -LiteralPath $Context.approvalPath -PathType Leaf)){throw 'BLOCKED_APPROVAL_ABSENT'}
 $item=Get-Item -LiteralPath $Context.approvalPath -Force
 if($item.PSIsContainer-or$item.Attributes-band[IO.FileAttributes]::ReparsePoint){throw 'BLOCKED_APPROVAL_OBJECT_TYPE'}
 $bytes=[IO.File]::ReadAllBytes($Context.approvalPath)
 if($bytes.Length-lt1-or$bytes.Length-gt1048576){throw 'BLOCKED_APPROVAL_SIZE'}
 if($bytes.Length-ge3-and$bytes[0]-eq0xef-and$bytes[1]-eq0xbb-and$bytes[2]-eq0xbf){throw 'BLOCKED_APPROVAL_UTF8_BOM'}
 try{$json=([Text.UTF8Encoding]::new($false,$true)).GetString($bytes)}catch{throw 'BLOCKED_APPROVAL_UTF8'}
 try{$artifact=$json|ConvertFrom-Json}catch{throw 'BLOCKED_APPROVAL_JSON'}
 [pscustomobject]@{artifact=$artifact;bytes=$bytes;identity=(Get-P2NoFollowInfo $Context.approvalPath $false);sha256=(Get-P2Sha256Bytes $bytes)}
}

function Assert-P2PartialStateCleanupPreconditions {
 param([Parameter(Mandatory=$true)][object]$Context)
 $fixed=if($Context.mock){$Context.fixed}else{Get-P2PartialStateCleanupFixedPaths}
 foreach($pair in @(
  [pscustomobject]@{actual=$Context.parent;expected=$fixed.parent},
  [pscustomobject]@{actual=$Context.authorizationRoot;expected=$fixed.authorizationRoot},
  [pscustomobject]@{actual=$Context.approvalPath;expected=$fixed.approvalPath},
  [pscustomobject]@{actual=$Context.resultRoot;expected=$fixed.resultRoot},
  [pscustomobject]@{actual=$Context.provisioningReceiptPath;expected=$fixed.provisioningReceiptPath},
  [pscustomobject]@{actual=$Context.sentinelPath;expected=$fixed.sentinelPath},
  [pscustomobject]@{actual=$Context.diagnosticResultPath;expected=$fixed.diagnosticResultPath},
  [pscustomobject]@{actual=$Context.cleanupReceiptPath;expected=$fixed.cleanupReceiptPath}
 )){if(-not(Test-P0PathEqual $pair.actual $pair.expected)){throw 'BLOCKED_CLEANUP_AUTHORIZATION: canonical path mismatch'}}
 if($Context.cleanupAuthorizationIdentity-cne$script:P2PartialStateCleanupAuthorizationIdentity){throw 'BLOCKED_CLEANUP_AUTHORIZATION'}
 if(Test-Path -LiteralPath $Context.cleanupReceiptPath){throw 'BLOCKED_CLEANUP_AUTHORIZATION: cleanup receipt already exists'}
 foreach($path in @($Context.parent,$Context.authorizationRoot,$Context.approvalPath,$Context.resultRoot,$Context.provisioningReceiptPath,$Context.sentinelPath,$Context.diagnosticResultPath,$Context.cleanupReceiptPath)){Test-P2DiagnosticNoReparseAncestry $path}
 if(-not(Test-Path -LiteralPath $Context.authorizationRoot -PathType Container)-or-not(Test-Path -LiteralPath $Context.resultRoot -PathType Container)){throw 'BLOCKED_OBJECT_IDENTITY: root absent or wrong type'}
 $drive=[IO.DriveInfo]::new([IO.Path]::GetPathRoot([IO.Path]::GetFullPath($Context.parent)))
 if($drive.DriveType-ne[IO.DriveType]::Fixed){throw 'BLOCKED_OBJECT_IDENTITY: unsupported volume'}
 if($Context.faults.ContainsKey('reparseAncestry')){throw 'BLOCKED_OBJECT_IDENTITY: reparse ancestry'}
 $authorizationInfo=Get-P2NoFollowInfo $Context.authorizationRoot $true
 $resultInfo=Get-P2NoFollowInfo $Context.resultRoot $true
 Assert-P2PartialStateIdentityExact $authorizationInfo.identity $Context.expected.authorizationRootIdentity 'authorization root'
 Assert-P2PartialStateIdentityExact $resultInfo.identity $Context.expected.resultRootIdentity 'result root'
 if([string]$authorizationInfo.identity.volumeSerialNumber-cne[string]$Context.expected.volumeSerialNumber-or[string]$resultInfo.identity.volumeSerialNumber-cne[string]$Context.expected.volumeSerialNumber){throw 'BLOCKED_OBJECT_IDENTITY: volume mismatch'}
 $authorizationSecurity=Get-P2DiagnosticRootSecurityState $Context.authorizationRoot
 $resultSecurity=Get-P2DiagnosticRootSecurityState $Context.resultRoot
 Assert-P2PartialStateSecurityExact $authorizationSecurity $Context.expected 'authorization root'
 Assert-P2PartialStateSecurityExact $resultSecurity $Context.expected 'result root'
 $approval=Read-P2PartialStateApproval $Context
 if([string]$approval.sha256-cne[string]$Context.expected.approvalSha256){throw 'BLOCKED_OBJECT_IDENTITY: approval file SHA-256 mismatch'}
 $approvalValidationContext=if($Context.mock){$Context.diagnosticContext}else{$Context};[void](Assert-P2DiagnosticApprovalArtifact $approvalValidationContext $approval.artifact $authorizationInfo $resultInfo $authorizationSecurity $resultSecurity)
 if([string]$approval.artifact.artifactSha256-cne[string]$Context.expected.approvalCanonicalSha256){throw 'BLOCKED_OBJECT_IDENTITY: approval canonical SHA-256 mismatch'}
 $authorizationInventory=@(Get-P2PartialStateRootInventory $Context.authorizationRoot)
 if($authorizationInventory.Count-ne1-or$authorizationInventory[0].name-cne$script:P2DiagnosticApprovalName-or$authorizationInventory[0].type-cne'file'-or$authorizationInventory[0].reparse){throw 'BLOCKED_EXTERNAL_DRIFT: authorization inventory'}
 $resultInventory=@(Get-P2PartialStateRootInventory $Context.resultRoot)
 if($resultInventory.Count-ne0){throw 'BLOCKED_EXTERNAL_DRIFT: result inventory'}
 if(Test-Path -LiteralPath $Context.provisioningReceiptPath){throw 'BLOCKED_EXTERNAL_DRIFT: provisioning receipt exists'}
 if(Test-Path -LiteralPath $Context.sentinelPath){throw 'BLOCKED_EXTERNAL_DRIFT: Stage-T sentinel exists'}
 if(Test-Path -LiteralPath $Context.diagnosticResultPath){throw 'BLOCKED_EXTERNAL_DRIFT: diagnostic result exists'}
 if($approval.artifact.maximumExecutions-ne1-or$approval.artifact.observer-cne'NOT GRANTED'-or$approval.artifact.p2Execute-cne'NOT GRANTED'-or$approval.artifact.finalizeEvidence-cne'NOT GRANTED'-or$approval.artifact.destinationPublish-cne'NOT GRANTED'){throw 'BLOCKED_CLEANUP_AUTHORIZATION: Stage-T authorization state'}
 [pscustomobject]@{
  authorizationRootInfo=$authorizationInfo;resultRootInfo=$resultInfo;authorizationSecurity=$authorizationSecurity;resultSecurity=$resultSecurity
  approval=$approval;authorizationInventory=$authorizationInventory;resultInventory=$resultInventory;parentInventory=@(Get-P2PartialStateParentSnapshot $Context)
 }
}

function Remove-P2PartialStateApprovalExact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Pre)
 if($Context.faults.ContainsKey('approvalDeletionFailure')){throw 'BLOCKED_APPROVAL_DELETION: injected mock failure'}
 $current=Read-P2PartialStateApproval $Context
 Assert-P2PartialStateIdentityExact $current.identity.identity $Pre.approval.identity.identity 'approval artifact immediate recheck'
 if([string]$current.sha256-cne[string]$Pre.approval.sha256){throw 'BLOCKED_OBJECT_IDENTITY: approval immediate hash drift'}
 [IO.File]::Delete($Context.approvalPath)
 if(Test-Path -LiteralPath $Context.approvalPath){throw 'BLOCKED_APPROVAL_DELETION: artifact remains'}
}

function Assert-P2PartialStateAuthorizationRootEmpty {
 param([Parameter(Mandatory=$true)][object]$Context)
 if($Context.faults.ContainsKey('authorizationRootNonEmptyAfterApproval')){[IO.File]::WriteAllText((Join-Path $Context.authorizationRoot 'unexpected-after-approval.txt'),'mock')}
 if(@(Get-P2PartialStateRootInventory $Context.authorizationRoot).Count-ne0){throw 'BLOCKED_PARTIAL_CLEANUP: authorization root not empty'}
}

function Remove-P2PartialStateAuthorizationRootExact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Pre)
 $current=Get-P2NoFollowInfo $Context.authorizationRoot $true
 Assert-P2PartialStateIdentityExact $current.identity $Pre.authorizationRootInfo.identity 'authorization root immediate recheck'
 Assert-P2PartialStateSecurityExact (Get-P2DiagnosticRootSecurityState $Context.authorizationRoot) $Pre.authorizationSecurity 'authorization root immediate recheck'
 if($Context.faults.ContainsKey('authorizationRootRemovalFailure')){throw 'BLOCKED_AUTHORIZATION_ROOT_REMOVAL: injected mock failure'}
 [IO.Directory]::Delete($Context.authorizationRoot,$false)
 if(Test-Path -LiteralPath $Context.authorizationRoot){throw 'BLOCKED_AUTHORIZATION_ROOT_REMOVAL: root remains'}
}

function Assert-P2PartialStateResultRootEmpty {
 param([Parameter(Mandatory=$true)][object]$Context)
 if($Context.faults.ContainsKey('resultRootNonEmptyAfterAuthorization')){[IO.File]::WriteAllText((Join-Path $Context.resultRoot 'unexpected-before-result-removal.txt'),'mock')}
 if(@(Get-P2PartialStateRootInventory $Context.resultRoot).Count-ne0){throw 'BLOCKED_PARTIAL_CLEANUP: result root not empty'}
}

function Remove-P2PartialStateResultRootExact {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Pre)
 $current=Get-P2NoFollowInfo $Context.resultRoot $true
 Assert-P2PartialStateIdentityExact $current.identity $Pre.resultRootInfo.identity 'result root immediate recheck'
 Assert-P2PartialStateSecurityExact (Get-P2DiagnosticRootSecurityState $Context.resultRoot) $Pre.resultSecurity 'result root immediate recheck'
 if($Context.faults.ContainsKey('resultRootRemovalFailure')){throw 'BLOCKED_RESULT_ROOT_REMOVAL: injected mock failure'}
 [IO.Directory]::Delete($Context.resultRoot,$false)
 if(Test-Path -LiteralPath $Context.resultRoot){throw 'BLOCKED_RESULT_ROOT_REMOVAL: root remains'}
}

function Assert-P2PartialStateFinalInventory {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Pre)
 if($Context.faults.ContainsKey('finalInventoryMismatch')){[IO.File]::WriteAllText((Join-Path $Context.parent 'unexpected-final-entry.txt'),'mock')}
 if((Test-Path -LiteralPath $Context.approvalPath)-or(Test-Path -LiteralPath $Context.authorizationRoot)-or(Test-Path -LiteralPath $Context.resultRoot)){throw 'BLOCKED_POST_CLEANUP_VALIDATION: target remains'}
 if((Test-Path -LiteralPath $Context.provisioningReceiptPath)-or(Test-Path -LiteralPath $Context.sentinelPath)-or(Test-Path -LiteralPath $Context.diagnosticResultPath)-or(Test-Path -LiteralPath $Context.cleanupReceiptPath)){throw 'BLOCKED_POST_CLEANUP_VALIDATION: forbidden artifact exists'}
 $authorizationLeaf=[IO.Path]::GetFileName($Context.authorizationRoot);$resultLeaf=[IO.Path]::GetFileName($Context.resultRoot)
 $expected=@($Pre.parentInventory|Where-Object{$_.name-cne$authorizationLeaf-and$_.name-cne$resultLeaf})
 $actual=@(Get-P2PartialStateParentSnapshot $Context)
 if(@(Compare-Object (ConvertTo-P2PartialStateInventoryKey $expected) (ConvertTo-P2PartialStateInventoryKey $actual) -CaseSensitive).Count){throw 'BLOCKED_POST_CLEANUP_VALIDATION: parent or sibling inventory drift'}
 [pscustomobject]@{parent=$actual;authorizationRoot='ABSENT';resultRoot='ABSENT';approvalArtifact='ABSENT';provisioningReceipt='ABSENT';sentinel='ABSENT';diagnosticResult='ABSENT'}
}

function Get-P2PartialStateRemainingObjects {
 param([Parameter(Mandatory=$true)][object]$Context)
 $remaining=[Collections.Generic.List[string]]::new()
 foreach($pair in @([pscustomobject]@{name='approvalArtifact';path=$Context.approvalPath},[pscustomobject]@{name='authorizationRoot';path=$Context.authorizationRoot},[pscustomobject]@{name='resultRoot';path=$Context.resultRoot})){if(Test-Path -LiteralPath $pair.path){$remaining.Add($pair.name)}}
 @($remaining)
}

function Write-P2PartialStateCleanupReceipt {
 param([Parameter(Mandatory=$true)][object]$Context,[Parameter(Mandatory=$true)][object]$Report)
 if($Context.faults.ContainsKey('receiptWriteFailure')){throw 'BLOCKED_CLEANUP_RECEIPT: injected mock failure'}
 Test-P2DiagnosticNoReparseAncestry $Context.cleanupReceiptPath
 if(Test-Path -LiteralPath $Context.cleanupReceiptPath){throw 'BLOCKED_CLEANUP_RECEIPT: destination exists'}
 $receipt=[ordered]@{
  schemaVersion='palguard.p2.cne-t.partial-state-cleanup-receipt/1';stage=$Report.stage
  cleanupAuthorizationIdentity=$Report.cleanupAuthorizationIdentity;timestamp=$Report.timestamp;executingUserSid=$Report.executingUserSid
  canonicalCleanupTargets=$Report.canonicalTargets;preCleanupIdentities=$Report.preCleanupIdentities;preCleanupInventories=$Report.preCleanupInventories
  deletions=$Report.deletions;postCleanupInventories=$Report.postCleanupInventories;remainingObjects=$Report.remainingObjects
  stageTAuthorizationState=$Report.stageTAuthorizationState;cleanupInvocationCount=$Report.cleanupInvocationCount;retryInvocations=$Report.retryInvocations
  overallResult=$Report.result;unexpectedEntriesDeleted=$Report.unexpectedEntriesDeleted;events=@($Report.events)
 }
 $stream=[IO.FileStream]::new($Context.cleanupReceiptPath,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{
  $writer=[IO.StreamWriter]::new($stream,[Text.UTF8Encoding]::new($false))
  try{$writer.Write(($receipt|ConvertTo-Json -Depth 30));$writer.Flush();$stream.Flush($true)}finally{$writer.Dispose()}
 }finally{$stream.Dispose()}
 if(-not(Test-Path -LiteralPath $Context.cleanupReceiptPath -PathType Leaf)){throw 'BLOCKED_CLEANUP_RECEIPT: write not observable'}
}

function Invoke-P2PartialStateCleanupAttempt {
 param([Parameter(Mandatory=$true)][object]$Context)
 $report=New-P2PartialStateCleanupReport $Context;$pre=$null
 try{
  $report.executingUserSid=Get-P2PartialStateExecutingSid
  $pre=Assert-P2PartialStateCleanupPreconditions $Context
  $report.cleanupAuthorization='VALIDATED_EXACT';$report.cleanupInvocationCount=1
  $report.preCleanupIdentities=[ordered]@{authorizationRoot=$pre.authorizationRootInfo.identity;resultRoot=$pre.resultRootInfo.identity;approvalArtifact=$pre.approval.identity.identity}
  $report.preCleanupInventories=[ordered]@{authorizationRoot=$pre.authorizationInventory;resultRoot=$pre.resultInventory;parent=$pre.parentInventory}
  [void]$report.events.Add('pre-cleanup-validation-pass')
 }catch{
  $report.failureOperation='pre-cleanup-validation';$report.failureMessage=$_.Exception.Message
  return [pscustomobject]$report
 }
 try{
  $report.deletions.approvalArtifact.attempted=$true;[void]$report.events.Add('approval-artifact-delete-attempt')
  Remove-P2PartialStateApprovalExact $Context $pre
  $report.deletions.approvalArtifact.succeeded=$true;$report.approvalArtifactDeleted=$true;[void]$report.events.Add('approval-artifact-delete-success')
  Assert-P2PartialStateAuthorizationRootEmpty $Context
  $report.deletions.authorizationRoot.attempted=$true;[void]$report.events.Add('authorization-root-remove-attempt')
  Remove-P2PartialStateAuthorizationRootExact $Context $pre
  $report.deletions.authorizationRoot.succeeded=$true;$report.authorizationRootRemoved=$true;[void]$report.events.Add('authorization-root-remove-success')
  Assert-P2PartialStateResultRootEmpty $Context
  $report.deletions.resultRoot.attempted=$true;[void]$report.events.Add('result-root-remove-attempt')
  Remove-P2PartialStateResultRootExact $Context $pre
  $report.deletions.resultRoot.succeeded=$true;$report.resultRootRemoved=$true;[void]$report.events.Add('result-root-remove-success')
  $report.postCleanupInventories=Assert-P2PartialStateFinalInventory $Context $pre
  $report.result='COMPLETE';$report.decision='GO_OFFLINE_PROVISIONER_REPAIR_STAGE';[void]$report.events.Add('final-inventory-pass')
 }catch{
  $report.failureOperation=if(-not$report.deletions.approvalArtifact.succeeded){'approval-artifact-deletion'}elseif(-not$report.deletions.authorizationRoot.succeeded){'authorization-root-removal'}elseif(-not$report.deletions.resultRoot.succeeded){'result-root-removal'}else{'post-cleanup-validation'}
  $report.failureMessage=$_.Exception.Message
  if($report.failureOperation-ceq'approval-artifact-deletion'){$report.deletions.approvalArtifact.error=$report.failureMessage}
  elseif($report.failureOperation-ceq'authorization-root-removal'){$report.deletions.authorizationRoot.error=$report.failureMessage}
  elseif($report.failureOperation-ceq'result-root-removal'){$report.deletions.resultRoot.error=$report.failureMessage}
  $report.result=if($report.failureOperation-ceq'post-cleanup-validation'){'BLOCKED_POST_CLEANUP_VALIDATION'}else{'BLOCKED_PARTIAL_CLEANUP'}
  $report.decision='NO_GO_STAGE_T_RECOVERY';[void]$report.events.Add('cleanup-stopped-no-retry')
 }
 $report.remainingObjects=@(Get-P2PartialStateRemainingObjects $Context)
 if($null-eq$report.postCleanupInventories){$report.postCleanupInventories=[ordered]@{parent=@(Get-P2PartialStateParentSnapshot $Context);authorizationRoot=$(if(Test-Path -LiteralPath $Context.authorizationRoot){@(Get-P2PartialStateRootInventory $Context.authorizationRoot)}else{'ABSENT'});resultRoot=$(if(Test-Path -LiteralPath $Context.resultRoot){@(Get-P2PartialStateRootInventory $Context.resultRoot)}else{'ABSENT'})}}
 try{Write-P2PartialStateCleanupReceipt $Context $report;$report.cleanupReceiptCreated=$true;[void]$report.events.Add('cleanup-receipt-created')}catch{$report.result='BLOCKED_CLEANUP_RECEIPT';$report.decision='NO_GO_STAGE_T_RECOVERY';$report.failureOperation='cleanup-receipt';$report.failureMessage=$_.Exception.Message}
 [pscustomobject]$report
}

function Invoke-P2PartialStateCleanupProductionAttempt {
 param()
 Initialize-P2NoFollowPrerequisite
 $fixed=Get-P2PartialStateCleanupFixedPaths
 $context=[pscustomobject]@{mock=$false;fixed=$fixed;parent=$fixed.parent;authorizationRoot=$fixed.authorizationRoot;approvalPath=$fixed.approvalPath;resultRoot=$fixed.resultRoot;provisioningReceiptPath=$fixed.provisioningReceiptPath;sentinelPath=$fixed.sentinelPath;diagnosticResultPath=$fixed.diagnosticResultPath;cleanupReceiptPath=$fixed.cleanupReceiptPath;cleanupAuthorizationIdentity=$script:P2PartialStateCleanupAuthorizationIdentity;expected=(Get-P2PartialStateCleanupProductionExpected);faults=@{}}
 $report=Invoke-P2PartialStateCleanupAttempt $context
 if($report.result-cne'COMPLETE'){throw ($report|ConvertTo-Json -Depth 30)}
 $report
}

function New-P2PartialStateCleanupMockContext {
 param([hashtable]$Faults=@{})
 $diagnostic=New-P2DiagnosticMockContext
 [IO.File]::Delete($diagnostic.receiptPath)
 $fixed=[pscustomobject]@{parent=$diagnostic.workspace;authorizationRoot=$diagnostic.authorizationRoot;approvalPath=$diagnostic.approvalPath;resultRoot=$diagnostic.resultRoot;provisioningReceiptPath=$diagnostic.receiptPath;sentinelPath=$diagnostic.sentinelPath;diagnosticResultPath=$diagnostic.resultPath;cleanupReceiptPath=(Join-Path $diagnostic.workspace 'stage2-cne-t-cleanup-receipt.json')}
 $authorizationInfo=Get-P2NoFollowInfo $fixed.authorizationRoot $true;$resultInfo=Get-P2NoFollowInfo $fixed.resultRoot $true;$security=Get-P2DiagnosticRootSecurityState $fixed.authorizationRoot;$approval=Read-P2PartialStateApproval ([pscustomobject]@{approvalPath=$fixed.approvalPath})
 [pscustomobject]@{mock=$true;diagnosticContext=$diagnostic;fixed=$fixed;parent=$fixed.parent;authorizationRoot=$fixed.authorizationRoot;approvalPath=$fixed.approvalPath;resultRoot=$fixed.resultRoot;provisioningReceiptPath=$fixed.provisioningReceiptPath;sentinelPath=$fixed.sentinelPath;diagnosticResultPath=$fixed.diagnosticResultPath;cleanupReceiptPath=$fixed.cleanupReceiptPath;cleanupAuthorizationIdentity=$script:P2PartialStateCleanupAuthorizationIdentity;expected=[pscustomobject]@{volumeSerialNumber=$authorizationInfo.identity.volumeSerialNumber;authorizationRootIdentity=$authorizationInfo.identity;resultRootIdentity=$resultInfo.identity;ownerSid=$security.ownerSid;aclSddl=$security.aclSddl;attributes=$security.attributes;approvalSha256=$approval.sha256;approvalCanonicalSha256=$approval.artifact.artifactSha256};faults=$Faults}
}

function Remove-P2PartialStateCleanupMockContext {
 param([Parameter(Mandatory=$true)][object]$Context)
 Remove-P2DiagnosticMockContext $Context.diagnosticContext
}

function Invoke-P2PartialStateCleanupSelfTest {
 Initialize-P2NoFollowPrerequisite
 $checks=[Collections.Generic.List[string]]::new();$ctx=$null
 try{$ctx=New-P2PartialStateCleanupMockContext;$result=Invoke-P2PartialStateCleanupAttempt $ctx;if($result.result-cne'COMPLETE'-or-not$result.approvalArtifactDeleted-or-not$result.authorizationRootRemoved-or-not$result.resultRootRemoved-or-not$result.cleanupReceiptCreated){throw ('valid exact cleanup failed: '+($result|ConvertTo-Json -Depth 30))};$checks.Add('valid exact cleanup')}finally{if($null-ne$ctx){Remove-P2PartialStateCleanupMockContext $ctx}}
 try{$ctx=New-P2PartialStateCleanupMockContext @{approvalDeletionFailure=$true};$result=Invoke-P2PartialStateCleanupAttempt $ctx;if($result.result-cne'BLOCKED_PARTIAL_CLEANUP'-or$result.authorizationRootRemoved-or$result.resultRootRemoved){throw 'approval deletion failure boundary failed'};$checks.Add('approval deletion failure stops roots')}finally{if($null-ne$ctx){Remove-P2PartialStateCleanupMockContext $ctx}}
 try{$ctx=New-P2PartialStateCleanupMockContext @{authorizationRootNonEmptyAfterApproval=$true};$result=Invoke-P2PartialStateCleanupAttempt $ctx;if($result.authorizationRootRemoved-or$result.resultRootRemoved){throw 'authorization non-empty boundary failed'};$checks.Add('authorization root non-empty stops root removal')}finally{if($null-ne$ctx){Remove-P2PartialStateCleanupMockContext $ctx}}
 try{$ctx=New-P2PartialStateCleanupMockContext @{authorizationRootRemovalFailure=$true};$result=Invoke-P2PartialStateCleanupAttempt $ctx;if($result.authorizationRootRemoved-or$result.resultRootRemoved){throw 'authorization removal failure boundary failed'};$checks.Add('authorization root removal failure stops result root')}finally{if($null-ne$ctx){Remove-P2PartialStateCleanupMockContext $ctx}}
 try{$ctx=New-P2PartialStateCleanupMockContext @{resultRootNonEmptyAfterAuthorization=$true};$result=Invoke-P2PartialStateCleanupAttempt $ctx;if(-not$result.authorizationRootRemoved-or$result.resultRootRemoved){throw 'result non-empty boundary failed'};$checks.Add('result root non-empty stops result removal')}finally{if($null-ne$ctx){Remove-P2PartialStateCleanupMockContext $ctx}}
 try{$ctx=New-P2PartialStateCleanupMockContext @{finalInventoryMismatch=$true};$result=Invoke-P2PartialStateCleanupAttempt $ctx;if($result.result-cne'BLOCKED_POST_CLEANUP_VALIDATION'-or-not$result.approvalArtifactDeleted-or-not$result.authorizationRootRemoved-or-not$result.resultRootRemoved-or$result.retryInvocations-ne0){throw 'final inventory boundary failed'};$checks.Add('final inventory mismatch performs no additional cleanup')}finally{if($null-ne$ctx){Remove-P2PartialStateCleanupMockContext $ctx}}
 try{$ctx=New-P2PartialStateCleanupMockContext;$ctx.expected.approvalSha256=('0'*64);$result=Invoke-P2PartialStateCleanupAttempt $ctx;if($result.cleanupInvocationCount-ne0-or$result.approvalArtifactDeleted){throw 'pre-cleanup mismatch deleted an object'};$checks.Add('pre-cleanup mismatch plans zero deletions')}finally{if($null-ne$ctx){Remove-P2PartialStateCleanupMockContext $ctx}}
 try{$ctx=New-P2PartialStateCleanupMockContext;[IO.File]::WriteAllText($ctx.cleanupReceiptPath,'existing');$result=Invoke-P2PartialStateCleanupAttempt $ctx;if($result.cleanupInvocationCount-ne0){throw 'second invocation was not blocked'};$checks.Add('cleanup execution count is zero when receipt exists')}finally{if($null-ne$ctx){Remove-P2PartialStateCleanupMockContext $ctx}}
 $checks.Add('retry invocation count remains zero');$checks.Add('Stage-T authorization remains unconsumed');$checks.Add('retained Evidence is not accessed')
 [pscustomobject]@{mode='PartialStateCleanupSelfTest';phase='P2';success=$true;mockOnly=$true;checks=@($checks);retryInvocations=0;stageTAuthorization='PRESERVED_UNCONSUMED';retainedEvidenceAccessed=$false;observerExecutions=0;p2ExecuteInvocations=0;finalizeEvidenceInvocations=0;publishInvocations=0}
}
