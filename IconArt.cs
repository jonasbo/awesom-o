using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;

// Icon geometry is in 256-unit coordinates. Small frames prioritize the face.
public sealed class IconArt {
 const string Ink="301E20";
 readonly Graphics g;
 readonly bool small,detail;
 IconArt(Graphics graphics,int size){
  g=graphics;small=size<=24;detail=size>=64;
 }
 public static Bitmap Render(int size){
  int scale=size<64?10:4;
  using(var source=new Bitmap(size*scale,size*scale,PixelFormat.Format32bppPArgb)){
   using(var graphics=Graphics.FromImage(source)){
    graphics.SmoothingMode=SmoothingMode.AntiAlias;
    graphics.ScaleTransform(source.Width/256f,source.Height/256f);
    if(size>=32){
     graphics.TranslateTransform(128,128);graphics.RotateTransform(-4);graphics.TranslateTransform(-128,-128);
    }
    new IconArt(graphics,size).Draw();
   }
   var result=new Bitmap(size,size,PixelFormat.Format32bppArgb);
   using(var output=Graphics.FromImage(result)){
    output.InterpolationMode=InterpolationMode.HighQualityBicubic;
    output.PixelOffsetMode=PixelOffsetMode.HighQuality;
    output.DrawImage(source,new Rectangle(0,0,size,size));
   }
   return result;
  }
 }
 static Color C(string value){return ColorTranslator.FromHtml("#"+value);}
 static Pen Stroke(string color,float width){
  return new Pen(C(color),width){StartCap=LineCap.Round,EndCap=LineCap.Round,LineJoin=LineJoin.Round};
 }
 void Line(string color,float width,params int[] pts){
  using(var pen=Stroke(color,width))g.DrawLines(pen,Points(pts));
 }
 static Point[] Points(int[] coords){
  var pts=new Point[coords.Length/2];
  for(int i=0;i<pts.Length;i++)pts[i]=new Point(coords[2*i],coords[2*i+1]);
  return pts;
 }
 void Shape(string top,string bottom,string edge,float width,params int[] pts){
  using(var path=new GraphicsPath()){
   path.AddPolygon(Points(pts));Paint(path,top,bottom,edge,width);
  }
 }
 void Paint(GraphicsPath path,string top,string bottom,string edge,float width){
  var bounds=path.GetBounds();bounds.Inflate(1,1);
  using(var fill=new LinearGradientBrush(bounds,C(top),C(bottom),85))g.FillPath(fill,path);
  if(edge!=null)using(var pen=Stroke(edge,width))g.DrawPath(pen,path);
 }
 void Box(int x,int y,int w,int h,int r,string a,string b,string edge=null,float width=0){
  using(var path=new GraphicsPath()){
   int d=2*r;
   path.AddArc(x,y,d,d,180,90);path.AddArc(x+w-d,y,d,d,270,90);
   path.AddArc(x+w-d,y+h-d,d,d,0,90);path.AddArc(x,y+h-d,d,d,90,90);
   path.CloseFigure();Paint(path,a,b,edge,width);
  }
 }
 void Oval(int cx,int cy,int rx,int ry,string a,string b,string edge=null,float width=0){
  using(var path=new GraphicsPath()){
   path.AddEllipse(cx-rx,cy-ry,rx*2,ry*2);Paint(path,a,b,edge,width);
  }
 }
 void Wire(string color,float width,int x,int y,int a,int b,int c,int d,int endX,int endY){
  using(var pen=Stroke(color,width))g.DrawBezier(pen,x,y,a,b,c,d,endX,endY);
 }
 void Eye(int x){
  const int y=146;
  if(!small){
   Oval(x,y+4,44,44,"A44E2A","8D3A19");
   Oval(x,y,44,44,"FFF2AC","A3441D",Ink,5);
   Oval(x,y+1,41,41,"FFBA5B","C25B26");
   Oval(x,y+2,37,37,"6C2A12","FFBD60");
   if(detail)for(int i=0;i<4;i++){
    int u=x+(i%2==0?28:-28),v=y+(i<2?28:-28);
    Oval(u,v,3,3,"FFECB6","A24C23","793414",1);
    Line("6D3823",1,u-1,v+1,u+1,v-1);
   }
  }
  int r=small?45:34;
  Oval(x,y,r,r,"10111A","253337","20151A",small?3:2);
  if(!small){
   Wire("445552",2,x-28,y+9,x-26,y+26,x-5,y+34,x+9,y+29);
   Oval(x-1,y,29,30,"142327","16392F");
   Oval(x-1,y,22,28,"15543B","208557");
   Oval(x-1,y,17,26,"50DF81","4DF695");
  }
  Oval(x-1,y,small?21:13,small?31:24,"EFFFF8","79FFA7");
  if(!small)Oval(x-4,y-8,6,10,"FFFFFF","D6FFDA");
 }
 void Draw(){
  // Forked bent-wire aerial, alarm dome and green status lamp.
  float wire=small?13:7;
  Wire(Ink,wire,20,99,35,34,10,53,15,12);
  Wire(Ink,wire,21,89,20,40,47,45,46,9);
  if(!small){
   Wire("BFA491",2,19,87,32,34,9,53,14,12);
   Wire("BFA491",2,20,84,21,40,46,46,45,9);
  }
  else{
   Wire("957469",5,19,87,33,34,9,53,14,12);
   Wire("957469",5,20,84,21,40,46,46,45,9);
  }
  Oval(80,54,small?23:19,18,"FF6751","CC110F",Ink,small?9:5);
  Box(110,23,small?26:21,37,10,"D2FF59","57CE32",Ink,small?9:5);
  if(!small){
   Oval(75,44,7,3,"FFFFFF","FFB684");
   Oval(118,32,4,6,"FFFFFF","E5FFAC");
   Box(56,51,48,9,3,"FFF4DC","86766B",Ink,3);
   Box(106,51,30,9,3,"FFF4DC","86766B",Ink,3);
  }
  if(!small){
   Shape("FFDE9A","EFA55A",Ink,6,14,57,214,53,235,68,31,77);
   Shape("BD662E","804221",Ink,6,14,57,36,73,36,234,14,217);
   Line("F1984C",3,19,73,19,211,27,218);
   Box(8,84,16,35,4,"EBDFCB","695E62",Ink,4);
   Box(28,68,209,169,10,"FFC176","CE6A32",Ink,7);
   Line("FFE7AC",4,36,82,36,77,226,76);
   Line("874321",3,36,229,227,229,230,224);
  }else{
   Box(10,62,236,176,14,"FFCF77","E08A39",Ink,14);
   Line("FFEBB0",6,23,74,232,74);
  }
  if(detail){
   // Paper fibres and creases are confined to the larger Explorer frames.
   var random=new Random(3000);
   using(var pen=new Pen(Color.FromArgb(32,108,52,24),0.9f)){
    for(int i=0;i<1800;i++){
     int x=random.Next(37,225),y=random.Next(79,227);
     g.DrawLine(pen,x,y,x+random.Next(1,5),y);
    }
   }
   Shape("C69970","E9C9A3","936140",1,202,207,230,198,230,216,206,224);
   Line("FFE0B5",2,205,209,227,202);
   Line("BA6E36",2,40,102,50,93,76,88);
   Line("FAD18F",2,40,104,50,95,76,90);
  }
  if(!small){
   int n=0;
   foreach(string tab in new[]{"3AD5D3","FFE635","FF8638"}){
    Box(177+16*n++,75,14,13,2,tab,tab,"99532A",2);
   }
   Line("8D451F",10,148,102,183,90,196,92,205,106);
   Line(Ink,8,148,99,183,87,196,89,205,103);
   if(detail)Line("7C6660",2,148,97,183,85,196,87,205,101);
  }
  Eye(small?76:84);Eye(small?180:182);
  if(small)Box(80,201,96,20,10,Ink,Ink);
  else{
   Box(85,196,96,27,8,"FFDF99","94613B",Ink,4);
   Line("FFEFBB",2,94,199,171,199);
   if(detail){
    for(int i=0;i<9;i++){
     Oval(97+9*i,206,3,3,"241B1A","513329");
     if(i<8)Oval(101+9*i,214,3,3,"241B1A","513329");
    }
   }else for(int i=0;i<6;i++)Line(Ink,7,98+14*i,205,98+14*i,214);
  }
 }
}
