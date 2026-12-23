// stash landing, "Clean and techy, the arrow goes in": the first page only. A white, inked opening that you
// scroll into: the arrow arcs into a bending tunnel, ink floods the screen, and it comes back as the stash mark.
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
$('#vm')&&($('#vm').innerHTML=markSVG(HOT));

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

/* ---------------------------------------------------------------- the arrow goes in */
// One pinned hero. White first, like a comic panel: the stash arrow is drawn in ink lines, large at the left, at the
// mouth of a tunnel whose far end sits right of centre, with link cards on the walls. Scrolling sends the arrow
// along an arc into the far end; the tunnel bends like a road at speed and trails stream past; ink floods out from
// the far end and the page turns black; then the arrow comes back out and settles in the middle as the stash mark.
//
// CAM holds every number for the camera path, so a new angle can be tried by changing it alone.
const PH=()=>innerWidth<760;
const CAM={
 fov:()=>PH()?84:76,                                  // a wide lens, for a drastic perspective
 cam:()=>PH()?[0,-.2,4.4]:[0,-.35,4.2],               // camera in the hero
 look:()=>PH()?[-.9,.25,-10]:[-1.7,.05,-10],          // looking a little left, so the far end sits right of centre
 rest:()=>PH()?[-.55,1.3,1.35]:[-1.95,.78,1.05],      // where the ink arrow waits, large, at the left
 arc:()=>PH()?[-.2,2.6,-7]:[-.9,2.8,-8],              // the high point of its arc into the far end
 far:-46,                                              // how deep it goes
 roll:.9,bend:[7.5,3.4],lookAhead:-16,
 logo:()=>PH()?[0,.75,1.4]:[0,.62,1.1],                // where it settles in the dark, facing you as the stash mark
 endCam:[0,0,6.2],endLook:[0,0,-10],
};
let renderer=null;try{renderer=new WebGLRenderer({canvas:cv,antialias:true,alpha:true,powerPreference:'high-performance'})}catch(e){}
const dive=$('#dive'),diveIn=$('.dive-in'),html=document.documentElement,ink=$('#ink'),ix=ink.getContext('2d');
function lightCard(i){const [site,kind]=SITES[i%SITES.length];const Wc=360,Hc=210,c=document.createElement('canvas');c.width=Wc;c.height=Hc;const x=c.getContext('2d');
 x.fillStyle='#fbfaf7';x.fillRect(0,0,Wc,Hc);x.strokeStyle='#111110';x.lineWidth=3;x.strokeRect(1.5,1.5,Wc-3,Hc-3);
 const n=9,p=11,ox=18,oy=18;for(let yy=0;yy<n;yy++)for(let xx=0;xx<n;xx++){const v=hash(i*7+xx,yy+i);const on=(kind==='audio'?yy>n-2-Math.round(v*6):v>.45);x.fillStyle=on?'#111110':'#11111022';x.beginPath();x.arc(ox+xx*p+p/2,oy+yy*p+p/2,on?4:2.2,0,7);x.fill()}
 x.fillStyle='#7d7b75';x.font='500 15px "Azeret Mono",monospace';x.fillText(kind.toUpperCase(),134,40);
 x.fillStyle='#111110';x.font='700 26px Archivo,sans-serif';x.fillText(site,134,74);
 x.fillStyle='#1111101f';x.fillRect(134,92,180,8);x.fillRect(134,110,120,8);
 x.fillStyle=HOT;x.fillRect(18,Hc-34,12,12);x.fillStyle='#4a4945';x.font='500 15px "Azeret Mono",monospace';x.fillText('→ Vault',38,Hc-23);
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.anisotropy=4;return t}
function darkCard(i){const [site,kind]=SITES[i%SITES.length];const Wc=360,Hc=210,c=document.createElement('canvas');c.width=Wc;c.height=Hc;const x=c.getContext('2d');
 x.fillStyle='#141415';x.fillRect(0,0,Wc,Hc);x.strokeStyle='#EDEBE5';x.lineWidth=2;x.strokeRect(1,1,Wc-2,Hc-2);
 x.fillStyle='#EDEBE5';[[0,0],[Wc-7,0],[0,Hc-7],[Wc-7,Hc-7]].forEach(([a,b])=>x.fillRect(a,b,7,7));
 const n=9,p=11,ox=18,oy=18;for(let yy=0;yy<n;yy++)for(let xx=0;xx<n;xx++){const v=hash(i*7+xx,yy+i);const on=(kind==='audio'?yy>n-2-Math.round(v*6):v>.45);x.fillStyle=on?'#EDEBE5':'#EDEBE526';x.beginPath();x.arc(ox+xx*p+p/2,oy+yy*p+p/2,on?4:2.2,0,7);x.fill()}
 x.fillStyle='#8f8d86';x.font='500 15px "Azeret Mono",monospace';x.fillText(kind.toUpperCase(),134,40);
 x.fillStyle='#EDEBE5';x.font='700 26px Archivo,sans-serif';x.fillText(site,134,74);
 x.fillStyle='#EDEBE51f';x.fillRect(134,92,180,8);x.fillRect(134,110,120,8);
 x.fillStyle=HOT;x.fillRect(18,Hc-34,12,12);x.fillStyle='#b9b7b0';x.font='500 15px "Azeret Mono",monospace';x.fillText('→ Vault',38,Hc-23);
 const t=new CanvasTexture(c);t.colorSpace=SRGBColorSpace;t.anisotropy=4;return t}

// one bend function, the same in the shaders and here
const NEAR=3.0;
function bendAt(z,t,amt,out){const d=Math.max(0,NEAR-z);let k=Math.min(1.4,d/60);k*=k;out.x=CAM.bend[0]*Math.sin(d*.045+t*.5)*k*amt;out.y=CAM.bend[1]*Math.sin(d*.06+t*.37+1.3)*k*amt;return out}
const BEND_GLSL=`uniform float uBend,uT,uAX,uAY;vec2 bend(float z){float d=max(0.0,${NEAR.toFixed(1)}-z);float k=min(1.4,d/60.0);k*=k;return vec2(uAX*sin(d*.045+uT*.5),uAY*sin(d*.06+uT*.37+1.3))*k*uBend;}`;

if(!renderer){html.classList.add('nogl','paper');}else start();

function start(){
 const DPR=Math.min(devicePixelRatio||1,PH()?1.5:2);renderer.setPixelRatio(DPR);renderer.autoClear=false;
 const scene=new Scene(),cam=new PerspectiveCamera(70,1,.05,200);
 const common={uBend:{value:0},uT:{value:0},uAX:{value:CAM.bend[0]},uAY:{value:CAM.bend[1]}};
 // the tunnel: rings of dots
 const RINGS=46,PER=64,GAP=2.4,R0=4.2,LEN=RINGS*GAP;const n=RINGS*PER;const pos=new Float32Array(n*3),meta=new Float32Array(n*2);let k=0;
 for(let r=0;r<RINGS;r++)for(let q=0;q<PER;q++){const a=q/PER*Math.PI*2+r*.09,sq=r%7===3;let rx=Math.cos(a),ry=Math.sin(a);if(sq){const m=Math.max(Math.abs(rx),Math.abs(ry));rx/=m;ry/=m}
  const gap=hash(r,q)<.12;const rad=R0*(sq?.84:1);pos.set([rx*rad,ry*rad,-r*GAP],k*3);meta.set([gap?0:1,(q%8===0&&r%2===0)?1:0],k*2);k++}
 const g=new BufferGeometry();g.setAttribute('position',new BufferAttribute(pos,3));g.setAttribute('aMeta',new BufferAttribute(meta,2));
 const pm=new ShaderMaterial({transparent:true,depthWrite:false,uniforms:{...common,uOff:{value:0},uLen:{value:LEN},uPx:{value:1},uInk:{value:1}},
  vertexShader:`attribute vec2 aMeta;uniform float uOff,uLen,uPx;varying float vA;varying float vHot;${BEND_GLSL}
   void main(){vec3 p=position;p.z=mod(p.z+uOff,uLen)-uLen+4.0;p.xy*=1.0+.012*sin(uT*1.4+p.z*.4);p.xy+=bend(p.z);
    vec4 mv=modelViewMatrix*vec4(p,1.0);float d=-mv.z;vA=aMeta.x*clamp(1.0-(d-4.0)/(uLen-10.0),0.0,1.0)*clamp(d/1.5,0.0,1.0);vHot=aMeta.y;
    gl_PointSize=max(1.4,uPx*(.06+aMeta.y*.06)/d);gl_Position=projectionMatrix*mv;}`,
  fragmentShader:`uniform float uInk;varying float vA;varying float vHot;void main(){vec2 c=gl_PointCoord-.5;if(length(c)>.5)discard;float a=(1.0-smoothstep(.38,.5,length(c)))*vA;
   vec3 base=mix(vec3(.9,.9,.87),vec3(.067,.067,.063),uInk);vec3 col=mix(base,vec3(.83,.16,.12),vHot);gl_FragColor=vec4(col,a*(.55+.45*vHot));}`});
 scene.add(new Points(g,pm));
 // trails: thin strips on the walls; red ones run ahead toward the vault, the others rush back past you
 const NS=170,sp=new Float32Array(NS*4*3),sa=new Float32Array(NS*4*4),su=new Float32Array(NS*4*2),idx=[];
 for(let i=0;i<NS;i++){const red=i%3!==0;const a=hash(i,1)*Math.PI*2,z0=-hash(i,2)*LEN,len=red?3+hash(i,3)*7:5+hash(i,4)*12,spd=red?-(.45+hash(i,5)*.4):(1.5+hash(i,6)*.8);
  for(let c=0;c<4;c++){const j=i*4+c;sa.set([a,z0,len,spd],j*4);su.set([c>>1,(c&1)?1:-1],j*2);sp.set([0,0,red?1:0],j*3)}
  const b=i*4;idx.push(b,b+1,b+2,b+2,b+1,b+3)}
 const sg=new BufferGeometry();sg.setAttribute('position',new BufferAttribute(sp,3));sg.setAttribute('aS',new BufferAttribute(sa,4));sg.setAttribute('aUV',new BufferAttribute(su,2));sg.setIndex(idx);
 const smat=new ShaderMaterial({transparent:true,depthWrite:false,side:DoubleSide,uniforms:{...common,uOff:{value:0},uLen:{value:LEN},uOn:{value:0},uDark:{value:0},uStretch:{value:1}},
  vertexShader:`attribute vec4 aS;attribute vec2 aUV;uniform float uOff,uLen,uStretch;varying float vA;varying float vRed;${BEND_GLSL}
   void main(){float a=aS.x;float len=aS.z*uStretch;float z0=mod(aS.y+uOff*aS.w,uLen)-uLen+4.0;float z=z0+aUV.x*len*(aS.w<0.0?1.0:-1.0);
    vec2 base=vec2(cos(a),sin(a))*${(R0*.97).toFixed(2)};vec2 tg=vec2(-sin(a),cos(a));vec3 p=vec3(base+tg*aUV.y*.05,z);p.xy+=bend(z);
    vec4 mv=modelViewMatrix*vec4(p,1.0);float d=-mv.z;vRed=position.z;
    float head=aS.w<0.0?1.0-aUV.x:aUV.x;vA=pow(head,1.6)*clamp(d/3.0,0.0,1.0)*clamp(1.0-d/(uLen-8.0),0.0,1.0);gl_Position=projectionMatrix*mv;}`,
  fragmentShader:`uniform float uOn,uDark;varying float vA;varying float vRed;void main(){vec3 red=vec3(.83,.16,.12);vec3 pale=mix(vec3(.07,.07,.065),vec3(.93,.92,.88),uDark);
   gl_FragColor=vec4(mix(pale,red,vRed),vA*uOn*mix(.7,.9,vRed)*mix(.55,1.0,uDark));}`});
 scene.add(new Mesh(sg,smat));
 // big link cards lying on the walls, travelling one way down a spiral toward the vault
 const cards=[];const NC=12;const TW=.04,trailPos=new Float32Array(NC*6),tg=new BufferGeometry();tg.setAttribute('position',new BufferAttribute(trailPos,3));
 const trails=new LineSegments(tg,new LineBasicMaterial({color:0xD42A1E,transparent:true,opacity:.75}));scene.add(trails);
 // the first two sit where the sketch has them: one on the floor in front, one high on the right
 const seed=[[-Math.PI/2,-1.2],[Math.PI*.2,-5.5],[Math.PI*.95,-9],[Math.PI*1.35,-14]];
 for(let i=0;i<NC;i++){const L=lightCard(i),D=darkCard(i);const mat=new MeshBasicMaterial({map:L,transparent:true,depthWrite:false,side:DoubleSide});
  const m=new Mesh(new PlaneGeometry(2.7,1.58),mat);scene.add(m);
  const [a,z]=seed[i]||[hash(i,3)*6.28,-16-(i-4)*10];cards.push({m,L,D,i,z,a0:a-z*TW,v:2.6+hash(i,9)*1.6})}
 const mtx=new Matrix4(),xa=new Vector3(),ya=new Vector3(),za=new Vector3(),bo={x:0,y:0},bo2={x:0,y:0},bo3={x:0,y:0};
 function placeCard(c,t,amt){const a=c.a0+c.z*TW,R=R0*.93;bendAt(c.z,t,amt,bo);c.m.position.set(Math.cos(a)*R+bo.x,Math.sin(a)*R+bo.y,c.z);
  xa.set(-Math.sin(a)*R*TW,Math.cos(a)*R*TW,-1).normalize().negate();za.set(-Math.cos(a),-Math.sin(a),0);ya.crossVectors(za,xa);mtx.makeBasis(xa,ya,za);c.m.quaternion.setFromRotationMatrix(mtx);
  const j=c.i*6,a1=c.a0+(c.z+1.5)*TW,a2=c.a0+(c.z+4)*TW;bendAt(c.z+1.5,t,amt,bo);bendAt(c.z+4,t,amt,bo2);
  trailPos[j]=Math.cos(a1)*R+bo.x;trailPos[j+1]=Math.sin(a1)*R+bo.y;trailPos[j+2]=c.z+1.5;trailPos[j+3]=Math.cos(a2)*R+bo2.x;trailPos[j+4]=Math.sin(a2)*R+bo2.y;trailPos[j+5]=c.z+4}
 // the arrow is only its edges, drawn on the 2D canvas so the strokes look inked
 const EDGES=[];{const e=new EdgesGeometry(new BoxGeometry(.86,.86,.86)).attributes.position.array;
  // draw order: top of the shaft first, then down to the tip, like a hand would
  MARK.map((m,i)=>[m,i]).sort((a,b)=>a[0][1]-b[0][1]||a[0][0]-b[0][0]).forEach(([[cc,rr]])=>{for(let j=0;j<e.length;j+=6)EDGES.push([e[j]+(cc-2),e[j+1]+(2.5-rr),e[j+2],e[j+3]+(cc-2),e[j+4]+(2.5-rr),e[j+5]])})}
 const arrow=new Group();scene.add(arrow);const va=new Vector3(),vb=new Vector3();

 let VW=innerWidth,VH=innerHeight;
 function sizeAll(){VW=innerWidth;VH=innerHeight;renderer.setSize(VW,VH,false);ink.width=Math.round(VW*DPR);ink.height=Math.round(VH*DPR);
  const bh=$('.bar')?.offsetHeight||58;diveIn.style.top=bh+'px';diveIn.style.height=`calc(100svh - ${bh}px)`}
 sizeAll();addEventListener('resize',sizeAll);
 const R={x:0,y:0,w:1,h:1},lerp=(a,b,t)=>a+(b-a)*t;
 let introW=RM?0:1;

 let t0=performance.now(),phase=RM?'idle':'intro',landAt=0,travel=0,speed=1,boost=0,hold=false,lastY=scrollY,vel=0,dark=-1,P=0;
 const skip=()=>{if(phase==='intro')land()};
 function land(){if(phase!=='intro')return;phase='land';landAt=performance.now();html.classList.remove('introing')}
 $('#skip').addEventListener('click',skip);addEventListener('keydown',e=>{if(phase==='intro'&&(e.key==='Escape'||e.key===' '||e.key==='Enter')){e.preventDefault();skip()}});
 addEventListener('wheel',skip,{passive:true});addEventListener('touchstart',e=>{if(!e.target.closest('#skip'))skip()},{passive:true});
 $('#replay').addEventListener('click',()=>{if(phase==='idle'&&P<=0){phase='intro';t0=performance.now();introW=1;html.classList.add('introing')}});
 const inR=e=>e.clientX>=R.x&&e.clientX<=R.x+R.w&&e.clientY>=R.y&&e.clientY<=R.y+R.h;
 addEventListener('pointerdown',e=>{if(phase==='idle'&&inR(e)&&!e.target.closest('a,button'))hold=true});addEventListener('pointerup',()=>hold=false);addEventListener('pointercancel',()=>hold=false);
 if(!RM&&scrollY<10&&!location.hash){html.classList.add('introing')}else{phase='idle';introW=0}
 window.__t5=()=>({phase,P,dark});

 const qr=new Quaternion(),q1=new Quaternion(),Z=new Vector3(0,0,1),DOWN=new Vector3(0,-1,0),A=new Vector3(),C=new Vector3(),Lk=new Vector3(),tmp=new Vector3(),tmp2=new Vector3(),dir=new Vector3();
 const P0=new Vector3(),P1=new Vector3(),P2=new Vector3();
 let last=performance.now(),run=true,boil=0;
 document.addEventListener('visibilitychange',()=>{run=!document.hidden;last=performance.now()});
 function speedLines(cx,cy,amt,t,col){if(amt<=.01)return;const N=PH()?50:80,Rm=Math.hypot(R.w,R.h)*.8*DPR;ix.fillStyle=col;const fr=Math.floor(t*12);
  for(let i=0;i<N;i++){if(hash(i,fr)>.3+amt*.65)continue;const a=i/N*Math.PI*2+hash(i,fr+3)*.07;const r0=Rm*(.42+.3*hash(i+5,fr)-.2*amt),w=.002+.007*hash(i,fr+7);
   ix.beginPath();ix.moveTo(cx+Math.cos(a-w)*Rm,cy+Math.sin(a-w)*Rm);ix.lineTo(cx+Math.cos(a)*r0,cy+Math.sin(a)*r0);ix.lineTo(cx+Math.cos(a+w)*Rm,cy+Math.sin(a+w)*Rm);ix.fill()}}
 function inkFlood(cx,cy,k,t){if(k<=0)return;const Rm=Math.hypot(R.w,R.h)*1.05*DPR,e=k*k*(3-2*k),r=Rm*e;ix.fillStyle='#0B0B0C';ix.beginPath();
  const N=140;for(let i=0;i<=N;i++){const a=i/N*Math.PI*2,h=hash(i%N,7);const spike=h>.8?(.2+.35*hash(i%N,9))*(1-e*.7):0;const rr=r*(1+.08*Math.sin(a*5+t*2)+.05*Math.sin(a*13-t)+spike);
   i?ix.lineTo(cx+Math.cos(a)*rr,cy+Math.sin(a)*rr):ix.moveTo(cx+Math.cos(a)*rr,cy+Math.sin(a)*rr)}
  ix.closePath();ix.fill();
  // ink drops flung ahead of the flood
  for(let i=0;i<26;i++){const a=hash(i,11)*6.283,d=r*(1.08+.5*hash(i,12))*(.6+.4*e),s=(2+7*hash(i,13))*DPR*(1-e*.5);ix.beginPath();ix.arc(cx+Math.cos(a)*d,cy+Math.sin(a)*d,s,0,6.283);ix.fill()}}
 function drawArrow(alpha,col,wid,draw){if(alpha<=.01)return;arrow.updateMatrixWorld();ix.strokeStyle=col;ix.lineCap='round';ix.globalAlpha=alpha;
  const shown=EDGES.length*draw;const j=Math.floor(boil);
  for(let i=0;i<EDGES.length&&i<shown;i++){const e=EDGES[i];const part=Math.min(1,shown-i);
   va.set(e[0],e[1],e[2]).applyMatrix4(arrow.matrixWorld).project(cam);vb.set(e[3],e[4],e[5]).applyMatrix4(arrow.matrixWorld).project(cam);if(va.z>1||vb.z>1)continue;
   const jt=k=>(hash(i*3+k,j)-.5)*1.2*DPR;
   const ax=(R.x+(va.x+1)/2*R.w)*DPR+jt(0),ay=(R.y+(1-va.y)/2*R.h)*DPR+jt(1),bx=(R.x+(vb.x+1)/2*R.w)*DPR+jt(2),by=(R.y+(1-vb.y)/2*R.h)*DPR+jt(3);
   // inked: a little thicker in the middle of each stroke
   ix.lineWidth=wid*DPR*(.85+.3*hash(i,5));ix.beginPath();ix.moveTo(ax,ay);ix.lineTo(ax+(bx-ax)*part,ay+(by-ay)*part);ix.stroke()}
  ix.globalAlpha=1}
 function aim(d,face){// tip along d, the flat face turned toward the camera
  ya.copy(d).negate();za.copy(cam.position).sub(arrow.position);za.addScaledVector(ya,-za.dot(ya)).normalize();xa.crossVectors(ya,za);mtx.makeBasis(xa,ya,za);q1.setFromRotationMatrix(mtx);if(face)q1.multiply(qr.setFromAxisAngle(tmp2.set(0,1,0),face));arrow.quaternion.copy(q1)}
 function setDark(on){const v=on?1:0;if(dark===v)return;dark=v;html.classList.toggle('night',on);html.classList.toggle('paper',!on);cards.forEach(c=>{c.m.material.map=on?c.D:c.L;c.m.material.needsUpdate=true})}
 setDark(false);

 function frame(now){requestAnimationFrame(frame);if(!run)return;const dt=Math.min(.05,(now-last)/1000);last=now;const tt=now/1000;
  const t=window.__ft5!=null?window.__ft5:(now-t0)/1000;boil+=dt*8;
  const dr=dive.getBoundingClientRect(),inr=diveIn.getBoundingClientRect();P=window.__fp5!=null?window.__fp5:clamp(-dr.top/Math.max(1,dr.height-inr.height));
  vel=lerp(vel,Math.abs(scrollY-lastY)/Math.max(dt,.016)/VH,.2);lastY=scrollY;
  if(phase==='land'){introW=1-smooth(0,1,(now-landAt)/800);if(introW<=0)phase='idle'}
  const iw=introW*introW*(3-2*introW);R.x=lerp(inr.left,0,iw);R.y=lerp(inr.top,0,iw);R.w=Math.max(1,lerp(inr.width,VW,iw));R.h=Math.max(1,lerp(inr.height,VH,iw));
  const onScreen=R.y<VH&&R.y+R.h>0;
  // the dive, as parts of P
  const kArc=smooth(.015,.3,P),kRun=smooth(.06,.3,P)*(1-smooth(.56,.72,P)),kFlood=smooth(.44,.58,P),kClear=smooth(.58,.68,P),kBack=smooth(.62,.88,P);
  html.classList.toggle('diving',P>.01);html.classList.toggle('settled',P>.84);setDark(kFlood>=.999);
  let fovAdd=0,bendAmt=.2,drawK=1,lines=0,arrowA=1;const hc=CAM.cam(),hl=CAM.look();
  bendAmt=.22+.78*smooth(.02,.2,P)*(1-.75*kBack);
  // the arrow
  if(phase==='intro'||phase==='land'){drawK=window.__ft5!=null?Math.min(1,t/1.6):smooth(.2,1.7,t);lines=.75*smooth(.5,1.3,t)*(1-smooth(2.0,2.6,t));
   if(phase==='intro'&&t>2.7&&window.__ft5==null)land()}
  P0.set(...CAM.rest());P1.set(...CAM.arc());bendAt(CAM.far,tt,bendAmt,bo3);P2.set(bo3.x,bo3.y,CAM.far);
  if(kBack<=0){const s=kArc,u=1-s;A.set(0,0,0).addScaledVector(P0,u*u).addScaledVector(P1,2*u*s).addScaledVector(P2,s*s);
   A.y+=Math.sin(tt*1.6)*.05*(1-s);
   dir.copy(P1).sub(P0).multiplyScalar(2*u).addScaledVector(tmp.copy(P2).sub(P1),2*s).normalize();
   // at rest it points at the far end, then along the arc
   tmp2.set(P2.x-P0.x,(P2.y-P0.y)*.3+.25,(P2.z-P0.z)*.1).normalize();dir.lerp(tmp2,1-smooth(0,.12,s)).normalize();
   arrow.position.copy(A);aim(dir,-.55+Math.sin(tt*.8)*.12*(1-s)+s*1.2);arrowA=s>.97?0:1}
  else{// out of the far end, toward you, turning to face you as the stash mark
   const s=kBack;A.set(0,0,CAM.far).lerp(tmp.set(...CAM.logo()),1-Math.pow(1-s,3));arrow.position.copy(A);
   q1.setFromUnitVectors(DOWN,Z);qr.identity();arrow.quaternion.copy(q1).slerp(qr,smooth(.35,1,s));arrow.rotateY(Math.sin(tt*.6)*.25*smooth(.8,1,s));arrowA=smooth(0,.08,s)}
  arrow.scale.setScalar(kBack>0?.21:.25);
  // the camera
  const target=1.1+kRun*30+Math.min(12,vel*16)*(1-kBack)+boost*18;speed=lerp(speed,target,Math.min(1,dt*3));
  fovAdd=kRun*16+boost*10;lines=Math.max(lines,kRun*.95*(1-kFlood)+boost*.5*(dark?0:1));
  bendAt(CAM.lookAhead,tt,bendAmt,bo2);const slope=(bendAt(-20,tt,bendAmt,{x:0,y:0}).x-bendAt(-8,tt,bendAmt,{x:0,y:0}).x)/12;const roll=-slope*CAM.roll*(1-kBack);
  const kC=smooth(.1,.35,P);
  C.set(...hc).lerp(tmp.set(0,0,4.6),kC).lerp(tmp.set(...CAM.endCam),kBack);
  C.x+=Math.sin(tt*23)*.012*kRun;C.y+=Math.cos(tt*19)*.012*kRun;
  Lk.set(...hl).lerp(tmp.set(bo2.x*.7,bo2.y*.7,-12),kC).lerp(tmp.set(...CAM.endLook),kBack);
  cam.position.copy(C);cam.lookAt(Lk);cam.rotateZ(roll);
  boost=lerp(boost,hold?1:0,Math.min(1,dt*4));
  cam.fov=CAM.fov()+fovAdd-kBack*10;cam.aspect=R.w/R.h;cam.updateProjectionMatrix();
  pm.uniforms.uPx.value=R.h*DPR/(2*Math.tan(cam.fov*Math.PI/360));
  travel+=speed*dt;pm.uniforms.uOff.value=travel%LEN;smat.uniforms.uOff.value=travel;
  common.uT.value=tt;common.uBend.value=bendAmt;pm.uniforms.uInk.value=dark?0:1;
  smat.uniforms.uDark.value=dark;smat.uniforms.uOn.value=(.3+.7*smooth(.02,.15,P))*(phase==='intro'?.5:1);smat.uniforms.uStretch.value=1+kRun*1.8+boost;
  const cs=(phase==='idle'&&P<=0&&!hold)?.12:1+kRun*.9;
  for(const c of cards){c.z-=c.v*dt*cs;if(c.z<-92)c.z+=96;const near=cam.position.z-c.z;c.m.material.opacity=clamp((near-1.4)/2.5)*clamp((96-near)/20);placeCard(c,tt,bendAmt)}
  tg.attributes.position.needsUpdate=true;
  renderer.setScissorTest(false);renderer.setClearColor(0,0);renderer.clear();
  ix.setTransform(1,0,0,1,0,0);ix.clearRect(0,0,ink.width,ink.height);
  if(!onScreen)return;
  const vy=VH-R.y-R.h;renderer.setViewport(R.x,vy,R.w,R.h);renderer.setScissor(R.x,vy,R.w,R.h);renderer.setScissorTest(true);
  renderer.setClearColor(dark?0x0B0B0C:0xF3F1EC,1);renderer.clear();renderer.render(scene,cam);
  ix.save();ix.beginPath();ix.rect(R.x*DPR,R.y*DPR,R.w*DPR,R.h*DPR);ix.clip();
  tmp.set(bo3.x,bo3.y,-60).project(cam);const vx=(R.x+(tmp.x+1)/2*R.w)*DPR,vyy=(R.y+(1-tmp.y)/2*R.h)*DPR;
  speedLines(vx,vyy,lines,tt,dark?'rgba(237,235,229,.45)':'rgba(17,17,16,.85)');
  if(kFlood>0&&kClear<1){if(!dark)inkFlood(vx,vyy,kFlood,tt);else{ix.fillStyle=`rgba(11,11,12,${1-kClear})`;ix.fillRect(R.x*DPR,R.y*DPR,R.w*DPR,R.h*DPR)}}
  drawArrow(arrowA,dark?'#F1EFEA':'#111110',dark?1.6:2.4,drawK);
  ix.restore()}
 if(RM){html.classList.remove('introing');setDark(false);
  const still=()=>{const inr=diveIn.getBoundingClientRect();R.x=inr.left;R.y=inr.top;R.w=inr.width;R.h=inr.height;cards.forEach(c=>placeCard(c,0,.22));tg.attributes.position.needsUpdate=true;
   arrow.position.set(...CAM.rest());arrow.scale.setScalar(.25);
   cam.position.set(...CAM.cam());cam.lookAt(...CAM.look());tmp.set(-CAM.rest()[0],-CAM.rest()[1]*.3+.25,(CAM.far-CAM.rest()[2])*.1).normalize();aim(tmp,-.55);cam.fov=CAM.fov();cam.aspect=R.w/R.h;cam.updateProjectionMatrix();pm.uniforms.uPx.value=R.h*DPR/(2*Math.tan(cam.fov*Math.PI/360));common.uBend.value=.22;smat.uniforms.uOn.value=.35;
   renderer.setScissorTest(false);renderer.setClearColor(0,0);renderer.clear();ix.setTransform(1,0,0,1,0,0);ix.clearRect(0,0,ink.width,ink.height);
   if(R.y>VH||R.y+R.h<0)return;const vy=VH-R.y-R.h;renderer.setViewport(R.x,vy,R.w,R.h);renderer.setScissor(R.x,vy,R.w,R.h);renderer.setScissorTest(true);renderer.setClearColor(0xF3F1EC,1);renderer.clear();renderer.render(scene,cam);
   ix.save();ix.beginPath();ix.rect(R.x*DPR,R.y*DPR,R.w*DPR,R.h*DPR);ix.clip();drawArrow(1,'#111110',2.3,1);ix.restore()};
  still();addEventListener('scroll',still,{passive:true});addEventListener('resize',()=>{sizeAll();still()});return}
 requestAnimationFrame(frame)}
