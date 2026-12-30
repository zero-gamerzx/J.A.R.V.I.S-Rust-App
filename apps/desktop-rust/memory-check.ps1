param([Parameter(Mandatory)][string]$OutputFile,[int]$Rounds=45,[ValidateSet('dx12','vulkan')][string]$Backend='dx12')
. "$PSScriptRoot/probe-window.ps1"
if(Test-Path $OutputFile){throw 'Use a fresh output file'}
$p=Start-Process $exe -PassThru -WindowStyle Hidden -Environment @{PROBE_PACED='1';ICED_PRESENT_MODE='no_vsync';WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu'}
try {
 Start-Sleep -Seconds 5
 $h=Get-ProbeHandle $p
 foreach($stage in 'idle','resize','navigate','idle-after','minimize','recovery'){
   for($i=1;$i -le $Rounds;$i++){
     if($stage -eq 'resize'){
       foreach($w in 900,1280){
         [void][ProbeWindow]::SetWindowPos($h,[IntPtr]1,20,20,$w,800,16)
         Start-Sleep -Milliseconds 1000
       }
     } elseif($stage -eq 'navigate'){
       foreach($key in @(@(113,60),@(114,61),@(27,1))){
         [ProbeWindow]::Key($h,$key[0],$key[1])
         Start-Sleep -Milliseconds 667
       }
     } elseif($stage -eq 'minimize'){
       [void][WindowCheck]::ShowWindowAsync($h,6)
       Start-Sleep -Milliseconds 500
       if(![WindowCheck]::IsIconic($h)){throw 'Minimize failed'}
       [void][WindowCheck]::ShowWindowAsync($h,9)
       Start-Sleep -Milliseconds 1500
     } else {Start-Sleep -Seconds 2}
     $p.Refresh()
     if($p.HasExited -or [WindowCheck]::IsIconic($h)){throw 'Probe exited or minimized'}
     [pscustomobject]@{stage=$stage;round=$i;private=$p.PrivateMemorySize64;working=$p.WorkingSet64;handles=$p.HandleCount;threads=$p.Threads.Count} | Export-Csv $OutputFile -Append -NoTypeInformation
   }
 }
} finally {
 if(!$p.HasExited){[void]$p.CloseMainWindow(); if(!$p.WaitForExit(4000)){$p.Kill()}}
}

