// Reactions run on the same joint rig as the six basic actions.
// A zero duration means the host controls when the activity ends.
const reactions={
 Success:[2.15,'All done.'],
 Error:[3.8,'Something went wrong.'],
 Confused:[3.4,'Could you clarify that?'],
 Idea:[2.9,'AWESOM-O 3000 has an idea.'],
 Scanning:[0,'Looking through the data…'],
 Calculating:[0,'Crunching the numbers…'],
 Waiting:[0,'Click AWESOM-O 3000 to acknowledge.'],
 Warning:[0,'Something needs your attention.'],
 Celebrating:[3.7,'A little celebration!'],
 Carrying:[0,'AWESOM-O 3000 has a document for you.'],
 Presenting:[0,'Showing a sample report.'],
 Pointing:[3.5,'Look over here.'],
 Salute:[2.3,'Ready for work.'],
 Sleep:[0,'Click AWESOM-O 3000 or choose an action to wake him.'],
 Wake:[1.55,'Back to work!'],
 Goodbye:[2.2,'See you later.'],
 Peek:[4.1,'Just checking in.'],
 Catch:[3.6,'Filed away.'],
 Grip:[3.65,'Opening and closing the mittens.'],
 Clap:[3.15,'A round of applause!'],
 ...workshop
};
let lastInput=0,wakeAt=-Infinity,drag=null,drop=null,mouse=null,followX=0,followY=0;
function installReactions(){
 for(const [name,[,hint]] of Object.entries(reactions)){
  states.push(name);hints.push(hint);$('#reaction').add(new Option(name,name))
 }
 const setState=name=>requestState(states.findIndex(s=>s.toLowerCase()===String(name).trim().toLowerCase()));
 window.awesomo3000={setState,getState:()=>states[state],states:[...states]};
 window.addEventListener('awesomo3000:action',e=>setState(e.detail?.state));
 $('#react').onclick=()=>{ $('#expression').value='Automatic';setState($('#reaction').value) };
 canvas.addEventListener('pointermove',trackPointer);
 canvas.addEventListener('pointerleave',()=>{mouse=null});
 canvas.addEventListener('pointerdown',grab);
 for(const name of ['pointerup','pointercancel','lostpointercapture'])canvas.addEventListener(name,release);
 canvas.addEventListener('dblclick',e=>{
  if(hitTest(e)&&state===0)setState('Salute')
 });
 lastInput=performance.now()
}
function onTransition(id,now){
 if((current.asleep>.4||states[id]==='Wake')&&states[id]!=='Sleep')wakeAt=now;
 lastInput=now;drag=null;drop=null;canvas.style.cursor='';
}
function reactionPose(p,name,t){
 if(name in workshop){workPose(p,name,t);return}
 const beat=(a,b,c,d)=>ramp(t,a,b)-ramp(t,c,d);
 const pump=pulse(t,.64,.15)+.65*pulse(t,1.15,.13);
 const nod=sin(5*t);
 switch(name){
  case 'Grip':{
   p.showHands=1;
   p.squeeze=beat(.35,.68,1.08,1.38)+beat(1.63,1.84,2,2.2)+beat(2.42,2.62,2.91,3.33);
   const look=ramp(t,1.24,1.68);
   p.head=-.45+.84*look;p.eyeX=-31+62*look;p.eyeY=30;
   p.tilt=.16-.33*look;p.nod=6+5*p.squeeze;p.smile=ramp(t,2.83,3.23);
   break
  }
  case 'Clap':{
   p.applause=1;p.head=-.08;p.body=-.08;
   for(const hit of [.37,.83,1.27,1.99,2.43]){
    p.contact+=beat(hit-.19,hit,hit+.055,hit+.24);
    p.bob-=12*pulse(t,hit+.05,.09);p.nod+=7*pulse(t,hit+.06,.1)
   }
   p.smile=.9;p.tilt=.064*sin(t*5);p.antenna=.15*p.contact;
   break
  }
  case 'Success':
   p.smile=1;p.raise=.82+.18*pump;p.tilt=-.12+.09*nod;
   p.bob=-21*pulse(t,.21,.08)-12*pulse(t,.79,.07);
   p.lift=94*max(0,1-((t-.5)/.24)**2);p.wink=pulse(t,1.63,.085);break;
  case 'Error':
   p.surprise=1-ramp(t,.35,.55);p.sad=ramp(t,.48,.8);
   p.tilt+=.16*sin(t*34)*beat(.18,.28,.59,.81);
   p.inspect=beat(.78,1.28,2.4,2.85);p.twist=p.inspect*sin(t*12);
   p.eyeY=32*p.inspect;p.eyeX=-18*p.inspect;p.nod=18*p.sad;
   p.bob=-13*p.sad;p.antenna=-.44*p.sad;break;
  case 'Confused':
   p.focus=1;p.tilt=.36-.7*beat(.87,1.33,2.05,2.5);
   p.eyeX=25-51*beat(.68,.81,1.85,2);p.head+=.34*sin(t*2.7);
   p.dangle=.75*beat(1.7,2.2,2.96,3.38);p.flap=.16*nod;break;
  case 'Idea':{
   const aha=ramp(t,.6,.81);
   p.chin=1-aha;p.glint=aha;p.raise=aha;p.eyeY=-26;
   p.tilt=.28-.43*aha;p.nod=14-24*aha;p.antenna=-.53*pulse(t,.57,.13);
   p.bob=-18*pulse(t,.53,.13)+12*pulse(t,.84,.16);break
  }
  case 'Scanning':
   p.scan=1;p.head=-.7+.17*sin(t*2);p.eyeX=-24;p.eyeY=21*sin(3*t);p.paper=.98;
   p.tilt=.07*sin(3*t);p.squint=.73;p.nod=6*sin(3*t);break;
  case 'Calculating':
   p.head=-.11;p.math=1;p.tilt=.045*nod;p.antenna=.12*sin(t*14);
   p.chin=.85;p.scratch=max(0,sin(8*t));break;
  case 'Waiting':{
   const u=t%5;
   if(activeAgent&&t<4){p.point=beat(.04,.5,2.4,3.3);p.eyeX=-30*p.point;p.head-=.34*p.point}
   p.tilt=.13+.05*sin(2*t);p.eyeY=-13;
   if(t<15){p.wave=.8*beat(5,5.64,12.5,13.3);p.wiggle=.45*nod}
   else if(t<30){
    p.wave=beat(15,15.55,29.3,30);p.wiggle=sin(18*t);
    p.lift=58*max(0,1-((u-.92)/.21)**2)
   }else if(t<60){
    const s=(t-30)%15;
    if(s<4.72)Object.assign(p,performancePose(5,s))
   }else if(t<180){
    p.inspect=beat(60,60.6,179,180);p.twist=.45*sin(13*t);
    p.squint=.55;p.eyeX=21*sin(t*1.6)
   }else{
    p.sad=1;p.bob=-17;p.nod=19;p.eyeY=24;p.antenna=-.48
   }
   break
  }
  case 'Warning':
   p.wave=p.raise=.87+.1*nod;p.surprise=.76;p.wiggle=.32*nod;
   p.head+=.21*sin(t*3);break;
  case 'Celebrating':{
   const turn=tau*ramp(t,.94,2.36);
   p.base-=turn;p.body-=turn;p.head-=turn;
   p.fold=beat(.56,.94,2.36,2.73);
   p.wave=p.raise=1-p.fold;p.wiggle=.6*sin(t*16)*p.wave;p.smile=1;
   p.lift=76*max(0,1-((t-.45)/.22)**2)+55*max(0,1-((t-2.85)/.21)**2);
   p.tilt=.14*sin(6*t);break
  }
  case 'Carrying':
   p.paper=1;p.eyeY=22*max(0,nod);p.head=-.17;p.tilt=.04;p.smile=.84;break;
  case 'Presenting':
   p.projection=1;p.head=-.7;p.eyeX=-23;p.tilt=.02;
   p.point=.7+.06*sin(3*t);p.x=min(189,orbit*.75);break;
  case 'Pointing':
   p.point=1;p.eyeX=-34;p.head=-.82;p.lean=-.08;p.nod=6*nod;break;
  case 'Salute':
   p.salute=beat(0,.35,1.42,1.85);p.head=-.06;p.tilt=0;
   p.nod=16*pulse(t,.87,.13);p.smile=ramp(t,1.45,1.85);break;
  case 'Sleep':
   p.asleep=1;p.bob=-16+3*sin(t*2);p.tilt=.28+.035*sin(2*t);
   p.nod=24+4*sin(2*t);p.antenna=-.69+.17*pulse(t%8,5,.11);
   p.dream=beat(4,5,8,9)*.95;
   p.flap=sin(21*t);p.dangle=p.dream*.24;break;
  case 'Peek':{
   const hide=beat(.08,1.08,2.99,4);
   const side=desktop?nearestSide(leftEdge,rightEdge,0):1;
   const edge=desktop?(side>0?rightEdge:leftEdge)+12:w/2+29*k;
   p.x=side*edge*hide/k;p.head=side*(-.39-.35*hide);
   p.tilt=-.24*hide*side;p.lean=-.18*hide*side;p.eyeX=-29*hide*side;
   p.wink=pulse(t,2.33,.12);break
  }
  case 'Catch':
   p.catchSheet=beat(0,.05,2.68,2.8);p.paper=beat(.2,.87,2.15,2.8);
   p.eyeY=-35+64*ramp(t,.2,.9);p.eyeX=32*(1-ramp(t,.2,.9));
   p.bob=-19*pulse(t,.92,.11);p.smile=ramp(t,.99,1.32);
   p.fileAway=ramp(t,2.14,2.8);break;
  case 'Wake':
   p.surprise=1-ramp(t,.2,.6);p.smile=ramp(t,.69,.95);p.open*=1-.97*pulse(t,.49,.08);break;
  case 'Goodbye':
   p.wave=1;p.wiggle=sin(16*t);p.smile=1;p.tilt=-.15;break
 }
}
function statusColor(p){
 const name=states[state];
 let color;
 if(p.asleep>.4)color='#5d4434';
 else if(['Error','Failed','Warning','Waiting','Attention'].includes(name))color=['Error','Failed'].includes(name)?'#ff3e21':'#ffb217';
 else if(name==='Alarm')color='#ff4026';
 else if(name==='Meeting')color='#bb8cff';
 else if(name==='Mail')color='#ffd47c';
 else if(name in workshop)color=['Passed','Report'].includes(name)?'#6dff95':'#36cbff';
 else if(['Thinking','Scanning','Calculating','Typing'].includes(name))color='#36cbff';
 else if(name==='Idea')color='#c590ff';
 else if(['Success','Celebrating','Wake'].includes(name))color='#6dff95';
 return color||'#fb3827'
}
function digits(p,t){
 c.save();c.globalAlpha*=p.math;c.fillStyle='#acffd8';c.font='bold 34px Consolas, monospace';c.textAlign='center';
 for(let i=0;i<9;i++)for(let j=0;j<7;j++){
  const n=Math.floor(t*7)+i*17+j;
  c.fillText(Math.floor(abs(sin(n*37))*10),i*23-92,j*34-82+(t*64+i*19)%34)
 }
 c.restore()
}
// The document, parcel and both glove targets use the same forward reach.
function carriedItem(p){
 const side=sin(p.body)*p.drive;
 return {x:(chestDepth/2+74)*side,scale:1-.64*abs(side)}
}
function props(p){
 const t=reduced.matches?0:time/1000;
 if(p.work>.001)workProps(p);
 if(p.scan>.01){
  c.save();c.globalAlpha=p.scan;
  const end=-409+136*sin(3*t),span=min(530,w/(2*k)-18);
  const gradient=c.createLinearGradient(-115,0,-span,0);
  gradient.addColorStop(0,'#2cbfaf77');gradient.addColorStop(1,'#2cbfaf16');
  c.beginPath();c.moveTo(-92,-398+p.eyeY);c.lineTo(-span,end-58);c.lineTo(-span,end+58);c.closePath();
  c.fillStyle=gradient;c.fill();c.strokeStyle='#139c91';c.lineWidth=4;c.beginPath();c.moveTo(-span,end-58);c.lineTo(-span,end+58);c.stroke();c.restore()
 }
 if((p.paper>.01||p.catchSheet>.01||p.news>.01)&&!['Package','Mail','Meeting'].includes(states[state===4?target:state])){
  const fly=p.catchSheet>0&&!p.fileAway?1-p.paper:0;
  const item=carriedItem(p);
  c.save();c.translate(272*fly+item.x,-195-545*fly*fly+52*p.fileAway);
  c.scale(item.scale,1);
  c.rotate(-.08+fly*1.35);c.globalAlpha=max(p.paper,p.catchSheet,p.news);
  if(p.fileAway>0){c.beginPath();c.rect(-110,-80,220,160*(1-p.fileAway));c.clip()}
  c.fillStyle='#f6edd6';c.strokeStyle='#89633c';c.lineWidth=4;
  c.beginPath();c.roundRect(-101,-76,202,152,7);c.fill();c.stroke();
  if(p.news>0){
   c.fillStyle='#40372a';c.font='bold 21px Georgia';c.textAlign='center';c.fillText('DAILY BOLT',0,-36);
   for(let j=0;j<3;j++)for(let i=0;i<9;i++)c.fillRect(j*56-82,i*9-19,46-(i%4)*3,4);
   c.fillStyle='#85796a';c.fillRect(-27,-19,49,42)
  }else{
  c.fillStyle='#23735a';c.fillRect(-78,-53,156,22);
  for(let i=0;i<4;i++)for(let j=0;j<3;j++){
   c.fillStyle=j===0?'#84b2a1':'#c6c7ad';c.fillRect(j*54-78,i*21-21,48,15)
  }
  }
  c.restore()
 }
 if(p.projection>.01){
  c.save();c.translate(-230,-325);c.scale(min(1,(w/(2*k)+p.x-230)/315),1);
  c.globalAlpha=p.projection;
  c.fillStyle='#2aac9944';c.beginPath();c.moveTo(20,25);c.lineTo(-40,-109);c.lineTo(-40,80);c.fill();
  c.fillStyle='#143c3bec';c.strokeStyle='#59c8ac';c.lineWidth=4;
  c.beginPath();c.roundRect(-300,-129,265,215,16);c.fill();c.stroke();
  for(let i=0;i<5;i++){
   const height=[41,82,61,97,145][i]*p.projection;
   c.fillStyle=i===4?'#fabe67':'#85e1c2';c.fillRect(-268+i*43,54-height,28,height)
  }
  c.restore()
 }
 if(states[state]==='Celebrating'&&!reduced.matches){
  const age=(time-start)/1000-transitionTime();
  for(let i=0;i<62;i++){
   const a=age-.36-(i%3)*1.1;
   if(a<0||a>1.5)continue;
   c.save();c.globalAlpha=1-ramp(a,.75,1.48);
   c.translate((i%2?1:-1)*(176+a*(50+142*abs(sin(i)))), -318-a*(370+210*cos(i*4))+500*a*a);
   c.rotate(i+a*9);c.fillStyle=['#ce6c38','#258b80','#f0b439','#88b48e'][i%4];
   c.fillRect(-5,-10,11,21);c.restore()
  }
 }
}
function position(e){
 const r=canvas.getBoundingClientRect();
 return {x:(e.clientX-r.left-w/2)/k,y:(e.clientY-r.top-floor)/k}
}
function hitTest(e){
 const q=position(e),y=q.y+current.lift;
 return abs(q.x-current.x)<196&&y>-565&&y<0
}
function trackPointer(e){
 const q=position(e);
 lastInput=performance.now();
 if(drag&&e.pointerId===drag.id){
  drag.x=max(201-w/(2*k),min(w/(2*k)-201,q.x+drag.dx));
  drag.lift=max(0,min(floor/k-607,drag.dy-q.y));
  drag.moved ||= Math.hypot(drag.x-drag.origin,drag.lift)>9;
  return
 }
 mouse=q;canvas.style.cursor=hitTest(e)?(state===0?'grab':'pointer'):'default'
}
function grab(e){
 if(!hitTest(e)||e.button!==0||drag)return;
 lastInput=performance.now();
 if(states[state]==='Sleep'||states[state]==='Waiting'||state===5||states[state]==='Warning'){
  requestState(states[state]==='Sleep'?states.indexOf('Wake'):0);return
 }
 if(state!==0||current.keyboard>0)return;
 const q=position(e);
 canvas.setPointerCapture(e.pointerId);
 drop=null;drag={id:e.pointerId,x:current.x,origin:current.x,lift:current.lift,dx:current.x-q.x,dy:q.y+current.lift,moved:false,at:lastInput};
 canvas.style.cursor='grabbing'
}
function release(e){
 if(!drag||drag.id!==e.pointerId)return;
 const now=performance.now();
 if(drag.moved)drop={...drag,at:now};
 drag=null;lastInput=now;nextIdle=now+idleDelay();canvas.style.cursor='grab'
}
function interact(p,now){
 const name=states[state],t=max(0,(now-start)/1000-transitionTime());
 if(reactions[name]){
  const duration=reactions[name][0];
  if(duration&&t>=duration){begin(name==='Goodbye'?3:0,now);return}
  if(name==='Waiting'&&t>=300){begin(states.indexOf('Sleep'),now);return}
 }
 if(!reduced.matches&&now-wakeAt<710){
  const a=(now-wakeAt)/1000;
  p.surprise=max(p.surprise,pulse(a,.29,.16));p.lift+=47*max(0,1-((a-.34)/.17)**2);
  p.antenna+=.31*sin(18*a)*pulse(a,.34,.23)
 }
 if(state!==0)return;
 if(mood&&!idleCue){
  const memory=clamp(1-(now-mood.at)/21000)*ramp(t,0,.54);
  if(mood.happy)p.smile=memory*(.53+.25*sin(t*2));
  else{p.tilt+=memory*.13;p.focus+=memory*.68;p.nod+=memory*6}
 }
 if(drag?.moved){
  idleCue=null;
  p.x=drag.x;p.lift=drag.lift;p.dangle=1;p.surprise=1;
  p.flap=reduced.matches?0:sin(now*.017);
  p.tilt=.18*p.flap;p.eyeY=24;return
 }
 if(drop){
  const age=(now-drop.at)/1000,fall=Math.sqrt(drop.lift/1750),land=age-fall;
  const roll=ramp(land,.48,1.48);
  p.x=drop.x*(1-roll);p.lift=max(0,drop.lift-1750*age*age);

  p.dangle=1-ramp(land,0,.24);p.squint=1-ramp(land,.6,1.12);
  p.eyeX=27*p.squint;p.antenna-=.4*p.squint;
  p.tilt-=.24*p.squint;p.bob-=19*pulse(land,.06,.085);
  if(land>1.5){
   drop=null;source={...p};start=now-transitionTime()*1000
  }
  return
 }
 if(!desktop&&now-lastInput>300000&&!queuedGesture){begin(states.indexOf('Sleep'),now);return}
 if(idleCue||reduced.matches||current.keyboard>.01)return;
 const track=mouse&&now-lastInput<4800?1:0;
 const x=track?Math.tanh((mouse.x-p.x)/330):0,y=track?Math.tanh((mouse.y+410)/225):0;
 followX=mix(followX,x,.19);followY=mix(followY,y,.19);
 const strength=source?ramp(t,0,.25):1;
 p.eyeX+=32*followX*strength;p.eyeY+=29*followY*strength;
 p.head+=.64*followX*strength;p.nod+=9*followY*strength;p.tilt+=.08*followX*strength
}
