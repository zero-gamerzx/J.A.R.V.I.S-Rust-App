param([ValidatePattern('^[a-z0-9-]+$')][string]$Trial='keys')
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-4d/$Trial"))
New-Item -ItemType Directory $folder -ErrorAction Stop | Out-Null
function Start-ModuleWindow {
 $script:p=Start-Process $exe -ArgumentList '--shell' -WindowStyle Hidden -PassThru -Environment @{WGPU_BACKEND="dx12";ICED_BACKEND="wgpu";ICED_PRESENT_MODE="no_vsync";LOCALAPPDATA=$folder;SHELL_EPHEMERAL="1"}
 $script:h=Wait-ProbeWindow $p
 $script:root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 Start-Sleep -Milliseconds 1400
}
function Confirm-Module($expected){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do{
  Start-Sleep -Milliseconds 80
  $actual=$root.Current.Name
  if($actual.Contains($expected)){"$expected verified in $actual";return}
 }while($timer.Elapsed.TotalSeconds -lt 4)
 throw "Expected $expected in $actual"
}
function Send-ModuleKey($key,$expected=''){
 $scan=@{116=63;35=79;119=66;115=62;117=64;118=65;120=67;114=61;27=1;13=28;9=15;39=77;37=75;34=81;33=73}
 [ProbeWindow]::Key($h,$key,$scan[$key])
 Start-Sleep -Milliseconds 240
 if($expected){Confirm-Module $expected}
}
function Send-ModuleLetter{
 [void][ProbeWindow]::PostMessage($h,256,65,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,258,97,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,257,65,1+(30 -shl 16))
 Start-Sleep -Milliseconds 250
}
function Stop-ModuleWindow{
 if($p -and !$p.HasExited){
 [void][ProbeWindow]::PostMessage($h,16,0,0)
 if(!$p.WaitForExit(6000)){$p.Kill();throw 'Close timeout'}
 if($p.ExitCode -ne 0){throw "Exit $($p.ExitCode)"}
 }
}
try{
 Start-ModuleWindow
 Confirm-Module DASHBOARD
 1..9|ForEach-Object {Send-ModuleKey 117}
 Confirm-Module 'Text-to-Speech'
 Send-ModuleKey 118 '70 chars'
 Send-ModuleKey 120
 Send-ModuleLetter
 Confirm-Module '71 chars'
 Send-ModuleKey 115 'Speech-to-Text'
 Send-ModuleKey 118 'continuous false'
 Send-ModuleKey 116 'Start listening'
 Send-ModuleKey 27 'continuous false'
 Send-ModuleKey 115 'English to Spanish'
 Send-ModuleKey 118 'Spanish to English'
 Send-ModuleKey 118 'English to Spanish'
 Send-ModuleKey 115 '4 results'
 Send-ModuleKey 116 'section 2'
 Send-ModuleKey 118 'editing true'
 Send-ModuleLetter
 Send-ModuleKey 27 'editing false'
 Send-ModuleKey 120
 1..4|ForEach-Object {Send-ModuleLetter}
 Confirm-Module '0 results'
 Send-ModuleKey 27 '4 results'
 Send-ModuleKey 115 '71 chars'
}finally{Stop-ModuleWindow}
