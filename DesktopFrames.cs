using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using Microsoft.Web.WebView2.Core;
using Microsoft.Win32.SafeHandles;

sealed partial class Awesomo3000 {
 const int WidthPx=452,HeightPx=312,BufferBytes=WidthPx*HeightPx*4;
 [StructLayout(LayoutKind.Sequential)] struct BitmapHeader {
  public int Size,Width,Height;
  public ushort Planes,Bits;
  public uint Compression,ImageSize;
  public int Horizontal,Vertical,Colors,Important;
 }
 [DllImport("gdi32.dll")] static extern IntPtr CreateDIBSection(IntPtr dc,ref BitmapHeader info,uint usage,out IntPtr pixels,IntPtr section,uint offset);
 [DllImport("kernel32.dll",EntryPoint="RtlMoveMemory")] static extern void CopyPixels(IntPtr dst,IntPtr src,UIntPtr size);
 CoreWebView2SharedBuffer shared;
 IntPtr dc,dib,oldBitmap,pixels;
 bool bufferReady;
 void InitFrames(){
  try{
   var core=web.CoreWebView2;
   shared=core.Environment.CreateSharedBuffer(BufferBytes);
   var info=new BitmapHeader{Size=Marshal.SizeOf(typeof(BitmapHeader)),Width=WidthPx,Height=-HeightPx,Planes=1,Bits=32};
   dc=CreateCompatibleDC(IntPtr.Zero);
   dib=CreateDIBSection(dc,ref info,0,out pixels,IntPtr.Zero,0);
   if(dc==IntPtr.Zero||dib==IntPtr.Zero)throw new InvalidOperationException("Could not allocate the desktop frame.");
   oldBitmap=SelectObject(dc,dib);
   core.PostSharedBufferToScript(shared,CoreWebView2SharedBufferAccess.ReadWrite,"{}");
  }catch(NotImplementedException){StartFrames();} // Legacy WebView2 uses PNG messages.
  catch(NotSupportedException){StartFrames();}
 }
 void DisposeFrames(){
  if(frameWait!=null)frameWait.Unregister(null);
  if(deadline!=null)deadline.Dispose();
  if(shared!=null)shared.Dispose();
  if(oldBitmap!=IntPtr.Zero)SelectObject(dc,oldBitmap);
  if(dib!=IntPtr.Zero)DeleteObject(dib);
  if(dc!=IntPtr.Zero)DeleteDC(dc);
  frameWait=null;deadline=null;shared=null;bufferReady=false;
  oldBitmap=dib=dc=pixels=IntPtr.Zero;
 }
 void Present(IntPtr source,int offset){
  Point dst=test?new Point(-16000,-16000):new Point(home.X-226+offset,home.Y-264);
  Point zero=Point.Empty;Size size=new Size(WidthPx,HeightPx);var blend=new Blend{alpha=255,format=1};
  if(!UpdateLayeredWindow(Handle,IntPtr.Zero,ref dst,ref size,source,ref zero,0,ref blend,2))throw new Exception("Windows could not draw the transparent layer.");
  count++;
 }
 void PresentShared(int offset){
  CopyPixels(pixels,shared.Buffer,(UIntPtr)BufferBytes);
  Present(dc,offset);
  if(test&&!benchmark)using(var bmp=new Bitmap(WidthPx,HeightPx,4*WidthPx,PixelFormat.Format32bppPArgb,pixels))Check(bmp,offset);
 }

 // A one-shot deadline keeps frames evenly spaced without a busy loop.
 // The next request is scheduled only after Windows has consumed this frame.
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode)] static extern SafeWaitHandle CreateWaitableTimerEx(IntPtr security,string name,uint flags,uint access);
 [DllImport("kernel32.dll")] static extern bool SetWaitableTimer(SafeWaitHandle timer,ref long due,int period,IntPtr callback,IntPtr state,bool resume);
 sealed class Deadline : System.Threading.WaitHandle {
  public Deadline(){
   SafeWaitHandle=CreateWaitableTimerEx(IntPtr.Zero,null,2,0x100002);
   if(SafeWaitHandle.IsInvalid)SafeWaitHandle=CreateWaitableTimerEx(IntPtr.Zero,null,0,0x100002);
  }
 }
 Deadline deadline;
 System.Threading.RegisteredWaitHandle frameWait;
 double target;
 int frameRate=60;
 void StartFrames(){
  ready=true;
  ApplyPreferences();
  Post("agent|"+agentSource);
  // Show assistant starts with a fresh renderer. Enter directly from the
  // nearest edge instead of displaying an idle frame at the saved position.
  if(parkedFetch&&queuedAction?.StartsWith("act|")==true&&queuedAction!="act|Fetch")
   Post("arrive|"+queuedAction.Substring(4));
  else Post(action=="Hidden"&&queuedAction=="act|Idle"?"arrive":queuedAction??(benchmark?"act|Typing":"act|Celebrating"));
  parkedFetch=false;
  queuedAction=null;Touch();
  visibilityMenu.Enabled=true;visibilityMenu.Text="Hide assistant";
  if(!Visible)Show();
  timer.Interval=16;
  deadline=new Deadline();
  if(!deadline.SafeWaitHandle.IsInvalid){
   frameWait=System.Threading.ThreadPool.RegisterWaitForSingleObject(deadline,(state,timeout)=>{
    try{BeginInvoke(new Action(RequestFrame));}catch(InvalidOperationException){}
   },null,System.Threading.Timeout.Infinite,false);
   timer.Interval=1000;
  }
  target=clock.Elapsed.TotalMilliseconds;
  RequestFrame();
 }
 void Pace(){
  if(!timer.Enabled)return;
  if(frameWait==null){timer.Interval=Math.Max(16,1000/(held?60:frameRate));return;}
  double now=clock.Elapsed.TotalMilliseconds;
  double interval=1000.0/(held?60:frameRate);
  if(target>now+interval)target=now;
  target+=interval;
  if(target<now)target=now;
  long due=-(long)Math.Max(1,(target-now)*10000);
  if(!SetWaitableTimer(deadline.SafeWaitHandle,ref due,0,IntPtr.Zero,IntPtr.Zero,false)){
   frameWait.Unregister(null);frameWait=null;timer.Interval=16;
  }
 }
}
