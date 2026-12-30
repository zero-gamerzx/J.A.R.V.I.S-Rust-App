#Requires -Version 7.4
param([string]$Target="$PSScriptRoot/../target")
$ErrorActionPreference='Stop'
. "$PSScriptRoot/../probe-window.ps1"
$Target=(Resolve-Path -LiteralPath $Target).Path
$trial=Join-Path $Target ("Native check "+[guid]::NewGuid())
$root="$trial/installed"
[IO.Compression.ZipFile]::ExtractToDirectory("$Target/Jarvis-Windows.zip","$trial/release")
$setup="$trial/release/setup.ps1"
$profile="$root/data/profile.json"
& $setup Install $root
if((Get-FileHash "$root/bin/Jarvis.exe").Hash -ne (Get-FileHash "$Target/release/jarvis-probe.exe").Hash){throw 'Binary mismatch'}
'Installed clean release'
foreach($i in 1,2){
 $proc=& $setup Run $root
 $h=Wait-ProbeWindow $proc
 try{
  Start-Sleep -Seconds 2
  $title=[System.Windows.Automation.AutomationElement]::FromHandle($h).Current.Name
  if(!$title.Contains('DASHBOARD')){throw $title}
  "Launch $i $title"
  if($proc.Modules.ModuleName -contains 'electron.exe'){throw 'Unexpected Electron runtime'}
 }finally{
  if(!$proc.HasExited){[void][ProbeWindow]::PostMessage($h,16,0,0)}
  if(!$proc.WaitForExit(15000) -or $proc.ExitCode){throw 'Shutdown failed'}
 }
 if((Get-Content $profile -Raw|ConvertFrom-Json).profile_version -ne 1){throw 'Invalid profile'}
 if($i -eq 1){$hash=(Get-FileHash $profile).Hash}
}
& $setup Uninstall $root
if((Test-Path "$root/bin/Jarvis.exe") -or (Get-FileHash $profile).Hash -ne $hash){throw 'Profile preservation failed'}
'Restart and uninstall preserved profile'
