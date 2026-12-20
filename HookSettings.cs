using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Text.Json;
using System.Text.Json.Nodes;

sealed class HookSettings {
 internal readonly string Source,PathName,Exe;
 internal HookSettings(string source,string file,string exe){Source=source;PathName=file;Exe=exe;}
 internal static HookSettings User(string source){
  bool codex=source=="Codex";
  string dir=Environment.GetEnvironmentVariable(codex?"CODEX_HOME":"CLAUDE_CONFIG_DIR");
  if(string.IsNullOrWhiteSpace(dir))dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),codex?".codex":".claude");
  return new HookSettings(source,Path.Combine(dir,codex?"hooks.json":"settings.json"),Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"AwesomoHook.exe"));
 }
 JsonObject Handler(string kind){
  string path=Exe.Replace('\\','/');
  var h=new JsonObject{{"type","command"},{"timeout",2}};
  if(Source=="Codex"){
   if(path.IndexOfAny(new[]{'$','%','!','`','"','\n','\r'})>=0)throw new IOException("Move AWESOM-O 3000 to a simple path before installing hooks.");
   h["command"]=(Regex.IsMatch(path,@"^[A-Za-z]:/[\w./-]+$")?path:"\""+path+"\"")+" Codex";
  }else{
   h["command"]=Exe;h["args"]=new JsonArray("Claude");
  }
  if(kind!="SessionEnd")h["async"]=true;
  return h;
 }
 static bool Ours(JsonNode h){
  if(h is not JsonObject||(string)h["type"]!="command")return false;
  string command=(string)h["command"]??"";
  return Regex.IsMatch(command,@"^""?[A-Za-z]:/[^""]*/AwesomoHook\.exe""? Codex$",RegexOptions.IgnoreCase)
    ||(command.EndsWith("\\AwesomoHook.exe",StringComparison.OrdinalIgnoreCase)&&JsonNode.DeepEquals(h["args"],new JsonArray("Claude")));
 }
 static JsonObject Parse(string text){
  if(text==null)return new JsonObject();
  var doc=AgentEvent.Read(text);
  if(doc["hooks"]!=null&&!(doc["hooks"] is JsonObject))throw new InvalidDataException("Expected a hooks object. File unchanged.");
  return doc;
 }
 internal string Status(){
  try{
   var doc=Parse(File.Exists(PathName)?File.ReadAllText(PathName):null);
   var hooks=doc["hooks"] as JsonObject;if(hooks==null)return "Off";
   int installed=0,ours=0;
   var events=AgentEvent.Events(Source);
   foreach(string kind in events){
    var groups=hooks[kind] as JsonArray;if(groups==null)continue;
    var handlers=groups.SelectMany(g=>g["hooks"] as JsonArray??new JsonArray()).Where(Ours).ToArray();
    ours+=handlers.Length;
    if(handlers.Length==1&&JsonNode.DeepEquals(handlers[0],Handler(kind)))installed++;
   }
   return ours==0?"Off":installed==events.Length?"Installed":"Needs update";
  }catch(Exception){return "Check file";}
 }
 internal void Change(bool enable){
  string original=File.Exists(PathName)?File.ReadAllText(PathName):null;
  var doc=Parse(original);
  if(enable&&!File.Exists(Exe))throw new FileNotFoundException("Missing AwesomoHook.exe");
  if(!enable&&doc["hooks"]==null)return;
  if(doc["hooks"]==null)doc["hooks"]=new JsonObject();
  var hooks=(JsonObject)doc["hooks"];
  foreach(string kind in AgentEvent.Events(Source)){
   if(hooks[kind]==null&&!enable)continue;
   if(hooks[kind]==null)hooks[kind]=new JsonArray();
   var groups=hooks[kind] as JsonArray;
   if(groups==null)throw new InvalidDataException(kind+" is not an array. File unchanged.");
   foreach(var group in groups.ToArray()){
    var list=group["hooks"] as JsonArray;
    if(list==null)throw new InvalidDataException("Unknown hook format. File unchanged.");
    var old=list.Where(Ours).ToArray();
    foreach(var item in old)list.Remove(item);
    if(old.Length>0&&list.Count==0)groups.Remove(group);
   }
   if(enable)groups.Add(new JsonObject{{"hooks",new JsonArray(Handler(kind))}});
   if(groups.Count==0)hooks.Remove(kind);
  }
  if(hooks.Count==0)doc.Remove("hooks");
  if(JsonNode.DeepEquals(Parse(original),doc))return;
  Directory.CreateDirectory(Path.GetDirectoryName(PathName));
  string temp=PathName+"."+Guid.NewGuid().ToString("N")+".tmp";
  try{
   File.WriteAllText(temp,doc.ToJsonString(new JsonSerializerOptions{WriteIndented=true,MaxDepth=80})+Environment.NewLine,new UTF8Encoding(false));
   if(original==null)File.Move(temp,PathName);
   else{
    if(original!=File.ReadAllText(PathName))throw new IOException("Settings changed. Retry.");
    File.Replace(temp,PathName,PathName+"."+DateTime.UtcNow.ToString("yyyyMMdd-HHmmss-fffffff")+".awesomo.bak");
   }
  }finally{if(File.Exists(temp))File.Delete(temp);}
 }
}
