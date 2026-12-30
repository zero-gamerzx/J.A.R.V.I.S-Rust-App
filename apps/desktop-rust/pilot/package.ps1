#Requires -Version 7.4
param([string]$Output="$PSScriptRoot/../target/pilot31")
$ErrorActionPreference='Stop'
$repo=(Resolve-Path "$PSScriptRoot/../../..").Path
New-Item -ItemType Directory -Path $Output | Out-Null
$Output=(Resolve-Path $Output).Path
# Historical pilot checks use the frozen recovery build.
$archive="$repo/.data/phase-6b/electron-original/electron.zip"
$hash='63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C'
if((Get-FileHash -LiteralPath $archive).Hash -ne $hash){throw 'Recovery archive checksum mismatch'}
Copy-Item -LiteralPath $archive -Destination "$Output/electron.zip"
$hash|Set-Content "$Output/electron.sha256"
foreach($version in 1,31){
 $dest="$Output/pilot-$version"
 New-Item -ItemType Directory $dest|Out-Null
 $binary=if($version -eq 1){'phase5/release'}else{'release'}
 Copy-Item "$PSScriptRoot/../target/$binary/jarvis-probe.exe" "$dest/JarvisPilot.exe"
 Copy-Item "$PSScriptRoot/setup.ps1" $dest
 if($version -gt 1){Copy-Item "$PSScriptRoot/../vendor/cryoglyph/LICENSE-MIT" "$dest/cryoglyph-LICENSE-MIT.txt"}
 @{version=$version;hash=(Get-FileHash "$dest/JarvisPilot.exe").Hash}|ConvertTo-Json|Set-Content "$dest/package.json"
 [IO.Compression.ZipFile]::CreateFromDirectory($dest,"$dest.zip",'Fastest',$false)
}
Get-FileHash "$Output/*.zip"|Format-List
