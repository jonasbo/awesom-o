using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;
using Timer=System.Windows.Forms.Timer;

sealed partial class Awesomo3000 {
 sealed record Notice(string Pose,string Source,DateTime Expires);
 readonly List<Notice> queue=new();
 Notice notice;
 DateTime noticeUntil;
 void EnqueueNotice(string pose,string source){
  if((paused&&pose!="Alarm")||notice?.Pose==pose||queue.Any(n=>n.Pose==pose))return;
  var incoming=new Notice(pose,source,DateTime.UtcNow.AddSeconds(90));
  if(pose=="Alarm")queue.Insert(0,incoming);else queue.Add(incoming);
  changed=true;
  if(!ready||leaving)Perform("act|Idle");
  else if(!busy&&frameRate<60)BeginInvoke(new Action(RequestFrame));
 }
 bool ShowNotice(DateTime now,AgentSession item){
  queue.RemoveAll(n=>n.Expires<=now);
  if(paused){queue.RemoveAll(n=>n.Pose!="Alarm");if(notice?.Pose!="Alarm")notice=null;}
  if(leaving)return true;
  if(held)return notice!=null;
  bool urgent=!paused&&item!=null&&item.Priority>=80;
  if(notice!=null&&(urgent||now>=noticeUntil||queue.FirstOrDefault()?.Pose=="Alarm")){
   notice=null;switchAt=DateTime.MinValue;
  }
  if(urgent)return false;
  if(notice==null&&queue.Count>0){
   notice=queue[0];queue.RemoveAt(0);
   noticeUntil=now.AddSeconds(6);
   agentSource=notice.Source;agentPose=notice.Pose;
   Post("agent|"+agentSource);Act(notice.Pose);
  }
  return notice!=null;
 }

 // The calendar bridge replaces a snapshot. Only UTC start times cross the pipe.
 readonly Dictionary<string,long[]> calendars=new();
 readonly HashSet<long> announced=new();
 readonly Timer meetingTimer=new();
 void SetCalendar(AgentEvent ev){
  if(ev.Source!="Teams"&&ev.Source!="Outlook"||ev.Starts==null)return;
  calendars[ev.Source]=ev.Starts.Where(t=>t>0&&t<=DateTime.MaxValue.Ticks).Take(100).ToArray();
  ScheduleMeeting();
 }
 void ScheduleMeeting(){
  meetingTimer.Stop();
  long now=DateTime.UtcNow.Ticks;
  announced.RemoveWhere(t=>t<=now);
  if(options.MeetingMinutes==0)return;
  long next=long.MaxValue;
  foreach(var entry in calendars){
   if(!options.Sources.Contains(entry.Key))continue;
   foreach(long ticks in entry.Value){
    if(ticks<=now||announced.Contains(ticks))continue;
    long remaining=ticks-now-TimeSpan.FromMinutes(options.MeetingMinutes).Ticks;
    if(remaining<=0){
     announced.Add(ticks);EnqueueNotice("Meeting",entry.Key);
    }else next=Math.Min(next,remaining);
   }
  }
  if(next!=long.MaxValue){
   meetingTimer.Interval=(int)Math.Clamp(next/TimeSpan.TicksPerMillisecond+1,20,3600000);
   meetingTimer.Start();
  }
 }

 readonly Timer healthTimer=new();
 readonly Dictionary<string,string> healthResults=new();
 readonly HashSet<string> unhealthy=new();
 readonly HttpClient healthClient=new(new HttpClientHandler{AllowAutoRedirect=false,UseCookies=false});
 CancellationTokenSource checking;
 ToolStripMenuItem healthLabel;
 bool healthBalloon;
 string lastCheck="No checks yet";
 Action updateHealth;
 static bool ValidHealthUrl(string url)=>Uri.TryCreate(url,UriKind.Absolute,out var uri)
  &&uri.Scheme=="https"&&uri.UserInfo==""&&uri.Fragment=="";
 void StartAlerts(){
  meetingTimer.Tick+=(s,e)=>ScheduleMeeting();
  healthTimer.Tick+=(s,e)=>CheckEndpoints();
  ConfigureHealth();
 }
 void StopAlerts(){
  healthTimer.Dispose();meetingTimer.Dispose();
  checking?.Cancel();healthClient.Dispose();
 }
 void ConfigureHealth(){
  healthTimer.Stop();checking?.Cancel();
  healthResults.Clear();unhealthy.RemoveWhere(key=>!options.Endpoints.Contains(key));
  if(test||!options.CheckHealth||options.Endpoints.Length==0){
   unhealthy.Clear();lastCheck="Monitoring off";healthLabel.Text="Health checks off";return;
  }
  healthTimer.Interval=options.CheckSeconds*1000;healthTimer.Start();
  CheckEndpoints();
 }
 static string HealthResult(int status,string body){
  if(status<200||status>299)return "HTTP "+status;
  var value=body.Trim().TrimStart('\ufeff').Trim();
  if(value.StartsWith("{")){
   try{
    using var doc=JsonDocument.Parse(value);
    var root=doc.RootElement;
    if(root.TryGetProperty("status",out var field)||root.TryGetProperty("Status",out field))
     value=field.ToString();
    else if(root.TryGetProperty("healthy",out field))value=field.ToString();
    else return "Missing status";
   }catch(JsonException){return "Invalid response";}
  }
  return value.Trim('"').ToLowerInvariant() switch {
   "healthy" or "ok" or "up" or "true" or "pass"=>"Healthy",
   "degraded"=>"Degraded","unhealthy" or "down" or "false" or "fail"=>"Unhealthy",_=>"Unexpected response"
  };
 }
 async Task<string> Probe(string url,CancellationToken cancel){
  using var timeout=CancellationTokenSource.CreateLinkedTokenSource(cancel);
  timeout.CancelAfter(TimeSpan.FromSeconds(8));
  try{
   using var response=await healthClient.GetAsync(url,HttpCompletionOption.ResponseHeadersRead,timeout.Token).ConfigureAwait(false);
   if(!response.IsSuccessStatusCode)return "HTTP "+(int)response.StatusCode;
   await response.Content.LoadIntoBufferAsync(65536,timeout.Token).ConfigureAwait(false);
   var body=await response.Content.ReadAsStringAsync(timeout.Token).ConfigureAwait(false);
   return HealthResult((int)response.StatusCode,body);
  }catch(OperationCanceledException){return "Timed out";}
   catch(Exception ex) when(ex is HttpRequestException or IOException or InvalidOperationException or NotSupportedException or ArgumentException){return "Unreachable";}
 }
 bool RecordHealth(string url,string result){
  healthResults[url]=result;
  if(result=="Healthy"){unhealthy.Remove(url);return false;}
  return unhealthy.Add(url);
 }
 async void CheckEndpoints(){
  if(test||!options.CheckHealth||checking!=null&&!checking.IsCancellationRequested)return;
  using var batch=new CancellationTokenSource();checking=batch;
  var endpoints=options.Endpoints;
  try{
   var reports=await Task.WhenAll(endpoints.Select(url=>Probe(url,batch.Token)));
   if(batch.IsCancellationRequested||IsDisposed)return;
   var incidents=new List<string>();
   for(int i=0;i<endpoints.Length;i++)if(RecordHealth(endpoints[i],reports[i]))
    incidents.Add(new Uri(endpoints[i]).Host+" ("+reports[i]+")");
   lastCheck="Last check at "+DateTime.Now.ToLongTimeString();
   healthLabel.Text=unhealthy.Count>0?"Health • "+unhealthy.Count+" failing…":"Health • all healthy…";
   updateHealth?.Invoke();
   if(incidents.Count>0){
    EnqueueNotice("Alarm","Health");
    if(options.Alerts){
     healthBalloon=true;
     tray.ShowBalloonTip(5000,Text+" • Health alarm",string.Join(", ",incidents.Take(3)),ToolTipIcon.Warning);
    }
   }
  }finally{if(checking==batch)checking=null;}
 }
}
