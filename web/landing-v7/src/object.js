// stash landing, final B ("One place"): one glossy folder on a light grid. Things from every site orbit it,
// and one at a time they fly in. The front of the folder opens to take each one. Drag to turn it.
import {BoxGeometry,BackSide,WebGLRenderer,Scene,PerspectiveCamera,Group,Mesh,Shape,ExtrudeGeometry,MeshPhysicalMaterial,MeshBasicMaterial,
 PlaneGeometry,CylinderGeometry,CanvasTexture,SRGBColorSpace,PMREMGenerator,DirectionalLight,AmbientLight,Vector3,MathUtils,
 ACESFilmicToneMapping,LinearFilter,Color} from 'three';

const S=window.STASH,RM=S.RM;
const host=document.getElementById('stage');
const nowEl=document.getElementById('now'),cntEl=document.getElementById('count');
const phone=()=>innerWidth<720;
let renderer;
try{renderer=new WebGLRenderer({antialias:true,alpha:true,powerPreference:'high-performance'})}catch(e){renderer=null}
if(!renderer||!renderer.capabilities.isWebGL2)document.documentElement.classList.add('nogl');else start();

function start(){
renderer.setPixelRatio(Math.min(devicePixelRatio,phone()?2:1.75));renderer.setClearColor(0,0);
renderer.toneMapping=ACESFilmicToneMapping;renderer.toneMappingExposure=1.05;
host.appendChild(renderer.domElement);renderer.domElement.setAttribute('aria-hidden','true');
const scene=new Scene();const pm=new PMREMGenerator(renderer);
// a small photo studio for reflections: dim walls and two soft boxes, so the black folder shows long clean highlights
{const st=new Scene();st.add(new Mesh(new BoxGeometry(30,30,30),new MeshBasicMaterial({color:0x2a2926,side:BackSide})));
 const box=(w,h,x,y,z,ry,rx,k)=>{const m=new Mesh(new PlaneGeometry(w,h),new MeshBasicMaterial({color:new Color(k,k,k*.98),side:2}));m.position.set(x,y,z);m.rotation.set(rx,ry,0);st.add(m)};
 box(12,5,-6,9,6,.6,-1.0,6);box(22,2.6,0,4.6,15,Math.PI,.15,2.4);box(1.4,14,10,1,3,-1.3,0,4.5);box(16,1.2,0,-2,12,0,.2,1.6);
 scene.environment=pm.fromScene(st,.02).texture}
const key=new DirectionalLight(0xffffff,.6);key.position.set(-4,6,5);scene.add(key);scene.add(new AmbientLight(0xffffff,.25));
const cam=new PerspectiveCamera(30,1,.1,100);

// the folder
const W=3.2,H=2.3,R=.16,TW=1.25,TH=.3,D=.07;
function rounded(w,h,r,tab){const s=new Shape();const x=-w/2,y=-h/2;s.moveTo(x+r,y);s.lineTo(x+w-r,y);s.quadraticCurveTo(x+w,y,x+w,y+r);s.lineTo(x+w,y+h-r);s.quadraticCurveTo(x+w,y+h,x+w-r,y+h);
 if(tab){const tx=x+TW;s.lineTo(tx+.22,y+h);s.quadraticCurveTo(tx+.08,y+h,tx,y+h+TH*.6);s.quadraticCurveTo(tx-.06,y+h+TH,tx-.2,y+h+TH);s.lineTo(x+r,y+h+TH);s.quadraticCurveTo(x,y+h+TH,x,y+h+TH-r)}
 else{s.lineTo(x+r,y+h);s.quadraticCurveTo(x,y+h,x,y+h-r)}
 s.lineTo(x,y+r);s.quadraticCurveTo(x,y,x+r,y);return s}
const ext={depth:D,bevelEnabled:true,bevelThickness:.025,bevelSize:.025,bevelSegments:4,curveSegments:14};
const ink=new MeshPhysicalMaterial({color:0x0d0e10,roughness:.5,metalness:0,clearcoat:1,clearcoatRoughness:.16,envMapIntensity:1});
const ink2=new MeshPhysicalMaterial({color:0x18191c,roughness:.42,metalness:0,clearcoat:1,clearcoatRoughness:.08,envMapIntensity:1});
const folder=new Group();scene.add(folder);
const back=new Mesh(new ExtrudeGeometry(rounded(W,H,R,true),ext),ink);back.position.z=-.22;folder.add(back);
const papers=new Group();folder.add(papers);
const hinge=new Group();hinge.position.set(0,-H/2,.2);folder.add(hinge);
const FH=H-.32;const front=new Mesh(new ExtrudeGeometry(rounded(W+.02,FH,R,false),ext),ink2);front.position.set(0,FH/2,0);hinge.add(front);
// a painted sheen on the front so it reads as gloss on every device
{const c=document.createElement('canvas');c.width=512;c.height=360;const x=c.getContext('2d');
 let g=x.createLinearGradient(0,0,0,360);g.addColorStop(0,'rgba(255,255,255,.16)');g.addColorStop(.05,'rgba(255,255,255,.07)');g.addColorStop(.42,'rgba(255,255,255,0)');x.fillStyle=g;x.fillRect(0,0,512,360);
 g=x.createLinearGradient(60,0,330,360);g.addColorStop(.35,'rgba(255,255,255,0)');g.addColorStop(.5,'rgba(255,255,255,.07)');g.addColorStop(.62,'rgba(255,255,255,0)');x.fillStyle=g;x.fillRect(0,0,512,360);
 x.fillStyle='rgba(255,255,255,.35)';x.fillRect(14,1,484,2);
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;
 const gl=new Mesh(new PlaneGeometry(W-.1,FH-.1),new MeshBasicMaterial({map:t,transparent:true,depthWrite:false,toneMapped:false}));gl.position.z=D+.03;front.add(gl)}
// the stash mark in small raised dots on the front
const dotG=new CylinderGeometry(.045,.045,.03,20);dotG.rotateX(Math.PI/2);
const dotM=new MeshBasicMaterial({color:0x9FF0E4,toneMapped:false});
for(const [c,y] of S.ARW){const d=new Mesh(dotG,dotM);d.position.set(W/2-.62+c*.12,FH/2-.42-y*.12,D+.04);front.add(d)}
// a soft shadow under it
const sh=document.createElement('canvas');sh.width=sh.height=128;{const x=sh.getContext('2d');const g=x.createRadialGradient(64,64,0,64,64,64);g.addColorStop(0,'rgba(20,18,14,.5)');g.addColorStop(.55,'rgba(20,18,14,.16)');g.addColorStop(1,'rgba(20,18,14,0)');x.fillStyle=g;x.fillRect(0,0,128,128)}
const shadow=new Mesh(new PlaneGeometry(6.2,1.6),new MeshBasicMaterial({map:new CanvasTexture(sh),transparent:true,depthWrite:false,toneMapped:false}));shadow.rotation.x=-Math.PI/2;scene.add(shadow);

// things from every site
const KINDS=[
 {k:'video',site:'youtube.com',w:1.5,h:.85,img:'ocean',dur:'3:42',folder:'YouTube'},
 {k:'photo',site:'pinterest.com',w:.9,h:1.18,img:'forest',folder:'Pinterest'},
 {k:'post',site:'x.com',w:1.05,h:1.12,img:'ink',folder:'X'},
 {k:'audio',site:'soundcloud.com',w:1,h:1,img:'aurora',folder:'Music'},
 {k:'gif',site:'giphy.com',w:.95,h:.95,img:'bokeh',folder:'GIFs'},
 {k:'video',site:'reddit.com',w:1.5,h:.85,img:'lagoon',dur:'0:58',folder:'Reddit'},
 {k:'photo',site:'instagram.com',w:.92,h:1.15,img:'glass',folder:'Instagram'},
 {k:'audio',site:'bandcamp.com',w:1,h:1,img:'ink',folder:'Music'},
 {k:'video',site:'vimeo.com',w:1.5,h:.85,img:'aurora',dur:'12:05',folder:'Vimeo'},
 {k:'video',site:'tiktok.com',w:.8,h:1.4,img:'glass',dur:'0:21',folder:'TikTok'},
 {k:'photo',site:'tumblr.com',w:.9,h:1.18,img:'bokeh',folder:'Tumblr'},
 {k:'post',site:'bsky.app',w:1.05,h:1.12,img:'lagoon',folder:'Bluesky'}];
const imgs={};const loadImg=n=>imgs[n]||(imgs[n]=new Promise(r=>{const i=new Image();i.onload=()=>r(i);i.onerror=()=>r(null);i.src='img/'+n+'.webp'}));
function cover(x,img,dx,dy,dw,dh){if(!img){x.fillStyle='#bbb';x.fillRect(dx,dy,dw,dh);return}const s=Math.max(dw/img.width,dh/img.height);const w=img.width*s,h=img.height*s;x.drawImage(img,dx+(dw-w)/2,dy+(dh-h)/2,w,h)}
async function tex(K){const img=await loadImg(K.img);const sc=220,Wp=Math.round(K.w*sc),Hp=Math.round(K.h*sc);const c=document.createElement('canvas');c.width=Wp*2;c.height=Hp*2;const x=c.getContext('2d');x.scale(2,2);
 const mono='500 9.5px "Azeret Mono",monospace';x.save();x.beginPath();x.roundRect(0,0,Wp,Hp,10);x.clip();
 if(K.k==='post'){x.fillStyle='#fbfaf7';x.fillRect(0,0,Wp,Hp);x.fillStyle='#d8d5cd';x.beginPath();x.arc(20,20,9,0,7);x.fill();x.fillStyle='#111';x.font='650 11px Archivo,sans-serif';x.fillText('someone',35,18);
  x.fillStyle='#8b877e';x.font=mono;x.fillText('@'+K.site,35,30);x.fillStyle='#2a2925';x.fillRect(12,44,Wp-30,4);x.fillRect(12,54,Wp-70,4);x.save();x.beginPath();x.roundRect(12,68,Wp-24,Hp-80,7);x.clip();cover(x,img,12,68,Wp-24,Hp-80);x.restore()}
 else{cover(x,img,0,0,Wp,Hp);const g=x.createLinearGradient(0,Hp*.5,0,Hp);g.addColorStop(0,'#0000');g.addColorStop(1,'#0008');x.fillStyle=g;x.fillRect(0,0,Wp,Hp);
  if(K.k==='video'){x.fillStyle='#fffffff2';x.beginPath();x.arc(Wp/2,Hp/2,16,0,7);x.fill();x.fillStyle='#111';x.beginPath();x.moveTo(Wp/2-4,Hp/2-7);x.lineTo(Wp/2+8,Hp/2);x.lineTo(Wp/2-4,Hp/2+7);x.fill();
   x.fillStyle='#000a';x.beginPath();x.roundRect(Wp-42,Hp-24,34,15,4);x.fill();x.fillStyle='#fff';x.font=mono;x.fillText(K.dur,Wp-38,Hp-13)}
  if(K.k==='audio'){x.fillStyle='#fff';for(let i=0;i<30;i++){const v=.25+.75*Math.abs(Math.sin(i*1.7)*Math.cos(i*.37));const bh=v*30;x.fillRect(14+i*((Wp-28)/30),Hp-20-bh,(Wp-28)/30-2,bh)}}
  if(K.k==='gif'){x.fillStyle='#fff';x.beginPath();x.roundRect(Wp-40,10,30,16,4);x.fill();x.fillStyle='#111';x.font='700 9.5px "Azeret Mono",monospace';x.fillText('GIF',Wp-35,21.5)}
  x.font=mono;const tw=x.measureText(K.site).width;x.fillStyle='#f4f2ecf0';x.beginPath();x.roundRect(8,8,tw+14,17,5);x.fill();x.fillStyle='#111';x.fillText(K.site,15,20)}
 x.restore();x.strokeStyle='#0000001a';x.lineWidth=1;x.beginPath();x.roundRect(.5,.5,Wp-1,Hp-1,10);x.stroke();
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.minFilter=LinearFilter;t.generateMipmaps=false;t.anisotropy=4;return t}

// papers already inside: their top edges peek out
async function fill(){const P=[['ocean',.2,-.02,.92],['forest',-.6,.06,.96],['aurora',.85,-.06,.9],['glass',-1.05,.02,.88]];
 for(const [n,xx,rz,s] of P){const img=await loadImg(n);const c=document.createElement('canvas');c.width=240;c.height=320;const x=c.getContext('2d');x.beginPath();x.roundRect(0,0,240,320,14);x.clip();cover(x,img,0,0,240,320);
  const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;const m=new Mesh(new PlaneGeometry(1.2*s,1.6*s),new MeshBasicMaterial({map:t,transparent:true,toneMapped:false}));
  m.position.set(xx,H/2-.8*s+.02,-.1+papers.children.length*.05);m.rotation.z=rz;papers.add(m)}}

const cards=[];const N=phone()?7:9;let orbitA=0;
const ORB=()=>phone()?{rx:2.35,rz:1.5,y:.35,tilt:.16}:{rx:5.5,rz:2.4,y:.3,tilt:.15};
async function makeCards(){await document.fonts.ready;await fill();
 for(let i=0;i<N;i++){const K=KINDS[i%KINDS.length];const m=new Mesh(new PlaneGeometry(K.w,K.h),new MeshBasicMaterial({map:await tex(K),transparent:true,toneMapped:false,side:2,opacity:1}));
  scene.add(m);cards.push({m,K,a:i/N*Math.PI*2,state:'orbit',t:0,fade:1})}}

let count=0;
function orbitPos(a,o,out){return out.set(Math.cos(a)*o.rx,o.y+Math.sin(a)*o.rz*Math.sin(o.tilt)*2.2,Math.sin(a)*o.rz)}
const tmp=new Vector3(),A=new Vector3(),Cc=new Vector3(),E=new Vector3();
let flying=null,openT=0,nextAt=1.2;
function launch(now){// pick the card nearest the back-top of the ring so it arcs over and drops in
 let best=null,bd=9;for(const c of cards){if(c.state!=='orbit'||c.fade<1)continue;const a=((c.a+orbitA)%(Math.PI*2)+Math.PI*2)%(Math.PI*2);const d=Math.abs(a-Math.PI*1.5);if(d<bd){bd=d;best=c}}
 if(!best)return;best.state='fly';best.t=0;best.from=best.m.position.clone();best.rot=best.m.rotation.clone();flying=best}
function file(c){count++;if(cntEl)cntEl.textContent=count;if(nowEl){nowEl.innerHTML=`<b>${c.K.k}</b> from ${c.K.site} <span>→ Vault/${c.K.folder}</span>`;nowEl.classList.remove('pop');void nowEl.offsetWidth;nowEl.classList.add('pop')}}

// drag to turn
let yaw=0,yawV=0,drag=false,lx=0,pitchT=0;
host.addEventListener('pointerdown',e=>{drag=true;lx=e.clientX;host.setPointerCapture(e.pointerId)});
host.addEventListener('pointermove',e=>{if(!drag)return;const dx=e.clientX-lx;lx=e.clientX;yawV=dx*.008;yaw+=yawV});
const end=()=>{drag=false};host.addEventListener('pointerup',end);host.addEventListener('pointercancel',end);
addEventListener('pointermove',e=>{if(e.pointerType==='mouse')pitchT=(e.clientY/innerHeight-.5)*.18},{passive:true});

function resize(){const w=host.clientWidth,h=host.clientHeight;renderer.setSize(w,h,false);cam.aspect=w/h;const ph=w<720;cam.fov=ph?38:(w/h<1.25?36:28);
 cam.position.set(0,ph?.9:.7,ph?14.5:13.6);cam.lookAt(0,ph?-1.25:-.35,0);cam.updateProjectionMatrix();const s=ph?.95:1;folder.scale.setScalar(s);shadow.scale.setScalar(s);shadow.position.set(0,-(H/2+.55)*s,0);
 folder.position.y=ph?-.15:0}
addEventListener('resize',resize);resize();

let run=false,last=0,now=0;
function frame(ts){if(!run)return;requestAnimationFrame(frame);const dt=Math.min((ts-last)/1000||0,.05);last=ts;now+=dt;tick(dt)}
function tick(dt){const o=ORB();
 if(!drag){yawV*=.94;yaw+=yawV;yaw+=(Math.sin(now*.35)*.22-.18-yaw)*.02}
 folder.rotation.set(.06+Math.sin(now*.6)*.015+pitchT*.4,yaw,Math.sin(now*.45)*.015);folder.position.y=(phone()?-.15:0)+Math.sin(now*.9)*.05;
 orbitA+=dt*.16;
 for(const c of cards){
  if(c.state==='orbit'){orbitPos(c.a+orbitA,o,tmp);c.m.position.copy(tmp);c.m.rotation.set(-.05,Math.sin(c.a+orbitA)*.0-((c.a+orbitA)%(Math.PI*2))*0+(-Math.cos(c.a+orbitA)*.45),Math.sin(c.a*3+now*.5)*.06);
   c.fade=Math.min(1,c.fade+dt*.8);c.m.material.opacity=c.fade;const sc=.62+.2*(1+Math.sin(c.a+orbitA))/2;c.m.scale.setScalar(sc*(phone()?.78:1))}
  else if(c.state==='fly'){c.t+=dt/1.25;const u=Math.min(c.t,1);const e=u<.5?2*u*u:1-Math.pow(-2*u+2,2)/2;
   A.copy(c.from);Cc.set(c.from.x*.35,(phone()?3.6:3.3),.9);E.set(folder.position.x,folder.position.y+.15,.05);
   const a1=1-e;c.m.position.set(a1*a1*A.x+2*a1*e*Cc.x+e*e*E.x,a1*a1*A.y+2*a1*e*Cc.y+e*e*E.y,a1*a1*A.z+2*a1*e*Cc.z+e*e*E.z);
   c.m.rotation.set(c.rot.x*(1-e),c.rot.y*(1-e)+yaw*e,c.rot.z*(1-e));c.m.scale.setScalar(MathUtils.lerp(c.m.scale.x,.55*(phone()?.8:1),.08));
   openT=Math.max(openT,MathUtils.smoothstep(u,.35,.75));
   if(u>.9)c.m.material.opacity=1-(u-.9)/.1;
   if(u>=1){c.state='orbit';c.fade=0;c.m.material.opacity=0;c.a=-orbitA+Math.PI*.5;file(c);flying=null;nextAt=now+(phone()?1.1:.9)}}}
 if(!flying&&now>nextAt)launch(now);
 // the front opens while something goes in, then shuts with a little bounce
 if(!flying)openT=Math.max(0,openT-dt*2.2);
 const target=.5*openT;hinge.rotation.x+=(target-hinge.rotation.x)*(flying?.2:.14);
 renderer.render(scene,cam)}

makeCards().then(()=>{document.documentElement.classList.add('ready');
 if(RM){tick(0);hinge.rotation.x=.14;for(const c of cards){c.fade=1;c.m.material.opacity=1}tick(0);if(nowEl)nowEl.innerHTML='<b>video</b> from youtube.com <span>→ Vault/YouTube</span>';return}
 S.whenVisible(host,()=>{if(!run){run=true;last=performance.now();requestAnimationFrame(frame)}},()=>{run=false})});
}
