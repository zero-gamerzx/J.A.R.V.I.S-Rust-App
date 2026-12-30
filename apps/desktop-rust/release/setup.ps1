#Requires -Version 7.4
param([ValidateSet('Install','Run','Uninstall')][string]$Action='Install',
      [string]$Root="$env:LOCALAPPDATA/JarvisNative")
$ErrorActionPreference='Stop'
$Root=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Root)
$bin=Join-Path $Root bin
$data=Join-Path $Root data
$exe=Join-Path $bin Jarvis.exe
$profile=Join-Path $data profile.json
$hash=(Get-Content "$PSScriptRoot/Jarvis.sha256" -Raw).Trim()
if(Test-Path -LiteralPath $exe){
 if((Get-FileHash -LiteralPath $exe).Hash -ne $hash){throw 'Installed executable differs. Use its matching release to uninstall first.'}
}elseif($Action -ne 'Install'){throw 'Install this release first'}
switch($Action){
 'Install' {
  $source=Join-Path $PSScriptRoot Jarvis.exe
  if((Get-FileHash -LiteralPath $source).Hash -ne $hash){throw 'Release checksum mismatch'}
  [void][IO.Directory]::CreateDirectory($bin)
  [void][IO.Directory]::CreateDirectory($data)
  if(!(Test-Path -LiteralPath $exe)){[IO.File]::Copy($source,$exe)}
  return
 }
 'Uninstall' {
  Remove-Item -LiteralPath $exe
  return
 }
}
$settings=@{LOCALAPPDATA=$data;WGPU_BACKEND='vulkan';ICED_BACKEND='wgpu';ICED_PRESENT_MODE='vsync';PROBE_OUT=$null;SHELL_EPHEMERAL=$null}
if(!(Test-Path -LiteralPath $profile)){
 $argsInit='--import-copy "'+$PSScriptRoot+'/empty-profile.json" --profile "'+$profile+'"'
 $init=Start-Process $exe -WindowStyle Hidden -Environment $settings -ArgumentList $argsInit -Wait -PassThru
 if($init.ExitCode){throw 'Native profile initialization failed'}
}
Start-Process $exe -WindowStyle Hidden -Environment $settings -WorkingDirectory $bin -ArgumentList ('--shell --profile "'+$profile+'"') -PassThru
