using System;
using System.IO;
using System.Drawing;
using System.Linq;
using System.Text.Json;
using System.Windows.Forms;
using Microsoft.Win32;

sealed partial class Awesomo3000 {
 sealed class Options {
  public int Size {get;set;}=184;
  public bool Sound {get;set;}
  public bool OnTop {get;set;}=true;
  public bool Alerts {get;set;}=true;
  public bool Celebrate {get;set;}=true;
  public bool Quiet {get;set;}
  public bool Follow {get;set;}
  public int SleepMinutes {get;set;}
  public int HideMinutes {get;set;}=15;
  public int MeetingMinutes {get;set;}=5;
  public bool ReceiveMail {get;set;}=true;
  public bool CheckHealth {get;set;}
  public int CheckSeconds {get;set;}=60;
  public string[] Endpoints {get;set;}=Array.Empty<string>();
  public string[] Sources {get;set;}=Array.Empty<string>();
 }
 Options options=new();
 bool watchingPower,batteryLow;
 void WatchPower(bool enable){
  if(watchingPower==enable)return;
  if(enable)SystemEvents.PowerModeChanged+=PowerChange;
  else SystemEvents.PowerModeChanged-=PowerChange;
  watchingPower=enable;
 }
 void PowerChange(object sender,PowerModeChangedEventArgs args){
  if(args.Mode!=PowerModes.StatusChange||shuttingDown||IsDisposed)return;
  var status=SystemInformation.PowerStatus;
  bool low=status.PowerLineStatus==PowerLineStatus.Offline&&status.BatteryLifePercent<=.15f;
  if(low&&!batteryLow)BeginInvoke(new Action(()=>Signal(new AgentEvent{Source="Windows",Activity="LowBattery"})));
  batteryLow=low;
 }
 string OptionsPath=>Path.Combine(folder,"preferences.json");
 ToolStripMenuItem sounds,onTop;
 void ReadOptions(){
  if(!test&&File.Exists(OptionsPath))try{
   options=JsonSerializer.Deserialize<Options>(File.ReadAllText(OptionsPath))??new Options();
  }catch(Exception){}
  options.Size=Math.Clamp(options.Size,100,200);
  options.Sources??=Array.Empty<string>();
  options.SleepMinutes=Math.Clamp(options.SleepMinutes,0,1440);
  options.HideMinutes=Math.Clamp(options.HideMinutes,0,1440);
  options.MeetingMinutes=Math.Clamp(options.MeetingMinutes,0,120);
  options.CheckSeconds=Math.Clamp(options.CheckSeconds,15,3600);
  options.Endpoints=(options.Endpoints??Array.Empty<string>()).Where(ValidHealthUrl).Distinct().Take(32).ToArray();
 }
 void ApplyPreferences(){
  WatchPower(!test&&options.Sources.Contains("Windows"));
  onTop.Checked=TopMost=options.OnTop;
  alertsEnabled=options.Alerts;
  Post("height|"+options.Size);
  Post("quiet|"+(options.Quiet?"on":"off"));
  sounds.Checked=options.Sound;Post("sound|"+(options.Sound?"on":"off"));
 }
 void SaveOptions(){
  ApplyPreferences();
  if(!test)try{File.WriteAllText(OptionsPath,JsonSerializer.Serialize(options));}
  catch(IOException ex){MessageBox.Show(ex.Message,Text);}
 }
 void PreferencesMenu(){
  ReadOptions();
  sounds=new ToolStripMenuItem("Mechanical sounds",null,(s,e)=>{options.Sound=!options.Sound;SaveOptions();});
  onTop=new ToolStripMenuItem("Always on top",null,(s,e)=>{options.OnTop=!options.OnTop;SaveOptions();});
  menu.Items.Add(sounds);menu.Items.Add(onTop);
  menu.Items.Add("Settings…",null,(s,e)=>Settings());
 }
 const string RunKey=@"Software\Microsoft\Windows\CurrentVersion\Run";
 void Settings(){
  using var f=new Form{Text="AWESOM-O 3000   /   Settings",Icon=tray.Icon,StartPosition=FormStartPosition.CenterScreen,FormBorderStyle=FormBorderStyle.FixedDialog,MaximizeBox=false,MinimizeBox=false,ClientSize=new Size(542,532),Font=new Font("Segoe UI",10),BackColor=Color.FromArgb(246,246,239),ForeColor=Color.FromArgb(32,59,56)};
  void Heading(string text,int y)=>f.Controls.Add(new Label{Text=text,Bounds=new Rectangle(20,y,490,30),Font=new Font("Segoe UI",12,FontStyle.Bold)});
  CheckBox Toggle(string text,bool value,int x,int y){
   var control=new CheckBox{Text=text,Checked=value,Bounds=new Rectangle(x,y,245,30)};
   f.Controls.Add(control);return control;
  }
  Heading("Appearance and behaviour",15);
  f.Controls.Add(new Label{Text="Height (px)",Bounds=new Rectangle(22,55,100,25)});
  var size=new NumericUpDown{Minimum=100,Maximum=200,Increment=4,Value=options.Size,Bounds=new Rectangle(126,52,120,30)};f.Controls.Add(size);
  var sound=Toggle("Mechanical sounds",options.Sound,22,92);
  var alerts=Toggle("Request notifications",options.Alerts,271,92);
  var quiet=Toggle("Quiet idle and fewer gestures",options.Quiet,22,125);
  var celebrate=Toggle("Clap for passed tests",options.Celebrate,271,125);
  var follow=Toggle("Show active app badge",options.Follow,22,158);
  using var key=Registry.CurrentUser.OpenSubKey(RunKey);
  var startup=Toggle("Start with Windows",key?.GetValue(Text)!=null,271,158);
  bool wasStartup=startup.Checked;
  Heading("Local event sources",205);
  f.Controls.Add(new Label{Text="Allow local script events. Windows also enables low battery alerts.\r\nSee README for triggers and Microsoft 365 setup.",Bounds=new Rectangle(22,243,500,49)});
  var list=new CheckedListBox{Bounds=new Rectangle(22,302,490,143),MultiColumn=true,ColumnWidth=225,CheckOnClick=true,BorderStyle=BorderStyle.FixedSingle};
  foreach(string name in AgentEvent.Sources)list.Items.Add(name,options.Sources.Contains(name));
  f.Controls.Add(list);
  var agents=new Button{Text="Agent activity…",Bounds=new Rectangle(22,474,124,36)};
  var timing=new Button{Text="Alerts and idle…",Bounds=new Rectangle(152,474,135,36)};
  timing.Click+=(s,e)=>AlertSettings();f.Controls.Add(timing);
  agents.Click+=(s,e)=>{f.Close();OpenPanel();};
  var save=new Button{Text="Save",DialogResult=DialogResult.OK,Bounds=new Rectangle(405,474,107,36)};
  var cancel=new Button{Text="Cancel",DialogResult=DialogResult.Cancel,Bounds=new Rectangle(295,474,105,36)};
  f.Controls.AddRange(new Control[]{agents,cancel,save});f.AcceptButton=save;f.CancelButton=cancel;
  if(test){
   f.Opacity=0;f.ShowInTaskbar=false;f.StartPosition=FormStartPosition.Manual;f.Location=new Point(-16000,-16000);f.Show();
   using var screenshot=new Bitmap(f.Width,f.Height);f.DrawToBitmap(screenshot,new Rectangle(Point.Empty,f.Size));
   screenshot.Save(Path.Combine("checks","settings.png"),System.Drawing.Imaging.ImageFormat.Png);return;
  }
  if(f.ShowDialog()!=DialogResult.OK)return;
  options.Size=(int)size.Value;
  options.Quiet=quiet.Checked;options.Celebrate=celebrate.Checked;options.Follow=follow.Checked;
  options.Sound=sound.Checked;options.Alerts=alerts.Checked;
  options.Sources=list.CheckedItems.Cast<string>().ToArray();ScheduleMeeting();
  SaveOptions();
  if(panel!=null&&!panel.IsDisposed){panel.Close();OpenPanel();}
  if(startup.Checked!=wasStartup)try{
   using var run=Registry.CurrentUser.CreateSubKey(RunKey);
   if(startup.Checked)run.SetValue(Text,"\""+Application.ExecutablePath+"\"");else run.DeleteValue(Text,false);
  }catch(Exception ex){MessageBox.Show(ex.Message,Text);}
 }
}
