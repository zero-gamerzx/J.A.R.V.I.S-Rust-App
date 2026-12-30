param([switch]$SeparateChatActions,[switch]$Foreground,[switch]$Regression,[string]$Binary="target/release/jarvis-probe.exe",[switch]$Modules,[switch]$Panels,[switch]$Workspace,[switch]$Tour,[switch]$Utility,[switch]$Hud,[switch]$WatchWindow,[switch]$Shell,[switch]$Resources,[ValidatePattern("^[a-z0-9-]+$")][string]$Trial="current",[switch]$Paced,[ValidateSet("vsync","no_vsync")][string]$Mode="vsync",[string[]]$Backends=@('dx12','vulkan'),[int]$Seconds=15,[string]$Page='dashboard',[switch]$Compact,[switch]$Wide,[switch]$Overlay)
$ErrorActionPreference='Stop'
if($Tour -and !($Utility -and $Resources -and $Shell -and $Page -eq "TASK MANAGER")){throw "Tour requires the Task Manager utility workload and resource logging"}
if ($Resources -or $Compact) { . "$PSScriptRoot/probe-window.ps1" }
$exe=Join-Path $PSScriptRoot $Binary
$outDir=Join-Path $PSScriptRoot '../../docs/phase-1'
if($Shell){
 if($Overlay -or !$Paced -or !$Wide){throw "Use -Shell with -Paced -Wide for dashboard comparison"}
 $phase=if($Regression){5}elseif($Modules){'4d'}elseif($Panels){'4c'}elseif($Workspace){'4b'}elseif($Utility){'4a'}elseif($Hud){3}else{2}
 $outDir=Join-Path $PSScriptRoot "../../docs/phase-$phase"
}
$paceTag=if($Paced){'-paced'}else{''}
$paceFlag=if($Paced){'1'}else{$null}
if($Trial -ne 'current'){
  $outDir=Join-Path $outDir $Trial
  New-Item -ItemType Directory -Force -Path $outDir | Out-Null
}
foreach($backend in $Backends){
  $suffix=if($Overlay){'overlay'}elseif($Compact){'compact'}elseif($Wide){'wide'}else{$Page}
  if($Mode -ne 'vsync'){$suffix+="-$Mode"}
  $base=[IO.Path]::GetFullPath((Join-Path $outDir "$backend-$suffix$paceTag"))
  if($Resources -or $Trial -ne 'current' -or (Test-Path -LiteralPath "$base-resources.csv")){
    foreach($extension in '.csv','.adapter','.png','.stderr','-resources.csv','-delays.csv'){
      if(Test-Path -LiteralPath "$base$extension"){throw "Existing evidence at $base$extension. Choose a fresh trial name."}
    }
  }
  $opts=@{}
  if($Overlay){$opts.ArgumentList='--overlay'}elseif($Compact){$opts.ArgumentList='--compact'}
  if($Wide){$opts.ArgumentList='--wide'}
  if($Shell){$opts.ArgumentList=@("--shell","--wide")}
  $processEnv=@{PROBE_PACED=$paceFlag;ICED_PRESENT_MODE=$Mode;WGPU_BACKEND=$backend;ICED_BACKEND='wgpu';PROBE_OUT=$base;PROBE_PAGE=$Page;PROBE_SECONDS="$Seconds"}
  if($Modules){$processEnv.MODULE_INDEX="0"}
  if($Panels){$processEnv.PANEL_SAMPLE="burst"}
  if($Workspace){$processEnv.WORKSPACE_MODE="0";$processEnv.CHAT_SAMPLE="1"}
  if($Utility){$processEnv.UTILITY_PAGE=$Page;$processEnv.UTILITY_SAMPLES="1";$processEnv.UTILITY_INDEX="1"}
  $process=Start-Process $exe -WindowStyle Hidden -PassThru @opts -Environment $processEnv -RedirectStandardError "$base.stderr"
  $timer=[Diagnostics.Stopwatch]::StartNew()
  if($Resources -or $Compact){
    Start-Sleep -Milliseconds 1700
    $h=Wait-ProbeWindow $process
    if ($Compact -and [WindowCheck]::IsZoomed($h)) {
      [void][WindowCheck]::ShowWindowAsync($h,9)
      Start-Sleep -Milliseconds 250
    }
    if ($Compact) {
      [void][ProbeWindow]::SetWindowPos($h,[IntPtr]::Zero,80,80,900,670,20)
    } elseif ($Resources -and $Wide) {
      # Keep this long-running test behind other desktop work.
      if($Foreground){
        if(![ProbeWindow]::SetWindowPos($h,[IntPtr](-1),0,0,1920,1032,64)){throw 'Cannot position pilot'}
        [void][ProbeWindow]::SetForegroundWindow($h)
      }else{
        [void][ProbeWindow]::SetWindowPos($h,[IntPtr]1,0,0,1920,1032,80)
      }
    }
  }
  if($Resources){
    if($Regression -or $Tour -or $Workspace -or $Panels -or $Modules){
      $step=0
      $route=@("TASK MANAGER","Apps","NOTES","GALLERY","PHONE","SETTINGS")
      $root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
    }
    $lastCPU=0
    $lastTime=0
    $filter="Name LIKE 'pid_$($process.Id)_%engtype_3D'"
    if($WatchWindow){$samples=[Collections.Generic.List[object]]::new()}
    while($timer.Elapsed.TotalSeconds -lt $Seconds+30){
      if($WatchWindow){
        $until=$timer.Elapsed.TotalMilliseconds+5000
        while($timer.Elapsed.TotalMilliseconds -lt $until -and !$process.WaitForExit(25)){
          $rect=[WindowCheck+Rect]::new()
          [void][WindowCheck]::GetClientRect($h,[ref]$rect)
          $samples.Add([pscustomobject]@{
            ms=$timer.ElapsedMilliseconds
            minimized=[WindowCheck]::IsIconic($h)
            width=$rect.right
            height=$rect.bottom
          })
        }
        if($process.HasExited){break}
      }elseif($Regression){
        # Keep route checks on the trial clock. GPU queries and scripted input
        # otherwise add to each wait and can push the final check past exit.
        $due=1700+5250*($step+1)
        if($process.WaitForExit([math]::Max(0,[int]($due-$timer.ElapsedMilliseconds)))){break}
        $process.Refresh()
        if($process.HasExited){break}
      }elseif($process.WaitForExit(5000)){break}
      if($Regression){
        $expected=@("DASHBOARD","TASK MANAGER","Apps","NOTES","GALLERY","TERMINAL","PHONE","SETTINGS","CHAT","MODULES")[$step%10]
        $title=$root.Current.Name
        "$($timer.ElapsedMilliseconds) $title"|Add-Content "$base-pages.txt"
        if(!$title.Contains(" | $expected | ")){throw "Expected $expected in $title"}
        if($expected -eq "DASHBOARD"){
          foreach($i in 1..4){[ProbeWindow]::Key($h,115,62);Start-Sleep -Milliseconds 80}
        }
        $traceChat=$expected -eq 'CHAT'
        if($traceChat){$sampleAt=[Diagnostics.Stopwatch]::GetTimestamp()}
        if($expected -in "Apps","TERMINAL","CHAT"){
          [ProbeWindow]::Key($h,118,65)
          if($traceChat -and $SeparateChatActions){Start-Sleep -Milliseconds 800}else{Start-Sleep -Milliseconds 180}
          if($expected -eq "TERMINAL"){[ProbeWindow]::Key($h,118,65)}
          else{
            if($traceChat){$downAt=[Diagnostics.Stopwatch]::GetTimestamp()}
            [ProbeWindow]::Key($h,34,81)
            if($traceChat -and $SeparateChatActions){Start-Sleep -Milliseconds 800}else{Start-Sleep -Milliseconds 120}
            if($traceChat){$upAt=[Diagnostics.Stopwatch]::GetTimestamp()}
            [ProbeWindow]::Key($h,33,73)
          }
        }
        if($traceChat){
          if($SeparateChatActions){Start-Sleep -Milliseconds 800}
          $modulesAt=[Diagnostics.Stopwatch]::GetTimestamp()
        }
        [ProbeWindow]::Key($h,117,64)
        if($traceChat){
          [pscustomobject]@{frequency=[Diagnostics.Stopwatch]::Frequency;sample=$sampleAt;down=$downAt;up=$upAt;modules=$modulesAt} |
            Export-Csv "$base-chat-actions.csv" -NoTypeInformation -Append
        }
        $step++
      }
      if($Panels){
        $title=$root.Current.Name
        "$($timer.ElapsedMilliseconds) $title" | Add-Content "$base-pages.txt"
        if(!$title.Contains(" | TERMINAL | ") -or !$title.Contains("lines 128")){throw "Expected terminal sample in $title"}
        [ProbeWindow]::Key($h,118,65)
      }
      if($Workspace -or $Modules){
        $title=$root.Current.Name
        $expected=@("Normal Chat","Code Workspace","Cowork")[$step%3]
        if($Modules){$expected=@("Text-to-Speech","Speech-to-Text","Translator","Digital Documentation")[$step%4]}
        "$($timer.ElapsedMilliseconds) $title" | Add-Content "$base-pages.txt"
        if(!$title.Contains(" | $expected | ")){throw "Expected $expected in $title"}
        [ProbeWindow]::Key($h,115,62)
        $step++
      }
      if($Tour){
        $title=$root.Current.Name
        $expected=$route[$step%6]
        "$($timer.ElapsedMilliseconds) $title" | Add-Content "$base-pages.txt"
        if(!$title.Contains(" | $expected | ")){throw "Expected $expected in $title"}
        if($step%6 -eq 5){[ProbeWindow]::Key($h,27,1);Start-Sleep -Milliseconds 120}
        if($step%6 -eq 3){[ProbeWindow]::Key($h,117,64);Start-Sleep -Milliseconds 120}
        [ProbeWindow]::Key($h,117,64)
        $step++
      }
      $gpu=Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -Filter $filter -ErrorAction SilentlyContinue |
        Measure-Object UtilizationPercentage -Maximum
      if(!$gpu.Count){
        $gpu=Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction Stop |
          ForEach-Object CounterSamples | Where-Object { $_.InstanceName -like "pid_$($process.Id)_*engtype_3D" -and $_.Status -le 1 } |
          Measure-Object CookedValue -Maximum
        # Per-process counters disappear when the timed probe exits during a query.
        if($process.HasExited){break}
        if(!$gpu.Count){throw 'Missing GPU engine counter'}
      }
      $process.Refresh()
      if($process.HasExited){break}
      $rect=[WindowCheck+Rect]::new()
      [void][WindowCheck]::GetClientRect($h,[ref]$rect)
      $now=$timer.Elapsed.TotalSeconds
      $cpu=$process.TotalProcessorTime.TotalSeconds
      [pscustomobject]@{
        minimized=[WindowCheck]::IsIconic($h)
        width=$rect.right
        height=$rect.bottom
        elapsed_s=[math]::Round($now,3)
        cpu_pct=[math]::Round(100*($cpu-$lastCPU)/($now-$lastTime)/[Environment]::ProcessorCount,2)
        gpu_3d_pct=$gpu.Maximum
        working_mib=[math]::Round($process.WorkingSet64/1MB,2)
        private_mib=[math]::Round($process.PrivateMemorySize64/1MB,2)
      } | Export-Csv "$base-resources.csv" -NoTypeInformation -Append
      $lastCPU=$cpu
      $lastTime=$now
    }
  }
  if($WatchWindow -and $Resources){$samples | Export-Csv "$base-window.csv" -NoTypeInformation}
  if(!$process.WaitForExit([math]::Max(0,[int](($Seconds+32)*1000-$timer.ElapsedMilliseconds)))){Stop-Process -Id $process.Id; throw "Timeout $backend"}
  if($process.ExitCode -ne 0){Get-Content "$base.stderr" -First 25;throw "Failed $backend"}
  if((Get-Item "$base.stderr").Length -eq 0){Remove-Item -LiteralPath "$base.stderr"}
  Get-Content "$base.adapter"
  $times=@(Import-Csv "$base.csv" | ForEach-Object {[double]$_.redraw_ms})
  $dt=@(for($i=1;$i -lt $times.Count;$i++){$times[$i]-$times[$i-1]}) | Sort-Object
  if($times.Count -gt 1){
    [PSCustomObject]@{Backend=$backend;Samples=$times.Count;Hz=1000*($times.Count-1)/($times[-1]-$times[0]);P95=$dt[[Math]::Ceiling($dt.Count*0.95)-1];Max=$dt[-1]}
  }
}



