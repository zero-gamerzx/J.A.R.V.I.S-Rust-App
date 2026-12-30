param([Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Trial,[switch]$Shell,[ValidateSet('vulkan','dx12')][string]$Backend='vulkan',[ValidateSet('no_vsync','fifo','mailbox','immediate')][string]$Mode='no_vsync',[ValidateRange(1,500)][int]$Cycles=10,[string]$Target='target/release')
. "$PSScriptRoot/../probe-window.ps1"
. "$PSScriptRoot/gpu-commit.ps1"
Initialize-GpuSampler
$dest=New-Item -ItemType Directory "$PSScriptRoot/../../../docs/phase-6a/perf/$Trial"
$bin=if($Shell){'jarvis-probe.exe'}else{'examples/heap_sizes.exe'}
$arg=if($Shell){'--shell'}else{'--blank'}
$p=Start-Process "$PSScriptRoot/../$Target/$bin" -ArgumentList $arg -WindowStyle Hidden -PassThru -Environment @{LOCALAPPDATA=$dest.FullName;WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';ICED_PRESENT_MODE=$Mode} -RedirectStandardError "$dest/probe.stderr"
try{
 $h=Wait-ProbeWindow $p
 Get-FileHash "$PSScriptRoot/../$Target/$bin" | Select-Object -ExpandProperty Hash | Set-Content "$dest/executable.sha256"
 Start-Sleep -Seconds 3
 for($i=0;$i -le $Cycles;$i++){
  if($i){
   foreach($size in @(@(400,620),@(900,670),@(1024,720),@(1280,800))){
    if(![ProbeWindow]::SetWindowPos($h,[IntPtr]::Zero,50,50,$size[0],$size[1],20)){throw 'resize failed'}
    Start-Sleep -Milliseconds 400
   }
  }
  $mem=Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_$($p.Id)_%'"
  $shared=($mem|Measure-Object SharedUsage -Sum).Sum
  if(!$shared -or $p.HasExited){throw 'missing sample'}
  $gpu=Read-GpuCommit $p $mem
  [pscustomobject]@{cycle=$i;shared=$shared;committed=$gpu.Committed;usage=$gpu.Usage}|Export-Csv "$dest/gpu.csv" -Append -NoTypeInformation
  if(!$i){$base=$gpu}
  Assert-GpuGrowth $base $gpu
 }
}finally{
 if(!$p.HasExited){[void][ProbeWindow]::PostMessage($p.MainWindowHandle,16,0,0)}
 if(!$p.WaitForExit(12000) -or $p.ExitCode){throw 'Shutdown failed'}
}
