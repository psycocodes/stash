// stash landing, "Arrow through the pile".
// The stash arrow, in 3D, is the needle. It sews one red thread down the page: through the heap of every site's
// download buttons (each row it passes becomes neat files), through the three ways in, the demo, and into the button.
import Matter from 'matter-js';
import {WebGLRenderer,Scene,PerspectiveCamera,Group,Mesh,MeshPhysicalMaterial,MeshBasicMaterial,BoxGeometry,PlaneGeometry,
 PMREMGenerator,BackSide,Color,DirectionalLight,AmbientLight,ACESFilmicToneMapping} from 'three';
import {RoundedBoxGeometry} from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';
const {Engine,Bodies,Body,Composite,Mouse,MouseConstraint,Events}=Matter;

const S=window.STASH,RM=S.RM;
const RED='#D42A1E';
const MARK=S.MARK; // [col,row,alpha]
const clamp=(v,a=0,b=1)=>v<a?a:v>b?b:v;
const ease=k=>1-Math.pow(1-k,3),back=k=>{const c=1.35;return 1+(c+1)*Math.pow(k-1,3)+c*Math.pow(k-1,2)};
const narrow=()=>innerWidth<900;

/* ---------------------------------------------------------------- the pile */
const hero=document.getElementById('hero'),pcv=document.getElementById('pile'),pctx=pcv.getContext('2d');
const SITES=[{k:'YouTube',f:['clip.mp4','match.mp4','howto.mp4','talk.mp4','live.mp4','promo.mp4']},
 {k:'X',f:['meme.mp4','photo.jpg','reply.mp4','shot.png','demo.mp4','react.gif']},
 {k:'Pinterest',f:['ref.jpg','tone.jpg','room.jpg','ink.jpg','fit.jpg','type.png']},
 {k:'Instagram',f:['trip.jpg','food.mp4','dusk.jpg','dance.mp4','story.mp4','gig.mp4']},
 {k:'Reddit',f:['clip.mp4','chart.png','cat.gif','sky.mp4','build.jpg','map.png']},
 {k:'Music',f:['free.mp3','set.m4a','hook.mp3','loop.wav','ep41.m4a','calm.mp3']}];
const LABELS=[['YouTube downloader',0],['X video saver',1],['Pinterest downloader',2],['Instagram saver',3],['Reddit video download',4],['SoundCloud downloader',5],
 ['Download',0],['Download HD',0],['Download now',1],['Free download',2],['START',3],['Get video',4],['Save video',1],['Download MP4',0],['Download MP3',5],['Convert',5],
 ['Paste link',2],['GO',3],['Save GIF',4],['Get photo',2],['Download (fast)',0],['1080p',0],['Save audio',5],['Grab it',1],['Save image',3],['Fetch',4],
 ['Download ↓',2],['Export',5],['Save reel',3],['Get clip',1],['DOWNLOAD',4],['Download (2)',0],['Save',2],['Get MP3',5],['Next →',3],['Continue',4],
 ['HD',1],['Save pin',2],['Video ↓',1],['Download all',3],['Click here',4],['Audio only',5]];
// calm, ordinary colours: the mess is in the shapes and the words, not in loud paint
const STY=[{bg:'#141414',fg:'#F1F1EE',r:99},{bg:'#FFFFFF',fg:'#141414',r:8,o:1},{bg:'#D9D8D0',fg:'#2A2A27',r:4},{bg:'#8EA389',fg:'#FFFFFF',r:99},
 {bg:'#C68A6A',fg:'#FFFFFF',r:6},{bg:'#6E7E93',fg:'#FFFFFF',r:10},{bg:'#E2CE8B',fg:'#2A2410',r:2},{bg:'#F1F1EE',fg:'#141414',r:99,o:1},
 {bg:'#3A3A36',fg:'#F1F1EE',r:3},{bg:'#CDA19E',fg:'#2B1716',r:99},{bg:'#B5B4AB',fg:'#141414',r:12},{bg:'#5D6A59',fg:'#F1F1EE',r:8}];
let PW=0,PH=0,pdpr=1,engine=null,items=[],shelf=null,pileT0=0,mc=null,simT=0;
function psize(){const r=hero.getBoundingClientRect();PW=r.width;PH=r.height;pdpr=Math.min(devicePixelRatio||1,2);pcv.width=PW*pdpr;pcv.height=PH*pdpr;pcv.style.width=PW+'px';pcv.style.height=PH+'px'}
function layout(){const nr=narrow();const ph=innerWidth<760;const pad=nr?(ph?18:28):Math.max(32,PW*.032);const per=nr||PW<1200?4:6;
 let R;if(nr){const rail=ph?22:0;const rowH=ph?54:60;R={x:pad+rail,w:PW-pad*2-rail,h:rowH*6};R.y=PH-R.h-(ph?58:64);shelf={R,labW:0,rowH,ch:ph?30:34,gap:ph?6:8,per,nr,fs:ph?10.5:11.5}}
 else{const rowH=Math.min(PH*.64/6,80);R={x:PW*.52,w:PW*.48-pad,h:rowH*6};R.y=Math.max(PH*.17,PH*.54-rowH*3);shelf={R,labW:per===6?106:96,rowH,ch:38,gap:8,per,nr,fs:11.5}}
 shelf.cw=(shelf.R.w-shelf.labW-shelf.gap*(per-1))/per;
 const seen=[0,0,0,0,0,0];items.forEach(it=>{const k=seen[it.site]++;it.k=k;it.tx=R.x+shelf.labW+k*(shelf.cw+shelf.gap)+shelf.cw/2;it.ty=R.y+it.site*shelf.rowH+(nr?shelf.rowH*.62:shelf.rowH/2)})}
function pbuild(){engine=Engine.create({gravity:{x:0,y:1.2}});items=[];layout();const nr=narrow();const per=shelf.per;const n=per*6;const wallT=200;
 const left=nr?0:shelf.R.x-40;
 Composite.add(engine.world,[Bodies.rectangle(PW/2,PH+wallT/2-2,PW*3,wallT,{isStatic:true,friction:.9}),Bodies.rectangle(left-wallT/2,PH/2,wallT,PH*4,{isStatic:true}),Bodies.rectangle(PW+wallT/2,PH/2,wallT,PH*4,{isStatic:true})]);
 const counts=[0,0,0,0,0,0];const pool=LABELS.slice();let sd=11;const r=()=>{sd=(sd*16807)%2147483647;return sd/2147483647};
 for(let i=pool.length-1;i>0;i--){const j=Math.floor(r()*(i+1));[pool[i],pool[j]]=[pool[j],pool[i]]}
 const chosen=[];for(const L of pool){if(counts[L[1]]<per){chosen.push(L);counts[L[1]]++}if(chosen.length>=n)break}
 for(let s=0;s<6;s++)while(counts[s]<per){chosen.push(['Download',s]);counts[s]++}
 const sc=innerWidth<760?.86:1;const span=PW-left-20;
 chosen.forEach(([label,site],i)=>{const st=STY[i%STY.length];const fs=Math.round((12.5+r()*8)*sc);const bold=/^[A-Z ]+$/.test(label)||r()<.4;
  pctx.font=`${bold?650:500} ${fs}px 'Mona Sans',system-ui,sans-serif`;const tw=pctx.measureText(label).width;const w=Math.ceil(tw+fs*1.7),h=Math.ceil(fs*2.35);
  const x=left+30+r()*(span-60),y=-60-r()*PH*1.2-(i%6)*24;
  const b=Bodies.rectangle(x,y,w,h,{chamfer:{radius:Math.min(st.r,h/2)},restitution:.15,friction:.6,frictionAir:.014,density:.0016,angle:(r()-.5)*1.1});
  Composite.add(engine.world,b);items.push({b,label,site,st,fs,bold,w,h,file:SITES[site].f[items.filter(x=>x.site===site).length%6],sortAt:0})});
 layout();
 Events.on(engine,'collisionStart',e=>{if(!sound.on)return;for(const p of e.pairs){const v=Math.hypot(p.bodyA.velocity.x-p.bodyB.velocity.x,p.bodyA.velocity.y-p.bodyB.velocity.y);if(v>2.2)sound.clack(Math.min(1,v/14))}});
 if(matchMedia('(pointer:fine)').matches&&!nr){const mouse=Mouse.create(pcv);mouse.pixelRatio=1;['mousewheel','DOMMouseScroll','wheel'].forEach(ev=>mouse.element.removeEventListener(ev,mouse.mousewheel));
  mc=MouseConstraint.create(engine,{mouse,constraint:{stiffness:.18,render:{visible:false}}});Composite.add(engine.world,mc)}
 rowsDone=[0,0,0,0,0,0];pileT0=performance.now();simT=0}
let rowsDone=[0,0,0,0,0,0];
function sortRow(r,now){if(rowsDone[r])return;rowsDone[r]=1;let j=0;
 items.forEach(it=>{if(it.site!==r)return;it.sx=it.b.position.x;it.sy=it.b.position.y;it.sa=it.b.angle;it.sortAt=now+j*55;j++;Composite.remove(engine.world,it.b)});
 if(sound.on)sound.chime(r);pdirty=true}
function sortAll(now){for(let r=0;r<6;r++)doRow(r,now)}
let pdirty=true;
function pdraw(now){const c=pctx;c.setTransform(pdpr,0,0,pdpr,0,0);c.clearRect(0,0,PW,PH);if(!shelf)return;
 const {R,labW,rowH,nr}=shelf;
 // shelf labels and lines appear row by row as the arrow sews them
 c.textBaseline='middle';
 for(let r=0;r<6;r++){const k=rowsDone[r]?ease(clamp((now-rowAt(r))/500)):0;if(k<=0)continue;c.globalAlpha=k;
  const y=nr?R.y+r*rowH+11:R.y+r*rowH+rowH/2;c.fillStyle='#141414';c.font=`620 ${nr?11.5:13.5}px 'Mona Sans',system-ui,sans-serif`;c.fillText(SITES[r].k+'/',nr?R.x+26:R.x,y);
  c.fillStyle='rgba(20,20,20,.12)';c.fillRect(R.x,R.y+r*rowH+rowH-1,R.w*k,1)}
 if(rowsDone[0]){c.globalAlpha=ease(clamp((now-rowAt(0))/700));c.fillStyle='#7B7B73';c.font=`500 ${nr?10:11}px 'Geist Mono',monospace`;c.textAlign='right';c.fillText('VAULT, SORTED BY SITE',R.x+R.w,R.y-(nr?14:22));c.textAlign='left'}
 c.globalAlpha=1;
 for(const it of items){let x,y,a,w=it.w,h=it.h,k=0;
  if(it.sortAt&&now>=it.sortAt-1){const lk=clamp((now-it.sortAt)/900);k=lk;const e=back(lk);x=it.sx+(it.tx-it.sx)*e;y=it.sy+(it.ty-it.sy)*e;a=it.sa*(1-ease(lk));w=it.w+(shelf.cw-it.w)*ease(lk);h=it.h+(shelf.ch-it.h)*ease(lk)}
  else{x=it.b.position.x;y=it.b.position.y;a=it.b.angle}
  const fade=k>0?1:clamp((y-56)/90);if(fade<=0)continue;c.globalAlpha=fade;
  c.save();c.translate(x,y);c.rotate(a);const e=ease(k);
  const r=Math.min(k>0?8:it.st.r,h/2);
  c.beginPath();c.roundRect(-w/2,-h/2,w,h,r);
  if(k<1){c.fillStyle=it.st.bg;c.fill();if(it.st.o){c.strokeStyle='rgba(20,20,20,.22)';c.lineWidth=1;c.stroke()}}
  if(k>0){const ga=c.globalAlpha;c.globalAlpha=ga*e;c.fillStyle='#FFFFFF';c.fill();c.strokeStyle='rgba(20,20,20,.14)';c.lineWidth=1;c.stroke();c.globalAlpha=ga}
  if(k<.02&&!RM){c.fillStyle='rgba(0,0,0,.12)';c.fillRect(-w/2+r*.6,h/2-2,w-r*1.2,2)}
  c.textAlign='center';
  if(k<1){c.globalAlpha=fade*(1-Math.min(1,k*2.2));c.fillStyle=it.st.fg;c.font=`${it.bold?650:500} ${it.fs}px 'Mona Sans',system-ui,sans-serif`;c.fillText(it.label,0,1)}
  if(k>.4){c.globalAlpha=Math.min(1,(k-.4)/.4);c.font=`500 ${shelf.fs}px 'Geist Mono',monospace`;let f=it.file;const ox=nr?7:9;
   while(c.measureText(f).width>w-ox-14&&f.length>4)f=f.slice(0,-2);if(f!==it.file)f=f.slice(0,-1)+'…';c.textAlign='left';
   c.fillStyle=RED;c.fillRect(-w/2+ox,-2.5,4,4);c.fillStyle='#141414';c.fillText(f,-w/2+ox+9,1)}
  c.restore();c.globalAlpha=1}}
const rowStamp=[0,0,0,0,0,0];function rowAt(r){return rowStamp[r]}
function doRow(r,now){if(rowsDone[r])return;rowStamp[r]=now;sortRow(r,now)}

/* ---------------------------------------------------------------- the thread */
const tb=document.getElementById('tback'),tf=document.getElementById('tfront');
const cb=tb.getContext('2d'),cf=tf.getContext('2d');
let VW=0,VH=0,dpr=1;
let pins=[],pts=null,n=0,pinIdx=[],layer=null,cumY=null,heroEnd=0,reveal=0,auto=null,rowIdx=[],endIdx=0;
let disp=null,vel=null,grab=null,springing=[],dirty=true;
function tsize(){dirty=true;VW=innerWidth;VH=innerHeight;dpr=Math.min(devicePixelRatio||1,2);for(const c of [tb,tf]){c.width=VW*dpr;c.height=VH*dpr;c.style.width=VW+'px';c.style.height=VH+'px'}}
function docRect(el){const r=el.getBoundingClientRect();return{x:r.left+scrollX,y:r.top+scrollY,w:r.width,h:r.height}}
const shown=el=>el.offsetParent!==null&&getComputedStyle(el).display!=='none';
function build(){
 const hr=docRect(hero);const nm=docRect(document.getElementById('navmark'));
 // nav is fixed, so its place in the document is its place on screen at the top
 const mark={x:nm.x-scrollX+nm.w/2,y:nm.y-scrollY+nm.h*.18};
 const Q=[];const kinds=[];const push=(x,y,k='')=>{Q.push({x,y});kinds.push(k)};
 const {R,labW,rowH,cw,nr}=shelf;const ox=hr.x,oy=hr.y;const ph=innerWidth<760;
 const gx=R.x+labW+(nr?10:14);
 push(mark.x-1,mark.y,'start');
 if(nr){push(ph?11:16,mark.y+70);push(ph?11:16,oy+R.y-150);push(gx,oy+R.y-44)}
 else{push(mark.x+120,mark.y+44);push(ox+R.x-70,oy+Math.max(84,R.y-120));push(ox+gx,oy+R.y-rowH*.62)}
 const rowsAt=[];
 for(let r=0;r<6;r++){const top=oy+R.y+r*rowH;const cy=nr?top+rowH*.62:top+rowH/2;rowsAt.push(Q.length);push(ox+gx,cy,'under')}
 const heroLast=Q.length;push(ox+gx,oy+R.y+6*rowH+(nr?26:34));
 // the rest of the page: pins and turning points placed in the markup
 const els=[...document.querySelectorAll('[data-pin]')].filter(el=>shown(el)&&(el.dataset.only==='dk'?!ph:el.dataset.only==='ph'?ph:true));pins=els.map(el=>{const r=docRect(el);const at=(el.dataset.at||'.5,.5').split(',').map(Number);return{el,r,kind:el.dataset.pin,x:r.x+r.w*at[0],y:r.y+r.h*at[1]}});
 const pinQ=[];pins.forEach(p=>{pinQ.push(Q.length);push(p.x,p.y,p.kind)});
 // sample a smooth curve: centripetal Catmull-Rom, which does not overshoot on sharp turns
 const P=[];const qAt=new Int32Array(Q.length);const step=3;const at=i=>Q[Math.max(0,Math.min(Q.length-1,i))];
 for(let i=0;i<Q.length-1;i++){let p0=at(i-1),p1=at(i),p2=at(i+1),p3=at(i+2);qAt[i]=P.length/2;
  if(i===0)p0={x:2*p1.x-p2.x,y:2*p1.y-p2.y};if(i>=Q.length-2)p3={x:2*p2.x-p1.x,y:2*p2.y-p1.y};
  const td=(a,b)=>Math.max(1e-3,Math.pow(Math.hypot(b.x-a.x,b.y-a.y),.5));const t0=0,t1=td(p0,p1),t2=t1+td(p1,p2),t3=t2+td(p2,p3);
  const L=Math.hypot(p2.x-p1.x,p2.y-p1.y);const m=Math.max(2,Math.ceil(L/step));
  for(let j=0;j<m;j++){const t=t1+(t2-t1)*j/m;const lerp=(a,b,ta,tb)=>{const k=(t-ta)/(tb-ta);return{x:a.x+(b.x-a.x)*k,y:a.y+(b.y-a.y)*k}};
   const A1=lerp(p0,p1,t0,t1),A2=lerp(p1,p2,t1,t2),A3=lerp(p2,p3,t2,t3),B1=lerp(A1,A2,t0,t2),B2=lerp(A2,A3,t1,t3),C=lerp(B1,B2,t1,t2);P.push(C.x,C.y)}}
 qAt[Q.length-1]=P.length/2;P.push(Q[Q.length-1].x,Q[Q.length-1].y);
 pts=new Float32Array(P);n=pts.length/2;
 rowIdx=rowsAt.map(q=>qAt[q]);heroEnd=qAt[heroLast];pinIdx=pinQ.map(q=>qAt[q]);endIdx=n-1;
 // under the page by default; over it inside each hole, so it shows where it comes through
 layer=new Uint8Array(n).fill(1);const inR=(i,r)=>{const x=pts[i*2],y=pts[i*2+1];return x>r.x+.5&&x<r.x+r.w-.5&&y>r.y+.5&&y<r.y+r.h-.5};
 pins.forEach((p,k)=>{if(p.kind!=='hole'&&p.kind!=='end')return;const i0=pinIdx[k];for(let i=i0;i>=0&&inR(i,p.r);i--)layer[i]=0;for(let i=i0;i<n&&inR(i,p.r);i++)layer[i]=0});
 cumY=new Float32Array(n);let my=-1e9;for(let i=0;i<n;i++){my=Math.max(my,pts[i*2+1]);cumY[i]=my}
 disp=new Float32Array(n*2);vel=new Float32Array(n*2);springing=[];dirty=true;
 if(RM){reveal=n-1}else if(auto&&auto.finished)reveal=Math.max(reveal,heroEnd)}

// the opening: the arrow lifts off the logo and sews the heap, row by row
function startAuto(){const ends=[...rowIdx,heroEnd];const segs=[];let a=0;
 ends.forEach((b,i)=>{segs.push({a,b,dur:i===0?Math.min(1800,760+(b-a)*2):Math.min(540,240+(b-a)*3),sew:i<6?i:-1});a=b});
 auto={segs,t0:1e15,finished:false,started:false}}
function autoTick(now){let t=now-auto.t0;if(t<0){reveal=0;return}
 for(const s of auto.segs){if(t<s.dur){const k=t/s.dur;const e=k<.5?4*k*k*k:1-Math.pow(-2*k+2,3)/2;reveal=s.a+(s.b-s.a)*e;return}t-=s.dur;
  if(!s.done){s.done=1;if(s.sew>=0)doRow(s.sew,now);sound.tick()}
  const pause=s.sew>=0?90:0;if(t<pause){reveal=s.b;return}t-=pause}
 auto.finished=true;reveal=heroEnd}

// pull the thread and let it go
function nearest(x,y){let best=-1,bd=22*22;const lim=Math.floor(reveal);for(let i=0;i<=lim;i++){const dx=pts[i*2]+disp[i*2]-x,dy=pts[i*2+1]+disp[i*2+1]-y;const d=dx*dx+dy*dy;if(d<bd){bd=d;best=i}}return best}
function spanFor(g){let a=0,b=Math.floor(reveal);const stops=[0,...rowIdx,heroEnd,...pinIdx.filter((_,k)=>pins[k].kind!=='via')];for(const i of stops){if(i<=g-2)a=Math.max(a,i);if(i>=g+2&&i<b)b=i}return[a,b]}
function pull(px,py){const {g,a,b}=grab;let dx=px-pts[g*2],dy=py-pts[g*2+1];const m=Math.hypot(dx,dy),lim=140;if(m>lim){dx*=lim/m;dy*=lim/m}
 for(let i=a;i<=b;i++){let w=i<g?(i-a)/Math.max(1,g-a):(b-i)/Math.max(1,b-g);w=w*w*(3-2*w);disp[i*2]=dx*w;disp[i*2+1]=dy*w;vel[i*2]=vel[i*2+1]=0}}
function release(){if(!grab)return;const {a,b,g}=grab;springing.push([a,b]);sound.pluck(Math.min(1,Math.hypot(disp[g*2],disp[g*2+1])/110),Math.max(98,Math.min(520,52000/Math.max(60,(b-a)*3))));grab=null;document.documentElement.classList.remove('pulling')}
function down(x,y){if(RM||!pts)return false;const g=nearest(x+scrollX,y+scrollY);if(g<0)return false;const [a,b]=spanFor(g);if(b-a<6)return false;grab={g,a,b};document.documentElement.classList.add('pulling');pull(x+scrollX,y+scrollY);return true}
addEventListener('pointerdown',e=>{if(e.pointerType==='touch')return;if(e.target.closest('a,button,input,summary,label,.demo'))return;if(down(e.clientX,e.clientY)){e.preventDefault();e.stopPropagation()}},true);
addEventListener('pointermove',e=>{if(e.pointerType==='touch')return;if(grab){pull(e.clientX+scrollX,e.clientY+scrollY);return}
 if(pts&&!RM)document.documentElement.classList.toggle('near',nearest(e.clientX+scrollX,e.clientY+scrollY)>=0)});
addEventListener('pointerup',release);addEventListener('pointercancel',release);
function springs(dt){const k=210,c=5.2;springing=springing.filter(([a,b])=>{let en=0;for(let i=a;i<=b;i++)for(let j=0;j<2;j++){const q=i*2+j;vel[q]+=(-k*disp[q]-c*vel[q])*dt;disp[q]+=vel[q]*dt;en+=Math.abs(disp[q])+Math.abs(vel[q])*.05}
 if(en/(b-a+1)<.02){for(let i=a;i<=b;i++){disp[i*2]=disp[i*2+1]=vel[i*2]=vel[i*2+1]=0}return false}return true})}

function stroke(ctx,run,ox,oy){ctx.beginPath();ctx.moveTo(run[0]-ox,run[1]-oy);for(let i=2;i<run.length;i+=2)ctx.lineTo(run[i]-ox,run[i+1]-oy)}
function drawRuns(ctx,runs,ox,oy){ctx.lineCap='round';ctx.lineJoin='round';
 ctx.strokeStyle='rgba(30,20,15,.14)';ctx.lineWidth=2.2;for(const r of runs){stroke(ctx,r,ox-1.2,oy-2);ctx.stroke()}
 ctx.strokeStyle=RED;ctx.lineWidth=2;for(const r of runs){stroke(ctx,r,ox,oy);ctx.stroke()}
 ctx.strokeStyle='rgba(255,175,155,.5)';ctx.lineWidth=.8;ctx.setLineDash([1.6,3.2]);for(const r of runs){stroke(ctx,r,ox+.35,oy+.35);ctx.stroke()}ctx.setLineDash([])}
let head={x:0,y:0,dx:0,dy:1};
function tdraw(){const ox=scrollX,oy=scrollY;for(const c of [cb,cf]){c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,VW,VH)}
 if(!pts)return;const lim=Math.min(n-1,reveal);const li=Math.floor(lim);const runsB=[],runsF=[];let cur=null,curL=-1;const y0=oy-120,y1=oy+VH+120;
 for(let i=0;i<=li+1&&i<n;i++){let x=pts[i*2]+disp[i*2],y=pts[i*2+1]+disp[i*2+1];
  if(i===li+1){const f=lim-li;x=pts[li*2]+disp[li*2]+(x-pts[li*2]-disp[li*2])*f;y=pts[li*2+1]+disp[li*2+1]+(y-pts[li*2+1]-disp[li*2+1])*f}
  if(y<y0||y>y1){cur=null;continue}const L=layer[Math.min(i,n-1)];
  if(!cur||L!==curL){const nr=cur?[cur[cur.length-2],cur[cur.length-1]]:[];cur=nr;(L?runsB:runsF).push(cur);curL=L}cur.push(x,y)}
 drawRuns(cb,runsB.filter(r=>r.length>=4),ox,oy);drawRuns(cf,runsF.filter(r=>r.length>=4),ox,oy);
 const f=lim-li,nx=Math.min(n-1,li+1);head.x=pts[li*2]+(pts[nx*2]-pts[li*2])*f+disp[li*2];head.y=pts[li*2+1]+(pts[nx*2+1]-pts[li*2+1])*f+disp[li*2+1];
 // direction of travel, from a little way back so the arrow turns smoothly
 const j=Math.max(0,li-9);let tx=head.x-pts[j*2],ty=head.y-pts[j*2+1];const m=Math.hypot(tx,ty);if(m>.5){head.dx=tx/m;head.dy=ty/m}
 if(!gl)draw2DArrow()}

/* ---------------------------------------------------------------- the arrow, in 3D */
const acv=document.getElementById('arrow');let gl=null;const AS=220;
function initGL(){if(!S.webgl())return null;try{
 const renderer=new WebGLRenderer({canvas:acv,antialias:true,alpha:true,powerPreference:'low-power'});renderer.setPixelRatio(Math.min(devicePixelRatio||1,2));renderer.setSize(AS,AS,false);
 renderer.setClearColor(0,0);renderer.toneMapping=ACESFilmicToneMapping;renderer.toneMappingExposure=1.0;
 const scene=new Scene();const pm=new PMREMGenerator(renderer);
 {const st=new Scene();st.add(new Mesh(new BoxGeometry(30,30,30),new MeshBasicMaterial({color:0x3a3935,side:BackSide})));
  const box=(w,h,x,y,z,ry,rx,k)=>{const m=new Mesh(new PlaneGeometry(w,h),new MeshBasicMaterial({color:new Color(k,k,k*.98),side:2}));m.position.set(x,y,z);m.rotation.set(rx,ry,0);st.add(m)};
  box(12,5,-6,9,6,.6,-1.0,9);box(22,2.6,0,4.6,15,Math.PI,.15,4);box(1.4,14,10,1,3,-1.3,0,7);box(16,1.2,0,-2,12,0,.2,3);box(2,10,-11,0,4,1.2,0,5);
  scene.environment=pm.fromScene(st,.02).texture}
 const key=new DirectionalLight(0xffffff,.9);key.position.set(-3,5,6);scene.add(key);scene.add(new AmbientLight(0xffffff,.35));
 const cam=new PerspectiveCamera(20,1,1,200);cam.position.set(0,0,60);
 const geo=new RoundedBoxGeometry(.88,.88,.88,4,.16);
 const body=new MeshPhysicalMaterial({color:0x141414,roughness:.3,metalness:0,clearcoat:1,clearcoatRoughness:.06,envMapIntensity:1.25});
 const tip=new MeshPhysicalMaterial({color:0x66665f,roughness:.34,metalness:0,clearcoat:1,clearcoatRoughness:.1,envMapIntensity:1.1});
 const outer=new Group(),inner=new Group();outer.add(inner);scene.add(outer);
 // the tail cube is where the thread is tied, so it sits at the group's origin
 MARK.forEach(([c,r,a])=>{const m=new Mesh(geo,a<1?tip:body);m.position.set(c-2,-r,0);inner.add(m)});
 return{renderer,scene,cam,outer,inner}}catch(e){return null}}
// how big one square is on screen
const cell=()=>innerWidth<760?8.5:innerWidth<1200?11:13;
let arrowState={x:0,y:0,rz:0,s:1,vis:0,dock:0};
function placeArrow(now){if(!pts)return;const ctaSlot=document.querySelector('.cta .slot');
 // docking: in the last stretch the arrow settles into the button as its icon
 const dockK=RM?1:clamp((reveal-(endIdx-45))/45);const sr=ctaSlot.getBoundingClientRect();
 const c=cell();let ang=Math.atan2(head.dy,head.dx)-Math.PI/2; // arrow points along the travel direction
 // the lift: at the very start it grows out of the logo in the nav
 const lift=auto&&!auto.finished?clamp(reveal/110):1;const sc0=4.1/c;
 let s=sc0+(1-sc0)*ease(lift);s*=(1-dockK)+dockK*(sr.height/(6*c))*.92;
 let x=head.x-scrollX,y=head.y-scrollY;
 {const half=2.7*c*s,room=Math.min(x,VW-x)-3;if(room<half)s*=Math.max(.5,room/half)}
 const dockX=sr.left+sr.width/2,dockY=sr.top+sr.height/2;
 // centre of the arrow sits 2.5 squares ahead of the tail
 const cx=x+head.dx*2.5*c*s,cy=y+head.dy*2.5*c*s;
 const fx=cx+(dockX-cx)*ease(dockK),fy=cy+(dockY-cy)*ease(dockK);ang=ang*(1-ease(dockK));
 arrowState={x:fx,y:fy,rz:ang,s,dock:dockK};
 const onScreen=fy>-80&&fy<VH+80;const vis=onScreen&&(RM?0:1)*(dockK>.985?0:1);
 document.getElementById('cta').classList.toggle('docked',dockK>.98||RM);
 if(gl){acv.style.opacity=vis?1:0;if(!vis)return;
  acv.style.transform=`translate3d(${fx-AS/2}px,${fy-AS/2}px,0)`;
  const unit=AS/(2*60*Math.tan(10*Math.PI/180));// px per world unit at z=0
  gl.outer.scale.setScalar(c*s/unit);gl.outer.rotation.set(0,0,-ang);
  // the arrow's own turn, so it reads as an object and not a sticker
  const spin=RM?0:Math.sin(now/900)*.42*(1-dockK)+Math.sin(now/1700)*.12;gl.inner.rotation.set(.18*(1-dockK)+Math.sin(now/1300)*.06,spin,0);
  gl.inner.position.set(0,2.5,0);gl.outer.position.set(0,0,0);
  gl.renderer.render(gl.scene,gl.cam)}}
function draw2DArrow(){const {x,y,rz,s,dock}=arrowState;if(dock>.98)return;const c=cell()*s;cf.save();cf.translate(x,y);cf.rotate(rz);
 MARK.forEach(([cc,r,a])=>{cf.globalAlpha=a<1?.55:1;cf.fillStyle='#141414';cf.beginPath();cf.roundRect((cc-2.5)*c+.6,(r-3)*c+.6,c-1.2,c-1.2,c*.16);cf.fill()});cf.restore();cf.globalAlpha=1}

/* ---------------------------------------------------------------- the loop */
let last=0,run=true,lsx=-1,lsy=-1,lrev=-1;
function frame(now){requestAnimationFrame(frame);if(!run)return;const dt=Math.min(.033,(now-last)/1000||.016);last=now;
 // the heap
 const heroVis=scrollY<hero.offsetHeight+50;
 if(heroVis&&engine&&!RM){if(items.some(it=>!it.sortAt)){Engine.update(engine,dt*1000);simT+=dt}pdraw(now)}
 if(auto&&!auto.started&&simT>(narrow()?1.1:1.6)){auto.started=true;auto.t0=now+150}
 if(pts&&!RM){if(auto&&!auto.finished)autoTick(now);
  else{const th=scrollY+VH*(narrow()?.62:.6);let lo=0,hi=n-1,ans=0;while(lo<=hi){const m=(lo+hi)>>1;if(cumY[m]<th){ans=m;lo=m+1}else hi=m-1}
   const target=Math.max(heroEnd,ans);const d=target-reveal;if(Math.abs(d)>.05)reveal+=d*Math.min(1,dt*6)+Math.sign(d)*Math.min(Math.abs(d),dt*40)}
  // every row the arrow has passed is sorted
  rowIdx.forEach((ri,r)=>{if(reveal>=ri-1)doRow(r,now)})}
 if(springing.length)springs(dt);
 if(dirty||grab||springing.length||scrollX!==lsx||scrollY!==lsy||Math.abs(reveal-lrev)>.01){tdraw();lsx=scrollX;lsy=scrollY;lrev=reveal;dirty=false}
 placeArrow(now)}
document.addEventListener('visibilitychange',()=>{run=!document.hidden;last=performance.now()});

/* ---------------------------------------------------------------- sound: off until asked for */
const sound={on:false,ac:null,last:0,
 init(){if(this.ac)return true;const AC=window.AudioContext||window.webkitAudioContext;if(!AC)return false;this.ac=new AC();const b=this.ac.createBuffer(1,this.ac.sampleRate*.05,this.ac.sampleRate);const d=b.getChannelData(0);for(let i=0;i<d.length;i++)d[i]=(Math.random()*2-1)*Math.pow(1-i/d.length,3);this.nb=b;return true},
 clack(v){if(!this.on)return;const t=this.ac.currentTime;if(t-this.last<.03)return;this.last=t;const s=this.ac.createBufferSource();s.buffer=this.nb;const f=this.ac.createBiquadFilter();f.type='bandpass';f.frequency.value=900+Math.random()*1500;f.Q.value=2.5;const g=this.ac.createGain();g.gain.value=.08+.35*v;s.connect(f).connect(g).connect(this.ac.destination);s.start()},
 tick(){if(!this.on)return;const ac=this.ac,o=ac.createOscillator(),g=ac.createGain(),t=ac.currentTime;o.frequency.value=1800;g.gain.setValueAtTime(.04,t);g.gain.exponentialRampToValueAtTime(.0001,t+.05);o.connect(g).connect(ac.destination);o.start(t);o.stop(t+.06)},
 chime(r){if(!this.on)return;const ac=this.ac,t=ac.currentTime,f=[523,587,659,784,880,1047][r];const o=ac.createOscillator(),g=ac.createGain();o.type='sine';o.frequency.value=f;g.gain.setValueAtTime(0,t);g.gain.linearRampToValueAtTime(.06,t+.01);g.gain.exponentialRampToValueAtTime(.0001,t+.5);o.connect(g).connect(ac.destination);o.start(t);o.stop(t+.55)},
 pluck(v,f){if(!this.on||v<.04)return;const ac=this.ac,sr=ac.sampleRate,len=Math.floor(sr*1.6),b=ac.createBuffer(1,len,sr),d=b.getChannelData(0);const N=Math.round(sr/f);const buf=new Float32Array(N);for(let i=0;i<N;i++)buf[i]=Math.random()*2-1;
  let p=0;for(let i=0;i<len;i++){const nx=(p+1)%N;const s=(buf[p]+buf[nx])*.4985;d[i]=buf[p];buf[p]=s;p=nx}
  const s=ac.createBufferSource();s.buffer=b;const g=ac.createGain();g.gain.value=.2*(.35+v);const lp=ac.createBiquadFilter();lp.type='lowpass';lp.frequency.value=3200;s.connect(lp).connect(g).connect(ac.destination);s.start()}};
const sb=document.getElementById('sound');
sb.addEventListener('click',()=>{if(!sound.on&&!sound.init())return;sound.on=!sound.on;if(sound.ac.state==='suspended')sound.ac.resume();sb.setAttribute('aria-pressed',sound.on);sb.querySelector('span').textContent=sound.on?'Sound on':'Sound off';if(sound.on)sound.pluck(.6,196)});

/* ---------------------------------------------------------------- hold to stash (a demo) */
(()=>{const btn=document.getElementById('hold'),fill=btn.querySelector('.fill'),hl=document.getElementById('hl'),note=document.getElementById('hnote');
 const inp=document.getElementById('link'),rsite=document.getElementById('rsite'),rkind=document.getElementById('rkind'),rdest=document.getElementById('rdest'),rbar=document.getElementById('rbar'),rpct=document.getElementById('rpct');
 const NB=narrow()?14:20;for(let i=0;i<NB;i++)fill.appendChild(document.createElement('i'));const blocks=[...fill.children];
 const RULES=[[/(^|\.)music\.youtube\.com$/,'YouTube/Podcasts','audio'],[/(^|\.)(youtube\.com|youtu\.be)$/,'YouTube','video'],[/(^|\.)(x\.com|twitter\.com)$/,'X','video or photo'],
  [/(^|\.)(pinterest\.[a-z.]+|pin\.it)$/,'Pinterest','photo'],[/(^|\.)(instagram\.com|instagr\.am)$/,'Instagram','photo or video'],[/(^|\.)(reddit\.com|redd\.it)$/,'Reddit','video or photo'],
  [/(^|\.)(soundcloud\.com|bandcamp\.com|mixcloud\.com)$/,'Music','audio'],[/(^|\.)(tiktok\.com)$/,'TikTok','video'],[/(^|\.)(vimeo\.com)$/,'Vimeo','video']];
 let dest='YouTube',p=0,holding=false,done=false,lastT=0,raf=0;
 function guess(){let v=inp.value.trim();if(!/^https?:\/\//i.test(v))v='https://'+v;let h='';try{h=new URL(v).hostname.replace(/^www\./,'').toLowerCase()}catch(e){}
  if(!h||!h.includes('.')){rsite.textContent='…';rkind.textContent='…';rdest.textContent='Vault/';dest='';return}
  const m=RULES.find(r=>r[0].test(h));const name=m?m[1]:(h.split('.').slice(-2,-1)[0]||h).replace(/^./,c=>c.toUpperCase());dest=name;rsite.textContent=h;rkind.textContent=m?m[2]:'what the site gives';rdest.textContent='Vault/'+name+'/';reset()}
 function bar(k){const N=18,f=k*N,full=Math.floor(f),part=f-full;let s='█'.repeat(full);if(full<N){s+=part>.66?'▓':part>.33?'▒':part>0?'░':'·';s+='·'.repeat(N-full-1)}return '▕'+s+'▏'}
 function paint(){const on=Math.floor(p*NB+.001);blocks.forEach((b,i)=>b.classList.toggle('on',i<on));rbar.textContent=bar(p);rpct.textContent=Math.round(p*100)+'%'}
 function reset(){done=false;p=0;btn.classList.remove('done');hl.textContent='Hold to stash';note.textContent='Press and hold, or hold Space. A demo: nothing is saved.';paint()}
 function tick(now){const dt=Math.min(.05,(now-lastT)/1000);lastT=now;
  if(!done){p=clamp(p+(holding?dt/1.5:-dt*1.4));if(p>=1){done=true;holding=false;btn.classList.add('done');hl.textContent='Filed in Vault/'+dest+'/';note.textContent='That is where stash would put it. Press again to start over.';if(sound.on)sound.chime(5)}
   else if(p>0)hl.textContent='Stashing '+Math.round(p*100)+'%';else hl.textContent='Hold to stash'}
  paint();if(holding||(p>0&&!done))raf=requestAnimationFrame(tick);else raf=0}
 const go=()=>{if(!raf){lastT=performance.now();raf=requestAnimationFrame(tick)}};
 const start=e=>{if(!dest)return;if(done){reset();return}holding=true;if(RM){p=1;tick(performance.now());return}go();if(e&&e.pointerId!=null)btn.setPointerCapture(e.pointerId)};
 const stop=()=>{if(holding&&p<.12&&!done)note.textContent='Keep holding until it fills.';holding=false;go()};
 btn.addEventListener('pointerdown',e=>{e.preventDefault();start(e)});btn.addEventListener('pointerup',stop);btn.addEventListener('pointercancel',stop);btn.addEventListener('lostpointercapture',stop);
 btn.addEventListener('keydown',e=>{if((e.key===' '||e.key==='Enter')){e.preventDefault();if(!e.repeat)start()}});btn.addEventListener('keyup',e=>{if(e.key===' '||e.key==='Enter')stop()});
 btn.addEventListener('click',e=>e.preventDefault());
 inp.addEventListener('input',guess);document.querySelectorAll('[data-eg]').forEach(b=>b.addEventListener('click',()=>{inp.value=b.dataset.eg;guess()}));guess()})();

/* ---------------------------------------------------------------- halftone pictures for the posts */
(()=>{const ths=[...document.querySelectorAll('.post .th')];
 // each picture is a darkness field over the tile, 0 (paper) to 1 (ink)
 const disc=(x,y,cx,cy,r)=>Math.hypot(x-cx,y-cy)<r;
 const F=[
  (u,v)=>{let k=.12+.1*v;if(disc(u,v,.5,.36,.11))k=.92;if(u>.36&&u<.64&&v>.47&&v<1&&Math.abs(u-.5)<.14+.25*(v-.47))k=.9;return k}, // a person against a plain backdrop
  (u,v)=>{let k=.1;const d=Math.hypot((u-.5)*1.2,v-.58);if(d<.3)k=.85-d*.6;const ear=(a,b,c)=>v<.42&&v>.14&&Math.abs(u-a)<(v-.14)*b;if(ear(.34,.45)||ear(.66,.45))k=.8;if(disc(u,v,.41,.54,.035)||disc(u,v,.59,.54,.035))k=.05;return k}, // a cat
  (u,v)=>{let k=.08+.22*(1-v);if(disc(u,v,.72,.3,.1))k=.02;const m=.62-.25*Math.abs(Math.sin(u*5.5+.4))-.05*Math.sin(u*17);if(v>m)k=.55+.35*v;return k}, // hills and a sun
  (u,v)=>.2,
  (u,v)=>{let k=.06;const i=Math.floor(u*16),c=(i+.5)/16;const h=.08+.36*Math.abs(Math.sin(i*1.7)*Math.cos(i*.6));if(Math.abs(u-c)<.018&&Math.abs(v-.52)<h)k=.9;return k}]; // a song's waveform
 function draw(){ths.forEach((th,i)=>{if(i===3)return;let cv=th.querySelector('canvas');if(!cv){cv=document.createElement('canvas');cv.setAttribute('aria-hidden','true');th.prepend(cv);th.classList.add('drawn')}
  const r=th.getBoundingClientRect(),d=Math.min(devicePixelRatio||1,2);cv.width=r.width*d;cv.height=r.height*d;const c=cv.getContext('2d');c.scale(d,d);
  const step=r.width<90?4:5.2;c.fillStyle='#141414';
  for(let y=step/2;y<r.height;y+=step)for(let x=step/2+((y/step|0)%2)*step/2;x<r.width;x+=step){const k=F[i](x/r.width,y/r.height);const rad=step*.56*Math.sqrt(Math.max(0,Math.min(1,k)));if(rad<.3)continue;c.beginPath();c.arc(x,y,rad,0,6.283);c.fill()}})}
 draw();let t;addEventListener('resize',()=>{clearTimeout(t);t=setTimeout(draw,200)})})();

/* ---------------------------------------------------------------- one post goes */
(()=>{const lost=document.getElementById('lost');if(!lost)return;if(RM){lost.classList.add('lost');return}
 const io=new IntersectionObserver(es=>{if(es[0].isIntersecting){io.disconnect();setTimeout(()=>lost.classList.add('lost'),1400)}},{threshold:.6});io.observe(lost)})();

/* ---------------------------------------------------------------- the footer: the mark, in type */
(()=>{const cv=document.getElementById('ascii'),c=cv.getContext('2d');const CH=' .·:-=+*#%@';let W=0,H=0,d=1,on=false,cols=0,rows=0,cw=0,chh=0,cache=null;
 function size(){const r=cv.getBoundingClientRect();W=r.width;H=r.height;d=Math.min(devicePixelRatio||1,2);cv.width=W*d;cv.height=H*d;cw=innerWidth<760?6.6:8.4;chh=cw*1.6;cols=Math.ceil(W/cw);rows=Math.ceil(H/chh);cache=null}
 // distance, in squares, from a point on the footer to the nearest square of the mark
 function field(px,py){const sq=Math.min(H*.8/6,W*.8/5);const ox=W/2-2.5*sq,oy=H/2-3*sq;const ux=(px-ox)/sq,uy=(py-oy)/sq;let best=9;
  for(const [cc,r] of MARK){const qx=Math.abs(ux-(cc+.5))-.42,qy=Math.abs(uy-(r+.5))-.42;const dd=qx<=0&&qy<=0?Math.max(qx,qy):Math.hypot(Math.max(qx,0),Math.max(qy,0));best=Math.min(best,dd)}return best}
 function draw(t){c.setTransform(d,0,0,d,0,0);c.clearRect(0,0,W,H);c.font=`400 ${cw*1.25}px 'Geist Mono',monospace`;c.textBaseline='middle';c.textAlign='center';
  if(!cache){cache=new Float32Array(cols*rows);for(let y=0;y<rows;y++)for(let x=0;x<cols;x++)cache[y*cols+x]=field((x+.5)*cw,(y+.5)*chh)}
  for(let y=0;y<rows;y++)for(let x=0;x<cols;x++){const f=cache[y*cols+x];
   const wave=.5+.5*Math.sin(x*.16-y*.28+t*1.3)*Math.sin(x*.045+y*.02+t*.5);
   let v;if(f<=0)v=.82+.18*wave;else v=Math.exp(-f*3.2)*.62+wave*.07*Math.exp(-f*.25);
   const k=Math.min(CH.length-1,Math.round(v*(CH.length-1)));if(k<=0)continue;
   c.fillStyle=`rgba(237,237,232,${f<=0?.95:.22+v*.7})`;c.fillText(CH[k],(x+.5)*cw,(y+.5)*chh)}}
 let raf=0;const loop=now=>{if(!on){raf=0;return}draw(now/1000);raf=requestAnimationFrame(loop)};
 size();draw(0);addEventListener('resize',()=>{size();draw(performance.now()/1000)});
 if(!RM)S.whenVisible(cv,()=>{on=true;if(!raf)raf=requestAnimationFrame(loop)},()=>{on=false})})();

/* ---------------------------------------------------------------- start */
function relayout(){tsize();psize();const keep=rowsDone.slice();layout();rowsDone=keep;build();if(gl)gl.renderer.setSize(AS,AS,false)}
let rt;addEventListener('resize',()=>{clearTimeout(rt);rt=setTimeout(()=>{const w=PW;relayout();if(Math.abs(w-PW)>60&&!RM){/* new width: drop a new heap */pbuild();layout();rowsDone=[0,0,0,0,0,0];build()}},160)});
pcv.addEventListener('click',()=>{if(matchMedia('(pointer:fine)').matches)return;items.forEach(it=>{if(!it.sortAt)Body.applyForce(it.b,it.b.position,{x:(Math.random()-.5)*.02*it.b.mass,y:-.05*it.b.mass})})});
Promise.all([document.fonts.load("640 20px 'Mona Sans'"),document.fonts.load("500 12px 'Geist Mono'"),document.fonts.ready]).catch(()=>{}).then(()=>{
 tsize();psize();pbuild();
 gl=initGL();if(!gl)document.documentElement.classList.add('nogl');
 build();
 if(RM){sortAll(-1e6);items.forEach(it=>{it.sx=it.tx;it.sy=it.ty;it.sa=0});rowStamp.fill(-1e6);rowsDone=[1,1,1,1,1,1];reveal=n-1;pdraw(performance.now());tdraw();placeArrow(0);
  addEventListener('resize',()=>{setTimeout(()=>{pdraw(performance.now());tdraw();placeArrow(0)},250)});addEventListener('scroll',()=>tdraw(),{passive:true});return}
 startAuto();last=performance.now();requestAnimationFrame(frame);
 setTimeout(()=>{const keep=reveal;build();reveal=Math.min(keep,n-1)},900);
 if('ResizeObserver'in window){let h=0;new ResizeObserver(()=>{const nh=document.body.scrollHeight;if(h&&Math.abs(nh-h)>4){clearTimeout(rt);rt=setTimeout(()=>{const keep=reveal;build();reveal=Math.min(keep,n-1)},120)}h=nh}).observe(document.body)}
});
