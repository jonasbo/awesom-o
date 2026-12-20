using System;
using System.IO;
using System.Threading.Tasks;
using System.Windows.Forms;

sealed partial class Awesomo3000 {
 readonly bool testHiddenExit;
 uint rendererPid;
 int showCount;
 bool sawEntrance,sawFetchReturn;
 void SendDownloadEvent(string kind){
  SendTestEvent("Codex",@"{""session_id"":""smoke"",""cwd"":""C:/Projects/Workbook"",""hook_event_name"":"""+kind+@""",""tool_name"":""download"",""tool_use_id"":""transfer""}");
 }
 async Task VerifyReleased(){
  if(timer.Enabled||web!=null||deadline!=null||shared!=null||Visible||frameWait!=null||
     pixels!=IntPtr.Zero||dc!=IntPtr.Zero||dib!=IntPtr.Zero||backend.Controls.Count!=0)
   throw new Exception("Renderer still active");
  try{
   using var process=System.Diagnostics.Process.GetProcessById((int)rendererPid);
   await process.WaitForExitAsync().WaitAsync(TimeSpan.FromSeconds(7));
  }catch(ArgumentException){}
 }
 async void MeasureParked(){
  try{
   await VerifyReleased();
   using var host=System.Diagnostics.Process.GetCurrentProcess();
   var cpu=host.TotalProcessorTime;
   int frames=count;
   await Task.Delay(5000);
   host.Refresh();
   if(frames!=count||web!=null||fetchWake.Enabled)throw new Exception("Fetch did not stay parked");
   report.AppendFormat("Offscreen Fetch (5s): 0 frames, WebView2 exited, {0:F1} ms host CPU, {1:F1} MiB host private memory.",(host.TotalProcessorTime-cpu).TotalMilliseconds,host.PrivateMemorySize64/1048576.0);
   File.WriteAllText("benchmark.txt",report.ToString());
   RequestExit();
  }catch(Exception e){Fail(e.ToString());}
 }
 void CheckHiddenExit(){
  if(count!=10)return;
  if(!tray.Visible||tray.Icon==null)throw new Exception("Test tray icon unavailable");
  hookStep=4;home.X=travelBounds.Right-137;ToggleVisibility();
 }
 void CheckNotices(int offset){
  if(hookStep==3&&action=="Idle"){
   hookStep=4;options.HideMinutes=1;idleSince=clock.Elapsed.TotalMilliseconds-61000;
  }
  if(hookStep==4){
   int expected=showCount==1?1:-1;
   if(action=="Fetch"&&offset!=0&&Math.Sign(offset)!=(showCount==0?1:-1))
    throw new Exception("Hide chose the longer route");
   if(action=="Return"&&!sawEntrance){
    if(offset*expected<130)throw new Exception("Show did not start beyond the nearest edge");
    sawEntrance=true;
   }
   if(action=="Idle"&&showCount>0&&!leaving){
    if(!sawEntrance||offset!=0)throw new Exception("Show did not walk home");
    home.X=travelBounds.Left+137;
    ToggleVisibility();
   }
  }
  if(hookStep==5&&action=="Mail"){
   hookStep=6;noticeUntil=DateTime.MinValue;
   options.Sources=new[]{"Teams"};
   long starts=DateTime.UtcNow.AddMinutes(4).Ticks;
   options.MeetingMinutes=3;
   SetCalendar(new AgentEvent{Source="Teams",Starts=new[]{starts}});
   if(!meetingTimer.Enabled||announced.Contains(starts))throw new Exception("Premature reminder");
   options.MeetingMinutes=5;ScheduleMeeting();ScheduleMeeting();
   if(!announced.Contains(starts)||queue.Count!=1)throw new Exception("Reminder missing or duplicated");
  }
  if(hookStep==6&&action=="Meeting"){
   hookStep=7;noticeUntil=DateTime.MinValue;
   if(HealthResult(200,"Healthy\n")!="Healthy"||HealthResult(200,"Unhealthy")=="Healthy"
    ||HealthResult(200,"{\"status\":\"Degraded\"}")=="Healthy"||HealthResult(503,"Healthy")=="Healthy"
    ||HealthResult(200,"<html>")=="Healthy")throw new Exception("Health status parsing");
   const string url="https://example.invalid/health";
   if(!RecordHealth(url,"Unhealthy")||RecordHealth(url,"Timed out")||RecordHealth(url,"Healthy")||!RecordHealth(url,"HTTP 500"))throw new Exception("Health incident deduplication or recovery");
   EnqueueNotice("Alarm","Health");
  }
  if(hookStep==7&&action=="Alarm"){
   hookStep++;
   if(menu.Items[2] is not ToolStripMenuItem actions||actions.DropDownItems.Count<47)throw new Exception("Missing notice actions");
   File.WriteAllText("smoke.txt","Verified "+actions.DropDownItems.Count+" menu actions, transparency, document return, sleep, wake, Codex typing and Claude attention. Verified Fetch fully released WebView2 and resumed Carrying, Codex download completion woke Package, nearest-edge hide and show from both left and right, idle departure, WebView2 process exit, mail reactivation, scheduled Teams reminder, alarm and incident recovery. "+count+" frames in "+(DateTime.UtcNow-opened).TotalSeconds+" s.");
   timer.Stop();BeginInvoke(new Action(()=>{OpenPanel();exitItem.PerformClick();}));
  }
 }
 async void VerifyHidden(){
  try{
   if(listener==null)throw new Exception("Listener missing");
   if(testHiddenExit){exitItem.PerformClick();return;}
   await VerifyReleased();
   if(parkedFetch&&hookStep==-1){
    if(!fetchWake.Enabled||board.Top?.Pose!="Fetch")throw new Exception("Agent fetch lost its wake deadline");
    hookStep=-2;SendDownloadEvent("PostToolUse");return;
   }
   if(parkedFetch){
    if(away||fetchWake.Enabled)throw new Exception("Unexpected parked fetch");
    away=true;Act("Carrying");return;
   }
   if(showCount<2){
    showCount++;sawEntrance=false;ToggleVisibility();return;
   }
   hookStep=5;
   using var sender=System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(
    Path.Combine(Application.StartupPath,"AwesomoSetup.exe"),"mail --test"){UseShellExecute=false,CreateNoWindow=true});
   await sender.WaitForExitAsync().WaitAsync(TimeSpan.FromSeconds(4));
   if(sender.ExitCode!=0)throw new Exception("Mail sender failed");
   await Task.Delay(1500);
   if(web==null&&!IsDisposed)throw new Exception("Mail did not restart the renderer");
  }catch(Exception e){Fail(e.ToString());}
 }
}
