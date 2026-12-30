param([Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Trial,
 [string]$Binary='target/release/jarvis-probe.exe')
. "$PSScriptRoot/../probe-window.ps1"
$dest=Join-Path $PSScriptRoot "../../../docs/phase-6a/perf/$Trial"
New-Item -ItemType Directory $dest|Out-Null
$base=Join-Path (Resolve-Path $dest).Path 'chat'
$envs=@{LOCALAPPDATA=$dest;WGPU_BACKEND='dx12';ICED_BACKEND='wgpu';ICED_PRESENT_MODE='no_vsync';WORKSPACE_MODE='0';CHAT_SAMPLE=$null;PROBE_OUT=$base;PROBE_SECONDS='60';PROBE_PACED='1'}
$p=Start-Process "$PSScriptRoot/../$Binary" -ArgumentList '--shell --wide' -WindowStyle Hidden -PassThru -Environment $envs -RedirectStandardError "$base.stderr"
try{
 $timer=[Diagnostics.Stopwatch]::StartNew()
 $h=Wait-ProbeWindow $p
 $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 Start-Sleep -Seconds 4
 if(!$root.Current.Name.Contains('Normal Chat')){throw 'Chat did not open'}
 foreach($mode in 'Normal Chat','Code Workspace','Cowork'){
  if($mode -ne 'Normal Chat'){
   [ProbeWindow]::Key($h,115,62)
   Start-Sleep -Milliseconds 500
  }
  [ProbeWindow]::Key($h,118,65)
  Start-Sleep -Milliseconds 500
  for($page=1;$page -le 50;$page++){
   $title=$root.Current.Name
   if(!$title.Contains("$mode | 1000 results | page $page |")){throw "Page $page mismatch $title"}
   "$($timer.ElapsedMilliseconds) $title"|Add-Content "$base-pages.txt"
   if($page -lt 50){[ProbeWindow]::Key($h,34,81)}
   Start-Sleep -Milliseconds 315
  }
 }
 if(!$p.WaitForExit(25000) -or $p.ExitCode){throw 'Trace failed'}
}finally{
 if(!$p.HasExited){[void][ProbeWindow]::PostMessage($p.MainWindowHandle,16,0,0)}
}
