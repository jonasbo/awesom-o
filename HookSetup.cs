using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Diagnostics;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Collections.Concurrent;

static class HookSetup {
 static int Main(string[] args){
  try{
   if(args.Length==1&&args[0]=="--self-test"){SelfTest();return 0;}
   bool testSignal=args.Length==2&&args[0]=="mail"&&args[1]=="--test";
   if(testSignal||args.Length==1&&args[0]=="mail")args=new[]{"emit","Mail","Mail"};
   if(args.Length==3&&(args[0]=="emit"||args[0]=="calendar")){
    var item=new AgentEvent{Source=args[1],Kind="Signal",Activity=args[2],Stamp=DateTime.UtcNow.Ticks};
    if(args[0]=="calendar"){
     if(args[1]!="Teams"&&args[1]!="Outlook")throw new ArgumentException("Expected Teams or Outlook.");
     item.Kind="Calendar";item.Activity="Meeting";
     item.Starts=args[2]=="none"?Array.Empty<long>():args[2].Split(',').Select(s=>new DateTime(long.Parse(s),DateTimeKind.Utc).Ticks).Distinct().Order().Take(100).ToArray();
    }else if(!(args[1]=="Mail"&&args[2]=="Mail")&&(!AgentEvent.Sources.Contains(args[1])||!AgentEvent.Signals.ContainsKey(args[2])))throw new ArgumentException("Unknown source or event. See README.");
    using var pipe=new System.IO.Pipes.NamedPipeClientStream(".",AgentEvent.Pipe(testSignal),System.IO.Pipes.PipeDirection.Out,System.IO.Pipes.PipeOptions.Asynchronous,System.Security.Principal.TokenImpersonationLevel.Identification);
    pipe.Connect(200);
    pipe.Write(JsonSerializer.SerializeToUtf8Bytes(item,AgentEvent.Options));return 0;
   }
   if(args.Length!=2||(args[0]!="Codex"&&args[0]!="Claude")||!new[]{"status","connect","remove"}.Contains(args[1])){
    Console.Error.WriteLine("AwesomoSetup.exe mail | emit SOURCE EVENT | Codex|Claude status|connect|remove");return 2;
   }
   var settings=HookSettings.User(args[0]);
   if(args[1]!="status")settings.Change(args[1]=="connect");
   Console.WriteLine("{0}   {1}   {2}",args[0],settings.Status(),settings.PathName);
   return 0;
  }catch(Exception e){Console.Error.WriteLine(e.Message);return 1;}
 }
 static void Require(bool ok,string name){if(!ok)throw new Exception("Test failed: "+name);}
 static string exe=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"AwesomoHook.exe");
 static void Run(string source,string input){
  var info=new ProcessStartInfo(exe,source+" --test"){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true};
  using(var p=Process.Start(info)){
   p.StandardInput.Write(input);p.StandardInput.Close();
   Require(p.WaitForExit(3000)&&p.ExitCode==0,"helper exit");
   Require(p.StandardOutput.ReadToEnd()==(source=="Codex"?"{}":""),"passive response");
  }
 }
 static void SelfTest(){
  string path=Path.Combine(Path.GetTempPath(),"Awesomo-"+Guid.NewGuid().ToString("N"));
  Directory.CreateDirectory(path);
  foreach(string source in new[]{"Codex","Claude"}){
   string file=Path.Combine(path,source+".json");
   string original=@"{""other"":true,""hooks"":{""Stop"":[{""hooks"":[{""type"":""command"",""command"":""unrelated.exe""}]}]}}";
   File.WriteAllText(file,original);
   var settings=new HookSettings(source,file,exe);
   settings.Change(true);Require(settings.Status()=="Installed",source+" install");
   string once=File.ReadAllText(file);settings.Change(true);
   Require(File.ReadAllText(file)==once,"idempotence");
   settings.Change(false);
   Require(JsonNode.DeepEquals(AgentEvent.Read(original),AgentEvent.Read(File.ReadAllText(file))),"preservation");
   File.WriteAllText(file,"invalid");
   try{settings.Change(true);}catch(JsonException){}
   Require(File.ReadAllText(file)=="invalid","invalid file left alone");
  }
  Console.WriteLine("Both configurations merge, repeat and remove safely.");
  var q=new BlockingCollection<AgentEvent>();
  var board=new AgentBoard();
  var stamp=DateTime.UtcNow;
  string json=@"{""session_id"":""private-session"",""cwd"":""C:/hidden/Example"",""hook_event_name"":""PreToolUse"",""tool_name"":""Bash"",""tool_use_id"":""tool-one"",""tool_input"":{""command"":""npm test private-command""},""prompt"":""private-message""}";
  using(var server=new AgentListener(true,q.Add)){
   Action<string,string> emit=(source,payload)=>{
    Run(source,payload);AgentEvent ev;
    Require(q.TryTake(out ev,3000),"pipe delivery from "+source);
    var wire=JsonSerializer.Serialize(ev,AgentEvent.Options);
    Require(!wire.Contains("private")&&!wire.Contains("hidden")&&!wire.Contains("tool-one"),"redaction");
    board.Accept(ev,stamp);
   };
   emit("Codex",json);Require(board.Top.Detail=="Running tests","test command");
   emit("Claude",json.Replace("PreToolUse","PermissionRequest"));
   Require(board.Top.Source=="Claude"&&board.Top.Waiting,"approval priority");
   emit("Codex",json.Replace("PreToolUse","PostToolUse"));
   Require(board.Top.Waiting&&board.Rows.Count()==2,"isolation");
   emit("Claude",json.Replace("PreToolUse","PostToolUse"));
   Require(!board.Top.Waiting,"resolved permission");
   var codex=board.Rows.Single(s=>s.Source=="Codex");
   Require(codex.Animation(stamp)=="Testing"&&codex.Animation(stamp.AddSeconds(3))=="Thinking","brief tool gesture");
   string edit=json.Replace("Bash","apply_patch").Replace("tool-one","tool-two");
   emit("Codex",edit);
   emit("Codex",edit.Replace("PreToolUse","PostToolUse"));
   Require(codex.Animation(stamp.AddSeconds(2))=="Typing","quick edit remains visible");
   string failure=json.Replace("PreToolUse","PostToolUse").Replace("tool-one","tool-three").Replace("{\"session_id\"", "{\"tool_response\":{\"exit_code\":1},\"session_id\"");
   emit("Codex",failure);
   Require(codex.Detail=="Tool issue","reported command failure");
   Require(AgentEvent.Normalize("Claude","{\"session_id\":\"c\",\"hook_event_name\":\"Notification\",\"notification_type\":\"idle_prompt\"}",1)==null,"idle notification ignored");
   string testing=json.Replace("tool-one","test-result");
   emit("Codex",testing);
   emit("Codex",testing.Replace("PreToolUse","PostToolUse").Replace("{\"session_id\"", "{\"tool_response\":{\"exit_code\":0},\"session_id\""));
   Require(codex.Pose=="Passed","only a confirmed successful test claps");
   emit("Codex",json.Replace("tool-one","child").Replace("PreToolUse","SubagentStart"));Require(codex.Pose=="Deploy","helper deploy");
   emit("Codex",json.Replace("tool-one","child").Replace("PreToolUse","SubagentStop"));Require(codex.Pose=="Report","helper return");
   emit("Codex",json.Replace("PreToolUse","Stop"));
   Require(board.Top.Detail=="Turn ended","stop is neutral");
   emit("Claude",json.Replace("PreToolUse","StopFailure"));
   Require(board.Top.Pose=="Error","terminal failure");
   board.Expire(stamp.AddMinutes(20));board.Expire(stamp.AddMinutes(25));
   Require(!board.Rows.Any(),"expiry");
   emit("Codex",json.Replace("PreToolUse","UserPromptSubmit"));
   board.Expire(stamp.AddSeconds(8));Require(board.Top==null,"idle between hooks");
   emit("Codex",json);
   Require(board.Top.Animation(stamp.AddSeconds(14))=="Monitoring","long command");
   board.Expire(stamp.AddSeconds(76));Require(board.Top==null,"missing completion");
   emit("Codex",json.Replace("PreToolUse","PermissionRequest"));
   board.Expire(stamp.AddSeconds(91));Require(board.Top==null,"stale request");
  }
  Run("Codex",json);Run("Claude","invalid");
  Console.WriteLine("Both helpers delivered redacted events. Priority, recovery, expiry and offline checks passed.");
 }
}
