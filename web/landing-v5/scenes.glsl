#version 300 es
precision highp float;
uniform vec2 R; uniform int S; out vec4 o;
#define PI 3.14159265
float h1(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
vec2 h2(vec2 p){float a=h1(p);return vec2(a,h1(p+a*17.3));}
float n2(vec2 p){vec2 i=floor(p),f=fract(p);vec2 u=f*f*(3.-2.*f);
 return mix(mix(h1(i),h1(i+vec2(1,0)),u.x),mix(h1(i+vec2(0,1)),h1(i+1.),u.x),u.y);}
const mat2 M=mat2(1.6,1.2,-1.2,1.6);
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<6;i++){s+=a*n2(p);p=M*p;a*=.5;}return s;}
float fbm3(vec2 p){float a=.5,s=0.;for(int i=0;i<3;i++){s+=a*n2(p);p=M*p;a*=.5;}return s;}
vec3 tone(vec3 c){c=(c*(2.51*c+.03))/(c*(2.43*c+.59)+.14);c=clamp(c,0.,1.);float l=dot(c,vec3(.299,.587,.114));c=mix(vec3(l),c,1.12);return pow(max(c,0.),vec3(.8));}
float grain(vec2 f){return (h1(f*.913+3.1)-.5)*.035;}
float vig(vec2 u){return 1.-.35*dot(u,u);}

// ---------- 1 dunes at sunset ----------
float duneH(vec2 p){
 vec2 w=vec2(fbm3(p*.012),fbm3(p*.012+7.3))*38.;
 vec2 q=p+w;
 float x=q.x*.045+q.y*.018;
 float s=fract(x);
 float prof=s<.8?smoothstep(0.,.8,s):1.-smoothstep(.8,1.,s);
 prof=pow(prof,1.25);
 float big=fbm3(p*.006)*14.;
 float d=prof*(7.+5.*n2(floor(vec2(x,0.))*3.1))+big;
 d+=.06*sin(dot(p,vec2(2.6,1.1))+n2(p*.4)*5.)*smoothstep(150.,20.,length(p));
 return d;
}
vec3 duneN(vec2 p){float e=.08;return normalize(vec3(duneH(p-vec2(e,0))-duneH(p+vec2(e,0)),2.*e,duneH(p-vec2(0,e))-duneH(p+vec2(0,e))));}
vec3 duneSky(vec3 rd,vec3 L){
 float y=max(rd.y,0.);
 vec3 c=mix(vec3(1.25,.62,.38),vec3(.16,.2,.42),pow(y,.45));
 c=mix(c,vec3(1.4,.5,.45),.25*exp(-y*12.));
 float s=max(dot(rd,L),0.);
 c+=vec3(1.6,.75,.35)*pow(s,10.)*.9+vec3(2.5,1.6,.9)*pow(s,300.)*2.+vec3(8.)*smoothstep(.9994,.9997,s);
 // thin clouds
 vec2 cp=rd.xz/(rd.y+.06)*1.2;float cl=smoothstep(.55,.85,fbm(cp*vec2(1.,3.)+3.));
 c=mix(c,vec3(1.5,.7,.55)*(.6+.8*pow(s,4.)),cl*.55*smoothstep(0.,.08,rd.y)*smoothstep(.6,.1,rd.y));
 return c;
}
vec3 dunes(vec2 u){
 vec3 ro=vec3(0,0,0);ro.y=duneH(ro.xz)+2.2;
 vec3 ta=vec3(18.,ro.y+1.5,100.);
 vec3 f=normalize(ta-ro),r=normalize(cross(vec3(0,1,0),f)),up=cross(f,r);
 vec3 rd=normalize(f*1.7+r*u.x+up*u.y);
 vec3 L=normalize(vec3(.55,.075,1.));
 float t=.5;bool hit=false;
 for(int i=0;i<260;i++){vec3 p=ro+rd*t;float d=p.y-duneH(p.xz);if(d<.002*t){hit=true;break;}t+=max(.45*d,.02*t+.01);if(t>900.)break;}
 vec3 sky=duneSky(rd,L);
 if(!hit)return sky;
 vec3 p=ro+rd*t;vec3 n=duneN(p.xz);
 float sh=1.;float st=.3;
 for(int i=0;i<48;i++){vec3 q=p+L*st;float d=q.y-duneH(q.xz);sh=min(sh,12.*d/st);st+=max(.4,.08*st);if(sh<0.||st>120.)break;}
 sh=clamp(sh,0.,1.);
 float dif=max(dot(n,L),0.);
 vec3 alb=vec3(.86,.5,.29)*(.9+.2*n2(p.xz*.3));
 vec3 col=alb*vec3(2.6,1.45,.8)*dif*sh;
 col+=alb*vec3(.32,.33,.55)*(.55+.45*n.y);
 col+=alb*vec3(.9,.4,.3)*.25*pow(1.-max(dot(n,-rd),0.),3.);
 float fo=1.-exp(-t*.0028);
 vec3 hz=mix(vec3(.95,.55,.45),vec3(1.45,.75,.45),pow(max(dot(rd,L),0.),6.));
 return mix(col,hz,fo);
}

// ---------- 2 ocean at sunset ----------
float wav(vec2 p){
 float h=0.,a=.5,f=.18;vec2 d=vec2(1,.3);
 for(int i=0;i<7;i++){d=normalize(d*mat2(.8,.6,-.6,.8));float ph=dot(p,d)*f+n2(p*f*.5)*2.;
  h+=a*(1.-abs(sin(ph)))*.5;a*=.55;f*=1.9;}
 return h;
}
vec3 oSky(vec3 rd,vec3 L){
 float y=max(rd.y,0.);
 vec3 c=mix(vec3(2.,.62,.22),vec3(.85,.22,.42),smoothstep(.0,.12,y));
 c=mix(c,vec3(.16,.08,.3),smoothstep(.08,.34,y));
 float s=max(dot(rd,L),0.);
 c+=vec3(1.8,.6,.25)*pow(s,10.)*.35+vec3(3.,1.3,.5)*pow(s,160.)+vec3(12.,8.,5.)*smoothstep(.9992,.9996,s);
 vec2 cp=rd.xz/(rd.y+.03);
 float cl=fbm(cp*.55+vec2(0,4.))*1.1-.15;cl=smoothstep(.35,.95,cl);
 vec3 cc=mix(vec3(.3,.08,.2),vec3(2.4,.9,.4),pow(s,3.)*.9+.15*smoothstep(.0,.3,y));
 c=mix(c,cc,cl*smoothstep(.0,.06,rd.y)*.85);
 return c;
}
vec3 ocean(vec2 u){
 vec3 ro=vec3(0,1.6,0);
 vec3 f=normalize(vec3(0,.045,1)),r=normalize(cross(vec3(0,1,0),f)),up=cross(f,r);
 vec3 rd=normalize(f*1.6+r*u.x+up*u.y);
 vec3 L=normalize(vec3(-.08,.045,1.));
 if(rd.y>=0.)return oSky(rd,L);
 float t=-ro.y/rd.y;vec3 p=ro+rd*t;
 float e=.02+t*.0015;float at=exp(-t*.008);
 float hx=(wav(p.xz+vec2(e,0))-wav(p.xz-vec2(e,0)))/(2.*e),hz=(wav(p.xz+vec2(0,e))-wav(p.xz-vec2(0,e)))/(2.*e);
 vec3 n=normalize(vec3(-hx*.55*at,1.,-hz*.55*at));
 vec3 rf=reflect(rd,n);rf.y=abs(rf.y);
 float fr=.02+.98*pow(1.-max(dot(n,-rd),0.),5.);
 vec3 water=vec3(.01,.015,.05)+vec3(.1,.03,.04)*max(dot(n,L),0.);
 vec3 col=mix(water,oSky(rf,L),fr);
 float gl=pow(max(dot(rf,L),0.),900.);col+=vec3(9.,6.,3.5)*gl*(.5+.5*at);
 col+=vec3(1.2,.5,.25)*pow(max(dot(rf,L),0.),40.)*.25;
 float fo=1.-exp(-t*.004);
 return mix(col,oSky(vec3(rd.x,.002,rd.z),L),fo);
}

// ---------- 3 aurora over a lake ----------
float ridge(float x,float s,float a){float r=0.,am=.5;vec2 q=vec2(x*s,a);for(int i=0;i<6;i++){r+=am*(1.-abs(n2(q)*2.-1.));q=M*q;am*=.5;}return r*r;}
vec3 auroraSky(vec2 p){
 vec3 c=mix(vec3(.02,.09,.12),vec3(.01,.015,.05),smoothstep(-.1,.5,p.y));
 for(int k=0;k<2;k++){float sc=k==0?140.:60.;vec2 g=floor(p*sc);vec2 rp=(g+.2+.6*h2(g+float(k)*7.))/sc;float dd=length(p-rp)*R.y;
  float b=step(k==0?.82:.93,h1(g+3.+float(k)));c+=vec3(.85,.92,1.)*b*exp(-dd*dd*(k==0?.9:.35))*(.5+h1(g))*smoothstep(.0,.2,p.y);}
 vec3 a=vec3(0);
 for(int k=0;k<3;k++){float fk=float(k);
  float y0=.05+.07*fk+.08*sin(p.x*(1.6+fk*.7)+fk*2.)+.06*fbm3(vec2(p.x*1.5+fk*4.,fk));
  float dy=p.y-y0;
  float up=dy>0.?exp(-dy*(4.5-fk)):exp(dy*55.);
  float streak=.35+.65*pow(fbm3(vec2(p.x*38.+fbm3(vec2(p.x*3.,fk))*6.,fk*9.)),2.)*1.6;
  vec3 ac=mix(vec3(.15,1.4,.62),vec3(.9,.25,1.1),smoothstep(.0,.38,dy));
  a+=ac*up*streak*(1.-.25*fk)*smoothstep(-.6,0.,p.x+.9-fk*.3);
 }
 return c+a*.55;
}
vec3 aurora(vec2 p){
 float hor=-.16;
 float m1=hor+.2*ridge(p.x,1.1,1.)-.01;
 float m2=hor+.07*ridge(p.x,2.2,5.)+.0;
 vec3 col;
 if(p.y>hor){
  col=auroraSky(p);
  if(p.y<m1){float sn=smoothstep(.0,.03,m1-p.y);col=mix(vec3(.05,.09,.12),vec3(.015,.025,.04),sn);
   col+=vec3(.25,.5,.42)*smoothstep(.02,.0,m1-p.y)*.25*fbm(p*40.);}
  if(p.y<m2)col=vec3(.008,.012,.02)+vec3(.03,.08,.06)*smoothstep(.012,0.,m2-p.y);
 }else{
  vec2 q=vec2(p.x+ .006*sin(p.y*240.+n2(p*30.)*3.),2.*hor-p.y);
  col=auroraSky(q);
  if(q.y<m1)col=vec3(.03,.05,.07);
  if(q.y<m2)col=vec3(.006,.01,.016);
  col*=.55;col+=vec3(.0,.02,.03);
  col*=1.-.4*smoothstep(.0,.25,hor-p.y);
 }
 return col*1.15;
}

// ---------- 4 ink in water ----------
vec3 ink(vec2 p){
 p*=1.4;p+=vec2(3.1,1.7);
 vec2 q=vec2(fbm(p),fbm(p+vec2(5.2,1.3)));
 vec2 r=vec2(fbm(p+3.5*q+vec2(1.7,9.2)),fbm(p+3.5*q+vec2(8.3,2.8)));
 float f=fbm(p+3.8*r);
 vec3 c=vec3(.004,.006,.012);
 c=mix(c,vec3(.02,.45,.55),smoothstep(.35,.85,f));
 c=mix(c,vec3(1.,.15,.42),smoothstep(.85,1.15,length(q))*smoothstep(.45,.75,f));
 c=mix(c,vec3(1.15,.75,.25),smoothstep(.62,.9,r.x)*smoothstep(.5,.8,f));
 float fil=pow(1.-abs(f-.55)*7.,8.);c+=vec3(.9,.95,1.)*max(fil,0.)*.25;
 c*=pow(f,2.2)*3.;
 return c;
}

// ---------- 5 city lights bokeh ----------
vec3 bokeh(vec2 p){
 vec3 c=mix(vec3(.05,.02,.08),vec3(.01,.01,.03),p.y+.5);
 c+=vec3(.25,.06,.12)*exp(-pow(p.y+.35,2.)*10.)*.5;
 for(int i=0;i<46;i++){float fi=float(i);vec2 rr=h2(vec2(fi,7.1));
  vec2 cp=(rr-.5)*vec2(R.x/R.y*1.15,1.1);cp.y=cp.y*.8-.08+.1*sin(cp.x*2.);
  float rad=.025+.07*pow(h1(vec2(fi,3.3)),2.);
  float d=length(p-cp);
  float pick=h1(vec2(fi,9.9));
  vec3 bc=pick<.45?vec3(1.,.55,.18):pick<.7?vec3(1.,.22,.15):pick<.9?vec3(.25,.65,1.):vec3(1.,.9,.8);
  float disc=smoothstep(rad,rad-.004,d);
  float ring=smoothstep(rad-.012,rad-.002,d)*disc;
  float tex=.75+.25*n2((p-cp)*60./rad*.02+fi);
  c+=bc*(disc*(.05+.22*h1(vec2(fi,1.)))*tex+ring*.12);
  c+=bc*.012*exp(-d*d/(rad*rad)*1.5);
 }
 return c*1.3;
}

// ---------- 6 lagoon from above ----------
float vor(vec2 p,out float f1){vec2 i=floor(p),f=fract(p);float a=8.,b=8.;
 for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec2 g=vec2(x,y);vec2 o=h2(i+g);float d=length(g+o-f);if(d<a){b=a;a=d;}else if(d<b)b=d;}
 f1=a;return b-a;}
vec3 lagoon(vec2 p){
 vec2 q=p*1.2;
 float depth=fbm(q*1.3+vec2(2.,7.))+.55*(q.x*.6-q.y*.3);
 float sand=smoothstep(.55,.45,depth);
 float f1;float e1=vor(q*14.+fbm(q*3.)*2.,f1);float f2;float e2=vor(q*21.+5.+fbm(q*4.+2.)*2.,f2);
 float caus=pow(smoothstep(.16,.0,e1),2.)*.7+pow(smoothstep(.12,.0,e2),2.)*.45;
 float dd=clamp((depth-.45)*2.2,0.,1.);
 vec3 shallow=vec3(.45,1.05,.95),mid=vec3(.02,.62,.72),deep=vec3(.0,.16,.36);
 vec3 w=mix(shallow,mid,smoothstep(0.,.45,dd));w=mix(w,deep,smoothstep(.4,1.,dd));
 w+=vec3(.8,1.,.9)*caus*(1.-dd)*.6;
 vec3 sd=vec3(1.25,1.08,.82)*(.9+.15*n2(q*80.))*(.92+.1*fbm(q*9.));
 vec3 col=mix(w,sd,sand);
 float sh=abs(depth-.5);float foam=smoothstep(.03,.0,sh-.004*n2(q*200.))*smoothstep(.0,.5,fbm(q*30.));
 col=mix(col,vec3(1.4),foam*.8);
 col=mix(col,col*vec3(.75,.8,.85),smoothstep(.0,.02,depth-.505)*smoothstep(.06,.0,depth-.505)*.5);
 return col*.95;
}

// ---------- 7 misty forest ----------
bool treeIn(vec2 p,float base,float k,float th,float seed){
 if(p.y<base)return true;
 float cx=p.x*k;float id0=floor(cx);
 for(int j=-1;j<=1;j++){float id=id0+float(j);
  float c=(id+.5+.35*(h1(vec2(id,seed))-.5))/k;
  float hh=th*(.45+.55*h1(vec2(id,seed+1.)));
  float y=(p.y-base)/hh;if(y>1.||y<0.)continue;
  float tier=fract(-y*(6.+3.*h1(vec2(id,seed+2.))));
  float w=(.42/k)*(1.-y)*(.62+.38*tier);
  if(abs(p.x-c)<w)return true;}
 return false;
}
vec3 forest(vec2 p){
 vec3 fog=vec3(.62,.74,.78);
 vec3 c=mix(vec3(1.05,.82,.55),vec3(.3,.48,.62),smoothstep(-.1,.5,p.y));
 vec2 sp=vec2(.32,.33);float sd=length(p-sp);
 c+=vec3(1.4,1.05,.65)*exp(-sd*7.)*.8+vec3(2.)*smoothstep(.035,.028,sd);
 float ang=atan(p.y-sp.y,p.x-sp.x);
 float rays=pow(n2(vec2(ang*14.,1.)),3.)*smoothstep(.0,.6,sd)*exp(-sd*1.6);
 vec3 col=c;
 for(int i=0;i<6;i++){float fi=float(i);
  float base=.12-fi*.085+.04*fbm3(vec2(p.x*1.4+fi*3.,fi));
  bool inn=treeIn(vec2(p.x+fi*.37,p.y),base,7.+fi*4.,.16+fi*.035,fi*11.);
  float dist=1.-fi/5.;
  vec3 lc=mix(vec3(.01,.04,.035),fog,pow(dist,1.4)*.9);
  lc=mix(lc,vec3(.95,.88,.7),exp(-sd*2.5)*dist*.4);
  if(inn)col=lc;
  col+=vec3(1.,.9,.7)*rays*.08*dist;
 }
 col=mix(col,fog*1.05,.2*smoothstep(.1,-.3,p.y)*(.6+.4*fbm(p*4.)));
 return col;
}

// ---------- 8 glass blobs (studio) ----------
float smin(float a,float b,float k){float h=clamp(.5+.5*(b-a)/k,0.,1.);return mix(b,a,h)-k*h*(1.-h);}
float blobs(vec3 p){
 float d=length(p-vec3(-.35,.05,0))-.62;
 d=smin(d,length(p-vec3(.45,.35,.25))-.42,.35);
 d=smin(d,length(p-vec3(.25,-.45,-.2))-.36,.3);
 d+=.025*sin(p.x*7.)*sin(p.y*6.)*sin(p.z*5.);
 return d;
}
vec3 bN(vec3 p){vec2 e=vec2(.002,0);return normalize(vec3(blobs(p+e.xyy)-blobs(p-e.xyy),blobs(p+e.yxy)-blobs(p-e.yxy),blobs(p+e.yyx)-blobs(p-e.yyx)));}
vec3 studio(vec3 rd){
 vec3 c=mix(vec3(1.,.62,.55),vec3(.55,.5,.95),rd.y*.5+.5);
 c+=vec3(3.)*smoothstep(.75,.95,dot(rd,normalize(vec3(-.6,.6,.5))));
 c+=vec3(1.6,1.2,2.2)*smoothstep(.8,.97,dot(rd,normalize(vec3(.8,.2,.4))));
 c+=vec3(1.5,.9,.6)*smoothstep(.9,.99,dot(rd,normalize(vec3(.1,-.7,.7))));
 return c;
}
vec3 glass(vec2 u){
 vec3 ro=vec3(0,.05,4.6),rd=normalize(vec3(u*1.,-1.9));
 vec3 bg=mix(vec3(.98,.66,.6),vec3(.62,.55,.95),u.y+.5)*.9;
 bg+=vec3(.25,.2,.3)*exp(-dot(u,u)*3.);
 float t=0.;bool hit=false;
 for(int i=0;i<120;i++){float d=blobs(ro+rd*t);if(d<.001){hit=true;break;}t+=d;if(t>8.)break;}
 // floor shadow
 if(!hit){float sh=exp(-pow(length((u-vec2(.02,-.36))*vec2(1.,4.)),2.)*4.);return bg*(1.-.25*sh);}
 vec3 p=ro+rd*t,n=bN(p);
 float fr=pow(1.-max(dot(n,-rd),0.),2.2);
 vec3 rl=studio(reflect(rd,n));
 vec3 rr=studio(refract(rd,n,.7));
 float th=dot(n,-rd);
 vec3 film=.5+.5*cos(6.2831*(vec3(0,.33,.67)+th*1.6+fr*.8));
 vec3 col=mix(rr*vec3(.95,.9,1.)*.75,rl,.15+.85*fr);
 col*=mix(vec3(1.),film*1.4,.45);
 return col*.85;
}

void main(){
 vec2 fc=gl_FragCoord.xy;vec2 u=(fc-.5*R)/R.y;
 vec3 c;
 if(S==1){c=tone(dunes(u)*.9);}
 else if(S==2){c=tone(ocean(u)*.8);}
 else if(S==3){c=tone(aurora(u)*1.7);}
 else if(S==4){c=tone(ink(u)*1.3);}
 else if(S==5){c=tone(bokeh(u)*1.4);}
 else if(S==6){c=tone(lagoon(u)*1.1);}
 else if(S==7){c=tone(forest(u)*1.05);}
 else{c=tone(glass(u)*1.);}
 vec2 v=fc/R-.5;c*=vig(v);c+=grain(fc);
 o=vec4(clamp(c,0.,1.),1);
}
