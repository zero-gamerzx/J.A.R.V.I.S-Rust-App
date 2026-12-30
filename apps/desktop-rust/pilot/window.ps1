Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class PilotWindow {
 delegate bool Visit(IntPtr h, IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumWindows(Visit f,IntPtr arg);
 [DllImport("user32.dll")] static extern int GetWindowThreadProcessId(IntPtr h,out int id);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h,StringBuilder text,int n);
 public static IntPtr Find(int pid){
  IntPtr found=IntPtr.Zero;
  EnumWindows((h,arg)=>{
   GetWindowThreadProcessId(h,out int id);
   if(id==pid){
    var text=new StringBuilder(256);
    GetWindowText(h,text,256);
    if(text.ToString()=="JARVIS Desktop") found=h;
   }
   return true;
  },IntPtr.Zero);
  return found;
 }
}
"@
