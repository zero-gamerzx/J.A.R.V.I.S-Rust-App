using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Text;

// Disposable Windows AppContainer, empty capability list. No firewall changes.
public static class OfflinePilot {
 [StructLayout(LayoutKind.Sequential)]
 struct Caps { public IntPtr sid, capabilities; public uint count,reserved; }
 [StructLayout(LayoutKind.Sequential)]
 struct Startup {
  public int cb;
  public IntPtr reserved,desktop,title;
  public uint x,y,w,h,cx,cy,fill,flags;
  public ushort show,unused;
  public IntPtr buffer,input,output,error,attributes;
 }
 [StructLayout(LayoutKind.Sequential)]
 struct Info { public IntPtr process,thread; public int pid,tid; }
 [DllImport("userenv.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 static extern int CreateAppContainerProfile(string name,string display,string description,IntPtr caps,uint count,out IntPtr sid);
 [DllImport("userenv.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 static extern int DeleteAppContainerProfile(string name);
 [DllImport("advapi32.dll")] static extern IntPtr FreeSid(IntPtr sid);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool InitializeProcThreadAttributeList(IntPtr list,int count,int flags,ref IntPtr size);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool UpdateProcThreadAttribute(IntPtr list,int flags,IntPtr key,ref Caps value,IntPtr size,IntPtr previous,IntPtr returned);
 [DllImport("kernel32.dll")] static extern void DeleteProcThreadAttributeList(IntPtr list);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]
 static extern bool CreateProcess(string app,StringBuilder args,IntPtr pa,IntPtr ta,bool inherit,uint flags,IntPtr env,string cwd,ref Startup si,out Info pi);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
 static IntPtr sid;
 static string name;
 public static string Create(){
  name="JarvisPilot"+Guid.NewGuid().ToString("N");
  Marshal.ThrowExceptionForHR(CreateAppContainerProfile(name,name,name,IntPtr.Zero,0,out sid));
  return new SecurityIdentifier(sid).Value;
 }
 public static void Remove(){
  FreeSid(sid);
  Marshal.ThrowExceptionForHR(DeleteAppContainerProfile(name));
 }
 public static Process Start(string exe,string args,string cwd){
  IntPtr n=IntPtr.Zero;
  InitializeProcThreadAttributeList(IntPtr.Zero,1,0,ref n);
  var list=Marshal.AllocHGlobal(n);
  bool ready=false;
  try{
   if(!(ready=InitializeProcThreadAttributeList(list,1,0,ref n)))throw new Win32Exception();
   var caps=new Caps{sid=sid};
   if(!UpdateProcThreadAttribute(list,0,(IntPtr)0x20009,ref caps,(IntPtr)Marshal.SizeOf<Caps>(),IntPtr.Zero,IntPtr.Zero))throw new Win32Exception();
   var si=new Startup{cb=Marshal.SizeOf<Startup>(),attributes=list,flags=1};
   if(!CreateProcess(exe,new StringBuilder("\""+exe+"\" "+args),IntPtr.Zero,IntPtr.Zero,false,0x80000,IntPtr.Zero,cwd,ref si,out var pi))throw new Win32Exception();
   try{return Process.GetProcessById(pi.pid);}
   finally{CloseHandle(pi.thread);CloseHandle(pi.process);}
  }finally{
   if(ready)DeleteProcThreadAttributeList(list);
   Marshal.FreeHGlobal(list);
  }
 }
}
