$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
if(!('ProbeWindow' -as [type])){
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class ProbeWindow {
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Pt point);
 [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint dx,uint dy,uint data,UIntPtr extra);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,int msg,int key,int data);
 [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr h);
 [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr h,IntPtr dc);
 [DllImport("gdi32.dll")] public static extern uint GetPixel(IntPtr dc,int x,int y);
 [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int height,uint flags);
 [StructLayout(LayoutKind.Sequential)] public struct Pt {public int x,y;}
 [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h,ref Pt pt);
 public static Pt pt;
 public static void Locate(IntPtr h){pt=new Pt{x=15,y=15};ClientToScreen(h,ref pt);}
 public static bool White(IntPtr dc){return GetPixel(dc,pt.x,pt.y)==0xffffff;}
 public static void Key(IntPtr h,int key,int scan){
  PostMessage(h,256,key,1|(scan<<16));
  PostMessage(h,257,key,unchecked((int)0xc0000001)|(scan<<16));
 }
}
"@
}
$exe=Join-Path $PSScriptRoot 'target/release/jarvis-probe.exe'


if (!('WindowCheck' -as [type])) {
 Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WindowCheck {
 [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
 [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hwnd);
 [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr hwnd);
 [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr hwnd, int command);
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd, out Rect rect);
 [StructLayout(LayoutKind.Sequential)] public struct Rect { public int left,top,right,bottom; }
}
"@
}

function Get-ProbeHandle($Process) {
 $condition=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ProcessIdProperty,$Process.Id)
 $windows=[System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children,$condition)
 foreach ($item in $windows) {
   if ($item.Current.Name -like 'JARVIS Rust GPU probe*' -or $item.Current.Name -like 'JARVIS Desktop | *') {return [IntPtr]$item.Current.NativeWindowHandle}
 }
 throw 'Probe window unavailable'
}


function Wait-ProbeWindow($target) {
 $startup=[Diagnostics.Stopwatch]::StartNew()
 do {
   if ($target.HasExited) { throw "Probe exited during startup with code $($target.ExitCode)" }
   try { return Get-ProbeHandle $target }
   catch {
     if ($_.Exception.Message -ne 'Probe window unavailable') { throw }
     Start-Sleep -Milliseconds 250
   }
 } while ($startup.Elapsed.TotalSeconds -lt 15)
 throw "No probe window for PID $($target.Id) within 15 seconds"
}

