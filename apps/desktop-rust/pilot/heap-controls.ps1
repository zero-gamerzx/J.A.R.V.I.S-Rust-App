param([ValidateSet('vsync','no_vsync')][string]$PresentMode='no_vsync',[string]$BuildDir='target/release',[switch]$Sizes,[switch]$Blank,[ValidateSet('dx12','vulkan')][string]$Backend='dx12')
. "$PSScriptRoot/../probe-window.ps1"
if($Blank -and !$Sizes){throw "Blank control requires the histogram example"}
$work=(New-Item -ItemType Directory "$PSScriptRoot/../target/memory-$([guid]::NewGuid())").FullName
$exe=if($Sizes){'heap_sizes'}else{'allocations'}
$arg=if($Blank){'--blank'}else{'--shell'}
"Samples $work"
$child=Start-Process "$PSScriptRoot/../$BuildDir/examples/$exe.exe" -PassThru -WindowStyle Hidden -ArgumentList $arg -Environment @{LOCALAPPDATA=$work;WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';ICED_PRESENT_MODE=$PresentMode} -RedirectStandardError "$work/heap.csv" -RedirectStandardOutput "$work/close.log"
try{
 $handle=Wait-ProbeWindow $child
 $root=[System.Windows.Automation.AutomationElement]::FromHandle($handle)
 Start-Sleep -Seconds 8
 foreach($mode in 'idle','resize','resize','resize','minimize','minimize','minimize','inspect','inspect','idle'){
  if($Sizes -and $mode -eq 'minimize'){break}
  if($mode -eq 'resize'){
   foreach($n in 1..75){
    foreach($size in @(@(400,620),@(900,670),@(1024,720),@(1280,800))){
     if(![ProbeWindow]::SetWindowPos($handle,[IntPtr]::Zero,50,50,$size[0],$size[1],20)){throw 'Resize failed'}
     Start-Sleep -Milliseconds 75
    }
   }
  }
  if($mode -eq 'minimize'){
   foreach($n in 1..75){
    [void][WindowCheck]::ShowWindowAsync($handle,6)
    Start-Sleep -Milliseconds 160
    [void][WindowCheck]::ShowWindowAsync($handle,4)
    Start-Sleep -Milliseconds 220
   }
  }
  if($mode -eq 'inspect'){
   for($i=0;$i -lt 6000;$i++){
    if(!$root.Current.Name.Contains('DASHBOARD')){throw "Missing title"}
   }
  }
  Start-Sleep -Seconds 6
  $child.Refresh()
  if($child.HasExited){throw "Diagnostic exited early"}
  "$mode $($child.PrivateMemorySize64) $(Get-Content "$work/heap.csv" -Tail 1)"
 }
}finally{
 if(!$child.HasExited -and $handle){[void][ProbeWindow]::PostMessage($handle,16,0,0)}
 if(!$child.WaitForExit(12000) -or $child.ExitCode){throw "Diagnostic shutdown failed"}
}


if($Blank){Get-Content "$work/close.log"}
