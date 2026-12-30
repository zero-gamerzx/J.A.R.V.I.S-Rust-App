param([ValidateRange(0,3600)][int]$DurationSeconds=0, [string]$AllocationLog)
# Exercise only the probe windows started by this test. No desktop settings change.
. "$PSScriptRoot/probe-window.ps1"
function Test-ProbeWindowState([string]$action, [int]$width, [int]$height, $target=$p, [IntPtr]$handle=$h) {
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do {
   Start-Sleep -Milliseconds 25
   if ($target.HasExited) { throw "Probe exited during $action" }
   $rect=[WindowCheck+Rect]::new()
   if (![WindowCheck]::GetClientRect($handle,[ref]$rect)) { throw 'Cannot read client rectangle' }
   $minimized=[WindowCheck]::IsIconic($handle)
   $matches=if($action -eq 'minimize'){$minimized}else{
     !$minimized -and $rect.right -eq $width -and $rect.bottom -eq $height
   }
 } until ($matches -or $timer.ElapsedMilliseconds -gt 3000)
 if (!$matches) { throw "$action expected $width x $height, measured $($rect.right) x $($rect.bottom)" }
 [pscustomobject]@{action=$action;width=$rect.right;height=$rect.bottom;dpi=[WindowCheck]::GetDpiForWindow($handle);state_observed_ms=$timer.ElapsedMilliseconds}
}
$dashboard=$exe
$options=@{}
if ($AllocationLog) {
  if(Test-Path -LiteralPath $AllocationLog){throw 'Choose a new allocation log'}
  $dashboard=Join-Path $PSScriptRoot 'target/release/examples/allocations.exe'
  $options.RedirectStandardError=$AllocationLog
}
$p=Start-Process $dashboard -PassThru -WindowStyle Hidden @options -Environment @{PROBE_PACED='1';ICED_PRESENT_MODE='no_vsync';WGPU_BACKEND='dx12';ICED_BACKEND='wgpu'}
try {
 Start-Sleep -Seconds 4
 $p.Refresh()
 $h=Wait-ProbeWindow $p
 $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
 if ([WindowCheck]::IsZoomed($h)) {
   [void][WindowCheck]::ShowWindowAsync($h,9)
   Start-Sleep -Milliseconds 500
 }
 $elapsed=[Diagnostics.Stopwatch]::StartNew()
 $cycle=0
 do {
   $cycle++
   if ($DurationSeconds) {
     foreach ($key in @(@(113,60,'MAP'),@(114,61,'TYPE'),@(27,1,'DASHBOARD'))) {
       [ProbeWindow]::Key($h,$key[0],$key[1])
       Start-Sleep -Milliseconds 600
       $wait=[Diagnostics.Stopwatch]::StartNew()
       while(!$root.Current.Name.Contains($key[2])){
         if ($wait.ElapsedMilliseconds -gt 3000) { throw "Expected $($key[2]), got $($root.Current.Name)" }
         Start-Sleep -Milliseconds 50
       }
     }
     if ($cycle % 5 -eq 1) {
       $mini=Start-Process $exe -ArgumentList '--overlay' -WindowStyle Hidden -PassThru -Environment @{PROBE_PACED='1';ICED_PRESENT_MODE='no_vsync';WGPU_BACKEND='dx12';ICED_BACKEND='wgpu'}
       try {
         $miniHandle=Wait-ProbeWindow $mini
         Start-Sleep -Milliseconds 800
         if ([WindowCheck]::IsIconic($miniHandle) -or [WindowCheck]::IsZoomed($miniHandle)) {
           Write-Information "Restoring overlay before resize at cycle $cycle" -InformationAction Continue
           [void][WindowCheck]::ShowWindowAsync($miniHandle,9)
           Start-Sleep -Milliseconds 500
         }
         if (![ProbeWindow]::SetWindowPos($miniHandle,[IntPtr]::Zero,120,120,420,350,20)) { throw 'Overlay resize failed' }
         Test-ProbeWindowState overlay 420 350 $mini $miniHandle
         [ProbeWindow]::Key($miniHandle,27,1)
         if (!$mini.WaitForExit(5000) -or $mini.ExitCode -ne 0) { throw 'Overlay did not exit cleanly' }
       } finally {
         if (!$mini.HasExited) {
           [void]$mini.CloseMainWindow()
           if (!$mini.WaitForExit(5000)) { $mini.Kill() }
         }
       }
     }
   }
   foreach ($size in @(@(900,670),@(1023,720),@(1024,720),@(1440,900),@(1280,800))) {
     if (![ProbeWindow]::SetWindowPos($h,[IntPtr]::Zero,40,40,$size[0],$size[1],20)) { throw 'Resize failed' }
     Test-ProbeWindowState resize $size[0] $size[1]
     Start-Sleep -Milliseconds 300
   }
   [void][WindowCheck]::ShowWindowAsync($h,6)
   Test-ProbeWindowState minimize 0 0
   Start-Sleep -Milliseconds 500
   [void][WindowCheck]::ShowWindowAsync($h,9)
   Test-ProbeWindowState restore 1280 800
   Start-Sleep -Milliseconds 500
   if (!$p.Responding) {throw 'Window unresponsive after restore'}
   $p.Refresh()
   Write-Information "cycle=$cycle elapsed_s=$($elapsed.Elapsed.TotalSeconds) private_bytes=$($p.PrivateMemorySize64) handles=$($p.HandleCount)" -InformationAction Continue
   if ($DurationSeconds -and $cycle % 5 -eq 1) {
     $gpu=Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_$($p.Id)_%'" -ErrorAction SilentlyContinue
     if ($gpu) {
       $shared=($gpu | Measure-Object SharedUsage -Sum).Sum
       $dedicated=($gpu | Measure-Object DedicatedUsage -Sum).Sum
       Write-Information "gpu_cycle=$cycle shared_bytes=$shared dedicated_bytes=$dedicated" -InformationAction Continue
     }
   }
 } while ($cycle -lt 3 -or $elapsed.Elapsed.TotalSeconds -lt $DurationSeconds)
} finally {
 if (!$p.HasExited) {
   [void]$p.CloseMainWindow()
   if (!$p.WaitForExit(3000)) {
     $p.Kill()
     throw 'Test dashboard did not close cleanly'
   }
 }
}


