// stash landing, final A ("The internet forgets"): a dark horizon with a square opening of light.
// Things from the internet drift down; the ones stash keeps fall into the light, the rest burn away.
import {WebGLRenderer,Scene,PerspectiveCamera,PlaneGeometry,BoxGeometry,Mesh,ShaderMaterial,BackSide,AdditiveBlending,
 CanvasTexture,SRGBColorSpace,Vector3,Vector2,Points,BufferGeometry,BufferAttribute,MathUtils,Group,LinearFilter} from 'three';

const S=window.STASH, RM=S.RM;
const host=document.getElementById('stage');
const hero=document.getElementById('hero');
const logEl=document.getElementById('log');
const phone=()=>innerWidth<720;

let renderer;
try{renderer=new WebGLRenderer({antialias:true,powerPreference:'high-performance'});}catch(e){renderer=null}
if(!renderer||!renderer.capabilities.isWebGL2){document.documentElement.classList.add('nogl');}
else start();

function start(){
renderer.setPixelRatio(Math.min(devicePixelRatio,phone()?1.6:1.75));
renderer.setClearColor(0x05070c,1);
host.appendChild(renderer.domElement);
renderer.domElement.setAttribute('aria-hidden','true');
const scene=new Scene();
const cam=new PerspectiveCamera(40,1,0.1,400);
const TEAL=new Vector3(.62,.94,.89), FOG=new Vector3(.022,.03,.055);

// sky: a full-screen quad drawn behind everything
const sky=new Mesh(new PlaneGeometry(2,2),new ShaderMaterial({depthTest:false,depthWrite:false,uniforms:{uT:{value:0},uR:{value:new Vector2(1,1)},uH:{value:.5}},
 vertexShader:`varying vec2 vU;void main(){vU=uv;gl_Position=vec4(position.xy,.9999,1.);}`,
 fragmentShader:`varying vec2 vU;uniform float uT,uH;uniform vec2 uR;
 float h(vec2 p){return fract(sin(dot(p,vec2(41.3,289.1)))*43758.5453);}
 void main(){vec2 p=vU;float y=p.y-uH;
  vec3 top=vec3(.006,.008,.016),mid=vec3(.02,.03,.06),hz=vec3(.06,.16,.18);
  vec3 c=mix(mid,top,smoothstep(0.,.7,y));
  float band=exp(-pow(y*(y>0.?6.:11.),2.));c+=hz*band*.6;if(y<0.)c=mix(c,vec3(.008,.011,.02),smoothstep(0.,-.35,y));
  float cx=exp(-pow((p.x-.5)*uR.x/uR.y*2.2,2.));c+=vec3(.25,.55,.52)*band*cx*.35;
  vec2 g=floor(gl_FragCoord.xy/1.6);float s=h(g);float tw=.6+.4*sin(uT*1.7+s*40.);
  c+=vec3(.85,.95,1.)*step(.9975,s)*smoothstep(-.02,.25,y)*tw*.9;
  gl_FragColor=vec4(c,1.);}`}));
sky.frustumCulled=false;sky.renderOrder=-10;scene.add(sky);

// floor: a square grid with small squares at its vertices, lit from the opening, with ripples when something lands
const HOLE=1.875;
const pulses=Array.from({length:8},()=>new Vector2(-99,0));let pi=0;
const floor=new Mesh(new PlaneGeometry(260,260),new ShaderMaterial({transparent:true,depthWrite:true,uniforms:{uT:{value:0},uP:{value:pulses},uFog:{value:FOG},uTe:{value:TEAL}},
 vertexShader:`varying vec3 vW;void main(){vec4 w=modelMatrix*vec4(position,1.);vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}`,
 fragmentShader:`varying vec3 vW;uniform float uT;uniform vec2 uP[8];uniform vec3 uFog,uTe;
 float grid(vec2 p,float s){vec2 g=abs(fract(p/s-.5)-.5)*s;vec2 fw=fwidth(p)*1.1;vec2 l=1.-smoothstep(vec2(0.),fw,g);float fade=1.-smoothstep(.04,.2,max(fw.x,fw.y)/s);return max(l.x,l.y)*fade;}
 void main(){vec2 p=vW.xz;float d=max(abs(p.x),abs(p.y));if(d<${HOLE.toFixed(2)})discard;float r=length(p);
  float s=1.25;float ln=grid(p,s);
  vec2 q=abs(fract(p/s-.5)-.5)*s;vec2 fw=fwidth(p);float sq=(1.-smoothstep(.05,.05+fw.x*1.5,max(q.x,q.y)))*(1.-smoothstep(.03,.12,fw.x));
  float ring=0.;float dd=d-${HOLE.toFixed(2)};
  ring=grid(vec2(dd,0.),2.5)*.0;
  float glow=1./(1.+dd*dd*.35);
  float pu=0.;for(int i=0;i<8;i++){float a=uT-uP[i].x;if(a>0.&&a<5.){float rr=a*5.5;pu+=uP[i].y*exp(-pow((dd-rr)*1.1,2.))*(1.-a/5.);}}
  vec3 c=vec3(.010,.014,.026)+uTe*glow*.07;
  float near=exp(-r*.045);
  c+=uTe*(ln*(.03+glow*.2+pu*1.3)+sq*(.16+glow*.75+pu*2.2))*near;
  c+=uTe*(1.-smoothstep(0.,.07,dd))*1.6+uTe*(1.-smoothstep(0.,.6,dd))*.18;
  c+=vec3(.05,.13,.15)*(1.-exp(-r*.03))*.5;
  float a=1.-smoothstep(28.,85.,r);
  gl_FragColor=vec4(c,a);}`}));
floor.rotation.x=-Math.PI/2;scene.add(floor);

// the opening: an open square shaft that brightens with depth
const shaft=new Mesh(new BoxGeometry(HOLE*2,40,HOLE*2),new ShaderMaterial({side:BackSide,uniforms:{uT:{value:0},uTe:{value:TEAL}},
 vertexShader:`varying vec3 vL;void main(){vL=position;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
 fragmentShader:`varying vec3 vL;uniform float uT;uniform vec3 uTe;
 void main(){float k=clamp((20.-vL.y)/40.,0.,1.)*3.;float rib=smoothstep(.9,1.,abs(fract(vL.y*.8+uT*.5)-.5)*2.);
  vec3 c=mix(uTe*.55,vec3(1.35,1.55,1.52),smoothstep(0.,.45,k));c+=uTe*rib*.35*(1.-smoothstep(0.,.4,k));
  gl_FragColor=vec4(c,1.);}`}));
shaft.position.y=-20;scene.add(shaft);

// light rising out of the opening
const beam=new Group();
const beamMat=new ShaderMaterial({transparent:true,depthWrite:false,blending:AdditiveBlending,side:2,uniforms:{uT:{value:0},uTe:{value:TEAL},uK:{value:1}},
 vertexShader:`varying vec2 vU;void main(){vU=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
 fragmentShader:`varying vec2 vU;uniform float uT,uK;uniform vec3 uTe;
 void main(){float x=abs(vU.x-.5)*2.;float a=pow(1.-vU.y,2.2)*(1.-smoothstep(.55,1.,x));
  float fl=.75+.25*sin(vU.y*14.-uT*1.3+sin(vU.x*9.+uT)*1.5);gl_FragColor=vec4(mix(uTe,vec3(1.),.4)*a*.22*fl*uK,1.);}`});
for(let i=0;i<3;i++){const m=new Mesh(new PlaneGeometry(HOLE*2.15,16),beamMat);m.position.y=8;m.rotation.y=i*Math.PI/3;beam.add(m)}
scene.add(beam);
const hazeMat=new ShaderMaterial({transparent:true,depthWrite:false,blending:AdditiveBlending,uniforms:{uK:{value:1},uTe:{value:TEAL}},
 vertexShader:`varying vec2 vU;void main(){vU=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
 fragmentShader:`varying vec2 vU;uniform float uK;uniform vec3 uTe;void main(){vec2 p=(vU-.5)*2.;float a=exp(-dot(p,p)*3.2);gl_FragColor=vec4(mix(uTe,vec3(1.),.5)*a*.38*uK,1.);}`});
const haze=new Mesh(new PlaneGeometry(9,5),hazeMat);haze.position.set(0,1.1,0);scene.add(haze);
const pool=new Mesh(new PlaneGeometry(16,16),new ShaderMaterial({transparent:true,depthWrite:false,blending:AdditiveBlending,uniforms:{uTe:{value:TEAL}},
 vertexShader:`varying vec2 vU;void main(){vU=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
 fragmentShader:`varying vec2 vU;uniform vec3 uTe;void main(){vec2 p=abs(vU-.5)*2.;float d=max(p.x,p.y);float a=exp(-max(d-.24,0.)*7.)*step(.234,d);gl_FragColor=vec4(uTe*a*.22,1.);}`}));
pool.rotation.x=-Math.PI/2;pool.position.y=.01;scene.add(pool);

// embers and sparks
const NP=700;const pg=new BufferGeometry();const pp=new Float32Array(NP*3),pv=new Float32Array(NP*3),pl=new Float32Array(NP),pc=new Float32Array(NP);
for(let i=0;i<NP;i++){pp[i*3+1]=-99;pl[i]=0}
pg.setAttribute('position',new BufferAttribute(pp,3));pg.setAttribute('aLife',new BufferAttribute(pl,1));pg.setAttribute('aKind',new BufferAttribute(pc,1));
const parts=new Points(pg,new ShaderMaterial({transparent:true,depthWrite:false,blending:AdditiveBlending,uniforms:{uS:{value:1}},
 vertexShader:`attribute float aLife,aKind;varying float vL,vK;uniform float uS;void main(){vL=aLife;vK=aKind;vec4 mv=modelViewMatrix*vec4(position,1.);gl_PointSize=uS*(2.+6.*aLife)*(9./-mv.z);gl_Position=projectionMatrix*mv;}`,
 fragmentShader:`varying float vL,vK;void main(){float d=length(gl_PointCoord-.5);float a=smoothstep(.5,0.,d)*vL;vec3 c=vK>.5?vec3(.62,.94,.89):vec3(1.,.55,.28);gl_FragColor=vec4(c*a,1.);}`}));
parts.frustumCulled=false;scene.add(parts);let pn=0;
function emit(pos,n,kind,spread,up){for(let k=0;k<n;k++){const i=pn++%NP;pp[i*3]=pos.x+(Math.random()-.5)*spread;pp[i*3+1]=pos.y+(Math.random()-.5)*spread*.8;pp[i*3+2]=pos.z+(Math.random()-.5)*spread*.4;
 pv[i*3]=(Math.random()-.5)*.6;pv[i*3+1]=up*(.3+Math.random()*.9);pv[i*3+2]=(Math.random()-.5)*.6;pl[i]=1;pc[i]=kind}}

// the things: cards drawn from code-made pictures, each labelled with where it came from
const KINDS=[
 {k:'video',site:'youtube.com',w:1.6,h:.9,img:'ocean',dur:'3:42',folder:'YouTube'},
 {k:'photo',site:'pinterest.com',w:.95,h:1.27,img:'forest',folder:'Pinterest'},
 {k:'post',site:'x.com',w:1.15,h:1.2,img:'ink',folder:'X'},
 {k:'audio',site:'soundcloud.com',w:1.1,h:1.1,img:'aurora',folder:'Music'},
 {k:'gif',site:'giphy.com',w:1.0,h:1.0,img:'bokeh',folder:'GIFs'},
 {k:'video',site:'reddit.com',w:1.6,h:.9,img:'lagoon',dur:'0:58',folder:'Reddit'},
 {k:'photo',site:'instagram.com',w:1.0,h:1.25,img:'glass',folder:'Instagram'},
 {k:'audio',site:'bandcamp.com',w:1.1,h:1.1,img:'ink',folder:'Music'},
 {k:'video',site:'vimeo.com',w:1.6,h:.9,img:'aurora',dur:'12:05',folder:'Vimeo'},
 {k:'post',site:'bsky.app',w:1.15,h:1.2,img:'lagoon',folder:'Bluesky'},
 {k:'photo',site:'tumblr.com',w:.95,h:1.27,img:'bokeh',folder:'Tumblr'},
 {k:'video',site:'tiktok.com',w:.86,h:1.52,img:'glass',dur:'0:21',folder:'TikTok'}];
const imgs={};
const loadImg=n=>imgs[n]||(imgs[n]=new Promise(r=>{const i=new Image();i.decoding='async';i.onload=()=>r(i);i.onerror=()=>r(null);i.src='img/'+n+'.webp'}));
function cover(x,img,W,H,dx=0,dy=0,dw=W,dh=H){if(!img){x.fillStyle='#223';x.fillRect(dx,dy,dw,dh);return}const s=Math.max(dw/img.width,dh/img.height);const w=img.width*s,h=img.height*s;x.drawImage(img,dx+(dw-w)/2,dy+(dh-h)/2,w,h)}
function rr(x,X,Y,W,H,R){x.beginPath();x.roundRect(X,Y,W,H,R)}
async function cardTex(K){const img=await loadImg(K.img);const sc=200;const W=Math.round(K.w*sc),H=Math.round(K.h*sc);
 const c=document.createElement('canvas');c.width=W*2;c.height=H*2;const x=c.getContext('2d');x.scale(2,2);
 const mono='500 9px "Martian Mono",monospace';
 if(K.k==='post'){x.fillStyle='#f4f5f2';x.fillRect(0,0,W,H);x.fillStyle='#c9ccc6';x.beginPath();x.arc(20,20,9,0,7);x.fill();
  x.fillStyle='#16181c';x.font='600 10px "Funnel Sans",sans-serif';x.fillText('someone',34,18);x.fillStyle='#8a8d88';x.font=mono;x.fillText('@'+K.site,34,30);
  x.fillStyle='#2a2d31';for(let i=0;i<2;i++){x.fillRect(12,42+i*10,W-24-(i*40),4)}
  x.save();rr(x,12,66,W-24,H-80,8);x.clip();cover(x,img,W,H,12,66,W-24,H-80);x.restore()}
 else{cover(x,img,W,H);
  const g=x.createLinearGradient(0,H*.45,0,H);g.addColorStop(0,'#0000');g.addColorStop(1,'#000a');x.fillStyle=g;x.fillRect(0,0,W,H);
  if(K.k==='video'){x.fillStyle='#fffffff0';x.beginPath();x.arc(W/2,H/2,15,0,7);x.fill();x.fillStyle='#111';x.beginPath();x.moveTo(W/2-4,H/2-7);x.lineTo(W/2+8,H/2);x.lineTo(W/2-4,H/2+7);x.fill();
   x.fillStyle='#000b';rr(x,W-40,H-22,32,14,4);x.fill();x.fillStyle='#fff';x.font=mono;x.fillText(K.dur,W-36,H-12);
   x.fillStyle='#ffffff40';x.fillRect(8,H-5,W-16,2);x.fillStyle='#9FF0E4';x.fillRect(8,H-5,(W-16)*.38,2)}
  if(K.k==='audio'){x.fillStyle='#000';x.globalAlpha=.35;x.fillRect(0,H-58,W,58);x.globalAlpha=1;x.fillStyle='#fff';
   for(let i=0;i<34;i++){const v=.25+.75*Math.abs(Math.sin(i*1.7)*Math.cos(i*.37));const bh=v*26;x.fillRect(12+i*((W-24)/34),H-22-bh,(W-24)/34-1.5,bh)}}
  if(K.k==='gif'){x.fillStyle='#fff';rr(x,W-38,10,28,15,4);x.fill();x.fillStyle='#111';x.font='700 9px "Martian Mono",monospace';x.fillText('GIF',W-34,21)}}
 if(K.k!=='post'){x.fillStyle='#000a';x.font=mono;const tw=x.measureText(K.site).width;rr(x,8,8,tw+12,16,4);x.fill();x.fillStyle='#f2f2f0';x.fillText(K.site,14,19.5)}
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.minFilter=LinearFilter;t.generateMipmaps=false;return t}

const cardVS=`varying vec2 vU;void main(){vU=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`;
const cardFS=`varying vec2 vU;uniform sampler2D map;uniform float uDis,uA,uLit,uAsp,uDim;uniform vec3 uTe;
 float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
 float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
 void main(){vec2 p=(vU-.5)*vec2(uAsp,1.);vec2 b=vec2(uAsp,1.)*.5-.045;vec2 q=abs(p)-b+.045;float sd=length(max(q,0.))+min(max(q.x,q.y),0.)-.045;
  float edgeA=1.-smoothstep(-.004,.004,sd);if(edgeA<.01)discard;
  float nz=n(vU*vec2(uAsp,1.)*6.)*.7+n(vU*vec2(uAsp,1.)*19.)*.3;if(nz<uDis*1.15-.05)discard;
  float burn=uDis>0.?smoothstep(uDis*1.15+.06,uDis*1.15-.05,nz):0.;
  vec3 c=texture2D(map,vU).rgb;c*=uDim;
  c=c*(1.-uLit*.25)+uTe*uLit*.45+vec3(1.)*uLit*uLit*.4;
  float rim=1.-smoothstep(-.018,-.002,sd);c=mix(c,vec3(1.),(1.-rim)*.18);
  c=mix(c,vec3(1.,.48,.18)*2.2,burn);
  gl_FragColor=vec4(c,uA*edgeA);}`;

const cards=[];const N=phone()?9:13;
async function makeCards(){await document.fonts.ready;for(let i=0;i<N;i++){const K=KINDS[i%KINDS.length];const tex=await cardTex(K);
 const m=new Mesh(new PlaneGeometry(K.w,K.h),new ShaderMaterial({transparent:true,side:2,uniforms:{map:{value:tex},uDis:{value:0},uA:{value:0},uLit:{value:0},uAsp:{value:K.w/K.h},uDim:{value:1},uTe:{value:TEAL}},vertexShader:cardVS,fragmentShader:cardFS}));
 m.visible=false;scene.add(m);const c={m,K,t:0,life:1,born:0,fate:'keep'};cards.push(c);spawn(c,i/N)}}

// a fixed order of fates so every visitor sees both: about one thing in four burns away before it is kept
const FATES='kkklkkkklkkklkkl';let fi=0;
function spawn(c,pre=0){const ph=phone();const side=Math.random()<.5?-1:1;
 const sx=side*(ph?MathUtils.randFloat(1.6,4.6):MathUtils.randFloat(4.2,11)), sy=MathUtils.randFloat(ph?8:5.5,ph?13:10), sz=MathUtils.randFloat(-8,ph?0:3);
 c.S=new Vector3(sx,sy,sz);c.C=new Vector3(sx*.55,MathUtils.randFloat(1.6,2.8),sz*.3+1);c.E=new Vector3(0,-.4,0);
 c.life=MathUtils.randFloat(8,11.5);c.t=pre*c.life*.9;c.fate=FATES[fi++%FATES.length]==='l'?'lose':'keep';c.loseAt=MathUtils.randFloat(.28,.5);c.dis=0;c.done=false;c.lost=false;
 c.r0=new Vector3(MathUtils.randFloatSpread(.9),MathUtils.randFloatSpread(1.6),MathUtils.randFloatSpread(.5));c.spin=MathUtils.randFloatSpread(.5);c.m.visible=true;c.m.scale.setScalar(1)}
const P=new Vector3(),sp=new Vector3();
function bez(c,t,o){const a=1-t;return o.set(a*a*c.S.x+2*a*t*c.C.x+t*t*c.E.x,a*a*c.S.y+2*a*t*c.C.y+t*t*c.E.y,a*a*c.S.z+2*a*t*c.C.z+t*t*c.E.z)}
function stepCard(c,dt,now){c.t+=dt;let u=Math.min(c.t/c.life,1);
 if(c.fate==='lose'&&u>=c.loseAt){if(!c.lost){c.lost=true;c.lostAt=c.t;log('gone',c.K)}
  const a=(c.t-c.lostAt)/1.6;u=c.loseAt+Math.min(a,1)*.02;c.m.material.uniforms.uDis.value=Math.min(a,1);
  if(Math.random()<.7&&a<1){bez(c,u*u*(3-2*u)*.0+easeT(u),P);emit(P,3,0,c.K.w*.9,.6)}
  if(a>=1.15){spawn(c);return}}
 const e=easeT(u);bez(c,e,P);c.m.position.copy(P);
 const flat=MathUtils.smoothstep(u,.72,.97);
 c.m.rotation.set(c.r0.x*(1-flat)+Math.sin(now*.4+c.spin*9)*.08-flat*Math.PI/2*.92, c.r0.y*(1-flat)+c.spin*u*2*(1-flat), c.r0.z*(1-flat));
 const s=1-MathUtils.smoothstep(u,.86,1)*.55;c.m.scale.setScalar(s);
 const un=c.m.material.uniforms;un.uA.value=Math.min(1,c.t/1.2)*(1-MathUtils.smoothstep(u,.97,1));
 const dHole=Math.hypot(P.x,P.z);sp.copy(P).project(cam);const inText=Math.abs(sp.x)<(phone()?.95:.6)&&sp.y>(phone()?-.2:-.42)&&sp.y<.75;un.uDim.value+=((inText?.32:1)-un.uDim.value)*(RM?1:.08);un.uLit.value=MathUtils.clamp(1-(P.y+dHole*.6)/4.5,0,1)*(c.lost?0:1);
 if(u>=1&&!c.done){c.done=true;pulses[pi++%8].set(now,1);log('kept',c.K);emit(new Vector3(0,.15,0),26,1,1.6,1.8);spawn(c)}}
function easeT(u){return u<.55? u*.62/.55 : .62+(1-.62)*Math.pow((u-.55)/.45,1.6)}

// the running record under the headline
const lines=[];
function log(kind,K){if(!logEl)return;const li=document.createElement('li');li.className=kind;
 li.innerHTML=kind==='kept'?`<b>kept</b><span>${K.k}</span><span>${K.site}</span><i>→ Vault/${K.folder}</i>`:`<b>gone</b><span>${K.k}</span><span>${K.site}</span><i>no longer available</i>`;
 logEl.appendChild(li);lines.push(li);requestAnimationFrame(()=>li.classList.add('in'));while(lines.length>4){const o=lines.shift();o.remove()}}

// camera: a slow drift with the pointer, and scrolling carries you toward the light
const ptr=new Vector2(),pS=new Vector2();let prog=0,progS=0;
addEventListener('pointermove',e=>{ptr.set(e.clientX/innerWidth-.5,e.clientY/innerHeight-.5)},{passive:true});
function onScroll(){const r=hero.getBoundingClientRect();const tot=hero.offsetHeight-innerHeight;prog=RM||tot<=0?0:MathUtils.clamp(-r.top/tot,0,1)}
addEventListener('scroll',onScroll,{passive:true});
function resize(){const w=host.clientWidth,h=host.clientHeight;renderer.setSize(w,h,false);cam.aspect=w/h;const ph=w<720;cam.fov=ph?62:(w/h<1.3?52:45);cam.updateProjectionMatrix();sky.material.uniforms.uR.value.set(w,h);parts.material.uniforms.uS.value=renderer.getPixelRatio()*(h/900)*1.4}
addEventListener('resize',resize);resize();onScroll();

const look=new Vector3(),tmp=new Vector3();
function placeCam(){const ph=phone();const a=progS;
 const base=ph?new Vector3(0,4.6,10.6):new Vector3(0,3.3,12);const end=new Vector3(0,8.5,3.2);
 cam.position.lerpVectors(base,end,MathUtils.smootherstep(a,0,1));cam.position.x+=pS.x*(ph?.3:1.4)*(1-a);cam.position.y+=-pS.y*.5*(1-a);
 look.lerpVectors(tmp.set(0,ph?3.35:2.3,0),new Vector3(0,-3,0),MathUtils.smootherstep(a,.05,1));cam.lookAt(look);
 // keep the horizon where the layout expects it
 const hz=new Vector3(0,0,-200).project(cam);sky.material.uniforms.uH.value=(hz.y+1)/2;
 document.documentElement.style.setProperty('--prog',a.toFixed(3))}

let run=false,last=0,now=0;
function frame(ts){if(!run)return;requestAnimationFrame(frame);const dt=Math.min((ts-last)/1000||0,.05);last=ts;now+=dt;tick(dt)}
function tick(dt){pS.lerp(ptr,.04);progS+=(prog-progS)*.12;placeCam();
 sky.material.uniforms.uT.value=now;floor.material.uniforms.uT.value=now;shaft.material.uniforms.uT.value=now;beamMat.uniforms.uT.value=now;beamMat.uniforms.uK.value=1-progS*.7;haze.quaternion.copy(cam.quaternion);
 for(const c of cards)stepCard(c,dt,now);
 for(let i=0;i<NP;i++){if(pl[i]<=0)continue;pp[i*3]+=pv[i*3]*dt;pp[i*3+1]+=pv[i*3+1]*dt;pp[i*3+2]+=pv[i*3+2]*dt;pv[i*3+1]+=dt*.15;pl[i]-=dt*.55;if(pl[i]<0)pl[i]=0}
 pg.attributes.position.needsUpdate=true;pg.attributes.aLife.needsUpdate=true;pg.attributes.aKind.needsUpdate=true;
 renderer.render(scene,cam)}

makeCards().then(()=>{
 if(RM){// one still frame, with things caught mid-fall
  placeCam();cards.forEach((c,i)=>{c.t=c.life*MathUtils.randFloat(.04,.24);c.fate='keep';stepCard(c,0,0);c.m.material.uniforms.uA.value=1});renderer.render(scene,cam);
  log('kept',KINDS[0]);log('kept',KINDS[3]);log('gone',KINDS[2]);log('kept',KINDS[1]);document.documentElement.classList.add('ready');return}
 // warm up so the first screen is already busy
 for(let k=0;k<40;k++){now+=.1;for(const c of cards)stepCard(c,.1,now)}
 document.documentElement.classList.add('ready');
 S.whenVisible(host,()=>{if(!run){run=true;last=performance.now();requestAnimationFrame(frame)}},()=>{run=false});
});
}
