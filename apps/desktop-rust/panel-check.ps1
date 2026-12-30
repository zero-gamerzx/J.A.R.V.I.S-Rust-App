param([ValidatePattern('^[a-z0-9-]+$')][string]$Trial='keys')
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-4c/$Trial"))
New-Item -ItemType Directory $folder -ErrorAction Stop | Out-Null
function Start-PanelWindow {
 $script:p=Start-Process $exe -ArgumentList '--shell' -WindowStyle Hidden -PassThru -Environment @{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";LOCALAPPDATA=$folder;SHELL_EPHEMERAL="1"}
 $script:h=Wait-ProbeWindow $p
 $script:root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 Start-Sleep -Milliseconds 1400
}
function Confirm-Panel($expected){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do{
  Start-Sleep -Milliseconds 80
  $actual=$root.Current.Name
  if($actual.Contains($expected)){"$expected verified in $actual";return}
 }while($timer.Elapsed.TotalSeconds -lt 4)
 throw "Expected $expected in $actual"
}
function Send-PanelKey($key,$expected=''){
 $scan=@{45=82;32=57;40=80;116=63;35=79;119=66;115=62;117=64;118=65;120=67;114=61;27=1;13=28;9=15;39=77;37=75;34=81;33=73}
 [ProbeWindow]::Key($h,$key,$scan[$key])
 Start-Sleep -Milliseconds 240
 if($expected){Confirm-Panel $expected}
}
function Send-PanelLetter{
 [void][ProbeWindow]::PostMessage($h,256,65,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,258,97,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,257,65,1+(30 -shl 16))
 Start-Sleep -Milliseconds 250
}
function Stop-PanelWindow{
 if($p -and !$p.HasExited){
 [void][ProbeWindow]::PostMessage($h,16,0,0)
 if(!$p.WaitForExit(6000)){$p.Kill();throw 'Close timeout'}
 if($p.ExitCode -ne 0){throw "Exit $($p.ExitCode)"}
 }
}
try{
 Start-PanelWindow
 Confirm-Panel DASHBOARD
 1..5|ForEach-Object {Send-PanelKey 117}
 Confirm-Panel 'TERMINAL'
 Send-PanelKey 115 'tabs 2'
 Send-PanelKey 114 'menu true'
 Send-PanelKey 40
 Send-PanelKey 13 'Command Prompt'
 Send-PanelKey 119 'tabs 2'
 Send-PanelKey 118 'lines 128'
 Send-PanelKey 120
 Send-PanelLetter
 Confirm-Panel 'chars 1'
 Send-PanelKey 13 'chars 0'
 [void][ProbeWindow]::SetWindowPos($h,[IntPtr]::Zero,80,80,680,640,20)
 Start-Sleep -Milliseconds 500
 Confirm-Panel 'lines 128'
 Send-PanelKey 117 PHONE
 Send-PanelKey 117 SETTINGS
 Send-PanelKey 117 CHAT
 Send-PanelKey 115 'Code Workspace'
 Send-PanelKey 45 'files 2'
 Send-PanelKey 13 'files 4'
 Send-PanelKey 40
 Send-PanelKey 32 'selected Some(1)'
 Send-PanelKey 115 'Cowork'
 Send-PanelKey 45 'events true'
 Send-PanelKey 13 'expanded Review draft'
 Send-PanelKey 40
 Send-PanelKey 32 'expanded Index sample'
 Send-PanelKey 13 'expanded '
}finally{Stop-PanelWindow}
