using System;
using System.IO;
using System.IO.Pipes;
using System.Linq;
using System.Text;
using System.Threading;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Collections.Generic;
using System.Text.Json;

// Each listener accepts a single bounded message from the same Windows account.
sealed class AgentListener : IDisposable {
 readonly string name;
 readonly Action<AgentEvent> send;
 readonly PipeSecurity acl=new PipeSecurity();
 volatile bool closed;
 readonly NamedPipeServerStream[] slots=new NamedPipeServerStream[4];
 public AgentListener(bool test,Action<AgentEvent> callback){
  name=AgentEvent.Pipe(test);send=callback;
  acl.SetAccessRuleProtection(true,false);
  acl.AddAccessRule(new PipeAccessRule(new SecurityIdentifier(WellKnownSidType.NetworkSid,null),PipeAccessRights.FullControl,AccessControlType.Deny));
  acl.AddAccessRule(new PipeAccessRule(WindowsIdentity.GetCurrent().User,PipeAccessRights.FullControl,AccessControlType.Allow));
  for(int n=0;n<slots.Length;n++){slots[n]=Open();_ = Loop(n);}
 }
 NamedPipeServerStream Open(){return NamedPipeServerStreamAcl.Create(name,PipeDirection.In,slots.Length,PipeTransmissionMode.Byte,PipeOptions.Asynchronous,4096,4096,acl);}
 async System.Threading.Tasks.Task Loop(int n){
  while(!closed){
   try{
    using(var pipe=slots[n]){
     await pipe.WaitForConnectionAsync().ConfigureAwait(false);
     using(var cancel=new CancellationTokenSource(1500))
     using(cancel.Token.Register(()=>pipe.Dispose())){
      var bytes=new byte[4096];int read,len=0;
      while(len<bytes.Length&&(read=await pipe.ReadAsync(bytes.AsMemory(len),cancel.Token).ConfigureAwait(false))>0)len+=read;
      if(len>0&&len<bytes.Length){
       var e=JsonSerializer.Deserialize<AgentEvent>(bytes.AsSpan(0,len),AgentEvent.Options);
       if(e!=null&&!closed)send(e);
      }
     }
    }
   }catch(Exception){if(closed)return;}
   while(!closed){
    try{lock(slots){if(closed)return;slots[n]=Open();}break;}
    catch(IOException){await System.Threading.Tasks.Task.Delay(250).ConfigureAwait(false);}
   }
  }
 }
 public void Dispose(){lock(slots){closed=true;foreach(var pipe in slots)if(pipe!=null)pipe.Dispose();}}
}

sealed class AgentSession {
 public string Source,Session,Project,Turn="",Detail,Pose,WaitingFor="";
 public int Priority;
 public DateTime Updated,Expires;
 DateTime previewUntil;
 string previewPose;
 public DateTime FetchUntil=>Priority==40?previewUntil:Updated.AddSeconds(12);
 // Keep a short tool gesture visible even if both hooks arrive between frames.
 public string Animation(DateTime now){
  if(Waiting&&(now-Updated).TotalSeconds<3)return "Attention";
  if(Priority==40&&now<previewUntil)return previewPose;
  double elapsed=(now-Updated).TotalSeconds;
  if(Priority>=47&&Priority<=52&&elapsed>=12)return "Monitoring";
  if(Pose=="Typing"&&elapsed>5)return "Coding";
  return Pose;
 }
 public long Ended,Started;
 public bool Waiting {get{return Priority==90||Priority==85;}}
 internal readonly Dictionary<string,string> Tools=new Dictionary<string,string>();
 internal readonly HashSet<string> Closed=new HashSet<string>();
 internal readonly HashSet<string> Children=new HashSet<string>();
 public void Set(string detail,string pose,int priority,DateTime now,int seconds){
  Detail=detail;Pose=pose;Priority=priority;Updated=now;Expires=now.AddSeconds(seconds);
  if(priority==50||priority==52){
   previewPose=pose;previewUntil=now.AddMilliseconds(pose=="Typing"?2200:pose=="Fetch"?2800:1800);
  }else if(priority!=40)previewUntil=DateTime.MinValue;
 }
 public void Work(DateTime now,bool newTurn=false){
  if(newTurn)previewUntil=DateTime.MinValue;
  string type=Tools.Count==0?"":Tools.Values.Last();
  switch(type){
   case "Editing":Set("Editing files","Typing",50,now,45);break;
   case "Reading":Set("Reading files","Scanning",50,now,30);break;
   case "Searching":Set("Searching files","Searching",50,now,30);break;
   case "Research":Set("Looking up information","Fetch",50,now,30);break;
   case "Downloading":Set("Downloading","Fetch",50,now,45);break;
   case "Testing":Set("Running tests","Testing",52,now,75);break;
   case "Building":Set("Building","Building",52,now,75);break;
   case "Command":Set("Running a command","Terminal",50,now,45);break;
   case "Debugging":case "Wiring":case "Welding":Set(type,type,50,now,45);break;
   case "Delegating":Set("Delegating work","Deploy",50,now,45);break;
   case "Tool":Set("Using a tool","Scanning",50,now,30);break;
   default:if(Children.Count>0)Set("Helper agents working","Monitoring",48,now,75);
           else Set("Working","Thinking",40,now,7);break;
  }
 }
}
sealed class AgentBoard {
 readonly Dictionary<string,AgentSession> sessions=new Dictionary<string,AgentSession>();
 public IEnumerable<AgentSession> Rows {get{return sessions.Values.OrderByDescending(s=>s.Priority).ThenByDescending(s=>s.Updated);}}
 public AgentSession Top {get{return Rows.FirstOrDefault(s=>s.Priority>0);}}
 public void Expire(DateTime now){
  foreach(var pair in sessions.ToArray()){
   var s=pair.Value;
   if(now>=s.Expires){
    if(s.Priority==0)sessions.Remove(pair.Key);
    else {
     s.Tools.Clear();s.Children.Clear();s.WaitingFor="";
     s.Set(s.Priority==60?"Turn ended":"Inactive","Idle",0,now,180);
    }
   }
  }
 }
 public void Accept(AgentEvent e,DateTime now){
  if(e==null||(e.Source!="Codex"&&e.Source!="Claude")||String.IsNullOrEmpty(e.Session)||e.Session.Length>32)return;
  if(e.Kind!="Input"&&e.Kind!="PostToolUseFailure"&&Array.IndexOf(AgentEvent.Events(e.Source),e.Kind)<0)return;
  string key=e.Source+":"+e.Session;
  AgentSession s;
  if(!sessions.TryGetValue(key,out s)){
   if(sessions.Count>=64)sessions.Remove(sessions.OrderBy(p=>p.Value.Updated).First().Key);
   s=new AgentSession{Source=e.Source,Session=e.Session,Project=e.Project??""};
   s.Set("Connected","Idle",0,now,180);sessions.Add(key,s);
  }
  if(e.Stamp<s.Started||e.Stamp<=s.Ended)return;
  string tool=e.Tool??"";
  if(e.Kind=="SessionEnd"){s.Tools.Clear();s.Children.Clear();s.Set("Session closed","Farewell",15,now,3);return;}
  if(e.Kind=="SessionStart"){if(s.Priority==0)s.Set("Session started","Salute",20,now,3);return;}
  if(e.Kind=="UserPromptSubmit"){
   s.Started=e.Stamp;s.Turn=e.Turn??"";s.Tools.Clear();s.Children.Clear();s.Closed.Clear();s.WaitingFor="";
   s.Work(now,true);return;
  }
  if(!String.IsNullOrEmpty(e.Turn)&&s.Turn!=""&&s.Turn!=e.Turn)return;
  if(e.Kind=="Stop"||e.Kind=="StopFailure"||e.Kind=="Interrupt"){
   s.Ended=e.Stamp;s.Tools.Clear();s.Children.Clear();s.WaitingFor="";
   if(e.Kind=="StopFailure")s.Set("Turn failed","Error",100,now,6);
   else if(e.Kind=="Interrupt")s.Set("Interrupted","Brake",55,now,3);
   else s.Set("Turn ended","Results",60,now,4);
   return;
  }
  if(tool!=""&&s.Closed.Contains(tool))return;
  if(e.Kind=="PermissionRequest"||e.Kind=="Input"||e.Activity=="Input"){
   s.WaitingFor=tool;s.Set(e.Kind=="PermissionRequest"?"Approval requested":"Input requested","Waiting",e.Kind=="PermissionRequest"?90:85,now,90);return;
  }
  bool failed=e.Kind=="PostToolUseFailure"||e.Kind=="PermissionDenied";
  bool post=failed||e.Kind=="PostToolUse";
  s.Tools.TryGetValue(tool,out string finished);
  if(post){
   s.Tools.Remove(tool);
   if(tool!=""){if(s.Closed.Count>2048)s.Closed.Clear();s.Closed.Add(tool);}
  }
  if(e.Kind=="PreToolUse")s.Tools[tool]=e.Activity;
  if(e.Kind=="SubagentStart")s.Children.Add(e.Child??"");
  if(e.Kind=="SubagentStop")s.Children.Remove(e.Child??"");
  if(s.Waiting){
   bool resolved=post&&(s.WaitingFor==""||tool==s.WaitingFor);
   if(!resolved&&!(e.Kind=="PreToolUse"&&s.WaitingFor==""))return;
  }
  s.WaitingFor="";
  if(failed)s.Set("Tool issue",finished=="Testing"?"Failed":"Debugging",65,now,5);
  else if(post&&finished=="Testing"&&e.Activity=="Passed")s.Set("Tests passed","Passed",55,now,4);
  else if(post&&finished=="Downloading")s.Set("Download returned","Package",54,now,7);
  else if(e.Kind=="SubagentStart")s.Set("Deploying helper","Deploy",50,now,45);
  else if(e.Kind=="SubagentStop")s.Set("Helper returned","Report",54,now,4);
  else if(e.Kind=="PreCompact")s.Set("Compacting context","Packing",47,now,45);
  else s.Work(now);
 }
}
