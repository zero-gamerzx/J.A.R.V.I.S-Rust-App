#Requires -Version 7.4
param([ValidateSet('Install','Run','Uninstall')][string]$Action='Install',
 [string]$Root="$env:LOCALAPPDATA/JarvisNativePilot",
 [ValidateSet('dx12','vulkan')][string]$Backend='vulkan')
$ErrorActionPreference='Stop'
$Root=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Root)
$bin="$Root/bin"
$data="$Root/data"
$exe="$bin/JarvisPilot.exe"
$receipt="$bin/installed.json"
$profile="$data/profile.json"
$package=Get-Content -LiteralPath "$PSScriptRoot/package.json" -Raw|ConvertFrom-Json
if(Test-Path -LiteralPath $bin){
 $old=Get-Content -LiteralPath $receipt -Raw|ConvertFrom-Json
 if($old.hash -ne (Get-FileHash -LiteralPath $exe).Hash){throw 'Installed binary changed'}
 if($old.version -gt $package.version){throw 'Refusing downgrade'}
}elseif($Action -ne 'Install'){throw 'Pilot absent'}
if($Action -eq 'Install'){
 $source="$PSScriptRoot/JarvisPilot.exe"
 if((Get-FileHash $source).Hash -ne $package.hash){throw 'Package hash mismatch'}
 [void][IO.Directory]::CreateDirectory($bin)
 [void][IO.Directory]::CreateDirectory($data)
 $stage="$bin/$([guid]::NewGuid()).tmp"
 [IO.File]::Copy($source,$stage)
 [IO.File]::Move($stage,$exe,$true)
 Copy-Item -LiteralPath "$PSScriptRoot/package.json" -Destination $receipt -Force
 return
}
if($old.version -ne $package.version -or $old.hash -ne $package.hash){throw 'Use matching package'}
if($Action -eq 'Uninstall'){
 Remove-Item -LiteralPath $exe,$receipt
 if(!(Get-ChildItem -LiteralPath $bin -Force)){[IO.Directory]::Delete($bin)}
 return
}
$mode=if($Backend -eq 'vulkan'){'vsync'}else{'no_vsync'}
$settings=@{LOCALAPPDATA=$data;WGPU_BACKEND=$Backend.ToLowerInvariant();ICED_BACKEND='wgpu';ICED_PRESENT_MODE=$mode;PROBE_OUT=$null;PROBE_SECONDS=$null}
if(!(Test-Path -LiteralPath $profile)){
 $fresh="$data/$([guid]::NewGuid()).json"
 [IO.File]::WriteAllText($fresh,'{"version":1,"storage":{}}')
 try{
  $init=Start-Process $exe -WindowStyle Hidden -Environment $settings -ArgumentList ('--import-copy "'+$fresh+'" --profile "'+$profile+'"') -Wait -PassThru
  if($init.ExitCode){throw 'Initialization failed'}
 }finally{Remove-Item -LiteralPath $fresh}
}
Start-Process $exe -WindowStyle Hidden -Environment $settings -WorkingDirectory $bin -ArgumentList ('--shell --profile "'+$profile+'"') -PassThru

