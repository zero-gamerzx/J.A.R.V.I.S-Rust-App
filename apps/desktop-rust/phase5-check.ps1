param([string]$BuildDir='target/release',[ValidatePattern('^[a-z0-9-]+$')][string]$Trial='mixed')
$ErrorActionPreference='Stop'
$root=Join-Path $PSScriptRoot '../../docs/phase-5'
foreach($i in 1..3){
  $name="$Trial-$i"
  & "$PSScriptRoot/benchmark.ps1" -Shell -Binary "$BuildDir/jarvis-probe.exe" -Paced -Wide -Regression -Resources -Seconds 60 -Mode no_vsync -Trial $name *> "$root/$name.log"
}
$monitor=Start-Process (Join-Path $PSScriptRoot "$BuildDir/examples/composition.exe") -ArgumentList "67" -WindowStyle Hidden -PassThru -RedirectStandardOutput "$root/$Trial-dwm.csv" -RedirectStandardError "$root/$Trial-dwm.stderr"
& "$PSScriptRoot/benchmark.ps1" -Shell -Binary "$BuildDir/jarvis-probe.exe" -Paced -Wide -Regression -Resources -Seconds 60 -Mode no_vsync -Trial "$Trial-composition" -Backends dx12 *> "$root/$Trial-composition.log"
if(!$monitor.WaitForExit(15000) -or $monitor.ExitCode){throw "DWM monitor failed"}
& "$PSScriptRoot/shell-check.ps1" -Regression -Hud -BuildDir $BuildDir -Allocator -DurationSeconds 120 -Trial "$Trial-alloc" *> "$root/$Trial-alloc.log"
