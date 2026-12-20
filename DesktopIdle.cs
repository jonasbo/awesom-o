using System;
using System.Windows.Forms;

sealed partial class Awesomo3000 {
 ToolStripMenuItem visibilityMenu;
 bool leaving,parkedFetch,frameSuperseded;
 readonly Timer fetchWake=new Timer();
 // While the browser is gone, only an active agent fetch needs a deadline.
 // New tool events can supersede this one-shot timer.
 void CheckFetchWake(){
  fetchWake.Stop();
  if(shuttingDown||!parkedFetch||web!=null)return;
  var now=DateTime.UtcNow;
  board.Expire(now);
  var item=board.Top;
  if(paused)return;
  if(item?.Animation(now)=="Fetch"){
   fetchWake.Interval=(int)Math.Clamp((item.FetchUntil-now).TotalMilliseconds+1,20,12000);
   fetchWake.Start();return;
  }
  changed=true;
  Act("Idle");
 }
 string queuedAction;
 double idleSince;
 void Touch(){idleSince=clock.Elapsed.TotalMilliseconds;}
 void Perform(string command){
  if(shuttingDown)return;
  fetchWake.Stop();
  frameSuperseded=true;
  Touch();
  leaving=false;
  if(!ready){
   queuedAction=command;
   if(visibilityMenu!=null){visibilityMenu.Text="Starting assistant…";visibilityMenu.Enabled=false;}
   LoadRenderer();return;
  }
  visibilityMenu.Text="Hide assistant";
  Post(command);
 }
 void ToggleVisibility(){
  if(!ready||leaving){Act("Idle");return;}
  StartDeparture();
 }
 void StartDeparture(){
  leaving=true;
  visibilityMenu.Text="Show assistant";
  until=DateTime.MaxValue;
  Post("act|Fetch");
 }
 void IdleTick(){
  if(leaving)return;
  if(held||menu.Visible||action!="Idle"&&action!="Sleep"&&action!="Fetch"||!paused&&agentPose!=""||notice!=null){
   Touch();return;
  }
  double minutes=(clock.Elapsed.TotalMilliseconds-idleSince)/60000;
  if(options.HideMinutes>0&&minutes>=options.HideMinutes){
   StartDeparture();
  }else if(options.SleepMinutes>0&&action=="Idle"&&minutes>=options.SleepMinutes){
   Post("act|Sleep");
  }
 }
 // Keep the tray, event receiver and configured monitors alive. No rendering
 // timer, browser process, shared pixels or native frame surfaces are needed.
 void UnloadRenderer(){
  parkedFetch=!leaving;
  bool agentFetch=parkedFetch&&agentPose=="Fetch";
  timer.Stop();ready=busy=leaving=false;frameRate=60;
  Hide();backend.Hide();DisposeFrames();
  var previous=web;web=null;previous?.Dispose();
  action="Hidden";queuedAction=null;
  visibilityMenu.Text="Show assistant";visibilityMenu.Enabled=true;
  notice=null;agentSource=agentPose="";switchAt=DateTime.MinValue;
  if(agentFetch)CheckFetchWake();
  if(test&&!benchmark&&(hookStep==4||parkedFetch))VerifyHidden();
  if(benchmark)MeasureParked();
 }
}
