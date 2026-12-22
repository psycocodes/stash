// stash landing, dark iteration A: "Through the pillows".
// The opening is a short film that plays by itself. The 3D stash arrow starts close up, turns, and threads one red
// line through a pillow for each site. Each one it goes through leaves a thing someone kept on the thread.
// Then it comes at you, and the camera pulls back to rest. Below the hero the page is One arrow's, in the dark.
import {T,clamp,lerp,sstep,eio,eout,ein,eout5,renderer as mkRenderer,studio,makeArrow,pillowGeo,pillowMat,threadTube,cardTexture,toScreen,loadImg} from './cine.js';
import {startLower,sound} from './lower.js';
const S=window.STASH,RM=S.RM;
const hero=document.getElementById('hero'),cv=document.getElementById('scene');
const labelsEl=document.getElementById('labels'),logEl=document.getElementById('log'),ticks=[...document.querySelectorAll('#sites li')];
const phone=()=>innerWidth<760;

const P=[
 {site:'YouTube',dom:'youtube.com',col:0xE0362C,c:[-2.2,1.5,-50],img:'img/ocean.webp',t1:'A green screen clip',t2:'for an edit',file:'clip.mp4'},
 {site:'SoundCloud',dom:'soundcloud.com',col:0xF06A1F,c:[2.6,-1.1,-38],img:'img/aurora.webp',t1:'A song',t2:'you\u2019re free to use',file:'song.m4a'},
 {site:'X',dom:'x.com',col:0xE4E4DF,c:[-2.6,.9,-26],meme:'when it finally\nworks',t1:'The meme',t2:'for the group chat',file:'meme.gif'},
 {site:'Pinterest',dom:'pinterest.com',col:0xD63A6E,c:[2.4,-.6,-14],img:'img/forest.webp',t1:'A reference photo',t2:'for the mood board',file:'photo.jpg'},
 {site:'Instagram',dom:'instagram.com',col:0x7C4DDB,c:[-.8,.4,-2],img:'img/lagoon.webp',t1:'A recipe',t2:'you\u2019ll cook once',file:'reel.mp4'}];
const START=new T.Vector3(2.4,4.6,-78),END=new T.Vector3(2.4,1.5,10.8);

let r,scene,cam,arrow,curve,LEN,tube,pillows=[],cards=[],bursts=[],uP=[],W=0,H=0,t0=0,played=false,running=true;
const CUBE=.42;
function setup(){
 r=mkRenderer(cv,{maxDpr:phone()?1.6:2});scene=new T.Scene();scene.background=new T.Color(0x0A0A0B);scene.fog=new T.FogExp2(0x0A0A0B,.012);
 scene.environment=studio(r,{warm:0});
 cam=new T.PerspectiveCamera(36,1,.1,400);
 const key=new T.DirectionalLight(0xfff4ea,1.5);key.position.set(-6,9,12);scene.add(key);
 const rim=new T.DirectionalLight(0x9fb4ff,.9);rim.position.set(8,4,-20);scene.add(rim);
 scene.add(new T.AmbientLight(0xffffff,.16));
 const red=new T.PointLight(0xff4a35,2.2,9,1.8);red.position.set(0,0,4);scene.add(red);scene.userData.red=red;
 // the path: start high and far, then through the middle of every pillow, then out toward you
 const pts=[START,new T.Vector3(1.2,3.6,-66),...P.map(p=>new T.Vector3(...p.c)),new T.Vector3(.8,.9,5),END];
 curve=new T.CatmullRomCurve3(pts,false,'centripetal');LEN=curve.getLength();
 // where along the path each pillow is
 const N=2000;const samp=[...Array(N+1)].map((_,i)=>curve.getPointAt(i/N));
 uP=P.map(p=>{const c=new T.Vector3(...p.c);let bi=0,bd=1e9;samp.forEach((q,i)=>{const d=q.distanceToSquared(c);if(d<bd){bd=d;bi=i}});return bi/N});
 tube=threadTube(curve,{radius:.032,segs:1400});scene.add(tube);
 const g=pillowGeo(5.4,4.1,1.75);
 P.forEach((p,i)=>{const m=new T.Mesh(g,pillowMat(p.col));const grp=new T.Group();grp.add(m);grp.position.set(...p.c);
  // turn each pillow a little toward where the thread comes from
  const tan=curve.getTangentAt(uP[i]);grp.lookAt(grp.position.clone().add(tan));grp.rotateZ((i%2?1:-1)*.12);grp.rotateX(.05);
  const hole=(z)=>{const h=new T.Mesh(new T.PlaneGeometry(.5,.5),new T.MeshBasicMaterial({color:0x050505}));h.position.z=z;h.scale.setScalar(.001);grp.add(h);return h};
  const hb=hole(-.89);hb.rotation.y=Math.PI;const hf=hole(.89);
  scene.add(grp);pillows.push({grp,m,hit:-1,holes:[hb,hf],seed:i*1.7})});
 arrow=makeArrow({cube:CUBE});scene.add(arrow.outer);
 // burst: small squares that fly out of the far side
 const bg=new T.BoxGeometry(.16,.16,.16);
 P.forEach((p,i)=>{const im=new T.InstancedMesh(bg,new T.MeshStandardMaterial({color:p.col,roughness:.5}),22);im.count=0;im.frustumCulled=false;scene.add(im);
  bursts.push({im,t:-1,v:[...Array(22)].map(()=>new T.Vector3((Math.random()-.5)*5,(Math.random()-.2)*4.5,1.5+Math.random()*4.5)),s:[...Array(22)].map(()=>.5+Math.random())})})}

async function makeCards(){const imgs=await Promise.all(P.map(p=>p.img?loadImg(p.img):Promise.resolve(null)));
 const cg=new T.PlaneGeometry(1.9,1.34);
 P.forEach((p,i)=>{const tex=cardTexture(imgs[i],{meme:p.meme});const m=new T.Mesh(cg,new T.MeshStandardMaterial({map:tex,transparent:true,roughness:.6,side:T.DoubleSide,envMapIntensity:.4}));
  const pivot=new T.Group();m.position.y=-.78;pivot.add(m);
  const u=Math.min(.985,uP[i]+3.4/LEN);pivot.position.copy(curve.getPointAt(u));pivot.scale.setScalar(.001);scene.add(pivot);
  const lab=document.createElement('div');lab.className='lab';lab.innerHTML=`<b>${p.t1}</b><span>${p.t2} \u00b7 ${p.dom}</span>`;labelsEl.appendChild(lab);
  cards.push({pivot,m,t:-1,lab,u})})}

/* ---------------------------------------------------------------- the film: when the arrow is where */
// keyframes of [time, place along the path]; each stretch has its own ease, so it is slow at the pillows and fast between
function schedule(){const K=[[0,0,'l'],[2.7,0,'i']];let t=2.7;const n=P.length;
 // the launch: very fast to the first pillow
 const a=.010,b=.006;
 P.forEach((p,i)=>{const u=uP[i];
  if(i<3){t+=i===0?.62:.42;K.push([t,u-a,'l']);t+=.42;K.push([t,u+b,'o'])} // slow through the pillow
  else{t+=i===3?.75:.5;K.push([t,u-a,'l']);t+=.2;K.push([t,u+b,'o'])}});
 t+=.85;K.push([t,1,'o']);return K}
let K=[];
function uAt(t){if(t<=K[0][0])return K[0][1];for(let i=0;i<K.length-1;i++){const [ta,ua,e]=K[i],[tb,ub]=K[i+1];if(t<=tb){let k=(t-ta)/(tb-ta);
  k=e==='i'?ein(k):e==='o'?eout(k):e==='io'?eio(k):k;return ua+(ub-ua)*k}}return 1}
const SHOT2=1.9,CHASE=2.75,CUT=6.05;let FACE0=0,FACE1=0,REST0=0,REST1=0;
function times(){K=schedule();const last=K[K.length-1][0];FACE0=last-.55;FACE1=last+.25;REST0=last+.6;REST1=REST0+2.4}

/* ---------------------------------------------------------------- where the camera rests */
function restPose(){const ph=phone(),tab=innerWidth<1100;if(window.__rp){const q=window.__rp;return{pos:new T.Vector3(...q[0]),at:new T.Vector3(...q[1]),fov:q[2]}}
 return ph?{pos:new T.Vector3(6,3,26),at:new T.Vector3(-.5,-2,-20),fov:46}
  :tab?{pos:new T.Vector3(6,2,24.5),at:new T.Vector3(-8,-2,-20),fov:38}
  :{pos:new T.Vector3(6,3,24.5),at:new T.Vector3(-3.5,-2,-20),fov:34}}
// the composition shifts so the action sits clear of the headline
function frameOffset(){const ph=phone();cam.clearViewOffset();if(ph){cam.setViewOffset(W,H,0,H*.16,W,H)}else{cam.setViewOffset(W,H,-W*(innerWidth<1100?.1:.19),0,W,H)}}

const tmpQ=new T.Quaternion(),qUp=new T.Quaternion(),qTravel=new T.Quaternion(),Y=new T.Vector3(0,1,0),camLook=new T.Vector3(),camPos=new T.Vector3();
const follow={p:new T.Vector3(),l:new T.Vector3(),ok:false};const faceObj=new T.Object3D();
let mx=0,my=0,smx=0,smy=0;
function poseAt(t,now){
 const u=uAt(t);const pos=curve.getPointAt(Math.min(u,1));const tan=curve.getTangentAt(Math.min(u,.999));
 qTravel.setFromUnitVectors(Y,tan);
 // before the launch the arrow stands upright and faces the camera, like the logo; then it tips forward
 const tip=sstep((t-2.15)/.6);
 qUp.setFromEuler(new T.Euler(0,0,0));
 const q=qUp.clone().slerp(qTravel,tip);
 // a slow roll while it flies
 if(tip>0){tmpQ.setFromAxisAngle(tan,(t-2.6)*1.1*(1-sstep((t-FACE0)/.6)));q.premultiply(tmpQ)}
 // at the end it turns to face you again
 const face=sstep((t-FACE0)/(FACE1-FACE0));if(face>0){faceObj.position.copy(pos);faceObj.lookAt(cam.position);faceObj.rotateY(-.32);faceObj.rotateX(.05);q.slerp(faceObj.quaternion,face)}
 arrow.outer.position.copy(pos);arrow.outer.quaternion.copy(q);
 // the arrow's own small turn, so it reads as an object
 const idle=t<2.2?1:face;arrow.inner.rotation.set(Math.sin(now/1500)*.05*idle,Math.sin(now/1100)*.32*idle+(t<2.2?(t-1.1)*.18:0),0);
 // the thread ends at the arrow's tail
 tube.grow(Math.max(0,u-1.1/LEN));
 // pierce
 P.forEach((p,i)=>{const pl=pillows[i];if(pl.hit<0&&u>=uP[i]){pl.hit=t;burst(i,t);if(t>.1)hitHud(i)}else if(u<uP[i]-.001){pl.hit=-1}});
 return{u,pos,tan}}
function burst(i,t){const b=bursts[i];b.t=t;b.o=curve.getPointAt(uP[i]+.4/LEN).clone();b.d=curve.getTangentAt(uP[i])}

function cameraAt(t,ap,now){const rest=restPose();let pos,at,fov=36;
 if(t<SHOT2){// close up, slow: the arrow fills most of the frame
  const k=t/SHOT2;const a=lerp(.42,.1,eio(k));const d=lerp(5.6,4.5,eio(k))*(phone()?1.25:1);
  pos=ap.pos.clone().add(new T.Vector3(Math.sin(a)*d,lerp(.5,.2,k),Math.cos(a)*d));at=ap.pos.clone();fov=phone()?44:34}
 else if(t<CHASE){// the whip: swing round behind as it tips over
  const k=eio((t-SHOT2)/(CHASE-SHOT2));const a=lerp(.1,Math.PI*.8,k);const d=lerp(4.5,8.6,k);
  pos=ap.pos.clone().add(new T.Vector3(Math.sin(a)*d+k*3.6,lerp(.2,3.2,k),Math.cos(a)*d));at=ap.pos.clone().add(ap.tan.clone().multiplyScalar(k*k*5));fov=lerp(34,46,k);follow.ok=false}
 else if(t<CUT){// the chase: behind and a little above, wider when it is fast
  const side=new T.Vector3(1,0,0);
  const want=ap.pos.clone().addScaledVector(ap.tan,-8.2).addScaledVector(Y,3.4).addScaledVector(side,5.6);
  const wl=ap.pos.clone().addScaledVector(ap.tan,5);
  if(!follow.ok){follow.p.copy(want);follow.l.copy(wl);follow.ok=true}
  follow.p.lerp(want,.16);follow.l.lerp(wl,.2);pos=follow.p.clone();at=follow.l.clone();
  const sp=(uAt(t+.02)-uAt(t))/.02*LEN;fov=lerp(42,62,clamp(sp/90))}
 else if(t<REST0){// cut: ahead of the last pillows, looking back; it comes straight at you
  const base=END.clone().add(new T.Vector3(-.5,.55,phone()?7.2:5.6));const k=sstep((t-FACE0)/(FACE1-FACE0+.3));
  pos=base.clone().add(new T.Vector3(0,0,lerp(0,-1.0,k)));at=new T.Vector3().lerpVectors(new T.Vector3(-1.5,.6,-30),END.clone().add(new T.Vector3(.1,.05,0)),sstep((t-CUT-.3)/1.4));fov=lerp(44,38,k)}
 else{// pull back, fast then slow, and rest
  const k=eout5((t-REST0)/(REST1-REST0));const base=END.clone().add(new T.Vector3(-.5,.55,phone()?6.2:4.6));const a0=END.clone().add(new T.Vector3(.1,.05,0));
  pos=new T.Vector3().lerpVectors(base,rest.pos,k);at=new T.Vector3().lerpVectors(a0,rest.at,k);fov=lerp(38,rest.fov,k);
  // resting: a slow sway and the pointer
  const sw=sstep((t-REST1+.6)/1.5);pos.x+=Math.sin(now/4200)*.9*sw+smx*1.4*sw;pos.y+=Math.sin(now/5300)*.35*sw-smy*.8*sw}
 cam.position.copy(pos);cam.lookAt(at);cam.fov=fov;cam.updateProjectionMatrix()}

function step(t,now,dt){const ap=poseAt(t,now);
 // pillows breathe; one that was hit squashes and wobbles
 pillows.forEach((pl,i)=>{const s=Math.sin(now/1700+pl.seed)*.012;let sz=1+s,rz=0,push=0;
  if(pl.hit>=0){const k=t-pl.hit;const w=Math.exp(-k*3.2);sz-=.32*w*Math.cos(k*16);rz=.06*w*Math.sin(k*11);push=.35*w;
   pl.holes.forEach(h=>h.scale.setScalar(clamp(k*6)+.001))}else pl.holes.forEach(h=>h.scale.setScalar(.001));
  pl.m.scale.set(1+(1-sz)*.25,1+(1-sz)*.25,sz);pl.m.rotation.z=rz;pl.m.position.z=push;
  pl.grp.position.y=P[i].c[1]+Math.sin(now/2300+pl.seed*2)*.12});
 // the squares
 const M=new T.Matrix4(),q=new T.Quaternion();bursts.forEach((b,i)=>{if(b.t<0||t-b.t>1.6){b.im.count=0;return}const k=t-b.t;b.im.count=22;
  const side=new T.Vector3().crossVectors(b.d,Y).normalize();
  for(let j=0;j<22;j++){const v=b.v[j];const p=b.o.clone().addScaledVector(side,v.x*k).addScaledVector(Y,v.y*k-4.5*k*k).addScaledVector(b.d,v.z*k);
   const s=b.s[j]*Math.max(0,1-k/1.6);q.setFromEuler(new T.Euler(k*v.x,k*v.y,0));M.compose(p,q,new T.Vector3(s,s,s));b.im.setMatrixAt(j,M)}b.im.instanceMatrix.needsUpdate=true});
 // the things on the thread: each hangs from a hole at its top, and swings a little
 cards.forEach((c,i)=>{const hit=pillows[i].hit;if(hit<0){c.pivot.scale.setScalar(.001);c.t=-1;return}
  const k=t-hit-.18;if(k<0){c.pivot.scale.setScalar(.001);return}
  const s=k<.5?1+.18*Math.sin(Math.PI*clamp(k/.5))*(1-k/.5)+(eout(k/.5)-1):1;c.pivot.scale.setScalar(Math.max(.001,s*(phone()?.95:1)));
  c.pivot.position.copy(curve.getPointAt(c.u));c.pivot.lookAt(cam.position.x,c.pivot.position.y,cam.position.z);
  c.pivot.rotation.z+=Math.sin(k*3.2+i)*.16*Math.exp(-k*.9)+Math.sin(now/1900+i)*.025});
 scene.userData.red.position.copy(ap.pos).add(new T.Vector3(0,0,1.2));
 cameraAt(t,ap,now);r.render(scene,cam);
 // labels, once the camera rests
 const lv=t>REST0+1.2&&!phone();const shown=[];
 // nearest first; a label that would sit on another is left out
 cards.map((c,i)=>({c,i,d:c.pivot.position.distanceTo(cam.position)})).sort((a,b)=>a.d-b.d).forEach(({c})=>{if(!lv){c.lab.classList.remove('on');return}
  const p=c.pivot.position.clone().add(new T.Vector3(0,-1.62,0));const s=toScreen(p,cam,W,H);let ok=s.z<1&&s.x>W*.5&&s.x<W-150&&s.y<H-90&&s.y>110;
  if(ok&&shown.some(q=>Math.abs(q.x-s.x)<170&&Math.abs(q.y-s.y)<46))ok=false;if(ok)shown.push(s);
  c.lab.classList.toggle('on',ok);if(ok)c.lab.style.transform=`translate3d(${s.x}px,${s.y}px,0)`})}

/* ---------------------------------------------------------------- the readout and site row */
let filed=0;
function hitHud(i){filed=Math.max(filed,i+1);ticks[i]&&ticks[i].classList.add('on');
 const N=18,k=filed/P.length,f=k*N,full=Math.floor(f);const bar='\u2595'+'\u2588'.repeat(full)+(full<N?'\u2593\u2592\u2591'.slice(0,Math.min(3,N-full))+'\u00b7'.repeat(Math.max(0,N-full-3)):'')+'\u258f';
 logEl.innerHTML=`<span class="d">\u2192</span> Vault/${P[i].site}/<b>${P[i].file}</b><br><span class="bar">${bar}</span> <span class="d">${filed}/${P.length}</span>`;
 if(sound.on){sound.tick&&sound.tick()}}
function resetHud(){filed=0;ticks.forEach(t=>t.classList.remove('on'));logEl.innerHTML='<span class="d">waiting for a link</span><br><span class="bar">\u2595'+'\u00b7'.repeat(18)+'\u258f</span> <span class="d">0/5</span>'}

/* ---------------------------------------------------------------- run */
function size(){const rc=hero.getBoundingClientRect();W=rc.width;H=rc.height;r.setSize(W,H,false);cam.aspect=W/H;frameOffset();cam.updateProjectionMatrix()}
let start=0,raf=0,heroVis=true;window.__seek=t=>{P.forEach((_,i)=>{pillows[i].hit=-1;bursts[i].t=-1});resetHud();follow.ok=false;window.__ft=t};
function loop(now){raf=requestAnimationFrame(loop);if(!running||!heroVis)return;smx+=(mx-smx)*.04;smy+=(my-smy)*.04;const t=window.__ft!=null?window.__ft:(now-start)/1000;step(t,now,.016)}
function replay(){P.forEach((_,i)=>{pillows[i].hit=-1;bursts[i].t=-1});resetHud();start=performance.now();document.getElementById('replay').hidden=true;setTimeout(()=>{document.getElementById('replay').hidden=false},(REST1+.5)*1000)}
function still(){// reduced motion: the resting frame, everything already threaded
 const t=REST1+2;P.forEach((_,i)=>{pillows[i].hit=-50;hitHud(i)});step(t,0,0)}
S.threadStart=()=>{const rc=hero.getBoundingClientRect();return{x:phone()?11+0:innerWidth*.5,y:rc.bottom+scrollY-1}};
S.heroBottom=()=>hero.getBoundingClientRect().bottom+scrollY;

async function init(){if(!S.webgl()){document.documentElement.classList.add('nogl');startLower();return}
 setup();times();await makeCards();size();resetHud();
 addEventListener('resize',()=>{size();if(RM)still()});
 addEventListener('pointermove',e=>{mx=e.clientX/innerWidth-.5;my=e.clientY/innerHeight-.5},{passive:true});
 new IntersectionObserver(es=>{heroVis=es[0].isIntersecting},{threshold:0}).observe(hero);
 document.addEventListener('visibilitychange',()=>{running=!document.hidden});
 document.getElementById('replay').addEventListener('click',replay);
 const skip=document.getElementById('skipfilm');
 if(RM){still();document.getElementById('replay').hidden=true;startLower();return}
 start=performance.now()+250;raf=requestAnimationFrame(loop);document.getElementById('replay').hidden=true;
 setTimeout(()=>{document.getElementById('replay').hidden=false},(REST1+.8)*1000);
 startLower()}
Promise.all([document.fonts.load("700 20px 'Mona Sans'"),document.fonts.load("500 12px 'Geist Mono'")]).catch(()=>{}).then(init);
