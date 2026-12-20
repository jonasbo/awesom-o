const fs=require('node:fs');
const head=fs.readFileSync('index.html','utf8').replace('<meta charset','<base href="../"><meta charset').replace('</body>','');
fs.writeFileSync('checks/poses.html',head+
`<script>
sheet.onload=()=>{boxArt.onload=()=>{
const view=document.createElement('canvas');
view.width=1250;view.height=1110;
document.body.appendChild(view);
view.style.cssText='position:fixed;inset:0;width:1250px;height:1110px;background:#fffbea;z-index:10';
const g=view.getContext('2d');
w=canvas.width=452;h=canvas.height=312;
k=184/600;floor=264;orbit=440;distance=1200;
let j=0;
for(const name of Object.keys(workshop).concat(['Debugging','Scanning'])){
 const t=[1.6,2,1.3,1.75,2.4,1.5,.4,1.74,1.21,.97,1.28,1.08,4.7,1.42,1.58,1.92,.8,1.1,3.54,.59][j];
 state=states.indexOf(name);time=t*1000;start=0;lastFrame=-1;
 render(performancePose(state,t));
 const x=(j%5)*250,y=Math.floor(j/5)*276;
 g.drawImage(canvas,0,0,452,312,x-101+(j===18?25:0),y-30,452,312);
 g.fillStyle='#153535';g.font='bold 15px Segoe UI';g.fillText(name,x+14,y+266);
 j++
}
}
boxArt.src='AWESOM-O-3000-cardboard-feet.png';\n}\n</script></body>`);
