param([ValidatePattern('^[a-z0-9-]+$')][string]$Trial='keys')
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-4b/$Trial"))
New-Item -ItemType Directory $folder -ErrorAction Stop | Out-Null
function Start-WorkspaceWindow {
 $script:p=Start-Process $exe -ArgumentList '--shell' -WindowStyle Hidden -PassThru -Environment @{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";LOCALAPPDATA=$folder;SHELL_EPHEMERAL="1"}
 $script:h=Wait-ProbeWindow $p
 $script:root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 Start-Sleep -Milliseconds 1400
}
function Confirm-Workspace($expected){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do{
  Start-Sleep -Milliseconds 80
  $actual=$root.Current.Name
  if($actual.Contains($expected)){"$expected verified in $actual";return}
 }while($timer.Elapsed.TotalSeconds -lt 4)
 throw "Expected $expected in $actual"
}
function Send-WorkspaceKey($key,$expected=''){
 $scan=@{116=63;35=79;119=66;115=62;117=64;118=65;120=67;114=61;27=1;13=28;9=15;39=77;37=75;34=81;33=73}
 [ProbeWindow]::Key($h,$key,$scan[$key])
 Start-Sleep -Milliseconds 240
 if($expected){Confirm-Workspace $expected}
}
function Send-WorkspaceLetter{
 [void][ProbeWindow]::PostMessage($h,256,65,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,258,97,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,257,65,1+(30 -shl 16))
 Start-Sleep -Milliseconds 250
}
function Stop-WorkspaceWindow{
 if($p -and !$p.HasExited){
 [void][ProbeWindow]::PostMessage($h,16,0,0)
 if(!$p.WaitForExit(6000)){$p.Kill();throw 'Close timeout'}
 if($p.ExitCode -ne 0){throw "Exit $($p.ExitCode)"}
 }
}
try{
 Start-WorkspaceWindow
 Confirm-Workspace DASHBOARD
 1..8|ForEach-Object {Send-WorkspaceKey 117}
 Confirm-Workspace 'Normal Chat'
 Send-WorkspaceKey 118 '1000 results'
 Send-WorkspaceKey 34 'page 2'
 Send-WorkspaceKey 35 "scroll 100%"
 Send-WorkspaceKey 116 'source true'
 Send-WorkspaceKey 27 'source false'
 Send-WorkspaceKey 115 'Code Workspace'
 Send-WorkspaceKey 114 'hidden [true, false, false]'
 Send-WorkspaceKey 119 'hidden [true, true, false]'
 Send-WorkspaceKey 115 'Cowork'
 Send-WorkspaceKey 114 'hidden [true, true, true]'
 Send-WorkspaceKey 120
 Send-WorkspaceLetter
 Confirm-Workspace 'draft 1'
 Send-WorkspaceKey 115 'page 2'
 Confirm-Workspace 'draft 0'
 Confirm-Workspace 'scroll 100%'
 Send-WorkspaceKey 33 'page 1'
}finally{Stop-WorkspaceWindow}
