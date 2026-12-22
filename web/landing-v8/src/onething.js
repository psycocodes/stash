// stash landing: "One thread, one place". One thread's story, sewn by the 3D stash arrow, told in One place's big
// type, with the glossy black folder as the place it all ends up. The folder appears three times: in the opening it
// takes in what the thread brings, in the Vault it fans out its tabs, and at the end it closes on the arrow itself.
import {WebGLRenderer,Scene,PerspectiveCamera,Group,Mesh,Shape,ExtrudeGeometry,MeshPhysicalMaterial,MeshBasicMaterial,MeshStandardMaterial,
 PlaneGeometry,BoxGeometry,BackSide,Color,DirectionalLight,AmbientLight,PMREMGenerator,ACESFilmicToneMapping,CanvasTexture,SRGBColorSpace,DoubleSide} from 'three';
import {RoundedBoxGeometry} from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';
const S=window.STASH,RM=S.RM;
S.THEME='light';S.DOCK='#dock';
const MARK=S.MARK;const clamp=(v,a=0,b=1)=>v<a?a:v>b?b:v;const sstep=k=>{k=clamp(k);return k*k*(3-2*k)};
const phone=()=>innerWidth<760;

const W=3.2,H=2.3,R=.16,TW=1.25,TH=.3,D=.07,FH=H-.32;
function rounded(w,h,r,tab){const s=new Shape();const x=-w/2,y=-h/2;s.moveTo(x+r,y);s.lineTo(x+w-r,y);s.quadraticCurveTo(x+w,y,x+w,y+r);s.lineTo(x+w,y+h-r);s.quadraticCurveTo(x+w,y+h,x+w-r,y+h);
 if(tab){const tx=x+TW;s.lineTo(tx+.22,y+h);s.quadraticCurveTo(tx+.08,y+h,tx,y+h+TH*.6);s.quadraticCurveTo(tx-.06,y+h+TH,tx-.2,y+h+TH);s.lineTo(x+r,y+h+TH);s.quadraticCurveTo(x,y+h+TH,x,y+h+TH-r)}
 else{s.lineTo(x+r,y+h);s.quadraticCurveTo(x,y+h,x,y+h-r)}
 s.lineTo(x,y+r);s.quadraticCurveTo(x,y,x+r,y);return s}
const imgs={};const loadImg=n=>imgs[n]||(imgs[n]=new Promise(r=>{const i=new Image();i.onload=()=>r(i);i.onerror=()=>r(null);i.src='img/'+n+'.webp'}));
function paperTex(img,label){const c=document.createElement('canvas');c.width=512;c.height=380;const x=c.getContext('2d');
 x.fillStyle='#F7F5F0';x.beginPath();x.roundRect(0,0,512,380,18);x.fill();
 if(label){// a tab with the folder's name
  x.fillStyle='#E9E6DE';x.beginPath();x.roundRect(28,0,200,64,12);x.fill();x.fillStyle='#0F0F0E';x.font='600 30px Archivo,system-ui,sans-serif';x.fillText(label,48,44);
  x.fillStyle='#D8D4CA';for(let i=0;i<4;i++){x.fillRect(48,110+i*44,i%2?300:380,14)}}
 else if(img){x.save();x.beginPath();x.roundRect(16,16,480,348,12);x.clip();const s=Math.max(480/img.width,348/img.height);x.drawImage(img,256-img.width*s/2,190-img.height*s/2,img.width*s,img.height*s);x.restore()}
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.anisotropy=4;return t}

// one folder, drawn in its own small canvas inside the page
function folderView(host,mode){
 const cv=document.createElement('canvas');cv.setAttribute('aria-hidden','true');host.appendChild(cv);
 const r=new WebGLRenderer({canvas:cv,antialias:true,alpha:true,powerPreference:'low-power'});r.setPixelRatio(Math.min(devicePixelRatio||1,phone()?2:1.75));r.setClearColor(0,0);
 r.toneMapping=ACESFilmicToneMapping;r.toneMappingExposure=1.05;r.outputColorSpace=SRGBColorSpace;
 const scene=new Scene();const pm=new PMREMGenerator(r);
 {const st=new Scene();st.add(new Mesh(new BoxGeometry(30,30,30),new MeshBasicMaterial({color:0x2a2926,side:BackSide})));
  const box=(w,h,x,y,z,ry,rx,k)=>{const m=new Mesh(new PlaneGeometry(w,h),new MeshBasicMaterial({color:new Color(k,k,k*.98),side:2}));m.position.set(x,y,z);m.rotation.set(rx,ry,0);st.add(m)};
  box(12,5,-6,9,6,.6,-1.0,6);box(22,2.6,0,4.6,15,Math.PI,.15,2.4);box(1.4,14,10,1,3,-1.3,0,4.5);box(16,1.2,0,-2,12,0,.2,1.6);scene.environment=pm.fromScene(st,.02).texture}
 const key=new DirectionalLight(0xffffff,.6);key.position.set(-4,6,5);scene.add(key);scene.add(new AmbientLight(0xffffff,.28));
 const cam=new PerspectiveCamera(28,1,.1,100);
 const ext={depth:D,bevelEnabled:true,bevelThickness:.025,bevelSize:.025,bevelSegments:4,curveSegments:14};
 const ink=new MeshPhysicalMaterial({color:0x0d0e10,roughness:.5,metalness:0,clearcoat:1,clearcoatRoughness:.16,envMapIntensity:1});
 const ink2=new MeshPhysicalMaterial({color:0x18191c,roughness:.42,metalness:0,clearcoat:1,clearcoatRoughness:.08,envMapIntensity:1});
 const folder=new Group();scene.add(folder);
 const back=new Mesh(new ExtrudeGeometry(rounded(W,H,R,true),ext),ink);back.position.z=-.22;folder.add(back);
 const papers=new Group();folder.add(papers);
 const hinge=new Group();hinge.position.set(0,-H/2,.2);folder.add(hinge);
 const front=new Mesh(new ExtrudeGeometry(rounded(W+.02,FH,R,false),ext),ink2);front.position.set(0,FH/2,0);hinge.add(front);
 {const c=document.createElement('canvas');c.width=512;c.height=360;const x=c.getContext('2d');
  let g=x.createLinearGradient(0,0,0,360);g.addColorStop(0,'rgba(255,255,255,.16)');g.addColorStop(.05,'rgba(255,255,255,.07)');g.addColorStop(.42,'rgba(255,255,255,0)');x.fillStyle=g;x.fillRect(0,0,512,360);
  g=x.createLinearGradient(60,0,330,360);g.addColorStop(.35,'rgba(255,255,255,0)');g.addColorStop(.5,'rgba(255,255,255,.07)');g.addColorStop(.62,'rgba(255,255,255,0)');x.fillStyle=g;x.fillRect(0,0,512,360);
  x.fillStyle='rgba(255,255,255,.35)';x.fillRect(14,1,484,2);const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;
  const gl=new Mesh(new PlaneGeometry(W-.1,FH-.1),new MeshBasicMaterial({map:t,transparent:true,depthWrite:false,toneMapped:false}));gl.position.z=D+.03;front.add(gl)}
 // the real mark, raised in small light squares, low on the front right
 const q=.115;const sq=new RoundedBoxGeometry(q*.86,q*.86,.035,2,.012);const sm=new MeshPhysicalMaterial({color:0xEDEBE5,roughness:.35,clearcoat:1,clearcoatRoughness:.1});
 const smd=new MeshPhysicalMaterial({color:0x9a978f,roughness:.35,clearcoat:1,clearcoatRoughness:.1});
 const logo=new Group();MARK.forEach(([c,y,a])=>{const m=new Mesh(sq,a<1?smd:sm);m.position.set((c-2)*q,(2.5-y)*q,0);logo.add(m)});
 logo.position.set(W/2-.55,-FH/2+.52,D+.05);front.add(logo);
 // a soft shadow
 const shc=document.createElement('canvas');shc.width=shc.height=128;{const x=shc.getContext('2d');const g=x.createRadialGradient(64,64,0,64,64,64);g.addColorStop(0,'rgba(20,18,14,.5)');g.addColorStop(.55,'rgba(20,18,14,.16)');g.addColorStop(1,'rgba(20,18,14,0)');x.fillStyle=g;x.fillRect(0,0,128,128)}
 const shadow=new Mesh(new PlaneGeometry(6.2,1.6),new MeshBasicMaterial({map:new CanvasTexture(shc),transparent:true,depthWrite:false,toneMapped:false}));shadow.rotation.x=-Math.PI/2;shadow.position.y=-(H/2+.55);scene.add(shadow);
 const pg=new PlaneGeometry(2.6,1.93);const sheets=[];
 const v={r,scene,cam,folder,hinge,logo,papers,sheets,open:0,openT:0,vis:false,mode,host,yaw:0,tilt:0,
  addSheet(tex,i){const m=new Mesh(pg,new MeshStandardMaterial({map:tex,roughness:.7,side:DoubleSide,transparent:true}));m.position.set(0,-.2,-.12+i*.012);papers.add(m);sheets.push({m,t:-1,i});return m},
  size(){const w=host.clientWidth,h=host.clientHeight;if(!w||!h)return;r.setSize(w,h,false);cam.aspect=w/h;
   const dist=mode==='vault'?10.6:12.2;cam.fov=w/h<1.1?34:28;cam.position.set(0,.8,dist);cam.lookAt(0,-.15,0);cam.updateProjectionMatrix()}};
 v.size();new IntersectionObserver(es=>{v.vis=es[0].isIntersecting},{rootMargin:'120px'}).observe(host);
 let px=0,py=0;host.addEventListener('pointermove',e=>{const b=host.getBoundingClientRect();px=(e.clientX-b.left)/b.width-.5;py=(e.clientY-b.top)/b.height-.5},{passive:true});
 host.addEventListener('pointerleave',()=>{px=py=0});
 v.pointer=()=>[px,py];return v}

/* ---------------------------------------------------------------- the three folders */
const views=[];
const NOW=document.getElementById('now'),CNT=document.getElementById('count');
const MOMENTS=[['ocean','Video','youtube.com','YouTube'],[null,'GIF','x.com','X'],['forest','Photo','pinterest.com','Pinterest'],['aurora','Song','soundcloud.com','Music']];
let filed=0;
function filedNow(i){if(i>=MOMENTS.length)return;filed=Math.max(filed,i+1);const m=MOMENTS[i];
 if(NOW){NOW.innerHTML=`<i></i><b>${m[1]}</b> from ${m[2]} <span>\u2192 Vault/${m[3]}</span>`;NOW.classList.remove('pop');void NOW.offsetWidth;NOW.classList.add('pop')}
 if(CNT)CNT.textContent=filed;const hv=views[0];if(hv&&hv.sheets[i])hv.sheets[i].t=performance.now()}
async function buildViews(){
 const hero=folderView(document.getElementById('fold-hero'),'hero');views.push(hero);
 const meme=document.createElement('canvas');meme.width=512;meme.height=380;{const x=meme.getContext('2d');x.fillStyle='#141414';x.fillRect(0,0,512,380);x.fillStyle='#F2F0EA';x.font='700 52px Archivo,system-ui,sans-serif';x.fillText('when it finally',40,250);x.fillText('works',40,310)}
 const ims=await Promise.all(MOMENTS.map(m=>m[0]?loadImg(m[0]):Promise.resolve(meme)));
 ims.forEach((im,i)=>{const s=hero.addSheet(paperTex(im),i);s.position.y=-1.4;s.rotation.z=(i%2?1:-1)*.04});
 const vault=folderView(document.getElementById('fold-vault'),'vault');views.push(vault);
 ['YouTube','Music','X','Pinterest','Instagram','Podcasts'].forEach((n,i)=>{const s=vault.addSheet(paperTex(null,n),i);s.position.y=-.2});
 const end=folderView(document.getElementById('fold-end'),'end');views.push(end);
 end.logo.scale.setScalar(.001)}

let dockK=0;S.onDock=k=>{dockK=k};
// inside the folder in the opening, the arrow is out of sight
S.arrowHidden=(x,y)=>{const f=document.getElementById('fold-hero');if(!f)return false;const b=f.getBoundingClientRect();return x>b.left+b.width*.3&&x<b.right-b.width*.3&&y>b.top+b.height*.24&&y<b.bottom-b.height*.12};
S.onPin=(n,pins)=>{// each thing in the opening is a pin marked with its number
 for(let k=0;k<n;k++){const m=pins[k]&&pins[k].el.dataset.m;if(m!=null&&+m>=filed)filedNow(+m)}};
function vaultK(){const el=document.getElementById('vault');const b=el.getBoundingClientRect();return clamp((innerHeight*.85-b.top)/(innerHeight*.9))}
let last=0;
function tick(now){requestAnimationFrame(tick);const t=now/1000;
 views.forEach((v,vi)=>{if(!v.vis&&!RM)return;const [px,py]=v.pointer();v.yaw+=(px*.5-v.yaw)*.06;v.tilt+=(py*.25-v.tilt)*.06;
  let open=0,yaw=Math.sin(t*.35)*.12-.16+v.yaw,pitch=.06+v.tilt*.4;
  if(v.mode==='hero'){// opens a little when something goes in
   let busy=0;v.sheets.forEach((s,i)=>{if(s.t<0){s.m.position.y=-1.4;s.m.material.opacity=0;return}const k=clamp((now-s.t)/900);busy=Math.max(busy,k<1?Math.sin(Math.PI*k):0);
    s.m.material.opacity=1;s.m.position.y=-1.2+sstep(k)*(1.15+i*.1);s.m.rotation.z=(i%2?1:-1)*(.05+.03*i)});
   if(RM)v.sheets.forEach((s,i)=>{s.m.material.opacity=1;s.m.position.y=-.05+i*.1});
   open=.12+.34*busy}
  else if(v.mode==='vault'){const k=RM?1:sstep(vaultK());open=.18+.5*k;yaw=-.42+Math.sin(t*.3)*.05+v.yaw;
   v.sheets.forEach((s,i)=>{const f=sstep(k*1.4-i*.08);s.m.position.set((i-2.5)*.08*f,-.2+f*(.55+(5-i)*.13),-.12+i*.03);s.m.rotation.z=(i-2.5)*.07*f})}
  else{// the end: shut, and the arrow becomes the mark on the front
   open=.25*(1-sstep(dockK*1.05))+(dockK>.98?0:0);v.logo.scale.setScalar(Math.max(.001,RM?1:sstep((dockK-.94)/.06)));yaw=Math.sin(t*.3)*.08-.1+v.yaw}
  v.hinge.rotation.x+=(open-v.hinge.rotation.x)*.14;if(RM)v.hinge.rotation.x=open;
  v.folder.rotation.set(pitch+Math.sin(t*.6)*.012,yaw,Math.sin(t*.45)*.012);v.folder.position.y=Math.sin(t*.9)*.04;
  v.r.render(v.scene,v.cam)})}
addEventListener('resize',()=>views.forEach(v=>v.size()));

// where the thread starts: the logo in the bar at the top
S.threadStart=()=>{const m=document.getElementById('navmark').getBoundingClientRect();return phone()?{x:11,y:m.bottom+scrollY+40}:{x:m.left+m.width/2+scrollX,y:m.top+m.height*.6+scrollY}};
S.AUTO={sel:'#fmouth',delay:700,dur:phone()?2800:3600};
import('./lower.js').then(async({startLower})=>{
 await Promise.all([document.fonts.load("700 20px Archivo"),document.fonts.load("400 12px 'Azeret Mono'")]).catch(()=>{});
 if(S.webgl()){await buildViews();if(RM){filed=0;MOMENTS.forEach((_,i)=>filedNow(i))}requestAnimationFrame(tick)}
 startLower()});
