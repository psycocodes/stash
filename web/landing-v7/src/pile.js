// stash landing, last page ("The pile"): every site's download button falls into a heap on the page.
// Then stash sorts the heap: each button turns into the file it was meant to get, filed on a shelf by site.
import Matter from 'matter-js';
const {Engine,Bodies,Body,Composite,Mouse,MouseConstraint,Events}=Matter;
const S=window.STASH,RM=S.RM;
const hero=document.getElementById('hero'),cv=document.getElementById('pile'),ctx=cv.getContext('2d');
const again=document.getElementById('again'),snd=document.getElementById('sound');
const phone=()=>innerWidth<760;

const SITES=[{k:'YouTube',f:['clip.mp4','match.mp4','howto.mp4','talk.mp4','live.mp4','promo.mp4','broll.mp4']},
 {k:'X',f:['meme.mp4','photo.jpg','reply.mp4','shot.png','demo.mp4','react.gif','poll.jpg']},
 {k:'Pinterest',f:['ref.jpg','tone.jpg','room.jpg','ink.jpg','fit.jpg','art.jpg','type.png']},
 {k:'Instagram',f:['trip.jpg','food.mp4','dusk.jpg','dance.mp4','story.mp4','slide.jpg','gig.mp4']},
 {k:'Reddit',f:['clip.mp4','chart.png','cat.gif','sky.mp4','build.jpg','fail.mp4','map.png']},
 {k:'Music',f:['free.mp3','set.m4a','hook.mp3','loop.wav','ep41.m4a','beat.mp3','calm.mp3']}];
const LABELS=[['YouTube downloader',0],['X video saver',1],['Pinterest downloader',2],['Instagram saver',3],['Reddit video download',4],['SoundCloud downloader',5],
 ['Download',0],['Download HD',0],['Download now',1],['Free download',2],['START',3],['Get video',4],['Save video',1],['Download MP4',0],['Download MP3',5],['Convert',5],
 ['Paste link',2],['GO',3],['Save GIF',4],['Get photo',2],['Download (fast)',0],['1080p',0],['Save audio',5],['Grab it',1],['Save image',3],['Fetch',4],
 ['Download ↓',2],['Export',5],['Save reel',3],['Get clip',1],['DOWNLOAD',4],['Download (2)',0],['Save',2],['Get MP3',5],['Next →',3],['Continue',4],
 ['HD',1],['Save pin',2],['Video ↓',1],['Download all',3],['Click here',4],['Audio only',5]];
const STY=[{bg:'#18a957',fg:'#fff',r:99},{bg:'#e5383b',fg:'#fff',r:6},{bg:'#ff9f1c',fg:'#1b1b1b',r:4},{bg:'#0b0b0b',fg:'#fff',r:10},{bg:'#ffffff',fg:'#111',r:99},
 {bg:'#ffd60a',fg:'#111',r:2},{bg:'#9b5de5',fg:'#fff',r:8},{bg:'#00bbf9',fg:'#062a3a',r:99},{bg:'#dcdcdc',fg:'#2b2b2b',r:3},{bg:'#f15bb5',fg:'#fff',r:99},{bg:'#2ec4b6',fg:'#05201d',r:12},{bg:'#ff595e',fg:'#fff',r:99}];

let W=0,H=0,dpr=1,engine,items=[],phase='idle',t0=0,sortT0=0,mc=null;
const hex=h=>[parseInt(h.slice(1,3),16),parseInt(h.slice(3,5),16),parseInt(h.slice(5,7),16)];
const mix=(a,b,k)=>`rgb(${a.map((v,i)=>Math.round(v+(b[i]-v)*k)).join(',')})`;
const ease=k=>1-Math.pow(1-k,3), back=k=>{const c=1.4;return 1+(c+1)*Math.pow(k-1,3)+c*Math.pow(k-1,2)};

function size(){const r=hero.getBoundingClientRect();W=r.width;H=r.height;dpr=Math.min(devicePixelRatio,2);cv.width=W*dpr;cv.height=H*dpr;cv.style.width=W+'px';cv.style.height=H+'px'}

function build(){engine=Engine.create({gravity:{x:0,y:1.25}});items=[];const ph=phone();
 const n=ph?24:36;const wallT=200;
 Composite.add(engine.world,[Bodies.rectangle(W/2,H+wallT/2-2,W*3,wallT,{isStatic:true,friction:.9}),Bodies.rectangle(-wallT/2,H/2,wallT,H*4,{isStatic:true}),Bodies.rectangle(W+wallT/2,H/2,wallT,H*4,{isStatic:true})]);
 // even share per site, so the shelves come out level
 const per=n/6;const counts=[0,0,0,0,0,0];
 const pool=LABELS.slice();for(let i=pool.length-1;i>0;i--){const j=Math.floor(Math.random()*(i+1));[pool[i],pool[j]]=[pool[j],pool[i]]}
 const chosen=[];for(const L of pool){if(counts[L[1]]<per){chosen.push(L);counts[L[1]]++}if(chosen.length>=n)break}
 for(let s=0;s<6;s++)while(counts[s]<per){chosen.push(['Download',s]);counts[s]++}
 const sc=ph?.9:1;
 chosen.forEach(([label,site],i)=>{const st=STY[i%STY.length];const fs=Math.round((12+Math.random()*9)*sc);const bold=/^[A-Z ]+$/.test(label)||Math.random()<.4;
  ctx.font=`${bold?700:500} ${fs}px Onest,system-ui,sans-serif`;const tw=ctx.measureText(label).width;const w=Math.ceil(tw+fs*1.7),h=Math.ceil(fs*2.35);
  const x=W*.12+Math.random()*W*.76,y=-80-Math.random()*H*1.4-(i%6)*30;
  const b=Bodies.rectangle(x,y,w,h,{chamfer:{radius:Math.min(st.r,h/2)},restitution:.18,friction:.55,frictionAir:.012,density:.0016,angle:(Math.random()-.5)*1.2});
  Composite.add(engine.world,b);items.push({b,label,site,st,fs,bold,w,h,file:SITES[site].f[items.filter(x=>x.site===site).length%7]})});
 Events.on(engine,'collisionStart',e=>{if(!sound.on)return;for(const p of e.pairs){const v=Math.hypot(p.bodyA.velocity.x-p.bodyB.velocity.x,p.bodyA.velocity.y-p.bodyB.velocity.y);if(v>2.2)sound.clack(Math.min(1,v/14))}});
 if(matchMedia('(pointer:fine)').matches){const mouse=Mouse.create(cv);mouse.pixelRatio=1;
  ['mousewheel','DOMMouseScroll','wheel'].forEach(ev=>mouse.element.removeEventListener(ev,mouse.mousewheel));
  mc=MouseConstraint.create(engine,{mouse,constraint:{stiffness:.18,render:{visible:false}}});Composite.add(engine.world,mc)}
}

// where everything goes once it is sorted
let shelf=null;
function layout(){const ph=phone();const pad=ph?16:Math.max(32,W*.03);
 const R=ph?{x:pad,y:Math.max(H*.46,H-6*62-64),w:W-pad*2,h:6*62}:{x:W*.485,y:H*.2,w:W*.515-pad,h:H*.66};
 const labW=ph?0:104,gap=ph?6:8,rowH=ph?62:Math.min(R.h/6,78),ch=ph?30:38;if(!ph)R.y=Math.max(H*.16,H*.53-rowH*3);const per=items.length/6;const cw=(R.w-labW-gap*(per-1))/per;
 shelf={R,labW,rowH,ch,cw,ph,fs:ph?10:11.5};const seen=[0,0,0,0,0,0];
 items.forEach(it=>{const k=seen[it.site]++;it.tx=R.x+labW+k*(cw+gap)+cw/2;it.ty=R.y+it.site*rowH+(ph?40:rowH/2);it.k=k})}

function start(){size();build();phase='drop';t0=performance.now();hero.classList.remove('sorted');again.hidden=true}
function sort(){if(phase!=='drop')return;phase='sort';sortT0=performance.now();layout();
 items.forEach(it=>{it.sx=it.b.position.x;it.sy=it.b.position.y;it.sa=it.b.angle;it.delay=it.site*70+it.k*45});
 if(mc)Composite.remove(engine.world,mc);hero.classList.add('sorted');setTimeout(()=>{again.hidden=false},1500);if(sound.on)sound.sweep()}

function draw(now){ctx.setTransform(dpr,0,0,dpr,0,0);ctx.clearRect(0,0,W,H);
 const sk=phase==='sort'?Math.min(1,(now-sortT0)/1500):0;
 if(shelf&&phase==='sort'){// shelf labels and rules
  const a=ease(Math.min(1,Math.max(0,(now-sortT0-300)/700)));ctx.globalAlpha=a;const {R,labW,rowH}=shelf;
  for(let r=0;r<6;r++){const y=R.y+r*rowH+(shelf.ph?12:rowH/2);ctx.fillStyle='#ffffff';ctx.font=`600 ${phone()?11:13}px Unbounded,system-ui,sans-serif`;ctx.textBaseline='middle';ctx.fillText(SITES[r].k+'/',R.x,y);
   ctx.fillStyle='#ffffff33';ctx.fillRect(R.x,R.y+r*rowH+rowH-1,R.w*a,1)}
  ctx.fillStyle='#ffffff99';ctx.font=`500 ${phone()?9.5:11}px "DM Mono",monospace`;ctx.fillText('VAULT, SORTED BY SITE',R.x,R.y-16);ctx.globalAlpha=1}
 for(const it of items){let x,y,a,w=it.w,h=it.h,k=0;
  if(phase==='sort'){const lk=Math.min(1,Math.max(0,(now-sortT0-it.delay)/950));k=lk;const e=back(lk);x=it.sx+(it.tx-it.sx)*e;y=it.sy+(it.ty-it.sy)*e;a=it.sa*(1-ease(lk));w=it.w+(shelf.cw-it.w)*ease(lk);h=it.h+(shelf.ch-it.h)*ease(lk)}
  else{x=it.b.position.x;y=it.b.position.y;a=it.b.angle}
  ctx.save();ctx.translate(x,y);ctx.rotate(a);
  const r=Math.min(k>0?8:it.st.r,h/2);const bg=k>0?mix(hex(it.st.bg),[255,255,255],ease(k)):it.st.bg;
  ctx.beginPath();ctx.roundRect(-w/2,-h/2,w,h,r);ctx.fillStyle=bg;ctx.fill();
  if(k<1&&it.st.bg==='#ffffff'){ctx.strokeStyle='#0000002a';ctx.lineWidth=1;ctx.stroke()}
  if(k<.02&&!RM){ctx.fillStyle='#00000026';ctx.fillRect(-w/2+r*.6,h/2-2,w-r*1.2,2)}
  ctx.textAlign='center';ctx.textBaseline='middle';
  if(k<1){ctx.globalAlpha=1-Math.min(1,k*2);ctx.fillStyle=it.st.fg;ctx.font=`${it.bold?700:500} ${it.fs}px Onest,system-ui,sans-serif`;ctx.fillText(it.label,0,1)}
  if(k>.4){ctx.globalAlpha=Math.min(1,(k-.4)/.4);ctx.fillStyle='#0a1a8f';ctx.font=`500 ${shelf.fs}px "DM Mono",monospace`;
   let f=it.file;while(ctx.measureText(f).width>w-(shelf.ph?18:22)&&f.length>4)f=f.slice(0,-2);if(f!==it.file)f=f.slice(0,-1)+'…';ctx.textAlign='left';
   const ox=shelf.ph?7:8;ctx.fillStyle='#1fb5a0';ctx.fillRect(-w/2+ox,-2.5,4,4);ctx.fillStyle='#0a1a8f';ctx.fillText(f,-w/2+ox+(shelf.ph?8:9),1)}
  ctx.globalAlpha=1;ctx.restore()}}

let run=false,last=0;
function frame(now){if(!run)return;requestAnimationFrame(frame);const dt=Math.min(now-last,33);last=now;
 if(phase==='drop'){Engine.update(engine,dt);if(now-t0>(phone()?4600:5600))sort()}
 draw(now)}

// sound: off until asked for
const sound={on:false,ac:null,last:0,
 init(){if(!this.ac){const AC=window.AudioContext||window.webkitAudioContext;if(!AC)return false;this.ac=new AC();const b=this.ac.createBuffer(1,this.ac.sampleRate*.05,this.ac.sampleRate);const d=b.getChannelData(0);for(let i=0;i<d.length;i++)d[i]=(Math.random()*2-1)*Math.pow(1-i/d.length,3);this.nb=b}return true},
 clack(v){const n=this.ac.currentTime;if(n-this.last<.025)return;this.last=n;const s=this.ac.createBufferSource();s.buffer=this.nb;const f=this.ac.createBiquadFilter();f.type='bandpass';f.frequency.value=900+Math.random()*1600;f.Q.value=2.5;const g=this.ac.createGain();g.gain.value=.12+.5*v;s.connect(f).connect(g).connect(this.ac.destination);s.start()},
 sweep(){const n=this.ac.currentTime;for(let i=0;i<14;i++){const o=this.ac.createOscillator(),g=this.ac.createGain();o.type='sine';o.frequency.value=660+i*55;g.gain.setValueAtTime(0,n+i*.06);g.gain.linearRampToValueAtTime(.07,n+i*.06+.005);g.gain.exponentialRampToValueAtTime(.0001,n+i*.06+.12);o.connect(g).connect(this.ac.destination);o.start(n+i*.06);o.stop(n+i*.06+.14)}}};
snd.addEventListener('click',()=>{if(!sound.on&&!sound.init())return;sound.on=!sound.on;if(sound.ac&&sound.ac.state==='suspended')sound.ac.resume();snd.setAttribute('aria-pressed',sound.on);snd.querySelector('span').textContent=sound.on?'Sound on':'Sound off'});

again.addEventListener('click',()=>{start();if(!run){run=true;last=performance.now();requestAnimationFrame(frame)}});
// a tap on a phone shakes the heap while it is still a heap
cv.addEventListener('click',()=>{if(phase==='drop'&&!matchMedia('(pointer:fine)').matches)items.forEach(it=>Body.applyForce(it.b,it.b.position,{x:(Math.random()-.5)*.02*it.b.mass,y:-.05*it.b.mass}))});
let rt;addEventListener("resize",()=>{if(RM)return;clearTimeout(rt);rt=setTimeout(()=>{const w=W;size();if(Math.abs(w-W)>40)start();else if(phase==='sort')layout()},200)});

document.fonts.ready.then(()=>{
 if(RM){size();build();layout();phase='sort';sortT0=-1e6;items.forEach(it=>{it.sx=it.tx;it.sy=it.ty;it.sa=0;it.delay=0});hero.classList.add('sorted');again.hidden=true;draw(performance.now());
  addEventListener('resize',()=>{size();layout();draw(performance.now())});return}
 start();
 S.whenVisible(hero,()=>{if(!run){run=true;last=performance.now();requestAnimationFrame(frame)}},()=>{run=false});
});
