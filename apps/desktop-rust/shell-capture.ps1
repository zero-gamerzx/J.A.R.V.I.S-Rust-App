param([ValidatePattern('^[a-z0-9-]+$')][string]$Trial='captures',[string[]]$Cases=@('compact','wide','minimum','overlay','dialog','sarvam','frost','scale125','scale150','scale200','help'))
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-2/$Trial"))
New-Item -ItemType Directory -Path $folder -ErrorAction Stop | Out-Null
foreach($case in $Cases){
 if ($case -notmatch '^[a-z0-9-]+$'){throw 'Invalid capture name'}
 $scale=if($case -match '(125|150|200)$'){[double]$Matches[1]/100}else{1}
 $base=Join-Path $folder $case
 $opts=if($case -eq 'wide' -or $case -like 'scale*'){@('--shell','--wide')}else{@('--shell')}
 $p=Start-Process $exe -ArgumentList $opts -PassThru -WindowStyle Hidden -Environment @{WGPU_BACKEND='dx12';ICED_BACKEND='wgpu';ICED_PRESENT_MODE='no_vsync';PROBE_OUT=$base;PROBE_SECONDS='2';SHELL_SCALE="$scale"} -RedirectStandardError "$base.stderr"
 try {
   Start-Sleep -Milliseconds 2400
   $p.Refresh()
   if($p.MainWindowTitle -notlike 'JARVIS Desktop*'){throw "Missing window $case"}
   $h=$p.MainWindowHandle
   switch($case -replace "(125|150|200)$",""){
     'minimum' {[void][ProbeWindow]::SetWindowPos($h,[IntPtr]::Zero,80,80,(400*$scale),(620*$scale),20)}
     'overlay' {[ProbeWindow]::Key($h,121,68)}
     'help' {[ProbeWindow]::Key($h,112,59)}
     'dialog' {[ProbeWindow]::Key($h,113,60)}
     'sarvam' {[ProbeWindow]::Key($h,114,61)}
     'frost' {[ProbeWindow]::Key($h,114,61);Start-Sleep -Milliseconds 300;[ProbeWindow]::Key($h,114,61)}
   }
   if(!$p.WaitForExit(13000) -or $p.ExitCode -ne 0 -or !(Test-Path "$base.png")){throw "Capture failed $case"}
   "$case complete"
 } finally {if(!$p.HasExited){[void]$p.CloseMainWindow();if(!$p.WaitForExit(3000)){$p.Kill()}}}
}

