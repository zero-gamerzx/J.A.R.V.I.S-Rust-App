param([string]$Package="$PSScriptRoot/../target/pilot31/pilot-31",[ValidateSet('dx12','vulkan')][string]$Backend='vulkan')
. "$PSScriptRoot/../probe-window.ps1"
Add-Type -Path "$PSScriptRoot/OfflinePilot.cs"
$trial=Join-Path $env:TEMP "JarvisOffline$([guid]::NewGuid())"
$setup="$Package/setup.ps1"
& $setup Install $trial
$exe="$trial/bin/JarvisPilot.exe"
$sid=$null
try{
 $sid=[OfflinePilot]::Create()
 icacls $trial /grant "*${sid}:(OI)(CI)RX"
 if($LASTEXITCODE){throw 'Read grant failed'}
 icacls "$trial/data" /grant "*${sid}:(OI)(CI)M" /setintegritylevel '(OI)(CI)L'
 if($LASTEXITCODE){throw 'Data access failed'}
 $env:LOCALAPPDATA="$trial/data"
 $env:WGPU_BACKEND=$Backend.ToLowerInvariant()
 $env:ICED_BACKEND='wgpu'
 $env:ICED_PRESENT_MODE=if($Backend -eq 'vulkan'){'vsync'}else{'no_vsync'}
 $env:TEMP=$env:TMP="$trial/data"
 $argsProfile='--profile "'+$trial+'/data/profile.json"'
 '{"version":1,"storage":{}}'|Set-Content "$trial/data/empty.json"
 $p=[OfflinePilot]::Start($exe,'--import-copy "'+$trial+'/data/empty.json" '+$argsProfile,$trial)
 if(!$p.WaitForExit(15000) -or $p.ExitCode){throw "Profile init failed $($p.ExitCode)"}
 "Profile initialized in zero-capability AppContainer $sid"
 $p=[OfflinePilot]::Start($exe,'--shell '+$argsProfile,$trial)
 try{
  $h=Wait-ProbeWindow $p
  Start-Sleep -Seconds 2
  $title=[System.Windows.Automation.AutomationElement]::FromHandle($h).Current.Name
  if(!$title.Contains('DASHBOARD')){throw $title}
  "Offline $title"
 }finally{
  if(!$p.HasExited){[void][ProbeWindow]::PostMessage($h,16,0,0)}
  if(!$p.WaitForExit(12000) -or $p.ExitCode){throw "AppContainer exit $($p.ExitCode)"}
 }
}finally{
 try{if($sid){[OfflinePilot]::Remove()}}finally{& $setup Uninstall $trial}
}
