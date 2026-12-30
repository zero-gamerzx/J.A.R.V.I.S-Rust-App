#Requires -Version 7.4
$ErrorActionPreference='Stop'
$repo=(Resolve-Path "$PSScriptRoot/../..").Path
Set-Location $repo
$native="$repo/apps/desktop-rust"
. "$native/probe-window.ps1"
. "$native/pilot/window.ps1"
$trial=Join-Path $repo ".data/phase-6b/check $([guid]::NewGuid())"
$backup="$repo/.data/phase-6b/electron-original"
$hash='63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C'
& "$native/pilot/electron-setup.ps1" -Archive "$backup/electron.zip" -Sha256 $hash -Destination "$trial/fallback"
if((Get-FileHash "$backup/package.json").Hash -ne (Get-FileHash "$trial/fallback/runtime/resources/app/package.json").Hash){throw 'Original launcher mismatch'}
function Test-RecoveredElectron {
 $proc=& "$trial/fallback/run.ps1"
 $h=[IntPtr]::Zero
 try {
  for($i=0;$i -lt 60;$i++){
   $h=[PilotWindow]::Find($proc.Id)
   if($h -ne [IntPtr]::Zero){break}
   Start-Sleep -Milliseconds 250
  }
  if($h -eq [IntPtr]::Zero){throw 'Electron window missing'}
  Start-Sleep -Seconds 3
 }finally{
  if(!$proc.HasExited -and $h -ne [IntPtr]::Zero){[void][ProbeWindow]::PostMessage($h,16,0,0)}
  if(!$proc.WaitForExit(15000) -or $proc.ExitCode){throw 'Electron shutdown failed'}
 }
 if(!(Test-Path "$trial/fallback/data/window-state.json")){throw 'No Electron state'}
 'Archived Electron launched and closed with isolated state'
}
function Test-NativeStart($label){
 $local=Join-Path $trial $label
 [void][IO.Directory]::CreateDirectory($local)
 $launch=Start-Process pwsh -ArgumentList '-NoProfile','-Command','npm.cmd start; exit $LASTEXITCODE' -Environment @{LOCALAPPDATA=$local} -WindowStyle Hidden -PassThru -RedirectStandardOutput "$local/out.log" -RedirectStandardError "$local/err.log"
 $candidate=$null
 for($i=0;$i -lt 120 -and !$launch.HasExited;$i++){
  $candidate=Get-CimInstance Win32_Process -Filter "Name='jarvis-probe.exe'" | Where-Object {$_.CommandLine.Contains($local) -and $_.CommandLine.Contains('--shell')}|Select-Object -First 1
  if($candidate){break}
  Start-Sleep -Milliseconds 500
 }
 if(!$candidate){Get-Content "$local/err.log" -Tail 8;throw 'npm start failed'}
 $proc=Get-Process -Id $candidate.ProcessId
 $h=Wait-ProbeWindow $proc
 try{
  Start-Sleep -Seconds 2
  $title=[System.Windows.Automation.AutomationElement]::FromHandle($h).Current.Name
  if(!$title.Contains('DASHBOARD')){throw $title}
  "$label npm start $title"
 }finally{
  if(!$proc.HasExited){[void][ProbeWindow]::PostMessage($h,16,0,0)}
  if(!$launch.WaitForExit(15000) -or $launch.ExitCode){throw 'Rust shutdown failed'}
 }
}
Test-RecoveredElectron
$state=(Get-FileHash "$trial/fallback/data/window-state.json").Hash
Test-NativeStart fresh
if((Get-Content "$trial/fresh/JarvisNative/data/profile.json" -Raw|ConvertFrom-Json).profile_version -ne 1){throw 'Missing fresh profile'}
$exe="$native/target/release/jarvis-probe.exe"
$data="$trial/imported/JarvisNative/data"
[void][IO.Directory]::CreateDirectory($data)
$profile="$data/profile.json"
& $exe --import-copy "$repo/docs/phase-5/rehearsal/record.json" --profile $profile
if($LASTEXITCODE){throw 'Import failed'}
Test-NativeStart imported
Test-NativeStart imported
& $exe --profile $profile --export-copy "$trial/export.json"
if($LASTEXITCODE){throw 'Export failed'}
$settings=(Get-Content "$trial/export.json" -Raw|ConvertFrom-Json).storage.'jarvis-settings-storage'|ConvertFrom-Json
if($settings.state.model -ne 'fixture-model' -or $settings.state.voice -ne 'Kore'){throw 'Profile values lost'}
'Imported settings verified after restart and export'
if((Get-FileHash "$trial/fallback/data/window-state.json").Hash -ne $state){throw 'Electron state changed'}
$before=(Get-FileHash $profile).Hash
Test-RecoveredElectron
if((Get-FileHash $profile).Hash -ne $before){throw 'Rust state changed'}
'Rollback passed with independent profiles'
