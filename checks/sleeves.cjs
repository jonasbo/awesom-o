const fs=require('node:fs');
const head=fs.readFileSync('index.html','utf8').replace('<meta charset','<base href="../"><meta charset').replace('</body>','');
fs.writeFileSync('checks/sleeves.html',head+
`<script>
sheet.onload=()=>{
 boxArt.onload=()=>{
  const view=document.createElement('canvas');
  view.width=1280;view.height=960;
  document.body.appendChild(view);
  view.style.cssText='position:fixed;inset:0;width:1280px;height:960px;background:#f6f7ed;z-index:10';
  const g=view.getContext('2d');
  w=canvas.width=610;h=canvas.height=420;
  k=.86;floor=358;orbit=320;distance=1200;
  let j=0;
  for(const a of [.77,1.19,1.35,1.5,1.57,1.66,1.88,-1.3]){
   for(const swing of [-1,1]){
    state=states.indexOf('Run');time=400;lastFrame=gait.last=-1;
    const pose=performancePose(state,.1);
    pose.body=a;pose.head=.8*a;pose.x=0;pose.base=a;pose.lean=0;
    const p=dynamics(stepPose(pose,time),time);
    p.pump=swing;p.haste=1;
    c.resetTransform();c.clearRect(0,0,w,h);c.translate(w/2,floor);c.scale(k,k);
    upperBody(p,false);
    const x=(j%4)*320,y=Math.floor(j/4)*240;
    g.drawImage(canvas,Math.round(w/2-160+signOffset(a)),94,320,215,x,y,320,215);
    g.fillStyle='#153535';g.font='bold 14px Segoe UI';g.fillText(Math.round(a*180/PI)+'°  /  '+(swing<0?'A':'B'),x+16,y+229);j++
   }
  }
  function signOffset(a){return Math.sign(a)*112}
 }
 boxArt.src='AWESOM-O-3000-cardboard-feet.png'
}
</script></body>`);
