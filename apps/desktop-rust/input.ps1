param([ValidatePattern("^[a-z0-9-]+$")][string]$Trial="current",[switch]$Paced,[ValidateSet("vsync","no_vsync")][string]$Mode="vsync")
# Synthetic key-to-composited-pixel probe for the local Rust window only.
. "$PSScriptRoot/probe-window.ps1"
$paceTag=if($Paced){'-paced'}else{''}
$paceFlag=if($Paced){'1'}else{$null}
$outDir=Join-Path $PSScriptRoot '../../docs/phase-1'
if($Trial -ne 'current'){
  $outDir=Join-Path $outDir $Trial
  New-Item -ItemType Directory -Force -Path $outDir | Out-Null
}
foreach($backend in 'dx12','vulkan'){
 $process=Start-Process $exe -PassThru -WindowStyle Hidden -Environment @{PROBE_PACED=$paceFlag;ICED_PRESENT_MODE=$Mode;WGPU_BACKEND=$backend;ICED_BACKEND='wgpu'}
 try{
  Start-Sleep -Seconds 4
  $process.Refresh()
  $h=Get-ProbeHandle $process
  if(!$h.ToInt64()){throw 'Window unavailable'}
  [void][ProbeWindow]::SetWindowPos($h,[IntPtr](-1),0,0,0,0,3)
  $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
  $controls=$root.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition)
  "UI Automation descendants $($controls.Count)"
  [ProbeWindow]::Locate($h)
  $process.MainWindowTitle
  $dc=[ProbeWindow]::GetDC([IntPtr]::Zero)
  try{
   $times=foreach($i in 1..20){
    Start-Sleep -Milliseconds (125+$i)
    $old=[ProbeWindow]::White($dc)
    $watch=[Diagnostics.Stopwatch]::StartNew()
    [ProbeWindow]::Key($h,119,66)
    while($old -eq [ProbeWindow]::White($dc) -and $watch.ElapsedMilliseconds -lt 600){[Threading.Thread]::Sleep(1)}
    if($watch.ElapsedMilliseconds -ge 600){throw 'No pixel transition'}
    [pscustomobject]@{sample=$i;ms=$watch.Elapsed.TotalMilliseconds}
   }
   $times | Export-Csv (Join-Path $outDir "$backend-input-$Mode$paceTag.csv") -NoTypeInformation
   $times | Measure-Object ms -Average -Maximum
  }finally{[void][ProbeWindow]::ReleaseDC([IntPtr]::Zero,$dc)}
 }finally{if(!$process.HasExited){[void]$process.CloseMainWindow();[void]$process.WaitForExit(3000)}}
}


