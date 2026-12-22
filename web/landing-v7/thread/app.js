// stash landing, "One thread": a needle sews a red thread through everything you keep, down the whole page.
// The thread goes over each thing and comes back under it. You can pull the thread and let it go.
(function(){
const S=window.STASH,RM=S.RM;
const back=document.getElementById('tback'),front=document.getElementById('tfront');
const cb=back.getContext('2d'),cf=front.getContext('2d');
const hero=document.getElementById('hero');
let VW=0,VH=0,dpr=1;
let pins=[],pts=null,n=0,pinIdx=[],layer=null,cumY=null,heroEnd=0,reveal=0,auto=null,done=false;
let disp=null,vel=null,grab=null,springing=[];
const RED='#D42A1E';

function size(){dirty=true;VW=innerWidth;VH=innerHeight;dpr=Math.min(devicePixelRatio||1,2);
 for(const c of [back,front]){c.width=VW*dpr;c.height=VH*dpr;c.style.width=VW+'px';c.style.height=VH+'px'}}

function docRect(el){const r=el.getBoundingClientRect();return{x:r.left+scrollX,y:r.top+scrollY,w:r.width,h:r.height}}
function visibleEl(el){return el.offsetParent!==null&&getComputedStyle(el).visibility!=='hidden'}

// a small seeded random so the tangle looks the same every time
let seed=7;const rnd=()=>{seed=(seed*16807)%2147483647;return seed/2147483647};

function build(){seed=7;
 pins=[...document.querySelectorAll('[data-pin]')].filter(visibleEl).map(el=>{const r=docRect(el);const at=(el.dataset.at||'.5,.5').split(',').map(Number);
  return{el,r,kind:el.dataset.pin||'',x:r.x+r.w*at[0],y:r.y+r.h*at[1],hero:el.hasAttribute('data-hero')}});
 const st=document.getElementById('tstart');const sr=docRect(st);
 const Q=[{x:-30,y:sr.y+sr.h/2},{x:sr.x+sr.w*.6,y:sr.y+sr.h/2+6}];const qPin=[];
 pins.forEach((p,i)=>{const a=Q[Q.length-1];
  if(p.kind==='loop'){const mx=(a.x+p.x)/2,my=(a.y+p.y)/2,R=Math.min(70,Math.hypot(p.x-a.x,p.y-a.y)/4);
   const k=5;for(let j=0;j<k;j++){const ang=j*2.3+rnd()*1.2;const rr=R*(.55+rnd()*.6);Q.push({x:mx+(j-k/2)*R*.35+Math.cos(ang)*rr,y:my+Math.sin(ang)*rr*.8})}}
  qPin[i]=Q.length;Q.push({x:p.x,y:p.y})});
 // sample a smooth curve through every point
 const P=[];const pi=[];const step=3;
 const at=i=>Q[Math.max(0,Math.min(Q.length-1,i))];
 for(let i=0;i<Q.length-1;i++){const p0=at(i-1),p1=at(i),p2=at(i+1),p3=at(i+2);
  const qi=qPin.indexOf(i);if(qi>=0)pi[qi]=P.length/2;
  const L=Math.hypot(p2.x-p1.x,p2.y-p1.y);const m=Math.max(2,Math.ceil(L/step));
  for(let j=0;j<m;j++){const t=j/m,t2=t*t,t3=t2*t;
   P.push(.5*((2*p1.x)+(-p0.x+p2.x)*t+(2*p0.x-5*p1.x+4*p2.x-p3.x)*t2+(-p0.x+3*p1.x-3*p2.x+p3.x)*t3),
          .5*((2*p1.y)+(-p0.y+p2.y)*t+(2*p0.y-5*p1.y+4*p2.y-p3.y)*t2+(-p0.y+3*p1.y-3*p2.y+p3.y)*t3))}}
 const last=Q[Q.length-1];const qi=qPin.indexOf(Q.length-1);if(qi>=0)pi[qi]=P.length/2;P.push(last.x,last.y);
 pts=new Float32Array(P);n=pts.length/2;pinIdx=pi;
 // over then under: after each stitch the thread runs beneath the thing until it comes out the other side
 // the thread runs behind the page, comes over each thing to stitch it, and goes back under it
 layer=new Uint8Array(n).fill(1);const inR=(i,r)=>{const x=pts[i*2],y=pts[i*2+1];return x>r.x+1&&x<r.x+r.w-1&&y>r.y+1&&y<r.y+r.h-1};
 pins.forEach((p,k)=>{if(p.kind==='end'||p.kind==='via'||pi[k]==null)return;const r=p.r;for(let i=pi[k];i>=0&&inR(i,r);i--)layer[i]=0;
  if(p.kind==='hole')for(let i=pi[k];i<n&&inR(i,r);i++)layer[i]=0});
 cumY=new Float32Array(n);let my=-1e9;for(let i=0;i<n;i++){my=Math.max(my,pts[i*2+1]);cumY[i]=my}
 let hl=-1;pins.forEach((p,k)=>{if(p.hero)hl=k});heroEnd=hl>=0?pi[hl]:0;
 disp=new Float32Array(n*2);vel=new Float32Array(n*2);springing=[];dirty=true;
 if(RM){reveal=n-1;done=true}else if(auto&&auto.finished)reveal=Math.max(reveal,heroEnd)}

// the needle sews the opening on its own, pausing at each stitch
function startAuto(){const marks=[0];pins.forEach((p,k)=>{if(p.hero)marks.push(pinIdx[k])});
 const segs=[];for(let i=1;i<marks.length;i++){const a=marks[i-1],b=marks[i];segs.push({a,b,dur:Math.min(1300,320+(b-a)*3*1.1)})}
 auto={segs,t0:performance.now()+500,finished:false}}
function autoTick(now){let t=now-auto.t0;if(t<0){reveal=0;return}
 for(const s of auto.segs){if(t<s.dur){const k=t/s.dur;const e=k<.5?4*k*k*k:1-Math.pow(-2*k+2,3)/2;reveal=s.a+(s.b-s.a)*e;return}t-=s.dur;
  if(t<240){reveal=s.b;if(!s.ticked){s.ticked=1;sound.tick()}return}t-=240}
 auto.finished=true;reveal=heroEnd}

// pull and let go
function nearest(x,y){let best=-1,bd=24*24;const lim=Math.floor(reveal);for(let i=0;i<=lim;i+=1){const dx=pts[i*2]+disp[i*2]-x,dy=pts[i*2+1]+disp[i*2+1]-y;const d=dx*dx+dy*dy;if(d<bd){bd=d;best=i}}return best}
function spanFor(g){let a=0,b=n-1;for(const [k,i] of pinIdx.entries()){if(pins[k]&&pins[k].kind==='via')continue;if(i<=g-2)a=Math.max(a,i);if(i>=g+2&&i<b)b=i}if(b>Math.floor(reveal))b=Math.floor(reveal);return[a,b]}
function pull(px,py){const {g,a,b}=grab;let dx=px-pts[g*2],dy=py-pts[g*2+1];const m=Math.hypot(dx,dy),lim=150;if(m>lim){dx*=lim/m;dy*=lim/m}
 for(let i=a;i<=b;i++){let w=i<g?(i-a)/Math.max(1,g-a):(b-i)/Math.max(1,b-g);w=w*w*(3-2*w);disp[i*2]=dx*w;disp[i*2+1]=dy*w;vel[i*2]=vel[i*2+1]=0}}
function release(){if(!grab)return;const {a,b,g}=grab;springing.push([a,b]);const len=(b-a)*3;sound.pluck(Math.min(1,Math.hypot(disp[g*2],disp[g*2+1])/120),Math.max(98,Math.min(520,52000/Math.max(60,len))));grab=null;document.documentElement.classList.remove('pulling')}
function down(x,y){if(RM||!pts)return false;const g=nearest(x+scrollX,y+scrollY);if(g<0)return false;const [a,b]=spanFor(g);if(b-a<6)return false;grab={g,a,b};document.documentElement.classList.add('pulling');pull(x+scrollX,y+scrollY);return true}
addEventListener('pointerdown',e=>{if(e.pointerType==='touch')return;if(e.target.closest('a,button,input,summary,label'))return;if(down(e.clientX,e.clientY))e.preventDefault()});
addEventListener('pointermove',e=>{if(e.pointerType==='touch')return;if(grab){pull(e.clientX+scrollX,e.clientY+scrollY);return}
 if(pts&&!RM){const near=nearest(e.clientX+scrollX,e.clientY+scrollY)>=0;document.documentElement.classList.toggle('near',near)}});
addEventListener('pointerup',release);addEventListener('pointercancel',release);
addEventListener('touchstart',e=>{const t=e.touches[0];if(e.touches.length===1&&!e.target.closest('a,button,input,summary')&&down(t.clientX,t.clientY))e.preventDefault()},{passive:false});
addEventListener('touchmove',e=>{if(!grab)return;e.preventDefault();const t=e.touches[0];pull(t.clientX+scrollX,t.clientY+scrollY)},{passive:false});
addEventListener('touchend',release);

function springs(dt){const k=210,c=5.2;springing=springing.filter(([a,b])=>{let en=0;for(let i=a;i<=b;i++)for(let j=0;j<2;j++){const q=i*2+j;vel[q]+=(-k*disp[q]-c*vel[q])*dt;disp[q]+=vel[q]*dt;en+=Math.abs(disp[q])+Math.abs(vel[q])*.05}
 if(en/(b-a+1)<.02){for(let i=a;i<=b;i++){disp[i*2]=disp[i*2+1]=vel[i*2]=vel[i*2+1]=0}return false}return true})}

// drawing: shadow, the red, and a fine twist so it reads as real thread
function stroke(ctx,run,ox,oy){ctx.beginPath();ctx.moveTo(run[0]-ox,run[1]-oy);for(let i=2;i<run.length;i+=2)ctx.lineTo(run[i]-ox,run[i+1]-oy)}
function drawRuns(ctx,runs,ox,oy){ctx.lineCap='round';ctx.lineJoin='round';
 ctx.strokeStyle='rgba(30,20,15,.16)';ctx.lineWidth=2.2;for(const r of runs)stroke(ctx,r,ox-1.4,oy-2.2),ctx.stroke();
 ctx.strokeStyle=RED;ctx.lineWidth=2;for(const r of runs)stroke(ctx,r,ox,oy),ctx.stroke();
 ctx.strokeStyle='rgba(255,170,150,.55)';ctx.lineWidth=.8;ctx.setLineDash([1.6,3.2]);for(const r of runs)stroke(ctx,r,ox+.35,oy+.35),ctx.stroke();ctx.setLineDash([])}
function draw(){const ox=scrollX,oy=scrollY;for(const c of [cb,cf]){c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,VW,VH)}
 if(!pts)return;const lim=Math.min(n-1,reveal);const li=Math.floor(lim);const runsB=[],runsF=[];let cur=null,curL=-1;
 const y0=oy-200,y1=oy+VH+200;
 for(let i=0;i<=li+1&&i<n;i++){let x=pts[i*2]+disp[i*2],y=pts[i*2+1]+disp[i*2+1];
  if(i===li+1){const f=lim-li;x=pts[li*2]+disp[li*2]+(x-pts[li*2]-disp[li*2])*f;y=pts[li*2+1]+disp[li*2+1]+(y-pts[li*2+1]-disp[li*2+1])*f}
  const inV=y>y0&&y<y1;const L=layer[Math.min(i,n-1)];
  if(!inV){cur=null;continue}
  if(!cur||L!==curL){const nr=cur?[cur[cur.length-2],cur[cur.length-1]]:[];cur=nr;(L?runsB:runsF).push(cur);curL=L}
  cur.push(x,y)}
 drawRuns(cb,runsB.filter(r=>r.length>=4),ox,oy);drawRuns(cf,runsF.filter(r=>r.length>=4),ox,oy);
 // the needle while it sews, a knot once it's done
 const hx=pts[li*2]+disp[li*2],hy=pts[li*2+1]+disp[li*2+1];
 if(reveal<n-1.5){const j=Math.max(0,li-6);let tx=hx-pts[j*2],ty=hy-pts[j*2+1];const m=Math.hypot(tx,ty)||1;tx/=m;ty/=m;
  const x0=hx-ox,y0n=hy-oy;cf.save();cf.translate(x0,y0n);cf.rotate(Math.atan2(ty,tx));
  const g=cf.createLinearGradient(0,-2.2,0,2.2);g.addColorStop(0,'#ffffff');g.addColorStop(.45,'#8d8d89');g.addColorStop(1,'#3e3e3b');
  cf.fillStyle='rgba(0,0,0,.2)';cf.beginPath();cf.moveTo(-3,3);cf.lineTo(42,2.2);cf.lineTo(-3,5.6);cf.fill();
  cf.fillStyle=g;cf.beginPath();cf.moveTo(-4,-2.1);cf.quadraticCurveTo(-6,0,-4,2.1);cf.lineTo(40,.45);cf.lineTo(40,-.45);cf.closePath();cf.fill();
  cf.strokeStyle='#f6f6f3';cf.lineWidth=.9;cf.beginPath();cf.ellipse(-1,0,2.6,.85,0,0,7);cf.stroke();cf.restore()}
 else{const x=hx-ox,y=hy-oy;if(y>-40&&y<VH+40){cf.save();cf.translate(x,y);cf.strokeStyle=RED;cf.lineWidth=2;cf.lineCap='round';
  cf.beginPath();cf.arc(0,0,4.2,0,7);cf.stroke();cf.beginPath();cf.moveTo(2,3);cf.quadraticCurveTo(8,12,3,20);cf.moveTo(-2,3.5);cf.quadraticCurveTo(-9,10,-6,17);cf.stroke();
  cf.fillStyle=RED;cf.beginPath();cf.arc(0,0,2.4,0,7);cf.fill();cf.restore()}}}

let last=0,run=true,lsx=-1,lsy=-1,lrev=-1,dirty=true;
function frame(now){requestAnimationFrame(frame);if(!run)return;const dt=Math.min(.033,(now-last)/1000||.016);last=now;
 if(pts&&!RM){if(auto&&!auto.finished)autoTick(now);else{const th=scrollY+VH*.72;let lo=0,hi=n-1,ans=0;while(lo<=hi){const m=(lo+hi)>>1;if(cumY[m]<th){ans=m;lo=m+1}else hi=m-1}
  const target=Math.max(heroEnd,ans);if(target>reveal)reveal=Math.min(target,reveal+Math.max(2,(target-reveal)*dt*5));if(reveal>=n-1.2&&!done){done=true}}}
 if(springing.length)springs(dt);if(dirty||grab||springing.length||scrollX!==lsx||scrollY!==lsy||Math.abs(reveal-lrev)>.01){draw();lsx=scrollX;lsy=scrollY;lrev=reveal;dirty=false}}
document.addEventListener('visibilitychange',()=>{run=!document.hidden});

// sound: off until asked for. A plucked string, tuned by how long the pulled stretch is.
const sound={on:false,ac:null,
 init(){if(this.ac)return true;const AC=window.AudioContext||window.webkitAudioContext;if(!AC)return false;this.ac=new AC();return true},
 pluck(v,f){if(!this.on||v<.04)return;const ac=this.ac,sr=ac.sampleRate,len=Math.floor(sr*1.6),b=ac.createBuffer(1,len,sr),d=b.getChannelData(0);const N=Math.round(sr/f);const buf=new Float32Array(N);for(let i=0;i<N;i++)buf[i]=Math.random()*2-1;
  let p=0;for(let i=0;i<len;i++){const nx=(p+1)%N;const s=(buf[p]+buf[nx])*.4985;d[i]=buf[p];buf[p]=s;p=nx}
  const s=ac.createBufferSource();s.buffer=b;const g=ac.createGain();g.gain.value=.22*(.35+v);const lp=ac.createBiquadFilter();lp.type='lowpass';lp.frequency.value=3200;s.connect(lp).connect(g).connect(ac.destination);s.start()},
 tick(){if(!this.on)return;const ac=this.ac,o=ac.createOscillator(),g=ac.createGain(),t=ac.currentTime;o.frequency.value=1900;g.gain.setValueAtTime(.05,t);g.gain.exponentialRampToValueAtTime(.0001,t+.05);o.connect(g).connect(ac.destination);o.start(t);o.stop(t+.06)}};
const sb=document.getElementById('sound');
sb&&sb.addEventListener('click',()=>{if(!sound.on&&!sound.init())return;sound.on=!sound.on;if(sound.ac.state==='suspended')sound.ac.resume();sb.setAttribute('aria-pressed',sound.on);sb.querySelector('span').textContent=sound.on?'Sound on':'Sound off';if(sound.on)sound.pluck(.6,196)});

let rt;function relayout(){size();build()}
addEventListener('resize',()=>{clearTimeout(rt);rt=setTimeout(relayout,150)});
Promise.all([document.fonts.ready,...[...document.images].map(im=>im.complete?0:new Promise(r=>{im.onload=im.onerror=r}))]).then(()=>{
 size();build();if(!RM)startAuto();requestAnimationFrame(frame);
 // layout can shift after the first paint; build again once things settle
 setTimeout(()=>{const keep=reveal;build();reveal=Math.min(keep,n-1)},900);
});
if('ResizeObserver'in window){let h=0;new ResizeObserver(()=>{const nh=document.body.scrollHeight;if(h&&Math.abs(nh-h)>4){clearTimeout(rt);rt=setTimeout(()=>{const keep=reveal;build();if(!RM)reveal=Math.min(keep,n-1)},120)}h=nh}).observe(document.body)}
})();
