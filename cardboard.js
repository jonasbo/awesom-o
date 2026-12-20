// Cardboard motion preview. All dimensions below are in the same rig space
// as the tool poses. The approved artwork supplies materials for rigid panels.
const boxArt=new Image();
function isStride(id){return states[id]==='Walk'||states[id]==='Run'}
function walkingPose(p,t,run){
 const extent=max(24,min(720,w/(2*k)-234));
 const rate=min(run?3:2,(run?880:380)/extent);
 const phase=(source?.walking===1?source.walkPhase:0)+t*rate;
 const angle=Math.asin(.88*sin(phase))/Math.asin(.88);
 const facing=Math.tanh(5.5*cos(phase));
 p.walking=1;p.walkPhase=phase;
 p.x=extent*angle;
 p.base=1.48*facing;p.body=1.26*facing;
 // Lead with the eyes just before each change of direction.
 p.head=(run?1.12:.9)*Math.tanh(4*cos(phase+.19));
 p.eyeX=21*Math.tanh(4*cos(phase+.3));p.eyeY=run?7:2;
 p.tilt=.055*facing;p.lean=(run?.116:.035)*facing;
 p.drive=abs(facing);p.nod=run?7:-2;
 p.antenna=-facing*(run?.33:.12);
}
// Finish the walk before reaching for a keyboard, paper or other prop.
function walkHome(from,t,duration){
 const u=t/duration,turn=-Math.sign(from.x);
 const face=ramp(u,0,.25)-ramp(u,.7,1);
 const p=blend(from,neutral(t),ramp(u,.04,.96));
 p.x=from.x*(1-ramp(u,.19,.88));
 p.base=mix(p.base,turn*1.48,face);
 p.body=mix(p.body,turn*1.23,face);
 p.head=mix(p.head,turn*.98,ramp(u,0,.17)-ramp(u,.64,.93));
 p.drive=mix(p.drive,1,face);
 return p
}
const gait={last:-1,x:0,z:0,yaw:0,phase:0,amount:0,speed:0,forward:1};
function stepPose(p,now){
 const g=gait,dt=(now-g.last)/1000,dx=p.x-g.x,dz=p.z-g.z,turn=wrap(p.base-g.yaw);
 const reset=g.last<0||dt<=0||dt>.2||reduced.matches||!!drag;
 g.last=now;g.x=p.x;g.z=p.z;g.yaw=p.base;
 const travel=reset?0:Math.hypot(dx,dz,turn*74);
 const speed=travel/max(dt,.001);
 const old=g.phase;
 g.speed=reset?0:mix(g.speed,speed,1-exp(-dt*18));
 const run=ramp(g.speed,370,880);
 const length=mix(75,122,run)+34*ramp(g.speed,1030,1650);
 const tempo=min(10,speed/length);
 g.phase+=tempo*max(0,dt);
 g.amount=reset?0:mix(g.amount,ramp(g.speed,8,157),1-exp(-dt*28));
 const moving=g.amount*(1-ramp(p.lift,0,14));
 const beat=sin(PI*g.phase),bounce=beat*beat*moving;
 if(soundEnabled&&moving>.45&&Math.floor(old)!==Math.floor(g.phase)){
  const odd=Math.floor(g.phase)%2;
  mechanism('metal',odd?890:1130,0,.048,0,.072);
  mechanism('boop',odd?152:170,77,.052,0,.043)
 }
 const advance=sin(p.base)*dx+cos(p.base)*dz;
 // A pivot takes short steps in place, without throwing a foot forward.
 if(reset)g.forward=1;
 else if(travel>.01)g.forward=mix(g.forward,advance/travel,1-exp(-dt*30));
 const stride=length*g.forward;
 // The stance foot travels backwards in torso space. In world space it stays
 // on its contact patch until toe-off. The opposite foot clears the floor.
 const feet=[-1,1].map(sign=>{
  const u=(g.phase+(sign===1?1:0))%2;
  const swing=u>1?sin(PI*(u-1)):0;
  const reach=u<1?.5-u:ease(u-1)-.5;
  const reachZ=reach*stride*moving+sign*7;
  const side=sign*86;
  return {sign,x:side*cos(p.base)+reachZ*sin(p.base),
   z:reachZ*cos(p.base)-side*sin(p.base),up:swing*moving*(19+run*13),
   tilt:swing*cos(u*PI)*.57*moving*sin(p.base)*g.forward}
 }).sort((a,b)=>a.z-b.z);
 const shift=beat*moving;
 return {...p,feet,step:shift,haste:run,
  pump:cos(PI*g.phase-.25)*moving*g.forward,
  hop:bounce*(7+run*10),lean:p.lean+.043*shift*cos(p.base),
  body:p.body+.075*shift,tilt:p.tilt-.043*shift,nod:p.nod+3*shift,
  antenna:p.antenna+.15*shift-.07*bounce};
}

// UV coordinates of the top-left, top-right and lower-left corners on the
// unmodified concept. Only surface textures are sampled. Face lights, limbs,
// sleeves, wires, folds and the walking blocks are articulated.
const kraftUV={
 face:[322,323,888,229,386,688],side:[198,354,317,326,263,708],
 chest:[408,721,822,685,404,1006],plain:[379,355,502,330,391,396],
 flap:[533,1018,637,1006,548,1074],sole:[345,1120,539,1119,345,1150],
 tape:[874,501,940,478,893,556]
};
function material(name,x,y,width,height){
 const [sx,sy,rx,ry,bx,by]=kraftUV[name];
 const a=rx-sx,b=ry-sy,d=bx-sx,e=by-sy,det=a*e-b*d;
 c.save();c.beginPath();c.rect(x,y,width,height);c.clip();c.translate(x,y);
 c.transform(width*e/det,-height*b/det,-width*d/det,height*a/det,0,0);
 const left=min(0,a)+min(0,d),top=min(0,b)+min(0,e);
 const pw=abs(a)+abs(d),ph=abs(b)+abs(e);
 c.drawImage(boxArt,sx+left,sy+top,pw,ph,left,top,pw,ph);
 c.restore()
}
function flatKraft(x,y,width,height,dark=0){
 material('plain',x,y,width,height);
 c.fillStyle=shade(c.createLinearGradient(x,y,x+width*.3,y+height),
  ['#ffd79842','#84411339','#62290470']);c.fillRect(x,y,width,height);
 if(dark){c.fillStyle='rgba(49,20,3,'+dark+')';c.fillRect(x,y,width,height)}
}
function edgeLine(x,y,u,v,color,width){
 c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.lineWidth=width;c.strokeStyle=color;c.stroke()
}
function cardboardBox(yaw,width,depth,height,drawFace,drawSide,drawHem){
 const elevation=.067;
 const corner=(x,z)=>[x*cos(yaw)+z*sin(yaw),(-x*sin(yaw)+z*cos(yaw))*elevation-height/2];
 const a=corner(-width/2,-depth/2),b=corner(width/2,-depth/2),
       d=corner(width/2,depth/2),e=corner(-width/2,depth/2);
 c.beginPath();for(const point of [a,b,d,e])c.lineTo(...point);c.closePath();
 c.fillStyle='#edb36f';c.fill();c.strokeStyle='#874722';c.lineWidth=2;c.stroke();
 function panel(theta,wid,deep,paint,back){
  const co=cos(theta),s=sin(theta);
  if(co<.001)return;
  c.save();
  c.transform(co,-s*elevation,0,1,s*deep/2,co*deep*elevation/2);
  const x=-wid/2,y=-height/2;
  c.beginPath();c.roundRect(x-1,y,wid+2,height,3);c.fillStyle='#a65925';c.fill();
  c.save();c.clip();paint(x,y,wid,height,back);
  c.fillStyle=shade(c.createLinearGradient(x,y,x+wid,y),['#5d280d54','#fee4a611','#fff4ba05','#7232113d']);
  c.fillRect(x,y,wid,height);
  c.restore();
  if(drawHem)drawHem(x,y+height,wid);
  edgeLine(x,y,x+wid,y,'#ffdb98',2.4);
  edgeLine(x,y+height,x+wid,y+height,'#56260d',3);
  edgeLine(x+1,y,x+1,y+height,'#743814',3);
  edgeLine(x+wid-1,y,x+wid-1,y+height,'#61341a',2);
  edgeLine(x+4,y,x+4,y+height,'#ffdb9a99',1.8);
  c.restore()
 }
 const back=cos(yaw)<0;
 panel(yaw+(back?PI:0),width,depth,drawFace,back);
 panel(yaw-(sin(yaw)>0?PI/2:-PI/2),depth,width,drawSide,sin(yaw)<0);
}
function cardboardFoot(foot,p){
 const {x,z,up,tilt,sign}=foot;
 const y=z*.067;
 c.save();c.translate(x,y);
 const width=106*abs(cos(p.base))+112*abs(sin(p.base));
 c.globalAlpha=clamp(1-(up+p.lift)/42)*.68;
 ellipse(0,0,width*.65,9,shade(c.createLinearGradient(-width*.65,0,width*.65,0),['#37211300','#251208','#33211100']));
 c.globalAlpha=1;
 c.translate(0,-16-up-p.lift-abs(tilt)*width*.36);
 c.rotate(tilt-.18*sign*ramp(p.lift,0,60));
 const block=(x,y,wid,hgt)=>{
  material('sole',x,y,wid,hgt);
  c.fillStyle=shade(c.createLinearGradient(x,y,x,y+hgt),['#2c1306b0','#60330d18','#1b0e0652']);
  c.fillRect(x,y,wid,hgt)
 };
 const yaw=p.base+sign*.055;
 cardboardBox(yaw,108,130,26,block,block);
 // A separate cuff on each foot lets one tuck under the box while
 // the other takes the weight. The tops stay hidden inside the shell.
 c.translate(0,-32);
 const cuff=(x,y,wid,hgt)=>{
  flatKraft(x,y,wid,hgt,.18);
  for(let i=0;i<3;i++){
   const dx=wid/3,l=x+i*dx,len=hgt-(i%2?7:2);
   material('flap',l,y,dx+1,len);
   edgeLine(l,y+len,l+dx,y+len,'#562607',2);
   edgeLine(l,y,l,y+len,'#42200e66',2)
  }
  c.fillStyle=shade(c.createLinearGradient(0,y,0,y+hgt),['#271508eb','#321705a8','#52240528']);
  c.fillRect(x,y,wid,hgt)
 };
 cardboardBox(yaw,117,144,63,cuff,cuff);
 c.restore()
}
// The same panel dimensions and local openings drive the arm roots at any yaw.
const chestWidth=386,chestDepth=218,armholeX=163,armholeY=-37;
const openingWidth=22,openingHeight=34;
function chestY(p){return -158+p.bob*.28}
function shoulder(p,sign){
 const s=sin(p.body),co=cos(p.body),x=sign*armholeX,z=chestDepth/2;
 return {x:x*co+z*s,y:chestY(p)+armholeY+.067*(z*co-x*s)}
}
function cardboardBody(p){
 c.save();c.translate(0,chestY(p));
 rod(0,-70,0,-157,65);
 const chest=(x,y,wid,hgt,back)=>{
  if(back){
   flatKraft(x,y,wid,hgt,.18);material('tape',-21,y,42,hgt)
  }else{
   // Keep the instrumentation at its original aspect on the wider carton.
   flatKraft(x,y,wid,hgt);
   c.save();c.beginPath();c.roundRect(-133,18,266,75,6);
   c.strokeStyle='#7a4421';c.lineWidth=4;c.stroke();c.clip();
   material('chest',-139,-109,286,206);c.restore();
   c.fillStyle='#422414';c.textAlign='center';
   c.font='bold 34px "Trebuchet MS", sans-serif';
   c.fillText('A.W.E.S.O.M.-O',0,-43,246);
   c.font='bold 28px "Trebuchet MS", sans-serif';
   c.fillText('3000',0,-9);
   for(const sign of [-1,1]){
    const u=sign*armholeX;
    ellipse(u,armholeY+1,26,38,'#f0b575');
    ellipse(u,armholeY,25,37,'#673416');
    ellipse(u,armholeY,openingWidth,openingHeight,'#201815')
   }
   if(activeAgent){
    c.fillStyle='#192725';c.fillRect(-108,-31,40,23);c.fillStyle=badgeColor(activeAgent);
    c.font='bold 17px Consolas';c.textAlign='center';c.fillText(badgeMark(activeAgent),-88,-13)
   }
  }
  c.fillStyle=shade(c.createLinearGradient(0,y,0,y+54),['#231409b8','#2e120300']);
  c.fillRect(x,y,wid,54);
 };
 const side=(x,y,wid,hgt)=>{
  flatKraft(x,y,wid,hgt,.22);
  material('tape',x+12,y,31,54);
  for(const yy of [-10,2,14])edgeLine(-65,yy,-28,yy,'#573923',5);
 };
 // Hang the flaps from the chest's own lower edges. A second box here
 // would project its lid across the controls and hide the bottom seam.
 const hem=(x,y,wid)=>{
  const sections=wid===chestWidth?7:4,dx=wid/sections;
  for(let i=0;i<sections;i++){
   const length=19-(i%2)*6+2*sin(7*i)+3*p.step*(i%2?1:-1);
   c.save();c.translate(x+i*dx,y);
   c.transform(1,0,.065*sin(i*7)+p.step*.065,1,0,0);
   c.fillStyle='#38180388';c.fillRect(1,3,dx-1,length+1);
   material('flap',0,0,dx-1,length);
   c.fillStyle=shade(c.createLinearGradient(0,0,0,length),['#481c06ac','#a6541720','#ffd28b33']);
   c.fillRect(0,0,dx-1,length);
   edgeLine(0,length,dx-1,length,'#653419',1.5);c.restore()
  }
 };
 cardboardBox(p.body,chestWidth,chestDepth,202,chest,side,hem);
 c.restore()
}
function cardboardHead(p){
 const px=7*sin(p.head),py=-370+p.nod*.54+p.bob*.52;
 c.save();c.translate(px,py);c.rotate(p.tilt);
 const s=sin(p.head),co=cos(p.head);
 // Cable from the right wall down to the top of the torso. Convert the
 // lower socket back into head space so the plug stays put during tilts.
 const dx=177*cos(p.body)-px,dy=chestY(p)-101-.067*177*sin(p.body)-py;
 const u=dx*cos(p.tilt)+dy*sin(p.tilt),v=dy*cos(p.tilt)-dx*sin(p.tilt);
 c.save();c.lineJoin='round';c.lineCap='round';
 c.beginPath();c.moveTo(160*co,0);
 for(let i=0;i<=96;i++){
  const f=i/96,arc=sin(PI*f);
  c.lineTo(mix(160*co,u,f)+co*arc*(28+9*cos(tau*f*8)),v*f+arc*5*sin(tau*f*8))
 }
 c.lineWidth=5;c.strokeStyle='#241c18';c.stroke();
 c.lineWidth=1.6;c.strokeStyle='#655951';c.stroke();
 ellipse(u,v,8,3,'#49362b');c.restore();
 const face=(x,y,wid,hgt,back)=>{
  if(back){
   flatKraft(x,y,wid,hgt,.14);
   material('tape',-18,y,36,hgt);
   for(let i=0;i<4;i++)edgeLine(-130,26+i*10,-66,26+i*10,'#452614',5);
   return
  }
  material('face',x,y,wid,hgt);
  panelTabs();
  for(const d of [-1,1]){
   const xx=d*66-2,yy=3;
   ellipse(xx,yy,35.6,36,shade(c.createRadialGradient(xx,yy,6,xx,yy,37),['#171818','#120d0c','#291a13']))
  }
  eyes(p);visor(p)
 };
 const side=(x,y,wid,hgt,flip)=>{
  c.save();if(flip)c.scale(-1,1);
  material('side',x,y,wid,hgt);
  c.fillStyle='#54240920';c.fillRect(x,y,wid,hgt);c.restore()
 };
 if(s<0)aerials(p,s,co);
 cardboardBox(p.head,324,210,212,face,side);
 if(s>=0)aerials(p,s,co);
 lidLights(p,s,co);
 if(states[state]==='Building')hardHat(p,324*abs(co)+210*abs(s));
 c.restore()
}
// Both wires emerge from one small bracket on the left wall. Project its
// root and the lid hardware in the same coordinates as the head panels.
function aerials(p,s,co){
 c.save();c.translate(-170*co,-86+.067*170*s);
 const width=17*abs(co)+41*abs(s);
 c.fillStyle=shade(c.createLinearGradient(-width/2,0,width/2,0),['#484952','#afb2b7','#6a6b75']);
 c.strokeStyle='#373338';c.lineWidth=1.6;
 c.beginPath();c.roundRect(-width/2,0,width,51,3);c.fill();c.stroke();
 edgeLine(-width*.33,5,width*.33,5,'#e1d6c3',2);
 ellipse(0,0,width*.36,2.4,'#191817');
 c.lineCap='round';
 for(const d of [-1,1]){
  const sway=p.antenna*(d<0?40:32)+p.step*d*4;
  const dx=-10*co+d*32*Math.hypot(co,.52*s)+sway;
  const top=(d<0?-113:-104)+d*p.step*3+12*abs(p.antenna);
  const root=d*3;
  function wire(off,color,size){
   c.beginPath();c.moveTo(root+off,-1);
   c.bezierCurveTo(root+off,-48,dx*.32+off,top*.54,dx*.71+off,top*.64);
   c.bezierCurveTo(dx+off,top*.72,dx+off,top*.8,dx+off,top);
   c.strokeStyle=color;c.lineWidth=size;c.stroke()
  }
  wire(0,'#1c1918',4.6);wire(-.8,'#5e5750',1.25);
  ellipse(dx,top,2.25,2.25,'#281d13')
 }
 c.restore()
}
function lidLights(p,s,co){
 const t=reduced.matches?0:time/1000;
 const dim=p.asleep>.4,alert=['Alarm','Error','Warning','Failed'].includes(states[state]);
 function light(x,z,r,h,base,color,power){
  base=mix(r+2,base,abs(co));
  c.save();c.translate(x*co+z*s,-106+.067*(z*co-x*s));
  ellipse(1,1,base+4,3,'#56261280');
  c.fillStyle=shade(c.createLinearGradient(-base,0,base,0),['#625849','#f6e8cd','#c4b8a8','#7d746a']);
  c.beginPath();c.roundRect(-base,-8,2*base,9,2);c.fill();
  ellipse(0,-8,base,2.1,'#eee4ce');
  ellipse(0,-8,r+2,1.8,'#655347');
  c.translate(0,-8);
  c.save();c.globalAlpha=power*.36;
  const glow=c.createRadialGradient(0,-h/2,0,0,-h/2,33);
  glow.addColorStop(0,color);glow.addColorStop(1,color+'00');
  ellipse(0,-h/2,33,33,glow);c.restore();
  c.beginPath();c.moveTo(-r,0);c.bezierCurveTo(-r,-h*1.36,r,-h*1.36,r,0);
  c.closePath();c.fillStyle='#392823';c.fill();
  c.globalAlpha=power;
  c.fillStyle=shade(c.createRadialGradient(-r*.21,-h*.64,0,0,-h*.42,max(r,h)),['#fff2cd',color,color,'#381718']);
  c.fill();ellipse(-r*.39,-h*.66,r*.16,h*.11,'#ffffffaa');c.restore()
 }
 const red=()=>light(-104,4,19,12,32,statusColor(p),dim?.24:.93+.07*sin(t*(alert?10:3)));
 const green=()=>light(-42,4,9,26,10,'#86fa42',dim?.09:.91+.09*cos(t*(alert?10:3)));
 if(s>0){green();red()}else{red();green()}
}
function panelTabs(){
 for(const [i,color] of ['#32b9ca','#eee33a','#ed963d'].entries()){
  const x=65+23*i;
  c.fillStyle='#4b241988';c.fillRect(x-1,-101,19,19);
  c.fillStyle='#d5c7ac';c.fillRect(x+4,-87,9,7);
  c.fillStyle=shade(c.createLinearGradient(x,-101,x,-84),['#fff4bd',color,color]);
  c.fillRect(x,-102,16,17)
 }
}

// In profile the lip of the cutout hides the back of the sleeve. The
// visible half of the hole shares the panel's foreshortening and slope.
function clipSleeve(x,y,yaw,amount){
 const s=sin(yaw),dir=s<0?-1:1;
 c.save();c.translate(x,y);c.scale(dir,1);
 const r=(openingWidth-2)*max(0,cos(yaw));
 const h=openingHeight-3;
 const padding=38*(1-amount)**2;
 c.beginPath();c.moveTo(500,-500);c.lineTo(-padding,-500);
 c.lineTo(-padding,-h);
 // Shear the semicircle by the same elevation used by cardboardBox.
 c.save();c.translate(-padding,0);c.transform(max(.001,r),-.067*abs(s)*(openingWidth-2),0,h,0,0);
 c.arc(0,0,1,-PI/2,-1.5*PI,true);
 c.restore();
 c.lineTo(-padding,500);c.lineTo(500,500);c.closePath();
 c.restore();c.clip()
}
// One uninterrupted knit sleeve from the front cutout to the mitten cuff.
// Pose controls only influence the bend normal to the shoulder-wrist axis.
function sleeve(x,y,ex,ey,hx,hy,wrist,tucked,lip,yaw){
 const wx=hx+18*sin(wrist),wy=hy-18*cos(wrist);
 const dx=wx-x,dy=wy-y,length=max(1,Math.hypot(dx,dy));
 const nx=-dy/length,ny=dx/length;
 const bow=.39*length*Math.tanh(((ex-x)*nx+(ey-y)*ny)/45);
 const cx=x+.5*dx+nx*bow,cy=y+.5*dy+ny*bow;
 c.save();c.lineCap='round';
 if(lip>0)clipSleeve(x,y,yaw,lip);
 // Leave the opening along the panel normal before bending toward the cuff.
 const ux=mix(x+2*(cx-x)/3,x+sin(yaw)*min(21,length*.55),lip);
 const uy=mix(y+2*(cy-y)/3,y+1,lip);
 function band(width,color,ox,oy){
  c.beginPath();c.moveTo(x+ox,y+oy);
  if(lip>0)c.bezierCurveTo(ux+ox,uy+oy,(wx+2*cx)/3+ox,(wy+2*cy)/3+oy,wx+ox,wy+oy);
  else c.quadraticCurveTo(cx+ox,cy+oy,wx+ox,wy+oy);
  c.lineWidth=width;c.strokeStyle=color;c.stroke()
 }
 band(47,'#31180959',1,4);
 band(45,'#0a0a0e',0,0);
 band(40,'#14151b',-1,-1.8);
 band(32,'#1c1d23',-2,-4);
 band(21,'#25262d',-3,-7);
 band(10,'#303138',-4,-10);
 if(lip>0){
  c.globalAlpha*=lip;
  const shadow=c.createRadialGradient(x,y,2,x,y,32);
  shadow.addColorStop(0,'#09060bd9');shadow.addColorStop(1,'#09060b00');
  band(44,shadow,0,0)
 }
 c.restore();
 c.save();c.translate(hx,hy);c.rotate(wrist);c.scale(1+.34*tucked,1-.28*tucked);
 c.fillStyle=shade(c.createLinearGradient(-24,0,24,0),['#08090d','#3a3b43','#23242b','#0a0a0d']);
 c.beginPath();c.roundRect(-23,-34,46,25,6);c.fill();
 for(let i=-18;i<21;i+=5)edgeLine(i,-32,i,-13,'#05050999',2);
 c.restore()
}

// Thumb and a single padded finger pocket. Squeezing folds the tip into the palm.
function mitten(p,sign,tap,tucked){
 const grip=max(.13+.22*p.drive,p.showHands*p.squeeze,p.paper,p.tray?.grip||0,
  sign<0?p.toolGrip:0,p.wipe,p.oil,p.typing*(.25+.46*tap),.56*p.chin);
 const curl=clamp(grip*(1-p.applause)*(1-p.wave));
 const tip=48-17*curl;
 const pose=(open,rest)=>mix(open,rest,tucked);
 c.save();c.scale(sign*(1-.18*p.applause),1);
 const cloth=shade(c.createRadialGradient(7,12,2,1,9,56),['#bcbfc8','#a1a5b1','#858995','#535560']);
 c.beginPath();c.moveTo(-20,-14);
 c.bezierCurveTo(-31,-3,pose(-28,-20),pose(tip-8,20),pose(-14+6*curl,-17),pose(tip-2,35));
 c.bezierCurveTo(pose(-1,-14),pose(tip+5,57),pose(23,5),pose(tip+1,65),pose(28,18),pose(tip-14,55));
 c.quadraticCurveTo(pose(31,29),pose(tip-21,46),pose(30,39),pose(tip-28,30));
 c.bezierCurveTo(pose(29,46),pose(7,15),pose(26,22),-6,19,-15);c.closePath();
 c.fillStyle=cloth;c.fill();c.strokeStyle='#373539';c.lineWidth=2.4;c.stroke();
 c.beginPath();c.moveTo(13,-6);c.quadraticCurveTo(pose(39,45),pose(tip-6,16),pose(5,32),pose(tip-4,33));
 c.strokeStyle='#f9eedc44';c.lineWidth=2;c.stroke();
 if(curl>.2){
  c.globalAlpha=clamp((curl-.2)*1.25);
  c.beginPath();c.moveTo(-17,tip-17);c.quadraticCurveTo(4,tip-10,23,tip-18);
  c.strokeStyle='#47474f';c.lineWidth=3;c.stroke();c.globalAlpha=1
 }
 c.save();c.globalAlpha*=1-tucked;c.translate(-15,0);c.rotate(.66-1.42*curl);
 c.beginPath();c.moveTo(-10,-5);c.bezierCurveTo(-17,5,-15,28,-5,31);
 c.bezierCurveTo(8,36,14,22,10,7);c.quadraticCurveTo(8,-5,0,-8);
 c.fillStyle=shade(c.createLinearGradient(-14,0,11,0),['#717580','#d6d7d4','#a5abb0','#646771']);
 c.fill();c.strokeStyle='#393943aa';c.lineWidth=2;c.stroke();c.restore();
 c.save();c.globalAlpha*=1-tucked;
 c.fillStyle=shade(c.createLinearGradient(-23,0,23,0),['#4b4f56','#a6adb0','#81868f','#4b4c52']);
 c.beginPath();c.roundRect(-23,-23,46,15,5);c.fill();
 edgeLine(-21,-10,21,-10,'#393a4299',2);
 c.restore();c.restore()
}
