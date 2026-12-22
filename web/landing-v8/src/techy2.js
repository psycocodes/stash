// stash landing, "Clean and techy, steer it": the Globe page's grid, a tunnel you can fly.
// It opens with a two-second flight through a tunnel of dotted rings and link cards, full screen, which then
// settles into the hero panel and keeps running there: links fly down the tunnel into the Vault, and each one
// is logged with a blocky progress bar. Nothing here waits for the visitor to scroll.
import {WebGLRenderer,Scene,PerspectiveCamera,BufferGeometry,BufferAttribute,Points,ShaderMaterial,Mesh,PlaneGeometry,
 CanvasTexture,SRGBColorSpace,Group,Raycaster,Vector2,Vector3} from 'three';

const S=window.STASH,RM=S.RM;
const $=s=>document.querySelector(s);
const stage=$('#stage'),wrap=$('#tunwrap'),cv=$('#tun'),logEl=$('#log'),lc=$('#lc');
const HOT='#0a7d70';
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

/* ---------------------------------------------------------------- the tunnel, which you can fly */
// Drag (or move the pointer) to steer. Hold to go faster. Click or tap a link card to stash it: it drops into the
// Vault at the end of the tunnel and shows up in the log. Left alone, it steers itself and keeps filing links.
let renderer=null;try{renderer=new WebGLRenderer({canvas:cv,antialias:true,alpha:true,powerPreference:'high-performance'})}catch(e){}
if(!renderer){document.documentElement.classList.add('nogl');for(let i=0;i<4;i++)logIt(i)}else start();

function card(i){const [site,kind]=SITES[i%SITES.length];const Wc=360,Hc=210,c=document.createElement('canvas');c.width=Wc;c.height=Hc;const x=c.getContext('2d');
 x.fillStyle='#fbfaf7';x.fillRect(0,0,Wc,Hc);x.strokeStyle='#111110';x.lineWidth=3;x.strokeRect(1.5,1.5,Wc-3,Hc-3);
 const n=9,p=11,ox=18,oy=18;for(let yy=0;yy<n;yy++)for(let xx=0;xx<n;xx++){const v=hash(i*7+xx,yy+i);const on=(kind==='audio'?yy>n-2-Math.round(v*6):v>.45);x.fillStyle=on?'#111110':'#11111022';x.beginPath();x.arc(ox+xx*p+p/2,oy+yy*p+p/2,on?4:2.2,0,7);x.fill()}
 x.fillStyle='#7d7b75';x.font='500 15px GeistMono,monospace';x.fillText(kind.toUpperCase(),134,40);
 x.fillStyle='#111110';x.font='700 24px "Mona Sans",Geist,sans-serif';x.fillText(site,134,74);
 x.fillStyle='#1111101f';x.fillRect(134,92,180,8);x.fillRect(134,110,120,8);
 x.fillStyle=HOT;x.fillRect(18,Hc-34,12,12);x.fillStyle='#4a4945';x.font='500 15px GeistMono,monospace';x.fillText('tap to stash',38,Hc-23);
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.anisotropy=4;return t}

function start(){
 renderer.setPixelRatio(Math.min(devicePixelRatio||1,2));renderer.setClearColor(0,0);
 const scene=new Scene(),cam=new PerspectiveCamera(62,1,.1,200);
 const RINGS=46,PER=64,GAP=2.4,R0=4.2,LEN=RINGS*GAP;const n=RINGS*PER;const pos=new Float32Array(n*3),meta=new Float32Array(n*2);let k=0;
 for(let r=0;r<RINGS;r++)for(let q=0;q<PER;q++){const a=q/PER*Math.PI*2+r*.09,sq=r%7===3;let rx=Math.cos(a),ry=Math.sin(a);if(sq){const m=Math.max(Math.abs(rx),Math.abs(ry));rx/=m;ry/=m}
  const gap=hash(r,q)<.12;const rad=R0*(sq?.84:1);pos.set([rx*rad,ry*rad,-r*GAP],k*3);meta.set([gap?0:1,(q%8===0&&r%2===0)?1:0],k*2);k++}
 const g=new BufferGeometry();g.setAttribute('position',new BufferAttribute(pos,3));g.setAttribute('aMeta',new BufferAttribute(meta,2));
 // the rings bend toward where you steer, so the tunnel curves ahead of you
 const pm=new ShaderMaterial({transparent:true,depthWrite:false,uniforms:{uOff:{value:0},uLen:{value:LEN},uPx:{value:1},uT:{value:0},uBend:{value:new Vector2()},uBoost:{value:0}},
  vertexShader:`attribute vec2 aMeta;uniform float uOff,uLen,uPx,uT,uBoost;uniform vec2 uBend;varying float vA;varying float vHot;
   void main(){vec3 p=position;p.z=mod(p.z+uOff,uLen)-uLen+4.0;p.xy*=1.0+.012*sin(uT*1.4+p.z*.4);
    float dz=max(0.0,-p.z);p.xy+=uBend*dz*dz*.004;
    vec4 mv=modelViewMatrix*vec4(p,1.0);float d=-mv.z;vA=aMeta.x*clamp(1.0-(d-4.0)/(uLen-10.0),0.0,1.0)*clamp(d/2.0,0.0,1.0);vHot=aMeta.y;
    gl_PointSize=max(1.4,uPx*(.06+aMeta.y*.06+uBoost*.03)/d);gl_Position=projectionMatrix*mv;}`,
  fragmentShader:`varying float vA;varying float vHot;void main(){vec2 c=gl_PointCoord-.5;if(length(c)>.5)discard;float a=(1.0-smoothstep(.38,.5,length(c)))*vA;
   vec3 col=mix(vec3(.067,.067,.063),vec3(.04,.49,.44),vHot);gl_FragColor=vec4(col,a*(.55+.45*vHot));}`});
 const tunnel=new Points(g,pm);const world=new Group();world.add(tunnel);scene.add(world);
 const cards=[];const NC=12;
 function CardMat(tex){return new ShaderMaterial({transparent:true,depthWrite:false,uniforms:{map:{value:tex},uA:{value:1},uHot:{value:0}},
  vertexShader:`varying vec2 vUv;varying float vD;void main(){vUv=uv;vec4 mv=modelViewMatrix*vec4(position,1.0);vD=-mv.z;gl_Position=projectionMatrix*mv;}`,
  fragmentShader:`uniform sampler2D map;uniform float uA,uHot;varying vec2 vUv;varying float vD;void main(){vec4 c=texture2D(map,vUv);float fog=clamp(1.0-(vD-3.0)/50.0,0.0,1.0);
   float e=step(vUv.x,.025)+step(.975,vUv.x)+step(vUv.y,.04)+step(.96,vUv.y);c.rgb=mix(c.rgb,vec3(.04,.49,.44),clamp(e,0.0,1.0)*uHot);
   gl_FragColor=vec4(c.rgb,c.a*uA*fog*clamp((vD-.6)/1.6,0.0,1.0));}`})}
 for(let i=0;i<NC;i++){const m=new Mesh(new PlaneGeometry(1.5,.875),CardMat(card(i)));world.add(m);
  cards.push({m,i,z:-(i/NC)*60,a:hash(i,3)*Math.PI*2,rad:1.4+hash(i,5)*1.9,spin:(hash(i,8)-.5)*.6,st:'ride',t:0})}
 let W=0,H=0;
 function size(){const r=wrap.getBoundingClientRect();if(!r.width)return;W=r.width;H=r.height;renderer.setSize(W,H,false);cam.aspect=W/H;cam.fov=W<700?72:62;cam.updateProjectionMatrix();
  pm.uniforms.uPx.value=H*Math.min(2,devicePixelRatio||1)/(2*Math.tan(cam.fov*Math.PI/360))}
 size();addEventListener('resize',()=>{if(!document.documentElement.classList.contains('introing'))size()});

 // the opening: full screen, fast, then it settles into the panel
 let speed=0,travel=0,t0=performance.now(),phase=RM?'idle':'intro',landAt=0;
 const html=document.documentElement;
 function full(){wrap.style.top='0px';wrap.style.left='0px';wrap.style.width=innerWidth+'px';wrap.style.height=innerHeight+'px'}
 function beginIntro(){if(RM)return;phase='intro';t0=performance.now();scrollTo(0,0);html.classList.add('introing');wrap.classList.remove('landing');full();size()}
 function land(){if(phase!=='intro')return;phase='land';landAt=performance.now();const r=stage.getBoundingClientRect();wrap.classList.add('landing');
  requestAnimationFrame(()=>{wrap.style.top=r.top+'px';wrap.style.left=r.left+'px';wrap.style.width=r.width+'px';wrap.style.height=r.height+'px'});
  setTimeout(()=>{html.classList.remove('introing');wrap.classList.remove('landing');wrap.removeAttribute('style');phase='idle';size()},950)}
 const skip=()=>{if(phase==='intro')land()};
 $('#skip').addEventListener('click',skip);addEventListener('keydown',e=>{if(phase==='intro'&&(e.key==='Escape'||e.key===' '||e.key==='Enter')){e.preventDefault();skip()}});
 addEventListener('wheel',skip,{passive:true});addEventListener('touchstart',e=>{if(!e.target.closest('#skip'))skip()},{passive:true});
 $('#replay').addEventListener('click',()=>{if(phase==='idle')beginIntro()});
 if(!RM&&scrollY<10&&!location.hash)beginIntro();else phase='idle';

 /* ---------------- steering */
 let sx=0,sy=0,tx=0,ty=0,boostT=0,boost=0,lastInput=-1e9,hover=null,pressAt=0,downAt=null,moved=0;
 const ray=new Raycaster(),nd=new Vector2();
 const touchy=matchMedia('(pointer:coarse)').matches;
 $('#how2').textContent=touchy?'Drag to steer · Tap a link to stash it':'Move to steer · Hold to speed up · Click a link to stash it';
 function local(e){const r=stage.getBoundingClientRect();return[(e.clientX-r.left)/r.width*2-1,-((e.clientY-r.top)/r.height*2-1)]}
 function pick(x,y){nd.set(x,y);ray.setFromCamera(nd,cam);const hits=ray.intersectObjects(cards.filter(c=>c.st==='ride').map(c=>c.m));return hits.length?cards.find(c=>c.m===hits[0].object):null}
 function stashCard(c,user){if(!c||c.st!=='ride')return;c.st='go';c.t=0;c.from=c.m.position.clone();if(!user)return;lastInput=performance.now();stage.classList.add('got');setTimeout(()=>stage.classList.remove('got'),400)}
 stage.addEventListener('pointermove',e=>{if(phase!=='idle')return;const [x,y]=local(e);lastInput=performance.now();
  if(e.pointerType==='touch'){if(downAt){tx=Math.max(-1,Math.min(1,tx+(e.movementX||0)/stage.clientWidth*3));moved+=Math.abs(e.movementX||0)+Math.abs(e.movementY||0)}}
  else{tx=x;ty=y;const c=pick(x,y);hover=c;stage.style.cursor=c?'pointer':'crosshair'}},{passive:true});
 stage.addEventListener('pointerdown',e=>{if(phase!=='idle'||e.target.closest('button,a'))return;downAt=local(e);pressAt=performance.now();moved=0;lastInput=pressAt});
 const up=e=>{if(!downAt)return;const held=performance.now()-pressAt;if(held<260&&moved<14){const c=pick(downAt[0],downAt[1]);if(c)stashCard(c,1)}downAt=null;boostT=0};
 stage.addEventListener('pointerup',up);stage.addEventListener('pointercancel',()=>{downAt=null;boostT=0});stage.addEventListener('pointerleave',()=>{hover=null;if(!touchy){downAt=null;boostT=0}});
 // keys, once the tunnel has focus
 stage.addEventListener('keydown',e=>{if(phase!=='idle')return;const st=.35;lastInput=performance.now();
  if(e.key==='ArrowLeft'){tx=Math.max(-1,tx-st);e.preventDefault()}else if(e.key==='ArrowRight'){tx=Math.min(1,tx+st);e.preventDefault()}
  else if(e.key==='ArrowUp'){ty=Math.min(1,ty+st);e.preventDefault()}else if(e.key==='ArrowDown'){ty=Math.max(-1,ty-st);e.preventDefault()}
  else if(e.key===' '){boostT=1;e.preventDefault()}else if(e.key==='Enter'){const near=cards.filter(c=>c.st==='ride'&&c.z>-14&&c.z<0).sort((a,b)=>b.z-a.z)[0];stashCard(near,1);e.preventDefault()}});
 stage.addEventListener('keyup',e=>{if(e.key===' ')boostT=0});

 let last=performance.now(),run=true,seen=true;
 document.addEventListener('visibilitychange',()=>{run=!document.hidden;last=performance.now()});
 const io=new IntersectionObserver(es=>{seen=es[0].isIntersecting});io.observe(stage);
 let filed=0,autoNext=0;const VZ=-34;
 function frame(now){requestAnimationFrame(frame);if(!run||(!seen&&phase==='idle'))return;const dt=Math.min(.05,(now-last)/1000);last=now;const t=(now-t0)/1000;
  // a press that lasts becomes a boost
  if(downAt&&now-pressAt>260&&moved<14)boostT=1;
  boost+=(boostT-boost)*Math.min(1,dt*(boostT?3:2));
  const idle=now-lastInput>3200;
  if(idle&&phase==='idle'){tx=Math.sin(now/2600)*.55;ty=Math.sin(now/3700)*.35}
  sx+=(tx-sx)*Math.min(1,dt*2.4);sy+=(ty-sy)*Math.min(1,dt*2.4);
  if(phase==='intro'){speed=26*smooth(0,.5,t)*(1-.75*smooth(1.6,2.3,t));if(t>2.25)land();if(phase==='land')landAt=now}
  else{const target=(phase==='land'?3:2.4)+boost*24;speed+=(target-speed)*Math.min(1,dt*2.2)}
  if(phase==='land'){const kk=(now-landAt)/900;if(kk<1.1)size()}
  travel+=speed*dt;pm.uniforms.uOff.value=travel%LEN;pm.uniforms.uT.value=now/1000;pm.uniforms.uBoost.value=boost;
  pm.uniforms.uBend.value.set(-sx*1.6,-sy*1.2);
  world.rotation.z+=dt*(phase==='intro'?.35*speed/26:.05+sx*.25);
  // left alone, it files a link every couple of seconds
  if(idle&&phase==='idle'&&now>autoNext){const c=cards.filter(c=>c.st==='ride'&&c.z>-20&&c.z<-4)[0];if(c){stashCard(c);lastInput=now-4000}autoNext=now+2300}
  for(const c of cards){
   if(c.st==='go'){c.t+=dt/1.1;const u=Math.min(1,c.t);const e=u<.5?2*u*u:1-Math.pow(-2*u+2,2)/2;
    c.m.position.set(c.from.x*(1-e),c.from.y*(1-e),c.from.z+(VZ-c.from.z)*e);c.m.rotation.z+=dt*4*(1-e);c.m.scale.setScalar(1-.85*e);c.m.material.uniforms.uHot.value=1;
    if(u>=1){c.st='ride';c.z=-60+Math.random()*4;c.m.scale.setScalar(1);c.m.material.uniforms.uHot.value=0;logIt(c.i+filed);filed+=1}
    continue}
   const v=(phase==='intro'?-.2*speed:2+boost*10);c.z-=v*dt;if(c.z<-58){c.z+=60}if(c.z>6)c.z-=60;
   const a=c.a+now/1000*.12*(c.i%2?1:-1);const shrink=clamp((-c.z)/40);const bz=Math.max(0,-c.z);
   c.m.position.set(Math.cos(a)*c.rad*(1-shrink*.65)-sx*1.6*bz*bz*.004,Math.sin(a)*c.rad*(1-shrink*.65)-sy*1.2*bz*bz*.004,c.z);
   c.m.rotation.set(0,0,c.spin+Math.sin(now/1500+c.i)*.08);c.m.material.uniforms.uA.value=1;c.m.material.uniforms.uHot.value+=((hover===c?1:0)-c.m.material.uniforms.uHot.value)*.2}
  cam.position.set(sx*.9,sy*.7,6);cam.lookAt(sx*2.6,sy*2,-10);cam.fov=(W<700?72:62)+boost*14;cam.updateProjectionMatrix();
  renderer.render(scene,cam)}
 if(RM){for(let i=0;i<4;i++)logIt(i);renderer.render(scene,cam);size();renderer.render(scene,cam);addEventListener('resize',()=>renderer.render(scene,cam));
  // without motion it still answers a click: the card is filed at once
  stage.addEventListener('click',e=>{const [x,y]=local(e);const c=pick(x,y);if(c){logIt(c.i+filed);filed++}});return}
 for(let i=0;i<2;i++)logIt(i);requestAnimationFrame(frame)}
