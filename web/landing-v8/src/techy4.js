// stash landing, "Clean and techy, the arrow leads (dark)": the Globe page's grid, entered behind the arrow.
// It opens with a two-second flight through a tunnel of dotted rings and link cards, full screen, which then
// settles into the hero panel and keeps running there: links fly down the tunnel into the Vault, and each one
// is logged with a blocky progress bar. Nothing here waits for the visitor to scroll.
import {WebGLRenderer,Scene,PerspectiveCamera,BufferGeometry,BufferAttribute,Points,ShaderMaterial,Mesh,PlaneGeometry,
 CanvasTexture,SRGBColorSpace,Group,Vector3,MeshBasicMaterial,DoubleSide,Matrix4,EdgesGeometry,BoxGeometry,LineBasicMaterial,LineSegments,Quaternion,Euler} from 'three';

const S=window.STASH,RM=S.RM;
const $=s=>document.querySelector(s);
const stage=$('#stage'),wrap=$('#tunwrap'),cv=$('#tun'),logEl=$('#log'),lc=$('#lc');
const HOT='#D42A1E';
const clamp=(v,a=0,b=1)=>v<a?a:v>b?b:v,smooth=(a,b,x)=>{const t=clamp((x-a)/(b-a));return t*t*(3-2*t)};
const hash=(x,y)=>{const s=Math.sin(x*127.1+y*311.7)*43758.5453;return s-Math.floor(s)};
const MARK=[[2,0,.6],[2,1,1],[2,2,1],[0,3,.65],[2,3,1],[4,3,.65],[1,4,1],[2,4,1],[3,4,1],[2,5,1]];
const markSVG=c=>`<svg viewBox="0 0 20 24">${MARK.map(([x,y,a])=>`<rect x="${x*4+.3}" y="${y*4+.3}" width="3.4" height="3.4" fill="${c}" opacity="${a}"/>`).join('')}</svg>`;
$('#vm').innerHTML=markSVG(HOT);

/* ---------------------------------------------------------------- the log, with blocky bars */
const SITES=[['youtube.com','video','YouTube'],['x.com','video','X'],['pinterest.com','photo','Pinterest'],['soundcloud.com','audio','Music'],['instagram.com','photo','Instagram'],
 ['reddit.com','gif','Reddit'],['bandcamp.com','audio','Music'],['vimeo.com','video','Vimeo'],['tumblr.com','photo','Tumblr'],['bsky.app','post','Bluesky'],['music.youtube.com','audio','YouTube/Podcasts'],['tiktok.com','video','TikTok']];
let count=0;
const bar=k=>{const N=12,f=k*N,full=Math.floor(f),part=f-full;let s='█'.repeat(full);if(full<N){s+=part>.66?'▓':part>.33?'▒':part>0?'░':'·';s+='·'.repeat(N-full-1)}return s};
function logIt(i){const [site,kind,folder]=SITES[i%SITES.length];const li=document.createElement('li');li.innerHTML=`<em style="font-style:normal">${site}</em><span>${kind}</span><span class="b" style="grid-column:1/-1;color:${HOT};letter-spacing:.5px">${bar(0)}</span>`;
 logEl.prepend(li);while(logEl.children.length>4)logEl.lastChild.remove();const b=li.querySelector('.b');const t0=performance.now();
 const step=()=>{const k=clamp((performance.now()-t0)/900);b.textContent=k<1?bar(k)+' '+Math.round(k*100)+'%':'→ Vault/'+folder;if(k<1)requestAnimationFrame(step);else{count++;lc.textContent=count}};
 if(RM){b.textContent='→ Vault/'+folder;count++;lc.textContent=count}else requestAnimationFrame(step)}

/* ---------------------------------------------------------------- the halftone mark at the end */
(()=>{const c=$('#ht');if(!c)return;const x=c.getContext('2d');let W,H;
 function draw(t){const r=c.getBoundingClientRect(),d=Math.min(devicePixelRatio||1,2);W=r.width;H=r.height;if(c.width!==Math.round(W*d)){c.width=W*d;c.height=H*d}x.setTransform(d,0,0,d,0,0);x.clearRect(0,0,W,H);
  const sq=Math.min(H*.7/6,W*.7/5),ox=W/2-2.5*sq,oy=H/2-3*sq;const step=W<500?7:9;
  for(let y=step/2;y<H;y+=step)for(let px=step/2+((y/step|0)%2)*step/2;px<W;px+=step){const ux=(px-ox)/sq,uy=(y-oy)/sq;let best=9,a=1;
   for(const [cc,rr,al] of MARK){const qx=Math.abs(ux-(cc+.5))-.4,qy=Math.abs(uy-(rr+.5))-.4;const dd=qx<=0&&qy<=0?Math.max(qx,qy):Math.hypot(Math.max(qx,0),Math.max(qy,0));if(dd<best){best=dd;a=al}}
   let v=best<=0?.92*a:Math.exp(-best*2.2)*.5;v+=.06*Math.sin(px*.02+y*.015+t*.0006);if(v<.04)continue;const rad=step*.5*Math.sqrt(Math.min(1,v));
   x.fillStyle=best<=0?'#f3f1ec':'rgba(243,241,236,.75)';x.beginPath();x.arc(px,y,rad,0,6.283);x.fill()}}
 let on=false,raf=0,last=0;const loop=t=>{if(!on){raf=0;return}if(t-last>80){draw(t);last=t}raf=requestAnimationFrame(loop)};
 draw(0);addEventListener('resize',()=>draw(performance.now()));if(!RM)S.whenVisible(c,()=>{on=true;if(!raf)raf=requestAnimationFrame(loop)},()=>{on=false})})();

/* ---------------------------------------------------------------- the way in, behind the arrow (dark) */
// Dark all the way. The stash arrow, drawn only in white lines, turns in front of you, then drops into a lane down
// one side of the tunnel. The camera swings in behind it and follows, like a third-person game. The links travel
// one way, along a spiral down the walls, toward the vault ahead. At the end the view eases back to the middle,
// the arrow pulls ahead into the distance, and the solid arrow comes out from that spot and leads a red thread
// down the page.
let renderer=null;try{renderer=new WebGLRenderer({canvas:cv,antialias:true,alpha:true,powerPreference:'high-performance'})}catch(e){}
S.DOCK='#dock';S.THREAD_FRONT=true;S.MARK=S.MARK||MARK;
let landed=RM;S.AUTO={sel:'#h-out',delay:150,dur:1500,ready:()=>landed};
// where the arrow ends up, so the thread can start right there
const END_A=[-1.35,-.95,-4.5],FOV=()=>innerWidth<700?68:58;
S.threadStart=()=>{const r=stage.getBoundingClientRect();const f=FOV()*Math.PI/360,asp=r.width/Math.max(1,r.height),dz=6-END_A[2];
 const nx=END_A[0]/dz/(Math.tan(f)*asp),ny=END_A[1]/dz/Math.tan(f);
 return{x:r.left+(nx+1)/2*r.width+scrollX,y:r.top+(1-ny)/2*r.height+scrollY}};
function goLower(){import('./lower.js').then(m=>m.startLower())}
if(!renderer){document.documentElement.classList.add('nogl');for(let i=0;i<4;i++)logIt(i);landed=true;goLower()}else start();

function card(i){const [site,kind]=SITES[i%SITES.length];const Wc=360,Hc=210,c=document.createElement('canvas');c.width=Wc;c.height=Hc;const x=c.getContext('2d');
 x.fillStyle='#141415';x.fillRect(0,0,Wc,Hc);x.strokeStyle='#EDEBE5';x.lineWidth=2;x.strokeRect(1,1,Wc-2,Hc-2);
 x.fillStyle='#EDEBE5';[[0,0],[Wc-7,0],[0,Hc-7],[Wc-7,Hc-7]].forEach(([a,b])=>x.fillRect(a,b,7,7));
 const n=9,p=11,ox=18,oy=18;for(let yy=0;yy<n;yy++)for(let xx=0;xx<n;xx++){const v=hash(i*7+xx,yy+i);const on=(kind==='audio'?yy>n-2-Math.round(v*6):v>.45);x.fillStyle=on?'#EDEBE5':'#EDEBE526';x.beginPath();x.arc(ox+xx*p+p/2,oy+yy*p+p/2,on?4:2.2,0,7);x.fill()}
 x.fillStyle='#8f8d86';x.font='500 15px "Azeret Mono",monospace';x.fillText(kind.toUpperCase(),134,40);
 x.fillStyle='#EDEBE5';x.font='700 26px Archivo,sans-serif';x.fillText(site,134,74);
 x.fillStyle='#EDEBE51f';x.fillRect(134,92,180,8);x.fillRect(134,110,120,8);
 x.fillStyle=HOT;x.fillRect(18,Hc-34,12,12);x.fillStyle='#b9b7b0';x.font='500 15px "Azeret Mono",monospace';x.fillText('→ Vault',38,Hc-23);
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.anisotropy=4;return t}

function start(){
 renderer.setPixelRatio(Math.min(devicePixelRatio||1,2));renderer.setClearColor(0,0);
 const scene=new Scene(),cam=new PerspectiveCamera(58,1,.05,200);
 const RINGS=46,PER=64,GAP=2.4,R0=4.2,LEN=RINGS*GAP;const n=RINGS*PER;const pos=new Float32Array(n*3),meta=new Float32Array(n*2);let k=0;
 for(let r=0;r<RINGS;r++)for(let q=0;q<PER;q++){const a=q/PER*Math.PI*2+r*.09,sq=r%7===3;let rx=Math.cos(a),ry=Math.sin(a);if(sq){const m=Math.max(Math.abs(rx),Math.abs(ry));rx/=m;ry/=m}
  const gap=hash(r,q)<.12;const rad=R0*(sq?.84:1);pos.set([rx*rad,ry*rad,-r*GAP],k*3);meta.set([gap?0:1,(q%8===0&&r%2===0)?1:0],k*2);k++}
 const g=new BufferGeometry();g.setAttribute('position',new BufferAttribute(pos,3));g.setAttribute('aMeta',new BufferAttribute(meta,2));
 const pm=new ShaderMaterial({transparent:true,depthWrite:false,uniforms:{uOff:{value:0},uLen:{value:LEN},uPx:{value:1},uT:{value:0}},
  vertexShader:`attribute vec2 aMeta;uniform float uOff,uLen,uPx,uT;varying float vA;varying float vHot;
   void main(){vec3 p=position;p.z=mod(p.z+uOff,uLen)-uLen+4.0;p.xy*=1.0+.012*sin(uT*1.4+p.z*.4);
    vec4 mv=modelViewMatrix*vec4(p,1.0);float d=-mv.z;vA=aMeta.x*clamp(1.0-(d-4.0)/(uLen-10.0),0.0,1.0)*clamp(d/2.0,0.0,1.0);vHot=aMeta.y;
    gl_PointSize=max(1.4,uPx*(.06+aMeta.y*.06)/d);gl_Position=projectionMatrix*mv;}`,
  fragmentShader:`varying float vA;varying float vHot;void main(){vec2 c=gl_PointCoord-.5;if(length(c)>.5)discard;float a=(1.0-smoothstep(.38,.5,length(c)))*vA;
   vec3 col=mix(vec3(.9,.9,.87),vec3(.83,.16,.12),vHot);gl_FragColor=vec4(col,a*(.5+.5*vHot));}`});
 const tunnel=new Points(g,pm);const world=new Group();world.add(tunnel);scene.add(world);
 // the links: each one travels down a spiral along the walls, toward the vault, with a short red trail behind it
 const cards=[];const NC=16;
 const trailPos=new Float32Array(NC*6),tg=new BufferGeometry();tg.setAttribute('position',new BufferAttribute(trailPos,3));
 const trails=new LineSegments(tg,new LineBasicMaterial({color:0xD42A1E,transparent:true,opacity:.75}));scene.add(trails);
 for(let i=0;i<NC;i++){const mat=new MeshBasicMaterial({map:card(i),transparent:true,depthWrite:false,side:DoubleSide});
  const m=new Mesh(new PlaneGeometry(1.7,1.0),mat);scene.add(m);cards.push({m,i,z:-2-(i/NC)*92,a0:(i/NC)*Math.PI*2*2.6+hash(i,3),v:2.6+hash(i,9)*1.6})}
 const TW=.045;// how fast a link turns around the tunnel per unit it travels
 const mtx=new Matrix4(),xa=new Vector3(),ya=new Vector3(),za=new Vector3();
 function placeCard(c){const a=c.a0+c.z*TW,R=R0*.92;const x=Math.cos(a)*R,y=Math.sin(a)*R;c.m.position.set(x,y,c.z);
  // long side along the path it travels, face turned in to the middle
  xa.set(-Math.sin(a)*R*TW,Math.cos(a)*R*TW,-1).normalize().negate();za.set(-Math.cos(a),-Math.sin(a),0);ya.crossVectors(za,xa);mtx.makeBasis(xa,ya,za);c.m.quaternion.setFromRotationMatrix(mtx);
  // trail: from just behind the card, back along its path
  const j=c.i*6,a1=c.a0+(c.z+1.0)*TW,a2=c.a0+(c.z+3.2)*TW;trailPos[j]=Math.cos(a1)*R;trailPos[j+1]=Math.sin(a1)*R;trailPos[j+2]=c.z+1.0;trailPos[j+3]=Math.cos(a2)*R;trailPos[j+4]=Math.sin(a2)*R;trailPos[j+5]=c.z+3.2}
 // the arrow, in white lines only
 const lp=[];const box=new EdgesGeometry(new BoxGeometry(.86,.86,.86));const bp=box.attributes.position.array;
 MARK.forEach(([cc,rr])=>{for(let j=0;j<bp.length;j+=3)lp.push(bp[j]+(cc-2),bp[j+1]+(2.5-rr),bp[j+2])});
 const lg=new BufferGeometry();lg.setAttribute('position',new BufferAttribute(new Float32Array(lp),3));
 const lmat=new LineBasicMaterial({color:0xf4f3ee,transparent:true});const arrow=new Group();arrow.add(new LineSegments(lg,lmat));arrow.scale.setScalar(.2);scene.add(arrow);
 let W=0,H=0;
 function size(){const r=wrap.getBoundingClientRect();if(!r.width)return;W=r.width;H=r.height;renderer.setSize(W,H,false);cam.aspect=W/H;cam.fov=FOV();cam.updateProjectionMatrix();
  pm.uniforms.uPx.value=H*Math.min(2,devicePixelRatio||1)/(2*Math.tan(cam.fov*Math.PI/360))}
 size();addEventListener('resize',()=>{if(!document.documentElement.classList.contains('introing'))size()});

 let speed=0,travel=0,t0=performance.now(),phase=RM?'idle':'intro',landAt=0;
 const html=document.documentElement;
 function full(){wrap.style.top='0px';wrap.style.left='0px';wrap.style.width=innerWidth+'px';wrap.style.height=innerHeight+'px'}
 function beginIntro(){if(RM)return;phase='intro';t0=performance.now();scrollTo(0,0);html.classList.add('introing');wrap.classList.remove('landing');full();size();arrow.visible=true;lmat.opacity=1}
 const LANDT=5.6;
 function land(){if(phase!=='intro')return;phase='land';landAt=performance.now();const r=stage.getBoundingClientRect();wrap.classList.add('landing');
  requestAnimationFrame(()=>{wrap.style.top=r.top+'px';wrap.style.left=r.left+'px';wrap.style.width=r.width+'px';wrap.style.height=r.height+'px'});
  setTimeout(()=>{html.classList.remove('introing');wrap.classList.remove('landing');wrap.removeAttribute('style');phase='idle';size();arrow.visible=false;landed=true},950)}
 const skip=()=>{if(phase==='intro')land()};
 $('#skip').addEventListener('click',skip);addEventListener('keydown',e=>{if(phase==='intro'&&(e.key==='Escape'||e.key===' '||e.key==='Enter')){e.preventDefault();skip()}});
 addEventListener('wheel',skip,{passive:true});addEventListener('touchstart',e=>{if(!e.target.closest('#skip'))skip()},{passive:true});
 $('#replay').addEventListener('click',()=>{if(phase==='idle'){beginIntro()}});
 if(!RM&&scrollY<10&&!location.hash)beginIntro();else{phase='idle';arrow.visible=false;landed=true}

 const A=new Vector3(),Lk=new Vector3(),C=new Vector3(),Co=new Vector3(),Lo=new Vector3(),Cc=new Vector3(),Lc=new Vector3(),q0=new Quaternion(),q1=new Quaternion(),qr=new Quaternion(),e0=new Euler(),Z=new Vector3(0,0,1);
 const LANE=new Vector3(-1.75,-1.15,0);
 window.__t4=()=>({phase,t:(performance.now()-t0)/1000});
 let last=performance.now(),run=true,seen=true;
 document.addEventListener('visibilitychange',()=>{run=!document.hidden;last=performance.now()});
 new IntersectionObserver(es=>{seen=es[0].isIntersecting}).observe(stage);
 let filed=0,nextLog=0;
 function frame(now){requestAnimationFrame(frame);if(!run||(!seen&&phase==='idle'))return;const dt=Math.min(.05,(now-last)/1000);last=now;const t=window.__ft4!=null?window.__ft4:(now-t0)/1000;
  let fovAdd=0;
  if(phase==='intro'){
   // A 0-1.5: a slow orbit round the arrow, close. B 1.3-2.8: it turns to point down the tunnel and drops into the side lane,
   // and the camera swings in behind it. C 2.6-4.4: the chase, fast. D 4.2-5.6: the view eases back to the middle and
   // the arrow pulls away toward the vault.
   const kB=smooth(1.3,2.8,t),kC=smooth(2.6,3.3,t)*(1-smooth(4.0,4.8,t)),kD=smooth(4.2,5.5,t);
   speed=.9+kC*28+kB*3;fovAdd=kC*12;
   // the arrow
   e0.set(-.5+Math.sin(t*.7)*.05,1.15-t*.25,.22);q0.setFromEuler(e0);q1.setFromEuler(e0.set(Math.PI/2,0,0));
   const q=q0.clone().slerp(q1,smooth(1.4,2.7,t));
   const bank=(Math.sin(t*1.7)*.32+Math.sin(t*.9)*.12)*kB*(1-kD);q.premultiply(qr.setFromAxisAngle(Z,bank));arrow.quaternion.copy(q);
   const sway=kB*(1-kD);
   A.set(.15,.05,1.2).lerp(LANE,kB);A.x+=Math.sin(t*.95)*.22*sway;A.y+=Math.sin(t*1.35)*.12*sway;
   A.lerp(Lc.set(END_A[0],END_A[1],END_A[2]),kD);arrow.position.copy(A);arrow.scale.setScalar(.2+.03*kB-.08*kD);
   // the camera: orbit, then the chase spot behind and above the arrow, then back to the middle view
   const th=.95-t*.28;Co.set(A.x+Math.sin(th)*2.3,A.y+.45,A.z+Math.cos(th)*2.3);Lo.copy(A);
   Cc.set(A.x+.5,A.y+1.2,A.z+2.65);Lc.set(A.x+.3,A.y+.02,A.z-7);
   const kCam=smooth(1.5,3.0,t);C.copy(Co).lerp(Cc,kCam);Lk.copy(Lo).lerp(Lc,kCam);
   C.lerp(Cc.set(0,0,6),kD);Lk.lerp(Lc.set(0,0,-10),kD);
   cam.position.copy(C);cam.lookAt(Lk);
   if(t>LANDT&&window.__ft4==null)land()}
  else if(phase==='land'){speed+=(2.2-speed)*Math.min(1,dt*2);cam.position.set(0,0,6);cam.lookAt(0,0,-10);const kk=(now-landAt)/900;if(kk<1.1)size();lmat.opacity=Math.max(0,1-kk*2)}
  else{speed+=(2.2-speed)*Math.min(1,dt*2);cam.position.set(0,0,6);cam.lookAt(0,0,-10)}
  cam.fov=FOV()+fovAdd;cam.updateProjectionMatrix();
  travel+=speed*dt;pm.uniforms.uOff.value=travel%LEN;pm.uniforms.uT.value=now/1000;
  world.rotation.z+=dt*.03;
  // links travel away from you, all the same way, a little faster than you do, toward the vault
  const camZ=cam.position.z;
  for(const c of cards){c.z-=c.v*dt*(phase==='intro'?1.3:1);if(c.z<-92){c.z+=96;if(phase==='idle'&&now>nextLog){logIt(c.i+filed);filed++;nextLog=now+1400}}
   const near=camZ-c.z;c.m.material.opacity=clamp((near-2.2)/3)*clamp((96-near)/20);placeCard(c)}
  tg.attributes.position.needsUpdate=true;
  renderer.render(scene,cam)}
 if(RM){for(let i=0;i<4;i++)logIt(i);cards.forEach(placeCard);tg.attributes.position.needsUpdate=true;cam.position.set(0,0,6);cam.lookAt(0,0,-10);size();renderer.render(scene,cam);addEventListener('resize',()=>{size();renderer.render(scene,cam)});goLower();return}
 for(let i=0;i<2;i++)logIt(i);requestAnimationFrame(frame);goLower()}
