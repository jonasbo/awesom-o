const fs=require('node:fs');
const head=fs.readFileSync('index.html','utf8').replace('<meta charset','<base href="../"><meta charset').replace('</body>','');
fs.writeFileSync('checks/cardboard.html',head+
`<script>
sheet.onload=()=>{
boxArt.onload=()=>{
const view=document.createElement('canvas');
view.width=1200;view.height=1120;
document.body.appendChild(view);
view.style.cssText='position:fixed;inset:0;width:1200px;height:1120px;background:#f6f7ed;z-index:10';
const g=view.getContext('2d');
w=canvas.width=300;h=canvas.height=260;
k=.36;floor=230;orbit=320;distance=1200;
let j=0;
for(const [name,t] of [['Idle',0],['Walk',.25],['Walk',.35],['Walk',.46],['Run',.21],['Run',.4],['Run',.63],['Run',.9],['Thinking',.74],['Typing',.9],['Mail',1.8],['Attention',2.4],['Celebrating',1.15],['Clap',1.12],['Carrying',1.3],['Attention',3.4]]){
 state=states.indexOf(name);time=t*1000;start=0;lastFrame=gait.last=-1;gait.phase=0;
 for(let i=0;i<t*60-.5;i++)stepPose(performancePose(state,i/60),i*1000/60);
 const pose=performancePose(state,t);
 c.resetTransform();c.clearRect(0,0,w,h);c.translate(-pose.x*k,0);
 render(pose);
 const x=(j%4)*300,y=Math.floor(j/4)*280;
 g.drawImage(canvas,x,y);
 g.fillStyle='#153535';g.font='bold 15px Segoe UI';g.fillText(name+' '+t,x+14,y+266);
 j++
}
}
boxArt.src='AWESOM-O-3000-cardboard-feet.png'
}
</script></body>`);
