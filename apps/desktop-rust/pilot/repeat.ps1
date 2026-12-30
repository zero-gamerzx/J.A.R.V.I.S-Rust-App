param([string]$Trial='pilot31-repeat',[ValidateSet('dx12','vulkan')][string]$Backend='vulkan')
$ErrorActionPreference='Stop'
$setup="$PSScriptRoot/../target/pilot31/pilot-31/setup.ps1"
$root="target/pilot31/$Trial"
$log="$PSScriptRoot/../../../docs/phase-6a"
$mode=if($Backend -eq 'vulkan'){'vsync'}else{'no_vsync'}
& $setup Install "$PSScriptRoot/../$root"
try{
 foreach($i in 1,2,3){
  & "$PSScriptRoot/../benchmark.ps1" -Binary "$root/bin/JarvisPilot.exe" -Backends $Backend -Shell -Paced -Wide -Regression -Resources -Seconds 60 -Mode $mode -Trial "$Trial-$i" *> "$log/$Trial-$i.log"
 }
}finally{& $setup Uninstall "$PSScriptRoot/../$root"}
