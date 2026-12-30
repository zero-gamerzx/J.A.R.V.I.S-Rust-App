. "$PSScriptRoot/probe-window.ps1"
$p=Start-Process $exe -WindowStyle Hidden -PassThru -Environment @{WGPU_BACKEND='dx12';PROBE_PACED='1';ICED_PRESENT_MODE='no_vsync'}
try {
 Start-Sleep -Seconds 4
 $h=Get-ProbeHandle $p
 $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 function Test-PageName([string]$expected){
   $timer=[Diagnostics.Stopwatch]::StartNew()
   do {
     Start-Sleep -Milliseconds 50
     $name=$root.Current.Name
     if($name.Contains($expected)){return $name}
   } while($timer.Elapsed.TotalSeconds -lt 3)
   throw "Expected $expected in $name"
 }
 Test-PageName 'DASHBOARD'
 [ProbeWindow]::Key($h,112,59)
 Test-PageName 'Keyboard help'
 Start-Sleep -Milliseconds 300
 $children=$root.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition)
 $names=@($children | ForEach-Object {$_.Current.Name})
 $names
 foreach($expected in 'F5','F6','F7','Escape'){
   if(($names -join ' ') -notmatch $expected){throw "Missing $expected"}
 }
 foreach($step in @(@(27,1,'DASHBOARD'),@(116,63,'Focus on'),@(116,63,'Focus off'),@(117,64,'LOCAL'),@(117,64,'CLOUD'),@(117,64,'ADAPTIVE'),@(118,65,'TERMINAL'),@(113,60,'MAP'),@(114,61,'TYPE'),@(27,1,'DASHBOARD'))){
   [ProbeWindow]::Key($h,$step[0],$step[1])
   Test-PageName $step[2]
 }
 [ProbeWindow]::Key($h,120,67)
 Start-Sleep -Milliseconds 400
 [void][ProbeWindow]::PostMessage($h,256,65,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,258,97,1+(30 -shl 16))
 [void][ProbeWindow]::PostMessage($h,257,65,1+(30 -shl 16))
 Start-Sleep -Milliseconds 200
 [ProbeWindow]::Key($h,13,28)
 Test-PageName 'Local messages 1'
} finally {
 if(!$p.HasExited){[void][ProbeWindow]::PostMessage($h,16,0,0); if(!$p.WaitForExit(4000)){$p.Kill()}}
}
