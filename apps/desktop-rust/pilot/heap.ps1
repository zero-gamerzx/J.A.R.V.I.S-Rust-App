param([string]$Trial='idle',[string]$Backend='dx12',[string]$Mode='no_vsync',[switch]$Blank,[switch]$NoShell,[int]$Seconds=65)
. "$PSScriptRoot/../probe-window.ps1"
$dest=Join-Path $PSScriptRoot "../../../docs/phase-6a/perf/$Trial"
New-Item -ItemType Directory $dest|Out-Null
$envs=@{LOCALAPPDATA=(Resolve-Path $dest).Path;WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';ICED_PRESENT_MODE=$Mode;PROBE_PACED='1'}
$arg=if($Blank){'--blank'}elseif($NoShell){'--compact'}else{'--shell'}
$p=Start-Process "$PSScriptRoot/../target/release/examples/heap_sizes.exe" -ArgumentList $arg -PassThru -WindowStyle Hidden -Environment $envs -RedirectStandardError "$dest/sizes.csv"
try{
 $h=Wait-ProbeWindow $p
 if($p.WaitForExit($Seconds*1000)){throw 'Unexpected exit'}
}finally{
 if(!$p.HasExited){[void][ProbeWindow]::PostMessage($p.MainWindowHandle,16,0,0)}
 if(!$p.WaitForExit(12000) -or $p.ExitCode){throw 'Shutdown failed'}
}

