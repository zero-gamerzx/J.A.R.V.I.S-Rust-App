param([string]$Binary,[ValidatePattern("^[a-z0-9-]+$")][string]$Trial,[switch]$Empty)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/../probe-window.ps1"
$dir=(New-Item -ItemType Directory "$PSScriptRoot/../../../docs/phase-5/$Trial").FullName
$base="$dir/chat"
$vars=@{PROBE_PACED='1';ICED_PRESENT_MODE='no_vsync';WGPU_BACKEND='dx12';ICED_BACKEND='wgpu';PROBE_OUT=$base;WORKSPACE_MODE='0';PROBE_SECONDS='10'}
$proc=Start-Process $Binary -WindowStyle Hidden -PassThru -ArgumentList '--shell','--wide' -Environment $vars -RedirectStandardError "$base.stderr"
Start-Sleep -Milliseconds 1800
$h=Wait-ProbeWindow $proc
[void][ProbeWindow]::SetWindowPos($h,[IntPtr](-1),0,0,1920,1032,64)
[void][ProbeWindow]::SetForegroundWindow($h)
Start-Sleep -Seconds 4
$proc.Refresh()
if(!$proc.MainWindowTitle.Contains(' | CHAT | ')){throw $proc.MainWindowTitle}
$sample=[Diagnostics.Stopwatch]::GetTimestamp()
if(!$Empty){[ProbeWindow]::Key($h,118,65)}
Start-Sleep -Milliseconds 180
$down=[Diagnostics.Stopwatch]::GetTimestamp()
if(!$Empty){[ProbeWindow]::Key($h,34,81)}
Start-Sleep -Milliseconds 120
$up=[Diagnostics.Stopwatch]::GetTimestamp()
if(!$Empty){[ProbeWindow]::Key($h,33,73)}
$modules=[Diagnostics.Stopwatch]::GetTimestamp()
[ProbeWindow]::Key($h,117,64)
Start-Sleep -Seconds 1
$proc.Refresh()
if(!$proc.MainWindowTitle.Contains(' | MODULES | ')){throw $proc.MainWindowTitle}
[pscustomobject]@{frequency=[Diagnostics.Stopwatch]::Frequency;sample=$sample;down=$down;up=$up;modules=$modules}|Export-Csv "$base-chat-actions.csv" -NoTypeInformation
if(!$proc.WaitForExit(16000) -or $proc.ExitCode){throw 'Diagnostic exit failed'}
python "$PSScriptRoot/../../../docs/phase-6a/perf/actions.py" $Trial
