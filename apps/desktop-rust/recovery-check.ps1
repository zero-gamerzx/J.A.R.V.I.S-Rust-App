param([Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')]$Trial,[string]$Binary="target/release/jarvis-probe.exe")
$ErrorActionPreference='Stop'
. "$PSScriptRoot/probe-window.ps1"
$exe=(Resolve-Path (Join-Path $PSScriptRoot $Binary)).Path
$folder=(Resolve-Path "$PSScriptRoot/../../docs/phase-5/$Trial").Path
$profile=Join-Path $folder "native.json"
$source=Join-Path $folder "record.json"
$hash=(Get-FileHash $source).Hash
function Invoke-Recovery([string]$Step,[string[]]$Arguments,[int]$Expected=0){
 $argsQuoted=($Arguments|ForEach-Object {'"'+$_+'"'}) -join ' '
 $p=Start-Process $exe -PassThru -WindowStyle Hidden -ArgumentList $argsQuoted -Environment @{LOCALAPPDATA=$folder} -RedirectStandardError "$folder/$Step.stderr"
 if(!$p.WaitForExit(10000) -or $p.ExitCode -ne $Expected){throw "$Step exit $($p.ExitCode)"}
 "$Step exit $Expected"
}
function Confirm-Recovery($title){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do{
 Start-Sleep -Milliseconds 120
 $actual=$root.Current.Name
 if($actual.Contains($title)){"verified $actual";return}
 }while($timer.Elapsed.TotalSeconds -lt 5)
 throw "Expected $title in $actual"
}
function Test-Restart([bool]$Edit){
 $step=if($Edit){'first'}else{'reopen'}
 $p=Start-Process $exe -PassThru -WindowStyle Hidden -ArgumentList ('--shell --profile "'+$profile+'"') -Environment @{LOCALAPPDATA=$folder;WGPU_BACKEND='dx12';ICED_BACKEND='wgpu';ICED_PRESENT_MODE='no_vsync'} -RedirectStandardError "$folder/$step.stderr"
 try{
  $h=Wait-ProbeWindow $p
  $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
  Start-Sleep -Milliseconds 1300
  Confirm-Recovery $(if($Edit){"Midnight Frost"}else{"JARVIS Matrix"})
  $rect=[WindowCheck+Rect]::new()
  [void][WindowCheck]::GetClientRect($h,[ref]$rect)
  if($rect.right -ne 1280 -or $rect.bottom -ne 800){throw "Incorrect client size $($rect.right) $($rect.bottom)"}
  foreach($page in "TASK MANAGER","Apps","NOTES","TERMINAL","PHONE","SETTINGS","CHAT"){
    [ProbeWindow]::Key($h,117,64)
    Confirm-Recovery " | $page | "
  }
  if($Edit){
   Confirm-Recovery "Code Workspace"
   Confirm-Recovery "hidden [true, false, true]"
   [ProbeWindow]::Key($h,114,61)
   Confirm-Recovery "hidden [false, false, true]"
   [ProbeWindow]::Key($h,115,62)
   Confirm-Recovery "Cowork"
   [ProbeWindow]::Key($h,117,64)
   Confirm-Recovery "MODULES"
   [ProbeWindow]::Key($h,114,61)
   Confirm-Recovery "JARVIS Matrix"
  }else{
   Confirm-Recovery "Cowork"
   Confirm-Recovery "hidden [false, false, true]"
  }
 } finally {
  if(!$p.HasExited){[void][ProbeWindow]::PostMessage($h,16,0,0)}
  if(!$p.WaitForExit(9000) -or $p.ExitCode){throw "Shutdown failed $step"}
 }
}
Invoke-Recovery fresh @('--import-copy',"$folder/fresh.json",'--profile',"$folder/empty.json")
Invoke-Recovery initial @('--import-copy',$source,'--profile',$profile)
$before=(Get-FileHash $profile).Hash
Invoke-Recovery repeat @('--import-copy',$source,'--profile',$profile)
foreach($name in 'invalid','unsupported'){Invoke-Recovery $name @('--import-copy',"$folder/$name.json",'--profile',$profile) 2}
if((Get-FileHash $profile).Hash -ne $before){throw 'Unexpected rewrite'}
Invoke-Recovery unchanged @('--profile',$profile,'--export-copy',"$folder/unchanged.json")
Test-Restart $true
Test-Restart $false
Invoke-Recovery conflict @('--import-copy',$source,'--profile',$profile) 2
Invoke-Recovery export @('--profile',$profile,'--export-copy',"$folder/export.json")
Invoke-Recovery overwrite @('--profile',$profile,'--export-copy',"$folder/export.json") 2
if((Get-FileHash $source).Hash -ne $hash -or (Test-Path "$folder/JarvisRustPreview")){throw 'Isolation failed'}
node "$folder/../verify.cjs" $folder
if($LASTEXITCODE){throw 'Field comparison failed'}
"Input SHA256 unchanged $hash"
