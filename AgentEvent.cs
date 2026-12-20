using System;
using System.IO;
using System.IO.Pipes;
using System.Text;
using System.Text.RegularExpressions;
using System.Diagnostics;
using System.Security.Principal;
using System.Security.Cryptography;
using System.Text.Json;
using System.Text.Json.Nodes;

// Wire format deliberately excludes prompts, tool arguments, results and full paths.
sealed class AgentEvent {
 public static readonly string[] Sources={"Outlook","Teams","VisualStudio","VSCode","Git","Windows","Browser","PowerShell","Docker","Excel"};
 public static readonly System.Collections.Generic.Dictionary<string,string> Signals=new(){
  ["Mail"]="Mail",["Meeting"]="Meeting",["InMeeting"]="Salute",["Call"]="Attention",["Mention"]="Attention",
  ["Build"]="Building",["Debug"]="Debugging",["Test"]="Testing",["Passed"]="Passed",["Failed"]="Failed",
  ["Download"]="Package",["Command"]="Terminal",["Conflict"]="Error",["Commit"]="Success",["Merge"]="Wiring",
  ["LowBattery"]="Warning",["Complete"]="Success",["Error"]="Error",["Calculate"]="Calculating",["Idle"]="Idle"
 };
 public string Source,Session,Project,Kind,Activity,Tool,Turn,Child;
 public long Stamp;
 public long[] Starts {get;set;}
 public static string Pipe(bool test){
  return "Awesomo3000.v1."+WindowsIdentity.GetCurrent().User.Value+"."+Process.GetCurrentProcess().SessionId+(test?".test":"");
 }
 public static string Id(string value){
  if(String.IsNullOrEmpty(value))return "";
  using(var hash=SHA256.Create())return BitConverter.ToString(hash.ComputeHash(Encoding.UTF8.GetBytes(value)),0,8).Replace("-","");
 }
 public static string[] Events(string source){
  string common="SessionStart SessionEnd UserPromptSubmit PreToolUse PermissionRequest PostToolUse SubagentStart SubagentStop PreCompact PostCompact Stop";
  return (common+(source=="Claude"?" Notification PostToolUseFailure StopFailure PermissionDenied":" Interrupt")).Split(' ');
 }
 public static readonly JsonSerializerOptions Options=new(){IncludeFields=true};
 public static JsonObject Read(string json){
  return JsonNode.Parse(json,null,new JsonDocumentOptions{MaxDepth=80,AllowDuplicateProperties=false}) as JsonObject
     ?? throw new JsonException("Expected an object");
 }
 static string Text(JsonNode v)=>v is JsonValue value&&value.TryGetValue<string>(out var s)?s:"";
 static string Classify(string name,string command){
  var n=name.ToLowerInvariant();
  if(n=="askuserquestion"||n=="request_user_input"||n=="exitplanmode")return "Input";
  if(n=="apply_patch"||n=="edit"||n=="write"||n=="multiedit"||n=="notebookedit")return "Editing";
  if(n.Contains("download"))return "Downloading";
  if(n=="webfetch"||n=="websearch"||n.Contains("web__run")||n.Contains("browser"))return "Research";
  if(n=="grep"||n=="glob"||n.Contains("search"))return "Searching";
  if(n=="read"||n.Contains("read_file"))return "Reading";
  if(n=="agent"||n=="task"||n=="spawn_agent")return "Delegating";
  if(n=="bash"||n=="powershell"||n=="exec_command"||n=="shell_command"||n=="shell"){
   string s=command.Substring(0,Math.Min(1024,command.Length)).TrimStart().ToLowerInvariant();
   if(Regex.IsMatch(s,@"\b(debugger|gdb|lldb|debugpy)\b|^debug\b"))return "Debugging";
   if(Regex.IsMatch(s,@"^(curl|wget|invoke-webrequest|start-bitstransfer)\b"))return "Downloading";
   if(Regex.IsMatch(s,@"^(rg|grep|find|select-string|git grep)\b"))return "Searching";
   if(Regex.IsMatch(s,@"^(git (merge|rebase)|npm link|dotnet add)\b"))return "Wiring";
   if(Regex.IsMatch(s,@"^(git (apply|cherry-pick)|patch)\b"))return "Welding";
   if(Regex.IsMatch(s,@"\b(test|pytest|unittest|jest|vitest|mocha|test\.cjs|test\.js|invoke-pester)\b"))return "Testing";
   if(Regex.IsMatch(s,@"\b(build|msbuild|compile|make|cmake|csc)\b"))return "Building";
   if(Regex.IsMatch(s,@"^(rg|grep|cat|ls|dir|find|type|get-content|get-childitem|select-string|git (diff|show|log|status))\b"))return "Reading";
   if(Regex.IsMatch(s,@"^(set-content|add-content|apply_patch|out-file)\b"))return "Editing";
   return "Command";
  }
  return "Tool";
 }
 public static AgentEvent Normalize(string source,string input,long stamp){
  if(source!="Claude"&&source!="Codex")return null;
  var obj=Read(input);
  string kind=Text(obj["hook_event_name"]),session=Text(obj["session_id"]);
  if(session==""||Array.IndexOf(Events(source),kind)<0)return null;
  string cwd=Text(obj["cwd"]).TrimEnd('/','\\');
  string project=Regex.Replace(cwd.Substring(Math.Max(cwd.LastIndexOf('/'),cwd.LastIndexOf('\\'))+1),@"[^\w. ()-]","_");
  string activity="";
  if(kind=="Notification"){
   string note=Text(obj["notification_type"]);
   if(note!="permission_prompt"&&note!="elicitation_dialog")return null;
   kind=note=="permission_prompt"?"PermissionRequest":"Input";
  }
  if(kind=="PreToolUse"){
   var args=obj["tool_input"] as JsonObject;
   activity=Classify(Text(obj["tool_name"]),args==null?"":Text(args["command"]??args["cmd"]));
  }
  if(kind=="PostToolUse"){
   var result=obj["tool_response"] as JsonObject;
   if(result!=null){
    if(Int32.TryParse(""+(result["exit_code"]??result["exitCode"]),out int code)){
     if(code==0)activity="Passed";else kind="PostToolUseFailure";
    }
    if(String.Equals(""+(result["is_error"]??result["isError"]),"True",StringComparison.OrdinalIgnoreCase))kind="PostToolUseFailure";
   }
  }
  return new AgentEvent{Source=source,Session=Id(session),Project=project.Substring(0,Math.Min(45,project.Length)),Kind=kind,
    Tool=Id(Text(obj["tool_use_id"])),Turn=Id(Text(obj["turn_id"])),Child=Id(Text(obj["agent_id"])),Activity=activity,Stamp=stamp};
 }
}

#if HOOK
static class AwesomoHook {
 // Run as a one-way observer. Even a missing desktop process must leave the agent alone.
 public static int Main(string[] args){
  try{
   if(args.Length<1)return 0;
   long stamp=Process.GetCurrentProcess().StartTime.ToUniversalTime().Ticks;
   var input=new StringBuilder();var chunk=new char[8192];
    using(var stdin=new StreamReader(Console.OpenStandardInput(),Encoding.UTF8)){
     int read;while((read=stdin.Read(chunk,0,chunk.Length))>0){
      if(input.Length+read>8388608){while(stdin.Read(chunk,0,chunk.Length)>0){}return 0;}
      input.Append(chunk,0,read);
     }
    }
   using(var client=new NamedPipeClientStream(".",AgentEvent.Pipe(args.Length>1&&args[1]=="--test"),PipeDirection.Out,PipeOptions.Asynchronous,TokenImpersonationLevel.Identification)){
    client.Connect(65);
    var item=AgentEvent.Normalize(args[0],input.ToString(),stamp);
    if(item!=null){
     byte[] bytes=Encoding.UTF8.GetBytes(JsonSerializer.Serialize(item,AgentEvent.Options));
     client.WriteAsync(bytes,0,bytes.Length).Wait(200);
    }
   }
  }catch(Exception){}
  finally{try{if(args.Length>0&&args[0]=="Codex")Console.Write("{}");}catch(Exception){}}
  return 0;
 }
}
#endif
