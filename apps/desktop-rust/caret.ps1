. "$PSScriptRoot/probe-window.ps1"
$base=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../../docs/phase-1/caret'))
$process=Start-Process $exe -WindowStyle Hidden -PassThru -RedirectStandardOutput "$base.result" -Environment @{WGPU_BACKEND='dx12';ICED_BACKEND='wgpu';PROBE_PAGE='type';PROBE_OUT=$base;PROBE_SECONDS='5'}
Start-Sleep -Seconds 4
$process.Refresh()
$h=$process.MainWindowHandle
if(!$h.ToInt64() -or $process.MainWindowTitle -notlike 'JARVIS Rust GPU probe*'){throw 'Probe unavailable'}
[void][ProbeWindow]::SetForegroundWindow($h);[void][ProbeWindow]::SetWindowPos($h,[IntPtr](-1),0,0,0,0,3)
$root=[System.Windows.Automation.AutomationElement]::FromHandle($h)
$controls=$root.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition)
"Type panel UI Automation descendants $($controls.Count)"
# Tab to first field, type ac, move left, insert b, Tab, type def.
foreach($key in @(@(9,15),@(65,30),@(67,46),@(37,75),@(66,48),@(9,15),@(68,32),@(69,18),@(70,33))){
 [void][ProbeWindow]::PostMessage($h,256,$key[0],1+($key[1] -shl 16))
 if($key[0] -ge 65){[void][ProbeWindow]::PostMessage($h,258,($key[0]+32),1+($key[1] -shl 16))}
 Start-Sleep -Milliseconds 35
 [void][ProbeWindow]::PostMessage($h,257,$key[0],1+($key[1] -shl 16))
 Start-Sleep -Milliseconds 220
}
Start-Sleep -Milliseconds 250
Add-Type -AssemblyName System.Drawing
[ProbeWindow]::Locate($h)
$pt=[ProbeWindow]::pt
$bmp=[Drawing.Bitmap]::new(155,230)
$gfx=[Drawing.Graphics]::FromImage($bmp)
try {
 $gfx.CopyFromScreen($pt.x+2,$pt.y+165,0,0,$bmp.Size)
 $count=0
 foreach($x in 3..80){foreach($y in 60..92){if($bmp.GetPixel($x,$y).R -gt 140){$count++}}}
 if($process.HasExited -or $count -lt 40){throw "Editor not visible"}
 $bmp.Save("$base-live.png",[Drawing.Imaging.ImageFormat]::Png)
 "Live multiline bright pixel count $count"
} finally {$gfx.Dispose();$bmp.Dispose()}
if(!$process.WaitForExit(10000)){throw "Caret test timed out"}
if(!(Select-String -Quiet -SimpleMatch 'Input matches: true. Editor matches: true' "$base.result")){throw "Text did not match"}








