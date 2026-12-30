param([string]$Package="$PSScriptRoot/../target/pilot31/pilot-31",[int]$Count=8,[switch]$Stale)
. "$PSScriptRoot/../probe-window.ps1"
$root=Join-Path $env:TEMP "Jarvis bounds $([guid]::NewGuid())"
$setup="$Package/setup.ps1"
& $setup Install $root
$failures=0
$expected='900x670'
try{
 for($i=0;$i -lt $Count;$i++){
  $p=& $setup Run $root
  try{
   $h=Wait-ProbeWindow $p
   $window=[System.Windows.Automation.AutomationElement]::FromHandle($h)
   Start-Sleep -Milliseconds 2000
   if($i -eq 2){
    if(![ProbeWindow]::SetWindowPos($h,0,0,0,1050,720,6)){throw 'Resize failed'}
    $expected='1050x720'
    Start-Sleep -Milliseconds 600
   }
   if($Stale){
    # Simulate a delayed WM_SIZE after the client has already reached its final size.
    [void][ProbeWindow]::PostMessage($h,5,0,(753*65536+1440))
    Start-Sleep -Milliseconds 450
   }
   $r=$window.Current.BoundingRectangle
   $actual="$($r.Width)x$($r.Height)"
  }finally{
   if(!$p.HasExited){[void][ProbeWindow]::PostMessage($h,16,0,0)}
   if(!$p.WaitForExit(10000) -or $p.ExitCode){throw 'Shutdown failed'}
  }
  $b=(Get-Content "$root/data/profile.json" -Raw|ConvertFrom-Json).copy.windowState
  $saved="$($b.width)x$($b.height)"
  "launch $i actual $actual saved $saved"
  if($actual -ne $expected -or $saved -ne $actual){
   $failures++
  }
 }
 if($failures){throw "$failures window regressions"}
}finally{& $setup Uninstall $root}


