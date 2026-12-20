using System;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using System.Windows.Forms;

sealed partial class Awesomo3000 {
 ToolStripItem exitItem;
 volatile bool shuttingDown;
 bool exitRequested;

 void RequestExit(){
  if(exitRequested||shuttingDown)return;
  exitRequested=true;
  tray.Visible=false;
  // Let the tray click or WebView callback unwind before disposing its sender.
  BeginInvoke(new Action(()=>{
   if(shuttingDown)return;
   foreach(Form dialog in Application.OpenForms.Cast<Form>().ToArray())
    if(dialog.Modal)dialog.Close();
   Close();
  }));
 }

 void Shutdown(){
  if(shuttingDown)return;
  shuttingDown=true;
  ready=busy=leaving=false;
  var renderer=web;web=null;
  var smallIcon=tray.Icon;
  var appIcon=Icon;
  // A stale Excel connection or a crashed renderer must not skip later cleanup.
  void Release(Action cleanup){
   try{cleanup();}
   catch(Exception ex){
    Trace.WriteLine(ex);
    if(test){Environment.ExitCode=1;System.IO.File.AppendAllText("smoke.txt","\nShutdown failed: "+ex);}
   }
  }
  Release(()=>tray.Visible=false);
  Release(tray.Dispose);
  Release(timer.Dispose);
  Release(fetchWake.Dispose);
  Release(()=>listener?.Dispose());
  Release(StopAlerts);
  Release(()=>WatchPower(false));
  Release(DisposeFrames);
  Release(()=>renderer?.Dispose());
  Release(backend.Dispose);
  Release(()=>panel?.Dispose());
  Release(Detach);
  Release(menu.Dispose);
  Release(()=>smallIcon?.Dispose());
  Release(()=>appIcon?.Dispose());
 }
}

// An unnamed Windows job contains only this instance and the processes it
// launches. Existing Edge, Excel and agent processes are never added to it.
static class DesktopLifetime {
 const uint KillOnJobClose=0x2000;
 const int ExtendedLimitInformation=9,BasicAccountingInformation=1;
 [StructLayout(LayoutKind.Sequential)] struct Limits {
  public long ProcessTime,JobTime;
  public uint Flags;
  public UIntPtr MinWorkingSet,MaxWorkingSet;
  public uint ProcessLimit;
  public UIntPtr Affinity;
  public uint Priority,Scheduling;
  public ulong ReadOps,WriteOps,OtherOps,ReadBytes,WriteBytes,OtherBytes;
  public UIntPtr ProcessMemory,JobMemory,PeakProcessMemory,PeakJobMemory;
 }
 [StructLayout(LayoutKind.Sequential)] struct Accounting {
  public long User,Kernel,PeriodUser,PeriodKernel;
  public uint Faults,Total,Active,Terminated;
 }
 [DllImport("kernel32.dll")] static extern IntPtr CreateJobObjectW(IntPtr attributes,IntPtr name);
 [DllImport("kernel32.dll")] static extern bool SetInformationJobObject(IntPtr job,int kind,ref Limits info,int bytes);
 [DllImport("kernel32.dll")] static extern bool AssignProcessToJobObject(IntPtr job,IntPtr process);
 [DllImport("kernel32.dll")] static extern bool QueryInformationJobObject(IntPtr job,int kind,out Accounting info,int bytes,IntPtr returned);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
 static IntPtr job;
 public static void Bind(){
  var handle=CreateJobObjectW(IntPtr.Zero,IntPtr.Zero);
  if(handle==IntPtr.Zero)return;
  var limits=new Limits{Flags=KillOnJobClose};
  if(!SetInformationJobObject(handle,ExtendedLimitInformation,ref limits,Marshal.SizeOf<Limits>())||
     !AssignProcessToJobObject(handle,new IntPtr(-1))){
   CloseHandle(handle);return; // A restrictive parent job may prohibit nesting.
  }
  // The host itself belongs to the job. Windows must close this non-inheritable
  // handle at process exit, never via Dispose or a finalizer while we are alive.
  job=handle;
 }
 public static void WaitForChildren(){
  // Allow WebView2 to flush its profile normally. Job closure is a fallback
  // for a stuck child or an abrupt host exit.
  var elapsed=Stopwatch.StartNew();
  while(job!=IntPtr.Zero&&elapsed.ElapsedMilliseconds<2500&&
        QueryInformationJobObject(job,BasicAccountingInformation,out var info,Marshal.SizeOf<Accounting>(),IntPtr.Zero)&&info.Active>1)
   System.Threading.Thread.Sleep(20);
 }
}
