param([ValidateSet("dx12","vulkan")][string]$Backend="dx12",[switch]$Compact,[switch]$Wide)
$ErrorActionPreference="Stop"
$exe=Join-Path $PSScriptRoot 'target/release/jarvis-probe.exe'
$opts=@{}
if($Wide){$opts.ArgumentList='--wide'}elseif($Compact){$opts.ArgumentList='--compact'}
Start-Process $exe -WindowStyle Hidden -PassThru @opts -Environment @{PROBE_PACED='1';ICED_PRESENT_MODE='no_vsync';WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';PROBE_OUT=$null}
