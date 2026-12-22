// stash landing, "Clean and techy, the arrow leads": the Globe page's grid, entered behind the arrow.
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

/* ---------------------------------------------------------------- the way in, led by the arrow */
// The opening is dark and full screen. The stash arrow, drawn only in white lines, turns at an angle in front of you,
// points itself down a tunnel and flies in. The links ride along the tunnel's walls, all heading the same way.
// At the end the tunnel settles into the panel, the page turns light, and the arrow, now solid, comes out of the
// tunnel and leads a red thread down the page.
let renderer=null;try{renderer=new WebGLRenderer({canvas:cv,antialias:true,alpha:true,powerPreference:'high-performance'})}catch(e){}
S.THEME='light';S.DOCK='#dock';S.THREAD_FRONT=true;S.MARK=S.MARK||MARK;
let landed=RM;S.AUTO={sel:'#h-out',delay:150,dur:1400,ready:()=>landed};
S.threadStart=()=>{const r=stage.getBoundingClientRect();return{x:r.left+r.width/2+scrollX,y:r.top+r.height/2+scrollY}};
function goLower(){import('./lower.js').then(m=>m.startLower())}
if(!renderer){document.documentElement.classList.add('nogl');for(let i=0;i<4;i++)logIt(i);landed=true;goLower()}else start();

function card(i){const [site,kind]=SITES[i%SITES.length];const Wc=360,Hc=210,c=document.createElement('canvas');c.width=Wc;c.height=Hc;const x=c.getContext('2d');
 x.fillStyle='#fbfaf7';x.fillRect(0,0,Wc,Hc);x.strokeStyle='#111110';x.lineWidth=3;x.strokeRect(1.5,1.5,Wc-3,Hc-3);
 const n=9,p=11,ox=18,oy=18;for(let yy=0;yy<n;yy++)for(let xx=0;xx<n;xx++){const v=hash(i*7+xx,yy+i);const on=(kind==='audio'?yy>n-2-Math.round(v*6):v>.45);x.fillStyle=on?'#111110':'#11111022';x.beginPath();x.arc(ox+xx*p+p/2,oy+yy*p+p/2,on?4:2.2,0,7);x.fill()}
 x.fillStyle='#7d7b75';x.font='500 15px "Azeret Mono",monospace';x.fillText(kind.toUpperCase(),134,40);
 x.fillStyle='#111110';x.font='700 26px Archivo,sans-serif';x.fillText(site,134,74);
 x.fillStyle='#1111101f';x.fillRect(134,92,180,8);x.fillRect(134,110,120,8);
 x.fillStyle=HOT;x.fillRect(18,Hc-34,12,12);x.fillStyle='#4a4945';x.font='500 15px "Azeret Mono",monospace';x.fillText('→ Vault',38,Hc-23);
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.anisotropy=4;return t}

function start(){
 renderer.setPixelRatio(Math.min(devicePixelRatio||1,2));renderer.setClearColor(0,0);
 const scene=new Scene(),cam=new PerspectiveCamera(58,1,.05,200);
 const RINGS=46,PER=64,GAP=2.4,R0=4.2,LEN=RINGS*GAP;const n=RINGS*PER;const pos=new Float32Array(n*3),meta=new Float32Array(n*2);let k=0;
 for(let r=0;r<RINGS;r++)for(let q=0;q<PER;q++){const a=q/PER*Math.PI*2+r*.09,sq=r%7===3;let rx=Math.cos(a),ry=Math.sin(a);if(sq){const m=Math.max(Math.abs(rx),Math.abs(ry));rx/=m;ry/=m}
  const gap=hash(r,q)<.12;const rad=R0*(sq?.84:1);pos.set([rx*rad,ry*rad,-r*GAP],k*3);meta.set([gap?0:1,(q%8===0&&r%2===0)?1:0],k*2);k++}
 const g=new BufferGeometry();g.setAttribute('position',new BufferAttribute(pos,3));g.setAttribute('aMeta',new BufferAttribute(meta,2));
 // uInk: 0 is white dots on the dark opening, 1 is ink dots on the light page
 const pm=new ShaderMaterial({transparent:true,depthWrite:false,uniforms:{uOff:{value:0},uLen:{value:LEN},uPx:{value:1},uT:{value:0},uInk:{value:0}},
  vertexShader:`attribute vec2 aMeta;uniform float uOff,uLen,uPx,uT;varying float vA;varying float vHot;
   void main(){vec3 p=position;p.z=mod(p.z+uOff,uLen)-uLen+4.0;p.xy*=1.0+.012*sin(uT*1.4+p.z*.4);
    vec4 mv=modelViewMatrix*vec4(p,1.0);float d=-mv.z;vA=aMeta.x*clamp(1.0-(d-4.0)/(uLen-10.0),0.0,1.0)*clamp(d/2.0,0.0,1.0);vHot=aMeta.y;
    gl_PointSize=max(1.4,uPx*(.06+aMeta.y*.06)/d);gl_Position=projectionMatrix*mv;}`,
  fragmentShader:`uniform float uInk;varying float vA;varying float vHot;void main(){vec2 c=gl_PointCoord-.5;if(length(c)>.5)discard;float a=(1.0-smoothstep(.38,.5,length(c)))*vA;
   vec3 base=mix(vec3(.93,.93,.9),vec3(.067,.067,.063),uInk);vec3 col=mix(base,vec3(.83,.16,.12),vHot);gl_FragColor=vec4(col,a*(.55+.45*vHot));}`});
 const tunnel=new Points(g,pm);const world=new Group();world.add(tunnel);scene.add(world);
 // the links, lying along the walls and heading the same way down the tunnel
 const cards=[];const NC=14;const cm=[];
 for(let i=0;i<NC;i++){const mat=new MeshBasicMaterial({map:card(i),transparent:true,depthWrite:false,side:DoubleSide});cm.push(mat);
  const m=new Mesh(new PlaneGeometry(1.7,1.0),mat);world.add(m);cards.push({m,i,z:-4-(i/NC)*90,a:(i/NC)*Math.PI*2*2.3+hash(i,3),v:3.2+hash(i,9)*2})}
 const mtx=new Matrix4(),xa=new Vector3(),ya=new Vector3(),za=new Vector3();
 function placeCard(c,rot){const a=c.a+rot,R=R0*.93;c.m.position.set(Math.cos(a)*R,Math.sin(a)*R,c.z);
  // long side along the tunnel, face turned in to the middle
  xa.set(0,0,-1);ya.set(-Math.sin(a),Math.cos(a),0);za.set(-Math.cos(a),-Math.sin(a),0);mtx.makeBasis(xa,ya,za);c.m.quaternion.setFromRotationMatrix(mtx)}
 // the arrow, in white lines only
 const lp=[];const box=new EdgesGeometry(new BoxGeometry(.86,.86,.86));const bp=box.attributes.position.array;
 MARK.forEach(([cc,rr])=>{for(let j=0;j<bp.length;j+=3)lp.push(bp[j]+(cc-2),bp[j+1]+(2.5-rr),bp[j+2])});
 const lg=new BufferGeometry();lg.setAttribute('position',new BufferAttribute(new Float32Array(lp),3));
 const lmat=new LineBasicMaterial({color:0xf4f3ee,transparent:true});const arrow=new Group(),inner=new LineSegments(lg,lmat);arrow.add(inner);arrow.scale.setScalar(.34);scene.add(arrow);
 // a faint inner square for each cube, so the lines read as solid shapes
 let W=0,H=0;
 function size(){const r=wrap.getBoundingClientRect();if(!r.width)return;W=r.width;H=r.height;renderer.setSize(W,H,false);cam.aspect=W/H;cam.fov=W<700?68:58;cam.updateProjectionMatrix();
  pm.uniforms.uPx.value=H*Math.min(2,devicePixelRatio||1)/(2*Math.tan(cam.fov*Math.PI/360))}
 size();addEventListener('resize',()=>{if(!document.documentElement.classList.contains('introing'))size()});

 let speed=0,travel=0,t0=performance.now(),phase=RM?'idle':'intro',landAt=0,rot=0;
 const html=document.documentElement;
 function full(){wrap.style.top='0px';wrap.style.left='0px';wrap.style.width=innerWidth+'px';wrap.style.height=innerHeight+'px'}
 function beginIntro(){if(RM)return;phase='intro';t0=performance.now();scrollTo(0,0);html.classList.add('introing','dark');wrap.classList.remove('landing');full();size();arrow.visible=true}
 const LANDT=4.9;
 function land(){if(phase!=='intro')return;phase='land';landAt=performance.now();const r=stage.getBoundingClientRect();wrap.classList.add('landing');html.classList.remove('dark');
  requestAnimationFrame(()=>{wrap.style.top=r.top+'px';wrap.style.left=r.left+'px';wrap.style.width=r.width+'px';wrap.style.height=r.height+'px'});
  setTimeout(()=>{html.classList.remove('introing');wrap.classList.remove('landing');wrap.removeAttribute('style');phase='idle';size();arrow.visible=false;landed=true},950)}
 const skip=()=>{if(phase==='intro')land()};
 $('#skip').addEventListener('click',skip);addEventListener('keydown',e=>{if(phase==='intro'&&(e.key==='Escape'||e.key===' '||e.key==='Enter')){e.preventDefault();skip()}});
 addEventListener('wheel',skip,{passive:true});addEventListener('touchstart',e=>{if(!e.target.closest('#skip'))skip()},{passive:true});
 $('#replay').addEventListener('click',()=>{if(phase==='idle'){beginIntro()}});
 if(!RM&&scrollY<10&&!location.hash)beginIntro();else{phase='idle';arrow.visible=false;landed=true;pm.uniforms.uInk.value=1}

 const A=new Vector3(),Lk=new Vector3(),C=new Vector3(),q0=new Quaternion(),q1=new Quaternion(),e0=new Euler();
 let last=performance.now(),run=true,seen=true;
 document.addEventListener('visibilitychange',()=>{run=!document.hidden;last=performance.now()});
 new IntersectionObserver(es=>{seen=es[0].isIntersecting}).observe(stage);
 let filed=0,nextLog=0;
 window.__t3=()=>({phase,t:(performance.now()-t0)/1000,cls:html.className,bg:getComputedStyle(wrap).backgroundColor});function frame(now){requestAnimationFrame(frame);if(!run||(!seen&&phase==='idle'))return;const dt=Math.min(.05,(now-last)/1000);last=now;const t=window.__ft3!=null?window.__ft3:(now-t0)/1000;
  let fovAdd=0;
  if(phase==='intro'){
   // A: close, at an angle, slow. B: it turns to point down the tunnel and moves to the middle. C: in, fast. D: settle.
   const kB=smooth(1.3,2.5,t),kC=smooth(2.4,3.2,t)*(1-smooth(3.9,4.7,t));
   speed=.8+kC*30;fovAdd=kC*14;
   e0.set(-.42+Math.sin(t*.8)*.05,1.05-t*.22,.18);q0.setFromEuler(e0);q1.setFromEuler(e0.set(Math.PI/2,0,0));
   const q=q0.clone().slerp(q1,smooth(1.4,2.4,t));if(t>2.4){q.premultiply(new Quaternion().setFromAxisAngle(new Vector3(0,0,1),(t-2.4)*1.6*(1-smooth(3.9,4.7,t))))}
   arrow.quaternion.copy(q);
   A.set(.95*(1-kB),.2*(1-kB)-.1,1.4*(1-kB)+(.4)*kB-smooth(2.5,4.4,t)*9);arrow.position.copy(A);
   arrow.scale.setScalar(.2);
   // the camera: low and to the side at first, then behind it, looking down the tunnel
   C.set(2.3*(1-kB),.7*(1-kB)+.3*kB,5.2-.4*(1-kB));cam.position.copy(C);
   Lk.copy(A).lerp(new Vector3(0,0,-20),smooth(1.8,3.0,t));cam.lookAt(Lk);
   if(t>LANDT&&window.__ft3==null)land()}
  else if(phase==='land'){speed+=(2.2-speed)*Math.min(1,dt*2);cam.position.set(0,0,6);cam.lookAt(0,0,-10);const kk=(now-landAt)/900;if(kk<1.1)size();
   pm.uniforms.uInk.value=Math.min(1,kk*1.4);lmat.opacity=Math.max(0,1-kk*2)}
  else{speed+=(2.2-speed)*Math.min(1,dt*2);cam.position.set(0,0,6);cam.lookAt(0,0,-10);pm.uniforms.uInk.value=1}
  cam.fov=(W<700?68:58)+fovAdd;cam.updateProjectionMatrix();
  travel+=speed*dt;pm.uniforms.uOff.value=travel%LEN;pm.uniforms.uT.value=now/1000;
  rot+=dt*(phase==='intro'?.08:.04);world.rotation.z=rot;
  for(const c of cards){c.z+=(speed-c.v*.6)*dt*(phase==='intro'?1:.6);if(c.z>5){c.z-=96;if(phase==='idle'&&now>nextLog){logIt(c.i+filed);filed++;nextLog=now+1400}}if(c.z<-96)c.z+=96;c.m.material.opacity=Math.max(0,Math.min(1,(1.2-c.z)/3));placeCard(c,0)}
  renderer.render(scene,cam)}
 if(RM){for(let i=0;i<4;i++)logIt(i);cards.forEach(c=>placeCard(c,0));cam.position.set(0,0,6);cam.lookAt(0,0,-10);renderer.render(scene,cam);size();renderer.render(scene,cam);addEventListener('resize',()=>renderer.render(scene,cam));goLower();return}
 for(let i=0;i<2;i++)logIt(i);requestAnimationFrame(frame);goLower()}
