#Requires -Version 7.4
param([Parameter(Mandatory)][string]$Archive,[Parameter(Mandatory)][string]$Sha256,
 [string]$Destination="$env:LOCALAPPDATA/JarvisElectronFallback")
$ErrorActionPreference='Stop'
$Archive=(Resolve-Path -LiteralPath $Archive).Path
if((Get-FileHash -LiteralPath $Archive).Hash -ne $Sha256){throw 'Electron archive checksum mismatch'}
$Destination=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
if(Test-Path -LiteralPath $Destination){throw 'Use a new recovery directory'}
New-Item -ItemType Directory -Path $Destination|Out-Null
[IO.Compression.ZipFile]::ExtractToDirectory($Archive,"$Destination/runtime")
@'
$ErrorActionPreference='Stop'
$profile=Join-Path $PSScriptRoot 'data'
Start-Process "$PSScriptRoot/runtime/electron.exe" -ArgumentList ('--user-data-dir="'+$profile+'" --disable-background-networking') -WindowStyle Hidden -PassThru
'@ |Set-Content "$Destination/run.ps1"

