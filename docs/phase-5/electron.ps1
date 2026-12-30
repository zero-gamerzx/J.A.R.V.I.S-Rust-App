param([Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')]$Trial,[Parameter(Mandatory)][ValidateSet("record","rollback","exported")]$Step)
$ErrorActionPreference="Stop"
$folder=Join-Path $PSScriptRoot $Trial
if($Step -eq 'record'){
 New-Item -ItemType Directory -Path $folder|Out-Null
 node "$PSScriptRoot/fixtures.cjs" $folder
 if($LASTEXITCODE){throw "Fixture failed"}
}
$electron=Join-Path $PSScriptRoot '../../node_modules/electron/dist/electron.exe'
$p=Start-Process $electron -PassThru -WindowStyle Hidden -ArgumentList ('"'+$PSScriptRoot+'/electron.cjs"') -Environment @{JARVIS_TRIAL=$Trial;JARVIS_STEP=$Step} -RedirectStandardOutput "$folder/$Step.log" -RedirectStandardError "$folder/$Step.stderr"
if(!$p.WaitForExit(60000)){throw "Fixture timeout"}
if($p.ExitCode -or !(Test-Path "$folder/$Step.json")){Get-Content "$folder/$Step.stderr" -Tail 8;throw "Failed $Step"}
Get-Content "$folder/$Step.log" -Tail 2
