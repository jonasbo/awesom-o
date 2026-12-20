const desktop=location.hostname==='awesomo3000.local'&&window.chrome?.webview;
let soundEnabled=false,audioContext;
function sound(on){
 soundEnabled=on;
 $('#sound').textContent=on?'Sound on':'Sound off';
 $('#sound').setAttribute('aria-pressed',String(on));
 if(on)chime([540,800])
}
// Short envelopes and slight pitch bends give each mechanism a distinct voice.
let quietIdle=false,snoozeAudio,noiseClip;
function mechanism(kind,start,end,seconds,delay=0,gain=.038){
 if(!soundEnabled)return;
 audioContext??=new AudioContext();
 const a=audioContext,at=a.currentTime+.006+delay,stop=at+seconds;
 if(a.state==='suspended')a.resume().catch(()=>{});
 const amp=a.createGain(),tone=kind==='metal'?a.createBufferSource():a.createOscillator();
 if(kind==='metal'){
  if(!noiseClip){
   noiseClip=a.createBuffer(1,a.sampleRate,a.sampleRate);
   const v=noiseClip.getChannelData(0);for(let i=0;i<v.length;i++)v[i]=Math.random()*2-1;
  }
  tone.buffer=noiseClip;
 }else{
  tone.type=kind==='motor'?'sawtooth':kind==='beep'?'square':'triangle';
  tone.frequency.setValueAtTime(start,at);
  tone.frequency.exponentialRampToValueAtTime(end,stop);
 }
 const filter=a.createBiquadFilter();
 filter.type=kind==='metal'?'bandpass':'lowpass';
 filter.frequency.value=kind==='metal'?start:kind==='motor'?540:1550;
 if(kind==='metal')filter.Q.value=3;
 amp.gain.setValueAtTime(.0001,at);
 amp.gain.exponentialRampToValueAtTime(gain,at+.008);
 amp.gain.setValueAtTime(gain,at+seconds*.48);
 amp.gain.exponentialRampToValueAtTime(.0001,stop);
 tone.connect(filter).connect(amp).connect(a.destination);
 tone.start(at);tone.stop(stop+.006);
 clearTimeout(snoozeAudio);
 snoozeAudio=setTimeout(()=>{if(a.state==='running')a.suspend()},2200);
}
function chime(notes){
 if(!soundEnabled)return;
 notes.forEach((f,i)=>mechanism(i%2?'boop':'beep',f,f*(i%2?.72:1.13),i%2?.14:.085,i*.112));
 if(notes.length===1)mechanism('metal',1950,0,.076,0,.105)
}
function machinery(name){
 if(!soundEnabled)return;
 if(name==='Mail'){mechanism('motor',250,96,.36,.72,.027);mechanism('metal',1600,0,.08,1.43,.08);chime([525,786])}
 if(name==='Meeting')for(const at of [.96,1.16,1.6,1.8])mechanism('boop',1180,1100,.22,at,.052);
 if(name==='Alarm')for(const at of [.05,.58,1.11]){mechanism('beep',388,675,.21,at);mechanism('boop',675,340,.24,at+.21)}
 if(['Brake','Deploy','Report','Debugging'].includes(name)){
  const out=name==='Deploy';
  mechanism('motor',out?66:212,out?218:54,.52,out?.5:.05,.048);
  mechanism('metal',out?1040:700,0,.16,.51,.078)
 }
 if(['Typing','Coding','Packing','Testing','Building','Terminal','Wiring'].includes(name)){
  mechanism('motor',93,170,.28,.05,.028);
  for(const t of [.34,.45,.69])mechanism('metal',1700+550*t,0,.041,t,.082)
 }
 if(name==='Welding'||name==='Failed'){
  for(const t of [.64,.7,.84,1])mechanism('metal',2800,0,.082,t,.085)
 }
}
document.querySelector('#sound').onclick=()=>sound(!soundEnabled);
let mood=null,activeAgent='';
window.addEventListener('awesomo3000:state',e=>{
 const name=e.detail.state;
 machinery(name);
 const tones={Attention:[692,399,813],Waiting:[620,370],Brake:[240,104],Report:[410,837],Passed:[570,890,1140],Failed:[405,191,126],Results:[667,431],Searching:[800,640],Deploy:[519,924],Success:[697,939,1200],Error:[300,198],Fetch:[240,425],Return:[425,270],Celebrating:[577,769,945,1154],Idea:[1100,1320],Warning:[380,380],Wake:[340,668],Sleep:[382,232],Typing:[168,210,157],Catch:[320,208],Salute:[750,891]};
 if(tones[name])chime(tones[name]);
 if(['Success','Celebrating','Error','Confused','Warning'].includes(name)){
  mood={happy:name==='Success'||name==='Celebrating',at:performance.now()}
 }
});
let lifting=false,grabbedAt=0,releasedAt=-Infinity,framePixels;
let leftEdge=0,rightEdge=0,exitMargin=0,enterOnTick=false;
function connectDesktop(){
 document.body.hidden=true;
 desktop.addEventListener('sharedbufferreceived',e=>{
  framePixels=new Uint32Array(e.getBuffer());
  desktop.postMessage('bufferReady')
 });
 desktop.addEventListener('message',e=>{
  const [cmd,arg,b,margin]=e.data.split('|');
  switch(cmd){
   case 'tick':
    // A tray process started before an update can reload the new page
    // on Show. Its older frame messages already include edge padding.
    leftEdge=Number(arg)-(margin===undefined?120:0);
    rightEdge=Number(b)-(margin===undefined?12:0);
    exitMargin=Number(margin??120);
    if(enterOnTick){enterFromEdge(performance.now(),enterOnTick);enterOnTick=false}
    draw(performance.now());break;
   case 'arrive':enterOnTick=arg||'Idle';break;
   case 'act':
    enterOnTick=time===0&&arg!=='Fetch'&&(enterOnTick||arg==='Idle')?arg:false;
    if(!enterOnTick)window.awesomo3000.setState(arg);
    break;
   case 'quiet':quietIdle=arg==='on';break;
   case 'height':$('input').value=arg;measure();break;
   case 'agent':activeAgent=arg;break;
   case 'gesture':
    if(gestures.includes(arg)){$('#gesture').value=arg;$('#preview').click()}break;
   case 'sound':if(soundEnabled!==(arg==='on'))sound(arg==='on');break;
   case 'eyes':
    mouse={x:(Number(arg)-w/2)/k,y:(Number(b)-floor)/k};
    lastInput=performance.now();break;
   case 'lift':lifting=true;grabbedAt=performance.now();break;
   case 'land':lifting=false;releasedAt=performance.now();chime([165,112]);break;
   case 'tap':
    if(states[state]==='Sleep')window.awesomo3000.setState('Wake');
    else if(['Waiting','Warning','Attention'].includes(states[state]))window.awesomo3000.setState('Idle');
    else window.awesomo3000.setState('Salute');break
  }
 });
 desktop.postMessage('ready|'+states.join(',')+'|'+gestures.join(','))
}
function desktopFrame(p){
 // A permanent departure is the last message from this renderer. A round
 // trip switches straight to Return and keeps its warm browser.
 if(state===3&&atExit(p.x)&&!autoReturn&&!lifting){
  desktop.postMessage('park|'+Math.round(p.x*k)+'|Fetch|0');return
 }
 const travelling=state===3||state===4||states[state]==='Peek';
 const offset=travelling?Math.round(p.x*k):0;
 if(lifting){
  const t=(time-grabbedAt)/1000;
  p={...neutral(0),surprise:1,dangle:1,flap:sin(18*t),tilt:.15*sin(7*t),eyeY:25}
 }else if(time-releasedAt<1100){
  const t=(time-releasedAt)/1000;
  p={...p,bob:-23*pulse(t,.08,.08),squint:1-ramp(t,.55,1.08),tilt:-.19*(1-ramp(t,.5,.95))}
 }
 render(p);
 // On adjacent displays the window can straddle the seam. Hide any pixels
 // beyond the home monitor during a departure or an entrance.
 if(travelling){
  const left=w/2-leftEdge-offset,right=w/2+rightEdge-offset;
  if(left>0)c.clearRect(0,0,left,h);
  if(right<w)c.clearRect(right,0,w-right,h)
 }
 // The clock still runs in real time. Only sample slowly during quiet poses.
 const quiet=!lifting&&time-releasedAt>1150&&time-start>1600;
 const idle=quiet&&state===0&&!idleCue;
 const fps=quiet&&states[state]==='Sleep'?2:idle?(time-lastInput<950?24:quietIdle?3:6):60;
 const message='frame|'+offset+'|'+states[state]+'|'+fps;
 if(!framePixels){
  desktop.postMessage(message+'|'+canvas.toDataURL().split(',')[1]);return
 }
 // The window consumes premultiplied BGRA. Only one tick may be in flight.
 const src=new Uint32Array(c.getImageData(0,0,w,h).data.buffer);
 for(let i=0;i<src.length;i++){
  const rgba=src[i],a=rgba>>>24;
  if(a===0){framePixels[i]=0;continue}
  const r=rgba&255,g=(rgba>>>8)&255,b=(rgba>>>16)&255;
  framePixels[i]=a===255 ? 0xff000000|(r<<16)|(g<<8)|b :
   (a<<24)|(Math.round(r*a/255)<<16)|(Math.round(g*a/255)<<8)|Math.round(b*a/255)
 }
 desktop.postMessage(message)
}
