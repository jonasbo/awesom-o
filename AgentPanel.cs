using System;
using System.IO;
using System.Linq;
using System.Drawing;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows.Forms;

sealed partial class Awesomo3000 {
 readonly AgentBoard board=new AgentBoard();
 AgentListener listener;
 Form panel;
 ListView sessions;
 ToolStripMenuItem activity;
 bool paused,changed;
 string agentPose="",agentSource="",label="";
 DateTime switchAt,refreshAt;
 [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr handle);
 [DllImport("user32.dll")] static extern bool IsIconic(IntPtr handle);
 [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr handle,int command);
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr handle,out uint pid);
 IntPtr previousApp;
 string activeApp="",signalSource="";
 DateTime signalUntil,checkApp;
 void Signal(AgentEvent ev){
  if(paused||ev.Activity==null||!AgentEvent.Signals.TryGetValue(ev.Activity,out var pose))return;
  if(ev.Source=="Mail"){if(!options.ReceiveMail||pose!="Mail")return;}
  else if(!options.Sources.Contains(ev.Source))return;
  if(pose=="Mail"||pose=="Meeting"){EnqueueNotice(pose,ev.Source);return;}
  if(board.Top!=null||notice!=null)return;
  signalSource=ev.Source;signalUntil=until=DateTime.UtcNow.AddSeconds(5);
  Perform("act|"+pose);changed=true;
 }
 string PassiveBadge(DateTime now){
  if(now<signalUntil)return signalSource;
  if(!options.Follow)return "";
  if(now<checkApp)return activeApp;
  checkApp=now.AddSeconds(1);
  var window=GetForegroundWindow();
  if(previousApp==window)return activeApp;
  previousApp=window;activeApp="";
  try{
   GetWindowThreadProcessId(window,out uint pid);
   using var p=Process.GetProcessById((int)pid);
   activeApp=p.ProcessName.ToLowerInvariant() switch{
    "excel"=>"Excel","devenv"=>"VisualStudio","code"=>"VSCode","chrome" or "msedge" or "firefox"=>"Browser",
    "ms-teams"=>"Teams","outlook" or "olk"=>"Outlook",_=>""
   };
  }catch(Exception){}
  return activeApp;
 }
 void StartReceiver(){
  listener=new AgentListener(test,ev=>BeginInvoke(new Action(()=>{
   if(shuttingDown)return;
   board.Expire(DateTime.UtcNow);
   if(ev.Kind=="Calendar"){SetCalendar(ev);return;}
   if(ev.Kind=="Signal"){Signal(ev);return;}
   board.Accept(ev,DateTime.UtcNow);changed=true;
   if(!ready||leaving){
    if(parkedFetch&&web==null&&!paused&&board.Top!=null)CheckFetchWake();
    else if(!paused&&board.Top!=null)Perform("act|Idle");
    return;
   }
   if(!busy&&frameRate<60)RequestFrame();
  })));
 }
 void AgentTick(){
  var now=DateTime.UtcNow;
  if(!changed&&now<refreshAt)return;
  changed=false;refreshAt=now.AddMilliseconds(250);
  board.Expire(now);var item=board.Top;
  if(panel!=null&&!panel.IsDisposed&&panel.Visible)RefreshRows();
  string next=item==null?"Agent activity":item.Source+" • "+item.Detail;
  if(label!=next){
   label=next;activity.Text="Agent activity…"+(item==null?"":"   /   "+next);tray.Text="AWESOM-O 3000 • "+next;
   if(!test&&alertsEnabled&&!paused&&item!=null&&item.Waiting){
    healthBalloon=false;
    tray.ShowBalloonTip(3500,"AWESOM-O 3000",item.Source+" needs attention. Click to switch apps.",ToolTipIcon.Info);
   }
  }
  if(ShowNotice(now,item))return;
  string pose=item==null||paused?"":item.Animation(now);
  if(!options.Celebrate&&pose=="Passed")pose="Success";
  if(item!=null&&!paused)signalUntil=DateTime.MinValue;
  string source=paused?"":item==null?PassiveBadge(now):item.Source;
  if(held||(!paused&&now<switchAt&&item!=null&&item.Priority<65&&source==agentSource))return;
  if(source!=agentSource){agentSource=source;Post("agent|"+source);}
  if(pose==agentPose)return;
  if(pose!=""||agentPose!="")Act(pose==""?"Idle":pose);
  agentPose=pose;switchAt=now.AddMilliseconds(pose switch{
   "Typing"=>2200,"Report" or "Deploy" or "Passed" or "Failed"=>3200,"Debugging"=>4200,_=>740});
 }
 void FocusAgent(AgentSession item){
  if(item==null){OpenPanel();return;}
  var windows=Process.GetProcessesByName(item.Source).Where(p=>{
   try{return p.SessionId==Process.GetCurrentProcess().SessionId&&p.MainWindowHandle!=IntPtr.Zero;}catch{return false;}
  }).ToList();
  if(windows.Count==1){
   var handle=windows[0].MainWindowHandle;
   if(IsIconic(handle))ShowWindowAsync(handle,9);
   if(SetForegroundWindow(handle))return;
  }
  OpenPanel();
  panel.Text="AWESOM-O 3000   /   Switch to the relevant "+item.Source+" session manually";
 }
 void RefreshRows(){
  string selected=sessions.SelectedItems.Count==0?"":sessions.SelectedItems[0].Name;
  sessions.BeginUpdate();
  int index=0;
  foreach(var row in board.Rows){
   var elapsed=DateTime.UtcNow-row.Updated;
   string age=elapsed.TotalMinutes>=1?((int)elapsed.TotalMinutes)+" min":Math.Max(0,(int)elapsed.TotalSeconds)+" s";
   string name=row.Source+row.Session;
   ListViewItem line;
   if(index==sessions.Items.Count)line=sessions.Items.Add(new ListViewItem(new[]{"","","","",""}));else line=sessions.Items[index];
   line.Name=name;line.Tag=row;
   var fields=new[]{row.Source,row.Project,row.Detail+(row.Children.Count>0?"   +"+row.Children.Count:""),row.Session.Substring(0,Math.Min(6,row.Session.Length)),age};
   for(int j=0;j<fields.Length;j++)if(line.SubItems[j].Text!=fields[j])line.SubItems[j].Text=fields[j];
   line.ForeColor=row.Waiting?Color.FromArgb(158,69,7):row.Priority==0?Color.Gray:row.Priority==100?Color.Firebrick:Color.FromArgb(29,88,80);
   line.Selected=name==selected;index++;
  }
  while(sessions.Items.Count>index)sessions.Items.RemoveAt(index);
  sessions.EndUpdate();
 }
 void OpenPanel(){
  if(panel!=null&&!panel.IsDisposed){panel.Show();panel.WindowState=FormWindowState.Normal;panel.Activate();return;}
  var dark=Color.FromArgb(32,59,56);
  panel=new Form{Text="AWESOM-O 3000   /   Agent activity",ClientSize=new Size(714,535),FormBorderStyle=FormBorderStyle.FixedDialog,MaximizeBox=false,StartPosition=FormStartPosition.CenterScreen,BackColor=Color.FromArgb(246,246,239),ForeColor=dark,Font=new Font("Segoe UI",10),Icon=tray.Icon};
  panel.Controls.Add(new Label{Text="AWESOM-O 3000",Font=new Font("Segoe UI",19,FontStyle.Bold),Bounds=new Rectangle(22,16,420,42)});
  var pause=new CheckBox{Text="Pause reactions",Checked=paused,Bounds=new Rectangle(540,22,157,30)};
  pause.CheckedChanged+=(s,e)=>{paused=pause.Checked;changed=true;};panel.Controls.Add(pause);
  panel.Controls.Add(new Label{Text="Local sessions     /     Double-click a row to switch apps",Bounds=new Rectangle(26,67,645,26)});
  sessions=new ListView{View=View.Details,FullRowSelect=true,MultiSelect=false,HideSelection=false,Bounds=new Rectangle(25,99,664,188),BorderStyle=BorderStyle.FixedSingle};
  sessions.Columns.Add("Agent",90);sessions.Columns.Add("Project",165);sessions.Columns.Add("Activity",216);sessions.Columns.Add("Session",97);sessions.Columns.Add("Updated",76);
  sessions.DoubleClick+=(s,e)=>{if(sessions.SelectedItems.Count>0)FocusAgent((AgentSession)sessions.SelectedItems[0].Tag);};
  panel.Controls.Add(sessions);
  int y=305;
  foreach(string source in new[]{"Codex","Claude"}){
   var settings=HookSettings.User(source);
   var status=new Label{Bounds=new Rectangle(26,y+6,310,30)};
   var connect=new Button{Bounds=new Rectangle(357,y,130,34),Text="Connect",BackColor=Color.White};
   var disconnect=new Button{Bounds=new Rectangle(496,y,192,34),Text="Remove hooks",BackColor=Color.White};
   Action refresh=()=>{string value=settings.Status();status.Text=(source=="Claude"?"Claude Code":source)+"    /    "+value;connect.Enabled=value!="Installed";disconnect.Enabled=value!="Off";};
   Action<bool> update=enable=>{
    try{settings.Change(enable);refresh();if(enable)MessageBox.Show(panel,source=="Codex"?"Review and trust the new command hooks in Codex Hooks settings or /hooks.":"Start a new Claude Code session to load the hooks.","AWESOM-O 3000");}
    catch(Exception ex){MessageBox.Show(panel,ex.Message,"Could not update "+source);}
   };
   connect.Click+=(s,e)=>update(true);disconnect.Click+=(s,e)=>update(false);refresh();
   panel.Controls.AddRange(new Control[]{status,connect,disconnect});y+=44;
  }
  var testButton=new Button{Text="Test animation",Bounds=new Rectangle(496,400,192,34),BackColor=Color.White};
  testButton.Click+=(s,e)=>Act("Clap");panel.Controls.Add(testButton);
  var alerts=new CheckBox{Text="Notify me about input requests",Checked=alertsEnabled,Bounds=new Rectangle(26,402,360,30)};
  alerts.CheckedChanged+=(s,e)=>{options.Alerts=alerts.Checked;SaveOptions();};panel.Controls.Add(alerts);
  panel.Controls.Add(new Label{Text="Connect adds hooks across projects. Review Codex hooks in Settings → Hooks or /hooks.\r\nApprovals stay in the agent app. Installed hooks still need your trust.",Bounds=new Rectangle(26,453,658,68)});
  RefreshRows();
  if(test){panel.Opacity=0;panel.ShowInTaskbar=false;panel.StartPosition=FormStartPosition.Manual;panel.Location=new Point(-16000,-16000);}
  panel.Show();if(!test)panel.Activate();
 }
 bool alertsEnabled=true;
}
