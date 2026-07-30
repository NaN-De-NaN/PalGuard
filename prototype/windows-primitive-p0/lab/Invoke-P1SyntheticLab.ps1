[CmdletBinding()]
param()

$script:P1ControllerVersion = 'palguard.p1.synthetic-lab-controller/1'
$script:P1MarkerSchemaVersion = 'palguard.p1.controller-ownership/1'
$script:P1BoundaryId = 'PALGUARD-P1-LAB-V1'
$script:P1ApprovalTokenValue = 'PALGUARD-P1-RUNTIME-APPROVED'
$script:P1LabParent = 'C:\PalGuard-Lab\stage2-cne-p1'
$script:P1ParentMarkerName = '.palguard-p1-lab-owner.json'
$script:P1RunMarkerName = '.palguard-p1-run-owner.json'
$script:P1ManifestSchemaPath = Join-Path $script:RepositoryRoot 'prototype\windows-primitive-p0\schemas\run-manifest-p1.schema.json'
$script:P1EvidenceSchemaPath = Join-Path $script:RepositoryRoot 'prototype\windows-primitive-p0\schemas\evidence-artifacts-p1.schema.json'
$script:P1PythonPath = $null
$script:P1SchemaValidatorCode = "import json,sys;from jsonschema import Draft202012Validator;from referencing import Registry,Resource;s=json.load(open(sys.argv[1],encoding='utf-8'));m=json.load(open(sys.argv[4],encoding='utf-8'));Draft202012Validator.check_schema(s);mr=Resource.from_contents(m);r=Registry().with_resource('palguard.p1.evidence-artifacts/run-manifest-p1.schema.json',mr).with_resource(m[chr(36)+'id'],mr);v=Draft202012Validator(s,registry=r);xs=[json.loads(x) for x in open(sys.argv[2],encoding='utf-8') if x.strip()] if sys.argv[3]=='jsonl' else [json.load(open(sys.argv[2],encoding='utf-8'))];es=[e for x in xs for e in v.iter_errors(x)];print(es[0].message,file=sys.stderr) if es else None;sys.exit(1 if es else 0)"
$script:P1SupportStates = @('SUPPORTED','SUPPORTED_LOCAL_BASELINE','BLOCKED_PRIVILEGE','BLOCKED_SETUP','UNSUPPORTED','UNVERIFIED','FAILED')
$script:P1CaseIds = @('LAB-P1-CONTROL-01','LAB-REPARSE-01','LAB-REPARSE-02','LAB-REPARSE-03','LAB-REPARSE-06','LAB-REPARSE-07','LAB-P1-VOLUME-01')
$script:P1RootEntries = @('ordinary-file.bin','ordinary-dir','target-file.bin','target-dir','file-link','directory-link','junction-link','ancestor-link','normal-parent')
$script:P1ReparseEntries = [ordered]@{
    'file-link' = [pscustomobject]@{ directory=$false; tag=2684354572L }
    'directory-link' = [pscustomobject]@{ directory=$true; tag=2684354572L }
    'junction-link' = [pscustomobject]@{ directory=$true; tag=2684354563L }
    'ancestor-link' = [pscustomobject]@{ directory=$true; tag=2684354572L }
    'normal-parent\final-link' = [pscustomobject]@{ directory=$true; tag=2684354572L }
}

function Assert-P1Authorization {
    param([string]$RequestedMode,[AllowNull()][string]$Token)
    if ($RequestedMode -ceq 'Execute') {
        if ($Token -cne $script:P1ApprovalTokenValue) { throw 'P1 Execute requires the exact P1 runtime approval token.' }
        return
    }
    if (-not [string]::IsNullOrEmpty($Token)) { throw 'ApprovalToken is accepted only with Execute mode.' }
}

function Test-P1Component {
    param([string]$Component)
    if ($Component.Length -lt 1 -or $Component.Length -gt 255 -or $Component -in @('.','..') -or
        $Component -match '[\\/:*?"<>|\x00-\x1f]' -or $Component.EndsWith('.') -or $Component.EndsWith(' ')) { return $false }
    return $Component.Split('.')[0] -cnotmatch '^(?i:con|prn|aux|nul|com[1-9]|lpt[1-9])$'
}

function New-P1OperationResult {
    param([bool]$Attempted,[bool]$Succeeded,[AllowNull()][object]$RawWin32Error)
    [ordered]@{ attempted=$Attempted; succeeded=$Succeeded; rawWin32Error=$RawWin32Error }
}

function New-P1MarkerObject {
    param([string]$Scope,[AllowNull()][string]$RunId,[AllowNull()][object]$RootIdentity,[AllowNull()][object]$EvidenceIdentity,[AllowNull()][object]$ControlIdentity)
    [ordered]@{
        schemaVersion=$script:P1MarkerSchemaVersion; scope=$Scope; boundaryId=$script:P1BoundaryId
        controller=$script:P1ControllerVersion; runId=$RunId; rootIdentity=$RootIdentity
        evidenceIdentity=$EvidenceIdentity; controlIdentity=$ControlIdentity
        createdAt=[DateTimeOffset]::UtcNow.ToString('o')
    }
}

function ConvertFrom-P1MarkerJson {
    param([string]$Json,[string]$ExpectedScope,[AllowNull()][string]$ExpectedRunId)
    $marker = $Json | ConvertFrom-Json
    Assert-P0ExactProperties $marker @('schemaVersion','scope','boundaryId','controller','runId','rootIdentity','evidenceIdentity','controlIdentity','createdAt') 'P1 ownership marker'
    if ($marker.schemaVersion -cne $script:P1MarkerSchemaVersion -or $marker.scope -cne $ExpectedScope -or
        $marker.boundaryId -cne $script:P1BoundaryId -or $marker.controller -cne $script:P1ControllerVersion -or
        $marker.runId -cne $ExpectedRunId) { throw 'P1 ownership marker fixed fields do not match.' }
    if ($ExpectedScope -ceq 'run') {
        Assert-P0IdentityShape $marker.rootIdentity 'P1 marker root identity'
        Assert-P0IdentityShape $marker.evidenceIdentity 'P1 marker evidence identity'
        Assert-P0IdentityShape $marker.controlIdentity 'P1 marker control identity'
    } elseif ($null -ne $marker.rootIdentity -or $null -ne $marker.evidenceIdentity -or $null -ne $marker.controlIdentity) {
        throw 'P1 parent marker contains run identities.'
    }
    $marker
}

function Assert-P1FixedBoundary {
    if (-not (Test-P0PathEqual $script:P1LabParent 'C:\PalGuard-Lab\stage2-cne-p1')) { throw 'P1 fixed lab parent changed.' }
    if ((Test-P0PathContained $script:LabParent $script:P1LabParent -AllowParent) -or
        (Test-P0PathContained $script:P1LabParent $script:LabParent -AllowParent)) { throw 'P0 and P1 lab boundaries overlap.' }
}

function Initialize-P1Native {
    if ('PalGuard.P1.Native' -as [type]) { return }
    Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
namespace PalGuard.P1 {
 public static class Native {
  [StructLayout(LayoutKind.Sequential)] private struct FILE_ID_128 { [MarshalAs(UnmanagedType.ByValArray,SizeConst=16)] public byte[] Identifier; }
  [StructLayout(LayoutKind.Sequential)] private struct FILE_ID_INFO { public ulong VolumeSerialNumber; public FILE_ID_128 FileId; }
  [StructLayout(LayoutKind.Sequential)] private struct FILE_ATTRIBUTE_TAG_INFO { public uint FileAttributes; public uint ReparseTag; }
  [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] private static extern IntPtr CreateFileW(string n,uint a,uint s,IntPtr x,uint d,uint f,IntPtr t);
  [DllImport("kernel32.dll",SetLastError=true)][return:MarshalAs(UnmanagedType.Bool)] private static extern bool GetFileInformationByHandleEx(IntPtr h,int c,IntPtr p,uint z);
  [DllImport("kernel32.dll",SetLastError=true)][return:MarshalAs(UnmanagedType.Bool)] private static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)][return:MarshalAs(UnmanagedType.Bool)] private static extern bool CreateSymbolicLinkW(string l,string t,uint f);
  [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)][return:MarshalAs(UnmanagedType.Bool)] private static extern bool DeleteFileW(string p);
  [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)][return:MarshalAs(UnmanagedType.Bool)] private static extern bool RemoveDirectoryW(string p);
  [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)][return:MarshalAs(UnmanagedType.Bool)] private static extern bool MoveFileExW(string a,string b,uint f);
  public static string[] QueryNoFollow(string path,bool dir) {
   IntPtr bad=new IntPtr(-1); uint flags=0x00200000U|(dir?0x02000000U:0U);
   IntPtr h=CreateFileW(path,0x80U,7U,IntPtr.Zero,3U,flags,IntPtr.Zero);
   if(h==bad) throw new Win32Exception(Marshal.GetLastWin32Error(),"No-follow open failed.");
   try { int tz=Marshal.SizeOf(typeof(FILE_ATTRIBUTE_TAG_INFO)), iz=Marshal.SizeOf(typeof(FILE_ID_INFO)); IntPtr tp=Marshal.AllocHGlobal(tz), ip=Marshal.AllocHGlobal(iz);
    try { if(!GetFileInformationByHandleEx(h,9,tp,(uint)tz)) throw new Win32Exception(Marshal.GetLastWin32Error(),"Tag query failed.");
     if(!GetFileInformationByHandleEx(h,18,ip,(uint)iz)) throw new Win32Exception(Marshal.GetLastWin32Error(),"ID query failed.");
     FILE_ATTRIBUTE_TAG_INFO tag=(FILE_ATTRIBUTE_TAG_INFO)Marshal.PtrToStructure(tp,typeof(FILE_ATTRIBUTE_TAG_INFO));
     FILE_ID_INFO id=(FILE_ID_INFO)Marshal.PtrToStructure(ip,typeof(FILE_ID_INFO));
     return new string[]{id.VolumeSerialNumber.ToString("x16"),BitConverter.ToString(id.FileId.Identifier).Replace("-","").ToLowerInvariant(),tag.FileAttributes.ToString(),tag.ReparseTag.ToString()};
    } finally { Marshal.FreeHGlobal(tp); Marshal.FreeHGlobal(ip); }
   } finally { if(!CloseHandle(h)) throw new Win32Exception(Marshal.GetLastWin32Error(),"CloseHandle failed."); }
  }
  public static int CreateLink(string l,string t,bool d){ return CreateSymbolicLinkW(l,t,2U|(d?1U:0U))?0:Marshal.GetLastWin32Error(); }
  public static int DeleteNode(string p,bool d){ return (d?RemoveDirectoryW(p):DeleteFileW(p))?0:Marshal.GetLastWin32Error(); }
  public static int Replace(string a,string b){ return MoveFileExW(a,b,9U)?0:Marshal.GetLastWin32Error(); }
 }
}
'@
}

function Get-P1NoFollowInfo {
    param([string]$LiteralPath,[bool]$Directory)
    $v=[PalGuard.P1.Native]::QueryNoFollow($LiteralPath,$Directory)
    $id=[pscustomobject]@{ volumeSerialNumber=$v[0]; fileId128=$v[1] }
    Assert-P0IdentityShape $id "P1 identity for $LiteralPath"
    [pscustomobject]@{
        identity=$id; fileAttributes=[uint32]$v[2]; reparseTag=[uint32]$v[3]
        isReparsePoint=(([uint32]$v[2] -band [uint32][IO.FileAttributes]::ReparsePoint) -ne 0)
        isDirectory=(([uint32]$v[2] -band [uint32][IO.FileAttributes]::Directory) -ne 0)
    }
}

function New-P1ManifestCase {
    param([string]$CaseId,[string[]]$Components,[string]$ObjectKind,[string]$ReparseKind,[uint32]$Tag,
        [AllowNull()][object]$NodeIdentity,[AllowNull()][object]$TargetIdentity,[string]$Profile,[string]$Disposition)
    [ordered]@{
        caseId=$CaseId
        evidenceIds=@($(if($CaseId -ceq 'LAB-P1-VOLUME-01'){'WIN-VOLUME-01'}else{'WIN-REPARSE-01'}))
        phase='P1'; components=@($Components); expectedObjectKind=$ObjectKind; expectedReparseKind=$ReparseKind
        expectedReparseTag=[long]$Tag; expectedNodeIdentity=$NodeIdentity; expectedTargetIdentity=$TargetIdentity
        requestedOperationProfileId=$Profile; expectedSupportDisposition=$Disposition
    }
}

function New-P1ManifestObject {
    param([string]$RunId,[object]$RootIdentity,[object]$EvidenceIdentity,[hashtable]$NodeIdentities,
        [object]$TargetFileIdentity,[object]$TargetDirectoryIdentity,[hashtable]$SetupStates)
    $root=Join-Path $script:P1LabParent "runs\$RunId\root"
    $evidence=Join-Path $script:P1LabParent "runs\$RunId\evidence"
    [ordered]@{
        schemaVersion='palguard.p1.run-manifest/1'; runId=$RunId; createdAt=[DateTimeOffset]::UtcNow.ToString('o')
        controllerBuildId=$script:P1ControllerVersion; environmentTupleId='windows-x64-release-v145-sdk-10.0.26100.0'
        labBoundaryId=$script:P1BoundaryId; labRoot=$root; labRootRef="runs\$RunId\root"
        labRootRelativeComponents=@('runs',$RunId,'root'); expectedRootType='directory'
        expectedRootIdentity=$RootIdentity; expectedEvidenceSinkIdentity=$EvidenceIdentity
        cases=@(
            (New-P1ManifestCase 'LAB-P1-CONTROL-01' @('ordinary-file.bin','ordinary-dir') 'control' 'ordinary' 0 $null $null 'P1_CONTROL_V1' 'SUPPORTED'),
            (New-P1ManifestCase 'LAB-REPARSE-01' @('file-link') 'file' 'file-symlink' 2684354572L $NodeIdentities['file-link'] $TargetFileIdentity 'P1_REPARSE_NODE_V1' $SetupStates['file-link']),
            (New-P1ManifestCase 'LAB-REPARSE-02' @('directory-link') 'directory' 'directory-symlink' 2684354572L $NodeIdentities['directory-link'] $TargetDirectoryIdentity 'P1_REPARSE_NODE_V1' $SetupStates['directory-link']),
            (New-P1ManifestCase 'LAB-REPARSE-03' @('junction-link') 'directory' 'junction' 2684354563L $NodeIdentities['junction-link'] $TargetDirectoryIdentity 'P1_REPARSE_NODE_V1' $SetupStates['junction-link']),
            (New-P1ManifestCase 'LAB-REPARSE-06' @('ancestor-link','target-sentinel.bin') 'directory' 'ancestor-reparse' 2684354572L $NodeIdentities['ancestor-link'] $TargetDirectoryIdentity 'P1_REPARSE_ANCESTOR_V1' $SetupStates['ancestor-link']),
            (New-P1ManifestCase 'LAB-REPARSE-07' @('normal-parent','final-link') 'directory' 'final-reparse' 2684354572L $NodeIdentities['normal-parent\final-link'] $TargetDirectoryIdentity 'P1_REPARSE_FINAL_V1' $SetupStates['normal-parent\final-link']),
            (New-P1ManifestCase 'LAB-P1-VOLUME-01' @() 'volume' 'local-volume' 0 $null $null 'P1_LOCAL_VOLUME_V1' 'SUPPORTED_LOCAL_BASELINE')
        )
        artifactSinkRef=$evidence
        ownership=[ordered]@{ controller=$script:P1ControllerVersion; observer='palguard.p1.observer/1'; destructiveOperations=$false }
        limits=[ordered]@{ maxManifestBytes=1048576L; maxArtifactBytes=8388608L; maxRunBytes=67108864L; maxCases=7L; maxChildComponentBytes=255L; maxComponents=2L; maxReparseBytes=16384L }
    }
}

function Assert-P1ManifestObject {
    param([object]$Manifest,[string]$RunId)
    Assert-P0ExactProperties $Manifest @('schemaVersion','runId','createdAt','controllerBuildId','environmentTupleId','labBoundaryId','labRoot','labRootRef','labRootRelativeComponents','expectedRootType','expectedRootIdentity','expectedEvidenceSinkIdentity','cases','artifactSinkRef','ownership','limits') 'P1 manifest'
    if($Manifest.schemaVersion-cne'palguard.p1.run-manifest/1'-or$Manifest.runId-cne$RunId-or$Manifest.labBoundaryId-cne$script:P1BoundaryId-or
        $Manifest.labRoot-cne(Join-Path $script:P1LabParent "runs\$RunId\root")-or$Manifest.artifactSinkRef-cne(Join-Path $script:P1LabParent "runs\$RunId\evidence")-or@($Manifest.cases).Count-ne7){throw 'P1 manifest fixed fields mismatch.'}
    Assert-P0IdentityShape $Manifest.expectedRootIdentity 'P1 manifest root identity';Assert-P0IdentityShape $Manifest.expectedEvidenceSinkIdentity 'P1 manifest evidence identity'
    $ids=@();foreach($case in @($Manifest.cases)){
        Assert-P0ExactProperties $case @('caseId','evidenceIds','phase','components','expectedObjectKind','expectedReparseKind','expectedReparseTag','expectedNodeIdentity','expectedTargetIdentity','requestedOperationProfileId','expectedSupportDisposition') 'P1 manifest case'
        if($script:P1CaseIds-cnotcontains[string]$case.caseId-or$case.phase-cne'P1'-or$script:P1SupportStates-cnotcontains[string]$case.expectedSupportDisposition){throw 'P1 manifest case fixed fields mismatch.'}
        foreach($component in @($case.components)){if(-not(Test-P1Component([string]$component))){throw 'P1 manifest contains unsafe component.'}}
        if($case.caseId-ne'LAB-P1-CONTROL-01'-and$case.caseId-ne'LAB-P1-VOLUME-01'){
            Assert-P0IdentityShape $case.expectedTargetIdentity 'P1 manifest target identity'
            if($case.expectedSupportDisposition-ceq'SUPPORTED'){Assert-P0IdentityShape $case.expectedNodeIdentity 'P1 manifest node identity'}
            elseif($case.expectedSupportDisposition-in@('BLOCKED_PRIVILEGE','BLOCKED_SETUP')){if($null-ne$case.expectedNodeIdentity){throw 'Blocked P1 case has a node identity.'}}
            else{throw 'P1 setup disposition is invalid.'}
        }
        $ids+=[string]$case.caseId
    }
    if(@($ids|Select-Object -Unique).Count-ne7-or@(Compare-Object $script:P1CaseIds $ids).Count){throw 'P1 manifest case inventory mismatch.'}
    Assert-P0ExactProperties $Manifest.limits @('maxManifestBytes','maxArtifactBytes','maxRunBytes','maxCases','maxChildComponentBytes','maxComponents','maxReparseBytes') 'P1 manifest limits'
    if([long]$Manifest.limits.maxCases-ne7-or[long]$Manifest.limits.maxComponents-ne2-or[long]$Manifest.limits.maxReparseBytes-ne16384){throw 'P1 manifest limits mismatch.'}
}

function Get-P1AggregateState {
    param([string[]]$States)
    foreach($s in @('FAILED','BLOCKED_PRIVILEGE','BLOCKED_SETUP','UNSUPPORTED','UNVERIFIED')){if($States -ccontains $s){return $s}}
    if($States -ccontains 'SUPPORTED_LOCAL_BASELINE'){return 'SUPPORTED_LOCAL_BASELINE'}
    'SUPPORTED'
}

function Assert-P1ParentInventory {
    if(-not(Test-Path -LiteralPath $script:P1LabParent)){return}
    if(-not(Test-Path -LiteralPath $script:P1LabParent -PathType Container)-or(Test-P0ReparsePoint $script:P1LabParent)){throw 'P1 fixed parent is unsafe.'}
    $entries=@(Get-ChildItem -LiteralPath $script:P1LabParent -Force)
    $bad=@($entries|Where-Object{@($script:P1ParentMarkerName,'control','runs')-cnotcontains $_.Name})
    if($bad.Count){throw "P1 parent contains unknown entries: $($bad.Name -join ', ')"}
    $marker=Join-Path $script:P1LabParent $script:P1ParentMarkerName
    if(-not(Test-Path -LiteralPath $marker -PathType Leaf)){throw 'P1 parent marker is absent.'}
    [void](ConvertFrom-P1MarkerJson (Get-Content -Raw -LiteralPath $marker) 'lab-parent' $null)
}

function Get-P1LeftoverInventory {
    $r=[ordered]@{mode='InspectLeftovers';phase='P1';success=$true;readOnly=$true;labParent=$script:P1LabParent
        labParentExists=(Test-Path -LiteralPath $script:P1LabParent -PathType Container);hostState='KNOWN'
        retainedEvidenceRuns=@();manualRecovery=$null}
    if(-not $r.labParentExists){return [pscustomobject]$r}
    $problems=[Collections.Generic.List[string]]::new()
    try{
        Assert-P0ExistingAncestorChain $script:P1LabParent 'P1 fixed parent'; Assert-P1ParentInventory
        $runs=Join-Path $script:P1LabParent 'runs'
        if(Test-Path -LiteralPath $runs -PathType Container){
            foreach($run in @(Get-ChildItem -LiteralPath $runs -Force)){
                if(-not $run.PSIsContainer -or ($run.Attributes-band[IO.FileAttributes]::ReparsePoint)-or-not(Test-P0RunId $run.Name)){$problems.Add("Unsafe P1 run: $($run.Name)");continue}
                $e=@(Get-ChildItem -LiteralPath $run.FullName -Force);$allowed=@($script:P1RunMarkerName,'evidence')
                if($e.Count-ne2-or@($e|Where-Object{$allowed-cnotcontains$_.Name-or($_.Attributes-band[IO.FileAttributes]::ReparsePoint)}).Count){$problems.Add("P1 run is not retained-only: $($run.Name)");continue}
                $ev=Join-Path $run.FullName 'evidence';$mk=Join-Path $run.FullName $script:P1RunMarkerName
                if(-not(Test-Path -LiteralPath $mk -PathType Leaf)-or-not(Test-Path -LiteralPath $ev -PathType Container)){$problems.Add("P1 retained layout incomplete: $($run.Name)");continue}
                $names=@((Get-ChildItem -LiteralPath $ev -Force).Name)
                if($names.Count-ne9-or@($script:EvidenceArtifactNames|Where-Object{$names-cnotcontains$_}).Count){$problems.Add("P1 Evidence incomplete: $($run.Name)");continue}
                $r.retainedEvidenceRuns+=$run.Name
            }
        }
        $control=Join-Path $script:P1LabParent 'control'
        if((Test-Path -LiteralPath $control -PathType Container)-and@(Get-ChildItem -LiteralPath $control -Force).Count){$problems.Add('P1 control is not empty.')}
    }catch{$problems.Add($_.Exception.Message)}
    if($problems.Count){$r.success=$false;$r.hostState='HOST_STATE_UNKNOWN';$r.manualRecovery=$problems-join' '}
    elseif(@($r.retainedEvidenceRuns).Count){$r.hostState='KNOWN_RETAINED_EVIDENCE'}
    [pscustomobject]$r
}

function Invoke-P1SelfTest {
    Assert-P1FixedBoundary
    foreach($c in @('ordinary-file.bin','normal-parent','target-sentinel.bin')){if(-not(Test-P1Component $c)){throw "Valid component rejected: $c"}}
    foreach($c in @('','.', '..','a\b','a/b','a:b','CON','x.','x ')){if(Test-P1Component $c){throw "Unsafe component accepted: $c"}}
    Assert-P1Authorization 'Execute' $script:P1ApprovalTokenValue
    foreach($t in @('PALGUARD-P0-RUNTIME-APPROVED','palguard-p1-runtime-approved','')){$x=$false;try{Assert-P1Authorization 'Execute' $t}catch{$x=$true};if(-not$x){throw 'P1 token rejection failed.'}}
    $x=$false;try{Assert-P1Authorization 'SelfTest' $script:P1ApprovalTokenValue}catch{$x=$true};if(-not$x){throw 'P1 non-Execute token rejection failed.'}
    if((Get-P1AggregateState @('SUPPORTED','BLOCKED_PRIVILEGE'))-cne'BLOCKED_PRIVILEGE'-or(Get-P1AggregateState @('FAILED','BLOCKED_SETUP'))-cne'FAILED'){throw 'P1 aggregation failed.'}
    if(@($script:P1RootEntries|Select-Object -Unique).Count-ne9-or@($script:P1CaseIds|Select-Object -Unique).Count-ne7){throw 'P1 allowlist failed.'}
    $identity=[pscustomobject]@{volumeSerialNumber='0000000000000001';fileId128='00000000000000000000000000000001'}
    $nodes=@{'file-link'=$null;'directory-link'=$null;'junction-link'=$null;'ancestor-link'=$null;'normal-parent\final-link'=$null}
    $setup=@{'file-link'='BLOCKED_SETUP';'directory-link'='BLOCKED_SETUP';'junction-link'='BLOCKED_SETUP';'ancestor-link'='BLOCKED_SETUP';'normal-parent\final-link'='BLOCKED_SETUP'}
    $manifest=New-P1ManifestObject '0123456789abcdef0123456789abcdef' $identity $identity $nodes $identity $identity $setup
    Assert-P1ManifestObject $manifest '0123456789abcdef0123456789abcdef'
    $bad=($manifest|ConvertTo-Json -Depth 20|ConvertFrom-Json);$bad|Add-Member -NotePropertyName unexpected -NotePropertyValue $true
    $x=$false;try{Assert-P1ManifestObject $bad '0123456789abcdef0123456789abcdef'}catch{$x=$true};if(-not$x){throw 'P1 exact-property rejection failed.'}
    [pscustomobject]@{mode='SelfTest';phase='P1';success=$true;readOnly=$true;checks=@('fixed boundary','component grammar','token matrix','allowlists','aggregation')}
}

function Invoke-P1Preflight {
    if(-not[Environment]::Is64BitOperatingSystem){throw 'P1 requires Windows x64.'}
    Assert-P1FixedBoundary; Assert-P0ExistingAncestorChain $script:P1LabParent 'P1 fixed parent'; Assert-P0ExistingAncestorChain $script:ObserverPath 'Observer path'
    if(-not(Test-Path -LiteralPath $script:ObserverPath -PathType Leaf)){throw 'Observer executable is absent.'}
    foreach($p in @($script:P1ManifestSchemaPath,$script:P1EvidenceSchemaPath)){if(-not(Test-Path -LiteralPath $p -PathType Leaf)){throw "P1 schema absent: $p"};$s=Get-Content -Raw -LiteralPath $p|ConvertFrom-Json;if([string]::IsNullOrWhiteSpace([string]$s.'$id')){throw "Schema has no id: $p"}}
    $python=Get-Command python.exe -CommandType Application -ErrorAction Stop|Where-Object{$_.Source-cnotlike'*\WindowsApps\*'}|Select-Object -First 1
    if($null-eq$python){throw 'Python validator executable is absent.'};$script:P1PythonPath=$python.Source
    & $script:P1PythonPath -c "from jsonschema import Draft202012Validator;from referencing import Registry,Resource;print('ok')"|Out-Null;if($LASTEXITCODE-ne0){throw 'Python jsonschema Draft 2020-12 validator is unavailable.'}
    $id=[Security.Principal.WindowsIdentity]::GetCurrent();$pr=[Security.Principal.WindowsPrincipal]::new($id)
    if($pr.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)){throw 'P1 requires a non-elevated process.'}
    Assert-P1ParentInventory;$i=Get-P1LeftoverInventory;if(-not$i.success){throw "P1 preflight blocked: $($i.manualRecovery)"}
    [pscustomobject]@{mode='Preflight';phase='P1';success=$true;readOnly=$true;observerPath=$script:ObserverPath
        observerSha256=(Get-FileHash -LiteralPath $script:ObserverPath -Algorithm SHA256).Hash.ToLowerInvariant()
        labParent=$script:P1LabParent;retainedEvidenceRuns=@($i.retainedEvidenceRuns);elevated=$false}
}

function Invoke-P1SchemaValidation {
    param([string]$SchemaPath,[string]$InstancePath,[switch]$JsonLines)
    if([string]::IsNullOrWhiteSpace([string]$script:P1PythonPath)){throw 'P1 schema validator was not initialized by Preflight.'}
    $kind=$(if($JsonLines){'jsonl'}else{'json'});$validationOutput=& $script:P1PythonPath -c $script:P1SchemaValidatorCode $SchemaPath $InstancePath $kind $script:P1ManifestSchemaPath 2>&1
    if($LASTEXITCODE-ne0){throw "P1 Draft 2020-12 schema validation failed for $([IO.Path]::GetFileName($InstancePath)): $($validationOutput -join ' ')"}
}

function Assert-P1EvidenceRecord {
    param([object]$Record,[string]$ArtifactName,[string]$RunId)
    Assert-P0ExactProperties $Record @('schemaVersion','artifactName','runId','caseId','evidenceId','phase','operation','requestedOperation','attempted','observedSuccess','supportState','rawWin32Error','rawNtStatus','rawIoStatus','cleanupWin32Error','cleanupNtStatus','tagObservation','handleIdentity','reparseObservation','volumeObservation','cleanupState','reasonCode') "P1 record in $ArtifactName"
    if($Record.schemaVersion-cne'palguard.p1.evidence/1'-or$Record.artifactName-cne$ArtifactName-or$Record.runId-cne$RunId-or$Record.phase-cne'P1'-or$script:P1SupportStates-cnotcontains[string]$Record.supportState){throw "P1 Evidence mismatch: $ArtifactName"}
}

function Test-P1EvidenceBundle {
    param([string]$EvidencePath,[string]$RunId)
    Invoke-P1SchemaValidation $script:P1ManifestSchemaPath (Join-Path $EvidencePath 'run-manifest.json')
    foreach($schemaArtifact in @('environment.json','cleanup-result.json','leftovers.json','recovery-result.json','run-summary.json')){Invoke-P1SchemaValidation $script:P1EvidenceSchemaPath (Join-Path $EvidencePath $schemaArtifact)}
    foreach($schemaArtifact in @('primitive-results.jsonl','handle-identity.jsonl','errors.jsonl')){Invoke-P1SchemaValidation $script:P1EvidenceSchemaPath (Join-Path $EvidencePath $schemaArtifact) -JsonLines}
    $entries=@(Get-ChildItem -LiteralPath $EvidencePath -Force)
    if($entries.Count-ne9){throw 'P1 Evidence count is not 9.'}
    foreach($e in $entries){if($e.PSIsContainer-or($e.Attributes-band[IO.FileAttributes]::ReparsePoint)-or$script:EvidenceArtifactNames-cnotcontains$e.Name-or$e.Length-lt1-or$e.Length-gt8388608){throw "Unsafe Evidence artifact: $($e.Name)"}}
    $records=[Collections.Generic.List[object]]::new()
    foreach($n in @('environment.json','cleanup-result.json','leftovers.json','recovery-result.json')){$o=Get-Content -Raw -LiteralPath(Join-Path $EvidencePath $n)|ConvertFrom-Json;Assert-P1EvidenceRecord $o $n $RunId;$records.Add($o)}
    foreach($n in @('primitive-results.jsonl','handle-identity.jsonl','errors.jsonl')){foreach($line in @(Get-Content -LiteralPath(Join-Path $EvidencePath $n))){if([string]::IsNullOrWhiteSpace($line)){throw "Empty JSONL line: $n"};$o=$line|ConvertFrom-Json;Assert-P1EvidenceRecord $o $n $RunId;$records.Add($o)}}
    $summary=Get-Content -Raw -LiteralPath(Join-Path $EvidencePath 'run-summary.json')|ConvertFrom-Json
    Assert-P0ExactProperties $summary @('schemaVersion','artifactName','runId','phase','executionSuccess','allCasesSupported','supportState','cleanupState','hostState','artifacts','reasonCode') 'P1 summary'
    if($summary.schemaVersion-cne'palguard.p1.run-summary/1'-or$summary.runId-cne$RunId-or$summary.phase-cne'P1'-or@($summary.artifacts).Count-ne8){throw 'P1 summary mismatch.'}
    $hashed=@($script:EvidenceArtifactNames|Where-Object{$_-cne'run-summary.json'});$seen=@()
    foreach($a in @($summary.artifacts)){
        if($hashed-cnotcontains[string]$a.artifactName-or$a.closeSucceeded-ne$true-or$seen-ccontains[string]$a.artifactName){throw 'Invalid P1 artifact hash entry.'};$seen+=[string]$a.artifactName
        $p=Join-Path $EvidencePath([string]$a.artifactName);$h=(Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant()
        if($h-cne[string]$a.sha256-or(Get-Item -LiteralPath $p).Length-ne[long]$a.bytes){throw "Artifact hash mismatch: $($a.artifactName)"}
    }
    $states=[ordered]@{}
    foreach($case in $script:P1CaseIds){$ss=@($records|Where-Object{$_.caseId-ceq$case}|ForEach-Object{[string]$_.supportState});if(-not$ss.Count){throw "No Evidence for case: $case"};$states[$case]=Get-P1AggregateState $ss}
    [pscustomobject]@{summary=$summary;records=@($records);caseStates=$states;bundleValid=$true}
}

function Assert-P1OrdinaryFixtureObject {
    param([string]$Path,[bool]$Directory,[object]$ExpectedIdentity,[string]$Label)
    if($null-eq$ExpectedIdentity){throw "Missing captured fixture identity: $Label"}
    $info=Get-P1NoFollowInfo $Path $Directory
    if($info.isReparsePoint-or[uint32]$info.reparseTag-ne0-or-not(Test-P0IdentityEqual $info.identity $ExpectedIdentity)){throw "Ordinary fixture cleanup mismatch: $Label"}
    $info
}

function Remove-P1KnownRunObjects {
    param([string]$RunId,[object]$RunMarker,[hashtable]$NodeIdentities,[hashtable]$FixtureIdentities,[hashtable]$ControlFileIdentities)
    $base=Join-Path $script:P1LabParent "runs\$RunId";$root=Join-Path $base 'root';$ev=Join-Path $base 'evidence';$ctl=Join-Path $script:P1LabParent "control\$RunId"
    $persisted=ConvertFrom-P1MarkerJson(Get-Content -Raw -LiteralPath(Join-Path $base $script:P1RunMarkerName))'run'$RunId
    foreach($pair in @(@($root,$persisted.rootIdentity),@($ev,$persisted.evidenceIdentity),@($ctl,$persisted.controlIdentity))){$actual=(Get-P1NoFollowInfo $pair[0] $true).identity;if(-not(Test-P0IdentityEqual $actual $pair[1])){throw 'P1 cleanup identity mismatch.'}}
    $unknown=@(Get-ChildItem -LiteralPath $root -Force|Where-Object{$script:P1RootEntries-cnotcontains$_.Name});if($unknown.Count){throw "Unknown P1 root entries: $($unknown.Name -join ', ')"}
    [void](Assert-P1OrdinaryFixtureObject (Join-Path $root 'ordinary-file.bin') $false $FixtureIdentities['ordinary-file.bin'] 'ordinary-file.bin')
    [void](Assert-P1OrdinaryFixtureObject (Join-Path $root 'ordinary-dir') $true $FixtureIdentities['ordinary-dir'] 'ordinary-dir')
    [void](Assert-P1OrdinaryFixtureObject (Join-Path $root 'target-file.bin') $false $FixtureIdentities['target-file.bin'] 'target-file.bin')
    [void](Assert-P1OrdinaryFixtureObject (Join-Path $root 'target-dir') $true $FixtureIdentities['target-dir'] 'target-dir')
    [void](Assert-P1OrdinaryFixtureObject (Join-Path $root 'target-dir\target-sentinel.bin') $false $FixtureIdentities['target-dir\target-sentinel.bin'] 'target-dir\target-sentinel.bin')
    [void](Assert-P1OrdinaryFixtureObject (Join-Path $root 'normal-parent') $true $FixtureIdentities['normal-parent'] 'normal-parent')
    foreach($rel in $script:P1ReparseEntries.Keys){
        if($rel-ceq'normal-parent\final-link'){[void](Assert-P1OrdinaryFixtureObject (Join-Path $root 'normal-parent') $true $FixtureIdentities['normal-parent'] 'normal-parent')}
        $p=Join-Path $root $rel;if(-not(Test-Path -LiteralPath $p)){continue};$spec=$script:P1ReparseEntries[$rel];$info=Get-P1NoFollowInfo $p $spec.directory
        if(-not$info.isReparsePoint-or[uint32]$info.reparseTag-ne[uint32]$spec.tag-or$null-eq$NodeIdentities[$rel]-or-not(Test-P0IdentityEqual $info.identity $NodeIdentities[$rel])){throw "Reparse cleanup mismatch: $rel"}
        $err=[PalGuard.P1.Native]::DeleteNode($p,[bool]$spec.directory);if($err-ne0){throw "Reparse object-only delete failed: $rel / $err"}
    }
    foreach($f in @('ordinary-file.bin','target-dir\target-sentinel.bin','target-file.bin')){$p=Join-Path $root $f;[void](Assert-P1OrdinaryFixtureObject $p $false $FixtureIdentities[$f] $f);[IO.File]::Delete($p)}
    foreach($d in @('target-dir','ordinary-dir','normal-parent')){$p=Join-Path $root $d;[void](Assert-P1OrdinaryFixtureObject $p $true $FixtureIdentities[$d] $d);[IO.Directory]::Delete($p,$false)}
    if(@(Get-ChildItem -LiteralPath $root -Force).Count){throw 'P1 root not empty after allowlisted cleanup.'};[IO.Directory]::Delete($root,$false)
    foreach($n in $script:ControlFileNames){$p=Join-Path $ctl $n;if(Test-Path -LiteralPath $p -PathType Leaf){[IO.File]::Delete($p)}}
    if(@(Get-ChildItem -LiteralPath $ctl -Force).Count){throw 'P1 control not empty.'};[IO.Directory]::Delete($ctl,$false)
}

function Write-P1AtomicJsonReplacement {
    param([string]$Destination,[object]$Value)
    $tmp="$Destination.tmp";Write-P0CreateNewJson $tmp $Value;$err=[PalGuard.P1.Native]::Replace($tmp,$Destination);if($err-ne0){throw "P1 Evidence replacement failed: $([IO.Path]::GetFileName($Destination)) / $err"}
}

function Write-P1FinalArtifacts {
    param([string]$EvidencePath,[object]$OriginalSummary,[hashtable]$CaseStates,[string]$HostState)
    $states=@($script:P1CaseIds|ForEach-Object{[string]$CaseStates[$_]});$all=@($states|Where-Object{$_-notin@('SUPPORTED','SUPPORTED_LOCAL_BASELINE')}).Count-eq0;$aggregate=Get-P1AggregateState $states
    $cleanup=[ordered]@{manifest=$OriginalSummary.cleanupState.manifest;root=$OriginalSummary.cleanupState.root;evidenceSink=$OriginalSummary.cleanupState.evidenceSink
        caseHandles=@($OriginalSummary.cleanupState.caseHandles);fixture=New-P1OperationResult $true $true $null;control=New-P1OperationResult $true $true $null;leftovers=New-P1OperationResult $true $true $null}
    $finalSpecs=[ordered]@{
        'cleanup-result.json'=@('controller-fixture-cleanup','FIXTURE_CLEANUP_COMPLETE')
        'leftovers.json'=@('controller-leftover-inspection','NO_UNEXPECTED_LEFTOVERS')
        'recovery-result.json'=@('controller-recovery-not-required','RECOVERY_NOT_REQUIRED')
    }
    foreach($name in $finalSpecs.Keys){
        $record=Get-Content -Raw -LiteralPath(Join-Path $EvidencePath $name)|ConvertFrom-Json
        $record.operation=$finalSpecs[$name][0];$record.attempted=$true;$record.observedSuccess=$true;$record.supportState=$aggregate;$record.cleanupState=$cleanup;$record.reasonCode=$finalSpecs[$name][1]
        Write-P1AtomicJsonReplacement (Join-Path $EvidencePath $name) $record
        Invoke-P1SchemaValidation $script:P1EvidenceSchemaPath (Join-Path $EvidencePath $name)
    }
    $artifactEntries=[Collections.Generic.List[object]]::new()
    foreach($name in @($script:EvidenceArtifactNames|Where-Object{$_-cne'run-summary.json'})){$p=Join-Path $EvidencePath $name;$artifactEntries.Add([ordered]@{artifactName=$name;sha256=(Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant();bytes=(Get-Item -LiteralPath $p).Length;closeSucceeded=$true})}
    $final=[ordered]@{schemaVersion='palguard.p1.run-summary/1';artifactName='run-summary.json';runId=$OriginalSummary.runId;phase='P1'
        executionSuccess=$true;allCasesSupported=$all;supportState=$aggregate;cleanupState=$cleanup;hostState=$HostState
        artifacts=@($artifactEntries);reasonCode=$(if($all){'ALL_CASES_SUPPORTED'}else{'SAFE_EXECUTION_WITH_LIMITATIONS'})}
    Write-P1AtomicJsonReplacement (Join-Path $EvidencePath 'run-summary.json') $final
    Invoke-P1SchemaValidation $script:P1EvidenceSchemaPath (Join-Path $EvidencePath 'run-summary.json')
    [pscustomobject]$final
}

function Invoke-P1Execute {
    $preflight=Invoke-P1Preflight;Initialize-P1Native;$runId=New-P0RunId
    $base=Join-Path $script:P1LabParent "runs\$runId";$root=Join-Path $base 'root';$evidence=Join-Path $base 'evidence';$control=Join-Path $script:P1LabParent "control\$runId"
    $manifestPath=Join-Path $control 'run-manifest.json';$stdout=Join-Path $control 'observer.stdout.log';$stderr=Join-Path $control 'observer.stderr.log'
    $report=[ordered]@{mode='Execute';phase='P1';runId=$runId;success=$false;hostState='HOST_STATE_UNKNOWN';observerExitCode=$null;timedOut=$false
        outputLimitExceeded=$false;evidenceValidated=$false;executionSuccess=$false;allCasesSupported=$false;supportState='FAILED';cleanupSucceeded=$false
        leftoversInspected=$false;caseStates=$null;manualRecovery=$null;preflight=$preflight}
    $process=$null;$runMarker=$null;$nodes=@{};$fixtureIdentities=@{};$controlFileIdentities=@{}
    try{
        if(-not(Test-Path -LiteralPath $script:P1LabParent)){[void][IO.Directory]::CreateDirectory($script:P1LabParent);Write-P0CreateNewJson(Join-Path $script:P1LabParent $script:P1ParentMarkerName)(New-P1MarkerObject 'lab-parent' $null $null $null $null)}
        Assert-P1ParentInventory
        foreach($d in @((Join-Path $script:P1LabParent 'runs'),(Join-Path $script:P1LabParent 'control'),$base,$root,$evidence,$control,(Join-Path $root 'ordinary-dir'),(Join-Path $root 'target-dir'),(Join-Path $root 'normal-parent'))){if(-not(Test-Path -LiteralPath $d)){[void][IO.Directory]::CreateDirectory($d)};if(Test-P0ReparsePoint $d){throw "Created directory is reparse: $d"}}
        [IO.File]::WriteAllBytes((Join-Path $root 'ordinary-file.bin'),[byte[]](1,2,3,4));[IO.File]::WriteAllBytes((Join-Path $root 'target-file.bin'),[byte[]](5,6,7,8));[IO.File]::WriteAllBytes((Join-Path $root 'target-dir\target-sentinel.bin'),[byte[]](9,10,11,12))
        $rootId=(Get-P1NoFollowInfo $root $true).identity;$evidenceId=(Get-P1NoFollowInfo $evidence $true).identity;$controlId=(Get-P1NoFollowInfo $control $true).identity
        foreach($ordinary in @([pscustomobject]@{r='ordinary-file.bin';d=$false},[pscustomobject]@{r='ordinary-dir';d=$true},[pscustomobject]@{r='target-file.bin';d=$false},[pscustomobject]@{r='target-dir';d=$true},[pscustomobject]@{r='target-dir\target-sentinel.bin';d=$false},[pscustomobject]@{r='normal-parent';d=$true})){$oi=Get-P1NoFollowInfo (Join-Path $root $ordinary.r) ([bool]$ordinary.d);if($oi.isReparsePoint-or[uint32]$oi.reparseTag-ne0){throw "Created ordinary fixture is reparse: $($ordinary.r)"};$fixtureIdentities[$ordinary.r]=$oi.identity}
        Write-P0CreateNewJson(Join-Path $base $script:P1RunMarkerName)(New-P1MarkerObject 'run' $runId $rootId $evidenceId $controlId)
        $runMarker=ConvertFrom-P1MarkerJson(Get-Content -Raw -LiteralPath(Join-Path $base $script:P1RunMarkerName))'run'$runId
        $targetFile=(Get-P1NoFollowInfo(Join-Path $root 'target-file.bin')$false).identity;$targetDir=(Get-P1NoFollowInfo(Join-Path $root 'target-dir')$true).identity;$setup=@{}
        foreach($link in @([pscustomobject]@{r='file-link';t='target-file.bin';d=$false},[pscustomobject]@{r='directory-link';t='target-dir';d=$true},[pscustomobject]@{r='ancestor-link';t='target-dir';d=$true},[pscustomobject]@{r='normal-parent\final-link';t='target-dir';d=$true})){
            $lp=Join-Path $root $link.r;$tp=Join-Path $root $link.t;$err=[PalGuard.P1.Native]::CreateLink($lp,$tp,[bool]$link.d)
            if($err-eq0){$info=Get-P1NoFollowInfo $lp([bool]$link.d);if(-not$info.isReparsePoint-or$info.reparseTag-ne2684354572L){throw "Symlink tag mismatch: $($link.r)"};$nodes[$link.r]=$info.identity;$setup[$link.r]='SUPPORTED'}
            else{$nodes[$link.r]=$null;$setup[$link.r]=$(if($err-eq1314){'BLOCKED_PRIVILEGE'}else{'BLOCKED_SETUP'})}
        }
        $jp=Join-Path $root 'junction-link'
        try{[void](New-Item -ItemType Junction -Path $jp -Target(Join-Path $root 'target-dir'));$ji=Get-P1NoFollowInfo $jp $true;if(-not$ji.isReparsePoint-or$ji.reparseTag-ne2684354563L){throw 'Junction tag mismatch.'};$nodes['junction-link']=$ji.identity;$setup['junction-link']='SUPPORTED'}
        catch{if(Test-Path -LiteralPath $jp){throw};$nodes['junction-link']=$null;$setup['junction-link']='BLOCKED_SETUP'}
        $manifest=New-P1ManifestObject $runId $rootId $evidenceId $nodes $targetFile $targetDir $setup
        Assert-P1ManifestObject $manifest $runId
        Write-P0CreateNewJson $manifestPath $manifest
        Invoke-P1SchemaValidation $script:P1ManifestSchemaPath $manifestPath
        $hash=(Get-FileHash -LiteralPath $script:ObserverPath -Algorithm SHA256).Hash.ToLowerInvariant();if($hash-cne$preflight.observerSha256){throw 'Observer hash changed after preflight.'}
        $start=@{FilePath=$script:ObserverPath;ArgumentList=@('--phase=P1',"--run-id=$runId");RedirectStandardOutput=$stdout;RedirectStandardError=$stderr;NoNewWindow=$true;PassThru=$true}
        $process=Start-Process @start;Initialize-P0ProcessExitCapture $process;$watch=[Diagnostics.Stopwatch]::StartNew()
        while(-not$process.WaitForExit(100)){if($watch.ElapsedMilliseconds-ge$script:ObserverTimeoutMilliseconds){$report.timedOut=$true;$process.Kill();break};foreach($log in @($stdout,$stderr)){if((Test-Path -LiteralPath $log)-and(Get-Item -LiteralPath $log).Length-gt$script:ObserverLogMaximumBytes){$report.outputLimitExceeded=$true;$process.Kill();break}};if($report.outputLimitExceeded){break}}
        $watch.Stop();$pr=Get-P0ProcessExitResult $process;if(-not$pr.captured){throw $pr.failureReason};$report.observerExitCode=$pr.exitCode
        if($report.timedOut-or$report.outputLimitExceeded-or$report.observerExitCode-ne0){throw "Observer failed: exit=$($report.observerExitCode) timeout=$($report.timedOut) output=$($report.outputLimitExceeded)"}
        foreach($name in $script:ControlFileNames){$ci=Get-P1NoFollowInfo (Join-Path $control $name) $false;if($ci.isReparsePoint-or[uint32]$ci.reparseTag-ne0){throw "Control file is reparse: $name"};$controlFileIdentities[$name]=$ci.identity}
        $bundle=Test-P1EvidenceBundle $evidence $runId;$report.evidenceValidated=$true
        if($bundle.summary.hostState-cne'OBSERVER_HANDLES_CLOSED'-or$bundle.summary.executionSuccess-ne$false){throw 'Transitional summary mismatch.'}
        Remove-P1KnownRunObjects $runId $runMarker $nodes $fixtureIdentities $controlFileIdentities;$report.cleanupSucceeded=$true;$inventory=Get-P1LeftoverInventory
        if(-not$inventory.success-or$inventory.hostState-notin@('KNOWN','KNOWN_RETAINED_EVIDENCE')){throw "Post-cleanup inventory failed: $($inventory.manualRecovery)"}
        $report.leftoversInspected=$true;$final=Write-P1FinalArtifacts $evidence $bundle.summary $bundle.caseStates $inventory.hostState;$finalBundle=Test-P1EvidenceBundle $evidence $runId
        if($finalBundle.summary.executionSuccess-ne$true){throw 'Final summary executionSuccess false.'}
        $report.executionSuccess=$true;$report.allCasesSupported=$final.allCasesSupported;$report.supportState=$final.supportState;$report.hostState=$inventory.hostState;$report.caseStates=$bundle.caseStates;$report.success=$true
    }catch{
        $report.manualRecovery=$_.Exception.Message
        if($null-ne$process-and-not$process.HasExited){try{$process.Kill();[void]$process.WaitForExit()}catch{$report.manualRecovery=Join-P0FailureReason $report.manualRecovery "Observer termination failed: $($_.Exception.Message)"}}
        if($null-ne$runMarker){try{Remove-P1KnownRunObjects $runId $runMarker $nodes $fixtureIdentities $controlFileIdentities;$report.cleanupSucceeded=$true;$i=Get-P1LeftoverInventory;$report.leftoversInspected=$i.success;$report.hostState=$i.hostState}catch{$report.cleanupSucceeded=$false;$report.hostState='HOST_STATE_UNKNOWN';$report.manualRecovery=Join-P0FailureReason $report.manualRecovery "Cleanup stopped: $($_.Exception.Message)"}}
    }finally{if($null-ne$process){$process.Dispose()}}
    if(-not$report.success){throw($report|ConvertTo-Json -Depth 20)}
    [pscustomobject]$report
}
