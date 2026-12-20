// Secondary props use the same coordinates, footwork and shoulder rig as the robot.
const workshop={
 Mail:[3.95,'New mail.'],Meeting:[4.05,'A meeting is coming up.'],Alarm:[4.05,'A health check needs attention.'],
 Coding:[0,'Opening the coding laptop.'],Terminal:[0,'Running a command.'],
 Welding:[0,'Joining components.'],Wiring:[0,'Connecting the circuit.'],Building:[0,'Assembling a machine.'],
 Searching:[0,'Searching files.'],Debugging:[0,'Hunting a mechanical bug.'],
 Testing:[0,'Running tests.'],Passed:[3.35,'Tests passed.'],Failed:[3.6,'A test failed.'],
 Deploy:[3.25,'Sending a helper.'],Report:[3.6,'A helper brought a report.'],
 Monitoring:[0,'Watching a long task.'],Packing:[0,'Compacting context.'],
 Package:[3.4,'A package arrived.'],Results:[3.2,'The turn ended.'],
 Brake:[2.15,'Stopping work.'],Farewell:[2.3,'Session closed.']
};
const badgeColor=name=>({Codex:'#9df4d5',Claude:'#ffb070',Excel:'#87e39f',VisualStudio:'#d4a0ff',Teams:'#bbacff',Git:'#ff906c',Health:'#ff6856'}[name]||'#7bcfff');
const badgeMark=name=>({Codex:'>_',Claude:'✳',Excel:'X',VisualStudio:'VS',Browser:'◎',Teams:'T',Outlook:'O',Git:'⑂',Mail:'@',Health:'!'}[name]||name[0]);
function visor(p){
 const name=states[state];
 if(name!=='Welding'&&name!=='Scanning')return;
 c.save();
 if(name==='Welding'){
  c.globalAlpha*=p.work;
  c.translate(0,-106);c.scale(1,.08+.92*p.work);c.translate(0,106);
  c.strokeStyle=shade(c.createLinearGradient(-130,0,120,0),['#293337','#799591','#405458','#749691','#27383a']);
  c.lineWidth=44;c.beginPath();c.roundRect(-121,-73,242,150,29);c.stroke();
  c.fillStyle=shade(c.createLinearGradient(0,-68,0,75),['#3153a3b9','#068aab30','#024d718e']);
  c.fill();c.strokeStyle='#161d22';c.lineWidth=7;c.stroke();
  for(const d of [-1,1]){joint(133*d,0,12);rod(d*84,82,d*32,82,4)}
 }else{
  c.globalAlpha*=p.scan;
  rod(-27,5,27,5,7);
  for(const d of [-1,1]){
   c.beginPath();c.roundRect(d*60-53,-29,106,82,30);
   c.fillStyle='#78d9ec2b';c.fill();c.strokeStyle='#c68245';c.lineWidth=8;c.stroke();
   ellipse(d*60-31,-12,9,5,'#fffddf88')
  }
 }
 c.restore()
}
function hardHat(p,width){
 c.save();c.globalAlpha*=p.work;c.translate(0,-91-76*(1-p.work));c.scale(width/365,1);
 const enamel=shade(c.createLinearGradient(-164,0,154,0),['#9b410d','#f49519','#ffe078','#fdb128','#e67912','#823811']);
 c.beginPath();c.roundRect(-163,-66,326,76,[74,74,7,7]);
 c.fillStyle=enamel;c.fill();c.lineWidth=5;c.strokeStyle='#673d22';c.stroke();
 c.beginPath();c.roundRect(-38,-73,39,69,9);c.fill();c.stroke();
 c.beginPath();c.roundRect(-196,-8,370,23,11);c.fill();c.stroke();
 c.fillStyle='#fffbc0';c.fillRect(-168,-3,111,4);c.restore()
}
function workPose(p,name,t){
 const u=t%4,grip=(x,y,a,strength=1)=>Object.assign(p,{toolGrip:strength,toolX:x,toolY:y,toolAngle:a});
 p.work=1;p.workTime=t;p.head=-.55;p.eyeX=-18;p.eyeY=24;p.nod=7;p.tilt=-.04;
 switch(name){
  case 'Mail':{
   const caught=ramp(t,.18,.91),open=ramp(t,1.3,1.92),stow=ramp(t,3.2,3.85);
   p.paper=caught*(1-stow);p.head=-.86+.74*caught;p.eyeX=-36*(1-caught)+14*open*sin(6*t);
   p.eyeY=-31+60*caught-16*open;p.nod=9*caught+15*pulse(t,.94,.13);
   p.surprise=pulse(t,.32,.28);p.smile=ramp(t,1.68,2.1);p.wink=pulse(t,2.9,.095);
   p.tilt=.18*(1-caught)-.11*open;p.bob=-21*pulse(t,.93,.125);break
  }
  case 'Meeting':{
   const ring=sin(23*t)*(ramp(t,.36,.71)-ramp(t,2.5,2.9));
   p.paper=ramp(t,.06,.47)-ramp(t,3.47,3.95);p.head=-.09+.1*ring;
   p.eyeX=0;p.eyeY=33*(1-ramp(t,1.38,1.62));p.tilt=.07*ring+.15*pulse(t,2.77,.36);
   p.antenna=.32*ring;p.surprise=.8*pulse(t,.74,.27);p.nod=11*sin(6*t);
   p.lift=42*max(0,1-((t-1.82)/.23)**2);p.smile=ramp(t,2.44,2.73);break
  }
  case 'Alarm':{
   p.surprise=1;p.head=-.16+.24*sin(t*5);p.eyeY=-7;p.eyeX=19*sin(t*5);
   p.wave=p.raise=.95;p.wiggle=sin(18*t);p.antenna=.25*sin(8*t);p.tilt=.12*sin(10*t);
   const v=t%.87;
   p.lift=69*max(0,1-((v-.43)/.23)**2);p.bob=-18*pulse(v,.17,.08);break
  }
  case 'Coding':case 'Terminal':
   Object.assign(p,{body:-.12,head:-.13,eyeX:14*sin(4*t),eyeY:32,nod:11+3*sin(7*t),
    typing:1,tapL:max(0,sin(t*23))**2,tapR:max(0,-sin(t*23))**2});break;
  case 'Welding':case 'Wiring':case 'Building':case 'Testing':case 'Packing':{
   const a=sin(t*3);
   p.x=90;p.squint=name==='Welding'?.65:.17;p.eyeX=-33;p.nod=13+4*a;
   grip(-249+21*a,-223+17*cos(t*3),.54);break
  }
  case 'Searching':
   p.head=-.32+.25*sin(2*t);p.nod=6*cos(t*3);p.eyeY=0;p.eyeX=0;
   p.binoculars=1;grip(-157,-376,2.38);break;
  case 'Debugging':{
   const v=t%6,run=ramp(v,1,2.45),back=ramp(v,4.55,5.86),catchIt=ramp(v,2.14,2.93)-ramp(v,3.04,3.67);
   p.x=-min(170,orbit*.65)*(run-back);
   p.lean=-.08*catchIt;p.eyeX=-32;p.eyeY=32;p.squint=.48*(1-run);
   p.nod=8+23*catchIt;p.smile=ramp(v,3.21,3.7)-back;
   grip(-215,-246+173*catchIt,2.85*(1-run),1-back);break
  }
  case 'Passed':
   p.applause=ramp(t,.56,.94);p.smile=ramp(t,.3,.85);p.head=-.12;
   for(const hit of [1.21,1.77,2.31]){p.contact+=pulse(t,hit,.128);p.bob-=13*pulse(t,hit,.1)}break;
  case 'Failed':
   p.sad=ramp(t,.55,1.2);p.surprise=pulse(t,.4,.16);p.bob=-21*pulse(t,.49,.21);p.tilt=.18*p.sad;p.antenna=-.4*p.sad;break;
  case 'Deploy':case 'Report':
   p.head=-.24-.45*ramp(t,0,1.6);p.eyeY=33;p.body=-.08;
   p.wave=name==='Deploy'?ramp(t,1.42,1.94):0;p.wiggle=sin(14*t);p.smile=.65;
   if(name==='Report')p.paper=ramp(t,1.97,2.55);break;
  case 'Monitoring':{
   const v=t%9,sip=ramp(v,3.3,4.18)-ramp(v,5.56,6.35);
   p.sip=sip;p.oil=ramp(v,2.72,3.25)-ramp(v,6.38,7.05);p.twist=.79*sip;
   p.head=-.61+.82*sip;p.eyeY=24-44*sip;p.nod=9-19*sip+3*sin(v*9)*sip;p.tilt=.2*sip;break
  }
  case 'Package':case 'Results':p.paper=1;p.head=-.19;p.tilt=.08;p.nod=8*sin(t*4);p.eyeY=26*max(0,sin(t*4));break;
  case 'Brake':p.x=90*sin(PI*ramp(t,0,1.5));p.lean=.18*pulse(t,.61,.18);p.surprise=1-ramp(t,.6,1.25);p.antenna=.36*sin(18*t)*pulse(t,.8,.42);break;
  case 'Farewell':p.wave=1;p.wiggle=sin(t*14);p.eyeY=0;p.smile=1;break
 }
}
function workProps(p){
 const name=state===4?states[target]:states[state],t=p.workTime,u=t%4;
 if(!(name in workshop))return;
 c.save();c.globalAlpha*=p.work;c.lineCap='round';c.lineJoin='round';
 const dark='#172e30',edge='#39291f',mint='#84f6cb',gold='#ec9950',red='#ff5a37';
 function box(x,y,w,h,fill,r=7){
  c.beginPath();c.roundRect(x,y,w,h,r);c.fillStyle=fill;c.fill();
  c.strokeStyle=edge;c.lineWidth=4;c.stroke()
 }
 function metal(x,y,w,h,colors=['#a2c3ad','#497c74','#2d504e']){
  box(x,y,w,h,shade(c.createLinearGradient(x,y,x,y+h),colors));
  if(w>65)for(const d of [x+9,x+w-9])ellipse(d,y+9,3,3,'#ecdbb9')
 }
 function wire(x,y,tx,ty,col){
  for(const [color,width] of [[edge,13],[col,8]]){
   c.beginPath();c.moveTo(x,y);c.bezierCurveTo(x,y+126,tx-24,ty+89,tx,ty);
   c.lineWidth=width;c.strokeStyle=color;c.stroke()
  }
  joint(tx,ty,9)
 }
 function light(x,y,color,r=10){
  ellipse(x,y,r+4,r+4,dark);ellipse(x,y,r,r,color);
  ellipse(x-2,y-3,r*.39,r*.27,'#ffffffaa')
 }
 function screen(x,y,width,height){
  metal(x-10,y-12,width+20,height+24);box(x,y,width,height,'#0e2427');
  for(let i=0;i<5;i++){
   const j=(i+Math.floor(t*4))%7;
   c.fillStyle=j%3?mint:gold;
   c.fillRect(x+12+(j%3)*7,y+11+i*height*.166,(.24+.43*abs(sin(j*77)))*width,6)
  }
  if(t%.72<.45){c.fillStyle='#ffefb9';c.fillRect(x+14,y+height-13,17,5)}
 }
 function shadow(x,r){ellipse(x,-1,r,13,'#39230e39')}
 function testBench(){
  shadow(-289,129);metal(-405,-135,221,127);box(-386,-120,183,63,dark);
  const passed=name==='Passed',failed=name==='Failed';
  for(let i=0;i<3;i++)light(-351+55*i,-89,t<.36||(!passed&&!failed)?(Math.floor(t*6)%3===i?gold:'#465855'):passed?mint:red,16);
  metal(-353,-161,119,31);
  const y=-185-(name==='Testing'?45*(1-ramp(u,0,.81)+ramp(u,3.17,4)):0);
  metal(-334,y,83,44,['#fac87d','#af5e2e','#5a3020']);
  for(let j=0;j<4;j++)rod(-314+j*15,y+9,-314+j*15,y+32,3);
  if(failed)for(let i=0;i<13;i++){
   const age=t-.36-i*.058;if(age<0||age>1.55)continue;
   c.save();c.globalAlpha*=.53*(1-age/1.55);
   ellipse(-288+34*sin(i*8)*age,y-age*116,12+23*age,15+23*age,'#655f57');c.restore()
  }
 }
 if(name==='Coding'||name==='Terminal'){
  const open=.05+.95*ramp(t,.02,.72);
  c.save();c.translate(-17,-202);c.scale(1,open);
  screen(-113,-90,226,77);
  if(name==='Terminal'){
   box(-113,-90,226,77,dark);c.fillStyle=mint;c.font='bold 47px Consolas';c.textAlign='left';
   c.fillText(t%.9<.59?'>_':'>',-88,-38)
  }
  c.restore();
  metal(-155,-201,275,60,['#dca473','#a3653a','#61391f']);
  for(let i=0;i<12;i++)for(let j=0;j<3;j++){c.fillStyle='#352920';c.fillRect(-134+i*20,-194+13*j,15,10)}
  light(102,-150,mint,4)
 }
 if(name==='Searching'){
  const x=-23+41*sin(2*t),y=-403+p.nod;
  rod(x-58,y,x+58,y,16);
  for(const d of [-1,1]){
   const a=x+d*64;
   joint(a,y,62);ellipse(a,y,48,48,dark);
   ellipse(a,y,41,41,shade(c.createLinearGradient(a,y-46,a,y+45),['#183646','#47a89e','#113439']));
   ellipse(a-11,y-15,17,10,'#c7ffebc9')
  }
 }
 if(name==='Debugging'){
  const v=t%6,drop=ramp(v,.8,1.48),grab=ramp(v,2.81,3.07),hide=ramp(v,4.48,4.94);
  if(drop<1){
   c.save();c.globalAlpha*=1-drop;rod(-215,-260,-253,-331,10);
   ellipse(-268,-368,68,68,'#85ebe54a');c.strokeStyle='#955328';c.lineWidth=13;c.stroke();c.restore()
  }
  c.save();c.globalAlpha*=1-hide;
  const x=mix(-170-93*ramp(v,.32,1.35)+49*ramp(v,2.08,2.77),-215,grab);
  const y=mix(-30-6*abs(sin(v*31)),p.toolY+34,grab);
  c.translate(x,y);c.rotate(.14*sin(v*26));
  for(let i=-1;i<=1;i++)for(const d of [-1,1])rod(i*10,0,i*20+5*sin(v*35+i),d*23,3);
  ellipse(0,0,24,17,edge);ellipse(0,-2,19,13,red);light(-11,-1,'#ffecac',5);c.restore()
 }
 if(['Testing','Passed','Failed'].includes(name))testBench();
 if(['Welding','Building','Wiring','Packing'].includes(name)){
  shadow(-308,151);
  metal(-440,-63,266,52);
  if(name==='Packing'){
   const shut=ramp(u,1.73,2.69)-ramp(u,3.3,3.99);
   metal(-411,-134,215,95,['#df9959','#ab5929','#673821']);
   for(let i=0;i<6;i++)box(-393+sin(i)*10,-131-i*14*(1-shut)-110*(1-ramp(u,.11*i,.65+.12*i)),174,12,'#fff2c9',3);
   metal(-421,-275+139*shut,235,33);light(-305,-91,gold)
  }else{
   const build=name==='Building';
   for(let i=0;i<3;i++){
    const a=build?ramp(u,.66*i,.6+.66*i):1;
    c.save();c.globalAlpha*=a*(build?1-ramp(u,3.33,4):1);
    const y=-113-48*i-89*(1-a);
    metal(-394+16*i,y,183-32*i,51);joint(-343+i*21,y+26,17);light(-260,y+24,i===2?gold:mint);c.restore()
   }
   if(name==='Wiring')wire(-378,-83,p.toolX,p.toolY+30,'#f38740');
   if(name==='Welding'){
    const x=p.toolX-29,y=p.toolY+48;
    rod(p.toolX,p.toolY,x,y,9);
    ellipse(x,y,51,51,shade(c.createRadialGradient(x,y,1,x,y,51),['#ffffff','#7cecffbc','#77dbff00']));
    ellipse(x,y,14,14,'#efffff');
    for(let i=0;i<16;i++){
     const v=(t*3+i*.19)%1,dx=138*sin(i*77),dy=-172*abs(cos(i*41));
     c.beginPath();c.moveTo(x+dx*v,y+dy*v+140*v*v);c.lineTo(x+dx*(v+.092),y+dy*(v+.092)+140*(v+.092)**2);
     c.strokeStyle=i%2?'#ff7623':'#ffce45';c.lineWidth=7*(1-v);c.stroke()
    }
   }
  }
 }
 if(name==='Deploy'||name==='Report'){
  const returning=name==='Report',v=returning?2.45-t:t;
  const door=ramp(v,0,.44)-ramp(v,1.15,1.75);
  if(door>0){
   box(-81,-273,151,121,dark);
   for(let j=0;j<6;j++){
    const height=19*(1-door);
    metal(-80,-273+j*height,149,max(2,height),['#f5c091','#ad6b3b','#744026'])
   }
  }
  const out=ramp(v,.33,1.19),ride=ramp(v,1.1,2.65);
  c.save();c.globalAlpha*=ramp(v,.14,.46)*(1-ramp(v,2.24,2.65));
  c.translate(-29-207*out-320*ride,-211+162*out*out-29*sin(PI*out));
  if(out>.95)shadow(0,68);
  for(const d of [-1,1]){
   joint(d*33,21,26);rod(d*33,21,d*33+16*sin(v*14),21+16*cos(v*14),3)
  }
  metal(-39,-28,78,43,['#e9ad67','#a24e27','#713920']);metal(-53,-92,106,65);
  box(-45,-81,90,44,dark);for(const d of [-1,1])ellipse(d*21,-58,7,13,mint);
  if(returning){box(-42,-17,84,46,'#fff1c8');c.fillStyle='#418775';c.fillRect(-30,-6,57,8)}
  c.restore()
 }
 if(name==='Monitoring'){
  shadow(-329,145);metal(-378,-42,102,36);rod(-326,-43,-326,-134,15);
  screen(-430,-290,205,158);c.fillStyle=gold;c.fillRect(-427+124*(.5+.5*sin(t*2)),-152,68,8)
 }
 if(name==='Mail'||name==='Meeting'||name==='Alarm')noticeProp(name,p,t);
 if(name==='Package'){
  const item=carriedItem(p);
  c.translate(item.x,0);c.scale(item.scale,1);
  metal(-106,-280,212,162,['#e8b47a','#c88b50','#88562d']);
  c.fillStyle='#ffd38e';c.fillRect(-18,-280,36,162);box(23,-213,61,51,'#fff6dc',3);
  for(let i=0;i<7;i++){c.fillStyle=edge;c.fillRect(31+i*7,-203,2+i%3,28)}
 }
 if(name==='Brake')dust(t-.31,-84,-24,1,true);
 c.restore()
}

// These props share the document grip so that both mittens land on their edges.
function noticeProp(name,p,t){
 const brass=['#66311c','#ed983a','#ffe8a0','#cd7530','#6d321c'];
 const ink='#442c20';
 function shape(points,fill,stroke=ink,width=4){
  c.beginPath();for(const [x,y] of points)c.lineTo(x,y);c.closePath();c.fillStyle=fill;c.fill();
  if(stroke){c.lineWidth=width;c.strokeStyle=stroke;c.stroke()}
 }
 function line(x,y,a,b,color,width){
  c.beginPath();c.moveTo(x,y);c.lineTo(a,b);c.lineWidth=width;c.strokeStyle=color;c.stroke()
 }
 function ring(r,color){ellipse(0,0,r,r,color)}
 function gleam(x,y,f){
  c.save();c.translate(x,y);c.scale(f,f);
  shape([[0,-25],[6,-5],[20,0],[6,5],[0,25],[-6,5],[-20,0],[-6,-5]],'#ffd457','#b36125',2);c.restore()
 }
 c.save();
 if(name==='Mail'){
  const fly=1-ramp(t,.08,.92),fold=ramp(t,1.3,1.68)-ramp(t,2.95,3.21);
  const read=ramp(t,1.68,2.08)-ramp(t,2.7,2.95),stow=ramp(t,3.22,3.82);
  c.translate(-530*fly,-193-238*fly-38*sin(PI*fly)+29*stow);
  c.rotate(-.05-.94*fly+.22*sin(fly*tau)+.14*pulse(t,.93,.12));
  c.globalAlpha*=ramp(t,0,.18)*(1-stow);
  const paper=shade(c.createLinearGradient(-115,-57,113,80),['#f5d398','#fff7db','#d6a86a']);
  shape([[-108,-70],[108,-70],[108,68],[-108,68]],paper);
  if(fold>.46)shape([[-108,-69],[0,22-163*fold],[108,-69]],'#d69b60');
  if(read>0){
   shape([[-87,-58-78*read],[87,-58-78*read],[87,43],[-87,43]],'#fff9e2');
   for(let j=0;j<3;j++)line(-61,-113-78*(read-1)+j*18,53-16*j,-113-78*(read-1)+j*18,'#45847b',7)
  }
  shape([[-108,-68],[0,15],[108,-68],[108,68],[-108,68]],paper);
  shape([[-108,68],[0,-9],[108,68]],'#ffe6b7','#9c643f',3);
  if(fold<=.46)shape([[-108,-69],[0,22-163*fold],[108,-69]],'#fff0cc');
  for(let i=0;i<9;i++)line(-94+22*i,60,-87+22*i,52,i%2?'#b04226':'#276b7e',6);
  c.translate(0,13);ring(23,'#85361c');ring(19,'#cf4326');ring(12,'#fa8051');
  for(let i=0;i<3;i++)gleam(-96+94*i,-160-24*(i%2),pulse(t,1.84+i*.2,.2))
 }else if(name==='Meeting'){
  const ringTime=ramp(t,.36,.71)-ramp(t,2.5,2.9);
  c.globalAlpha*=p.paper;
  c.translate(-4,-180+41*(1-p.paper));c.rotate(.086*ringTime*sin(t*24));
  for(const d of [-1,1]){
   rod(48*d,62,69*d,99,10);rod(45*d,-49,66*d,-83,9);
   c.save();c.translate(66*d,-81);c.rotate(d*.68+.15*ringTime*sin(22*t));
   c.beginPath();c.arc(0,0,38,PI,tau);c.closePath();c.fillStyle=shade(c.createLinearGradient(-37,0,37,0),brass);
   c.fill();c.strokeStyle=ink;c.lineWidth=5;c.stroke();c.restore();
   if(ringTime>0)for(let i=0;i<2;i++){
    c.save();c.globalAlpha*=ringTime*(.6+.4*sin(15*t+i));
    line(d*(108+i*11),-94+i*16,d*(133+i*16),-116+i*27,'#8354b6',8);c.restore()
   }
  }
  rod(0,-69,24*ringTime*sin(t*23),-109,7);joint(24*ringTime*sin(t*23),-109,12);
  ring(96,ink);ring(91,shade(c.createLinearGradient(-98,-33,93,26),brass));ring(79,'#503342');ring(72,'#fff0c8');
  for(let j=0;j<12;j++){const a=j*PI/6;line(58*cos(a),58*sin(a),66*cos(a),66*sin(a),'#4d3533',j%3?4:8)}
  const a=-PI*.7+PI*.18*ramp(t,.29,1.43);
  line(0,0,31,-13,'#392b2b',12);line(0,0,54*cos(a),54*sin(a),'#392b2b',8);
  line(0,0,52*sin(t*4),-52*cos(t*4),'#d23e2c',5);ring(9,'#b9462f')
 }else{
  c.translate(-11,-212+p.bob);
  const sweep=sin(5*t);
  ellipse(0,0,168,143,shade(c.createRadialGradient(0,0,14,0,0,155),['#ff2a19cb','#f4361370','#f3311800']));
  shape([[0,-106],[109,79],[-109,79]],'#461e17','#2f1e18',12);
  shape([[0,-102],[106,76],[-106,76]],'#f44323','#ffa36c',7);
  shape([[0,-77],[84,61],[-84,61]],'#721e17',null);
  line(0,-34,0,12,'#fff8df',19);ellipse(0,39,11,11,'#fff8df');
  c.save();c.translate(12,-315+p.nod);c.rotate(p.tilt);
  const x=sweep*41;
  c.beginPath();c.roundRect(-57,-71,114,77,[35,35,7,7]);
  c.fillStyle=shade(c.createLinearGradient(-60,0,60,0),['#661911','#ff3f1b','#fb5735','#89120f']);
  c.fill();c.lineWidth=6;c.strokeStyle=ink;c.stroke();
  ellipse(x,-29,14,28,'#ffe9ac');rod(-62,9,62,9,10);
  for(const d of [-1,1]){
   c.save();c.globalAlpha*=.53+.43*sweep*d;
   shape([[d*58,-39],[d*208,-88],[d*208,-8],[d*58,-22]],shade(c.createLinearGradient(d*58,0,d*208,0),['#ff5734d9','#ff603400']),null);c.restore()
  }
  c.restore()
 }
 c.restore()
}
