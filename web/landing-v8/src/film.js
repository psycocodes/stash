// stash landing, dark iteration B: "The long shot".
// One scroll-driven camera move. The 3D stash arrow starts so close it fills the screen. Pull back and there is a
// row of downloader sites, one per site. The camera whips round, and the arrow goes through every one of them.
// Then the camera rises and the scene turns into a thin-line drawing of what stash is underneath. Last, the arrow
// turns and comes straight at you. Below the film the page is One arrow's, in the dark.
import {T,clamp,lerp,sstep,eio,eout,ein,eout5,renderer as mkRenderer,studio,makeArrow,threadTube,holeMark,toScreen,RoundedBoxGeometry} from './cine.js';
import {startLower,sound} from './lower.js';
const S=window.STASH,RM=S.RM;
const film=document.getElementById('film'),stick=film.querySelector('.stick'),cv=document.getElementById('scene');
const caps=[...document.querySelectorAll('.cap')],rail=[...document.querySelectorAll('#rail i')],fade=document.getElementById('fade');
const notes=[...document.querySelectorAll('.note3')],ticks=[...document.querySelectorAll('#ticks li')];
const phone=()=>innerWidth<760;

// six sites, six separate downloaders
const SITES=[
 {k:'YouTube',col:'#E0362C',fg:'#fff',p:[1.5,.5,-12]},{k:'X',col:'#E7E7E2',fg:'#111',p:[-1.6,-.4,-20]},
 {k:'Pinterest',col:'#D63A6E',fg:'#fff',p:[1.4,.4,-28]},{k:'Instagram',col:'#7C4DDB',fg:'#fff',p:[-1.5,-.3,-36]},
 {k:'Reddit',col:'#FF5A1F',fg:'#fff',p:[1.3,.5,-44]},{k:'SoundCloud',col:'#F0A21F',fg:'#111',p:[-1.2,-.2,-52]}];
const NAMES={YouTube:'a YouTube downloader',X:'an X video saver',Pinterest:'a Pinterest downloader',Instagram:'an Instagram saver',Reddit:'a Reddit video saver',SoundCloud:'a SoundCloud to MP3 site'};
const A0=new T.Vector3(0,0,0),Z=new T.Vector3(0,.4,-62);
const TW=4.2,TH=3.0;

let r,scene,cam,arrow,curve,LEN,tube,tiles=[],uT=[],W=0,H=0,wire,dots,grid,bursts=[];
function tileTex(s){const c=document.createElement('canvas');c.width=840;c.height=600;const x=c.getContext('2d');
 x.fillStyle=s.col;x.beginPath();x.roundRect(0,0,840,600,44);x.fill();
 x.fillStyle=s.fg;x.globalAlpha=.75;x.font='600 30px "Geist Mono",monospace';x.fillText(NAMES[s.k].toUpperCase(),56,92);x.globalAlpha=1;
 // a paste box and a big button: what every one of these sites looked like
 x.fillStyle=s.fg==='#fff'?'rgba(255,255,255,.95)':'rgba(17,17,17,.9)';x.beginPath();x.roundRect(56,170,728,96,18);x.fill();
 x.fillStyle=s.fg==='#fff'?'#9a9a94':'#8c8c86';x.font='500 32px "Geist Mono",monospace';x.fillText('Paste the link here',88,230);
 x.fillStyle=s.fg==='#fff'?'#111':'#fff';x.beginPath();x.roundRect(56,306,728,112,56);x.fill();
 x.fillStyle=s.fg==='#fff'?'#fff':'#111';x.font='700 44px "Mona Sans",system-ui,sans-serif';x.textAlign='center';x.fillText('DOWNLOAD',420,378);x.textAlign='left';
 x.fillStyle=s.fg;x.globalAlpha=.55;x.font='500 26px "Geist Mono",monospace';x.fillText('MP4  ·  720P  ▾',56,500);x.fillText('1 of 6',660,500);x.globalAlpha=1;
 const t=new T.CanvasTexture(c);t.colorSpace=T.SRGBColorSpace;t.anisotropy=8;return t}

function setup(){
 r=mkRenderer(cv,{maxDpr:phone()?1.6:2});scene=new T.Scene();scene.background=new T.Color(0x0A0A0B);scene.fog=new T.Fog(0x0A0A0B,30,110);
 scene.environment=studio(r);
 cam=new T.PerspectiveCamera(34,1,.05,400);
 const key=new T.DirectionalLight(0xffffff,1.9);key.position.set(-5,8,10);scene.add(key);
 const rim=new T.DirectionalLight(0xaab8ff,.6);rim.position.set(6,3,-20);scene.add(rim);scene.add(new T.AmbientLight(0xffffff,.2));
 const pts=[A0,new T.Vector3(.4,.3,-6),...SITES.map(s=>new T.Vector3(...s.p)),new T.Vector3(-.3,.3,-57),Z];
 curve=new T.CatmullRomCurve3(pts,false,'centripetal');LEN=curve.getLength();
 const N=2000,samp=[...Array(N+1)].map((_,i)=>curve.getPointAt(i/N));
 uT=SITES.map(s=>{const c=new T.Vector3(...s.p);let bi=0,bd=1e9;samp.forEach((q,i)=>{const d=q.distanceToSquared(c);if(d<bd){bd=d;bi=i}});return bi/N});
 tube=threadTube(curve,{radius:.03,segs:1600});scene.add(tube);
 const geo=new RoundedBoxGeometry(TW,TH,.14,4,.06);
 // the thin-line drawing: a box around each tile, a small square at each corner, and a floor grid
 const lineMat=new T.LineBasicMaterial({color:0xEDEDE8,transparent:true,opacity:.0,depthWrite:false});
 const wpos=[],dpos=[];
 SITES.forEach((s,i)=>{const side=new T.MeshPhysicalMaterial({color:s.col,roughness:.42,clearcoat:.6,clearcoatRoughness:.2,envMapIntensity:.8,transparent:true});
  const face=new T.MeshPhysicalMaterial({map:tileTex(s),roughness:.45,clearcoat:.5,clearcoatRoughness:.25,envMapIntensity:.6,transparent:true});
  const m=new T.Mesh(geo,[side,side,side,side,face,side]);const g=new T.Group();g.add(m);g.position.set(...s.p);
  const tan=curve.getTangentAt(uT[i]);g.lookAt(g.position.clone().sub(tan));g.rotateZ((i%2?1:-1)*.06);
  const hf=holeMark(.33,0x050505);hf.position.z=.075;hf.scale.setScalar(.001);g.add(hf);const hb=holeMark(.33,0x050505);hb.position.z=-.075;hb.rotation.y=Math.PI;hb.scale.setScalar(.001);g.add(hb);
  scene.add(g);tiles.push({g,m,mats:[side,face],hit:-1,holes:[hf,hb],base:g.position.clone(),q0:g.quaternion.clone()});
  // the drawing box, in world space, a little bigger than the tile
  const bx=new T.Box3().setFromCenterAndSize(new T.Vector3(),new T.Vector3(TW+.5,TH+.5,1.2));const cs=[];
  for(const X of [bx.min.x,bx.max.x])for(const Y of [bx.min.y,bx.max.y])for(const Zz of [bx.min.z,bx.max.z])cs.push(new T.Vector3(X,Y,Zz).applyQuaternion(g.quaternion).add(g.position));
  const E=[[0,1],[2,3],[4,5],[6,7],[0,2],[1,3],[4,6],[5,7],[0,4],[1,5],[2,6],[3,7]];E.forEach(([a,b])=>wpos.push(cs[a].x,cs[a].y,cs[a].z,cs[b].x,cs[b].y,cs[b].z));
  cs.forEach(c=>dpos.push(c.x,c.y,c.z))});
 // a long line along the path's floor, with ticks
 for(let z=6;z>=-70;z-=4){wpos.push(-7,-3,z,7,-3,z)}wpos.push(-7,-3,6,-7,-3,-70,7,-3,6,7,-3,-70,0,-3,6,0,-3,-70);
 for(let z=6;z>=-70;z-=8){dpos.push(-7,-3,z,7,-3,z,0,-3,z)}
 const wg=new T.BufferGeometry();wg.setAttribute('position',new T.Float32BufferAttribute(wpos,3));wire=new T.LineSegments(wg,lineMat);wire.frustumCulled=false;scene.add(wire);
 const sq=document.createElement('canvas');sq.width=sq.height=32;const sx=sq.getContext('2d');sx.fillStyle='#0A0A0B';sx.fillRect(4,4,24,24);sx.strokeStyle='#EDEDE8';sx.lineWidth=3;sx.strokeRect(5.5,5.5,21,21);
 const dg=new T.BufferGeometry();dg.setAttribute('position',new T.Float32BufferAttribute(dpos,3));
 dots=new T.Points(dg,new T.PointsMaterial({size:8,sizeAttenuation:false,map:new T.CanvasTexture(sq),transparent:true,opacity:0,depthWrite:false,alphaTest:.05}));dots.frustumCulled=false;scene.add(dots);
 arrow=makeArrow({cube:.42});scene.add(arrow.outer);
 const bg=new T.BoxGeometry(.18,.18,.18);
 SITES.forEach((s,i)=>{const im=new T.InstancedMesh(bg,new T.MeshStandardMaterial({color:s.col,roughness:.5}),26);im.count=0;im.frustumCulled=false;scene.add(im);
  bursts.push({im,v:[...Array(26)].map(()=>new T.Vector3((Math.random()-.5)*6,(Math.random()-.25)*5,2+Math.random()*5)),s:[...Array(26)].map(()=>.4+Math.random())})})}

/* ---------------------------------------------------------------- scroll to story */
// the film is one number, p, from 0 to 1. Each stretch moves at its own speed
const C={hero:.13,whip:.21,run0:.23,run1:.58,draw:.76,rush:.93};
function uAt(p){if(p<C.run0)return 0;if(p>=C.run1)return 1;
 // fast between tiles, slow going through them
 const k=(p-C.run0)/(C.run1-C.run0);const n=SITES.length;const stops=[0,...uT,1];const seg=1/(n+1);const i=Math.min(n,Math.floor(k/seg));const f=(k-i*seg)/seg;
 const a=stops[i],b=stops[i+1];const ga=i===0?0:.006,gb=i===n?0:.006;// a little either side of each tile
 if(f<.62){const e=ein(f/.62);return lerp(a+ga,b-gb,e*.94+(f/.62)*.06)}return lerp(b-gb,b+gb,(f-.62)/.38)}

const Y=new T.Vector3(0,1,0),tq=new T.Quaternion(),faceObj=new T.Object3D();const follow={p:new T.Vector3(),l:new T.Vector3(),ok:false};
let mx=0,my=0,smx=0,smy=0;
function viewOff(){cam.clearViewOffset();if(phone())cam.setViewOffset(W,H,0,H*.2,W,H);else cam.setViewOffset(W,H,-W*(innerWidth<1100?.1:.2),0,W,H)}

function render(p,now){const u=uAt(p);const pos=curve.getPointAt(u),tan=curve.getTangentAt(Math.min(u,.999));
 // arrow
 const q=new T.Quaternion();// upright, face to camera
 const tip=sstep((p-C.hero)/(C.whip-C.hero));tq.setFromUnitVectors(Y,tan);q.slerp(tq,tip);
 if(tip>0&&p<C.run1+.03){const roll=new T.Quaternion().setFromAxisAngle(tan,(p-C.hero)*16);q.premultiply(roll)}
 let apos=pos.clone();
 // the end: turn to face you and come at you
 const turn=sstep((p-C.draw+.02)/.06);const rush=clamp((p-C.draw)/(C.rush-C.draw-.03));
 if(turn>0){faceObj.position.copy(apos);faceObj.lookAt(cam.position);faceObj.rotateY(-.25*(1-rush));q.slerp(faceObj.quaternion,turn)}
 arrow.outer.position.copy(apos);arrow.outer.quaternion.copy(q);
 const idle=1-tip;arrow.inner.rotation.set(Math.sin(now/1600)*.06*idle,Math.sin(now/1200)*.35*idle+smx*.5*idle,0);
 tube.grow(Math.max(0,u-1.15/LEN));
 // tiles: hit, knocked back, and the arrow's shape left in them
 tiles.forEach((tl,i)=>{const hit=u>=uT[i];if(hit&&tl.hit<0){tl.hit=p;tl.ht=now;if(sound.on&&sound.tick)sound.tick();ticks[i]&&ticks[i].classList.add('on')}if(!hit&&tl.hit>=0){tl.hit=-1;ticks[i]&&ticks[i].classList.remove('on')}
  const k=tl.hit<0?0:clamp((u-uT[i])*LEN/9);tl.holes.forEach(h=>h.scale.setScalar(tl.hit<0?.001:Math.max(.001,clamp((u-uT[i])*LEN/1.2))));
  tl.g.position.copy(tl.base);tl.g.position.y+=-k*k*2.4+Math.sin(now/2000+i)*.05;tl.g.quaternion.copy(tl.q0);tl.g.rotateX(-k*.5);tl.g.rotateZ((i%2?1:-1)*k*.25);
  // in the drawing they fade back to outlines
  const ghost=sstep((p-C.run1)/(C.draw-C.run1-.04));tl.mats.forEach(m=>{m.opacity=1-ghost*.86});
  const b=bursts[i];const bk=tl.hit<0?9:(u-uT[i])*LEN/14;if(bk>1){b.im.count=0}else{b.im.count=26;const M=new T.Matrix4(),qq=new T.Quaternion(),side=new T.Vector3(1,0,0),dir=curve.getTangentAt(uT[i]);const o=curve.getPointAt(Math.min(1,uT[i]+.2/LEN));
   for(let j=0;j<26;j++){const v=b.v[j],tt=bk*1.6;const pp=o.clone().addScaledVector(side,v.x*tt).addScaledVector(Y,v.y*tt-5*tt*tt).addScaledVector(dir,v.z*tt);const s=b.s[j]*(1-bk);qq.setFromEuler(new T.Euler(tt*v.x,tt*v.y,0));M.compose(pp,qq,new T.Vector3(s,s,s));b.im.setMatrixAt(j,M)}b.im.instanceMatrix.needsUpdate=true}});
 const lines=.1+.9*sstep((p-C.run1)/(C.draw-C.run1-.06))*(1-sstep((p-C.draw-.06)/.06));wire.material.opacity=.07+.38*(lines-.1)/.9;dots.material.opacity=.15+.85*(lines-.1)/.9;
 camera(p,{pos:apos,tan,u},now);
 r.render(scene,cam);overlays(p,apos)}

function camera(p,ap,now){let pos,at,fov=34;const ph=phone();
 // close up: the arrow fills most of the screen; scrolling pulls back slowly and the row of sites appears behind it
 const heroPos=k=>new T.Vector3(lerp(.5,1.6,k),lerp(.55,1.4,k),lerp(ph?7.4:5.1,ph?14:11,k));
 if(p<C.hero){const k=eio(p/C.hero);pos=heroPos(k);at=new T.Vector3(lerp(0,-.2,k),lerp(ph?-.2:.42,-.1,k),lerp(0,-14,k));fov=ph?46:lerp(34,38,k);
  pos.x+=smx*.6;pos.y-=smy*.4}
 else if(p<C.run0){// the whip: swing round behind it, fast
  const k=eio((p-C.hero)/(C.run0-C.hero));const a=lerp(0,-Math.PI*.82,k);const d=lerp(11,8.4,k);
  pos=new T.Vector3(Math.sin(a)*d-k*3.8,lerp(1.4,3.1,k),Math.cos(a)*d);at=new T.Vector3(0,0,lerp(-14,-8,k));fov=lerp(38,48,k);follow.ok=false}
 else if(p<C.run1+.005){// the chase: behind, above and to one side; wider when it is fast
  const want=ap.pos.clone().addScaledVector(ap.tan,-8.4).addScaledVector(Y,2.8).addScaledVector(new T.Vector3(1,0,0),-3.8);const wl=ap.pos.clone().addScaledVector(ap.tan,5);
  if(!follow.ok){follow.p.copy(want);follow.l.copy(wl);follow.ok=true}follow.p.lerp(want,.2);follow.l.lerp(wl,.25);pos=follow.p.clone();at=follow.l.clone();
  const sp=(uAt(p+.002)-uAt(p))/.002;fov=lerp(40,54,clamp(sp/9));if(ph)fov+=6}
 else if(p<C.draw){// rise into the drawing: high, looking down the whole row
  const k=eio((p-C.run1)/(C.draw-C.run1));const top=new T.Vector3(ph?11:16,ph?26:21,-14),tat=new T.Vector3(0,-1,-38);
  pos=new T.Vector3().lerpVectors(follow.p,top,k);at=new T.Vector3().lerpVectors(follow.l,tat,k);fov=lerp(48,ph?44:34,k)}
 else{// it turns and comes at you
  const k=clamp((p-C.draw)/(C.rush-C.draw));const top=new T.Vector3(ph?11:16,ph?26:21,-14),tat=new T.Vector3(0,-1,-38);
  const low=new T.Vector3(ph?1.2:2.6,1.6,-44),lat=Z.clone();pos=new T.Vector3().lerpVectors(top,low,eio(clamp(k*1.6)));at=new T.Vector3().lerpVectors(tat,lat,eio(clamp(k*1.6)));fov=lerp(ph?44:34,ph?50:40,eio(k))}
 cam.position.copy(pos);cam.lookAt(at);cam.fov=fov;cam.updateProjectionMatrix();
 // the rush: in the last part, the arrow leaves the end of the row and flies to just in front of the lens
 if(p>C.draw){const k=clamp((p-C.draw-.03)/(C.rush-C.draw-.04));if(k>0){const e=Math.pow(k,2.6);const dir=cam.getWorldDirection(new T.Vector3());
   const near=cam.position.clone().addScaledVector(dir,1.45).add(new T.Vector3(0,-.05,0));arrow.outer.position.lerpVectors(Z,near,e)}}}

function overlays(p,apos){
 // captions: each has its own stretch of the film
 caps.forEach(c=>{const a=+c.dataset.a,b=+c.dataset.b;const o=sstep((p-a)/.025)*(1-sstep((p-b+.025)/.025));c.style.opacity=o;c.style.visibility=o<.01?'hidden':'visible';c.style.transform=`translate3d(0,${(1-o)*14}px,0)`});
 const ch=[0,C.hero,C.run0,C.run1,C.draw].filter(x=>p>=x-.001).length-1;rail.forEach((d,i)=>d.classList.toggle('on',i<=ch));
 // the drawing's notes sit on points of the scene
 const nv=sstep((p-C.run1-.08)/.05)*(1-sstep((p-C.draw+.01)/.03));
 notes.forEach((n,i)=>{const at=n.dataset.at.split(',').map(Number);const s=toScreen(new T.Vector3(...at),cam,W,H);n.style.opacity=nv;n.style.transform=`translate3d(${s.x}px,${s.y}px,0)`;n.style.visibility=nv<.01?'hidden':'visible'});
 // the end: the arrow's white face fills the screen, then the page
 const f=sstep((p-C.rush+.03)/.05);fade.style.opacity=f}

/* ---------------------------------------------------------------- run */
let target=0,cur=0,raf=0,vis=true;
function readScroll(){const rc=film.getBoundingClientRect();const total=film.offsetHeight-innerHeight;target=clamp(-rc.top/Math.max(1,total))}
function size(){W=stick.clientWidth;H=stick.clientHeight;r.setSize(W,H,false);cam.aspect=W/H;viewOff();cam.updateProjectionMatrix()}
function loop(now){raf=requestAnimationFrame(loop);if(!vis)return;readScroll();
 // ease toward where the scroll is, so the camera has weight
 const d=target-cur;cur+=d*(Math.abs(d)>.08?.14:.085);if(window.__fp!=null)cur=window.__fp;
 smx+=(mx-smx)*.04;smy+=(my-smy)*.04;render(cur,now)}
S.threadStart=()=>{const rc=film.getBoundingClientRect();return{x:phone()?11:innerWidth*.5,y:rc.bottom+scrollY-1}};
S.heroBottom=()=>film.getBoundingClientRect().bottom+scrollY;
window.__seekp=p=>{tiles.forEach(t=>t.hit=-1);follow.ok=false;window.__fp=p};
async function init(){if(!S.webgl()){document.documentElement.classList.add('nogl');startLower();return}
 setup();size();addEventListener('resize',()=>{size();if(RM)still()});
 addEventListener('pointermove',e=>{mx=e.clientX/innerWidth-.5;my=e.clientY/innerHeight-.5},{passive:true});
 new IntersectionObserver(es=>{vis=es[0].isIntersecting},{threshold:0}).observe(film);
 if(RM){still();startLower();return}
 raf=requestAnimationFrame(loop);startLower()}
// reduced motion: no pinning, one still frame of the drawing, the words as plain text
function still(){follow.p.set(6,3,-50);follow.l.set(0,0,-55);render(.69,0)}
Promise.all([document.fonts.load("700 20px 'Mona Sans'"),document.fonts.load("500 12px 'Geist Mono'")]).catch(()=>{}).then(init);
