// Shared 3D parts for the dark iterations: the stash arrow, a dark studio to light it, pillows, site tiles,
// hole marks, a thread that grows, small helpers for camera work.
import * as T from 'three';
import {RoundedBoxGeometry} from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';
export {T,RoundedBoxGeometry};
export const clamp=(v,a=0,b=1)=>v<a?a:v>b?b:v;
export const lerp=(a,b,k)=>a+(b-a)*k;
export const sstep=k=>{k=clamp(k);return k*k*(3-2*k)};
export const eio=k=>{k=clamp(k);return k<.5?4*k*k*k:1-Math.pow(-2*k+2,3)/2};
export const eout=k=>1-Math.pow(1-clamp(k),3);
export const ein=k=>Math.pow(clamp(k),3);
export const eout5=k=>1-Math.pow(1-clamp(k),5);
// the real mark: ten squares, three dimmer tips. col,row,alpha
export const MARK=[[2,0,.82],[2,1,1],[2,2,1],[0,3,.85],[2,3,1],[4,3,.85],[1,4,1],[2,4,1],[3,4,1],[2,5,1]];

export function renderer(canvas,{maxDpr=2}={}){
 const r=new T.WebGLRenderer({canvas,antialias:true,alpha:false,powerPreference:'high-performance'});
 r.setPixelRatio(Math.min(devicePixelRatio||1,maxDpr));r.toneMapping=T.ACESFilmicToneMapping;r.toneMappingExposure=1.05;
 r.outputColorSpace=T.SRGBColorSpace;return r}

// a dark room with soft boxes, only for reflections
export function studio(r,{warm=0}={}){const pm=new T.PMREMGenerator(r);const st=new T.Scene();
 st.add(new T.Mesh(new T.BoxGeometry(40,40,40),new T.MeshBasicMaterial({color:0x0c0c0e,side:T.BackSide})));
 const box=(w,h,x,y,z,ry,rx,c)=>{const m=new T.Mesh(new T.PlaneGeometry(w,h),new T.MeshBasicMaterial({color:c,side:2}));m.position.set(x,y,z);m.rotation.set(rx,ry,0);st.add(m)};
 box(14,6,-7,11,7,.6,-1.0,new T.Color(6,6,6));box(24,2.4,0,5,17,Math.PI,.15,new T.Color(2.4,2.4,2.4));box(1.4,16,12,1,4,-1.3,0,new T.Color(3.2,3.2,3.4));
 box(16,1.2,0,-3,14,0,.2,new T.Color(1.2,1.2,1.2));box(2,10,-13,0,4,1.2,0,new T.Color(warm?3:1.6,warm?1.2:.5,warm?.9:.4));
 const tex=pm.fromScene(st,.02).texture;pm.dispose();return tex}

// the arrow: ten rounded cubes. centred on its middle, tip pointing +Y, face toward +Z
export function makeArrow({body=0xE9E8E2,tip=0x8C8B85,cube=1}={}){
 const geo=new RoundedBoxGeometry(.88*cube,.88*cube,.88*cube,4,.16*cube);
 const mb=new T.MeshPhysicalMaterial({color:body,roughness:.24,metalness:0,clearcoat:1,clearcoatRoughness:.05,envMapIntensity:1.35});
 const mt=new T.MeshPhysicalMaterial({color:tip,roughness:.3,metalness:0,clearcoat:1,clearcoatRoughness:.08,envMapIntensity:1.2});
 const outer=new T.Group(),inner=new T.Group();outer.add(inner);const cubes=[];
 MARK.forEach(([c,r,a])=>{const m=new T.Mesh(geo,a<1?mt:mb);m.position.set((c-2)*cube,(2.5-r)*cube,0);inner.add(m);cubes.push(m)});
 return{outer,inner,cubes,mb,mt}}

// a pillow: a squarish cushion, full in the middle and thin at the seam
export function pillowGeo(w,h,d){const g=new T.SphereGeometry(1,72,56);const p=g.attributes.position;
 for(let i=0;i<p.count;i++){const sx=p.getX(i),sy=p.getY(i),sz=p.getZ(i);
  const q=.28;let x=Math.sign(sx)*Math.pow(Math.abs(sx),q),y=Math.sign(sy)*Math.pow(Math.abs(sy),q);
  let z=Math.sign(sz)*Math.pow(Math.abs(sz),.85);
  // corners pull in a little, like a real cushion
  const pinch=1-.07*Math.pow(Math.abs(x*y),2);x*=pinch;y*=pinch;
  p.setXYZ(i,x*w/2,y*h/2,z*d/2)}
 g.computeVertexNormals();return g}
export function pillowMat(color){const c=new T.Color(color);const sh=c.clone().lerp(new T.Color(1,1,1),.45);
 return new T.MeshPhysicalMaterial({color:c,roughness:.62,metalness:0,sheen:1,sheenRoughness:.45,sheenColor:sh,envMapIntensity:.9})}

// the shape the arrow leaves where it went through: the mark, in dark squares
export function holeMark(size,color=0x050505,opacity=1){const g=new T.Group();const pg=new T.PlaneGeometry(size*.84,size*.84);
 const m=new T.MeshBasicMaterial({color,transparent:opacity<1,opacity});MARK.forEach(([c,r])=>{const q=new T.Mesh(pg,m);q.position.set((c-2)*size,(2.5-r)*size,0);g.add(q)});return g}

// a thread that can grow along a curve
export function threadTube(curve,{radius=.028,segs=900,color=0xE8402F}={}){
 const g=new T.TubeGeometry(curve,segs,radius,6,false);
 const m=new T.MeshStandardMaterial({color,roughness:.45,metalness:0,emissive:new T.Color(color),emissiveIntensity:.35});
 const mesh=new T.Mesh(g,m);const per=6*6;mesh.frustumCulled=false;
 mesh.grow=k=>g.setDrawRange(0,Math.max(0,Math.floor(clamp(k)*segs))*per);mesh.grow(0);return mesh}

// a rounded picture card, for the things people keep
export function cardTexture(img,{w=512,h=360,meme=null}={}){const c=document.createElement('canvas');c.width=w;c.height=h;const x=c.getContext('2d');
 const r=28;x.beginPath();x.roundRect(6,6,w-12,h-12,r);x.closePath();x.save();x.clip();
 if(meme){x.fillStyle='#111113';x.fillRect(0,0,w,h);x.fillStyle='#F2F2EE';x.font=`700 ${Math.round(h*.15)}px "Mona Sans",system-ui,sans-serif`;
  const lines=meme.split('\n');lines.forEach((l,i)=>x.fillText(l,w*.08,h*.62+i*h*.17));
  x.fillStyle='#F2F2EE';x.beginPath();x.roundRect(w-112,28,78,40,8);x.fill();x.fillStyle='#111';x.font=`600 22px "Geist Mono",monospace`;x.fillText('GIF',w-96,56)}
 else if(img){const s=Math.max(w/img.width,h/img.height);x.drawImage(img,(w-img.width*s)/2,(h-img.height*s)/2,img.width*s,img.height*s)}
 x.restore();x.lineWidth=6;x.strokeStyle='rgba(255,255,255,.92)';x.beginPath();x.roundRect(6,6,w-12,h-12,r);x.stroke();
 const t=new T.CanvasTexture(c);t.colorSpace=T.SRGBColorSpace;t.anisotropy=4;return t}

// project a world point to CSS pixels in the canvas
const _v=new T.Vector3();
export function toScreen(p,cam,w,h){_v.copy(p).project(cam);return{x:(_v.x+1)/2*w,y:(1-_v.y)/2*h,z:_v.z}}
// a Catmull-Rom through keys [{t,...vec}] for camera paths
export function loadImg(src){return new Promise(res=>{const i=new Image();i.onload=()=>res(i);i.onerror=()=>res(null);i.src=src})}
