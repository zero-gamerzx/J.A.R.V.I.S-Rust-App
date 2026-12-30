param(
 [Parameter(Mandatory)][string]$Binary,
 [Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Trial
)
# Start under active-display.py. The statistics build must be visible to DWM.
$ErrorActionPreference='Stop'
$perf="$PSScriptRoot/../../../docs/phase-6a/perf"
$trials=foreach($i in 1,2,3){"$Trial-$i"}
foreach($name in $trials){
 if(Test-Path "$perf/../../phase-5/$name"){throw "Existing trial $name"}
}
foreach($name in $trials){
 & "$PSScriptRoot/../benchmark.ps1" -Binary $Binary -Backends dx12 -Shell -Paced -Wide -Foreground -Regression -Resources -Seconds 60 -Mode no_vsync -Trial $name *> "$perf/$name.log"
}
python "$perf/audit.py" --presentation @trials | Tee-Object -FilePath "$perf/$Trial-presentation.txt"
exit $LASTEXITCODE
