param([ValidateSet('dx12','vulkan')][string]$Backend='dx12',[switch]$RecoveryTest)
$ErrorActionPreference='Stop'
$bin=Join-Path $PSScriptRoot 'target/release'
$exe=Join-Path $bin 'jarvis-probe.exe'
if(!(Test-Path $exe)){throw 'Build the locked release first'}
$work=Join-Path ([IO.Path]::GetTempPath()) ("jarvis-preview-"+[guid]::NewGuid())
if($RecoveryTest){$work=Join-Path $PSScriptRoot ("../../docs/phase-2/recovery-"+$Backend)}
$work=[IO.Path]::GetFullPath($work)
New-Item -ItemType Directory -Path $work | Out-Null
try {
 for($attempt=1;$attempt -le 2;$attempt++){
   $app=$exe
   $envs=@{WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';ICED_PRESENT_MODE='no_vsync';SHELL_TEST_DEVICE_LOSS=$null;PROBE_OUT=$null}
   if($RecoveryTest){
     $envs.SHELL_EPHEMERAL='1'
     if($attempt -eq 1){
       $app=Join-Path $bin 'device-test.exe'
       $envs.SHELL_TEST_DEVICE_LOSS='1'
     }else{
       $envs.PROBE_OUT=Join-Path $work 'recovered'
       $envs.PROBE_SECONDS='2'
     }
   }
   $err=Join-Path $work "attempt-$attempt.stderr"
   $p=Start-Process $app -WindowStyle Hidden -PassThru -ArgumentList '--shell' -Environment $envs -RedirectStandardError $err
   if($RecoveryTest -and !$p.WaitForExit(18000)){$p.Kill();throw 'Recovery timed out'}
   $p.WaitForExit()
   if($p.ExitCode -eq 0){
     if($RecoveryTest -and ($attempt -ne 2 -or !(Test-Path "$work/recovered.png"))){throw 'Recovery was not exercised'}
     break
   }
   $reason=Get-Content $err -Raw
   if($attempt -ne 1 -or !$reason -or $reason -notmatch 'device (is )?lost|DXGI_ERROR_DEVICE_(REMOVED|RESET)'){
     throw "Shell exited with code $($p.ExitCode). $reason"
   }
   Write-Warning "Graphics device lost. Restarting the local preview once on $Backend."
   Start-Sleep -Milliseconds 750
 }
} finally {
 if(!$RecoveryTest){
   foreach($name in 'attempt-1.stderr','attempt-2.stderr'){
     $log=Join-Path $work $name
     if(Test-Path -LiteralPath $log){Remove-Item -LiteralPath $log}
   }
   [IO.Directory]::Delete($work)
 }
}
