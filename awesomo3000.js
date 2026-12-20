// Dust stays in world space after the feet leave the stage.
function dust(age,origin,floor,k,braking,mirror=1){
 if(age<0||age>1.3)return;
 c.save();c.translate(origin,floor);c.scale(k*mirror,k);
 const rand=i=>(Math.sin(i*415.7)*43758.5%1+1)%1;
 for(let i=1;i<=54;i++){
  const fleck=i%3===0,life=fleck?.32+rand(i)*.27:.52+rand(i)*.46;
  const p=(age-rand(i+57)*.28)/life;
  if(p<0||p>=1)continue;
  const direction=braking&&i%4===0?-1:1;
  const dx=(i%2?78:-97)+(braking?-55:-90)*rand(i+67)+direction*(80+rand(i+117)*240)*p*(2-p);
  const dy=-(fleck?4*p*(1-p)*(14+rand(i+213)*76):p*(26+rand(i+218)*125));
  const r=fleck?2+rand(i+44)*5:(14+rand(i+44)*35)*(.45+p);
  c.globalAlpha=(fleck?.85:.46)*(1-p)**1.4;
  if(fleck)c.fillStyle='#886041';
  else{
   const g=c.createRadialGradient(dx,dy,0,dx,dy,r);
   g.addColorStop(0,i%2?'#b59a79':'#967859');g.addColorStop(1,'#d7c3a500');c.fillStyle=g
  }
  c.beginPath();c.arc(dx,dy,r,0,7);c.fill()
 }
 c.restore()
}

const $=s=>document.querySelector(s), canvas=$('canvas'), c=canvas.getContext('2d',desktop?{willReadFrequently:true}:undefined);
const sheet=new Image(), reduced=matchMedia('(prefers-reduced-motion: reduce)');
const states=['Idle','Typing','Thinking','Fetch','Return','Attention'];
const hints=['Drag AWESOM-O 3000 or double-click him for a salute.','Entering data…','Working through a problem…','Select Return to bring AWESOM-O 3000 back.','On the way back…','Waiting for your response. Select Idle to acknowledge.'];
if(!desktop){
 states.push('Walk','Run');
 hints.push('Short steps and a little side-to-side wobble.','Quick steps, bouncy landings and a tight turn.');
}
const {PI,sin,cos,abs,min,max,exp}=Math, tau=2*PI;
const clamp=x=>max(0,min(1,x)), mix=(a,b,t)=>a+(b-a)*t;
function ease(v){const t=clamp(v);return t*t*(3-2*t)}
const ramp=(t,a,b)=>ease((t-a)/(b-a));
const wrap=a=>Math.atan2(sin(a),cos(a));
const pulse=(t,center,width)=>exp(-(((t-center)/width)**2));
let w,h,k,floor,distance,orbit;
function resize(){
 if(desktop){
  w=canvas.width=452;h=canvas.height=312;
  $('input').value=184;measure();return
 }
 w=canvas.clientWidth;h=canvas.clientHeight;
 canvas.width=w*devicePixelRatio;canvas.height=h*devicePixelRatio;
 c.setTransform(devicePixelRatio,0,0,devicePixelRatio,0,0);
 c.imageSmoothingQuality='high';
 measure()
}
function measure(){
 const height=Math.min(+$('input').value,h*.67,w*.76);
 $('#size').textContent=Math.round(height)+' px';
 k=height/600;floor=h*.55+height/2;distance=w/(2*k)+320;
 orbit=min(440,w/(2*k)-190)
}
// All positions are in robot units, relative to the midpoint between the feet.
const home=.095;
function neutral(t){
 const blink=max(pulse(t%5.7,2.52,.066),pulse(t%11.4,2.79,.05));
 return {x:0,z:0,lift:0,base:home,body:home,head:home+.035*sin(t*1.6),
  tilt:-.037+.018*sin(2*t),nod:2.5*sin(2.4*t),antenna:.035*sin(3*t),lean:0,
  walkPhase:0,walking:0,
  eyeX:7*sin(t*1.5),eyeY:0,open:1-.97*blink,focus:0,bob:1.6*sin(2.4*t),
  keyboard:0,typing:0,tapL:0,tapR:0,chin:0,scratch:0,wave:0,wiggle:0,drive:0,
  wink:0,wipe:0,sweep:0,inspect:0,twist:0,smile:0,glint:0,squint:0,
  fold:0,news:0,oil:0,balance:0,doodle:0,dream:0,catchSheet:0,fileAway:0,undo:0,
  toolGrip:0,toolX:0,toolY:0,toolAngle:0,binoculars:0,sip:0,work:0,workTime:0,showHands:0,squeeze:0,applause:0,contact:0,
  asleep:0,surprise:0,sad:0,salute:0,raise:0,point:0,dangle:0,paper:0,projection:0,scan:0,math:0,flap:0};
}
function performancePose(id,t){
 const p=neutral(t);
 if(id===1){
  const u=t%3.3,typing=1-ramp(u,2.4,2.55)+ramp(u,3,3.3);
  const beat=25*t+1.3*sin(6*t);
  Object.assign(p,{typing:1,keyboard:1,head:-.22+.04*sin(t*3),tilt:.025+.02*sin(beat*.5),
   nod:13*typing+2*cos(beat*2),eyeY:35*typing,eyeX:16*sin(4*t),open:p.open*.74,
   tapL:typing*max(0,sin(beat))**2,tapR:typing*max(0,-sin(beat))**2})
  const mistake=t%13.2;
  p.undo=ramp(mistake,8.85,9.12)-ramp(mistake,10.05,10.3);
  p.surprise=pulse(mistake,8.96,.21);p.tilt+=p.undo*.13;
  p.tapR=mix(p.tapR,max(0,sin(46*t))**2,p.undo);p.tapL*=1-p.undo;
  p.eyeX=mix(p.eyeX,36,p.undo);p.eyeY+=7*p.undo
 }
 if(id===2){
  // Read upwards, reconsider, tap the chin twice, then look back.
  const u=t%5.4, glance=ramp(u,1.43,1.61)-ramp(u,3.45,3.63);
  const ponder=ramp(u,1.61,2.2)-ramp(u,3.62,4.34);
  const tap=pulse(u,.72,.13)+pulse(u,1.07,.12)+pulse(u,3.19,.15);
  Object.assign(p,{chin:1,head:-.43+.58*ponder,tilt:.29-.45*ponder+.027*tap,
   nod:-8-6*ponder+4*tap,eyeX:-28+60*glance,eyeY:-26-9*ponder+8*tap,
   scratch:tap,focus:.42+.45*ponder,open:p.open*(1-.45*pulse(u,4.52,.23)),antenna:.09*sin(t*4)+.09*tap})
 }
 if(id===5){
  const u=t%4.72, beat=Math.floor(u/.34), v=(u%.34)/.34;
  const cycles=Math.floor(t/4.72);
  const eager=1-ramp(u,1.04,1.36)+ramp(u,4.32,4.72);
  if(beat<3){
   const f=clamp((v-.22)/.78);
   p.lift=4*f*(1-f)*[72,101,83][beat];
   p.bob=-21*pulse(v,.13,.105)+6*sin(f*PI);
   p.lean=.0011*p.lift*(beat===1?-1:1);
   p.antenna=.33*sin(v*tau)
  }
  p.bob-=15*pulse(u,1.064,.06);
  const turn=ramp(u,1.23,1.81), finish=ramp(u,3.94,4.55);
  const q=tau*ramp(u,1.66,4.08);
  const total=q+cycles*tau;
  p.x=-orbit*sin(q);p.z=orbit*(cos(q)-1);
  p.base=home+(-PI/2-home)*(turn-finish)-total;
  const frenzy=eager*(1-ramp(u,1,1.34));
  p.body=p.base+.16*sin(q);p.head=p.base-.3*sin(q/2)+.18*frenzy*sin(u*15);
  p.drive=turn-finish;
  p.wave=eager;p.wiggle=frenzy*sin(u*23);
  p.tilt=.075+.14*frenzy*sin(u*16)+.13*sin(q/2);
  p.eyeY=-12*eager;p.open=eager*1.13+(1-eager)*p.open;
  p.glint=eager;p.smile=ramp(u,.96,1.08)-ramp(u,1.32,1.53)
 }
 if(isStride(id))walkingPose(p,t,states[id]==='Run');
 else if(id>=6)reactionPose(p,states[id],t);
 return p
}
// Blend joint targets, never whole frames. Unwind angles via the shortest arc.
function blend(a,b,t){
 const out={};
 for(const key in b){
  const delta=b[key]-a[key];
  out[key]=a[key]+(['head','base','body'].includes(key)?wrap(delta):delta)*t
 }
 return out
}
let state=0, start=0, source=null, current=neutral(0), target=0, autoReturn=false;
// Choose once at the first travel frame, after the host has supplied this
// monitor's bounds. Positions are relative to the robot's saved home.
let exitSide=1,routePending=false;
function nearestSide(left,right,x){
 return right-x<=left+x?1:-1
}
function chooseRoute(x){
 exitSide=nearestSide(desktop?leftEdge:w/2,desktop?rightEdge:w/2,x*k);
 routePending=false
}
function exitX(){
 const edge=exitSide>0?rightEdge:leftEdge;
 return exitSide*(desktop?(edge+exitMargin)/k:distance)
}
function atExit(x){return !routePending&&exitSide*(x-exitX())>=0}
function enterFromEdge(now,name='Idle'){
 chooseRoute(0);
 target=name==='Return'?0:max(0,states.indexOf(name));autoReturn=false;
 begin(4,now);
 source.x=exitX()
}
const stowTime=()=>1.12*(source?.keyboard??0);
const homeTime=()=>source?.walking&&!isStride(state)&&abs(source.x)>65
 ? .48+abs(source.x)/670 : 0;
const transitionTime=()=>homeTime()+(state===1?1.32:.56+stowTime()*.75);
let departure=-Infinity, braking=-Infinity, dustX=0, pending=null;
function select(id){
 state=id;$('#status').textContent=states[id];$('#hint').textContent=hints[id];
 if(reactions[states[id]])$('#reaction').value=states[id];
 actionButtons.forEach((b,j)=>b.setAttribute('aria-pressed',j===id))
 window.dispatchEvent(new CustomEvent('awesomo3000:state',{detail:{state:states[id]}}))
}
function begin(id,now){
 if(previewParked){previewParked=false;requestAnimationFrame(draw)}
 onTransition(id,now);
 source={...current};start=now;select(id);pending=null;
 idleCue=null;nextIdle=now+idleDelay();
 if(id===3){routePending=true;departure=now+735+1000*stowTime();dustX=source.x}
 if(id===4)braking=now+830
}
function play(i,now=performance.now()){
 if(i<0||i>=states.length)return;
 if(state===5&&!reduced.matches){
  const u=((now-start)/1000-transitionTime())%4.72;
  if(i===5){pending=null;$('#hint').textContent=hints[5];return}
  // Finish the arc on the ground instead of sliding sideways to the center.
  if(u>1.66&&u<4.08){
   pending=i;$('#hint').textContent='Finishing the lap before '+states[i].toLowerCase()+'…';return
  }
 }
 if(i===3&&state===3){autoReturn=false;return}
 target=i===4?0:i;
 if(state===4&&i!==3)return;
 autoReturn=i===4&&state!==3;
 if(autoReturn){begin(3,now);return}
 if(state===3&&i!==3){
  if(previewParked||atExit(current.x)){begin(4,now)}
  else autoReturn=true;
  return
 }
 begin(i,now)
}
function requestState(i){
 if(i<0||i>=states.length)return false;
 if(isStride(i)&&isStride(state)&&!reduced.matches&&time-start>=transitionTime()*1000){
  source={...current};select(i);start=time-transitionTime()*1000;return true
 }
 queuedGesture=null;
 play(i);return true
}
const actionButtons=states.map((name,i)=>{
 const b=document.createElement('button');b.textContent=name;b.onclick=()=>requestState(i);return b
});
for(const i of [0,6,7,1,2,3,4,5])if(actionButtons[i])$('nav').append(actionButtons[i]);
installReactions();
function sample(now){
 let t=max(0,(now-start)/1000);
 if(state===3&&routePending)chooseRoute(source.x);
 if(reduced.matches){
  if(state===3&&autoReturn||state===4)begin(target,now);
  const p=performancePose(state,0);if(state===3){p.x=exitX();$('#status').textContent='Away'}
  return p
 }
 if(state===3){
  if(t<stowTime()){
   const p=blend(source,neutral(0),ramp(t,0,stowTime()));
   p.keyboard=source.keyboard-t/1.12;
   return p
  }
  if(source.keyboard){
   start+=1000*stowTime();t-=stowTime();
   source=neutral(0)
  }
  const a=ramp(t,.19,.72),run=clamp((t-.72)/1.32);
  const p=blend(source,neutral(0),ramp(t,0,.49));
  p.base=source.base+wrap(exitSide*PI/2-source.base)*a;
  p.body=source.body+wrap(exitSide*1.36-source.body)*ramp(t,.12,.65);
  p.head=source.head+wrap(exitSide*1.22-source.head)*ramp(t,.02,.47);
  p.drive=mix(source.drive,1,a);p.lean+=exitSide*.103*pulse(t,.94,.24);p.nod+=12*pulse(t,.62,.11);
  p.x=run===1?exitX():mix(source.x,exitX(),run*run);
  if(run===1){
   $('#status').textContent='Away';
   if(autoReturn){current=p;begin(4,now)}
  }
  return p
 }
 if(state===4){
  const u=clamp(t/1.26),p=neutral(0);
  const incoming=-exitSide;
  p.x=source.x*(1-u)**2+incoming*48*pulse(t,1.26,.19);
  p.base=mix(incoming*PI/2,home,ramp(t,1.22,1.87));
  p.body=mix(incoming*1.38,home,ramp(t,1.16,1.83));
  p.head=mix(incoming*1.22,home,ramp(t,1.01,1.68));
  p.lean=incoming*(.107*pulse(t,1.14,.17)-.044*pulse(t,1.38,.11));
  p.antenna=incoming*.24*sin((t-1.11)*19)*pulse(t,1.28,.25);
  p.bob=-13*pulse(t,1.23,.1);p.drive=1-ramp(t,1.19,1.78);
  if(states[target]==='Carrying')p.paper=1;
  if(states[target]==='Package'){p.paper=1;p.work=1}
  if(t>1.88){p.x=0;current=p;begin(target,now)}
  return p
 }
 const trip=homeTime();
 if(trip){
  if(t<trip)return walkHome(source,t,trip);
  start+=trip*1000;t-=trip;source=neutral(trip)
 }
 const duration=transitionTime();
 const p=performancePose(state,max(0,t-duration));
 if(!source)return performancePose(state,t);

 // Keep angles continuous after a lap.
 p.base+=tau*Math.round((source.base-home)/tau);
 if(t>=duration){
  if(pending!==null&&((t-duration)%4.72>=4.08||(t-duration)%4.72<1.66)){
   current=p;play(pending,now)
  }
  return p
 }
 const delay=state===1?0:stowTime()*.75;
 const out=blend(source,p,ramp(t,delay,duration));
 const hand=ramp(t,delay+.07,duration-.03);
 out.chin=mix(source.chin,p.chin,hand);
 out.typing=mix(source.typing,p.typing,hand);
 out.keyboard=state===1?mix(source.keyboard,1,t/duration):max(0,source.keyboard-t/1.12);
 out.eyeX=mix(source.eyeX,p.eyeX,ramp(t,delay,delay+.24));
 out.eyeY=mix(source.eyeY,p.eyeY,ramp(t,delay,delay+.28));
 out.open*=1-.88*pulse(t,delay+.18,.06);out.nod+=10*pulse(t,delay+.23,.12);
 out.antenna+=.14*sin(14*t)*(1-t/duration);
 return out
}
// Idle choreography. A shuffled bag gives every gesture a turn without repeats.
const gestures=['Look around','Wink','Polish visor','Check feet','Rock and roll','Tighten screw','Antenna test','Read paper','Oil hinge','Balance nut','Doodle'];
const expressions=['Automatic','Neutral','Happy','Excited','Suspicious','Confused','Concentrating','Shocked','Sad','Sleeping','Dizzy'];
const idleDelay=()=>(quietIdle?4:1)*(15000+25000*Math.random());
let idleCue=null,queuedGesture=null,nextIdle=idleDelay(),bag=[],lastGesture='';
for(const name of expressions)$('#expression').add(new Option(name,name));
for(const name of gestures)$('#gesture').add(new Option(name,name));
$('#preview').onclick=()=>{
 queuedGesture=$('#gesture').value;
 if(state!==0||idleCue)play(0);
 $('#hint').textContent=queuedGesture
};
function pickGesture(){
 if(!bag.length)bag=gestures.slice();
 const available=bag.filter(name=>name!==lastGesture);
 const name=available[Math.floor(Math.random()*available.length)]||bag[0];
 bag.splice(bag.indexOf(name),1);return name
}
function idleMotion(p,now){
 if(state!==0||(source&&!reduced.matches&&now-start<transitionTime()*1000))return;
 if(!idleCue&&(queuedGesture||(!reduced.matches&&now>nextIdle))){
  lastGesture=queuedGesture||pickGesture();
  idleCue={name:lastGesture,at:now,rate:.92+Math.random()*.16};
  queuedGesture=null;$('#hint').textContent=lastGesture
 }
 if(!idleCue)return;
 const t=(now-idleCue.at)*.001*idleCue.rate;
 if(t>=3.3){
  idleCue=null;nextIdle=now+idleDelay();$('#hint').textContent=hints[0];return
 }
 const hold=(a,b,c,d)=>ramp(t,a,b)-ramp(t,c,d);
 const active=hold(0,.64,2.52,3.26);
 switch(idleCue.name){
  case 'Read paper':
   p.paper=p.news=active;p.eyeY=35*active;p.eyeX=27*sin(7*t)*active;
   p.nod+=12*active;p.tilt-=.13*active;break;
  case 'Oil hinge':
   p.oil=active;p.eyeY=33*active;p.eyeX=26*active;p.nod+=17*active;
   p.tilt+=.16*active;p.twist=hold(.75,1.14,1.87,2.25);break;
  case 'Balance nut':
   p.balance=active;p.eyeX=-36*active;p.tilt-=.18*active;
   p.twist=sin(t*9)*active;p.eyeY=12*p.twist;p.focus=active;break;
  case 'Doodle':
   p.doodle=hold(.34,1.93,2.63,3.21);p.head+=.34*active;
   p.glint=hold(2.18,2.45,2.98,3.26);break;
  case 'Look around':{
   const glance=hold(.02,.15,1.14,1.28)-hold(1.14,1.28,2.46,2.65);
   const turn=hold(.18,.69,1.28,1.86)-hold(1.28,1.86,2.62,3.22);
   p.eyeX+=29*glance;p.head+=.84*turn;p.body+=.25*turn;
   p.tilt-=.16*turn;p.focus=active*.72;p.squint=hold(1.86,2.06,2.32,2.53);break
  }
  case 'Wink':
   p.head+=active*.38;p.tilt-=.24*active;
   p.wink=hold(.66,.8,1.1,1.28);p.nod+=9*p.wink;
   p.smile=hold(1.29,1.59,2.32,2.67);break;
  case 'Polish visor':
   p.wipe=hold(.19,.88,2.25,2.94);
   p.sweep=cos(tau*2*clamp((t-.88)/1.37));
   p.eyeX+=26*active;p.tilt-=.12*active;p.head+=.26*active;
   p.open*=1-.92*hold(.7,.88,2.24,2.45);p.glint=hold(2.48,2.67,2.95,3.23);break;
  case 'Check feet':
   p.eyeX+=32*hold(0,.19,2.3,2.6);p.eyeY+=37*hold(0,.2,2.56,2.8);
   p.head+=.67*active;p.tilt+=.24*active;p.nod+=21*active;p.lean+=.072*active;
   p.squint=hold(.68,.86,2.21,2.59);
   p.base-=.36*sin(7*t)*hold(.7,1,2.1,2.5);break;
  case 'Rock and roll':{
   const roll=sin(t*4.5)*active;
   p.base-=.47*active;p.x+=64*roll;
   p.lean-=.082*roll;p.smile=active;p.tilt+=.09*roll;break
  }
  case 'Tighten screw':
   p.inspect=hold(.24,.85,2.32,2.95);
   p.twist=sin(t*13)*hold(.83,1.03,2,2.36);
   p.eyeX-=27*active;p.eyeY+=36*active;p.tilt-=.22*active;
   p.nod+=15*active+4*p.twist;p.focus=active;p.smile=hold(2.56,2.81,3,3.25);break;
  case 'Antenna test':
   p.eyeY-=36*active;p.eyeX+=23*active;p.head+=.3*active;
   p.tilt+=.15*active;p.focus=active;
   p.antenna-=.78*(hold(.58,.85,.98,1.04)+hold(1.44,1.71,1.83,1.89));
   p.open*=1-.91*max(pulse(t,1.15,.06),pulse(t,2,.06));break
 }
}

// Damped joints follow the authored poses. Integrate in short steps so that
// the same suspension remains stable on high refresh and slow displays.
const joints=new Map();
let lastFrame=-1,previousLift=0,previousX=0,velocity=0;
function dynamics(p,now){
 const dt=(now-lastFrame)/1000;
 const reset=lastFrame<0||dt>.12||dt<=0||reduced.matches;
 lastFrame=now;
 function follow(name,goal,frequency,damping,angular=false){
  if(reset||!joints.has(name))joints.set(name,{value:goal,speed:0});
  const j=joints.get(name);
  if(reset)return goal;
  const n=Math.ceil(dt*180),step=dt/n;
  for(let i=0;i<n;i++){
   const error=angular?wrap(goal-j.value):goal-j.value;
   j.speed+=(frequency*frequency*error-2*damping*frequency*j.speed)*step;
   j.value+=j.speed*step
  }
  return j.value
 }
 const speed=reset?0:(p.x-previousX)/dt;
 const acceleration=reset?0:(speed-velocity)/dt;
 const landing=!reset&&previousLift>0&&p.lift===0;
 if(landing)joints.get('suspension').speed-=410;
 previousX=p.x;velocity=speed;previousLift=p.lift;
 const limit=(v,cap)=>max(-cap,min(cap,v));
 const suspension=follow('suspension',p.bob,34,.5);
 const pitch=follow('pitch',p.lean-limit(acceleration*.000017,.065),22,.57);
 const tilt=follow('tilt',p.tilt,29,.68);
 const nod=follow('neck',p.nod+.45*suspension,27,.56);
 const head=follow('yaw',p.head,25,.76,true);
 const lag=limit((p.tilt-tilt)*1.6+(p.lean-pitch),.34);
 const aerial=follow('antenna',p.antenna-lag+.009*suspension,23,.29);
 const sway=follow('arms',-120*pitch+1.1*suspension,20,.54);
 return {...p,head,tilt,lean:pitch,bob:suspension,nod,antenna:aerial,sway,
  wave:follow('wave',p.wave,29,.7)}
}
// Sprite atlas bounds, including the antialiased edges of each piece.
const parts={
 keys:[422,940,410,234]
};
function sprite(name,x,y,width,height){
 c.drawImage(sheet,...parts[name],x-width/2,y-height/2,width,height)
}
function ellipse(x,y,rx,ry,color){
 c.fillStyle=color;c.beginPath();c.ellipse(x,y,rx,ry,0,0,tau);c.fill()
}
function shade(g,colors){
 colors.forEach((v,i)=>g.addColorStop(i/(colors.length-1),v));return g
}
function rod(x,y,x2,y2,r){
 c.save();c.translate(x,y);c.rotate(Math.atan2(y2-y,x2-x));
 const length=Math.hypot(y2-y,x2-x);
 c.fillStyle=shade(c.createLinearGradient(0,-r,0,r),['#28160e','#815035','#d1ac83','#7b6050','#453027','#241b17']);
 c.fillRect(0,-r,length,2*r);
 c.fillStyle='#271811aa';
 for(const f of [.18,.23,.74])c.fillRect(f*length,-r,3,r*2);
 c.restore()
}
function joint(x,y,r){
 const g=c.createRadialGradient(x-r*.36,y-r*.53,1,x,y,r);
 ellipse(x,y,r,r,shade(g,['#ebc6a9','#9b6442','#673a22','#34241a','#1c1410']));
 ellipse(x,y,r*.49,r*.49,'#31221e');ellipse(x-1,y-2,r*.37,r*.37,'#85604a');
 c.fillStyle='#37241a';c.fillRect(x-r*.29,y-2,r*.58,4)
}
function arm(p,sign,hand){
 const side=sign*cos(p.body), z=-sign*sin(p.body);
 const {x,y}=shoulder(p,sign);
 const profile=ramp(abs(sin(p.body)),.47,.96);
 const typing=p.typing,chin=p.chin,waving=p.wave,drive=p.drive;
 const lift=sign<0?waving:0,think=sign<0?chin:0;
 const tap=sign<0?p.tapL:p.tapR;
 // At rest the wrists barely clear the openings. The broad backs of the
 // mittens face the viewer, with the thumbs folded underneath.
 const reach=sign>0?p.raise:p.point;
 const tucked=1-clamp(max(drive,typing,chin,lift,reach,p.paper,p.dangle,
  p.fold,p.showHands,p.applause,sign<0?max(p.toolGrip,p.balance):
   max(p.salute,p.oil,p.wipe,p.inspect,p.sip,p.binoculars,p.tray?.grip||0)));
 let hx=x+side*23+sin(p.body)*41+p.sway*.36,hy=y+7+.36*p.bob;
 let ex=x+side*35+sin(p.body)*26,ey=y+12;
 hx=mix(hx,sign*60-23+tap*6+(sign>0?32*p.undo:0),typing);
 hy=mix(hy,-186+tap*17,typing);
 ex=mix(ex,sign*145,typing);ey=mix(ey,-205,typing);
 hx=mix(hx,-82+32*sin(p.head),think);
 hy=mix(hy,-285+p.nod+15*p.scratch,think);
 ex=mix(ex,-165,think);ey=mix(ey,-197,think);
 if(sign>0){
  hx=mix(hx,93,chin);hy=mix(hy,-153,chin);
  ex=mix(ex,165,chin);ey=mix(ey,-209,chin)
 }
 hx=mix(hx,-236+p.wiggle*24,lift);hy=mix(hy,-382+p.wiggle*17,lift);
 ex=mix(ex,-194,lift);ey=mix(ey,-288,lift);
 // Let the hands swing out ahead of the front panel even in profile.
 hx=mix(hx,x+side*20+sin(p.body)*(34-8*z),drive);
 hy=mix(hy,y+z*8,drive);ey=mix(ey,y+8,drive);
 const tray=p.tray;
 let wrist=sign*.23+typing*(-sign*.54)+think*3.59+lift*(2.63+p.wiggle*.36)+drive*(-sin(p.body)*1.12);
 hx=mix(hx,sign*(sign>0?220:313),reach);hy=mix(hy,sign>0?-391:-313,reach);
 ex=mix(ex,sign*195,reach);ey=mix(ey,-269,reach);
 wrist-=sign*reach*(sign>0?2.45:1.9);
 if(sign>0){
  hx=mix(hx,126,p.salute);hy=mix(hy,-456,p.salute);
  ex=mix(ex,219,p.salute);ey=mix(ey,-336,p.salute);wrist-=3.5*p.salute
 }
 hx=mix(hx,sign*(218+p.flap*17),p.dangle);
 hy=mix(hy,-202+sign*p.flap*55,p.dangle);wrist-=sign*p.dangle*1.25;
 if(p.paper){
  const item=carriedItem(p);
  hx=mix(hx,item.x+sign*110*item.scale,p.paper)
 }
 hy=mix(hy,-203+sign*5,p.paper);
 wrist=mix(wrist,sign*1.52,p.paper);
 if(sign<0){
  hx=mix(hx,-236+9*p.twist,p.balance);hy=mix(hy,-266+8*p.twist,p.balance);
  wrist=mix(wrist,PI+.1*p.twist,p.balance)
 }else{
  hx=mix(hx,196,p.oil);hy=mix(hy,-169,p.oil);wrist-=p.oil*1.65
 }
 // Keep both hands close to the front panel during a spin.
 if(p.fold){
  ex=mix(ex,x+side*24,p.fold);ey=mix(ey,-158+z*15,p.fold);
  hx=mix(hx,x+side*12+54*sin(p.body),p.fold);hy=mix(hy,-157+z*23,p.fold);
  wrist=mix(wrist,-sin(p.body)*1.3,p.fold)
 }
 if(sign>0){
  hx=mix(hx,12+76*p.sweep,p.wipe);hy=mix(hy,-394-23*(1-p.sweep**2),p.wipe);
  ex=mix(ex,156+26*p.sweep,p.wipe);ey=mix(ey,-287,p.wipe);
  wrist+=p.wipe*(2.72-.33*p.sweep);
  hx=mix(hx,-59,p.inspect);hy=mix(hy,-226,p.inspect);
  ex=mix(ex,93,p.inspect);ey=mix(ey,-147,p.inspect);
  wrist+=p.inspect*(1.97+.62*p.twist)
 }
 if(p.showHands){
  hx=mix(hx,sign*181,p.showHands);hy=mix(hy,-244+p.squeeze*8,p.showHands);
  ex=mix(ex,sign*154,p.showHands);ey=mix(ey,-174,p.showHands);
  wrist=mix(wrist,-sign*2.88,p.showHands)
 }
 if(p.applause){
  const hit=p.contact;
  hx=mix(hx,sign*mix(124,22,hit),p.applause);
  hy=mix(hy,-209-8*hit+p.bob,p.applause);
  ex=mix(ex,sign*mix(157,122,hit),p.applause);
  ey=mix(ey,-156+p.bob,p.applause);
  wrist=mix(wrist,sign*(PI+.22*(1-hit)),p.applause)
 }
 if(sign<0&&p.toolGrip){
  hx=mix(hx,p.toolX,p.toolGrip);hy=mix(hy,p.toolY,p.toolGrip);
  ex=mix(ex,-186,p.toolGrip);ey=mix(ey,-205,p.toolGrip);wrist=mix(wrist,p.toolAngle,p.toolGrip)
 }
 if(sign>0&&p.sip){
  hx=mix(hx,202,p.sip);hy=mix(hy,-296,p.sip);wrist=mix(wrist,-1.62,p.sip)
 }
 if(sign>0&&p.binoculars){
  hx=mix(hx,103,p.binoculars);hy=mix(hy,-367,p.binoculars);
  ex=mix(ex,210,p.binoculars);ey=mix(ey,-284,p.binoculars);wrist=mix(wrist,2.59,p.binoculars)
 }
 if(p.work&&p.typing){
  hx=mix(hx,sign*107-17,p.work);hy=mix(hy,-190+tap*13,p.work);
  wrist=mix(wrist,sign*1.22,p.work)
 }
 {
  const movement=-sign*p.pump*(23+10*p.haste);
  const free=1-max(p.paper,p.toolGrip,p.fold,p.typing,p.applause,p.showHands,p.wave);
  const swing=movement*sin(p.body)*free;
  hx+=swing;
  hy+=free*p.drive*(42-10*p.haste-.01*movement*movement);
  ex+=swing*.52;ey+=22*p.drive*free;
  wrist+=.59*sin(p.body)*p.drive*free-swing*.012;
  // Foreshorten the backswing instead of letting the cuff travel through
  // the side of the carton. Separate the hands vertically as they pass.
  const stride=profile*p.drive*free;
  const forward=54-4*z+.52*movement;
  hx=mix(hx,x+side*7+sin(p.body)*forward,stride);
  hy+=stride*(8*z-.25*movement);
  ex=mix(ex,x+sin(p.body)*forward*.48,stride);
  ey=mix(ey,y+10,stride)
 }
 const polishing=sign===1&&p.wipe>0;
 if(tray&&sign>0){
  // Keep the glove on the same spot on the tray until the other hand catches it.
  const {x,y,angle,grip}=tray;
  const gx=max(tray.behind?209:48,x+33*cos(angle)+35*sin(angle));
  const gy=tray.behind?max(-239,y+33*sin(angle)):y+33*sin(angle)-35*cos(angle);
  hx=mix(hx,gx,grip);hy=mix(hy,gy,grip);
  ex=mix(ex,136+50*ramp(p.keyboard,.23,.49),grip);
  ey=mix(ey,-169-26*p.keyboard,grip);
  wrist=mix(wrist,angle,grip)
 }else if(tray){
  const catchTray=ramp(p.keyboard,.58,.88)-ramp(p.keyboard,.88,1);
  hx=mix(hx,tray.x-94,catchTray);hy=mix(hy,tray.y-18,catchTray)
 }
 wrist-=sign*1.58*tucked;
 const raised=polishing||(sign>0&&p.salute)||p.typing>.45;
 if(Boolean(raised)===hand){
  // Fade into the cutout before the shoulder crosses the box corner.
  // Keep the curve continuous as the torso turns past a side view.
  const lip=ramp(abs(z),.25,.84)*ramp(max(p.drive,p.fold),.04,.55)
   *ramp(cos(p.body),-.35,0);
  sleeve(x,y,ex,ey,hx,hy,wrist,tucked,lip,p.body)
 }
 if(!hand)return;
 if(polishing){
  c.save();c.translate(hx,hy);c.rotate(-.16+.2*p.sweep);
  c.globalAlpha=ramp(p.wipe,.24,.68);
  c.fillStyle=shade(c.createLinearGradient(-40,-39,40,39),['#fff1c8','#e7c08a','#ac7749']);
  c.beginPath();c.roundRect(-42,-39,84,78,15);c.fill();
  c.setLineDash([5,4]);c.lineWidth=2;c.strokeStyle='#916842';
  c.beginPath();c.roundRect(-36,-33,72,66,11);c.stroke();c.restore()
 }
 if(sign===1&&p.oil>0){
  c.save();c.translate(hx-23*p.sip,hy-19*p.sip);c.globalAlpha=p.oil;c.rotate(-p.twist*.58+1.04*p.sip);
  rod(-14,-16,-85,-42,6);c.fillStyle='#be5326';c.beginPath();c.roundRect(-32,-42,64,69,11);c.fill();
  c.fillStyle='#f8c575';c.fillRect(-32,-26,64,13);c.restore();
  if(p.twist>.85)ellipse(hx-93,hy+18+34*((time%380)/380),5,8,'#382517')
 }
 if(sign===-1&&p.balance>0){
  c.save();c.translate(hx,hy-54);c.rotate(.26*p.twist);c.globalAlpha=p.balance;
  c.beginPath();for(let i=0;i<6;i++)c.lineTo(26*cos(i*PI/3),26*sin(i*PI/3));
  c.closePath();c.fillStyle=shade(c.createLinearGradient(-24,0,20,0),['#61321d','#ffcb88','#7c492c']);c.fill();
  ellipse(0,0,12,12,'#332823');c.restore()
 }
 c.save();c.translate(hx,hy);
 c.rotate(wrist);mitten(p,sign,tap,tucked);c.restore()
}
// The keyboard is stored vertically behind the casing. Move it clear of the
// silhouette before switching layers so the same path also works in reverse.
function carry(p){
 const v=p.keyboard;
 if(v<=0)return p;
 const pull=ramp(v,.22,.52),swing=ramp(v,.52,.9);
 const tray={
  x:280*pull-302*swing,
  y:-262+61*pull+69*swing-15*sin(PI*swing)+6*pulse(v,.9,.027),
  angle:mix(-PI/2,.064,ramp(v,.52,.84))+.07*pulse(v,.84,.042),
  grip:ramp(v,.08,.23)-ramp(v,.89,1),
  behind:v<.52
 };
 const glance=ramp(v,.04,.32)-ramp(v,.51,.86);
 const free=1-ramp(v,.02,.28);
 return {...p,tray,typing:ramp(v,.67,.95),chin:p.chin*free,wave:p.wave*free,
  head:p.head+.98*glance,body:p.body+.35*glance,tilt:p.tilt-.18*glance,
  eyeX:mix(p.eyeX,38,glance),eyeY:mix(p.eyeY,24,glance),nod:p.nod+7*glance}
}
function keyboard({x,y,angle}){
 c.save();c.translate(x,y);c.rotate(angle);
 sprite('keys',0,0,249,105);c.restore()
}
function eyes(p){
 const mode=$('#expression').value;
 const auto=mode==='Automatic';
 const happy=auto?p.smile:+(mode==='Happy');
 const excited=auto?p.glint:+(mode==='Excited');
 const suspicion=auto?p.squint:+(mode==='Suspicious');
 const focus=auto?p.focus:+(mode==='Confused');
 const work=auto?p.typing:+(mode==='Concentrating');
 const sad=auto?p.sad:+(mode==='Sad'),sleep=auto?p.asleep:+(mode==='Sleeping'),shock=auto?p.surprise:+(mode==='Shocked');
 const t=reduced.matches?0:time/1000;
 c.save();c.beginPath();c.roundRect(-115,-76,230,159,38);c.clip();
 {
  c.beginPath();
  for(const x of [-68,64]){c.moveTo(x+35,3);c.ellipse(x,3,35,35,0,0,tau)}
  c.clip()
 }
 if(p.doodle>.01||p.dream>.01){
  c.save();c.strokeStyle='#ffcb74';c.lineWidth=7;c.lineJoin='round';c.lineCap='round';
  const n=max(p.doodle,p.dream);c.beginPath();
  for(let i=0;i<=Math.floor(100*n);i++){
   const a=tau*i/100;
   c.lineTo(58*sin(a)**3,-3.6*(13*cos(a)-5*cos(2*a)-2*cos(3*a)-cos(4*a)))
  }
  c.stroke();c.restore();c.globalAlpha*=1-clamp(n*7)
 }
 if(p.math>.01)digits(p,t);
 c.globalAlpha*=1-p.math;
 for(const d of [-1,1]){
  const blink=clamp(p.open*(d<0?1-p.wink:1));
  const arch=happy-sad,curved=abs(arch);
  const rx=19+9*curved+6*suspicion+6*excited+16*shock+5*sleep-5*d*focus;
  const ry=max(2.6,(42-12*d*focus-10*work-34*suspicion-39*sleep-34*curved-7*shock+4*excited)*blink);
  const x=d*51+(auto?p.eyeX:0);
  const y=max(-73+ry,min(79-ry,6+(auto?p.eyeY:0)+8*d*focus));
  const glow=c.createRadialGradient(x,y,0,x,y,66);
  glow.addColorStop(0,'#83ffaf55');glow.addColorStop(1,'#73ff8100');
  c.save();c.translate(d*66-2,3);c.scale(.54,.5);c.translate(-d*51,-6);
  c.save();c.globalAlpha*=blink*(1-.76*sleep);ellipse(x,y,66,66,glow);c.restore();
  c.save();c.translate(x,y);c.rotate(-d*(.18*suspicion+.12*work));
  c.shadowColor='#88ffb0';c.shadowBlur=10*k*devicePixelRatio;
  c.fillStyle=c.strokeStyle='#c9ffda';c.globalAlpha*=1-.55*sleep;
  if(mode==='Dizzy'){
   c.rotate(t*2.7);c.lineWidth=7;c.lineCap='round';c.beginPath();
   for(let i=0;i<=80;i++){const a=i*.16,r=2+i*.4;c.lineTo(r*cos(a),r*sin(a))}
   c.stroke()
  }else{
   // Bend the same oval into a smile or a frown without swapping sprites.
   c.beginPath();
   for(let j=0;j<=56;j++){
    const a=tau*j/56;
    c.lineTo(rx*cos(a),ry*sin(a)+arch*blink*26*(cos(a)**2-.48))
   }
   c.closePath();c.fill();
   if(excited>.02&&blink>.6){
    c.globalAlpha*=excited*(1-curved);
    c.translate(5*d,-10);c.scale(1+.12*sin(7*t+d),1+.12*sin(7*t+d));
    c.shadowBlur=0;c.fillStyle='#26765c';c.beginPath();
    c.moveTo(0,-17);c.quadraticCurveTo(2,-2,14,0);c.quadraticCurveTo(2,2,0,17);
    c.quadraticCurveTo(-2,2,-14,0);c.quadraticCurveTo(-2,-2,0,-17);c.fill();
    ellipse(-7*d,15,4,4,'#26765c')
   }
  }
  c.restore();
  c.restore()
 }
 c.restore()
}
function render(p){
 p=dynamics(carry(stepPose(p,time)),time);
 // The desktop window itself travels, so center the drawing after sampling foot motion.
 if(desktop&&(state===3||state===4||states[state]==='Peek'))p.x=0;
 c.clearRect(0,0,w,h);
 if(!reduced.matches){
  const shift=desktop&&(state===3||state===4)?current.x*k:0;
  dust((time-departure)/1000,w/2+dustX*k-shift,floor,k,false,-exitSide);
  dust((time-braking)/1000,w/2-shift,floor,k,true,-exitSide)
 }
 if(state===3&&atExit(p.x))return;
 const scale=k*(1+p.z*.00019);
 c.save();c.translate(w/2+p.x*k,floor+p.z*k*.115);c.scale(scale,scale);
 c.save();c.scale(1-p.lift*.002,.128);
 ellipse(0,0,249,249,shade(c.createRadialGradient(0,0,0,0,0,249),['#32251c66','#35231733','#30221800']));
 c.restore();
 for(const foot of p.feet)cardboardFoot(foot,p);
 c.translate(0,-p.lift-(p.hop||0));
 const behind=p.tray?.behind;
 if(behind)keyboard(p.tray);
 c.save();c.translate(0,-88);c.rotate(p.lean);c.translate(0,88);
 upperBody(p,behind);
 c.restore();c.restore()
}
function upperBody(p,behind){
 const far=sin(p.body)<=0?-1:1;
 const rear=cos(p.body)<0;
 // When the hands cross in profile, the near sleeve hides the far glove.
 const overlap=max(p.drive,p.fold)>.5&&!p.paper&&!p.tray&&!p.wave&&!p.raise;
 if(rear)for(const d of [far,-far]){arm(p,d,false);arm(p,d,true)}
 cardboardBody(p);
 if(!rear){
  arm(p,far,false);
  if(overlap)arm(p,far,true);
  arm(p,-far,false)
 }
 if(p.tray&&!behind)keyboard(p.tray);
 cardboardHead(p);
 const bug=states[state]==='Debugging'&&p.workTime%6>2.95;
 if(!bug)props(p);
 if(!rear){if(!overlap)arm(p,far,true);arm(p,-far,true)}
 if(bug)props(p);
}
let time=0,previewParked=false;
function draw(now){
 const previousContact=current.contact;
 time=now;current=sample(now);idleMotion(current,now);interact(current,now);
 if(current.contact>.92&&previousContact<=.92)chime([240]);
 if(desktop){desktopFrame(current);return}
 render(current);
 previewParked=state===3&&atExit(current.x)&&!autoReturn;
 if(!previewParked)requestAnimationFrame(draw)
}
sheet.onload=()=>{
 const ready=()=>{resize();select(0);if(desktop)connectDesktop();else requestAnimationFrame(draw)};
 boxArt.onload=ready;
 boxArt.onerror=()=>$('#hint').textContent='Keep AWESOM-O-3000-cardboard-feet.png beside this page.';
 boxArt.src='AWESOM-O-3000-cardboard-feet.png'
};
sheet.onerror=()=>$('#hint').textContent='Keep awesomo3000-parts.png beside this page.';
sheet.src='awesomo3000-parts.png';
window.addEventListener('resize',resize);
$('input').addEventListener('input',measure);
