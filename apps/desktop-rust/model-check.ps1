#Requires -Version 7.4
# Synthetic prompts only. No microphone, clipboard or user profile.
$ErrorActionPreference='Stop'
. "$PSScriptRoot/probe-window.ps1"
$folder=Join-Path "$PSScriptRoot/target" ("model check "+[guid]::NewGuid())
[IO.Compression.ZipFile]::ExtractToDirectory("$PSScriptRoot/target/Jarvis-Windows.zip",$folder)
$setup="$folder/setup.ps1"
$dest="$folder/profile"
& $setup Install $dest
$p=& $setup Run $dest
$h=Wait-ProbeWindow $p
$root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
function Confirm-LocalState($expected,$seconds=6) {
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do {
  Start-Sleep -Milliseconds 200
  $actual=$root.Current.Name
  if($actual.Contains($expected)){"Verified $expected after $([int]$timer.Elapsed.TotalSeconds) s";return}
 }while($timer.Elapsed.TotalSeconds -lt $seconds)
 throw "Expected $expected in $actual"
}
function Send-LocalKey($key,$scan){
 [ProbeWindow]::Key($h,$key,$scan)
 Start-Sleep -Milliseconds 300
}
try{
 Confirm-LocalState DASHBOARD
 Start-Sleep -Seconds 2
 1..8|ForEach-Object {Send-LocalKey 117 64}
 Confirm-LocalState 'Normal Chat'
 Send-LocalKey 120 67
 foreach($key in @(@(72,35),@(73,23))){
  $code=1+($key[1] -shl 16)
  [void][ProbeWindow]::PostMessage($h,256,$key[0],$code)
  [void][ProbeWindow]::PostMessage($h,258,($key[0]+32),$code)
  [void][ProbeWindow]::PostMessage($h,257,$key[0],$code)
 }
 Confirm-LocalState 'draft 2'
 Send-LocalKey 13 28
 Confirm-LocalState '2 results' 390
 Confirm-LocalState 'draft 0'
 Send-LocalKey 117 64
 Confirm-LocalState 'Text-to-Speech'
 Send-LocalKey 115 62
 Send-LocalKey 115 62
 Confirm-LocalState 'English to Spanish'
 Send-LocalKey 120 67
 Send-LocalKey 35 79
 for($i=0;$i -lt 70;$i++){[ProbeWindow]::Key($h,8,14)}
 Confirm-LocalState 'English to Spanish | 0 chars'
 foreach($key in @(@(72,35),@(73,23))){
  $code=1+($key[1] -shl 16)
  [void][ProbeWindow]::PostMessage($h,256,$key[0],$code)
  [void][ProbeWindow]::PostMessage($h,258,($key[0]+32),$code)
  [void][ProbeWindow]::PostMessage($h,257,$key[0],$code)
 }
 Confirm-LocalState 'English to Spanish | 2 chars'
 Send-LocalKey 116 63
 Confirm-LocalState 'Translation ready' 390
 $actual=$root.Current.Name
 if($actual -notmatch 'Output ([1-9][0-9]*) chars'){throw "Invalid output $actual"}
 $length=$Matches[1]
 Send-LocalKey 118 65
 Confirm-LocalState "Spanish to English | $length chars"
}finally{
 if(!$p.HasExited){[void][ProbeWindow]::PostMessage($h,16,0,0)}
 if(!$p.WaitForExit(15000) -or $p.ExitCode){throw 'Shutdown failed'}
 & $setup Uninstall $dest
}
