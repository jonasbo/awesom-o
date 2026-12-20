// Run from the project directory with Node 22 or later. Uses a simulated clock and canvas.
const location={hostname:'localhost'};
const fs=require('fs'), assert=require('node:assert/strict');
class Option{constructor(s){this.value=s}}
const els={}, buttons=[], reducedFlag={matches:false};
let testNow=0;
const ctx=new Proxy({},{get:()=> (...args)=>{assert(!args.some(x=>typeof x==='number'&&!Number.isFinite(x)));return ctx}});
const document={querySelector:s=>els[s]??={add(o){if(this.value===260)this.value=o.value},style:{},setAttribute(){},setPointerCapture(){},getBoundingClientRect:()=>({left:0,top:0}),value:260,clientWidth:820,clientHeight:410,getContext:()=>ctx,append:b=>buttons.push(b),addEventListener(){}},createElement:()=>({setAttribute(){}}),querySelectorAll:()=>buttons};
const window=new EventTarget(),devicePixelRatio=1,matchMedia=()=>reducedFlag,performance={now:()=>testNow},requestAnimationFrame=()=>{},Image=class{set src(s){this.onload()}};
eval(['workshop.js','reactions.js','companion.js','cardboard.js','awesomo3000.js'].map(file=>fs.readFileSync(file,'utf8')).join('\n')+`
function advance(ms){
 for(let j=0;j<ms;j+=20){testNow+=20;draw(testNow);assert(Object.values(current).every(Number.isFinite))}
}
function click(id,ms){buttons.find(b=>b.textContent===states[id]).onclick();advance(ms);console.log(states[id],state,$('#status').textContent,current.x.toFixed(1),current.base.toFixed(2))}
// In profile both sleeve openings must project onto the forward edge.
for(const direction of [-1,1]){
 const p={...neutral(0),body:direction*PI/2};
 for(const sign of [-1,1])assert(Math.abs(shoulder(p,sign).x-direction*chestDepth/2)<1e-6);
 assert(shoulder(p,-direction).y>shoulder(p,direction).y)
}
{
 let contacts=0,previous=0;
 for(let i=0;i<315;i++){
  const pose=performancePose(states.indexOf('Clap'),i/100);
  if(pose.contact>.92&&previous<=.92)contacts++;
  previous=pose.contact;
  if(i%8===0)render(pose)
 }
 assert.equal(contacts,5);
 assert.equal(performancePose(states.indexOf('Grip'),.82).squeeze,1);
 assert.equal(performancePose(states.indexOf('Grip'),1.46).squeeze,0)
}
function strideCheck(speed,fps){
 gait.last=-1;gait.phase=0;
 let lastContact,anchor,peak=0,steps=0;
 const p={...neutral(0),base:PI/2};
 for(let i=0;i<fps*3;i++){
  p.x=i*speed/fps;
  const {feet}=stepPose(p,i*1000/fps);
  assert(feet.some(f=>f.up===0));
  if(i<fps)continue;
  const stance=feet.find(f=>f.up===0);
  peak=Math.max(peak,...feet.map(f=>f.up));
  if(stance.sign!==lastContact){
   steps++;lastContact=stance.sign;anchor=p.x+stance.x
  }
  assert(Math.abs(p.x+stance.x-anchor)<.1,'Planted foot slipped')
 }
 return {steps,peak}
}
for(const fps of [30,60,120]){
 const walk=strideCheck(310,fps),run=strideCheck(720,fps);
 assert(walk.steps>=8&&run.steps>walk.steps&&run.peak>walk.peak&&walk.peak>=18)
}
gait.last=-1;
advance(200);click(states.indexOf('Walk'),1650);
assert(current.x>100&&gait.amount>.9);
const before=current.x;click(states.indexOf('Run'),20);
assert(Math.abs(current.x-before)<22);
advance(3100);assert(current.x< -100);
click(1,300);assert.equal(current.keyboard,0);
advance(3000);assert.equal(current.x,0);assert.equal(current.keyboard,1);
click(states.indexOf('Run'),2200);click(3,2400);assert.equal($('#status').textContent,'Away');
click(4,2400);assert.equal(state,0);
click(states.indexOf('Walk'),1500);
click(0,2000);assert.equal(state,0);
console.log("Cardboard contacts, cadence, turns and prop transitions passed");
for(let t=.94;t<=2.36;t+=.01){const p=performancePose(states.indexOf("Celebrating"),t);assert(p.fold>.999&&p.wave<.001&&p.raise<.001)}
advance(500);click(1,1400);assert.equal(current.keyboard,1);click(2,340);assert(current.keyboard>0&&current.chin===0);advance(1000);assert.equal(current.keyboard,0);
assert.equal(nearestSide(137,1783,0),-1);
assert.equal(nearestSide(1783,137,0),1);
assert.equal(nearestSide(960,960,0),1);
assert.equal(nearestSide(960,960,-20),-1);
click(3,700);assert.equal(current.x,0);assert(Math.abs(current.base-PI/2)<.01);advance(2000);assert.equal($('#status').textContent,'Away');
assert.equal(current.x,distance);
click(4,2250);assert.equal(state,0);assert(Math.abs(current.base-home)<1e-10);
for(const side of [-1,1]){
 current.x=side*250;
 click(3,950);assert.equal(exitSide,side);assert(current.x*side>250&&current.body*side>1);
 advance(1300);assert.equal(current.x,side*distance);
 click(4,300);assert(current.x*side>0&&current.body*side< -1);
 advance(2100);assert.equal(state,0);assert.equal(current.x,0)
}
enterFromEdge(testNow);advance(20);assert.equal(state,4);assert(current.x>distance*.9);
advance(2100);assert.equal(state,0);assert.equal(current.x,0);
click(5,3100);assert(current.x<0);click(1,100);assert.equal(pending,1);advance(3000);assert.equal(state,1);assert.equal(current.keyboard,1);
click(5,3850);click(3,4500);assert.equal($('#status').textContent,'Away');assert(previewParked);click(2,3500);assert(!previewParked);assert.equal(current.chin,1);
click(4,5000);assert.equal(state,0);
click(1,180);click(2,270);click(3,100);click(4,5000);assert.equal(state,0);
click(1,1700);click(3,650);assert(current.keyboard>0&&current.x===0);advance(3200);assert.equal($('#status').textContent,'Away');click(4,2400);
for (const name of gestures){
 $('#gesture').value=name;$('#preview').onclick();advance(1200);assert.equal(idleCue.name,name);advance(3400);assert.equal(idleCue,null)
}
for (const mode of expressions){$('#expression').value=mode;advance(120)}
advance(41000);assert(nextIdle>testNow||idleCue);
console.log("Gesture, expression, timer tests passed");
$('#expression').value="Automatic";
for(const name of [...Object.keys(reactions).filter(x=>x!=="Goodbye"),"Goodbye"]){
 window.dispatchEvent(new CustomEvent("awesomo3000:action",{detail:{state:name}}))
 assert.equal(window.awesomo3000.getState(),name);advance(4800);
 assert.equal(state,reactions[name][0]?(name==="Goodbye"?3:0):states.indexOf(name));
 console.log("OK",name)
}
window.awesomo3000.setState("Carrying");advance(900);assert.equal(current.paper,1);advance(2300);assert.equal(window.awesomo3000.getState(),"Carrying");
window.awesomo3000.setState("idle");advance(1300);
const e={pointerId:1,button:0,clientX:w/2,clientY:floor-400*k};
grab(e);trackPointer({...e,clientX:e.clientX+100,clientY:e.clientY-80});advance(200);assert(current.lift>0&&current.x>0);
release(e);advance(2200);assert(!drop&&current.lift===0&&current.x===0);
window.awesomo3000.setState("Waiting");advance(1000);
for(const s of [17,32,63,200,302]){testNow=start+s*1000;advance(200)}
assert.equal(window.awesomo3000.getState(),"Sleep");advance(1400);assert.equal(current.asleep,1);click(1,1800);assert.equal(current.keyboard,1);click(0,2000);
testNow+=301000;advance(1200);assert.equal(window.awesomo3000.getState(),"Sleep");console.log("OK drag, sleep, wake, carry, waiting");
reducedFlag.matches=true;click(3,20);click(4,20);assert.equal(state,0);
const audioEvents=[];
const param={setValueAtTime(v,t){assert(Number.isFinite(v+t))},exponentialRampToValueAtTime(v,t){assert(v>0&&Number.isFinite(t))}};
function audioNode(){return {frequency:{...param},gain:param,Q:{},connect:n=>n,start(t){audioEvents.push(this.type||'sample')},stop(t){assert(t>0)}}}
audioContext={currentTime:0,state:'running',sampleRate:8000,createGain:audioNode,createOscillator:audioNode,createBiquadFilter:audioNode,
 createBufferSource:audioNode,createBuffer(){return {getChannelData(){return new Float32Array(8000)}}}};
sound(true);
for(const name of states)window.dispatchEvent(new CustomEvent('awesomo3000:state',{detail:{state:name}}));
for(const kind of ['sawtooth','triangle','square','sample'])assert(audioEvents.includes(kind));
sound(false);clearTimeout(snoozeAudio);
const voices=audioEvents.length;chime([540]);assert.equal(audioEvents.length,voices);
console.log('Mechanical sound envelopes and mute passed');
`)
