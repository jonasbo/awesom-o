const fs=require('node:fs');
const head=fs.readFileSync('index.html','utf8').replace('<meta charset','<base href="../"><meta charset').replace('</body>','');
fs.writeFileSync('checks/alerts.html',head+
`<script>
sheet.onload=()=>{boxArt.onload=()=>{
const view=document.createElement('canvas');
view.width=900;view.height=600;
document.documentElement.style.overflow='hidden';document.body.appendChild(view);
view.style.cssText='position:fixed;inset:0;width:900px;height:600px;background:#fffbea;z-index:10';
const g=view.getContext('2d');
w=canvas.width=452;h=canvas.height=312;
k=184/600;floor=264;orbit=440;distance=1200;
let j=0;
for(const name of ['Mail','Mail','Mail','Meeting','Meeting','Alarm']){
 const t=[0.59,1.1,2.25,1.2,1.82,1.11,.4,1.74,1.21,.97,1.28,1.08,4.7,1.42,1.58,1.92,.8,1.1,3.54,.59][j];
 state=states.indexOf(name);time=t*1000;start=0;lastFrame=-1;
 render(performancePose(state,t));
 const x=(j%3)*300,y=Math.floor(j/3)*300;
 g.drawImage(canvas,0,0,452,312,x-76,y-8,452,312);
 g.fillStyle='#153535';g.font='bold 15px Segoe UI';g.fillText(name,x+14,y+287);
 j++
}
}
boxArt.src='AWESOM-O-3000-cardboard-feet.png';\n}\n</script></body>`);
