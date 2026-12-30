#Requires -Version 7.4
param([string]$Packages="$PSScriptRoot/../target/pilot31",[ValidateSet('dx12','vulkan')][string]$Backend='vulkan')
. "$PSScriptRoot/../probe-window.ps1"
$trial=Join-Path (Resolve-Path "$PSScriptRoot/../target").Path "Jarvis pilot $([guid]::NewGuid())"
$root="$trial/native"
"Trial $trial"
$fallback="$trial/fallback"
& "$PSScriptRoot/electron-setup.ps1" -Archive "$Packages/electron.zip" -Sha256 (Get-Content "$Packages/electron.sha256" -Raw).Trim() -Destination $fallback
foreach($id in 'pilot-1','pilot-31'){
 [IO.Compression.ZipFile]::ExtractToDirectory("$Packages/$id.zip","$trial/$id")
}
$first="$trial/pilot-1/setup.ps1"
$last="$trial/pilot-31/setup.ps1"
$profile="$root/data/profile.json"
function Test-Launch($setup){
 $h=[IntPtr]::Zero
 $p=if($setup -eq $last){& $setup Run $root -Backend $Backend}else{& $setup Run $root}
 try{
  $h=Wait-ProbeWindow $p
  Start-Sleep -Seconds 2
  $title=[System.Windows.Automation.AutomationElement]::FromHandle($h).Current.Name
  if(!$title.Contains('DASHBOARD')){throw $title}
  "Started $title"

  $connections=netstat -ano -p tcp |Select-String "\s+$($p.Id)\s*$"
  if($LASTEXITCODE -or $connections){throw 'TCP check failed'}
  'No TCP sockets at sample'
 }finally{
  if(!$p.HasExited -and $h -ne [IntPtr]::Zero){[void][ProbeWindow]::PostMessage($h,16,0,0)}
  if(!$p.WaitForExit(10000) -or $p.ExitCode){throw 'Shutdown failed'}
 }
}
$manifest="$trial/pilot-1/package.json"
$original=[IO.File]::ReadAllBytes($manifest)
try{
 Set-Content $manifest '{"version":1,"hash":"invalid"}'
 try{& $first Install $root;throw 'Bad package accepted'}catch{if($_.Exception.Message -ne 'Package hash mismatch'){throw}}
 'Mismatched hash rejected'
}finally{[IO.File]::WriteAllBytes($manifest,$original)}
& $first Install $root
Test-Launch $first
Copy-Item $profile "$trial/backup.json"
$hash=(Get-FileHash $profile).Hash
& $last Install $root
if((Get-FileHash $profile).Hash -ne $hash){throw 'Upgrade changed data'}
try{& $first Install $root;throw 'Downgrade accepted'}catch{if($_.Exception.Message -ne 'Refusing downgrade'){throw}}
'Upgrade preserved data and downgrade rejected'
Test-Launch $last
$names='HTTP_PROXY','HTTPS_PROXY','ALL_PROXY','NO_PROXY'
$previous=@{}
foreach($name in $names){$previous[$name]=[Environment]::GetEnvironmentVariable($name)}
try{
 $env:HTTP_PROXY=$env:HTTPS_PROXY=$env:ALL_PROXY='http://127.0.0.1:1'
 $env:NO_PROXY=''
 'Restart with unreachable HTTP proxy'
 Test-Launch $last
}finally{
 foreach($name in $names){[Environment]::SetEnvironmentVariable($name,$previous[$name])}
}
if((Get-Content $profile -Raw|ConvertFrom-Json).profile_version -ne 1){throw "Profile unreadable"}
$after=(Get-FileHash $profile).Hash
if($after -ne $hash){throw "Unexpected profile change on restart"}
& $last Uninstall $root
if((Test-Path "$root/bin") -or (Get-FileHash $profile).Hash -ne $after){throw 'Uninstall failed'}
"Uninstalled, profile retained $after"
. "$PSScriptRoot/window.ps1"
$p=& "$fallback/run.ps1"
try{
 for($i=0;$i -lt 60;$i++){
  $window=[PilotWindow]::Find($p.Id)
  if($window -ne [IntPtr]::Zero){break}
  Start-Sleep -Milliseconds 250
 }
 if($window -eq [IntPtr]::Zero){throw 'Missing fallback window'}
 Start-Sleep -Seconds 3
 'Fallback window JARVIS Desktop'
}finally{
 if(!$p.HasExited -and $window -ne [IntPtr]::Zero){[void][ProbeWindow]::PostMessage($window,16,0,0)}
 if(!$p.WaitForExit(10000)){throw 'Fallback close timed out'}
 if($p.ExitCode){throw "Fallback exit code $($p.ExitCode)"}
}
if(!(Test-Path "$fallback/data/window-state.json")){throw 'Missing isolated state'}
'Electron isolated state verified'


