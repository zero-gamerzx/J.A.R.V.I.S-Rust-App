param([ValidatePattern('^[a-z0-9-]+$')][string]$Trial='keys')
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-4a/$Trial"))
New-Item -ItemType Directory $folder -ErrorAction Stop | Out-Null
function Start-UtilityWindow {
 $script:p=Start-Process $exe -ArgumentList '--shell' -WindowStyle Hidden -PassThru -Environment @{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";LOCALAPPDATA=$folder}
 $script:h=Wait-ProbeWindow $p
 $script:root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 Start-Sleep -Milliseconds 1400
}
function Confirm-Utility($expected){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do{
  Start-Sleep -Milliseconds 80
  $actual=$root.Current.Name
  if($actual.Contains($expected)){"$expected verified in $actual";return}
 }while($timer.Elapsed.TotalSeconds -lt 4)
 throw "Expected $expected in $actual"
}
function Send-UtilityKey($key,$expected=''){
 $scan=@{115=62;117=64;118=65;120=67;114=61;27=1;13=28;9=15;39=77;37=75;34=81;33=73}
 [ProbeWindow]::Key($h,$key,$scan[$key])
 Start-Sleep -Milliseconds 240
 if($expected){Confirm-Utility $expected}
}
function Send-UtilityLetter{
 [void][ProbeWindow]::PostMessage($h,256,65,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,258,97,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,257,65,1+(30 -shl 16))
 Start-Sleep -Milliseconds 250
}
function Stop-UtilityWindow{
 if($p -and !$p.HasExited){
 [void][ProbeWindow]::PostMessage($h,16,0,0)
 if(!$p.WaitForExit(6000)){$p.Kill();throw 'Close timeout'}
 if($p.ExitCode -ne 0){throw "Exit $($p.ExitCode)"}
 }
}
try{
 Start-UtilityWindow
 Confirm-Utility DASHBOARD
 Send-UtilityKey 117 Processes
 foreach($name in 'Performance','Startup Apps','Users','Details','Services','Processes'){Send-UtilityKey 115 $name}
 Send-UtilityKey 117 Apps
 Send-UtilityKey 118 '48 found'
 Send-UtilityKey 34
 Send-UtilityKey 33
 Send-UtilityKey 120
 Send-UtilityLetter
 Confirm-Utility '24 found'
 Send-UtilityKey 117 NOTES
 Send-UtilityKey 115 Editor
 Send-UtilityLetter
 Send-UtilityKey 9
 Send-UtilityLetter
 Send-UtilityKey 118 'Selected | 1 notes'
 Send-UtilityKey 13 Editor
 Send-UtilityKey 27 Selected
 Send-UtilityKey 117 GALLERY
 Send-UtilityKey 13 'Image 1'
 Send-UtilityKey 39 'Image 2'
 Send-UtilityKey 39 'Image 3'
 Send-UtilityKey 37 'Image 2'
 Send-UtilityKey 27 Vault
 Send-UtilityKey 117 TERMINAL
 Send-UtilityKey 117 PHONE
 Send-UtilityKey 115 'Device Uplink'
 Send-UtilityKey 115 Archive
 Send-UtilityKey 117 General
 Send-UtilityKey 118 'hidden 1'
 Send-UtilityKey 114 'Sarvam AI'
 Send-UtilityKey 114 'Midnight Frost'
 Send-UtilityKey 114 'JARVIS Matrix'
 Send-UtilityKey 115 Appearance
 Send-UtilityKey 118 Custom
 foreach($name in 'AI Parameters','Behaviors','API Keys','Permissions','Security','About','General'){Send-UtilityKey 115 $name}
 Stop-UtilityWindow
 Start-UtilityWindow
 Confirm-Utility Custom
 Send-UtilityKey 117 Apps
 Confirm-Utility '0 found'
 Send-UtilityKey 117 '0 notes'
}finally{Stop-UtilityWindow}
