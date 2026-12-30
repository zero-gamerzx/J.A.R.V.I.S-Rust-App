param([ValidatePattern('^[a-z0-9-]+$')][string]$Trial='installed31',[ValidateSet('dx12','vulkan')][string]$Backend='vulkan')
$ErrorActionPreference='Stop'
$package="$PSScriptRoot/../target/pilot31"
$root="target/pilot31/$Trial"
$folder=Join-Path $PSScriptRoot "../../../docs/phase-6a/perf"
$setup="$package/pilot-31/setup.ps1"
$install=[IO.Path]::GetFullPath("$PSScriptRoot/../$root")
$mode=if($Backend -eq 'vulkan'){'vsync'}else{'no_vsync'}
& $setup Install $install
try{
 $exe="$install/bin/JarvisPilot.exe"
 (Get-FileHash $exe).Hash|Set-Content "$folder/$Trial.sha256"
 & "$PSScriptRoot/../shell-check.ps1" -BuildDir "$root/bin" -Executable JarvisPilot.exe -Hud -Backend $Backend -PresentMode $mode -Regression -DurationSeconds 1800 -Trial $Trial *> "$folder/$Trial.log"
}finally{& $setup Uninstall $install}
