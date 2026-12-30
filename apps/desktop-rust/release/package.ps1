#Requires -Version 7.4
param([string]$Target="$PSScriptRoot/../target")
$ErrorActionPreference='Stop'
$Target=(Resolve-Path -LiteralPath $Target).Path
$stage=Join-Path $Target ("stage-"+[guid]::NewGuid())
[void][IO.Directory]::CreateDirectory($stage)
Copy-Item -LiteralPath "$Target/release/jarvis-probe.exe" -Destination "$stage/Jarvis.exe"
Copy-Item -LiteralPath "$PSScriptRoot/setup.ps1","$PSScriptRoot/../empty-profile.json","$PSScriptRoot/../../../LICENSE" -Destination $stage
Copy-Item -LiteralPath "$PSScriptRoot/../vendor/cryoglyph/LICENSE-MIT" -Destination "$stage/cryoglyph-LICENSE-MIT.txt"
(Get-FileHash "$stage/Jarvis.exe").Hash|Set-Content "$stage/Jarvis.sha256"
$zip=Join-Path $Target 'Jarvis-Windows.zip'
$temp="$stage.zip"
[IO.Compression.ZipFile]::CreateFromDirectory($stage,$temp,'Fastest',$false)
[IO.File]::Move($temp,$zip,$true)
Get-FileHash $zip | Format-List
