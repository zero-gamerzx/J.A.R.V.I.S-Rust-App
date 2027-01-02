param([string]$BuildDir="target/release",[switch]$Regression,[switch]$Hud,[switch]$Allocator,[switch]$KernelGpu,[ValidateRange(0,3600)][int]$DurationSeconds=0,[ValidatePattern('^[a-z0-9-]+$')][string]$Trial='shell',[ValidateSet('dx12','vulkan')][string]$Backend='dx12',[ValidateSet('jarvis-probe.exe','JarvisPilot.exe')][string]$Executable='jarvis-probe.exe',[ValidateSet('vsync','no_vsync')][string]$PresentMode='no_vsync')
. "$PSScriptRoot/probe-window.ps1"
# The per-process SharedUsage counter retains retired Vulkan swapchains on
# this adapter. Keep logging it, but guard live commitments and budget usage.
if($DurationSeconds -and $Backend -eq 'vulkan'){$KernelGpu=$true}
if($KernelGpu){
 . "$PSScriptRoot/pilot/gpu-commit.ps1"
 Initialize-GpuSampler
}
$exe=Join-Path $PSScriptRoot "$BuildDir/$Executable"
if($Allocator){
 if(!$Hud){throw "Allocator diagnostics require -Hud"}
 $exe=Join-Path $PSScriptRoot "$BuildDir/examples/allocations.exe"
}
if(!('ShellCheck' -as [type])){
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ShellCheck {
 [DllImport("user32.dll")] public static extern int GetWindowLongW(IntPtr hwnd,int i);
}
"@
}
$phase=if($Regression){5}elseif($Hud){3}else{2}
$folder=Join-Path $PSScriptRoot "../../docs/phase-$phase/$Trial"
New-Item -ItemType Directory -Path $folder -ErrorAction Stop | Out-Null
$envs=@{LOCALAPPDATA=[IO.Path]::GetFullPath($folder);WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';ICED_PRESENT_MODE=$PresentMode;SHELL_TRACE='1'}
function Start-TestShell([string]$name){
 $script:p=Start-Process $exe -ArgumentList '--shell' -PassThru -WindowStyle Hidden -Environment $envs -RedirectStandardError "$folder/$name.stderr" -RedirectStandardOutput "$folder/$name.log"
 $script:h=Wait-ProbeWindow $p
 [void][WindowCheck]::ShowWindowAsync($h,4)
 $script:root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 Start-Sleep -Seconds 1
}
function Confirm-Shell([string]$label,[string]$title='', [int]$width=0,[int]$height=0,[int]$pin=-1){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do{
   Start-Sleep -Milliseconds 80
   $rect=[WindowCheck+Rect]::new()
   [void][WindowCheck]::GetClientRect($h,[ref]$rect)
   $iconic=[WindowCheck]::IsIconic($h)
   $current=$root.Current.Name
   $top=[int](([ShellCheck]::GetWindowLongW($h,-20) -band 8) -ne 0)
   $ok=(!$Hud -or !$iconic) -and $current.Contains($title) -and (!$width -or $rect.right -eq $width) -and (!$height -or $rect.bottom -eq $height) -and ($pin -lt 0 -or $pin -eq $top)
 }until($ok -or $timer.Elapsed.TotalSeconds -gt 4)
 "$label $current $($rect.right)x$($rect.bottom) top=$top iconic=$iconic dpi=$([WindowCheck]::GetDpiForWindow($h))" | Tee-Object -FilePath "$folder/events.txt" -Append
 if(!$ok){throw "Expected $title $width x $height pin $pin"}
}
function Send-ShellKey($key,$scan){
 [ProbeWindow]::Key($h,$key,$scan)
 Start-Sleep -Milliseconds 350
}
function Stop-TestShell {
 if($p -and !$p.HasExited){
   [void][ProbeWindow]::PostMessage($h,16,0,0)
   if(!$p.WaitForExit(5000)){$p.Kill();throw 'Close timed out'}
   if($p.ExitCode -ne 0){throw "Exit code $($p.ExitCode)"}
 }
}
try {
 Start-TestShell first
 Confirm-Shell start DASHBOARD 900 670 0
 if($Hud){
   $states=@("IDLE","LISTENING","THINKING","SPEAKING","WEB_SEARCH","DEEP_RESEARCH","CODING","VISION_SCAN","MEMORY_SYNC","EXECUTING_TOOL","ALERT")
   foreach($n in 1..11){
     Send-ShellKey 115 62
     Confirm-Shell state ("| "+$states[$n%11]+" | Widget 0")
   }
   foreach($n in 1..9){
     Send-ShellKey 118 65
     Confirm-Shell widget "Widget $n"
     if($n -in 3,6){
       Send-ShellKey 13 28
       Confirm-Shell detail ("Widget "+$(if($n -eq 3){7}else{9}))
       Send-ShellKey 13 28
       Confirm-Shell back "Widget $n"
     }
   }
   Send-ShellKey 27 1
   Confirm-Shell dismiss "Widget 0"
 }
 foreach($page in "TASK MANAGER","Apps","NOTES","GALLERY","TERMINAL","PHONE","SETTINGS","CHAT","MODULES","DASHBOARD"){
   Send-ShellKey 117 64
   Confirm-Shell tab $page
   if($page -eq "MODULES"){
     Send-ShellKey 119 66
     Start-Sleep -Seconds 1
     Send-ShellKey 119 66
   }
 }
 Send-ShellKey 112 59
 Confirm-Shell help 'Keyboard help'
 Send-ShellKey 27 1
 Send-ShellKey 113 60
 Confirm-Shell modal 'CAMERA FEED'
 Send-ShellKey 9 15
 Confirm-Shell tab 'SCREEN SHARE'
 Send-ShellKey 13 28
 Confirm-Shell dismiss DASHBOARD
 foreach($name in 'Sarvam AI','Midnight Frost','JARVIS Matrix'){Send-ShellKey 114 61; Confirm-Shell theme $name}
 Send-ShellKey 123 88
 Confirm-Shell pin DASHBOARD 900 670 1
 Send-ShellKey 123 88
 Confirm-Shell unpin DASHBOARD 900 670 0
 Send-ShellKey 122 87
 Confirm-Shell fullscreen DASHBOARD 1920 1080
 Send-ShellKey 122 87
 Confirm-Shell windowed DASHBOARD 900 670
 [void][ProbeWindow]::SetWindowPos($h,[IntPtr]::Zero,80,80,1280,800,20)
 Confirm-Shell resize DASHBOARD 1280 800
 Send-ShellKey 121 68
 Confirm-Shell mini Overlay 368 64 1
 Send-ShellKey 119 66
 Start-Sleep -Seconds 2
 Send-ShellKey 119 66
 Send-ShellKey 27 1
 Confirm-Shell expand DASHBOARD 1280 800 0
 [void][WindowCheck]::ShowWindowAsync($h,3)
 Confirm-Shell maximize DASHBOARD 1920 1032
 [void][WindowCheck]::ShowWindowAsync($h,9)
 Confirm-Shell restore DASHBOARD 1280 800
 [void][WindowCheck]::ShowWindowAsync($h,6)
 Start-Sleep -Milliseconds 500
 Send-ShellKey 119 66
 Start-Sleep -Seconds 2
 Send-ShellKey 119 66
 if(![WindowCheck]::IsIconic($h)){throw 'Minimize failed'}
 [void][WindowCheck]::ShowWindowAsync($h,9)
 Confirm-Shell resume DASHBOARD 1280 800
 Send-ShellKey 119 66
 Start-Sleep -Seconds 1
 Send-ShellKey 119 66
 # Send only to this process. Do not change system power state.
 [void][ProbeWindow]::PostMessage($h,536,4,0)
 Start-Sleep -Milliseconds 500
 Send-ShellKey 119 66
 Start-Sleep -Seconds 1
 Send-ShellKey 119 66
 [void][ProbeWindow]::PostMessage($h,536,18,0)
 Start-Sleep -Seconds 1
 Send-ShellKey 119 66
 Confirm-Shell simulated-resume DASHBOARD 1280 800
 Stop-TestShell
 $counts=@(Get-Content "$folder/first.log" | Where-Object {$_ -match "^frames "} | ForEach-Object {[long]($_.Split(" ")[1])})
 if($counts.Count -ne 11 -or $counts[8] -ne $counts[9] -or $counts[10] -le $counts[9] -or $counts[1] -le $counts[0] -or $counts[2] -ne $counts[3] -or $counts[4] -ne $counts[5] -or $counts[7] -le $counts[6]){throw "Animation counters failed $counts"}
 Start-TestShell reopen
 Confirm-Shell reopen DASHBOARD 1280 800
 if($DurationSeconds){
   $clock=[Diagnostics.Stopwatch]::StartNew()
   $cycle=0
   while($clock.Elapsed.TotalSeconds -lt $DurationSeconds){
     $cycle++
     Send-ShellKey 117 64
     Confirm-Shell cycle-tab 'TASK MANAGER'
     if($Regression -and $cycle%5 -eq 1){
       foreach($page in "Apps","NOTES","GALLERY","TERMINAL","PHONE","SETTINGS","CHAT","MODULES","DASHBOARD"){
         [ProbeWindow]::Key($h,117,64)
         Confirm-Shell rapid $page
         if($page -eq "Apps" -or $page -eq "CHAT"){
           [ProbeWindow]::Key($h,118,65)
           Start-Sleep -Milliseconds 200
           [ProbeWindow]::Key($h,34,81)
           Start-Sleep -Milliseconds 150
           [ProbeWindow]::Key($h,33,73)
           if($page -eq "Apps"){[ProbeWindow]::Key($h,118,65)}
         }
         if($page -eq "TERMINAL"){
           [ProbeWindow]::Key($h,118,65)
           Confirm-Shell burst "lines 128"
         }
       }
     }else{Send-ShellKey 27 1}
     Confirm-Shell cycle-home 'DASHBOARD'
     if($Hud){
       Send-ShellKey 115 62
       Confirm-Shell cycle-state ("| "+$states[$cycle%11]+" | Widget 0")
     }
     foreach($size in @(@(400,620),@(900,670),@(1024,720),@(1280,800))){
       if(![ProbeWindow]::SetWindowPos($h,[IntPtr]::Zero,50,50,$size[0],$size[1],20)){throw 'Resize failed'}
       Confirm-Shell cycle-resize 'DASHBOARD' $size[0] $size[1]
       Start-Sleep -Milliseconds 300
     }
     if($cycle % 5 -eq 1){
       Send-ShellKey 121 68
       Confirm-Shell cycle-overlay 'Overlay' 368 64 1
       Send-ShellKey 121 68
       Confirm-Shell cycle-back 'DASHBOARD' 1280 800 0
     }
     $minOk=[WindowCheck]::ShowWindowAsync($h,6)
     $minTimer=[Diagnostics.Stopwatch]::StartNew()
     while(![WindowCheck]::IsIconic($h) -and $minTimer.Elapsed.TotalSeconds -lt 4){Start-Sleep -Milliseconds 100}
     if(![WindowCheck]::IsIconic($h)){
       $p.Refresh()
       throw "Minimize failed minOk=$minOk exited=$($p.HasExited) responding=$($p.Responding) iconic=$([WindowCheck]::IsIconic($h))"
     }
     [void][WindowCheck]::ShowWindowAsync($h,4)
     Confirm-Shell cycle-restore 'DASHBOARD' 1280 800
     Start-Sleep -Milliseconds 1000
     $p.Refresh()
     if(!$p.Responding -or [WindowCheck]::IsIconic($h)){throw "Restore failed responding=$($p.Responding) iconic=$([WindowCheck]::IsIconic($h))"}
     $mem=Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_$($p.Id)_%'" -ErrorAction SilentlyContinue
     if(!$mem){
       $mem=Get-Counter '\GPU Process Memory(*)\Shared Usage','\GPU Process Memory(*)\Dedicated Usage' -ErrorAction Stop |
         ForEach-Object CounterSamples | Where-Object InstanceName -like "pid_$($p.Id)_*" | Group-Object InstanceName | ForEach-Object {
           $sharedSample=$_.Group | Where-Object Path -like '*\shared usage'
           $dedicatedSample=$_.Group | Where-Object Path -like '*\dedicated usage'
           if(!$sharedSample -or !$dedicatedSample -or $sharedSample.Status -gt 1 -or $dedicatedSample.Status -gt 1){throw 'Invalid GPU counters'}
           [pscustomobject]@{Name=$_.Name;SharedUsage=$sharedSample.CookedValue;DedicatedUsage=$dedicatedSample.CookedValue}
         }
       if(!$mem){throw 'Missing GPU process memory counters'}
     }
     $p.Refresh()
     if($p.HasExited){throw "Shell exited during sampling"}
     $shared=($mem | Measure-Object SharedUsage -Sum).Sum
     $gpu=if($KernelGpu){
       # PDH can include idle adapters with zero shared and dedicated bytes.
       $active=@($mem | Where-Object {$_.SharedUsage -or $_.DedicatedUsage})
       Read-GpuCommit $p $active
     }
     [pscustomobject]@{
       gpu_committed=$gpu.Committed
       gpu_usage=$gpu.Usage
       cycle=$cycle
       seconds=[math]::Round($clock.Elapsed.TotalSeconds,3)
       handles=$p.HandleCount
       private_bytes=$p.PrivateMemorySize64
       gpu_shared=$shared
       gpu_dedicated=($mem | Measure-Object DedicatedUsage -Sum).Sum
     } | Export-Csv "$folder/stability.csv" -Append -NoTypeInformation
     if($cycle -eq 1){$initialShared=$shared;$initialGpu=$gpu}
     if($KernelGpu){Assert-GpuGrowth $initialGpu $gpu}
     elseif($shared -gt ($initialShared+512MB)){throw "Shared GPU growth exceeded 512 MiB. Stop stress test."}
   }
 }
} finally {Stop-TestShell}




