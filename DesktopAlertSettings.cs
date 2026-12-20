using System;
using System.IO;
using System.Drawing;
using System.Linq;
using System.Windows.Forms;

sealed partial class Awesomo3000 {
 Form alertWindow;
 void AlertSettings(){
  if(alertWindow!=null){alertWindow.Activate();return;}
  using var f=new Form{Text=Text+"   /   Reminders, health and idle",Icon=tray.Icon,
   StartPosition=FormStartPosition.CenterScreen,FormBorderStyle=FormBorderStyle.FixedDialog,MaximizeBox=false,MinimizeBox=false,
   ClientSize=new Size(585,646),Font=new Font("Segoe UI",10),BackColor=Color.FromArgb(246,246,239),ForeColor=Color.FromArgb(32,59,56)};
  alertWindow=f;
  Label Line(string text,int y,bool title=false){
   var control=new Label{Text=text,Bounds=new Rectangle(24,y,540,title?29:24)};
   if(title)control.Font=new Font("Segoe UI",12,FontStyle.Bold);
   f.Controls.Add(control);return control;
  }
  NumericUpDown Number(string text,int y,int min,int max,int value){
   var label=Line(text,y+2);label.Width=405;
   var n=new NumericUpDown{Minimum=min,Maximum=max,Value=value,Bounds=new Rectangle(445,y,112,29)};
   f.Controls.Add(n);return n;
  }
  CheckBox Toggle(string text,int y,bool enabled){
   var n=new CheckBox{Text=text,Checked=enabled,Bounds=new Rectangle(24,y,533,27)};
   f.Controls.Add(n);return n;
  }
  Line("Idle behaviour",16,true);
  var sleep=Number("Sleep after this many idle minutes",52,0,1440,options.SleepMinutes);
  var hide=Number("Hide and unload after this many idle minutes",88,0,1440,options.HideMinutes);
  Line("Both count from the last activity. Set either to 0 to turn it off.",124);
  Line("Mail and meetings",159,true);
  var mail=Toggle("Accept mail notifications from local apps",190,options.ReceiveMail);
  var lead=Number("Minutes before meetings (0 turns reminders off)",226,0,120,options.MeetingMinutes);
  Line("Enable Teams in Settings and run Microsoft365.ps1 -Meetings.",262);
  Line("Health checks",295,true);
  var enabled=Toggle("Monitor these HTTPS endpoints",327,options.CheckHealth);
  var seconds=Number("Seconds between checks",364,15,3600,options.CheckSeconds);
  Line("One URL per line. Save to apply changes and check now.",399);
  var urls=new TextBox{Multiline=true,WordWrap=false,ScrollBars=ScrollBars.Both,Bounds=new Rectangle(25,427,532,75),Lines=options.Endpoints};
  f.Controls.Add(urls);
  var results=new TextBox{ReadOnly=true,Multiline=true,ScrollBars=ScrollBars.Vertical,Bounds=new Rectangle(25,510,532,68),BackColor=Color.White};
  f.Controls.Add(results);
  updateHealth=()=>results.Text=lastCheck+Environment.NewLine+string.Join(Environment.NewLine,healthResults.Select(pair=>pair.Value+"    "+pair.Key));
  updateHealth();
  var preview=new Button{Text="Preview alarm",Bounds=new Rectangle(25,593,150,35)};
  preview.Click+=(s,e)=>Act("Alarm");
  var cancel=new Button{Text="Cancel",Bounds=new Rectangle(320,593,112,35),DialogResult=DialogResult.Cancel};
  var save=new Button{Text="Save",Bounds=new Rectangle(445,593,112,35)};
  f.Controls.AddRange(new Control[]{preview,cancel,save});f.AcceptButton=save;f.CancelButton=cancel;
  save.Click+=(s,e)=>{
   var endpoints=urls.Lines.Select(x=>x.Trim()).Where(x=>x.Length>0).Distinct().ToArray();
   if(endpoints.Length>32||endpoints.Any(url=>!ValidHealthUrl(url))||enabled.Checked&&endpoints.Length==0){
    MessageBox.Show(f,"Enter up to 32 HTTPS URLs without embedded credentials or fragments, or disable monitoring.",Text);return;
   }
   options.SleepMinutes=(int)sleep.Value;options.HideMinutes=(int)hide.Value;
   options.ReceiveMail=mail.Checked;options.MeetingMinutes=(int)lead.Value;
   options.CheckSeconds=(int)seconds.Value;options.CheckHealth=enabled.Checked;options.Endpoints=endpoints;
   SaveOptions();ConfigureHealth();ScheduleMeeting();
   if(ready&&action=="Sleep")Act("Idle");
   f.DialogResult=DialogResult.OK;
  };
  try{
   if(test){
    f.Opacity=0;f.ShowInTaskbar=false;f.StartPosition=FormStartPosition.Manual;f.Location=new Point(-16000,-16000);f.Show();
    using var image=new Bitmap(f.Width,f.Height);f.DrawToBitmap(image,new Rectangle(Point.Empty,f.Size));
    image.Save(Path.Combine("checks","alerts.png"),System.Drawing.Imaging.ImageFormat.Png);
   }else f.ShowDialog();
  }finally{updateHealth=null;alertWindow=null;}
 }
}
