param([Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Trial)
$ErrorActionPreference='Stop'
$dest=New-Item -ItemType Directory "$PSScriptRoot/../../../docs/phase-6a/perf/$Trial"
foreach($case in 'create','present'){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 $p=Start-Process "$PSScriptRoot/../target/vkprobe/debug/resize-diagnostic.exe" -ArgumentList "--$case" -WindowStyle Hidden -PassThru -RedirectStandardOutput "$dest/$case.csv" -RedirectStandardError "$dest/$case.stderr"
 while(!$p.HasExited){
  $mem=Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_$($p.Id)_%'"
  if($mem){
   $shared=($mem|Measure-Object SharedUsage -Sum).Sum
   [pscustomobject]@{seconds=$timer.Elapsed.TotalSeconds;shared=$shared}|Export-Csv "$dest/$case-gpu.csv" -Append -NoTypeInformation
  }
  Start-Sleep -Milliseconds 400
 }
 if($p.ExitCode){Get-Content "$dest/$case.stderr" -Tail 6;throw 'Diagnostic failed'}
}
