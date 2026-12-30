param([ValidatePattern('^[a-z0-9-]+$')][string]$Trial='pointer')
. "$PSScriptRoot/probe-window.ps1"
$folder=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../../docs/phase-2/$Trial"))
New-Item -ItemType Directory -Path $folder | Out-Null
if(!('ShellPointer' -as [type])){
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ShellPointer {
 [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Point point);
 public struct Point { public int X,Y; }
 [DllImport("user32.dll")] public static extern bool GetCursorPos(out Point p);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd,ref Point p);
}
"@
}
function Invoke-ShellClick([int]$x,[int]$y){
 $point=[ShellPointer+Point]::new()
 $point.X=$x
 $point.Y=$y
 if(![ShellPointer]::ClientToScreen($h,[ref]$point)){throw "Missing client"}
 if(![ProbeWindow]::SetWindowPos($h,[IntPtr](-1),0,0,0,0,67)){throw "Cannot expose test window"}
 Start-Sleep -Milliseconds 200
 if(![ShellPointer]::SetCursorPos($point.X,$point.Y)){throw "No cursor"}
 Start-Sleep -Milliseconds 150
 if([ShellPointer]::WindowFromPoint($point) -ne $h){throw "Test window occluded at $x $y"}
 $pos=$x+($y -shl 16)
 if(![ProbeWindow]::PostMessage($h,512,0,$pos)){throw "Pointer move failed"}

 if(![ProbeWindow]::PostMessage($h,513,1,$pos)){throw "Pointer down failed"}

 Start-Sleep -Milliseconds 90
 if(![ProbeWindow]::PostMessage($h,514,0,$pos)){throw "Pointer up failed"}
 Start-Sleep -Milliseconds 1100
}
function Assert-ShellView([string]$expected){
 $p.Refresh()
 $title=$p.MainWindowTitle
 if(!$title.Contains($expected)){throw "Expected $expected in $title"}
 "Passed $title"
}
$origin=[ShellPointer+Point]::new()
if(![ShellPointer]::GetCursorPos([ref]$origin)){throw "Missing desktop"}
$p=Start-Process $exe -RedirectStandardError "$folder/pointer.stderr" -ArgumentList '--shell' -PassThru -WindowStyle Hidden -Environment @{LOCALAPPDATA=$folder;WGPU_BACKEND='dx12';ICED_BACKEND='wgpu';ICED_PRESENT_MODE='no_vsync'}
try{
 $h=Wait-ProbeWindow $p
 Start-Sleep -Seconds 3
 [void][ProbeWindow]::SetForegroundWindow($h)
 Assert-ShellView 'DASHBOARD'
 Invoke-ShellClick 79 68
 Assert-ShellView 'CHAT'
 Invoke-ShellClick 289 67
 Assert-ShellView 'DASHBOARD'
 Invoke-ShellClick 367 549
 Assert-ShellView 'CAMERA FEED'
 Invoke-ShellClick 538 380
 Assert-ShellView 'DASHBOARD'
 Invoke-ShellClick 812 20
 if(![WindowCheck]::IsZoomed($h)){throw 'Maximize click failed'}
 'Maximize passed'
 Invoke-ShellClick 1832 20
 if([WindowCheck]::IsZoomed($h)){throw 'Restore click failed'}
 'Restore passed'
 Invoke-ShellClick 764 20
 if(![WindowCheck]::IsIconic($h)){throw 'Minimize click failed'}
 'Minimize passed'
 [void][WindowCheck]::ShowWindowAsync($h,9)
 Start-Sleep -Milliseconds 700
 [ProbeWindow]::Key($h,121,68)
 Start-Sleep -Milliseconds 1100
 Assert-ShellView 'Overlay'
 $rect=[WindowCheck+Rect]::new()
 [void][WindowCheck]::GetClientRect($h,[ref]$rect)
 "Mini client $($rect.right) x $($rect.bottom)"
 Invoke-ShellClick ($rect.right-51) ([int]($rect.bottom/2))
 Assert-ShellView 'DASHBOARD'
 Invoke-ShellClick 860 20
 if(!$p.WaitForExit(4000) -or $p.ExitCode -ne 0){throw 'Close failed'}
 'Close passed'
}finally{
 [void][ShellPointer]::SetCursorPos($origin.X,$origin.Y)
 if(!$p.HasExited){[void]$p.CloseMainWindow();if(!$p.WaitForExit(3000)){$p.Kill()}}
}


