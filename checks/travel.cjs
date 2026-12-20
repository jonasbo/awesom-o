const fs=require('node:fs');
const head=fs.readFileSync('index.html','utf8').replace('<meta charset','<base href="../"><meta charset').replace('</body>','');
fs.writeFileSync('checks/travel.html',head+
`<script>
sheet.onload=()=>{
 boxArt.onload=()=>{
 const view=document.createElement('canvas');
 view.width=1280;view.height=1112;
 document.body.appendChild(view);
 view.style.cssText='position:fixed;inset:0;width:1280px;height:1112px;background:#f6f7ed;z-index:10';
 const g=view.getContext('2d');
 w=canvas.width=640;h=canvas.height=300;
 k=.415;floor=261;orbit=320;distance=1200;
 let j=0;
 for(const [name,frames,prop] of [['Fetch',[.3,.45,.58,1]],['Return',[.6,1.24,1.44,1.65],'Carrying'],['Attention',[1.68,1.86,2.95,3.8]],['Celebrating',[.75,1.22,1.38,1.47]]]){
  state=states.indexOf(name);target=prop?states.indexOf(prop):0;
  source=state===4?{...neutral(0),x:exitX()}:neutral(0);
  start=0;lastFrame=gait.last=-1;gait.phase=0;
  let frame=0;
  for(let i=0;frame<frames.length;i++){
   const t=i/60;
   time=1000*t;
   const pose=state===3||state===4?sample(time):performancePose(state,t);
   current=pose;
   if(t<frames[frame]){
    dynamics(carry(stepPose(pose,time)),time);continue
   }
   c.resetTransform();c.clearRect(0,0,w,h);c.translate(-pose.x*k,-pose.z*k*.115);
   render(pose);
   const x=(j%4)*320,y=Math.floor(j/4)*278;
   g.drawImage(canvas,160,14,320,258,x,y,320,258);
   g.fillStyle='#153535';g.font='bold 14px Segoe UI';g.fillText(name+'  '+frames[frame]+'s',x+16,y+267);j++;frame++
  }
 }
 }
 boxArt.src='AWESOM-O-3000-cardboard-feet.png'
}
</script></body>`);
