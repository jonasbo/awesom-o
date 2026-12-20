using System;
using System.IO;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using Excel=Microsoft.Office.Interop.Excel;

sealed partial class Awesomo3000 : Form {
 [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] static extern bool UpdateLayeredWindow(IntPtr hwnd,IntPtr dst,ref Point location,ref Size size,IntPtr src,ref Point origin,int color,ref Blend blend,int flags);
 [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
 [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr dc,IntPtr obj);
 [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr obj);
 [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
 [StructLayout(LayoutKind.Sequential, Pack=1)] struct Blend {public byte op,flags,alpha,format;}
 protected override CreateParams CreateParams {get{var p=base.CreateParams;p.ExStyle|=0x80000|0x80|0x8000000;return p;}}
 protected override bool ShowWithoutActivation {get{return true;}}
 readonly Form backend=new Form {ShowInTaskbar=false,FormBorderStyle=FormBorderStyle.None,Opacity=0,Size=new Size(452,312),StartPosition=FormStartPosition.Manual,Location=new Point(-16000,-16000)};
 WebView2 web;
 readonly Timer timer=new Timer {Interval=15};
 readonly ContextMenuStrip menu=new ContextMenuStrip();
 readonly NotifyIcon tray=new NotifyIcon();
 readonly string folder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Awesomo3000");
 readonly bool test,benchmark;
 readonly DateTime opened=DateTime.UtcNow;
 DateTime lastFrame=DateTime.UtcNow,until=DateTime.MinValue;
 bool ready,busy,held,moved;
 int count;
 string action="Idle";
 Point home,down,oldHome,previousMouse;
 Rectangle travelBounds;
 const int ExitMargin=120;
 protected override void WndProc(ref Message message){
  if(message.Msg==0x007E)travelBounds=Rectangle.Empty; // WM_DISPLAYCHANGE
  base.WndProc(ref message);
 }
 Excel.Application excel;
 ToolStripMenuItem excelMenu;
 [STAThread] static void Main(string[] args){
  SetProcessDPIAware();Application.EnableVisualStyles();
  bool benchmark=Array.IndexOf(args,"--benchmark")>=0;
  bool test=benchmark||Array.IndexOf(args,"--test")>=0;
  bool first;
  using(var guard=new System.Threading.Mutex(true,test?"Local\\Awesomo3000Test":"Local\\Awesomo3000",out first)){
   if(!first)return;
   DesktopLifetime.Bind();
   using var app=new Awesomo3000(test,benchmark,test&&!benchmark&&Array.IndexOf(args,"--exit-hidden")>=0);
   try{Application.Run(app);}
   finally{app.Shutdown();DesktopLifetime.WaitForChildren();}
  }
 }
 Awesomo3000(bool isTest,bool measure,bool exitHidden){
  testHiddenExit=exitHidden;
  benchmark=measure;
  test=isTest;Text="AWESOM-O 3000";FormBorderStyle=FormBorderStyle.None;ShowInTaskbar=false;
  StartPosition=FormStartPosition.Manual;TopMost=true;Size=new Size(452,312);
  if(test)folder=Path.Combine(Path.GetTempPath(),"Awesomo3000Smoke");
  Directory.CreateDirectory(folder);
  ResetPosition();
  try{
   var position=File.ReadAllLines(Path.Combine(folder,"position.txt"));
   home=new Point(int.Parse(position[0]),int.Parse(position[1]));
   if(!Screen.FromPoint(home).WorkingArea.Contains(home))ResetPosition();
  }catch(Exception){}
  Location=new Point(-16000,-16000);
  Shown+=Start;timer.Tick+=Tick;fetchWake.Tick+=(s,e)=>CheckFetchWake();
  MouseDown+=(s,e)=>{if(e.Button==MouseButtons.Left){Touch();held=true;down=Cursor.Position;oldHome=home;Capture=true;}};
  MouseMove+=(s,e)=>{
   if(!held)return;
   var pos=Cursor.Position;int dx=pos.X-down.X,dy=pos.Y-down.Y;
   if(!moved&&Math.Abs(dx)+Math.Abs(dy)<5)return;
   if(!moved){Post("lift");moved=true;}
   home=new Point(oldHome.X+dx,oldHome.Y+dy);
  };
  MouseUp+=(s,e)=>{
   if(!held)return;
   held=false;Capture=false;
   if(moved){
    var area=Screen.FromPoint(home).WorkingArea;
    home=new Point(Math.Max(area.Left+84,Math.Min(area.Right-84,home.X)),Math.Max(area.Top+232,Math.Min(area.Bottom-12,home.Y)));
    File.WriteAllLines(Path.Combine(folder,"position.txt"),new[]{home.X.ToString(),home.Y.ToString()});
    Post("land");moved=false;
   }else if(!paused&&board.Top!=null&&board.Top.Waiting)FocusAgent(board.Top);
   else if(action=="Sleep"||action=="Waiting"||action=="Warning"||action=="Attention"||e.Clicks>1)Post("tap");
  };
  MouseDoubleClick+=(s,e)=>{if(e.Button==MouseButtons.Left)Post("tap");};
  FormClosed+=(s,e)=>Shutdown();
  backend.FormClosing+=(s,e)=>{if(!shuttingDown&&e.CloseReason==CloseReason.UserClosing){e.Cancel=true;RequestExit();}};
 }
 void ResetPosition(){var area=Screen.PrimaryScreen.WorkingArea;home=new Point(area.Right-137,area.Bottom-35);}
 void Fail(string error){
  if(shuttingDown)return;
  if(test){File.WriteAllText(benchmark?"benchmark.txt":"smoke.txt",error);Environment.ExitCode=1;}
  else MessageBox.Show(error,"AWESOM-O 3000");
  RequestExit();
 }
 void Start(object sender,EventArgs args){LoadRenderer();}
 async void LoadRenderer(){
  if(shuttingDown||web!=null||IsDisposed)return;
  web=new WebView2{Dock=DockStyle.Fill};
  var instance=web;
  lastFrame=DateTime.UtcNow;timer.Interval=250;timer.Start();
  try{
   web.CreationProperties=new CoreWebView2CreationProperties{UserDataFolder=Path.Combine(folder,"WebView"),AdditionalBrowserArguments="--disable-gpu --autoplay-policy=no-user-gesture-required"};
   backend.Controls.Add(web);backend.Show();await web.EnsureCoreWebView2Async();
   if(instance!=web||IsDisposed)return;
   var core=web.CoreWebView2;
   try{core.MemoryUsageTargetLevel=CoreWebView2MemoryUsageTargetLevel.Low;}catch(NotImplementedException){}
   web.Visible=false;
   core.SetVirtualHostNameToFolderMapping("awesomo3000.local",Path.Combine(Application.StartupPath,"app"),CoreWebView2HostResourceAccessKind.Deny);
   core.Settings.AreDevToolsEnabled=false;core.Settings.AreDefaultContextMenusEnabled=false;
   core.NavigationStarting+=(s,e)=>{e.Cancel=e.Uri!="https://awesomo3000.local/index.html";};
   core.NewWindowRequested+=(s,e)=>e.Handled=true;
   core.WebMessageReceived+=(s,e)=>{try{if(!shuttingDown&&instance==web&&e.Source=="https://awesomo3000.local/index.html")Receive(e.TryGetWebMessageAsString());}catch(Exception ex){Fail(ex.ToString());}};
   core.Navigate("https://awesomo3000.local/index.html");
  }catch(Exception ex){if(instance==web&&!IsDisposed)Fail(ex.Message);}
 }
 void Post(string message){if(ready)web.CoreWebView2.PostWebMessageAsString(message);}
 void Tick(object sender,EventArgs e){
  if((DateTime.UtcNow-lastFrame).TotalSeconds>20){lastFrame=DateTime.UtcNow;if(ready){busy=false;}else{timer.Stop();Fail("AWESOM-O 3000 did not receive a frame from WebView2. Check the app folder and the Edge WebView2 runtime.");return;}}
  else if(frameWait!=null)return;
  RequestFrame();
 }
 void RequestFrame(){
  if(!ready||busy||!timer.Enabled)return;
  AgentTick();
  IdleTick();
  if(DateTime.UtcNow>=until){until=DateTime.MaxValue;Post("act|Idle");}
  if(!test&&!held&&Cursor.Position!=previousMouse){
   previousMouse=Cursor.Position;
   if(Math.Abs(previousMouse.X-home.X)<520&&Math.Abs(previousMouse.Y-home.Y)<540)
    Post("eyes|"+(previousMouse.X-home.X+226)+"|"+(previousMouse.Y-home.Y+264));
  }
  busy=true;frameSuperseded=false;
  if(!travelBounds.Contains(home))travelBounds=Screen.FromPoint(home).Bounds;
  Post($"tick|{home.X-travelBounds.Left}|{travelBounds.Right-home.X}|{ExitMargin}");
 }
 void Receive(string msg){
  var fields=msg.Split('|');
  if(fields[0]=="ready"){
   if(menu.Items.Count==0){
    until=DateTime.MaxValue;
    BuildMenu(fields[1],fields[2]);
    StartReceiver();
    StartAlerts();
   }
   InitFrames();return;
  }
  if(fields[0]=="bufferReady"){bufferReady=true;StartFrames();return;}
  if(fields[0]!="frame"&&fields[0]!="park")return;
  busy=false;lastFrame=DateTime.UtcNow;
  int offset=int.Parse(fields[1]);action=fields[2];
  if(fields[0]=="park"){
   // Only the renderer knows whether a return is already in progress.
   // Defer disposal until outside WebMessageReceived. A later action wins.
   if(test){
    if(!benchmark&&hookStep==0&&!away&&offset!=travelBounds.Right-home.X+ExitMargin)
     throw new Exception("Expected nearest right edge");
    rendererPid=web.CoreWebView2.BrowserProcessId;
   }
   busy=true;
   BeginInvoke(new Action(()=>{
    if(shuttingDown)return;
    busy=false;
    if(frameSuperseded||held)RequestFrame();else UnloadRenderer();
   }));
   return;
  }
  frameRate=Math.Clamp(int.Parse(fields[3]),1,60);
  if(bufferReady)PresentShared(offset);
  else using(var stream=new MemoryStream(Convert.FromBase64String(fields[4])))
  using(var bmp=new Bitmap(stream)){
   IntPtr dc=CreateCompatibleDC(IntPtr.Zero),hb=bmp.GetHbitmap(Color.FromArgb(0)),old=SelectObject(dc,hb);
   try{
    Present(dc,offset);
   }finally{SelectObject(dc,old);DeleteObject(hb);DeleteDC(dc);}
   if(test&&!benchmark)Check(bmp,offset);
  }
  if(benchmark)MeasureFrame();
  Pace();
 }
 readonly System.Diagnostics.Stopwatch clock=System.Diagnostics.Stopwatch.StartNew();
 readonly System.Collections.Generic.List<double> intervals=new System.Collections.Generic.List<double>();
 readonly System.Text.StringBuilder report=new System.Text.StringBuilder();
 double previous,phaseStart;
 int phase;
 void MeasureFrame(){
  double now=clock.Elapsed.TotalMilliseconds;
  if(now>41000)throw new TimeoutException("Timed out measuring "+action);
  if(phase==4)return;
  if(count==1){previous=phaseStart=now;report.AppendFormat("First frame after {0:F0} ms\r\n",now);return;}
  if(phase==3&&(action!="Idle"||frameRate>10)){previous=phaseStart=now;return;}
  intervals.Add(now-previous);previous=now;
  if(now-phaseStart<(phase==0?2000:4000))return;
  intervals.Sort();
  report.AppendFormat("{0}: {1:F1} fps, median {2:F1} ms, p95 {3:F1} ms, worst {4:F1} ms\r\n",
   new[]{"Typing (first 2s)","Typing (next 4s)","Attention","Settled idle"}[phase],
   1000*intervals.Count/(now-phaseStart),intervals[intervals.Count/2],intervals[(int)(intervals.Count*.95)],intervals[intervals.Count-1]);
  intervals.Clear();phaseStart=now;
  phase++;
  if(phase==2)Act("Attention");
  if(phase==3)Act("Idle");
  if(phase==4){home.X=travelBounds.Right-137;Act("Fetch");}
 }
 bool away=false,returned=false,slept=false,awake=false;
 int testIndex=0,hookStep=0;
 void SendTestEvent(string source,string json){
  var info=new System.Diagnostics.ProcessStartInfo(Path.Combine(Application.StartupPath,"AwesomoHook.exe"),source+" --test"){
   UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
  };
  using(var helper=System.Diagnostics.Process.Start(info)){
   helper.StandardInput.Write(json);helper.StandardInput.Close();
  }
 }
 void Check(Bitmap bmp,int offset){
  if(testHiddenExit){CheckHiddenExit();return;}
  if(count==28){
   if(bmp.GetPixel(0,0).A!=0||bmp.GetPixel(226,145).A==0)throw new Exception("Unexpected alpha mask.");
   bmp.Save("desktop-check.png",System.Drawing.Imaging.ImageFormat.Png);
   if(Directory.Exists("checks")){Settings();AlertSettings();}
  }
  if(count==38){
   home.X=travelBounds.Right-137;
   Act("Fetch");
  }
  if(away&&!returned&&action=="Return"&&offset>130)sawFetchReturn=true;
  if(away&&!returned&&action=="Carrying"){
   if(!sawFetchReturn)throw new Exception("Carrying skipped the walk back");
   returned=true;hookStep=-1;SendDownloadEvent("PreToolUse");
  }
  if(hookStep==-2&&action=="Package"){
   if(fetchWake.Enabled||board.Top?.Pose!="Package")throw new Exception("Incorrect agent return");
   board.Expire(DateTime.UtcNow.AddMinutes(10));agentPose="";changed=true;
   hookStep=0;Act("Sleep");
  }
  if(action=="Sleep"&&!slept){slept=true;testIndex=count+6;}
  if(slept&&!awake&&count>=testIndex){awake=true;Post("tap");}
  if(awake&&action=="Wake"&&hookStep==0){
   hookStep++;
   SendTestEvent("Codex",@"{""session_id"":""smoke"",""cwd"":""C:/Projects/Workbook"",""hook_event_name"":""PreToolUse"",""tool_name"":""apply_patch"",""tool_use_id"":""edit""}");
  }
  if(hookStep==1&&action=="Typing"&&board.Top!=null&&board.Top.Detail=="Editing files"){
   hookStep++;
   SendTestEvent("Claude",@"{""session_id"":""smoke"",""cwd"":""C:/Projects/Reports"",""hook_event_name"":""PermissionRequest"",""tool_use_id"":""read""}");
  }
  if(hookStep==2&&action=="Attention"&&board.Top!=null&&board.Top.Source=="Claude"){
   hookStep++;OpenPanel();
   if(sessions.Items.Count!=2||!board.Top.Waiting)throw new Exception("Incorrect activity panel");
   if(Directory.Exists("checks"))using(var image=new Bitmap(panel.Width,panel.Height)){
    panel.DrawToBitmap(image,new Rectangle(Point.Empty,panel.Size));
    image.Save(Path.Combine("checks","agent-panel.png"),System.Drawing.Imaging.ImageFormat.Png);
   }
   var actions=(ToolStripMenuItem)menu.Items[2];
   if(actions.DropDownItems.Count<44||!away||!returned)throw new Exception("Incomplete action menu or travel");
   panel.Close();board.Expire(DateTime.UtcNow.AddMinutes(10));changed=true;agentPose="";
   Act("Idle");
  }
  CheckNotices(offset);
  if((DateTime.UtcNow-opened).TotalSeconds>50)throw new Exception($"Self-test timeout in {action} at {hookStep}, {agentPose}, {queue.Count}, {notice?.Pose}, {clock.Elapsed.TotalMilliseconds-idleSince}ms idle");
 }
 void BuildMenu(string actions,string gestures){
  menu.Items.Add("Back to idle",null,(s,e)=>Act("Idle"));
  var group=new ToolStripMenuItem("Actions");menu.Items.Add(group);
  foreach(string name in actions.Split(','))group.DropDownItems.Add(name,null,(s,e)=>Act(name));
  var idle=new ToolStripMenuItem("Idle gestures");menu.Items.Add(idle);
  foreach(string name in gestures.Split(','))idle.DropDownItems.Add(name,null,(s,e)=>Perform("gesture|"+name));
  visibilityMenu=new ToolStripMenuItem("Hide assistant",null,(s,e)=>ToggleVisibility());
  menu.Items.Insert(0,visibilityMenu);
  menu.Items.Add("Reminders, health and idle…",null,(s,e)=>AlertSettings());
  healthLabel=new ToolStripMenuItem("Health checks",null,(s,e)=>AlertSettings());menu.Items.Add(healthLabel);
  PreferencesMenu();
  menu.Items.Add("Reset position",null,(s,e)=>{ResetPosition();File.WriteAllLines(Path.Combine(folder,"position.txt"),new[]{home.X.ToString(),home.Y.ToString()});Act("Idle");});
  menu.Items.Add(new ToolStripSeparator());
  excelMenu=new ToolStripMenuItem("Connect to running Excel");excelMenu.Click+=(s,e)=>{if(excel==null)Attach();else Detach();};menu.Items.Add(excelMenu);
  menu.Items.Add("Point to selected Excel cell",null,(s,e)=>PointToCell());
  activity=new ToolStripMenuItem("Agent activity…");
  activity.Click+=(s,e)=>OpenPanel();menu.Items.Add(activity);
  exitItem=menu.Items.Add("Exit AWESOM-O 3000",null,(s,e)=>RequestExit());
  Icon=Icon.ExtractIcon(Application.ExecutablePath,0,32);
  tray.Icon=Icon.ExtractIcon(Application.ExecutablePath,0,SystemInformation.SmallIconSize.Width);
  tray.Text="AWESOM-O 3000 • right-click for actions";tray.ContextMenuStrip=menu;tray.Visible=!test||testHiddenExit;
  tray.DoubleClick+=(s,e)=>{if(!ready||leaving||action=="Sleep"||action=="Fetch")Act("Idle");else OpenPanel();};
  tray.BalloonTipClicked+=(s,e)=>{if(healthBalloon)AlertSettings();else FocusAgent(board.Top);};
 }
 void Act(string name){until=DateTime.MaxValue;Perform("act|"+name);}
 [DllImport("oleaut32.dll",PreserveSig=false)] static extern void GetActiveObject(ref Guid id,IntPtr reserved,[MarshalAs(UnmanagedType.IUnknown)] out object app);
 static object RunningOffice(string progId){
  Guid id=Type.GetTypeFromProgID(progId,true).GUID;
  GetActiveObject(ref id,IntPtr.Zero,out var app);
  return app;
 }
 void Attach(){
  try{
   excel=(Excel.Application)RunningOffice("Excel.Application");
   excel.SheetChange+=Changed;excel.WorkbookOpen+=Opened;excel.WorkbookAfterSave+=Saved;excel.SheetCalculate+=Calculated;
   excelMenu.Text="Disconnect Excel";Act("Salute");
  }catch(Exception){Detach();MessageBox.Show("Open the desktop version of Excel and a workbook, then try connecting again.","AWESOM-O 3000");}
 }
 void Detach(){
  if(excel==null)return;
  try{excel.SheetChange-=Changed;excel.WorkbookOpen-=Opened;excel.WorkbookAfterSave-=Saved;excel.SheetCalculate-=Calculated;}catch(COMException){}
  excel=null;excelMenu.Text="Connect to running Excel";
 }
 bool ExcelCanReact {get{return paused||board.Top==null;}}
 void ExcelAction(string pose){
  if(!ExcelCanReact)return;
  if(action!=pose)Act(pose);
  signalSource="Excel";signalUntil=until=DateTime.UtcNow.AddSeconds(3);changed=true;
 }
 void Changed(object sheet,Excel.Range range){ExcelAction("Typing");}
 void Opened(Excel.Workbook book){ExcelAction("Scanning");}
 void Calculated(object sheet){if(DateTime.UtcNow>=signalUntil)ExcelAction("Calculating");}
 void Saved(Excel.Workbook book,bool success){ExcelAction(success?"Success":"Error");}
 void PointToCell(){
  if(excel==null)Attach();if(excel==null)return;
  try{
   Excel.Range cell=excel.ActiveCell;
   Excel.Window view=excel.ActiveWindow;
   var pane=view.ActivePane;
   int x=pane.PointsToScreenPixelsX(Convert.ToInt32((double)cell.Left+(double)cell.Width));
   int y=pane.PointsToScreenPixelsY(Convert.ToInt32((double)cell.Top+(double)cell.Height/2));
   home=new Point(x+105,y+96);Act("Pointing");
  }catch(Exception){MessageBox.Show("Select a visible worksheet cell in the connected Excel window.","AWESOM-O 3000");}
 }
}
