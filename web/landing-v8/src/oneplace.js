// stash landing, "One place, threaded": one glossy black folder in front of giant type.
// Red threads reach in from every edge of the screen, one per site, and each draws a file along it into the folder.
import {BoxGeometry,BackSide,WebGLRenderer,Scene,PerspectiveCamera,Group,Mesh,Shape,ExtrudeGeometry,MeshPhysicalMaterial,MeshBasicMaterial,
 PlaneGeometry,CanvasTexture,SRGBColorSpace,PMREMGenerator,DirectionalLight,AmbientLight,Vector3,MathUtils,
 ACESFilmicToneMapping,LinearFilter,Color,CatmullRomCurve3} from 'three';
import {RoundedBoxGeometry} from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';
import {Line2} from 'three/examples/jsm/lines/Line2.js';
import {LineMaterial} from 'three/examples/jsm/lines/LineMaterial.js';
import {LineGeometry} from 'three/examples/jsm/lines/LineGeometry.js';

const S=window.STASH,RM=S.RM;
const host=document.getElementById('stage'),tagsEl=document.getElementById('tags');
const nowEl=document.getElementById('now'),cntEl=document.getElementById('count');
const phone=()=>innerWidth<760;
let renderer=null;
try{renderer=new WebGLRenderer({antialias:true,alpha:true,powerPreference:'high-performance'})}catch(e){renderer=null}
if(!renderer||!renderer.capabilities.isWebGL2)document.documentElement.classList.add('nogl');else start();

function start(){
renderer.setPixelRatio(Math.min(devicePixelRatio,phone()?2:1.75));renderer.setClearColor(0,0);
renderer.toneMapping=ACESFilmicToneMapping;renderer.toneMappingExposure=1.05;
host.appendChild(renderer.domElement);renderer.domElement.setAttribute('aria-hidden','true');
const scene=new Scene();const pm=new PMREMGenerator(renderer);
// a small photo studio for reflections: dim walls and soft boxes, so the black folder shows long clean highlights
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
{const c=document.createElement('canvas');c.width=512;c.height=360;const x=c.getContext('2d');
 let g=x.createLinearGradient(0,0,0,360);g.addColorStop(0,'rgba(255,255,255,.16)');g.addColorStop(.05,'rgba(255,255,255,.07)');g.addColorStop(.42,'rgba(255,255,255,0)');x.fillStyle=g;x.fillRect(0,0,512,360);
 g=x.createLinearGradient(60,0,330,360);g.addColorStop(.35,'rgba(255,255,255,0)');g.addColorStop(.5,'rgba(255,255,255,.07)');g.addColorStop(.62,'rgba(255,255,255,0)');x.fillStyle=g;x.fillRect(0,0,512,360);
 x.fillStyle='rgba(255,255,255,.35)';x.fillRect(14,1,484,2);
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;
 const gl=new Mesh(new PlaneGeometry(W-.1,FH-.1),new MeshBasicMaterial({map:t,transparent:true,depthWrite:false,toneMapped:false}));gl.position.z=D+.03;front.add(gl)}
// the real stash mark on the front: ten small raised squares, the tips a little dimmer, as in the app icon
{const g=new RoundedBoxGeometry(.105,.105,.04,2,.02);const lit=new MeshBasicMaterial({color:0xF2F2F0,toneMapped:false}),dim=new MeshBasicMaterial({color:0xB9B9B4,toneMapped:false});
 for(const [c,y,a] of S.MARK){const d=new Mesh(g,a<1?dim:lit);d.position.set(W/2-.66+c*.125,FH/2-.4-y*.125,D+.045);front.add(d)}}
const sh=document.createElement('canvas');sh.width=sh.height=128;{const x=sh.getContext('2d');const g=x.createRadialGradient(64,64,0,64,64,64);g.addColorStop(0,'rgba(20,18,14,.5)');g.addColorStop(.55,'rgba(20,18,14,.16)');g.addColorStop(1,'rgba(20,18,14,0)');x.fillStyle=g;x.fillRect(0,0,128,128)}
const shadow=new Mesh(new PlaneGeometry(6.2,1.6),new MeshBasicMaterial({map:new CanvasTexture(sh),transparent:true,depthWrite:false,toneMapped:false}));shadow.rotation.x=-Math.PI/2;scene.add(shadow);

// one thread per site, each reaching in from a different edge
const SITES=[
 {site:'reddit.com',k:'video',img:'lagoon',dur:'0:58',folder:'Reddit',w:1.5,h:.85,ang:198},
 {site:'youtube.com',k:'video',img:'ocean',dur:'3:42',folder:'YouTube',w:1.5,h:.85,ang:166},
 {site:'pinterest.com',k:'photo',img:'forest',folder:'Pinterest',w:.9,h:1.18,ang:128},
 {site:'x.com',k:'post',img:'ink',folder:'X',w:1.05,h:1.12,ang:92},
 {site:'soundcloud.com',k:'audio',img:'aurora',folder:'Music',w:1,h:1,ang:46},
 {site:'instagram.com',k:'photo',img:'glass',folder:'Instagram',w:.92,h:1.15,ang:4}];
const PHONE_SET=[1,3,5];
const imgs={};const loadImg=n=>imgs[n]||(imgs[n]=new Promise(r=>{const i=new Image();i.onload=()=>r(i);i.onerror=()=>r(null);i.src='img/'+n+'.webp'}));
function cover(x,img,dx,dy,dw,dh){if(!img){x.fillStyle='#bbb';x.fillRect(dx,dy,dw,dh);return}const s=Math.max(dw/img.width,dh/img.height);const w=img.width*s,h=img.height*s;x.drawImage(img,dx+(dw-w)/2,dy+(dh-h)/2,w,h)}
async function tex(K){const img=await loadImg(K.img);const sc=220,Wp=Math.round(K.w*sc),Hp=Math.round(K.h*sc);const c=document.createElement('canvas');c.width=Wp*2;c.height=Hp*2;const x=c.getContext('2d');x.scale(2,2);
 const mono='500 9.5px "Azeret Mono",monospace';x.save();x.beginPath();x.roundRect(0,0,Wp,Hp,10);x.clip();
 if(K.k==='post'){x.fillStyle='#fbfaf7';x.fillRect(0,0,Wp,Hp);x.fillStyle='#d8d5cd';x.beginPath();x.arc(20,20,9,0,7);x.fill();x.fillStyle='#111';x.font='650 11px Archivo,sans-serif';x.fillText('someone',35,18);
  x.fillStyle='#8b877e';x.font=mono;x.fillText('@'+K.site,35,30);x.fillStyle='#2a2925';x.fillRect(12,44,Wp-30,4);x.fillRect(12,54,Wp-70,4);x.save();x.beginPath();x.roundRect(12,68,Wp-24,Hp-80,7);x.clip();cover(x,img,12,68,Wp-24,Hp-80);x.restore()}
 else{cover(x,img,0,0,Wp,Hp);const g=x.createLinearGradient(0,Hp*.5,0,Hp);g.addColorStop(0,'#0000');g.addColorStop(1,'#0008');x.fillStyle=g;x.fillRect(0,0,Wp,Hp);
  if(K.k==='video'){x.fillStyle='#fffffff2';x.beginPath();x.arc(Wp/2,Hp/2,16,0,7);x.fill();x.fillStyle='#111';x.beginPath();x.moveTo(Wp/2-4,Hp/2-7);x.lineTo(Wp/2+8,Hp/2);x.lineTo(Wp/2-4,Hp/2+7);x.fill();
   x.fillStyle='#000a';x.beginPath();x.roundRect(Wp-42,Hp-24,34,15,4);x.fill();x.fillStyle='#fff';x.font=mono;x.fillText(K.dur,Wp-38,Hp-13)}
  if(K.k==='audio'){x.fillStyle='#fff';for(let i=0;i<30;i++){const v=.25+.75*Math.abs(Math.sin(i*1.7)*Math.cos(i*.37));const bh=v*30;x.fillRect(14+i*((Wp-28)/30),Hp-20-bh,(Wp-28)/30-2,bh)}}}
 x.restore();
 // the punched hole the thread runs through
 x.fillStyle='#ECEAE4';x.beginPath();x.arc(Wp/2,9,4.2,0,7);x.fill();x.strokeStyle='#0000002e';x.lineWidth=1;x.stroke();
 x.strokeStyle='#0000001a';x.beginPath();x.roundRect(.5,.5,Wp-1,Hp-1,10);x.stroke();
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.minFilter=LinearFilter;t.generateMipmaps=false;t.anisotropy=4;return t}

// papers already inside: their top edges peek out
async function fill(){const P=[['ocean',.2,-.02,.92],['forest',-.6,.06,.96],['aurora',.85,-.06,.9],['glass',-1.05,.02,.88]];
 for(const [n,xx,rz,s] of P){const img=await loadImg(n);const c=document.createElement('canvas');c.width=240;c.height=320;const x=c.getContext('2d');x.beginPath();x.roundRect(0,0,240,320,14);x.clip();cover(x,img,0,0,240,320);
  const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;const m=new Mesh(new PlaneGeometry(1.2*s,1.6*s),new MeshBasicMaterial({map:t,transparent:true,toneMapped:false}));
  m.position.set(xx,H/2-.8*s+.02,-.1+papers.children.length*.05);m.rotation.z=rz;papers.add(m)}}

const lineMat=new LineMaterial({color:0xC9281D,linewidth:1.7,worldUnits:false,transparent:true,opacity:1,depthTest:true});
const threads=[];let VIEW={x:8,y:4.5};
// where the thread starts, from the edge of what the camera sees, and how it curves down into the folder's mouth
function curveFor(T,i,t,n){const ph=phone();const a=MathUtils.degToRad(T.ang+Math.sin(t*.25+i*1.3)*1.2);
 const sx=Math.cos(a)*VIEW.x*1.12,sy=Math.sin(a)*VIEW.y*1.12+(ph?.5:.2);
 const ex=n>1?(i/(n-1)-.5)*(ph?1.5:2.1):0,top=H/2+.95+Math.abs(ex)*.12;
 const lift=.9+.35*Math.abs(Math.cos(a));
 const m1=new Vector3(sx*.52+ex*1.3*.48,sy*.52+top*.48+lift,.1+Math.sin(t*.4+i)*.05);
 return new CatmullRomCurve3([new Vector3(sx,sy,-.3),m1,new Vector3(ex*1.25,top,.2),new Vector3(ex,H/2-.12,.06),new Vector3(ex,H/2-1.3,.06)],false,'centripetal')}
async function makeThreads(){await document.fonts.ready;await fill();const set=phone()?PHONE_SET:[0,1,2,3,4,5];
 for(let i=0;i<set.length;i++){const T=SITES[set[i]];const geo=new LineGeometry();const line=new Line2(geo,lineMat);line.renderOrder=1;scene.add(line);
  const m=new Mesh(new PlaneGeometry(T.w,T.h),new MeshBasicMaterial({map:await tex(T),transparent:true,toneMapped:false,side:2,opacity:1}));m.geometry.translate(0,-T.h/2+.04,0);scene.add(m);
  const tag=document.createElement('span');tag.className='tag';tag.innerHTML=`<i></i>${T.site}`;tagsEl.appendChild(tag);
  threads.push({T,line,geo,m,tag,u:-.1-((i*3)%set.length)*.3,speed:.19+((i*37)%5)*.012,curve:null})}}

let count=0;
function file(T){count++;if(cntEl)cntEl.textContent=count;if(nowEl){nowEl.innerHTML=`<b>${T.k}</b> from ${T.site} <span>→ Vault/${T.folder}</span>`;nowEl.classList.remove('pop');void nowEl.offsetWidth;nowEl.classList.add('pop')}}

let pitchT=0,yawT=0;
addEventListener('pointermove',e=>{if(e.pointerType==='mouse'){pitchT=(e.clientY/innerHeight-.5)*.08;yawT=(e.clientX/innerWidth-.5)*.12}},{passive:true});
function resize(){const w=host.clientWidth,h=host.clientHeight;renderer.setSize(w,h,false);cam.aspect=w/h;const ph=w<760;cam.fov=ph?40:(w/h<1.25?36:28);
 cam.position.set(0,ph?.9:.7,ph?14.5:13.6);cam.lookAt(0,ph?-.9:-.35,0);cam.updateProjectionMatrix();const s=ph?.9:1;folder.scale.setScalar(s);shadow.scale.setScalar(s);shadow.position.set(0,-(H/2+.55)*s,0);
 folder.position.y=ph?-.3:0;lineMat.resolution.set(w,h);
 const dist=cam.position.z;VIEW.y=Math.tan(MathUtils.degToRad(cam.fov/2))*dist;VIEW.x=VIEW.y*cam.aspect}
addEventListener('resize',resize);resize();

const tmp=new Vector3(),tg=new Vector3(),proj=new Vector3();let openT=0,now=0;
function tick(dt){
 folder.rotation.set(.06+Math.sin(now*.5)*.012+pitchT,-.12+Math.sin(now*.3)*.05+yawT,Math.sin(now*.4)*.01);folder.position.y=(phone()?-.3:0)+Math.sin(now*.8)*.04;
 folder.updateMatrixWorld();let entering=0;
 const w=host.clientWidth,h=host.clientHeight;
 for(const [i,th] of threads.entries()){const c=curveFor(th.T,i,now,threads.length);// thread ends live in the folder's own space
  const P=c.getSpacedPoints(70);const pos=[];for(const p of P){tmp.copy(p).applyMatrix4(folder.matrixWorld);pos.push(tmp.x,tmp.y,tmp.z)}th.geo.setPositions(pos);th.line.computeLineDistances();
  th.u+=dt*th.speed*(RM?0:1);if(th.u>1.06){th.u=-.12-Math.random()*.25;file(th.T)}
  const u=Math.max(0,Math.min(1,th.u));const k=.04+u*.86;c.getPointAt(k,tmp).applyMatrix4(folder.matrixWorld);th.m.position.copy(tmp);
  c.getTangentAt(k,tg);const ang=Math.atan2(tg.y,tg.x)+Math.PI/2;const settle=MathUtils.smoothstep(u,.62,.82);
  th.m.rotation.set(-.08*(1-settle),(-.35*Math.cos(th.T.ang*Math.PI/180))*(1-settle)+folder.rotation.y*settle,(ang*.25)*(1-settle)+Math.sin(now*1.3+i)*.04*(1-settle));
  const sc=(phone()?.5:.62)*(1-.25*settle);th.m.scale.setScalar(sc);
  th.m.material.opacity=th.u<0?0:Math.min(1,th.u*10)*(1-MathUtils.smoothstep(th.u,.96,1.04));
  if(u>.66&&u<1)entering=Math.max(entering,MathUtils.smoothstep(u,.66,.82)*(1-MathUtils.smoothstep(u,.95,1.02)));
  // the site's name sits where its thread comes in from the edge
  c.getPointAt(.1,proj).applyMatrix4(folder.matrixWorld).project(cam);const sx=(proj.x*.5+.5)*w,sy=(-proj.y*.5+.5)*h;
  const tw=th.tag.offsetWidth||90;const x=Math.max(12,Math.min(w-tw-12,sx-tw/2)),y=Math.max(64,Math.min(h-120,sy-30));th.tag.style.transform=`translate(${x}px,${y}px)`;th.tag.style.opacity=1}
 openT+=(entering-openT)*.12;hinge.rotation.x+=(.42*openT-hinge.rotation.x)*.18;
 renderer.render(scene,cam)}

let run=false,last=0;
function frame(ts){if(!run)return;requestAnimationFrame(frame);const dt=Math.min((ts-last)/1000||0,.05);last=ts;now+=dt;tick(dt)}
makeThreads().then(()=>{document.documentElement.classList.add('ready');
 if(RM){threads.forEach((th,i)=>th.u=.18+i*.12);now=2;tick(0);if(nowEl)nowEl.innerHTML='<b>video</b> from youtube.com <span>→ Vault/YouTube</span>';return}
 S.whenVisible(host,()=>{if(!run){run=true;last=performance.now();requestAnimationFrame(frame)}},()=>{run=false})});
}
