param([string]$Binary="target/release/jarvis-probe.exe",[ValidateSet('vsync','no_vsync')][string]$PresentMode='no_vsync',[switch]$VerifyPixels,[switch]$Wide,[Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Trial,[ValidateSet('cadence','switch','type','scroll','drag')][string]$Case,[int]$Count=30,[int]$Seconds=60,[ValidateSet('dx12','vulkan')][string]$Backend='dx12')
. "$PSScriptRoot/../probe-window.ps1"
Add-Type -AssemblyName System.Windows.Forms
$folder=(New-Item -ItemType Directory "$PSScriptRoot/../../../docs/phase-6a/perf/$Trial").FullName
$vars=@{LOCALAPPDATA=$folder;WGPU_BACKEND=$Backend;ICED_BACKEND='wgpu';ICED_PRESENT_MODE=$PresentMode;PROBE_OUT=$null;HUD_POSE=$null}
if($Case -ne 'cadence'){
 $vars.PROBE_OUT="$folder/probe";$vars.HUD_POSE='5';$vars.PROBE_SECONDS='120'
 if($Case -ne 'switch'){$vars.MODULE_INDEX='0'}
 $Seconds=5+[Math]::Ceiling($Count*0.4)
}
$region=switch($Case){
 'cadence'{560,300,160,128}
 'switch'{240,51,104,31}
 'type'{664,254,57,20}
 'scroll'{40,130,500,68}
 'drag'{1188,345,36,21}
}
function Send-ProbeMouse($message,$key,$x,$y){
 if(![ProbeWindow]::PostMessage($h,$message,$key,($x+($y -shl 16)))){throw 'mouse event failed'}
}
$origin=[Windows.Forms.Cursor]::Position
if($Wide -and $Case -ne 'cadence'){throw 'Wide capture only supports cadence'}
if($Wide){$region=880,416,160,128}
$launch=if($Wide){'--shell --wide'}elseif($Case -eq 'scroll'){'--shell'}else{'--shell --fixture-size'}
$p=Start-Process "$PSScriptRoot/../$Binary" -ArgumentList $launch -PassThru -WindowStyle Hidden -Environment $vars -RedirectStandardError "$folder/app.stderr"
try{
 $h=Wait-ProbeWindow $p
 [void][ProbeWindow]::SetWindowPos($h,[IntPtr](-1),0,0,0,0,3)
 [void][ProbeWindow]::SetForegroundWindow($h)
 Start-Sleep -Seconds 4
 # The window handle may exist before the renderer is ready to accept focus.
 if([ProbeWindow]::GetForegroundWindow() -ne $h){
  # Activate only the verified blank title bar of this disposable pilot.
  $titlePoint=[ProbeWindow+Pt]::new()
  $titlePoint.x=150
  $titlePoint.y=19
  if(![ProbeWindow]::ClientToScreen($h,[ref]$titlePoint)){throw 'Missing pilot title bar'}
  $at=[Drawing.Point]::new($titlePoint.x,$titlePoint.y)
  $before=[Windows.Forms.Cursor]::Position
  try{
   [Windows.Forms.Cursor]::Position=$at
   Start-Sleep -Milliseconds 150
   if([Windows.Forms.Cursor]::Position -ne $at -or [ProbeWindow]::WindowFromPoint($titlePoint) -ne $h){throw 'Pilot title bar occluded'}
   [ProbeWindow]::mouse_event(6,0,0,0,[UIntPtr]::Zero)
   Start-Sleep -Milliseconds 300
  }finally{if([Windows.Forms.Cursor]::Position -eq $at){[Windows.Forms.Cursor]::Position=$before}}
 }
 if([ProbeWindow]::GetForegroundWindow() -ne $h){
  throw 'Pilot not focused before input'
 }
 $pt=[ProbeWindow+Pt]::new()
 if(![ProbeWindow]::ClientToScreen($h,[ref]$pt)){throw 'origin'}
 $rect=[WindowCheck+Rect]::new()
 [void][WindowCheck]::GetClientRect($h,[ref]$rect)
 $expected=if($Wide){1920,1032}elseif($Case -eq 'scroll'){900,670}else{1280,800}
 if($rect.right -ne $expected[0] -or $rect.bottom -ne $expected[1]){throw "unexpected client size $($rect.right)x$($rect.bottom)"}
 # 1280 x 800 module fixture, speech rate slider center and editor text.
 $sliderY=385
 $x=if($Case -eq 'drag'){1056}else{468}
 $y=if($Case -eq 'drag'){$sliderY}elseif($Case -eq 'scroll'){210}else{321}
 if($Case -in 'drag','scroll','type'){
  [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(($pt.x+$x),($pt.y+$y))
  Start-Sleep -Milliseconds 250
  Send-ProbeMouse 512 0 $x $y
  if($Case -ne 'scroll'){Send-ProbeMouse 513 1 $x $y}
  if($Case -eq 'type'){Send-ProbeMouse 514 0 $x $y}
 }
 $argsList=@($h.ToInt64(),($pt.x+$region[0]),($pt.y+$region[1]),$region[2],$region[3],$Seconds)
 $dirty=if($Case -eq 'cadence' -and !$VerifyPixels){'1'}else{$null}
 $monitor=Start-Process "$PSScriptRoot/../target/vkprobe/debug/display.exe" -Environment @{DIRTY_ONLY=$dirty} -ArgumentList $argsList -WindowStyle Hidden -PassThru -RedirectStandardOutput "$folder/display.csv" -RedirectStandardError "$folder/display.stderr"
 [Diagnostics.Stopwatch]::Frequency|Set-Content "$folder/frequency"
 if($Case -ne 'cadence'){
  Start-Sleep -Seconds 2
  $events=for($i=0;$i -lt $Count;$i++){
   if($monitor.HasExited){throw 'monitor stopped'}
   $even=$i%2 -eq 0
   $start=[Diagnostics.Stopwatch]::GetTimestamp()
   switch($Case){
    'type'{if($even){[void][ProbeWindow]::PostMessage($h,256,88,0x2d0001);[void][ProbeWindow]::PostMessage($h,258,120,0x2d0001);[void][ProbeWindow]::PostMessage($h,257,88,-1070792703)}else{[ProbeWindow]::Key($h,8,14)}}
    'switch'{if($even){[ProbeWindow]::Key($h,117,64)}else{[ProbeWindow]::Key($h,27,1)}}
    'drag'{if($even){Send-ProbeMouse 512 1 1170 $sliderY}else{Send-ProbeMouse 512 1 1056 $sliderY}}
    'scroll'{$delta=if($even){-120}else{120};Send-ProbeMouse 522 ($delta -shl 16) ($pt.x+$x) ($pt.y+$y)}
   }
   Start-Sleep -Milliseconds 310
   $p.Refresh()
   [pscustomobject]@{qpc=$start;title=$p.MainWindowTitle}
  }
  $events|Export-Csv "$folder/events.csv" -NoTypeInformation
  if($Case -eq 'drag'){Send-ProbeMouse 514 0 $x $y}
 }
 if(!$monitor.WaitForExit(($Seconds+10)*1000) -or $monitor.ExitCode){throw 'monitor failed'}
}finally{
 if(!$p.HasExited){[void][ProbeWindow]::PostMessage($p.MainWindowHandle,16,0,0);[void]$p.WaitForExit(10000)}
 if($Case -in 'type','drag','scroll'){[Windows.Forms.Cursor]::Position=$origin}
}
