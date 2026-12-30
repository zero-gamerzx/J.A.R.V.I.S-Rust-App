param([Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Trial,
 [string]$Binary='target/release/jarvis-probe.exe')
. "$PSScriptRoot/../probe-window.ps1"
$dest=Join-Path $PSScriptRoot "../../../docs/phase-6a/perf/$Trial"
New-Item -ItemType Directory $dest|Out-Null
$base=Join-Path (Resolve-Path $dest).Path 'routes'
$envs=@{LOCALAPPDATA=$dest;WGPU_BACKEND='dx12';ICED_BACKEND='wgpu';ICED_PRESENT_MODE='no_vsync';PROBE_OUT=$base;PROBE_SECONDS='60';PROBE_PACED='1'}
$p=Start-Process "$PSScriptRoot/../$Binary" -ArgumentList '--shell --wide' -WindowStyle Hidden -PassThru -Environment $envs -RedirectStandardError "$base.stderr"
try{
 $timer=[Diagnostics.Stopwatch]::StartNew()
 $h=Wait-ProbeWindow $p
 $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 Start-Sleep -Seconds 4
 for($i=0;$i -lt 200;$i++){
  if($i%2 -eq 0){
   [ProbeWindow]::Key($h,117,64)
   $expected='TASK MANAGER'
  }else{
   [ProbeWindow]::Key($h,27,1)
   $expected='DASHBOARD'
  }
  Start-Sleep -Milliseconds 240
  $title=$root.Current.Name
  if(!$title.Contains(" | $expected | ")){throw "Route $i mismatch $title"}
  "$($timer.ElapsedMilliseconds) $title"|Add-Content "$base-pages.txt"
 }
 if(!$p.WaitForExit(25000) -or $p.ExitCode){throw 'Trace failed'}
 $times=Import-Csv "$base.csv"
 if($times.Count -lt 2 -or [double]$times[0].redraw_ms -lt 3000 -or [double]$times[0].redraw_ms -ge 3200 -or [Math]::Abs([double]$times[-1].redraw_ms-63000) -ge 150){throw 'Incomplete route trace'}
 $gaps=for($i=1;$i -lt $times.Count;$i++){[double]$times[$i].redraw_ms - [double]$times[$i-1].redraw_ms}
 $max=($gaps|Measure-Object -Maximum).Maximum
 "200 transitions, $($times.Count) callbacks, worst $max ms"
 if(($gaps|Measure-Object -Minimum).Minimum -le 0){throw 'Non-monotonic route trace'}
 if($max -gt 50){throw 'Route redraw gap'}
}finally{
 if(!$p.HasExited){[void][ProbeWindow]::PostMessage($p.MainWindowHandle,16,0,0)}
}
