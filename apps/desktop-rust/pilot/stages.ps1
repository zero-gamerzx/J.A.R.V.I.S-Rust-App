param([string]$Trial='baseline',[string]$Backend='dx12',[string]$Binary='target/pilot-final/pilot-3/JarvisPilot.exe',[int]$Count=50)
. "$PSScriptRoot/../probe-window.ps1"
$dest=Join-Path $PSScriptRoot "../../../docs/phase-6a/perf/$Trial"
New-Item -ItemType Directory $dest|Out-Null
$envs=@{LOCALAPPDATA=(Resolve-Path $dest).Path;WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';ICED_PRESENT_MODE='no_vsync'}
$p=Start-Process "$PSScriptRoot/../$Binary" -ArgumentList '--shell' -PassThru -WindowStyle Hidden -Environment $envs -RedirectStandardError "$dest/stderr"
try{
 $h=Wait-ProbeWindow $p
 $watch=[Diagnostics.Stopwatch]::StartNew()
 foreach($mode in 'idle','resize','idle','route','minimize','overlay','resize','idle'){
  for($i=1;$i -le $Count;$i++){
   switch($mode){
    idle {Start-Sleep -Milliseconds 400}
    resize {
     foreach($s in @(@(400,620),@(900,670),@(1024,720),@(1280,800))){
      if(![ProbeWindow]::SetWindowPos($h,0,50,50,$s[0],$s[1],20)){throw 'resize failed'}
      Start-Sleep -Milliseconds 115
     }
    }
    route {foreach($key in @(@(117,64),@(27,1))){[ProbeWindow]::Key($h,$key[0],$key[1]);Start-Sleep -Milliseconds 180}}
    minimize {foreach($key in 6,9){[void][WindowCheck]::ShowWindowAsync($h,$key);Start-Sleep -Milliseconds 220}}
    overlay {foreach($key in @(@(121,68),@(121,68))){[ProbeWindow]::Key($h,$key[0],$key[1]);Start-Sleep -Milliseconds 250}}
   }
   $p.Refresh()
   if($p.HasExited){throw 'Early exit'}
   [pscustomobject]@{mode=$mode;i=$i;t=[math]::Round($watch.Elapsed.TotalSeconds,2);private=[math]::Round($p.PrivateMemorySize64/1MB,3);handles=$p.HandleCount;threads=$p.Threads.Count}|Export-Csv "$dest/stages.csv" -NoTypeInformation -Append
  }
 }
}finally{
 if(!$p.HasExited){[void][ProbeWindow]::PostMessage($p.MainWindowHandle,16,0,0)}
 if(!$p.WaitForExit(12000) -or $p.ExitCode){throw 'Shutdown failed'}
}
