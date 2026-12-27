var mc=0,ko=1,gc=2;var Rs=1,_c=2,Qi=3,si=0,Ze=1,sn=2,vi=0,ji=1,Vo=2,Go=3,Ho=4,xc=5;var yi=100,vc=101,yc=102,Mc=103,Sc=104,bc=200,Tc=201,Ac=202,Ec=203,Wo=204,Xo=205,wc=206,Rc=207,Cc=208,Ic=209,Pc=210,Lc=211,Dc=212,Nc=213,Uc=214,Ir=0,Pr=1,Lr=2,Gi=3,Dr=4,Nr=5,Ur=6,Fr=7,qo=0,Fc=1,Oc=2,Cn=0,Yo=1,Zo=2,Jo=3,$o=4,Ko=5,Qo=6,jo=7;var tl=300,Gn=301,ri=302,Cs=303,Is=304,Or=1e3,An=1001,Br=1002,ge=1003,da=1004;var el=1005;var Xe=1006,Bc=1007;var Mi=1008;var rn=1009,nl=1010,il=1011,ts=1012,fa=1013,_n=1014,hn=1015,xn=1016,pa=1017,ma=1018,Si=1020,sl=35902,rl=35899,al=1021,ol=1022,vn=1023,wn=1026,In=1027,ll=1028,ga=1029,ai=1030,_a=1031;var xa=1033,Ps=33776,Ls=33777,Ds=33778,Ns=33779,va=35840,ya=35841,Ma=35842,Sa=35843,ba=36196,Ta=37492,Aa=37496,Ea=37488,wa=37489,Us=37490,Ra=37491,Ca=37808,Ia=37809,Pa=37810,La=37811,Da=37812,Na=37813,Ua=37814,Fa=37815,Oa=37816,Ba=37817,za=37818,ka=37819,Va=37820,Ga=37821,Ha=36492,Wa=36494,Xa=36495,qa=36283,Ya=36284,Fs=36285,Za=36286;var hs=2300,zr=2301,wr=2302,Do=2303,No=2400,Uo=2401,Fo=2402;var zc=3200;var cl=0,kc=1,Hn="",Be="srgb",us="srgb-linear",ds="linear",jt="srgb";var Rr=7680;var Vc=519,Gc=512,Hc=513,Wc=514,hl=515,Xc=516,qc=517,ul=518,dl=519,Yc=35044;var fl="300 es",ln=2e3,fs=2001;function Oh(i){for(let t=i.length-1;t>=0;--t)if(i[t]>=65535)return!0;return!1}var Bh={Int8Array,Uint8Array,Uint8ClampedArray,Int16Array,Uint16Array,Int32Array,Uint32Array,Float32Array,Float64Array};typeof Float16Array<"u"&&(Bh.Float16Array=Float16Array);function zh(i){return ArrayBuffer.isView(i)&&!(i instanceof DataView)}function ps(i){return document.createElementNS("http://www.w3.org/1999/xhtml",i)}function Zc(){let i=ps("canvas");return i.style.display="block",i}var zl={},Hi=null;function pl(...i){let t="THREE."+i.shift();Hi?Hi("log",t,...i):console.log(t,...i)}function Jc(i){let t=i[0];if(typeof t=="string"&&t.startsWith("TSL:")){let e=i[1];e&&e.isStackTrace?i[0]+=" "+e.getLocation():i[1]='Stack trace not available. Enable "THREE.Node.captureStackTrace" to capture stack traces.'}return i}function Dt(...i){i=Jc(i);let t="THREE."+i.shift();if(Hi)Hi("warn",t,...i);else{let e=i[0];e&&e.isStackTrace?console.warn(e.getError(t)):console.warn(t,...i)}}function Nt(...i){i=Jc(i);let t="THREE."+i.shift();if(Hi)Hi("error",t,...i);else{let e=i[0];e&&e.isStackTrace?console.error(e.getError(t)):console.error(t,...i)}}function En(...i){let t=i.join(" ");t in zl||(zl[t]=!0,Dt(...i))}function $c(i,t,e){return new Promise(function(n,s){function r(){switch(i.clientWaitSync(t,i.SYNC_FLUSH_COMMANDS_BIT,0)){case i.WAIT_FAILED:s();break;case i.TIMEOUT_EXPIRED:setTimeout(r,e);break;default:n()}}setTimeout(r,e)})}var Kc={[Ir]:Ir,[Lr]:Ur,[Dr]:Dr,[Gi]:Nr,[Pr]:Pr,[Ur]:Lr,[Fr]:Fr,[Nr]:Gi},Rn=class{addEventListener(t,e){this._listeners===void 0&&(this._listeners={});let n=this._listeners;n[t]===void 0&&(n[t]=[]),n[t].indexOf(e)===-1&&n[t].push(e)}hasEventListener(t,e){let n=this._listeners;return n===void 0?!1:n[t]!==void 0&&n[t].indexOf(e)!==-1}removeEventListener(t,e){let n=this._listeners;if(n===void 0)return;let s=n[t];if(s!==void 0){let r=s.indexOf(e);r!==-1&&s.splice(r,1)}}dispatchEvent(t){let e=this._listeners;if(e===void 0)return;let n=e[t.type];if(n!==void 0){t.target=this;let s=n.slice(0);for(let r=0,a=s.length;r<a;r++)s[r].call(this,t);t.target=null}}},Fe=["00","01","02","03","04","05","06","07","08","09","0a","0b","0c","0d","0e","0f","10","11","12","13","14","15","16","17","18","19","1a","1b","1c","1d","1e","1f","20","21","22","23","24","25","26","27","28","29","2a","2b","2c","2d","2e","2f","30","31","32","33","34","35","36","37","38","39","3a","3b","3c","3d","3e","3f","40","41","42","43","44","45","46","47","48","49","4a","4b","4c","4d","4e","4f","50","51","52","53","54","55","56","57","58","59","5a","5b","5c","5d","5e","5f","60","61","62","63","64","65","66","67","68","69","6a","6b","6c","6d","6e","6f","70","71","72","73","74","75","76","77","78","79","7a","7b","7c","7d","7e","7f","80","81","82","83","84","85","86","87","88","89","8a","8b","8c","8d","8e","8f","90","91","92","93","94","95","96","97","98","99","9a","9b","9c","9d","9e","9f","a0","a1","a2","a3","a4","a5","a6","a7","a8","a9","aa","ab","ac","ad","ae","af","b0","b1","b2","b3","b4","b5","b6","b7","b8","b9","ba","bb","bc","bd","be","bf","c0","c1","c2","c3","c4","c5","c6","c7","c8","c9","ca","cb","cc","cd","ce","cf","d0","d1","d2","d3","d4","d5","d6","d7","d8","d9","da","db","dc","dd","de","df","e0","e1","e2","e3","e4","e5","e6","e7","e8","e9","ea","eb","ec","ed","ee","ef","f0","f1","f2","f3","f4","f5","f6","f7","f8","f9","fa","fb","fc","fd","fe","ff"];var Cr=Math.PI/180,kr=180/Math.PI;function Os(){let i=Math.random()*4294967295|0,t=Math.random()*4294967295|0,e=Math.random()*4294967295|0,n=Math.random()*4294967295|0;return(Fe[i&255]+Fe[i>>8&255]+Fe[i>>16&255]+Fe[i>>24&255]+"-"+Fe[t&255]+Fe[t>>8&255]+"-"+Fe[t>>16&15|64]+Fe[t>>24&255]+"-"+Fe[e&63|128]+Fe[e>>8&255]+"-"+Fe[e>>16&255]+Fe[e>>24&255]+Fe[n&255]+Fe[n>>8&255]+Fe[n>>16&255]+Fe[n>>24&255]).toLowerCase()}function Yt(i,t,e){return Math.max(t,Math.min(e,i))}function kh(i,t){return(i%t+t)%t}function lo(i,t,e){return(1-e)*i+e*t}function Ja(i){return Math.pow(2,Math.floor(Math.log2(i)))}function ml(i){switch(i.constructor){case Uint32Array:return 4294967295;case Uint16Array:return 65535;case Uint8Array:case Uint8ClampedArray:return 255;case Int32Array:return 2147483647;case Int16Array:return 32767;case Int8Array:return 127;default:return}}function Vh(i,t){if(t.constructor===Float32Array||typeof Float16Array<"u"&&t.constructor===Float16Array)return i;let e=ml(t);if(e===void 0)throw new Error("THREE.MathUtils: Invalid component type.");return Math.max(i/e,-1)}function Gh(i,t){if(t.constructor===Float32Array||typeof Float16Array<"u"&&t.constructor===Float16Array)return i;let e=ml(t);if(e===void 0)throw new Error("THREE.MathUtils: Invalid component type.");return Math.round(i*e)}var yl=class yl{constructor(t=0,e=0){this.x=t,this.y=e}get width(){return this.x}set width(t){this.x=t}get height(){return this.y}set height(t){this.y=t}set(t,e){return this.x=t,this.y=e,this}setScalar(t){return this.x=t,this.y=t,this}setX(t){return this.x=t,this}setY(t){return this.y=t,this}setComponent(t,e){switch(t){case 0:this.x=e;break;case 1:this.y=e;break;default:throw new Error("THREE.Vector2: index is out of range: "+t)}return this}getComponent(t){switch(t){case 0:return this.x;case 1:return this.y;default:throw new Error("THREE.Vector2: index is out of range: "+t)}}clone(){return new this.constructor(this.x,this.y)}copy(t){return this.x=t.x,this.y=t.y,this}add(t){return this.x+=t.x,this.y+=t.y,this}addScalar(t){return this.x+=t,this.y+=t,this}addVectors(t,e){return this.x=t.x+e.x,this.y=t.y+e.y,this}addScaledVector(t,e){return this.x+=t.x*e,this.y+=t.y*e,this}sub(t){return this.x-=t.x,this.y-=t.y,this}subScalar(t){return this.x-=t,this.y-=t,this}subVectors(t,e){return this.x=t.x-e.x,this.y=t.y-e.y,this}multiply(t){return this.x*=t.x,this.y*=t.y,this}multiplyScalar(t){return this.x*=t,this.y*=t,this}divide(t){return this.x/=t.x,this.y/=t.y,this}divideScalar(t){return this.multiplyScalar(1/t)}applyMatrix3(t){let e=this.x,n=this.y,s=t.elements;return this.x=s[0]*e+s[3]*n+s[6],this.y=s[1]*e+s[4]*n+s[7],this}min(t){return this.x=Math.min(this.x,t.x),this.y=Math.min(this.y,t.y),this}max(t){return this.x=Math.max(this.x,t.x),this.y=Math.max(this.y,t.y),this}clamp(t,e){return this.x=Yt(this.x,t.x,e.x),this.y=Yt(this.y,t.y,e.y),this}clampScalar(t,e){return this.x=Yt(this.x,t,e),this.y=Yt(this.y,t,e),this}clampLength(t,e){let n=this.length();return this.divideScalar(n||1).multiplyScalar(Yt(n,t,e))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this}negate(){return this.x=-this.x,this.y=-this.y,this}dot(t){return this.x*t.x+this.y*t.y}cross(t){return this.x*t.y-this.y*t.x}lengthSq(){return this.x*this.x+this.y*this.y}length(){return Math.sqrt(this.x*this.x+this.y*this.y)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)}normalize(){return this.divideScalar(this.length()||1)}angle(){return Math.atan2(-this.y,-this.x)+Math.PI}angleTo(t){let e=Math.sqrt(this.lengthSq()*t.lengthSq());if(e===0)return Math.PI/2;let n=this.dot(t)/e;return Math.acos(Yt(n,-1,1))}distanceTo(t){return Math.sqrt(this.distanceToSquared(t))}distanceToSquared(t){let e=this.x-t.x,n=this.y-t.y;return e*e+n*n}manhattanDistanceTo(t){return Math.abs(this.x-t.x)+Math.abs(this.y-t.y)}setLength(t){return this.normalize().multiplyScalar(t)}lerp(t,e){return this.x+=(t.x-this.x)*e,this.y+=(t.y-this.y)*e,this}lerpVectors(t,e,n){return this.x=t.x+(e.x-t.x)*n,this.y=t.y+(e.y-t.y)*n,this}equals(t){return t.x===this.x&&t.y===this.y}fromArray(t,e=0){return this.x=t[e],this.y=t[e+1],this}toArray(t=[],e=0){return t[e]=this.x,t[e+1]=this.y,t}fromBufferAttribute(t,e){return this.x=t.getX(e),this.y=t.getY(e),this}rotateAround(t,e){let n=Math.cos(e),s=Math.sin(e),r=this.x-t.x,a=this.y-t.y;return this.x=r*n-a*s+t.x,this.y=r*s+a*n+t.y,this}random(){return this.x=Math.random(),this.y=Math.random(),this}*[Symbol.iterator](){yield this.x,yield this.y}};yl.prototype.isVector2=!0;var Zt=yl,Qe=class{constructor(t=0,e=0,n=0,s=1){this.isQuaternion=!0,this._x=t,this._y=e,this._z=n,this._w=s}static slerpFlat(t,e,n,s,r,a,o){let l=n[s+0],c=n[s+1],u=n[s+2],m=n[s+3],h=r[a+0],g=r[a+1],_=r[a+2],y=r[a+3];if(m!==y||l!==h||c!==g||u!==_){let f=l*h+c*g+u*_+m*y;f<0&&(h=-h,g=-g,_=-_,y=-y,f=-f);let p=1-o;if(f<.9995){let T=Math.acos(f),C=Math.sin(T);p=Math.sin(p*T)/C,o=Math.sin(o*T)/C,l=l*p+h*o,c=c*p+g*o,u=u*p+_*o,m=m*p+y*o}else{l=l*p+h*o,c=c*p+g*o,u=u*p+_*o,m=m*p+y*o;let T=1/Math.sqrt(l*l+c*c+u*u+m*m);l*=T,c*=T,u*=T,m*=T}}t[e]=l,t[e+1]=c,t[e+2]=u,t[e+3]=m}static multiplyQuaternionsFlat(t,e,n,s,r,a){let o=n[s],l=n[s+1],c=n[s+2],u=n[s+3],m=r[a],h=r[a+1],g=r[a+2],_=r[a+3];return t[e]=o*_+u*m+l*g-c*h,t[e+1]=l*_+u*h+c*m-o*g,t[e+2]=c*_+u*g+o*h-l*m,t[e+3]=u*_-o*m-l*h-c*g,t}get x(){return this._x}set x(t){this._x=t,this._onChangeCallback()}get y(){return this._y}set y(t){this._y=t,this._onChangeCallback()}get z(){return this._z}set z(t){this._z=t,this._onChangeCallback()}get w(){return this._w}set w(t){this._w=t,this._onChangeCallback()}set(t,e,n,s){return this._x=t,this._y=e,this._z=n,this._w=s,this._onChangeCallback(),this}clone(){return new this.constructor(this._x,this._y,this._z,this._w)}copy(t){return this._x=t.x,this._y=t.y,this._z=t.z,this._w=t.w,this._onChangeCallback(),this}setFromEuler(t,e=!0){let n=t._x,s=t._y,r=t._z,a=t._order,o=Math.cos,l=Math.sin,c=o(n/2),u=o(s/2),m=o(r/2),h=l(n/2),g=l(s/2),_=l(r/2);switch(a){case"XYZ":this._x=h*u*m+c*g*_,this._y=c*g*m-h*u*_,this._z=c*u*_+h*g*m,this._w=c*u*m-h*g*_;break;case"YXZ":this._x=h*u*m+c*g*_,this._y=c*g*m-h*u*_,this._z=c*u*_-h*g*m,this._w=c*u*m+h*g*_;break;case"ZXY":this._x=h*u*m-c*g*_,this._y=c*g*m+h*u*_,this._z=c*u*_+h*g*m,this._w=c*u*m-h*g*_;break;case"ZYX":this._x=h*u*m-c*g*_,this._y=c*g*m+h*u*_,this._z=c*u*_-h*g*m,this._w=c*u*m+h*g*_;break;case"YZX":this._x=h*u*m+c*g*_,this._y=c*g*m+h*u*_,this._z=c*u*_-h*g*m,this._w=c*u*m-h*g*_;break;case"XZY":this._x=h*u*m-c*g*_,this._y=c*g*m-h*u*_,this._z=c*u*_+h*g*m,this._w=c*u*m+h*g*_;break;default:Dt("Quaternion: .setFromEuler() encountered an unknown order: "+a)}return e===!0&&this._onChangeCallback(),this}setFromAxisAngle(t,e){let n=e/2,s=Math.sin(n);return this._x=t.x*s,this._y=t.y*s,this._z=t.z*s,this._w=Math.cos(n),this._onChangeCallback(),this}setFromRotationMatrix(t){let e=t.elements,n=e[0],s=e[4],r=e[8],a=e[1],o=e[5],l=e[9],c=e[2],u=e[6],m=e[10],h=n+o+m;if(h>0){let g=.5/Math.sqrt(h+1);this._w=.25/g,this._x=(u-l)*g,this._y=(r-c)*g,this._z=(a-s)*g}else if(n>o&&n>m){let g=2*Math.sqrt(1+n-o-m);this._w=(u-l)/g,this._x=.25*g,this._y=(s+a)/g,this._z=(r+c)/g}else if(o>m){let g=2*Math.sqrt(1+o-n-m);this._w=(r-c)/g,this._x=(s+a)/g,this._y=.25*g,this._z=(l+u)/g}else{let g=2*Math.sqrt(1+m-n-o);this._w=(a-s)/g,this._x=(r+c)/g,this._y=(l+u)/g,this._z=.25*g}return this._onChangeCallback(),this}setFromUnitVectors(t,e){let n=t.dot(e)+1;return n<1e-8?(n=0,Math.abs(t.x)>Math.abs(t.z)?(this._x=-t.y,this._y=t.x,this._z=0,this._w=n):(this._x=0,this._y=-t.z,this._z=t.y,this._w=n)):(this._x=t.y*e.z-t.z*e.y,this._y=t.z*e.x-t.x*e.z,this._z=t.x*e.y-t.y*e.x,this._w=n),this.normalize()}angleTo(t){return 2*Math.acos(Math.abs(Yt(this.dot(t),-1,1)))}rotateTowards(t,e){let n=this.angleTo(t);if(n===0)return this;let s=Math.min(1,e/n);return this.slerp(t,s),this}identity(){return this.set(0,0,0,1)}invert(){return this.conjugate()}conjugate(){return this._x*=-1,this._y*=-1,this._z*=-1,this._onChangeCallback(),this}dot(t){return this._x*t._x+this._y*t._y+this._z*t._z+this._w*t._w}lengthSq(){return this._x*this._x+this._y*this._y+this._z*this._z+this._w*this._w}length(){return Math.sqrt(this._x*this._x+this._y*this._y+this._z*this._z+this._w*this._w)}normalize(){let t=this.length();return t===0?(this._x=0,this._y=0,this._z=0,this._w=1):(t=1/t,this._x=this._x*t,this._y=this._y*t,this._z=this._z*t,this._w=this._w*t),this._onChangeCallback(),this}multiply(t){return this.multiplyQuaternions(this,t)}premultiply(t){return this.multiplyQuaternions(t,this)}multiplyQuaternions(t,e){let n=t._x,s=t._y,r=t._z,a=t._w,o=e._x,l=e._y,c=e._z,u=e._w;return this._x=n*u+a*o+s*c-r*l,this._y=s*u+a*l+r*o-n*c,this._z=r*u+a*c+n*l-s*o,this._w=a*u-n*o-s*l-r*c,this._onChangeCallback(),this}slerp(t,e){let n=t._x,s=t._y,r=t._z,a=t._w,o=this.dot(t);o<0&&(n=-n,s=-s,r=-r,a=-a,o=-o);let l=1-e;if(o<.9995){let c=Math.acos(o),u=Math.sin(c);l=Math.sin(l*c)/u,e=Math.sin(e*c)/u,this._x=this._x*l+n*e,this._y=this._y*l+s*e,this._z=this._z*l+r*e,this._w=this._w*l+a*e,this._onChangeCallback()}else this._x=this._x*l+n*e,this._y=this._y*l+s*e,this._z=this._z*l+r*e,this._w=this._w*l+a*e,this.normalize();return this}slerpQuaternions(t,e,n){return this.copy(t).slerp(e,n)}random(){let t=2*Math.PI*Math.random(),e=2*Math.PI*Math.random(),n=Math.random(),s=Math.sqrt(1-n),r=Math.sqrt(n);return this.set(s*Math.sin(t),s*Math.cos(t),r*Math.sin(e),r*Math.cos(e))}equals(t){return t._x===this._x&&t._y===this._y&&t._z===this._z&&t._w===this._w}fromArray(t,e=0){return this._x=t[e],this._y=t[e+1],this._z=t[e+2],this._w=t[e+3],this._onChangeCallback(),this}toArray(t=[],e=0){return t[e]=this._x,t[e+1]=this._y,t[e+2]=this._z,t[e+3]=this._w,t}fromBufferAttribute(t,e){return this._x=t.getX(e),this._y=t.getY(e),this._z=t.getZ(e),this._w=t.getW(e),this._onChangeCallback(),this}toJSON(){return this.toArray()}_onChange(t){return this._onChangeCallback=t,this}_onChangeCallback(){}*[Symbol.iterator](){yield this._x,yield this._y,yield this._z,yield this._w}},Ml=class Ml{constructor(t=0,e=0,n=0){this.x=t,this.y=e,this.z=n}set(t,e,n){return n===void 0&&(n=this.z),this.x=t,this.y=e,this.z=n,this}setScalar(t){return this.x=t,this.y=t,this.z=t,this}setX(t){return this.x=t,this}setY(t){return this.y=t,this}setZ(t){return this.z=t,this}setComponent(t,e){switch(t){case 0:this.x=e;break;case 1:this.y=e;break;case 2:this.z=e;break;default:throw new Error("THREE.Vector3: index is out of range: "+t)}return this}getComponent(t){switch(t){case 0:return this.x;case 1:return this.y;case 2:return this.z;default:throw new Error("THREE.Vector3: index is out of range: "+t)}}clone(){return new this.constructor(this.x,this.y,this.z)}copy(t){return this.x=t.x,this.y=t.y,this.z=t.z,this}add(t){return this.x+=t.x,this.y+=t.y,this.z+=t.z,this}addScalar(t){return this.x+=t,this.y+=t,this.z+=t,this}addVectors(t,e){return this.x=t.x+e.x,this.y=t.y+e.y,this.z=t.z+e.z,this}addScaledVector(t,e){return this.x+=t.x*e,this.y+=t.y*e,this.z+=t.z*e,this}sub(t){return this.x-=t.x,this.y-=t.y,this.z-=t.z,this}subScalar(t){return this.x-=t,this.y-=t,this.z-=t,this}subVectors(t,e){return this.x=t.x-e.x,this.y=t.y-e.y,this.z=t.z-e.z,this}multiply(t){return this.x*=t.x,this.y*=t.y,this.z*=t.z,this}multiplyScalar(t){return this.x*=t,this.y*=t,this.z*=t,this}multiplyVectors(t,e){return this.x=t.x*e.x,this.y=t.y*e.y,this.z=t.z*e.z,this}applyEuler(t){return this.applyQuaternion(kl.setFromEuler(t))}applyAxisAngle(t,e){return this.applyQuaternion(kl.setFromAxisAngle(t,e))}applyMatrix3(t){let e=this.x,n=this.y,s=this.z,r=t.elements;return this.x=r[0]*e+r[3]*n+r[6]*s,this.y=r[1]*e+r[4]*n+r[7]*s,this.z=r[2]*e+r[5]*n+r[8]*s,this}applyNormalMatrix(t){return this.applyMatrix3(t).normalize()}applyMatrix4(t){let e=this.x,n=this.y,s=this.z,r=t.elements,a=1/(r[3]*e+r[7]*n+r[11]*s+r[15]);return this.x=(r[0]*e+r[4]*n+r[8]*s+r[12])*a,this.y=(r[1]*e+r[5]*n+r[9]*s+r[13])*a,this.z=(r[2]*e+r[6]*n+r[10]*s+r[14])*a,this}applyQuaternion(t){let e=this.x,n=this.y,s=this.z,r=t.x,a=t.y,o=t.z,l=t.w,c=2*(a*s-o*n),u=2*(o*e-r*s),m=2*(r*n-a*e);return this.x=e+l*c+a*m-o*u,this.y=n+l*u+o*c-r*m,this.z=s+l*m+r*u-a*c,this}project(t){return this.applyMatrix4(t.matrixWorldInverse).applyMatrix4(t.projectionMatrix)}unproject(t){return this.applyMatrix4(t.projectionMatrixInverse).applyMatrix4(t.matrixWorld)}transformDirection(t){let e=this.x,n=this.y,s=this.z,r=t.elements;return this.x=r[0]*e+r[4]*n+r[8]*s,this.y=r[1]*e+r[5]*n+r[9]*s,this.z=r[2]*e+r[6]*n+r[10]*s,this.normalize()}divide(t){return this.x/=t.x,this.y/=t.y,this.z/=t.z,this}divideScalar(t){return this.multiplyScalar(1/t)}min(t){return this.x=Math.min(this.x,t.x),this.y=Math.min(this.y,t.y),this.z=Math.min(this.z,t.z),this}max(t){return this.x=Math.max(this.x,t.x),this.y=Math.max(this.y,t.y),this.z=Math.max(this.z,t.z),this}clamp(t,e){return this.x=Yt(this.x,t.x,e.x),this.y=Yt(this.y,t.y,e.y),this.z=Yt(this.z,t.z,e.z),this}clampScalar(t,e){return this.x=Yt(this.x,t,e),this.y=Yt(this.y,t,e),this.z=Yt(this.z,t,e),this}clampLength(t,e){let n=this.length();return this.divideScalar(n||1).multiplyScalar(Yt(n,t,e))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this.z=Math.floor(this.z),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this.z=Math.ceil(this.z),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this.z=Math.round(this.z),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this.z=Math.trunc(this.z),this}negate(){return this.x=-this.x,this.y=-this.y,this.z=-this.z,this}dot(t){return this.x*t.x+this.y*t.y+this.z*t.z}lengthSq(){return this.x*this.x+this.y*this.y+this.z*this.z}length(){return Math.sqrt(this.x*this.x+this.y*this.y+this.z*this.z)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)+Math.abs(this.z)}normalize(){return this.divideScalar(this.length()||1)}setLength(t){return this.normalize().multiplyScalar(t)}lerp(t,e){return this.x+=(t.x-this.x)*e,this.y+=(t.y-this.y)*e,this.z+=(t.z-this.z)*e,this}lerpVectors(t,e,n){return this.x=t.x+(e.x-t.x)*n,this.y=t.y+(e.y-t.y)*n,this.z=t.z+(e.z-t.z)*n,this}cross(t){return this.crossVectors(this,t)}crossVectors(t,e){let n=t.x,s=t.y,r=t.z,a=e.x,o=e.y,l=e.z;return this.x=s*l-r*o,this.y=r*a-n*l,this.z=n*o-s*a,this}projectOnVector(t){let e=t.lengthSq();if(e===0)return this.set(0,0,0);let n=t.dot(this)/e;return this.copy(t).multiplyScalar(n)}projectOnPlane(t){return co.copy(this).projectOnVector(t),this.sub(co)}reflect(t){return this.sub(co.copy(t).multiplyScalar(2*this.dot(t)))}angleTo(t){let e=Math.sqrt(this.lengthSq()*t.lengthSq());if(e===0)return Math.PI/2;let n=this.dot(t)/e;return Math.acos(Yt(n,-1,1))}distanceTo(t){return Math.sqrt(this.distanceToSquared(t))}distanceToSquared(t){let e=this.x-t.x,n=this.y-t.y,s=this.z-t.z;return e*e+n*n+s*s}manhattanDistanceTo(t){return Math.abs(this.x-t.x)+Math.abs(this.y-t.y)+Math.abs(this.z-t.z)}setFromSpherical(t){return this.setFromSphericalCoords(t.radius,t.phi,t.theta)}setFromSphericalCoords(t,e,n){let s=Math.sin(e)*t;return this.x=s*Math.sin(n),this.y=Math.cos(e)*t,this.z=s*Math.cos(n),this}setFromCylindrical(t){return this.setFromCylindricalCoords(t.radius,t.theta,t.y)}setFromCylindricalCoords(t,e,n){return this.x=t*Math.sin(e),this.y=n,this.z=t*Math.cos(e),this}setFromMatrixPosition(t){let e=t.elements;return this.x=e[12],this.y=e[13],this.z=e[14],this}setFromMatrixScale(t){let e=this.setFromMatrixColumn(t,0).length(),n=this.setFromMatrixColumn(t,1).length(),s=this.setFromMatrixColumn(t,2).length();return this.x=e,this.y=n,this.z=s,this}setFromMatrixColumn(t,e){return this.fromArray(t.elements,e*4)}setFromMatrix3Column(t,e){return this.fromArray(t.elements,e*3)}setFromEuler(t){return this.x=t._x,this.y=t._y,this.z=t._z,this}setFromColor(t){return this.x=t.r,this.y=t.g,this.z=t.b,this}equals(t){return t.x===this.x&&t.y===this.y&&t.z===this.z}fromArray(t,e=0){return this.x=t[e],this.y=t[e+1],this.z=t[e+2],this}toArray(t=[],e=0){return t[e]=this.x,t[e+1]=this.y,t[e+2]=this.z,t}fromBufferAttribute(t,e){return this.x=t.getX(e),this.y=t.getY(e),this.z=t.getZ(e),this}random(){return this.x=Math.random(),this.y=Math.random(),this.z=Math.random(),this}randomDirection(){let t=Math.random()*Math.PI*2,e=Math.random()*2-1,n=Math.sqrt(1-e*e);return this.x=n*Math.cos(t),this.y=e,this.z=n*Math.sin(t),this}*[Symbol.iterator](){yield this.x,yield this.y,yield this.z}};Ml.prototype.isVector3=!0;var U=Ml,co=new U,kl=new Qe,Sl=class Sl{constructor(t,e,n,s,r,a,o,l,c){this.elements=[1,0,0,0,1,0,0,0,1],t!==void 0&&this.set(t,e,n,s,r,a,o,l,c)}set(t,e,n,s,r,a,o,l,c){let u=this.elements;return u[0]=t,u[1]=s,u[2]=o,u[3]=e,u[4]=r,u[5]=l,u[6]=n,u[7]=a,u[8]=c,this}identity(){return this.set(1,0,0,0,1,0,0,0,1),this}copy(t){let e=this.elements,n=t.elements;return e[0]=n[0],e[1]=n[1],e[2]=n[2],e[3]=n[3],e[4]=n[4],e[5]=n[5],e[6]=n[6],e[7]=n[7],e[8]=n[8],this}extractBasis(t,e,n){return t.setFromMatrix3Column(this,0),e.setFromMatrix3Column(this,1),n.setFromMatrix3Column(this,2),this}setFromMatrix4(t){let e=t.elements;return this.set(e[0],e[4],e[8],e[1],e[5],e[9],e[2],e[6],e[10]),this}multiply(t){return this.multiplyMatrices(this,t)}premultiply(t){return this.multiplyMatrices(t,this)}multiplyMatrices(t,e){let n=t.elements,s=e.elements,r=this.elements,a=n[0],o=n[3],l=n[6],c=n[1],u=n[4],m=n[7],h=n[2],g=n[5],_=n[8],y=s[0],f=s[3],p=s[6],T=s[1],C=s[4],A=s[7],w=s[2],b=s[5],d=s[8];return r[0]=a*y+o*T+l*w,r[3]=a*f+o*C+l*b,r[6]=a*p+o*A+l*d,r[1]=c*y+u*T+m*w,r[4]=c*f+u*C+m*b,r[7]=c*p+u*A+m*d,r[2]=h*y+g*T+_*w,r[5]=h*f+g*C+_*b,r[8]=h*p+g*A+_*d,this}multiplyScalar(t){let e=this.elements;return e[0]*=t,e[3]*=t,e[6]*=t,e[1]*=t,e[4]*=t,e[7]*=t,e[2]*=t,e[5]*=t,e[8]*=t,this}determinant(){let t=this.elements,e=t[0],n=t[1],s=t[2],r=t[3],a=t[4],o=t[5],l=t[6],c=t[7],u=t[8];return e*a*u-e*o*c-n*r*u+n*o*l+s*r*c-s*a*l}invert(){let t=this.elements,e=t[0],n=t[1],s=t[2],r=t[3],a=t[4],o=t[5],l=t[6],c=t[7],u=t[8],m=u*a-o*c,h=o*l-u*r,g=c*r-a*l,_=e*m+n*h+s*g;if(_===0)return this.set(0,0,0,0,0,0,0,0,0);let y=1/_;return t[0]=m*y,t[1]=(s*c-u*n)*y,t[2]=(o*n-s*a)*y,t[3]=h*y,t[4]=(u*e-s*l)*y,t[5]=(s*r-o*e)*y,t[6]=g*y,t[7]=(n*l-c*e)*y,t[8]=(a*e-n*r)*y,this}transpose(){let t,e=this.elements;return t=e[1],e[1]=e[3],e[3]=t,t=e[2],e[2]=e[6],e[6]=t,t=e[5],e[5]=e[7],e[7]=t,this}getNormalMatrix(t){return this.setFromMatrix4(t).invert().transpose()}transposeIntoArray(t){let e=this.elements;return t[0]=e[0],t[1]=e[3],t[2]=e[6],t[3]=e[1],t[4]=e[4],t[5]=e[7],t[6]=e[2],t[7]=e[5],t[8]=e[8],this}setUvTransform(t,e,n,s,r,a,o){let l=Math.cos(r),c=Math.sin(r);return this.set(n*l,n*c,-n*(l*a+c*o)+a+t,-s*c,s*l,-s*(-c*a+l*o)+o+e,0,0,1),this}scale(t,e){return En("Matrix3: .scale() is deprecated. Use .makeScale() instead."),this.premultiply(ho.makeScale(t,e)),this}rotate(t){return En("Matrix3: .rotate() is deprecated. Use .makeRotation() instead."),this.premultiply(ho.makeRotation(-t)),this}translate(t,e){return En("Matrix3: .translate() is deprecated. Use .makeTranslation() instead."),this.premultiply(ho.makeTranslation(t,e)),this}makeTranslation(t,e){return t.isVector2?this.set(1,0,t.x,0,1,t.y,0,0,1):this.set(1,0,t,0,1,e,0,0,1),this}makeRotation(t){let e=Math.cos(t),n=Math.sin(t);return this.set(e,-n,0,n,e,0,0,0,1),this}makeScale(t,e){return this.set(t,0,0,0,e,0,0,0,1),this}equals(t){let e=this.elements,n=t.elements;for(let s=0;s<9;s++)if(e[s]!==n[s])return!1;return!0}fromArray(t,e=0){for(let n=0;n<9;n++)this.elements[n]=t[n+e];return this}toArray(t=[],e=0){let n=this.elements;return t[e]=n[0],t[e+1]=n[1],t[e+2]=n[2],t[e+3]=n[3],t[e+4]=n[4],t[e+5]=n[5],t[e+6]=n[6],t[e+7]=n[7],t[e+8]=n[8],t}clone(){return new this.constructor().fromArray(this.elements)}};Sl.prototype.isMatrix3=!0;var Bt=Sl,ho=new Bt,Vl=new Bt().set(.4123908,.3575843,.1804808,.212639,.7151687,.0721923,.0193308,.1191948,.9505322),Gl=new Bt().set(3.2409699,-1.5373832,-.4986108,-.9692436,1.8759675,.0415551,.0556301,-.203977,1.0569715);function Hh(){let i={enabled:!0,workingColorSpace:us,spaces:{},convert:function(s,r,a){return this.enabled===!1||r===a||!r||!a||(this.spaces[r].transfer===jt&&(s.r=zn(s.r),s.g=zn(s.g),s.b=zn(s.b)),this.spaces[r].primaries!==this.spaces[a].primaries&&(s.applyMatrix3(this.spaces[r].toXYZ),s.applyMatrix3(this.spaces[a].fromXYZ)),this.spaces[a].transfer===jt&&(s.r=Vi(s.r),s.g=Vi(s.g),s.b=Vi(s.b))),s},workingToColorSpace:function(s,r){return this.convert(s,this.workingColorSpace,r)},colorSpaceToWorking:function(s,r){return this.convert(s,r,this.workingColorSpace)},getPrimaries:function(s){return this.spaces[s].primaries},getTransfer:function(s){return s===Hn?ds:this.spaces[s].transfer},getToneMappingMode:function(s){return this.spaces[s].outputColorSpaceConfig.toneMappingMode||"standard"},getLuminanceCoefficients:function(s,r=this.workingColorSpace){return s.fromArray(this.spaces[r].luminanceCoefficients)},define:function(s){Object.assign(this.spaces,s)},_getMatrix:function(s,r,a){return s.copy(this.spaces[a].fromXYZ).multiply(this.spaces[r].toXYZ)},_getDrawingBufferColorSpace:function(s){return this.spaces[s].outputColorSpaceConfig.drawingBufferColorSpace},_getUnpackColorSpace:function(s=this.workingColorSpace){return this.spaces[s].workingColorSpaceConfig.unpackColorSpace}},t=[.64,.33,.3,.6,.15,.06],e=[.2126,.7152,.0722],n=[.3127,.329];return i.define({[us]:{primaries:t,whitePoint:n,transfer:ds,toXYZ:Vl,fromXYZ:Gl,luminanceCoefficients:e,workingColorSpaceConfig:{unpackColorSpace:Be},outputColorSpaceConfig:{drawingBufferColorSpace:Be}},[Be]:{primaries:t,whitePoint:n,transfer:jt,toXYZ:Vl,fromXYZ:Gl,luminanceCoefficients:e,outputColorSpaceConfig:{drawingBufferColorSpace:Be}}}),i}var qt=Hh();function zn(i){return i<.04045?i*.0773993808:Math.pow(i*.9478672986+.0521327014,2.4)}function Vi(i){return i<.0031308?i*12.92:1.055*Math.pow(i,.41666)-.055}var Ri,Vr=class{static getDataURL(t,e="image/png"){if(/^data:/i.test(t.src)||typeof HTMLCanvasElement>"u")return t.src;let n;if(t instanceof HTMLCanvasElement)n=t;else{Ri===void 0&&(Ri=ps("canvas")),Ri.width=t.width,Ri.height=t.height;let s=Ri.getContext("2d");t instanceof ImageData?s.putImageData(t,0,0):s.drawImage(t,0,0,t.width,t.height),n=Ri}return n.toDataURL(e)}static sRGBToLinear(t){if(typeof HTMLImageElement<"u"&&t instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&t instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&t instanceof ImageBitmap){let e=ps("canvas");e.width=t.width,e.height=t.height;let n=e.getContext("2d");n.drawImage(t,0,0,t.width,t.height);let s=n.getImageData(0,0,t.width,t.height),r=s.data;for(let a=0;a<r.length;a++)r[a]=zn(r[a]/255)*255;return n.putImageData(s,0,0),e}else if(t.data){let e=t.data.slice(0);for(let n=0;n<e.length;n++)e instanceof Uint8Array||e instanceof Uint8ClampedArray?e[n]=Math.floor(zn(e[n]/255)*255):e[n]=zn(e[n]);return{data:e,width:t.width,height:t.height}}else return Dt("ImageUtils.sRGBToLinear(): Unsupported image type. No color space conversion applied."),t}},Wh=0,Wi=class{constructor(t=null){this.isTextureSource=!0,Object.defineProperty(this,"id",{value:Wh++}),this.uuid=Os(),this.data=t,this.dataReady=!0,this.version=0}getSize(t){let e=this.data;return typeof HTMLVideoElement<"u"&&e instanceof HTMLVideoElement?t.set(e.videoWidth,e.videoHeight,0):typeof VideoFrame<"u"&&e instanceof VideoFrame?t.set(e.displayWidth,e.displayHeight,0):e!==null?t.set(e.width||0,e.height||0,e.depth||0):t.set(0,0,0),t}set needsUpdate(t){t===!0&&this.version++}toJSON(t){let e=t===void 0||typeof t=="string";if(!e&&t.images[this.uuid]!==void 0)return t.images[this.uuid];let n={uuid:this.uuid,url:""},s=this.data;if(s!==null){let r;if(Array.isArray(s)){r=[];for(let a=0,o=s.length;a<o;a++)s[a].isDataTexture?r.push(uo(s[a].image)):r.push(uo(s[a]))}else r=uo(s);n.url=r}return e||(t.images[this.uuid]=n),n}};function uo(i){return typeof HTMLImageElement<"u"&&i instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&i instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&i instanceof ImageBitmap?Vr.getDataURL(i):i.data?{data:Array.from(i.data),width:i.width,height:i.height,type:i.data.constructor.name}:(Dt("Texture: Unable to serialize Texture."),{})}var Xh=0,fo=new U,qe=class i extends Rn{constructor(t=i.DEFAULT_IMAGE,e=i.DEFAULT_MAPPING,n=An,s=An,r=Xe,a=Mi,o=vn,l=rn,c=i.DEFAULT_ANISOTROPY,u=Hn){super(),this.isTexture=!0,Object.defineProperty(this,"id",{value:Xh++}),this.uuid=Os(),this.name="",this.source=new Wi(t),this.mipmaps=[],this.mapping=e,this.channel=0,this.wrapS=n,this.wrapT=s,this.magFilter=r,this.minFilter=a,this.anisotropy=c,this.format=o,this.internalFormat=null,this.type=l,this.offset=new Zt(0,0),this.repeat=new Zt(1,1),this.center=new Zt(0,0),this.rotation=0,this.matrixAutoUpdate=!0,this.matrix=new Bt,this.generateMipmaps=!0,this.mipmapsAutoUpdate=!0,this.premultiplyAlpha=!1,this.flipY=!0,this.unpackAlignment=4,this.colorSpace=u,this.userData={},this.updateRanges=[],this.version=0,this.onUpdate=null,this.renderTarget=null,this.isRenderTargetTexture=!1,this.isArrayTexture=!!(t&&t.depth&&t.depth>1),this.pmremVersion=0,this.isPMREMTexture=!1,this.normalized=!1}get width(){return this.source.getSize(fo).x}get height(){return this.source.getSize(fo).y}get depth(){return this.source.getSize(fo).z}get image(){return this.source.data}set image(t){this.source.data=t}updateMatrix(){this.matrix.setUvTransform(this.offset.x,this.offset.y,this.repeat.x,this.repeat.y,this.rotation,this.center.x,this.center.y)}addUpdateRange(t,e){this.updateRanges.push({start:t,count:e})}clearUpdateRanges(){this.updateRanges.length=0}clone(){return new this.constructor().copy(this)}copy(t){return this.name=t.name,this.source=t.source,this.mipmaps=t.mipmaps.slice(0),this.mapping=t.mapping,this.channel=t.channel,this.wrapS=t.wrapS,this.wrapT=t.wrapT,this.magFilter=t.magFilter,this.minFilter=t.minFilter,this.anisotropy=t.anisotropy,this.format=t.format,this.internalFormat=t.internalFormat,this.type=t.type,this.normalized=t.normalized,this.offset.copy(t.offset),this.repeat.copy(t.repeat),this.center.copy(t.center),this.rotation=t.rotation,this.matrixAutoUpdate=t.matrixAutoUpdate,this.matrix.copy(t.matrix),this.generateMipmaps=t.generateMipmaps,this.mipmapsAutoUpdate=t.mipmapsAutoUpdate,this.premultiplyAlpha=t.premultiplyAlpha,this.flipY=t.flipY,this.unpackAlignment=t.unpackAlignment,this.colorSpace=t.colorSpace,this.renderTarget=t.renderTarget,this.isRenderTargetTexture=t.isRenderTargetTexture,this.isPMREMTexture=t.isPMREMTexture,this.isArrayTexture=t.isArrayTexture,this.userData=JSON.parse(JSON.stringify(t.userData)),this.needsUpdate=!0,this}setValues(t){for(let e in t){let n=t[e];if(n===void 0){Dt(`Texture.setValues(): parameter '${e}' has value of undefined.`);continue}let s=this[e];if(s===void 0){Dt(`Texture.setValues(): property '${e}' does not exist.`);continue}s&&n&&s.isVector2&&n.isVector2||s&&n&&s.isVector3&&n.isVector3||s&&n&&s.isMatrix3&&n.isMatrix3?s.copy(n):this[e]=n}}toJSON(t){let e=t===void 0||typeof t=="string";if(!e&&t.textures[this.uuid]!==void 0)return t.textures[this.uuid];let n={metadata:{version:4.7,type:"Texture",generator:"Texture.toJSON"},uuid:this.uuid,name:this.name,image:this.source.toJSON(t).uuid,mapping:this.mapping,channel:this.channel,repeat:[this.repeat.x,this.repeat.y],offset:[this.offset.x,this.offset.y],center:[this.center.x,this.center.y],rotation:this.rotation,wrap:[this.wrapS,this.wrapT],format:this.format,internalFormat:this.internalFormat,type:this.type,normalized:this.normalized,colorSpace:this.colorSpace,minFilter:this.minFilter,magFilter:this.magFilter,anisotropy:this.anisotropy,flipY:this.flipY,generateMipmaps:this.generateMipmaps,mipmapsAutoUpdate:this.mipmapsAutoUpdate,premultiplyAlpha:this.premultiplyAlpha,unpackAlignment:this.unpackAlignment};return Object.keys(this.userData).length>0&&(n.userData=this.userData),e||(t.textures[this.uuid]=n),n}dispose(){this.dispatchEvent({type:"dispose"})}transformUv(t){if(this.mapping!==tl)return t;if(t.applyMatrix3(this.matrix),t.x<0||t.x>1)switch(this.wrapS){case Or:t.x=t.x-Math.floor(t.x);break;case An:t.x=t.x<0?0:1;break;case Br:Math.abs(Math.floor(t.x)%2)===1?t.x=Math.ceil(t.x)-t.x:t.x=t.x-Math.floor(t.x);break}if(t.y<0||t.y>1)switch(this.wrapT){case Or:t.y=t.y-Math.floor(t.y);break;case An:t.y=t.y<0?0:1;break;case Br:Math.abs(Math.floor(t.y)%2)===1?t.y=Math.ceil(t.y)-t.y:t.y=t.y-Math.floor(t.y);break}return this.flipY&&(t.y=1-t.y),t}set needsUpdate(t){t===!0&&(this.version++,this.source.needsUpdate=!0)}set needsPMREMUpdate(t){t===!0&&this.pmremVersion++}};qe.DEFAULT_IMAGE=null;qe.DEFAULT_MAPPING=tl;qe.DEFAULT_ANISOTROPY=1;var bl=class bl{constructor(t=0,e=0,n=0,s=1){this.x=t,this.y=e,this.z=n,this.w=s}get width(){return this.z}set width(t){this.z=t}get height(){return this.w}set height(t){this.w=t}set(t,e,n,s){return this.x=t,this.y=e,this.z=n,this.w=s,this}setScalar(t){return this.x=t,this.y=t,this.z=t,this.w=t,this}setX(t){return this.x=t,this}setY(t){return this.y=t,this}setZ(t){return this.z=t,this}setW(t){return this.w=t,this}setComponent(t,e){switch(t){case 0:this.x=e;break;case 1:this.y=e;break;case 2:this.z=e;break;case 3:this.w=e;break;default:throw new Error("THREE.Vector4: index is out of range: "+t)}return this}getComponent(t){switch(t){case 0:return this.x;case 1:return this.y;case 2:return this.z;case 3:return this.w;default:throw new Error("THREE.Vector4: index is out of range: "+t)}}clone(){return new this.constructor(this.x,this.y,this.z,this.w)}copy(t){return this.x=t.x,this.y=t.y,this.z=t.z,this.w=t.w!==void 0?t.w:1,this}add(t){return this.x+=t.x,this.y+=t.y,this.z+=t.z,this.w+=t.w,this}addScalar(t){return this.x+=t,this.y+=t,this.z+=t,this.w+=t,this}addVectors(t,e){return this.x=t.x+e.x,this.y=t.y+e.y,this.z=t.z+e.z,this.w=t.w+e.w,this}addScaledVector(t,e){return this.x+=t.x*e,this.y+=t.y*e,this.z+=t.z*e,this.w+=t.w*e,this}sub(t){return this.x-=t.x,this.y-=t.y,this.z-=t.z,this.w-=t.w,this}subScalar(t){return this.x-=t,this.y-=t,this.z-=t,this.w-=t,this}subVectors(t,e){return this.x=t.x-e.x,this.y=t.y-e.y,this.z=t.z-e.z,this.w=t.w-e.w,this}multiply(t){return this.x*=t.x,this.y*=t.y,this.z*=t.z,this.w*=t.w,this}multiplyScalar(t){return this.x*=t,this.y*=t,this.z*=t,this.w*=t,this}applyMatrix4(t){let e=this.x,n=this.y,s=this.z,r=this.w,a=t.elements;return this.x=a[0]*e+a[4]*n+a[8]*s+a[12]*r,this.y=a[1]*e+a[5]*n+a[9]*s+a[13]*r,this.z=a[2]*e+a[6]*n+a[10]*s+a[14]*r,this.w=a[3]*e+a[7]*n+a[11]*s+a[15]*r,this}divide(t){return this.x/=t.x,this.y/=t.y,this.z/=t.z,this.w/=t.w,this}divideScalar(t){return this.multiplyScalar(1/t)}setAxisAngleFromQuaternion(t){let e=Yt(t.w,-1,1);this.w=2*Math.acos(e);let n=Math.sqrt(1-e*e);return n<1e-4?(this.x=1,this.y=0,this.z=0):(this.x=t.x/n,this.y=t.y/n,this.z=t.z/n),this}setAxisAngleFromRotationMatrix(t){let e,n,s,r,l=t.elements,c=l[0],u=l[4],m=l[8],h=l[1],g=l[5],_=l[9],y=l[2],f=l[6],p=l[10];if(Math.abs(u-h)<.01&&Math.abs(m-y)<.01&&Math.abs(_-f)<.01){if(Math.abs(u+h)<.1&&Math.abs(m+y)<.1&&Math.abs(_+f)<.1&&Math.abs(c+g+p-3)<.1)return this.set(1,0,0,0),this;e=Math.PI;let C=(c+1)/2,A=(g+1)/2,w=(p+1)/2,b=(u+h)/4,d=(m+y)/4,S=(_+f)/4;return C>A&&C>w?C<.01?(n=0,s=.707106781,r=.707106781):(n=Math.sqrt(C),s=b/n,r=d/n):A>w?A<.01?(n=.707106781,s=0,r=.707106781):(s=Math.sqrt(A),n=b/s,r=S/s):w<.01?(n=.707106781,s=.707106781,r=0):(r=Math.sqrt(w),n=d/r,s=S/r),this.set(n,s,r,e),this}let T=Math.sqrt((f-_)*(f-_)+(m-y)*(m-y)+(h-u)*(h-u));return Math.abs(T)<.001&&(T=1),this.x=(f-_)/T,this.y=(m-y)/T,this.z=(h-u)/T,this.w=Math.acos((c+g+p-1)/2),this}setFromMatrixPosition(t){let e=t.elements;return this.x=e[12],this.y=e[13],this.z=e[14],this.w=e[15],this}min(t){return this.x=Math.min(this.x,t.x),this.y=Math.min(this.y,t.y),this.z=Math.min(this.z,t.z),this.w=Math.min(this.w,t.w),this}max(t){return this.x=Math.max(this.x,t.x),this.y=Math.max(this.y,t.y),this.z=Math.max(this.z,t.z),this.w=Math.max(this.w,t.w),this}clamp(t,e){return this.x=Yt(this.x,t.x,e.x),this.y=Yt(this.y,t.y,e.y),this.z=Yt(this.z,t.z,e.z),this.w=Yt(this.w,t.w,e.w),this}clampScalar(t,e){return this.x=Yt(this.x,t,e),this.y=Yt(this.y,t,e),this.z=Yt(this.z,t,e),this.w=Yt(this.w,t,e),this}clampLength(t,e){let n=this.length();return this.divideScalar(n||1).multiplyScalar(Yt(n,t,e))}floor(){return this.x=Math.floor(this.x),this.y=Math.floor(this.y),this.z=Math.floor(this.z),this.w=Math.floor(this.w),this}ceil(){return this.x=Math.ceil(this.x),this.y=Math.ceil(this.y),this.z=Math.ceil(this.z),this.w=Math.ceil(this.w),this}round(){return this.x=Math.round(this.x),this.y=Math.round(this.y),this.z=Math.round(this.z),this.w=Math.round(this.w),this}roundToZero(){return this.x=Math.trunc(this.x),this.y=Math.trunc(this.y),this.z=Math.trunc(this.z),this.w=Math.trunc(this.w),this}negate(){return this.x=-this.x,this.y=-this.y,this.z=-this.z,this.w=-this.w,this}dot(t){return this.x*t.x+this.y*t.y+this.z*t.z+this.w*t.w}lengthSq(){return this.x*this.x+this.y*this.y+this.z*this.z+this.w*this.w}length(){return Math.sqrt(this.x*this.x+this.y*this.y+this.z*this.z+this.w*this.w)}manhattanLength(){return Math.abs(this.x)+Math.abs(this.y)+Math.abs(this.z)+Math.abs(this.w)}normalize(){return this.divideScalar(this.length()||1)}setLength(t){return this.normalize().multiplyScalar(t)}lerp(t,e){return this.x+=(t.x-this.x)*e,this.y+=(t.y-this.y)*e,this.z+=(t.z-this.z)*e,this.w+=(t.w-this.w)*e,this}lerpVectors(t,e,n){return this.x=t.x+(e.x-t.x)*n,this.y=t.y+(e.y-t.y)*n,this.z=t.z+(e.z-t.z)*n,this.w=t.w+(e.w-t.w)*n,this}equals(t){return t.x===this.x&&t.y===this.y&&t.z===this.z&&t.w===this.w}fromArray(t,e=0){return this.x=t[e],this.y=t[e+1],this.z=t[e+2],this.w=t[e+3],this}toArray(t=[],e=0){return t[e]=this.x,t[e+1]=this.y,t[e+2]=this.z,t[e+3]=this.w,t}fromBufferAttribute(t,e){return this.x=t.getX(e),this.y=t.getY(e),this.z=t.getZ(e),this.w=t.getW(e),this}random(){return this.x=Math.random(),this.y=Math.random(),this.z=Math.random(),this.w=Math.random(),this}*[Symbol.iterator](){yield this.x,yield this.y,yield this.z,yield this.w}};bl.prototype.isVector4=!0;var pe=bl,Gr=class extends Rn{constructor(t=1,e=1,n={}){super(),n=Object.assign({generateMipmaps:!1,internalFormat:null,minFilter:Xe,depthBuffer:!0,stencilBuffer:!1,resolveColorBuffer:!0,resolveDepthBuffer:!0,resolveStencilBuffer:!0,storeMultisampledColorBuffer:!0,storeMultisampledDepthBuffer:!0,storeMultisampledStencilBuffer:!0,depthTexture:null,samples:0,count:1,depth:1,multiview:!1,useArrayDepthTexture:!1},n),this.isRenderTarget=!0,this.width=t,this.height=e,this.depth=n.depth,this.scissor=new pe(0,0,t,e),this.scissorTest=!1,this.viewport=new pe(0,0,t,e),this.textures=[];let s=n.count;for(let r=0;r<s;r++)this.textures[r]=new qe({width:t,height:e,depth:n.depth}),this.textures[r].isRenderTargetTexture=!0,this.textures[r].renderTarget=this;this._setTextureOptions(n),this.depthBuffer=n.depthBuffer,this.stencilBuffer=n.stencilBuffer,this.resolveColorBuffer=n.resolveColorBuffer,this.resolveDepthBuffer=n.resolveDepthBuffer,this.resolveStencilBuffer=n.resolveStencilBuffer,this.storeMultisampledColorBuffer=n.storeMultisampledColorBuffer,this.storeMultisampledDepthBuffer=n.storeMultisampledDepthBuffer,this.storeMultisampledStencilBuffer=n.storeMultisampledStencilBuffer,this._depthTexture=null,this.depthTexture=n.depthTexture,this.samples=n.samples,this.multiview=n.multiview,this.useArrayDepthTexture=n.useArrayDepthTexture}_setTextureOptions(t={}){let e={minFilter:Xe,generateMipmaps:!1,flipY:!1,internalFormat:null};t.mapping!==void 0&&(e.mapping=t.mapping),t.wrapS!==void 0&&(e.wrapS=t.wrapS),t.wrapT!==void 0&&(e.wrapT=t.wrapT),t.wrapR!==void 0&&(e.wrapR=t.wrapR),t.magFilter!==void 0&&(e.magFilter=t.magFilter),t.minFilter!==void 0&&(e.minFilter=t.minFilter),t.format!==void 0&&(e.format=t.format),t.type!==void 0&&(e.type=t.type),t.anisotropy!==void 0&&(e.anisotropy=t.anisotropy),t.colorSpace!==void 0&&(e.colorSpace=t.colorSpace),t.flipY!==void 0&&(e.flipY=t.flipY),t.generateMipmaps!==void 0&&(e.generateMipmaps=t.generateMipmaps),t.mipmapsAutoUpdate!==void 0&&(e.mipmapsAutoUpdate=t.mipmapsAutoUpdate),t.internalFormat!==void 0&&(e.internalFormat=t.internalFormat);for(let n=0;n<this.textures.length;n++)this.textures[n].setValues(e)}get texture(){return this.textures[0]}set texture(t){this.textures[0]=t}set depthTexture(t){this._depthTexture!==null&&this._depthTexture.renderTarget===this&&(this._depthTexture.renderTarget=null),t!==null&&t.renderTarget===null&&(t.renderTarget=this),this._depthTexture=t}get depthTexture(){return this._depthTexture}setSize(t,e,n=1){if(this.width!==t||this.height!==e||this.depth!==n){this.width=t,this.height=e,this.depth=n;for(let r=0,a=this.textures.length;r<a;r++){let o=this.textures[r],l=o.images?o.images[0]:o.image;l.width=t,l.height=e,l.depth=n,o.isData3DTexture!==!0&&(o.isArrayTexture=l.depth>1)}let s=this._depthTexture;this.textures.length===0&&s!==null&&s.renderTarget===this&&(s.image.width=t,s.image.height=e,s.image.depth=n),this.dispose()}this.viewport.set(0,0,t,e),this.scissor.set(0,0,t,e)}clone(){return new this.constructor().copy(this)}copy(t){this.width=t.width,this.height=t.height,this.depth=t.depth,this.scissor.copy(t.scissor),this.scissorTest=t.scissorTest,this.viewport.copy(t.viewport),this.textures.length=0;for(let e=0,n=t.textures.length;e<n;e++){this.textures[e]=t.textures[e].clone(),this.textures[e].isRenderTargetTexture=!0,this.textures[e].renderTarget=this;let s=Object.assign({},t.textures[e].image);this.textures[e].source=new Wi(s)}if(this.depthBuffer=t.depthBuffer,this.stencilBuffer=t.stencilBuffer,this.resolveColorBuffer=t.resolveColorBuffer,this.resolveDepthBuffer=t.resolveDepthBuffer,this.resolveStencilBuffer=t.resolveStencilBuffer,this.storeMultisampledColorBuffer=t.storeMultisampledColorBuffer,this.storeMultisampledDepthBuffer=t.storeMultisampledDepthBuffer,this.storeMultisampledStencilBuffer=t.storeMultisampledStencilBuffer,t.depthTexture!==null)if(t.depthTexture.renderTarget===t){let e=t.depthTexture.clone();e.renderTarget=null,this.depthTexture=e}else this.depthTexture=t.depthTexture;else this.depthTexture=null;return this.samples=t.samples,this.multiview=t.multiview,this.useArrayDepthTexture=t.useArrayDepthTexture,this}dispose(){this.dispatchEvent({type:"dispose"})}},je=class extends Gr{constructor(t=1,e=1,n={}){super(t,e,n),this.isWebGLRenderTarget=!0}},ms=class extends qe{constructor(t=null,e=1,n=1,s=1){super(null),this.isDataArrayTexture=!0,this.image={data:t,width:e,height:n,depth:s},this.magFilter=ge,this.minFilter=ge,this.wrapR=An,this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1,this.layerUpdates=new Set}copy(t){return super.copy(t),this.wrapR=t.wrapR,this}addLayerUpdate(t){this.layerUpdates.add(t)}clearLayerUpdates(){this.layerUpdates.clear()}};var Hr=class extends qe{constructor(t=null,e=1,n=1,s=1){super(null),this.isData3DTexture=!0,this.image={data:t,width:e,height:n,depth:s},this.magFilter=ge,this.minFilter=ge,this.wrapR=An,this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1}copy(t){return super.copy(t),this.wrapR=t.wrapR,this}};var ua=class ua{constructor(t,e,n,s,r,a,o,l,c,u,m,h,g,_,y,f){this.elements=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1],t!==void 0&&this.set(t,e,n,s,r,a,o,l,c,u,m,h,g,_,y,f)}set(t,e,n,s,r,a,o,l,c,u,m,h,g,_,y,f){let p=this.elements;return p[0]=t,p[4]=e,p[8]=n,p[12]=s,p[1]=r,p[5]=a,p[9]=o,p[13]=l,p[2]=c,p[6]=u,p[10]=m,p[14]=h,p[3]=g,p[7]=_,p[11]=y,p[15]=f,this}identity(){return this.set(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1),this}clone(){return new ua().fromArray(this.elements)}copy(t){let e=this.elements,n=t.elements;return e[0]=n[0],e[1]=n[1],e[2]=n[2],e[3]=n[3],e[4]=n[4],e[5]=n[5],e[6]=n[6],e[7]=n[7],e[8]=n[8],e[9]=n[9],e[10]=n[10],e[11]=n[11],e[12]=n[12],e[13]=n[13],e[14]=n[14],e[15]=n[15],this}copyPosition(t){let e=this.elements,n=t.elements;return e[12]=n[12],e[13]=n[13],e[14]=n[14],this}setFromMatrix3(t){let e=t.elements;return this.set(e[0],e[3],e[6],0,e[1],e[4],e[7],0,e[2],e[5],e[8],0,0,0,0,1),this}extractBasis(t,e,n){return this.determinantAffine()===0?(t.set(1,0,0),e.set(0,1,0),n.set(0,0,1),this):(t.setFromMatrixColumn(this,0),e.setFromMatrixColumn(this,1),n.setFromMatrixColumn(this,2),this)}makeBasis(t,e,n){return this.set(t.x,e.x,n.x,0,t.y,e.y,n.y,0,t.z,e.z,n.z,0,0,0,0,1),this}extractRotation(t){if(t.determinantAffine()===0)return this.identity();let e=this.elements,n=t.elements,s=1/Ci.setFromMatrixColumn(t,0).length(),r=1/Ci.setFromMatrixColumn(t,1).length(),a=1/Ci.setFromMatrixColumn(t,2).length();return e[0]=n[0]*s,e[1]=n[1]*s,e[2]=n[2]*s,e[3]=0,e[4]=n[4]*r,e[5]=n[5]*r,e[6]=n[6]*r,e[7]=0,e[8]=n[8]*a,e[9]=n[9]*a,e[10]=n[10]*a,e[11]=0,e[12]=0,e[13]=0,e[14]=0,e[15]=1,this}makeRotationFromEuler(t){let e=this.elements,n=t.x,s=t.y,r=t.z,a=Math.cos(n),o=Math.sin(n),l=Math.cos(s),c=Math.sin(s),u=Math.cos(r),m=Math.sin(r);if(t.order==="XYZ"){let h=a*u,g=a*m,_=o*u,y=o*m;e[0]=l*u,e[4]=-l*m,e[8]=c,e[1]=g+_*c,e[5]=h-y*c,e[9]=-o*l,e[2]=y-h*c,e[6]=_+g*c,e[10]=a*l}else if(t.order==="YXZ"){let h=l*u,g=l*m,_=c*u,y=c*m;e[0]=h+y*o,e[4]=_*o-g,e[8]=a*c,e[1]=a*m,e[5]=a*u,e[9]=-o,e[2]=g*o-_,e[6]=y+h*o,e[10]=a*l}else if(t.order==="ZXY"){let h=l*u,g=l*m,_=c*u,y=c*m;e[0]=h-y*o,e[4]=-a*m,e[8]=_+g*o,e[1]=g+_*o,e[5]=a*u,e[9]=y-h*o,e[2]=-a*c,e[6]=o,e[10]=a*l}else if(t.order==="ZYX"){let h=a*u,g=a*m,_=o*u,y=o*m;e[0]=l*u,e[4]=_*c-g,e[8]=h*c+y,e[1]=l*m,e[5]=y*c+h,e[9]=g*c-_,e[2]=-c,e[6]=o*l,e[10]=a*l}else if(t.order==="YZX"){let h=a*l,g=a*c,_=o*l,y=o*c;e[0]=l*u,e[4]=y-h*m,e[8]=_*m+g,e[1]=m,e[5]=a*u,e[9]=-o*u,e[2]=-c*u,e[6]=g*m+_,e[10]=h-y*m}else if(t.order==="XZY"){let h=a*l,g=a*c,_=o*l,y=o*c;e[0]=l*u,e[4]=-m,e[8]=c*u,e[1]=h*m+y,e[5]=a*u,e[9]=g*m-_,e[2]=_*m-g,e[6]=o*u,e[10]=y*m+h}return e[3]=0,e[7]=0,e[11]=0,e[12]=0,e[13]=0,e[14]=0,e[15]=1,this}makeRotationFromQuaternion(t){return this.compose(qh,t,Yh)}lookAt(t,e,n){let s=this.elements;return $e.subVectors(t,e),$e.lengthSq()===0&&($e.z=1),$e.normalize(),Yn.crossVectors(n,$e),Yn.lengthSq()===0&&(Math.abs(n.z)===1?$e.x+=1e-4:$e.z+=1e-4,$e.normalize(),Yn.crossVectors(n,$e)),Yn.normalize(),Js.crossVectors($e,Yn),s[0]=Yn.x,s[4]=Js.x,s[8]=$e.x,s[1]=Yn.y,s[5]=Js.y,s[9]=$e.y,s[2]=Yn.z,s[6]=Js.z,s[10]=$e.z,this}multiply(t){return this.multiplyMatrices(this,t)}premultiply(t){return this.multiplyMatrices(t,this)}multiplyMatrices(t,e){let n=t.elements,s=e.elements,r=this.elements,a=n[0],o=n[4],l=n[8],c=n[12],u=n[1],m=n[5],h=n[9],g=n[13],_=n[2],y=n[6],f=n[10],p=n[14],T=n[3],C=n[7],A=n[11],w=n[15],b=s[0],d=s[4],S=s[8],N=s[12],R=s[1],F=s[5],G=s[9],L=s[13],k=s[2],X=s[6],tt=s[10],V=s[14],et=s[3],Y=s[7],it=s[11],_t=s[15];return r[0]=a*b+o*R+l*k+c*et,r[4]=a*d+o*F+l*X+c*Y,r[8]=a*S+o*G+l*tt+c*it,r[12]=a*N+o*L+l*V+c*_t,r[1]=u*b+m*R+h*k+g*et,r[5]=u*d+m*F+h*X+g*Y,r[9]=u*S+m*G+h*tt+g*it,r[13]=u*N+m*L+h*V+g*_t,r[2]=_*b+y*R+f*k+p*et,r[6]=_*d+y*F+f*X+p*Y,r[10]=_*S+y*G+f*tt+p*it,r[14]=_*N+y*L+f*V+p*_t,r[3]=T*b+C*R+A*k+w*et,r[7]=T*d+C*F+A*X+w*Y,r[11]=T*S+C*G+A*tt+w*it,r[15]=T*N+C*L+A*V+w*_t,this}multiplyScalar(t){let e=this.elements;return e[0]*=t,e[4]*=t,e[8]*=t,e[12]*=t,e[1]*=t,e[5]*=t,e[9]*=t,e[13]*=t,e[2]*=t,e[6]*=t,e[10]*=t,e[14]*=t,e[3]*=t,e[7]*=t,e[11]*=t,e[15]*=t,this}determinant(){let t=this.elements,e=t[0],n=t[4],s=t[8],r=t[12],a=t[1],o=t[5],l=t[9],c=t[13],u=t[2],m=t[6],h=t[10],g=t[14],_=t[3],y=t[7],f=t[11],p=t[15],T=l*g-c*h,C=o*g-c*m,A=o*h-l*m,w=a*g-c*u,b=a*h-l*u,d=a*m-o*u;return e*(y*T-f*C+p*A)-n*(_*T-f*w+p*b)+s*(_*C-y*w+p*d)-r*(_*A-y*b+f*d)}determinantAffine(){let t=this.elements,e=t[0],n=t[4],s=t[8],r=t[1],a=t[5],o=t[9],l=t[2],c=t[6],u=t[10];return e*(a*u-o*c)-n*(r*u-o*l)+s*(r*c-a*l)}transpose(){let t=this.elements,e;return e=t[1],t[1]=t[4],t[4]=e,e=t[2],t[2]=t[8],t[8]=e,e=t[6],t[6]=t[9],t[9]=e,e=t[3],t[3]=t[12],t[12]=e,e=t[7],t[7]=t[13],t[13]=e,e=t[11],t[11]=t[14],t[14]=e,this}setPosition(t,e,n){let s=this.elements;return t.isVector3?(s[12]=t.x,s[13]=t.y,s[14]=t.z):(s[12]=t,s[13]=e,s[14]=n),this}invert(){let t=this.elements,e=t[0],n=t[1],s=t[2],r=t[3],a=t[4],o=t[5],l=t[6],c=t[7],u=t[8],m=t[9],h=t[10],g=t[11],_=t[12],y=t[13],f=t[14],p=t[15],T=e*o-n*a,C=e*l-s*a,A=e*c-r*a,w=n*l-s*o,b=n*c-r*o,d=s*c-r*l,S=u*y-m*_,N=u*f-h*_,R=u*p-g*_,F=m*f-h*y,G=m*p-g*y,L=h*p-g*f,k=T*L-C*G+A*F+w*R-b*N+d*S;if(k===0)return this.set(0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0);let X=1/k;return t[0]=(o*L-l*G+c*F)*X,t[1]=(s*G-n*L-r*F)*X,t[2]=(y*d-f*b+p*w)*X,t[3]=(h*b-m*d-g*w)*X,t[4]=(l*R-a*L-c*N)*X,t[5]=(e*L-s*R+r*N)*X,t[6]=(f*A-_*d-p*C)*X,t[7]=(u*d-h*A+g*C)*X,t[8]=(a*G-o*R+c*S)*X,t[9]=(n*R-e*G-r*S)*X,t[10]=(_*b-y*A+p*T)*X,t[11]=(m*A-u*b-g*T)*X,t[12]=(o*N-a*F-l*S)*X,t[13]=(e*F-n*N+s*S)*X,t[14]=(y*C-_*w-f*T)*X,t[15]=(u*w-m*C+h*T)*X,this}scale(t){let e=this.elements,n=t.x,s=t.y,r=t.z;return e[0]*=n,e[4]*=s,e[8]*=r,e[1]*=n,e[5]*=s,e[9]*=r,e[2]*=n,e[6]*=s,e[10]*=r,e[3]*=n,e[7]*=s,e[11]*=r,this}getMaxScaleOnAxis(){let t=this.elements,e=t[0]*t[0]+t[1]*t[1]+t[2]*t[2],n=t[4]*t[4]+t[5]*t[5]+t[6]*t[6],s=t[8]*t[8]+t[9]*t[9]+t[10]*t[10];return Math.sqrt(Math.max(e,n,s))}makeTranslation(t,e,n){return t.isVector3?this.set(1,0,0,t.x,0,1,0,t.y,0,0,1,t.z,0,0,0,1):this.set(1,0,0,t,0,1,0,e,0,0,1,n,0,0,0,1),this}makeRotationX(t){let e=Math.cos(t),n=Math.sin(t);return this.set(1,0,0,0,0,e,-n,0,0,n,e,0,0,0,0,1),this}makeRotationY(t){let e=Math.cos(t),n=Math.sin(t);return this.set(e,0,n,0,0,1,0,0,-n,0,e,0,0,0,0,1),this}makeRotationZ(t){let e=Math.cos(t),n=Math.sin(t);return this.set(e,-n,0,0,n,e,0,0,0,0,1,0,0,0,0,1),this}makeRotationAxis(t,e){let n=Math.cos(e),s=Math.sin(e),r=1-n,a=t.x,o=t.y,l=t.z,c=r*a,u=r*o;return this.set(c*a+n,c*o-s*l,c*l+s*o,0,c*o+s*l,u*o+n,u*l-s*a,0,c*l-s*o,u*l+s*a,r*l*l+n,0,0,0,0,1),this}makeScale(t,e,n){return this.set(t,0,0,0,0,e,0,0,0,0,n,0,0,0,0,1),this}makeShear(t,e,n,s,r,a){return this.set(1,n,r,0,t,1,a,0,e,s,1,0,0,0,0,1),this}compose(t,e,n){let s=this.elements,r=e._x,a=e._y,o=e._z,l=e._w,c=r+r,u=a+a,m=o+o,h=r*c,g=r*u,_=r*m,y=a*u,f=a*m,p=o*m,T=l*c,C=l*u,A=l*m,w=n.x,b=n.y,d=n.z;return s[0]=(1-(y+p))*w,s[1]=(g+A)*w,s[2]=(_-C)*w,s[3]=0,s[4]=(g-A)*b,s[5]=(1-(h+p))*b,s[6]=(f+T)*b,s[7]=0,s[8]=(_+C)*d,s[9]=(f-T)*d,s[10]=(1-(h+y))*d,s[11]=0,s[12]=t.x,s[13]=t.y,s[14]=t.z,s[15]=1,this}decompose(t,e,n){let s=this.elements;t.x=s[12],t.y=s[13],t.z=s[14];let r=this.determinantAffine();if(r===0)return n.set(1,1,1),e.identity(),this;let a=Ci.set(s[0],s[1],s[2]).length(),o=Ci.set(s[4],s[5],s[6]).length(),l=Ci.set(s[8],s[9],s[10]).length();r<0&&(a=-a),dn.copy(this);let c=1/a,u=1/o,m=1/l;return dn.elements[0]*=c,dn.elements[1]*=c,dn.elements[2]*=c,dn.elements[4]*=u,dn.elements[5]*=u,dn.elements[6]*=u,dn.elements[8]*=m,dn.elements[9]*=m,dn.elements[10]*=m,e.setFromRotationMatrix(dn),n.x=a,n.y=o,n.z=l,this}makePerspective(t,e,n,s,r,a,o=ln,l=!1){let c=this.elements,u=2*r/(e-t),m=2*r/(n-s),h=(e+t)/(e-t),g=(n+s)/(n-s),_,y;if(l)_=r/(a-r),y=a*r/(a-r);else if(o===ln)_=-(a+r)/(a-r),y=-2*a*r/(a-r);else if(o===fs)_=-a/(a-r),y=-a*r/(a-r);else throw new Error("THREE.Matrix4.makePerspective(): Invalid coordinate system: "+o);return c[0]=u,c[4]=0,c[8]=h,c[12]=0,c[1]=0,c[5]=m,c[9]=g,c[13]=0,c[2]=0,c[6]=0,c[10]=_,c[14]=y,c[3]=0,c[7]=0,c[11]=-1,c[15]=0,this}makeOrthographic(t,e,n,s,r,a,o=ln,l=!1){let c=this.elements,u=2/(e-t),m=2/(n-s),h=-(e+t)/(e-t),g=-(n+s)/(n-s),_,y;if(l)_=1/(a-r),y=a/(a-r);else if(o===ln)_=-2/(a-r),y=-(a+r)/(a-r);else if(o===fs)_=-1/(a-r),y=-r/(a-r);else throw new Error("THREE.Matrix4.makeOrthographic(): Invalid coordinate system: "+o);return c[0]=u,c[4]=0,c[8]=0,c[12]=h,c[1]=0,c[5]=m,c[9]=0,c[13]=g,c[2]=0,c[6]=0,c[10]=_,c[14]=y,c[3]=0,c[7]=0,c[11]=0,c[15]=1,this}equals(t){let e=this.elements,n=t.elements;for(let s=0;s<16;s++)if(e[s]!==n[s])return!1;return!0}fromArray(t,e=0){for(let n=0;n<16;n++)this.elements[n]=t[n+e];return this}toArray(t=[],e=0){let n=this.elements;return t[e]=n[0],t[e+1]=n[1],t[e+2]=n[2],t[e+3]=n[3],t[e+4]=n[4],t[e+5]=n[5],t[e+6]=n[6],t[e+7]=n[7],t[e+8]=n[8],t[e+9]=n[9],t[e+10]=n[10],t[e+11]=n[11],t[e+12]=n[12],t[e+13]=n[13],t[e+14]=n[14],t[e+15]=n[15],t}};ua.prototype.isMatrix4=!0;var ce=ua,Ci=new U,dn=new ce,qh=new U(0,0,0),Yh=new U(1,1,1),Yn=new U,Js=new U,$e=new U,Hl=new ce,Wl=new Qe,Kn=class i{constructor(t=0,e=0,n=0,s=i.DEFAULT_ORDER){this.isEuler=!0,this._x=t,this._y=e,this._z=n,this._order=s}get x(){return this._x}set x(t){this._x=t,this._onChangeCallback()}get y(){return this._y}set y(t){this._y=t,this._onChangeCallback()}get z(){return this._z}set z(t){this._z=t,this._onChangeCallback()}get order(){return this._order}set order(t){this._order=t,this._onChangeCallback()}set(t,e,n,s=this._order){return this._x=t,this._y=e,this._z=n,this._order=s,this._onChangeCallback(),this}clone(){return new this.constructor(this._x,this._y,this._z,this._order)}copy(t){return this._x=t._x,this._y=t._y,this._z=t._z,this._order=t._order,this._onChangeCallback(),this}setFromRotationMatrix(t,e=this._order,n=!0){let s=t.elements,r=s[0],a=s[4],o=s[8],l=s[1],c=s[5],u=s[9],m=s[2],h=s[6],g=s[10];switch(e){case"XYZ":this._y=Math.asin(Yt(o,-1,1)),Math.abs(o)<.9999999?(this._x=Math.atan2(-u,g),this._z=Math.atan2(-a,r)):(this._x=Math.atan2(h,c),this._z=0);break;case"YXZ":this._x=Math.asin(-Yt(u,-1,1)),Math.abs(u)<.9999999?(this._y=Math.atan2(o,g),this._z=Math.atan2(l,c)):(this._y=Math.atan2(-m,r),this._z=0);break;case"ZXY":this._x=Math.asin(Yt(h,-1,1)),Math.abs(h)<.9999999?(this._y=Math.atan2(-m,g),this._z=Math.atan2(-a,c)):(this._y=0,this._z=Math.atan2(l,r));break;case"ZYX":this._y=Math.asin(-Yt(m,-1,1)),Math.abs(m)<.9999999?(this._x=Math.atan2(h,g),this._z=Math.atan2(l,r)):(this._x=0,this._z=Math.atan2(-a,c));break;case"YZX":this._z=Math.asin(Yt(l,-1,1)),Math.abs(l)<.9999999?(this._x=Math.atan2(-u,c),this._y=Math.atan2(-m,r)):(this._x=0,this._y=Math.atan2(o,g));break;case"XZY":this._z=Math.asin(-Yt(a,-1,1)),Math.abs(a)<.9999999?(this._x=Math.atan2(h,c),this._y=Math.atan2(o,r)):(this._x=Math.atan2(-u,g),this._y=0);break;default:Dt("Euler: .setFromRotationMatrix() encountered an unknown order: "+e)}return this._order=e,n===!0&&this._onChangeCallback(),this}setFromQuaternion(t,e,n){return Hl.makeRotationFromQuaternion(t),this.setFromRotationMatrix(Hl,e,n)}setFromVector3(t,e=this._order){return this.set(t.x,t.y,t.z,e)}reorder(t){return Wl.setFromEuler(this),this.setFromQuaternion(Wl,t)}equals(t){return t._x===this._x&&t._y===this._y&&t._z===this._z&&t._order===this._order}fromArray(t){return this._x=t[0],this._y=t[1],this._z=t[2],t[3]!==void 0&&(this._order=t[3]),this._onChangeCallback(),this}toArray(t=[],e=0){return t[e]=this._x,t[e+1]=this._y,t[e+2]=this._z,t[e+3]=this._order,t}_onChange(t){return this._onChangeCallback=t,this}_onChangeCallback(){}*[Symbol.iterator](){yield this._x,yield this._y,yield this._z,yield this._order}};Kn.DEFAULT_ORDER="XYZ";var gs=class{constructor(){this.mask=1}set(t){this.mask=(1<<t|0)>>>0}enable(t){this.mask|=1<<t|0}enableAll(){this.mask=-1}toggle(t){this.mask^=1<<t|0}disable(t){this.mask&=~(1<<t|0)}disableAll(){this.mask=0}test(t){return(this.mask&t.mask)!==0}isEnabled(t){return(this.mask&(1<<t|0))!==0}},Zh=0,Xl=new U,Ii=new Qe,Dn=new ce,$s=new U,rs=new U,Jh=new U,$h=new Qe,ql=new U(1,0,0),Yl=new U(0,1,0),Zl=new U(0,0,1),Jl={type:"added"},Kh={type:"removed"},Pi={type:"childadded",child:null},po={type:"childremoved",child:null},mo=!0,go=!0,cn=class i extends Rn{constructor(){super(),this.isObject3D=!0,Object.defineProperty(this,"id",{value:Zh++}),this.uuid=Os(),this.name="",this.type="Object3D",this.parent=null,this.children=[],this.up=i.DEFAULT_UP.clone();let t=new U,e=new Kn,n=new Qe,s=new U(1,1,1);function r(){n.setFromEuler(e,!1)}function a(){e.setFromQuaternion(n,void 0,!1)}e._onChange(r),n._onChange(a),Object.defineProperties(this,{position:{configurable:!0,enumerable:!0,value:t},rotation:{configurable:!0,enumerable:!0,value:e},quaternion:{configurable:!0,enumerable:!0,value:n},scale:{configurable:!0,enumerable:!0,value:s},modelViewMatrix:{value:new ce},normalMatrix:{value:new Bt}}),this.matrix=new ce,this.matrixWorld=new ce,this.matrixAutoUpdate=mo,this.matrixWorldAutoUpdate=go,this.matrixWorldNeedsUpdate=!1,this.layers=new gs,this.visible=!0,this.castShadow=!1,this.receiveShadow=!1,this.frustumCulled=!0,this.renderOrder=0,this.animations=[],this.customDepthMaterial=void 0,this.customDistanceMaterial=void 0,this.static=!1,this.userData={},this.pivot=null}onBeforeShadow(){}onAfterShadow(){}onBeforeRender(){}onAfterRender(){}applyMatrix4(t){this.matrixAutoUpdate&&this.updateMatrix(),this.matrix.premultiply(t),this.matrix.decompose(this.position,this.quaternion,this.scale),this.pivot!==null&&this.position.copy(this.pivot).applyMatrix4(this.matrix).sub(this.pivot)}applyQuaternion(t){return this.quaternion.premultiply(t),this}setRotationFromAxisAngle(t,e){this.quaternion.setFromAxisAngle(t,e)}setRotationFromEuler(t){this.quaternion.setFromEuler(t,!0)}setRotationFromMatrix(t){this.quaternion.setFromRotationMatrix(t)}setRotationFromQuaternion(t){this.quaternion.copy(t)}rotateOnAxis(t,e){return Ii.setFromAxisAngle(t,e),this.quaternion.multiply(Ii),this}rotateOnWorldAxis(t,e){return Ii.setFromAxisAngle(t,e),this.quaternion.premultiply(Ii),this}rotateX(t){return this.rotateOnAxis(ql,t)}rotateY(t){return this.rotateOnAxis(Yl,t)}rotateZ(t){return this.rotateOnAxis(Zl,t)}translateOnAxis(t,e){return Xl.copy(t).applyQuaternion(this.quaternion),this.position.add(Xl.multiplyScalar(e)),this}translateX(t){return this.translateOnAxis(ql,t)}translateY(t){return this.translateOnAxis(Yl,t)}translateZ(t){return this.translateOnAxis(Zl,t)}localToWorld(t){return this.updateWorldMatrix(!0,!1),t.applyMatrix4(this.matrixWorld)}worldToLocal(t){return this.updateWorldMatrix(!0,!1),t.applyMatrix4(Dn.copy(this.matrixWorld).invert())}lookAt(t,e,n){t.isVector3?$s.copy(t):$s.set(t,e,n);let s=this.parent;this.updateWorldMatrix(!0,!1),rs.setFromMatrixPosition(this.matrixWorld),this.isCamera||this.isLight?Dn.lookAt(rs,$s,this.up):Dn.lookAt($s,rs,this.up),this.quaternion.setFromRotationMatrix(Dn),s&&(Dn.extractRotation(s.matrixWorld),Ii.setFromRotationMatrix(Dn),this.quaternion.premultiply(Ii.invert()))}add(t){if(arguments.length>1){for(let e=0;e<arguments.length;e++)this.add(arguments[e]);return this}return t===this?(Nt("Object3D.add: object can't be added as a child of itself.",t),this):(t&&t.isObject3D?(t.removeFromParent(),t.parent=this,this.children.push(t),t.dispatchEvent(Jl),Pi.child=t,this.dispatchEvent(Pi),Pi.child=null):Nt("Object3D.add: object not an instance of THREE.Object3D.",t),this)}remove(t){if(arguments.length>1){for(let n=0;n<arguments.length;n++)this.remove(arguments[n]);return this}let e=this.children.indexOf(t);return e!==-1&&(t.parent=null,this.children.splice(e,1),t.dispatchEvent(Kh),po.child=t,this.dispatchEvent(po),po.child=null),this}removeFromParent(){let t=this.parent;return t!==null&&t.remove(this),this}clear(){return this.remove(...this.children)}attach(t){return this.updateWorldMatrix(!0,!1),Dn.copy(this.matrixWorld).invert(),t.parent!==null&&(t.parent.updateWorldMatrix(!0,!1),Dn.multiply(t.parent.matrixWorld)),t.applyMatrix4(Dn),t.removeFromParent(),t.parent=this,this.children.push(t),t.updateWorldMatrix(!1,!0),t.dispatchEvent(Jl),Pi.child=t,this.dispatchEvent(Pi),Pi.child=null,this}getObjectById(t){return this.getObjectByProperty("id",t)}getObjectByName(t){return this.getObjectByProperty("name",t)}getObjectByProperty(t,e){if(this[t]===e)return this;for(let n=0,s=this.children.length;n<s;n++){let a=this.children[n].getObjectByProperty(t,e);if(a!==void 0)return a}}getObjectsByProperty(t,e,n=[]){this[t]===e&&n.push(this);let s=this.children;for(let r=0,a=s.length;r<a;r++)s[r].getObjectsByProperty(t,e,n);return n}getWorldPosition(t){return this.updateWorldMatrix(!0,!1),t.setFromMatrixPosition(this.matrixWorld)}getWorldQuaternion(t){return this.updateWorldMatrix(!0,!1),this.matrixWorld.decompose(rs,t,Jh),t}getWorldScale(t){return this.updateWorldMatrix(!0,!1),this.matrixWorld.decompose(rs,$h,t),t}getWorldDirection(t){this.updateWorldMatrix(!0,!1);let e=this.matrixWorld.elements;return t.set(e[8],e[9],e[10]).normalize()}raycast(){}intersectsFrustum(){return!0}traverse(t){t(this);let e=this.children;for(let n=0,s=e.length;n<s;n++)e[n].traverse(t)}traverseVisible(t){if(this.visible===!1)return;t(this);let e=this.children;for(let n=0,s=e.length;n<s;n++)e[n].traverseVisible(t)}traverseAncestors(t){let e=this.parent;e!==null&&(t(e),e.traverseAncestors(t))}updateMatrix(){this.matrix.compose(this.position,this.quaternion,this.scale);let t=this.pivot;if(t!==null){let e=t.x,n=t.y,s=t.z,r=this.matrix.elements;r[12]+=e-r[0]*e-r[4]*n-r[8]*s,r[13]+=n-r[1]*e-r[5]*n-r[9]*s,r[14]+=s-r[2]*e-r[6]*n-r[10]*s}this.matrixWorldNeedsUpdate=!0}updateMatrixWorld(t){this.matrixAutoUpdate&&this.updateMatrix(),(this.matrixWorldNeedsUpdate||t)&&(this.matrixWorldAutoUpdate===!0&&(this.parent===null?this.matrixWorld.copy(this.matrix):this.matrixWorld.multiplyMatrices(this.parent.matrixWorld,this.matrix)),this.matrixWorldNeedsUpdate=!1,t=!0);let e=this.children;for(let n=0,s=e.length;n<s;n++)e[n].updateMatrixWorld(t)}updateWorldMatrix(t,e,n=!1){let s=this.parent;if(t===!0&&s!==null&&s.updateWorldMatrix(!0,!1)===!0&&(n=!0),this.matrixAutoUpdate&&this.updateMatrix(),(this.matrixWorldNeedsUpdate||n)&&(this.matrixWorldAutoUpdate===!0&&(this.parent===null?this.matrixWorld.copy(this.matrix):this.matrixWorld.multiplyMatrices(this.parent.matrixWorld,this.matrix)),this.matrixWorldNeedsUpdate=!1,n=!0),e===!0){let r=this.children;for(let a=0,o=r.length;a<o;a++)r[a].updateWorldMatrix(!1,!0,n)}return n}toJSON(t){let e=t===void 0||typeof t=="string",n={};e&&(t={geometries:{},materials:{},textures:{},images:{},shapes:{},skeletons:{},animations:{},nodes:{}},n.metadata={version:4.7,type:"Object",generator:"Object3D.toJSON"});let s={};s.uuid=this.uuid,s.type=this.type,s.name=this.name,s.castShadow=this.castShadow,s.receiveShadow=this.receiveShadow,s.visible=this.visible,s.frustumCulled=this.frustumCulled,s.renderOrder=this.renderOrder,s.static=this.static,s.matrixAutoUpdate=this.matrixAutoUpdate,s.matrixWorldAutoUpdate=this.matrixWorldAutoUpdate,Object.keys(this.userData).length>0&&(s.userData=this.userData),s.layers=this.layers.mask,s.matrix=this.matrix.toArray(),s.up=this.up.toArray(),this.pivot!==null&&(s.pivot=this.pivot.toArray()),this.morphTargetDictionary!==void 0&&(s.morphTargetDictionary=Object.assign({},this.morphTargetDictionary)),this.morphTargetInfluences!==void 0&&(s.morphTargetInfluences=this.morphTargetInfluences.slice()),this.isMesh&&(s.count=this.count),this.isInstancedMesh&&(s.type="InstancedMesh",s.instanceMatrix=this.instanceMatrix.toJSON(),this.instanceColor!==null&&(s.instanceColor=this.instanceColor.toJSON()),this.morphTexture!==null&&(s.morphTexture=this.morphTexture.toJSON(t))),this.isBatchedMesh&&(s.type="BatchedMesh",s.perObjectFrustumCulled=this.perObjectFrustumCulled,s.sortObjects=this.sortObjects,s.drawRanges=this._drawRanges,s.reservedRanges=this._reservedRanges,s.geometryInfo=this._geometryInfo.map(o=>({...o,boundingBox:o.boundingBox?o.boundingBox.toJSON():void 0,boundingSphere:o.boundingSphere?o.boundingSphere.toJSON():void 0})),s.instanceInfo=this._instanceInfo.map(o=>({...o})),s.availableInstanceIds=this._availableInstanceIds.slice(),s.availableGeometryIds=this._availableGeometryIds.slice(),s.nextIndexStart=this._nextIndexStart,s.nextVertexStart=this._nextVertexStart,s.geometryCount=this._geometryCount,s.maxInstanceCount=this._maxInstanceCount,s.maxVertexCount=this._maxVertexCount,s.maxIndexCount=this._maxIndexCount,s.geometryInitialized=this._geometryInitialized,s.matricesTexture=this._matricesTexture.toJSON(t),s.indirectTexture=this._indirectTexture.toJSON(t),this._colorsTexture!==null&&(s.colorsTexture=this._colorsTexture.toJSON(t)),this.boundingSphere!==null&&(s.boundingSphere=this.boundingSphere.toJSON()),this.boundingBox!==null&&(s.boundingBox=this.boundingBox.toJSON()));function r(o,l){return o[l.uuid]===void 0&&(o[l.uuid]=l.toJSON(t)),l.uuid}if(this.isScene)this.background&&(this.background.isColor?s.background=this.background.toJSON():this.background.isTexture&&(s.background=this.background.toJSON(t).uuid)),this.environment&&this.environment.isTexture&&this.environment.isRenderTargetTexture!==!0&&(s.environment=this.environment.toJSON(t).uuid);else if(this.isMesh||this.isLine||this.isPoints){s.geometry=r(t.geometries,this.geometry);let o=this.geometry.parameters;if(o!==void 0&&o.shapes!==void 0){let l=o.shapes;if(Array.isArray(l))for(let c=0,u=l.length;c<u;c++){let m=l[c];r(t.shapes,m)}else r(t.shapes,l)}}if(this.isSkinnedMesh&&(s.bindMode=this.bindMode,s.bindMatrix=this.bindMatrix.toArray(),this.skeleton!==void 0&&(r(t.skeletons,this.skeleton),s.skeleton=this.skeleton.uuid)),this.material!==void 0)if(Array.isArray(this.material)){let o=[];for(let l=0,c=this.material.length;l<c;l++)o.push(r(t.materials,this.material[l]));s.material=o}else s.material=r(t.materials,this.material);if(this.children.length>0){s.children=[];for(let o=0;o<this.children.length;o++)s.children.push(this.children[o].toJSON(t).object)}if(this.animations.length>0){s.animations=[];for(let o=0;o<this.animations.length;o++){let l=this.animations[o];s.animations.push(r(t.animations,l))}}if(e){let o=a(t.geometries),l=a(t.materials),c=a(t.textures),u=a(t.images),m=a(t.shapes),h=a(t.skeletons),g=a(t.animations),_=a(t.nodes);o.length>0&&(n.geometries=o),l.length>0&&(n.materials=l),c.length>0&&(n.textures=c),u.length>0&&(n.images=u),m.length>0&&(n.shapes=m),h.length>0&&(n.skeletons=h),g.length>0&&(n.animations=g),_.length>0&&(n.nodes=_)}return n.object=s,n;function a(o){let l=[];for(let c in o){let u=o[c];delete u.metadata,l.push(u)}return l}}clone(t){return new this.constructor().copy(this,t)}copy(t,e=!0){if(this.name=t.name,this.up.copy(t.up),this.position.copy(t.position),this.rotation.order=t.rotation.order,this.quaternion.copy(t.quaternion),this.scale.copy(t.scale),this.pivot=t.pivot!==null?t.pivot.clone():null,this.matrix.copy(t.matrix),this.matrixWorld.copy(t.matrixWorld),this.matrixAutoUpdate=t.matrixAutoUpdate,this.matrixWorldAutoUpdate=t.matrixWorldAutoUpdate,this.matrixWorldNeedsUpdate=t.matrixWorldNeedsUpdate,this.layers.mask=t.layers.mask,this.visible=t.visible,this.castShadow=t.castShadow,this.receiveShadow=t.receiveShadow,this.frustumCulled=t.frustumCulled,this.renderOrder=t.renderOrder,this.static=t.static,this.animations=t.animations.slice(),this.userData=JSON.parse(JSON.stringify(t.userData)),e===!0)for(let n=0;n<t.children.length;n++){let s=t.children[n];this.add(s.clone())}return this}dispose(){this.dispatchEvent({type:"dispose"})}static get DEFAULT_MATRIX_AUTO_UPDATE(){return En('Object3D: "DEFAULT_MATRIX_AUTO_UPDATE" has been deprecated. Set "matrixAutoUpdate" per object instead.'),mo}static set DEFAULT_MATRIX_AUTO_UPDATE(t){En('Object3D: "DEFAULT_MATRIX_AUTO_UPDATE" has been deprecated. Set "matrixAutoUpdate" per object instead.'),mo=t}static get DEFAULT_MATRIX_WORLD_AUTO_UPDATE(){return En('Object3D: "DEFAULT_MATRIX_WORLD_AUTO_UPDATE" has been deprecated. Set "matrixWorldAutoUpdate" per object instead.'),go}static set DEFAULT_MATRIX_WORLD_AUTO_UPDATE(t){En('Object3D: "DEFAULT_MATRIX_WORLD_AUTO_UPDATE" has been deprecated. Set "matrixWorldAutoUpdate" per object instead.'),go=t}};cn.DEFAULT_UP=new U(0,1,0);var Bn=class extends cn{constructor(){super(),this.isGroup=!0,this.type="Group"}},Qh={type:"move"},Xi=class{constructor(){this._targetRay=null,this._grip=null,this._hand=null}getHandSpace(){return this._hand===null&&(this._hand=new Bn,this._hand.matrixAutoUpdate=!1,this._hand.visible=!1,this._hand.joints={},this._hand.inputState={pinching:!1}),this._hand}getTargetRaySpace(){return this._targetRay===null&&(this._targetRay=new Bn,this._targetRay.matrixAutoUpdate=!1,this._targetRay.visible=!1,this._targetRay.hasLinearVelocity=!1,this._targetRay.linearVelocity=new U,this._targetRay.hasAngularVelocity=!1,this._targetRay.angularVelocity=new U),this._targetRay}getGripSpace(){return this._grip===null&&(this._grip=new Bn,this._grip.matrixAutoUpdate=!1,this._grip.visible=!1,this._grip.hasLinearVelocity=!1,this._grip.linearVelocity=new U,this._grip.hasAngularVelocity=!1,this._grip.angularVelocity=new U,this._grip.eventsEnabled=!1),this._grip}dispatchEvent(t){return this._targetRay!==null&&this._targetRay.dispatchEvent(t),this._grip!==null&&this._grip.dispatchEvent(t),this._hand!==null&&this._hand.dispatchEvent(t),this}connect(t){if(t&&t.hand){let e=this._hand;if(e)for(let n of t.hand.values())this._getHandJoint(e,n)}return this.dispatchEvent({type:"connected",data:t}),this}disconnect(t){return this.dispatchEvent({type:"disconnected",data:t}),this._targetRay!==null&&(this._targetRay.visible=!1),this._grip!==null&&(this._grip.visible=!1),this._hand!==null&&(this._hand.visible=!1),this}update(t,e,n){let s=null,r=null,a=null,o=this._targetRay,l=this._grip,c=this._hand;if(t&&e.session.visibilityState!=="visible-blurred"){if(c&&t.hand){a=!0;for(let y of t.hand.values()){let f=e.getJointPose(y,n),p=this._getHandJoint(c,y);f!==null&&(p.matrix.fromArray(f.transform.matrix),p.matrix.decompose(p.position,p.quaternion,p.scale),p.matrixWorldNeedsUpdate=!0,p.jointRadius=f.radius),p.visible=f!==null}let u=c.joints["index-finger-tip"],m=c.joints["thumb-tip"],h=u.position.distanceTo(m.position),g=.02,_=.005;c.inputState.pinching&&h>g+_?(c.inputState.pinching=!1,this.dispatchEvent({type:"pinchend",handedness:t.handedness,target:this})):!c.inputState.pinching&&h<=g-_&&(c.inputState.pinching=!0,this.dispatchEvent({type:"pinchstart",handedness:t.handedness,target:this}))}else l!==null&&t.gripSpace&&(r=e.getPose(t.gripSpace,n),r!==null&&(l.matrix.fromArray(r.transform.matrix),l.matrix.decompose(l.position,l.quaternion,l.scale),l.matrixWorldNeedsUpdate=!0,r.linearVelocity?(l.hasLinearVelocity=!0,l.linearVelocity.copy(r.linearVelocity)):l.hasLinearVelocity=!1,r.angularVelocity?(l.hasAngularVelocity=!0,l.angularVelocity.copy(r.angularVelocity)):l.hasAngularVelocity=!1,l.eventsEnabled&&l.dispatchEvent({type:"gripUpdated",data:t,target:this})));o!==null&&(s=e.getPose(t.targetRaySpace,n),s===null&&r!==null&&(s=r),s!==null&&(o.matrix.fromArray(s.transform.matrix),o.matrix.decompose(o.position,o.quaternion,o.scale),o.matrixWorldNeedsUpdate=!0,s.linearVelocity?(o.hasLinearVelocity=!0,o.linearVelocity.copy(s.linearVelocity)):o.hasLinearVelocity=!1,s.angularVelocity?(o.hasAngularVelocity=!0,o.angularVelocity.copy(s.angularVelocity)):o.hasAngularVelocity=!1,this.dispatchEvent(Qh)))}return o!==null&&(o.visible=s!==null),l!==null&&(l.visible=r!==null),c!==null&&(c.visible=a!==null),this}_getHandJoint(t,e){if(t.joints[e.jointName]===void 0){let n=new Bn;n.matrixAutoUpdate=!1,n.visible=!1,t.joints[e.jointName]=n,t.add(n)}return t.joints[e.jointName]}},Qc={aliceblue:15792383,antiquewhite:16444375,aqua:65535,aquamarine:8388564,azure:15794175,beige:16119260,bisque:16770244,black:0,blanchedalmond:16772045,blue:255,blueviolet:9055202,brown:10824234,burlywood:14596231,cadetblue:6266528,chartreuse:8388352,chocolate:13789470,coral:16744272,cornflowerblue:6591981,cornsilk:16775388,crimson:14423100,cyan:65535,darkblue:139,darkcyan:35723,darkgoldenrod:12092939,darkgray:11119017,darkgreen:25600,darkgrey:11119017,darkkhaki:12433259,darkmagenta:9109643,darkolivegreen:5597999,darkorange:16747520,darkorchid:10040012,darkred:9109504,darksalmon:15308410,darkseagreen:9419919,darkslateblue:4734347,darkslategray:3100495,darkslategrey:3100495,darkturquoise:52945,darkviolet:9699539,deeppink:16716947,deepskyblue:49151,dimgray:6908265,dimgrey:6908265,dodgerblue:2003199,firebrick:11674146,floralwhite:16775920,forestgreen:2263842,fuchsia:16711935,gainsboro:14474460,ghostwhite:16316671,gold:16766720,goldenrod:14329120,gray:8421504,green:32768,greenyellow:11403055,grey:8421504,honeydew:15794160,hotpink:16738740,indianred:13458524,indigo:4915330,ivory:16777200,khaki:15787660,lavender:15132410,lavenderblush:16773365,lawngreen:8190976,lemonchiffon:16775885,lightblue:11393254,lightcoral:15761536,lightcyan:14745599,lightgoldenrodyellow:16448210,lightgray:13882323,lightgreen:9498256,lightgrey:13882323,lightpink:16758465,lightsalmon:16752762,lightseagreen:2142890,lightskyblue:8900346,lightslategray:7833753,lightslategrey:7833753,lightsteelblue:11584734,lightyellow:16777184,lime:65280,limegreen:3329330,linen:16445670,magenta:16711935,maroon:8388608,mediumaquamarine:6737322,mediumblue:205,mediumorchid:12211667,mediumpurple:9662683,mediumseagreen:3978097,mediumslateblue:8087790,mediumspringgreen:64154,mediumturquoise:4772300,mediumvioletred:13047173,midnightblue:1644912,mintcream:16121850,mistyrose:16770273,moccasin:16770229,navajowhite:16768685,navy:128,oldlace:16643558,olive:8421376,olivedrab:7048739,orange:16753920,orangered:16729344,orchid:14315734,palegoldenrod:15657130,palegreen:10025880,paleturquoise:11529966,palevioletred:14381203,papayawhip:16773077,peachpuff:16767673,peru:13468991,pink:16761035,plum:14524637,powderblue:11591910,purple:8388736,rebeccapurple:6697881,red:16711680,rosybrown:12357519,royalblue:4286945,saddlebrown:9127187,salmon:16416882,sandybrown:16032864,seagreen:3050327,seashell:16774638,sienna:10506797,silver:12632256,skyblue:8900331,slateblue:6970061,slategray:7372944,slategrey:7372944,snow:16775930,springgreen:65407,steelblue:4620980,tan:13808780,teal:32896,thistle:14204888,tomato:16737095,turquoise:4251856,violet:15631086,wheat:16113331,white:16777215,whitesmoke:16119285,yellow:16776960,yellowgreen:10145074},fn={h:0,s:0,l:0},di={h:0,s:0,l:0};function _o(i,t,e){return e<0&&(e+=1),e>1&&(e-=1),e<1/6?i+(t-i)*6*e:e<1/2?t:e<2/3?i+(t-i)*6*(2/3-e):i}var Jt=class{constructor(t,e,n){return this.isColor=!0,this.r=1,this.g=1,this.b=1,this.set(t,e,n)}set(t,e,n){if(e===void 0&&n===void 0){let s=t;s&&s.isColor?this.copy(s):typeof s=="number"?this.setHex(s):typeof s=="string"&&this.setStyle(s)}else this.setRGB(t,e,n);return this}setScalar(t){return this.r=t,this.g=t,this.b=t,this}setHex(t,e=Be){return t=Math.floor(t),this.r=(t>>16&255)/255,this.g=(t>>8&255)/255,this.b=(t&255)/255,qt.colorSpaceToWorking(this,e),this}setRGB(t,e,n,s=qt.workingColorSpace){return this.r=t,this.g=e,this.b=n,qt.colorSpaceToWorking(this,s),this}setHSL(t,e,n,s=qt.workingColorSpace){if(t=kh(t,1),e=Yt(e,0,1),n=Yt(n,0,1),e===0)this.r=this.g=this.b=n;else{let r=n<=.5?n*(1+e):n+e-n*e,a=2*n-r;this.r=_o(a,r,t+1/3),this.g=_o(a,r,t),this.b=_o(a,r,t-1/3)}return qt.colorSpaceToWorking(this,s),this}setStyle(t,e=Be){function n(r){r!==void 0&&parseFloat(r)<1&&Dt("Color: Alpha component of "+t+" will be ignored.")}let s;if(s=/^(\w+)\(([^\)]*)\)/.exec(t)){let r,a=s[1],o=s[2];switch(a){case"rgb":case"rgba":if(r=/^\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(o))return n(r[4]),this.setRGB(Math.min(255,parseInt(r[1],10))/255,Math.min(255,parseInt(r[2],10))/255,Math.min(255,parseInt(r[3],10))/255,e);if(r=/^\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(o))return n(r[4]),this.setRGB(Math.min(100,parseFloat(r[1]))/100,Math.min(100,parseFloat(r[2]))/100,Math.min(100,parseFloat(r[3]))/100,e);break;case"hsl":case"hsla":if(r=/^\s*([+-]?(?:\d+(?:\.\d+)?|\.\d+))\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*,\s*(\d+(?:\.\d+)?|\.\d+)\%\s*(?:,\s*(\d+(?:\.\d+)?|\.\d+)\s*)?$/.exec(o))return n(r[4]),this.setHSL(parseFloat(r[1])/360,parseFloat(r[2])/100,parseFloat(r[3])/100,e);break;default:Dt("Color: Unknown color model "+t)}}else if(s=/^\#([A-Fa-f\d]+)$/.exec(t)){let r=s[1],a=r.length;if(a===3)return this.setRGB(parseInt(r.charAt(0),16)/15,parseInt(r.charAt(1),16)/15,parseInt(r.charAt(2),16)/15,e);if(a===6)return this.setHex(parseInt(r,16),e);Dt("Color: Invalid hex color "+t)}else if(t&&t.length>0)return this.setColorName(t,e);return this}setColorName(t,e=Be){let n=Qc[t.toLowerCase()];return n!==void 0?this.setHex(n,e):Dt("Color: Unknown color "+t),this}clone(){return new this.constructor(this.r,this.g,this.b)}copy(t){return this.r=t.r,this.g=t.g,this.b=t.b,this}copySRGBToLinear(t){return this.r=zn(t.r),this.g=zn(t.g),this.b=zn(t.b),this}copyLinearToSRGB(t){return this.r=Vi(t.r),this.g=Vi(t.g),this.b=Vi(t.b),this}convertSRGBToLinear(){return this.copySRGBToLinear(this),this}convertLinearToSRGB(){return this.copyLinearToSRGB(this),this}getHex(t=Be){return qt.workingToColorSpace(Oe.copy(this),t),Math.round(Yt(Oe.r*255,0,255))*65536+Math.round(Yt(Oe.g*255,0,255))*256+Math.round(Yt(Oe.b*255,0,255))}getHexString(t=Be){return("000000"+this.getHex(t).toString(16)).slice(-6)}getHSL(t,e=qt.workingColorSpace){qt.workingToColorSpace(Oe.copy(this),e);let n=Oe.r,s=Oe.g,r=Oe.b,a=Math.max(n,s,r),o=Math.min(n,s,r),l,c,u=(o+a)/2;if(o===a)l=0,c=0;else{let m=a-o;switch(c=u<=.5?m/(a+o):m/(2-a-o),a){case n:l=(s-r)/m+(s<r?6:0);break;case s:l=(r-n)/m+2;break;case r:l=(n-s)/m+4;break}l/=6}return t.h=l,t.s=c,t.l=u,t}getRGB(t,e=qt.workingColorSpace){return qt.workingToColorSpace(Oe.copy(this),e),t.r=Oe.r,t.g=Oe.g,t.b=Oe.b,t}getStyle(t=Be){qt.workingToColorSpace(Oe.copy(this),t);let e=Oe.r,n=Oe.g,s=Oe.b;return t!==Be?`color(${t} ${e.toFixed(3)} ${n.toFixed(3)} ${s.toFixed(3)})`:`rgb(${Math.round(e*255)},${Math.round(n*255)},${Math.round(s*255)})`}offsetHSL(t,e,n){return this.getHSL(fn),this.setHSL(fn.h+t,fn.s+e,fn.l+n)}add(t){return this.r+=t.r,this.g+=t.g,this.b+=t.b,this}addColors(t,e){return this.r=t.r+e.r,this.g=t.g+e.g,this.b=t.b+e.b,this}addScalar(t){return this.r+=t,this.g+=t,this.b+=t,this}sub(t){return this.r=Math.max(0,this.r-t.r),this.g=Math.max(0,this.g-t.g),this.b=Math.max(0,this.b-t.b),this}multiply(t){return this.r*=t.r,this.g*=t.g,this.b*=t.b,this}multiplyScalar(t){return this.r*=t,this.g*=t,this.b*=t,this}lerp(t,e){return this.r+=(t.r-this.r)*e,this.g+=(t.g-this.g)*e,this.b+=(t.b-this.b)*e,this}lerpColors(t,e,n){return this.r=t.r+(e.r-t.r)*n,this.g=t.g+(e.g-t.g)*n,this.b=t.b+(e.b-t.b)*n,this}lerpHSL(t,e){this.getHSL(fn),t.getHSL(di),fn.s===0&&(fn.h=di.h),di.s===0&&(di.h=fn.h);let n=lo(fn.h,di.h,e),s=lo(fn.s,di.s,e),r=lo(fn.l,di.l,e);return this.setHSL(n,s,r),this}setFromVector3(t){return this.r=t.x,this.g=t.y,this.b=t.z,this}applyMatrix3(t){let e=this.r,n=this.g,s=this.b,r=t.elements;return this.r=r[0]*e+r[3]*n+r[6]*s,this.g=r[1]*e+r[4]*n+r[7]*s,this.b=r[2]*e+r[5]*n+r[8]*s,this}equals(t){return t.r===this.r&&t.g===this.g&&t.b===this.b}fromArray(t,e=0){return this.r=t[e],this.g=t[e+1],this.b=t[e+2],this}toArray(t=[],e=0){return t[e]=this.r,t[e+1]=this.g,t[e+2]=this.b,t}fromBufferAttribute(t,e){return this.r=t.getX(e),this.g=t.getY(e),this.b=t.getZ(e),this}toJSON(){return this.getHex()}*[Symbol.iterator](){yield this.r,yield this.g,yield this.b}},Oe=new Jt;Jt.NAMES=Qc;var _s=class extends cn{constructor(){super(),this.isScene=!0,this.type="Scene",this.background=null,this.environment=null,this.fog=null,this.backgroundBlurriness=0,this.backgroundIntensity=1,this.backgroundRotation=new Kn,this.environmentIntensity=1,this.environmentRotation=new Kn,this.overrideMaterial=null,typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}copy(t,e){return super.copy(t,e),this.background=t.background!==null?t.background.clone():null,this.environment=t.environment!==null?t.environment.clone():null,this.fog=t.fog!==null?t.fog.clone():null,this.backgroundBlurriness=t.backgroundBlurriness,this.backgroundIntensity=t.backgroundIntensity,this.backgroundRotation.copy(t.backgroundRotation),this.environmentIntensity=t.environmentIntensity,this.environmentRotation.copy(t.environmentRotation),this.overrideMaterial=t.overrideMaterial!==null?t.overrideMaterial.clone():null,this.matrixAutoUpdate=t.matrixAutoUpdate,this}toJSON(t){let e=super.toJSON(t);return this.fog!==null&&(e.object.fog=this.fog.toJSON()),e.object.backgroundBlurriness=this.backgroundBlurriness,e.object.backgroundIntensity=this.backgroundIntensity,e.object.backgroundRotation=this.backgroundRotation.toArray(),e.object.environmentIntensity=this.environmentIntensity,e.object.environmentRotation=this.environmentRotation.toArray(),e}},pn=new U,Nn=new U,xo=new U,Un=new U,Li=new U,Di=new U,$l=new U,vo=new U,yo=new U,Mo=new U,So=new pe,bo=new pe,To=new pe,qi=class i{constructor(t=new U,e=new U,n=new U){this.a=t,this.b=e,this.c=n}static getNormal(t,e,n,s){s.subVectors(n,e),pn.subVectors(t,e),s.cross(pn);let r=s.lengthSq();return r>0?s.multiplyScalar(1/Math.sqrt(r)):s.set(0,0,0)}static getBarycoord(t,e,n,s,r){pn.subVectors(s,e),Nn.subVectors(n,e),xo.subVectors(t,e);let a=pn.dot(pn),o=pn.dot(Nn),l=pn.dot(xo),c=Nn.dot(Nn),u=Nn.dot(xo),m=a*c-o*o;if(m===0)return r.set(0,0,0),null;let h=1/m,g=(c*l-o*u)*h,_=(a*u-o*l)*h;return r.set(1-g-_,_,g)}static containsPoint(t,e,n,s){return this.getBarycoord(t,e,n,s,Un)===null?!1:Un.x>=0&&Un.y>=0&&Un.x+Un.y<=1}static getInterpolation(t,e,n,s,r,a,o,l){return this.getBarycoord(t,e,n,s,Un)===null?(l.x=0,l.y=0,"z"in l&&(l.z=0),"w"in l&&(l.w=0),null):(l.setScalar(0),l.addScaledVector(r,Un.x),l.addScaledVector(a,Un.y),l.addScaledVector(o,Un.z),l)}static getInterpolatedAttribute(t,e,n,s,r,a){return So.setScalar(0),bo.setScalar(0),To.setScalar(0),So.fromBufferAttribute(t,e),bo.fromBufferAttribute(t,n),To.fromBufferAttribute(t,s),a.setScalar(0),a.addScaledVector(So,r.x),a.addScaledVector(bo,r.y),a.addScaledVector(To,r.z),a}static isFrontFacing(t,e,n,s){return pn.subVectors(n,e),Nn.subVectors(t,e),pn.cross(Nn).dot(s)<0}set(t,e,n){return this.a.copy(t),this.b.copy(e),this.c.copy(n),this}setFromPointsAndIndices(t,e,n,s){return this.a.copy(t[e]),this.b.copy(t[n]),this.c.copy(t[s]),this}setFromAttributeAndIndices(t,e,n,s){return this.a.fromBufferAttribute(t,e),this.b.fromBufferAttribute(t,n),this.c.fromBufferAttribute(t,s),this}clone(){return new this.constructor().copy(this)}copy(t){return this.a.copy(t.a),this.b.copy(t.b),this.c.copy(t.c),this}getArea(){return pn.subVectors(this.c,this.b),Nn.subVectors(this.a,this.b),pn.cross(Nn).length()*.5}getMidpoint(t){return t.addVectors(this.a,this.b).add(this.c).multiplyScalar(1/3)}getNormal(t){return i.getNormal(this.a,this.b,this.c,t)}getPlane(t){return t.setFromCoplanarPoints(this.a,this.b,this.c)}getBarycoord(t,e){return i.getBarycoord(t,this.a,this.b,this.c,e)}getInterpolation(t,e,n,s,r){return i.getInterpolation(t,this.a,this.b,this.c,e,n,s,r)}containsPoint(t){return i.containsPoint(t,this.a,this.b,this.c)}isFrontFacing(t){return i.isFrontFacing(this.a,this.b,this.c,t)}intersectsBox(t){return t.intersectsTriangle(this)}closestPointToPoint(t,e){let n=this.a,s=this.b,r=this.c,a,o;Li.subVectors(s,n),Di.subVectors(r,n),vo.subVectors(t,n);let l=Li.dot(vo),c=Di.dot(vo);if(l<=0&&c<=0)return e.copy(n);yo.subVectors(t,s);let u=Li.dot(yo),m=Di.dot(yo);if(u>=0&&m<=u)return e.copy(s);let h=l*m-u*c;if(h<=0&&l>=0&&u<=0&&l-u>0)return a=l/(l-u),e.copy(n).addScaledVector(Li,a);Mo.subVectors(t,r);let g=Li.dot(Mo),_=Di.dot(Mo);if(_>=0&&g<=_)return e.copy(r);let y=g*c-l*_;if(y<=0&&c>=0&&_<=0)return o=c/(c-_),e.copy(n).addScaledVector(Di,o);let f=u*_-g*m;if(f<=0&&m-u>=0&&g-_>=0)return $l.subVectors(r,s),o=(m-u)/(m-u+(g-_)),e.copy(s).addScaledVector($l,o);let p=1/(f+y+h);return a=y*p,o=h*p,e.copy(n).addScaledVector(Li,a).addScaledVector(Di,o)}equals(t){return t.a.equals(this.a)&&t.b.equals(this.b)&&t.c.equals(this.c)}},Qn=class{constructor(t=new U(1/0,1/0,1/0),e=new U(-1/0,-1/0,-1/0)){this.isBox3=!0,this.min=t,this.max=e}set(t,e){return this.min.copy(t),this.max.copy(e),this}setFromArray(t){this.makeEmpty();for(let e=0,n=t.length;e<n;e+=3)this.expandByPoint(mn.fromArray(t,e));return this}setFromBufferAttribute(t){this.makeEmpty();for(let e=0,n=t.count;e<n;e++)this.expandByPoint(mn.fromBufferAttribute(t,e));return this}setFromPoints(t){this.makeEmpty();for(let e=0,n=t.length;e<n;e++)this.expandByPoint(t[e]);return this}setFromCenterAndSize(t,e){let n=mn.copy(e).multiplyScalar(.5);return this.min.copy(t).sub(n),this.max.copy(t).add(n),this}setFromObject(t,e=!1){return this.makeEmpty(),this.expandByObject(t,e)}clone(){return new this.constructor().copy(this)}copy(t){return this.min.copy(t.min),this.max.copy(t.max),this}makeEmpty(){return this.min.x=this.min.y=this.min.z=1/0,this.max.x=this.max.y=this.max.z=-1/0,this}isEmpty(){return this.max.x<this.min.x||this.max.y<this.min.y||this.max.z<this.min.z}getCenter(t){return this.isEmpty()?t.set(0,0,0):t.addVectors(this.min,this.max).multiplyScalar(.5)}getSize(t){return this.isEmpty()?t.set(0,0,0):t.subVectors(this.max,this.min)}expandByPoint(t){return this.min.min(t),this.max.max(t),this}expandByVector(t){return this.min.sub(t),this.max.add(t),this}expandByScalar(t){return this.min.addScalar(-t),this.max.addScalar(t),this}expandByObject(t,e=!1){t.updateWorldMatrix(!1,!1);let n=t.geometry;if(n!==void 0){let r=n.getAttribute("position");if(e===!0&&r!==void 0&&t.isInstancedMesh!==!0&&t.isBatchedMesh!==!0)for(let a=0,o=r.count;a<o;a++)t.isMesh===!0?t.getVertexPosition(a,mn):mn.fromBufferAttribute(r,a),mn.applyMatrix4(t.matrixWorld),this.expandByPoint(mn);else t.boundingBox!==void 0?(t.boundingBox===null&&t.computeBoundingBox(),Ks.copy(t.boundingBox)):(n.boundingBox===null&&n.computeBoundingBox(),Ks.copy(n.boundingBox)),Ks.applyMatrix4(t.matrixWorld),this.union(Ks)}let s=t.children;for(let r=0,a=s.length;r<a;r++)this.expandByObject(s[r],e);return this}containsPoint(t){return t.x>=this.min.x&&t.x<=this.max.x&&t.y>=this.min.y&&t.y<=this.max.y&&t.z>=this.min.z&&t.z<=this.max.z}containsBox(t){return this.min.x<=t.min.x&&t.max.x<=this.max.x&&this.min.y<=t.min.y&&t.max.y<=this.max.y&&this.min.z<=t.min.z&&t.max.z<=this.max.z}getParameter(t,e){return e.set((t.x-this.min.x)/(this.max.x-this.min.x),(t.y-this.min.y)/(this.max.y-this.min.y),(t.z-this.min.z)/(this.max.z-this.min.z))}intersectsBox(t){return t.max.x>=this.min.x&&t.min.x<=this.max.x&&t.max.y>=this.min.y&&t.min.y<=this.max.y&&t.max.z>=this.min.z&&t.min.z<=this.max.z}intersectsSphere(t){return t.isEmpty()?!1:(this.clampPoint(t.center,mn),mn.distanceToSquared(t.center)<=t.radius*t.radius)}intersectsPlane(t){let e,n;return t.normal.x>0?(e=t.normal.x*this.min.x,n=t.normal.x*this.max.x):(e=t.normal.x*this.max.x,n=t.normal.x*this.min.x),t.normal.y>0?(e+=t.normal.y*this.min.y,n+=t.normal.y*this.max.y):(e+=t.normal.y*this.max.y,n+=t.normal.y*this.min.y),t.normal.z>0?(e+=t.normal.z*this.min.z,n+=t.normal.z*this.max.z):(e+=t.normal.z*this.max.z,n+=t.normal.z*this.min.z),e<=-t.constant&&n>=-t.constant}intersectsTriangle(t){if(this.isEmpty()||(this.getCenter(as),Qs.subVectors(this.max,as),Ni.subVectors(t.a,as),Ui.subVectors(t.b,as),Fi.subVectors(t.c,as),!Ao(jh,Ni,Ui,Fi,Qs)))return!1;Zn.subVectors(Ui,Ni),Jn.subVectors(Fi,Ui),fi.subVectors(Ni,Fi);let e=[0,-Zn.z,Zn.y,0,-Jn.z,Jn.y,0,-fi.z,fi.y,Zn.z,0,-Zn.x,Jn.z,0,-Jn.x,fi.z,0,-fi.x,-Zn.y,Zn.x,0,-Jn.y,Jn.x,0,-fi.y,fi.x,0];return Ao(e,Ni,Ui,Fi,Qs)?(js.crossVectors(Zn,Jn),e=[js.x,js.y,js.z],Ao(e,Ni,Ui,Fi,Qs)):!1}clampPoint(t,e){return e.copy(t).clamp(this.min,this.max)}distanceToPoint(t){return this.clampPoint(t,mn).distanceTo(t)}getBoundingSphere(t){return this.isEmpty()?t.makeEmpty():(this.getCenter(t.center),t.radius=this.getSize(mn).length()*.5),t}intersect(t){return this.min.max(t.min),this.max.min(t.max),this.isEmpty()&&this.makeEmpty(),this}union(t){return this.min.min(t.min),this.max.max(t.max),this}applyMatrix4(t){return this.isEmpty()?this:(Fn[0].set(this.min.x,this.min.y,this.min.z).applyMatrix4(t),Fn[1].set(this.min.x,this.min.y,this.max.z).applyMatrix4(t),Fn[2].set(this.min.x,this.max.y,this.min.z).applyMatrix4(t),Fn[3].set(this.min.x,this.max.y,this.max.z).applyMatrix4(t),Fn[4].set(this.max.x,this.min.y,this.min.z).applyMatrix4(t),Fn[5].set(this.max.x,this.min.y,this.max.z).applyMatrix4(t),Fn[6].set(this.max.x,this.max.y,this.min.z).applyMatrix4(t),Fn[7].set(this.max.x,this.max.y,this.max.z).applyMatrix4(t),this.setFromPoints(Fn),this)}translate(t){return this.min.add(t),this.max.add(t),this}equals(t){return t.min.equals(this.min)&&t.max.equals(this.max)}toJSON(){return{min:this.min.toArray(),max:this.max.toArray()}}fromJSON(t){return this.min.fromArray(t.min),this.max.fromArray(t.max),this}},Fn=[new U,new U,new U,new U,new U,new U,new U,new U],mn=new U,Ks=new Qn,Ni=new U,Ui=new U,Fi=new U,Zn=new U,Jn=new U,fi=new U,as=new U,Qs=new U,js=new U,pi=new U,jh=[1,0,0,0,1,0,0,0,1];function Ao(i,t,e,n,s){for(let r=0,a=i.length-3;r<=a;r+=3){pi.fromArray(i,r);let o=s.x*Math.abs(pi.x)+s.y*Math.abs(pi.y)+s.z*Math.abs(pi.z),l=t.dot(pi),c=e.dot(pi),u=n.dot(pi);if(Math.max(-Math.max(l,c,u),Math.min(l,c,u))>o)return!1}return!0}var Me=new U,tr=new Zt,tu=0,Pe=class extends Rn{constructor(t,e,n=!1){if(super(),Array.isArray(t))throw new TypeError("THREE.BufferAttribute: array should be a Typed Array.");this.isBufferAttribute=!0,Object.defineProperty(this,"id",{value:tu++}),this.name="",this.array=t,this.itemSize=e,this.count=t!==void 0?t.length/e:0,this.normalized=n,this.usage=Yc,this.updateRanges=[],this.gpuType=hn,this.version=0,this._normalizationScale=t!==void 0?ml(t):void 0}onUploadCallback(){}set needsUpdate(t){t===!0&&this.version++}setUsage(t){return this.usage=t,this}addUpdateRange(t,e){this.updateRanges.push({start:t,count:e})}clearUpdateRanges(){this.updateRanges.length=0}copy(t){return this.name=t.name,this.array=new t.array.constructor(t.array),this.itemSize=t.itemSize,this.count=t.count,this.normalized=t.normalized,this.usage=t.usage,this.gpuType=t.gpuType,this._normalizationScale=t._normalizationScale,this}copyAt(t,e,n){t*=this.itemSize,n*=e.itemSize;for(let s=0,r=this.itemSize;s<r;s++)this.array[t+s]=e.array[n+s];return this}copyArray(t){return this.array.set(t),this}applyMatrix3(t){if(this.itemSize===2)for(let e=0,n=this.count;e<n;e++)tr.fromBufferAttribute(this,e),tr.applyMatrix3(t),this.setXY(e,tr.x,tr.y);else if(this.itemSize===3)for(let e=0,n=this.count;e<n;e++)Me.fromBufferAttribute(this,e),Me.applyMatrix3(t),this.setXYZ(e,Me.x,Me.y,Me.z);return this}applyMatrix4(t){for(let e=0,n=this.count;e<n;e++)Me.fromBufferAttribute(this,e),Me.applyMatrix4(t),this.setXYZ(e,Me.x,Me.y,Me.z);return this}applyNormalMatrix(t){for(let e=0,n=this.count;e<n;e++)Me.fromBufferAttribute(this,e),Me.applyNormalMatrix(t),this.setXYZ(e,Me.x,Me.y,Me.z);return this}transformDirection(t){for(let e=0,n=this.count;e<n;e++)Me.fromBufferAttribute(this,e),Me.transformDirection(t),this.setXYZ(e,Me.x,Me.y,Me.z);return this}set(t,e=0){return this.array.set(t,e),this}getComponent(t,e){let n=this.array[t*this.itemSize+e];return this.normalized&&(n=this._denormalize(n)),n}setComponent(t,e,n){return this.normalized&&(n=this._normalize(n)),this.array[t*this.itemSize+e]=n,this}getX(t){let e=this.array[t*this.itemSize];return this.normalized&&(e=this._denormalize(e)),e}setX(t,e){return this.normalized&&(e=this._normalize(e)),this.array[t*this.itemSize]=e,this}getY(t){let e=this.array[t*this.itemSize+1];return this.normalized&&(e=this._denormalize(e)),e}setY(t,e){return this.normalized&&(e=this._normalize(e)),this.array[t*this.itemSize+1]=e,this}getZ(t){let e=this.array[t*this.itemSize+2];return this.normalized&&(e=this._denormalize(e)),e}setZ(t,e){return this.normalized&&(e=this._normalize(e)),this.array[t*this.itemSize+2]=e,this}getW(t){let e=this.array[t*this.itemSize+3];return this.normalized&&(e=this._denormalize(e)),e}setW(t,e){return this.normalized&&(e=this._normalize(e)),this.array[t*this.itemSize+3]=e,this}setXY(t,e,n){return t*=this.itemSize,this.normalized&&(e=this._normalize(e),n=this._normalize(n)),this.array[t+0]=e,this.array[t+1]=n,this}setXYZ(t,e,n,s){return t*=this.itemSize,this.normalized&&(e=this._normalize(e),n=this._normalize(n),s=this._normalize(s)),this.array[t+0]=e,this.array[t+1]=n,this.array[t+2]=s,this}setXYZW(t,e,n,s,r){return t*=this.itemSize,this.normalized&&(e=this._normalize(e),n=this._normalize(n),s=this._normalize(s),r=this._normalize(r)),this.array[t+0]=e,this.array[t+1]=n,this.array[t+2]=s,this.array[t+3]=r,this}onUpload(t){return this.onUploadCallback=t,this}clone(){return new this.constructor(this.array,this.itemSize).copy(this)}toJSON(){let t={itemSize:this.itemSize,type:this.array.constructor.name,array:Array.from(this.array),normalized:this.normalized};return t.name=this.name,t.usage=this.usage,t.gpuType=this.gpuType,t}dispose(){this.dispatchEvent({type:"dispose"})}_denormalize(t){let e=this._normalizationScale;return e!==void 0?Math.max(t/e,-1):Vh(t,this.array)}_normalize(t){let e=this._normalizationScale;return e!==void 0?Math.round(t*e):Gh(t,this.array)}};var xs=class extends Pe{constructor(t,e,n){super(new Uint16Array(t),e,n)}};var vs=class extends Pe{constructor(t,e,n){super(new Uint32Array(t),e,n)}};var We=class extends Pe{constructor(t,e,n){super(new Float32Array(t),e,n)}},eu=new Qn,os=new U,Eo=new U,jn=class{constructor(t=new U,e=-1){this.isSphere=!0,this.center=t,this.radius=e}set(t,e){return this.center.copy(t),this.radius=e,this}setFromPoints(t,e){let n=this.center;e!==void 0?n.copy(e):eu.setFromPoints(t).getCenter(n);let s=0;for(let r=0,a=t.length;r<a;r++)s=Math.max(s,n.distanceToSquared(t[r]));return this.radius=Math.sqrt(s),this}copy(t){return this.center.copy(t.center),this.radius=t.radius,this}isEmpty(){return this.radius<0}makeEmpty(){return this.center.set(0,0,0),this.radius=-1,this}containsPoint(t){return this.radius>=0&&t.distanceToSquared(this.center)<=this.radius*this.radius}distanceToPoint(t){return t.distanceTo(this.center)-this.radius}intersectsSphere(t){if(this.isEmpty()||t.isEmpty())return!1;let e=this.radius+t.radius;return t.center.distanceToSquared(this.center)<=e*e}intersectsBox(t){return t.intersectsSphere(this)}intersectsPlane(t){return Math.abs(t.distanceToPoint(this.center))<=this.radius}clampPoint(t,e){let n=this.center.distanceToSquared(t);return e.copy(t),n>this.radius*this.radius&&(e.sub(this.center).normalize(),e.multiplyScalar(this.radius).add(this.center)),e}getBoundingBox(t){return this.isEmpty()?(t.makeEmpty(),t):(t.set(this.center,this.center),t.expandByScalar(this.radius),t)}applyMatrix4(t){return this.center.applyMatrix4(t),this.radius=this.radius*t.getMaxScaleOnAxis(),this}translate(t){return this.center.add(t),this}expandByPoint(t){if(this.isEmpty())return this.center.copy(t),this.radius=0,this;os.subVectors(t,this.center);let e=os.lengthSq();if(e>this.radius*this.radius){let n=Math.sqrt(e),s=(n-this.radius)*.5;this.center.addScaledVector(os,s/n),this.radius+=s}return this}union(t){return t.isEmpty()?this:this.isEmpty()?(this.copy(t),this):(this.center.equals(t.center)===!0?this.radius=Math.max(this.radius,t.radius):(Eo.subVectors(t.center,this.center).setLength(t.radius),this.expandByPoint(os.copy(t.center).add(Eo)),this.expandByPoint(os.copy(t.center).sub(Eo))),this)}equals(t){return t.center.equals(this.center)&&t.radius===this.radius}clone(){return new this.constructor().copy(this)}toJSON(){return{radius:this.radius,center:this.center.toArray()}}fromJSON(t){return this.radius=t.radius,this.center.fromArray(t.center),this}},nu=0,on=new ce,wo=new cn,Oi=new U,Ke=new Qn,ls=new Qn,bn=new U,er=new U,nr=new U,Ye=class i extends Rn{constructor(){super(),this.isBufferGeometry=!0,Object.defineProperty(this,"id",{value:nu++}),this.uuid=Os(),this.name="",this.type="BufferGeometry",this.index=null,this.indirect=null,this.indirectOffset=0,this.attributes={},this.morphAttributes={},this.morphTargetsRelative=!1,this.groups=[],this.boundingBox=null,this.boundingSphere=null,this.drawRange={start:0,count:1/0},this.userData={},this._transformed=!1}getIndex(){return this.index}setIndex(t){return Array.isArray(t)?this.index=new(Oh(t)?vs:xs)(t,1):this.index=t,this}setIndirect(t,e=0){return this.indirect=t,this.indirectOffset=e,this}getIndirect(){return this.indirect}getAttribute(t){return this.attributes[t]}setAttribute(t,e){return this.attributes[t]=e,this}deleteAttribute(t){return delete this.attributes[t],this}hasAttribute(t){return this.attributes[t]!==void 0}addGroup(t,e,n=0){this.groups.push({start:t,count:e,materialIndex:n})}clearGroups(){this.groups=[]}setDrawRange(t,e){this.drawRange.start=t,this.drawRange.count=e}applyMatrix4(t){let e=this.attributes.position;e!==void 0&&(e.applyMatrix4(t),e.needsUpdate=!0);let n=this.attributes.normal;if(n!==void 0){let r=new Bt().getNormalMatrix(t);n.applyNormalMatrix(r),n.needsUpdate=!0}let s=this.attributes.tangent;return s!==void 0&&(s.transformDirection(t),s.needsUpdate=!0),this.boundingBox!==null&&this.computeBoundingBox(),this.boundingSphere!==null&&this.computeBoundingSphere(),this._transformed=!0,this}applyQuaternion(t){return on.makeRotationFromQuaternion(t),this.applyMatrix4(on),this}rotateX(t){return on.makeRotationX(t),this.applyMatrix4(on),this}rotateY(t){return on.makeRotationY(t),this.applyMatrix4(on),this}rotateZ(t){return on.makeRotationZ(t),this.applyMatrix4(on),this}translate(t,e,n){return on.makeTranslation(t,e,n),this.applyMatrix4(on),this}scale(t,e,n){return on.makeScale(t,e,n),this.applyMatrix4(on),this}lookAt(t){return wo.lookAt(t),wo.updateMatrix(),this.applyMatrix4(wo.matrix),this}center(){return this.computeBoundingBox(),this.boundingBox.getCenter(Oi).negate(),this.translate(Oi.x,Oi.y,Oi.z),this}setFromPoints(t){let e=this.getAttribute("position");if(e===void 0){let n=[];for(let s=0,r=t.length;s<r;s++){let a=t[s];n.push(a.x,a.y,a.z||0)}this.setAttribute("position",new We(n,3))}else{let n=Math.min(t.length,e.count);for(let s=0;s<n;s++){let r=t[s];e.setXYZ(s,r.x,r.y,r.z||0)}t.length>e.count&&Dt("BufferGeometry: Buffer size too small for points data. Use .dispose() and create a new geometry."),e.needsUpdate=!0}return this}computeBoundingBox(){this.boundingBox===null&&(this.boundingBox=new Qn);let t=this.attributes.position,e=this.morphAttributes.position;if(t&&t.isGLBufferAttribute){Nt("BufferGeometry.computeBoundingBox(): GLBufferAttribute requires a manual bounding box.",this),this.boundingBox.set(new U(-1/0,-1/0,-1/0),new U(1/0,1/0,1/0));return}if(t!==void 0){if(this.boundingBox.setFromBufferAttribute(t),e)for(let n=0,s=e.length;n<s;n++){let r=e[n];Ke.setFromBufferAttribute(r),this.morphTargetsRelative?(er.addVectors(this.boundingBox.min,Ke.min),nr.addVectors(this.boundingBox.max,Ke.max),this.boundingBox.expandByPoint(er),this.boundingBox.expandByPoint(nr)):(this.boundingBox.expandByPoint(Ke.min),this.boundingBox.expandByPoint(Ke.max))}}else this.boundingBox.makeEmpty();(isNaN(this.boundingBox.min.x)||isNaN(this.boundingBox.min.y)||isNaN(this.boundingBox.min.z))&&Nt('BufferGeometry.computeBoundingBox(): Computed min/max have NaN values. The "position" attribute is likely to have NaN values.',this)}computeBoundingSphere(){this.boundingSphere===null&&(this.boundingSphere=new jn);let t=this.attributes.position,e=this.morphAttributes.position;if(t&&t.isGLBufferAttribute){Nt("BufferGeometry.computeBoundingSphere(): GLBufferAttribute requires a manual bounding sphere.",this),this.boundingSphere.set(new U,1/0);return}if(t){let n=this.boundingSphere.center;if(Ke.setFromBufferAttribute(t),e)for(let r=0,a=e.length;r<a;r++){let o=e[r];ls.setFromBufferAttribute(o),this.morphTargetsRelative?(er.addVectors(Ke.min,ls.min),nr.addVectors(Ke.max,ls.max),Ke.expandByPoint(er),Ke.expandByPoint(nr)):(Ke.expandByPoint(ls.min),Ke.expandByPoint(ls.max))}Ke.getCenter(n);let s=0;for(let r=0,a=t.count;r<a;r++)bn.fromBufferAttribute(t,r),s=Math.max(s,n.distanceToSquared(bn));if(e)for(let r=0,a=e.length;r<a;r++){let o=e[r],l=this.morphTargetsRelative;for(let c=0,u=o.count;c<u;c++)bn.fromBufferAttribute(o,c),l&&(Oi.fromBufferAttribute(t,c),bn.add(Oi)),s=Math.max(s,n.distanceToSquared(bn))}this.boundingSphere.radius=Math.sqrt(s),isNaN(this.boundingSphere.radius)&&Nt('BufferGeometry.computeBoundingSphere(): Computed radius is NaN. The "position" attribute is likely to have NaN values.',this)}}computeTangents(){let t=this.index,e=this.attributes;if(t===null||e.position===void 0||e.normal===void 0||e.uv===void 0){Nt("BufferGeometry: .computeTangents() failed. Missing required attributes (index, position, normal or uv)");return}let n=e.position,s=e.normal,r=e.uv,a=this.getAttribute("tangent");(a===void 0||a.count!==n.count)&&(a=new Pe(new Float32Array(4*n.count),4),this.setAttribute("tangent",a));let o=[],l=[],c=new Uint8Array(n.count);for(let N=0;N<n.count;N++)o[N]=new U,l[N]=new U;let u=new U,m=new U,h=new U,g=new Zt,_=new Zt,y=new Zt,f=new U,p=new U;function T(N,R,F){c[N]=c[R]=c[F]=1,u.fromBufferAttribute(n,N),m.fromBufferAttribute(n,R),h.fromBufferAttribute(n,F),g.fromBufferAttribute(r,N),_.fromBufferAttribute(r,R),y.fromBufferAttribute(r,F),m.sub(u),h.sub(u),_.sub(g),y.sub(g);let G=1/(_.x*y.y-y.x*_.y);isFinite(G)&&(f.copy(m).multiplyScalar(y.y).addScaledVector(h,-_.y).multiplyScalar(G),p.copy(h).multiplyScalar(_.x).addScaledVector(m,-y.x).multiplyScalar(G),o[N].add(f),o[R].add(f),o[F].add(f),l[N].add(p),l[R].add(p),l[F].add(p))}let C=this.groups;C.length===0&&(C=[{start:0,count:t.count}]);for(let N=0,R=C.length;N<R;++N){let F=C[N],G=F.start,L=F.count;for(let k=G,X=Math.min(t.count,G+L);k<X;k+=3)T(t.getX(k+0),t.getX(k+1),t.getX(k+2))}let A=new U,w=new U,b=new U,d=new U;function S(N){b.fromBufferAttribute(s,N),d.copy(b);let R=o[N];A.copy(R),A.sub(b.multiplyScalar(b.dot(R))).normalize(),A.lengthSq()===0&&(Math.abs(d.x)<.9?A.set(1,0,0):A.set(0,1,0),A.crossVectors(d,A).normalize()),w.crossVectors(d,R);let G=w.dot(l[N])<0?-1:1;a.setXYZW(N,A.x,A.y,A.z,G)}for(let N=0,R=n.count;N<R;++N)c[N]&&S(N);this._transformed=!0}computeVertexNormals(){let t=this.index,e=this.getAttribute("position");if(e!==void 0){let n=this.getAttribute("normal");if(n===void 0||n.count!==e.count)n=new Pe(new Float32Array(e.count*3),3),this.setAttribute("normal",n);else for(let h=0,g=n.count;h<g;h++)n.setXYZ(h,0,0,0);let s=new U,r=new U,a=new U,o=new U,l=new U,c=new U,u=new U,m=new U;if(t)for(let h=0,g=t.count;h<g;h+=3){let _=t.getX(h+0),y=t.getX(h+1),f=t.getX(h+2);s.fromBufferAttribute(e,_),r.fromBufferAttribute(e,y),a.fromBufferAttribute(e,f),u.subVectors(a,r),m.subVectors(s,r),u.cross(m),o.fromBufferAttribute(n,_),l.fromBufferAttribute(n,y),c.fromBufferAttribute(n,f),o.add(u),l.add(u),c.add(u),n.setXYZ(_,o.x,o.y,o.z),n.setXYZ(y,l.x,l.y,l.z),n.setXYZ(f,c.x,c.y,c.z)}else for(let h=0,g=e.count;h<g;h+=3)s.fromBufferAttribute(e,h+0),r.fromBufferAttribute(e,h+1),a.fromBufferAttribute(e,h+2),u.subVectors(a,r),m.subVectors(s,r),u.cross(m),n.setXYZ(h+0,u.x,u.y,u.z),n.setXYZ(h+1,u.x,u.y,u.z),n.setXYZ(h+2,u.x,u.y,u.z);this.normalizeNormals(),n.needsUpdate=!0}}normalizeNormals(){let t=this.attributes.normal;for(let e=0,n=t.count;e<n;e++)bn.fromBufferAttribute(t,e),bn.normalize(),t.setXYZ(e,bn.x,bn.y,bn.z)}toNonIndexed(){function t(o,l){let c=o.array,u=o.itemSize,m=o.normalized,h=new c.constructor(l.length*u),g=0,_=0;for(let y=0,f=l.length;y<f;y++){o.isInterleavedBufferAttribute?g=l[y]*o.data.stride+o.offset:g=l[y]*u;for(let p=0;p<u;p++)h[_++]=c[g++]}return new Pe(h,u,m)}if(this.index===null)return Dt("BufferGeometry.toNonIndexed(): BufferGeometry is already non-indexed."),this;let e=new i,n=this.index.array,s=this.attributes;for(let o in s){let l=s[o],c=t(l,n);e.setAttribute(o,c)}let r=this.morphAttributes;for(let o in r){let l=[],c=r[o];for(let u=0,m=c.length;u<m;u++){let h=c[u],g=t(h,n);l.push(g)}e.morphAttributes[o]=l}e.morphTargetsRelative=this.morphTargetsRelative;let a=this.groups;for(let o=0,l=a.length;o<l;o++){let c=a[o];e.addGroup(c.start,c.count,c.materialIndex)}return e}toJSON(){let t={metadata:{version:4.7,type:"BufferGeometry",generator:"BufferGeometry.toJSON"}};if(t.uuid=this.uuid,t.type=this.parameters!==void 0&&this._transformed===!0?"BufferGeometry":this.type,t.name=this.name,Object.keys(this.userData).length>0&&(t.userData=this.userData),this.parameters!==void 0&&this._transformed!==!0){let l=this.parameters;for(let c in l)l[c]!==void 0&&(t[c]=l[c]);return t}t.data={attributes:{}};let e=this.index;e!==null&&(t.data.index={type:e.array.constructor.name,array:Array.prototype.slice.call(e.array)});let n=this.attributes;for(let l in n){let c=n[l];t.data.attributes[l]=c.toJSON(t.data)}let s={},r=!1;for(let l in this.morphAttributes){let c=this.morphAttributes[l],u=[];for(let m=0,h=c.length;m<h;m++){let g=c[m];u.push(g.toJSON(t.data))}u.length>0&&(s[l]=u,r=!0)}r&&(t.data.morphAttributes=s,t.data.morphTargetsRelative=this.morphTargetsRelative);let a=this.groups;a.length>0&&(t.data.groups=JSON.parse(JSON.stringify(a)));let o=this.boundingSphere;return o!==null&&(t.data.boundingSphere=o.toJSON()),t}clone(){return new this.constructor().copy(this)}copy(t){this.index=null,this.attributes={},this.morphAttributes={},this.groups=[],this.boundingBox=null,this.boundingSphere=null;let e={};this.name=t.name;let n=t.index;n!==null&&this.setIndex(n.clone());let s=t.attributes;for(let c in s){let u=s[c];this.setAttribute(c,u.clone(e))}let r=t.morphAttributes;for(let c in r){let u=[],m=r[c];for(let h=0,g=m.length;h<g;h++)u.push(m[h].clone(e));this.morphAttributes[c]=u}this.morphTargetsRelative=t.morphTargetsRelative;let a=t.groups;for(let c=0,u=a.length;c<u;c++){let m=a[c];this.addGroup(m.start,m.count,m.materialIndex)}let o=t.boundingBox;o!==null&&(this.boundingBox=o.clone());let l=t.boundingSphere;return l!==null&&(this.boundingSphere=l.clone()),this.drawRange.start=t.drawRange.start,this.drawRange.count=t.drawRange.count,this.userData=t.userData,this._transformed=t._transformed,this}dispose(){this.dispatchEvent({type:"dispose"})}};var Ro=new U,iu=new U,su=new Bt,gn=class{constructor(t=new U(1,0,0),e=0){this.isPlane=!0,this.normal=t,this.constant=e}set(t,e){return this.normal.copy(t),this.constant=e,this}setComponents(t,e,n,s){return this.normal.set(t,e,n),this.constant=s,this}setFromNormalAndCoplanarPoint(t,e){return this.normal.copy(t),this.constant=-e.dot(this.normal),this}setFromCoplanarPoints(t,e,n){let s=Ro.subVectors(n,e).cross(iu.subVectors(t,e)).normalize();return this.setFromNormalAndCoplanarPoint(s,t),this}copy(t){return this.normal.copy(t.normal),this.constant=t.constant,this}normalize(){let t=1/this.normal.length();return this.normal.multiplyScalar(t),this.constant*=t,this}negate(){return this.constant*=-1,this.normal.negate(),this}distanceToPoint(t){return this.normal.dot(t)+this.constant}distanceToSphere(t){return this.distanceToPoint(t.center)-t.radius}projectPoint(t,e){return e.copy(t).addScaledVector(this.normal,-this.distanceToPoint(t))}intersectLine(t,e,n=!0){let s=t.delta(Ro),r=this.normal.dot(s);if(r===0)return this.distanceToPoint(t.start)===0?e.copy(t.start):null;let a=-(t.start.dot(this.normal)+this.constant)/r;return n===!0&&(a<0||a>1)?null:e.copy(t.start).addScaledVector(s,a)}intersectsLine(t){let e=this.distanceToPoint(t.start),n=this.distanceToPoint(t.end);return e<0&&n>0||n<0&&e>0}intersectsBox(t){return t.intersectsPlane(this)}intersectsSphere(t){return t.intersectsPlane(this)}coplanarPoint(t){return t.copy(this.normal).multiplyScalar(-this.constant)}applyMatrix4(t,e){let n=e||su.getNormalMatrix(t),s=this.coplanarPoint(Ro).applyMatrix4(t),r=this.normal.applyMatrix3(n).normalize();return this.constant=-s.dot(r),this}translate(t){return this.constant-=t.dot(this.normal),this}equals(t){return t.normal.equals(this.normal)&&t.constant===this.constant}clone(){return new this.constructor().copy(this)}toJSON(){return{normal:this.normal.toArray(),constant:this.constant}}fromJSON(t){return this.normal.fromArray(t.normal),this.constant=t.constant,this}},ru=0,kn=class extends Rn{constructor(){super(),this.isMaterial=!0,Object.defineProperty(this,"id",{value:ru++}),this.uuid=Os(),this.name="",this.type="Material",this.blending=ji,this.side=si,this.vertexColors=!1,this.opacity=1,this.transparent=!1,this.alphaHash=!1,this.blendSrc=Wo,this.blendDst=Xo,this.blendEquation=yi,this.blendSrcAlpha=null,this.blendDstAlpha=null,this.blendEquationAlpha=null,this.blendColor=new Jt(0,0,0),this.blendAlpha=0,this.depthFunc=Gi,this.depthTest=!0,this.depthWrite=!0,this.stencilWriteMask=255,this.stencilFunc=Vc,this.stencilRef=0,this.stencilFuncMask=255,this.stencilFail=Rr,this.stencilZFail=Rr,this.stencilZPass=Rr,this.stencilWrite=!1,this.clippingPlanes=null,this.clipIntersection=!1,this.clipShadows=!1,this.shadowSide=null,this.colorWrite=!0,this.precision=null,this.polygonOffset=!1,this.polygonOffsetFactor=0,this.polygonOffsetUnits=0,this.dithering=!1,this.alphaToCoverage=!1,this.premultipliedAlpha=!1,this.forceSinglePass=!1,this.allowOverride=!0,this.visible=!0,this.toneMapped=!0,this.userData={},this.version=0,this._alphaTest=0}get alphaTest(){return this._alphaTest}set alphaTest(t){this._alphaTest>0!=t>0&&this.version++,this._alphaTest=t}onBeforeRender(){}onBeforeCompile(){}customProgramCacheKey(){return this.onBeforeCompile.toString()}setValues(t){if(t!==void 0)for(let e in t){let n=t[e];if(n===void 0){Dt(`Material: parameter '${e}' has value of undefined.`);continue}let s=this[e];if(s===void 0){Dt(`Material: '${e}' is not a property of THREE.${this.type}.`);continue}s&&s.isColor?s.set(n):s&&s.isVector2&&n&&n.isVector2||s&&s.isEuler&&n&&n.isEuler||s&&s.isVector3&&n&&n.isVector3?s.copy(n):this[e]=n}}toJSON(t){let e=t===void 0||typeof t=="string";e&&(t={textures:{},images:{}});let n={metadata:{version:4.7,type:"Material",generator:"Material.toJSON"}};n.uuid=this.uuid,n.type=this.type,n.blending=this.blending,n.side=this.side,n.shadowSide=this.shadowSide,n.vertexColors=this.vertexColors,n.opacity=this.opacity,n.transparent=this.transparent,n.blendSrc=this.blendSrc,n.blendDst=this.blendDst,n.blendEquation=this.blendEquation,n.blendSrcAlpha=this.blendSrcAlpha,n.blendDstAlpha=this.blendDstAlpha,n.blendEquationAlpha=this.blendEquationAlpha,n.blendColor=this.blendColor.getHex(),n.blendAlpha=this.blendAlpha,n.depthFunc=this.depthFunc,n.depthTest=this.depthTest,n.depthWrite=this.depthWrite,n.colorWrite=this.colorWrite,n.clipIntersection=this.clipIntersection,n.clipShadows=this.clipShadows,n.stencilWriteMask=this.stencilWriteMask,n.stencilFunc=this.stencilFunc,n.stencilRef=this.stencilRef,n.stencilFuncMask=this.stencilFuncMask,n.stencilFail=this.stencilFail,n.stencilZFail=this.stencilZFail,n.stencilZPass=this.stencilZPass,n.stencilWrite=this.stencilWrite,n.polygonOffset=this.polygonOffset,n.polygonOffsetFactor=this.polygonOffsetFactor,n.polygonOffsetUnits=this.polygonOffsetUnits,n.dithering=this.dithering,n.alphaTest=this.alphaTest,n.alphaHash=this.alphaHash,n.alphaToCoverage=this.alphaToCoverage,n.premultipliedAlpha=this.premultipliedAlpha,n.forceSinglePass=this.forceSinglePass,n.allowOverride=this.allowOverride,n.visible=this.visible,n.toneMapped=this.toneMapped,n.name=this.name,this.color&&this.color.isColor&&(n.color=this.color.getHex()),this.roughness!==void 0&&(n.roughness=this.roughness),this.metalness!==void 0&&(n.metalness=this.metalness),this.sheen!==void 0&&(n.sheen=this.sheen),this.sheenColor&&this.sheenColor.isColor&&(n.sheenColor=this.sheenColor.getHex()),this.sheenRoughness!==void 0&&(n.sheenRoughness=this.sheenRoughness),this.emissive&&this.emissive.isColor&&(n.emissive=this.emissive.getHex()),this.emissiveIntensity!==void 0&&(n.emissiveIntensity=this.emissiveIntensity),this.specular&&this.specular.isColor&&(n.specular=this.specular.getHex()),this.specularIntensity!==void 0&&(n.specularIntensity=this.specularIntensity),this.specularColor&&this.specularColor.isColor&&(n.specularColor=this.specularColor.getHex()),this.shininess!==void 0&&(n.shininess=this.shininess),this.clearcoat!==void 0&&(n.clearcoat=this.clearcoat),this.clearcoatRoughness!==void 0&&(n.clearcoatRoughness=this.clearcoatRoughness),this.diffuseRoughness!==void 0&&(n.diffuseRoughness=this.diffuseRoughness),this.diffuseRoughnessMap&&this.diffuseRoughnessMap.isTexture&&(n.diffuseRoughnessMap=this.diffuseRoughnessMap.toJSON(t).uuid),this.clearcoatMap&&this.clearcoatMap.isTexture&&(n.clearcoatMap=this.clearcoatMap.toJSON(t).uuid),this.clearcoatRoughnessMap&&this.clearcoatRoughnessMap.isTexture&&(n.clearcoatRoughnessMap=this.clearcoatRoughnessMap.toJSON(t).uuid),this.clearcoatNormalMap&&this.clearcoatNormalMap.isTexture&&(n.clearcoatNormalMap=this.clearcoatNormalMap.toJSON(t).uuid,n.clearcoatNormalScale=this.clearcoatNormalScale.toArray()),this.sheenColorMap&&this.sheenColorMap.isTexture&&(n.sheenColorMap=this.sheenColorMap.toJSON(t).uuid),this.sheenRoughnessMap&&this.sheenRoughnessMap.isTexture&&(n.sheenRoughnessMap=this.sheenRoughnessMap.toJSON(t).uuid),this.dispersion!==void 0&&(n.dispersion=this.dispersion),this.retroreflectivity!==void 0&&(n.retroreflectivity=this.retroreflectivity),this.iridescence!==void 0&&(n.iridescence=this.iridescence),this.iridescenceIOR!==void 0&&(n.iridescenceIOR=this.iridescenceIOR),this.iridescenceThicknessMinimum!==void 0&&(n.iridescenceThicknessMinimum=this.iridescenceThicknessMinimum),this.iridescenceThicknessMaximum!==void 0&&(n.iridescenceThicknessMaximum=this.iridescenceThicknessMaximum),this.iridescenceMap&&this.iridescenceMap.isTexture&&(n.iridescenceMap=this.iridescenceMap.toJSON(t).uuid),this.iridescenceThicknessMap&&this.iridescenceThicknessMap.isTexture&&(n.iridescenceThicknessMap=this.iridescenceThicknessMap.toJSON(t).uuid),this.anisotropy!==void 0&&(n.anisotropy=this.anisotropy),this.anisotropyRotation!==void 0&&(n.anisotropyRotation=this.anisotropyRotation),this.anisotropyMap&&this.anisotropyMap.isTexture&&(n.anisotropyMap=this.anisotropyMap.toJSON(t).uuid),this.map&&this.map.isTexture&&(n.map=this.map.toJSON(t).uuid),this.matcap&&this.matcap.isTexture&&(n.matcap=this.matcap.toJSON(t).uuid),this.alphaMap&&this.alphaMap.isTexture&&(n.alphaMap=this.alphaMap.toJSON(t).uuid),this.lightMap&&this.lightMap.isTexture&&(n.lightMap=this.lightMap.toJSON(t).uuid,n.lightMapIntensity=this.lightMapIntensity),this.aoMap&&this.aoMap.isTexture&&(n.aoMap=this.aoMap.toJSON(t).uuid,n.aoMapIntensity=this.aoMapIntensity),this.bumpMap&&this.bumpMap.isTexture&&(n.bumpMap=this.bumpMap.toJSON(t).uuid,n.bumpScale=this.bumpScale),this.normalMap&&this.normalMap.isTexture&&(n.normalMap=this.normalMap.toJSON(t).uuid,n.normalMapType=this.normalMapType,n.normalScale=this.normalScale.toArray()),this.displacementMap&&this.displacementMap.isTexture&&(n.displacementMap=this.displacementMap.toJSON(t).uuid,n.displacementScale=this.displacementScale,n.displacementBias=this.displacementBias),this.roughnessMap&&this.roughnessMap.isTexture&&(n.roughnessMap=this.roughnessMap.toJSON(t).uuid),this.metalnessMap&&this.metalnessMap.isTexture&&(n.metalnessMap=this.metalnessMap.toJSON(t).uuid),this.emissiveMap&&this.emissiveMap.isTexture&&(n.emissiveMap=this.emissiveMap.toJSON(t).uuid),this.specularMap&&this.specularMap.isTexture&&(n.specularMap=this.specularMap.toJSON(t).uuid),this.specularIntensityMap&&this.specularIntensityMap.isTexture&&(n.specularIntensityMap=this.specularIntensityMap.toJSON(t).uuid),this.specularColorMap&&this.specularColorMap.isTexture&&(n.specularColorMap=this.specularColorMap.toJSON(t).uuid),this.envMap&&this.envMap.isTexture&&(n.envMap=this.envMap.toJSON(t).uuid,this.combine!==void 0&&(n.combine=this.combine)),this.envMapRotation!==void 0&&(n.envMapRotation=this.envMapRotation.toArray()),this.envMapIntensity!==void 0&&(n.envMapIntensity=this.envMapIntensity),this.reflectivity!==void 0&&(n.reflectivity=this.reflectivity),this.refractionRatio!==void 0&&(n.refractionRatio=this.refractionRatio),this.gradientMap&&this.gradientMap.isTexture&&(n.gradientMap=this.gradientMap.toJSON(t).uuid),this.transmission!==void 0&&(n.transmission=this.transmission),this.transmissionMap&&this.transmissionMap.isTexture&&(n.transmissionMap=this.transmissionMap.toJSON(t).uuid),this.thickness!==void 0&&(n.thickness=this.thickness),this.thicknessMap&&this.thicknessMap.isTexture&&(n.thicknessMap=this.thicknessMap.toJSON(t).uuid),this.attenuationDistance!==void 0&&(n.attenuationDistance=this.attenuationDistance),this.attenuationColor!==void 0&&(n.attenuationColor=this.attenuationColor.getHex()),this.size!==void 0&&(n.size=this.size),this.sizeAttenuation!==void 0&&(n.sizeAttenuation=this.sizeAttenuation),Array.isArray(this.clippingPlanes)&&this.clippingPlanes.length>0&&(n.clippingPlanes=this.clippingPlanes.map(r=>r.toJSON())),this.rotation!==void 0&&(n.rotation=this.rotation),this.depthPacking!==void 0&&(n.depthPacking=this.depthPacking),this.linewidth!==void 0&&(n.linewidth=this.linewidth),this.linecap!==void 0&&(n.linecap=this.linecap),this.linejoin!==void 0&&(n.linejoin=this.linejoin),this.dashSize!==void 0&&(n.dashSize=this.dashSize),this.gapSize!==void 0&&(n.gapSize=this.gapSize),this.scale!==void 0&&(n.scale=this.scale),this.wireframe!==void 0&&(n.wireframe=this.wireframe),this.wireframeLinewidth!==void 0&&(n.wireframeLinewidth=this.wireframeLinewidth),this.wireframeLinecap!==void 0&&(n.wireframeLinecap=this.wireframeLinecap),this.wireframeLinejoin!==void 0&&(n.wireframeLinejoin=this.wireframeLinejoin),this.flatShading!==void 0&&(n.flatShading=this.flatShading),this.fog!==void 0&&(n.fog=this.fog),Object.keys(this.userData).length>0&&(n.userData=this.userData);function s(r){let a=[];for(let o in r){let l=r[o];delete l.metadata,a.push(l)}return a}if(e){let r=s(t.textures),a=s(t.images);r.length>0&&(n.textures=r),a.length>0&&(n.images=a)}return n}fromJSON(t,e){if(t.uuid!==void 0&&(this.uuid=t.uuid),t.name!==void 0&&(this.name=t.name),t.color!==void 0&&this.color!==void 0&&this.color.setHex(t.color),t.roughness!==void 0&&(this.roughness=t.roughness),t.metalness!==void 0&&(this.metalness=t.metalness),t.sheen!==void 0&&(this.sheen=t.sheen),t.sheenColor!==void 0&&(this.sheenColor=new Jt().setHex(t.sheenColor)),t.sheenRoughness!==void 0&&(this.sheenRoughness=t.sheenRoughness),t.emissive!==void 0&&this.emissive!==void 0&&this.emissive.setHex(t.emissive),t.specular!==void 0&&this.specular!==void 0&&this.specular.setHex(t.specular),t.specularIntensity!==void 0&&(this.specularIntensity=t.specularIntensity),t.specularColor!==void 0&&this.specularColor!==void 0&&this.specularColor.setHex(t.specularColor),t.shininess!==void 0&&(this.shininess=t.shininess),t.clearcoat!==void 0&&(this.clearcoat=t.clearcoat),t.clearcoatRoughness!==void 0&&(this.clearcoatRoughness=t.clearcoatRoughness),t.diffuseRoughness!==void 0&&(this.diffuseRoughness=t.diffuseRoughness),t.dispersion!==void 0&&(this.dispersion=t.dispersion),t.retroreflectivity!==void 0&&(this.retroreflectivity=t.retroreflectivity),t.iridescence!==void 0&&(this.iridescence=t.iridescence),t.iridescenceIOR!==void 0&&(this.iridescenceIOR=t.iridescenceIOR),t.iridescenceThicknessMinimum!==void 0&&(this.iridescenceThicknessMinimum=t.iridescenceThicknessMinimum),t.iridescenceThicknessMaximum!==void 0&&(this.iridescenceThicknessMaximum=t.iridescenceThicknessMaximum),t.iridescenceThicknessRange!==void 0&&(this.iridescenceThicknessMinimum=t.iridescenceThicknessRange[0],this.iridescenceThicknessMaximum=t.iridescenceThicknessRange[1]),t.transmission!==void 0&&(this.transmission=t.transmission),t.thickness!==void 0&&(this.thickness=t.thickness),t.attenuationDistance!==void 0&&(this.attenuationDistance=t.attenuationDistance===null?1/0:t.attenuationDistance),t.attenuationColor!==void 0&&this.attenuationColor!==void 0&&this.attenuationColor.setHex(t.attenuationColor),t.anisotropy!==void 0&&(this.anisotropy=t.anisotropy),t.anisotropyRotation!==void 0&&(this.anisotropyRotation=t.anisotropyRotation),t.fog!==void 0&&(this.fog=t.fog),t.flatShading!==void 0&&(this.flatShading=t.flatShading),t.blending!==void 0&&(this.blending=t.blending),t.combine!==void 0&&(this.combine=t.combine),t.side!==void 0&&(this.side=t.side),t.shadowSide!==void 0&&(this.shadowSide=t.shadowSide),t.opacity!==void 0&&(this.opacity=t.opacity),t.transparent!==void 0&&(this.transparent=t.transparent),t.alphaTest!==void 0&&(this.alphaTest=t.alphaTest),t.alphaHash!==void 0&&(this.alphaHash=t.alphaHash),t.depthFunc!==void 0&&(this.depthFunc=t.depthFunc),t.depthTest!==void 0&&(this.depthTest=t.depthTest),t.depthWrite!==void 0&&(this.depthWrite=t.depthWrite),t.colorWrite!==void 0&&(this.colorWrite=t.colorWrite),t.clippingPlanes!==void 0&&(this.clippingPlanes=t.clippingPlanes.map(n=>new gn().fromJSON(n))),t.clipIntersection!==void 0&&(this.clipIntersection=t.clipIntersection),t.clipShadows!==void 0&&(this.clipShadows=t.clipShadows),t.depthPacking!==void 0&&(this.depthPacking=t.depthPacking),t.blendSrc!==void 0&&(this.blendSrc=t.blendSrc),t.blendDst!==void 0&&(this.blendDst=t.blendDst),t.blendEquation!==void 0&&(this.blendEquation=t.blendEquation),t.blendSrcAlpha!==void 0&&(this.blendSrcAlpha=t.blendSrcAlpha),t.blendDstAlpha!==void 0&&(this.blendDstAlpha=t.blendDstAlpha),t.blendEquationAlpha!==void 0&&(this.blendEquationAlpha=t.blendEquationAlpha),t.blendColor!==void 0&&this.blendColor!==void 0&&this.blendColor.setHex(t.blendColor),t.blendAlpha!==void 0&&(this.blendAlpha=t.blendAlpha),t.stencilWriteMask!==void 0&&(this.stencilWriteMask=t.stencilWriteMask),t.stencilFunc!==void 0&&(this.stencilFunc=t.stencilFunc),t.stencilRef!==void 0&&(this.stencilRef=t.stencilRef),t.stencilFuncMask!==void 0&&(this.stencilFuncMask=t.stencilFuncMask),t.stencilFail!==void 0&&(this.stencilFail=t.stencilFail),t.stencilZFail!==void 0&&(this.stencilZFail=t.stencilZFail),t.stencilZPass!==void 0&&(this.stencilZPass=t.stencilZPass),t.stencilWrite!==void 0&&(this.stencilWrite=t.stencilWrite),t.wireframe!==void 0&&(this.wireframe=t.wireframe),t.wireframeLinewidth!==void 0&&(this.wireframeLinewidth=t.wireframeLinewidth),t.wireframeLinecap!==void 0&&(this.wireframeLinecap=t.wireframeLinecap),t.wireframeLinejoin!==void 0&&(this.wireframeLinejoin=t.wireframeLinejoin),t.rotation!==void 0&&(this.rotation=t.rotation),t.linewidth!==void 0&&(this.linewidth=t.linewidth),t.linecap!==void 0&&(this.linecap=t.linecap),t.linejoin!==void 0&&(this.linejoin=t.linejoin),t.dashSize!==void 0&&(this.dashSize=t.dashSize),t.gapSize!==void 0&&(this.gapSize=t.gapSize),t.scale!==void 0&&(this.scale=t.scale),t.polygonOffset!==void 0&&(this.polygonOffset=t.polygonOffset),t.polygonOffsetFactor!==void 0&&(this.polygonOffsetFactor=t.polygonOffsetFactor),t.polygonOffsetUnits!==void 0&&(this.polygonOffsetUnits=t.polygonOffsetUnits),t.dithering!==void 0&&(this.dithering=t.dithering),t.alphaToCoverage!==void 0&&(this.alphaToCoverage=t.alphaToCoverage),t.premultipliedAlpha!==void 0&&(this.premultipliedAlpha=t.premultipliedAlpha),t.forceSinglePass!==void 0&&(this.forceSinglePass=t.forceSinglePass),t.allowOverride!==void 0&&(this.allowOverride=t.allowOverride),t.visible!==void 0&&(this.visible=t.visible),t.toneMapped!==void 0&&(this.toneMapped=t.toneMapped),t.userData!==void 0&&(this.userData=t.userData),t.vertexColors!==void 0&&(typeof t.vertexColors=="number"?this.vertexColors=t.vertexColors>0:this.vertexColors=t.vertexColors),t.size!==void 0&&(this.size=t.size),t.sizeAttenuation!==void 0&&(this.sizeAttenuation=t.sizeAttenuation),t.map!==void 0&&(this.map=e[t.map]||null),t.matcap!==void 0&&(this.matcap=e[t.matcap]||null),t.alphaMap!==void 0&&(this.alphaMap=e[t.alphaMap]||null),t.bumpMap!==void 0&&(this.bumpMap=e[t.bumpMap]||null),t.bumpScale!==void 0&&(this.bumpScale=t.bumpScale),t.normalMap!==void 0&&(this.normalMap=e[t.normalMap]||null),t.normalMapType!==void 0&&(this.normalMapType=t.normalMapType),t.normalScale!==void 0){let n=t.normalScale;Array.isArray(n)===!1&&(n=[n,n]),this.normalScale=new Zt().fromArray(n)}return t.displacementMap!==void 0&&(this.displacementMap=e[t.displacementMap]||null),t.displacementScale!==void 0&&(this.displacementScale=t.displacementScale),t.displacementBias!==void 0&&(this.displacementBias=t.displacementBias),t.roughnessMap!==void 0&&(this.roughnessMap=e[t.roughnessMap]||null),t.metalnessMap!==void 0&&(this.metalnessMap=e[t.metalnessMap]||null),t.emissiveMap!==void 0&&(this.emissiveMap=e[t.emissiveMap]||null),t.emissiveIntensity!==void 0&&(this.emissiveIntensity=t.emissiveIntensity),t.specularMap!==void 0&&(this.specularMap=e[t.specularMap]||null),t.specularIntensityMap!==void 0&&(this.specularIntensityMap=e[t.specularIntensityMap]||null),t.specularColorMap!==void 0&&(this.specularColorMap=e[t.specularColorMap]||null),t.envMap!==void 0&&(this.envMap=e[t.envMap]||null),t.envMapRotation!==void 0&&this.envMapRotation.fromArray(t.envMapRotation),t.envMapIntensity!==void 0&&(this.envMapIntensity=t.envMapIntensity),t.reflectivity!==void 0&&(this.reflectivity=t.reflectivity),t.refractionRatio!==void 0&&(this.refractionRatio=t.refractionRatio),t.lightMap!==void 0&&(this.lightMap=e[t.lightMap]||null),t.lightMapIntensity!==void 0&&(this.lightMapIntensity=t.lightMapIntensity),t.aoMap!==void 0&&(this.aoMap=e[t.aoMap]||null),t.aoMapIntensity!==void 0&&(this.aoMapIntensity=t.aoMapIntensity),t.gradientMap!==void 0&&(this.gradientMap=e[t.gradientMap]||null),t.clearcoatMap!==void 0&&(this.clearcoatMap=e[t.clearcoatMap]||null),t.clearcoatRoughnessMap!==void 0&&(this.clearcoatRoughnessMap=e[t.clearcoatRoughnessMap]||null),t.clearcoatNormalMap!==void 0&&(this.clearcoatNormalMap=e[t.clearcoatNormalMap]||null),t.clearcoatNormalScale!==void 0&&(this.clearcoatNormalScale=new Zt().fromArray(t.clearcoatNormalScale)),t.diffuseRoughnessMap!==void 0&&(this.diffuseRoughnessMap=e[t.diffuseRoughnessMap]||null),t.iridescenceMap!==void 0&&(this.iridescenceMap=e[t.iridescenceMap]||null),t.iridescenceThicknessMap!==void 0&&(this.iridescenceThicknessMap=e[t.iridescenceThicknessMap]||null),t.transmissionMap!==void 0&&(this.transmissionMap=e[t.transmissionMap]||null),t.thicknessMap!==void 0&&(this.thicknessMap=e[t.thicknessMap]||null),t.anisotropyMap!==void 0&&(this.anisotropyMap=e[t.anisotropyMap]||null),t.sheenColorMap!==void 0&&(this.sheenColorMap=e[t.sheenColorMap]||null),t.sheenRoughnessMap!==void 0&&(this.sheenRoughnessMap=e[t.sheenRoughnessMap]||null),this}clone(){return new this.constructor().copy(this)}copy(t){this.name=t.name,this.blending=t.blending,this.side=t.side,this.vertexColors=t.vertexColors,this.opacity=t.opacity,this.transparent=t.transparent,this.blendSrc=t.blendSrc,this.blendDst=t.blendDst,this.blendEquation=t.blendEquation,this.blendSrcAlpha=t.blendSrcAlpha,this.blendDstAlpha=t.blendDstAlpha,this.blendEquationAlpha=t.blendEquationAlpha,this.blendColor.copy(t.blendColor),this.blendAlpha=t.blendAlpha,this.depthFunc=t.depthFunc,this.depthTest=t.depthTest,this.depthWrite=t.depthWrite,this.stencilWriteMask=t.stencilWriteMask,this.stencilFunc=t.stencilFunc,this.stencilRef=t.stencilRef,this.stencilFuncMask=t.stencilFuncMask,this.stencilFail=t.stencilFail,this.stencilZFail=t.stencilZFail,this.stencilZPass=t.stencilZPass,this.stencilWrite=t.stencilWrite;let e=t.clippingPlanes,n=null;if(e!==null){let s=e.length;n=new Array(s);for(let r=0;r!==s;++r)n[r]=e[r].clone()}return this.clippingPlanes=n,this.clipIntersection=t.clipIntersection,this.clipShadows=t.clipShadows,this.shadowSide=t.shadowSide,this.colorWrite=t.colorWrite,this.precision=t.precision,this.polygonOffset=t.polygonOffset,this.polygonOffsetFactor=t.polygonOffsetFactor,this.polygonOffsetUnits=t.polygonOffsetUnits,this.dithering=t.dithering,this.alphaTest=t.alphaTest,this.alphaHash=t.alphaHash,this.alphaToCoverage=t.alphaToCoverage,this.premultipliedAlpha=t.premultipliedAlpha,this.forceSinglePass=t.forceSinglePass,this.allowOverride=t.allowOverride,this.visible=t.visible,this.toneMapped=t.toneMapped,this.userData=JSON.parse(JSON.stringify(t.userData)),this}dispose(){this.dispatchEvent({type:"dispose"})}set needsUpdate(t){t===!0&&this.version++}};var On=new U,Co=new U,ir=new U,sr=new U,Yi=class{constructor(t=new U,e=new U(0,0,-1)){this.origin=t,this.direction=e}set(t,e){return this.origin.copy(t),this.direction.copy(e),this}copy(t){return this.origin.copy(t.origin),this.direction.copy(t.direction),this}at(t,e){return e.copy(this.origin).addScaledVector(this.direction,t)}lookAt(t){return this.direction.copy(t).sub(this.origin).normalize(),this}recast(t){return this.origin.copy(this.at(t,On)),this}closestPointToPoint(t,e){e.subVectors(t,this.origin);let n=e.dot(this.direction);return n<0?e.copy(this.origin):e.copy(this.origin).addScaledVector(this.direction,n)}distanceToPoint(t){return Math.sqrt(this.distanceSqToPoint(t))}distanceSqToPoint(t){let e=On.subVectors(t,this.origin).dot(this.direction);return e<0?this.origin.distanceToSquared(t):(On.copy(this.origin).addScaledVector(this.direction,e),On.distanceToSquared(t))}distanceSqToSegment(t,e,n,s){Co.copy(t).add(e).multiplyScalar(.5),ir.copy(e).sub(t).normalize(),sr.copy(this.origin).sub(Co);let r=t.distanceTo(e)*.5,a=-this.direction.dot(ir),o=sr.dot(this.direction),l=-sr.dot(ir),c=sr.lengthSq(),u=Math.abs(1-a*a),m,h,g,_;if(u>0)if(m=a*l-o,h=a*o-l,_=r*u,m>=0)if(h>=-_)if(h<=_){let y=1/u;m*=y,h*=y,g=m*(m+a*h+2*o)+h*(a*m+h+2*l)+c}else h=r,m=Math.max(0,-(a*h+o)),g=-m*m+h*(h+2*l)+c;else h=-r,m=Math.max(0,-(a*h+o)),g=-m*m+h*(h+2*l)+c;else h<=-_?(m=Math.max(0,-(-a*r+o)),h=m>0?-r:Math.min(Math.max(-r,-l),r),g=-m*m+h*(h+2*l)+c):h<=_?(m=0,h=Math.min(Math.max(-r,-l),r),g=h*(h+2*l)+c):(m=Math.max(0,-(a*r+o)),h=m>0?r:Math.min(Math.max(-r,-l),r),g=-m*m+h*(h+2*l)+c);else h=a>0?-r:r,m=Math.max(0,-(a*h+o)),g=-m*m+h*(h+2*l)+c;return n&&n.copy(this.origin).addScaledVector(this.direction,m),s&&s.copy(Co).addScaledVector(ir,h),g}intersectSphere(t,e){if(t.radius<0)return null;On.subVectors(t.center,this.origin);let n=On.dot(this.direction),s=On.dot(On)-n*n,r=t.radius*t.radius;if(s>r)return null;let a=Math.sqrt(r-s),o=n-a,l=n+a;return l<0?null:o<0?this.at(l,e):this.at(o,e)}intersectsSphere(t){return t.radius<0?!1:this.distanceSqToPoint(t.center)<=t.radius*t.radius}distanceToPlane(t){let e=t.normal.dot(this.direction);if(e===0)return t.distanceToPoint(this.origin)===0?0:null;let n=-(this.origin.dot(t.normal)+t.constant)/e;return n>=0?n:null}intersectPlane(t,e){let n=this.distanceToPlane(t);return n===null?null:this.at(n,e)}intersectsPlane(t){let e=t.distanceToPoint(this.origin);return e===0||t.normal.dot(this.direction)*e<0}intersectBox(t,e){let n,s,r,a,o,l,c=1/this.direction.x,u=1/this.direction.y,m=1/this.direction.z,h=this.origin;return c>=0?(n=(t.min.x-h.x)*c,s=(t.max.x-h.x)*c):(n=(t.max.x-h.x)*c,s=(t.min.x-h.x)*c),u>=0?(r=(t.min.y-h.y)*u,a=(t.max.y-h.y)*u):(r=(t.max.y-h.y)*u,a=(t.min.y-h.y)*u),n>a||r>s||((r>n||isNaN(n))&&(n=r),(a<s||isNaN(s))&&(s=a),m>=0?(o=(t.min.z-h.z)*m,l=(t.max.z-h.z)*m):(o=(t.max.z-h.z)*m,l=(t.min.z-h.z)*m),n>l||o>s)||((o>n||n!==n)&&(n=o),(l<s||s!==s)&&(s=l),s<0)?null:this.at(n>=0?n:s,e)}intersectsBox(t){return this.intersectBox(t,On)!==null}intersectTriangle(t,e,n,s,r){let a=this.origin,o=this.direction,l=o.x,c=o.y,u=o.z,m=t.x-a.x,h=t.y-a.y,g=t.z-a.z,_=e.x-a.x,y=e.y-a.y,f=e.z-a.z,p=n.x-a.x,T=n.y-a.y,C=n.z-a.z,A=Math.abs(l),w=Math.abs(c),b=Math.abs(u),d,S,N,R,F,G,L,k,X,tt,V,et;if(A>=w&&A>=b?(N=l,G=m,X=_,et=p,l>=0?(d=c,S=u,R=h,F=g,L=y,k=f,tt=T,V=C):(d=u,S=c,R=g,F=h,L=f,k=y,tt=C,V=T)):w>=b?(N=c,G=h,X=y,et=T,c>=0?(d=u,S=l,R=g,F=m,L=f,k=_,tt=C,V=p):(d=l,S=u,R=m,F=g,L=_,k=f,tt=p,V=C)):(N=u,G=g,X=f,et=C,u>=0?(d=l,S=c,R=m,F=h,L=_,k=y,tt=p,V=T):(d=c,S=l,R=h,F=m,L=y,k=_,tt=T,V=p)),N===0)return null;let Y=d/N,it=S/N,_t=1/N,gt=R-Y*G,zt=F-it*G,Q=L-Y*X,mt=k-it*X,vt=tt-Y*et,wt=V-it*et,H=vt*mt-wt*Q,Lt=gt*wt-zt*vt,ie=Q*zt-mt*gt;if(s){if(H<0||Lt<0||ie<0)return null}else if((H<0||Lt<0||ie<0)&&(H>0||Lt>0||ie>0))return null;let Pt=H+Lt+ie;if(Pt===0)return null;let Ot=_t*(H*G+Lt*X+ie*et);return(Pt>0?Ot<0:Ot>0)?null:this.at(Ot/Pt,r)}applyMatrix4(t){return this.origin.applyMatrix4(t),this.direction.transformDirection(t),this}equals(t){return t.origin.equals(this.origin)&&t.direction.equals(this.direction)}clone(){return new this.constructor().copy(this)}},Zi=class extends kn{constructor(t){super(),this.isMeshBasicMaterial=!0,this.type="MeshBasicMaterial",this.color=new Jt(16777215),this.map=null,this.lightMap=null,this.lightMapIntensity=1,this.aoMap=null,this.aoMapIntensity=1,this.specularMap=null,this.alphaMap=null,this.envMap=null,this.envMapRotation=new Kn,this.combine=qo,this.reflectivity=1,this.refractionRatio=.98,this.wireframe=!1,this.wireframeLinewidth=1,this.wireframeLinecap="round",this.wireframeLinejoin="round",this.fog=!0,this.setValues(t)}copy(t){return super.copy(t),this.color.copy(t.color),this.map=t.map,this.lightMap=t.lightMap,this.lightMapIntensity=t.lightMapIntensity,this.aoMap=t.aoMap,this.aoMapIntensity=t.aoMapIntensity,this.specularMap=t.specularMap,this.alphaMap=t.alphaMap,this.envMap=t.envMap,this.envMapRotation.copy(t.envMapRotation),this.combine=t.combine,this.reflectivity=t.reflectivity,this.refractionRatio=t.refractionRatio,this.wireframe=t.wireframe,this.wireframeLinewidth=t.wireframeLinewidth,this.wireframeLinecap=t.wireframeLinecap,this.wireframeLinejoin=t.wireframeLinejoin,this.fog=t.fog,this}},Kl=new ce,mi=new Yi,rr=new jn,Ql=new U,ar=new U,or=new U,lr=new U,jl=new U,tc=new U,ec=new U,cr=new Zt,hr=new Zt,ur=new Zt,Io=new pe,dr=new pe,nc=new U,fr=new U,tn=class extends cn{constructor(t=new Ye,e=new Zi){super(),this.isMesh=!0,this.type="Mesh",this.geometry=t,this.material=e,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.count=1,this.updateMorphTargets()}copy(t,e){return super.copy(t,e),t.morphTargetInfluences!==void 0?this.morphTargetInfluences=t.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,t.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},t.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(t.material)?t.material.slice():t.material,this.geometry=t.geometry,this.count=t.count,this}updateMorphTargets(){let e=this.geometry.morphAttributes,n=Object.keys(e);if(n.length>0){let s=e[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,a=s.length;r<a;r++){let o=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[o]=r}}}}getVertexPosition(t,e){return this.getVertexAttribute("position",t,e)}getVertexAttribute(t,e,n){let s=this.geometry,r=s.attributes[t],a=s.morphAttributes[t],o=s.morphTargetsRelative;n.fromBufferAttribute(r,e);let l=this.morphTargetInfluences;if(a&&l){dr.setScalar(0);for(let c=0,u=a.length;c<u;c++){let m=l[c];m!==0&&(Io.fromBufferAttribute(a[c],e),o?dr.addScaledVector(Io,m):dr.addScaledVector(Io.sub(n),m))}n.add(dr)}return n}intersectsFrustum(t){return t.intersectsObject(this)}raycast(t,e){let n=this.geometry,s=this.material,r=this.matrixWorld;s!==void 0&&(n.boundingSphere===null&&n.computeBoundingSphere(),rr.copy(n.boundingSphere),rr.applyMatrix4(r),mi.copy(t.ray).recast(t.near),!(rr.containsPoint(mi.origin)===!1&&(mi.intersectSphere(rr,Ql)===null||mi.origin.distanceToSquared(Ql)>(t.far-t.near)**2))&&(Kl.copy(r).invert(),mi.copy(t.ray).applyMatrix4(Kl),!(n.boundingBox!==null&&mi.intersectsBox(n.boundingBox)===!1)&&this._computeIntersections(t,e,mi)))}_computeIntersections(t,e,n){let s,r=this.geometry,a=this.material,o=r.index,l=r.attributes.position,c=r.attributes.uv,u=r.attributes.uv1,m=r.attributes.normal,h=r.groups,g=r.drawRange;if(o!==null)if(Array.isArray(a))for(let _=0,y=h.length;_<y;_++){let f=h[_],p=a[f.materialIndex],T=Math.max(f.start,g.start),C=Math.min(o.count,Math.min(f.start+f.count,g.start+g.count));for(let A=T,w=C;A<w;A+=3){let b=o.getX(A),d=o.getX(A+1),S=o.getX(A+2);s=pr(this,p,t,n,c,u,m,b,d,S),s&&(s.faceIndex=Math.floor(A/3),s.face.materialIndex=f.materialIndex,e.push(s))}}else{let _=Math.max(0,g.start),y=Math.min(o.count,g.start+g.count);for(let f=_,p=y;f<p;f+=3){let T=o.getX(f),C=o.getX(f+1),A=o.getX(f+2);s=pr(this,a,t,n,c,u,m,T,C,A),s&&(s.faceIndex=Math.floor(f/3),e.push(s))}}else if(l!==void 0)if(Array.isArray(a))for(let _=0,y=h.length;_<y;_++){let f=h[_],p=a[f.materialIndex],T=Math.max(f.start,g.start),C=Math.min(l.count,Math.min(f.start+f.count,g.start+g.count));for(let A=T,w=C;A<w;A+=3){let b=A,d=A+1,S=A+2;s=pr(this,p,t,n,c,u,m,b,d,S),s&&(s.faceIndex=Math.floor(A/3),s.face.materialIndex=f.materialIndex,e.push(s))}}else{let _=Math.max(0,g.start),y=Math.min(l.count,g.start+g.count);for(let f=_,p=y;f<p;f+=3){let T=f,C=f+1,A=f+2;s=pr(this,a,t,n,c,u,m,T,C,A),s&&(s.faceIndex=Math.floor(f/3),e.push(s))}}}};function au(i,t,e,n,s,r,a,o){let l;if(t.side===Ze?l=n.intersectTriangle(a,r,s,!0,o):l=n.intersectTriangle(s,r,a,t.side===si,o),l===null)return null;fr.copy(o),fr.applyMatrix4(i.matrixWorld);let c=e.ray.origin.distanceTo(fr);return c<e.near||c>e.far?null:{distance:c,point:fr.clone(),object:i}}function pr(i,t,e,n,s,r,a,o,l,c){i.getVertexAttribute("position",o,ar),i.getVertexAttribute("position",l,or),i.getVertexAttribute("position",c,lr);let u=au(i,t,e,n,ar,or,lr,nc);if(u){let m=new U;qi.getBarycoord(nc,ar,or,lr,m),s&&(i.getVertexAttribute("uv",o,cr),i.getVertexAttribute("uv",l,hr),i.getVertexAttribute("uv",c,ur),u.uv=new Zt().addScaledVector(cr,m.x).addScaledVector(hr,m.y).addScaledVector(ur,m.z)),r&&(i.getVertexAttribute("uv1",o,cr),i.getVertexAttribute("uv1",l,hr),i.getVertexAttribute("uv1",c,ur),u.uv1=new Zt().addScaledVector(cr,m.x).addScaledVector(hr,m.y).addScaledVector(ur,m.z)),a&&(i.getVertexAttribute("normal",o,jl),i.getVertexAttribute("normal",l,tc),i.getVertexAttribute("normal",c,ec),u.normal=new U().addScaledVector(jl,m.x).addScaledVector(tc,m.y).addScaledVector(ec,m.z),u.normal.dot(n.direction)>0&&u.normal.multiplyScalar(-1));let h={a:o,b:l,c,normal:new U,materialIndex:0};qi.getNormal(ar,or,lr,h.normal),u.face=h,u.barycoord=m}return u}var Wr=class extends qe{constructor(t=null,e=1,n=1,s,r,a,o,l,c=ge,u=ge,m,h){super(null,a,o,l,c,u,s,r,m,h),this.isDataTexture=!0,this.image={data:t,width:e,height:n},this.generateMipmaps=!1,this.flipY=!1,this.unpackAlignment=1}};var gi=new jn,ou=new Zt(.5,.5),mr=new U,_i=class{constructor(t=new gn,e=new gn,n=new gn,s=new gn,r=new gn,a=new gn){this.planes=[t,e,n,s,r,a]}set(t,e,n,s,r,a){let o=this.planes;return o[0].copy(t),o[1].copy(e),o[2].copy(n),o[3].copy(s),o[4].copy(r),o[5].copy(a),this}copy(t){let e=this.planes;for(let n=0;n<6;n++)e[n].copy(t.planes[n]);return this}setFromProjectionMatrix(t,e=ln,n=!1){let s=this.planes,r=t.elements,a=r[0],o=r[1],l=r[2],c=r[3],u=r[4],m=r[5],h=r[6],g=r[7],_=r[8],y=r[9],f=r[10],p=r[11],T=r[12],C=r[13],A=r[14],w=r[15];if(s[0].setComponents(c-a,g-u,p-_,w-T).normalize(),s[1].setComponents(c+a,g+u,p+_,w+T).normalize(),s[2].setComponents(c+o,g+m,p+y,w+C).normalize(),s[3].setComponents(c-o,g-m,p-y,w-C).normalize(),n)s[4].setComponents(l,h,f,A).normalize(),s[5].setComponents(c-l,g-h,p-f,w-A).normalize();else if(s[4].setComponents(c-l,g-h,p-f,w-A).normalize(),e===ln)s[5].setComponents(c+l,g+h,p+f,w+A).normalize();else if(e===fs)s[5].setComponents(l,h,f,A).normalize();else throw new Error("THREE.Frustum.setFromProjectionMatrix(): Invalid coordinate system: "+e);return this}intersectsObject(t){if(t.boundingSphere!==void 0)t.boundingSphere===null&&t.computeBoundingSphere(),gi.copy(t.boundingSphere).applyMatrix4(t.matrixWorld);else{let e=t.geometry;e.boundingSphere===null&&e.computeBoundingSphere(),gi.copy(e.boundingSphere).applyMatrix4(t.matrixWorld)}return this.intersectsSphere(gi)}intersectsSprite(t){gi.center.set(0,0,0);let e=ou.distanceTo(t.center);return gi.radius=.7071067811865476+e,gi.applyMatrix4(t.matrixWorld),this.intersectsSphere(gi)}intersectsSphere(t){let e=this.planes,n=t.center,s=-t.radius;for(let r=0;r<6;r++)if(e[r].distanceToPoint(n)<s)return!1;return!0}intersectsBox(t){let e=this.planes;for(let n=0;n<6;n++){let s=e[n];if(mr.x=s.normal.x>0?t.max.x:t.min.x,mr.y=s.normal.y>0?t.max.y:t.min.y,mr.z=s.normal.z>0?t.max.z:t.min.z,s.distanceToPoint(mr)<0)return!1}return!0}containsPoint(t){let e=this.planes;for(let n=0;n<6;n++)if(e[n].distanceToPoint(t)<0)return!1;return!0}clone(){return new this.constructor().copy(this)}},ic=new ce,Xr=class i{constructor(){this.coordinateSystem=ln,this._frustums=[],this._count=0}setFromArrayCamera(t){let e=t.cameras,n=this._frustums;for(let s=0;s<e.length;s++){let r=e[s];ic.multiplyMatrices(r.projectionMatrix,r.matrixWorldInverse),n[s]===void 0&&(n[s]=new _i),n[s].setFromProjectionMatrix(ic,r.coordinateSystem,r.reversedDepth)}return this._count=e.length,this}getFrustum(t){return this._frustums[t]}intersectsObject(t){let e=this._frustums;for(let n=0;n<this._count;n++)if(e[n].intersectsObject(t))return!0;return!1}intersectsSprite(t){let e=this._frustums;for(let n=0;n<this._count;n++)if(e[n].intersectsSprite(t))return!0;return!1}intersectsSphere(t){let e=this._frustums;for(let n=0;n<this._count;n++)if(e[n].intersectsSphere(t))return!0;return!1}intersectsBox(t){let e=this._frustums;for(let n=0;n<this._count;n++)if(e[n].intersectsBox(t))return!0;return!1}containsPoint(t){let e=this._frustums;for(let n=0;n<this._count;n++)if(e[n].containsPoint(t))return!0;return!1}copy(t){this.coordinateSystem=t.coordinateSystem;let e=this._frustums,n=t._frustums;for(let s=0;s<t._count;s++)e[s]===void 0&&(e[s]=new _i),e[s].copy(n[s]);return this._count=t._count,this}clone(){return new i().copy(this)}};var Ji=class extends kn{constructor(t){super(),this.isLineBasicMaterial=!0,this.type="LineBasicMaterial",this.color=new Jt(16777215),this.map=null,this.linewidth=1,this.linecap="round",this.linejoin="round",this.fog=!0,this.setValues(t)}copy(t){return super.copy(t),this.color.copy(t.color),this.map=t.map,this.linewidth=t.linewidth,this.linecap=t.linecap,this.linejoin=t.linejoin,this.fog=t.fog,this}},qr=new U,Yr=new U,sc=new ce,cs=new Yi,gr=new jn,Po=new U,rc=new U,Zr=class extends cn{constructor(t=new Ye,e=new Ji){super(),this.isLine=!0,this.type="Line",this.geometry=t,this.material=e,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.updateMorphTargets()}copy(t,e){return super.copy(t,e),t.morphTargetInfluences!==void 0?this.morphTargetInfluences=t.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,t.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},t.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(t.material)?t.material.slice():t.material,this.geometry=t.geometry,this}computeLineDistances(){let t=this.geometry;if(t.index===null){let e=t.attributes.position,n=[0];for(let s=1,r=e.count;s<r;s++)qr.fromBufferAttribute(e,s-1),Yr.fromBufferAttribute(e,s),n[s]=n[s-1],n[s]+=qr.distanceTo(Yr);t.setAttribute("lineDistance",new We(n,1))}else Dt("Line.computeLineDistances(): Computation only possible with non-indexed BufferGeometry.");return this}intersectsFrustum(t){return t.intersectsObject(this)}raycast(t,e){let n=this.geometry,s=this.matrixWorld,r=t.params.Line.threshold,a=n.drawRange;if(n.boundingSphere===null&&n.computeBoundingSphere(),gr.copy(n.boundingSphere),gr.applyMatrix4(s),gr.radius+=r,t.ray.intersectsSphere(gr)===!1)return;sc.copy(s).invert(),cs.copy(t.ray).applyMatrix4(sc);let o=r/s.getMaxScaleOnAxis(),l=o*o,c=this.isLineSegments?2:1,u=n.index,h=n.attributes.position;if(u!==null){let g=Math.max(0,a.start),_=Math.min(u.count,a.start+a.count);for(let y=g,f=_-1;y<f;y+=c){let p=u.getX(y),T=u.getX(y+1),C=_r(this,t,cs,l,p,T,y);C&&e.push(C)}if(this.isLineLoop){let y=u.getX(_-1),f=u.getX(g),p=_r(this,t,cs,l,y,f,_-1);p&&e.push(p)}}else{let g=Math.max(0,a.start),_=Math.min(h.count,a.start+a.count);for(let y=g,f=_-1;y<f;y+=c){let p=_r(this,t,cs,l,y,y+1,y);p&&e.push(p)}if(this.isLineLoop){let y=_r(this,t,cs,l,_-1,g,_-1);y&&e.push(y)}}}updateMorphTargets(){let e=this.geometry.morphAttributes,n=Object.keys(e);if(n.length>0){let s=e[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,a=s.length;r<a;r++){let o=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[o]=r}}}}};function _r(i,t,e,n,s,r,a){let o=i.geometry.attributes.position;if(qr.fromBufferAttribute(o,s),Yr.fromBufferAttribute(o,r),e.distanceSqToSegment(qr,Yr,Po,rc)>n)return;Po.applyMatrix4(i.matrixWorld);let c=t.ray.origin.distanceTo(Po);if(!(c<t.near||c>t.far))return{distance:c,point:rc.clone().applyMatrix4(i.matrixWorld),index:a,face:null,faceIndex:null,barycoord:null,object:i}}var ac=new U,oc=new U,ys=class extends Zr{constructor(t,e){super(t,e),this.isLineSegments=!0,this.type="LineSegments"}computeLineDistances(){let t=this.geometry;if(t.index===null){let e=t.attributes.position,n=[];for(let s=0,r=e.count;s<r;s+=2)ac.fromBufferAttribute(e,s),oc.fromBufferAttribute(e,s+1),n[s]=s===0?0:n[s-1],n[s+1]=n[s]+ac.distanceTo(oc);t.setAttribute("lineDistance",new We(n,1))}else Dt("LineSegments.computeLineDistances(): Computation only possible with non-indexed BufferGeometry.");return this}};var Jr=class extends kn{constructor(t){super(),this.isPointsMaterial=!0,this.type="PointsMaterial",this.color=new Jt(16777215),this.map=null,this.alphaMap=null,this.size=1,this.sizeAttenuation=!0,this.fog=!0,this.setValues(t)}copy(t){return super.copy(t),this.color.copy(t.color),this.map=t.map,this.alphaMap=t.alphaMap,this.size=t.size,this.sizeAttenuation=t.sizeAttenuation,this.fog=t.fog,this}},lc=new ce,Oo=new Yi,xr=new jn,vr=new U,Ms=class extends cn{constructor(t=new Ye,e=new Jr){super(),this.isPoints=!0,this.type="Points",this.geometry=t,this.material=e,this.morphTargetDictionary=void 0,this.morphTargetInfluences=void 0,this.updateMorphTargets()}copy(t,e){return super.copy(t,e),t.morphTargetInfluences!==void 0?this.morphTargetInfluences=t.morphTargetInfluences.slice():this.morphTargetInfluences=void 0,t.morphTargetDictionary!==void 0?this.morphTargetDictionary=Object.assign({},t.morphTargetDictionary):this.morphTargetDictionary=void 0,this.material=Array.isArray(t.material)?t.material.slice():t.material,this.geometry=t.geometry,this}intersectsFrustum(t){return t.intersectsObject(this)}raycast(t,e){let n=this.geometry,s=this.matrixWorld,r=t.params.Points.threshold,a=n.drawRange;if(n.boundingSphere===null&&n.computeBoundingSphere(),xr.copy(n.boundingSphere),xr.applyMatrix4(s),xr.radius+=r,t.ray.intersectsSphere(xr)===!1)return;lc.copy(s).invert(),Oo.copy(t.ray).applyMatrix4(lc);let o=r/s.getMaxScaleOnAxis(),l=o*o,c=n.index,m=n.attributes.position;if(c!==null){let h=Math.max(0,a.start),g=Math.min(c.count,a.start+a.count);for(let _=h,y=g;_<y;_++){let f=c.getX(_);vr.fromBufferAttribute(m,f),cc(vr,f,l,s,t,e,this)}}else{let h=Math.max(0,a.start),g=Math.min(m.count,a.start+a.count);for(let _=h,y=g;_<y;_++)vr.fromBufferAttribute(m,_),cc(vr,_,l,s,t,e,this)}}updateMorphTargets(){let e=this.geometry.morphAttributes,n=Object.keys(e);if(n.length>0){let s=e[n[0]];if(s!==void 0){this.morphTargetInfluences=[],this.morphTargetDictionary={};for(let r=0,a=s.length;r<a;r++){let o=s[r].name||String(r);this.morphTargetInfluences.push(0),this.morphTargetDictionary[o]=r}}}}};function cc(i,t,e,n,s,r,a){let o=Oo.distanceSqToPoint(i);if(o<e){let l=new U;Oo.closestPointToPoint(i,l),l.applyMatrix4(n);let c=s.ray.origin.distanceTo(l);if(c<s.near||c>s.far)return;r.push({distance:c,distanceToRay:Math.sqrt(o),point:l,index:t,face:null,faceIndex:null,barycoord:null,object:a})}}var Ss=class extends qe{constructor(t=[],e=Gn,n,s,r,a,o,l,c,u){super(t,e,n,s,r,a,o,l,c,u),this.isCubeTexture=!0,this.flipY=!1}get images(){return this.image}set images(t){this.image=t}},$i=class extends qe{constructor(t,e,n,s,r,a,o,l,c){super(t,e,n,s,r,a,o,l,c),this.isCanvasTexture=!0,this.needsUpdate=!0}};var Vn=class extends qe{constructor(t,e,n=_n,s,r,a,o=ge,l=ge,c,u=wn,m=1){if(u!==wn&&u!==In)throw new Error("THREE.DepthTexture: format must be either THREE.DepthFormat or THREE.DepthStencilFormat");let h={width:t,height:e,depth:m};super(h,s,r,a,o,l,u,n,c),this.isDepthTexture=!0,this.flipY=!1,this.generateMipmaps=!1,this.compareFunction=null}copy(t){return super.copy(t),this.source=new Wi(Object.assign({},t.image)),this.compareFunction=t.compareFunction,this}toJSON(t){let e=super.toJSON(t);return e.compareFunction=this.compareFunction,e}},bs=class extends Vn{constructor(t,e=_n,n=Gn,s,r,a=ge,o=ge,l,c=wn){let u={width:t,height:t,depth:1},m=[u,u,u,u,u,u];super(t,t,e,n,s,r,a,o,l,c),this.image=m,this.isCubeDepthTexture=!0,this.isCubeTexture=!0}get images(){return this.image}set images(t){this.image=t}},Ts=class extends qe{constructor(t=null){super(),this.sourceTexture=t,this.isExternalTexture=!0}copy(t){return super.copy(t),this.sourceTexture=t.sourceTexture,this}},ti=class i extends Ye{constructor(t=1,e=1,n=1,s=1,r=1,a=1){super(),this.type="BoxGeometry",this.parameters={width:t,height:e,depth:n,widthSegments:s,heightSegments:r,depthSegments:a};let o=this;s=Math.floor(s),r=Math.floor(r),a=Math.floor(a);let l=[],c=[],u=[],m=[],h=0,g=0;_("z","y","x",-1,-1,n,e,t,a,r,0),_("z","y","x",1,-1,n,e,-t,a,r,1),_("x","z","y",1,1,t,n,e,s,a,2),_("x","z","y",1,-1,t,n,-e,s,a,3),_("x","y","z",1,-1,t,e,n,s,r,4),_("x","y","z",-1,-1,t,e,-n,s,r,5),this.setIndex(l),this.setAttribute("position",new We(c,3)),this.setAttribute("normal",new We(u,3)),this.setAttribute("uv",new We(m,2));function _(y,f,p,T,C,A,w,b,d,S,N){let R=A/d,F=w/S,G=A/2,L=w/2,k=b/2,X=d+1,tt=S+1,V=0,et=0,Y=new U;for(let it=0;it<tt;it++){let _t=it*F-L;for(let gt=0;gt<X;gt++){let zt=gt*R-G;Y[y]=zt*T,Y[f]=_t*C,Y[p]=k,c.push(Y.x,Y.y,Y.z),Y[y]=0,Y[f]=0,Y[p]=b>0?1:-1,u.push(Y.x,Y.y,Y.z),m.push(gt/d),m.push(1-it/S),V+=1}}for(let it=0;it<S;it++)for(let _t=0;_t<d;_t++){let gt=h+_t+X*it,zt=h+_t+X*(it+1),Q=h+(_t+1)+X*(it+1),mt=h+(_t+1)+X*it;l.push(gt,zt,mt),l.push(zt,Q,mt),et+=6}o.addGroup(g,et,N),g+=et,h+=V}}copy(t){return super.copy(t),this.parameters=Object.assign({},t.parameters),this}static fromJSON(t){return new i(t.width,t.height,t.depth,t.widthSegments,t.heightSegments,t.depthSegments)}};var yr=new U,Mr=new U,Lo=new U,Sr=new qi,As=class extends Ye{constructor(t=null,e=1){if(super(),this.type="EdgesGeometry",this.parameters={geometry:t,thresholdAngle:e},t!==null){let s=Math.pow(10,4),r=Math.cos(Cr*e),a=t.getIndex(),o=t.getAttribute("position"),l=a?a.count:o.count,c=[0,0,0],u=["a","b","c"],m=new Array(3),h=new Map,g=[];for(let _=0;_<l;_+=3){a?(c[0]=a.getX(_),c[1]=a.getX(_+1),c[2]=a.getX(_+2)):(c[0]=_,c[1]=_+1,c[2]=_+2);let{a:y,b:f,c:p}=Sr;if(y.fromBufferAttribute(o,c[0]),f.fromBufferAttribute(o,c[1]),p.fromBufferAttribute(o,c[2]),Sr.getNormal(Lo),m[0]=`${Math.round(y.x*s)},${Math.round(y.y*s)},${Math.round(y.z*s)}`,m[1]=`${Math.round(f.x*s)},${Math.round(f.y*s)},${Math.round(f.z*s)}`,m[2]=`${Math.round(p.x*s)},${Math.round(p.y*s)},${Math.round(p.z*s)}`,!(m[0]===m[1]||m[1]===m[2]||m[2]===m[0]))for(let T=0;T<3;T++){let C=(T+1)%3,A=m[T],w=m[C],b=Sr[u[T]],d=Sr[u[C]],S=`${A}_${w}`,N=`${w}_${A}`,R=h.get(N);R?(Lo.dot(R.normal)<=r&&(g.push(b.x,b.y,b.z),g.push(d.x,d.y,d.z)),h.set(N,null)):h.has(S)||h.set(S,{index0:c[T],index1:c[C],normal:Lo.clone()})}}for(let _ of h.values())if(_){let{index0:y,index1:f}=_;yr.fromBufferAttribute(o,y),Mr.fromBufferAttribute(o,f),g.push(yr.x,yr.y,yr.z),g.push(Mr.x,Mr.y,Mr.z)}this.setAttribute("position",new We(g,3))}}copy(t){return super.copy(t),this.parameters=Object.assign({},t.parameters),this}};var xi=class i extends Ye{constructor(t=1,e=1,n=1,s=1){super(),this.type="PlaneGeometry",this.parameters={width:t,height:e,widthSegments:n,heightSegments:s};let r=t/2,a=e/2,o=Math.floor(n),l=Math.floor(s),c=o+1,u=l+1,m=t/o,h=e/l,g=[],_=[],y=[],f=[];for(let p=0;p<u;p++){let T=p*h-a;for(let C=0;C<c;C++){let A=C*m-r;_.push(A,-T,0),y.push(0,0,1),f.push(C/o),f.push(1-p/l)}}for(let p=0;p<l;p++)for(let T=0;T<o;T++){let C=T+c*p,A=T+c*(p+1),w=T+1+c*(p+1),b=T+1+c*p;g.push(C,A,b),g.push(A,w,b)}this.setIndex(g),this.setAttribute("position",new We(_,3)),this.setAttribute("normal",new We(y,3)),this.setAttribute("uv",new We(f,2))}copy(t){return super.copy(t),this.parameters=Object.assign({},t.parameters),this}static fromJSON(t){return new i(t.width,t.height,t.widthSegments,t.heightSegments)}};function bi(i){let t={};for(let e in i){t[e]={};for(let n in i[e]){let s=i[e][n];if(hc(s))s.isRenderTargetTexture?(Dt("UniformsUtils: Textures of render targets cannot be cloned via cloneUniforms() or mergeUniforms()."),t[e][n]=null):t[e][n]=s.clone();else if(Array.isArray(s))if(hc(s[0])){let r=[];for(let a=0,o=s.length;a<o;a++)r[a]=s[a].clone();t[e][n]=r}else t[e][n]=s.slice();else t[e][n]=s}}return t}function ze(i){let t={};for(let e=0;e<i.length;e++){let n=bi(i[e]);for(let s in n)t[s]=n[s]}return t}function hc(i){return i&&(i.isColor||i.isMatrix3||i.isMatrix4||i.isVector2||i.isVector3||i.isVector4||i.isTexture||i.isQuaternion)}function lu(i){let t=[];for(let e=0;e<i.length;e++)t.push(i[e].clone());return t}function gl(i){let t=i.getRenderTarget();return t===null?i.outputColorSpace:t.isXRRenderTarget===!0?t.texture.colorSpace:qt.workingColorSpace}var jc={clone:bi,merge:ze},cu=`void main() {
	gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
}`,hu=`void main() {
	gl_FragColor = vec4( 1.0, 0.0, 0.0, 1.0 );
}`,en=class extends kn{constructor(t){super(),this.isShaderMaterial=!0,this.type="ShaderMaterial",this.defines={},this.uniforms={},this.uniformsGroups=[],this.vertexShader=cu,this.fragmentShader=hu,this.linewidth=1,this.wireframe=!1,this.wireframeLinewidth=1,this.fog=!1,this.lights=!1,this.clipping=!1,this.forceSinglePass=!0,this.extensions={clipCullDistance:!1,multiDraw:!1},this.defaultAttributeValues={color:[1,1,1],uv:[0,0],uv1:[0,0]},this.index0AttributeName=void 0,this.uniformsNeedUpdate=!1,this.glslVersion=null,t!==void 0&&this.setValues(t)}copy(t){return super.copy(t),this.fragmentShader=t.fragmentShader,this.vertexShader=t.vertexShader,this.uniforms=bi(t.uniforms),this.uniformsGroups=lu(t.uniformsGroups),this.defines=Object.assign({},t.defines),this.linewidth=t.linewidth,this.wireframe=t.wireframe,this.wireframeLinewidth=t.wireframeLinewidth,this.fog=t.fog,this.lights=t.lights,this.clipping=t.clipping,this.extensions=Object.assign({},t.extensions),this.glslVersion=t.glslVersion,this.defaultAttributeValues=Object.assign({},t.defaultAttributeValues),this.index0AttributeName=t.index0AttributeName,this.uniformsNeedUpdate=t.uniformsNeedUpdate,this}toJSON(t){let e=super.toJSON(t);e.glslVersion=this.glslVersion,e.uniforms={};for(let s in this.uniforms){let a=this.uniforms[s].value;a&&a.isTexture?e.uniforms[s]={type:"t",value:a.toJSON(t).uuid}:a&&a.isColor?e.uniforms[s]={type:"c",value:a.getHex()}:a&&a.isVector2?e.uniforms[s]={type:"v2",value:a.toArray()}:a&&a.isVector3?e.uniforms[s]={type:"v3",value:a.toArray()}:a&&a.isVector4?e.uniforms[s]={type:"v4",value:a.toArray()}:a&&a.isMatrix3?e.uniforms[s]={type:"m3",value:a.toArray()}:a&&a.isMatrix4?e.uniforms[s]={type:"m4",value:a.toArray()}:e.uniforms[s]={value:a}}Object.keys(this.defines).length>0&&(e.defines=this.defines),e.vertexShader=this.vertexShader,e.fragmentShader=this.fragmentShader,e.lights=this.lights,e.clipping=this.clipping;let n={};for(let s in this.extensions)this.extensions[s]===!0&&(n[s]=!0);return Object.keys(n).length>0&&(e.extensions=n),e}fromJSON(t,e){if(super.fromJSON(t,e),t.uniforms!==void 0)for(let n in t.uniforms){let s=t.uniforms[n];switch(this.uniforms[n]={},s.type){case"t":this.uniforms[n].value=e[s.value]||null;break;case"c":this.uniforms[n].value=new Jt().setHex(s.value);break;case"v2":this.uniforms[n].value=new Zt().fromArray(s.value);break;case"v3":this.uniforms[n].value=new U().fromArray(s.value);break;case"v4":this.uniforms[n].value=new pe().fromArray(s.value);break;case"m3":this.uniforms[n].value=new Bt().fromArray(s.value);break;case"m4":this.uniforms[n].value=new ce().fromArray(s.value);break;default:this.uniforms[n].value=s.value}}if(t.defines!==void 0&&(this.defines=t.defines),t.vertexShader!==void 0&&(this.vertexShader=t.vertexShader),t.fragmentShader!==void 0&&(this.fragmentShader=t.fragmentShader),t.glslVersion!==void 0&&(this.glslVersion=t.glslVersion),t.extensions!==void 0)for(let n in t.extensions)this.extensions[n]=t.extensions[n];return t.lights!==void 0&&(this.lights=t.lights),t.clipping!==void 0&&(this.clipping=t.clipping),this}},$r=class extends en{constructor(t){super(t),this.isRawShaderMaterial=!0,this.type="RawShaderMaterial"}};var Kr=class extends kn{constructor(t){super(),this.isMeshDepthMaterial=!0,this.type="MeshDepthMaterial",this.depthPacking=zc,this.map=null,this.alphaMap=null,this.displacementMap=null,this.displacementScale=1,this.displacementBias=0,this.wireframe=!1,this.wireframeLinewidth=1,this.setValues(t)}copy(t){return super.copy(t),this.depthPacking=t.depthPacking,this.map=t.map,this.alphaMap=t.alphaMap,this.displacementMap=t.displacementMap,this.displacementScale=t.displacementScale,this.displacementBias=t.displacementBias,this.wireframe=t.wireframe,this.wireframeLinewidth=t.wireframeLinewidth,this}},Qr=class extends kn{constructor(t){super(),this.isMeshDistanceMaterial=!0,this.type="MeshDistanceMaterial",this.map=null,this.alphaMap=null,this.displacementMap=null,this.displacementScale=1,this.displacementBias=0,this.setValues(t)}copy(t){return super.copy(t),this.map=t.map,this.alphaMap=t.alphaMap,this.displacementMap=t.displacementMap,this.displacementScale=t.displacementScale,this.displacementBias=t.displacementBias,this}};function Bi(i,t){return!i||i.constructor===t?i:typeof t.BYTES_PER_ELEMENT=="number"?new t(i):Array.prototype.slice.call(i)}function br(i){return i!==void 0&&i.inTangents!==void 0&&i.outTangents!==void 0}var ei=class{constructor(t,e,n,s){this.parameterPositions=t,this._cachedIndex=0,this.resultBuffer=s!==void 0?s:new e.constructor(n),this.sampleValues=e,this.valueSize=n,this.settings=null,this.DefaultSettings_={}}evaluate(t){let e=this.parameterPositions,n=this._cachedIndex,s=e[n],r=e[n-1];n:{t:{let a;e:{i:if(!(t<s)){for(let o=n+2;;){if(s===void 0){if(t<r)break i;return n=e.length,this._cachedIndex=n,this.copySampleValue_(n-1)}if(n===o)break;if(r=s,s=e[++n],t<s)break t}a=e.length;break e}if(!(t>=r)){let o=e[1];t<o&&(n=2,r=o);for(let l=n-2;;){if(r===void 0)return this._cachedIndex=0,this.copySampleValue_(0);if(n===l)break;if(s=r,r=e[--n-1],t>=r)break t}a=n,n=0;break e}break n}for(;n<a;){let o=n+a>>>1;t<e[o]?a=o:n=o+1}if(s=e[n],r=e[n-1],r===void 0)return this._cachedIndex=0,this.copySampleValue_(0);if(s===void 0)return n=e.length,this._cachedIndex=n,this.copySampleValue_(n-1)}this._cachedIndex=n,this.intervalChanged_(n,r,s)}return this.interpolate_(n,r,t,s)}getSettings_(){return this.settings||this.DefaultSettings_}copySampleValue_(t){let e=this.resultBuffer,n=this.sampleValues,s=this.valueSize,r=t*s;for(let a=0;a!==s;++a)e[a]=n[r+a];return e}interpolate_(){throw new Error("THREE.Interpolant: Call to abstract method.")}intervalChanged_(){}},jr=class extends ei{constructor(t,e,n,s){super(t,e,n,s),this._weightPrev=-0,this._offsetPrev=-0,this._weightNext=-0,this._offsetNext=-0,this.DefaultSettings_={endingStart:No,endingEnd:No}}intervalChanged_(t,e,n){let s=this.parameterPositions,r=t-2,a=t+1,o=s[r],l=s[a];if(o===void 0)switch(this.getSettings_().endingStart){case Uo:r=t,o=2*e-n;break;case Fo:r=s.length-2,o=e+s[r]-s[r+1];break;default:r=t,o=n}if(l===void 0)switch(this.getSettings_().endingEnd){case Uo:a=t,l=2*n-e;break;case Fo:a=1,l=n+s[1]-s[0];break;default:a=t-1,l=e}let c=(n-e)*.5,u=this.valueSize;this._weightPrev=c/(e-o),this._weightNext=c/(l-n),this._offsetPrev=r*u,this._offsetNext=a*u}interpolate_(t,e,n,s){let r=this.resultBuffer,a=this.sampleValues,o=this.valueSize,l=t*o,c=l-o,u=this._offsetPrev,m=this._offsetNext,h=this._weightPrev,g=this._weightNext,_=(n-e)/(s-e),y=_*_,f=y*_,p=-h*f+2*h*y-h*_,T=(1+h)*f+(-1.5-2*h)*y+(-.5+h)*_+1,C=(-1-g)*f+(1.5+g)*y+.5*_,A=g*f-g*y;for(let w=0;w!==o;++w)r[w]=p*a[u+w]+T*a[c+w]+C*a[l+w]+A*a[m+w];return r}},ta=class extends ei{constructor(t,e,n,s){super(t,e,n,s)}interpolate_(t,e,n,s){let r=this.resultBuffer,a=this.sampleValues,o=this.valueSize,l=t*o,c=l-o,u=(n-e)/(s-e),m=1-u;for(let h=0;h!==o;++h)r[h]=a[c+h]*m+a[l+h]*u;return r}},ea=class extends ei{constructor(t,e,n,s){super(t,e,n,s)}interpolate_(t){return this.copySampleValue_(t-1)}},na=class extends ei{interpolate_(t,e,n,s){let r=this.resultBuffer,a=this.sampleValues,o=this.valueSize,l=t*o,c=l-o,u=this.inTangents,m=this.outTangents;if(!u||!m){let _=(n-e)/(s-e),y=1-_;for(let f=0;f!==o;++f)r[f]=a[c+f]*y+a[l+f]*_;return r}let h=o*2,g=t-1;for(let _=0;_!==o;++_){let y=a[c+_],f=a[l+_],p=g*h+_*2,T=m[p],C=m[p+1],A=t*h+_*2,w=u[A],b=u[A+1],d=du(n,e,T,w,s);r[_]=th(d,y,C,b,f)}return r}};function th(i,t,e,n,s){let r=1-i;return r*r*r*t+3*r*r*i*e+3*r*i*i*n+i*i*i*s}function uu(i,t,e,n,s){let r=1-i;return 3*r*r*(e-t)+6*r*i*(n-e)+3*i*i*(s-n)}function du(i,t,e,n,s){let r=(i-t)/(s-t);for(let a=0;a<8;a++){let o=th(r,t,e,n,s)-i;if(Math.abs(o)<1e-10)break;let l=uu(r,t,e,n,s);if(Math.abs(l)<1e-10)break;r=Math.max(0,Math.min(1,r-o/l))}return r}var nn=class{constructor(t,e,n,s){if(t===void 0)throw new Error("THREE.KeyframeTrack: track name is undefined");if(e===void 0||e.length===0)throw new Error("THREE.KeyframeTrack: no keyframes in track named "+t);this.name=t,this.times=Bi(e,this.TimeBufferType),this.values=Bi(n,this.ValueBufferType),this.setInterpolation(s||this.DefaultInterpolation)}static toJSON(t){let e=t.constructor,n;if(e.toJSON!==this.toJSON)n=e.toJSON(t);else{n={name:t.name,times:Bi(t.times,Array),values:Bi(t.values,Array)};let s=t.getInterpolation();s!==t.DefaultInterpolation&&(n.interpolation=s),br(t.settings)&&(n.settings={inTangents:Bi(t.settings.inTangents,Array),outTangents:Bi(t.settings.outTangents,Array)})}return n.type=t.ValueTypeName,n}InterpolantFactoryMethodDiscrete(t){return new ea(this.times,this.values,this.getValueSize(),t)}InterpolantFactoryMethodLinear(t){return new ta(this.times,this.values,this.getValueSize(),t)}InterpolantFactoryMethodSmooth(t){return new jr(this.times,this.values,this.getValueSize(),t)}InterpolantFactoryMethodBezier(t){let e=new na(this.times,this.values,this.getValueSize(),t);return this.settings&&(e.inTangents=this.settings.inTangents,e.outTangents=this.settings.outTangents),e}setInterpolation(t){let e;switch(t){case hs:e=this.InterpolantFactoryMethodDiscrete;break;case zr:e=this.InterpolantFactoryMethodLinear;break;case wr:e=this.InterpolantFactoryMethodSmooth;break;case Do:e=this.InterpolantFactoryMethodBezier;break}if(e===void 0){let n="unsupported interpolation for "+this.ValueTypeName+" keyframe track named "+this.name;if(this.createInterpolant===void 0)if(t!==this.DefaultInterpolation)this.setInterpolation(this.DefaultInterpolation);else throw new Error(n);return Dt("KeyframeTrack:",n),this}return this.createInterpolant=e,this}getInterpolation(){switch(this.createInterpolant){case this.InterpolantFactoryMethodDiscrete:return hs;case this.InterpolantFactoryMethodLinear:return zr;case this.InterpolantFactoryMethodSmooth:return wr;case this.InterpolantFactoryMethodBezier:return Do}}getValueSize(){return this.values.length/this.times.length}shift(t){if(t!==0){let e=this.times;for(let n=0,s=e.length;n!==s;++n)e[n]+=t;br(this.settings)&&(uc(this.settings.inTangents,t),uc(this.settings.outTangents,t))}return this}scale(t){if(t!==1){let e=this.times;for(let n=0,s=e.length;n!==s;++n)e[n]*=t;br(this.settings)&&(dc(this.settings.inTangents,t),dc(this.settings.outTangents,t))}return this}trim(t,e){let n=this.times,s=n.length,r=0,a=s-1;for(;r!==s&&n[r]<t;)++r;for(;a!==-1&&n[a]>e;)--a;if(++a,r!==0||a!==s){r>=a&&(a=Math.max(a,1),r=a-1);let o=this.getValueSize();this.times=n.slice(r,a),this.values=this.values.slice(r*o,a*o)}return this}validate(){let t=!0,e=this.getValueSize();e-Math.floor(e)!==0&&(Nt("KeyframeTrack: Invalid value size in track.",this),t=!1);let n=this.times,s=this.values,r=n.length;r===0&&(Nt("KeyframeTrack: Track is empty.",this),t=!1);let a=null;for(let o=0;o!==r;o++){let l=n[o];if(typeof l=="number"&&isNaN(l)){Nt("KeyframeTrack: Time is not a valid number.",this,o,l),t=!1;break}if(a!==null&&a>l){Nt("KeyframeTrack: Out of order keys.",this,o,l,a),t=!1;break}a=l}if(s!==void 0&&zh(s))for(let o=0,l=s.length;o!==l;++o){let c=s[o];if(isNaN(c)){Nt("KeyframeTrack: Value is not a valid number.",this,o,c),t=!1;break}}return t}optimize(){let t=this.times.slice(),e=this.values.slice(),n=this.getValueSize(),s=this.getInterpolation()===wr,r=t.length-1,a=1;for(let o=1;o<r;++o){let l=!1,c=t[o],u=t[o+1];if(c!==u&&(o!==1||c!==t[0]))if(s)l=!0;else{let m=o*n,h=m-n,g=m+n;for(let _=0;_!==n;++_){let y=e[m+_];if(y!==e[h+_]||y!==e[g+_]){l=!0;break}}}if(l){if(o!==a){t[a]=t[o];let m=o*n,h=a*n;for(let g=0;g!==n;++g)e[h+g]=e[m+g]}++a}}if(r>0){t[a]=t[r];for(let o=r*n,l=a*n,c=0;c!==n;++c)e[l+c]=e[o+c];++a}return a!==t.length?(this.times=t.slice(0,a),this.values=e.slice(0,a*n)):(this.times=t,this.values=e),this}clone(){let t=this.times.slice(),e=this.values.slice(),n=this.constructor,s=new n(this.name,t,e);return s.createInterpolant=this.createInterpolant,br(this.settings)&&(s.settings={inTangents:this.settings.inTangents.slice(),outTangents:this.settings.outTangents.slice()}),s}};function uc(i,t){for(let e=0,n=i.length;e!==n;e+=2)i[e]+=t}function dc(i,t){for(let e=0,n=i.length;e!==n;e+=2)i[e]*=t}nn.prototype.ValueTypeName="";nn.prototype.TimeBufferType=Float32Array;nn.prototype.ValueBufferType=Float32Array;nn.prototype.DefaultInterpolation=zr;var ni=class extends nn{constructor(t,e,n){super(t,e,n)}};ni.prototype.ValueTypeName="bool";ni.prototype.ValueBufferType=Array;ni.prototype.DefaultInterpolation=hs;ni.prototype.InterpolantFactoryMethodLinear=void 0;ni.prototype.InterpolantFactoryMethodSmooth=void 0;var ia=class extends nn{constructor(t,e,n,s){super(t,e,n,s)}};ia.prototype.ValueTypeName="color";var sa=class extends nn{constructor(t,e,n,s){super(t,e,n,s)}};sa.prototype.ValueTypeName="number";var ra=class extends ei{constructor(t,e,n,s){super(t,e,n,s)}interpolate_(t,e,n,s){let r=this.resultBuffer,a=this.sampleValues,o=this.valueSize,l=(n-e)/(s-e),c=t*o;for(let u=c+o;c!==u;c+=4)Qe.slerpFlat(r,0,a,c-o,a,c,l);return r}},Es=class extends nn{constructor(t,e,n,s){super(t,e,n,s)}InterpolantFactoryMethodLinear(t){return new ra(this.times,this.values,this.getValueSize(),t)}};Es.prototype.ValueTypeName="quaternion";Es.prototype.InterpolantFactoryMethodSmooth=void 0;var ii=class extends nn{constructor(t,e,n){super(t,e,n)}};ii.prototype.ValueTypeName="string";ii.prototype.ValueBufferType=Array;ii.prototype.DefaultInterpolation=hs;ii.prototype.InterpolantFactoryMethodLinear=void 0;ii.prototype.InterpolantFactoryMethodSmooth=void 0;var aa=class extends nn{constructor(t,e,n,s){super(t,e,n,s)}};aa.prototype.ValueTypeName="vector";var oa=class{constructor(t,e,n){let s=this,r=!1,a=0,o=0,l,c=[];this.onStart=void 0,this.onLoad=t,this.onProgress=e,this.onError=n,this._abortController=null,this.itemStart=function(u){o++,r===!1&&s.onStart!==void 0&&s.onStart(u,a,o),r=!0},this.itemEnd=function(u){a++,s.onProgress!==void 0&&s.onProgress(u,a,o),a===o&&(r=!1,s.onLoad!==void 0&&s.onLoad())},this.itemError=function(u){s.onError!==void 0&&s.onError(u)},this.resolveURL=function(u){return u=u.normalize("NFC"),l?l(u):u},this.setURLModifier=function(u){return l=u,this},this.addHandler=function(u,m){return c.push(u,m),this},this.removeHandler=function(u){let m=c.indexOf(u);return m!==-1&&c.splice(m,2),this},this.getHandler=function(u){for(let m=0,h=c.length;m<h;m+=2){let g=c[m],_=c[m+1];if(g.global&&(g.lastIndex=0),g.test(u))return _}return null},this.abort=function(){return this.abortController.abort(),this._abortController=null,this}}get abortController(){return this._abortController||(this._abortController=new AbortController),this._abortController}},eh=new oa,la=class{constructor(t){this.manager=t!==void 0?t:eh,this.crossOrigin="anonymous",this.withCredentials=!1,this.path="",this.resourcePath="",this.requestHeader={},this.priority="auto",this.cache="default",typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}load(){}loadAsync(t,e){let n=this;return new Promise(function(s,r){n.load(t,s,e,r)})}parse(){}setCrossOrigin(t){return this.crossOrigin=t,this}setWithCredentials(t){return this.withCredentials=t,this}setPath(t){return this.path=t,this}setResourcePath(t){return this.resourcePath=t,this}setRequestHeader(t){return this.requestHeader=t,this}setPriority(t){return this.priority=t,this}setCache(t){return this.cache=t,this}abort(){return this}};la.DEFAULT_MATERIAL_NAME="__DEFAULT";var Tr=new U,Ar=new Qe,Tn=new U,ws=class extends cn{constructor(){super(),this.isCamera=!0,this.type="Camera",this.matrixWorldInverse=new ce,this.projectionMatrix=new ce,this.projectionMatrixInverse=new ce,this.coordinateSystem=ln,this._reversedDepth=!1}get reversedDepth(){return this._reversedDepth}copy(t,e){return super.copy(t,e),this.matrixWorldInverse.copy(t.matrixWorldInverse),this.projectionMatrix.copy(t.projectionMatrix),this.projectionMatrixInverse.copy(t.projectionMatrixInverse),this.coordinateSystem=t.coordinateSystem,this}getWorldDirection(t){return super.getWorldDirection(t).negate()}updateMatrixWorld(t){super.updateMatrixWorld(t),this.matrixWorld.decompose(Tr,Ar,Tn),Tn.x===1&&Tn.y===1&&Tn.z===1?this.matrixWorldInverse.copy(this.matrixWorld).invert():this.matrixWorldInverse.compose(Tr,Ar,Tn.set(1,1,1)).invert()}updateWorldMatrix(t,e,n=!1){let s=super.updateWorldMatrix(t,e,n);return this.matrixWorld.decompose(Tr,Ar,Tn),Tn.x===1&&Tn.y===1&&Tn.z===1?this.matrixWorldInverse.copy(this.matrixWorld).invert():this.matrixWorldInverse.compose(Tr,Ar,Tn.set(1,1,1)).invert(),s}clone(){return new this.constructor().copy(this)}},$n=new U,fc=new Zt,pc=new Zt,He=class extends ws{constructor(t=50,e=1,n=.1,s=2e3){super(),this.isPerspectiveCamera=!0,this.type="PerspectiveCamera",this.fov=t,this.zoom=1,this.near=n,this.far=s,this.focus=10,this.aspect=e,this.view=null,this.filmGauge=35,this.filmOffset=0,this.updateProjectionMatrix()}copy(t,e){return super.copy(t,e),this.fov=t.fov,this.zoom=t.zoom,this.near=t.near,this.far=t.far,this.focus=t.focus,this.aspect=t.aspect,this.view=t.view===null?null:Object.assign({},t.view),this.filmGauge=t.filmGauge,this.filmOffset=t.filmOffset,this}setFocalLength(t){let e=.5*this.getFilmHeight()/t;this.fov=kr*2*Math.atan(e),this.updateProjectionMatrix()}getFocalLength(){let t=Math.tan(Cr*.5*this.fov);return .5*this.getFilmHeight()/t}getEffectiveFOV(){return kr*2*Math.atan(Math.tan(Cr*.5*this.fov)/this.zoom)}getFilmWidth(){return this.filmGauge*Math.min(this.aspect,1)}getFilmHeight(){return this.filmGauge/Math.max(this.aspect,1)}getViewBounds(t,e,n){$n.set(-1,-1,.5).applyMatrix4(this.projectionMatrixInverse),e.set($n.x,$n.y).multiplyScalar(-t/$n.z),$n.set(1,1,.5).applyMatrix4(this.projectionMatrixInverse),n.set($n.x,$n.y).multiplyScalar(-t/$n.z)}getViewSize(t,e){return this.getViewBounds(t,fc,pc),e.subVectors(pc,fc)}setViewOffset(t,e,n,s,r,a){this.aspect=t/e,this.view===null&&(this.view={enabled:!0,fullWidth:1,fullHeight:1,offsetX:0,offsetY:0,width:1,height:1}),this.view.enabled=!0,this.view.fullWidth=t,this.view.fullHeight=e,this.view.offsetX=n,this.view.offsetY=s,this.view.width=r,this.view.height=a,this.updateProjectionMatrix()}clearViewOffset(){this.view!==null&&(this.view.enabled=!1),this.updateProjectionMatrix()}updateProjectionMatrix(){let t=this.near,e=t*Math.tan(Cr*.5*this.fov)/this.zoom,n=2*e,s=this.aspect*n,r=-.5*s,a=this.view;if(this.view!==null&&this.view.enabled){let l=a.fullWidth,c=a.fullHeight;r+=a.offsetX*s/l,e-=a.offsetY*n/c,s*=a.width/l,n*=a.height/c}let o=this.filmOffset;o!==0&&(r+=t*o/this.getFilmWidth()),this.projectionMatrix.makePerspective(r,r+s,e,e-n,t,this.far,this.coordinateSystem,this.reversedDepth),this.projectionMatrixInverse.copy(this.projectionMatrix).invert()}toJSON(t){let e=super.toJSON(t);return e.object.fov=this.fov,e.object.zoom=this.zoom,e.object.near=this.near,e.object.far=this.far,e.object.focus=this.focus,e.object.aspect=this.aspect,this.view!==null&&(e.object.view=Object.assign({},this.view)),e.object.filmGauge=this.filmGauge,e.object.filmOffset=this.filmOffset,e}};var ca=class extends ws{constructor(t=-1,e=1,n=1,s=-1,r=.1,a=2e3){super(),this.isOrthographicCamera=!0,this.type="OrthographicCamera",this.zoom=1,this.view=null,this.left=t,this.right=e,this.top=n,this.bottom=s,this.near=r,this.far=a,this.updateProjectionMatrix()}copy(t,e){return super.copy(t,e),this.left=t.left,this.right=t.right,this.top=t.top,this.bottom=t.bottom,this.near=t.near,this.far=t.far,this.zoom=t.zoom,this.view=t.view===null?null:Object.assign({},t.view),this}setViewOffset(t,e,n,s,r,a){this.view===null&&(this.view={enabled:!0,fullWidth:1,fullHeight:1,offsetX:0,offsetY:0,width:1,height:1}),this.view.enabled=!0,this.view.fullWidth=t,this.view.fullHeight=e,this.view.offsetX=n,this.view.offsetY=s,this.view.width=r,this.view.height=a,this.updateProjectionMatrix()}clearViewOffset(){this.view!==null&&(this.view.enabled=!1),this.updateProjectionMatrix()}updateProjectionMatrix(){let t=(this.right-this.left)/(2*this.zoom),e=(this.top-this.bottom)/(2*this.zoom),n=(this.right+this.left)/2,s=(this.top+this.bottom)/2,r=n-t,a=n+t,o=s+e,l=s-e;if(this.view!==null&&this.view.enabled){let c=(this.right-this.left)/this.view.fullWidth/this.zoom,u=(this.top-this.bottom)/this.view.fullHeight/this.zoom;r+=c*this.view.offsetX,a=r+c*this.view.width,o-=u*this.view.offsetY,l=o-u*this.view.height}this.projectionMatrix.makeOrthographic(r,a,o,l,this.near,this.far,this.coordinateSystem,this.reversedDepth),this.projectionMatrixInverse.copy(this.projectionMatrix).invert()}toJSON(t){let e=super.toJSON(t);return e.object.zoom=this.zoom,e.object.left=this.left,e.object.right=this.right,e.object.top=this.top,e.object.bottom=this.bottom,e.object.near=this.near,e.object.far=this.far,this.view!==null&&(e.object.view=Object.assign({},this.view)),e}};var zi=-90,ki=1,Ki=class extends cn{constructor(t,e,n){super(),this.type="CubeCamera",this.renderTarget=n,this.coordinateSystem=null,this.activeMipmapLevel=0;let s=new He(zi,ki,t,e);s.layers=this.layers,this.add(s);let r=new He(zi,ki,t,e);r.layers=this.layers,this.add(r);let a=new He(zi,ki,t,e);a.layers=this.layers,this.add(a);let o=new He(zi,ki,t,e);o.layers=this.layers,this.add(o);let l=new He(zi,ki,t,e);l.layers=this.layers,this.add(l);let c=new He(zi,ki,t,e);c.layers=this.layers,this.add(c)}updateCoordinateSystem(){let t=this.coordinateSystem,e=this.children.concat(),[n,s,r,a,o,l]=e;for(let c of e)this.remove(c);if(t===ln)n.up.set(0,1,0),n.lookAt(1,0,0),s.up.set(0,1,0),s.lookAt(-1,0,0),r.up.set(0,0,-1),r.lookAt(0,1,0),a.up.set(0,0,1),a.lookAt(0,-1,0),o.up.set(0,1,0),o.lookAt(0,0,1),l.up.set(0,1,0),l.lookAt(0,0,-1);else if(t===fs)n.up.set(0,-1,0),n.lookAt(-1,0,0),s.up.set(0,-1,0),s.lookAt(1,0,0),r.up.set(0,0,1),r.lookAt(0,1,0),a.up.set(0,0,-1),a.lookAt(0,-1,0),o.up.set(0,-1,0),o.lookAt(0,0,1),l.up.set(0,-1,0),l.lookAt(0,0,-1);else throw new Error("THREE.CubeCamera.updateCoordinateSystem(): Invalid coordinate system: "+t);for(let c of e)this.add(c),c.updateMatrixWorld()}update(t,e){this.parent===null&&this.updateMatrixWorld();let{renderTarget:n,activeMipmapLevel:s}=this;this.coordinateSystem!==t.coordinateSystem&&(this.coordinateSystem=t.coordinateSystem,this.updateCoordinateSystem());let[r,a,o,l,c,u]=this.children,m=t.getRenderTarget(),h=t.getActiveCubeFace(),g=t.getActiveMipmapLevel(),_=t.xr.enabled;t.xr.enabled=!1;let y=n.texture.mipmapsAutoUpdate;n.texture.mipmapsAutoUpdate=!1;let f=!1;t.isWebGLRenderer===!0?f=t.state.buffers.depth.getReversed():f=t.reversedDepthBuffer,t.setRenderTarget(n,0,s),f&&t.autoClear===!1&&t.clearDepth(),t.render(e,r),t.setRenderTarget(n,1,s),f&&t.autoClear===!1&&t.clearDepth(),t.render(e,a),t.setRenderTarget(n,2,s),f&&t.autoClear===!1&&t.clearDepth(),t.render(e,o),t.setRenderTarget(n,3,s),f&&t.autoClear===!1&&t.clearDepth(),t.render(e,l),t.setRenderTarget(n,4,s),f&&t.autoClear===!1&&t.clearDepth(),t.render(e,c),n.texture.mipmapsAutoUpdate=y,t.setRenderTarget(n,5,s),f&&t.autoClear===!1&&t.clearDepth(),t.render(e,u),t.setRenderTarget(m,h,g),t.xr.enabled=_,n.texture.needsPMREMUpdate=!0}},ha=class extends He{constructor(t=[]){super(),this.isArrayCamera=!0,this.isMultiViewCamera=!1,this.cameras=t,this.perCameraFrustumCulled=!1}};var _l="\\[\\]\\.:\\/",fu=new RegExp("["+_l+"]","g"),xl="[^"+_l+"]",pu="[^"+_l.replace("\\.","")+"]",mu=/((?:WC+[\/:])*)/.source.replace("WC",xl),gu=/(WCOD+)?/.source.replace("WCOD",pu),_u=/(?:\.(WC+)(?:\[(.+)\])?)?/.source.replace("WC",xl),xu=/\.(WC+)(?:\[(.+)\])?/.source.replace("WC",xl),vu=new RegExp("^"+mu+gu+_u+xu+"$"),yu=["material","materials","bones","map"],Er=["__proto__","constructor","prototype"],Bo=class{constructor(t,e,n){let s=n||fe.parseTrackName(e);this._targetGroup=t,this._bindings=t.subscribe_(e,s)}getValue(t,e){this.bind();let n=this._targetGroup.nCachedObjects_,s=this._bindings[n];s!==void 0&&s.getValue(t,e)}setValue(t,e){let n=this._bindings;for(let s=this._targetGroup.nCachedObjects_,r=n.length;s!==r;++s)n[s].setValue(t,e)}bind(){let t=this._bindings;for(let e=this._targetGroup.nCachedObjects_,n=t.length;e!==n;++e)t[e].bind()}unbind(){let t=this._bindings;for(let e=this._targetGroup.nCachedObjects_,n=t.length;e!==n;++e)t[e].unbind()}},fe=class i{constructor(t,e,n){this.path=e,this.parsedPath=n||i.parseTrackName(e),this.node=i.findNode(t,this.parsedPath.nodeName),this.rootNode=t,this.getValue=this._getValue_unbound,this.setValue=this._setValue_unbound}static create(t,e,n){return t&&t.isAnimationObjectGroup?new i.Composite(t,e,n):new i(t,e,n)}static sanitizeNodeName(t){return t.replace(/\s/g,"_").replace(fu,"")}static parseTrackName(t){let e=vu.exec(t);if(e===null)throw new Error("THREE.PropertyBinding: Cannot parse trackName: "+t);let n={nodeName:e[2],objectName:e[3],objectIndex:e[4],propertyName:e[5],propertyIndex:e[6]},s=n.nodeName&&n.nodeName.lastIndexOf(".");if(s!==void 0&&s!==-1){let r=n.nodeName.substring(s+1);yu.indexOf(r)!==-1&&(n.nodeName=n.nodeName.substring(0,s),n.objectName=r)}if(n.propertyName===null||n.propertyName.length===0)throw new Error("THREE.PropertyBinding: can not parse propertyName from trackName: "+t);return n}static findNode(t,e){if(e===void 0||e===""||e==="."||e===-1||e===t.name||e===t.uuid)return t;if(t.skeleton){let n=t.skeleton.getBoneByName(e);if(n!==void 0)return n}if(t.children){let n=function(r){for(let a=0;a<r.length;a++){let o=r[a];if(o.name===e||o.uuid===e)return o;let l=n(o.children);if(l)return l}return null},s=n(t.children);if(s)return s}return null}_getValue_unavailable(){}_setValue_unavailable(){}_getValue_direct(t,e){t[e]=this.targetObject[this.propertyName]}_getValue_array(t,e){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)t[e++]=n[s]}_getValue_arrayElement(t,e){t[e]=this.resolvedProperty[this.propertyIndex]}_getValue_toArray(t,e){this.resolvedProperty.toArray(t,e)}_setValue_direct(t,e){this.targetObject[this.propertyName]=t[e]}_setValue_direct_setNeedsUpdate(t,e){this.targetObject[this.propertyName]=t[e],this.targetObject.needsUpdate=!0}_setValue_direct_setMatrixWorldNeedsUpdate(t,e){this.targetObject[this.propertyName]=t[e],this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_array(t,e){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=t[e++]}_setValue_array_setNeedsUpdate(t,e){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=t[e++];this.targetObject.needsUpdate=!0}_setValue_array_setMatrixWorldNeedsUpdate(t,e){let n=this.resolvedProperty;for(let s=0,r=n.length;s!==r;++s)n[s]=t[e++];this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_arrayElement(t,e){this.resolvedProperty[this.propertyIndex]=t[e]}_setValue_arrayElement_setNeedsUpdate(t,e){this.resolvedProperty[this.propertyIndex]=t[e],this.targetObject.needsUpdate=!0}_setValue_arrayElement_setMatrixWorldNeedsUpdate(t,e){this.resolvedProperty[this.propertyIndex]=t[e],this.targetObject.matrixWorldNeedsUpdate=!0}_setValue_fromArray(t,e){this.resolvedProperty.fromArray(t,e)}_setValue_fromArray_setNeedsUpdate(t,e){this.resolvedProperty.fromArray(t,e),this.targetObject.needsUpdate=!0}_setValue_fromArray_setMatrixWorldNeedsUpdate(t,e){this.resolvedProperty.fromArray(t,e),this.targetObject.matrixWorldNeedsUpdate=!0}_getValue_unbound(t,e){this.bind(),this.getValue(t,e)}_setValue_unbound(t,e){this.bind(),this.setValue(t,e)}bind(){let t=this.node,e=this.parsedPath,n=e.objectName,s=e.propertyName,r=e.propertyIndex;if(t||(t=i.findNode(this.rootNode,e.nodeName),this.node=t),this.getValue=this._getValue_unavailable,this.setValue=this._setValue_unavailable,!t){Dt("PropertyBinding: No target node found for track: "+this.path+".");return}if(Er.includes(n)||Er.includes(e.objectIndex)||Er.includes(s)||Er.includes(r)){Nt("PropertyBinding: Can not bind to unsafe property for track: "+this.path+".");return}if(n){let c=e.objectIndex;switch(n){case"materials":if(!t.material){Nt("PropertyBinding: Can not bind to material as node does not have a material.",this);return}if(!t.material.materials){Nt("PropertyBinding: Can not bind to material.materials as node.material does not have a materials array.",this);return}t=t.material.materials;break;case"bones":if(!t.skeleton){Nt("PropertyBinding: Can not bind to bones as node does not have a skeleton.",this);return}t=t.skeleton.bones;for(let u=0;u<t.length;u++)if(t[u].name===c){c=u;break}break;case"map":if("map"in t){t=t.map;break}if(!t.material){Nt("PropertyBinding: Can not bind to material as node does not have a material.",this);return}if(!t.material.map){Nt("PropertyBinding: Can not bind to material.map as node.material does not have a map.",this);return}t=t.material.map;break;default:if(t[n]===void 0){Nt("PropertyBinding: Can not bind to objectName of node undefined.",this);return}t=t[n]}if(c!==void 0){if(t[c]===void 0){Nt("PropertyBinding: Trying to bind to objectIndex of objectName, but is undefined.",this,t);return}t=t[c]}}let a=t[s];if(a===void 0){let c=e.nodeName;Nt("PropertyBinding: Trying to update property for track: "+c+"."+s+" but it wasn't found.",t);return}let o=this.Versioning.None;this.targetObject=t,t.isMaterial===!0?o=this.Versioning.NeedsUpdate:t.isObject3D===!0&&(o=this.Versioning.MatrixWorldNeedsUpdate);let l=this.BindingType.Direct;if(r!==void 0){if(s==="morphTargetInfluences"){if(!t.geometry){Nt("PropertyBinding: Can not bind to morphTargetInfluences because node does not have a geometry.",this);return}if(!t.geometry.morphAttributes){Nt("PropertyBinding: Can not bind to morphTargetInfluences because node does not have a geometry.morphAttributes.",this);return}t.morphTargetDictionary[r]!==void 0&&(r=t.morphTargetDictionary[r])}if(a[r]===void 0){Nt("PropertyBinding: Trying to update property index for track: "+this.path+" but it wasn't found.",t);return}l=this.BindingType.ArrayElement,this.resolvedProperty=a,this.propertyIndex=r}else a.fromArray!==void 0&&a.toArray!==void 0?(l=this.BindingType.HasFromToArray,this.resolvedProperty=a):Array.isArray(a)?(l=this.BindingType.EntireArray,this.resolvedProperty=a):this.propertyName=s;this.getValue=this.GetterByBindingType[l],this.setValue=this.SetterByBindingTypeAndVersioning[l][o]}unbind(){this.node=null,this.getValue=this._getValue_unbound,this.setValue=this._setValue_unbound}};fe.Composite=Bo;fe.prototype.BindingType={Direct:0,EntireArray:1,ArrayElement:2,HasFromToArray:3};fe.prototype.Versioning={None:0,NeedsUpdate:1,MatrixWorldNeedsUpdate:2};fe.prototype.GetterByBindingType=[fe.prototype._getValue_direct,fe.prototype._getValue_array,fe.prototype._getValue_arrayElement,fe.prototype._getValue_toArray];fe.prototype.SetterByBindingTypeAndVersioning=[[fe.prototype._setValue_direct,fe.prototype._setValue_direct_setNeedsUpdate,fe.prototype._setValue_direct_setMatrixWorldNeedsUpdate],[fe.prototype._setValue_array,fe.prototype._setValue_array_setNeedsUpdate,fe.prototype._setValue_array_setMatrixWorldNeedsUpdate],[fe.prototype._setValue_arrayElement,fe.prototype._setValue_arrayElement_setNeedsUpdate,fe.prototype._setValue_arrayElement_setMatrixWorldNeedsUpdate],[fe.prototype._setValue_fromArray,fe.prototype._setValue_fromArray_setNeedsUpdate,fe.prototype._setValue_fromArray_setMatrixWorldNeedsUpdate]];var xg=new Float32Array(1);var Tl=class Tl{constructor(t,e,n,s){this.elements=[1,0,0,1],t!==void 0&&this.set(t,e,n,s)}identity(){return this.set(1,0,0,1),this}fromArray(t,e=0){for(let n=0;n<4;n++)this.elements[n]=t[n+e];return this}set(t,e,n,s){let r=this.elements;return r[0]=t,r[2]=e,r[1]=n,r[3]=s,this}};Tl.prototype.isMatrix2=!0;var zo=Tl;function vl(i,t,e,n){let s=Mu(n);switch(e){case al:return i*t;case ll:return i*t/s.components*s.byteLength;case ga:return i*t/s.components*s.byteLength;case ai:return i*t*2/s.components*s.byteLength;case _a:return i*t*2/s.components*s.byteLength;case ol:return i*t*3/s.components*s.byteLength;case vn:return i*t*4/s.components*s.byteLength;case xa:return i*t*4/s.components*s.byteLength;case Ps:case Ls:return Math.floor((i+3)/4)*Math.floor((t+3)/4)*8;case Ds:case Ns:return Math.floor((i+3)/4)*Math.floor((t+3)/4)*16;case ya:case Sa:return Math.max(i,16)*Math.max(t,8)/4;case va:case Ma:return Math.max(i,8)*Math.max(t,8)/2;case ba:case Ta:case Ea:case wa:return Math.floor((i+3)/4)*Math.floor((t+3)/4)*8;case Aa:case Us:case Ra:return Math.floor((i+3)/4)*Math.floor((t+3)/4)*16;case Ca:return Math.floor((i+3)/4)*Math.floor((t+3)/4)*16;case Ia:return Math.floor((i+4)/5)*Math.floor((t+3)/4)*16;case Pa:return Math.floor((i+4)/5)*Math.floor((t+4)/5)*16;case La:return Math.floor((i+5)/6)*Math.floor((t+4)/5)*16;case Da:return Math.floor((i+5)/6)*Math.floor((t+5)/6)*16;case Na:return Math.floor((i+7)/8)*Math.floor((t+4)/5)*16;case Ua:return Math.floor((i+7)/8)*Math.floor((t+5)/6)*16;case Fa:return Math.floor((i+7)/8)*Math.floor((t+7)/8)*16;case Oa:return Math.floor((i+9)/10)*Math.floor((t+4)/5)*16;case Ba:return Math.floor((i+9)/10)*Math.floor((t+5)/6)*16;case za:return Math.floor((i+9)/10)*Math.floor((t+7)/8)*16;case ka:return Math.floor((i+9)/10)*Math.floor((t+9)/10)*16;case Va:return Math.floor((i+11)/12)*Math.floor((t+9)/10)*16;case Ga:return Math.floor((i+11)/12)*Math.floor((t+11)/12)*16;case Ha:case Wa:case Xa:return Math.ceil(i/4)*Math.ceil(t/4)*16;case qa:case Ya:return Math.ceil(i/4)*Math.ceil(t/4)*8;case Fs:case Za:return Math.ceil(i/4)*Math.ceil(t/4)*16}throw new Error(`Unable to determine texture byte length for ${e} format.`)}function Mu(i){switch(i){case rn:case nl:return{byteLength:1,components:1};case ts:case il:case xn:return{byteLength:2,components:1};case pa:case ma:return{byteLength:2,components:4};case _n:case fa:case hn:return{byteLength:4,components:1};case sl:case rl:return{byteLength:4,components:3}}throw new Error(`THREE.TextureUtils: Unknown texture type ${i}.`)}typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("register",{detail:{revision:"188"}}));typeof window<"u"&&(window.__THREE__?Dt("WARNING: Multiple instances of Three.js being imported."):window.__THREE__="188");function bh(){let i=null,t=!1,e=null,n=null;function s(r,a){n=i.requestAnimationFrame(s),e(r,a)}return{start:function(){t!==!0&&e!==null&&i!==null&&(n=i.requestAnimationFrame(s),t=!0)},stop:function(){i!==null&&i.cancelAnimationFrame(n),t=!1},setAnimationLoop:function(r){e=r},setContext:function(r){i=r}}}function bu(i){let t=new WeakMap;function e(l,c){let u=l.array,m=l.usage,h=u.byteLength,g=i.createBuffer();i.bindBuffer(c,g),i.bufferData(c,u,m),l.onUploadCallback();let _;if(u instanceof Float32Array)_=i.FLOAT;else if(typeof Float16Array<"u"&&u instanceof Float16Array)_=i.HALF_FLOAT;else if(u instanceof Uint16Array)_=i.UNSIGNED_SHORT;else if(u instanceof Int16Array)_=i.SHORT;else if(u instanceof Uint32Array)_=i.UNSIGNED_INT;else if(u instanceof Int32Array)_=i.INT;else if(u instanceof Int8Array)_=i.BYTE;else if(u instanceof Uint8Array)_=i.UNSIGNED_BYTE;else if(u instanceof Uint8ClampedArray)_=i.UNSIGNED_BYTE;else throw new Error("THREE.WebGLAttributes: Unsupported buffer data format: "+u);return{buffer:g,type:_,bytesPerElement:u.BYTES_PER_ELEMENT,version:l.version,size:h}}function n(l,c,u){let m=c.array,h=c.updateRanges;if(i.bindBuffer(u,l),h.length===0)i.bufferSubData(u,0,m);else{h.sort(s);let g=0;for(let _=1;_<h.length;_++){let y=h[g],f=h[_];f.start<=y.start+y.count+1?y.count=Math.max(y.count,f.start+f.count-y.start):(++g,h[g]=f)}h.length=g+1;for(let _=0,y=h.length;_<y;_++){let f=h[_];i.bufferSubData(u,f.start*m.BYTES_PER_ELEMENT,m,f.start,f.count)}c.clearUpdateRanges()}c.onUploadCallback()}function s(l,c){return l.start-c.start}function r(l){return l.isInterleavedBufferAttribute&&(l=l.data),t.get(l)}function a(l){l.isInterleavedBufferAttribute&&(l=l.data);let c=t.get(l);c&&(i.deleteBuffer(c.buffer),t.delete(l))}function o(l,c){if(l.isInterleavedBufferAttribute&&(l=l.data),l.isGLBufferAttribute){let m=t.get(l);(!m||m.version<l.version)&&t.set(l,{buffer:l.buffer,type:l.type,bytesPerElement:l.elementSize,version:l.version});return}let u=t.get(l);if(u===void 0)t.set(l,e(l,c));else if(u.version<l.version){if(u.size!==l.array.byteLength)throw new Error("THREE.WebGLAttributes: The size of the buffer attribute's array buffer does not match the original size. Resizing buffer attributes is not supported.");n(u.buffer,l,c),u.version=l.version}}return{get:r,remove:a,update:o}}var Tu=`#ifdef USE_ALPHAHASH
	if ( diffuseColor.a < getAlphaHashThreshold( vPosition ) ) discard;
#endif`,Au=`#ifdef USE_ALPHAHASH
	const float ALPHA_HASH_SCALE = 0.05;
	float hash2D( vec2 value ) {
		return fract( 1.0e4 * sin( 17.0 * value.x + 0.1 * value.y ) * ( 0.1 + abs( sin( 13.0 * value.y + value.x ) ) ) );
	}
	float hash3D( vec3 value ) {
		return hash2D( vec2( hash2D( value.xy ), value.z ) );
	}
	float getAlphaHashThreshold( vec3 position ) {
		float maxDeriv = max(
			length( dFdx( position.xyz ) ),
			length( dFdy( position.xyz ) )
		);
		float pixScale = 1.0 / ( ALPHA_HASH_SCALE * maxDeriv );
		vec2 pixScales = vec2(
			exp2( floor( log2( pixScale ) ) ),
			exp2( ceil( log2( pixScale ) ) )
		);
		vec2 alpha = vec2(
			hash3D( floor( pixScales.x * position.xyz ) ),
			hash3D( floor( pixScales.y * position.xyz ) )
		);
		float lerpFactor = fract( log2( pixScale ) );
		float x = ( 1.0 - lerpFactor ) * alpha.x + lerpFactor * alpha.y;
		float a = min( lerpFactor, 1.0 - lerpFactor );
		vec3 cases = vec3(
			x * x / ( 2.0 * a * ( 1.0 - a ) ),
			( x - 0.5 * a ) / ( 1.0 - a ),
			1.0 - ( ( 1.0 - x ) * ( 1.0 - x ) / ( 2.0 * a * ( 1.0 - a ) ) )
		);
		float threshold = ( x < ( 1.0 - a ) )
			? ( ( x < a ) ? cases.x : cases.y )
			: cases.z;
		return clamp( threshold , 1.0e-6, 1.0 );
	}
#endif`,Eu=`#ifdef USE_ALPHAMAP
	diffuseColor.a *= texture2D( alphaMap, vAlphaMapUv ).g;
#endif`,wu=`#ifdef USE_ALPHAMAP
	uniform sampler2D alphaMap;
#endif`,Ru=`#ifdef USE_ALPHATEST
	#ifdef ALPHA_TO_COVERAGE
	diffuseColor.a = smoothstep( alphaTest, alphaTest + fwidth( diffuseColor.a ), diffuseColor.a );
	if ( diffuseColor.a == 0.0 ) discard;
	#else
	if ( diffuseColor.a < alphaTest ) discard;
	#endif
#endif`,Cu=`#ifdef USE_ALPHATEST
	uniform float alphaTest;
#endif`,Iu=`#ifdef USE_AOMAP
	float ambientOcclusion = ( texture2D( aoMap, vAoMapUv ).r - 1.0 ) * aoMapIntensity + 1.0;
	#if defined( STANDARD )
		reflectedLight.indirectDiffuse *= computeMultiBounceOcclusion( ambientOcclusion, material.diffuseContribution );
	#else
		reflectedLight.indirectDiffuse *= ambientOcclusion;
	#endif
	#if defined( USE_CLEARCOAT ) 
		clearcoatSpecularIndirect *= computeSpecularOcclusion( saturate( dot( geometryClearcoatNormal, geometryViewDir ) ), ambientOcclusion, material.clearcoatRoughness );
	#endif
	#if defined( USE_SHEEN ) 
		sheenSpecularIndirect *= ambientOcclusion;
	#endif
	#if defined( STANDARD )
		float dotNV = saturate( dot( geometryNormal, geometryViewDir ) );
		float specularOcclusion = computeSpecularOcclusion( dotNV, ambientOcclusion, material.roughness );
		reflectedLight.indirectSpecular *= computeMultiBounceOcclusion( specularOcclusion, material.specularColorBlended );
	#endif
#endif`,Pu=`#ifdef USE_AOMAP
	uniform sampler2D aoMap;
	uniform float aoMapIntensity;
#endif`,Lu=`#ifdef USE_BATCHING
	#if ! defined( GL_ANGLE_multi_draw )
	#define gl_DrawID _gl_DrawID
	uniform int _gl_DrawID;
	#endif
	uniform highp sampler2D batchingTexture;
	uniform highp usampler2D batchingIdTexture;
	mat4 getBatchingMatrix( const in float i ) {
		int size = textureSize( batchingTexture, 0 ).x;
		int j = int( i ) * 4;
		int x = j % size;
		int y = j / size;
		vec4 v1 = texelFetch( batchingTexture, ivec2( x, y ), 0 );
		vec4 v2 = texelFetch( batchingTexture, ivec2( x + 1, y ), 0 );
		vec4 v3 = texelFetch( batchingTexture, ivec2( x + 2, y ), 0 );
		vec4 v4 = texelFetch( batchingTexture, ivec2( x + 3, y ), 0 );
		return mat4( v1, v2, v3, v4 );
	}
	float getIndirectIndex( const in int i ) {
		int size = textureSize( batchingIdTexture, 0 ).x;
		int x = i % size;
		int y = i / size;
		return float( texelFetch( batchingIdTexture, ivec2( x, y ), 0 ).r );
	}
#endif
#ifdef USE_BATCHING_COLOR
	uniform sampler2D batchingColorTexture;
	vec4 getBatchingColor( const in float i ) {
		int size = textureSize( batchingColorTexture, 0 ).x;
		int j = int( i );
		int x = j % size;
		int y = j / size;
		return texelFetch( batchingColorTexture, ivec2( x, y ), 0 );
	}
#endif`,Du=`#ifdef USE_BATCHING
	mat4 batchingMatrix = getBatchingMatrix( getIndirectIndex( gl_DrawID ) );
#endif`,Nu=`vec3 transformed = vec3( position );
#ifdef USE_ALPHAHASH
	vPosition = vec3( position );
#endif`,Uu=`vec3 objectNormal = vec3( normal );
#ifdef USE_TANGENT
	vec3 objectTangent = vec3( tangent.xyz );
#endif`,Fu=`float G_BlinnPhong_Implicit( ) {
	return 0.25;
}
float D_BlinnPhong( const in float shininess, const in float dotNH ) {
	return RECIPROCAL_PI * ( shininess * 0.5 + 1.0 ) * pow( dotNH, shininess );
}
vec3 BRDF_BlinnPhong( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in vec3 specularColor, const in float shininess ) {
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNH = saturate( dot( normal, halfDir ) );
	float dotVH = saturate( dot( viewDir, halfDir ) );
	vec3 F = F_Schlick( specularColor, 1.0, dotVH );
	float G = G_BlinnPhong_Implicit( );
	float D = D_BlinnPhong( shininess, dotNH );
	return F * ( G * D );
} // validated`,Ou=`#ifdef USE_IRIDESCENCE
	const mat3 XYZ_TO_REC709 = mat3(
		 3.2404542, -0.9692660,  0.0556434,
		-1.5371385,  1.8760108, -0.2040259,
		-0.4985314,  0.0415560,  1.0572252
	);
	vec3 Fresnel0ToIor( vec3 fresnel0 ) {
		vec3 sqrtF0 = sqrt( fresnel0 );
		return ( vec3( 1.0 ) + sqrtF0 ) / ( vec3( 1.0 ) - sqrtF0 );
	}
	vec3 IorToFresnel0( vec3 transmittedIor, float incidentIor ) {
		return pow2( ( transmittedIor - vec3( incidentIor ) ) / ( transmittedIor + vec3( incidentIor ) ) );
	}
	float IorToFresnel0( float transmittedIor, float incidentIor ) {
		return pow2( ( transmittedIor - incidentIor ) / ( transmittedIor + incidentIor ));
	}
	vec3 evalSensitivity( float OPD, vec3 shift ) {
		float phase = 2.0 * PI * OPD * 1.0e-9;
		vec3 val = vec3( 5.4856e-13, 4.4201e-13, 5.2481e-13 );
		vec3 pos = vec3( 1.6810e+06, 1.7953e+06, 2.2084e+06 );
		vec3 var = vec3( 4.3278e+09, 9.3046e+09, 6.6121e+09 );
		vec3 xyz = val * sqrt( 2.0 * PI * var ) * cos( pos * phase + shift ) * exp( - pow2( phase ) * var );
		xyz.x += 9.7470e-14 * sqrt( 2.0 * PI * 4.5282e+09 ) * cos( 2.2399e+06 * phase + shift[ 0 ] ) * exp( - 4.5282e+09 * pow2( phase ) );
		xyz /= 1.0685e-7;
		vec3 rgb = XYZ_TO_REC709 * xyz;
		return rgb;
	}
	vec3 evalIridescence( float outsideIOR, float eta2, float cosTheta1, float thinFilmThickness, vec3 baseF0 ) {
		vec3 I;
		float iridescenceIOR = mix( outsideIOR, eta2, smoothstep( 0.0, 0.03, thinFilmThickness ) );
		float sinTheta2Sq = pow2( outsideIOR / iridescenceIOR ) * ( 1.0 - pow2( cosTheta1 ) );
		float cosTheta2Sq = 1.0 - sinTheta2Sq;
		if ( cosTheta2Sq < 0.0 ) {
			return vec3( 1.0 );
		}
		float cosTheta2 = sqrt( cosTheta2Sq );
		float R0 = IorToFresnel0( iridescenceIOR, outsideIOR );
		float R12 = F_Schlick( R0, 1.0, cosTheta1 );
		float T121 = 1.0 - R12;
		float phi12 = 0.0;
		if ( iridescenceIOR < outsideIOR ) phi12 = PI;
		float phi21 = PI - phi12;
		vec3 baseIOR = Fresnel0ToIor( clamp( baseF0, 0.0, 0.9999 ) );		vec3 R1 = IorToFresnel0( baseIOR, iridescenceIOR );
		vec3 R23 = F_Schlick( R1, 1.0, cosTheta2 );
		vec3 phi23 = vec3( 0.0 );
		if ( baseIOR[ 0 ] < iridescenceIOR ) phi23[ 0 ] = PI;
		if ( baseIOR[ 1 ] < iridescenceIOR ) phi23[ 1 ] = PI;
		if ( baseIOR[ 2 ] < iridescenceIOR ) phi23[ 2 ] = PI;
		float OPD = 2.0 * iridescenceIOR * thinFilmThickness * cosTheta2;
		vec3 phi = vec3( phi21 ) + phi23;
		vec3 R123 = clamp( R12 * R23, 1e-5, 0.9999 );
		vec3 r123 = sqrt( R123 );
		vec3 Rs = pow2( T121 ) * R23 / ( vec3( 1.0 ) - R123 );
		vec3 C0 = R12 + Rs;
		I = C0;
		vec3 Cm = Rs - T121;
		for ( int m = 1; m <= 2; ++ m ) {
			Cm *= r123;
			vec3 Sm = 2.0 * evalSensitivity( float( m ) * OPD, float( m ) * phi );
			I += Cm * Sm;
		}
		return max( I, vec3( 0.0 ) );
	}
#endif`,Bu=`#ifdef USE_BUMPMAP
	uniform sampler2D bumpMap;
	uniform float bumpScale;
	vec2 dHdxy_fwd() {
		vec2 dSTdx = dFdx( vBumpMapUv );
		vec2 dSTdy = dFdy( vBumpMapUv );
		float Hll = bumpScale * texture2D( bumpMap, vBumpMapUv ).x;
		float dBx = bumpScale * texture2D( bumpMap, vBumpMapUv + dSTdx ).x - Hll;
		float dBy = bumpScale * texture2D( bumpMap, vBumpMapUv + dSTdy ).x - Hll;
		return vec2( dBx, dBy );
	}
	vec3 perturbNormalArb( vec3 surf_pos, vec3 surf_norm, vec2 dHdxy, float faceDirection ) {
		vec3 vSigmaX = normalize( dFdx( surf_pos.xyz ) );
		vec3 vSigmaY = normalize( dFdy( surf_pos.xyz ) );
		vec3 vN = surf_norm;
		vec3 R1 = cross( vSigmaY, vN );
		vec3 R2 = cross( vN, vSigmaX );
		float fDet = dot( vSigmaX, R1 ) * faceDirection;
		vec3 vGrad = sign( fDet ) * ( dHdxy.x * R1 + dHdxy.y * R2 );
		return normalize( abs( fDet ) * surf_norm - vGrad );
	}
#endif`,zu=`#if NUM_CLIPPING_PLANES > 0
	vec4 plane;
	#ifdef ALPHA_TO_COVERAGE
		float distanceToPlane, distanceGradient;
		float clipOpacity = 1.0;
		#pragma unroll_loop_start
		for ( int i = 0; i < UNION_CLIPPING_PLANES; i ++ ) {
			plane = clippingPlanes[ i ];
			distanceToPlane = - dot( vClipPosition, plane.xyz ) + plane.w;
			distanceGradient = fwidth( distanceToPlane ) / 2.0;
			clipOpacity *= smoothstep( - distanceGradient, distanceGradient, distanceToPlane );
			if ( clipOpacity == 0.0 ) discard;
		}
		#pragma unroll_loop_end
		#if UNION_CLIPPING_PLANES < NUM_CLIPPING_PLANES
			float unionClipOpacity = 1.0;
			#pragma unroll_loop_start
			for ( int i = UNION_CLIPPING_PLANES; i < NUM_CLIPPING_PLANES; i ++ ) {
				plane = clippingPlanes[ i ];
				distanceToPlane = - dot( vClipPosition, plane.xyz ) + plane.w;
				distanceGradient = fwidth( distanceToPlane ) / 2.0;
				unionClipOpacity *= 1.0 - smoothstep( - distanceGradient, distanceGradient, distanceToPlane );
			}
			#pragma unroll_loop_end
			clipOpacity *= 1.0 - unionClipOpacity;
		#endif
		diffuseColor.a *= clipOpacity;
		if ( diffuseColor.a == 0.0 ) discard;
	#else
		#pragma unroll_loop_start
		for ( int i = 0; i < UNION_CLIPPING_PLANES; i ++ ) {
			plane = clippingPlanes[ i ];
			if ( dot( vClipPosition, plane.xyz ) > plane.w ) discard;
		}
		#pragma unroll_loop_end
		#if UNION_CLIPPING_PLANES < NUM_CLIPPING_PLANES
			bool clipped = true;
			#pragma unroll_loop_start
			for ( int i = UNION_CLIPPING_PLANES; i < NUM_CLIPPING_PLANES; i ++ ) {
				plane = clippingPlanes[ i ];
				clipped = ( dot( vClipPosition, plane.xyz ) > plane.w ) && clipped;
			}
			#pragma unroll_loop_end
			if ( clipped ) discard;
		#endif
	#endif
#endif`,ku=`#if NUM_CLIPPING_PLANES > 0
	varying vec3 vClipPosition;
	uniform vec4 clippingPlanes[ NUM_CLIPPING_PLANES ];
#endif`,Vu=`#if NUM_CLIPPING_PLANES > 0
	varying vec3 vClipPosition;
#endif`,Gu=`#if NUM_CLIPPING_PLANES > 0
	vClipPosition = - mvPosition.xyz;
#endif`,Hu=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA )
	diffuseColor *= vColor;
#endif`,Wu=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA )
	varying vec4 vColor;
#endif`,Xu=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA ) || defined( USE_INSTANCING_COLOR ) || defined( USE_BATCHING_COLOR )
	varying vec4 vColor;
#endif`,qu=`#if defined( USE_COLOR ) || defined( USE_COLOR_ALPHA ) || defined( USE_INSTANCING_COLOR ) || defined( USE_BATCHING_COLOR )
	vColor = vec4( 1.0 );
#endif
#ifdef USE_COLOR_ALPHA
	vColor *= color;
#elif defined( USE_COLOR )
	vColor.rgb *= color;
#endif
#ifdef USE_INSTANCING_COLOR
	vColor.rgb *= instanceColor.rgb;
#endif
#ifdef USE_BATCHING_COLOR
	vColor *= getBatchingColor( getIndirectIndex( gl_DrawID ) );
#endif`,Yu=`#define PI 3.141592653589793
#define PI2 6.283185307179586
#define PI_HALF 1.5707963267948966
#define RECIPROCAL_PI 0.3183098861837907
#define RECIPROCAL_PI2 0.15915494309189535
#define EPSILON 1e-6
#ifndef saturate
#define saturate( a ) clamp( a, 0.0, 1.0 )
#endif
#define whiteComplement( a ) ( 1.0 - saturate( a ) )
float pow2( const in float x ) { return x*x; }
vec3 pow2( const in vec3 x ) { return x*x; }
float pow3( const in float x ) { return x*x*x; }
float pow4( const in float x ) { float x2 = x*x; return x2*x2; }
float max3( const in vec3 v ) { return max( max( v.x, v.y ), v.z ); }
float average( const in vec3 v ) { return dot( v, vec3( 0.3333333 ) ); }
highp float rand( const in vec2 uv ) {
	const highp float a = 12.9898, b = 78.233, c = 43758.5453;
	highp float dt = dot( uv.xy, vec2( a,b ) ), sn = mod( dt, PI );
	return fract( sin( sn ) * c );
}
#ifdef HIGH_PRECISION
	float precisionSafeLength( vec3 v ) { return length( v ); }
#else
	float precisionSafeLength( vec3 v ) {
		float maxComponent = max3( abs( v ) );
		return length( v / maxComponent ) * maxComponent;
	}
#endif
struct IncidentLight {
	vec3 color;
	vec3 direction;
	bool visible;
};
struct ReflectedLight {
	vec3 directDiffuse;
	vec3 directSpecular;
	vec3 indirectDiffuse;
	vec3 indirectSpecular;
};
#ifdef USE_ALPHAHASH
	varying vec3 vPosition;
#endif
vec3 transformDirection( in vec3 dir, in mat4 matrix ) {
	return normalize( ( matrix * vec4( dir, 0.0 ) ).xyz );
}
#define inverseTransformDirection transformDirectionByInverseViewMatrix
vec3 transformNormalByInverseViewMatrix( in vec3 normal, in mat4 viewMatrix ) {
	return normalize( ( vec4( normal, 0.0 ) * viewMatrix ).xyz );
}
vec3 transformDirectionByInverseViewMatrix( in vec3 dir, in mat4 viewMatrix ) {
	return normalize( ( vec4( dir, 0.0 ) * viewMatrix ).xyz );
}
bool isPerspectiveMatrix( mat4 m ) {
	return m[ 2 ][ 3 ] == - 1.0;
}
vec2 equirectUv( in vec3 dir ) {
	float u = atan( dir.z, dir.x ) * RECIPROCAL_PI2 + 0.5;
	float v = asin( clamp( dir.y, - 1.0, 1.0 ) ) * RECIPROCAL_PI + 0.5;
	return vec2( u, v );
}
vec3 BRDF_Lambert( const in vec3 diffuseColor ) {
	return RECIPROCAL_PI * diffuseColor;
}
vec3 F_Schlick( const in vec3 f0, const in float f90, const in float dotVH ) {
	float fresnel = exp2( ( - 5.55473 * dotVH - 6.98316 ) * dotVH );
	return f0 * ( 1.0 - fresnel ) + ( f90 * fresnel );
}
float F_Schlick( const in float f0, const in float f90, const in float dotVH ) {
	float fresnel = exp2( ( - 5.55473 * dotVH - 6.98316 ) * dotVH );
	return f0 * ( 1.0 - fresnel ) + ( f90 * fresnel );
} // validated`,Zu=`vec3 transformedNormal = objectNormal;
#ifdef USE_TANGENT
	vec3 transformedTangent = objectTangent;
#endif
#ifdef USE_BATCHING
	mat3 bm = mat3( batchingMatrix );
	transformedNormal /= vec3( dot( bm[ 0 ], bm[ 0 ] ), dot( bm[ 1 ], bm[ 1 ] ), dot( bm[ 2 ], bm[ 2 ] ) );
	transformedNormal = bm * transformedNormal;
	#ifdef USE_TANGENT
		transformedTangent = bm * transformedTangent;
	#endif
#endif
#ifdef USE_INSTANCING
	mat3 im = mat3( instanceMatrix );
	transformedNormal /= vec3( dot( im[ 0 ], im[ 0 ] ), dot( im[ 1 ], im[ 1 ] ), dot( im[ 2 ], im[ 2 ] ) );
	transformedNormal = im * transformedNormal;
	#ifdef USE_TANGENT
		transformedTangent = im * transformedTangent;
	#endif
#endif
transformedNormal = normalMatrix * transformedNormal;
#ifdef FLIP_SIDED
	transformedNormal = - transformedNormal;
#endif
#ifdef USE_TANGENT
	transformedTangent = ( modelViewMatrix * vec4( transformedTangent, 0.0 ) ).xyz;
#endif`,Ju=`#ifdef USE_DISPLACEMENTMAP
	uniform sampler2D displacementMap;
	uniform float displacementScale;
	uniform float displacementBias;
#endif`,$u=`#ifdef USE_DISPLACEMENTMAP
	transformed += normalize( objectNormal ) * ( texture2D( displacementMap, vDisplacementMapUv ).x * displacementScale + displacementBias );
#endif`,Ku=`#ifdef USE_EMISSIVEMAP
	vec4 emissiveColor = texture2D( emissiveMap, vEmissiveMapUv );
	#ifdef DECODE_VIDEO_TEXTURE_EMISSIVE
		emissiveColor = sRGBTransferEOTF( emissiveColor );
	#endif
	totalEmissiveRadiance *= emissiveColor.rgb;
#endif`,Qu=`#ifdef USE_EMISSIVEMAP
	uniform sampler2D emissiveMap;
#endif`,ju="gl_FragColor = linearToOutputTexel( gl_FragColor );",td=`vec4 LinearTransferOETF( in vec4 value ) {
	return value;
}
vec4 sRGBTransferEOTF( in vec4 value ) {
	return vec4( mix( pow( value.rgb * 0.9478672986 + vec3( 0.0521327014 ), vec3( 2.4 ) ), value.rgb * 0.0773993808, vec3( lessThanEqual( value.rgb, vec3( 0.04045 ) ) ) ), value.a );
}
vec4 sRGBTransferOETF( in vec4 value ) {
	return vec4( mix( pow( value.rgb, vec3( 0.41666 ) ) * 1.055 - vec3( 0.055 ), value.rgb * 12.92, vec3( lessThanEqual( value.rgb, vec3( 0.0031308 ) ) ) ), value.a );
}`,ed=`#ifdef USE_ENVMAP
	#ifdef ENV_WORLDPOS
		vec3 cameraToFrag;
		if ( isOrthographic ) {
			cameraToFrag = normalize( vec3( - viewMatrix[ 0 ][ 2 ], - viewMatrix[ 1 ][ 2 ], - viewMatrix[ 2 ][ 2 ] ) );
		} else {
			cameraToFrag = normalize( vWorldPosition - cameraPosition );
		}
		vec3 worldNormal = transformNormalByInverseViewMatrix( normal, viewMatrix );
		#ifdef ENVMAP_MODE_REFLECTION
			vec3 reflectVec = reflect( cameraToFrag, worldNormal );
		#else
			vec3 reflectVec = refract( cameraToFrag, worldNormal, refractionRatio );
		#endif
	#else
		vec3 reflectVec = vReflect;
	#endif
	#ifdef ENVMAP_TYPE_CUBE
		vec4 envColor = textureCube( envMap, envMapRotation * reflectVec );
		#ifdef ENVMAP_BLENDING_MULTIPLY
			outgoingLight = mix( outgoingLight, outgoingLight * envColor.xyz, specularStrength * reflectivity );
		#elif defined( ENVMAP_BLENDING_MIX )
			outgoingLight = mix( outgoingLight, envColor.xyz, specularStrength * reflectivity );
		#elif defined( ENVMAP_BLENDING_ADD )
			outgoingLight += envColor.xyz * specularStrength * reflectivity;
		#endif
	#endif
#endif`,nd=`#ifdef USE_ENVMAP
	uniform float envMapIntensity;
	uniform mat3 envMapRotation;
	uniform samplerCube envMap;
	#ifdef ENVMAP_TYPE_PMREM
		float roughnessToMip( const in float roughness ) {
			float r = clamp( roughness, 0.0, 1.0 );
			return ENVMAP_MAX_LOD * r * ( 2.0 - r );
		}
	#endif
#endif`,id=`#ifdef USE_ENVMAP
	uniform float reflectivity;
	#if defined( USE_BUMPMAP ) || defined( USE_NORMALMAP ) || defined( PHONG ) || defined( LAMBERT )
		#define ENV_WORLDPOS
	#endif
	#ifdef ENV_WORLDPOS
		varying vec3 vWorldPosition;
		uniform float refractionRatio;
	#else
		varying vec3 vReflect;
	#endif
#endif`,sd=`#ifdef USE_ENVMAP
	#if defined( USE_BUMPMAP ) || defined( USE_NORMALMAP ) || defined( PHONG ) || defined( LAMBERT )
		#define ENV_WORLDPOS
	#endif
	#ifdef ENV_WORLDPOS
		
		varying vec3 vWorldPosition;
	#else
		varying vec3 vReflect;
		uniform float refractionRatio;
	#endif
#endif`,rd=`#ifdef USE_ENVMAP
	#ifdef ENV_WORLDPOS
		vWorldPosition = worldPosition.xyz;
	#else
		vec3 cameraToVertex;
		if ( isOrthographic ) {
			cameraToVertex = normalize( vec3( - viewMatrix[ 0 ][ 2 ], - viewMatrix[ 1 ][ 2 ], - viewMatrix[ 2 ][ 2 ] ) );
		} else {
			cameraToVertex = normalize( worldPosition.xyz - cameraPosition );
		}
		vec3 worldNormal = transformNormalByInverseViewMatrix( transformedNormal, viewMatrix );
		#ifdef ENVMAP_MODE_REFLECTION
			vReflect = reflect( cameraToVertex, worldNormal );
		#else
			vReflect = refract( cameraToVertex, worldNormal, refractionRatio );
		#endif
	#endif
#endif`,ad=`#ifdef USE_FOG
	vFogDepth = - mvPosition.z;
#endif`,od=`#ifdef USE_FOG
	varying float vFogDepth;
#endif`,ld=`#ifdef USE_FOG
	#ifdef FOG_EXP2
		float fogFactor = 1.0 - exp( - fogDensity * fogDensity * vFogDepth * vFogDepth );
	#else
		float fogFactor = smoothstep( fogNear, fogFar, vFogDepth );
	#endif
	gl_FragColor.rgb = mix( gl_FragColor.rgb, fogColor, fogFactor );
#endif`,cd=`#ifdef USE_FOG
	uniform vec3 fogColor;
	varying float vFogDepth;
	#ifdef FOG_EXP2
		uniform float fogDensity;
	#else
		uniform float fogNear;
		uniform float fogFar;
	#endif
#endif`,hd=`#ifdef USE_GRADIENTMAP
	uniform sampler2D gradientMap;
#endif
vec3 getGradientIrradiance( vec3 normal, vec3 lightDirection ) {
	float dotNL = dot( normal, lightDirection );
	vec2 coord = vec2( dotNL * 0.5 + 0.5, 0.0 );
	#ifdef USE_GRADIENTMAP
		return vec3( textureLod( gradientMap, coord, 0.0 ).r );
	#else
		vec2 fw = fwidth( coord ) * 0.5;
		return mix( vec3( 0.7 ), vec3( 1.0 ), smoothstep( 0.7 - fw.x, 0.7 + fw.x, coord.x ) );
	#endif
}`,ud=`#ifdef USE_LIGHTMAP
	uniform sampler2D lightMap;
	uniform float lightMapIntensity;
#endif`,dd=`LambertMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.specularStrength = specularStrength;`,fd=`varying vec3 vViewPosition;
struct LambertMaterial {
	vec3 diffuseColor;
	float specularStrength;
};
void RE_Direct_Lambert( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in LambertMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
void RE_IndirectDiffuse_Lambert( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in LambertMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_Lambert
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Lambert`,pd=`uniform bool receiveShadow;
uniform vec3 ambientLightColor;
vec3 getAmbientLightIrradiance( const in vec3 ambientLightColor ) {
	vec3 irradiance = ambientLightColor;
	return irradiance;
}
float getDistanceAttenuation( const in float lightDistance, const in float cutoffDistance, const in float decayExponent ) {
	float distanceFalloff = 1.0 / max( pow( lightDistance, decayExponent ), 0.01 );
	if ( cutoffDistance > 0.0 ) {
		distanceFalloff *= pow2( saturate( 1.0 - pow4( lightDistance / cutoffDistance ) ) );
	}
	return distanceFalloff;
}
float getSpotAttenuation( const in float coneCosine, const in float penumbraCosine, const in float angleCosine ) {
	return smoothstep( coneCosine, penumbraCosine, angleCosine );
}
#if NUM_SUN_LIGHTS > 0
	struct SunLight {
		vec3 direction;
		vec3 color;
	};
	uniform SunLight sunLights[ NUM_SUN_LIGHTS ];
	void getSunLightInfo( const in SunLight sunLight, out IncidentLight light ) {
		light.color = sunLight.color;
		light.direction = sunLight.direction;
		light.visible = true;
	}
#endif
#if NUM_DIR_LIGHTS > 0
	struct DirectionalLight {
		vec3 direction;
		vec3 color;
	};
	uniform DirectionalLight directionalLights[ NUM_DIR_LIGHTS ];
	void getDirectionalLightInfo( const in DirectionalLight directionalLight, out IncidentLight light ) {
		light.color = directionalLight.color;
		light.direction = directionalLight.direction;
		light.visible = true;
	}
#endif
#if NUM_POINT_LIGHTS > 0
	struct PointLight {
		vec3 position;
		vec3 color;
		float distance;
		float decay;
	};
	uniform PointLight pointLights[ NUM_POINT_LIGHTS ];
	void getPointLightInfo( const in PointLight pointLight, const in vec3 geometryPosition, out IncidentLight light ) {
		vec3 lVector = pointLight.position - geometryPosition;
		light.direction = normalize( lVector );
		float lightDistance = length( lVector );
		light.color = pointLight.color;
		light.color *= getDistanceAttenuation( lightDistance, pointLight.distance, pointLight.decay );
		light.visible = ( light.color != vec3( 0.0 ) );
	}
#endif
#if NUM_SPOT_LIGHTS > 0
	struct SpotLight {
		vec3 position;
		vec3 direction;
		vec3 color;
		float distance;
		float decay;
		float coneCos;
		float penumbraCos;
	};
	uniform SpotLight spotLights[ NUM_SPOT_LIGHTS ];
	void getSpotLightInfo( const in SpotLight spotLight, const in vec3 geometryPosition, out IncidentLight light ) {
		vec3 lVector = spotLight.position - geometryPosition;
		light.direction = normalize( lVector );
		float angleCos = dot( light.direction, spotLight.direction );
		float spotAttenuation = getSpotAttenuation( spotLight.coneCos, spotLight.penumbraCos, angleCos );
		if ( spotAttenuation > 0.0 ) {
			float lightDistance = length( lVector );
			light.color = spotLight.color * spotAttenuation;
			light.color *= getDistanceAttenuation( lightDistance, spotLight.distance, spotLight.decay );
			light.visible = ( light.color != vec3( 0.0 ) );
		} else {
			light.color = vec3( 0.0 );
			light.visible = false;
		}
	}
#endif
#if NUM_RECT_AREA_LIGHTS > 0
	struct RectAreaLight {
		vec3 color;
		vec3 position;
		vec3 halfWidth;
		vec3 halfHeight;
	};
	uniform sampler2D ltc_1;	uniform sampler2D ltc_2;
	uniform RectAreaLight rectAreaLights[ NUM_RECT_AREA_LIGHTS ];
#endif
#if NUM_HEMI_LIGHTS > 0
	struct HemisphereLight {
		vec3 direction;
		vec3 skyColor;
		vec3 groundColor;
	};
	uniform HemisphereLight hemisphereLights[ NUM_HEMI_LIGHTS ];
	vec3 getHemisphereLightIrradiance( const in HemisphereLight hemiLight, const in vec3 normal ) {
		float dotNL = dot( normal, hemiLight.direction );
		float hemiDiffuseWeight = 0.5 * dotNL + 0.5;
		vec3 irradiance = mix( hemiLight.groundColor, hemiLight.skyColor, hemiDiffuseWeight );
		return irradiance;
	}
	vec3 getHemisphereLightRadiance( const in HemisphereLight hemiLight, const in vec3 radianceVec, const in float roughness ) {
		float alpha = pow2( roughness );
		float t = 2.0 * alpha / ( 1.0 + alpha );
		float dotRL = dot( radianceVec, hemiLight.direction );
		float pixelHalfWidth = 0.5 * length( vec2( dFdx( dotRL ), dFdy( dotRL ) ) );
		float lobeWidth2 = pow2( t ) * ( 1.0 - pow2( dotRL ) );
		float upper = sqrt( pow2( dotRL + pixelHalfWidth ) + lobeWidth2 );
		float lower = sqrt( pow2( dotRL - pixelHalfWidth ) + lobeWidth2 );
		float hemiSpecularWeight = saturate( dotRL / max( upper + lower, 2e-4 ) + 0.5 );
		return mix( hemiLight.groundColor, hemiLight.skyColor, hemiSpecularWeight ) * RECIPROCAL_PI;
	}
#endif
vec3 getIndirectLightRadiance( const in vec3 lookupVec, const in vec3 lookupNormal, const in float roughness ) {
	vec3 radiance = getAmbientLightIrradiance( ambientLightColor ) * RECIPROCAL_PI;
	#if ( NUM_HEMI_LIGHTS > 0 )
		vec3 radianceVec = normalize( mix( lookupVec, lookupNormal, pow4( roughness ) ) );
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_HEMI_LIGHTS; i ++ ) {
			radiance += getHemisphereLightRadiance( hemisphereLights[ i ], radianceVec, roughness );
		}
		#pragma unroll_loop_end
	#endif
	return radiance;
}
#include <lightprobes_pars_fragment>`,md=`#ifdef USE_ANISOTROPY
	vec3 getAnisotropyBentNormal( const in vec3 viewDir, const in vec3 normal, const in float roughness, const in vec3 bitangent, const in float anisotropy ) {
		vec3 bentNormal = cross( bitangent, viewDir );
		bentNormal = normalize( cross( bentNormal, bitangent ) );
		return normalize( mix( bentNormal, normal, pow2( pow2( 1.0 - anisotropy * ( 1.0 - roughness ) ) ) ) );
	}
#endif
#ifdef USE_ENVMAP
	vec3 getIBLIrradiance( const in vec3 normal ) {
		#ifdef ENVMAP_TYPE_PMREM
			vec3 worldNormal = transformNormalByInverseViewMatrix( normal, viewMatrix );
			vec4 envMapColor = textureLod( envMap, envMapRotation * worldNormal, ENVMAP_MAX_LOD );
			return PI * envMapColor.rgb * envMapIntensity;
		#else
			return vec3( 0.0 );
		#endif
	}
	vec3 getIBLRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness ) {
		#ifdef ENVMAP_TYPE_PMREM
			vec3 reflectVec = reflect( - viewDir, normal );
			reflectVec = normalize( mix( reflectVec, normal, pow4( roughness ) ) );
			reflectVec = transformDirectionByInverseViewMatrix( reflectVec, viewMatrix );
			vec4 envMapColor = textureLod( envMap, envMapRotation * reflectVec, roughnessToMip( roughness ) );
			return envMapColor.rgb * envMapIntensity;
		#else
			return vec3( 0.0 );
		#endif
	}
	#ifdef USE_RETROREFLECTION
		vec3 getIBLRetroRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness ) {
			#ifdef ENVMAP_TYPE_PMREM
				vec3 retroVec = normalize( mix( viewDir, normal, pow4( roughness ) ) );
				retroVec = transformDirectionByInverseViewMatrix( retroVec, viewMatrix );
				vec4 envMapColor = textureLod( envMap, envMapRotation * retroVec, roughnessToMip( roughness ) );
				return envMapColor.rgb * envMapIntensity;
			#else
				return vec3( 0.0 );
			#endif
		}
	#endif
	#ifdef USE_ANISOTROPY
		vec3 getIBLAnisotropyRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness, const in vec3 bitangent, const in float anisotropy ) {
			#ifdef ENVMAP_TYPE_PMREM
				return getIBLRadiance( viewDir, getAnisotropyBentNormal( viewDir, normal, roughness, bitangent, anisotropy ), roughness );
			#else
				return vec3( 0.0 );
			#endif
		}
		#ifdef USE_RETROREFLECTION
			vec3 getIBLAnisotropyRetroRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness, const in vec3 bitangent, const in float anisotropy ) {
				#ifdef ENVMAP_TYPE_PMREM
					return getIBLRetroRadiance( viewDir, getAnisotropyBentNormal( viewDir, normal, roughness, bitangent, anisotropy ), roughness );
				#else
					return vec3( 0.0 );
				#endif
			}
		#endif
	#endif
#endif`,gd=`ToonMaterial material;
material.diffuseColor = diffuseColor.rgb;`,_d=`varying vec3 vViewPosition;
struct ToonMaterial {
	vec3 diffuseColor;
};
void RE_Direct_Toon( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in ToonMaterial material, inout ReflectedLight reflectedLight ) {
	vec3 irradiance = getGradientIrradiance( geometryNormal, directLight.direction ) * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
void RE_IndirectDiffuse_Toon( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in ToonMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_Toon
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Toon`,xd=`BlinnPhongMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.specularColor = specular;
material.specularShininess = shininess;
material.specularStrength = specularStrength;`,vd=`varying vec3 vViewPosition;
struct BlinnPhongMaterial {
	vec3 diffuseColor;
	vec3 specularColor;
	float specularShininess;
	float specularStrength;
};
void RE_Direct_BlinnPhong( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in BlinnPhongMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	reflectedLight.directDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
	reflectedLight.directSpecular += irradiance * BRDF_BlinnPhong( directLight.direction, geometryViewDir, geometryNormal, material.specularColor, material.specularShininess ) * material.specularStrength;
}
void RE_IndirectDiffuse_BlinnPhong( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in BlinnPhongMaterial material, inout ReflectedLight reflectedLight ) {
	reflectedLight.indirectDiffuse += irradiance * BRDF_Lambert( material.diffuseColor );
}
#define RE_Direct				RE_Direct_BlinnPhong
#define RE_IndirectDiffuse		RE_IndirectDiffuse_BlinnPhong`,yd=`PhysicalMaterial material;
material.diffuseColor = diffuseColor.rgb;
material.diffuseContribution = diffuseColor.rgb * ( 1.0 - metalnessFactor );
material.metalness = metalnessFactor;
vec3 dxy = max( abs( dFdx( nonPerturbedNormal ) ), abs( dFdy( nonPerturbedNormal ) ) );
float geometryRoughness = max( max( dxy.x, dxy.y ), dxy.z );
material.roughness = max( roughnessFactor, 0.045 );
material.roughness += geometryRoughness;
material.roughness = min( material.roughness, 1.0 );
#ifdef USE_DIFFUSE_ROUGHNESS
	float diffuseRoughnessFactor = diffuseRoughness;
	#ifdef USE_DIFFUSE_ROUGHNESSMAP
		diffuseRoughnessFactor *= texture2D( diffuseRoughnessMap, vDiffuseRoughnessMapUv ).r;
	#endif
	material.diffuseRoughness = saturate( diffuseRoughnessFactor );
#endif
#ifdef IOR
	material.ior = ior;
	#ifdef USE_SPECULAR
		float specularIntensityFactor = specularIntensity;
		vec3 specularColorFactor = specularColor;
		#ifdef USE_SPECULAR_COLORMAP
			specularColorFactor *= texture2D( specularColorMap, vSpecularColorMapUv ).rgb;
		#endif
		#ifdef USE_SPECULAR_INTENSITYMAP
			specularIntensityFactor *= texture2D( specularIntensityMap, vSpecularIntensityMapUv ).a;
		#endif
		material.specularF90 = mix( specularIntensityFactor, 1.0, metalnessFactor );
	#else
		float specularIntensityFactor = 1.0;
		vec3 specularColorFactor = vec3( 1.0 );
		material.specularF90 = 1.0;
	#endif
	material.specularColor = min( pow2( ( material.ior - 1.0 ) / ( material.ior + 1.0 ) ) * specularColorFactor, vec3( 1.0 ) ) * specularIntensityFactor;
	material.specularColorBlended = mix( material.specularColor, diffuseColor.rgb, metalnessFactor );
#else
	material.specularColor = vec3( 0.04 );
	material.specularColorBlended = mix( material.specularColor, diffuseColor.rgb, metalnessFactor );
	material.specularF90 = 1.0;
#endif
#ifdef USE_CLEARCOAT
	material.clearcoat = clearcoat;
	material.clearcoatRoughness = clearcoatRoughness;
	material.clearcoatF0 = vec3( 0.04 );
	material.clearcoatF90 = 1.0;
	#ifdef USE_CLEARCOATMAP
		material.clearcoat *= texture2D( clearcoatMap, vClearcoatMapUv ).x;
	#endif
	#ifdef USE_CLEARCOAT_ROUGHNESSMAP
		material.clearcoatRoughness *= texture2D( clearcoatRoughnessMap, vClearcoatRoughnessMapUv ).y;
	#endif
	material.clearcoat = saturate( material.clearcoat );	material.clearcoatRoughness = max( material.clearcoatRoughness, 0.045 );
	material.clearcoatRoughness += geometryRoughness;
	material.clearcoatRoughness = min( material.clearcoatRoughness, 1.0 );
#endif
#ifdef USE_DISPERSION
	material.dispersion = dispersion;
#endif
#ifdef USE_RETROREFLECTION
	material.retroreflectivity = retroreflectivity;
#endif
#ifdef USE_IRIDESCENCE
	material.iridescence = iridescence;
	material.iridescenceIOR = iridescenceIOR;
	#ifdef USE_IRIDESCENCEMAP
		material.iridescence *= texture2D( iridescenceMap, vIridescenceMapUv ).r;
	#endif
	#ifdef USE_IRIDESCENCE_THICKNESSMAP
		material.iridescenceThickness = (iridescenceThicknessMaximum - iridescenceThicknessMinimum) * texture2D( iridescenceThicknessMap, vIridescenceThicknessMapUv ).g + iridescenceThicknessMinimum;
	#else
		material.iridescenceThickness = iridescenceThicknessMaximum;
	#endif
#endif
#ifdef USE_SHEEN
	material.sheenColor = sheenColor;
	#ifdef USE_SHEEN_COLORMAP
		material.sheenColor *= texture2D( sheenColorMap, vSheenColorMapUv ).rgb;
	#endif
	material.sheenRoughness = clamp( sheenRoughness, 0.0001, 1.0 );
	#ifdef USE_SHEEN_ROUGHNESSMAP
		material.sheenRoughness *= texture2D( sheenRoughnessMap, vSheenRoughnessMapUv ).a;
	#endif
#endif
#ifdef USE_ANISOTROPY
	#ifdef USE_ANISOTROPYMAP
		mat2 anisotropyMat = mat2( anisotropyVector.x, anisotropyVector.y, - anisotropyVector.y, anisotropyVector.x );
		vec3 anisotropyPolar = texture2D( anisotropyMap, vAnisotropyMapUv ).rgb;
		vec2 anisotropyV = anisotropyMat * normalize( 2.0 * anisotropyPolar.rg - vec2( 1.0 ) ) * anisotropyPolar.b;
	#else
		vec2 anisotropyV = anisotropyVector;
	#endif
	material.anisotropy = length( anisotropyV );
	if( material.anisotropy == 0.0 ) {
		anisotropyV = vec2( 1.0, 0.0 );
	} else {
		anisotropyV /= material.anisotropy;
		material.anisotropy = saturate( material.anisotropy );
	}
	material.alphaT = mix( pow2( material.roughness ), 1.0, pow2( material.anisotropy ) );
	material.anisotropyT = tbn[ 0 ] * anisotropyV.x + tbn[ 1 ] * anisotropyV.y;
	material.anisotropyB = tbn[ 1 ] * anisotropyV.x - tbn[ 0 ] * anisotropyV.y;
#endif`,Md=`uniform sampler2D dfgLUT;
struct PhysicalMaterial {
	vec3 diffuseColor;
	vec3 diffuseContribution;
	vec3 specularColor;
	vec3 specularColorBlended;
	float roughness;
	float metalness;
	float specularF90;
	float dispersion;
	vec2 dfg;
	vec3 multiScatteringCompensation;
	#ifdef USE_DIFFUSE_ROUGHNESS
		float diffuseRoughness;
	#endif
	#ifdef USE_RETROREFLECTION
		float retroreflectivity;
	#endif
	#ifdef USE_CLEARCOAT
		float clearcoat;
		float clearcoatRoughness;
		vec3 clearcoatF0;
		float clearcoatF90;
	#endif
	#ifdef USE_IRIDESCENCE
		float iridescence;
		float iridescenceIOR;
		float iridescenceThickness;
		vec3 iridescenceFresnel;
		vec3 iridescenceF0Dielectric;
		vec3 iridescenceF0Metallic;
	#endif
	#ifdef USE_SHEEN
		vec3 sheenColor;
		float sheenRoughness;
	#endif
	#ifdef IOR
		float ior;
	#endif
	#ifdef USE_TRANSMISSION
		float transmission;
		float transmissionAlpha;
		float thickness;
		float attenuationDistance;
		vec3 attenuationColor;
	#endif
	#ifdef USE_ANISOTROPY
		float anisotropy;
		float alphaT;
		vec3 anisotropyT;
		vec3 anisotropyB;
	#endif
};
vec3 clearcoatSpecularDirect = vec3( 0.0 );
vec3 clearcoatSpecularIndirect = vec3( 0.0 );
vec3 sheenSpecularDirect = vec3( 0.0 );
vec3 sheenSpecularIndirect = vec3(0.0 );
vec3 Schlick_to_F0( const in vec3 f, const in float f90, const in float dotVH ) {
    float x = clamp( 1.0 - dotVH, 0.0, 1.0 );
    float x2 = x * x;
    float x5 = clamp( x * x2 * x2, 0.0, 0.9999 );
    return ( f - vec3( f90 ) * x5 ) / ( 1.0 - x5 );
}
#ifdef USE_DIFFUSE_ROUGHNESS
	const float EON_EPSILON = 1e-7;
	float FON_DirectionalAlbedo( const in float mu, const in float roughness, const in float A ) {
		float muComp = 1.0 - mu;
		float gOverPi = muComp * ( 0.0571085289 + muComp * ( 0.491881867 + muComp * ( - 0.332181442 + muComp * 0.0714429953 ) ) );
		return A * ( 1.0 + roughness * gOverPi );
	}
	vec3 BRDF_EON( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in vec3 diffuseColor, const in float roughness ) {
		vec3 rho = saturate( diffuseColor );
		if ( roughness <= EON_EPSILON ) return BRDF_Lambert( rho );
		float dotNL = saturate( dot( normal, lightDir ) );
		float dotNV = saturate( dot( normal, viewDir ) );
		float s = dot( lightDir, viewDir ) - dotNL * dotNV;
		float sOverT = ( s > 0.0 ) ? s / max( max( dotNL, dotNV ), EON_EPSILON ) : s;
		float A = 1.0 / ( 1.0 + ( 0.5 - 2.0 / ( 3.0 * PI ) ) * roughness );
		vec3 singleScatter = rho * RECIPROCAL_PI * A * ( 1.0 + roughness * sOverT );
		float averageAlbedo = A * ( 1.0 + ( 2.0 / 3.0 - 28.0 / ( 15.0 * PI ) ) * roughness );
		float albedoV = FON_DirectionalAlbedo( dotNV, roughness, A );
		float albedoL = FON_DirectionalAlbedo( dotNL, roughness, A );
		vec3 rhoMultiScatter = rho * rho * averageAlbedo / max( vec3( EON_EPSILON ), vec3( 1.0 ) - rho * ( 1.0 - averageAlbedo ) );
		vec3 multiScatter = rhoMultiScatter * RECIPROCAL_PI
			* max( EON_EPSILON, 1.0 - albedoV )
			* max( EON_EPSILON, 1.0 - albedoL )
			/ max( EON_EPSILON, 1.0 - averageAlbedo );
		return singleScatter + multiScatter;
	}
	vec3 EON_DirectionalAlbedo( const in vec3 diffuseColor, const in float roughness, const in float dotNV ) {
		vec3 rho = saturate( diffuseColor );
		if ( roughness <= EON_EPSILON ) return rho;
		float A = 1.0 / ( 1.0 + ( 0.5 - 2.0 / ( 3.0 * PI ) ) * roughness );
		float directionalAlbedo = FON_DirectionalAlbedo( dotNV, roughness, A );
		float averageAlbedo = A * ( 1.0 + ( 2.0 / 3.0 - 28.0 / ( 15.0 * PI ) ) * roughness );
		vec3 rhoMultiScatter = rho * rho * averageAlbedo / max( vec3( EON_EPSILON ), vec3( 1.0 ) - rho * ( 1.0 - averageAlbedo ) );
		return rho * directionalAlbedo + rhoMultiScatter * ( 1.0 - directionalAlbedo );
	}
#endif
float V_GGX_SmithCorrelated( const in float alpha, const in float dotNL, const in float dotNV ) {
	float a2 = pow2( alpha );
	float gv = dotNL * sqrt( a2 + ( 1.0 - a2 ) * pow2( dotNV ) );
	float gl = dotNV * sqrt( a2 + ( 1.0 - a2 ) * pow2( dotNL ) );
	return 0.5 / max( gv + gl, EPSILON );
}
float D_GGX( const in float alpha, const in float dotNH ) {
	float a2 = pow2( alpha );
	float denom = pow2( dotNH ) * ( a2 - 1.0 ) + 1.0;
	return RECIPROCAL_PI * a2 / pow2( denom );
}
#ifdef USE_ANISOTROPY
	float V_GGX_SmithCorrelated_Anisotropic( const in float alphaT, const in float alphaB, const in float dotTV, const in float dotBV, const in float dotTL, const in float dotBL, const in float dotNV, const in float dotNL ) {
		float gv = dotNL * length( vec3( alphaT * dotTV, alphaB * dotBV, dotNV ) );
		float gl = dotNV * length( vec3( alphaT * dotTL, alphaB * dotBL, dotNL ) );
		return 0.5 / max( gv + gl, EPSILON );
	}
	float D_GGX_Anisotropic( const in float alphaT, const in float alphaB, const in float dotNH, const in float dotTH, const in float dotBH ) {
		float a2 = alphaT * alphaB;
		highp vec3 v = vec3( alphaB * dotTH, alphaT * dotBH, a2 * dotNH );
		highp float v2 = dot( v, v );
		float w2 = a2 / v2;
		return RECIPROCAL_PI * a2 * pow2 ( w2 );
	}
#endif
#ifdef USE_CLEARCOAT
	vec3 BRDF_GGX_Clearcoat( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in PhysicalMaterial material) {
		vec3 f0 = material.clearcoatF0;
		float f90 = material.clearcoatF90;
		float roughness = max( material.clearcoatRoughness, 0.045 );
		float alpha = pow2( roughness );
		vec3 halfDir = normalize( lightDir + viewDir );
		float dotNL = saturate( dot( normal, lightDir ) );
		float dotNV = saturate( dot( normal, viewDir ) );
		float dotNH = saturate( dot( normal, halfDir ) );
		float dotVH = saturate( dot( viewDir, halfDir ) );
		vec3 F = F_Schlick( f0, f90, dotVH );
		float V = V_GGX_SmithCorrelated( alpha, dotNL, dotNV );
		float D = D_GGX( alpha, dotNH );
		return F * ( V * D );
	}
#endif
vec3 BRDF_GGX( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, const in PhysicalMaterial material ) {
	vec3 f0 = material.specularColorBlended;
	float f90 = material.specularF90;
	float roughness = max( material.roughness, 0.045 );
	float alpha = pow2( roughness );
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNL = saturate( dot( normal, lightDir ) );
	float dotNV = saturate( dot( normal, viewDir ) );
	float dotNH = saturate( dot( normal, halfDir ) );
	float dotVH = saturate( dot( viewDir, halfDir ) );
	vec3 F = F_Schlick( f0, f90, dotVH );
	#ifdef USE_IRIDESCENCE
		F = mix( F, material.iridescenceFresnel, material.iridescence );
	#endif
	#ifdef USE_ANISOTROPY
		float dotTL = dot( material.anisotropyT, lightDir );
		float dotTV = dot( material.anisotropyT, viewDir );
		float dotTH = dot( material.anisotropyT, halfDir );
		float dotBL = dot( material.anisotropyB, lightDir );
		float dotBV = dot( material.anisotropyB, viewDir );
		float dotBH = dot( material.anisotropyB, halfDir );
		float alphaT = max( material.alphaT, alpha );
		float V = V_GGX_SmithCorrelated_Anisotropic( alphaT, alpha, dotTV, dotBV, dotTL, dotBL, dotNV, dotNL );
		float D = D_GGX_Anisotropic( alphaT, alpha, dotNH, dotTH, dotBH );
	#else
		float V = V_GGX_SmithCorrelated( alpha, dotNL, dotNV );
		float D = D_GGX( alpha, dotNH );
	#endif
	return F * ( V * D );
}
vec2 LTC_Uv( const in vec3 N, const in vec3 V, const in float roughness ) {
	const float LUT_SIZE = 64.0;
	const float LUT_SCALE = ( LUT_SIZE - 1.0 ) / LUT_SIZE;
	const float LUT_BIAS = 0.5 / LUT_SIZE;
	float dotNV = saturate( dot( N, V ) );
	vec2 uv = vec2( roughness, sqrt( 1.0 - dotNV ) );
	uv = uv * LUT_SCALE + LUT_BIAS;
	return uv;
}
float LTC_ClippedSphereFormFactor( const in vec3 f ) {
	float l = length( f );
	return max( ( l * l + f.z ) / ( l + 1.0 ), 0.0 );
}
vec3 LTC_EdgeVectorFormFactor( const in vec3 v1, const in vec3 v2 ) {
	float x = dot( v1, v2 );
	float y = abs( x );
	float a = 0.8543985 + ( 0.4965155 + 0.0145206 * y ) * y;
	float b = 3.4175940 + ( 4.1616724 + y ) * y;
	float v = a / b;
	float theta_sintheta = ( x > 0.0 ) ? v : 0.5 * inversesqrt( max( 1.0 - x * x, 1e-7 ) ) - v;
	return cross( v1, v2 ) * theta_sintheta;
}
vec3 LTC_Evaluate( const in vec3 N, const in vec3 V, const in vec3 P, const in mat3 mInv, const in vec3 rectCoords[ 4 ] ) {
	vec3 v1 = rectCoords[ 1 ] - rectCoords[ 0 ];
	vec3 v2 = rectCoords[ 3 ] - rectCoords[ 0 ];
	vec3 lightNormal = cross( v1, v2 );
	if( dot( lightNormal, P - rectCoords[ 0 ] ) < 0.0 ) return vec3( 0.0 );
	vec3 T1, T2;
	T1 = normalize( V - N * dot( V, N ) );
	T2 = - cross( N, T1 );
	mat3 mat = mInv * transpose( mat3( T1, T2, N ) );
	vec3 coords[ 4 ];
	coords[ 0 ] = mat * ( rectCoords[ 0 ] - P );
	coords[ 1 ] = mat * ( rectCoords[ 1 ] - P );
	coords[ 2 ] = mat * ( rectCoords[ 2 ] - P );
	coords[ 3 ] = mat * ( rectCoords[ 3 ] - P );
	coords[ 0 ] = normalize( coords[ 0 ] );
	coords[ 1 ] = normalize( coords[ 1 ] );
	coords[ 2 ] = normalize( coords[ 2 ] );
	coords[ 3 ] = normalize( coords[ 3 ] );
	vec3 vectorFormFactor = vec3( 0.0 );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 0 ], coords[ 1 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 1 ], coords[ 2 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 2 ], coords[ 3 ] );
	vectorFormFactor += LTC_EdgeVectorFormFactor( coords[ 3 ], coords[ 0 ] );
	float result = LTC_ClippedSphereFormFactor( vectorFormFactor );
	return vec3( result );
}
#if defined( USE_SHEEN )
float D_Charlie( float roughness, float dotNH ) {
	float alpha = pow2( roughness );
	float invAlpha = 1.0 / alpha;
	float cos2h = dotNH * dotNH;
	float sin2h = max( 1.0 - cos2h, 0.0078125 );
	return ( 2.0 + invAlpha ) * pow( sin2h, invAlpha * 0.5 ) / ( 2.0 * PI );
}
float V_Neubelt( float dotNV, float dotNL ) {
	return saturate( 1.0 / ( 4.0 * ( dotNL + dotNV - dotNL * dotNV ) ) );
}
vec3 BRDF_Sheen( const in vec3 lightDir, const in vec3 viewDir, const in vec3 normal, vec3 sheenColor, const in float sheenRoughness ) {
	vec3 halfDir = normalize( lightDir + viewDir );
	float dotNL = saturate( dot( normal, lightDir ) );
	float dotNV = saturate( dot( normal, viewDir ) );
	float dotNH = saturate( dot( normal, halfDir ) );
	float D = D_Charlie( sheenRoughness, dotNH );
	float V = V_Neubelt( dotNV, dotNL );
	return sheenColor * ( D * V );
}
#endif
float IBLSheenBRDF( const in vec3 normal, const in vec3 viewDir, const in float roughness ) {
	float dotNV = saturate( dot( normal, viewDir ) );
	float r2 = roughness * roughness;
	float rInv = 1.0 / ( roughness + 0.1 );
	float a = -1.9362 + 1.0678 * roughness + 0.4573 * r2 - 0.8469 * rInv;
	float b = -0.6014 + 0.5538 * roughness - 0.4670 * r2 - 0.1255 * rInv;
	float DG = exp( a * dotNV + b );
	return saturate( DG );
}
vec3 EnvironmentBRDF( const in vec3 normal, const in vec3 viewDir, const in vec3 specularColor, const in float specularF90, const in float roughness ) {
	float dotNV = saturate( dot( normal, viewDir ) );
	vec2 fab = textureLod( dfgLUT, vec2( roughness, dotNV ), 0.0 ).rg;
	return specularColor * fab.x + specularF90 * fab.y;
}
#ifdef USE_IRIDESCENCE
void computeMultiscatteringIridescence( const in vec2 fab, const in vec3 specularColor, const in float specularF90, const in float iridescence, const in vec3 iridescenceF0, inout vec3 singleScatter, inout vec3 multiScatter ) {
#else
void computeMultiscattering( const in vec2 fab, const in vec3 specularColor, const in float specularF90, inout vec3 singleScatter, inout vec3 multiScatter ) {
#endif
	#ifdef USE_IRIDESCENCE
		vec3 Fr = mix( specularColor, iridescenceF0, iridescence );
	#else
		vec3 Fr = specularColor;
	#endif
	vec3 FssEss = Fr * fab.x + specularF90 * fab.y;
	float Ess = fab.x + fab.y;
	float Ems = 1.0 - Ess;
	vec3 Favg = Fr + ( 1.0 - Fr ) * 0.047619;	vec3 Fms = FssEss * Favg / ( 1.0 - Ems * Favg );
	singleScatter += FssEss;
	multiScatter += Fms * Ems;
}
#if NUM_RECT_AREA_LIGHTS > 0
	void RE_Direct_RectArea_Physical( const in RectAreaLight rectAreaLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
		vec3 normal = geometryNormal;
		vec3 viewDir = geometryViewDir;
		vec3 position = geometryPosition;
		vec3 lightPos = rectAreaLight.position;
		vec3 halfWidth = rectAreaLight.halfWidth;
		vec3 halfHeight = rectAreaLight.halfHeight;
		vec3 lightColor = rectAreaLight.color;
		float roughness = material.roughness;
		vec3 rectCoords[ 4 ];
		rectCoords[ 0 ] = lightPos + halfWidth - halfHeight;		rectCoords[ 1 ] = lightPos - halfWidth - halfHeight;
		rectCoords[ 2 ] = lightPos - halfWidth + halfHeight;
		rectCoords[ 3 ] = lightPos + halfWidth + halfHeight;
		vec2 uv = LTC_Uv( normal, viewDir, roughness );
		vec4 t1 = textureLod( ltc_1, uv, 0.0 );
		vec4 t2 = textureLod( ltc_2, uv, 0.0 );
		mat3 mInv = mat3(
			vec3( t1.x, 0, t1.y ),
			vec3(    0, 1,    0 ),
			vec3( t1.z, 0, t1.w )
		);
		vec3 fresnel = ( material.specularColorBlended * t2.x + ( material.specularF90 - material.specularColorBlended ) * t2.y );
		reflectedLight.directSpecular += lightColor * fresnel * LTC_Evaluate( normal, viewDir, position, mInv, rectCoords );
		reflectedLight.directDiffuse += lightColor * material.diffuseContribution * LTC_Evaluate( normal, viewDir, position, mat3( 1.0 ), rectCoords );
		#ifdef USE_CLEARCOAT
			vec3 Ncc = geometryClearcoatNormal;
			vec2 uvClearcoat = LTC_Uv( Ncc, viewDir, material.clearcoatRoughness );
			vec4 t1Clearcoat = textureLod( ltc_1, uvClearcoat, 0.0 );
			vec4 t2Clearcoat = textureLod( ltc_2, uvClearcoat, 0.0 );
			mat3 mInvClearcoat = mat3(
				vec3( t1Clearcoat.x, 0, t1Clearcoat.y ),
				vec3(             0, 1,             0 ),
				vec3( t1Clearcoat.z, 0, t1Clearcoat.w )
			);
			vec3 fresnelClearcoat = material.clearcoatF0 * t2Clearcoat.x + ( material.clearcoatF90 - material.clearcoatF0 ) * t2Clearcoat.y;
			clearcoatSpecularDirect += lightColor * fresnelClearcoat * LTC_Evaluate( Ncc, viewDir, position, mInvClearcoat, rectCoords );
		#endif
	}
#endif
void RE_Direct_Physical( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
	float dotNL = saturate( dot( geometryNormal, directLight.direction ) );
	vec3 irradiance = dotNL * directLight.color;
	#ifdef USE_CLEARCOAT
		float dotNLcc = saturate( dot( geometryClearcoatNormal, directLight.direction ) );
		vec3 ccIrradiance = dotNLcc * directLight.color;
		clearcoatSpecularDirect += ccIrradiance * BRDF_GGX_Clearcoat( directLight.direction, geometryViewDir, geometryClearcoatNormal, material );
	#endif
	#ifdef USE_SHEEN
 
 		sheenSpecularDirect += irradiance * BRDF_Sheen( directLight.direction, geometryViewDir, geometryNormal, material.sheenColor, material.sheenRoughness );
 
 		float sheenAlbedoV = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
 		float sheenAlbedoL = IBLSheenBRDF( geometryNormal, directLight.direction, material.sheenRoughness );
 
 		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * max( sheenAlbedoV, sheenAlbedoL );
 
 		irradiance *= sheenEnergyComp;
 
 	#endif
	vec3 specularBRDF = BRDF_GGX( directLight.direction, geometryViewDir, geometryNormal, material );
	#ifdef USE_RETROREFLECTION
		vec3 retroViewDir = reflect( - geometryViewDir, geometryNormal );
		vec3 retroSpecularBRDF = BRDF_GGX( directLight.direction, retroViewDir, geometryNormal, material );
		specularBRDF = mix( specularBRDF, retroSpecularBRDF, saturate( material.retroreflectivity ) );
	#endif
	reflectedLight.directSpecular += irradiance * specularBRDF * material.multiScatteringCompensation;
	vec3 halfDir = normalize( directLight.direction + geometryViewDir );
	float dotVH = saturate( dot( geometryViewDir, halfDir ) );
	vec3 F = F_Schlick( material.specularColor, material.specularF90, dotVH );
	#ifdef USE_RETROREFLECTION
		vec3 retroHalfDir = normalize( directLight.direction + retroViewDir );
		float dotRetroVH = saturate( dot( retroViewDir, retroHalfDir ) );
		vec3 retroF = F_Schlick( material.specularColor, material.specularF90, dotRetroVH );
		F = mix( F, retroF, saturate( material.retroreflectivity ) );
	#endif
	#ifdef USE_DIFFUSE_ROUGHNESS
		vec3 diffuseBRDF = BRDF_EON( directLight.direction, geometryViewDir, geometryNormal, material.diffuseColor, material.diffuseRoughness ) * ( 1.0 - material.metalness );
	#else
		vec3 diffuseBRDF = BRDF_Lambert( material.diffuseContribution );
	#endif
	reflectedLight.directDiffuse += irradiance * diffuseBRDF * ( 1.0 - F );
}
void RE_IndirectDiffuse_Physical( const in vec3 irradiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
	vec3 singleScattering = vec3( 0.0 );
	vec3 multiScattering = vec3( 0.0 );
	#ifdef USE_IRIDESCENCE
		computeMultiscatteringIridescence( material.dfg, material.specularColor, material.specularF90, material.iridescence, material.iridescenceF0Dielectric, singleScattering, multiScattering );
	#else
		computeMultiscattering( material.dfg, material.specularColor, material.specularF90, singleScattering, multiScattering );
	#endif
	#ifdef USE_DIFFUSE_ROUGHNESS
		float dotNV = saturate( dot( geometryNormal, geometryViewDir ) );
		vec3 diffuseAlbedo = EON_DirectionalAlbedo( material.diffuseColor, material.diffuseRoughness, dotNV ) * ( 1.0 - material.metalness );
		vec3 diffuse = irradiance * RECIPROCAL_PI * diffuseAlbedo * ( 1.0 - singleScattering - multiScattering );
	#else
		vec3 diffuse = irradiance * BRDF_Lambert( material.diffuseContribution ) * ( 1.0 - singleScattering - multiScattering );
	#endif
	#ifdef USE_SHEEN
		float sheenAlbedo = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
		sheenSpecularIndirect += irradiance * material.sheenColor * sheenAlbedo * RECIPROCAL_PI;
		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * sheenAlbedo;
		diffuse *= sheenEnergyComp;
	#endif
	reflectedLight.indirectDiffuse += diffuse;
}
void RE_IndirectSpecular_Physical( const in vec3 radiance, const in vec3 clearcoatRadiance, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight) {
	#ifdef USE_CLEARCOAT
		clearcoatSpecularIndirect += clearcoatRadiance * EnvironmentBRDF( geometryClearcoatNormal, geometryViewDir, material.clearcoatF0, material.clearcoatF90, material.clearcoatRoughness );
	#endif
	vec3 singleScatteringDielectric = vec3( 0.0 );
	vec3 multiScatteringDielectric = vec3( 0.0 );
	vec3 singleScatteringMetallic = vec3( 0.0 );
	vec3 multiScatteringMetallic = vec3( 0.0 );
	#ifdef USE_IRIDESCENCE
		computeMultiscatteringIridescence( material.dfg, material.specularColor, material.specularF90, material.iridescence, material.iridescenceF0Dielectric, singleScatteringDielectric, multiScatteringDielectric );
		computeMultiscatteringIridescence( material.dfg, material.diffuseColor, material.specularF90, material.iridescence, material.iridescenceF0Metallic, singleScatteringMetallic, multiScatteringMetallic );
	#else
		computeMultiscattering( material.dfg, material.specularColor, material.specularF90, singleScatteringDielectric, multiScatteringDielectric );
		computeMultiscattering( material.dfg, material.diffuseColor, material.specularF90, singleScatteringMetallic, multiScatteringMetallic );
	#endif
	vec3 singleScattering = mix( singleScatteringDielectric, singleScatteringMetallic, material.metalness );
	vec3 multiScattering = mix( multiScatteringDielectric, multiScatteringMetallic, material.metalness );
	vec3 indirectSpecular = radiance * ( singleScattering + multiScattering );
	#ifdef USE_SHEEN
		float sheenAlbedo = IBLSheenBRDF( geometryNormal, geometryViewDir, material.sheenRoughness );
		float sheenEnergyComp = 1.0 - max3( material.sheenColor ) * sheenAlbedo;
		indirectSpecular *= sheenEnergyComp;
	#endif
	reflectedLight.indirectSpecular += indirectSpecular;
}
#define RE_Direct				RE_Direct_Physical
#define RE_Direct_RectArea		RE_Direct_RectArea_Physical
#define RE_IndirectDiffuse		RE_IndirectDiffuse_Physical
#define RE_IndirectSpecular		RE_IndirectSpecular_Physical
float computeSpecularOcclusion( const in float dotNV, const in float ambientOcclusion, const in float roughness ) {
	return saturate( pow( dotNV + ambientOcclusion, exp2( - 16.0 * roughness - 1.0 ) ) - 1.0 + ambientOcclusion );
}
vec3 computeMultiBounceOcclusion( const in float visibility, const in vec3 albedo ) {
	vec3 a = 2.0404 * albedo - 0.3324;
	vec3 b = - 4.7951 * albedo + 0.6417;
	vec3 c = 2.7552 * albedo + 0.6903;
	return max( vec3( visibility ), ( ( visibility * a + b ) * visibility + c ) * visibility );
}`,Sd=`
vec3 geometryPosition = - vViewPosition;
vec3 geometryNormal = normal;
vec3 geometryViewDir = ( isOrthographic ) ? vec3( 0, 0, 1 ) : normalize( vViewPosition );
vec3 geometryClearcoatNormal = vec3( 0.0 );
#ifdef USE_CLEARCOAT
	geometryClearcoatNormal = clearcoatNormal;
#endif
#ifdef USE_IRIDESCENCE
	float dotNVi = saturate( dot( normal, geometryViewDir ) );
	if ( material.iridescenceThickness == 0.0 ) {
		material.iridescence = 0.0;
	} else {
		material.iridescence = saturate( material.iridescence );
	}
	if ( material.iridescence > 0.0 ) {
		vec3 iridescenceFresnelDielectric = evalIridescence( 1.0, material.iridescenceIOR, dotNVi, material.iridescenceThickness, material.specularColor );
		vec3 iridescenceFresnelMetallic = evalIridescence( 1.0, material.iridescenceIOR, dotNVi, material.iridescenceThickness, material.diffuseColor );
		material.iridescenceFresnel = mix( iridescenceFresnelDielectric, iridescenceFresnelMetallic, material.metalness );
		material.iridescenceF0Dielectric = Schlick_to_F0( iridescenceFresnelDielectric, 1.0, dotNVi );
		material.iridescenceF0Metallic = Schlick_to_F0( iridescenceFresnelMetallic, 1.0, dotNVi );
	}
#endif
#ifdef STANDARD
	float dotNVms = saturate( dot( geometryNormal, geometryViewDir ) );
	material.dfg = textureLod( dfgLUT, vec2( material.roughness, dotNVms ), 0.0 ).rg;
	#if ( NUM_SUN_LIGHTS > 0 || NUM_DIR_LIGHTS > 0 || NUM_POINT_LIGHTS > 0 || NUM_SPOT_LIGHTS > 0 )
		float EssMs = material.dfg.x + material.dfg.y;
		material.multiScatteringCompensation = 1.0 + material.specularColorBlended * ( 1.0 / EssMs - 1.0 );
	#endif
#endif
IncidentLight directLight;
#if ( NUM_POINT_LIGHTS > 0 ) && defined( RE_Direct )
	PointLight pointLight;
	#if defined( USE_SHADOWMAP ) && NUM_POINT_LIGHT_SHADOWS > 0
	PointLightShadow pointLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_POINT_LIGHTS; i ++ ) {
		pointLight = pointLights[ i ];
		getPointLightInfo( pointLight, geometryPosition, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_POINT_LIGHT_SHADOWS ) && ( defined( SHADOWMAP_TYPE_PCF ) || defined( SHADOWMAP_TYPE_BASIC ) )
		pointLightShadow = pointLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getPointShadow( pointShadowMap[ i ], pointLightShadow.shadowMapSize, pointLightShadow.shadowIntensity, pointLightShadow.shadowBias, pointLightShadow.shadowRadius, vPointShadowCoord[ i ], pointLightShadow.shadowCameraNear, pointLightShadow.shadowCameraFar ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_SPOT_LIGHTS > 0 ) && defined( RE_Direct )
	SpotLight spotLight;
	vec4 spotColor;
	vec3 spotLightCoord;
	bool inSpotLightMap;
	#if defined( USE_SHADOWMAP ) && NUM_SPOT_LIGHT_SHADOWS > 0
	SpotLightShadow spotLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHTS; i ++ ) {
		spotLight = spotLights[ i ];
		getSpotLightInfo( spotLight, geometryPosition, directLight );
		#if ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS )
		#define SPOT_LIGHT_MAP_INDEX UNROLLED_LOOP_INDEX
		#elif ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
		#define SPOT_LIGHT_MAP_INDEX NUM_SPOT_LIGHT_MAPS
		#else
		#define SPOT_LIGHT_MAP_INDEX ( UNROLLED_LOOP_INDEX - NUM_SPOT_LIGHT_SHADOWS + NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS )
		#endif
		#if ( SPOT_LIGHT_MAP_INDEX < NUM_SPOT_LIGHT_MAPS )
			spotLightCoord = vSpotLightCoord[ i ].xyz / vSpotLightCoord[ i ].w;
			inSpotLightMap = all( lessThan( abs( spotLightCoord * 2. - 1. ), vec3( 1.0 ) ) );
			spotColor = texture2D( spotLightMap[ SPOT_LIGHT_MAP_INDEX ], spotLightCoord.xy );
			directLight.color = inSpotLightMap ? directLight.color * spotColor.rgb : directLight.color;
		#endif
		#undef SPOT_LIGHT_MAP_INDEX
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
		spotLightShadow = spotLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getShadow( spotShadowMap[ i ], spotLightShadow.shadowMapSize, spotLightShadow.shadowIntensity, spotLightShadow.shadowBias, spotLightShadow.shadowRadius, vSpotLightCoord[ i ] ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_SUN_LIGHTS > 0 ) && defined( RE_Direct )
	SunLight sunLight;
	#if defined( USE_SHADOWMAP ) && NUM_SUN_LIGHT_SHADOWS > 0
	SunLightShadow sunLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SUN_LIGHTS; i ++ ) {
		sunLight = sunLights[ i ];
		getSunLightInfo( sunLight, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_SUN_LIGHT_SHADOWS )
		sunLightShadow = sunLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getSunShadow( sunShadowMap[ i ], sunLightShadow, UNROLLED_LOOP_INDEX ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_DIR_LIGHTS > 0 ) && defined( RE_Direct )
	DirectionalLight directionalLight;
	#if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
	DirectionalLightShadow directionalLightShadow;
	#endif
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_DIR_LIGHTS; i ++ ) {
		directionalLight = directionalLights[ i ];
		getDirectionalLightInfo( directionalLight, directLight );
		#if defined( USE_SHADOWMAP ) && ( UNROLLED_LOOP_INDEX < NUM_DIR_LIGHT_SHADOWS )
		directionalLightShadow = directionalLightShadows[ i ];
		directLight.color *= ( directLight.visible && receiveShadow ) ? getShadow( directionalShadowMap[ i ], directionalLightShadow.shadowMapSize, directionalLightShadow.shadowIntensity, directionalLightShadow.shadowBias, directionalLightShadow.shadowRadius, vDirectionalShadowCoord[ i ] ) : 1.0;
		#endif
		RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if ( NUM_RECT_AREA_LIGHTS > 0 ) && defined( RE_Direct_RectArea )
	RectAreaLight rectAreaLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_RECT_AREA_LIGHTS; i ++ ) {
		rectAreaLight = rectAreaLights[ i ];
		RE_Direct_RectArea( rectAreaLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	}
	#pragma unroll_loop_end
#endif
#if defined( RE_IndirectDiffuse )
	vec3 irradiance = getAmbientLightIrradiance( ambientLightColor );
	#if ( NUM_HEMI_LIGHTS > 0 )
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_HEMI_LIGHTS; i ++ ) {
			irradiance += getHemisphereLightIrradiance( hemisphereLights[ i ], geometryNormal );
		}
		#pragma unroll_loop_end
	#endif
	#if NUM_LIGHT_PROBE_GRIDS > 0
		vec3 probeWorldPos = ( ( vec4( geometryPosition, 1.0 ) - viewMatrix[ 3 ] ) * viewMatrix ).xyz;
		vec3 probeWorldNormal = transformNormalByInverseViewMatrix( geometryNormal, viewMatrix );
		int probeGrid = - 1;
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_LIGHT_PROBE_GRIDS; i ++ ) {
			if ( isInsideLightProbeGrid( probeWorldPos, probeWorldNormal, probesMin[ i ], probesMax[ i ], probesResolution[ i ] ) ) probeGrid = UNROLLED_LOOP_INDEX;
		}
		#pragma unroll_loop_end
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_LIGHT_PROBE_GRIDS; i ++ ) {
			if ( probeGrid == UNROLLED_LOOP_INDEX ) irradiance += getLightProbeGridIrradiance( probesSH[ i ], probesMin[ i ], probesMax[ i ], probesResolution[ i ], probeWorldPos, probeWorldNormal ) * probesIntensity[ i ];
		}
		#pragma unroll_loop_end
	#endif
#endif
#if defined( RE_IndirectSpecular )
	#ifdef USE_ANISOTROPY
		vec3 radianceNormal = getAnisotropyBentNormal( geometryViewDir, geometryNormal, material.roughness, material.anisotropyB, material.anisotropy );
	#else
		vec3 radianceNormal = geometryNormal;
	#endif
	vec3 radiance = getIndirectLightRadiance( reflect( - geometryViewDir, radianceNormal ), radianceNormal, material.roughness );
	#ifdef USE_RETROREFLECTION
		radiance = mix( radiance, getIndirectLightRadiance( geometryViewDir, radianceNormal, material.roughness ), saturate( material.retroreflectivity ) );
	#endif
	vec3 clearcoatRadiance = vec3( 0.0 );
	#ifdef USE_CLEARCOAT
		clearcoatRadiance += getIndirectLightRadiance( reflect( - geometryViewDir, geometryClearcoatNormal ), geometryClearcoatNormal, material.clearcoatRoughness );
	#endif
#endif`,bd=`#if defined( RE_IndirectDiffuse )
	#ifdef USE_LIGHTMAP
		vec4 lightMapTexel = texture2D( lightMap, vLightMapUv );
		vec3 lightMapIrradiance = lightMapTexel.rgb * lightMapIntensity;
		irradiance += lightMapIrradiance;
	#endif
	#if defined( USE_ENVMAP ) && defined( ENVMAP_TYPE_PMREM )
		#if defined( STANDARD ) || defined( LAMBERT ) || defined( PHONG )
			irradiance += getIBLIrradiance( geometryNormal );
		#endif
	#endif
#endif
#if defined( USE_ENVMAP ) && defined( RE_IndirectSpecular )
	#ifdef USE_ANISOTROPY
		vec3 iblRadiance = getIBLAnisotropyRadiance( geometryViewDir, geometryNormal, material.roughness, material.anisotropyB, material.anisotropy );
	#else
		vec3 iblRadiance = getIBLRadiance( geometryViewDir, geometryNormal, material.roughness );
	#endif
	#ifdef USE_RETROREFLECTION
		#ifdef USE_ANISOTROPY
			vec3 retroIBLRadiance = getIBLAnisotropyRetroRadiance( geometryViewDir, geometryNormal, material.roughness, material.anisotropyB, material.anisotropy );
		#else
			vec3 retroIBLRadiance = getIBLRetroRadiance( geometryViewDir, geometryNormal, material.roughness );
		#endif
		iblRadiance = mix( iblRadiance, retroIBLRadiance, saturate( material.retroreflectivity ) );
	#endif
	radiance += iblRadiance;
	#ifdef USE_CLEARCOAT
		clearcoatRadiance += getIBLRadiance( geometryViewDir, geometryClearcoatNormal, material.clearcoatRoughness );
	#endif
#endif`,Td=`#if defined( RE_IndirectDiffuse )
	RE_IndirectDiffuse( irradiance, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
#endif
#if defined( RE_IndirectSpecular )
	RE_IndirectSpecular( radiance, clearcoatRadiance, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
#endif`,Ad=`#if NUM_LIGHT_PROBE_GRIDS > 0
uniform highp sampler3D probesSH[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesMin[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesMax[ NUM_LIGHT_PROBE_GRIDS ];
uniform vec3 probesResolution[ NUM_LIGHT_PROBE_GRIDS ];
uniform float probesIntensity[ NUM_LIGHT_PROBE_GRIDS ];
bool isInsideLightProbeGrid( vec3 worldPos, vec3 worldNormal, vec3 probesMin, vec3 probesMax, vec3 probesResolution ) {
	vec3 spacing = ( probesMax - probesMin ) / probesResolution;
	vec3 samplePos = worldPos + worldNormal * spacing * 0.5 * step( 1.5, probesResolution );
	vec3 margin = spacing * 0.01;
	return all( greaterThanEqual( samplePos, probesMin - margin ) ) && all( lessThanEqual( samplePos, probesMax + margin ) );
}
vec3 getLightProbeGridIrradiance( highp sampler3D probesSH, vec3 probesMin, vec3 probesMax, vec3 probesResolution, vec3 worldPos, vec3 worldNormal ) {
	vec3 res = probesResolution;
	vec3 gridRange = probesMax - probesMin;
	vec3 probeSpacing = gridRange / res;
	vec3 samplePos = worldPos + worldNormal * probeSpacing * 0.5;
	vec3 uvw = clamp( ( samplePos - probesMin ) / gridRange, 0.5 / res, 1.0 - 0.5 / res );
	float nz          = res.z;
	float paddedSlices = nz + 2.0;
	float atlasDepth  = 7.0 * paddedSlices;
	float uvZBase     = uvw.z * nz + 1.0;
	vec4 s0 = textureLod( probesSH, vec3( uvw.xy, ( uvZBase                       ) / atlasDepth ), 0.0 );
	vec4 s1 = textureLod( probesSH, vec3( uvw.xy, ( uvZBase +       paddedSlices   ) / atlasDepth ), 0.0 );
	vec4 s2 = textureLod( probesSH, vec3( uvw.xy, ( uvZBase + 2.0 * paddedSlices   ) / atlasDepth ), 0.0 );
	vec4 s3 = textureLod( probesSH, vec3( uvw.xy, ( uvZBase + 3.0 * paddedSlices   ) / atlasDepth ), 0.0 );
	vec4 s4 = textureLod( probesSH, vec3( uvw.xy, ( uvZBase + 4.0 * paddedSlices   ) / atlasDepth ), 0.0 );
	vec4 s5 = textureLod( probesSH, vec3( uvw.xy, ( uvZBase + 5.0 * paddedSlices   ) / atlasDepth ), 0.0 );
	vec4 s6 = textureLod( probesSH, vec3( uvw.xy, ( uvZBase + 6.0 * paddedSlices   ) / atlasDepth ), 0.0 );
	vec3 c0 = s0.xyz;
	vec3 c1 = vec3( s0.w, s1.xy );
	vec3 c2 = vec3( s1.zw, s2.x );
	vec3 c3 = s2.yzw;
	vec3 c4 = s3.xyz;
	vec3 c5 = vec3( s3.w, s4.xy );
	vec3 c6 = vec3( s4.zw, s5.x );
	vec3 c7 = s5.yzw;
	vec3 c8 = s6.xyz;
	float x = worldNormal.x, y = worldNormal.y, z = worldNormal.z;
	vec3 result = c0 * 0.886227;
	result += c1 * 2.0 * 0.511664 * y;
	result += c2 * 2.0 * 0.511664 * z;
	result += c3 * 2.0 * 0.511664 * x;
	result += c4 * 2.0 * 0.429043 * x * y;
	result += c5 * 2.0 * 0.429043 * y * z;
	result += c6 * ( 0.743125 * z * z - 0.247708 );
	result += c7 * 2.0 * 0.429043 * x * z;
	result += c8 * 0.429043 * ( x * x - y * y );
	return max( result, vec3( 0.0 ) );
}
#endif`,Ed=`#if defined( USE_LOGARITHMIC_DEPTH_BUFFER )
	gl_FragDepth = vIsPerspective == 0.0 ? gl_FragCoord.z : log2( vFragDepth ) * logDepthBufFC * 0.5;
#endif`,wd=`#if defined( USE_LOGARITHMIC_DEPTH_BUFFER )
	uniform float logDepthBufFC;
	varying float vFragDepth;
	varying float vIsPerspective;
#endif`,Rd=`#ifdef USE_LOGARITHMIC_DEPTH_BUFFER
	varying float vFragDepth;
	varying float vIsPerspective;
#endif`,Cd=`#ifdef USE_LOGARITHMIC_DEPTH_BUFFER
	vFragDepth = 1.0 + gl_Position.w;
	vIsPerspective = float( isPerspectiveMatrix( projectionMatrix ) );
#endif`,Id=`#ifdef USE_MAP
	vec4 sampledDiffuseColor = texture2D( map, vMapUv );
	#ifdef DECODE_VIDEO_TEXTURE
		sampledDiffuseColor = sRGBTransferEOTF( sampledDiffuseColor );
	#endif
	diffuseColor *= sampledDiffuseColor;
#endif`,Pd=`#ifdef USE_MAP
	uniform sampler2D map;
#endif`,Ld=`#if defined( USE_MAP ) || defined( USE_ALPHAMAP )
	#if defined( USE_POINTS_UV )
		vec2 uv = vUv;
	#else
		vec2 uv = ( uvTransform * vec3( gl_PointCoord.x, 1.0 - gl_PointCoord.y, 1 ) ).xy;
	#endif
#endif
#ifdef USE_MAP
	diffuseColor *= texture2D( map, uv );
#endif
#ifdef USE_ALPHAMAP
	diffuseColor.a *= texture2D( alphaMap, uv ).g;
#endif`,Dd=`#if defined( USE_POINTS_UV )
	varying vec2 vUv;
#else
	#if defined( USE_MAP ) || defined( USE_ALPHAMAP )
		uniform mat3 uvTransform;
	#endif
#endif
#ifdef USE_MAP
	uniform sampler2D map;
#endif
#ifdef USE_ALPHAMAP
	uniform sampler2D alphaMap;
#endif`,Nd=`float metalnessFactor = metalness;
#ifdef USE_METALNESSMAP
	vec4 texelMetalness = texture2D( metalnessMap, vMetalnessMapUv );
	metalnessFactor *= texelMetalness.b;
#endif`,Ud=`#ifdef USE_METALNESSMAP
	uniform sampler2D metalnessMap;
#endif`,Fd=`#ifdef USE_INSTANCING_MORPH
	float morphTargetInfluences[ MORPHTARGETS_COUNT ];
	float morphTargetBaseInfluence = texelFetch( morphTexture, ivec2( 0, gl_InstanceID ), 0 ).r;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		morphTargetInfluences[i] =  texelFetch( morphTexture, ivec2( i + 1, gl_InstanceID ), 0 ).r;
	}
#endif`,Od=`#if defined( USE_MORPHCOLORS )
	#if defined( USE_COLOR_ALPHA )
		vColor *= morphTargetBaseInfluence;
	#elif defined( USE_COLOR )
		vColor.rgb *= morphTargetBaseInfluence;
	#endif
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		#if defined( USE_COLOR_ALPHA )
			if ( morphTargetInfluences[ i ] != 0.0 ) vColor += getMorph( gl_VertexID, i, 2 ) * morphTargetInfluences[ i ];
		#elif defined( USE_COLOR )
			if ( morphTargetInfluences[ i ] != 0.0 ) vColor.rgb += getMorph( gl_VertexID, i, 2 ).rgb * morphTargetInfluences[ i ];
		#endif
	}
#endif`,Bd=`#ifdef USE_MORPHNORMALS
	objectNormal *= morphTargetBaseInfluence;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		if ( morphTargetInfluences[ i ] != 0.0 ) objectNormal += getMorph( gl_VertexID, i, 1 ).xyz * morphTargetInfluences[ i ];
	}
#endif`,zd=`#ifdef USE_MORPHTARGETS
	#ifndef USE_INSTANCING_MORPH
		uniform float morphTargetBaseInfluence;
		uniform float morphTargetInfluences[ MORPHTARGETS_COUNT ];
	#endif
	uniform sampler2DArray morphTargetsTexture;
	uniform ivec2 morphTargetsTextureSize;
	vec4 getMorph( const in int vertexIndex, const in int morphTargetIndex, const in int offset ) {
		int texelIndex = vertexIndex * MORPHTARGETS_TEXTURE_STRIDE + offset;
		int y = texelIndex / morphTargetsTextureSize.x;
		int x = texelIndex - y * morphTargetsTextureSize.x;
		ivec3 morphUV = ivec3( x, y, morphTargetIndex );
		return texelFetch( morphTargetsTexture, morphUV, 0 );
	}
#endif`,kd=`#ifdef USE_MORPHTARGETS
	transformed *= morphTargetBaseInfluence;
	for ( int i = 0; i < MORPHTARGETS_COUNT; i ++ ) {
		if ( morphTargetInfluences[ i ] != 0.0 ) transformed += getMorph( gl_VertexID, i, 0 ).xyz * morphTargetInfluences[ i ];
	}
#endif`,Vd=`float faceDirection = gl_FrontFacing ? 1.0 : - 1.0;
#ifdef FLAT_SHADED
	vec3 fdx = dFdx( vViewPosition );
	vec3 fdy = dFdy( vViewPosition );
	vec3 normal = normalize( cross( fdx, fdy ) );
#else
	vec3 normal = normalize( vNormal );
	#ifdef DOUBLE_SIDED
		normal *= faceDirection;
	#endif
#endif
#if defined( USE_NORMALMAP_TANGENTSPACE ) || defined( USE_CLEARCOAT_NORMALMAP ) || defined( USE_ANISOTROPY )
	#ifdef USE_TANGENT
		mat3 tbn = mat3( normalize( vTangent ), normalize( vBitangent ), normal );
	#else
		mat3 tbn = getTangentFrame( - vViewPosition, normal,
		#if defined( USE_NORMALMAP )
			vNormalMapUv
		#elif defined( USE_CLEARCOAT_NORMALMAP )
			vClearcoatNormalMapUv
		#else
			vUv
		#endif
		);
	#endif
	#ifdef DOUBLE_SIDED
		tbn[0] *= faceDirection;
		tbn[1] *= faceDirection;
	#endif
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	#ifdef USE_TANGENT
		mat3 tbn2 = mat3( normalize( vTangent ), normalize( vBitangent ), normal );
	#else
		mat3 tbn2 = getTangentFrame( - vViewPosition, normal, vClearcoatNormalMapUv );
	#endif
	#ifdef DOUBLE_SIDED
		tbn2[0] *= faceDirection;
		tbn2[1] *= faceDirection;
	#endif
#endif
vec3 nonPerturbedNormal = normal;`,Gd=`#ifdef USE_NORMALMAP_OBJECTSPACE
	normal = texture2D( normalMap, vNormalMapUv ).xyz * 2.0 - 1.0;
	#ifdef FLIP_SIDED
		normal = - normal;
	#endif
	#ifdef DOUBLE_SIDED
		normal = normal * faceDirection;
	#endif
	normal = normalize( normalMatrix * normal );
#elif defined( USE_NORMALMAP_TANGENTSPACE )
	vec3 mapN = texture2D( normalMap, vNormalMapUv ).xyz * 2.0 - 1.0;
	#if defined( USE_PACKED_NORMALMAP )
		mapN = vec3( mapN.xy, sqrt( saturate( 1.0 - dot( mapN.xy, mapN.xy ) ) ) );
	#endif
	mapN.xy *= normalScale;
	normal = normalize( tbn * mapN );
#elif defined( USE_BUMPMAP )
	normal = perturbNormalArb( - vViewPosition, normal, dHdxy_fwd(), faceDirection );
#endif`,Hd=`#ifndef FLAT_SHADED
	varying vec3 vNormal;
	#ifdef USE_TANGENT
		varying vec3 vTangent;
		varying vec3 vBitangent;
	#endif
#endif`,Wd=`#ifndef FLAT_SHADED
	varying vec3 vNormal;
	#ifdef USE_TANGENT
		varying vec3 vTangent;
		varying vec3 vBitangent;
	#endif
#endif`,Xd=`#ifndef FLAT_SHADED
	vNormal = normalize( transformedNormal );
	#ifdef USE_TANGENT
		vTangent = normalize( transformedTangent );
		vBitangent = normalize( cross( vNormal, vTangent ) * tangent.w );
		#ifdef FLIP_SIDED
			vBitangent = - vBitangent;
		#endif
	#endif
#endif`,qd=`#ifdef USE_NORMALMAP
	uniform sampler2D normalMap;
	uniform vec2 normalScale;
#endif
#ifdef USE_NORMALMAP_OBJECTSPACE
	uniform mat3 normalMatrix;
#endif
#if ! defined ( USE_TANGENT ) && ( defined ( USE_NORMALMAP_TANGENTSPACE ) || defined ( USE_CLEARCOAT_NORMALMAP ) || defined( USE_ANISOTROPY ) )
	mat3 getTangentFrame( vec3 eye_pos, vec3 surf_norm, vec2 uv ) {
		vec3 q0 = dFdx( eye_pos.xyz );
		vec3 q1 = dFdy( eye_pos.xyz );
		vec2 st0 = dFdx( uv.st );
		vec2 st1 = dFdy( uv.st );
		vec3 N = surf_norm;
		vec3 q1perp = cross( q1, N );
		vec3 q0perp = cross( N, q0 );
		vec3 T = q1perp * st0.x + q0perp * st1.x;
		vec3 B = q1perp * st0.y + q0perp * st1.y;
		float det = max( dot( T, T ), dot( B, B ) );
		float scale = ( det == 0.0 ) ? 0.0 : inversesqrt( det );
		return mat3( T * scale, B * scale, N );
	}
#endif`,Yd=`#ifdef USE_CLEARCOAT
	vec3 clearcoatNormal = nonPerturbedNormal;
#endif`,Zd=`#ifdef USE_CLEARCOAT_NORMALMAP
	vec3 clearcoatMapN = texture2D( clearcoatNormalMap, vClearcoatNormalMapUv ).xyz * 2.0 - 1.0;
	clearcoatMapN.xy *= clearcoatNormalScale;
	clearcoatNormal = normalize( tbn2 * clearcoatMapN );
#endif`,Jd=`#ifdef USE_CLEARCOATMAP
	uniform sampler2D clearcoatMap;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	uniform sampler2D clearcoatNormalMap;
	uniform vec2 clearcoatNormalScale;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	uniform sampler2D clearcoatRoughnessMap;
#endif`,$d=`#ifdef USE_IRIDESCENCEMAP
	uniform sampler2D iridescenceMap;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	uniform sampler2D iridescenceThicknessMap;
#endif`,Kd=`#ifdef OPAQUE
diffuseColor.a = 1.0;
#endif
#ifdef USE_TRANSMISSION
diffuseColor.a *= material.transmissionAlpha;
#endif
gl_FragColor = vec4( outgoingLight, diffuseColor.a );`,Qd=`vec3 packNormalToRGB( const in vec3 normal ) {
	return normalize( normal ) * 0.5 + 0.5;
}
vec3 unpackRGBToNormal( const in vec3 rgb ) {
	return 2.0 * rgb.xyz - 1.0;
}
const float PackUpscale = 256. / 255.;const float UnpackDownscale = 255. / 256.;const float ShiftRight8 = 1. / 256.;
const float Inv255 = 1. / 255.;
const vec4 PackFactors = vec4( 1.0, 256.0, 256.0 * 256.0, 256.0 * 256.0 * 256.0 );
const vec2 UnpackFactors2 = vec2( UnpackDownscale, 1.0 / PackFactors.g );
const vec3 UnpackFactors3 = vec3( UnpackDownscale / PackFactors.rg, 1.0 / PackFactors.b );
const vec4 UnpackFactors4 = vec4( UnpackDownscale / PackFactors.rgb, 1.0 / PackFactors.a );
vec4 packDepthToRGBA( const in float v ) {
	if( v <= 0.0 )
		return vec4( 0., 0., 0., 0. );
	if( v >= 1.0 )
		return vec4( 1., 1., 1., 1. );
	float vuf;
	float af = modf( v * PackFactors.a, vuf );
	float bf = modf( vuf * ShiftRight8, vuf );
	float gf = modf( vuf * ShiftRight8, vuf );
	return vec4( vuf * Inv255, gf * PackUpscale, bf * PackUpscale, af );
}
vec3 packDepthToRGB( const in float v ) {
	if( v <= 0.0 )
		return vec3( 0., 0., 0. );
	if( v >= 1.0 )
		return vec3( 1., 1., 1. );
	float vuf;
	float bf = modf( v * PackFactors.b, vuf );
	float gf = modf( vuf * ShiftRight8, vuf );
	return vec3( vuf * Inv255, gf * PackUpscale, bf );
}
vec2 packDepthToRG( const in float v ) {
	if( v <= 0.0 )
		return vec2( 0., 0. );
	if( v >= 1.0 )
		return vec2( 1., 1. );
	float vuf;
	float gf = modf( v * 256., vuf );
	return vec2( vuf * Inv255, gf );
}
float unpackRGBAToDepth( const in vec4 v ) {
	return dot( v, UnpackFactors4 );
}
float unpackRGBToDepth( const in vec3 v ) {
	return dot( v, UnpackFactors3 );
}
float unpackRGToDepth( const in vec2 v ) {
	return v.r * UnpackFactors2.r + v.g * UnpackFactors2.g;
}
vec4 pack2HalfToRGBA( const in vec2 v ) {
	vec4 r = vec4( v.x, fract( v.x * 255.0 ), v.y, fract( v.y * 255.0 ) );
	return vec4( r.x - r.y / 255.0, r.y, r.z - r.w / 255.0, r.w );
}
vec2 unpackRGBATo2Half( const in vec4 v ) {
	return vec2( v.x + ( v.y / 255.0 ), v.z + ( v.w / 255.0 ) );
}
float viewZToOrthographicDepth( const in float viewZ, const in float near, const in float far ) {
	return ( viewZ + near ) / ( near - far );
}
float orthographicDepthToViewZ( const in float depth, const in float near, const in float far ) {
	#ifdef USE_REVERSED_DEPTH_BUFFER
	
		return depth * ( far - near ) - far;
	#else
		return depth * ( near - far ) - near;
	#endif
}
float viewZToPerspectiveDepth( const in float viewZ, const in float near, const in float far ) {
	return ( ( near + viewZ ) * far ) / ( ( far - near ) * viewZ );
}
float perspectiveDepthToViewZ( const in float depth, const in float near, const in float far ) {
	
	#ifdef USE_REVERSED_DEPTH_BUFFER
		return ( near * far ) / ( ( near - far ) * depth - near );
	#else
		return ( near * far ) / ( ( far - near ) * depth - far );
	#endif
}`,jd=`#ifdef PREMULTIPLIED_ALPHA
	gl_FragColor.rgb *= gl_FragColor.a;
#endif`,tf=`vec4 mvPosition = vec4( transformed, 1.0 );
#ifdef USE_BATCHING
	mvPosition = batchingMatrix * mvPosition;
#endif
#ifdef USE_INSTANCING
	mvPosition = instanceMatrix * mvPosition;
#endif
mvPosition = modelViewMatrix * mvPosition;
gl_Position = projectionMatrix * mvPosition;`,ef=`#ifdef DITHERING
	gl_FragColor.rgb = dithering( gl_FragColor.rgb );
#endif`,nf=`#ifdef DITHERING
	vec3 dithering( vec3 color ) {
		float grid_position = rand( gl_FragCoord.xy );
		vec3 dither_shift_RGB = vec3( 0.25 / 255.0, -0.25 / 255.0, 0.25 / 255.0 );
		dither_shift_RGB = mix( 2.0 * dither_shift_RGB, -2.0 * dither_shift_RGB, grid_position );
		return color + dither_shift_RGB;
	}
#endif`,sf=`float roughnessFactor = roughness;
#ifdef USE_ROUGHNESSMAP
	vec4 texelRoughness = texture2D( roughnessMap, vRoughnessMapUv );
	roughnessFactor *= texelRoughness.g;
#endif`,rf=`#ifdef USE_ROUGHNESSMAP
	uniform sampler2D roughnessMap;
#endif`,af=`#if NUM_SPOT_LIGHT_COORDS > 0
	varying vec4 vSpotLightCoord[ NUM_SPOT_LIGHT_COORDS ];
#endif
#if NUM_SPOT_LIGHT_MAPS > 0
	uniform sampler2D spotLightMap[ NUM_SPOT_LIGHT_MAPS ];
#endif
#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
		#define SUN_LIGHT_CASCADES 2
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow sunShadowMap[ NUM_SUN_LIGHT_SHADOWS ];
		#else
			uniform sampler2D sunShadowMap[ NUM_SUN_LIGHT_SHADOWS ];
		#endif
		uniform mat4 sunShadowMatrix[ NUM_SUN_LIGHT_SHADOWS * SUN_LIGHT_CASCADES ];
		uniform vec4 sunShadowCascade[ NUM_SUN_LIGHT_SHADOWS * SUN_LIGHT_CASCADES ];
		varying vec4 vSunShadowWorldPosition;
		varying vec3 vSunShadowWorldNormal;
		struct SunLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SunLightShadow sunLightShadows[ NUM_SUN_LIGHT_SHADOWS ];
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow directionalShadowMap[ NUM_DIR_LIGHT_SHADOWS ];
		#else
			uniform sampler2D directionalShadowMap[ NUM_DIR_LIGHT_SHADOWS ];
		#endif
		varying vec4 vDirectionalShadowCoord[ NUM_DIR_LIGHT_SHADOWS ];
		struct DirectionalLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform DirectionalLightShadow directionalLightShadows[ NUM_DIR_LIGHT_SHADOWS ];
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform sampler2DShadow spotShadowMap[ NUM_SPOT_LIGHT_SHADOWS ];
		#else
			uniform sampler2D spotShadowMap[ NUM_SPOT_LIGHT_SHADOWS ];
		#endif
		struct SpotLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SpotLightShadow spotLightShadows[ NUM_SPOT_LIGHT_SHADOWS ];
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		#if defined( SHADOWMAP_TYPE_PCF )
			uniform samplerCubeShadow pointShadowMap[ NUM_POINT_LIGHT_SHADOWS ];
		#elif defined( SHADOWMAP_TYPE_BASIC )
			uniform samplerCube pointShadowMap[ NUM_POINT_LIGHT_SHADOWS ];
		#endif
		varying vec4 vPointShadowCoord[ NUM_POINT_LIGHT_SHADOWS ];
		struct PointLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
			float shadowCameraNear;
			float shadowCameraFar;
		};
		uniform PointLightShadow pointLightShadows[ NUM_POINT_LIGHT_SHADOWS ];
	#endif
	#if defined( SHADOWMAP_TYPE_PCF )
		float interleavedGradientNoise( vec2 position ) {
			return fract( 52.9829189 * fract( dot( position, vec2( 0.06711056, 0.00583715 ) ) ) );
		}
		vec2 vogelDiskSample( int sampleIndex, int samplesCount, float phi ) {
			const float goldenAngle = 2.399963229728653;
			float r = sqrt( ( float( sampleIndex ) + 0.5 ) / float( samplesCount ) );
			float theta = float( sampleIndex ) * goldenAngle + phi;
			return vec2( cos( theta ), sin( theta ) ) * r;
		}
	#endif
	#if defined( SHADOWMAP_TYPE_PCF )
		float getShadow( sampler2DShadow shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				vec2 texelSize = vec2( 1.0 ) / shadowMapSize;
				vec2 radius = shadowRadius * texelSize;
				float phi = interleavedGradientNoise( gl_FragCoord.xy ) * PI2;
				shadow = (
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 0, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 1, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 2, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 3, 5, phi ) * radius, shadowCoord.z ) ) +
					texture( shadowMap, vec3( shadowCoord.xy + vogelDiskSample( 4, 5, phi ) * radius, shadowCoord.z ) )
				) * 0.2;
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#elif defined( SHADOWMAP_TYPE_VSM )
		float getShadow( sampler2D shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				vec2 distribution = textureLod( shadowMap, shadowCoord.xy, 0.0 ).rg;
				float mean = distribution.x;
				float variance = distribution.y * distribution.y;
				#ifdef USE_REVERSED_DEPTH_BUFFER
					float hard_shadow = step( mean, shadowCoord.z );
				#else
					float hard_shadow = step( shadowCoord.z, mean );
				#endif
				
				if ( hard_shadow == 1.0 ) {
					shadow = 1.0;
				} else {
					variance = max( variance, 0.0000001 );
					float d = shadowCoord.z - mean;
					float p_max = variance / ( variance + d * d );
					p_max = clamp( ( p_max - 0.3 ) / 0.65, 0.0, 1.0 );
					shadow = max( hard_shadow, p_max );
				}
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#else
		float getShadow( sampler2D shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord ) {
			float shadow = 1.0;
			shadowCoord.xyz /= shadowCoord.w;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				shadowCoord.z -= shadowBias;
			#else
				shadowCoord.z += shadowBias;
			#endif
			bool inFrustum = shadowCoord.x >= 0.0 && shadowCoord.x <= 1.0 && shadowCoord.y >= 0.0 && shadowCoord.y <= 1.0;
			bool frustumTest = inFrustum && shadowCoord.z <= 1.0;
			if ( frustumTest ) {
				float depth = textureLod( shadowMap, shadowCoord.xy, 0.0 ).r;
				#ifdef USE_REVERSED_DEPTH_BUFFER
					shadow = step( depth, shadowCoord.z );
				#else
					shadow = step( shadowCoord.z, depth );
				#endif
			}
			return mix( 1.0, shadow, shadowIntensity );
		}
	#endif
	#if NUM_SUN_LIGHT_SHADOWS > 0
		float getSunShadow(
			#if defined( SHADOWMAP_TYPE_PCF )
				sampler2DShadow shadowMap,
			#else
				sampler2D shadowMap,
			#endif
			SunLightShadow sunLightShadow,
			int shadowIndex
		) {
			vec4 shadowWorldPosition = vec4( vSunShadowWorldPosition.xyz + vSunShadowWorldNormal * sunLightShadow.shadowNormalBias, 1.0 );
			float viewDepth = vSunShadowWorldPosition.w;
			int cascadeOffset = shadowIndex * SUN_LIGHT_CASCADES;
			float shadow = 1.0;
			for ( int i = SUN_LIGHT_CASCADES - 1; i >= 0; i -- ) {
				vec4 cascade = sunShadowCascade[ cascadeOffset + i ];
				if ( viewDepth >= cascade.x && viewDepth < cascade.y ) {
					float cascadeShadow = getShadow(
						shadowMap,
						sunLightShadow.shadowMapSize,
						sunLightShadow.shadowIntensity,
						sunLightShadow.shadowBias,
						sunLightShadow.shadowRadius,
						sunShadowMatrix[ cascadeOffset + i ] * shadowWorldPosition
					);
					shadow = mix( cascadeShadow, shadow, smoothstep( cascade.z, cascade.y, viewDepth ) );
				}
			}
			return shadow;
		}
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
	#if defined( SHADOWMAP_TYPE_PCF )
	float getPointShadow( samplerCubeShadow shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord, float shadowCameraNear, float shadowCameraFar ) {
		float shadow = 1.0;
		vec3 lightToPosition = shadowCoord.xyz;
		vec3 bd3D = normalize( lightToPosition );
		vec3 absVec = abs( lightToPosition );
		float viewSpaceZ = max( max( absVec.x, absVec.y ), absVec.z );
		if ( viewSpaceZ - shadowCameraFar <= 0.0 && viewSpaceZ - shadowCameraNear >= 0.0 ) {
			float lightDistance = length( lightToPosition );
			float depthRange = shadowCameraFar - shadowCameraNear;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				float depthA = - shadowCameraNear / depthRange - shadowBias;
				float depthB = shadowCameraNear * shadowCameraFar / ( depthRange * lightDistance );
			#else
				float depthA = shadowCameraFar / depthRange + shadowBias;
				float depthB = - shadowCameraNear * shadowCameraFar / ( depthRange * lightDistance );
			#endif
			float texelSize = shadowRadius / shadowMapSize.x;
			vec3 absDir = abs( bd3D );
			vec3 tangent = absDir.x > absDir.z ? vec3( 0.0, 1.0, 0.0 ) : vec3( 1.0, 0.0, 0.0 );
			tangent = normalize( cross( bd3D, tangent ) );
			vec3 bitangent = cross( bd3D, tangent );
			float phi = interleavedGradientNoise( gl_FragCoord.xy ) * PI2;
			shadow = 0.0;
			for ( int i = 0; i < 5; i ++ ) {
				vec2 offset = vogelDiskSample( i, 5, phi );
				vec3 direction = bd3D + ( tangent * offset.x + bitangent * offset.y ) * texelSize;
				vec3 absDirection = abs( direction );
				float dp = depthA + depthB / max( max( absDirection.x, absDirection.y ), absDirection.z );
				shadow += texture( shadowMap, vec4( direction, dp ) );
			}
			shadow *= 0.2;
		}
		return mix( 1.0, shadow, shadowIntensity );
	}
	#elif defined( SHADOWMAP_TYPE_BASIC )
	float getPointShadow( samplerCube shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, vec4 shadowCoord, float shadowCameraNear, float shadowCameraFar ) {
		float shadow = 1.0;
		vec3 lightToPosition = shadowCoord.xyz;
		vec3 absVec = abs( lightToPosition );
		float viewSpaceZ = max( max( absVec.x, absVec.y ), absVec.z );
		if ( viewSpaceZ - shadowCameraFar <= 0.0 && viewSpaceZ - shadowCameraNear >= 0.0 ) {
			float dp = ( shadowCameraFar * ( viewSpaceZ - shadowCameraNear ) ) / ( viewSpaceZ * ( shadowCameraFar - shadowCameraNear ) );
			dp += shadowBias;
			vec3 bd3D = normalize( lightToPosition );
			float depth = textureLod( shadowMap, bd3D, 0.0 ).r;
			#ifdef USE_REVERSED_DEPTH_BUFFER
				depth = 1.0 - depth;
			#endif
			shadow = step( dp, depth );
		}
		return mix( 1.0, shadow, shadowIntensity );
	}
	#endif
	#endif
#endif`,of=`#if NUM_SPOT_LIGHT_COORDS > 0
	uniform mat4 spotLightMatrix[ NUM_SPOT_LIGHT_COORDS ];
	varying vec4 vSpotLightCoord[ NUM_SPOT_LIGHT_COORDS ];
#endif
#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
		varying vec4 vSunShadowWorldPosition;
		varying vec3 vSunShadowWorldNormal;
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		uniform mat4 directionalShadowMatrix[ NUM_DIR_LIGHT_SHADOWS ];
		varying vec4 vDirectionalShadowCoord[ NUM_DIR_LIGHT_SHADOWS ];
		struct DirectionalLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform DirectionalLightShadow directionalLightShadows[ NUM_DIR_LIGHT_SHADOWS ];
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
		struct SpotLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
		};
		uniform SpotLightShadow spotLightShadows[ NUM_SPOT_LIGHT_SHADOWS ];
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		uniform mat4 pointShadowMatrix[ NUM_POINT_LIGHT_SHADOWS ];
		varying vec4 vPointShadowCoord[ NUM_POINT_LIGHT_SHADOWS ];
		struct PointLightShadow {
			float shadowIntensity;
			float shadowBias;
			float shadowNormalBias;
			float shadowRadius;
			vec2 shadowMapSize;
			float shadowCameraNear;
			float shadowCameraFar;
		};
		uniform PointLightShadow pointLightShadows[ NUM_POINT_LIGHT_SHADOWS ];
	#endif
#endif`,lf=`#if ( defined( USE_SHADOWMAP ) && ( NUM_DIR_LIGHT_SHADOWS > 0 || NUM_SUN_LIGHT_SHADOWS > 0 || NUM_POINT_LIGHT_SHADOWS > 0 ) ) || ( NUM_SPOT_LIGHT_COORDS > 0 )
	#ifdef HAS_NORMAL
		vec3 shadowWorldNormal = transformNormalByInverseViewMatrix( transformedNormal, viewMatrix );
	#else
		vec3 shadowWorldNormal = vec3( 0.0 );
	#endif
	vec4 shadowWorldPosition;
#endif
#if defined( USE_SHADOWMAP )
	#if NUM_SUN_LIGHT_SHADOWS > 0
		vSunShadowWorldPosition = vec4( worldPosition.xyz, - mvPosition.z );
		vSunShadowWorldNormal = shadowWorldNormal;
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_DIR_LIGHT_SHADOWS; i ++ ) {
			shadowWorldPosition = worldPosition + vec4( shadowWorldNormal * directionalLightShadows[ i ].shadowNormalBias, 0 );
			vDirectionalShadowCoord[ i ] = directionalShadowMatrix[ i ] * shadowWorldPosition;
		}
		#pragma unroll_loop_end
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0
		#pragma unroll_loop_start
		for ( int i = 0; i < NUM_POINT_LIGHT_SHADOWS; i ++ ) {
			shadowWorldPosition = worldPosition + vec4( shadowWorldNormal * pointLightShadows[ i ].shadowNormalBias, 0 );
			vPointShadowCoord[ i ] = pointShadowMatrix[ i ] * shadowWorldPosition;
		}
		#pragma unroll_loop_end
	#endif
#endif
#if NUM_SPOT_LIGHT_COORDS > 0
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHT_COORDS; i ++ ) {
		shadowWorldPosition = worldPosition;
		#if ( defined( USE_SHADOWMAP ) && UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
			shadowWorldPosition.xyz += shadowWorldNormal * spotLightShadows[ i ].shadowNormalBias;
		#endif
		vSpotLightCoord[ i ] = spotLightMatrix[ i ] * shadowWorldPosition;
	}
	#pragma unroll_loop_end
#endif`,cf=`float getShadowMask() {
	float shadow = 1.0;
	#ifdef USE_SHADOWMAP
	#if NUM_SUN_LIGHT_SHADOWS > 0
	SunLightShadow sunLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SUN_LIGHT_SHADOWS; i ++ ) {
		sunLight = sunLightShadows[ i ];
		shadow *= receiveShadow ? getSunShadow( sunShadowMap[ i ], sunLight, UNROLLED_LOOP_INDEX ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_DIR_LIGHT_SHADOWS > 0
	DirectionalLightShadow directionalLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_DIR_LIGHT_SHADOWS; i ++ ) {
		directionalLight = directionalLightShadows[ i ];
		shadow *= receiveShadow ? getShadow( directionalShadowMap[ i ], directionalLight.shadowMapSize, directionalLight.shadowIntensity, directionalLight.shadowBias, directionalLight.shadowRadius, vDirectionalShadowCoord[ i ] ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_SPOT_LIGHT_SHADOWS > 0
	SpotLightShadow spotLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHT_SHADOWS; i ++ ) {
		spotLight = spotLightShadows[ i ];
		shadow *= receiveShadow ? getShadow( spotShadowMap[ i ], spotLight.shadowMapSize, spotLight.shadowIntensity, spotLight.shadowBias, spotLight.shadowRadius, vSpotLightCoord[ i ] ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_POINT_LIGHT_SHADOWS > 0 && ( defined( SHADOWMAP_TYPE_PCF ) || defined( SHADOWMAP_TYPE_BASIC ) )
	PointLightShadow pointLight;
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_POINT_LIGHT_SHADOWS; i ++ ) {
		pointLight = pointLightShadows[ i ];
		shadow *= receiveShadow ? getPointShadow( pointShadowMap[ i ], pointLight.shadowMapSize, pointLight.shadowIntensity, pointLight.shadowBias, pointLight.shadowRadius, vPointShadowCoord[ i ], pointLight.shadowCameraNear, pointLight.shadowCameraFar ) : 1.0;
	}
	#pragma unroll_loop_end
	#endif
	#endif
	return shadow;
}`,hf=`#ifdef USE_SKINNING
	mat4 boneMatX = getBoneMatrix( skinIndex.x );
	mat4 boneMatY = getBoneMatrix( skinIndex.y );
	mat4 boneMatZ = getBoneMatrix( skinIndex.z );
	mat4 boneMatW = getBoneMatrix( skinIndex.w );
#endif`,uf=`#ifdef USE_SKINNING
	uniform mat4 bindMatrix;
	uniform mat4 bindMatrixInverse;
	uniform highp sampler2D boneTexture;
	mat4 getBoneMatrix( const in float i ) {
		int size = textureSize( boneTexture, 0 ).x;
		int j = int( i ) * 4;
		int x = j % size;
		int y = j / size;
		vec4 v1 = texelFetch( boneTexture, ivec2( x, y ), 0 );
		vec4 v2 = texelFetch( boneTexture, ivec2( x + 1, y ), 0 );
		vec4 v3 = texelFetch( boneTexture, ivec2( x + 2, y ), 0 );
		vec4 v4 = texelFetch( boneTexture, ivec2( x + 3, y ), 0 );
		return mat4( v1, v2, v3, v4 );
	}
#endif`,df=`#ifdef USE_SKINNING
	vec4 skinVertex = bindMatrix * vec4( transformed, 1.0 );
	vec4 skinned = vec4( 0.0 );
	skinned += boneMatX * skinVertex * skinWeight.x;
	skinned += boneMatY * skinVertex * skinWeight.y;
	skinned += boneMatZ * skinVertex * skinWeight.z;
	skinned += boneMatW * skinVertex * skinWeight.w;
	transformed = ( bindMatrixInverse * skinned ).xyz;
#endif`,ff=`#ifdef USE_SKINNING
	mat4 skinMatrix = mat4( 0.0 );
	skinMatrix += skinWeight.x * boneMatX;
	skinMatrix += skinWeight.y * boneMatY;
	skinMatrix += skinWeight.z * boneMatZ;
	skinMatrix += skinWeight.w * boneMatW;
	skinMatrix = bindMatrixInverse * skinMatrix * bindMatrix;
	objectNormal = vec4( skinMatrix * vec4( objectNormal, 0.0 ) ).xyz;
	#ifdef USE_TANGENT
		objectTangent = vec4( skinMatrix * vec4( objectTangent, 0.0 ) ).xyz;
	#endif
#endif`,pf=`float specularStrength;
#ifdef USE_SPECULARMAP
	vec4 texelSpecular = texture2D( specularMap, vSpecularMapUv );
	specularStrength = texelSpecular.r;
#else
	specularStrength = 1.0;
#endif`,mf=`#ifdef USE_SPECULARMAP
	uniform sampler2D specularMap;
#endif`,gf=`#if defined( TONE_MAPPING )
	gl_FragColor.rgb = toneMapping( gl_FragColor.rgb );
#endif`,_f=`#ifndef saturate
#define saturate( a ) clamp( a, 0.0, 1.0 )
#endif
uniform float toneMappingExposure;
vec3 LinearToneMapping( vec3 color ) {
	return saturate( toneMappingExposure * color );
}
vec3 ReinhardToneMapping( vec3 color ) {
	color *= toneMappingExposure;
	return saturate( color / ( vec3( 1.0 ) + color ) );
}
vec3 CineonToneMapping( vec3 color ) {
	color *= toneMappingExposure;
	color = max( vec3( 0.0 ), color - 0.004 );
	return pow( ( color * ( 6.2 * color + 0.5 ) ) / ( color * ( 6.2 * color + 1.7 ) + 0.06 ), vec3( 2.2 ) );
}
vec3 RRTAndODTFit( vec3 v ) {
	vec3 a = v * ( v + 0.0245786 ) - 0.000090537;
	vec3 b = v * ( 0.983729 * v + 0.4329510 ) + 0.238081;
	return a / b;
}
vec3 ACESFilmicToneMapping( vec3 color ) {
	const mat3 ACESInputMat = mat3(
		vec3( 0.59719, 0.07600, 0.02840 ),		vec3( 0.35458, 0.90834, 0.13383 ),
		vec3( 0.04823, 0.01566, 0.83777 )
	);
	const mat3 ACESOutputMat = mat3(
		vec3(  1.60475, -0.10208, -0.00327 ),		vec3( -0.53108,  1.10813, -0.07276 ),
		vec3( -0.07367, -0.00605,  1.07602 )
	);
	color *= toneMappingExposure / 0.6;
	color = ACESInputMat * color;
	color = RRTAndODTFit( color );
	color = ACESOutputMat * color;
	return saturate( color );
}
const mat3 LINEAR_REC2020_TO_LINEAR_SRGB = mat3(
	vec3( 1.6605, - 0.1246, - 0.0182 ),
	vec3( - 0.5876, 1.1329, - 0.1006 ),
	vec3( - 0.0728, - 0.0083, 1.1187 )
);
const mat3 LINEAR_SRGB_TO_LINEAR_REC2020 = mat3(
	vec3( 0.6274, 0.0691, 0.0164 ),
	vec3( 0.3293, 0.9195, 0.0880 ),
	vec3( 0.0433, 0.0113, 0.8956 )
);
vec3 agxDefaultContrastApprox( vec3 x ) {
	vec3 x2 = x * x;
	vec3 x4 = x2 * x2;
	return + 15.5 * x4 * x2
		- 40.14 * x4 * x
		+ 31.96 * x4
		- 6.868 * x2 * x
		+ 0.4298 * x2
		+ 0.1191 * x
		- 0.00232;
}
vec3 AgXToneMapping( vec3 color ) {
	const mat3 AgXInsetMatrix = mat3(
		vec3( 0.856627153315983, 0.137318972929847, 0.11189821299995 ),
		vec3( 0.0951212405381588, 0.761241990602591, 0.0767994186031903 ),
		vec3( 0.0482516061458583, 0.101439036467562, 0.811302368396859 )
	);
	const mat3 AgXOutsetMatrix = mat3(
		vec3( 1.1271005818144368, - 0.1413297634984383, - 0.14132976349843826 ),
		vec3( - 0.11060664309660323, 1.157823702216272, - 0.11060664309660294 ),
		vec3( - 0.016493938717834573, - 0.016493938717834257, 1.2519364065950405 )
	);
	const float AgxMinEv = - 12.47393;	const float AgxMaxEv = 4.026069;
	color *= toneMappingExposure;
	color = LINEAR_SRGB_TO_LINEAR_REC2020 * color;
	color = AgXInsetMatrix * color;
	color = max( color, 1e-10 );	color = log2( color );
	color = ( color - AgxMinEv ) / ( AgxMaxEv - AgxMinEv );
	color = clamp( color, 0.0, 1.0 );
	color = agxDefaultContrastApprox( color );
	color = AgXOutsetMatrix * color;
	color = pow( max( vec3( 0.0 ), color ), vec3( 2.2 ) );
	color = LINEAR_REC2020_TO_LINEAR_SRGB * color;
	color = clamp( color, 0.0, 1.0 );
	return color;
}
vec3 NeutralToneMapping( vec3 color ) {
	const float StartCompression = 0.8 - 0.04;
	const float Desaturation = 0.15;
	color *= toneMappingExposure;
	float x = min( color.r, min( color.g, color.b ) );
	float offset = x < 0.08 ? x - 6.25 * x * x : 0.04;
	color -= offset;
	float peak = max( color.r, max( color.g, color.b ) );
	if ( peak < StartCompression ) return color;
	float d = 1. - StartCompression;
	float newPeak = 1. - d * d / ( peak + d - StartCompression );
	color *= newPeak / peak;
	float g = 1. - 1. / ( Desaturation * ( peak - newPeak ) + 1. );
	return mix( color, vec3( newPeak ), g );
}
vec3 CustomToneMapping( vec3 color ) { return color; }`,xf=`#ifdef USE_TRANSMISSION
	material.transmission = transmission;
	material.transmissionAlpha = 1.0;
	material.thickness = thickness;
	material.attenuationDistance = attenuationDistance;
	material.attenuationColor = attenuationColor;
	#ifdef USE_TRANSMISSIONMAP
		material.transmission *= texture2D( transmissionMap, vTransmissionMapUv ).r;
	#endif
	#ifdef USE_THICKNESSMAP
		material.thickness *= texture2D( thicknessMap, vThicknessMapUv ).g;
	#endif
	vec3 pos = vWorldPosition;
	vec3 v = normalize( cameraPosition - pos );
	vec3 n = transformNormalByInverseViewMatrix( normal, viewMatrix );
	vec4 transmitted = getIBLVolumeRefraction(
		n, v, material.roughness, material.diffuseContribution, material.specularColorBlended, material.specularF90,
		pos, modelMatrix, viewMatrix, projectionMatrix, material.dispersion, material.ior, material.thickness,
		material.attenuationColor, material.attenuationDistance );
	material.transmissionAlpha = mix( material.transmissionAlpha, transmitted.a, material.transmission );
	totalDiffuse = mix( totalDiffuse, transmitted.rgb, material.transmission );
#endif`,vf=`#ifdef USE_TRANSMISSION
	uniform float transmission;
	uniform float thickness;
	uniform float attenuationDistance;
	uniform vec3 attenuationColor;
	#ifdef USE_TRANSMISSIONMAP
		uniform sampler2D transmissionMap;
	#endif
	#ifdef USE_THICKNESSMAP
		uniform sampler2D thicknessMap;
	#endif
	uniform vec2 transmissionSamplerSize;
	uniform sampler2D transmissionSamplerMap;
	uniform mat4 modelMatrix;
	uniform mat4 projectionMatrix;
	varying vec3 vWorldPosition;
	float w0( float a ) {
		return ( 1.0 / 6.0 ) * ( a * ( a * ( - a + 3.0 ) - 3.0 ) + 1.0 );
	}
	float w1( float a ) {
		return ( 1.0 / 6.0 ) * ( a *  a * ( 3.0 * a - 6.0 ) + 4.0 );
	}
	float w2( float a ){
		return ( 1.0 / 6.0 ) * ( a * ( a * ( - 3.0 * a + 3.0 ) + 3.0 ) + 1.0 );
	}
	float w3( float a ) {
		return ( 1.0 / 6.0 ) * ( a * a * a );
	}
	float g0( float a ) {
		return w0( a ) + w1( a );
	}
	float g1( float a ) {
		return w2( a ) + w3( a );
	}
	float h0( float a ) {
		return - 1.0 + w1( a ) / ( w0( a ) + w1( a ) );
	}
	float h1( float a ) {
		return 1.0 + w3( a ) / ( w2( a ) + w3( a ) );
	}
	vec4 bicubic( sampler2D tex, vec2 uv, vec4 texelSize, float lod ) {
		uv = uv * texelSize.zw + 0.5;
		vec2 iuv = floor( uv );
		vec2 fuv = fract( uv );
		float g0x = g0( fuv.x );
		float g1x = g1( fuv.x );
		float h0x = h0( fuv.x );
		float h1x = h1( fuv.x );
		float h0y = h0( fuv.y );
		float h1y = h1( fuv.y );
		vec2 p0 = ( vec2( iuv.x + h0x, iuv.y + h0y ) - 0.5 ) * texelSize.xy;
		vec2 p1 = ( vec2( iuv.x + h1x, iuv.y + h0y ) - 0.5 ) * texelSize.xy;
		vec2 p2 = ( vec2( iuv.x + h0x, iuv.y + h1y ) - 0.5 ) * texelSize.xy;
		vec2 p3 = ( vec2( iuv.x + h1x, iuv.y + h1y ) - 0.5 ) * texelSize.xy;
		return g0( fuv.y ) * ( g0x * textureLod( tex, p0, lod ) + g1x * textureLod( tex, p1, lod ) ) +
			g1( fuv.y ) * ( g0x * textureLod( tex, p2, lod ) + g1x * textureLod( tex, p3, lod ) );
	}
	vec4 textureBicubic( sampler2D sampler, vec2 uv, float lod ) {
		vec2 fLodSize = vec2( textureSize( sampler, int( lod ) ) );
		vec2 cLodSize = vec2( textureSize( sampler, int( lod + 1.0 ) ) );
		vec2 fLodSizeInv = 1.0 / fLodSize;
		vec2 cLodSizeInv = 1.0 / cLodSize;
		vec4 fSample = bicubic( sampler, uv, vec4( fLodSizeInv, fLodSize ), floor( lod ) );
		vec4 cSample = bicubic( sampler, uv, vec4( cLodSizeInv, cLodSize ), ceil( lod ) );
		return mix( fSample, cSample, fract( lod ) );
	}
	vec3 getVolumeTransmissionRay( const in vec3 n, const in vec3 v, const in float thickness, const in float ior, const in mat4 modelMatrix ) {
		vec3 refractionVector = refract( - v, normalize( n ), 1.0 / ior );
		vec3 modelScale;
		modelScale.x = length( vec3( modelMatrix[ 0 ].xyz ) );
		modelScale.y = length( vec3( modelMatrix[ 1 ].xyz ) );
		modelScale.z = length( vec3( modelMatrix[ 2 ].xyz ) );
		return normalize( refractionVector ) * thickness * modelScale;
	}
	float applyIorToRoughness( const in float roughness, const in float ior ) {
		return roughness * clamp( ior * 2.0 - 2.0, 0.0, 1.0 );
	}
	vec4 getTransmissionSample( const in vec2 fragCoord, const in float roughness, const in float ior ) {
		float lod = log2( transmissionSamplerSize.x ) * applyIorToRoughness( roughness, ior );
		return textureBicubic( transmissionSamplerMap, fragCoord.xy, lod );
	}
	vec3 volumeAttenuation( const in float transmissionDistance, const in vec3 attenuationColor, const in float attenuationDistance ) {
		if ( isinf( attenuationDistance ) ) {
			return vec3( 1.0 );
		} else {
			vec3 attenuationCoefficient = -log( attenuationColor ) / attenuationDistance;
			vec3 transmittance = exp( - attenuationCoefficient * transmissionDistance );			return transmittance;
		}
	}
	vec4 getIBLVolumeRefraction( const in vec3 n, const in vec3 v, const in float roughness, const in vec3 diffuseColor,
		const in vec3 specularColor, const in float specularF90, const in vec3 position, const in mat4 modelMatrix,
		const in mat4 viewMatrix, const in mat4 projMatrix, const in float dispersion, const in float ior, const in float thickness,
		const in vec3 attenuationColor, const in float attenuationDistance ) {
		vec4 transmittedLight;
		vec3 transmittance;
		#ifdef USE_DISPERSION
			float halfSpread = ( ior - 1.0 ) * 0.025 * dispersion;
			vec3 iors = vec3( ior - halfSpread, ior, ior + halfSpread );
			for ( int i = 0; i < 3; i ++ ) {
				vec3 transmissionRay = getVolumeTransmissionRay( n, v, thickness, iors[ i ], modelMatrix );
				vec3 refractedRayExit = position + transmissionRay;
				vec4 ndcPos = projMatrix * viewMatrix * vec4( refractedRayExit, 1.0 );
				vec2 refractionCoords = ndcPos.xy / ndcPos.w;
				refractionCoords += 1.0;
				refractionCoords /= 2.0;
				vec4 transmissionSample = getTransmissionSample( refractionCoords, roughness, iors[ i ] );
				transmittedLight[ i ] = transmissionSample[ i ];
				transmittedLight.a += transmissionSample.a;
				transmittance[ i ] = diffuseColor[ i ] * volumeAttenuation( length( transmissionRay ), attenuationColor, attenuationDistance )[ i ];
			}
			transmittedLight.a /= 3.0;
		#else
			vec3 transmissionRay = getVolumeTransmissionRay( n, v, thickness, ior, modelMatrix );
			vec3 refractedRayExit = position + transmissionRay;
			vec4 ndcPos = projMatrix * viewMatrix * vec4( refractedRayExit, 1.0 );
			vec2 refractionCoords = ndcPos.xy / ndcPos.w;
			refractionCoords += 1.0;
			refractionCoords /= 2.0;
			transmittedLight = getTransmissionSample( refractionCoords, roughness, ior );
			transmittance = diffuseColor * volumeAttenuation( length( transmissionRay ), attenuationColor, attenuationDistance );
		#endif
		vec3 attenuatedColor = transmittance * transmittedLight.rgb;
		vec3 F = EnvironmentBRDF( n, v, specularColor, specularF90, roughness );
		float transmittanceFactor = ( transmittance.r + transmittance.g + transmittance.b ) / 3.0;
		return vec4( ( 1.0 - F ) * attenuatedColor, 1.0 - ( 1.0 - transmittedLight.a ) * transmittanceFactor );
	}
#endif`,yf=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	varying vec2 vUv;
#endif
#ifdef USE_MAP
	varying vec2 vMapUv;
#endif
#ifdef USE_ALPHAMAP
	varying vec2 vAlphaMapUv;
#endif
#ifdef USE_LIGHTMAP
	varying vec2 vLightMapUv;
#endif
#ifdef USE_AOMAP
	varying vec2 vAoMapUv;
#endif
#ifdef USE_BUMPMAP
	varying vec2 vBumpMapUv;
#endif
#ifdef USE_NORMALMAP
	varying vec2 vNormalMapUv;
#endif
#ifdef USE_EMISSIVEMAP
	varying vec2 vEmissiveMapUv;
#endif
#ifdef USE_METALNESSMAP
	varying vec2 vMetalnessMapUv;
#endif
#ifdef USE_ROUGHNESSMAP
	varying vec2 vRoughnessMapUv;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	varying vec2 vDiffuseRoughnessMapUv;
#endif
#ifdef USE_ANISOTROPYMAP
	varying vec2 vAnisotropyMapUv;
#endif
#ifdef USE_CLEARCOATMAP
	varying vec2 vClearcoatMapUv;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	varying vec2 vClearcoatNormalMapUv;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	varying vec2 vClearcoatRoughnessMapUv;
#endif
#ifdef USE_IRIDESCENCEMAP
	varying vec2 vIridescenceMapUv;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	varying vec2 vIridescenceThicknessMapUv;
#endif
#ifdef USE_SHEEN_COLORMAP
	varying vec2 vSheenColorMapUv;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	varying vec2 vSheenRoughnessMapUv;
#endif
#ifdef USE_SPECULARMAP
	varying vec2 vSpecularMapUv;
#endif
#ifdef USE_SPECULAR_COLORMAP
	varying vec2 vSpecularColorMapUv;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	varying vec2 vSpecularIntensityMapUv;
#endif
#ifdef USE_TRANSMISSIONMAP
	uniform mat3 transmissionMapTransform;
	varying vec2 vTransmissionMapUv;
#endif
#ifdef USE_THICKNESSMAP
	uniform mat3 thicknessMapTransform;
	varying vec2 vThicknessMapUv;
#endif`,Mf=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	varying vec2 vUv;
#endif
#ifdef USE_MAP
	uniform mat3 mapTransform;
	varying vec2 vMapUv;
#endif
#ifdef USE_ALPHAMAP
	uniform mat3 alphaMapTransform;
	varying vec2 vAlphaMapUv;
#endif
#ifdef USE_LIGHTMAP
	uniform mat3 lightMapTransform;
	varying vec2 vLightMapUv;
#endif
#ifdef USE_AOMAP
	uniform mat3 aoMapTransform;
	varying vec2 vAoMapUv;
#endif
#ifdef USE_BUMPMAP
	uniform mat3 bumpMapTransform;
	varying vec2 vBumpMapUv;
#endif
#ifdef USE_NORMALMAP
	uniform mat3 normalMapTransform;
	varying vec2 vNormalMapUv;
#endif
#ifdef USE_DISPLACEMENTMAP
	uniform mat3 displacementMapTransform;
	varying vec2 vDisplacementMapUv;
#endif
#ifdef USE_EMISSIVEMAP
	uniform mat3 emissiveMapTransform;
	varying vec2 vEmissiveMapUv;
#endif
#ifdef USE_METALNESSMAP
	uniform mat3 metalnessMapTransform;
	varying vec2 vMetalnessMapUv;
#endif
#ifdef USE_ROUGHNESSMAP
	uniform mat3 roughnessMapTransform;
	varying vec2 vRoughnessMapUv;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	uniform mat3 diffuseRoughnessMapTransform;
	varying vec2 vDiffuseRoughnessMapUv;
#endif
#ifdef USE_ANISOTROPYMAP
	uniform mat3 anisotropyMapTransform;
	varying vec2 vAnisotropyMapUv;
#endif
#ifdef USE_CLEARCOATMAP
	uniform mat3 clearcoatMapTransform;
	varying vec2 vClearcoatMapUv;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	uniform mat3 clearcoatNormalMapTransform;
	varying vec2 vClearcoatNormalMapUv;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	uniform mat3 clearcoatRoughnessMapTransform;
	varying vec2 vClearcoatRoughnessMapUv;
#endif
#ifdef USE_SHEEN_COLORMAP
	uniform mat3 sheenColorMapTransform;
	varying vec2 vSheenColorMapUv;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	uniform mat3 sheenRoughnessMapTransform;
	varying vec2 vSheenRoughnessMapUv;
#endif
#ifdef USE_IRIDESCENCEMAP
	uniform mat3 iridescenceMapTransform;
	varying vec2 vIridescenceMapUv;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	uniform mat3 iridescenceThicknessMapTransform;
	varying vec2 vIridescenceThicknessMapUv;
#endif
#ifdef USE_SPECULARMAP
	uniform mat3 specularMapTransform;
	varying vec2 vSpecularMapUv;
#endif
#ifdef USE_SPECULAR_COLORMAP
	uniform mat3 specularColorMapTransform;
	varying vec2 vSpecularColorMapUv;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	uniform mat3 specularIntensityMapTransform;
	varying vec2 vSpecularIntensityMapUv;
#endif
#ifdef USE_TRANSMISSIONMAP
	uniform mat3 transmissionMapTransform;
	varying vec2 vTransmissionMapUv;
#endif
#ifdef USE_THICKNESSMAP
	uniform mat3 thicknessMapTransform;
	varying vec2 vThicknessMapUv;
#endif`,Sf=`#if defined( USE_UV ) || defined( USE_ANISOTROPY )
	vUv = vec3( uv, 1 ).xy;
#endif
#ifdef USE_MAP
	vMapUv = ( mapTransform * vec3( MAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ALPHAMAP
	vAlphaMapUv = ( alphaMapTransform * vec3( ALPHAMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_LIGHTMAP
	vLightMapUv = ( lightMapTransform * vec3( LIGHTMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_AOMAP
	vAoMapUv = ( aoMapTransform * vec3( AOMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_BUMPMAP
	vBumpMapUv = ( bumpMapTransform * vec3( BUMPMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_NORMALMAP
	vNormalMapUv = ( normalMapTransform * vec3( NORMALMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_DISPLACEMENTMAP
	vDisplacementMapUv = ( displacementMapTransform * vec3( DISPLACEMENTMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_EMISSIVEMAP
	vEmissiveMapUv = ( emissiveMapTransform * vec3( EMISSIVEMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_METALNESSMAP
	vMetalnessMapUv = ( metalnessMapTransform * vec3( METALNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ROUGHNESSMAP
	vRoughnessMapUv = ( roughnessMapTransform * vec3( ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_DIFFUSE_ROUGHNESSMAP
	vDiffuseRoughnessMapUv = ( diffuseRoughnessMapTransform * vec3( DIFFUSE_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_ANISOTROPYMAP
	vAnisotropyMapUv = ( anisotropyMapTransform * vec3( ANISOTROPYMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOATMAP
	vClearcoatMapUv = ( clearcoatMapTransform * vec3( CLEARCOATMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOAT_NORMALMAP
	vClearcoatNormalMapUv = ( clearcoatNormalMapTransform * vec3( CLEARCOAT_NORMALMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_CLEARCOAT_ROUGHNESSMAP
	vClearcoatRoughnessMapUv = ( clearcoatRoughnessMapTransform * vec3( CLEARCOAT_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_IRIDESCENCEMAP
	vIridescenceMapUv = ( iridescenceMapTransform * vec3( IRIDESCENCEMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_IRIDESCENCE_THICKNESSMAP
	vIridescenceThicknessMapUv = ( iridescenceThicknessMapTransform * vec3( IRIDESCENCE_THICKNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SHEEN_COLORMAP
	vSheenColorMapUv = ( sheenColorMapTransform * vec3( SHEEN_COLORMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SHEEN_ROUGHNESSMAP
	vSheenRoughnessMapUv = ( sheenRoughnessMapTransform * vec3( SHEEN_ROUGHNESSMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULARMAP
	vSpecularMapUv = ( specularMapTransform * vec3( SPECULARMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULAR_COLORMAP
	vSpecularColorMapUv = ( specularColorMapTransform * vec3( SPECULAR_COLORMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_SPECULAR_INTENSITYMAP
	vSpecularIntensityMapUv = ( specularIntensityMapTransform * vec3( SPECULAR_INTENSITYMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_TRANSMISSIONMAP
	vTransmissionMapUv = ( transmissionMapTransform * vec3( TRANSMISSIONMAP_UV, 1 ) ).xy;
#endif
#ifdef USE_THICKNESSMAP
	vThicknessMapUv = ( thicknessMapTransform * vec3( THICKNESSMAP_UV, 1 ) ).xy;
#endif`,bf=`#if defined( USE_ENVMAP ) || defined( DISTANCE ) || defined ( USE_SHADOWMAP ) || defined ( USE_TRANSMISSION ) || NUM_SPOT_LIGHT_COORDS > 0
	vec4 worldPosition = vec4( transformed, 1.0 );
	#ifdef USE_BATCHING
		worldPosition = batchingMatrix * worldPosition;
	#endif
	#ifdef USE_INSTANCING
		worldPosition = instanceMatrix * worldPosition;
	#endif
	worldPosition = modelMatrix * worldPosition;
#endif`,Tf=`varying vec2 vUv;
uniform mat3 uvTransform;
void main() {
	vUv = ( uvTransform * vec3( uv, 1 ) ).xy;
	gl_Position = vec4( position.xy, 1.0, 1.0 );
}`,Af=`uniform sampler2D t2D;
uniform float backgroundIntensity;
varying vec2 vUv;
void main() {
	vec4 texColor = texture2D( t2D, vUv );
	#ifdef DECODE_VIDEO_TEXTURE
		texColor = vec4( mix( pow( texColor.rgb * 0.9478672986 + vec3( 0.0521327014 ), vec3( 2.4 ) ), texColor.rgb * 0.0773993808, vec3( lessThanEqual( texColor.rgb, vec3( 0.04045 ) ) ) ), texColor.w );
	#endif
	texColor.rgb *= backgroundIntensity;
	gl_FragColor = texColor;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,Ef=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
	gl_Position.z = gl_Position.w;
}`,wf=`uniform float backgroundBlurriness;
uniform float backgroundIntensity;
uniform mat3 backgroundRotation;
varying vec3 vWorldDirection;
#include <envmap_common_pars_fragment>
#ifndef ENVMAP_TYPE_PMREM
vec3 cubeDirection( int axis, float side, vec2 uv ) {
	vec3 d = vec3( 2.0 * uv - 1.0, side );
	return axis == 0 ? d.zxy : axis == 1 ? d.yzx : d;
}
vec4 sampleBlurred( vec3 direction ) {
	vec3 a = abs( direction );
	int axis = a.x > a.z && a.x > a.y ? 0 : a.z > a.y ? 2 : 1;
	vec3 d = direction / max( max( a.x, a.y ), a.z );
	float side = d[ axis ];
	vec2 uv = 0.5 * ( axis == 0 ? d.yz : axis == 1 ? d.zx : d.xy ) + 0.5;
	float size = float( textureSize( envMap, 0 ).x );
	vec2 p = uv * size - 0.5;
	vec2 i = floor( p );
	vec2 f = p - i;
	vec2 s1 = ( 1.0 + f * ( 3.0 + f * ( 3.0 - 2.0 * f ) ) ) / 6.0;
	vec2 s0 = 1.0 - s1;
	vec2 q = 1.0 - f;
	vec2 t0 = ( i + 0.5 - q * q * q / ( 6.0 * s0 ) ) / size;
	vec2 t1 = ( i + 1.5 + f * f * f / ( 6.0 * s1 ) ) / size;
	return mix(
		mix( textureCube( envMap, cubeDirection( axis, side, t0 ) ), textureCube( envMap, cubeDirection( axis, side, vec2( t1.x, t0.y ) ) ), s1.x ),
		mix( textureCube( envMap, cubeDirection( axis, side, vec2( t0.x, t1.y ) ) ), textureCube( envMap, cubeDirection( axis, side, t1 ) ), s1.x ),
		s1.y
	);
}
#endif
void main() {
	#ifdef ENVMAP_TYPE_PMREM
		vec4 texColor = textureLod( envMap, backgroundRotation * vWorldDirection, roughnessToMip( backgroundBlurriness ) );
	#else
		vec3 direction = backgroundRotation * vWorldDirection;
		vec4 texColor;
		if ( backgroundBlurriness > 0.0 ) {
			texColor = sampleBlurred( direction );
		} else {
			texColor = textureCube( envMap, direction );
		}
	#endif
	texColor.rgb *= backgroundIntensity;
	gl_FragColor = texColor;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,Rf=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
	gl_Position.z = gl_Position.w;
}`,Cf=`uniform samplerCube tCube;
uniform float tFlip;
uniform float opacity;
varying vec3 vWorldDirection;
void main() {
	vec4 texColor = textureCube( tCube, vec3( tFlip * vWorldDirection.x, vWorldDirection.yz ) );
	gl_FragColor = texColor;
	gl_FragColor.a *= opacity;
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,If=`#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
varying vec2 vHighPrecisionZW;
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <skinbase_vertex>
	#include <morphinstance_vertex>
	#ifdef USE_DISPLACEMENTMAP
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vHighPrecisionZW = gl_Position.zw;
}`,Pf=`#if DEPTH_PACKING == 3200
	uniform float opacity;
#endif
#include <common>
#include <packing>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
varying vec2 vHighPrecisionZW;
void main() {
	vec4 diffuseColor = vec4( 1.0 );
	#include <clipping_planes_fragment>
	#if DEPTH_PACKING == 3200
		diffuseColor.a = opacity;
	#endif
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <logdepthbuf_fragment>
	#ifdef USE_REVERSED_DEPTH_BUFFER
		float fragCoordZ = vHighPrecisionZW[ 0 ] / vHighPrecisionZW[ 1 ];
	#else
		float fragCoordZ = 0.5 * vHighPrecisionZW[ 0 ] / vHighPrecisionZW[ 1 ] + 0.5;
	#endif
	#if DEPTH_PACKING == 3200
		gl_FragColor = vec4( vec3( 1.0 - fragCoordZ ), opacity );
	#elif DEPTH_PACKING == 3201
		gl_FragColor = packDepthToRGBA( fragCoordZ );
	#elif DEPTH_PACKING == 3202
		gl_FragColor = vec4( packDepthToRGB( fragCoordZ ), 1.0 );
	#elif DEPTH_PACKING == 3203
		gl_FragColor = vec4( packDepthToRG( fragCoordZ ), 0.0, 1.0 );
	#endif
}`,Lf=`#define DISTANCE
varying vec3 vWorldPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <skinbase_vertex>
	#include <morphinstance_vertex>
	#ifdef USE_DISPLACEMENTMAP
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <worldpos_vertex>
	#include <clipping_planes_vertex>
	vWorldPosition = worldPosition.xyz;
}`,Df=`#define DISTANCE
uniform vec3 referencePosition;
uniform float nearDistance;
uniform float farDistance;
varying vec3 vWorldPosition;
#include <common>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( 1.0 );
	#include <clipping_planes_fragment>
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	float dist = length( vWorldPosition - referencePosition );
	dist = ( dist - nearDistance ) / ( farDistance - nearDistance );
	dist = saturate( dist );
	gl_FragColor = vec4( dist, 0.0, 0.0, 1.0 );
}`,Nf=`varying vec3 vWorldDirection;
#include <common>
void main() {
	vWorldDirection = transformDirection( position, modelMatrix );
	#include <begin_vertex>
	#include <project_vertex>
}`,Uf=`uniform sampler2D tEquirect;
varying vec3 vWorldDirection;
#include <common>
void main() {
	vec3 direction = normalize( vWorldDirection );
	vec2 sampleUV = equirectUv( direction );
	gl_FragColor = texture2D( tEquirect, sampleUV );
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
}`,Ff=`uniform float scale;
attribute float lineDistance;
varying float vLineDistance;
#include <common>
#include <uv_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	vLineDistance = scale * lineDistance;
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
}`,Of=`uniform vec3 diffuse;
uniform float opacity;
uniform float dashSize;
uniform float totalSize;
varying float vLineDistance;
#include <common>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	if ( mod( vLineDistance, totalSize ) > dashSize ) {
		discard;
	}
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,Bf=`#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#if defined ( USE_ENVMAP ) || defined ( USE_SKINNING )
		#include <beginnormal_vertex>
		#include <morphnormal_vertex>
		#include <skinbase_vertex>
		#include <skinnormal_vertex>
		#include <defaultnormal_vertex>
	#endif
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <fog_vertex>
}`,zf=`uniform vec3 diffuse;
uniform float opacity;
#ifndef FLAT_SHADED
	varying vec3 vNormal;
#endif
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <fog_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	#ifdef USE_LIGHTMAP
		vec4 lightMapTexel = texture2D( lightMap, vLightMapUv );
		reflectedLight.indirectDiffuse += lightMapTexel.rgb * lightMapIntensity * RECIPROCAL_PI;
	#else
		reflectedLight.indirectDiffuse += vec3( 1.0 );
	#endif
	#include <aomap_fragment>
	reflectedLight.indirectDiffuse *= diffuseColor.rgb;
	vec3 outgoingLight = reflectedLight.indirectDiffuse;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,kf=`#define LAMBERT
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,Vf=`#define LAMBERT
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_lambert_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_lambert_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + totalEmissiveRadiance;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Gf=`#define MATCAP
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <color_pars_vertex>
#include <displacementmap_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
	vViewPosition = - mvPosition.xyz;
}`,Hf=`#define MATCAP
uniform vec3 diffuse;
uniform float opacity;
uniform sampler2D matcap;
varying vec3 vViewPosition;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <normal_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	vec3 viewDir = normalize( vViewPosition );
	vec3 x = normalize( vec3( viewDir.z, 0.0, - viewDir.x ) );
	vec3 y = cross( viewDir, x );
	vec2 uv = vec2( dot( x, normal ), dot( y, normal ) ) * 0.495 + 0.5;
	#ifdef USE_MATCAP
		vec4 matcapColor = texture2D( matcap, uv );
	#else
		vec4 matcapColor = vec4( vec3( mix( 0.2, 0.8, uv.y ) ), 1.0 );
	#endif
	vec3 outgoingLight = diffuseColor.rgb * matcapColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Wf=`#define NORMAL
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	varying vec3 vViewPosition;
#endif
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	vViewPosition = - mvPosition.xyz;
#endif
}`,Xf=`#define NORMAL
uniform float opacity;
#if defined( FLAT_SHADED ) || defined( USE_BUMPMAP ) || defined( USE_NORMALMAP_TANGENTSPACE )
	varying vec3 vViewPosition;
#endif
#include <uv_pars_fragment>
#include <normal_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( 0.0, 0.0, 0.0, opacity );
	#include <clipping_planes_fragment>
	#include <logdepthbuf_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	gl_FragColor = vec4( normalize( normal ) * 0.5 + 0.5, diffuseColor.a );
	#ifdef OPAQUE
		gl_FragColor.a = 1.0;
	#endif
}`,qf=`#define PHONG
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <envmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <envmap_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,Yf=`#define PHONG
uniform vec3 diffuse;
uniform vec3 emissive;
uniform vec3 specular;
uniform float shininess;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_phong_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <specularmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <specularmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_phong_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + reflectedLight.directSpecular + reflectedLight.indirectSpecular + totalEmissiveRadiance;
	#include <envmap_fragment>
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Zf=`#define STANDARD
varying vec3 vViewPosition;
#ifdef USE_TRANSMISSION
	varying vec3 vWorldPosition;
#endif
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
#ifdef USE_TRANSMISSION
	vWorldPosition = worldPosition.xyz;
#endif
}`,Jf=`#define STANDARD
#ifdef PHYSICAL
	#define IOR
	#define USE_SPECULAR
#endif
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float roughness;
uniform float metalness;
uniform float opacity;
#ifdef IOR
	uniform float ior;
#endif
#ifdef USE_SPECULAR
	uniform float specularIntensity;
	uniform vec3 specularColor;
	#ifdef USE_SPECULAR_COLORMAP
		uniform sampler2D specularColorMap;
	#endif
	#ifdef USE_SPECULAR_INTENSITYMAP
		uniform sampler2D specularIntensityMap;
	#endif
#endif
#ifdef USE_CLEARCOAT
	uniform float clearcoat;
	uniform float clearcoatRoughness;
#endif
#ifdef USE_DIFFUSE_ROUGHNESS
	uniform float diffuseRoughness;
	#ifdef USE_DIFFUSE_ROUGHNESSMAP
		uniform sampler2D diffuseRoughnessMap;
	#endif
#endif
#ifdef USE_DISPERSION
	uniform float dispersion;
#endif
#ifdef USE_RETROREFLECTION
	uniform float retroreflectivity;
#endif
#ifdef USE_IRIDESCENCE
	uniform float iridescence;
	uniform float iridescenceIOR;
	uniform float iridescenceThicknessMinimum;
	uniform float iridescenceThicknessMaximum;
#endif
#ifdef USE_SHEEN
	uniform vec3 sheenColor;
	uniform float sheenRoughness;
	#ifdef USE_SHEEN_COLORMAP
		uniform sampler2D sheenColorMap;
	#endif
	#ifdef USE_SHEEN_ROUGHNESSMAP
		uniform sampler2D sheenRoughnessMap;
	#endif
#endif
#ifdef USE_ANISOTROPY
	uniform vec2 anisotropyVector;
	#ifdef USE_ANISOTROPYMAP
		uniform sampler2D anisotropyMap;
	#endif
#endif
varying vec3 vViewPosition;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <iridescence_fragment>
#include <envmap_common_pars_fragment>
#include <envmap_physical_pars_fragment>
#include <fog_pars_fragment>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_physical_pars_fragment>
#include <transmission_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <clearcoat_pars_fragment>
#include <iridescence_pars_fragment>
#include <roughnessmap_pars_fragment>
#include <metalnessmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <roughnessmap_fragment>
	#include <metalnessmap_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <clearcoat_normal_fragment_begin>
	#include <clearcoat_normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_physical_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 totalDiffuse = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse;
	vec3 totalSpecular = reflectedLight.directSpecular + reflectedLight.indirectSpecular;
	#include <transmission_fragment>
	vec3 outgoingLight = totalDiffuse + totalSpecular + totalEmissiveRadiance;
	#ifdef USE_SHEEN
 
		outgoingLight = outgoingLight + sheenSpecularDirect + sheenSpecularIndirect;
 
 	#endif
	#ifdef USE_CLEARCOAT
		float dotNVcc = saturate( dot( geometryClearcoatNormal, geometryViewDir ) );
		vec3 Fcc = F_Schlick( material.clearcoatF0, material.clearcoatF90, dotNVcc );
		outgoingLight = outgoingLight * ( 1.0 - material.clearcoat * Fcc ) + ( clearcoatSpecularDirect + clearcoatSpecularIndirect ) * material.clearcoat;
	#endif
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,$f=`#define TOON
varying vec3 vViewPosition;
#include <common>
#include <batching_pars_vertex>
#include <uv_pars_vertex>
#include <displacementmap_pars_vertex>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <normal_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <shadowmap_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <normal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <displacementmap_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	vViewPosition = - mvPosition.xyz;
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,Kf=`#define TOON
uniform vec3 diffuse;
uniform vec3 emissive;
uniform float opacity;
#include <common>
#include <dithering_pars_fragment>
#include <color_pars_fragment>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <aomap_pars_fragment>
#include <lightmap_pars_fragment>
#include <emissivemap_pars_fragment>
#include <gradientmap_pars_fragment>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <normal_pars_fragment>
#include <lights_toon_pars_fragment>
#include <shadowmap_pars_fragment>
#include <bumpmap_pars_fragment>
#include <normalmap_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	ReflectedLight reflectedLight = ReflectedLight( vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ), vec3( 0.0 ) );
	vec3 totalEmissiveRadiance = emissive;
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <color_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	#include <normal_fragment_begin>
	#include <normal_fragment_maps>
	#include <emissivemap_fragment>
	#include <lights_toon_fragment>
	#include <lights_fragment_begin>
	#include <lights_fragment_maps>
	#include <lights_fragment_end>
	#include <aomap_fragment>
	vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + totalEmissiveRadiance;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
	#include <dithering_fragment>
}`,Qf=`uniform float size;
uniform float scale;
#include <common>
#include <color_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
#ifdef USE_POINTS_UV
	varying vec2 vUv;
	uniform mat3 uvTransform;
#endif
void main() {
	#ifdef USE_POINTS_UV
		vUv = ( uvTransform * vec3( uv, 1 ) ).xy;
	#endif
	#include <color_vertex>
	#include <morphinstance_vertex>
	#include <morphcolor_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <project_vertex>
	gl_PointSize = size;
	#ifdef USE_SIZEATTENUATION
		bool isPerspective = isPerspectiveMatrix( projectionMatrix );
		if ( isPerspective ) gl_PointSize *= ( scale / - mvPosition.z );
	#endif
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <worldpos_vertex>
	#include <fog_vertex>
}`,jf=`uniform vec3 diffuse;
uniform float opacity;
#include <common>
#include <color_pars_fragment>
#include <map_particle_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_particle_fragment>
	#include <color_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,tp=`#include <common>
#include <batching_pars_vertex>
#include <fog_pars_vertex>
#include <morphtarget_pars_vertex>
#include <skinning_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <shadowmap_pars_vertex>
void main() {
	#include <batching_vertex>
	#include <beginnormal_vertex>
	#include <morphinstance_vertex>
	#include <morphnormal_vertex>
	#include <skinbase_vertex>
	#include <skinnormal_vertex>
	#include <defaultnormal_vertex>
	#include <begin_vertex>
	#include <morphtarget_vertex>
	#include <skinning_vertex>
	#include <project_vertex>
	#include <logdepthbuf_vertex>
	#include <worldpos_vertex>
	#include <shadowmap_vertex>
	#include <fog_vertex>
}`,ep=`uniform vec3 color;
uniform float opacity;
#include <common>
#include <fog_pars_fragment>
#include <bsdfs>
#include <lights_pars_begin>
#include <logdepthbuf_pars_fragment>
#include <shadowmap_pars_fragment>
#include <shadowmask_pars_fragment>
void main() {
	#include <logdepthbuf_fragment>
	gl_FragColor = vec4( color, opacity * ( 1.0 - getShadowMask() ) );
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
	#include <premultiplied_alpha_fragment>
}`,np=`uniform float rotation;
uniform vec2 center;
#include <common>
#include <uv_pars_vertex>
#include <fog_pars_vertex>
#include <logdepthbuf_pars_vertex>
#include <clipping_planes_pars_vertex>
void main() {
	#include <uv_vertex>
	vec4 mvPosition = modelViewMatrix[ 3 ];
	vec2 scale = vec2( length( modelMatrix[ 0 ].xyz ), length( modelMatrix[ 1 ].xyz ) );
	#ifndef USE_SIZEATTENUATION
		bool isPerspective = isPerspectiveMatrix( projectionMatrix );
		if ( isPerspective ) scale *= - mvPosition.z;
	#endif
	vec2 alignedPosition = ( position.xy - ( center - vec2( 0.5 ) ) ) * scale;
	vec2 rotatedPosition;
	rotatedPosition.x = cos( rotation ) * alignedPosition.x - sin( rotation ) * alignedPosition.y;
	rotatedPosition.y = sin( rotation ) * alignedPosition.x + cos( rotation ) * alignedPosition.y;
	mvPosition.xy += rotatedPosition;
	gl_Position = projectionMatrix * mvPosition;
	#include <logdepthbuf_vertex>
	#include <clipping_planes_vertex>
	#include <fog_vertex>
}`,ip=`uniform vec3 diffuse;
uniform float opacity;
#include <common>
#include <uv_pars_fragment>
#include <map_pars_fragment>
#include <alphamap_pars_fragment>
#include <alphatest_pars_fragment>
#include <alphahash_pars_fragment>
#include <fog_pars_fragment>
#include <logdepthbuf_pars_fragment>
#include <clipping_planes_pars_fragment>
void main() {
	vec4 diffuseColor = vec4( diffuse, opacity );
	#include <clipping_planes_fragment>
	vec3 outgoingLight = vec3( 0.0 );
	#include <logdepthbuf_fragment>
	#include <map_fragment>
	#include <alphamap_fragment>
	#include <alphatest_fragment>
	#include <alphahash_fragment>
	outgoingLight = diffuseColor.rgb;
	#include <opaque_fragment>
	#include <tonemapping_fragment>
	#include <colorspace_fragment>
	#include <fog_fragment>
}`,Gt={alphahash_fragment:Tu,alphahash_pars_fragment:Au,alphamap_fragment:Eu,alphamap_pars_fragment:wu,alphatest_fragment:Ru,alphatest_pars_fragment:Cu,aomap_fragment:Iu,aomap_pars_fragment:Pu,batching_pars_vertex:Lu,batching_vertex:Du,begin_vertex:Nu,beginnormal_vertex:Uu,bsdfs:Fu,iridescence_fragment:Ou,bumpmap_pars_fragment:Bu,clipping_planes_fragment:zu,clipping_planes_pars_fragment:ku,clipping_planes_pars_vertex:Vu,clipping_planes_vertex:Gu,color_fragment:Hu,color_pars_fragment:Wu,color_pars_vertex:Xu,color_vertex:qu,common:Yu,defaultnormal_vertex:Zu,displacementmap_pars_vertex:Ju,displacementmap_vertex:$u,emissivemap_fragment:Ku,emissivemap_pars_fragment:Qu,colorspace_fragment:ju,colorspace_pars_fragment:td,envmap_fragment:ed,envmap_common_pars_fragment:nd,envmap_pars_fragment:id,envmap_pars_vertex:sd,envmap_physical_pars_fragment:md,envmap_vertex:rd,fog_vertex:ad,fog_pars_vertex:od,fog_fragment:ld,fog_pars_fragment:cd,gradientmap_pars_fragment:hd,lightmap_pars_fragment:ud,lights_lambert_fragment:dd,lights_lambert_pars_fragment:fd,lights_pars_begin:pd,lights_toon_fragment:gd,lights_toon_pars_fragment:_d,lights_phong_fragment:xd,lights_phong_pars_fragment:vd,lights_physical_fragment:yd,lights_physical_pars_fragment:Md,lights_fragment_begin:Sd,lights_fragment_maps:bd,lights_fragment_end:Td,lightprobes_pars_fragment:Ad,logdepthbuf_fragment:Ed,logdepthbuf_pars_fragment:wd,logdepthbuf_pars_vertex:Rd,logdepthbuf_vertex:Cd,map_fragment:Id,map_pars_fragment:Pd,map_particle_fragment:Ld,map_particle_pars_fragment:Dd,metalnessmap_fragment:Nd,metalnessmap_pars_fragment:Ud,morphinstance_vertex:Fd,morphcolor_vertex:Od,morphnormal_vertex:Bd,morphtarget_pars_vertex:zd,morphtarget_vertex:kd,normal_fragment_begin:Vd,normal_fragment_maps:Gd,normal_pars_fragment:Hd,normal_pars_vertex:Wd,normal_vertex:Xd,normalmap_pars_fragment:qd,clearcoat_normal_fragment_begin:Yd,clearcoat_normal_fragment_maps:Zd,clearcoat_pars_fragment:Jd,iridescence_pars_fragment:$d,opaque_fragment:Kd,packing:Qd,premultiplied_alpha_fragment:jd,project_vertex:tf,dithering_fragment:ef,dithering_pars_fragment:nf,roughnessmap_fragment:sf,roughnessmap_pars_fragment:rf,shadowmap_pars_fragment:af,shadowmap_pars_vertex:of,shadowmap_vertex:lf,shadowmask_pars_fragment:cf,skinbase_vertex:hf,skinning_pars_vertex:uf,skinning_vertex:df,skinnormal_vertex:ff,specularmap_fragment:pf,specularmap_pars_fragment:mf,tonemapping_fragment:gf,tonemapping_pars_fragment:_f,transmission_fragment:xf,transmission_pars_fragment:vf,uv_pars_fragment:yf,uv_pars_vertex:Mf,uv_vertex:Sf,worldpos_vertex:bf,background_vert:Tf,background_frag:Af,backgroundCube_vert:Ef,backgroundCube_frag:wf,cube_vert:Rf,cube_frag:Cf,depth_vert:If,depth_frag:Pf,distance_vert:Lf,distance_frag:Df,equirect_vert:Nf,equirect_frag:Uf,linedashed_vert:Ff,linedashed_frag:Of,meshbasic_vert:Bf,meshbasic_frag:zf,meshlambert_vert:kf,meshlambert_frag:Vf,meshmatcap_vert:Gf,meshmatcap_frag:Hf,meshnormal_vert:Wf,meshnormal_frag:Xf,meshphong_vert:qf,meshphong_frag:Yf,meshphysical_vert:Zf,meshphysical_frag:Jf,meshtoon_vert:$f,meshtoon_frag:Kf,points_vert:Qf,points_frag:jf,shadow_vert:tp,shadow_frag:ep,sprite_vert:np,sprite_frag:ip},ks=class extends je{constructor(t=1,e={}){super(t,t,e),this.isWebGLCubeRenderTarget=!0;let n={width:t,height:t,depth:1},s=[n,n,n,n,n,n];this.texture=new Ss(s),this._setTextureOptions(e),this.texture.isRenderTargetTexture=!0}fromEquirectangularTexture(t,e){this.texture.type=e.type,this.texture.colorSpace=e.colorSpace,this.texture.generateMipmaps=e.generateMipmaps,this.texture.minFilter=e.minFilter,this.texture.magFilter=e.magFilter;let n={uniforms:{tEquirect:{value:null}},vertexShader:`

				varying vec3 vWorldDirection;

				vec3 transformDirection( in vec3 dir, in mat4 matrix ) {

					return normalize( ( matrix * vec4( dir, 0.0 ) ).xyz );

				}

				void main() {

					vWorldDirection = transformDirection( position, modelMatrix );

					#include <begin_vertex>
					#include <project_vertex>

				}
			`,fragmentShader:`

				uniform sampler2D tEquirect;

				varying vec3 vWorldDirection;

				#include <common>

				void main() {

					vec3 direction = normalize( vWorldDirection );

					vec2 sampleUV = equirectUv( direction );

					gl_FragColor = texture2D( tEquirect, sampleUV );

				}
			`},s=new ti(5,5,5),r=new en({name:"CubemapFromEquirect",uniforms:bi(n.uniforms),vertexShader:n.vertexShader,fragmentShader:n.fragmentShader,side:Ze,blending:vi});r.uniforms.tEquirect.value=e;let a=new tn(s,r),o=e.minFilter;return e.minFilter===Mi&&(e.minFilter=Xe),new Ki(1,10,this).update(t,a),e.minFilter=o,a.geometry.dispose(),a.material.dispose(),this}clear(t,e=!0,n=!0,s=!0){let r=t.getRenderTarget();for(let a=0;a<6;a++)t.setRenderTarget(this,a),t.clear(e,n,s);t.setRenderTarget(r)}},Qa=class{constructor(t,e){this._renderer=t,this._name=e,this._cubeCamera=new Ki(1,10,null),this._boxMesh=new tn(new ti(5,5,5),null),this._cubemapMaterial=null,this._equirectMaterial=null}fromTexture(t,e){let n;return t.mapping===Gn||t.mapping===ri?(this._cubemapMaterial===null&&(this._cubemapMaterial=ih(this._name)),n=this._cubemapMaterial,n.uniforms.flipEnvMap.value=t.isRenderTargetTexture===!1?-1:1):(this._equirectMaterial===null&&(this._equirectMaterial=nh(this._name)),n=this._equirectMaterial),n.uniforms.envMap.value=t,this.render(e,0,n),e}render(t,e,n){let s=this._boxMesh,r=this._cubeCamera;s.material=n,r.renderTarget=t,r.activeMipmapLevel=e;let a=t.width>>e;t.viewport.set(0,0,a,a),r.update(this._renderer,s),t.viewport.set(0,0,t.width,t.height)}compileCubemapShader(){this._cubemapMaterial===null&&(this._cubemapMaterial=ih(this._name),this._compileMaterial(this._cubemapMaterial))}compileEquirectangularShader(){this._equirectMaterial===null&&(this._equirectMaterial=nh(this._name),this._compileMaterial(this._equirectMaterial))}dispose(){this._cubemapMaterial!==null&&this._cubemapMaterial.dispose(),this._equirectMaterial!==null&&this._equirectMaterial.dispose(),this._boxMesh.geometry.dispose()}_compileMaterial(t){this._boxMesh.material=t,this._renderer.compile(this._boxMesh,this._cubeCamera.children[0])}};function ja(i,t,e){return new ks(i,{minFilter:Mi,generateMipmaps:t,type:xn,colorSpace:us,depthBuffer:e})}function ns(i,t,e){return new en({name:i,uniforms:t,vertexShader:Gt.cube_vert,fragmentShader:e,side:Ze,blending:vi,depthTest:!1,depthWrite:!1})}function nh(i){return ns(i+"EquirectangularToCubemap",{envMap:{value:null}},`

		varying vec3 vWorldDirection;

		uniform sampler2D envMap;

		#include <common>

		void main() {

			// Average four subpixel samples to preserve small, bright features.
			vec3 direction = normalize( vWorldDirection );
			vec3 dx = dFdx( direction ) * 0.25;
			vec3 dy = dFdy( direction ) * 0.25;

			vec3 color = textureLod( envMap, equirectUv( normalize( direction - dx - dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction + dx - dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction - dx + dy ) ), 0.0 ).rgb;
			color += textureLod( envMap, equirectUv( normalize( direction + dx + dy ) ), 0.0 ).rgb;
			gl_FragColor = vec4( color * 0.25, 1.0 );

		}
	`)}function ih(i){return ns(i+"CubemapToCubemap",{envMap:{value:null},flipEnvMap:{value:-1}},`

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float flipEnvMap;

		void main() {

			gl_FragColor = vec4( textureLod( envMap, vec3( flipEnvMap * vWorldDirection.x, vWorldDirection.yz ), 0.0 ).rgb, 1.0 );

		}
	`)}var sp=256,sh=256,rp=512,wl=class{constructor(t){this._cubeMapGenerator=new Qa(t,"BackgroundBlur"),this._sourceTarget=null,this._blurMaterial=null}fromTexture(t,e,n=null){let s=e*9-1,r=(s<0?Math.max(s+1,0):Math.pow(2,s))/64,a=Math.min(Math.max(Ja(6/r),16),sp),o=Math.min(2*a,sh),l=2/o,c=2/a,u=Math.max(Math.sqrt(Math.max(r*r-c*c/3-l*l/6,0)),.25*c);n!==null&&n.width!==a&&(n.dispose(),n=null),n===null&&(n=ja(a,!1,!1),n.texture.minFilter=Xe);let m=this._getSourceTarget(t);this._blurMaterial===null&&(this._blurMaterial=ap());let h=this._blurMaterial.uniforms;return h.envMap.value=m.texture,h.falloff.value=-.5/(u*u),h.level.value=Math.log2(m.width/o),h.sourceSize.value=o,h.radius.value=a>16?Math.ceil(4*u/l):0,this._cubeMapGenerator.render(n,0,this._blurMaterial),n}dispose(){this._sourceTarget!==null&&this._sourceTarget.dispose(),this._blurMaterial!==null&&this._blurMaterial.dispose(),this._cubeMapGenerator.dispose()}_getSourceTarget(t){let e=t.image,s=t.mapping===Gn||t.mapping===ri?e[0].width||e[0].image.width:e.width/8,r=Math.min(Math.max(Ja(s),sh),rp);return this._sourceTarget!==null&&this._sourceTarget.width!==r&&(this._sourceTarget.dispose(),this._sourceTarget=null),this._sourceTarget===null&&(this._sourceTarget=ja(r,!0,!1)),this._cubeMapGenerator.fromTexture(t,this._sourceTarget),this._sourceTarget}};function ap(){return ns("BackgroundBlur",{envMap:{value:null},falloff:{value:0},level:{value:0},sourceSize:{value:0},radius:{value:0}},`

		#include <common>

		uniform samplerCube envMap;
		uniform float falloff;
		uniform float level;
		uniform int sourceSize;
		uniform int radius;

		varying vec3 vWorldDirection;

		// The texels of a cube map get smaller towards the edges of a face.
		// Taps read a coarser level there, so that they do not skip texels.
		vec3 sampleSource( vec3 tap ) {

			vec3 a = abs( tap );

			float m = max( a.x, max( a.y, a.z ) );

			return textureLod( envMap, tap, m < 1.0 ? level - 2.0 * log2( m ) : level ).rgb;

		}

		void main() {

			vec3 direction = normalize( vWorldDirection );
			float spacing = 2.0 / float( sourceSize );
			vec3 color = vec3( 0.0 );
			float weightSum = 0.0;

			if ( radius > 0 ) {

				vec3 up = abs( direction.z ) < 0.999 ? vec3( 0.0, 0.0, 1.0 ) : vec3( 1.0, 0.0, 0.0 );
				vec3 tangent = normalize( cross( up, direction ) );
				vec3 bitangent = cross( direction, tangent );

				// Weight tangent-plane taps by angular Gaussian and solid angle.
				// Uniform bounds prevent loop unrolling.
				int radius2 = radius * radius;

				for ( int i = - radius; i <= radius; i ++ ) {

					int jMax = int( sqrt( float( radius2 - i * i ) + 0.5 ) );
					float ox = float( i ) * spacing;
					vec3 row = direction + ox * tangent;

					for ( int j = 0; j <= jMax; j ++ ) {

						float oy = float( j ) * spacing;
						float r2 = ox * ox + oy * oy;
						float theta = atan( sqrt( r2 ) );
						float invR = inversesqrt( 1.0 + r2 );
						float weight = exp( falloff * theta * theta ) * invR * invR * invR;
						vec3 dy = oy * bitangent;

						color += weight * sampleSource( row + dy );
						weightSum += weight;

						// Mirrored taps share Gaussian and solid angle weights.
						if ( j > 0 ) {

							color += weight * sampleSource( row - dy );
							weightSum += weight;

						}

					}

				}

			} else {

				// Wide blurs pair every texel of the source with its antipode.
				for ( int axis = 0; axis < 3; axis ++ ) {

					for ( int y = 0; y < sourceSize; y ++ ) {

						for ( int x = 0; x < sourceSize; x ++ ) {

							vec2 st = ( vec2( float( x ), float( y ) ) + 0.5 ) * spacing - 1.0;

							vec3 d = axis == 0 ? vec3( 1.0, st ) : axis == 1 ? vec3( st.x, 1.0, st.y ) : vec3( st, 1.0 );
							float r2 = dot( d, d );
							float solidAngle = inversesqrt( r2 * r2 * r2 );
							float theta = acos( clamp( dot( direction, d * inversesqrt( r2 ) ), - 1.0, 1.0 ) );
							float weight = exp( falloff * theta * theta ) * solidAngle;

							color += weight * textureLod( envMap, d, level ).rgb;
							weightSum += weight;

							theta = PI - theta;
							weight = exp( falloff * theta * theta ) * solidAngle;

							color += weight * textureLod( envMap, - d, level ).rgb;
							weightSum += weight;

						}

					}

				}

			}

			gl_FragColor = vec4( color / weightSum, 1.0 );

		}
	`)}var xt={common:{diffuse:{value:new Jt(16777215)},opacity:{value:1},map:{value:null},mapTransform:{value:new Bt},alphaMap:{value:null},alphaMapTransform:{value:new Bt},alphaTest:{value:0}},specularmap:{specularMap:{value:null},specularMapTransform:{value:new Bt}},envmap:{envMap:{value:null},envMapRotation:{value:new Bt},reflectivity:{value:1},ior:{value:1.5},refractionRatio:{value:.98},dfgLUT:{value:null}},aomap:{aoMap:{value:null},aoMapIntensity:{value:1},aoMapTransform:{value:new Bt}},lightmap:{lightMap:{value:null},lightMapIntensity:{value:1},lightMapTransform:{value:new Bt}},bumpmap:{bumpMap:{value:null},bumpMapTransform:{value:new Bt},bumpScale:{value:1}},normalmap:{normalMap:{value:null},normalMapTransform:{value:new Bt},normalScale:{value:new Zt(1,1)}},displacementmap:{displacementMap:{value:null},displacementMapTransform:{value:new Bt},displacementScale:{value:1},displacementBias:{value:0}},emissivemap:{emissiveMap:{value:null},emissiveMapTransform:{value:new Bt}},metalnessmap:{metalnessMap:{value:null},metalnessMapTransform:{value:new Bt}},roughnessmap:{roughnessMap:{value:null},roughnessMapTransform:{value:new Bt}},gradientmap:{gradientMap:{value:null}},fog:{fogDensity:{value:25e-5},fogNear:{value:1},fogFar:{value:2e3},fogColor:{value:new Jt(16777215)}},lights:{ambientLightColor:{value:[]},sunLights:{value:[],properties:{direction:{},color:{}}},sunLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},sunShadowMatrix:{value:[]},sunShadowCascade:{value:[]},directionalLights:{value:[],properties:{direction:{},color:{}}},directionalLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},directionalShadowMatrix:{value:[]},spotLights:{value:[],properties:{color:{},position:{},direction:{},distance:{},coneCos:{},penumbraCos:{},decay:{}}},spotLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{}}},spotLightMap:{value:[]},spotLightMatrix:{value:[]},pointLights:{value:[],properties:{color:{},position:{},decay:{},distance:{}}},pointLightShadows:{value:[],properties:{shadowIntensity:1,shadowBias:{},shadowNormalBias:{},shadowRadius:{},shadowMapSize:{},shadowCameraNear:{},shadowCameraFar:{}}},pointShadowMatrix:{value:[]},hemisphereLights:{value:[],properties:{direction:{},skyColor:{},groundColor:{}}},rectAreaLights:{value:[],properties:{color:{},position:{},width:{},height:{}}},ltc_1:{value:null},ltc_2:{value:null},probesSH:{value:[]},probesMin:{value:[]},probesMax:{value:[]},probesResolution:{value:[]},probesIntensity:{value:[]}},points:{diffuse:{value:new Jt(16777215)},opacity:{value:1},size:{value:1},scale:{value:1},map:{value:null},alphaMap:{value:null},alphaMapTransform:{value:new Bt},alphaTest:{value:0},uvTransform:{value:new Bt}},sprite:{diffuse:{value:new Jt(16777215)},opacity:{value:1},center:{value:new Zt(.5,.5)},rotation:{value:0},map:{value:null},mapTransform:{value:new Bt},alphaMap:{value:null},alphaMapTransform:{value:new Bt},alphaTest:{value:0}}},Ln={basic:{uniforms:ze([xt.common,xt.specularmap,xt.envmap,xt.aomap,xt.lightmap,xt.fog]),vertexShader:Gt.meshbasic_vert,fragmentShader:Gt.meshbasic_frag},lambert:{uniforms:ze([xt.common,xt.specularmap,xt.envmap,xt.aomap,xt.lightmap,xt.emissivemap,xt.bumpmap,xt.normalmap,xt.displacementmap,xt.fog,xt.lights,{emissive:{value:new Jt(0)},envMapIntensity:{value:1}}]),vertexShader:Gt.meshlambert_vert,fragmentShader:Gt.meshlambert_frag},phong:{uniforms:ze([xt.common,xt.specularmap,xt.envmap,xt.aomap,xt.lightmap,xt.emissivemap,xt.bumpmap,xt.normalmap,xt.displacementmap,xt.fog,xt.lights,{emissive:{value:new Jt(0)},specular:{value:new Jt(1118481)},shininess:{value:30},envMapIntensity:{value:1}}]),vertexShader:Gt.meshphong_vert,fragmentShader:Gt.meshphong_frag},standard:{uniforms:ze([xt.common,xt.envmap,xt.aomap,xt.lightmap,xt.emissivemap,xt.bumpmap,xt.normalmap,xt.displacementmap,xt.roughnessmap,xt.metalnessmap,xt.fog,xt.lights,{emissive:{value:new Jt(0)},roughness:{value:1},metalness:{value:0},envMapIntensity:{value:1}}]),vertexShader:Gt.meshphysical_vert,fragmentShader:Gt.meshphysical_frag},toon:{uniforms:ze([xt.common,xt.aomap,xt.lightmap,xt.emissivemap,xt.bumpmap,xt.normalmap,xt.displacementmap,xt.gradientmap,xt.fog,xt.lights,{emissive:{value:new Jt(0)}}]),vertexShader:Gt.meshtoon_vert,fragmentShader:Gt.meshtoon_frag},matcap:{uniforms:ze([xt.common,xt.bumpmap,xt.normalmap,xt.displacementmap,xt.fog,{matcap:{value:null}}]),vertexShader:Gt.meshmatcap_vert,fragmentShader:Gt.meshmatcap_frag},points:{uniforms:ze([xt.points,xt.fog]),vertexShader:Gt.points_vert,fragmentShader:Gt.points_frag},dashed:{uniforms:ze([xt.common,xt.fog,{scale:{value:1},dashSize:{value:1},totalSize:{value:2}}]),vertexShader:Gt.linedashed_vert,fragmentShader:Gt.linedashed_frag},depth:{uniforms:ze([xt.common,xt.displacementmap]),vertexShader:Gt.depth_vert,fragmentShader:Gt.depth_frag},normal:{uniforms:ze([xt.common,xt.bumpmap,xt.normalmap,xt.displacementmap,{opacity:{value:1}}]),vertexShader:Gt.meshnormal_vert,fragmentShader:Gt.meshnormal_frag},sprite:{uniforms:ze([xt.sprite,xt.fog]),vertexShader:Gt.sprite_vert,fragmentShader:Gt.sprite_frag},background:{uniforms:{uvTransform:{value:new Bt},t2D:{value:null},backgroundIntensity:{value:1}},vertexShader:Gt.background_vert,fragmentShader:Gt.background_frag},backgroundCube:{uniforms:{envMap:{value:null},backgroundBlurriness:{value:0},backgroundIntensity:{value:1},backgroundRotation:{value:new Bt}},vertexShader:Gt.backgroundCube_vert,fragmentShader:Gt.backgroundCube_frag},cube:{uniforms:{tCube:{value:null},tFlip:{value:-1},opacity:{value:1}},vertexShader:Gt.cube_vert,fragmentShader:Gt.cube_frag},equirect:{uniforms:{tEquirect:{value:null}},vertexShader:Gt.equirect_vert,fragmentShader:Gt.equirect_frag},distance:{uniforms:ze([xt.common,xt.displacementmap,{referencePosition:{value:new U},nearDistance:{value:1},farDistance:{value:1e3}}]),vertexShader:Gt.distance_vert,fragmentShader:Gt.distance_frag},shadow:{uniforms:ze([xt.lights,xt.fog,{color:{value:new Jt(0)},opacity:{value:1}}]),vertexShader:Gt.shadow_vert,fragmentShader:Gt.shadow_frag}};Ln.physical={uniforms:ze([Ln.standard.uniforms,{clearcoat:{value:0},clearcoatMap:{value:null},clearcoatMapTransform:{value:new Bt},clearcoatNormalMap:{value:null},clearcoatNormalMapTransform:{value:new Bt},clearcoatNormalScale:{value:new Zt(1,1)},clearcoatRoughness:{value:0},clearcoatRoughnessMap:{value:null},clearcoatRoughnessMapTransform:{value:new Bt},diffuseRoughness:{value:0},diffuseRoughnessMap:{value:null},diffuseRoughnessMapTransform:{value:new Bt},dispersion:{value:0},retroreflectivity:{value:0},iridescence:{value:0},iridescenceMap:{value:null},iridescenceMapTransform:{value:new Bt},iridescenceIOR:{value:1.3},iridescenceThicknessMinimum:{value:100},iridescenceThicknessMaximum:{value:400},iridescenceThicknessMap:{value:null},iridescenceThicknessMapTransform:{value:new Bt},sheen:{value:0},sheenColor:{value:new Jt(0)},sheenColorMap:{value:null},sheenColorMapTransform:{value:new Bt},sheenRoughness:{value:1},sheenRoughnessMap:{value:null},sheenRoughnessMapTransform:{value:new Bt},transmission:{value:0},transmissionMap:{value:null},transmissionMapTransform:{value:new Bt},transmissionSamplerSize:{value:new Zt},transmissionSamplerMap:{value:null},thickness:{value:0},thicknessMap:{value:null},thicknessMapTransform:{value:new Bt},attenuationDistance:{value:0},attenuationColor:{value:new Jt(0)},specularColor:{value:new Jt(1,1,1)},specularColorMap:{value:null},specularColorMapTransform:{value:new Bt},specularIntensity:{value:1},specularIntensityMap:{value:null},specularIntensityMapTransform:{value:new Bt},anisotropyVector:{value:new Zt},anisotropyMap:{value:null},anisotropyMapTransform:{value:new Bt}}]),vertexShader:Gt.meshphysical_vert,fragmentShader:Gt.meshphysical_frag};var $a={r:0,b:0,g:0},op=new ce,Th=new Bt;Th.set(-1,0,0,0,1,0,0,0,1);function lp(i,t,e,n,s,r){let a=new Jt(0),o=s===!0?0:1,l,c,u=null,m=0,h=null,g=new WeakMap,_=null;function y(w){let b=w.isScene===!0?w.background:null;if(b&&b.isTexture){let d=b.mapping;(d===Gn||d===ri||d===Cs||d===Is)&&w.backgroundBlurriness>0&&b.isPMREMTexture===!1?b=f(w):b=t.get(b)}return b}function f(w){let b=w.background,d=g.get(w);d===void 0&&(d={texture:null,version:0,blurriness:0,renderTarget:null,onTextureDispose:function(){d.texture.removeEventListener("dispose",d.onTextureDispose),d.texture=null,d.renderTarget.dispose(),d.renderTarget=null}},g.set(w,d));let S=w.backgroundBlurriness;if(d.texture!==b||d.version!==b.pmremVersion||d.blurriness!==S){let N=b.image;if(!(N&&(b.isCubeTexture===!0?N.length===6&&N.includes(void 0)===!1:N.height>0)))return null;_===null&&(_=new wl(i)),d.renderTarget=_.fromTexture(b,S,d.renderTarget),d.texture!==b&&(d.texture!==null&&d.texture.removeEventListener("dispose",d.onTextureDispose),b.addEventListener("dispose",d.onTextureDispose),d.texture=b),d.version=b.pmremVersion,d.blurriness=S}return d.renderTarget.texture}function p(w){let b=!1,d=y(w);d===null?C(a,o):d&&d.isColor&&(C(d,1),b=!0);let S=i.xr.getEnvironmentBlendMode();S==="additive"?e.buffers.color.setClear(0,0,0,1,r):S==="alpha-blend"&&e.buffers.color.setClear(0,0,0,0,r),(i.autoClear||b)&&(e.buffers.depth.setTest(!0),e.buffers.depth.setMask(!0),e.buffers.color.setMask(!0),i.clear(i.autoClearColor,i.autoClearDepth,i.autoClearStencil))}function T(w,b){let d=y(b);d&&d.isCubeTexture?(c===void 0&&(c=new tn(new ti(1,1,1),new en({name:"BackgroundCubeMaterial",uniforms:bi(Ln.backgroundCube.uniforms),vertexShader:Ln.backgroundCube.vertexShader,fragmentShader:Ln.backgroundCube.fragmentShader,side:Ze,depthTest:!1,depthWrite:!1,fog:!1,allowOverride:!1})),c.geometry.deleteAttribute("normal"),c.geometry.deleteAttribute("uv"),c.onBeforeRender=function(S,N,R){this.matrixWorld.copyPosition(R.matrixWorld)},Object.defineProperty(c.material,"envMap",{get:function(){return this.uniforms.envMap.value}}),n.update(c)),c.material.uniforms.envMap.value=d,c.material.uniforms.backgroundBlurriness.value=b.backgroundBlurriness,c.material.uniforms.backgroundIntensity.value=b.backgroundIntensity,c.material.uniforms.backgroundRotation.value.setFromMatrix4(op.makeRotationFromEuler(b.backgroundRotation)).transpose(),d.isRenderTargetTexture===!1&&c.material.uniforms.backgroundRotation.value.premultiply(Th),c.material.toneMapped=qt.getTransfer(d.colorSpace)!==jt,(u!==d||m!==d.version||h!==i.toneMapping)&&(c.material.needsUpdate=!0,u=d,m=d.version,h=i.toneMapping),c.layers.enableAll(),w.unshift(c,c.geometry,c.material,0,0,null)):d&&d.isTexture&&(l===void 0&&(l=new tn(new xi(2,2),new en({name:"BackgroundMaterial",uniforms:bi(Ln.background.uniforms),vertexShader:Ln.background.vertexShader,fragmentShader:Ln.background.fragmentShader,side:si,depthTest:!1,depthWrite:!1,fog:!1,allowOverride:!1})),l.geometry.deleteAttribute("normal"),Object.defineProperty(l.material,"map",{get:function(){return this.uniforms.t2D.value}}),n.update(l)),l.material.uniforms.t2D.value=d,l.material.uniforms.backgroundIntensity.value=b.backgroundIntensity,l.material.toneMapped=qt.getTransfer(d.colorSpace)!==jt,d.matrixAutoUpdate===!0&&d.updateMatrix(),l.material.uniforms.uvTransform.value.copy(d.matrix),(u!==d||m!==d.version||h!==i.toneMapping)&&(l.material.needsUpdate=!0,u=d,m=d.version,h=i.toneMapping),l.layers.enableAll(),w.unshift(l,l.geometry,l.material,0,0,null))}function C(w,b){w.getRGB($a,gl(i)),e.buffers.color.setClear($a.r,$a.g,$a.b,b,r)}function A(){c!==void 0&&(c.geometry.dispose(),c.material.dispose(),c=void 0),l!==void 0&&(l.geometry.dispose(),l.material.dispose(),l=void 0),g=new WeakMap,_!==null&&(_.dispose(),_=null)}return{getClearColor:function(){return a},setClearColor:function(w,b=1){a.set(w),o=b,C(a,o)},getClearAlpha:function(){return o},setClearAlpha:function(w){o=w,C(a,o)},render:p,addToRenderList:T,dispose:A}}function cp(i,t){let e=i.getParameter(i.MAX_VERTEX_ATTRIBS),n={},s=h(null),r=s,a=!1;function o(F,G,L,k,X){let tt=!1,V=m(F,k,L,G);r!==V&&(r=V,c(r.object)),tt=g(F,k,L,X),tt&&_(F,k,L,X),X!==null&&t.update(X,i.ELEMENT_ARRAY_BUFFER),(tt||a)&&(a=!1,A(F,G,L,k),X!==null&&i.bindBuffer(i.ELEMENT_ARRAY_BUFFER,t.get(X).buffer))}function l(){return i.createVertexArray()}function c(F){return i.bindVertexArray(F)}function u(F){return i.deleteVertexArray(F)}function m(F,G,L,k){let X=k.wireframe===!0,tt=n[G.id];tt===void 0&&(tt={},n[G.id]=tt);let V=F.isInstancedMesh===!0?F.id:0,et=tt[V];et===void 0&&(et={},tt[V]=et);let Y=et[L.id];Y===void 0&&(Y={},et[L.id]=Y);let it=Y[X];return it===void 0&&(it=h(l()),Y[X]=it),it}function h(F){let G=[],L=[],k=[];for(let X=0;X<e;X++)G[X]=0,L[X]=0,k[X]=0;return{geometry:null,program:null,wireframe:!1,newAttributes:G,enabledAttributes:L,attributeDivisors:k,object:F,attributes:{},index:null}}function g(F,G,L,k){let X=r.attributes,tt=G.attributes,V=0,et=L.getAttributes();for(let Y in et)if(et[Y].location>=0){let _t=X[Y],gt=tt[Y];if(gt===void 0&&(Y==="instanceMatrix"&&F.instanceMatrix&&(gt=F.instanceMatrix),Y==="instanceColor"&&F.instanceColor&&(gt=F.instanceColor)),_t===void 0||_t.attribute!==gt||gt&&_t.data!==gt.data)return!0;V++}return r.attributesNum!==V||r.index!==k}function _(F,G,L,k){let X={},tt=G.attributes,V=0,et=L.getAttributes();for(let Y in et)if(et[Y].location>=0){let _t=tt[Y];_t===void 0&&(Y==="instanceMatrix"&&F.instanceMatrix&&(_t=F.instanceMatrix),Y==="instanceColor"&&F.instanceColor&&(_t=F.instanceColor));let gt={};gt.attribute=_t,_t&&_t.data&&(gt.data=_t.data),X[Y]=gt,V++}r.attributes=X,r.attributesNum=V,r.index=k}function y(){let F=r.newAttributes;for(let G=0,L=F.length;G<L;G++)F[G]=0}function f(F){p(F,0)}function p(F,G){let L=r.newAttributes,k=r.enabledAttributes,X=r.attributeDivisors;L[F]=1,k[F]===0&&(i.enableVertexAttribArray(F),k[F]=1),X[F]!==G&&(i.vertexAttribDivisor(F,G),X[F]=G)}function T(){let F=r.newAttributes,G=r.enabledAttributes;for(let L=0,k=G.length;L<k;L++)G[L]!==F[L]&&(i.disableVertexAttribArray(L),G[L]=0)}function C(F,G,L,k,X,tt,V){V===!0?i.vertexAttribIPointer(F,G,L,X,tt):i.vertexAttribPointer(F,G,L,k,X,tt)}function A(F,G,L,k){y();let X=k.attributes,tt=L.getAttributes(),V=G.defaultAttributeValues;for(let et in tt){let Y=tt[et];if(Y.location>=0){let it=X[et];if(it===void 0&&(et==="instanceMatrix"&&F.instanceMatrix&&(it=F.instanceMatrix),et==="instanceColor"&&F.instanceColor&&(it=F.instanceColor)),it!==void 0){let _t=it.normalized,gt=it.itemSize,zt=t.get(it);if(zt===void 0)continue;let Q=zt.buffer,mt=zt.type,vt=zt.bytesPerElement,wt=mt===i.INT||mt===i.UNSIGNED_INT||it.gpuType===fa;if(it.isInterleavedBufferAttribute){let H=it.data,Lt=H.isInterleavedBuffer===!0?H.stride:H.itemSize,ie=it.offset;if(H.isInstancedInterleavedBuffer||H.isInstancedBufferAttribute){for(let Pt=0;Pt<Y.locationSize;Pt++)p(Y.location+Pt,H.meshPerAttribute);F.isInstancedMesh!==!0&&k._maxInstanceCount===void 0&&(k._maxInstanceCount=H.meshPerAttribute*H.count)}else for(let Pt=0;Pt<Y.locationSize;Pt++)f(Y.location+Pt);i.bindBuffer(i.ARRAY_BUFFER,Q);for(let Pt=0;Pt<Y.locationSize;Pt++)C(Y.location+Pt,gt/Y.locationSize,mt,_t,Lt*vt,(ie+gt/Y.locationSize*Pt)*vt,wt)}else{if(it.isInstancedBufferAttribute){for(let H=0;H<Y.locationSize;H++)p(Y.location+H,it.meshPerAttribute);F.isInstancedMesh!==!0&&k._maxInstanceCount===void 0&&(k._maxInstanceCount=it.meshPerAttribute*it.count)}else for(let H=0;H<Y.locationSize;H++)f(Y.location+H);i.bindBuffer(i.ARRAY_BUFFER,Q);for(let H=0;H<Y.locationSize;H++)C(Y.location+H,gt/Y.locationSize,mt,_t,gt*vt,gt/Y.locationSize*H*vt,wt)}}else if(V!==void 0){let _t=V[et];if(_t!==void 0)switch(_t.length){case 2:i.vertexAttrib2fv(Y.location,_t);break;case 3:i.vertexAttrib3fv(Y.location,_t);break;case 4:i.vertexAttrib4fv(Y.location,_t);break;default:i.vertexAttrib1fv(Y.location,_t)}}}}T()}function w(){N();for(let F in n){let G=n[F];for(let L in G){let k=G[L];for(let X in k){let tt=k[X];for(let V in tt)u(tt[V].object),delete tt[V];delete k[X]}}delete n[F]}}function b(F){if(n[F.id]===void 0)return;let G=n[F.id];for(let L in G){let k=G[L];for(let X in k){let tt=k[X];for(let V in tt)u(tt[V].object),delete tt[V];delete k[X]}}delete n[F.id]}function d(F){for(let G in n){let L=n[G];for(let k in L){let X=L[k];if(X[F.id]===void 0)continue;let tt=X[F.id];for(let V in tt)u(tt[V].object),delete tt[V];delete X[F.id]}}}function S(F){for(let G in n){let L=n[G],k=F.isInstancedMesh===!0?F.id:0,X=L[k];if(X!==void 0){for(let tt in X){let V=X[tt];for(let et in V)u(V[et].object),delete V[et];delete X[tt]}delete L[k],Object.keys(L).length===0&&delete n[G]}}}function N(){R(),a=!0,r!==s&&(r=s,c(r.object))}function R(){s.geometry=null,s.program=null,s.wireframe=!1}return{setup:o,reset:N,resetDefaultState:R,dispose:w,releaseStatesOfGeometry:b,releaseStatesOfObject:S,releaseStatesOfProgram:d,initAttributes:y,enableAttribute:f,disableUnusedAttributes:T}}function hp(i,t,e){let n;function s(l){n=l}function r(l,c){i.drawArrays(n,l,c),e.update(c,n,1)}function a(l,c,u){u!==0&&(i.drawArraysInstanced(n,l,c,u),e.update(c,n,u))}function o(l,c,u){if(u===0)return;t.get("WEBGL_multi_draw").multiDrawArraysWEBGL(n,l,0,c,0,u);let h=0;for(let g=0;g<u;g++)h+=c[g];e.update(h,n,1)}this.setMode=s,this.render=r,this.renderInstances=a,this.renderMultiDraw=o}function up(i,t,e,n){let s;function r(){if(s!==void 0)return s;if(t.has("EXT_texture_filter_anisotropic")===!0){let d=t.get("EXT_texture_filter_anisotropic");s=i.getParameter(d.MAX_TEXTURE_MAX_ANISOTROPY_EXT)}else s=0;return s}function a(d){return!(d!==vn&&n.convert(d)!==i.getParameter(i.IMPLEMENTATION_COLOR_READ_FORMAT))}function o(d){let S=d===xn&&(t.has("EXT_color_buffer_half_float")||t.has("EXT_color_buffer_float"));return!(d!==rn&&d!==hn&&!S&&n.convert(d)!==i.getParameter(i.IMPLEMENTATION_COLOR_READ_TYPE))}function l(d){if(d==="highp"){if(i.getShaderPrecisionFormat(i.VERTEX_SHADER,i.HIGH_FLOAT).precision>0&&i.getShaderPrecisionFormat(i.FRAGMENT_SHADER,i.HIGH_FLOAT).precision>0)return"highp";d="mediump"}return d==="mediump"&&i.getShaderPrecisionFormat(i.VERTEX_SHADER,i.MEDIUM_FLOAT).precision>0&&i.getShaderPrecisionFormat(i.FRAGMENT_SHADER,i.MEDIUM_FLOAT).precision>0?"mediump":"lowp"}let c=e.precision!==void 0?e.precision:"highp",u=l(c);u!==c&&(Dt("WebGLRenderer:",c,"not supported, using",u,"instead."),c=u);let m=e.reversedDepthBuffer===!0&&t.has("EXT_clip_control"),h=e.logarithmicDepthBuffer===!0&&m===!1;e.reversedDepthBuffer===!0&&m===!1&&Dt("WebGLRenderer: Unable to use reversed depth buffer due to missing EXT_clip_control extension. Fallback to default depth buffer."),e.logarithmicDepthBuffer===!0&&m===!0&&Dt("WebGLRenderer: Logarithmic depth buffer is ignored when reversed depth buffer is enabled.");let g=i.getParameter(i.MAX_TEXTURE_IMAGE_UNITS),_=i.getParameter(i.MAX_VERTEX_TEXTURE_IMAGE_UNITS),y=i.getParameter(i.MAX_TEXTURE_SIZE),f=i.getParameter(i.MAX_CUBE_MAP_TEXTURE_SIZE),p=i.getParameter(i.MAX_VERTEX_ATTRIBS),T=i.getParameter(i.MAX_VERTEX_UNIFORM_VECTORS),C=i.getParameter(i.MAX_VARYING_VECTORS),A=i.getParameter(i.MAX_FRAGMENT_UNIFORM_VECTORS),w=i.getParameter(i.MAX_SAMPLES),b=i.getParameter(i.SAMPLES);return{isWebGL2:!0,getMaxAnisotropy:r,getMaxPrecision:l,textureFormatReadable:a,textureTypeReadable:o,precision:c,logarithmicDepthBuffer:h,reversedDepthBuffer:m,maxTextures:g,maxVertexTextures:_,maxTextureSize:y,maxCubemapSize:f,maxAttributes:p,maxVertexUniforms:T,maxVaryings:C,maxFragmentUniforms:A,maxSamples:w,samples:b}}function dp(i){let t=this,e=null,n=0,s=!1,r=!1,a=new gn,o=new Bt,l={value:null,needsUpdate:!1};this.uniform=l,this.numPlanes=0,this.numIntersection=0,this.init=function(m,h){let g=m.length!==0||h||n!==0||s;return s=h,n=m.length,g},this.beginShadows=function(){r=!0,u(null)},this.endShadows=function(){r=!1},this.setGlobalState=function(m,h){e=u(m,h,0)},this.setState=function(m,h,g){let _=m.clippingPlanes,y=m.clipIntersection,f=m.clipShadows,p=i.get(m);if(!s||_===null||_.length===0||r&&!f)r?u(null):c();else{let T=r?0:n,C=T*4,A=p.clippingState||null;l.value=A,A=u(_,h,C,g);for(let w=0;w!==C;++w)A[w]=e[w];p.clippingState=A,this.numIntersection=y?this.numPlanes:0,this.numPlanes+=T}};function c(){l.value!==e&&(l.value=e,l.needsUpdate=n>0),t.numPlanes=n,t.numIntersection=0}function u(m,h,g,_){let y=m!==null?m.length:0,f=null;if(y!==0){if(f=l.value,_!==!0||f===null){let p=g+y*4,T=h.matrixWorldInverse;o.getNormalMatrix(T),(f===null||f.length<p)&&(f=new Float32Array(p));for(let C=0,A=g;C!==y;++C,A+=4)a.copy(m[C]).applyMatrix4(T,o),a.normal.toArray(f,A),f[A+3]=a.constant}l.value=f,l.needsUpdate=!0}return t.numPlanes=y,t.numIntersection=0,f}}var rh=256,fp=3,pp=20,Ah=256,Eh=16,mp=3,gp=new U,_p=new Jt,to=class i{constructor(t){this._renderer=t,this._cubeSize=0,this._sourceTarget=null,this._cubeMapGenerator=new Qa(t,"PMREM"),this._blurMaterial=null,this._ggxMaterial=null,this._integrationMaterial=null}fromScene(t,e=0,n=.1,s=100,r={}){let{size:a=256,position:o=gp}=r,l=this._renderer;this._setSize(a);let c=this._allocateTarget(),u=this._getSourceTarget(!0);e>0&&(u.texture.mipmapsAutoUpdate=!1);let m=l.autoClear,h=l.autoClearColor,g=l.autoClearDepth,_=l.autoClearStencil,y=t.background;l.autoClear=!0,l.autoClearColor=!0,l.autoClearDepth=!0,l.autoClearStencil=!0,y===null&&(t.background=l.getClearColor(_p));let f=new Ki(n,s,u);return f.position.copy(o),f.update(l,t),l.autoClear=m,l.autoClearColor=h,l.autoClearDepth=g,l.autoClearStencil=_,t.background=y,e>0&&(u.texture.mipmapsAutoUpdate=!0,this._blur(c,e)),this._applyPMREM(c),c}fromEquirectangular(t,e=null){return this._fromTexture(t,e)}fromCubemap(t,e=null){return this._fromTexture(t,e)}compileCubemapShader(){this._cubeMapGenerator.compileCubemapShader()}compileEquirectangularShader(){this._cubeMapGenerator.compileEquirectangularShader()}dispose(){this._sourceTarget!==null&&this._sourceTarget.dispose(),this._blurMaterial!==null&&this._blurMaterial.dispose(),this._ggxMaterial!==null&&this._ggxMaterial.dispose(),this._integrationMaterial!==null&&this._integrationMaterial.dispose(),this._cubeMapGenerator.dispose()}static lodToRoughness(t,e){return e>0?1-Math.sqrt(1-t/e):0}_setSize(t){this._cubeSize=Math.max(rh,Ja(t))}_fromTexture(t,e){t.mapping===Gn||t.mapping===ri?this._setSize(t.image.length===0?rh:t.image[0].width||t.image[0].image.width):this._setSize(t.image.width/4);let n=e||this._allocateTarget();return this._cubeMapGenerator.fromTexture(t,this._getSourceTarget()),this._applyPMREM(n),n}_allocateTarget(){let t=this._cubeSize,e=ja(t,!1,!1),n=Math.log2(t)-fp;for(let s=0;s<=n;s++)e.texture.mipmaps.push({width:t>>s,height:t>>s});return e.texture.name="PMREM",e.texture.isPMREMTexture=!0,e}_getSourceTarget(t=!1){let e=this._cubeSize,n=this._sourceTarget;return(n===null||n.width!==e||t&&n.depthBuffer===!1)&&(n!==null&&n.dispose(),this._sourceTarget=ja(e,!0,t)),this._sourceTarget}_applyPMREM(t){this._ggxMaterial===null&&(this._ggxMaterial=xp(),this._integrationMaterial=vp());let e=this._cubeSize,n=t.texture.mipmaps.length-1,s=this._ggxMaterial.uniforms;s.envMap.value=this._sourceTarget.texture;let r=this._integrationMaterial.uniforms;r.envMap.value=this._sourceTarget.texture,r.sourceLod.value=Math.log2(e/Eh);for(let a=0;a<=n;a++){let o=i.lodToRoughness(a,n);if(a>n-mp)r.roughness.value=o,this._cubeMapGenerator.render(t,a,this._integrationMaterial);else{let l=o>0?Math.log2(e)+.5*Math.log2(6/(Ah*Math.pow(o,4)))+.5:0;s.roughness.value=o,s.lodBias.value=l,this._cubeMapGenerator.render(t,a,this._ggxMaterial)}}}_blur(t,e){this._blurMaterial===null&&(this._blurMaterial=yp());let n=this._blurMaterial,s=n.uniforms,r=this._sourceTarget;s.sigma.value=Math.min(e,Math.PI)/Math.SQRT2,s.envMap.value=r.texture,this._cubeMapGenerator.render(t,0,n),s.envMap.value=t.texture,this._cubeMapGenerator.render(r,0,n)}};function xp(){return ns("PMREMGGXConvolution",{envMap:{value:null},roughness:{value:0},lodBias:{value:0}},`

		#define GGX_SAMPLES ${Ah}u

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float roughness;
		uniform float lodBias;

		#include <common>

		// Van der Corput radical inverse
		float radicalInverse_VdC( uint bits ) {

			bits = ( bits << 16u ) | ( bits >> 16u );
			bits = ( ( bits & 0x55555555u ) << 1u ) | ( ( bits & 0xAAAAAAAAu ) >> 1u );
			bits = ( ( bits & 0x33333333u ) << 2u ) | ( ( bits & 0xCCCCCCCCu ) >> 2u );
			bits = ( ( bits & 0x0F0F0F0Fu ) << 4u ) | ( ( bits & 0xF0F0F0F0u ) >> 4u );
			bits = ( ( bits & 0x00FF00FFu ) << 8u ) | ( ( bits & 0xFF00FF00u ) >> 8u );
			return float( bits ) * 2.3283064365386963e-10; // / 0x100000000

		}

		// Hammersley sequence
		vec2 hammersley( uint i, uint N ) {

			return vec2( float( i ) / float( N ), radicalInverse_VdC( i ) );

		}

		void main() {

			vec3 N = normalize( vWorldDirection );

			// For very low roughness, just sample the environment directly
			if ( roughness < 0.001 ) {

				gl_FragColor = vec4( textureLod( envMap, N, 0.0 ).rgb, 1.0 );
				return;

			}

			float alpha = roughness * roughness;
			float alpha2 = alpha * alpha;

			// Tangent space basis for VNDF sampling
			vec3 up = abs( N.z ) < 0.999 ? vec3( 0.0, 0.0, 1.0 ) : vec3( 1.0, 0.0, 0.0 );
			vec3 tangent = normalize( cross( up, N ) );
			vec3 bitangent = cross( N, tangent );

			vec3 prefilteredColor = vec3( 0.0 );
			float totalWeight = 0.0;

			for ( uint i = 0u; i < GGX_SAMPLES; i ++ ) {

				vec2 Xi = hammersley( i, GGX_SAMPLES );

				// With V = N, sample the reflected direction directly.
				float invQ = 1.0 / ( 1.0 - Xi.x + alpha2 * Xi.x );
				float NdotL = ( 1.0 - Xi.x - alpha2 * Xi.x ) * invQ;

				if ( NdotL > 0.0 ) {

					float phi = 2.0 * PI * Xi.y;
					float sinTheta = 2.0 * alpha * sqrt( Xi.x * ( 1.0 - Xi.x ) ) * invQ;
					vec3 L = N * NdotL + ( tangent * cos( phi ) + bitangent * sin( phi ) ) * sinTheta;

					// Match the source mip to the sample's solid angle. The terms
					// independent of the sample are precomputed in lodBias.
					float d = alpha2 * invQ;
					float lod = max( log2( d ) + lodBias, 0.0 );

					// Weight by NdotL for the split-sum approximation
					prefilteredColor += textureLod( envMap, L, lod ).rgb * NdotL;
					totalWeight += NdotL;

				}

			}

			gl_FragColor = vec4( prefilteredColor / totalWeight, 1.0 );

		}
	`)}function vp(){return ns("PMREMGGXIntegration",{envMap:{value:null},roughness:{value:0},sourceLod:{value:0},sourceSize:{value:Eh}},`

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float roughness;
		uniform float sourceLod;
		uniform int sourceSize;

		void main() {

			vec3 N = normalize( vWorldDirection );

			float alpha = roughness * roughness;
			float alpha2 = alpha * alpha;

			float texelSize = 2.0 / float( sourceSize );

			vec3 prefilteredColor = vec3( 0.0 );
			float totalWeight = 0.0;

			// Pair opposite texels: only the one in N's hemisphere contributes.
			for ( int face = 0; face < 3; face ++ ) {

				for ( int y = 0; y < sourceSize; y ++ ) {

					for ( int x = 0; x < sourceSize; x ++ ) {

						vec2 uv = ( vec2( x, y ) + 0.5 ) * texelSize - 1.0;
						vec3 texelDirection = face == 0 ? vec3( 1.0, uv ) : ( face == 1 ? vec3( uv.x, 1.0, uv.y ) : vec3( uv, 1.0 ) );

						float invDistance = inversesqrt( 1.0 + dot( uv, uv ) );
						float NdotL = dot( N, texelDirection );
						texelDirection *= NdotL < 0.0 ? - 1.0 : 1.0;
						NdotL = abs( NdotL ) * invDistance;

						// With V = N, NdotH squared is ( 1 + NdotL ) / 2. Common factors
						// in the GGX distribution and texel solid angle cancel when normalized.
						float d = 1.0 + alpha2 + ( alpha2 - 1.0 ) * NdotL;
						float weight = NdotL * invDistance * invDistance * invDistance / ( d * d );

						prefilteredColor += textureLod( envMap, texelDirection, sourceLod ).rgb * weight;
						totalWeight += weight;

					}

				}

			}

			gl_FragColor = vec4( prefilteredColor / totalWeight, 1.0 );

		}
	`)}function yp(){return ns("PMREMSphericalGaussianBlur",{envMap:{value:null},sigma:{value:0}},`

		#define SAMPLES ${pp}
		#define GOLDEN_ANGLE 2.39996322973

		varying vec3 vWorldDirection;

		uniform samplerCube envMap;
		uniform float sigma;

		#include <common>

		void main() {

			vec3 outputDirection = normalize( vWorldDirection );

			vec3 up = abs( outputDirection.z ) < 0.999 ? vec3( 0.0, 0.0, 1.0 ) : vec3( 1.0, 0.0, 0.0 );
			vec3 tangent = normalize( cross( up, outputDirection ) );
			vec3 bitangent = cross( outputDirection, tangent );

			// Truncate the kernel at three standard deviations or at the antipode.
			float thetaMax = min( 3.0 * sigma, PI );
			float truncation = 1.0 - exp( - 0.5 * thetaMax * thetaMax / ( sigma * sigma ) );

			vec3 accumColor = vec3( 0.0 );
			float accumWeight = 0.0;

			for ( int i = 0; i < SAMPLES; i ++ ) {

				// Stratified inverse-CDF sampling of the Gaussian, placed on a golden-angle spiral.
				float stratum = ( float( i ) + 0.5 ) / float( SAMPLES );
				float theta = sigma * sqrt( - 2.0 * log( 1.0 - stratum * truncation ) );
				float phi = float( i ) * GOLDEN_ANGLE;

				vec3 offset = cos( phi ) * tangent + sin( phi ) * bitangent;
				vec3 sampleDirection = cos( theta ) * outputDirection + sin( theta ) * offset;

				// Correct the planar sample density to solid angle.
				float weight = sin( theta ) / theta;

				accumColor += weight * textureLod( envMap, sampleDirection, 0.0 ).rgb;
				accumWeight += weight;

			}

			gl_FragColor = vec4( accumColor / accumWeight, 1.0 );

		}
	`)}function Mp(i){let t=new WeakMap,e=new WeakMap,n=null;function s(h,g=!1){return h==null?null:g?a(h):r(h)}function r(h){if(h&&h.isTexture){let g=h.mapping;if(g===Cs||g===Is)if(t.has(h)){let _=t.get(h).texture;return o(_,h.mapping)}else{let _=h.image;if(_&&_.height>0){let y=new ks(_.height);return y.fromEquirectangularTexture(i,h),t.set(h,y),h.addEventListener("dispose",c),o(y.texture,h.mapping)}else return null}}return h}function a(h){if(h&&h.isTexture&&h.isPMREMTexture!==!0){let g=h.mapping,_=g===Cs||g===Is,y=g===Gn||g===ri;if(_||y){let f=e.get(h),p=f!==void 0?f.texture.pmremVersion:0;if(h.isRenderTargetTexture&&h.pmremVersion!==p)return n===null&&(n=new to(i)),f=_?n.fromEquirectangular(h,f):n.fromCubemap(h,f),f.texture.pmremVersion=h.pmremVersion,e.set(h,f),f.texture;if(f!==void 0)return f.texture;{let T=h.image;return _&&T&&T.height>0||y&&T&&l(T)?(n===null&&(n=new to(i)),f=_?n.fromEquirectangular(h):n.fromCubemap(h),f.texture.pmremVersion=h.pmremVersion,e.set(h,f),h.addEventListener("dispose",u),f.texture):null}}}return h}function o(h,g){return g===Cs?h.mapping=Gn:g===Is&&(h.mapping=ri),h}function l(h){let g=0,_=6;for(let y=0;y<_;y++)h[y]!==void 0&&g++;return g===_}function c(h){let g=h.target;g.removeEventListener("dispose",c);let _=t.get(g);_!==void 0&&(t.delete(g),_.dispose())}function u(h){let g=h.target;g.removeEventListener("dispose",u);let _=e.get(g);_!==void 0&&(e.delete(g),_.dispose())}function m(){t=new WeakMap,e=new WeakMap,n!==null&&(n.dispose(),n=null)}return{get:s,dispose:m}}function Sp(i){let t={};function e(n){if(t[n]!==void 0)return t[n];let s=i.getExtension(n);return t[n]=s,s}return{has:function(n){return e(n)!==null},init:function(){e("EXT_color_buffer_float"),e("WEBGL_clip_cull_distance"),e("OES_texture_float_linear"),e("EXT_color_buffer_half_float"),e("WEBGL_multisampled_render_to_texture"),e("WEBGL_render_shared_exponent")},get:function(n){let s=e(n);return s===null&&En("WebGLRenderer: "+n+" extension not supported."),s}}}function bp(i,t,e,n){let s={},r=new WeakMap,a=new FinalizationRegistry(_=>delete s[_]);function o(_){l(_.target)}function l(_){_.index!==null&&t.remove(_.index);for(let f in _.attributes)t.remove(_.attributes[f]);_.removeEventListener("dispose",o),delete s[_.id],a.unregister(_);let y=r.get(_);y&&(t.remove(y),r.delete(_)),n.releaseStatesOfGeometry(_),_.isInstancedBufferGeometry===!0&&delete _._maxInstanceCount,e.memory.geometries--}function c(_,y){return s[y.id]!==void 0||(y.addEventListener("dispose",o),s[y.id]=new WeakRef(y),a.register(y,y.id,y),e.memory.geometries++),y}function u(_){let y=_.attributes;for(let f in y)t.update(y[f],i.ARRAY_BUFFER)}function m(_){let y=_.index,f=_.attributes.position,p=0;if(f===void 0)return;let T=y!==null?y.count:f.count-1,C=f.count>=65535?vs:xs,A=new C(Math.ceil(T/3)*6,1),w=A.array;if(y!==null){let d=y.array;p=y.version;for(let S=0,N=0;S<T;S+=3){let R=d[S+0],F=d[S+1],G=d[S+2];w[N++]=R,w[N++]=F,w[N++]=F,w[N++]=G,w[N++]=G,w[N++]=R}}else{p=f.version;for(let d=0,S=0;d<T;d+=3){let N=d+0,R=d+1,F=d+2;w[S++]=N,w[S++]=R,w[S++]=R,w[S++]=F,w[S++]=F,w[S++]=N}}A.version=p;let b=r.get(_);b&&t.remove(b),r.set(_,A)}function h(_){let y=r.get(_);if(y){let f=_.index;f!==null&&y.version<f.version&&m(_)}else m(_);return r.get(_)}function g(){for(let _ in s){let y=s[_].deref();y!==void 0&&l(y)}}return{get:c,update:u,getWireframeAttribute:h,dispose:g}}function Tp(i,t,e){let n;function s(m){n=m}let r,a;function o(m){r=m.type,a=m.bytesPerElement}function l(m,h){i.drawElements(n,h,r,m*a),e.update(h,n,1)}function c(m,h,g){g!==0&&(i.drawElementsInstanced(n,h,r,m*a,g),e.update(h,n,g))}function u(m,h,g){if(g===0)return;t.get("WEBGL_multi_draw").multiDrawElementsWEBGL(n,h,0,r,m,0,g);let y=0;for(let f=0;f<g;f++)y+=h[f];e.update(y,n,1)}this.setMode=s,this.setIndex=o,this.render=l,this.renderInstances=c,this.renderMultiDraw=u}function Ap(i){let t={geometries:0,textures:0},e={frame:0,calls:0,triangles:0,points:0,lines:0};function n(r,a,o){switch(e.calls++,a){case i.TRIANGLES:e.triangles+=o*(r/3);break;case i.LINES:e.lines+=o*(r/2);break;case i.LINE_STRIP:e.lines+=o*(r-1);break;case i.LINE_LOOP:e.lines+=o*r;break;case i.POINTS:e.points+=o*r;break;default:Nt("WebGLInfo: Unknown draw mode:",a);break}}function s(){e.calls=0,e.triangles=0,e.points=0,e.lines=0}return{memory:t,render:e,programs:null,autoReset:!0,reset:s,update:n}}function Ep(i,t,e){let n=new WeakMap,s=new pe;function r(a,o,l){let c=a.morphTargetInfluences,u=o.morphAttributes.position||o.morphAttributes.normal||o.morphAttributes.color,m=u!==void 0?u.length:0,h=n.get(o);if(h===void 0||h.count!==m){let N=function(){d.dispose(),n.delete(o),o.removeEventListener("dispose",N)};h!==void 0&&h.texture.dispose();let g=o.morphAttributes.position!==void 0,_=o.morphAttributes.normal!==void 0,y=o.morphAttributes.color!==void 0,f=o.morphAttributes.position||[],p=o.morphAttributes.normal||[],T=o.morphAttributes.color||[],C=0;g===!0&&(C=1),_===!0&&(C=2),y===!0&&(C=3);let A=o.attributes.position.count*C,w=1;A>t.maxTextureSize&&(w=Math.ceil(A/t.maxTextureSize),A=t.maxTextureSize);let b=new Float32Array(A*w*4*m),d=new ms(b,A,w,m);d.type=hn,d.needsUpdate=!0;let S=C*4;for(let R=0;R<m;R++){let F=f[R],G=p[R],L=T[R],k=A*w*4*R;for(let X=0;X<F.count;X++){let tt=X*S;g===!0&&(s.fromBufferAttribute(F,X),b[k+tt+0]=s.x,b[k+tt+1]=s.y,b[k+tt+2]=s.z,b[k+tt+3]=0),_===!0&&(s.fromBufferAttribute(G,X),b[k+tt+4]=s.x,b[k+tt+5]=s.y,b[k+tt+6]=s.z,b[k+tt+7]=0),y===!0&&(s.fromBufferAttribute(L,X),b[k+tt+8]=s.x,b[k+tt+9]=s.y,b[k+tt+10]=s.z,b[k+tt+11]=L.itemSize===4?s.w:1)}}h={count:m,texture:d,size:new Zt(A,w)},n.set(o,h),o.addEventListener("dispose",N)}if(a.isInstancedMesh===!0&&a.morphTexture!==null)l.getUniforms().setValue(i,"morphTexture",a.morphTexture,e);else{let g=0;for(let y=0;y<c.length;y++)g+=c[y];let _=o.morphTargetsRelative?1:1-g;l.getUniforms().setValue(i,"morphTargetBaseInfluence",_),l.getUniforms().setValue(i,"morphTargetInfluences",c)}l.getUniforms().setValue(i,"morphTargetsTexture",h.texture,e),l.getUniforms().setValue(i,"morphTargetsTextureSize",h.size)}return{update:r}}function wp(i,t,e,n,s){let r=new WeakMap;function a(c){let u=s.render.frame,m=c.geometry,h=t.get(c,m);if(r.get(h)!==u&&(t.update(h),r.set(h,u)),c.isInstancedMesh&&(c.hasEventListener("dispose",l)===!1&&c.addEventListener("dispose",l),r.get(c)!==u&&(e.update(c.instanceMatrix,i.ARRAY_BUFFER),c.instanceColor!==null&&e.update(c.instanceColor,i.ARRAY_BUFFER),r.set(c,u))),c.isSkinnedMesh){let g=c.skeleton;r.get(g)!==u&&(g.update(),r.set(g,u))}return h}function o(){r=new WeakMap}function l(c){let u=c.target;u.removeEventListener("dispose",l),n.releaseStatesOfObject(u),e.remove(u.instanceMatrix),u.instanceColor!==null&&e.remove(u.instanceColor)}return{update:a,dispose:o}}var Rp={[Yo]:"LINEAR_TONE_MAPPING",[Zo]:"REINHARD_TONE_MAPPING",[Jo]:"CINEON_TONE_MAPPING",[$o]:"ACES_FILMIC_TONE_MAPPING",[Qo]:"AGX_TONE_MAPPING",[jo]:"NEUTRAL_TONE_MAPPING",[Ko]:"CUSTOM_TONE_MAPPING"};function Cp(i,t,e,n,s,r){let a=new je(t,e,{type:i,depthBuffer:s,stencilBuffer:r,samples:n?4:0,storeMultisampledDepthBuffer:!1,storeMultisampledStencilBuffer:!1,resolveDepthBuffer:!1,resolveStencilBuffer:!1}),o=null,l=null,c=null,u=new Ye;u.setAttribute("position",new We([-1,3,0,-1,-1,0,3,-1,0],3)),u.setAttribute("uv",new We([0,2,0,0,2,0],2));let m=new $r({uniforms:{tDiffuse:{value:null}},vertexShader:`
			precision highp float;

			uniform mat4 modelViewMatrix;
			uniform mat4 projectionMatrix;

			attribute vec3 position;
			attribute vec2 uv;

			varying vec2 vUv;

			void main() {
				vUv = uv;
				gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
			}`,fragmentShader:`
			precision highp float;

			uniform sampler2D tDiffuse;

			varying vec2 vUv;

			#include <tonemapping_pars_fragment>
			#include <colorspace_pars_fragment>

			void main() {
				gl_FragColor = texture2D( tDiffuse, vUv );

				#ifdef LINEAR_TONE_MAPPING
					gl_FragColor.rgb = LinearToneMapping( gl_FragColor.rgb );
				#elif defined( REINHARD_TONE_MAPPING )
					gl_FragColor.rgb = ReinhardToneMapping( gl_FragColor.rgb );
				#elif defined( CINEON_TONE_MAPPING )
					gl_FragColor.rgb = CineonToneMapping( gl_FragColor.rgb );
				#elif defined( ACES_FILMIC_TONE_MAPPING )
					gl_FragColor.rgb = ACESFilmicToneMapping( gl_FragColor.rgb );
				#elif defined( AGX_TONE_MAPPING )
					gl_FragColor.rgb = AgXToneMapping( gl_FragColor.rgb );
				#elif defined( NEUTRAL_TONE_MAPPING )
					gl_FragColor.rgb = NeutralToneMapping( gl_FragColor.rgb );
				#elif defined( CUSTOM_TONE_MAPPING )
					gl_FragColor.rgb = CustomToneMapping( gl_FragColor.rgb );
				#endif

				#ifdef SRGB_TRANSFER
					gl_FragColor = sRGBTransferOETF( gl_FragColor );
				#endif
			}`,depthTest:!1,depthWrite:!1}),h=new tn(u,m),g=new ca(-1,1,1,-1,0,1),_=null,y=null,f=!1,p,T=null,C=[],A=!1,w=performance.now();this.setSize=function(b,d){a.setSize(b,d),o!==null&&o.setSize(b,d),l!==null&&l.setSize(b,d);for(let S=0;S<C.length;S++){let N=C[S];N.setSize&&N.setSize(b,d)}},this.setEffects=function(b){C=b,A=C.length>0&&C[0].isRenderPass===!0;let d=a.width,S=a.height;C.length>0&&o===null&&(o=new je(d,S,{type:xn,depthBuffer:!1,stencilBuffer:!1}),l=new je(d,S,{type:xn,depthBuffer:!1,stencilBuffer:!1}));let N=s===!0&&C.some(R=>R.needsDepthTexture===!0);N!==(a.depthTexture!==null)&&(N===!0&&c===null&&(c=new Vn(d,S),r===!0&&(c.format=In,c.type=Si)),a.dispose(),a.depthTexture=N?c:null,a.resolveDepthBuffer=N,a.storeMultisampledDepthBuffer=N);for(let R=0;R<C.length;R++){let F=C[R];F.setSize&&F.setSize(d,S),N&&F.needsDepthTexture===!0&&F.setDepthTexture&&F.setDepthTexture(c)}},this.begin=function(b,d){if(f||b.toneMapping===Cn&&C.length===0)return!1;if(T=d,d!==null){let S=d.width,N=d.height;(a.width!==S||a.height!==N)&&this.setSize(S,N)}return A===!1&&b.setRenderTarget(a),p=b.toneMapping,b.toneMapping=Cn,!0},this.hasRenderPass=function(){return A},this.end=function(b){b.toneMapping=p,f=!0;let d=performance.now(),S=(d-w)/1e3;w=d;let N=a,R=o;for(let F=0;F<C.length;F++){let G=C[F];G.enabled!==!1&&(G.render(b,R,N,S),G.needsSwap!==!1&&(N=R,R=R===o?l:o))}if(_!==b.outputColorSpace||y!==b.toneMapping){_=b.outputColorSpace,y=b.toneMapping,m.defines={},qt.getTransfer(_)===jt&&(m.defines.SRGB_TRANSFER="");let F=Rp[y];F&&(m.defines[F]=""),m.needsUpdate=!0}m.uniforms.tDiffuse.value=N.texture,b.setRenderTarget(T),b.render(h,g),T=null,f=!1},this.isCompositing=function(){return f},this.dispose=function(){a.dispose(),o!==null&&o.dispose(),l!==null&&l.dispose(),c!==null&&c.dispose(),u.dispose(),m.dispose()}}var wh=new qe,Rh=new Vn(1,1),Ch=new bs(1),Ih=new ms,Ph=new Hr,Lh=new Ss,ah=[],oh=[],lh=new Float32Array(16),ch=new Float32Array(9),hh=new Float32Array(4);function is(i,t,e){let n=i[0];if(n<=0||n>0)return i;let s=t*e,r=ah[s];if(r===void 0&&(r=new Float32Array(s),ah[s]=r),t!==0){n.toArray(r,0);for(let a=1,o=0;a!==t;++a)o+=e,i[a].toArray(r,o)}return r}function Te(i,t){if(i.length!==t.length)return!1;for(let e=0,n=i.length;e<n;e++)if(i[e]!==t[e])return!1;return!0}function Ae(i,t){for(let e=0,n=t.length;e<n;e++)i[e]=t[e]}function no(i,t){let e=oh[t];e===void 0&&(e=new Int32Array(t),oh[t]=e);for(let n=0;n!==t;++n)e[n]=i.allocateTextureUnit();return e}function Ip(i,t){let e=this.cache;e[0]!==t&&(i.uniform1f(this.addr,t),e[0]=t)}function Pp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y)&&(i.uniform2f(this.addr,t.x,t.y),e[0]=t.x,e[1]=t.y);else{if(Te(e,t))return;i.uniform2fv(this.addr,t),Ae(e,t)}}function Lp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y||e[2]!==t.z)&&(i.uniform3f(this.addr,t.x,t.y,t.z),e[0]=t.x,e[1]=t.y,e[2]=t.z);else if(t.r!==void 0)(e[0]!==t.r||e[1]!==t.g||e[2]!==t.b)&&(i.uniform3f(this.addr,t.r,t.g,t.b),e[0]=t.r,e[1]=t.g,e[2]=t.b);else{if(Te(e,t))return;i.uniform3fv(this.addr,t),Ae(e,t)}}function Dp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y||e[2]!==t.z||e[3]!==t.w)&&(i.uniform4f(this.addr,t.x,t.y,t.z,t.w),e[0]=t.x,e[1]=t.y,e[2]=t.z,e[3]=t.w);else{if(Te(e,t))return;i.uniform4fv(this.addr,t),Ae(e,t)}}function Np(i,t){let e=this.cache,n=t.elements;if(n===void 0){if(Te(e,t))return;i.uniformMatrix2fv(this.addr,!1,t),Ae(e,t)}else{if(Te(e,n))return;hh.set(n),i.uniformMatrix2fv(this.addr,!1,hh),Ae(e,n)}}function Up(i,t){let e=this.cache,n=t.elements;if(n===void 0){if(Te(e,t))return;i.uniformMatrix3fv(this.addr,!1,t),Ae(e,t)}else{if(Te(e,n))return;ch.set(n),i.uniformMatrix3fv(this.addr,!1,ch),Ae(e,n)}}function Fp(i,t){let e=this.cache,n=t.elements;if(n===void 0){if(Te(e,t))return;i.uniformMatrix4fv(this.addr,!1,t),Ae(e,t)}else{if(Te(e,n))return;lh.set(n),i.uniformMatrix4fv(this.addr,!1,lh),Ae(e,n)}}function Op(i,t){let e=this.cache;t=Number(t),e[0]!==t&&(i.uniform1i(this.addr,t),e[0]=t)}function Bp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y)&&(i.uniform2i(this.addr,t.x,t.y),e[0]=t.x,e[1]=t.y);else{if(Te(e,t))return;i.uniform2iv(this.addr,t),Ae(e,t)}}function zp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y||e[2]!==t.z)&&(i.uniform3i(this.addr,t.x,t.y,t.z),e[0]=t.x,e[1]=t.y,e[2]=t.z);else{if(Te(e,t))return;i.uniform3iv(this.addr,t),Ae(e,t)}}function kp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y||e[2]!==t.z||e[3]!==t.w)&&(i.uniform4i(this.addr,t.x,t.y,t.z,t.w),e[0]=t.x,e[1]=t.y,e[2]=t.z,e[3]=t.w);else{if(Te(e,t))return;i.uniform4iv(this.addr,t),Ae(e,t)}}function Vp(i,t){let e=this.cache;e[0]!==t&&(i.uniform1ui(this.addr,t),e[0]=t)}function Gp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y)&&(i.uniform2ui(this.addr,t.x,t.y),e[0]=t.x,e[1]=t.y);else{if(Te(e,t))return;i.uniform2uiv(this.addr,t),Ae(e,t)}}function Hp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y||e[2]!==t.z)&&(i.uniform3ui(this.addr,t.x,t.y,t.z),e[0]=t.x,e[1]=t.y,e[2]=t.z);else{if(Te(e,t))return;i.uniform3uiv(this.addr,t),Ae(e,t)}}function Wp(i,t){let e=this.cache;if(t.x!==void 0)(e[0]!==t.x||e[1]!==t.y||e[2]!==t.z||e[3]!==t.w)&&(i.uniform4ui(this.addr,t.x,t.y,t.z,t.w),e[0]=t.x,e[1]=t.y,e[2]=t.z,e[3]=t.w);else{if(Te(e,t))return;i.uniform4uiv(this.addr,t),Ae(e,t)}}function io(i){return i.version===0&&(i.compareFunction=dl,i.needsUpdate=!0),i}function Xp(i,t,e){let n=this.cache,s=e.allocateTextureUnit();n[0]!==s&&(i.uniform1i(this.addr,s),n[0]=s);let r;this.type===i.SAMPLER_2D_SHADOW?r=io(Rh):r=wh,e.setTexture2D(t||r,s)}function qp(i,t,e){let n=this.cache,s=e.allocateTextureUnit();n[0]!==s&&(i.uniform1i(this.addr,s),n[0]=s),e.setTexture3D(t||Ph,s)}function Yp(i,t,e){let n=this.cache,s=e.allocateTextureUnit();n[0]!==s&&(i.uniform1i(this.addr,s),n[0]=s);let r;this.type===i.SAMPLER_CUBE_SHADOW?r=io(Ch):r=Lh,e.setTextureCube(t||r,s)}function Zp(i,t,e){let n=this.cache,s=e.allocateTextureUnit();n[0]!==s&&(i.uniform1i(this.addr,s),n[0]=s),e.setTexture2DArray(t||Ih,s)}function Jp(i){switch(i){case 5126:return Ip;case 35664:return Pp;case 35665:return Lp;case 35666:return Dp;case 35674:return Np;case 35675:return Up;case 35676:return Fp;case 5124:case 35670:return Op;case 35667:case 35671:return Bp;case 35668:case 35672:return zp;case 35669:case 35673:return kp;case 5125:return Vp;case 36294:return Gp;case 36295:return Hp;case 36296:return Wp;case 35678:case 36198:case 36298:case 36306:case 35682:return Xp;case 35679:case 36299:case 36307:return qp;case 35680:case 36300:case 36308:case 36293:return Yp;case 36289:case 36303:case 36311:case 36292:return Zp}}function $p(i,t){i.uniform1fv(this.addr,t)}function Kp(i,t){let e=is(t,this.size,2);i.uniform2fv(this.addr,e)}function Qp(i,t){let e=is(t,this.size,3);i.uniform3fv(this.addr,e)}function jp(i,t){let e=is(t,this.size,4);i.uniform4fv(this.addr,e)}function tm(i,t){let e=is(t,this.size,4);i.uniformMatrix2fv(this.addr,!1,e)}function em(i,t){let e=is(t,this.size,9);i.uniformMatrix3fv(this.addr,!1,e)}function nm(i,t){let e=is(t,this.size,16);i.uniformMatrix4fv(this.addr,!1,e)}function im(i,t){i.uniform1iv(this.addr,t)}function sm(i,t){i.uniform2iv(this.addr,t)}function rm(i,t){i.uniform3iv(this.addr,t)}function am(i,t){i.uniform4iv(this.addr,t)}function om(i,t){i.uniform1uiv(this.addr,t)}function lm(i,t){i.uniform2uiv(this.addr,t)}function cm(i,t){i.uniform3uiv(this.addr,t)}function hm(i,t){i.uniform4uiv(this.addr,t)}function um(i,t,e){let n=this.cache,s=t.length,r=no(e,s);Te(n,r)||(i.uniform1iv(this.addr,r),Ae(n,r));let a;this.type===i.SAMPLER_2D_SHADOW?a=io(Rh):a=wh;for(let o=0;o!==s;++o)e.setTexture2D(t[o]||a,r[o])}function dm(i,t,e){let n=this.cache,s=t.length,r=no(e,s);Te(n,r)||(i.uniform1iv(this.addr,r),Ae(n,r));for(let a=0;a!==s;++a)e.setTexture3D(t[a]||Ph,r[a])}function fm(i,t,e){let n=this.cache,s=t.length,r=no(e,s);Te(n,r)||(i.uniform1iv(this.addr,r),Ae(n,r));let a;this.type===i.SAMPLER_CUBE_SHADOW?a=io(Ch):a=Lh;for(let o=0;o!==s;++o)e.setTextureCube(t[o]||a,r[o])}function pm(i,t,e){let n=this.cache,s=t.length,r=no(e,s);Te(n,r)||(i.uniform1iv(this.addr,r),Ae(n,r));for(let a=0;a!==s;++a)e.setTexture2DArray(t[a]||Ih,r[a])}function mm(i){switch(i){case 5126:return $p;case 35664:return Kp;case 35665:return Qp;case 35666:return jp;case 35674:return tm;case 35675:return em;case 35676:return nm;case 5124:case 35670:return im;case 35667:case 35671:return sm;case 35668:case 35672:return rm;case 35669:case 35673:return am;case 5125:return om;case 36294:return lm;case 36295:return cm;case 36296:return hm;case 35678:case 36198:case 36298:case 36306:case 35682:return um;case 35679:case 36299:case 36307:return dm;case 35680:case 36300:case 36308:case 36293:return fm;case 36289:case 36303:case 36311:case 36292:return pm}}var Rl=class{constructor(t,e,n){this.id=t,this.addr=n,this.cache=[],this.type=e.type,this.setValue=Jp(e.type)}},Cl=class{constructor(t,e,n){this.id=t,this.addr=n,this.cache=[],this.type=e.type,this.size=e.size,this.setValue=mm(e.type)}},Il=class{constructor(t){this.id=t,this.seq=[],this.map={}}setValue(t,e,n){let s=this.seq;for(let r=0,a=s.length;r!==a;++r){let o=s[r];o.setValue(t,e[o.id],n)}}},Al=/(\w+)(\])?(\[|\.)?/g;function uh(i,t){i.seq.push(t),i.map[t.id]=t}function gm(i,t,e){let n=i.name,s=n.length;for(Al.lastIndex=0;;){let r=Al.exec(n),a=Al.lastIndex,o=r[1],l=r[2]==="]",c=r[3];if(l&&(o=o|0),c===void 0||c==="["&&a+2===s){uh(e,c===void 0?new Rl(o,i,t):new Cl(o,i,t));break}else{let m=e.map[o];m===void 0&&(m=new Il(o),uh(e,m)),e=m}}}var es=class{constructor(t,e){this.seq=[],this.map={};let n=t.getProgramParameter(e,t.ACTIVE_UNIFORMS);for(let a=0;a<n;++a){let o=t.getActiveUniform(e,a),l=t.getUniformLocation(e,o.name);gm(o,l,this)}let s=[],r=[];for(let a of this.seq)a.type===t.SAMPLER_2D_SHADOW||a.type===t.SAMPLER_CUBE_SHADOW||a.type===t.SAMPLER_2D_ARRAY_SHADOW?s.push(a):r.push(a);s.length>0&&(this.seq=s.concat(r))}setValue(t,e,n,s){let r=this.map[e];r!==void 0&&r.setValue(t,n,s)}setOptional(t,e,n){let s=e[n];s!==void 0&&this.setValue(t,n,s)}static upload(t,e,n,s){for(let r=0,a=e.length;r!==a;++r){let o=e[r],l=n[o.id];l.needsUpdate!==!1&&o.setValue(t,l.value,s)}}static seqWithValue(t,e){let n=[];for(let s=0,r=t.length;s!==r;++s){let a=t[s];a.id in e&&n.push(a)}return n}};function dh(i,t,e){let n=i.createShader(t);return i.shaderSource(n,e),i.compileShader(n),n}var _m=37297,xm=0;function vm(i,t){let e=i.split(`
`),n=[],s=Math.max(t-6,0),r=Math.min(t+6,e.length);for(let a=s;a<r;a++){let o=a+1;n.push(`${o===t?">":" "} ${o}: ${e[a]}`)}return n.join(`
`)}var fh=new Bt;function ym(i){qt._getMatrix(fh,qt.workingColorSpace,i);let t=`mat3( ${fh.elements.map(e=>e.toFixed(4))} )`;switch(qt.getTransfer(i)){case ds:return[t,"LinearTransferOETF"];case jt:return[t,"sRGBTransferOETF"];default:return Dt("WebGLProgram: Unsupported color space: ",i),[t,"LinearTransferOETF"]}}function ph(i,t,e){let n=i.getShaderParameter(t,i.COMPILE_STATUS),r=(i.getShaderInfoLog(t)||"").trim();if(n&&r==="")return"";let a=/ERROR: 0:(\d+)/.exec(r);if(a){let o=parseInt(a[1]);return e.toUpperCase()+`

`+r+`

`+vm(i.getShaderSource(t),o)}else return r}function Mm(i,t){let e=ym(t);return[`vec4 ${i}( vec4 value ) {`,`	return ${e[1]}( vec4( ${e[0]} * value.rgb, value.a ) );`,"}"].join(`
`)}var Sm={[Yo]:"Linear",[Zo]:"Reinhard",[Jo]:"Cineon",[$o]:"ACESFilmic",[Qo]:"AgX",[jo]:"Neutral",[Ko]:"Custom"};function bm(i,t){let e=Sm[t];return e===void 0?(Dt("WebGLProgram: Unsupported toneMapping:",t),"vec3 "+i+"( vec3 color ) { return LinearToneMapping( color ); }"):"vec3 "+i+"( vec3 color ) { return "+e+"ToneMapping( color ); }"}var Ka=new U;function Tm(){qt.getLuminanceCoefficients(Ka);let i=Ka.x.toFixed(4),t=Ka.y.toFixed(4),e=Ka.z.toFixed(4);return["float luminance( const in vec3 rgb ) {",`	const vec3 weights = vec3( ${i}, ${t}, ${e} );`,"	return dot( weights, rgb );","}"].join(`
`)}function Am(i){return[i.extensionClipCullDistance?"#extension GL_ANGLE_clip_cull_distance : require":"",i.extensionMultiDraw?"#extension GL_ANGLE_multi_draw : require":""].filter(zs).join(`
`)}function Em(i){let t=[];for(let e in i){let n=i[e];n!==!1&&t.push("#define "+e+" "+n)}return t.join(`
`)}function wm(i,t){let e={},n=i.getProgramParameter(t,i.ACTIVE_ATTRIBUTES);for(let s=0;s<n;s++){let r=i.getActiveAttrib(t,s),a=r.name,o=1;r.type===i.FLOAT_MAT2&&(o=2),r.type===i.FLOAT_MAT3&&(o=3),r.type===i.FLOAT_MAT4&&(o=4),e[a]={type:r.type,location:i.getAttribLocation(t,a),locationSize:o}}return e}function zs(i){return i!==""}function mh(i,t){let e=t.numSpotLightShadows+t.numSpotLightMaps-t.numSpotLightShadowsWithMaps;return i.replace(/NUM_SUN_LIGHTS/g,t.numSunLights).replace(/NUM_DIR_LIGHTS/g,t.numDirLights).replace(/NUM_SPOT_LIGHTS/g,t.numSpotLights).replace(/NUM_SPOT_LIGHT_MAPS/g,t.numSpotLightMaps).replace(/NUM_SPOT_LIGHT_COORDS/g,e).replace(/NUM_RECT_AREA_LIGHTS/g,t.numRectAreaLights).replace(/NUM_POINT_LIGHTS/g,t.numPointLights).replace(/NUM_HEMI_LIGHTS/g,t.numHemiLights).replace(/NUM_SUN_LIGHT_SHADOWS/g,t.numSunLightShadows).replace(/NUM_DIR_LIGHT_SHADOWS/g,t.numDirLightShadows).replace(/NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS/g,t.numSpotLightShadowsWithMaps).replace(/NUM_SPOT_LIGHT_SHADOWS/g,t.numSpotLightShadows).replace(/NUM_POINT_LIGHT_SHADOWS/g,t.numPointLightShadows).replace(/NUM_LIGHT_PROBE_GRIDS/g,t.numLightProbeGrids)}function gh(i,t){return i.replace(/NUM_CLIPPING_PLANES/g,t.numClippingPlanes).replace(/UNION_CLIPPING_PLANES/g,t.numClippingPlanes-t.numClipIntersection)}var Rm=/^[ \t]*#include +<([\w\d./]+)>/gm;function Pl(i){return i.replace(Rm,Cm)}function Cm(i,t){let e=Gt[t];if(e===void 0)throw new Error("THREE.WebGLProgram: Can not resolve #include <"+t+">");return Pl(e)}var Im=/#pragma unroll_loop_start\s+for\s*\(\s*int\s+i\s*=\s*(\d+)\s*;\s*i\s*<\s*(\d+)\s*;\s*i\s*\+\+\s*\)\s*{([\s\S]+?)}\s+#pragma unroll_loop_end/g;function _h(i){return i.replace(Im,Pm)}function Pm(i,t,e,n){let s="";for(let r=parseInt(t);r<parseInt(e);r++)s+=n.replace(/\[\s*i\s*\]/g,"[ "+r+" ]").replace(/UNROLLED_LOOP_INDEX/g,r);return s}function xh(i){let t=`precision ${i.precision} float;
	precision ${i.precision} int;
	precision ${i.precision} sampler2D;
	precision ${i.precision} samplerCube;
	precision ${i.precision} sampler3D;
	precision ${i.precision} sampler2DArray;
	precision ${i.precision} sampler2DShadow;
	precision ${i.precision} samplerCubeShadow;
	precision ${i.precision} sampler2DArrayShadow;
	precision ${i.precision} isampler2D;
	precision ${i.precision} isampler3D;
	precision ${i.precision} isamplerCube;
	precision ${i.precision} isampler2DArray;
	precision ${i.precision} usampler2D;
	precision ${i.precision} usampler3D;
	precision ${i.precision} usamplerCube;
	precision ${i.precision} usampler2DArray;
	`;return i.precision==="highp"?t+=`
#define HIGH_PRECISION`:i.precision==="mediump"?t+=`
#define MEDIUM_PRECISION`:i.precision==="lowp"&&(t+=`
#define LOW_PRECISION`),t}var Lm={[Rs]:"SHADOWMAP_TYPE_PCF",[Qi]:"SHADOWMAP_TYPE_VSM"};function Dm(i){return Lm[i.shadowMapType]||"SHADOWMAP_TYPE_BASIC"}var Nm={[ri]:"ENVMAP_MODE_REFRACTION"};function Um(i){return i.envMap===!1?"ENVMAP_MODE_REFLECTION":Nm[i.envMapMode]||"ENVMAP_MODE_REFLECTION"}var Fm={[qo]:"ENVMAP_BLENDING_MULTIPLY",[Fc]:"ENVMAP_BLENDING_MIX",[Oc]:"ENVMAP_BLENDING_ADD"};function Om(i){return i.envMap===!1?"ENVMAP_BLENDING_NONE":Fm[i.combine]||"ENVMAP_BLENDING_NONE"}function Bm(i,t,e,n){let s=i.getContext(),r=e.defines,a=e.vertexShader,o=e.fragmentShader,l=Dm(e),c=e.envMapPMREM===!0?"ENVMAP_TYPE_PMREM":"ENVMAP_TYPE_CUBE",u=Um(e),m=Om(e),h=Am(e),g=Em(r),_=s.createProgram(),y,f,p=e.glslVersion?"#version "+e.glslVersion+`
`:"";e.isRawShaderMaterial?(y=["#define SHADER_TYPE "+e.shaderType,"#define SHADER_NAME "+e.shaderName,g].filter(zs).join(`
`),y.length>0&&(y+=`
`),f=["#define SHADER_TYPE "+e.shaderType,"#define SHADER_NAME "+e.shaderName,g].filter(zs).join(`
`),f.length>0&&(f+=`
`)):(y=[xh(e),"#define SHADER_TYPE "+e.shaderType,"#define SHADER_NAME "+e.shaderName,g,e.extensionClipCullDistance?"#define USE_CLIP_DISTANCE":"",e.batching?"#define USE_BATCHING":"",e.batchingColor?"#define USE_BATCHING_COLOR":"",e.instancing?"#define USE_INSTANCING":"",e.instancingColor?"#define USE_INSTANCING_COLOR":"",e.instancingMorph?"#define USE_INSTANCING_MORPH":"",e.useFog&&e.fog?"#define USE_FOG":"",e.useFog&&e.fogExp2?"#define FOG_EXP2":"",e.map?"#define USE_MAP":"",e.envMap?"#define USE_ENVMAP":"",e.envMap?"#define "+u:"",e.lightMap?"#define USE_LIGHTMAP":"",e.aoMap?"#define USE_AOMAP":"",e.bumpMap?"#define USE_BUMPMAP":"",e.normalMap?"#define USE_NORMALMAP":"",e.normalMapObjectSpace?"#define USE_NORMALMAP_OBJECTSPACE":"",e.normalMapTangentSpace?"#define USE_NORMALMAP_TANGENTSPACE":"",e.displacementMap?"#define USE_DISPLACEMENTMAP":"",e.emissiveMap?"#define USE_EMISSIVEMAP":"",e.anisotropy?"#define USE_ANISOTROPY":"",e.anisotropyMap?"#define USE_ANISOTROPYMAP":"",e.clearcoatMap?"#define USE_CLEARCOATMAP":"",e.clearcoatRoughnessMap?"#define USE_CLEARCOAT_ROUGHNESSMAP":"",e.clearcoatNormalMap?"#define USE_CLEARCOAT_NORMALMAP":"",e.diffuseRoughnessMap?"#define USE_DIFFUSE_ROUGHNESSMAP":"",e.iridescenceMap?"#define USE_IRIDESCENCEMAP":"",e.iridescenceThicknessMap?"#define USE_IRIDESCENCE_THICKNESSMAP":"",e.specularMap?"#define USE_SPECULARMAP":"",e.specularColorMap?"#define USE_SPECULAR_COLORMAP":"",e.specularIntensityMap?"#define USE_SPECULAR_INTENSITYMAP":"",e.roughnessMap?"#define USE_ROUGHNESSMAP":"",e.metalnessMap?"#define USE_METALNESSMAP":"",e.alphaMap?"#define USE_ALPHAMAP":"",e.alphaHash?"#define USE_ALPHAHASH":"",e.transmission?"#define USE_TRANSMISSION":"",e.transmissionMap?"#define USE_TRANSMISSIONMAP":"",e.thicknessMap?"#define USE_THICKNESSMAP":"",e.sheenColorMap?"#define USE_SHEEN_COLORMAP":"",e.sheenRoughnessMap?"#define USE_SHEEN_ROUGHNESSMAP":"",e.mapUv?"#define MAP_UV "+e.mapUv:"",e.alphaMapUv?"#define ALPHAMAP_UV "+e.alphaMapUv:"",e.lightMapUv?"#define LIGHTMAP_UV "+e.lightMapUv:"",e.aoMapUv?"#define AOMAP_UV "+e.aoMapUv:"",e.emissiveMapUv?"#define EMISSIVEMAP_UV "+e.emissiveMapUv:"",e.bumpMapUv?"#define BUMPMAP_UV "+e.bumpMapUv:"",e.normalMapUv?"#define NORMALMAP_UV "+e.normalMapUv:"",e.displacementMapUv?"#define DISPLACEMENTMAP_UV "+e.displacementMapUv:"",e.metalnessMapUv?"#define METALNESSMAP_UV "+e.metalnessMapUv:"",e.roughnessMapUv?"#define ROUGHNESSMAP_UV "+e.roughnessMapUv:"",e.anisotropyMapUv?"#define ANISOTROPYMAP_UV "+e.anisotropyMapUv:"",e.clearcoatMapUv?"#define CLEARCOATMAP_UV "+e.clearcoatMapUv:"",e.clearcoatNormalMapUv?"#define CLEARCOAT_NORMALMAP_UV "+e.clearcoatNormalMapUv:"",e.clearcoatRoughnessMapUv?"#define CLEARCOAT_ROUGHNESSMAP_UV "+e.clearcoatRoughnessMapUv:"",e.diffuseRoughnessMapUv?"#define DIFFUSE_ROUGHNESSMAP_UV "+e.diffuseRoughnessMapUv:"",e.iridescenceMapUv?"#define IRIDESCENCEMAP_UV "+e.iridescenceMapUv:"",e.iridescenceThicknessMapUv?"#define IRIDESCENCE_THICKNESSMAP_UV "+e.iridescenceThicknessMapUv:"",e.sheenColorMapUv?"#define SHEEN_COLORMAP_UV "+e.sheenColorMapUv:"",e.sheenRoughnessMapUv?"#define SHEEN_ROUGHNESSMAP_UV "+e.sheenRoughnessMapUv:"",e.specularMapUv?"#define SPECULARMAP_UV "+e.specularMapUv:"",e.specularColorMapUv?"#define SPECULAR_COLORMAP_UV "+e.specularColorMapUv:"",e.specularIntensityMapUv?"#define SPECULAR_INTENSITYMAP_UV "+e.specularIntensityMapUv:"",e.transmissionMapUv?"#define TRANSMISSIONMAP_UV "+e.transmissionMapUv:"",e.thicknessMapUv?"#define THICKNESSMAP_UV "+e.thicknessMapUv:"",e.vertexTangents&&e.flatShading===!1?"#define USE_TANGENT":"",e.vertexNormals?"#define HAS_NORMAL":"",e.vertexColors?"#define USE_COLOR":"",e.vertexAlphas?"#define USE_COLOR_ALPHA":"",e.vertexUv1s?"#define USE_UV1":"",e.vertexUv2s?"#define USE_UV2":"",e.vertexUv3s?"#define USE_UV3":"",e.pointsUvs?"#define USE_POINTS_UV":"",e.flatShading?"#define FLAT_SHADED":"",e.skinning?"#define USE_SKINNING":"",e.morphTargets?"#define USE_MORPHTARGETS":"",e.morphNormals&&e.flatShading===!1?"#define USE_MORPHNORMALS":"",e.morphColors?"#define USE_MORPHCOLORS":"",e.morphTargetsCount>0?"#define MORPHTARGETS_TEXTURE_STRIDE "+e.morphTextureStride:"",e.morphTargetsCount>0?"#define MORPHTARGETS_COUNT "+e.morphTargetsCount:"",e.doubleSided?"#define DOUBLE_SIDED":"",e.flipSided?"#define FLIP_SIDED":"",e.shadowMapEnabled?"#define USE_SHADOWMAP":"",e.shadowMapEnabled?"#define "+l:"",e.sizeAttenuation?"#define USE_SIZEATTENUATION":"",e.logarithmicDepthBuffer?"#define USE_LOGARITHMIC_DEPTH_BUFFER":"",e.reversedDepthBuffer?"#define USE_REVERSED_DEPTH_BUFFER":"","uniform mat4 modelMatrix;","uniform mat4 modelViewMatrix;","uniform mat4 projectionMatrix;","uniform mat4 viewMatrix;","uniform mat3 normalMatrix;","uniform vec3 cameraPosition;","uniform bool isOrthographic;","#ifdef USE_INSTANCING","	attribute mat4 instanceMatrix;","#endif","#ifdef USE_INSTANCING_COLOR","	attribute vec3 instanceColor;","#endif","#ifdef USE_INSTANCING_MORPH","	uniform sampler2D morphTexture;","#endif","attribute vec3 position;","attribute vec3 normal;","attribute vec2 uv;","#ifdef USE_UV1","	attribute vec2 uv1;","#endif","#ifdef USE_UV2","	attribute vec2 uv2;","#endif","#ifdef USE_UV3","	attribute vec2 uv3;","#endif","#ifdef USE_TANGENT","	attribute vec4 tangent;","#endif","#if defined( USE_COLOR_ALPHA )","	attribute vec4 color;","#elif defined( USE_COLOR )","	attribute vec3 color;","#endif","#ifdef USE_SKINNING","	attribute vec4 skinIndex;","	attribute vec4 skinWeight;","#endif",`
`].filter(zs).join(`
`),f=[xh(e),"#define SHADER_TYPE "+e.shaderType,"#define SHADER_NAME "+e.shaderName,g,e.useFog&&e.fog?"#define USE_FOG":"",e.useFog&&e.fogExp2?"#define FOG_EXP2":"",e.alphaToCoverage?"#define ALPHA_TO_COVERAGE":"",e.map?"#define USE_MAP":"",e.matcap?"#define USE_MATCAP":"",e.envMap?"#define USE_ENVMAP":"",e.envMap?"#define "+c:"",e.envMap?"#define "+u:"",e.envMap?"#define "+m:"",e.envMapPMREM?"#define ENVMAP_MAX_LOD "+e.envMapMaxLod+".0":"",e.envMapPMREM?"#define ENVMAP_SIZE "+e.envMapSize+".0":"",e.lightMap?"#define USE_LIGHTMAP":"",e.aoMap?"#define USE_AOMAP":"",e.bumpMap?"#define USE_BUMPMAP":"",e.normalMap?"#define USE_NORMALMAP":"",e.normalMapObjectSpace?"#define USE_NORMALMAP_OBJECTSPACE":"",e.normalMapTangentSpace?"#define USE_NORMALMAP_TANGENTSPACE":"",e.packedNormalMap?"#define USE_PACKED_NORMALMAP":"",e.emissiveMap?"#define USE_EMISSIVEMAP":"",e.anisotropy?"#define USE_ANISOTROPY":"",e.anisotropyMap?"#define USE_ANISOTROPYMAP":"",e.clearcoat?"#define USE_CLEARCOAT":"",e.clearcoatMap?"#define USE_CLEARCOATMAP":"",e.clearcoatRoughnessMap?"#define USE_CLEARCOAT_ROUGHNESSMAP":"",e.clearcoatNormalMap?"#define USE_CLEARCOAT_NORMALMAP":"",e.diffuseRoughness?"#define USE_DIFFUSE_ROUGHNESS":"",e.diffuseRoughnessMap?"#define USE_DIFFUSE_ROUGHNESSMAP":"",e.dispersion?"#define USE_DISPERSION":"",e.retroreflection?"#define USE_RETROREFLECTION":"",e.iridescence?"#define USE_IRIDESCENCE":"",e.iridescenceMap?"#define USE_IRIDESCENCEMAP":"",e.iridescenceThicknessMap?"#define USE_IRIDESCENCE_THICKNESSMAP":"",e.specularMap?"#define USE_SPECULARMAP":"",e.specularColorMap?"#define USE_SPECULAR_COLORMAP":"",e.specularIntensityMap?"#define USE_SPECULAR_INTENSITYMAP":"",e.roughnessMap?"#define USE_ROUGHNESSMAP":"",e.metalnessMap?"#define USE_METALNESSMAP":"",e.alphaMap?"#define USE_ALPHAMAP":"",e.alphaTest?"#define USE_ALPHATEST":"",e.alphaHash?"#define USE_ALPHAHASH":"",e.sheen?"#define USE_SHEEN":"",e.sheenColorMap?"#define USE_SHEEN_COLORMAP":"",e.sheenRoughnessMap?"#define USE_SHEEN_ROUGHNESSMAP":"",e.transmission?"#define USE_TRANSMISSION":"",e.transmissionMap?"#define USE_TRANSMISSIONMAP":"",e.thicknessMap?"#define USE_THICKNESSMAP":"",e.vertexTangents&&e.flatShading===!1?"#define USE_TANGENT":"",e.vertexColors||e.instancingColor?"#define USE_COLOR":"",e.vertexAlphas||e.batchingColor?"#define USE_COLOR_ALPHA":"",e.vertexUv1s?"#define USE_UV1":"",e.vertexUv2s?"#define USE_UV2":"",e.vertexUv3s?"#define USE_UV3":"",e.pointsUvs?"#define USE_POINTS_UV":"",e.gradientMap?"#define USE_GRADIENTMAP":"",e.flatShading?"#define FLAT_SHADED":"",e.doubleSided?"#define DOUBLE_SIDED":"",e.flipSided?"#define FLIP_SIDED":"",e.shadowMapEnabled?"#define USE_SHADOWMAP":"",e.shadowMapEnabled?"#define "+l:"",e.premultipliedAlpha?"#define PREMULTIPLIED_ALPHA":"",e.decodeVideoTexture?"#define DECODE_VIDEO_TEXTURE":"",e.decodeVideoTextureEmissive?"#define DECODE_VIDEO_TEXTURE_EMISSIVE":"",e.logarithmicDepthBuffer?"#define USE_LOGARITHMIC_DEPTH_BUFFER":"",e.reversedDepthBuffer?"#define USE_REVERSED_DEPTH_BUFFER":"","uniform mat4 viewMatrix;","uniform vec3 cameraPosition;","uniform bool isOrthographic;",e.toneMapping!==Cn?"#define TONE_MAPPING":"",e.toneMapping!==Cn?Gt.tonemapping_pars_fragment:"",e.toneMapping!==Cn?bm("toneMapping",e.toneMapping):"",e.dithering?"#define DITHERING":"",e.opaque?"#define OPAQUE":"",Gt.colorspace_pars_fragment,Mm("linearToOutputTexel",e.outputColorSpace),Tm(),e.useDepthPacking?"#define DEPTH_PACKING "+e.depthPacking:"",`
`].filter(zs).join(`
`)),a=Pl(a),a=mh(a,e),a=gh(a,e),o=Pl(o),o=mh(o,e),o=gh(o,e),a=_h(a),o=_h(o),e.isRawShaderMaterial!==!0&&(p=`#version 300 es
`,y=[h,"#define attribute in","#define varying out","#define texture2D texture"].join(`
`)+`
`+y,f=["#define varying in",e.glslVersion===fl?"":"layout(location = 0) out highp vec4 pc_fragColor;",e.glslVersion===fl?"":"#define gl_FragColor pc_fragColor","#define gl_FragDepthEXT gl_FragDepth","#define texture2D texture","#define textureCube texture","#define texture2DProj textureProj","#define texture2DLodEXT textureLod","#define texture2DProjLodEXT textureProjLod","#define textureCubeLodEXT textureLod","#define texture2DGradEXT textureGrad","#define texture2DProjGradEXT textureProjGrad","#define textureCubeGradEXT textureGrad"].join(`
`)+`
`+f);let T=p+y+a,C=p+f+o,A=dh(s,s.VERTEX_SHADER,T),w=dh(s,s.FRAGMENT_SHADER,C);s.attachShader(_,A),s.attachShader(_,w),e.index0AttributeName!==void 0?s.bindAttribLocation(_,0,e.index0AttributeName):e.hasPositionAttribute===!0&&s.bindAttribLocation(_,0,"position"),s.linkProgram(_);function b(R){if(i.debug.checkShaderErrors){let F=s.getProgramInfoLog(_)||"",G=s.getShaderInfoLog(A)||"",L=s.getShaderInfoLog(w)||"",k=F.trim(),X=G.trim(),tt=L.trim(),V=!0,et=!0;if(s.getProgramParameter(_,s.LINK_STATUS)===!1)if(V=!1,typeof i.debug.onShaderError=="function")i.debug.onShaderError(s,_,A,w);else{let Y=ph(s,A,"vertex"),it=ph(s,w,"fragment");Nt("WebGLProgram: Shader Error "+s.getError()+" - VALIDATE_STATUS "+s.getProgramParameter(_,s.VALIDATE_STATUS)+`

Material Name: `+R.name+`
Material Type: `+R.type+`

Program Info Log: `+k+`
`+Y+`
`+it)}else k!==""?Dt("WebGLProgram: Program Info Log:",k):(X===""||tt==="")&&(et=!1);et&&(R.diagnostics={runnable:V,programLog:k,vertexShader:{log:X,prefix:y},fragmentShader:{log:tt,prefix:f}})}s.deleteShader(A),s.deleteShader(w),d=new es(s,_),S=wm(s,_)}let d;this.getUniforms=function(){return d===void 0&&b(this),d};let S;this.getAttributes=function(){return S===void 0&&b(this),S};let N=e.rendererExtensionParallelShaderCompile===!1;return this.isReady=function(){return N===!1&&(N=s.getProgramParameter(_,_m)),N},this.destroy=function(){n.releaseStatesOfProgram(this),s.deleteProgram(_),this.program=void 0},this.type=e.shaderType,this.name=e.shaderName,this.id=xm++,this.cacheKey=t,this.usedTimes=1,this.program=_,this.vertexShader=A,this.fragmentShader=w,this}var zm=0,Ll=class{constructor(){this.shaderCache=new Map,this.materialCache=new Map}update(t,e,n){let s=this._getShaderCacheForMaterial(t);return s.has(e)===!1&&(s.add(e),e.usedTimes++),s.has(n)===!1&&(s.add(n),n.usedTimes++),this}remove(t){let e=this.materialCache.get(t);for(let n of e)n.usedTimes--,n.usedTimes===0&&this.shaderCache.delete(n.code);return this.materialCache.delete(t),this}getVertexShaderStage(t){return this._getShaderStage(t.vertexShader)}getFragmentShaderStage(t){return this._getShaderStage(t.fragmentShader)}dispose(){this.shaderCache.clear(),this.materialCache.clear()}_getShaderCacheForMaterial(t){let e=this.materialCache,n=e.get(t);return n===void 0&&(n=new Set,e.set(t,n)),n}_getShaderStage(t){let e=this.shaderCache,n=e.get(t);return n===void 0&&(n=new Dl(t),e.set(t,n)),n}},Dl=class{constructor(t){this.id=zm++,this.code=t,this.usedTimes=0}};function km(i){return i===ai||i===Us||i===Fs}function Vm(i,t,e,n,s,r){let a=new gs,o=new Ll,l=new Set,c=[],u=new Map,m=n.logarithmicDepthBuffer,h={MeshDepthMaterial:"depth",MeshDistanceMaterial:"distance",MeshNormalMaterial:"normal",MeshBasicMaterial:"basic",MeshLambertMaterial:"lambert",MeshPhongMaterial:"phong",MeshToonMaterial:"toon",MeshStandardMaterial:"physical",MeshPhysicalMaterial:"physical",MeshMatcapMaterial:"matcap",LineBasicMaterial:"basic",LineDashedMaterial:"dashed",PointsMaterial:"points",ShadowMaterial:"shadow",SpriteMaterial:"sprite"};function g(d){return l.add(d),d===0?"uv":`uv${d}`}function _(d,S,N,R,F,G){let L=R.fog,k=F.geometry,X=d.isMeshStandardMaterial||d.isMeshLambertMaterial||d.isMeshPhongMaterial?R.environment:null,tt=d.isMeshStandardMaterial||d.isMeshLambertMaterial&&!d.envMap||d.isMeshPhongMaterial&&!d.envMap,V=t.get(d.envMap||X,tt),et=h[d.type],Y=n.precision;d.precision!==null&&(Y=n.getMaxPrecision(d.precision),Y!==d.precision&&Dt("WebGLProgram.getParameters:",d.precision,"not supported, using",Y,"instead."));let it=k.morphAttributes.position||k.morphAttributes.normal||k.morphAttributes.color,_t=it!==void 0?it.length:0,gt=0;k.morphAttributes.position!==void 0&&(gt=1),k.morphAttributes.normal!==void 0&&(gt=2),k.morphAttributes.color!==void 0&&(gt=3);let zt,Q,mt,vt;if(et){let nt=Ln[et];zt=nt.vertexShader,Q=nt.fragmentShader}else{zt=d.vertexShader,Q=d.fragmentShader;let nt=o.getVertexShaderStage(d),Mt=o.getFragmentShaderStage(d);o.update(d,nt,Mt),mt=nt.id,vt=Mt.id}let wt=i.getRenderTarget(),H=i.state.buffers.depth.getReversed(),Lt=F.isInstancedMesh===!0,ie=F.isBatchedMesh===!0,Pt=!!d.map,Ot=!!d.matcap,se=!!V,Vt=se&&V.isPMREMTexture===!0,ye=!!d.aoMap,te=!!d.lightMap,Ee=!!d.bumpMap&&d.wireframe===!1,re=!!d.normalMap,ke=!!d.displacementMap,ee=!!d.emissiveMap,ne=!!d.metalnessMap,Ie=!!d.roughnessMap,Ve=d.anisotropy>0,P=d.clearcoat>0,De=d.diffuseRoughness>0,Qt=d.dispersion>0,oe=d.retroreflectivity>0,dt=d.iridescence>0,he=d.sheen>0,Rt=d.transmission>0,Ut=Ve&&!!d.anisotropyMap,M=P&&!!d.clearcoatMap,x=P&&!!d.clearcoatNormalMap,O=P&&!!d.clearcoatRoughnessMap,st=De&&!!d.diffuseRoughnessMap,j=dt&&!!d.iridescenceMap,lt=dt&&!!d.iridescenceThicknessMap,ht=he&&!!d.sheenColorMap,$=he&&!!d.sheenRoughnessMap,K=!!d.specularMap,ut=!!d.specularColorMap,bt=!!d.specularIntensityMap,E=Rt&&!!d.transmissionMap,Z=Rt&&!!d.thicknessMap,rt=!!d.gradientMap,ot=!!d.alphaMap,D=d.alphaTest>0,J=!!d.alphaHash,at=!!d.extensions,q=Cn;d.toneMapped&&(wt===null||wt.isXRRenderTarget===!0)&&(q=i.toneMapping);let St=Vt?V.isCompressedCubeTexture?V.image[0].mipmaps:V.mipmaps:null,ct={shaderID:et,shaderType:d.type,shaderName:d.name,vertexShader:zt,fragmentShader:Q,defines:d.defines,customVertexShaderID:mt,customFragmentShaderID:vt,isRawShaderMaterial:d.isRawShaderMaterial===!0,glslVersion:d.glslVersion,precision:Y,batching:ie,batchingColor:ie&&F._colorsTexture!==null,instancing:Lt,instancingColor:Lt&&F.instanceColor!==null,instancingMorph:Lt&&F.morphTexture!==null,outputColorSpace:wt===null?i.outputColorSpace:wt.isXRRenderTarget===!0?wt.texture.colorSpace:qt.workingColorSpace,alphaToCoverage:!!d.alphaToCoverage,map:Pt,matcap:Ot,envMap:se,envMapMode:se&&V.mapping,envMapPMREM:Vt,envMapMaxLod:Vt?St.length-1:null,envMapSize:Vt?St[0].width:null,aoMap:ye,lightMap:te,bumpMap:Ee,normalMap:re,displacementMap:ke,emissiveMap:ee,normalMapObjectSpace:re&&d.normalMapType===kc,normalMapTangentSpace:re&&d.normalMapType===cl,packedNormalMap:re&&d.normalMapType===cl&&km(d.normalMap.format),metalnessMap:ne,roughnessMap:Ie,anisotropy:Ve,anisotropyMap:Ut,clearcoat:P,clearcoatMap:M,clearcoatNormalMap:x,clearcoatRoughnessMap:O,diffuseRoughness:De,diffuseRoughnessMap:st,dispersion:Qt,retroreflection:oe,iridescence:dt,iridescenceMap:j,iridescenceThicknessMap:lt,sheen:he,sheenColorMap:ht,sheenRoughnessMap:$,specularMap:K,specularColorMap:ut,specularIntensityMap:bt,transmission:Rt,transmissionMap:E,thicknessMap:Z,gradientMap:rt,opaque:d.transparent===!1&&d.blending===ji&&d.alphaToCoverage===!1,alphaMap:ot,alphaTest:D,alphaHash:J,combine:d.combine,mapUv:Pt&&g(d.map.channel),aoMapUv:ye&&g(d.aoMap.channel),lightMapUv:te&&g(d.lightMap.channel),bumpMapUv:Ee&&g(d.bumpMap.channel),normalMapUv:re&&g(d.normalMap.channel),displacementMapUv:ke&&g(d.displacementMap.channel),emissiveMapUv:ee&&g(d.emissiveMap.channel),metalnessMapUv:ne&&g(d.metalnessMap.channel),roughnessMapUv:Ie&&g(d.roughnessMap.channel),anisotropyMapUv:Ut&&g(d.anisotropyMap.channel),clearcoatMapUv:M&&g(d.clearcoatMap.channel),clearcoatNormalMapUv:x&&g(d.clearcoatNormalMap.channel),clearcoatRoughnessMapUv:O&&g(d.clearcoatRoughnessMap.channel),diffuseRoughnessMapUv:st&&g(d.diffuseRoughnessMap.channel),iridescenceMapUv:j&&g(d.iridescenceMap.channel),iridescenceThicknessMapUv:lt&&g(d.iridescenceThicknessMap.channel),sheenColorMapUv:ht&&g(d.sheenColorMap.channel),sheenRoughnessMapUv:$&&g(d.sheenRoughnessMap.channel),specularMapUv:K&&g(d.specularMap.channel),specularColorMapUv:ut&&g(d.specularColorMap.channel),specularIntensityMapUv:bt&&g(d.specularIntensityMap.channel),transmissionMapUv:E&&g(d.transmissionMap.channel),thicknessMapUv:Z&&g(d.thicknessMap.channel),alphaMapUv:ot&&g(d.alphaMap.channel),vertexTangents:!!k.attributes.tangent&&(re||Ve),vertexNormals:!!k.attributes.normal,vertexColors:d.vertexColors,vertexAlphas:d.vertexColors===!0&&!!k.attributes.color&&k.attributes.color.itemSize===4,pointsUvs:F.isPoints===!0&&!!k.attributes.uv&&(Pt||ot),fog:!!L,useFog:d.fog===!0,fogExp2:!!L&&L.isFogExp2,flatShading:d.wireframe===!1&&(d.flatShading===!0||k.attributes.normal===void 0&&re===!1&&(d.isMeshLambertMaterial||d.isMeshPhongMaterial||d.isMeshStandardMaterial||d.isMeshPhysicalMaterial)),sizeAttenuation:d.sizeAttenuation===!0,logarithmicDepthBuffer:m,reversedDepthBuffer:H,skinning:F.isSkinnedMesh===!0,hasPositionAttribute:k.attributes.position!==void 0,morphTargets:k.morphAttributes.position!==void 0,morphNormals:k.morphAttributes.normal!==void 0,morphColors:k.morphAttributes.color!==void 0,morphTargetsCount:_t,morphTextureStride:gt,numSunLights:S.sun.length,numDirLights:S.directional.length,numPointLights:S.point.length,numSpotLights:S.spot.length,numSpotLightMaps:S.spotLightMap.length,numRectAreaLights:S.rectArea.length,numHemiLights:S.hemi.length,numSunLightShadows:S.sunShadowMap.length,numDirLightShadows:S.directionalShadowMap.length,numPointLightShadows:S.pointShadowMap.length,numSpotLightShadows:S.spotShadowMap.length,numSpotLightShadowsWithMaps:S.numSpotLightShadowsWithMaps,numLightProbeGrids:G.filter(nt=>nt.texture!==null).length,numClippingPlanes:r.numPlanes,numClipIntersection:r.numIntersection,dithering:d.dithering,shadowMapEnabled:i.shadowMap.enabled&&N.length>0,shadowMapType:i.shadowMap.type,toneMapping:q,decodeVideoTexture:Pt&&d.map.isVideoTexture===!0&&qt.getTransfer(d.map.colorSpace)===jt,decodeVideoTextureEmissive:ee&&d.emissiveMap.isVideoTexture===!0&&qt.getTransfer(d.emissiveMap.colorSpace)===jt,premultipliedAlpha:d.premultipliedAlpha,doubleSided:d.side===sn,flipSided:d.side===Ze,useDepthPacking:d.depthPacking>=0,depthPacking:d.depthPacking||0,index0AttributeName:d.index0AttributeName,extensionClipCullDistance:at&&d.extensions.clipCullDistance===!0&&e.has("WEBGL_clip_cull_distance"),extensionMultiDraw:(at&&d.extensions.multiDraw===!0||ie)&&e.has("WEBGL_multi_draw"),rendererExtensionParallelShaderCompile:e.has("KHR_parallel_shader_compile"),customProgramCacheKey:d.customProgramCacheKey()};return ct.vertexUv1s=l.has(1),ct.vertexUv2s=l.has(2),ct.vertexUv3s=l.has(3),l.clear(),ct}function y(d){let S=[];if(d.shaderID?S.push(d.shaderID):(S.push(d.customVertexShaderID),S.push(d.customFragmentShaderID)),d.defines!==void 0)for(let N in d.defines)S.push(N),S.push(d.defines[N]);return d.isRawShaderMaterial===!1&&(f(S,d),p(S,d)),S.push(d.customProgramCacheKey),S.join()}function f(d,S){d.push(S.precision),d.push(S.outputColorSpace),d.push(S.envMapMode),d.push(S.envMapPMREM),d.push(S.envMapMaxLod),d.push(S.envMapSize),d.push(S.mapUv),d.push(S.alphaMapUv),d.push(S.lightMapUv),d.push(S.aoMapUv),d.push(S.bumpMapUv),d.push(S.normalMapUv),d.push(S.displacementMapUv),d.push(S.emissiveMapUv),d.push(S.metalnessMapUv),d.push(S.roughnessMapUv),d.push(S.anisotropyMapUv),d.push(S.clearcoatMapUv),d.push(S.clearcoatNormalMapUv),d.push(S.clearcoatRoughnessMapUv),d.push(S.diffuseRoughnessMapUv),d.push(S.iridescenceMapUv),d.push(S.iridescenceThicknessMapUv),d.push(S.sheenColorMapUv),d.push(S.sheenRoughnessMapUv),d.push(S.specularMapUv),d.push(S.specularColorMapUv),d.push(S.specularIntensityMapUv),d.push(S.transmissionMapUv),d.push(S.thicknessMapUv),d.push(S.combine),d.push(S.fogExp2),d.push(S.sizeAttenuation),d.push(S.morphTargetsCount),d.push(S.numSunLights),d.push(S.numDirLights),d.push(S.numPointLights),d.push(S.numSpotLights),d.push(S.numSpotLightMaps),d.push(S.numHemiLights),d.push(S.numRectAreaLights),d.push(S.numSunLightShadows),d.push(S.numDirLightShadows),d.push(S.numPointLightShadows),d.push(S.numSpotLightShadows),d.push(S.numSpotLightShadowsWithMaps),d.push(S.numLightProbeGrids),d.push(S.shadowMapType),d.push(S.toneMapping),d.push(S.numClippingPlanes),d.push(S.numClipIntersection),d.push(S.depthPacking)}function p(d,S){a.disableAll(),S.instancing&&a.enable(0),S.instancingColor&&a.enable(1),S.instancingMorph&&a.enable(2),S.matcap&&a.enable(3),S.envMap&&a.enable(4),S.normalMapObjectSpace&&a.enable(5),S.normalMapTangentSpace&&a.enable(6),S.clearcoat&&a.enable(7),S.iridescence&&a.enable(8),S.alphaTest&&a.enable(9),S.vertexColors&&a.enable(10),S.vertexAlphas&&a.enable(11),S.vertexUv1s&&a.enable(12),S.vertexUv2s&&a.enable(13),S.vertexUv3s&&a.enable(14),S.vertexTangents&&a.enable(15),S.anisotropy&&a.enable(16),S.alphaHash&&a.enable(17),S.batching&&a.enable(18),S.dispersion&&a.enable(19),S.retroreflection&&a.enable(24),S.diffuseRoughness&&a.enable(25),S.batchingColor&&a.enable(20),S.gradientMap&&a.enable(21),S.packedNormalMap&&a.enable(22),S.vertexNormals&&a.enable(23),d.push(a.mask),a.disableAll(),S.fog&&a.enable(0),S.useFog&&a.enable(1),S.flatShading&&a.enable(2),S.logarithmicDepthBuffer&&a.enable(3),S.reversedDepthBuffer&&a.enable(4),S.skinning&&a.enable(5),S.morphTargets&&a.enable(6),S.morphNormals&&a.enable(7),S.morphColors&&a.enable(8),S.premultipliedAlpha&&a.enable(9),S.shadowMapEnabled&&a.enable(10),S.doubleSided&&a.enable(11),S.flipSided&&a.enable(12),S.useDepthPacking&&a.enable(13),S.dithering&&a.enable(14),S.transmission&&a.enable(15),S.sheen&&a.enable(16),S.opaque&&a.enable(17),S.pointsUvs&&a.enable(18),S.decodeVideoTexture&&a.enable(19),S.decodeVideoTextureEmissive&&a.enable(20),S.alphaToCoverage&&a.enable(21),S.numLightProbeGrids>0&&a.enable(22),S.hasPositionAttribute&&a.enable(23),d.push(a.mask)}function T(d){let S=h[d.type],N;if(S){let R=Ln[S];N=jc.clone(R.uniforms)}else N=d.uniforms;return N}function C(d,S){let N=u.get(S);return N!==void 0?++N.usedTimes:(N=new Bm(i,S,d,s),c.push(N),u.set(S,N)),N}function A(d){if(--d.usedTimes===0){let S=c.indexOf(d);c[S]=c[c.length-1],c.pop(),u.delete(d.cacheKey),d.destroy()}}function w(d){o.remove(d)}function b(){o.dispose()}return{getParameters:_,getProgramCacheKey:y,getUniforms:T,acquireProgram:C,releaseProgram:A,releaseShaderCache:w,programs:c,dispose:b}}function Gm(){let i=new WeakMap;function t(a){return i.has(a)}function e(a){let o=i.get(a);return o===void 0&&(o={},i.set(a,o)),o}function n(a){i.delete(a)}function s(a,o,l){i.get(a)[o]=l}function r(){i=new WeakMap}return{has:t,get:e,remove:n,update:s,dispose:r}}function Hm(i,t){return i.groupOrder!==t.groupOrder?i.groupOrder-t.groupOrder:i.renderOrder!==t.renderOrder?i.renderOrder-t.renderOrder:i.material.id!==t.material.id?i.material.id-t.material.id:i.materialVariant!==t.materialVariant?i.materialVariant-t.materialVariant:i.z!==t.z?i.z-t.z:i.id-t.id}function vh(i,t){return i.groupOrder!==t.groupOrder?i.groupOrder-t.groupOrder:i.renderOrder!==t.renderOrder?i.renderOrder-t.renderOrder:i.z!==t.z?t.z-i.z:i.id-t.id}function yh(){let i=[],t=0,e=[],n=[],s=[];function r(){t=0,e.length=0,n.length=0,s.length=0}function a(h){let g=0;return h.isInstancedMesh&&(g+=2),h.isSkinnedMesh&&(g+=1),g}function o(h,g,_,y,f,p){let T=i[t];return T===void 0?(T={id:h.id,object:h,geometry:g,material:_,materialVariant:a(h),groupOrder:y,renderOrder:h.renderOrder,z:f,group:p},i[t]=T):(T.id=h.id,T.object=h,T.geometry=g,T.material=_,T.materialVariant=a(h),T.groupOrder=y,T.renderOrder=h.renderOrder,T.z=f,T.group=p),t++,T}function l(h,g,_,y,f,p,T){T.reversedDepth===!0&&(f=-f);let C=o(h,g,_,y,f,p);_.transmission>0?n.push(C):_.transparent===!0?s.push(C):e.push(C)}function c(h,g,_,y,f,p){let T=o(h,g,_,y,f,p);_.transmission>0?n.unshift(T):_.transparent===!0?s.unshift(T):e.unshift(T)}function u(h,g){e.length>1&&e.sort(h||Hm),n.length>1&&n.sort(g||vh),s.length>1&&s.sort(g||vh)}function m(){for(let h=t,g=i.length;h<g;h++){let _=i[h];if(_.id===null)break;_.id=null,_.object=null,_.geometry=null,_.material=null,_.group=null}}return{opaque:e,transmissive:n,transparent:s,init:r,push:l,unshift:c,finish:m,sort:u}}function Wm(){let i=new WeakMap;function t(n,s){let r=i.get(n),a;return r===void 0?(a=new yh,i.set(n,[a])):s>=r.length?(a=new yh,r.push(a)):a=r[s],a}function e(){i=new WeakMap}return{get:t,dispose:e}}function Xm(){let i={};return{get:function(t){if(i[t.id]!==void 0)return i[t.id];let e;switch(t.type){case"SunLight":case"DirectionalLight":e={direction:new U,color:new Jt};break;case"SpotLight":e={position:new U,direction:new U,color:new Jt,distance:0,coneCos:0,penumbraCos:0,decay:0};break;case"PointLight":e={position:new U,color:new Jt,distance:0,decay:0};break;case"HemisphereLight":e={direction:new U,skyColor:new Jt,groundColor:new Jt};break;case"RectAreaLight":e={color:new Jt,position:new U,halfWidth:new U,halfHeight:new U};break}return i[t.id]=e,e}}}function qm(){let i={};return{get:function(t){if(i[t.id]!==void 0)return i[t.id];let e;switch(t.type){case"SunLight":case"DirectionalLight":e={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new Zt};break;case"SpotLight":e={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new Zt};break;case"PointLight":e={shadowIntensity:1,shadowBias:0,shadowNormalBias:0,shadowRadius:1,shadowMapSize:new Zt,shadowCameraNear:1,shadowCameraFar:1e3};break}return i[t.id]=e,e}}}var Ym=0;function Zm(i,t){return(t.castShadow?2:0)-(i.castShadow?2:0)+(t.map?1:0)-(i.map?1:0)}function Jm(i){let t=new Xm,e=qm(),n={version:0,hash:{sunLength:-1,directionalLength:-1,pointLength:-1,spotLength:-1,rectAreaLength:-1,hemiLength:-1,numSunShadows:-1,numDirectionalShadows:-1,numPointShadows:-1,numSpotShadows:-1,numSpotMaps:-1},ambient:[0,0,0],sun:[],sunShadow:[],sunShadowMap:[],sunShadowMatrix:[],sunShadowCascade:[],directional:[],directionalShadow:[],directionalShadowMap:[],directionalShadowMatrix:[],spot:[],spotLightMap:[],spotShadow:[],spotShadowMap:[],spotLightMatrix:[],rectArea:[],rectAreaLTC1:null,rectAreaLTC2:null,point:[],pointShadow:[],pointShadowMap:[],pointShadowMatrix:[],hemi:[],numSpotLightShadowsWithMaps:0},s=new U,r=new ce,a=new ce;function o(c){let u=0,m=0,h=0,g=0,_=0,y=0,f=0,p=0,T=0,C=0,A=0,w=0,b=0,d=0,S=0,N=0;c.sort(Zm);for(let F=0,G=c.length;F<G;F++){let L=c[F],k=L.color,X=L.intensity,tt=L.distance,V=null;if(L.shadow&&L.shadow.map&&(L.shadow.map.texture.format===ai?V=L.shadow.map.texture:V=L.shadow.map.depthTexture||L.shadow.map.texture),L.isAmbientLight)u+=k.r*X,m+=k.g*X,h+=k.b*X;else if(L.isSunLight){let et=t.get(L);if(et.color.copy(L.color).multiplyScalar(L.intensity),L.castShadow){let Y=L.shadow,it=e.get(L);it.shadowIntensity=Y.intensity,it.shadowBias=Y.bias,it.shadowNormalBias=Y.normalBias,it.shadowRadius=Y.radius,it.shadowMapSize.copy(Y.mapSize).multiply(Y.getFrameExtents()),n.sunShadow[_]=it,n.sunShadowMap[_]=V;let _t=Y.getViewportCount();for(let gt=0;gt<_t;gt++)n.sunShadowMatrix[y+gt]=Y.getMatrix(gt),n.sunShadowCascade[y+gt]=Y._cascadeData[gt];y+=_t,_++}n.sun[g]=et,g++}else if(L.isDirectionalLight){let et=t.get(L);if(et.color.copy(L.color).multiplyScalar(L.intensity),L.castShadow){let Y=L.shadow,it=e.get(L);it.shadowIntensity=Y.intensity,it.shadowBias=Y.bias,it.shadowNormalBias=Y.normalBias,it.shadowRadius=Y.radius,it.shadowMapSize=Y.mapSize,n.directionalShadow[f]=it,n.directionalShadowMap[f]=V,n.directionalShadowMatrix[f]=L.shadow.matrix,w++}n.directional[f]=et,f++}else if(L.isSpotLight){let et=t.get(L);et.position.setFromMatrixPosition(L.matrixWorld),et.color.copy(k).multiplyScalar(X),et.distance=tt,et.coneCos=Math.cos(L.angle),et.penumbraCos=Math.cos(L.angle*(1-L.penumbra)),et.decay=L.decay,n.spot[T]=et;let Y=L.shadow;if(L.map&&(n.spotLightMap[S]=L.map,S++,Y.updateMatrices(L),L.castShadow&&N++),n.spotLightMatrix[T]=Y.matrix,L.castShadow){let it=e.get(L);it.shadowIntensity=Y.intensity,it.shadowBias=Y.bias,it.shadowNormalBias=Y.normalBias,it.shadowRadius=Y.radius,it.shadowMapSize=Y.mapSize,n.spotShadow[T]=it,n.spotShadowMap[T]=V,d++}T++}else if(L.isRectAreaLight){let et=t.get(L);et.color.copy(k).multiplyScalar(X),et.halfWidth.set(L.width*.5,0,0),et.halfHeight.set(0,L.height*.5,0),n.rectArea[C]=et,C++}else if(L.isPointLight){let et=t.get(L);if(et.color.copy(L.color).multiplyScalar(L.intensity),et.distance=L.distance,et.decay=L.decay,L.castShadow){let Y=L.shadow,it=e.get(L);it.shadowIntensity=Y.intensity,it.shadowBias=Y.bias,it.shadowNormalBias=Y.normalBias,it.shadowRadius=Y.radius,it.shadowMapSize=Y.mapSize,it.shadowCameraNear=Y.camera.near,it.shadowCameraFar=Y.camera.far,n.pointShadow[p]=it,n.pointShadowMap[p]=V,n.pointShadowMatrix[p]=L.shadow.matrix,b++}n.point[p]=et,p++}else if(L.isHemisphereLight){let et=t.get(L);et.skyColor.copy(L.color).multiplyScalar(X),et.groundColor.copy(L.groundColor).multiplyScalar(X),n.hemi[A]=et,A++}}C>0&&(i.has("OES_texture_float_linear")===!0?(n.rectAreaLTC1=xt.LTC_FLOAT_1,n.rectAreaLTC2=xt.LTC_FLOAT_2):(n.rectAreaLTC1=xt.LTC_HALF_1,n.rectAreaLTC2=xt.LTC_HALF_2)),n.ambient[0]=u,n.ambient[1]=m,n.ambient[2]=h;let R=n.hash;(R.sunLength!==g||R.directionalLength!==f||R.pointLength!==p||R.spotLength!==T||R.rectAreaLength!==C||R.hemiLength!==A||R.numSunShadows!==_||R.numDirectionalShadows!==w||R.numPointShadows!==b||R.numSpotShadows!==d||R.numSpotMaps!==S)&&(n.sun.length=g,n.directional.length=f,n.spot.length=T,n.rectArea.length=C,n.point.length=p,n.hemi.length=A,n.sunShadow.length=_,n.sunShadowMap.length=_,n.sunShadowMatrix.length=y,n.sunShadowCascade.length=y,n.directionalShadow.length=w,n.directionalShadowMap.length=w,n.directionalShadowMatrix.length=w,n.pointShadow.length=b,n.pointShadowMap.length=b,n.pointShadowMatrix.length=b,n.spotShadow.length=d,n.spotShadowMap.length=d,n.spotLightMatrix.length=d+S-N,n.spotLightMap.length=S,n.numSpotLightShadowsWithMaps=N,R.sunLength=g,R.directionalLength=f,R.pointLength=p,R.spotLength=T,R.rectAreaLength=C,R.hemiLength=A,R.numSunShadows=_,R.numDirectionalShadows=w,R.numPointShadows=b,R.numSpotShadows=d,R.numSpotMaps=S,n.version=Ym++)}function l(c,u){let m=0,h=0,g=0,_=0,y=0,f=0,p=u.matrixWorldInverse;for(let T=0,C=c.length;T<C;T++){let A=c[T];if(A.isSunLight){let w=n.sun[m];w.direction.setFromMatrixPosition(A.matrixWorld),w.direction.transformDirection(p),m++}else if(A.isDirectionalLight){let w=n.directional[h];w.direction.setFromMatrixPosition(A.matrixWorld),s.setFromMatrixPosition(A.target.matrixWorld),w.direction.sub(s),w.direction.transformDirection(p),h++}else if(A.isSpotLight){let w=n.spot[_];w.position.setFromMatrixPosition(A.matrixWorld),w.position.applyMatrix4(p),w.direction.setFromMatrixPosition(A.matrixWorld),s.setFromMatrixPosition(A.target.matrixWorld),w.direction.sub(s),w.direction.transformDirection(p),_++}else if(A.isRectAreaLight){let w=n.rectArea[y];w.position.setFromMatrixPosition(A.matrixWorld),w.position.applyMatrix4(p),a.identity(),r.copy(A.matrixWorld),r.premultiply(p),a.extractRotation(r),w.halfWidth.set(A.width*.5,0,0),w.halfHeight.set(0,A.height*.5,0),w.halfWidth.applyMatrix4(a),w.halfHeight.applyMatrix4(a),y++}else if(A.isPointLight){let w=n.point[g];w.position.setFromMatrixPosition(A.matrixWorld),w.position.applyMatrix4(p),g++}else if(A.isHemisphereLight){let w=n.hemi[f];w.direction.setFromMatrixPosition(A.matrixWorld),w.direction.transformDirection(p),f++}}}return{setup:o,setupView:l,state:n}}function Mh(i){let t=new Jm(i),e=[],n=[],s=[];function r(m){u.camera=m,e.length=0,n.length=0,s.length=0}function a(m){m.isLightProbeGrid?s.push(m):e.push(m)}function o(m){n.push(m)}function l(){t.setup(e),s.sort((m,h)=>m.priority-h.priority||m.id-h.id)}function c(m){t.setupView(e,m)}let u={lightsArray:e,shadowsArray:n,lightProbeGridArray:s,camera:null,lights:t,transmissionRenderTarget:{},textureUnits:0};return{init:r,state:u,setupLights:l,setupLightsView:c,pushLight:a,pushShadow:o}}function $m(i){let t=new WeakMap;function e(s,r=0){let a=t.get(s),o;return a===void 0?(o=new Mh(i),t.set(s,[o])):r>=a.length?(o=new Mh(i),a.push(o)):o=a[r],o}function n(){t=new WeakMap}return{get:e,dispose:n}}var Km=`void main() {
	gl_Position = vec4( position, 1.0 );
}`,Qm=`uniform sampler2D shadow_pass;
uniform vec2 resolution;
uniform float radius;
void main() {
	const float samples = float( VSM_SAMPLES );
	float mean = 0.0;
	float squared_mean = 0.0;
	float uvStride = samples <= 1.0 ? 0.0 : 2.0 / ( samples - 1.0 );
	float uvStart = samples <= 1.0 ? 0.0 : - 1.0;
	for ( float i = 0.0; i < samples; i ++ ) {
		float uvOffset = uvStart + i * uvStride;
		#ifdef HORIZONTAL_PASS
			vec2 distribution = textureLod( shadow_pass, ( gl_FragCoord.xy + vec2( uvOffset, 0.0 ) * radius ) / resolution, 0.0 ).rg;
			mean += distribution.x;
			squared_mean += distribution.y * distribution.y + distribution.x * distribution.x;
		#else
			float depth = textureLod( shadow_pass, ( gl_FragCoord.xy + vec2( 0.0, uvOffset ) * radius ) / resolution, 0.0 ).r;
			mean += depth;
			squared_mean += depth * depth;
		#endif
	}
	mean = mean / samples;
	squared_mean = squared_mean / samples;
	float std_dev = sqrt( max( 0.0, squared_mean - mean * mean ) );
	gl_FragColor = vec4( mean, std_dev, 0.0, 1.0 );
}`,jm=[new U(1,0,0),new U(-1,0,0),new U(0,1,0),new U(0,-1,0),new U(0,0,1),new U(0,0,-1)],tg=[new U(0,-1,0),new U(0,-1,0),new U(0,0,1),new U(0,0,-1),new U(0,-1,0),new U(0,-1,0)],Sh=new ce,Bs=new U,El=new U;function eg(i,t,e){let n=new _i,s=new Zt,r=new Zt,a=new pe,o=new Kr,l=new Qr,c={},u=e.maxTextureSize,m={[si]:Ze,[Ze]:si,[sn]:sn},h=new en({defines:{VSM_SAMPLES:8},uniforms:{shadow_pass:{value:null},resolution:{value:new Zt},radius:{value:4}},vertexShader:Km,fragmentShader:Qm}),g=h.clone();g.defines.HORIZONTAL_PASS=1;let _=new Ye;_.setAttribute("position",new Pe(new Float32Array([-1,-1,.5,3,-1,.5,-1,3,.5]),3));let y=new tn(_,h),f=this;this.enabled=!1,this.autoUpdate=!0,this.needsUpdate=!1,this.type=Rs;let p=this.type;this.render=function(b,d,S){if(f.enabled===!1||f.autoUpdate===!1&&f.needsUpdate===!1||b.length===0)return;this.type===_c&&(Dt("WebGLShadowMap: PCFSoftShadowMap has been removed. Using PCFShadowMap instead."),this.type=Rs);let N=i.getRenderTarget(),R=i.getActiveCubeFace(),F=i.getActiveMipmapLevel(),G=i.state;G.setBlending(vi),G.buffers.depth.getReversed()===!0?G.buffers.color.setClear(0,0,0,0):G.buffers.color.setClear(1,1,1,1),G.buffers.depth.setTest(!0),G.setScissorTest(!1);let L=p!==this.type;L&&d.traverse(function(k){k.material&&(Array.isArray(k.material)?k.material.forEach(X=>X.needsUpdate=!0):k.material.needsUpdate=!0)});for(let k=0,X=b.length;k<X;k++){let tt=b[k],V=tt.shadow;if(V===void 0){Dt("WebGLShadowMap:",tt,"has no shadow.");continue}if(V.autoUpdate===!1&&V.needsUpdate===!1)continue;s.copy(V.mapSize);let et=V.getFrameExtents();s.multiply(et),r.copy(V.mapSize),(s.x>u||s.y>u)&&(s.x>u&&(r.x=Math.floor(u/et.x),s.x=r.x*et.x,V.mapSize.x=r.x),s.y>u&&(r.y=Math.floor(u/et.y),s.y=r.y*et.y,V.mapSize.y=r.y));let Y=i.state.buffers.depth.getReversed();if(V.camera._reversedDepth=Y,V.map===null||L===!0){if(V.map!==null&&(V.map.depthTexture!==null&&(V.map.depthTexture.dispose(),V.map.depthTexture=null),V.map.dispose()),this.type===Qi){if(tt.isPointLight){Dt("WebGLShadowMap: VSM shadow maps are not supported for PointLights. Use PCF or BasicShadowMap instead.");continue}V.map=new je(s.x,s.y,{format:ai,type:xn,minFilter:Xe,magFilter:Xe,generateMipmaps:!1}),V.map.texture.name=tt.name+".shadowMap",V.map.depthTexture=new Vn(s.x,s.y,hn),V.map.depthTexture.name=tt.name+".shadowMapDepth",V.map.depthTexture.format=wn,V.map.depthTexture.compareFunction=null,V.map.depthTexture.minFilter=ge,V.map.depthTexture.magFilter=ge}else tt.isPointLight?(V.map=new ks(s.x),V.map.depthTexture=new bs(s.x,_n)):(V.map=new je(s.x,s.y),V.map.depthTexture=new Vn(s.x,s.y,_n)),V.map.depthTexture.name=tt.name+".shadowMap",V.map.depthTexture.format=wn,this.type===Rs?(V.map.depthTexture.compareFunction=Y?ul:hl,V.map.depthTexture.minFilter=Xe,V.map.depthTexture.magFilter=Xe):(V.map.depthTexture.compareFunction=null,V.map.depthTexture.minFilter=ge,V.map.depthTexture.magFilter=ge);V.camera.updateProjectionMatrix()}V.map.isWebGLCubeRenderTarget!==!0&&(V.map.width!==s.x||V.map.height!==s.y)&&V.map.setSize(s.x,s.y);let it=V.map.isWebGLCubeRenderTarget?6:V.getViewportCount();tt.isPointLight!==!0&&V.updateMatrices(tt,S);let _t=(V.camera.layers.mask&4294967294)!==0?V.camera.layers:S.layers;for(let gt=0;gt<it;gt++){let zt=V.getCamera(gt);if(tt.isPointLight){let Q=V.camera,mt=V.matrix,vt=tt.distance||Q.far;vt!==Q.far&&(Q.far=vt,Q.updateProjectionMatrix()),Bs.setFromMatrixPosition(tt.matrixWorld),Q.position.copy(Bs),El.copy(Q.position),El.add(jm[gt]),Q.up.copy(tg[gt]),Q.lookAt(El),Q.updateMatrixWorld(),mt.makeTranslation(-Bs.x,-Bs.y,-Bs.z),Sh.multiplyMatrices(Q.projectionMatrix,Q.matrixWorldInverse),V._frustum.setFromProjectionMatrix(Sh,Q.coordinateSystem,Q.reversedDepth)}if(V.map.isWebGLCubeRenderTarget)i.setRenderTarget(V.map,gt),i.clear();else{gt===0&&(i.setRenderTarget(V.map),i.clear());let Q=V.getViewport(gt);a.set(r.x*Q.x,r.y*Q.y,r.x*Q.z,r.y*Q.w),G.viewport(a)}n=V.getFrustum(gt),A(d,S,zt,tt,_t,this.type)}V.isPointLightShadow!==!0&&this.type===Qi&&T(V,S),V.needsUpdate=!1}p=this.type,f.needsUpdate=!1,i.setRenderTarget(N,R,F)};function T(b,d){let S=t.update(y);h.defines.VSM_SAMPLES!==b.blurSamples&&(h.defines.VSM_SAMPLES=b.blurSamples,g.defines.VSM_SAMPLES=b.blurSamples,h.needsUpdate=!0,g.needsUpdate=!0),b.mapPass===null?b.mapPass=new je(s.x,s.y,{format:ai,type:xn}):(b.mapPass.width!==b.map.width||b.mapPass.height!==b.map.height)&&b.mapPass.setSize(b.map.width,b.map.height),h.uniforms.shadow_pass.value=b.map.depthTexture,h.uniforms.resolution.value.set(b.map.width,b.map.height),h.uniforms.radius.value=b.radius,i.setRenderTarget(b.mapPass),i.clear(),i.renderBufferDirect(d,null,S,h,y,null),g.uniforms.shadow_pass.value=b.mapPass.texture,g.uniforms.resolution.value.set(b.map.width,b.map.height),g.uniforms.radius.value=b.radius,i.setRenderTarget(b.map),i.clear(),i.renderBufferDirect(d,null,S,g,y,null)}function C(b,d,S,N){let R=null,F=S.isPointLight===!0?b.customDistanceMaterial:b.customDepthMaterial;if(F!==void 0)R=F;else if(R=S.isPointLight===!0?l:o,i.localClippingEnabled&&d.clipShadows===!0&&Array.isArray(d.clippingPlanes)&&d.clippingPlanes.length!==0||d.displacementMap&&d.displacementScale!==0||d.alphaMap&&d.alphaTest>0||d.map&&d.alphaTest>0||d.alphaToCoverage===!0){let G=R.uuid,L=d.uuid,k=c[G];k===void 0&&(k={},c[G]=k);let X=k[L];X===void 0&&(X=R.clone(),k[L]=X,d.addEventListener("dispose",w)),R=X}if(R.visible=d.visible,R.wireframe=d.wireframe,N===Qi?R.side=d.shadowSide!==null?d.shadowSide:d.side:R.side=d.shadowSide!==null?d.shadowSide:m[d.side],R.alphaMap=d.alphaMap,R.alphaTest=d.alphaToCoverage===!0?.5:d.alphaTest,R.map=d.map,R.clipShadows=d.clipShadows,R.clippingPlanes=d.clippingPlanes,R.clipIntersection=d.clipIntersection,R.displacementMap=d.displacementMap,R.displacementScale=d.displacementScale,R.displacementBias=d.displacementBias,R.wireframeLinewidth=d.wireframeLinewidth,R.linewidth=d.linewidth,S.isPointLight===!0&&R.isMeshDistanceMaterial===!0){let G=i.properties.get(R);G.light=S}return R}function A(b,d,S,N,R,F){if(b.visible===!1)return;if(b.layers.test(R)&&(b.isMesh||b.isLine||b.isPoints)&&(b.castShadow||b.receiveShadow&&F===Qi)&&(!b.frustumCulled||b.intersectsFrustum(n))){b.modelViewMatrix.multiplyMatrices(S.matrixWorldInverse,b.matrixWorld);let k=t.update(b),X=b.material;if(Array.isArray(X)){let tt=k.groups;for(let V=0,et=tt.length;V<et;V++){let Y=tt[V],it=X[Y.materialIndex];if(it&&it.visible){let _t=C(b,it,N,F);b.onBeforeShadow(i,b,d,S,k,_t,Y),i.renderBufferDirect(S,null,k,_t,b,Y),b.onAfterShadow(i,b,d,S,k,_t,Y)}}}else if(X.visible){let tt=C(b,X,N,F);b.onBeforeShadow(i,b,d,S,k,tt,null),i.renderBufferDirect(S,null,k,tt,b,null),b.onAfterShadow(i,b,d,S,k,tt,null)}}let L=b.children;for(let k=0,X=L.length;k<X;k++)A(L[k],d,S,N,R,F)}function w(b){b.target.removeEventListener("dispose",w);for(let S in c){let N=c[S],R=b.target.uuid;R in N&&(N[R].dispose(),delete N[R])}}}function ng(i,t){function e(){let E=!1,Z=new pe,rt=null,ot=new pe(0,0,0,0);return{setMask:function(D){rt!==D&&!E&&(i.colorMask(D,D,D,D),rt=D)},setLocked:function(D){E=D},setClear:function(D,J,at,q,St){St===!0&&(D*=q,J*=q,at*=q),Z.set(D,J,at,q),ot.equals(Z)===!1&&(i.clearColor(D,J,at,q),ot.copy(Z))},reset:function(){E=!1,rt=null,ot.set(-1,0,0,0)}}}function n(){let E=!1,Z=!1,rt=null,ot=null,D=null;return{setReversed:function(J){if(Z!==J){let at=t.get("EXT_clip_control");J?at.clipControlEXT(at.LOWER_LEFT_EXT,at.ZERO_TO_ONE_EXT):at.clipControlEXT(at.LOWER_LEFT_EXT,at.NEGATIVE_ONE_TO_ONE_EXT),Z=J;let q=D;D=null,this.setClear(q)}},getReversed:function(){return Z},setTest:function(J){J?H(i.DEPTH_TEST):Lt(i.DEPTH_TEST)},setMask:function(J){rt!==J&&!E&&(i.depthMask(J),rt=J)},setFunc:function(J){if(Z&&(J=Kc[J]),ot!==J){switch(J){case Ir:i.depthFunc(i.NEVER);break;case Pr:i.depthFunc(i.ALWAYS);break;case Lr:i.depthFunc(i.LESS);break;case Gi:i.depthFunc(i.LEQUAL);break;case Dr:i.depthFunc(i.EQUAL);break;case Nr:i.depthFunc(i.GEQUAL);break;case Ur:i.depthFunc(i.GREATER);break;case Fr:i.depthFunc(i.NOTEQUAL);break;default:i.depthFunc(i.LEQUAL)}ot=J}},setLocked:function(J){E=J},setClear:function(J){D!==J&&(D=J,Z&&(J=1-J),i.clearDepth(J))},reset:function(){E=!1,rt=null,ot=null,D=null,Z=!1}}}function s(){let E=!1,Z=null,rt=null,ot=null,D=null,J=null,at=null,q=null,St=null;return{setTest:function(ct){E||(ct?H(i.STENCIL_TEST):Lt(i.STENCIL_TEST))},setMask:function(ct){Z!==ct&&!E&&(i.stencilMask(ct),Z=ct)},setFunc:function(ct,nt,Mt){(rt!==ct||ot!==nt||D!==Mt)&&(i.stencilFunc(ct,nt,Mt),rt=ct,ot=nt,D=Mt)},setOp:function(ct,nt,Mt){(J!==ct||at!==nt||q!==Mt)&&(i.stencilOp(ct,nt,Mt),J=ct,at=nt,q=Mt)},setLocked:function(ct){E=ct},setClear:function(ct){St!==ct&&(i.clearStencil(ct),St=ct)},reset:function(){E=!1,Z=null,rt=null,ot=null,D=null,J=null,at=null,q=null,St=null}}}let r=new e,a=new n,o=new s,l={},c=new WeakMap,u={},m={},h={},g=new WeakMap,_=[],y=null,f=!1,p=null,T=null,C=null,A=null,w=null,b=null,d=null,S=new Jt(0,0,0),N=0,R=!1,F=null,G=null,L=null,k=null,X=null,tt=i.getParameter(i.MAX_COMBINED_TEXTURE_IMAGE_UNITS),V=!1,et=0,Y=i.getParameter(i.VERSION);Y.indexOf("WebGL")!==-1?(et=parseFloat(/^WebGL (\d)/.exec(Y)[1]),V=et>=1):Y.indexOf("OpenGL ES")!==-1&&(et=parseFloat(/^OpenGL ES (\d)/.exec(Y)[1]),V=et>=2);let it=null,_t={},gt=i.getParameter(i.SCISSOR_BOX),zt=i.getParameter(i.VIEWPORT),Q=new pe().fromArray(gt),mt=new pe().fromArray(zt);function vt(E,Z,rt,ot){let D=new Uint8Array(4),J=i.createTexture();i.bindTexture(E,J),i.texParameteri(E,i.TEXTURE_MIN_FILTER,i.NEAREST),i.texParameteri(E,i.TEXTURE_MAG_FILTER,i.NEAREST);for(let at=0;at<rt;at++)E===i.TEXTURE_3D||E===i.TEXTURE_2D_ARRAY?i.texImage3D(Z,0,i.RGBA,1,1,ot,0,i.RGBA,i.UNSIGNED_BYTE,D):i.texImage2D(Z+at,0,i.RGBA,1,1,0,i.RGBA,i.UNSIGNED_BYTE,D);return J}let wt={};wt[i.TEXTURE_2D]=vt(i.TEXTURE_2D,i.TEXTURE_2D,1),wt[i.TEXTURE_CUBE_MAP]=vt(i.TEXTURE_CUBE_MAP,i.TEXTURE_CUBE_MAP_POSITIVE_X,6),wt[i.TEXTURE_2D_ARRAY]=vt(i.TEXTURE_2D_ARRAY,i.TEXTURE_2D_ARRAY,1,1),wt[i.TEXTURE_3D]=vt(i.TEXTURE_3D,i.TEXTURE_3D,1,1),r.setClear(0,0,0,1),a.setClear(1),o.setClear(0),H(i.DEPTH_TEST),a.setFunc(Gi),re(!1),ke(ko),H(i.CULL_FACE),te(vi);function H(E){u[E]!==!0&&(i.enable(E),u[E]=!0)}function Lt(E){u[E]!==!1&&(i.disable(E),u[E]=!1)}function ie(E,Z){return E===i.FRAMEBUFFER?h[i.DRAW_FRAMEBUFFER]===Z&&h[i.READ_FRAMEBUFFER]===Z?!1:(i.bindFramebuffer(i.FRAMEBUFFER,Z),h[i.DRAW_FRAMEBUFFER]=Z,h[i.READ_FRAMEBUFFER]=Z,!0):h[E]===Z?!1:(i.bindFramebuffer(E,Z),h[E]=Z,!0)}function Pt(E){return E===i.FRAMEBUFFER&&(E=i.DRAW_FRAMEBUFFER),h[E]||null}function Ot(E,Z){let rt=_,ot=!1;if(E){rt=g.get(Z),rt===void 0&&(rt=[],g.set(Z,rt));let D=E.textures;if(rt.length!==D.length||rt[0]!==i.COLOR_ATTACHMENT0){for(let J=0,at=D.length;J<at;J++)rt[J]=i.COLOR_ATTACHMENT0+J;rt.length=D.length,ot=!0}}else rt[0]!==i.BACK&&(rt[0]=i.BACK,ot=!0);ot&&i.drawBuffers(rt)}function se(E){return y!==E?(i.useProgram(E),y=E,!0):!1}let Vt={[yi]:i.FUNC_ADD,[vc]:i.FUNC_SUBTRACT,[yc]:i.FUNC_REVERSE_SUBTRACT};Vt[Mc]=i.MIN,Vt[Sc]=i.MAX;let ye={[bc]:i.ZERO,[Tc]:i.ONE,[Ac]:i.SRC_COLOR,[Wo]:i.SRC_ALPHA,[Pc]:i.SRC_ALPHA_SATURATE,[Cc]:i.DST_COLOR,[wc]:i.DST_ALPHA,[Ec]:i.ONE_MINUS_SRC_COLOR,[Xo]:i.ONE_MINUS_SRC_ALPHA,[Ic]:i.ONE_MINUS_DST_COLOR,[Rc]:i.ONE_MINUS_DST_ALPHA,[Lc]:i.CONSTANT_COLOR,[Dc]:i.ONE_MINUS_CONSTANT_COLOR,[Nc]:i.CONSTANT_ALPHA,[Uc]:i.ONE_MINUS_CONSTANT_ALPHA};function te(E,Z,rt,ot,D,J,at,q,St,ct){if(E===vi){f===!0&&(Lt(i.BLEND),f=!1);return}if(f===!1&&(H(i.BLEND),f=!0),E!==xc){if(E!==p||ct!==R){if((T!==yi||w!==yi)&&(i.blendEquation(i.FUNC_ADD),T=yi,w=yi),ct)switch(E){case ji:i.blendFuncSeparate(i.ONE,i.ONE_MINUS_SRC_ALPHA,i.ONE,i.ONE_MINUS_SRC_ALPHA);break;case Vo:i.blendFunc(i.ONE,i.ONE);break;case Go:i.blendFuncSeparate(i.ZERO,i.ONE_MINUS_SRC_COLOR,i.ZERO,i.ONE);break;case Ho:i.blendFuncSeparate(i.DST_COLOR,i.ONE_MINUS_SRC_ALPHA,i.ZERO,i.ONE);break;default:Nt("WebGLState: Invalid blending: ",E);break}else switch(E){case ji:i.blendFuncSeparate(i.SRC_ALPHA,i.ONE_MINUS_SRC_ALPHA,i.ONE,i.ONE_MINUS_SRC_ALPHA);break;case Vo:i.blendFuncSeparate(i.SRC_ALPHA,i.ONE,i.ONE,i.ONE);break;case Go:Nt("WebGLState: SubtractiveBlending requires material.premultipliedAlpha = true");break;case Ho:Nt("WebGLState: MultiplyBlending requires material.premultipliedAlpha = true");break;default:Nt("WebGLState: Invalid blending: ",E);break}C=null,A=null,b=null,d=null,S.set(0,0,0),N=0,p=E,R=ct}return}D=D||Z,J=J||rt,at=at||ot,(Z!==T||D!==w)&&(i.blendEquationSeparate(Vt[Z],Vt[D]),T=Z,w=D),(rt!==C||ot!==A||J!==b||at!==d)&&(i.blendFuncSeparate(ye[rt],ye[ot],ye[J],ye[at]),C=rt,A=ot,b=J,d=at),(q.equals(S)===!1||St!==N)&&(i.blendColor(q.r,q.g,q.b,St),S.copy(q),N=St),p=E,R=!1}function Ee(E,Z){E.side===sn?Lt(i.CULL_FACE):H(i.CULL_FACE);let rt=E.side===Ze;Z&&(rt=!rt),re(rt),E.blending===ji&&E.transparent===!1?te(vi):te(E.blending,E.blendEquation,E.blendSrc,E.blendDst,E.blendEquationAlpha,E.blendSrcAlpha,E.blendDstAlpha,E.blendColor,E.blendAlpha,E.premultipliedAlpha),a.setFunc(E.depthFunc),a.setTest(E.depthTest),a.setMask(E.depthWrite),r.setMask(E.colorWrite);let ot=E.stencilWrite;o.setTest(ot),ot&&(o.setMask(E.stencilWriteMask),o.setFunc(E.stencilFunc,E.stencilRef,E.stencilFuncMask),o.setOp(E.stencilFail,E.stencilZFail,E.stencilZPass)),ne(E.polygonOffset,E.polygonOffsetFactor,E.polygonOffsetUnits),E.alphaToCoverage===!0?H(i.SAMPLE_ALPHA_TO_COVERAGE):Lt(i.SAMPLE_ALPHA_TO_COVERAGE)}function re(E){F!==E&&(E?i.frontFace(i.CW):i.frontFace(i.CCW),F=E)}function ke(E){E!==mc?(H(i.CULL_FACE),E!==G&&(E===ko?i.cullFace(i.BACK):E===gc?i.cullFace(i.FRONT):i.cullFace(i.FRONT_AND_BACK))):Lt(i.CULL_FACE),G=E}function ee(E){E!==L&&(V&&i.lineWidth(E),L=E)}function ne(E,Z,rt){E?(H(i.POLYGON_OFFSET_FILL),(k!==Z||X!==rt)&&(k=Z,X=rt,a.getReversed()&&(Z=-Z,rt=-rt),i.polygonOffset(Z,rt))):Lt(i.POLYGON_OFFSET_FILL)}function Ie(E){E?H(i.SCISSOR_TEST):Lt(i.SCISSOR_TEST)}function Ve(E){E===void 0&&(E=i.TEXTURE0+tt-1),it!==E&&(i.activeTexture(E),it=E)}function P(E,Z,rt){rt===void 0&&(it===null?rt=i.TEXTURE0+tt-1:rt=it);let ot=_t[rt];ot===void 0&&(ot={type:void 0,texture:void 0},_t[rt]=ot),(ot.type!==E||ot.texture!==Z)&&(it!==rt&&(i.activeTexture(rt),it=rt),i.bindTexture(E,Z||wt[E]),ot.type=E,ot.texture=Z)}function De(){let E=_t[it];E!==void 0&&E.type!==void 0&&(i.bindTexture(E.type,null),E.type=void 0,E.texture=void 0)}function Qt(){try{i.compressedTexImage2D(...arguments)}catch(E){Nt("WebGLState:",E)}}function oe(){try{i.compressedTexImage3D(...arguments)}catch(E){Nt("WebGLState:",E)}}function dt(){try{i.texSubImage2D(...arguments)}catch(E){Nt("WebGLState:",E)}}function he(){try{i.texSubImage3D(...arguments)}catch(E){Nt("WebGLState:",E)}}function Rt(){try{i.compressedTexSubImage2D(...arguments)}catch(E){Nt("WebGLState:",E)}}function Ut(){try{i.compressedTexSubImage3D(...arguments)}catch(E){Nt("WebGLState:",E)}}function M(){try{i.texStorage2D(...arguments)}catch(E){Nt("WebGLState:",E)}}function x(){try{i.texStorage3D(...arguments)}catch(E){Nt("WebGLState:",E)}}function O(){try{i.texImage2D(...arguments)}catch(E){Nt("WebGLState:",E)}}function st(){try{i.texImage3D(...arguments)}catch(E){Nt("WebGLState:",E)}}function j(E){return m[E]!==void 0?m[E]:i.getParameter(E)}function lt(E,Z){m[E]!==Z&&(i.pixelStorei(E,Z),m[E]=Z)}function ht(E){Q.equals(E)===!1&&(i.scissor(E.x,E.y,E.z,E.w),Q.copy(E))}function $(E){mt.equals(E)===!1&&(i.viewport(E.x,E.y,E.z,E.w),mt.copy(E))}function K(E,Z){let rt=c.get(Z);rt===void 0&&(rt=new WeakMap,c.set(Z,rt));let ot=rt.get(E);ot===void 0&&(ot=i.getUniformBlockIndex(Z,E.name),i.uniformBlockBinding(Z,ot,ot),rt.set(E,ot))}function ut(E,Z,rt){let D=c.get(Z).get(E);l[D]!==rt&&(i.bindBufferBase(i.UNIFORM_BUFFER,D,rt),l[D]=rt)}function bt(){i.disable(i.BLEND),i.disable(i.CULL_FACE),i.disable(i.DEPTH_TEST),i.disable(i.POLYGON_OFFSET_FILL),i.disable(i.SCISSOR_TEST),i.disable(i.STENCIL_TEST),i.disable(i.SAMPLE_ALPHA_TO_COVERAGE),i.blendEquation(i.FUNC_ADD),i.blendFunc(i.ONE,i.ZERO),i.blendFuncSeparate(i.ONE,i.ZERO,i.ONE,i.ZERO),i.blendColor(0,0,0,0),i.colorMask(!0,!0,!0,!0),i.clearColor(0,0,0,0),i.depthMask(!0),i.depthFunc(i.LESS),a.setReversed(!1),i.clearDepth(1),i.stencilMask(4294967295),i.stencilFunc(i.ALWAYS,0,4294967295),i.stencilOp(i.KEEP,i.KEEP,i.KEEP),i.clearStencil(0),i.cullFace(i.BACK),i.frontFace(i.CCW),i.polygonOffset(0,0),i.activeTexture(i.TEXTURE0),i.bindFramebuffer(i.FRAMEBUFFER,null),i.bindFramebuffer(i.DRAW_FRAMEBUFFER,null),i.bindFramebuffer(i.READ_FRAMEBUFFER,null),i.useProgram(null),i.lineWidth(1),i.scissor(0,0,i.canvas.width,i.canvas.height),i.viewport(0,0,i.canvas.width,i.canvas.height),i.pixelStorei(i.PACK_ALIGNMENT,4),i.pixelStorei(i.UNPACK_ALIGNMENT,4),i.pixelStorei(i.UNPACK_FLIP_Y_WEBGL,!1),i.pixelStorei(i.UNPACK_PREMULTIPLY_ALPHA_WEBGL,!1),i.pixelStorei(i.UNPACK_COLORSPACE_CONVERSION_WEBGL,i.BROWSER_DEFAULT_WEBGL),i.pixelStorei(i.PACK_ROW_LENGTH,0),i.pixelStorei(i.PACK_SKIP_PIXELS,0),i.pixelStorei(i.PACK_SKIP_ROWS,0),i.pixelStorei(i.UNPACK_ROW_LENGTH,0),i.pixelStorei(i.UNPACK_IMAGE_HEIGHT,0),i.pixelStorei(i.UNPACK_SKIP_PIXELS,0),i.pixelStorei(i.UNPACK_SKIP_ROWS,0),i.pixelStorei(i.UNPACK_SKIP_IMAGES,0),u={},m={},it=null,_t={},h={},l={},g=new WeakMap,_=[],y=null,f=!1,p=null,T=null,C=null,A=null,w=null,b=null,d=null,S=new Jt(0,0,0),N=0,R=!1,F=null,G=null,L=null,k=null,X=null,Q.set(0,0,i.canvas.width,i.canvas.height),mt.set(0,0,i.canvas.width,i.canvas.height),r.reset(),a.reset(),o.reset()}return{buffers:{color:r,depth:a,stencil:o},enable:H,disable:Lt,bindFramebuffer:ie,getBoundFramebuffer:Pt,drawBuffers:Ot,useProgram:se,setBlending:te,setMaterial:Ee,setFlipSided:re,setCullFace:ke,setLineWidth:ee,setPolygonOffset:ne,setScissorTest:Ie,activeTexture:Ve,bindTexture:P,unbindTexture:De,compressedTexImage2D:Qt,compressedTexImage3D:oe,texImage2D:O,texImage3D:st,pixelStorei:lt,getParameter:j,updateUBOMapping:K,uniformBlockBinding:ut,texStorage2D:M,texStorage3D:x,texSubImage2D:dt,texSubImage3D:he,compressedTexSubImage2D:Rt,compressedTexSubImage3D:Ut,scissor:ht,viewport:$,reset:bt}}function ig(i,t,e,n,s,r,a){let o=t.has("WEBGL_multisampled_render_to_texture")?t.get("WEBGL_multisampled_render_to_texture"):null,l=typeof navigator>"u"?!1:/OculusBrowser/g.test(navigator.userAgent),c=new Zt,u=new WeakMap,m=new Set,h,g=new WeakMap,_=new Set,y=new FinalizationRegistry(M=>_.delete(M)),f=!1;try{f=typeof OffscreenCanvas<"u"&&new OffscreenCanvas(1,1).getContext("2d")!==null}catch{}function p(M,x){return f?new OffscreenCanvas(M,x):ps("canvas")}function T(M,x,O){let st=1,j=Ut(M);if((j.width>O||j.height>O)&&(st=O/Math.max(j.width,j.height)),st<1)if(typeof HTMLImageElement<"u"&&M instanceof HTMLImageElement||typeof HTMLCanvasElement<"u"&&M instanceof HTMLCanvasElement||typeof ImageBitmap<"u"&&M instanceof ImageBitmap||typeof VideoFrame<"u"&&M instanceof VideoFrame){let lt=Math.floor(st*j.width),ht=Math.floor(st*j.height);h===void 0&&(h=p(lt,ht));let $=x?p(lt,ht):h;return $.width=lt,$.height=ht,$.getContext("2d").drawImage(M,0,0,lt,ht),Dt("WebGLRenderer: Texture has been resized from ("+j.width+"x"+j.height+") to ("+lt+"x"+ht+")."),$}else return"data"in M&&Dt("WebGLRenderer: Image in DataTexture is too big ("+j.width+"x"+j.height+")."),M;return M}function C(M){return M.type===hn&&(t.has("OES_texture_float_linear")===!1||t.has("EXT_color_buffer_float")===!1)?!1:M.generateMipmaps}function A(M){i.generateMipmap(M)}function w(M){return M.isWebGLCubeRenderTarget?i.TEXTURE_CUBE_MAP:M.isWebGL3DRenderTarget?i.TEXTURE_3D:M.isWebGLArrayRenderTarget||M.isCompressedArrayTexture?i.TEXTURE_2D_ARRAY:i.TEXTURE_2D}function b(M,x,O,st,j,lt=!1){if(M!==null){if(i[M]!==void 0)return i[M];Dt("WebGLRenderer: Attempt to use non-existing WebGL internal format '"+M+"'")}let ht;st&&(ht=t.get("EXT_texture_norm16"),ht||Dt("WebGLRenderer: Unable to use normalized textures without EXT_texture_norm16 extension"));let $=x;if(x===i.RED&&(O===i.FLOAT&&($=i.R32F),O===i.HALF_FLOAT&&($=i.R16F),O===i.UNSIGNED_BYTE&&($=i.R8),O===i.UNSIGNED_SHORT&&ht&&($=ht.R16_EXT),O===i.SHORT&&ht&&($=ht.R16_SNORM_EXT)),x===i.RED_INTEGER&&(O===i.UNSIGNED_BYTE&&($=i.R8UI),O===i.UNSIGNED_SHORT&&($=i.R16UI),O===i.UNSIGNED_INT&&($=i.R32UI),O===i.BYTE&&($=i.R8I),O===i.SHORT&&($=i.R16I),O===i.INT&&($=i.R32I)),x===i.RG&&(O===i.FLOAT&&($=i.RG32F),O===i.HALF_FLOAT&&($=i.RG16F),O===i.UNSIGNED_BYTE&&($=i.RG8),O===i.UNSIGNED_SHORT&&ht&&($=ht.RG16_EXT),O===i.SHORT&&ht&&($=ht.RG16_SNORM_EXT)),x===i.RG_INTEGER&&(O===i.UNSIGNED_BYTE&&($=i.RG8UI),O===i.UNSIGNED_SHORT&&($=i.RG16UI),O===i.UNSIGNED_INT&&($=i.RG32UI),O===i.BYTE&&($=i.RG8I),O===i.SHORT&&($=i.RG16I),O===i.INT&&($=i.RG32I)),x===i.RGB_INTEGER&&(O===i.UNSIGNED_BYTE&&($=i.RGB8UI),O===i.UNSIGNED_SHORT&&($=i.RGB16UI),O===i.UNSIGNED_INT&&($=i.RGB32UI),O===i.BYTE&&($=i.RGB8I),O===i.SHORT&&($=i.RGB16I),O===i.INT&&($=i.RGB32I)),x===i.RGBA_INTEGER&&(O===i.UNSIGNED_BYTE&&($=i.RGBA8UI),O===i.UNSIGNED_SHORT&&($=i.RGBA16UI),O===i.UNSIGNED_INT&&($=i.RGBA32UI),O===i.BYTE&&($=i.RGBA8I),O===i.SHORT&&($=i.RGBA16I),O===i.INT&&($=i.RGBA32I)),x===i.RGB&&(O===i.UNSIGNED_SHORT&&ht&&($=ht.RGB16_EXT),O===i.SHORT&&ht&&($=ht.RGB16_SNORM_EXT),O===i.UNSIGNED_INT_5_9_9_9_REV&&($=i.RGB9_E5),O===i.UNSIGNED_INT_10F_11F_11F_REV&&($=i.R11F_G11F_B10F)),x===i.RGBA){let K=lt?ds:qt.getTransfer(j);O===i.FLOAT&&($=i.RGBA32F),O===i.HALF_FLOAT&&($=i.RGBA16F),O===i.UNSIGNED_BYTE&&($=K===jt?i.SRGB8_ALPHA8:i.RGBA8),O===i.UNSIGNED_SHORT&&ht&&($=ht.RGBA16_EXT),O===i.SHORT&&ht&&($=ht.RGBA16_SNORM_EXT),O===i.UNSIGNED_SHORT_4_4_4_4&&($=i.RGBA4),O===i.UNSIGNED_SHORT_5_5_5_1&&($=i.RGB5_A1)}return($===i.R16F||$===i.R32F||$===i.RG16F||$===i.RG32F||$===i.RGBA16F||$===i.RGBA32F)&&t.get("EXT_color_buffer_float"),$}function d(M,x){let O;return M?x===null||x===_n||x===Si?O=i.DEPTH24_STENCIL8:x===hn?O=i.DEPTH32F_STENCIL8:x===ts&&(O=i.DEPTH24_STENCIL8,Dt("DepthTexture: 16 bit depth attachment is not supported with stencil. Using 24-bit attachment.")):x===null||x===_n||x===Si?O=i.DEPTH_COMPONENT24:x===hn?O=i.DEPTH_COMPONENT32F:x===ts&&(O=i.DEPTH_COMPONENT16),O}function S(M,x){return C(M)===!0||M.isFramebufferTexture&&M.minFilter!==ge&&M.minFilter!==Xe?Math.log2(Math.max(x.width,x.height))+1:M.mipmaps.length>0?M.mipmaps.length:M.isCompressedTexture&&Array.isArray(M.image)?x.mipmaps.length:1}function N(M){let x=new WeakRef(M);n.get(M).__ref=x,_.add(x),y.register(M,x,x)}function R(M){let x=n.get(M).__ref;x!==void 0&&(_.delete(x),y.unregister(x))}function F(M){L(M.target)}function G(M){k(M.target)}function L(M){M.removeEventListener("dispose",F),R(M),tt(M),M.isVideoTexture&&u.delete(M),M.isHTMLTexture&&m.delete(M)}function k(M){M.removeEventListener("dispose",G),R(M),et(M)}function X(){for(let M of _){let x=M.deref();x!==void 0&&(x.isRenderTarget===!0?k(x):L(x))}_.clear(),m.clear()}function tt(M){let x=n.get(M);if(x.__webglInit===void 0)return;let O=M.source,st=g.get(O);if(st){let j=st[x.__cacheKey];j.usedTimes--,j.usedTimes===0&&V(M),Object.keys(st).length===0&&g.delete(O)}n.remove(M)}function V(M){let x=n.get(M);i.deleteTexture(x.__webglTexture);let O=M.source,st=g.get(O);delete st[x.__cacheKey],a.memory.textures--}function et(M){let x=n.get(M);x.__depthDisposeCallback&&x.__depthDisposeCallback();let O=M.depthTexture;if(O&&O.renderTarget===M&&L(O),M.isWebGLCubeRenderTarget)for(let j=0;j<6;j++){if(Array.isArray(x.__webglFramebuffer[j]))for(let lt=0;lt<x.__webglFramebuffer[j].length;lt++)i.deleteFramebuffer(x.__webglFramebuffer[j][lt]);else i.deleteFramebuffer(x.__webglFramebuffer[j]);x.__webglDepthbuffer&&i.deleteRenderbuffer(x.__webglDepthbuffer[j])}else{if(Array.isArray(x.__webglFramebuffer))for(let j=0;j<x.__webglFramebuffer.length;j++)i.deleteFramebuffer(x.__webglFramebuffer[j]);else i.deleteFramebuffer(x.__webglFramebuffer);if(x.__webglDepthbuffer&&i.deleteRenderbuffer(x.__webglDepthbuffer),x.__webglMultisampledFramebuffer&&i.deleteFramebuffer(x.__webglMultisampledFramebuffer),x.__webglColorRenderbuffer)for(let j=0;j<x.__webglColorRenderbuffer.length;j++)x.__webglColorRenderbuffer[j]&&i.deleteRenderbuffer(x.__webglColorRenderbuffer[j]);x.__webglDepthRenderbuffer&&i.deleteRenderbuffer(x.__webglDepthRenderbuffer)}let st=M.textures;for(let j=0,lt=st.length;j<lt;j++){let ht=n.get(st[j]);ht.__webglTexture&&(i.deleteTexture(ht.__webglTexture),a.memory.textures--),n.remove(st[j])}n.remove(M)}let Y=0;function it(){Y=0}function _t(){return Y}function gt(M){Y=M}function zt(){let M=Y;return M>=s.maxTextures&&Dt("WebGLTextures: Trying to use "+(M+1)+" texture units while this GPU supports only "+s.maxTextures),Y+=1,M}function Q(M){let x=[];return x.push(M.wrapS),x.push(M.wrapT),x.push(M.wrapR||0),x.push(M.magFilter),x.push(M.minFilter),x.push(M.anisotropy),x.push(M.internalFormat),x.push(M.format),x.push(M.type),x.push(M.generateMipmaps),x.push(M.mipmapsAutoUpdate),x.push(M.premultiplyAlpha),x.push(M.flipY),x.push(M.unpackAlignment),x.push(M.colorSpace),x.join()}function mt(M,x){let O=n.get(M);if(M.isVideoTexture&&he(M),M.isRenderTargetTexture===!1&&M.isExternalTexture!==!0&&M.version>0&&O.__version!==M.version){let st=M.image;if(st===null)Dt("WebGLRenderer: Texture marked for update but no image data found.");else if(st.complete===!1)Dt("WebGLRenderer: Texture marked for update but image is incomplete");else{te(O,M,x);return}}else M.isExternalTexture&&(O.__webglTexture=M.sourceTexture?M.sourceTexture:null);e.bindTexture(i.TEXTURE_2D,O.__webglTexture,i.TEXTURE0+x)}function vt(M,x){let O=n.get(M);if(M.isRenderTargetTexture===!1&&M.version>0&&O.__version!==M.version){te(O,M,x);return}else M.isExternalTexture&&(O.__webglTexture=M.sourceTexture?M.sourceTexture:null);e.bindTexture(i.TEXTURE_2D_ARRAY,O.__webglTexture,i.TEXTURE0+x)}function wt(M,x){let O=n.get(M);if(M.isRenderTargetTexture===!1&&M.version>0&&O.__version!==M.version){te(O,M,x);return}e.bindTexture(i.TEXTURE_3D,O.__webglTexture,i.TEXTURE0+x)}function H(M,x){let O=n.get(M);if(M.version>0&&O.__version!==M.version){Ee(O,M,x);return}e.bindTexture(i.TEXTURE_CUBE_MAP,O.__webglTexture,i.TEXTURE0+x)}let Lt={[Or]:i.REPEAT,[An]:i.CLAMP_TO_EDGE,[Br]:i.MIRRORED_REPEAT},ie={[ge]:i.NEAREST,[da]:i.NEAREST_MIPMAP_NEAREST,[el]:i.NEAREST_MIPMAP_LINEAR,[Xe]:i.LINEAR,[Bc]:i.LINEAR_MIPMAP_NEAREST,[Mi]:i.LINEAR_MIPMAP_LINEAR},Pt={[Gc]:i.NEVER,[dl]:i.ALWAYS,[Hc]:i.LESS,[hl]:i.LEQUAL,[Wc]:i.EQUAL,[ul]:i.GEQUAL,[Xc]:i.GREATER,[qc]:i.NOTEQUAL};function Ot(M,x){let O=x.magFilter,st=x.minFilter;if(x.type===hn&&x.format!==wn&&x.format!==In&&t.has("OES_texture_float_linear")===!1&&((O!==ge||st!==ge&&st!==da)&&En("WebGLRenderer: Unable to use linear filtering with floating point textures. OES_texture_float_linear not supported on this device. Falling back to nearest filtering."),O=ge,st=st!==ge&&st!==Xe&&x.mipmaps.length>0?da:ge),i.texParameteri(M,i.TEXTURE_WRAP_S,Lt[x.wrapS]),i.texParameteri(M,i.TEXTURE_WRAP_T,Lt[x.wrapT]),(M===i.TEXTURE_3D||M===i.TEXTURE_2D_ARRAY)&&i.texParameteri(M,i.TEXTURE_WRAP_R,Lt[x.wrapR]),i.texParameteri(M,i.TEXTURE_MAG_FILTER,ie[O]),i.texParameteri(M,i.TEXTURE_MIN_FILTER,ie[st]),x.compareFunction&&(i.texParameteri(M,i.TEXTURE_COMPARE_MODE,i.COMPARE_REF_TO_TEXTURE),i.texParameteri(M,i.TEXTURE_COMPARE_FUNC,Pt[x.compareFunction])),t.has("EXT_texture_filter_anisotropic")===!0){if(x.magFilter===ge||x.minFilter!==el&&x.minFilter!==Mi||x.type===hn&&t.has("OES_texture_float_linear")===!1)return;if(x.anisotropy>1||n.get(x).__currentAnisotropy){let j=t.get("EXT_texture_filter_anisotropic");i.texParameterf(M,j.TEXTURE_MAX_ANISOTROPY_EXT,Math.min(x.anisotropy,s.getMaxAnisotropy())),n.get(x).__currentAnisotropy=x.anisotropy}}}function se(M,x){let O=!1;M.__webglInit===void 0&&(M.__webglInit=!0,x.addEventListener("dispose",F),N(x));let st=x.source,j=g.get(st);j===void 0&&(j={},g.set(st,j));let lt=Q(x);if(lt!==M.__cacheKey){j[lt]===void 0&&(j[lt]={texture:i.createTexture(),usedTimes:0},a.memory.textures++,O=!0),j[lt].usedTimes++;let ht=j[M.__cacheKey];ht!==void 0&&(j[M.__cacheKey].usedTimes--,ht.usedTimes===0&&V(x)),M.__cacheKey=lt,M.__webglTexture=j[lt].texture}return O}function Vt(M,x,O){return Math.floor(Math.floor(M/O)/x)}function ye(M,x,O,st){let lt=M.updateRanges;if(lt.length===0)e.texSubImage2D(i.TEXTURE_2D,0,0,0,x.width,x.height,O,st,x.data);else{lt.sort((bt,E)=>bt.start-E.start);let ht=0;for(let bt=1;bt<lt.length;bt++){let E=lt[ht],Z=lt[bt],rt=E.start+E.count,ot=Vt(Z.start,x.width,4),D=Vt(E.start,x.width,4);Z.start<=rt+1&&ot===D&&Vt(Z.start+Z.count-1,x.width,4)===ot?E.count=Math.max(E.count,Z.start+Z.count-E.start):(++ht,lt[ht]=Z)}lt.length=ht+1;let $=e.getParameter(i.UNPACK_ROW_LENGTH),K=e.getParameter(i.UNPACK_SKIP_PIXELS),ut=e.getParameter(i.UNPACK_SKIP_ROWS);e.pixelStorei(i.UNPACK_ROW_LENGTH,x.width);for(let bt=0,E=lt.length;bt<E;bt++){let Z=lt[bt],rt=Math.floor(Z.start/4),ot=Math.ceil(Z.count/4),D=rt%x.width,J=Math.floor(rt/x.width),at=ot,q=1;e.pixelStorei(i.UNPACK_SKIP_PIXELS,D),e.pixelStorei(i.UNPACK_SKIP_ROWS,J),e.texSubImage2D(i.TEXTURE_2D,0,D,J,at,q,O,st,x.data)}M.clearUpdateRanges(),e.pixelStorei(i.UNPACK_ROW_LENGTH,$),e.pixelStorei(i.UNPACK_SKIP_PIXELS,K),e.pixelStorei(i.UNPACK_SKIP_ROWS,ut)}}function te(M,x,O){let st=i.TEXTURE_2D;(x.isDataArrayTexture||x.isCompressedArrayTexture)&&(st=i.TEXTURE_2D_ARRAY),x.isData3DTexture&&(st=i.TEXTURE_3D);let j=se(M,x),lt=x.source;e.bindTexture(st,M.__webglTexture,i.TEXTURE0+O);let ht=n.get(lt);if(lt.version!==ht.__version||j===!0){if(e.activeTexture(i.TEXTURE0+O),(typeof ImageBitmap<"u"&&x.image instanceof ImageBitmap)===!1){let q=qt.getPrimaries(qt.workingColorSpace),St=x.colorSpace===Hn?null:qt.getPrimaries(x.colorSpace),ct=x.colorSpace===Hn||q===St?i.NONE:i.BROWSER_DEFAULT_WEBGL;e.pixelStorei(i.UNPACK_FLIP_Y_WEBGL,x.flipY),e.pixelStorei(i.UNPACK_PREMULTIPLY_ALPHA_WEBGL,x.premultiplyAlpha),e.pixelStorei(i.UNPACK_COLORSPACE_CONVERSION_WEBGL,ct)}e.pixelStorei(i.UNPACK_ALIGNMENT,x.unpackAlignment);let K=T(x.image,!1,s.maxTextureSize);K=Rt(x,K);let ut=r.convert(x.format,x.colorSpace),bt=r.convert(x.type),E=b(x.internalFormat,ut,bt,x.normalized,x.colorSpace,x.isVideoTexture);Ot(st,x);let Z,rt=x.mipmaps,ot=x.isVideoTexture!==!0,D=ht.__version===void 0||j===!0,J=lt.dataReady,at=S(x,K);if(x.isDepthTexture)E=d(x.format===In,x.type),D&&(ot?e.texStorage2D(i.TEXTURE_2D,1,E,K.width,K.height):e.texImage2D(i.TEXTURE_2D,0,E,K.width,K.height,0,ut,bt,null));else if(x.isDataTexture)if(rt.length>0){ot&&D&&e.texStorage2D(i.TEXTURE_2D,at,E,rt[0].width,rt[0].height);for(let q=0,St=rt.length;q<St;q++)Z=rt[q],ot?J&&e.texSubImage2D(i.TEXTURE_2D,q,0,0,Z.width,Z.height,ut,bt,Z.data):e.texImage2D(i.TEXTURE_2D,q,E,Z.width,Z.height,0,ut,bt,Z.data);x.generateMipmaps=!1}else ot?(D&&e.texStorage2D(i.TEXTURE_2D,at,E,K.width,K.height),J&&ye(x,K,ut,bt)):e.texImage2D(i.TEXTURE_2D,0,E,K.width,K.height,0,ut,bt,K.data);else if(x.isCompressedTexture)if(x.isCompressedArrayTexture){ot&&D&&e.texStorage3D(i.TEXTURE_2D_ARRAY,at,E,rt[0].width,rt[0].height,K.depth);for(let q=0,St=rt.length;q<St;q++)if(Z=rt[q],x.format!==vn)if(ut!==null)if(ot){if(J)if(x.layerUpdates.size>0){let ct=vl(Z.width,Z.height,x.format,x.type);for(let nt of x.layerUpdates){let Mt=Z.data.subarray(nt*ct/Z.data.BYTES_PER_ELEMENT,(nt+1)*ct/Z.data.BYTES_PER_ELEMENT);e.compressedTexSubImage3D(i.TEXTURE_2D_ARRAY,q,0,0,nt,Z.width,Z.height,1,ut,Mt)}}else e.compressedTexSubImage3D(i.TEXTURE_2D_ARRAY,q,0,0,0,Z.width,Z.height,K.depth,ut,Z.data)}else e.compressedTexImage3D(i.TEXTURE_2D_ARRAY,q,E,Z.width,Z.height,K.depth,0,Z.data,0,0);else Dt("WebGLRenderer: Attempt to load unsupported compressed texture format in .uploadTexture()");else ot?J&&e.texSubImage3D(i.TEXTURE_2D_ARRAY,q,0,0,0,Z.width,Z.height,K.depth,ut,bt,Z.data):e.texImage3D(i.TEXTURE_2D_ARRAY,q,E,Z.width,Z.height,K.depth,0,ut,bt,Z.data);x.layerUpdates.size>0&&x.clearLayerUpdates()}else{ot&&D&&e.texStorage2D(i.TEXTURE_2D,at,E,rt[0].width,rt[0].height);for(let q=0,St=rt.length;q<St;q++)Z=rt[q],x.format!==vn?ut!==null?ot?J&&e.compressedTexSubImage2D(i.TEXTURE_2D,q,0,0,Z.width,Z.height,ut,Z.data):e.compressedTexImage2D(i.TEXTURE_2D,q,E,Z.width,Z.height,0,Z.data):Dt("WebGLRenderer: Attempt to load unsupported compressed texture format in .uploadTexture()"):ot?J&&e.texSubImage2D(i.TEXTURE_2D,q,0,0,Z.width,Z.height,ut,bt,Z.data):e.texImage2D(i.TEXTURE_2D,q,E,Z.width,Z.height,0,ut,bt,Z.data)}else if(x.isDataArrayTexture)if(ot){if(D&&e.texStorage3D(i.TEXTURE_2D_ARRAY,at,E,K.width,K.height,K.depth),J)if(x.layerUpdates.size>0){let q=vl(K.width,K.height,x.format,x.type);for(let St of x.layerUpdates){let ct=K.data.subarray(St*q/K.data.BYTES_PER_ELEMENT,(St+1)*q/K.data.BYTES_PER_ELEMENT);e.texSubImage3D(i.TEXTURE_2D_ARRAY,0,0,0,St,K.width,K.height,1,ut,bt,ct)}x.clearLayerUpdates()}else e.texSubImage3D(i.TEXTURE_2D_ARRAY,0,0,0,0,K.width,K.height,K.depth,ut,bt,K.data)}else e.texImage3D(i.TEXTURE_2D_ARRAY,0,E,K.width,K.height,K.depth,0,ut,bt,K.data);else if(x.isData3DTexture)ot?(D&&e.texStorage3D(i.TEXTURE_3D,at,E,K.width,K.height,K.depth),J&&e.texSubImage3D(i.TEXTURE_3D,0,0,0,0,K.width,K.height,K.depth,ut,bt,K.data)):e.texImage3D(i.TEXTURE_3D,0,E,K.width,K.height,K.depth,0,ut,bt,K.data);else if(x.isFramebufferTexture){if(D)if(ot)e.texStorage2D(i.TEXTURE_2D,at,E,K.width,K.height);else{let q=K.width,St=K.height;for(let ct=0;ct<at;ct++)e.texImage2D(i.TEXTURE_2D,ct,E,q,St,0,ut,bt,null),q>>=1,St>>=1}}else if(x.isHTMLTexture){if(typeof i.texElementSubImage2D=="function"){let q=i.canvas;if(q.getAttribute("content")!=="drawable"&&q.setAttribute("content","drawable"),K.hasAttribute("drawable")||K.setAttribute("drawable",""),K.parentNode!==q){q.appendChild(K),m.add(x),q.onpaint=Mt=>{let It=Mt.changedElements;for(let kt of m)It.includes(kt.image)&&(kt.needsUpdate=!0)},q.requestPaint();return}let St;try{St=q.getElementImageDefaultSize(K)}catch(Mt){if(Mt.name!=="InvalidStateError")throw Mt;q.requestPaint();return}let ct=Math.ceil(St.width),nt=Math.ceil(St.height);if(ct===0||nt===0)return;(D||M.__width!==ct||M.__height!==nt)&&(e.texImage2D(i.TEXTURE_2D,0,i.RGBA8,ct,nt,0,i.RGBA,i.UNSIGNED_BYTE,null),M.__width=ct,M.__height=nt),i.texElementSubImage2D(i.TEXTURE_2D,0,0,0,K,{width:ct,height:nt}),i.texParameteri(i.TEXTURE_2D,i.TEXTURE_MIN_FILTER,i.LINEAR),i.texParameteri(i.TEXTURE_2D,i.TEXTURE_WRAP_S,i.CLAMP_TO_EDGE),i.texParameteri(i.TEXTURE_2D,i.TEXTURE_WRAP_T,i.CLAMP_TO_EDGE)}}else if(rt.length>0){if(ot&&D){let q=Ut(rt[0]);e.texStorage2D(i.TEXTURE_2D,at,E,q.width,q.height)}for(let q=0,St=rt.length;q<St;q++)Z=rt[q],ot?J&&e.texSubImage2D(i.TEXTURE_2D,q,0,0,ut,bt,Z):e.texImage2D(i.TEXTURE_2D,q,E,ut,bt,Z);x.generateMipmaps=!1}else if(ot){if(D){let q=Ut(K);e.texStorage2D(i.TEXTURE_2D,at,E,q.width,q.height)}J&&e.texSubImage2D(i.TEXTURE_2D,0,0,0,ut,bt,K)}else e.texImage2D(i.TEXTURE_2D,0,E,ut,bt,K);C(x)&&x.mipmapsAutoUpdate===!0&&A(st),ht.__version=lt.version,x.onUpdate&&x.onUpdate(x)}M.__version=x.version}function Ee(M,x,O){if(x.image.length!==6)return;let st=se(M,x),j=x.source;e.bindTexture(i.TEXTURE_CUBE_MAP,M.__webglTexture,i.TEXTURE0+O);let lt=n.get(j);if(j.version!==lt.__version||st===!0){e.activeTexture(i.TEXTURE0+O);let ht=qt.getPrimaries(qt.workingColorSpace),$=x.colorSpace===Hn?null:qt.getPrimaries(x.colorSpace),K=x.colorSpace===Hn||ht===$?i.NONE:i.BROWSER_DEFAULT_WEBGL;e.pixelStorei(i.UNPACK_FLIP_Y_WEBGL,x.flipY),e.pixelStorei(i.UNPACK_PREMULTIPLY_ALPHA_WEBGL,x.premultiplyAlpha),e.pixelStorei(i.UNPACK_ALIGNMENT,x.unpackAlignment),e.pixelStorei(i.UNPACK_COLORSPACE_CONVERSION_WEBGL,K);let ut=x.isCompressedTexture||x.image[0].isCompressedTexture,bt=x.image[0]&&x.image[0].isDataTexture,E=[];for(let nt=0;nt<6;nt++)!ut&&!bt?E[nt]=T(x.image[nt],!0,s.maxCubemapSize):E[nt]=bt?x.image[nt].image:x.image[nt],E[nt]=Rt(x,E[nt]);let Z=E[0],rt=r.convert(x.format,x.colorSpace),ot=r.convert(x.type),D=b(x.internalFormat,rt,ot,x.normalized,x.colorSpace),J=x.isVideoTexture!==!0,at=lt.__version===void 0||st===!0,q=j.dataReady,St=S(x,Z);Ot(i.TEXTURE_CUBE_MAP,x);let ct;if(x.isDepthTexture){if(D=d(x.format===In,x.type),at)if(J)e.texStorage2D(i.TEXTURE_CUBE_MAP,1,D,Z.width,Z.height);else for(let nt=0;nt<6;nt++)e.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,0,D,Z.width,Z.height,0,rt,ot,null)}else if(ut){J&&at&&e.texStorage2D(i.TEXTURE_CUBE_MAP,St,D,Z.width,Z.height);for(let nt=0;nt<6;nt++){ct=E[nt].mipmaps;for(let Mt=0;Mt<ct.length;Mt++){let It=ct[Mt];x.format!==vn?rt!==null?J?q&&e.compressedTexSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,Mt,0,0,It.width,It.height,rt,It.data):e.compressedTexImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,Mt,D,It.width,It.height,0,It.data):Dt("WebGLRenderer: Attempt to load unsupported compressed texture format in .setTextureCube()"):J?q&&e.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,Mt,0,0,It.width,It.height,rt,ot,It.data):e.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,Mt,D,It.width,It.height,0,rt,ot,It.data)}}}else{if(ct=x.mipmaps,J&&at){ct.length>0&&St++;let nt=Ut(E[0]);e.texStorage2D(i.TEXTURE_CUBE_MAP,St,D,nt.width,nt.height)}for(let nt=0;nt<6;nt++)if(bt){J?q&&e.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,0,0,0,E[nt].width,E[nt].height,rt,ot,E[nt].data):e.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,0,D,E[nt].width,E[nt].height,0,rt,ot,E[nt].data);for(let Mt=0;Mt<ct.length;Mt++){let kt=ct[Mt].image[nt].image;J?q&&e.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,Mt+1,0,0,kt.width,kt.height,rt,ot,kt.data):e.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,Mt+1,D,kt.width,kt.height,0,rt,ot,kt.data)}}else{J?q&&e.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,0,0,0,rt,ot,E[nt]):e.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,0,D,rt,ot,E[nt]);for(let Mt=0;Mt<ct.length;Mt++){let It=ct[Mt];J?q&&e.texSubImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,Mt+1,0,0,rt,ot,It.image[nt]):e.texImage2D(i.TEXTURE_CUBE_MAP_POSITIVE_X+nt,Mt+1,D,rt,ot,It.image[nt])}}}C(x)&&x.mipmapsAutoUpdate===!0&&A(i.TEXTURE_CUBE_MAP),lt.__version=j.version,x.onUpdate&&x.onUpdate(x)}M.__version=x.version}function re(M,x,O,st,j,lt){let ht=r.convert(O.format,O.colorSpace),$=r.convert(O.type),K=b(O.internalFormat,ht,$,O.normalized,O.colorSpace),ut=n.get(x),bt=n.get(O);if(bt.__renderTarget=x,!ut.__hasExternalTextures){let E=Math.max(1,x.width>>lt),Z=Math.max(1,x.height>>lt);j===i.TEXTURE_3D||j===i.TEXTURE_2D_ARRAY?e.texImage3D(j,lt,K,E,Z,x.depth,0,ht,$,null):e.texImage2D(j,lt,K,E,Z,0,ht,$,null)}e.bindFramebuffer(i.FRAMEBUFFER,M),dt(x)?o.framebufferTexture2DMultisampleEXT(i.FRAMEBUFFER,st,j,bt.__webglTexture,0,oe(x)):(j===i.TEXTURE_2D||j>=i.TEXTURE_CUBE_MAP_POSITIVE_X&&j<=i.TEXTURE_CUBE_MAP_NEGATIVE_Z)&&i.framebufferTexture2D(i.FRAMEBUFFER,st,j,bt.__webglTexture,lt),e.bindFramebuffer(i.FRAMEBUFFER,null)}function ke(M,x,O){if(i.bindRenderbuffer(i.RENDERBUFFER,M),x.depthBuffer){let st=x.depthTexture,j=st&&st.isDepthTexture?st.type:null,lt=d(x.stencilBuffer,j),ht=x.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT;dt(x)?o.renderbufferStorageMultisampleEXT(i.RENDERBUFFER,oe(x),lt,x.width,x.height):O?i.renderbufferStorageMultisample(i.RENDERBUFFER,oe(x),lt,x.width,x.height):i.renderbufferStorage(i.RENDERBUFFER,lt,x.width,x.height),i.framebufferRenderbuffer(i.FRAMEBUFFER,ht,i.RENDERBUFFER,M)}else{let st=x.textures;for(let j=0;j<st.length;j++){let lt=st[j],ht=r.convert(lt.format,lt.colorSpace),$=r.convert(lt.type),K=b(lt.internalFormat,ht,$,lt.normalized,lt.colorSpace);dt(x)?o.renderbufferStorageMultisampleEXT(i.RENDERBUFFER,oe(x),K,x.width,x.height):O?i.renderbufferStorageMultisample(i.RENDERBUFFER,oe(x),K,x.width,x.height):i.renderbufferStorage(i.RENDERBUFFER,K,x.width,x.height)}}i.bindRenderbuffer(i.RENDERBUFFER,null)}function ee(M,x,O){let st=x.isWebGLCubeRenderTarget===!0;if(e.bindFramebuffer(i.FRAMEBUFFER,M),!(x.depthTexture&&x.depthTexture.isDepthTexture))throw new Error("THREE.WebGLTextures: renderTarget.depthTexture must be an instance of THREE.DepthTexture.");let j=n.get(x.depthTexture);j.__renderTarget=x;let lt=st?x.depthTexture.image[0]:x.depthTexture.image;(!j.__webglTexture||lt.width!==x.width||lt.height!==x.height)&&(lt.width=x.width,lt.height=x.height,x.depthTexture.needsUpdate=!0),st?H(x.depthTexture,0):mt(x.depthTexture,0);let ht=j.__webglTexture,$=oe(x),K=st?i.TEXTURE_CUBE_MAP_POSITIVE_X+O:i.TEXTURE_2D,ut=x.depthTexture.format===In?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT;if(x.depthTexture.format===wn)dt(x)?o.framebufferTexture2DMultisampleEXT(i.FRAMEBUFFER,ut,K,ht,0,$):i.framebufferTexture2D(i.FRAMEBUFFER,ut,K,ht,0);else if(x.depthTexture.format===In)dt(x)?o.framebufferTexture2DMultisampleEXT(i.FRAMEBUFFER,ut,K,ht,0,$):i.framebufferTexture2D(i.FRAMEBUFFER,ut,K,ht,0);else throw new Error("THREE.WebGLTextures: Unknown depthTexture format.")}function ne(M){let x=n.get(M),O=M.isWebGLCubeRenderTarget===!0;if(x.__boundDepthTexture!==M.depthTexture){let st=M.depthTexture;if(x.__depthDisposeCallback&&x.__depthDisposeCallback(),st){let j=()=>{delete x.__boundDepthTexture,delete x.__depthDisposeCallback,st.removeEventListener("dispose",j)};st.addEventListener("dispose",j),x.__depthDisposeCallback=j}x.__boundDepthTexture=st}if(M.depthTexture&&!x.__autoAllocateDepthBuffer)if(O)for(let st=0;st<6;st++)ee(x.__webglFramebuffer[st],M,st);else M.texture.mipmaps.length>0?ee(x.__webglFramebuffer[0],M,0):ee(x.__webglFramebuffer,M,0);else if(O){x.__webglDepthbuffer=[];for(let st=0;st<6;st++)if(e.bindFramebuffer(i.FRAMEBUFFER,x.__webglFramebuffer[st]),x.__webglDepthbuffer[st]===void 0)x.__webglDepthbuffer[st]=i.createRenderbuffer(),ke(x.__webglDepthbuffer[st],M,!1);else{let j=M.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT,lt=x.__webglDepthbuffer[st];i.bindRenderbuffer(i.RENDERBUFFER,lt),i.framebufferRenderbuffer(i.FRAMEBUFFER,j,i.RENDERBUFFER,lt)}}else if(M.texture.mipmaps.length>0?e.bindFramebuffer(i.FRAMEBUFFER,x.__webglFramebuffer[0]):e.bindFramebuffer(i.FRAMEBUFFER,x.__webglFramebuffer),x.__webglDepthbuffer===void 0)x.__webglDepthbuffer=i.createRenderbuffer(),ke(x.__webglDepthbuffer,M,!1);else{let j=M.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT,lt=x.__webglDepthbuffer;i.bindRenderbuffer(i.RENDERBUFFER,lt),i.framebufferRenderbuffer(i.FRAMEBUFFER,j,i.RENDERBUFFER,lt)}e.bindFramebuffer(i.FRAMEBUFFER,null)}function Ie(M,x,O){let st=n.get(M);x!==void 0&&re(st.__webglFramebuffer,M,M.texture,i.COLOR_ATTACHMENT0,i.TEXTURE_2D,0),O!==void 0&&ne(M)}function Ve(M){let x=M.texture,O=n.get(M),st=n.get(x);M.addEventListener("dispose",G),N(M);let j=M.textures,lt=M.isWebGLCubeRenderTarget===!0,ht=j.length>1;if(ht||(st.__webglTexture===void 0&&(st.__webglTexture=i.createTexture()),st.__version=x.version,a.memory.textures++),lt){O.__webglFramebuffer=[];for(let $=0;$<6;$++)if(x.mipmaps.length>0){O.__webglFramebuffer[$]=[];for(let K=0;K<x.mipmaps.length;K++)O.__webglFramebuffer[$][K]=i.createFramebuffer()}else O.__webglFramebuffer[$]=i.createFramebuffer()}else{if(x.mipmaps.length>0){O.__webglFramebuffer=[];for(let $=0;$<x.mipmaps.length;$++)O.__webglFramebuffer[$]=i.createFramebuffer()}else O.__webglFramebuffer=i.createFramebuffer();if(ht)for(let $=0,K=j.length;$<K;$++){let ut=n.get(j[$]);ut.__webglTexture===void 0&&(ut.__webglTexture=i.createTexture(),a.memory.textures++)}if(M.samples>0&&dt(M)===!1){O.__webglMultisampledFramebuffer=i.createFramebuffer(),O.__webglColorRenderbuffer=[],e.bindFramebuffer(i.FRAMEBUFFER,O.__webglMultisampledFramebuffer);for(let $=0;$<j.length;$++){let K=j[$];O.__webglColorRenderbuffer[$]=i.createRenderbuffer(),i.bindRenderbuffer(i.RENDERBUFFER,O.__webglColorRenderbuffer[$]);let ut=r.convert(K.format,K.colorSpace),bt=r.convert(K.type),E=b(K.internalFormat,ut,bt,K.normalized,K.colorSpace,M.isXRRenderTarget===!0),Z=oe(M);i.renderbufferStorageMultisample(i.RENDERBUFFER,Z,E,M.width,M.height),i.framebufferRenderbuffer(i.FRAMEBUFFER,i.COLOR_ATTACHMENT0+$,i.RENDERBUFFER,O.__webglColorRenderbuffer[$])}i.bindRenderbuffer(i.RENDERBUFFER,null),M.depthBuffer&&(O.__webglDepthRenderbuffer=i.createRenderbuffer(),ke(O.__webglDepthRenderbuffer,M,!0)),e.bindFramebuffer(i.FRAMEBUFFER,null)}}if(lt){e.bindTexture(i.TEXTURE_CUBE_MAP,st.__webglTexture),Ot(i.TEXTURE_CUBE_MAP,x);for(let $=0;$<6;$++)if(x.mipmaps.length>0)for(let K=0;K<x.mipmaps.length;K++)re(O.__webglFramebuffer[$][K],M,x,i.COLOR_ATTACHMENT0,i.TEXTURE_CUBE_MAP_POSITIVE_X+$,K);else re(O.__webglFramebuffer[$],M,x,i.COLOR_ATTACHMENT0,i.TEXTURE_CUBE_MAP_POSITIVE_X+$,0);C(x)?A(i.TEXTURE_CUBE_MAP):x.mipmaps.length>0&&i.texParameteri(i.TEXTURE_CUBE_MAP,i.TEXTURE_MAX_LEVEL,x.mipmaps.length-1),e.unbindTexture()}else if(ht){for(let $=0,K=j.length;$<K;$++){let ut=j[$],bt=n.get(ut),E=i.TEXTURE_2D;(M.isWebGL3DRenderTarget||M.isWebGLArrayRenderTarget)&&(E=M.isWebGL3DRenderTarget?i.TEXTURE_3D:i.TEXTURE_2D_ARRAY),e.bindTexture(E,bt.__webglTexture),Ot(E,ut),re(O.__webglFramebuffer,M,ut,i.COLOR_ATTACHMENT0+$,E,0),C(ut)&&A(E)}e.unbindTexture()}else{let $=i.TEXTURE_2D;if((M.isWebGL3DRenderTarget||M.isWebGLArrayRenderTarget)&&($=M.isWebGL3DRenderTarget?i.TEXTURE_3D:i.TEXTURE_2D_ARRAY),e.bindTexture($,st.__webglTexture),Ot($,x),x.mipmaps.length>0)for(let K=0;K<x.mipmaps.length;K++)re(O.__webglFramebuffer[K],M,x,i.COLOR_ATTACHMENT0,$,K);else re(O.__webglFramebuffer,M,x,i.COLOR_ATTACHMENT0,$,0);C(x)?A($):x.mipmaps.length>0&&i.texParameteri($,i.TEXTURE_MAX_LEVEL,x.mipmaps.length-1),e.unbindTexture()}M.depthBuffer&&ne(M)}function P(M){let x=M.textures;for(let O=0,st=x.length;O<st;O++){let j=x[O];if(C(j)&&j.mipmapsAutoUpdate===!0){let lt=w(M),ht=n.get(j).__webglTexture;e.bindTexture(lt,ht),A(lt),e.unbindTexture()}}}let De=[];function Qt(M){if(M.samples>0){if(dt(M)===!1){let x=M.textures,O=M.width,st=M.height,j=i.COLOR_BUFFER_BIT,lt=M.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT,ht=n.get(M),$=x.length>1;if($)for(let ut=0;ut<x.length;ut++)e.bindFramebuffer(i.FRAMEBUFFER,ht.__webglMultisampledFramebuffer),i.framebufferRenderbuffer(i.FRAMEBUFFER,i.COLOR_ATTACHMENT0+ut,i.RENDERBUFFER,null),e.bindFramebuffer(i.FRAMEBUFFER,ht.__webglFramebuffer),i.framebufferTexture2D(i.DRAW_FRAMEBUFFER,i.COLOR_ATTACHMENT0+ut,i.TEXTURE_2D,null,0);e.bindFramebuffer(i.READ_FRAMEBUFFER,ht.__webglMultisampledFramebuffer),M.texture.mipmaps.length>0?e.bindFramebuffer(i.DRAW_FRAMEBUFFER,ht.__webglFramebuffer[0]):e.bindFramebuffer(i.DRAW_FRAMEBUFFER,ht.__webglFramebuffer);for(let ut=0;ut<x.length;ut++){if(M.resolveDepthBuffer&&(M.depthBuffer&&(j|=i.DEPTH_BUFFER_BIT),M.stencilBuffer&&M.resolveStencilBuffer&&(j|=i.STENCIL_BUFFER_BIT)),$){i.framebufferRenderbuffer(i.READ_FRAMEBUFFER,i.COLOR_ATTACHMENT0,i.RENDERBUFFER,ht.__webglColorRenderbuffer[ut]);let bt=n.get(x[ut]).__webglTexture;i.framebufferTexture2D(i.DRAW_FRAMEBUFFER,i.COLOR_ATTACHMENT0,i.TEXTURE_2D,bt,0)}i.blitFramebuffer(0,0,O,st,0,0,O,st,j,i.NEAREST),l===!0&&(De.length=0,De.push(i.COLOR_ATTACHMENT0+ut),M.depthBuffer&&M.storeMultisampledDepthBuffer===!1&&De.push(lt),i.invalidateFramebuffer(i.READ_FRAMEBUFFER,De))}if(e.bindFramebuffer(i.READ_FRAMEBUFFER,null),e.bindFramebuffer(i.DRAW_FRAMEBUFFER,null),$)for(let ut=0;ut<x.length;ut++){e.bindFramebuffer(i.FRAMEBUFFER,ht.__webglMultisampledFramebuffer),i.framebufferRenderbuffer(i.FRAMEBUFFER,i.COLOR_ATTACHMENT0+ut,i.RENDERBUFFER,ht.__webglColorRenderbuffer[ut]);let bt=n.get(x[ut]).__webglTexture;e.bindFramebuffer(i.FRAMEBUFFER,ht.__webglFramebuffer),i.framebufferTexture2D(i.DRAW_FRAMEBUFFER,i.COLOR_ATTACHMENT0+ut,i.TEXTURE_2D,bt,0)}e.bindFramebuffer(i.DRAW_FRAMEBUFFER,ht.__webglMultisampledFramebuffer)}else if(M.depthBuffer&&M.storeMultisampledDepthBuffer===!1&&l){let x=M.stencilBuffer?i.DEPTH_STENCIL_ATTACHMENT:i.DEPTH_ATTACHMENT;i.invalidateFramebuffer(i.DRAW_FRAMEBUFFER,[x])}}}function oe(M){return Math.min(s.maxSamples,M.samples)}function dt(M){let x=n.get(M);return M.samples>0&&t.has("WEBGL_multisampled_render_to_texture")===!0&&x.__useRenderToTexture!==!1}function he(M){let x=a.render.frame;u.get(M)!==x&&(u.set(M,x),M.update())}function Rt(M,x){let O=M.colorSpace,st=M.format,j=M.type;return M.isCompressedTexture===!0||M.isVideoTexture===!0||O!==us&&O!==Hn&&(qt.getTransfer(O)===jt?(st!==vn||j!==rn)&&Dt("WebGLTextures: sRGB encoded textures have to use RGBAFormat and UnsignedByteType."):Nt("WebGLTextures: Unsupported texture color space:",O)),x}function Ut(M){return typeof HTMLImageElement<"u"&&M instanceof HTMLImageElement?(c.width=M.naturalWidth||M.width,c.height=M.naturalHeight||M.height):typeof VideoFrame<"u"&&M instanceof VideoFrame?(c.width=M.displayWidth,c.height=M.displayHeight):(c.width=M.width,c.height=M.height),c}this.allocateTextureUnit=zt,this.resetTextureUnits=it,this.getTextureUnits=_t,this.setTextureUnits=gt,this.setTexture2D=mt,this.setTexture2DArray=vt,this.setTexture3D=wt,this.setTextureCube=H,this.rebindTextures=Ie,this.setupRenderTarget=Ve,this.updateRenderTargetMipmap=P,this.updateMultisampleRenderTarget=Qt,this.setupDepthRenderbuffer=ne,this.setupFrameBufferTexture=re,this.useMultisampledRTT=dt,this.dispose=X}function sg(i,t){function e(n,s=Hn){let r,a=qt.getTransfer(s);if(n===rn)return i.UNSIGNED_BYTE;if(n===pa)return i.UNSIGNED_SHORT_4_4_4_4;if(n===ma)return i.UNSIGNED_SHORT_5_5_5_1;if(n===sl)return i.UNSIGNED_INT_5_9_9_9_REV;if(n===rl)return i.UNSIGNED_INT_10F_11F_11F_REV;if(n===nl)return i.BYTE;if(n===il)return i.SHORT;if(n===ts)return i.UNSIGNED_SHORT;if(n===fa)return i.INT;if(n===_n)return i.UNSIGNED_INT;if(n===hn)return i.FLOAT;if(n===xn)return i.HALF_FLOAT;if(n===al)return i.ALPHA;if(n===ol)return i.RGB;if(n===vn)return i.RGBA;if(n===wn)return i.DEPTH_COMPONENT;if(n===In)return i.DEPTH_STENCIL;if(n===ll)return i.RED;if(n===ga)return i.RED_INTEGER;if(n===ai)return i.RG;if(n===_a)return i.RG_INTEGER;if(n===xa)return i.RGBA_INTEGER;if(n===Ps||n===Ls||n===Ds||n===Ns)if(a===jt)if(r=t.get("WEBGL_compressed_texture_s3tc_srgb"),r!==null){if(n===Ps)return r.COMPRESSED_SRGB_S3TC_DXT1_EXT;if(n===Ls)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT;if(n===Ds)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT;if(n===Ns)return r.COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT}else return null;else if(r=t.get("WEBGL_compressed_texture_s3tc"),r!==null){if(n===Ps)return r.COMPRESSED_RGB_S3TC_DXT1_EXT;if(n===Ls)return r.COMPRESSED_RGBA_S3TC_DXT1_EXT;if(n===Ds)return r.COMPRESSED_RGBA_S3TC_DXT3_EXT;if(n===Ns)return r.COMPRESSED_RGBA_S3TC_DXT5_EXT}else return null;if(n===va||n===ya||n===Ma||n===Sa)if(r=t.get("WEBGL_compressed_texture_pvrtc"),r!==null){if(n===va)return r.COMPRESSED_RGB_PVRTC_4BPPV1_IMG;if(n===ya)return r.COMPRESSED_RGB_PVRTC_2BPPV1_IMG;if(n===Ma)return r.COMPRESSED_RGBA_PVRTC_4BPPV1_IMG;if(n===Sa)return r.COMPRESSED_RGBA_PVRTC_2BPPV1_IMG}else return null;if(n===ba||n===Ta||n===Aa||n===Ea||n===wa||n===Us||n===Ra)if(r=t.get("WEBGL_compressed_texture_etc"),r!==null){if(n===ba||n===Ta)return a===jt?r.COMPRESSED_SRGB8_ETC2:r.COMPRESSED_RGB8_ETC2;if(n===Aa)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ETC2_EAC:r.COMPRESSED_RGBA8_ETC2_EAC;if(n===Ea)return r.COMPRESSED_R11_EAC;if(n===wa)return r.COMPRESSED_SIGNED_R11_EAC;if(n===Us)return r.COMPRESSED_RG11_EAC;if(n===Ra)return r.COMPRESSED_SIGNED_RG11_EAC}else return null;if(n===Ca||n===Ia||n===Pa||n===La||n===Da||n===Na||n===Ua||n===Fa||n===Oa||n===Ba||n===za||n===ka||n===Va||n===Ga)if(r=t.get("WEBGL_compressed_texture_astc"),r!==null){if(n===Ca)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR:r.COMPRESSED_RGBA_ASTC_4x4_KHR;if(n===Ia)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_5x4_KHR:r.COMPRESSED_RGBA_ASTC_5x4_KHR;if(n===Pa)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_5x5_KHR:r.COMPRESSED_RGBA_ASTC_5x5_KHR;if(n===La)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_6x5_KHR:r.COMPRESSED_RGBA_ASTC_6x5_KHR;if(n===Da)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR:r.COMPRESSED_RGBA_ASTC_6x6_KHR;if(n===Na)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x5_KHR:r.COMPRESSED_RGBA_ASTC_8x5_KHR;if(n===Ua)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x6_KHR:r.COMPRESSED_RGBA_ASTC_8x6_KHR;if(n===Fa)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR:r.COMPRESSED_RGBA_ASTC_8x8_KHR;if(n===Oa)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x5_KHR:r.COMPRESSED_RGBA_ASTC_10x5_KHR;if(n===Ba)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x6_KHR:r.COMPRESSED_RGBA_ASTC_10x6_KHR;if(n===za)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x8_KHR:r.COMPRESSED_RGBA_ASTC_10x8_KHR;if(n===ka)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR:r.COMPRESSED_RGBA_ASTC_10x10_KHR;if(n===Va)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_12x10_KHR:r.COMPRESSED_RGBA_ASTC_12x10_KHR;if(n===Ga)return a===jt?r.COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR:r.COMPRESSED_RGBA_ASTC_12x12_KHR}else return null;if(n===Ha||n===Wa||n===Xa)if(r=t.get("EXT_texture_compression_bptc"),r!==null){if(n===Ha)return a===jt?r.COMPRESSED_SRGB_ALPHA_BPTC_UNORM_EXT:r.COMPRESSED_RGBA_BPTC_UNORM_EXT;if(n===Wa)return r.COMPRESSED_RGB_BPTC_SIGNED_FLOAT_EXT;if(n===Xa)return r.COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT}else return null;if(n===qa||n===Ya||n===Fs||n===Za)if(r=t.get("EXT_texture_compression_rgtc"),r!==null){if(n===qa)return r.COMPRESSED_RED_RGTC1_EXT;if(n===Ya)return r.COMPRESSED_SIGNED_RED_RGTC1_EXT;if(n===Fs)return r.COMPRESSED_RED_GREEN_RGTC2_EXT;if(n===Za)return r.COMPRESSED_SIGNED_RED_GREEN_RGTC2_EXT}else return null;return n===Si?i.UNSIGNED_INT_24_8:i[n]!==void 0?i[n]:null}return{convert:e}}var rg=`
void main() {

	gl_Position = vec4( position, 1.0 );

}`,ag=`
uniform sampler2DArray depthColor;
uniform float depthWidth;
uniform float depthHeight;

void main() {

	vec2 coord = vec2( gl_FragCoord.x / depthWidth, gl_FragCoord.y / depthHeight );

	if ( coord.x >= 1.0 ) {

		gl_FragDepth = texture( depthColor, vec3( coord.x - 1.0, coord.y, 1 ) ).r;

	} else {

		gl_FragDepth = texture( depthColor, vec3( coord.x, coord.y, 0 ) ).r;

	}

}`,Nl=class{constructor(){this.texture=null,this.mesh=null,this.depthNear=0,this.depthFar=0}init(t,e){if(this.texture===null){let n=new Ts(t.texture);(t.depthNear!==e.depthNear||t.depthFar!==e.depthFar)&&(this.depthNear=t.depthNear,this.depthFar=t.depthFar),this.texture=n}}getMesh(t){if(this.texture!==null&&this.mesh===null){let e=t.cameras[0].viewport,n=new en({vertexShader:rg,fragmentShader:ag,uniforms:{depthColor:{value:this.texture},depthWidth:{value:e.z},depthHeight:{value:e.w}}});this.mesh=new tn(new xi(20,20),n)}return this.mesh}reset(){this.texture=null,this.mesh=null}getDepthTexture(){return this.texture}},Ul=class extends Rn{constructor(t,e){super();let n=this,s=null,r=1,a=null,o="local-floor",l=1,c=null,u=null,m=null,h=null,g=null,_=null,y=typeof XRWebGLBinding<"u",f=new Nl,p={},T=e.getContextAttributes(),C=null,A=null,w=[],b=[],d=new Zt,S=null,N=null,R=new He;R.viewport=new pe;let F=new He;F.viewport=new pe;let G=[R,F],L=new ha,k=null,X=null;this.cameraAutoUpdate=!0,this.enabled=!1,this.isPresenting=!1,this.getController=function(Q){let mt=w[Q];return mt===void 0&&(mt=new Xi,w[Q]=mt),mt.getTargetRaySpace()},this.getControllerGrip=function(Q){let mt=w[Q];return mt===void 0&&(mt=new Xi,w[Q]=mt),mt.getGripSpace()},this.getHand=function(Q){let mt=w[Q];return mt===void 0&&(mt=new Xi,w[Q]=mt),mt.getHandSpace()};function tt(Q){let mt=b.indexOf(Q.inputSource);if(mt===-1)return;let vt=w[mt];vt!==void 0&&(vt.update(Q.inputSource,Q.frame,c||a),vt.dispatchEvent({type:Q.type,data:Q.inputSource}))}function V(){s.removeEventListener("select",tt),s.removeEventListener("selectstart",tt),s.removeEventListener("selectend",tt),s.removeEventListener("squeeze",tt),s.removeEventListener("squeezestart",tt),s.removeEventListener("squeezeend",tt),s.removeEventListener("end",V),s.removeEventListener("inputsourceschange",et);for(let Q=0;Q<w.length;Q++){let mt=b[Q];mt!==null&&(b[Q]=null,w[Q].disconnect(mt))}k=null,X=null,f.reset();for(let Q in p)delete p[Q];if(t.setRenderTarget(C),g=null,h=null,m=null,s=null,A=null,zt.stop(),n.isPresenting=!1,t.setPixelRatio(S),t.setSize(d.width,d.height,!1),N!==null){let Q=N.camera;Q.fov=N.fov,Q.zoom=N.zoom,Q.updateProjectionMatrix(),N=null}n.dispatchEvent({type:"sessionend"})}this.setFramebufferScaleFactor=function(Q){r=Q,n.isPresenting===!0&&Dt("WebXRManager: Cannot change framebuffer scale while presenting.")},this.setReferenceSpaceType=function(Q){o=Q,n.isPresenting===!0&&Dt("WebXRManager: Cannot change reference space type while presenting.")},this.getReferenceSpace=function(){return c||a},this.setReferenceSpace=function(Q){c=Q},this.getBaseLayer=function(){return h!==null?h:g},this.getBinding=function(){return m===null&&y&&(m=new XRWebGLBinding(s,e)),m},this.getFrame=function(){return _},this.getSession=function(){return s},this.setSession=async function(Q){if(s=Q,s!==null){if(C=t.getRenderTarget(),s.addEventListener("select",tt),s.addEventListener("selectstart",tt),s.addEventListener("selectend",tt),s.addEventListener("squeeze",tt),s.addEventListener("squeezestart",tt),s.addEventListener("squeezeend",tt),s.addEventListener("end",V),s.addEventListener("inputsourceschange",et),T.xrCompatible!==!0&&await e.makeXRCompatible(),S=t.getPixelRatio(),t.getSize(d),y&&"createProjectionLayer"in XRWebGLBinding.prototype){let vt=null,wt=null,H=null;T.depth&&(H=T.stencil?e.DEPTH24_STENCIL8:e.DEPTH_COMPONENT24,vt=T.stencil?In:wn,wt=T.stencil?Si:_n);let Lt={colorFormat:e.RGBA8,depthFormat:H,scaleFactor:r};m=this.getBinding(),h=m.createProjectionLayer(Lt),s.updateRenderState({layers:[h]}),t.setPixelRatio(1),t.setSize(h.textureWidth,h.textureHeight,!1),A=new je(h.textureWidth,h.textureHeight,{format:vn,type:rn,depthTexture:new Vn(h.textureWidth,h.textureHeight,wt,void 0,void 0,void 0,void 0,void 0,void 0,vt),stencilBuffer:T.stencil,colorSpace:t.outputColorSpace,samples:T.antialias?4:0,resolveDepthBuffer:h.ignoreDepthValues===!1,resolveStencilBuffer:h.ignoreDepthValues===!1,storeMultisampledDepthBuffer:h.ignoreDepthValues===!1,storeMultisampledStencilBuffer:h.ignoreDepthValues===!1})}else{let vt={antialias:T.antialias,alpha:!0,depth:T.depth,stencil:T.stencil,framebufferScaleFactor:r};g=new XRWebGLLayer(s,e,vt),s.updateRenderState({baseLayer:g}),t.setPixelRatio(1),t.setSize(g.framebufferWidth,g.framebufferHeight,!1),A=new je(g.framebufferWidth,g.framebufferHeight,{format:vn,type:rn,colorSpace:t.outputColorSpace,stencilBuffer:T.stencil,resolveDepthBuffer:g.ignoreDepthValues===!1,resolveStencilBuffer:g.ignoreDepthValues===!1,storeMultisampledDepthBuffer:g.ignoreDepthValues===!1,storeMultisampledStencilBuffer:g.ignoreDepthValues===!1})}A.isXRRenderTarget=!0,this.setFoveation(l),c=null,a=await s.requestReferenceSpace(o),zt.setContext(s),zt.start(),n.isPresenting=!0,n.dispatchEvent({type:"sessionstart"})}},this.getEnvironmentBlendMode=function(){if(s!==null)return s.environmentBlendMode},this.getDepthTexture=function(){return f.getDepthTexture()};function et(Q){for(let mt=0;mt<Q.removed.length;mt++){let vt=Q.removed[mt],wt=b.indexOf(vt);wt>=0&&(b[wt]=null,w[wt].disconnect(vt))}for(let mt=0;mt<Q.added.length;mt++){let vt=Q.added[mt],wt=b.indexOf(vt);if(wt===-1){for(let Lt=0;Lt<w.length;Lt++)if(Lt>=b.length){b.push(vt),wt=Lt;break}else if(b[Lt]===null){b[Lt]=vt,wt=Lt;break}if(wt===-1)break}let H=w[wt];H&&H.connect(vt)}}function Y(Q,mt){mt===null?Q.matrixWorld.copy(Q.matrix):Q.matrixWorld.multiplyMatrices(mt.matrixWorld,Q.matrix),Q.matrixWorldInverse.copy(Q.matrixWorld).invert()}this.updateCamera=function(Q){if(s===null)return;let mt=Q.near,vt=Q.far;f.texture!==null&&(f.depthNear>0&&(mt=f.depthNear),f.depthFar>0&&(vt=f.depthFar)),L.near=F.near=R.near=mt,L.far=F.far=R.far=vt,(k!==L.near||X!==L.far)&&(s.updateRenderState({depthNear:L.near,depthFar:L.far}),k=L.near,X=L.far),L.layers.mask=Q.layers.mask|6,R.layers.mask=L.layers.mask&-5,F.layers.mask=L.layers.mask&-3;let wt=Q.parent,H=L.cameras;Y(L,wt);for(let Lt=0;Lt<H.length;Lt++)Y(H[Lt],wt);L.projectionMatrix.copy(R.projectionMatrix),L.projectionMatrixInverse.copy(R.projectionMatrixInverse),N===null&&Q.isPerspectiveCamera&&(N={camera:Q,fov:Q.fov,zoom:Q.zoom}),it(Q,L,wt)};function it(Q,mt,vt){vt===null?Q.matrix.copy(mt.matrixWorld):(Q.matrix.copy(vt.matrixWorld),Q.matrix.invert(),Q.matrix.multiply(mt.matrixWorld)),Q.matrix.decompose(Q.position,Q.quaternion,Q.scale),Q.updateMatrixWorld(!0),Q.projectionMatrix.copy(mt.projectionMatrix),Q.projectionMatrixInverse.copy(mt.projectionMatrixInverse),Q.isPerspectiveCamera&&(Q.fov=kr*2*Math.atan(1/Q.projectionMatrix.elements[5]),Q.zoom=1)}this.getCamera=function(){return L},this.getFoveation=function(){if(!(h===null&&g===null))return l},this.setFoveation=function(Q){l=Q,h!==null&&(h.fixedFoveation=Q),g!==null&&g.fixedFoveation!==void 0&&(g.fixedFoveation=Q)},this.hasDepthSensing=function(){return f.texture!==null},this.getDepthSensingMesh=function(){return f.getMesh(L)},this.getCameraTexture=function(Q){return p[Q]};let _t=null;function gt(Q,mt){if(u=mt.getViewerPose(c||a),_=mt,u!==null){let vt=u.views;g!==null&&(t.setRenderTargetFramebuffer(A,g.framebuffer),t.setRenderTarget(A));let wt=!1;vt.length!==L.cameras.length&&(L.cameras.length=0,wt=!0);for(let Pt=0;Pt<vt.length;Pt++){let Ot=vt[Pt],se=null;if(g!==null)se=g.getViewport(Ot);else{let ye=m.getViewSubImage(h,Ot);se=ye.viewport,Pt===0&&(t.setRenderTargetTextures(A,ye.colorTexture,ye.depthStencilTexture),t.setRenderTarget(A))}let Vt=G[Pt];Vt===void 0&&(Vt=new He,Vt.layers.enable(Pt),Vt.viewport=new pe,G[Pt]=Vt),Vt.matrix.fromArray(Ot.transform.matrix),Vt.matrix.decompose(Vt.position,Vt.quaternion,Vt.scale),Vt.projectionMatrix.fromArray(Ot.projectionMatrix),Vt.projectionMatrixInverse.copy(Vt.projectionMatrix).invert(),Vt.viewport.set(se.x,se.y,se.width,se.height),Pt===0&&(L.matrix.copy(Vt.matrix),L.matrix.decompose(L.position,L.quaternion,L.scale)),wt===!0&&L.cameras.push(Vt)}let H=s.enabledFeatures;if(H&&H.includes("depth-sensing")&&s.depthUsage=="gpu-optimized"&&y){m=n.getBinding();let Pt=m.getDepthInformation(vt[0]);Pt&&Pt.isValid&&Pt.texture&&f.init(Pt,s.renderState)}if(H&&H.includes("camera-access")&&y){t.state.unbindTexture(),m=n.getBinding();for(let Pt=0;Pt<vt.length;Pt++){let Ot=vt[Pt].camera;if(Ot){let se=p[Ot];se||(se=new Ts,p[Ot]=se);let Vt=m.getCameraImage(Ot);se.sourceTexture=Vt}}}}for(let vt=0;vt<w.length;vt++){let wt=b[vt],H=w[vt];wt!==null&&H!==void 0&&H.update(wt,mt,c||a)}_t&&_t(Q,mt),mt.detectedPlanes&&n.dispatchEvent({type:"planesdetected",data:mt}),_=null}let zt=new bh;zt.setAnimationLoop(gt),this.setAnimationLoop=function(Q){_t=Q},this.dispose=function(){}}},og=new ce,Dh=new Bt;Dh.set(-1,0,0,0,1,0,0,0,1);function lg(i,t){function e(f,p){f.matrixAutoUpdate===!0&&f.updateMatrix(),p.value.copy(f.matrix)}function n(f,p){p.color.getRGB(f.fogColor.value,gl(i)),p.isFog?(f.fogNear.value=p.near,f.fogFar.value=p.far):p.isFogExp2&&(f.fogDensity.value=p.density)}function s(f,p,T,C,A){p.isNodeMaterial?p.uniformsNeedUpdate=!1:p.isMeshBasicMaterial?r(f,p):p.isMeshLambertMaterial?(r(f,p),p.envMap&&(f.envMapIntensity.value=p.envMapIntensity)):p.isMeshToonMaterial?(r(f,p),m(f,p)):p.isMeshPhongMaterial?(r(f,p),u(f,p),p.envMap&&(f.envMapIntensity.value=p.envMapIntensity)):p.isMeshStandardMaterial?(r(f,p),h(f,p),p.isMeshPhysicalMaterial&&g(f,p,A)):p.isMeshMatcapMaterial?(r(f,p),_(f,p)):p.isMeshDepthMaterial?r(f,p):p.isMeshDistanceMaterial?(r(f,p),y(f,p)):p.isMeshNormalMaterial?r(f,p):p.isLineBasicMaterial?(a(f,p),p.isLineDashedMaterial&&o(f,p)):p.isPointsMaterial?l(f,p,T,C):p.isSpriteMaterial?c(f,p):p.isShadowMaterial?(f.color.value.copy(p.color),f.opacity.value=p.opacity):p.isShaderMaterial&&(p.uniformsNeedUpdate=!1)}function r(f,p){f.opacity.value=p.opacity,p.color&&f.diffuse.value.copy(p.color),p.emissive&&f.emissive.value.copy(p.emissive).multiplyScalar(p.emissiveIntensity),p.map&&(f.map.value=p.map,e(p.map,f.mapTransform)),p.alphaMap&&(f.alphaMap.value=p.alphaMap,e(p.alphaMap,f.alphaMapTransform)),p.bumpMap&&(f.bumpMap.value=p.bumpMap,e(p.bumpMap,f.bumpMapTransform),f.bumpScale.value=p.bumpScale,p.side===Ze&&(f.bumpScale.value*=-1)),p.normalMap&&(f.normalMap.value=p.normalMap,e(p.normalMap,f.normalMapTransform),f.normalScale.value.copy(p.normalScale),p.side===Ze&&f.normalScale.value.negate()),p.displacementMap&&(f.displacementMap.value=p.displacementMap,e(p.displacementMap,f.displacementMapTransform),f.displacementScale.value=p.displacementScale,f.displacementBias.value=p.displacementBias),p.emissiveMap&&(f.emissiveMap.value=p.emissiveMap,e(p.emissiveMap,f.emissiveMapTransform)),p.specularMap&&(f.specularMap.value=p.specularMap,e(p.specularMap,f.specularMapTransform)),p.alphaTest>0&&(f.alphaTest.value=p.alphaTest);let T=t.get(p),C=T.envMap,A=T.envMapRotation;C&&(f.envMap.value=C,f.envMapRotation.value.setFromMatrix4(og.makeRotationFromEuler(A)).transpose(),C.isCubeTexture&&C.isRenderTargetTexture===!1&&f.envMapRotation.value.premultiply(Dh),f.reflectivity.value=p.reflectivity,f.ior.value=p.ior,f.refractionRatio.value=p.refractionRatio),p.lightMap&&(f.lightMap.value=p.lightMap,f.lightMapIntensity.value=p.lightMapIntensity,e(p.lightMap,f.lightMapTransform)),p.aoMap&&(f.aoMap.value=p.aoMap,f.aoMapIntensity.value=p.aoMapIntensity,e(p.aoMap,f.aoMapTransform))}function a(f,p){f.diffuse.value.copy(p.color),f.opacity.value=p.opacity,p.map&&(f.map.value=p.map,e(p.map,f.mapTransform))}function o(f,p){f.dashSize.value=p.dashSize,f.totalSize.value=p.dashSize+p.gapSize,f.scale.value=p.scale}function l(f,p,T,C){f.diffuse.value.copy(p.color),f.opacity.value=p.opacity,f.size.value=p.size*T,f.scale.value=C*.5,p.map&&(f.map.value=p.map,e(p.map,f.uvTransform)),p.alphaMap&&(f.alphaMap.value=p.alphaMap,e(p.alphaMap,f.alphaMapTransform)),p.alphaTest>0&&(f.alphaTest.value=p.alphaTest)}function c(f,p){f.diffuse.value.copy(p.color),f.opacity.value=p.opacity,f.rotation.value=p.rotation,p.map&&(f.map.value=p.map,e(p.map,f.mapTransform)),p.alphaMap&&(f.alphaMap.value=p.alphaMap,e(p.alphaMap,f.alphaMapTransform)),p.alphaTest>0&&(f.alphaTest.value=p.alphaTest)}function u(f,p){f.specular.value.copy(p.specular),f.shininess.value=Math.max(p.shininess,1e-4)}function m(f,p){p.gradientMap&&(f.gradientMap.value=p.gradientMap)}function h(f,p){f.metalness.value=p.metalness,p.metalnessMap&&(f.metalnessMap.value=p.metalnessMap,e(p.metalnessMap,f.metalnessMapTransform)),f.roughness.value=p.roughness,p.roughnessMap&&(f.roughnessMap.value=p.roughnessMap,e(p.roughnessMap,f.roughnessMapTransform)),p.envMap&&(f.envMapIntensity.value=p.envMapIntensity)}function g(f,p,T){f.ior.value=p.ior,p.diffuseRoughness>0&&(f.diffuseRoughness.value=p.diffuseRoughness,p.diffuseRoughnessMap&&(f.diffuseRoughnessMap.value=p.diffuseRoughnessMap,e(p.diffuseRoughnessMap,f.diffuseRoughnessMapTransform))),p.sheen>0&&(f.sheenColor.value.copy(p.sheenColor).multiplyScalar(p.sheen),f.sheenRoughness.value=p.sheenRoughness,p.sheenColorMap&&(f.sheenColorMap.value=p.sheenColorMap,e(p.sheenColorMap,f.sheenColorMapTransform)),p.sheenRoughnessMap&&(f.sheenRoughnessMap.value=p.sheenRoughnessMap,e(p.sheenRoughnessMap,f.sheenRoughnessMapTransform))),p.clearcoat>0&&(f.clearcoat.value=p.clearcoat,f.clearcoatRoughness.value=p.clearcoatRoughness,p.clearcoatMap&&(f.clearcoatMap.value=p.clearcoatMap,e(p.clearcoatMap,f.clearcoatMapTransform)),p.clearcoatRoughnessMap&&(f.clearcoatRoughnessMap.value=p.clearcoatRoughnessMap,e(p.clearcoatRoughnessMap,f.clearcoatRoughnessMapTransform)),p.clearcoatNormalMap&&(f.clearcoatNormalMap.value=p.clearcoatNormalMap,e(p.clearcoatNormalMap,f.clearcoatNormalMapTransform),f.clearcoatNormalScale.value.copy(p.clearcoatNormalScale),p.side===Ze&&f.clearcoatNormalScale.value.negate())),p.dispersion>0&&(f.dispersion.value=p.dispersion),p.retroreflectivity>0&&(f.retroreflectivity.value=p.retroreflectivity),p.iridescence>0&&(f.iridescence.value=p.iridescence,f.iridescenceIOR.value=p.iridescenceIOR,f.iridescenceThicknessMinimum.value=p.iridescenceThicknessMinimum,f.iridescenceThicknessMaximum.value=p.iridescenceThicknessMaximum,p.iridescenceMap&&(f.iridescenceMap.value=p.iridescenceMap,e(p.iridescenceMap,f.iridescenceMapTransform)),p.iridescenceThicknessMap&&(f.iridescenceThicknessMap.value=p.iridescenceThicknessMap,e(p.iridescenceThicknessMap,f.iridescenceThicknessMapTransform))),p.transmission>0&&(f.transmission.value=p.transmission,f.transmissionSamplerMap.value=T.texture,f.transmissionSamplerSize.value.set(T.width,T.height),p.transmissionMap&&(f.transmissionMap.value=p.transmissionMap,e(p.transmissionMap,f.transmissionMapTransform)),f.thickness.value=p.thickness,p.thicknessMap&&(f.thicknessMap.value=p.thicknessMap,e(p.thicknessMap,f.thicknessMapTransform)),f.attenuationDistance.value=p.attenuationDistance,f.attenuationColor.value.copy(p.attenuationColor)),p.anisotropy>0&&(f.anisotropyVector.value.set(p.anisotropy*Math.cos(p.anisotropyRotation),p.anisotropy*Math.sin(p.anisotropyRotation)),p.anisotropyMap&&(f.anisotropyMap.value=p.anisotropyMap,e(p.anisotropyMap,f.anisotropyMapTransform))),f.specularIntensity.value=p.specularIntensity,f.specularColor.value.copy(p.specularColor),p.specularColorMap&&(f.specularColorMap.value=p.specularColorMap,e(p.specularColorMap,f.specularColorMapTransform)),p.specularIntensityMap&&(f.specularIntensityMap.value=p.specularIntensityMap,e(p.specularIntensityMap,f.specularIntensityMapTransform))}function _(f,p){p.matcap&&(f.matcap.value=p.matcap)}function y(f,p){let T=t.get(p).light;f.referencePosition.value.setFromMatrixPosition(T.matrixWorld),f.nearDistance.value=T.shadow.camera.near,f.farDistance.value=T.shadow.camera.far}return{refreshFogUniforms:n,refreshMaterialUniforms:s}}function cg(i,t,e,n){let s={},r={};function a(T,C){let A=C.program;n.uniformBlockBinding(T,A,s[T.id])}function o(T,C){let A=s[T.id];A===void 0&&(_(T),A=l(T),s[T.id]=A,T.addEventListener("dispose",f));let w=C.program;n.updateUBOMapping(T,w);let b=t.render.frame;r[T.id]!==b&&(c(T),r[T.id]=b)}function l(T){let C=i.createBuffer(),A=T.__size,w=T.usage;return i.bindBuffer(i.UNIFORM_BUFFER,C),i.bufferData(i.UNIFORM_BUFFER,A,w),i.bindBuffer(i.UNIFORM_BUFFER,null),C}function c(T){let C=s[T.id],A=T.uniforms,w=T.__cache;i.bindBuffer(i.UNIFORM_BUFFER,C);for(let b=0,d=A.length;b<d;b++){let S=A[b];if(Array.isArray(S))for(let N=0,R=S.length;N<R;N++)u(S[N],b,N,w);else u(S,b,0,w)}i.bindBuffer(i.UNIFORM_BUFFER,null)}function u(T,C,A,w){if(h(T,C,A,w)===!0){let b=T.__offset,d=T.value;if(Array.isArray(d)){let S=0;for(let N=0;N<d.length;N++){let R=d[N],F=y(R,!0);m(R,T.__data,S),S+=F.storage/Float32Array.BYTES_PER_ELEMENT}}else m(d,T.__data,0);i.bufferSubData(i.UNIFORM_BUFFER,b,T.__data)}}function m(T,C,A){typeof T=="number"||typeof T=="boolean"?C[A]=T:T.isMatrix3?(C[A]=T.elements[0],C[A+1]=T.elements[1],C[A+2]=T.elements[2],C[A+3]=0,C[A+4]=T.elements[3],C[A+5]=T.elements[4],C[A+6]=T.elements[5],C[A+7]=0,C[A+8]=T.elements[6],C[A+9]=T.elements[7],C[A+10]=T.elements[8],C[A+11]=0):ArrayBuffer.isView(T)?C.set(T.subarray(0,C.length-A),A):T.toArray(C,A)}function h(T,C,A,w){let b=T.value,d=C+"_"+A;if(Array.isArray(b)){w[d]===void 0&&(w[d]=[]);let S=w[d],N=!1;for(let R=0;R<b.length;R++)g(b[R],S,R)===!0&&(N=!0);return N}return g(b,w,d)}function g(T,C,A){if(C[A]===void 0)return typeof T=="number"||typeof T=="boolean"?C[A]=T:ArrayBuffer.isView(T)?C[A]=T.slice():C[A]=T.clone(),!0;{let w=C[A];if(typeof T=="number"||typeof T=="boolean"){if(w!==T)return C[A]=T,!0}else{if(ArrayBuffer.isView(T))return!0;if(w.equals(T)===!1)return w.copy(T),!0}}return!1}function _(T){let C=T.uniforms,A=0,w=16;for(let d=0,S=C.length;d<S;d++){let N=Array.isArray(C[d])?C[d]:[C[d]];for(let R=0,F=N.length;R<F;R++){let G=N[R],L=Array.isArray(G.value)?G.value:[G.value],k=Array.isArray(C[d])||Array.isArray(G.value),X=A;for(let V=0,et=L.length;V<et;V++){let Y=L[V],it=y(Y,k),_t=A%w,gt=_t%it.boundary,zt=_t+gt;A+=gt,zt!==0&&w-zt<it.storage&&(A+=w-zt),V===0&&(X=A),A+=it.storage}let tt=G.type==="int"?Int32Array:G.type==="uint"?Uint32Array:Float32Array;G.__data=new tt((A-X)/Float32Array.BYTES_PER_ELEMENT),G.__offset=X}}let b=A%w;return b>0&&(A+=w-b),T.__size=A,T.__cache={},this}function y(T,C){let A={boundary:0,storage:0};return typeof T=="number"||typeof T=="boolean"?(A.boundary=4,A.storage=4):T.isVector2?(A.boundary=8,A.storage=8):T.isVector3||T.isColor?(A.boundary=16,A.storage=12):T.isVector4?(A.boundary=16,A.storage=16):T.isMatrix3?(A.boundary=16,A.storage=48):T.isMatrix4?(A.boundary=16,A.storage=64):T.isTexture?Dt("WebGLRenderer: Texture samplers can not be part of an uniforms group."):ArrayBuffer.isView(T)?(A.boundary=16,A.storage=T.byteLength):Dt("WebGLRenderer: Unsupported uniform value type.",T),C===!0&&(A.boundary=16,A.storage=Math.ceil(A.storage/16)*16),A}function f(T){let C=T.target;C.removeEventListener("dispose",f),i.deleteBuffer(s[C.id]),delete s[C.id],delete r[C.id]}function p(){for(let T in s)i.deleteBuffer(s[T]);s={},r={}}return{bind:a,update:o,dispose:p}}var hg=new Uint16Array([12469,15057,12620,14925,13266,14620,13807,14376,14323,13990,14545,13625,14713,13328,14840,12882,14931,12528,14996,12233,15039,11829,15066,11525,15080,11295,15085,10976,15082,10705,15073,10495,13880,14564,13898,14542,13977,14430,14158,14124,14393,13732,14556,13410,14702,12996,14814,12596,14891,12291,14937,11834,14957,11489,14958,11194,14943,10803,14921,10506,14893,10278,14858,9960,14484,14039,14487,14025,14499,13941,14524,13740,14574,13468,14654,13106,14743,12678,14818,12344,14867,11893,14889,11509,14893,11180,14881,10751,14852,10428,14812,10128,14765,9754,14712,9466,14764,13480,14764,13475,14766,13440,14766,13347,14769,13070,14786,12713,14816,12387,14844,11957,14860,11549,14868,11215,14855,10751,14825,10403,14782,10044,14729,9651,14666,9352,14599,9029,14967,12835,14966,12831,14963,12804,14954,12723,14936,12564,14917,12347,14900,11958,14886,11569,14878,11247,14859,10765,14828,10401,14784,10011,14727,9600,14660,9289,14586,8893,14508,8533,15111,12234,15110,12234,15104,12216,15092,12156,15067,12010,15028,11776,14981,11500,14942,11205,14902,10752,14861,10393,14812,9991,14752,9570,14682,9252,14603,8808,14519,8445,14431,8145,15209,11449,15208,11451,15202,11451,15190,11438,15163,11384,15117,11274,15055,10979,14994,10648,14932,10343,14871,9936,14803,9532,14729,9218,14645,8742,14556,8381,14461,8020,14365,7603,15273,10603,15272,10607,15267,10619,15256,10631,15231,10614,15182,10535,15118,10389,15042,10167,14963,9787,14883,9447,14800,9115,14710,8665,14615,8318,14514,7911,14411,7507,14279,7198,15314,9675,15313,9683,15309,9712,15298,9759,15277,9797,15229,9773,15166,9668,15084,9487,14995,9274,14898,8910,14800,8539,14697,8234,14590,7790,14479,7409,14367,7067,14178,6621,15337,8619,15337,8631,15333,8677,15325,8769,15305,8871,15264,8940,15202,8909,15119,8775,15022,8565,14916,8328,14804,8009,14688,7614,14569,7287,14448,6888,14321,6483,14088,6171,15350,7402,15350,7419,15347,7480,15340,7613,15322,7804,15287,7973,15229,8057,15148,8012,15046,7846,14933,7611,14810,7357,14682,7069,14552,6656,14421,6316,14251,5948,14007,5528,15356,5942,15356,5977,15353,6119,15348,6294,15332,6551,15302,6824,15249,7044,15171,7122,15070,7050,14949,6861,14818,6611,14679,6349,14538,6067,14398,5651,14189,5311,13935,4958,15359,4123,15359,4153,15356,4296,15353,4646,15338,5160,15311,5508,15263,5829,15188,6042,15088,6094,14966,6001,14826,5796,14678,5543,14527,5287,14377,4985,14133,4586,13869,4257,15360,1563,15360,1642,15358,2076,15354,2636,15341,3350,15317,4019,15273,4429,15203,4732,15105,4911,14981,4932,14836,4818,14679,4621,14517,4386,14359,4156,14083,3795,13808,3437,15360,122,15360,137,15358,285,15355,636,15344,1274,15322,2177,15281,2765,15215,3223,15120,3451,14995,3569,14846,3567,14681,3466,14511,3305,14344,3121,14037,2800,13753,2467,15360,0,15360,1,15359,21,15355,89,15346,253,15325,479,15287,796,15225,1148,15133,1492,15008,1749,14856,1882,14685,1886,14506,1783,14324,1608,13996,1398,13702,1183]),Pn=null;function ug(){return Pn===null&&(Pn=new Wr(hg,16,16,ai,xn),Pn.name="DFG_LUT",Pn.minFilter=Xe,Pn.magFilter=Xe,Pn.wrapS=An,Pn.wrapT=An,Pn.generateMipmaps=!1,Pn.needsUpdate=!0),Pn}var eo=class{constructor(t={}){let{canvas:e=Zc(),context:n=null,depth:s=!0,stencil:r=!1,alpha:a=!1,antialias:o=!1,premultipliedAlpha:l=!0,preserveDrawingBuffer:c=!1,powerPreference:u="default",failIfMajorPerformanceCaveat:m=!1,reversedDepthBuffer:h=!1,outputBufferType:g=rn}=t;this.isWebGLRenderer=!0;let _;if(n!==null){if(typeof WebGLRenderingContext<"u"&&n instanceof WebGLRenderingContext)throw new Error("THREE.WebGLRenderer: WebGL 1 is not supported since r163.");_=n.getContextAttributes().alpha}else _=a;let y=g,f=new Set([xa,_a,ga]),p=new Set([rn,_n,ts,Si,pa,ma]),T=new Uint32Array(4),C=new Int32Array(4),A={textures:[],min:[],max:[],resolution:[],intensity:[]},w=null,b=null,d=[],S=[],N=null;this.domElement=e,this.debug={checkShaderErrors:!0,diagnostics:{keywords:!1},onShaderError:null},this.autoClear=!0,this.autoClearColor=!0,this.autoClearDepth=!0,this.autoClearStencil=!0,this.sortObjects=!0,this.clippingPlanes=[],this.localClippingEnabled=!1,this.toneMapping=Cn,this.toneMappingExposure=1,this.transmissionResolutionScale=1;let R=this,F=!1,G=null,L=null,k=null,X=null;this._outputColorSpace=Be;let tt=0,V=0,et=null,Y=-1,it=null,_t=new pe,gt=new pe,zt=null,Q=new Jt(0),mt=0,vt=e.width,wt=e.height,H=1,Lt=null,ie=null,Pt=new pe(0,0,vt,wt),Ot=new pe(0,0,vt,wt),se=!1,Vt=new _i,ye=new Xr,te=!1,Ee=!1,re=new ce,ke=new U,ee=new pe,ne={background:null,fog:null,environment:null,overrideMaterial:null,isScene:!0},Ie=!1;function Ve(){return et===null?H:1}let P=n;function De(v,I){return e.getContext(v,I)}let Qt,oe,dt,he,Rt,Ut,M,x,O,st,j,lt,ht,$,K,ut,bt,E,Z,rt,ot,D,J;try{let v={alpha:!0,depth:s,stencil:r,antialias:o,premultipliedAlpha:l,preserveDrawingBuffer:c,powerPreference:u,failIfMajorPerformanceCaveat:m};if("setAttribute"in e&&e.setAttribute("data-engine",`three.js r${"188"}`),e.addEventListener("webglcontextlost",St,!1),e.addEventListener("webglcontextrestored",ct,!1),e.addEventListener("webglcontextcreationerror",nt,!1),P===null){let I="webgl2";if(P=De(I,v),P===null)throw De(I)?new Error("THREE.WebGLRenderer: Error creating WebGL context with your selected attributes."):new Error("THREE.WebGLRenderer: Error creating WebGL context.")}at()}catch(v){throw e.removeEventListener("webglcontextlost",St,!1),e.removeEventListener("webglcontextrestored",ct,!1),e.removeEventListener("webglcontextcreationerror",nt,!1),Nt("WebGLRenderer: "+v.message),v}function at(){Qt=new Sp(P),Qt.init(),ot=new sg(P,Qt),oe=new up(P,Qt,t,ot),dt=new ng(P,Qt),oe.reversedDepthBuffer&&h&&dt.buffers.depth.setReversed(!0),L=P.createFramebuffer(),k=P.createFramebuffer(),X=P.createFramebuffer(),he=new Ap(P),Rt=new Gm,Ut=new ig(P,Qt,dt,Rt,oe,ot,he),M=new Mp(R),x=new bu(P),D=new cp(P,x),O=new bp(P,x,he,D),st=new wp(P,O,x,D,he),E=new Ep(P,oe,Ut),K=new dp(Rt),j=new Vm(R,M,Qt,oe,D,K),lt=new lg(R,Rt),ht=new Wm,$=new $m(Qt),bt=new lp(R,M,dt,st,_,l),ut=new eg(R,st,oe),J=new cg(P,he,oe,dt),Z=new hp(P,Qt,he),rt=new Tp(P,Qt,he),he.programs=j.programs,R.capabilities=oe,R.extensions=Qt,R.properties=Rt,R.renderLists=ht,R.shadowMap=ut,R.state=dt,R.info=he}y!==rn&&(N=new Cp(y,e.width,e.height,o,s,r));let q=new Ul(R,P);this.xr=q,this.getContext=function(){return P},this.getContextAttributes=function(){return P.getContextAttributes()},this.forceContextLoss=function(){let v=Qt.get("WEBGL_lose_context");v&&v.loseContext()},this.forceContextRestore=function(){let v=Qt.get("WEBGL_lose_context");v&&v.restoreContext()},this.getPixelRatio=function(){return H},this.setPixelRatio=function(v){v===void 0||v===H||(H=v,this.setSize(vt,wt,!1))},this.getSize=function(v){return v.set(vt,wt)},this.setSize=function(v,I,W=!0){if(q.isPresenting){Dt("WebGLRenderer: Can't change size while VR device is presenting.");return}vt=v,wt=I,e.width=Math.floor(v*H),e.height=Math.floor(I*H),W===!0&&(e.style.width=v+"px",e.style.height=I+"px"),N!==null&&N.setSize(e.width,e.height),this.setViewport(0,0,v,I)},this.getDrawingBufferSize=function(v){return v.set(vt*H,wt*H).floor()},this.setDrawingBufferSize=function(v,I,W){vt=v,wt=I,H=W,e.width=Math.floor(v*W),e.height=Math.floor(I*W),N!==null&&N.setSize(e.width,e.height),this.setViewport(0,0,v,I)},this.setEffects=function(v){if(y===rn){Nt("WebGLRenderer: setEffects() requires outputBufferType set to HalfFloatType or FloatType.");return}if(v){for(let I=0;I<v.length;I++)if(v[I].isOutputPass===!0){Dt("WebGLRenderer: OutputPass is not needed in setEffects(). Tone mapping and color space conversion are applied automatically.");break}}N.setEffects(v||[])},this.getCurrentViewport=function(v){return v.copy(_t)},this.getViewport=function(v){return v.copy(Pt)},this.setViewport=function(v,I,W,B){v.isVector4?Pt.set(v.x,v.y,v.z,v.w):Pt.set(v,I,W,B),dt.viewport(_t.copy(Pt).multiplyScalar(Ve()).round())},this.getScissor=function(v){return v.copy(Ot)},this.setScissor=function(v,I,W,B){v.isVector4?Ot.set(v.x,v.y,v.z,v.w):Ot.set(v,I,W,B),dt.scissor(gt.copy(Ot).multiplyScalar(Ve()).round())},this.getScissorTest=function(){return se},this.setScissorTest=function(v){dt.setScissorTest(se=v)},this.setOpaqueSort=function(v){Lt=v},this.setTransparentSort=function(v){ie=v},this.getClearColor=function(v){return v.copy(bt.getClearColor())},this.setClearColor=function(){bt.setClearColor(...arguments)},this.getClearAlpha=function(){return bt.getClearAlpha()},this.setClearAlpha=function(){bt.setClearAlpha(...arguments)},this.clear=function(v=!0,I=!0,W=!0){let B=0;if(v){let z=!1;if(et!==null){let ft=et.texture.format;z=f.has(ft)}if(z){let ft=et.texture.type,Tt=p.has(ft),pt=bt.getClearColor(),yt=bt.getClearAlpha(),Ct=pt.r,Ft=pt.g,Xt=pt.b;Tt?(T[0]=Ct,T[1]=Ft,T[2]=Xt,T[3]=yt,P.clearBufferuiv(P.COLOR,0,T)):(C[0]=Ct,C[1]=Ft,C[2]=Xt,C[3]=yt,P.clearBufferiv(P.COLOR,0,C))}else B|=P.COLOR_BUFFER_BIT}I&&(B|=P.DEPTH_BUFFER_BIT,this.state.buffers.depth.setMask(!0)),W&&(B|=P.STENCIL_BUFFER_BIT,this.state.buffers.stencil.setMask(4294967295)),B!==0&&P.clear(B)},this.clearColor=function(){this.clear(!0,!1,!1)},this.clearDepth=function(){this.clear(!1,!0,!1)},this.clearStencil=function(){this.clear(!1,!1,!0)},this.setNodesHandler=function(v){v.setRenderer(this),G=v},this.dispose=function(){e.removeEventListener("webglcontextlost",St,!1),e.removeEventListener("webglcontextrestored",ct,!1),e.removeEventListener("webglcontextcreationerror",nt,!1),N!==null&&N.dispose(),bt.dispose(),ht.dispose(),$.dispose(),Ut.dispose(),Rt.dispose(),M.dispose(),st.dispose(),O.dispose(),D.dispose(),J.dispose(),j.dispose(),q.dispose(),q.removeEventListener("sessionstart",li),q.removeEventListener("sessionend",an),yn.stop()};function St(v){v.preventDefault(),pl("WebGLRenderer: Context Lost."),F=!0}function ct(){pl("WebGLRenderer: Context Restored."),F=!1;let v=he.autoReset,I=ut.enabled,W=ut.autoUpdate,B=ut.needsUpdate,z=ut.type;at(),he.autoReset=v,ut.enabled=I,ut.autoUpdate=W,ut.needsUpdate=B,ut.type=z}function nt(v){Nt("WebGLRenderer: A WebGL context could not be created. Reason: ",v.statusMessage)}function Mt(v){let I=v.target;I.removeEventListener("dispose",Mt),It(I)}function It(v){kt(v),Rt.remove(v)}function kt(v){let I=Rt.get(v).programs;I!==void 0&&(I.forEach(function(W){j.releaseProgram(W)}),(v.isShaderMaterial||v.isNodeMaterial)&&j.releaseShaderCache(v))}this.renderBufferDirect=function(v,I,W,B,z,ft){I===null&&(I=ne);let Tt=z.isMesh&&z.matrixWorld.determinantAffine()<0,pt=qs(v,I,W,B,z);dt.setMaterial(B,Tt);let yt=W.index,Ct=1;if(B.wireframe===!0){if(yt=O.getWireframeAttribute(W),yt===void 0)return;Ct=2}let Ft=W.drawRange,Xt=W.attributes.position,Et=Ft.start*Ct,Wt=(Ft.start+Ft.count)*Ct;ft!==null&&(Et=Math.max(Et,ft.start*Ct),Wt=Math.min(Wt,(ft.start+ft.count)*Ct)),yt!==null?(Et=Math.max(Et,0),Wt=Math.min(Wt,yt.count)):Xt!=null&&(Et=Math.max(Et,0),Wt=Math.min(Wt,Xt.count));let xe=Wt-Et;if(xe<0||xe===1/0)return;D.setup(z,B,pt,W,yt);let le,ae=Z;if(yt!==null&&(le=x.get(yt),ae=rt,ae.setIndex(le)),z.isMesh)B.wireframe===!0?(dt.setLineWidth(B.wireframeLinewidth*Ve()),ae.setMode(P.LINES)):ae.setMode(P.TRIANGLES);else if(z.isLine){let Ne=B.linewidth;Ne===void 0&&(Ne=1),dt.setLineWidth(Ne*Ve()),z.isLineSegments?ae.setMode(P.LINES):z.isLineLoop?ae.setMode(P.LINE_LOOP):ae.setMode(P.LINE_STRIP)}else z.isPoints?ae.setMode(P.POINTS):z.isSprite&&ae.setMode(P.TRIANGLES);if(z.isBatchedMesh)if(Qt.get("WEBGL_multi_draw"))ae.renderMultiDraw(z._multiDrawStarts,z._multiDrawCounts,z._multiDrawCount);else{let Ne=z._multiDrawStarts,At=z._multiDrawCounts,Ge=z._multiDrawCount,Kt=yt?x.get(yt).bytesPerElement:1,hi=Rt.get(B).currentProgram.getUniforms();for(let Ue=0;Ue<Ge;Ue++)hi.setValue(P,"_gl_DrawID",Ue),ae.render(Ne[Ue]/Kt,At[Ue])}else if(z.isInstancedMesh)ae.renderInstances(Et,xe,z.count);else if(W.isInstancedBufferGeometry){let Ne=W._maxInstanceCount!==void 0?W._maxInstanceCount:1/0,At=Math.min(W.instanceCount,Ne);ae.renderInstances(Et,xe,At)}else ae.render(Et,xe)};function we(v,I,W,B){G!==null&&v.isNodeMaterial&&G.setObject(B,v),te===!0&&K.setState(v,W,!1),v.transparent===!0&&v.side===sn&&v.forceSinglePass===!1?(v.side=Ze,v.needsUpdate=!0,ci(v,I,B),v.side=si,v.needsUpdate=!0,ci(v,I,B),v.side=sn):ci(v,I,B)}this.compile=function(v,I,W=null){W===null&&(W=v),G!==null&&G.renderStart(v,I,W),b=$.get(W),b.init(I),S.push(b),W.traverseVisible(function(z){z.isLight&&z.layers.test(I.layers)&&(b.pushLight(z),z.castShadow&&b.pushShadow(z))}),v!==W&&v.traverseVisible(function(z){z.isLight&&z.layers.test(I.layers)&&(b.pushLight(z),z.castShadow&&b.pushShadow(z))}),b.setupLights(),G!==null&&G.updateLights(b.state.lightsArray),Ee=this.localClippingEnabled,te=K.init(this.clippingPlanes,Ee),te===!0&&K.setGlobalState(this.clippingPlanes,I),G!==null&&ut.render(b.state.shadowsArray,W,I);let B=new Set;return v.traverse(function(z){if(!(z.isMesh||z.isPoints||z.isLine||z.isSprite))return;let ft=z.material;if(ft)if(Array.isArray(ft))for(let Tt=0;Tt<ft.length;Tt++){let pt=ft[Tt];we(pt,W,I,z),B.add(pt)}else we(ft,W,I,z),B.add(ft)}),b=S.pop(),G!==null&&G.renderEnd(),B},this.compileAsync=function(v,I,W=null){let B=this.compile(v,I,W);return new Promise(z=>{function ft(){if(B.forEach(function(Tt){let yt=Rt.get(Tt).currentProgram;(yt===void 0||yt.isReady())&&B.delete(Tt)}),B.size===0){z(v);return}setTimeout(ft,10)}Qt.get("KHR_parallel_shader_compile")!==null?ft():setTimeout(ft,10)})};let Se=null;function Re(v){Se&&Se(v)}function li(){yn.stop()}function an(){yn.start()}let yn=new bh;yn.setAnimationLoop(Re),typeof self<"u"&&yn.setContext(self),this.setAnimationLoop=function(v){Se=v,q.setAnimationLoop(v),v===null?yn.stop():yn.start()},q.addEventListener("sessionstart",li),q.addEventListener("sessionend",an),this.render=function(v,I){if(I!==void 0&&I.isCamera!==!0){Nt("WebGLRenderer.render: camera is not an instance of THREE.Camera.");return}if(F===!0)return;G!==null&&G.renderStart(v,I);let W=q.enabled===!0&&q.isPresenting===!0,B=N!==null&&(et===null||W)&&N.begin(R,et);if(v.matrixWorldAutoUpdate===!0&&v.updateMatrixWorld(),I.parent===null&&I.matrixWorldAutoUpdate===!0&&I.updateMatrixWorld(),q.enabled===!0&&q.isPresenting===!0&&(N===null||N.isCompositing()===!1)&&(q.cameraAutoUpdate===!0&&q.updateCamera(I),I=q.getCamera()),v.isScene===!0&&v.onBeforeRender(R,v,I,et),b=$.get(v,S.length),b.init(I),b.state.textureUnits=Ut.getTextureUnits(),S.push(b),re.multiplyMatrices(I.projectionMatrix,I.matrixWorldInverse),I.isArrayCamera?ye.setFromArrayCamera(I):Vt.setFromProjectionMatrix(re,ln,I.reversedDepth),Ee=this.localClippingEnabled,te=K.init(this.clippingPlanes,Ee),w=ht.get(v,d.length),w.init(),d.push(w),this.info.render.frame++,q.enabled===!0&&q.isPresenting===!0){let Tt=R.xr.getDepthSensingMesh();Tt!==null&&Xn(Tt,I,-1/0,R.sortObjects)}Xn(v,I,0,R.sortObjects),w.finish(),G!==null&&G.updateLights(b.state.lightsArray),R.sortObjects===!0&&w.sort(Lt,ie),Ie=q.enabled===!1||q.isPresenting===!1||q.hasDepthSensing()===!1,Ie&&bt.addToRenderList(w,v),this.info.autoReset===!0&&this.info.reset(),te===!0&&K.beginShadows();let z=b.state.shadowsArray;if(ut.render(z,v,I),te===!0&&K.endShadows(),(B&&N.hasRenderPass())===!1){let Tt=w.opaque,pt=w.transmissive;if(b.setupLights(),I.isArrayCamera){let yt=I.cameras;if(pt.length>0)for(let Ct=0,Ft=yt.length;Ct<Ft;Ct++){let Xt=yt[Ct];Gs(Tt,pt,v,Xt)}Ie&&bt.render(v);for(let Ct=0,Ft=yt.length;Ct<Ft;Ct++){let Xt=yt[Ct];Ei(w,v,Xt,Xt.viewport)}}else pt.length>0&&Gs(Tt,pt,v,I),Ie&&bt.render(v),Ei(w,v,I)}et!==null&&V===0&&(Ut.updateMultisampleRenderTarget(et),Ut.updateRenderTargetMipmap(et)),B&&N.end(R),v.isScene===!0&&v.onAfterRender(R,v,I),D.resetDefaultState(),Y=-1,it=null,S.pop(),S.length>0?(b=S[S.length-1],Ut.setTextureUnits(b.state.textureUnits),te===!0&&K.setGlobalState(R.clippingPlanes,b.state.camera)):b=null,d.pop(),d.length>0?w=d[d.length-1]:w=null,G!==null&&G.renderEnd()};function Xn(v,I,W,B){if(v.visible===!1)return;if(v.layers.test(I.layers)){if(v.isGroup)W=v.renderOrder;else if(v.isLOD)v.autoUpdate===!0&&v.update(I);else if(v.isLight)b.pushLight(v),v.castShadow&&b.pushShadow(v);else if(v.isSprite){let Tt=I.isArrayCamera?ye:Vt;if(!v.frustumCulled||v.intersectsFrustum(Tt)){B&&ee.setFromMatrixPosition(v.matrixWorld).applyMatrix4(re);let pt=st.update(v),yt=v.material;yt.visible&&w.push(v,pt,yt,W,ee.z,null,I)}}else if(v.isMesh||v.isLine||v.isPoints){let Tt=I.isArrayCamera?ye:Vt;if(!v.frustumCulled||v.intersectsFrustum(Tt)){let pt=st.update(v),yt=v.material;if(B&&(v.boundingSphere!==void 0?(v.boundingSphere===null&&v.computeBoundingSphere(),ee.copy(v.boundingSphere.center)):(pt.boundingSphere===null&&pt.computeBoundingSphere(),ee.copy(pt.boundingSphere.center)),ee.applyMatrix4(v.matrixWorld).applyMatrix4(re)),Array.isArray(yt)){let Ct=pt.groups;for(let Ft=0,Xt=Ct.length;Ft<Xt;Ft++){let Et=Ct[Ft],Wt=yt[Et.materialIndex];Wt&&Wt.visible&&w.push(v,pt,Wt,W,ee.z,Et,I)}}else yt.visible&&w.push(v,pt,yt,W,ee.z,null,I)}}}let ft=v.children;for(let Tt=0,pt=ft.length;Tt<pt;Tt++)Xn(ft[Tt],I,W,B)}function Ei(v,I,W,B){let{opaque:z,transmissive:ft,transparent:Tt}=v;b.setupLightsView(W),te===!0&&K.setGlobalState(R.clippingPlanes,W),B&&dt.viewport(_t.copy(B)),z.length>0&&wi(z,I,W),ft.length>0&&wi(ft,I,W),Tt.length>0&&wi(Tt,I,W),dt.buffers.depth.setTest(!0),dt.buffers.depth.setMask(!0),dt.buffers.color.setMask(!0),dt.setPolygonOffset(!1)}function Gs(v,I,W,B){if((W.isScene===!0?W.overrideMaterial:null)!==null)return;if(b.state.transmissionRenderTarget[B.id]===void 0){let Et=Qt.has("EXT_color_buffer_half_float")||Qt.has("EXT_color_buffer_float");b.state.transmissionRenderTarget[B.id]=new je(1,1,{generateMipmaps:!0,type:Et?xn:rn,minFilter:Mi,samples:Math.max(4,oe.samples),stencilBuffer:r,resolveDepthBuffer:!1,resolveStencilBuffer:!1,storeMultisampledDepthBuffer:!1,storeMultisampledStencilBuffer:!1,colorSpace:qt.workingColorSpace})}let ft=b.state.transmissionRenderTarget[B.id],Tt=B.viewport||_t;ft.setSize(Tt.z*R.transmissionResolutionScale,Tt.w*R.transmissionResolutionScale);let pt=R.getRenderTarget(),yt=R.getActiveCubeFace(),Ct=R.getActiveMipmapLevel();R.setRenderTarget(ft),R.getClearColor(Q),mt=R.getClearAlpha(),mt<1&&R.setClearColor(16777215,.5),R.clear(),Ie&&bt.render(W);let Ft=R.toneMapping;R.toneMapping=Cn;let Xt=B.viewport;if(B.viewport!==void 0&&(B.viewport=void 0),b.setupLightsView(B),te===!0&&K.setGlobalState(R.clippingPlanes,B),wi(v,W,B),Ut.updateMultisampleRenderTarget(ft),Ut.updateRenderTargetMipmap(ft),Qt.has("WEBGL_multisampled_render_to_texture")===!1){let Et=!1;for(let Wt=0,xe=I.length;Wt<xe;Wt++){let le=I[Wt],{object:ae,geometry:Ne,material:At,group:Ge}=le;if(At.side===sn&&ae.layers.test(B.layers)){let Kt=At.side;At.side=Ze,At.needsUpdate=!0,Hs(ae,W,B,Ne,At,Ge),At.side=Kt,At.needsUpdate=!0,Et=!0}}Et===!0&&(Ut.updateMultisampleRenderTarget(ft),Ut.updateRenderTargetMipmap(ft))}R.setRenderTarget(pt,yt,Ct),R.setClearColor(Q,mt),Xt!==void 0&&(B.viewport=Xt),R.toneMapping=Ft}function wi(v,I,W){let B=I.isScene===!0?I.overrideMaterial:null;for(let z=0,ft=v.length;z<ft;z++){let Tt=v[z],{object:pt,geometry:yt,group:Ct}=Tt,Ft=Tt.material;Ft.allowOverride===!0&&B!==null&&(Ft=B),pt.layers.test(W.layers)&&Hs(pt,I,W,yt,Ft,Ct)}}function Hs(v,I,W,B,z,ft){G!==null&&z.isNodeMaterial&&G.setObject(v,z),v.onBeforeRender(R,I,W,B,z,ft),v.modelViewMatrix.multiplyMatrices(W.matrixWorldInverse,v.matrixWorld),v.normalMatrix.getNormalMatrix(v.modelViewMatrix),z.onBeforeRender(R,I,W,B,v,ft),z.transparent===!0&&z.side===sn&&z.forceSinglePass===!1?(z.side=Ze,z.needsUpdate=!0,R.renderBufferDirect(W,I,B,z,v,ft),z.side=si,z.needsUpdate=!0,R.renderBufferDirect(W,I,B,z,v,ft),z.side=sn):R.renderBufferDirect(W,I,B,z,v,ft),v.onAfterRender(R,I,W,B,z,ft)}function oo(v){let I=0;for(let W of v)W.texture!==null&&I++;return I}function ci(v,I,W){I.isScene!==!0&&(I=ne);let B=Rt.get(v),z=b.state.lights,ft=b.state.shadowsArray,Tt=z.state.version,pt=j.getParameters(v,z.state,ft,I,W,b.state.lightProbeGridArray),yt=j.getProgramCacheKey(pt),Ct=B.programs;B.environment=v.isMeshStandardMaterial||v.isMeshLambertMaterial||v.isMeshPhongMaterial?I.environment:null,B.fog=I.fog;let Ft=v.isMeshStandardMaterial||v.isMeshLambertMaterial&&!v.envMap||v.isMeshPhongMaterial&&!v.envMap;B.envMap=M.get(v.envMap||B.environment,Ft),B.envMapRotation=B.environment!==null&&v.envMap===null?I.environmentRotation:v.envMapRotation,Ct===void 0&&(v.addEventListener("dispose",Mt),Ct=new Map,B.programs=Ct,B.programVariants=new Map);let Xt=Ct.get(yt);if(Xt!==void 0){if(B.currentProgram===Xt&&B.lightsStateVersion===Tt)return ss(v,pt),Xt}else pt.uniforms=j.getUniforms(v),G!==null&&v.isNodeMaterial&&G.build(v,W,pt),v.onBeforeCompile(pt,R),Xt=j.acquireProgram(pt,yt),Ct.set(yt,Xt),B.uniforms=pt.uniforms;let Et=B.uniforms;return(!v.isShaderMaterial&&!v.isRawShaderMaterial||v.clipping===!0)&&(Et.clippingPlanes=K.uniform),ss(v,pt),B.needsLights=ue(v),B.lightsStateVersion=Tt,B.needsLights&&(Et.ambientLightColor.value=z.state.ambient,Et.sunLights.value=z.state.sun,Et.sunLightShadows.value=z.state.sunShadow,Et.directionalLights.value=z.state.directional,Et.directionalLightShadows.value=z.state.directionalShadow,Et.spotLights.value=z.state.spot,Et.spotLightShadows.value=z.state.spotShadow,Et.rectAreaLights.value=z.state.rectArea,Et.ltc_1.value=z.state.rectAreaLTC1,Et.ltc_2.value=z.state.rectAreaLTC2,Et.pointLights.value=z.state.point,Et.pointLightShadows.value=z.state.pointShadow,Et.hemisphereLights.value=z.state.hemi,Et.sunShadowMatrix.value=z.state.sunShadowMatrix,Et.sunShadowCascade.value=z.state.sunShadowCascade,Et.directionalShadowMatrix.value=z.state.directionalShadowMatrix,Et.spotLightMatrix.value=z.state.spotLightMatrix,Et.spotLightMap.value=z.state.spotLightMap,Et.pointShadowMatrix.value=z.state.pointShadowMatrix),B.numLightProbeGrids=oo(b.state.lightProbeGridArray),B.currentProgram=Xt,B.uniformsList=null,Xt}function Ws(v,I,W,B,z){let ft=Rt.get(v),Tt=ft.currentProgram.id+","+B+","+z,pt=ft.programVariants.get(Tt);return pt===void 0?(pt=ci(v,I,W),ft.programVariants.set(Tt,pt)):(ft.currentProgram=pt,ft.uniformsList=null,ft.outputColorSpace=B,ft.toneMapping=z),pt}function Xs(v){if(v.uniformsList===null){let I=v.currentProgram.getUniforms();v.uniformsList=es.seqWithValue(I.seq,v.uniforms)}return v.uniformsList}function ss(v,I){let W=Rt.get(v);W.outputColorSpace=I.outputColorSpace,W.batching=I.batching,W.batchingColor=I.batchingColor,W.instancing=I.instancing,W.instancingColor=I.instancingColor,W.instancingMorph=I.instancingMorph,W.skinning=I.skinning,W.morphTargets=I.morphTargets,W.morphNormals=I.morphNormals,W.morphColors=I.morphColors,W.morphTargetsCount=I.morphTargetsCount,W.numClippingPlanes=I.numClippingPlanes,W.numIntersection=I.numClipIntersection,W.vertexAlphas=I.vertexAlphas,W.vertexTangents=I.vertexTangents,W.toneMapping=I.toneMapping}function qs(v,I,W,B,z){I.isScene!==!0&&(I=ne),Ut.resetTextureUnits();let ft=I.fog,Tt=B.isMeshStandardMaterial||B.isMeshLambertMaterial||B.isMeshPhongMaterial?I.environment:null,pt=et===null?R.outputColorSpace:et.isXRRenderTarget===!0?et.texture.colorSpace:qt.workingColorSpace,yt=B.isMeshStandardMaterial||B.isMeshLambertMaterial&&!B.envMap||B.isMeshPhongMaterial&&!B.envMap,Ct=M.get(B.envMap||Tt,yt),Ft=B.vertexColors===!0&&!!W.attributes.color&&W.attributes.color.itemSize===4,Xt=!!W.attributes.tangent&&(!!B.normalMap||B.anisotropy>0),Et=!!W.morphAttributes.position,Wt=!!W.morphAttributes.normal,xe=!!W.morphAttributes.color,le=Cn;B.toneMapped&&(et===null||et.isXRRenderTarget===!0)&&(le=R.toneMapping);let ae=W.morphAttributes.position||W.morphAttributes.normal||W.morphAttributes.color,Ne=ae!==void 0?ae.length:0,At=Rt.get(B),Ge=b.state.lights;if(te===!0&&(Ee===!0||v!==it)){let de=v===it&&B.id===Y;K.setState(B,v,de)}let Kt=!1,hi=!1;B.version===At.__version?At.needsLights&&At.lightsStateVersion!==Ge.state.version||z.isBatchedMesh&&At.batching===!1||!z.isBatchedMesh&&At.batching===!0||z.isBatchedMesh&&At.batchingColor===!0&&z._colorsTexture===null||z.isBatchedMesh&&At.batchingColor===!1&&z._colorsTexture!==null||z.isInstancedMesh&&At.instancing===!1||!z.isInstancedMesh&&At.instancing===!0||z.isSkinnedMesh&&At.skinning===!1||!z.isSkinnedMesh&&At.skinning===!0||z.isInstancedMesh&&At.instancingColor===!0&&z.instanceColor===null||z.isInstancedMesh&&At.instancingColor===!1&&z.instanceColor!==null||z.isInstancedMesh&&At.instancingMorph===!0&&z.morphTexture===null||z.isInstancedMesh&&At.instancingMorph===!1&&z.morphTexture!==null||At.envMap!==Ct||B.fog===!0&&At.fog!==ft||At.numClippingPlanes!==void 0&&(At.numClippingPlanes!==K.numPlanes||At.numIntersection!==K.numIntersection)||At.vertexAlphas!==Ft||At.vertexTangents!==Xt||At.morphTargets!==Et||At.morphNormals!==Wt||At.morphColors!==xe||At.morphTargetsCount!==Ne||At.numLightProbeGrids!==oo(b.state.lightProbeGridArray)?Kt=!0:(At.outputColorSpace!==pt||At.toneMapping!==le)&&(hi=!0):(Kt=!0,At.__version=B.version);let Ue=At.currentProgram;(Kt===!0||hi===!0)&&(Ue=hi===!0?Ws(B,I,z,pt,le):ci(B,I,z),G&&B.isNodeMaterial&&G.onUpdateProgram(B,Ue,At));let Zs=!1,qn=!1,ui=!1,$t=Ue.getUniforms(),Ce=At.uniforms;if(dt.useProgram(Ue.program)&&(Zs=!0,qn=!0,ui=!0),B.id!==Y&&(Y=B.id,qn=!0),Zs||it!==v){dt.buffers.depth.getReversed()&&v.reversedDepth!==!0&&(v._reversedDepth=!0,v.updateProjectionMatrix()),$t.setValue(P,"projectionMatrix",v.projectionMatrix),$t.setValue(P,"viewMatrix",v.matrixWorldInverse);let be=$t.map.cameraPosition;be!==void 0&&be.setValue(P,ke.setFromMatrixPosition(v.matrixWorld)),oe.logarithmicDepthBuffer&&$t.setValue(P,"logDepthBufFC",2/(Math.log(v.far+1)/Math.LN2)),(B.isMeshPhongMaterial||B.isMeshToonMaterial||B.isMeshLambertMaterial||B.isMeshBasicMaterial||B.isMeshStandardMaterial||B.isShaderMaterial)&&$t.setValue(P,"isOrthographic",v.isOrthographicCamera===!0),it!==v&&(it=v,qn=!0,ui=!0)}if(At.needsLights&&(Ge.state.sunShadowMap.length>0&&$t.setValue(P,"sunShadowMap",Ge.state.sunShadowMap,Ut),Ge.state.directionalShadowMap.length>0&&$t.setValue(P,"directionalShadowMap",Ge.state.directionalShadowMap,Ut),Ge.state.spotShadowMap.length>0&&$t.setValue(P,"spotShadowMap",Ge.state.spotShadowMap,Ut),Ge.state.pointShadowMap.length>0&&$t.setValue(P,"pointShadowMap",Ge.state.pointShadowMap,Ut)),z.isSkinnedMesh){$t.setOptional(P,z,"bindMatrix"),$t.setOptional(P,z,"bindMatrixInverse");let de=z.skeleton;de&&(de.boneTexture===null&&de.computeBoneTexture(),$t.setValue(P,"boneTexture",de.boneTexture,Ut))}z.isBatchedMesh&&($t.setOptional(P,z,"batchingTexture"),$t.setValue(P,"batchingTexture",z._matricesTexture,Ut),$t.setOptional(P,z,"batchingIdTexture"),$t.setValue(P,"batchingIdTexture",z._indirectTexture,Ut),$t.setOptional(P,z,"batchingColorTexture"),z._colorsTexture!==null&&$t.setValue(P,"batchingColorTexture",z._colorsTexture,Ut));let un=W.morphAttributes;if((un.position!==void 0||un.normal!==void 0||un.color!==void 0)&&E.update(z,W,Ue),(qn||At.receiveShadow!==z.receiveShadow)&&(At.receiveShadow=z.receiveShadow,$t.setValue(P,"receiveShadow",z.receiveShadow)),(B.isMeshStandardMaterial||B.isMeshLambertMaterial||B.isMeshPhongMaterial)&&B.envMap===null&&I.environment!==null&&(Ce.envMapIntensity.value=I.environmentIntensity),Ce.dfgLUT!==void 0&&(Ce.dfgLUT.value=ug()),qn){if($t.setValue(P,"toneMappingExposure",R.toneMappingExposure),At.needsLights&&Ys(Ce,ui),ft&&B.fog===!0&&lt.refreshFogUniforms(Ce,ft),lt.refreshMaterialUniforms(Ce,B,H,wt,b.state.transmissionRenderTarget[v.id]),At.needsLights&&At.numLightProbeGrids>0){let de=A,be=0;for(let Sn of b.state.lightProbeGridArray)Sn.texture!==null&&(de.textures[be]=Sn.texture,de.min[be]=Sn.boundingBox.min,de.max[be]=Sn.boundingBox.max,de.resolution[be]=Sn.resolution,de.intensity[be]=Sn.intensity,be++);for(let Sn in de)de[Sn].length=be;Ce.probesSH.value=de.textures,Ce.probesMin.value=de.min,Ce.probesMax.value=de.max,Ce.probesResolution.value=de.resolution,Ce.probesIntensity.value=de.intensity}es.upload(P,Xs(At),Ce,Ut)}if(B.isShaderMaterial&&B.uniformsNeedUpdate===!0&&(es.upload(P,Xs(At),Ce,Ut),B.uniformsNeedUpdate=!1),B.isSpriteMaterial&&$t.setValue(P,"center",z.center),$t.setValue(P,"modelViewMatrix",z.modelViewMatrix),$t.setValue(P,"normalMatrix",z.normalMatrix),$t.setValue(P,"modelMatrix",z.matrixWorld),B.uniformsGroups!==void 0){let de=B.uniformsGroups;for(let be=0,Sn=de.length;be<Sn;be++){let Bl=de[be];J.update(Bl,Ue),J.bind(Bl,Ue)}}return Ue}function Ys(v,I){v.ambientLightColor.needsUpdate=I,v.sunLights.needsUpdate=I,v.sunLightShadows.needsUpdate=I,v.directionalLights.needsUpdate=I,v.directionalLightShadows.needsUpdate=I,v.pointLights.needsUpdate=I,v.pointLightShadows.needsUpdate=I,v.spotLights.needsUpdate=I,v.spotLightShadows.needsUpdate=I,v.rectAreaLights.needsUpdate=I,v.hemisphereLights.needsUpdate=I}function ue(v){return v.isMeshLambertMaterial||v.isMeshToonMaterial||v.isMeshPhongMaterial||v.isMeshStandardMaterial||v.isShadowMaterial||v.isShaderMaterial&&v.lights===!0}this.getActiveCubeFace=function(){return tt},this.getActiveMipmapLevel=function(){return V},this.getRenderTarget=function(){return et},this.setRenderTargetTextures=function(v,I,W){let B=Rt.get(v);B.__autoAllocateDepthBuffer=v.resolveDepthBuffer===!1,B.__autoAllocateDepthBuffer===!1&&(B.__useRenderToTexture=!1),Rt.get(v.texture).__webglTexture=I,Rt.get(v.depthTexture).__webglTexture=B.__autoAllocateDepthBuffer?void 0:W,B.__hasExternalTextures=!0},this.setRenderTargetFramebuffer=function(v,I){let W=Rt.get(v);W.__webglFramebuffer=I,W.__useDefaultFramebuffer=I===void 0},this.setRenderTarget=function(v,I=0,W=0){et=v,tt=I,V=W;let B=null,z=!1,ft=!1;if(v){let pt=Rt.get(v);if(pt.__useDefaultFramebuffer!==void 0){dt.bindFramebuffer(P.FRAMEBUFFER,pt.__webglFramebuffer),_t.copy(v.viewport),gt.copy(v.scissor),zt=v.scissorTest,dt.viewport(_t),dt.scissor(gt),dt.setScissorTest(zt),Y=-1;return}else if(pt.__webglFramebuffer===void 0)Ut.setupRenderTarget(v);else if(pt.__hasExternalTextures)Ut.rebindTextures(v,Rt.get(v.texture).__webglTexture,Rt.get(v.depthTexture).__webglTexture);else if(v.depthBuffer){let Ft=v.depthTexture;if(pt.__boundDepthTexture!==Ft){if(Ft!==null&&Rt.has(Ft)&&(v.width!==Ft.image.width||v.height!==Ft.image.height))throw new Error("THREE.WebGLRenderer: Attached DepthTexture is initialized to the incorrect size.");Ut.setupDepthRenderbuffer(v)}}let yt=v.texture;(yt.isData3DTexture||yt.isDataArrayTexture||yt.isCompressedArrayTexture)&&(ft=!0);let Ct=Rt.get(v).__webglFramebuffer;v.isWebGLCubeRenderTarget?(Array.isArray(Ct[I])?B=Ct[I][W]:B=Ct[I],z=!0):v.samples>0&&Ut.useMultisampledRTT(v)===!1?B=Rt.get(v).__webglMultisampledFramebuffer:Array.isArray(Ct)?B=Ct[W]:B=Ct,_t.copy(v.viewport),gt.copy(v.scissor),zt=v.scissorTest}else _t.copy(Pt).multiplyScalar(H).round(),gt.copy(Ot).multiplyScalar(H).round(),zt=se;if(W!==0&&(B=L),dt.bindFramebuffer(P.FRAMEBUFFER,B)&&dt.drawBuffers(v,B),dt.viewport(_t),dt.scissor(gt),dt.setScissorTest(zt),z){let pt=Rt.get(v.texture);P.framebufferTexture2D(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_CUBE_MAP_POSITIVE_X+I,pt.__webglTexture,W)}else if(ft){let pt=I;for(let yt=0;yt<v.textures.length;yt++){let Ct=Rt.get(v.textures[yt]);P.framebufferTextureLayer(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0+yt,Ct.__webglTexture,W,pt)}}else if(v!==null&&W!==0){let pt=Rt.get(v.texture);P.framebufferTexture2D(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_2D,pt.__webglTexture,W)}Y=-1};function Mn(v){let I=Rt.get(v);return(I.__readFormat!==v.format||I.__readType!==v.type)&&(I.__readFormat=v.format,I.__readType=v.type,I.__formatReadable=oe.textureFormatReadable(v.format),I.__typeReadable=oe.textureTypeReadable(v.type)),I}this.readRenderTargetPixels=function(v,I,W,B,z,ft,Tt,pt=0){if(!(v&&v.isWebGLRenderTarget)){Nt("WebGLRenderer.readRenderTargetPixels: renderTarget is not THREE.WebGLRenderTarget.");return}let yt=Rt.get(v).__webglFramebuffer;if(v.isWebGLCubeRenderTarget&&Tt!==void 0&&(yt=yt[Tt]),Array.isArray(yt)&&(yt=yt[0]),yt){let Ct=dt.getBoundFramebuffer(P.READ_FRAMEBUFFER);dt.bindFramebuffer(P.READ_FRAMEBUFFER,yt);try{let Ft=v.textures[pt],Xt=Ft.format,Et=Ft.type;v.textures.length>1&&P.readBuffer(P.COLOR_ATTACHMENT0+pt);let Wt=Mn(Ft);if(Wt.__formatReadable===!1){Nt("WebGLRenderer.readRenderTargetPixels: renderTarget is not in RGBA or implementation defined format.");return}if(Wt.__typeReadable===!1){Nt("WebGLRenderer.readRenderTargetPixels: renderTarget is not in UnsignedByteType or implementation defined type.");return}I>=0&&I<=v.width-B&&W>=0&&W<=v.height-z&&P.readPixels(I,W,B,z,ot.convert(Xt),ot.convert(Et),ft)}finally{dt.bindFramebuffer(P.READ_FRAMEBUFFER,Ct)}}},this.readRenderTargetPixelsAsync=async function(v,I,W,B,z,ft,Tt,pt=0){if(!(v&&v.isWebGLRenderTarget))throw new Error("THREE.WebGLRenderer.readRenderTargetPixels: renderTarget is not THREE.WebGLRenderTarget.");let yt=Rt.get(v).__webglFramebuffer;if(v.isWebGLCubeRenderTarget&&Tt!==void 0&&(yt=yt[Tt]),Array.isArray(yt)&&(yt=yt[0]),yt)if(I>=0&&I<=v.width-B&&W>=0&&W<=v.height-z){let Ct=dt.getBoundFramebuffer(P.READ_FRAMEBUFFER);dt.bindFramebuffer(P.READ_FRAMEBUFFER,yt);let Ft=v.textures[pt],Xt=Ft.format,Et=Ft.type;v.textures.length>1&&P.readBuffer(P.COLOR_ATTACHMENT0+pt);let Wt=Mn(Ft);if(Wt.__formatReadable===!1)throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: renderTarget is not in RGBA or implementation defined format.");if(Wt.__typeReadable===!1)throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: renderTarget is not in UnsignedByteType or implementation defined type.");let xe=P.createBuffer();P.bindBuffer(P.PIXEL_PACK_BUFFER,xe),P.bufferData(P.PIXEL_PACK_BUFFER,ft.byteLength,P.STREAM_READ),P.readPixels(I,W,B,z,ot.convert(Xt),ot.convert(Et),0),P.bindBuffer(P.PIXEL_PACK_BUFFER,null),dt.bindFramebuffer(P.READ_FRAMEBUFFER,Ct);let le=P.fenceSync(P.SYNC_GPU_COMMANDS_COMPLETE,0);return P.flush(),await $c(P,le,4),P.bindBuffer(P.PIXEL_PACK_BUFFER,xe),P.getBufferSubData(P.PIXEL_PACK_BUFFER,0,ft),P.bindBuffer(P.PIXEL_PACK_BUFFER,null),P.deleteBuffer(xe),P.deleteSync(le),ft}else throw new Error("THREE.WebGLRenderer.readRenderTargetPixelsAsync: requested read bounds are out of range.")},this.copyFramebufferToTexture=function(v,I=null,W=0){let B=Math.pow(2,-W),z=Math.floor(v.image.width*B),ft=Math.floor(v.image.height*B),Tt=I!==null?I.x:0,pt=I!==null?I.y:0;Ut.setTexture2D(v,0),dt.activeTexture(P.TEXTURE0),P.copyTexSubImage2D(P.TEXTURE_2D,W,0,0,Tt,pt,z,ft),dt.unbindTexture()},this.copyTextureToTexture=function(v,I,W=null,B=null,z=0,ft=0){let Tt,pt,yt,Ct,Ft,Xt,Et,Wt,xe,le=v.isCompressedTexture?v.mipmaps[ft]:v.image;if(W!==null)Tt=W.max.x-W.min.x,pt=W.max.y-W.min.y,yt=W.isBox3?W.max.z-W.min.z:1,Ct=W.min.x,Ft=W.min.y,Xt=W.isBox3?W.min.z:0;else{let $t=Math.pow(2,-z);Tt=Math.floor(v.width*$t),pt=Math.floor(v.height*$t),v.isDataArrayTexture?yt=le.depth:v.isData3DTexture?yt=Math.floor(le.depth*$t):yt=1,Ct=0,Ft=0,Xt=0}B!==null?(Et=B.x,Wt=B.y,xe=B.z):(Et=0,Wt=0,xe=0);let ae=ot.convert(I.format),Ne=ot.convert(I.type),At;I.isData3DTexture?(Ut.setTexture3D(I,0),At=P.TEXTURE_3D):I.isDataArrayTexture||I.isCompressedArrayTexture?(Ut.setTexture2DArray(I,0),At=P.TEXTURE_2D_ARRAY):(Ut.setTexture2D(I,0),At=P.TEXTURE_2D),dt.activeTexture(P.TEXTURE0),dt.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,I.flipY),dt.pixelStorei(P.UNPACK_PREMULTIPLY_ALPHA_WEBGL,I.premultiplyAlpha),dt.pixelStorei(P.UNPACK_ALIGNMENT,I.unpackAlignment);let Ge=dt.getParameter(P.UNPACK_ROW_LENGTH),Kt=dt.getParameter(P.UNPACK_IMAGE_HEIGHT),hi=dt.getParameter(P.UNPACK_SKIP_PIXELS),Ue=dt.getParameter(P.UNPACK_SKIP_ROWS),Zs=dt.getParameter(P.UNPACK_SKIP_IMAGES);dt.pixelStorei(P.UNPACK_ROW_LENGTH,le.width),dt.pixelStorei(P.UNPACK_IMAGE_HEIGHT,le.height),dt.pixelStorei(P.UNPACK_SKIP_PIXELS,Ct),dt.pixelStorei(P.UNPACK_SKIP_ROWS,Ft),dt.pixelStorei(P.UNPACK_SKIP_IMAGES,Xt);let qn=v.isDataArrayTexture||v.isData3DTexture,ui=I.isDataArrayTexture||I.isData3DTexture;if(v.isDepthTexture){let $t=Rt.get(v),Ce=Rt.get(I),un=Rt.get($t.__renderTarget),de=Rt.get(Ce.__renderTarget);dt.bindFramebuffer(P.READ_FRAMEBUFFER,un.__webglFramebuffer),dt.bindFramebuffer(P.DRAW_FRAMEBUFFER,de.__webglFramebuffer);for(let be=0;be<yt;be++)qn&&(P.framebufferTextureLayer(P.READ_FRAMEBUFFER,P.COLOR_ATTACHMENT0,Rt.get(v).__webglTexture,z,Xt+be),P.framebufferTextureLayer(P.DRAW_FRAMEBUFFER,P.COLOR_ATTACHMENT0,Rt.get(I).__webglTexture,ft,xe+be)),P.blitFramebuffer(Ct,Ft,Ct+Tt,Ft+pt,Et,Wt,Et+Tt,Wt+pt,P.DEPTH_BUFFER_BIT,P.NEAREST);dt.bindFramebuffer(P.READ_FRAMEBUFFER,null),dt.bindFramebuffer(P.DRAW_FRAMEBUFFER,null)}else if(z!==0||v.isRenderTargetTexture||Rt.has(v)){let $t=Rt.get(v),Ce=Rt.get(I);dt.bindFramebuffer(P.READ_FRAMEBUFFER,k),dt.bindFramebuffer(P.DRAW_FRAMEBUFFER,X);for(let un=0;un<yt;un++)qn?P.framebufferTextureLayer(P.READ_FRAMEBUFFER,P.COLOR_ATTACHMENT0,$t.__webglTexture,z,Xt+un):P.framebufferTexture2D(P.READ_FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_2D,$t.__webglTexture,z),ui?P.framebufferTextureLayer(P.DRAW_FRAMEBUFFER,P.COLOR_ATTACHMENT0,Ce.__webglTexture,ft,xe+un):P.framebufferTexture2D(P.DRAW_FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_2D,Ce.__webglTexture,ft),z!==0?P.blitFramebuffer(Ct,Ft,Ct+Tt,Ft+pt,Et,Wt,Et+Tt,Wt+pt,P.COLOR_BUFFER_BIT,P.NEAREST):ui?P.copyTexSubImage3D(At,ft,Et,Wt,xe+un,Ct,Ft,Tt,pt):P.copyTexSubImage2D(At,ft,Et,Wt,Ct,Ft,Tt,pt);dt.bindFramebuffer(P.READ_FRAMEBUFFER,null),dt.bindFramebuffer(P.DRAW_FRAMEBUFFER,null)}else ui?v.isDataTexture||v.isData3DTexture?P.texSubImage3D(At,ft,Et,Wt,xe,Tt,pt,yt,ae,Ne,le.data):I.isCompressedArrayTexture?P.compressedTexSubImage3D(At,ft,Et,Wt,xe,le.width,le.height,yt,ae,le.data):P.texSubImage3D(At,ft,Et,Wt,xe,Tt,pt,yt,ae,Ne,le):v.isDataTexture?P.texSubImage2D(P.TEXTURE_2D,ft,Et,Wt,Tt,pt,ae,Ne,le.data):v.isCompressedTexture?P.compressedTexSubImage2D(P.TEXTURE_2D,ft,Et,Wt,le.width,le.height,ae,le.data):P.texSubImage2D(P.TEXTURE_2D,ft,Et,Wt,Tt,pt,ae,Ne,le);dt.pixelStorei(P.UNPACK_ROW_LENGTH,Ge),dt.pixelStorei(P.UNPACK_IMAGE_HEIGHT,Kt),dt.pixelStorei(P.UNPACK_SKIP_PIXELS,hi),dt.pixelStorei(P.UNPACK_SKIP_ROWS,Ue),dt.pixelStorei(P.UNPACK_SKIP_IMAGES,Zs),ft===0&&I.generateMipmaps===!0&&I.mipmapsAutoUpdate===!0&&P.generateMipmap(At),dt.unbindTexture()},this.initRenderTarget=function(v){Rt.get(v).__webglFramebuffer===void 0&&Ut.setupRenderTarget(v)},this.initTexture=function(v){v.isCubeTexture?Ut.setTextureCube(v,0):v.isData3DTexture?Ut.setTexture3D(v,0):v.isDataArrayTexture||v.isCompressedArrayTexture?Ut.setTexture2DArray(v,0):Ut.setTexture2D(v,0),dt.unbindTexture()},this.resetState=function(){tt=0,V=0,et=null,dt.reset(),D.reset()},typeof __THREE_DEVTOOLS__<"u"&&__THREE_DEVTOOLS__.dispatchEvent(new CustomEvent("observe",{detail:this}))}get coordinateSystem(){return ln}get outputColorSpace(){return this._outputColorSpace}set outputColorSpace(t){this._outputColorSpace=t;let e=this.getContext();e.drawingBufferColorSpace=qt._getDrawingBufferColorSpace(t),e.unpackColorSpace=qt._getUnpackColorSpace()}};var Uh=window.STASH,Vs=Uh.RM,Je=i=>document.querySelector(i),sv=Je("#stage"),rv=Je("#tunwrap"),dg=Je("#tun"),av=Je("#log"),ov=Je("#lc"),Fl="#D42A1E",ro=(i,t=0,e=1)=>i<t?t:i>e?e:i,Le=(i,t,e)=>{let n=ro((e-i)/(t-i));return n*n*(3-2*n)},ve=(i,t)=>{let e=Math.sin(i*127.1+t*311.7)*43758.5453;return e-Math.floor(e)},Ol=[[2,0,.6],[2,1,1],[2,2,1],[0,3,.65],[2,3,1],[4,3,.65],[1,4,1],[2,4,1],[3,4,1],[2,5,1]],fg=i=>`<svg viewBox="0 0 20 24">${Ol.map(([t,e,n])=>`<rect x="${t*4+.3}" y="${e*4+.3}" width="3.4" height="3.4" fill="${i}" opacity="${n}"/>`).join("")}</svg>`;Je("#vm")&&(Je("#vm").innerHTML=fg(Fl));var ao=[["youtube.com","video","YouTube"],["x.com","video","X"],["pinterest.com","photo","Pinterest"],["soundcloud.com","audio","Music"],["instagram.com","photo","Instagram"],["reddit.com","gif","Reddit"],["bandcamp.com","audio","Music"],["vimeo.com","video","Vimeo"],["tumblr.com","photo","Tumblr"],["bsky.app","post","Bluesky"],["music.youtube.com","audio","YouTube/Podcasts"],["tiktok.com","video","TikTok"]];(()=>{let i=Je("#ht");if(!i)return;let t=i.getContext("2d"),e,n;function s(c){let u=i.getBoundingClientRect(),m=Math.min(devicePixelRatio||1,2);e=u.width,n=u.height,i.width!==Math.round(e*m)&&(i.width=e*m,i.height=n*m),t.setTransform(m,0,0,m,0,0),t.clearRect(0,0,e,n);let h=Math.min(n*.7/6,e*.7/5),g=e/2-2.5*h,_=n/2-3*h,y=e<500?7:9;for(let f=y/2;f<n;f+=y)for(let p=y/2+(f/y|0)%2*y/2;p<e;p+=y){let T=(p-g)/h,C=(f-_)/h,A=9,w=1;for(let[S,N,R]of Ol){let F=Math.abs(T-(S+.5))-.4,G=Math.abs(C-(N+.5))-.4,L=F<=0&&G<=0?Math.max(F,G):Math.hypot(Math.max(F,0),Math.max(G,0));L<A&&(A=L,w=R)}let b=A<=0?.92*w:Math.exp(-A*2.2)*.5;if(b+=.06*Math.sin(p*.02+f*.015+c*6e-4),b<.04)continue;let d=y*.5*Math.sqrt(Math.min(1,b));t.fillStyle=A<=0?"#f3f1ec":"rgba(243,241,236,.75)",t.beginPath(),t.arc(p,f,d,0,6.283),t.fill()}}let r=!1,a=0,o=0,l=c=>{if(!r){a=0;return}c-o>80&&(s(c),o=c),a=requestAnimationFrame(l)};s(0),addEventListener("resize",()=>s(performance.now())),Vs||Uh.whenVisible(i,()=>{r=!0,a||(a=requestAnimationFrame(l))},()=>{r=!1})})();var oi=()=>innerWidth<760,me={fov:()=>oi()?84:76,cam:()=>oi()?[0,-.2,4.4]:[0,-.35,4.2],look:()=>oi()?[0,.05,-10]:[0,.05,-10],rest:()=>oi()?[0,1.5,1.35]:[0,1.24,1.05],arc:()=>oi()?[0,2.6,-7]:[0,2.8,-8],far:-46,roll:.9,bend:[25,12],lookAhead:-16,logo:()=>oi()?[0,.75,1.4]:[0,.62,1.1],endCam:[0,0,6.2],endLook:[0,0,-10]},_e=null;try{_e=new eo({canvas:dg,antialias:!0,alpha:!0,powerPreference:"high-performance"})}catch{}var pg=Je("#dive"),so=Je(".dive-in"),Wn=document.documentElement,Ai=Je("#ink"),Ht=Ai.getContext("2d");function mg(i){let[t,e]=ao[i%ao.length],n=360,s=210,r=document.createElement("canvas");r.width=n,r.height=s;let a=r.getContext("2d");a.fillStyle="#fbfaf7",a.fillRect(0,0,n,s),a.strokeStyle="#111110",a.lineWidth=3,a.strokeRect(1.5,1.5,n-3,s-3);let o=9,l=11,c=18,u=18;for(let h=0;h<o;h++)for(let g=0;g<o;g++){let _=ve(i*7+g,h+i),y=e==="audio"?h>o-2-Math.round(_*6):_>.45;a.fillStyle=y?"#111110":"#11111022",a.beginPath(),a.arc(c+g*l+l/2,u+h*l+l/2,y?4:2.2,0,7),a.fill()}a.fillStyle="#7d7b75",a.font='500 15px "Azeret Mono",monospace',a.fillText(e.toUpperCase(),134,40),a.fillStyle="#111110",a.font="700 26px Archivo,sans-serif",a.fillText(t,134,74),a.fillStyle="#1111101f",a.fillRect(134,92,180,8),a.fillRect(134,110,120,8),a.fillStyle=Fl,a.fillRect(18,s-34,12,12),a.fillStyle="#4a4945",a.font='500 15px "Azeret Mono",monospace',a.fillText("\u2192 Vault",38,s-23);let m=new $i(r);return m.colorSpace=Be,m.anisotropy=4,m}function gg(i){let[t,e]=ao[i%ao.length],n=360,s=210,r=document.createElement("canvas");r.width=n,r.height=s;let a=r.getContext("2d");a.fillStyle="#141415",a.fillRect(0,0,n,s),a.strokeStyle="#EDEBE5",a.lineWidth=2,a.strokeRect(1,1,n-2,s-2),a.fillStyle="#EDEBE5",[[0,0],[n-7,0],[0,s-7],[n-7,s-7]].forEach(([h,g])=>a.fillRect(h,g,7,7));let o=9,l=11,c=18,u=18;for(let h=0;h<o;h++)for(let g=0;g<o;g++){let _=ve(i*7+g,h+i),y=e==="audio"?h>o-2-Math.round(_*6):_>.45;a.fillStyle=y?"#EDEBE5":"#EDEBE526",a.beginPath(),a.arc(c+g*l+l/2,u+h*l+l/2,y?4:2.2,0,7),a.fill()}a.fillStyle="#8f8d86",a.font='500 15px "Azeret Mono",monospace',a.fillText(e.toUpperCase(),134,40),a.fillStyle="#EDEBE5",a.font="700 26px Archivo,sans-serif",a.fillText(t,134,74),a.fillStyle="#EDEBE51f",a.fillRect(134,92,180,8),a.fillRect(134,110,120,8),a.fillStyle=Fl,a.fillRect(18,s-34,12,12),a.fillStyle="#b9b7b0",a.font='500 15px "Azeret Mono",monospace',a.fillText("\u2192 Vault",38,s-23);let m=new $i(r);return m.colorSpace=Be,m.anisotropy=4,m}var Fh=3;var zPh=[0,1,.4,2],zWv=[.03,.047,.026,.041];
function Ti(i,t,e,n){let d=Math.max(0,Fh-i),f=(p,q,o)=>Math.sin(p+q*d)-Math.sin(p)-o*q*d*Math.cos(p);
  n.x=me.bend[0]*e*(f(zPh[0],zWv[0],1)+.2*f(zPh[1],zWv[1],1));n.y=me.bend[1]*e*(f(zPh[2],zWv[2],1)+.2*f(zPh[3],zWv[3],1));return n}
var Nh=`uniform float uBend,uT,uAX,uAY;uniform vec4 uPh;float bf(float p,float q,float d){return sin(p+q*d)-sin(p)-q*d*cos(p);}
vec2 bend(float z){float d=max(0.0,${Fh.toFixed(1)}-z);return uBend*vec2(uAX*(bf(uPh.x,.03,d)+.2*bf(uPh.y,.047,d)),uAY*(bf(uPh.z,.026,d)+.2*bf(uPh.w,.041,d)));}
uniform float uTw,uR,uWp;uniform vec3 uSh;uniform vec2 uCn,uVw;
vec2 tube(vec2 p,float z){float t=atan(p.y,p.x);vec2 c=abs(vec2(cos(t),sin(t)))/uSh.xy+1e-4;float k=pow(pow(c.x,uSh.z)+pow(c.y,uSh.z),-1.0/uSh.z);float a=t+uTw*max(0.0,-z)*.03;return vec2(cos(a),sin(a))*length(p)*k;}
vec4 lens(vec4 g){if(uWp<.001||g.w<=.05)return g;vec2 q=(g.xy/g.w-uCn)*.5*uVw;float d=(length(q)-uR)/(.22*uR+24.0);q*=1.0+uWp*.42*exp(-d*d);g.xy=(uCn+q/(.5*uVw))*g.w;return g;}`,
PF=`uniform float uT,uR,uRim;uniform vec2 uC;uniform vec3 uInkA,uInkB,uHotA,uHotB;
float rimR(vec2 d){float a=atan(d.y,d.x);return uR*(1.0+.045*sin(a*5.0+uT*5.0)+.025*sin(a*11.0-uT*8.0));}
float prt(){if(uR<-.5)return -uR-1.0;vec2 d=gl_FragCoord.xy-uC;return uR<1.0?0.0:1.0-smoothstep(-1.5,1.5,length(d)-rimR(d));}`,
zHex=h=>[1,3,5].map(k=>parseInt(h.slice(k,k+2),16)/255),
/* the dimensions. g: background from the far end outwards, l/f/s: arrow line, face, side, sh: tube cross-section, sz: tile size */
DIM=[
 {n:"",li:0,g:["#0B0B0C","#0B0B0C","#0B0B0C"],ink:"#EDEBE5",hot:"#D42A1E",l:"#F1EFEA",f:"#0B0B0C",s:"#29292b",sh:[1,1,2],sz:[1,1]},
 {st:1,n:"YouTube",li:0,g:["#8A1026","#2A0A10","#0B0B0D"],ink:"#FFFFFF",hot:"#FF0033",l:"#FFFFFF",f:"#8E0D21",s:"#4A0611",sh:[1.95,1.25,6],sz:[1.1,1.05]},
 {st:2,n:"Instagram",li:0,g:["#3A3570","#110D22","#07060D"],ink:"#FFFFFF",hot:"#FF5FA2",lab:"#FFFFFF",l:"#8D8378",f:"#D62B70",s:"#8A2A9E",sh:[1.6,1.6,2],sz:[.8,1.36]},
 {st:3,n:"X",li:0,g:["#9CD3FF","#0B2233","#000000"],ink:"#FFFFFF",hot:"#1D9BF0",l:"#FFFFFF",f:"#000000",s:"#2A2E33",f2:"#2C4152",s2:"#070B10",sh:[1.9,1.4,8],sz:[1.12,.92]},
 {st:5,n:"Pinterest",li:1,g:["#FFFDF8","#FFF1EE","#FBDDDD"],ink:"#FFFFFF",hot:"#E60023",l:"#4A1712",f:"#FFFFFF",s:"#F6C9CF",sh:[1.6,1.5,2.4],sz:[.72,1.7]},
 {n:"Light",li:1,g:["#F3F1EC","#F3F1EC","#F3F1EC"],ink:"#111110",hot:"#D42A1E",l:"#111110",f:"#F3F1EC",s:"#d3d0c6",sh:[1,1,2],sz:[1,1]},
 {st:6,n:"Tumblr",li:0,g:["#2C6BFF","#00224A","#001935"],ink:"#FFFFFF",hot:"#00B8FF",l:"#001935",lab:"#FFFFFF",f:"#FFFFFF",s:"#A9BBD6",tp:"#E3ECFA",sh:[1.5,1.5,2],sz:[1,1]},
 {st:7,n:"Reddit",li:0,g:["#FFF1E8","#FF6A2B","#FF4500"],ink:"#FFFFFF",hot:"#FFD0B5",l:"#3A0F00",lab:"#FFFFFF",f:"#FF5A1F",s:"#B83200",tp:"#FF9A6B",sh:[1.8,1.35,3],sz:[1,1]},
 {st:8,n:"Twitch",li:0,g:["#E5D4FF","#6A2BD9","#18181B"],ink:"#FFFFFF",hot:"#00F593",l:"#0E0E10",lab:"#FFFFFF",f:"#9146FF",s:"#5A1FB8",tp:"#C9A6FF",sh:[1.7,1.6,8],sz:[1,1]}];
Object.assign(DIM[7],{st:1.5,l:"#17110B",sh:[1.76,1.5,4.3]});
DIM[13]={st:13,n:"TikTok",li:0,g:["#25F4EE","#1A1A1D","#050506"],ink:"#FFFFFF",hot:"#25F4EE",l:"#050506",lab:"#FFFFFF",f:"#17171A",s:"#FE2C55",tp:"#25F4EE",sh:[1.8,1.5,8],sz:[1,1]};
DIM[14]={st:14,n:"SoundCloud",li:0,g:["#FFE3CC","#FF7A1A","#E84E00"],ink:"#FFFFFF",hot:"#FFE0C2",l:"#3A1200",lab:"#FFFFFF",f:"#FF7700",s:"#C23F00",tp:"#FFB46B",sh:[1.6,1.6,2],sz:[1,1]};
/* the order, the seconds spent in each, and the seconds it takes to pass into it */
const zNX={1:2,2:4,4:7,7:3,3:8,8:6,6:13,13:14},zDw={1:6,2:6,4:3.8,7:4.5,3:1.55,8:.68,6:.55,13:.4,14:.3},zDr={7:.8,3:.55,8:.36,6:.32,13:.28,14:.25},zQk=k=>k>5&&k!==7,
/* the last stretch: places you have just been, each stop shorter than the last, from a third of a second down to a tenth, and then straight out. The order is chosen so the brightness climbs (or falls) steadily into the mode you are heading for: nothing strobes */
zBurstRun=[3,2,8,1,7,4],zBurstBack=[4,7,1,8,2,3],zBurstT=[.33,.27,.22,.17,.135,.105],zLapStep=1.5;let zFq=0,zBq=null,zLap=0,zBv=0;
const zIm={},zReady=new Promise(ok=>{for(const k of["egg","dog","pluto","cup","tacos"]){zIm[k]=new Image;zIm[k].src="media/"+k+".svg"}Promise.all(Object.values(zIm).map(m=>m.decode().catch(()=>{}))).then(ok)}),
PICS={1:["yt0", "yt1", "yt2", "yt3", "yt4", "yt5", "yt6", "yt7", "yt8", "yt37", "yt9", "yt10", "yt11", "yt12", "yt13", "yt14", "yt15", "yt16", "yt17", "yt18", "yt19", "yt20", "yt21", "yt22", "yt23", "yt24", "yt25", "yt26", "yt27", "yt28", "yt29", "yt30", "yt31", "yt32", "yt33", "yt34", "yt35", "yt36"],2:["egg","dog","pluto","cup","tacos"],4:["pin0","pin1","pin2","pin3","pin6","pin4","pin5","pin7"]},
CRED={2:["World record egg, Jan 2019","First photo ever, Jul 2010","Pluto up close, Jul 2015","World Cup win, Dec 2022","Second photo ever: tacos"],4:["Pomegranate tart","Amalfi coast at dusk","Lemon cake, upgraded","Custom pet drawings","Green sea turtle","Crater lake","Retro houseplants","Peonies"]},
POSTS=[["The first post","21 Mar 2006",["just setting up","my twttr"]],["The Oscars selfie","3 Mar 2014",["If only Bradley's","arm was longer."]],["The first hashtag","23 Aug 2007",["how do you feel about using","# (pound) for groups."]],["Nuggs for Carter","6 Apr 2017",["A MAN NEEDS","HIS NUGGS"]],["Ice on Mars","20 Jun 2008",["We have ICE!!!!!"]],["Miracle on the Hudson","15 Jan 2009",["There's a plane","in the Hudson."]]],
HEAD=[["history of the entire world, i guess", "bill wurtz"], ["$456,000 Squid Game In Real Life!", "MrBeast"], ["hi, I'm Dream.", "Dream"], ["lofi hip hop radio", "Lofi Girl"], ["Going Tip to Tip with Michael Reeves", "Ludwig"], ["Never Gonna Give You Up", "Rick Astley"], ["Numa Numa", "Gary Brolsma"], ["Me at the zoo", "jawed"], ["The Power of Suggestion", "Vsauce"], ["Fireplace Ambience – Cozy Fire for Relaxation & Background Viewing", "A YouTube classic"], ["Why do YouTube views freeze at 301?", "Numberphile"], ["The Roomba That Screams", "Michael Reeves"], ["STFU", "Pink Guy"], ["b**** lasagna", "PewDiePie"], ["32 Kill Solo Squads", "Ninja"], ["Garlic Bread to the Edge of Space", "Tom Scott"], ["An IQ Too High?", "Real Science"], ["Despacito", "Luis Fonsi"], ["Searching For A World That Doesn't Exist", "Wifies"], ["This Video Has X Views", "Tom Scott"], ["I Crossed Japan Without a Map", "Ludwig"], ["Gangnam Style", "PSY"], ["Keyboard Cat", "A YouTube classic"], ["Teaching a Robot Dog to Pee Beer", "Michael Reeves"], ["Nyan Cat", "A YouTube classic"], ["lofi hip hop radio, live now", "Lofi Girl"], ["Evolution of Dance", "Judson Laipply"], ["Glitter Bomb 1.0", "Mark Rober"], ["What Does The Fox Say?", "Ylvis"], ["The Banach-Tarski Paradox", "Vsauce"], ["Chocolate Rain", "Tay Zonday"], ["Humans Need Not Apply", "CGP Grey"], ["Double Rainbow", "A YouTube classic"], ["All Star", "Smash Mouth"], ["Get Stick Bugged", "A YouTube classic"], ["Sandstorm", "Darude"], ["HEYYEYAAEYAAAEYAEYAA", "A YouTube classic"], ["Surprised Kitty", "A YouTube classic"]],zN=k=>k===1?HEAD.length:k===2?5:k===4?8:6;
const STK={9:["c_sub","y_bell","y_clap","y_live","y_thumb","y_phones","y_chat","y_film","y_popcorn"],10:["p_flower"],11:["n_star2","n_bolt","n_orange","n_spiral","n_skull","n_green","n_tri","n_yellow","n_bolt"]};
/* twelve posts for the endless feed */
function zFeed(){const w=320,h=427,c=document.createElement("canvas");c.width=w*4;c.height=h*3;const x=c.getContext("2d"),m=new $i(c);m.colorSpace="";m.anisotropy=8;
 const T=(s,a,b,z,f,wt=600,al="left",mw)=>{x.fillStyle=f;x.textAlign=al;x.font=wt+" "+z+"px Archivo,sans-serif";x.fillText(s,a,b,mw)},G=(...k)=>{const g=x.createLinearGradient(0,52,w,h-90);k.forEach((q,n)=>g.addColorStop(n/(k.length-1),q));return g},
  big=(L,z,f)=>L.forEach((q,n)=>T(q,w/2,52+142+(n-(L.length-1)/2)*z*1.02+z*.34,z,f,900,"center",w-36)),im=k=>()=>{const g=zIm[k];if(g&&g.naturalWidth){const q=Math.max(w/g.naturalWidth,284/g.naturalHeight),a=w/q,b=284/q;x.drawImage(g,(g.naturalWidth-a)/2,(g.naturalHeight-b)/2,a,b,0,52,w,284)}},
  bg=(...k)=>{x.fillStyle=G(...k);x.fillRect(0,52,w,284)};
 const P=[["just.an.egg","still the egg",im("egg")],["one.more","ok this is the last one",()=>{bg("#5B2BD6","#FF3D7F","#FFB347");big(["ONE","MORE","POST"],78,"#fff")}],["very.good.dog","he has seen things",im("dog")],["the.feed","there is no bottom",()=>{bg("#0C0714","#2B0F4A");x.strokeStyle="#FF3D7F";x.lineWidth=11;x.lineCap="round";x.beginPath();for(let q=0;q<=150;q++){const a=q*.17,z=4+q*.82;x[q?"lineTo":"moveTo"](w/2+Math.cos(a)*z,194+Math.sin(a)*z)}x.stroke()}],
  ["night.owl","why are you awake",()=>{bg("#070B24","#1B1450","#3B1D6E");for(let q=0;q<40;q++){x.fillStyle="#fff";x.globalAlpha=.3+.6*ve(q,3);x.fillRect(ve(q,1)*w,52+ve(q,2)*284,2.4,2.4)}x.globalAlpha=1;big(["3:47","AM"],98,"#FFF3C4")}],["far.away.rock","a planet, sort of",im("pluto")],["suggested","because you blinked",()=>{bg("#FF7A3D","#FF3D7F");big(["SUGGESTED","FOR YOU"],54,"#fff");T("you paused for 0.4 seconds",w/2,300,17,"#fff",600,"center")}],["the.trophy","they won. again.",im("cup")],
  ["all.done","just kidding",()=>{bg("#101014","#1E1B2E");x.strokeStyle="#FF3D7F";x.lineWidth=9;x.beginPath();x.arc(w/2,146,42,0,7);x.stroke();x.beginPath();x.moveTo(w/2-19,147);x.lineTo(w/2-5,162);x.lineTo(w/2+21,131);x.stroke();T("You're all caught up",w/2,238,27,"#fff",800,"center");T("here are 4,000 more",w/2,270,20,"#A9A4B8",600,"center")}],["taco.tuesday","it is thursday",im("tacos")],
  ["day.1.of.90","a stranger's holiday",()=>{bg("#35C5EE","#FFE3A8","#F2B56B");x.fillStyle="#FFF6D0";x.beginPath();x.arc(236,122,34,0,7);x.fill();x.fillStyle="#1C8FB8";x.fillRect(0,214,w,44);x.fillStyle="#F2C98A";x.fillRect(0,256,w,80);x.strokeStyle="#6B3F1D";x.lineWidth=11;x.beginPath();x.moveTo(80,300);x.quadraticCurveTo(74,200,104,140);x.stroke();x.fillStyle="#167A4A";for(let q=0;q<6;q++){x.save();x.translate(104,140);x.rotate(q*1.05);x.beginPath();x.ellipse(34,0,38,10,.2,0,7);x.fill();x.restore()}}],["sleep.is.free","ad, ironically",()=>{bg("#B9A7FF","#7B5BE8");x.fillStyle="#fff";x.beginPath();x.roundRect(58,150,204,96,44);x.fill();x.fillStyle="#E9E2FF";x.beginPath();x.roundRect(78,166,164,62,30);x.fill();big(["GO TO BED"],40,"#2B0F5A")}]];
 const go=()=>{P.forEach(([n,k,f],q)=>{x.save();x.translate(q%4*w,Math.floor(q/4)*h);x.beginPath();x.rect(0,0,w,h);x.clip();x.fillStyle="#0E0D13";x.fillRect(0,0,w,h);
   const rg=x.createLinearGradient(12,40,44,10);rg.addColorStop(0,"#FFB347");rg.addColorStop(.5,"#FF3D7F");rg.addColorStop(1,"#5B2BD6");x.strokeStyle=rg;x.lineWidth=3.5;x.beginPath();x.arc(29,26,15,0,7);x.stroke();x.fillStyle=["#FFD27A","#8AD8FF","#C9A6FF","#7CE0A8"][q%4];x.beginPath();x.arc(29,26,10.5,0,7);x.fill();
   T(n,54,24,16,"#fff",700);T((q*7%23+1)+"h",54,41,12,"#8C8799",500);for(let a=0;a<3;a++){x.fillStyle="#fff";x.beginPath();x.arc(w-32+a*8,26,2.1,0,7);x.fill()}
   try{f()}catch{}x.lineWidth=3.4;x.lineJoin="round";x.strokeStyle="#fff";const lk=q%2===0;x.beginPath();x.moveTo(27,373);x.bezierCurveTo(6,360,12,342,27,354);x.bezierCurveTo(42,342,48,360,27,373);if(lk){x.fillStyle="#FF2E55";x.fill()}else x.stroke();x.beginPath();x.arc(68,359,10.5,.9,6.9);x.lineTo(78,371);x.closePath();x.stroke();x.beginPath();x.moveTo(98,349);x.lineTo(120,349);x.lineTo(108,370);x.lineTo(105,357);x.closePath();x.stroke();
   T(k,18,404,17,"#E9E6F2",600,"left",w-36);x.restore()});m.needsUpdate=!0};go();zReady.then(()=>setTimeout(go,250));return m}
/* what streams along the walls of X: one long timeline, thirty-two lines deep, set small */
const zTalk="just setting up my account|saving this for later|this thread is so good|1/37|a thread on why your files keep vanishing|tab 47 of 212|does anyone have the original link|the link is dead|ok but why is this so good|unpopular opinion: folders are great|who else is awake|this post was deleted|i will read this later|(i did not)|bookmarks: 4,812|read: 3|someone please archive this|it was right here a second ago|where did i save that video|drafts are just posts that got scared|hot take: sleep is good|this is the best thing i have seen all week|replying to myself so i can find this again|you saved this in 2021|does this work offline|one more scroll and then bed|the timeline is unwell today|i had a whole folder of these|wait it is gone|source?|adding this to the pile|my camera roll is 90% screenshots|has anyone actually read their bookmarks|refresh|refresh|refresh|this aged well|this did not age well|posting so i do not forget|good morning to everyone except my phone storage|quote this with your best one|you have reached the end (you have not)|saved to a folder i will never open|can someone send me the file|not the link, the file|it said link in bio and there was no link|i know i saw it somewhere|this used to be a video|still thinking about this one|the replies are better than the post|pinned|edited|2h|just now|3 years ago".split("|");
function zWords(){const DP=oi()?.75:1,W=4096*DP,Hh=1024*DP,c=document.createElement("canvas");c.width=W;c.height=Hh;const m=new $i(c);m.colorSpace="";m.anisotropy=16;m.wrapS=1000;
 const go=()=>{const x=c.getContext("2d");x.setTransform(DP,0,0,DP,0,0);x.fillStyle="#000";x.fillRect(0,0,4096,1024);x.textBaseline="middle";x.fillStyle="#fff";
  for(let q=0;q<32;q++){x.font=(q%5===2?"800":"560")+" 24px Archivo,sans-serif";let y=q*32+17,X=0,k=Math.floor(ve(q,3)*zTalk.length);const st0=[1,7,11,13,17,19,23][q%7],L=[];while(X<4200){const t=zTalk[k%zTalk.length];k+=st0;const w=x.measureText(t).width;L.push([t,w]);X+=w+34}L.pop();const tot=L.reduce((a,b)=>a+b[1],0),gp=(4096-tot)/L.length;X=0;for(const [t,w] of L){x.fillText(t,X,y);X+=w+gp}}m.needsUpdate=!0;try{_e.initTexture(m)}catch{}};
 go();try{Promise.all([document.fonts.load("560 24px Archivo"),document.fonts.load("800 24px Archivo")]).then(go)}catch{}return m}
/* the pin board: 48 pictures on one sheet. A small copy is built in and shows at once; the sharp one replaces it when it has arrived */
const zMin=[];function zMini(g){const a=g.naturalWidth/8,b=g.naturalHeight/6;[1,46,14,9,0,25,38,5,27,43].forEach((n,k)=>{const c=zMin[k]||document.createElement("canvas");c.width=c.height=160;const e=Math.min(a,b)*.94;c.getContext("2d").drawImage(g,n%8*a+(a-e)/2,Math.floor(n/8)*b+(b-e)/2,e,e,0,0,160,160);zMin[k]=c})}
function zAtlas(){const c=document.createElement("canvas");c.width=16;c.height=12;const x=c.getContext("2d"),m=new $i(c);x.fillStyle="#F1DAD4";x.fillRect(0,0,16,12);m.colorSpace="";m.anisotropy=8;let best=0;
 const put=(src,q,no)=>{const g=new Image;g.onload=()=>{if(q<=best||!g.naturalWidth)return;const w=document.createElement("canvas"),z=q>1&&oi()?.75:1;w.width=Math.round(g.naturalWidth*z);w.height=Math.round(g.naturalHeight*z);w.getContext("2d").drawImage(g,0,0,w.width,w.height);best=q;zMini(g);m.dispose();m.image=w;m.needsUpdate=!0;window.__pins=q;try{_e.initTexture(m)}catch{}};g.onerror=()=>no&&no();g.src=src},
  get=n=>put("media/pins.webp",2,()=>n<3&&setTimeout(()=>get(n+1),2500*(n+1)));
 put("media/pins-low.webp",1);setTimeout(()=>get(0),3500);return m}
/* comic lettering and shapes, inked straight onto a canvas */
function zInk(x,k){const N="#0B0716",Y="#FFE800",M="#FF2BC8",C="#19EDF2",R="#FF1F3D",W="#fff";x.lineJoin="round";x.lineCap="round";
 const star=(cx,cy,n,a,b,rot=0,wob=0)=>{x.beginPath();for(let q=0;q<n*2;q++){const t=rot+q*Math.PI/n,z=(q%2?b:a)*(1+wob*(ve(q,n)-.5));q?x.lineTo(cx+Math.sin(t)*z,cy-Math.cos(t)*z):x.moveTo(cx+Math.sin(t)*z,cy-Math.cos(t)*z)}x.closePath()},
  ink=(f,w=12)=>{x.lineWidth=w*2;x.strokeStyle=N;x.stroke();x.fillStyle=f;x.fill()},dots=(c,up)=>{x.save();x.clip();x.fillStyle=c;for(let j=0;j<26;j++)for(let q=0;q<26;q++){const v=j/25,z=8.4*Math.max(0,up?1-v*1.7:v*1.7-.7);if(z>.6){x.beginPath();x.arc(q*15+(j%2)*7.5,j*15,z,0,7);x.fill()}}x.restore()},
  word=(s,z,f,rot=-.12,cy=192)=>{x.save();x.translate(192,cy);x.rotate(rot);x.transform(1,0,-.12,1,0,0);x.font="italic 900 "+z+"px Archivo,Impact,sans-serif";x.textAlign="center";x.textBaseline="middle";const w=x.measureText(s).width;if(w>300)x.scale(300/w,1);
   x.lineWidth=30;x.strokeStyle=N;x.strokeText(s,9,11);x.strokeText(s,0,0);x.lineWidth=11;x.strokeStyle=W;x.strokeText(s,0,0);x.fillStyle=f;x.fillText(s,0,0);x.restore()},
  boom=(s,z,back,front,txt,dot,n)=>{star(200,204,n,176,112,.1,.3);ink(N,6);star(190,190,n,176,112,.1,.3);ink(back);star(190,190,n,140,88,.1,.3);x.fillStyle=front;x.fill();dots(dot);word(s,z,txt)};
 const flat=(f)=>{x.fillStyle=f;x.fill()},s7=(a,b,z,rot)=>{x.beginPath();for(let q=0;q<14;q++){const t=rot+q*Math.PI/7,m=z*(q%2?.36:.78+.24*ve(q,5));q?x.lineTo(a+Math.sin(t)*m,b-Math.cos(t)*m):x.moveTo(a+Math.sin(t)*m,b-Math.cos(t)*m)}x.closePath()};
 if(k.startsWith("c_n")){const pill=(ic,a,b,f)=>{x.fillStyle="#0007";x.beginPath();x.roundRect(12,140,364,122,34);x.fill();x.fillStyle="#1C1926";x.beginPath();x.roundRect(8,130,368,122,34);x.fill();x.strokeStyle="#ffffff30";x.lineWidth=3;x.stroke();const g=x.createLinearGradient(28,230,104,152);g.addColorStop(0,"#FFB347");g.addColorStop(.5,"#FF3D7F");g.addColorStop(1,"#5B2BD6");x.fillStyle=f||g;x.beginPath();x.roundRect(28,153,76,76,22);x.fill();ic();x.fillStyle="#fff";x.textAlign="left";x.textBaseline="alphabetic";x.font="800 34px Archivo,sans-serif";x.fillText(a,122,186,238);x.fillStyle="#B8B2C8";x.font="600 25px Archivo,sans-serif";x.fillText(b,122,220,238)},
   ht=(a,b,z,f)=>{x.fillStyle=f;x.beginPath();x.moveTo(a,b+z*.9);x.bezierCurveTo(a-z*1.5,b-z*.1,a-z*.8,b-z*1.15,a,b-z*.35);x.bezierCurveTo(a+z*.8,b-z*1.15,a+z*1.5,b-z*.1,a,b+z*.9);x.fill()},tx=(q,z)=>()=>{x.fillStyle="#fff";x.textAlign="center";x.textBaseline="middle";x.font="900 "+z+"px Archivo,sans-serif";x.fillText(q,66,193)};
   if(k==="c_nLike")pill(()=>ht(66,192,23,"#fff"),"99+ likes","none of them matter");else if(k==="c_nOne")pill(tx("+1",36),"one more","just the one");else if(k==="c_nTime")pill(tx("zZ",36),"3:47 AM","still scrolling","#3B2A8C");else if(k==="c_nBat")pill(tx("2%",32),"low battery","plug in, keep going","#E0243C");else if(k==="c_nReel")pill(tx("\u25B6",32),"up next","4,000 more");else if(k==="c_nBed")pill(tx("!",48),"bedtime","ignored 6 times","#2B6BFF");
   else if(k==="c_nHeart"){ht(200,204,126,"#5B2BD6");ht(190,190,126,"#FF2E63");x.fillStyle="#fff9";x.beginPath();x.ellipse(126,142,26,15,-.7,0,7);x.fill()}
   else{/* the thumb that never stops */for(let q=0;q<3;q++){x.strokeStyle="rgba(255,255,255,"+(.25+.3*q)+")";x.lineWidth=16;x.lineCap=x.lineJoin="round";x.beginPath();x.moveTo(132,150-q*46);x.lineTo(192,96-q*40);x.lineTo(252,150-q*46);x.stroke()}x.fillStyle="#fff";x.beginPath();x.roundRect(140,172,104,210,52);x.fill();x.fillStyle="#FFB38A";x.beginPath();x.roundRect(150,182,84,200,42);x.fill();x.fillStyle="#FFE2D2";x.beginPath();x.roundRect(166,192,52,60,24);x.fill()}return}
 if(k==="c_sub"){x.fillStyle="#0F0F0F";x.beginPath();x.roundRect(8,132,368,128,64);x.fill();x.fillStyle="#FF0033";x.beginPath();x.roundRect(16,138,352,112,56);x.fill();x.fillStyle="#fff";x.font="800 56px Archivo,sans-serif";x.textAlign="center";x.textBaseline="middle";x.fillText("Subscribe",192,197,300);return}
 if(k==="c_st7"||k==="c_st7b"){const m=k==="c_st7";s7(206,200,180,.2);flat("#FF35D6");s7(190,190,180,.2);flat(m?"#6C63F0":"#4BFF9E");return}
 if(k==="c_tape"||k==="c_tape2"){const m=k==="c_tape",T=(a,b,w,h,f)=>{x.fillStyle=f;x.beginPath();x.moveTo(a+34,b);x.lineTo(a+w+34,b);x.lineTo(a+w,b+h);x.lineTo(a,b+h);x.closePath();x.fill()};T(70,120,210,74,m?"#F1FF6Bee":"#00E0B0ee");T(40,172,210,70,"#FFF6FFf2");T(66,152,180,42,m?"#FFF200cc":"#B6FF2Ecc");x.fillStyle=m?"#00D0A0":"#FF3D96";x.fillRect(262,176,22,14);x.fillRect(290,166,12,12);return}
 if(k==="c_dash"){for(let q=0;q<10;q++){x.save();x.translate(192,192);x.rotate(q*Math.PI/5+.1);x.scale(1,.9);x.fillStyle=q%3===0?"#3B8BFF":q%2?"#FFF200":"#B6FF2E";x.beginPath();x.moveTo(-15,-84);x.lineTo(15,-84);x.lineTo(34,-164);x.lineTo(-34,-164);x.closePath();x.fill();x.restore()}return}
 if(k==="c_ast"){x.strokeStyle="#FFF200";x.lineWidth=34;for(let q=0;q<3;q++){const a=q*1.05+.25;x.beginPath();x.moveTo(192-Math.cos(a)*130,192-Math.sin(a)*130);x.quadraticCurveTo(200,176,192+Math.cos(a)*(110+q*16),192+Math.sin(a)*(130-q*12));x.stroke()}return}
 if(k==="c_love"){const hp=(a,b,z)=>{x.beginPath();x.moveTo(a,b+z*.95);x.lineTo(a-z*1.12,b-z*.12);x.lineTo(a-z*.82,b-z*.82);x.lineTo(a-z*.3,b-z*.74);x.lineTo(a,b-z*.34);x.lineTo(a+z*.36,b-z*.9);x.lineTo(a+z*.94,b-z*.66);x.lineTo(a+z*1.1,b-z*.02);x.closePath()};hp(212,206,150);flat("#5A2BFF");hp(190,190,150);flat("#FF3D96");dots("#FFF200",1);return}
 if(k==="c_zig"){const P=[[250,10],[96,206],[186,196],[110,374],[300,150],[208,164],[300,34]],d=(a,b)=>{x.beginPath();P.forEach((p,q)=>q?x.lineTo(p[0]+a,p[1]+b):x.moveTo(p[0]+a,p[1]+b));x.closePath()};d(16,10);flat("#FF35D6");d(0,0);flat("#FFF200");return}
 if(k==="c_lens"){s7(192,192,186,.5);flat("#FFF200");s7(192,192,160,.5);flat("#FF9A7A");s7(192,192,140,.5);flat("#1B0616");x.strokeStyle="#FFF200";x.lineWidth=15;x.beginPath();x.arc(192,192,42,0,7);x.stroke();x.fillStyle="#FF3D96";x.beginPath();x.arc(192,192,15,0,7);x.fill();return}
 if(k==="c_pow")boom("POW!",118,R,Y,R,"#FF9A1F",13);
 else if(k==="c_wow")boom("WOW!",112,Y,M,C,"#A50FD0",11);
 else if(k==="c_bam")boom("BAM!",116,W,C,Y,"#2B6BFF",14);
 else if(k==="c_zap")boom("ZAP!",120,M,"#4A1BE8",Y,C,12);
 else if(k==="c_heart"){const hp=(a,b,z)=>{x.beginPath();x.moveTo(a,b+z*.95);x.bezierCurveTo(a-z*1.55,b-z*.1,a-z*.85,b-z*1.2,a,b-z*.38);x.bezierCurveTo(a+z*.85,b-z*1.2,a+z*1.55,b-z*.1,a,b+z*.95);x.closePath()};hp(206,208,150);ink(N,8);hp(190,192,150);ink(R);dots("#A80A28");x.beginPath();x.ellipse(118,132,30,18,-.7,0,7);x.fillStyle=W;x.fill()}
 else if(k==="c_star"){star(204,212,5,164,74);ink(N,8);star(188,196,5,164,74);ink(Y);dots("#FF9A1F");star(188,196,5,70,31);x.fillStyle=W;x.fill()}
 else if(k==="c_bolt"){const P=[[232,18],[84,214],[176,204],[120,366],[306,150],[206,160],[286,40]],d=(a,b)=>{x.beginPath();P.forEach((p,q)=>q?x.lineTo(p[0]+a,p[1]+b):x.moveTo(p[0]+a,p[1]+b));x.closePath()};d(14,12);ink(M,10);d(0,0);ink(Y);dots("#FF9A1F")}
 else if(k==="c_zoom"){for(let q=0;q<5;q++){const h=112+q*40;x.beginPath();x.moveTo(20+ve(q,5)*50,h);x.lineTo(330,h-13);x.lineTo(330,h+13);x.closePath();ink([C,Y,M,C,Y][q],7)}word("ZOOM!",128,W,-.06)}
 else if(k==="c_bubble"){x.beginPath();x.moveTo(110,250);x.lineTo(70,350);x.lineTo(190,268);x.closePath();ink(W);x.beginPath();x.ellipse(192,170,164,112,0,0,7);ink(W);x.beginPath();x.moveTo(116,244);x.lineTo(88,326);x.lineTo(184,262);x.closePath();x.fillStyle=W;x.fill();x.save();x.beginPath();x.ellipse(192,170,158,106,0,0,7);dots("#FFB9EC");x.restore();word("LIKED!",96,R,-.05,170)}
 else{const P=[[120,220,74],[196,160,92],[274,212,72],[214,256,70],[140,268,54],[262,268,50]],b=(q,a)=>{for(const [u,v,z] of P){x.beginPath();x.arc(u+a,v+a,z+q,0,7);x.fill()}};x.fillStyle=N;b(13,8);b(13,0);x.fillStyle=W;b(0,0);x.save();x.beginPath();for(const [u,v,z] of P){x.moveTo(u+z,v);x.arc(u,v,z,0,7)}dots(C);x.restore();x.strokeStyle=N;x.lineWidth=10;for(const [u,v,z,a] of [[190,176,56,3.6],[270,220,40,4.4],[128,232,42,3.2]]){x.beginPath();x.arc(u,v,z,a,a+1.5);x.stroke()}}}
function zStick(k){const c=document.createElement("canvas");c.width=c.height=384;const x=c.getContext("2d"),m=new $i(c);m.anisotropy=4;zReady.then(()=>document.fonts?.load?.("italic 900 80px Archivo")).catch(()=>{}).then(()=>{if(k[1]==="_"&&k[0]==="c"){zInk(x,k);m.needsUpdate=!0;return}const g=zIm[k];if(g&&g.naturalWidth){x.drawImage(g,0,0,384,384);m.needsUpdate=!0}});return m}
const zYs=["yt37","yt0","yt1","yt2","yt3","yt4","yt5","yt6","yt7","yt8","yt9","yt10","yt11","yt12","yt13","yt14","yt15","yt16","yt17","yt18","yt19","yt20","yt21","yt22","yt23","yt24","yt25","yt26","yt27","yt28","yt29","yt30","yt31","yt32","yt33","yt34","yt35","yt36"],zYw={};
{const show=k=>{const f=zYw[k];f&&f.forEach(q=>q())},put=(k,src,q)=>{const g=new Image;g.onload=()=>{if(!g.naturalWidth||(zIm[k]&&zIm[k].q>q))return;g.q=q;zIm[k]=g;show(k)};g.src=src};
 for(const k of zYs)put(k,"media/"+k+"-low.webp",1);let n=0;
 const go=()=>{for(const k of["yt0","yt1","yt2","yt3","yt4","yt5","yt6","yt7","yt8","yt9","yt10","yt11","yt12","yt13","yt14","yt15","yt16","yt17","yt18","yt19","yt20","yt21","yt22","yt23","yt24","yt25","yt26","yt27","yt28","yt29","yt30","yt31","yt32","yt33","yt34","yt35","yt36"])put(k,"media/"+k+".webp",2)};go()}
function zTile(dim,i){
 const W=dim===2?216:dim===4?230:380,Hh=dim===2?424:dim===4?340:dim===3?180:286,c=document.createElement("canvas"),DP=dim===1?1.5:2;c.width=W*DP;c.height=Hh*DP;
 const x=c.getContext("2d");x.scale(DP,DP);const v=k=>ve(i*13+k,dim*7),rr=(a,b,w,h,q,f)=>{x.fillStyle=f;x.beginPath();x.roundRect(a,b,w,h,q);x.fill()},ci=(a,b,q,f)=>{x.fillStyle=f;x.beginPath();x.arc(a,b,q,0,7);x.fill()},
 scene=(a,b,w,h)=>{const g=zIm[PICS[dim][i%zN(dim)]];x.fillStyle="#8884";if(!g||!g.naturalWidth){x.fillRect(a,b,w,h);return}const k=Math.max(w/g.naturalWidth,h/g.naturalHeight),u=w/k,q=h/k;x.drawImage(g,(g.naturalWidth-u)/2,(g.naturalHeight-q)/2,u,q,a,b,w,h)},P=0,cap=CRED[dim]?.[i%zN(dim)]||"";
 const paint=()=>{x.clearRect(0,0,W,Hh);
 if(dim===1){const h=HEAD[i],live=/lofi/.test(h[0]),col=["#FF5E5B","#3EA6FF","#2BA640","#FFB800","#A970FF","#FF7AB8"][(h[1].length*5+h[1].charCodeAt(0))%6];rr(0,0,W,Hh,20,"#F1F1F1");rr(3,3,W-6,Hh-6,17,"#0F0F0F");
   x.save();x.beginPath();x.roundRect(10,10,W-20,202,12);x.clip();x.fillStyle="#272727";x.fillRect(10,10,W-20,202);const g=zIm[PICS[1][i]];if(g&&g.naturalWidth)scene(10,10,W-20,202);x.fillStyle="#ffffff40";x.fillRect(10,207,W-20,5);x.fillStyle="#FF0033";x.fillRect(10,207,(W-20)*(live?1:.15+.7*v(8)),5);x.restore();
   if(live){rr(W-76,176,56,23,5,"#E00");x.fillStyle="#fff";x.font="800 14px Archivo,sans-serif";x.fillText("LIVE",W-64,193)}else if(/^Fireplace/.test(h[0])){rr(W-92,176,74,23,5,"#000c");x.fillStyle="#fff";x.font="700 14px Archivo,sans-serif";x.fillText("10:00:00",W-84,193)}
   ci(34,248,18,col);x.fillStyle="#fff";x.font="800 20px Archivo,sans-serif";x.textAlign="center";x.fillText(h[1][0].toUpperCase(),34,255);x.textAlign="left";let z=20;x.font="700 20px Archivo,sans-serif";while(z>15&&x.measureText(h[0]).width>W-82)x.font="700 "+--z+"px Archivo,sans-serif";if(x.measureText(h[0]).width>W-60){const w=h[0].split(" ");let a="";while(w.length&&x.measureText(a+w[0]).width<W-86)a+=w.shift()+" ";x.fillText(a,62,238);x.fillText(w.join(" "),62,256,W-78);x.fillStyle="#AAA";x.font="500 13px Archivo,sans-serif";x.fillText(h[1],62,273,W-78)}else{x.fillText(h[0],62,244,W-78);x.fillStyle="#AAA";x.font="500 15px Archivo,sans-serif";x.fillText(h[1],62,266,W-78)}}
 else if(dim===2){const TM=["12:09","1:26","2:41","3:47","4:58"][i%5],bt=[41,28,16,7,2][i%5];rr(0,0,W,Hh,34,"#3A3646");rr(4,4,W-8,Hh-8,31,"#000");x.save();x.beginPath();x.roundRect(9,9,W-18,Hh-18,27);x.clip();x.fillStyle="#0E0D13";x.fillRect(0,0,W,Hh);
   x.fillStyle="#fff";x.font="700 17px Archivo,sans-serif";x.fillText(TM,26,35);rr(W/2-26,18,52,15,8,"#000");x.strokeStyle="#fff9";x.lineWidth=2;x.strokeRect(W-52,23,25,12);x.fillStyle=bt<20?"#FF3040":"#fff";x.fillRect(W-50,25,Math.max(3,21*bt/50),8);
   const g=x.createLinearGradient(20,82,52,50);g.addColorStop(0,"#FFB347");g.addColorStop(.5,"#FF3D7F");g.addColorStop(1,"#5B2BD6");x.strokeStyle=g;x.lineWidth=4;x.beginPath();x.arc(36,66,14,0,7);x.stroke();ci(36,66,9,"#C9A6FF");rr(60,60,96,10,5,"#fff");
   scene(9,92,W-18,218,P);x.fillStyle="#FF2E55";x.beginPath();x.moveTo(36,346);x.bezierCurveTo(12,331,18,312,36,325);x.bezierCurveTo(54,312,60,331,36,346);x.fill();x.strokeStyle="#fff";x.lineWidth=3.4;x.beginPath();x.arc(78,331,11,.9,6.9);x.lineTo(89,344);x.closePath();x.stroke();
   x.fillStyle="#fff";x.font="700 14px Archivo,sans-serif";x.fillText(cap,24,368,W-48);x.fillStyle="#9A94A8";x.font="600 13px Archivo,sans-serif";x.fillText(["just checking one thing","ok, five more minutes","one more and then sleep","why is it 3:47","the sun is coming up"][i%5],24,387,W-48);rr(W/2-34,Hh-19,68,4,2,"#fff");x.restore()}
 else if(dim===3){const p=POSTS[i%6];rr(0,0,W,Hh,20,"#8FA9BD");rr(2,2,W-4,Hh-4,18,"#050709");ci(36,38,17,"#1D9BF0");x.fillStyle="#fff";x.font="800 17px Archivo,sans-serif";x.textAlign="center";x.fillText(p[0].replace("The ","")[0].toUpperCase(),36,44);x.textAlign="left";x.font="700 18px Archivo,sans-serif";x.fillText(p[0],64,35);x.fillStyle="#8B98A5";x.font='500 13px "Azeret Mono",monospace';x.fillText(p[1],64,54);
   x.fillStyle="#fff";x.font="650 "+(p[2].length>1?26:34)+"px Archivo,sans-serif";p[2].forEach((l,m)=>x.fillText(l,24,(p[2].length>1?98:112)+m*33,W-48));x.strokeStyle="#6B7785";x.lineWidth=2;for(let k=0;k<4;k++){x.beginPath();x.arc(32+k*88,Hh-17,5,0,7);x.stroke();x.fillStyle="#2B333B";x.beginPath();x.roundRect(44+k*88,Hh-20,22,6,3);x.fill()}}
 else{x.save();x.beginPath();x.roundRect(0,0,W,Hh-44,26);x.clip();scene(0,0,W,Hh-44,P);x.restore();rr(W-86,14,72,36,18,"#E60023");x.fillStyle="#fff";x.font="700 17px Archivo,sans-serif";x.fillText("Save",W-70,38);x.fillStyle="#222";x.font="600 17px Archivo,sans-serif";x.fillText(cap,8,Hh-18)}};paint();
 const m=new $i(c);m.anisotropy=4;if(dim===1){const k=PICS[1][i];(zYw[k]=zYw[k]||[]).push(()=>{paint();m.needsUpdate=!0})}else zReady.then(()=>setTimeout(()=>{paint();m.needsUpdate=!0},i*35));return m}
_e?_g():(Wn.classList.remove("introing","paper"),Wn.classList.add("nogl","night"));function _g(){let i=Math.min(devicePixelRatio||1,oi()?1.5:2);_e.setPixelRatio(i),_e.autoClear=!1;let t=new _s,e=new He(70,1,.05,200),n={uBend:{value:0},uT:{value:0},uAX:{value:me.bend[0]},uAY:{value:me.bend[1]},uTw:{value:0},uPh:{value:[0,1,.4,2]},uSh:{value:[1,1,2]},uR:{value:0},uRim:{value:1},uWp:{value:0},uC:{value:[0,0]},uCn:{value:[0,0]},uVw:{value:[1,1]},uDi:{value:1},
 uInkA:{value:[1,1,1]},uInkB:{value:[1,1,1]},uHotA:{value:[1,0,0]},uHotB:{value:[1,0,0]},gA0:{value:[0,0,0]},gA1:{value:[0,0,0]},gA2:{value:[0,0,0]},gB0:{value:[0,0,0]},gB1:{value:[0,0,0]},gB2:{value:[0,0,0]},uHA:{value:1},uHB:{value:1},pA:{value:0},pB:{value:0},uCalm:{value:1}},s=48,r=56,a=2.4,o=4.2,l=s*a;
  const ZW="uniform float uOff,uLen,uPx,uStr,uPulse;float warp(float z){float k=clamp((z+9.0)/9.0,0.0,1.0);return z+60.0*pow(k,6.0);}";
  const dp=[],dq=[],dx=[],lp=[];
  for(let D=0;D<s;D++){for(let J=0;J<r;J++){const t=J/r*Math.PI*2,v=dp.length/3;for(const [en0,sd] of [[0,-1],[0,1],[1,-1],[1,1]]){dp.push(Math.cos(t)*o,Math.sin(t)*o,-D*a);dq.push(en0*2-1,sd,D%2===0&&(J+D*2)%14===0?1:0)}dx.push(v,v+1,v+2,v+2,v+1,v+3)}
    if(D%6===0)for(let J=0;J<120;J++)for(const q of [J,J+1]){const t=q/120*Math.PI*2;lp.push(Math.cos(t)*o,Math.sin(t)*o,-D*a)}}
  let _={uniforms:{...n,uOff:{value:0},uLen:{value:l},uPx:{value:600},uInk:{value:1},uStr:{value:.07},uPulse:{value:-200}}};
  const FR=`${PF}uniform float uCalm,pA,pB;varying float vA;varying float vHot;void main(){float m=prt();if(mix(step(2.5,pA)*step(pA,3.5),step(2.5,pB)*step(pB,3.5),m)>.5)discard;float ig=mix(step(1.5,pA)*step(pA,2.5),step(1.5,pB)*step(pB,2.5),m);gl_FragColor=vec4(mix(mix(uInkA,uInkB,m),mix(uHotA,uHotB,m),vHot),vA*(.78+.22*uCalm)*(1.0-.86*ig));}`;
  /* the sky behind everything: this dimension outside the portal, the next one inside it */
  const sky=new tn(new xi(2,2),new en({depthTest:!1,depthWrite:!1,transparent:!0,uniforms:n,vertexShader:"void main(){gl_Position=vec4(position.xy,0.0,1.0);}",fragmentShader:`${PF}uniform float uDi,pA,pB;uniform vec3 gA0,gA1,gA2,gB0,gB1,gB2;
   vec3 ramp(vec3 a,vec3 b,vec3 c,float g){return g<.5?mix(a,b,g*2.0):mix(b,c,g*2.0-1.0);}
   /* the end of the feed is just a screen glowing in the dark, with the faintest swirl in it */
   vec3 blast(vec3 c,vec2 u,float aa){float r=length(u),a=atan(u.y,u.x),v=a/6.28318+log(r+.012)*.9+uT*.16;float w=clamp(aa*2.0/(r+.004),.03,.5);vec3 o=vec3(.022,.016,.045)+vec3(.5,.46,.98)*exp(-r*8.5)*.6+vec3(.85,.88,1.0)*exp(-r*30.0)*.5;
     o+=vec3(.75,.4,.85)*smoothstep(.5-w-.16,.5,abs(fract(v)-.5))*.1*smoothstep(.02,.09,r)*(1.0-smoothstep(.16,.36,r));return mix(o,c,smoothstep(.12,.4,r));}
   float hs(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
   float pat(float k,vec2 d,float g){float a=atan(d.y,d.x);vec2 u=d/uDi;
    if(k<.5)return 0.0;
    if(k<2.5)return 0.0;
    if(k<3.5){vec2 q=u*26.0;vec2 c=floor(q);float h=hs(c);vec2 w=fract(q)-.5-(vec2(hs(c+1.0),hs(c+2.0))-.5)*.7;return step(.91,h)*(1.0-smoothstep(.03,.09,length(w)))*(.45+.5*sin(uT*2.0+h*60.0));}
    return 0.0;}
   void main(){vec2 d=gl_FragCoord.xy-uC;float r=length(d),g=clamp(r/uDi,0.0,1.0);float m=prt();vec3 c=mix(ramp(gA0,gA1,gA2,g),ramp(gB0,gB1,gB2,clamp(r/max(uR,uDi*.25),0.0,1.0)*min(1.0,uR/uDi+.15)),m);
    c=mix(c,mix(uInkA,uInkB,m),clamp(mix(pat(pA,d,g),pat(pB,d,g),m),0.0,1.0));{float ck=mix(step(1.5,pA)*step(pA,2.5),step(1.5,pB)*step(pB,2.5),m);if(ck>.01)c=mix(c,blast(vec3(.05,.015,.08),d/uDi,1.5/uDi),ck);}
    if(uR>1.0){float q=r-rimR(d);float w=uR*.02+3.0;float fall=exp(-abs(q)/(uR*.3+20.0));float rip=pow(.5+.5*cos(q/(uR*.018+3.0)),6.0);
     c=mix(c,mix(uInkA,uInkB,m),rip*fall*.2);c=mix(c,uHotB,exp(-q*q/(w*w*9.0))*.55*uRim);c=mix(c,vec3(1.0),exp(-q*q/(w*w))*.95*uRim);}
    gl_FragColor=vec4(c,1.0);}`}));sky.frustumCulled=!1;sky.renderOrder=-10;t.add(sky);
  /* the comic tunnel: a printed wall that really runs past you. Pages 44 units long, each with its own three inks,
     torn into the next by a jagged ring; bolts, blasts, stars and halftone are all drawn as shapes, so they stay sharp up close */
  const zWg=(()=>{const A=112,Z=[];for(let z=-78;z<7;z+=z<-30?2:1)Z.push(z);Z.push(8);const p=[],u=[],x=[];
    Z.forEach((z,j)=>{for(let q=0;q<=A;q++){const a=q/A*Math.PI*2;p.push(Math.cos(a)*o*1.14,Math.sin(a)*o*1.14,z);u.push(q/A);if(j&&q<A){const v=(j-1)*(A+1)+q;x.push(v,v+1,v+A+1,v+A+1,v+1,v+A+2)}}});
    const y=new Ye;y.setAttribute("position",new Pe(new Float32Array(p),3));y.setAttribute("aU",new Pe(new Float32Array(u),1));y.setIndex(x);return y})(),zWv0=`attribute float aU;varying vec3 vWP;varying vec2 vL;uniform float uCo,uRd;varying float vU,vW,vZ;${Nh}
     void main(){vU=aU;vZ=position.z;vW=position.z-uCo;vec3 p=position;p.xy=tube(p.xy,p.z)*uRd;vL=p.xy;p.xy+=bend(p.z);vWP=p;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(p,1.0));}`,
   zWall=(fs)=>{const m=new tn(zWg,new en({transparent:!0,side:sn,uniforms:{...n,uCo:{value:0},uRd:{value:1},uPg:{value:0}},vertexShader:zWv0,fragmentShader:fs}));m.frustumCulled=!1;m.renderOrder=-5;m.visible=!1;t.add(m);return m},
   zCom=zWall(`${PF}uniform float uDi,pA,pB,uIg,uSc,uDo;uniform sampler2D tC,tS,tV;uniform float uHs,uHv,uVt;uniform vec2 uAr;varying float vU,vW,vZ;varying vec3 vWP;
   float ch(float x){x=fract(x*.1031+.071);x*=x+33.33;x*=x+x;return fract(x);}
   /* smooth noise that closes up round the tube and repeats down it, so there is never a seam */
   float vn(vec2 p,vec2 N){vec2 i0=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);vec2 a=mod(i0,N),b=mod(i0+1.0,N);
     return mix(mix(ch(a.x*3.17+a.y*7.31),ch(b.x*3.17+a.y*7.31),f.x),mix(ch(a.x*3.17+b.y*7.31),ch(b.x*3.17+b.y*7.31),f.x),f.y);}
   float cst(vec2 p,float N,float R,float q){float an=3.14159/N,a=mod(atan(p.x,p.y)+an,2.0*an)-an;vec2 v=length(p)*vec2(cos(a),abs(sin(a)));vec2 B=q*vec2(cos(an),sin(an)),e0=B-vec2(R,0.0);v.x-=R;return (e0.y*v.x-e0.x*v.y)/length(e0);}
   float rb(vec2 p,vec2 b,float q){vec2 d=abs(p)-b+q;return length(max(d,0.0))+min(max(d.x,d.y),0.0)-q;}
   float tr3(vec2 p,float R){return max(abs(p.x)*.866+p.y*.5,-p.y)-R*.5;}
   mat2 ro2(float a){return mat2(cos(a),sin(a),-sin(a),cos(a));}
   #define PUT(col,dd) {float q_=(dd);float a_=clamp(fwidth(q_),.0005,px*1.5);c=mix(c,col,1.0-smoothstep(-a_,a_,q_));}
   float S(float k){return step(1.5,k)*step(k,2.5);}
   float hrt(vec2 p){p.y+=.25;return (length(vec2(p.x,p.y*1.05-sqrt(abs(p.x)+.0001)*.62))-.85);}
   void main(){float sa=S(pA),sb=S(pB),m0=prt(),sw=mix(sa,sb,m0);if(sw<.01)discard;float k=sa<.5?pB:sb<.5?pA:m0>.5?pB:pA;
    /* six straight columns of posts. The further in you are, the more the whole feed leans into a slow turn */
    const float CW=7.33333;float tw=.025+.3*uDo*uDo,x=vU*44.0+tw*(4.0-vZ),px=clamp(max(fwidth(vU)*44.0,fwidth(vZ)),.0005,1.5);
    float q=x/CW,id=mod(floor(q),6.0),an=(id+.5)*1.047197,cs=cos(an),sn=sin(an),sd=step(.62,abs(cs)),CH=mix(11.1,4.3,sd),hc=ch(id*3.1+4.0);
    float sc0=uIg+uSc*4.4-hc*CH,W=vZ-sc0,j=floor(W/CH),h=ch(j*3.7+id*17.3+2.0);vec2 p=vec2((fract(q)-.5)*CW,(fract(W/CH)-.5)*CH);
    /* a reel plays only while the arrow is flying along its side of the tunnel, and near enough to watch */
    float zc=(j+.5)*CH+sc0,a2=an-tw*(4.0-zc)*.1428,fa=dot(vec2(cos(a2),sin(a2)),uAr),na=smoothstep(-.12,.3,fa)*smoothstep(-46.0,-34.0,zc),ne=step(.24,ch(h*37.0+2.0))*smoothstep(-96.0,-80.0,zc);
    vec2 ts=mix(vec2(2.95,5.24),vec2(1.9,3.38),sd)*(1.0+.035*na),t=mix(vec2(p.x,-p.y)*(sn>0.0?-1.0:1.0),(cs>0.0?1.0:-1.0)*vec2(p.y,p.x),sd);
    vec3 c=vec3(.03,.024,.05);
    vec2 gx=vec2(dFdx(vU)*44.0,dFdx(vZ)),gy=vec2(dFdy(vU)*44.0,dFdy(vZ)),gX=mix(gx,gx.yx,sd),gY=mix(gy,gy.yx,sd);
    float ix=mod(j*5.0+id*7.0,16.0);vec2 uv=clamp(t/(2.0*ts)+.5,.006,.994);vec3 pic;
    if(uHs>.5){vec2 cell=vec2(mod(ix,4.0),floor(ix/4.0+.001)),A=vec2(.25),sc=A/(2.0*ts);pic=textureGrad(tS,vec2((cell.x+uv.x)*.25,1.0-(cell.y+1.0-uv.y)*.25),gX*sc,gY*sc).rgb;pic=mix(vec3(dot(pic,vec3(.3,.55,.15))),pic,.72+.28*ne)*(.66+.34*ne);
      if(uHv>0.0){vec2 q2=vec2((cell.x+uv.x)*.25,(cell.y+1.0-uv.y)*.25);pic=mix(pic,textureGrad(tV,q2,gX*sc,gY*sc).rgb*(.98+.1*na),ne*uHv*(1.0-smoothstep(.8,1.8,px)));}}
    else{ix=mod(ix,12.0);vec2 cell=vec2(mod(ix,4.0),floor(ix/4.0+.001)),A=vec2(.25,.33333),sc=A*vec2(.75,1.0)/(2.0*ts);uv.x=.5+(uv.x-.5)*.75;pic=textureGrad(tC,vec2((cell.x+uv.x)*A.x,1.0-(cell.y+1.0-uv.y)*A.y),gX*sc,gY*sc).rgb;}
    {float gl=rb(t,ts,.42);c+=mix(vec3(.16,.14,.3),vec3(.45,.2,.42),na)*exp(-max(gl,0.0)*mix(3.2,4.5,na))*(.4-.12*na);PUT(pic,gl)}
    float dp=smoothstep(-6.0,-48.0,vZ);c=mix(c,vec3(dot(c,vec3(.3,.55,.15)))*vec3(.74,.72,1.0),uDo*.28);c=mix(c,vec3(.05,.04,.1),dp*.8);c=mix(c,vec3(.42,.4,.8),smoothstep(-48.0,-76.0,vZ)*.6);
    if(uR>1.0){vec2 sd2=gl_FragCoord.xy-uC;float r0=length(sd2),q1=r0-rimR(sd2),w0=uR*.02+3.0;c=mix(c,uHotB,exp(-q1*q1/(w0*w0*9.0))*.55*uRim);c=mix(c,vec3(1.0),exp(-q1*q1/(w0*w0))*.95*uRim);}
    gl_FragColor=vec4(c,sw);}`);zCom.material.uniforms.tC={value:zFeed()};zCom.material.uniforms.uIg={value:0};zCom.material.uniforms.uSc={value:0};zCom.material.uniforms.uDo={value:0};
  const zDoom={p:0,d:0};const   /* the fast ones: YouTube, and the three sites that whip past at the end. Speed rays in each site's own colours, its own marks on the walls */
   zFast=zWall(`${PF}uniform float uDi,pA,pB,uPg;varying float vU,vW,vZ;
   float ch(float x){x=fract(x*.1031+.071);x*=x+33.33;x*=x+x;return fract(x);}
   /* smooth noise that closes up round the tube and repeats down it, so there is never a seam */
   float vn(vec2 p,vec2 N){vec2 i0=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);vec2 a=mod(i0,N),b=mod(i0+1.0,N);
     return mix(mix(ch(a.x*3.17+a.y*7.31),ch(b.x*3.17+a.y*7.31),f.x),mix(ch(a.x*3.17+b.y*7.31),ch(b.x*3.17+b.y*7.31),f.x),f.y);}
   float cst(vec2 p,float N,float R,float q){float an=3.14159/N,a=mod(atan(p.x,p.y)+an,2.0*an)-an;vec2 v=length(p)*vec2(cos(a),abs(sin(a)));vec2 B=q*vec2(cos(an),sin(an)),e0=B-vec2(R,0.0);v.x-=R;return (e0.y*v.x-e0.x*v.y)/length(e0);}
   float rb(vec2 p,vec2 b,float q){vec2 d=abs(p)-b+q;return length(max(d,0.0))+min(max(d.x,d.y),0.0)-q;}
   float tr3(vec2 p,float R){return max(abs(p.x)*.866+p.y*.5,-p.y)-R*.5;}
   mat2 ro2(float a){return mat2(cos(a),sin(a),-sin(a),cos(a));}
   #define PUT(col,dd) {float q_=(dd);float a_=clamp(fwidth(q_),.0005,px*1.5);c=mix(c,col,1.0-smoothstep(-a_,a_,q_));}
   float S(float k){return step(5.5,k)*(1.0-step(6.5,k)*step(k,7.5));}
   void main(){float sa=S(pA),sb=S(pB),m0=prt(),sw=mix(sa,sb,m0);if(sw<.01)discard;float k=sa<.5?pB:sb<.5?pA:m0>.5?pB:pA;
    vec3 bg,k1,k2,k3,k4;
    if(k<1.5){bg=vec3(.059);k1=vec3(1.0,0.0,.2);k2=vec3(.5,0.0,.1);k3=vec3(1.0);k4=vec3(.15);}
    else if(k<6.5){bg=vec3(0.0,.098,.208);k1=vec3(0.0,.72,1.0);k2=vec3(1.0,.38,.81);k3=vec3(.49,.36,1.0);k4=vec3(0.0,.81,.21);}
    else if(k<7.5){bg=vec3(1.0,.27,0.0);k1=vec3(1.0,.53,.09);k2=vec3(.8,.17,0.0);k3=vec3(1.0);k4=vec3(1.0,.72,.55);}
    else if(k>15.5){bg=vec3(.04,.23,.32);k1=vec3(.1,.72,.92);k2=vec3(.05,.45,.6);k3=vec3(1.0);k4=vec3(.6,.9,1.0);}
    else if(k>13.5){bg=vec3(.91,.31,0.0);k1=vec3(1.0,.47,0.0);k2=vec3(.75,.2,0.0);k3=vec3(1.0,.85,.65);k4=vec3(1.0,.66,.2);}
    else if(k>12.5){bg=vec3(.02);k1=vec3(.145,.957,.933);k2=vec3(.996,.173,.333);k3=vec3(.13,.13,.15);k4=vec3(1.0);}
    else{bg=vec3(.094,.094,.106);k1=vec3(.57,.275,1.0);k2=vec3(.35,.12,.72);k3=vec3(.75,.58,1.0);k4=vec3(0.0,.96,.576);}
    float xr=vU+vW/176.0,px=clamp(max(fwidth(vU)*44.0,fwidth(vW)),.0005,1.5),W=vW,qk=step(5.5,k);vec3 c=bg;
    for(int j=0;j<3;j++){float fj=float(j),N=j==0?14.0:j==1?30.0:58.0,M=j==0?6.0:j==1?9.0:12.0,q=xr*N+fj*.31,id=mod(floor(q),N),yy=W*M/352.0+ch(id+fj*31.0),ci=mod(floor(yy),M),t=fract(yy),h=ch(id*3.7+ci*11.3+fj*7.0);
      float x=(fract(q)-.5)*44.0/N,w=44.0/N*.62*pow(clamp(min(t*5.0,(1.0-t)*1.6),0.0,1.0),.8)-.02;float d=abs(x)-w+step(h,mix(.77,.23,qk))*9.0;float g=ch(h*57.0);
      PUT(g<.46?k1:g<.72?k2:g<.86?k3:k4,d)}
    float X=fract(xr),a=9.0,b=9.0,e=9.0;vec3 ca=vec3(1.0),cb=vec3(1.0),ce=vec3(0.0);
    {vec2 g=vec2(X*4.0,mod(W,352.0)/17.6),id=floor(g);float h=ch(id.x*3.7+id.y*11.3+k),o=h>mix(.38,.15,qk)?0.0:9.0;vec2 p=(fract(g)-.5)*vec2(11.0,17.6)-vec2((ch(h*9.0)-.5)*2.6,(ch(h*5.0)-.5)*5.0);p/=.85+.5*ch(h*71.0);p.y=-p.y;
      if(k<1.5){a=rb(p,vec2(2.15,3.7),1.0)+o;b=tr3(vec2(p.x,(p.y+.15)*.72),1.25)+o;e=rb(p-vec2(-.35,-.35),vec2(2.15,3.7),1.0)+o;ca=k1;ce=vec3(1.0);}
      else if(k<6.5){vec2 v=ro2(h*6.0)*p;if(h>.62){vec2 w=v/2.2;w.y+=.25;a=(length(vec2(w.x,w.y*1.05-sqrt(abs(w.x)+.0001)*.62))-.85)*1.6+o;ca=h>.8?vec3(1.0,.28,.18):vec3(1.0,.38,.81);}else{a=cst(v,4.0,2.9,.75)+o;ca=h>.45?vec3(1.0):vec3(.91,.84,.22);}}
      else if(k<7.5){a=min(tr3(p-vec2(0.0,.9),2.9),rb(p-vec2(0.0,-1.9),vec2(.95,1.7),.35))+o;e=min(tr3(p-vec2(.4,.5),2.9),rb(p-vec2(.4,-2.3),vec2(.95,1.7),.35))+o;ca=vec3(1.0);ce=vec3(.55,.12,0.0);}
      else if(k>15.5){a=rb(p,vec2(3.1,2.2),.6)+o;vec2 v=vec2(p.y,p.x+.15);b=tr3(v,1.25)+o;e=rb(p-vec2(.4,-.4),vec2(3.1,2.2),.6)+o;ca=vec3(1.0);cb=vec3(.1,.72,.92);ce=vec3(.03,.2,.28);}
      else if(k>13.5){float bi=floor(p.x/.95),hh=.5+2.6*ch(bi+h*40.0)*(1.0-abs(bi+.5)*.16);a=max(rb(vec2((fract(p.x/.95)-.5)*.95,p.y),vec2(.3,hh),.28),abs(p.x)-3.8)+o;ca=vec3(1.0);}
      else if(k>12.5){for(int j=0;j<3;j++){vec2 v=p+vec2(j==0?.42:j==1?-.42:0.0,j==0?.2:j==1?-.2:0.0);float d=min(length((v-vec2(-.75,-2.0))*vec2(.85,1.1))-1.15,min(rb(v-vec2(.25,.5),vec2(.3,2.7),.05),rb((v-vec2(1.05,2.3))*mat2(.9,.42,-.42,.9),vec2(1.05,.42),.2)))+o;if(j==0)e=d;else if(j==1)a=d;else b=d;}ce=vec3(.145,.957,.933);ca=vec3(.996,.173,.333);cb=vec3(1.0);}
      else{float cut=(p.x+p.y-3.2)*.7071;a=min(max(rb(p,vec2(2.3,2.6),.1),cut),tr3((p-vec2(-1.0,-3.0))*vec2(1.0,-1.0),1.3))+o;b=min(rb(p-vec2(.75,.5),vec2(.32,.95),.05),rb(p-vec2(-.75,.5),vec2(.32,.95),.05))+o;ca=h>.65?vec3(1.0):k1;cb=h>.65?k1:vec3(1.0);}}
    PUT(ce,e)PUT(ca,a)PUT(cb,b)
    /* the red bar runs along the floor and fills up while you are here */
    if(k<1.5){float x=(vU-.75)*44.0,zs=mix(-3.0,-36.0,uPg);vec2 p=vec2(x,(vZ-zs)*.55);PUT(vec3(1.0),abs(x)-1.62)PUT(vec3(.03),abs(x)-1.45)PUT(vec3(.55),abs(x)-.42)PUT(vec3(1.0,0.0,.2),max(abs(x)-.42,(zs-vZ)*.5))PUT(vec3(1.0),length(p)-1.35)PUT(vec3(1.0,0.0,.2),length(p)-1.05)}
    vec3 fc=k<1.5?vec3(.13,0.0,.03):k<6.5?vec3(0.0,.16,.42):k>15.5?vec3(.1,.55,.75):k>13.5?vec3(1.0,.5,.12):k>12.5?vec3(.05,.2,.22):vec3(.32,.13,.66);c=mix(c,fc,smoothstep(-12.0,-52.0,vZ)*.8);
    vec3 ec=k<1.5?vec3(1.0,0.0,.2):k<6.5?vec3(.5,.8,1.0):k>12.5?vec3(1.0):vec3(.93,.87,1.0);c=mix(c,ec,smoothstep(-46.0,-74.0,vZ));
    if(uR>1.0){vec2 sd2=gl_FragCoord.xy-uC;float r0=length(sd2),q1=r0-rimR(sd2),w0=uR*.02+3.0;c=mix(c,uHotB,exp(-q1*q1/(w0*w0*9.0))*.55*uRim);c=mix(c,vec3(1.0),exp(-q1*q1/(w0*w0))*.95*uRim);}
    gl_FragColor=vec4(c,sw);}`),
  /* fluid streaks: flat ribbons of wet paint that swell, pinch and tear as they whip down the tunnel */
   zRb=[0,1].map(v=>{const m=zWall(`${PF}uniform float uDi,pA,pB,uV;varying float vU,vW,vZ;
   float ch(float x){x=fract(x*.1031+.071);x*=x+33.33;x*=x+x;return fract(x);}
   /* smooth noise that closes up round the tube and repeats down it, so there is never a seam */
   float vn(vec2 p,vec2 N){vec2 i0=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);vec2 a=mod(i0,N),b=mod(i0+1.0,N);
     return mix(mix(ch(a.x*3.17+a.y*7.31),ch(b.x*3.17+a.y*7.31),f.x),mix(ch(a.x*3.17+b.y*7.31),ch(b.x*3.17+b.y*7.31),f.x),f.y);}
   float cst(vec2 p,float N,float R,float q){float an=3.14159/N,a=mod(atan(p.x,p.y)+an,2.0*an)-an;vec2 v=length(p)*vec2(cos(a),abs(sin(a)));vec2 B=q*vec2(cos(an),sin(an)),e0=B-vec2(R,0.0);v.x-=R;return (e0.y*v.x-e0.x*v.y)/length(e0);}
   float rb(vec2 p,vec2 b,float q){vec2 d=abs(p)-b+q;return length(max(d,0.0))+min(max(d.x,d.y),0.0)-q;}
   float tr3(vec2 p,float R){return max(abs(p.x)*.866+p.y*.5,-p.y)-R*.5;}
   mat2 ro2(float a){return mat2(cos(a),sin(a),-sin(a),cos(a));}
   #define PUT(col,dd) {float q_=(dd);float a_=clamp(fwidth(q_),.0005,px*1.5);c=mix(c,col,1.0-smoothstep(-a_,a_,q_));}
   float S(float k){return step(5.5,k)*(1.0-step(6.5,k)*step(k,7.5));}
   void main(){float sa=S(pA),sb=S(pB),m0=prt(),sw=mix(sa,sb,m0);if(sw<.01)discard;float k=sa<.5?pB:sb<.5?pA:m0>.5?pB:pA;
    vec3 a=k<1.5?vec3(1.0,0.0,.2):k<2.5?vec3(.71,1.0,.18):k<3.5?vec3(.11,.61,.94):k<6.5?vec3(0.0,.72,1.0):k<7.5?vec3(1.0):vec3(.75,.58,1.0),b=k<1.5?vec3(1.0):k<2.5?vec3(0.0,.95,.7):k<3.5?vec3(.62,.25,1.0):k<6.5?vec3(1.0,.38,.81):k<7.5?vec3(1.0,.69,0.0):vec3(0.0,.96,.576),n0=k<2.5&&k>1.5?vec3(.05,.06,.14):a*.35;
    float W=vW,f=6.28318/352.0,px=clamp(max(fwidth(vU)*44.0,fwidth(vW)),.0005,1.5),br=vn(vec2(vU*110.0,W/16.0),vec2(110.0,22.0));vec4 o=vec4(0.0);
    #define LAY(col,dd) {float q_=(dd);float a_=clamp(fwidth(q_),.0005,px*1.5);float m_=1.0-smoothstep(-a_,a_,q_);o=vec4(mix(o.rgb,col,m_),max(o.a,m_));}
    for(int j=0;j<3;j++){float fj=float(j);if(uV>.5&&j>0)break;float s1=fj*2.1+uV*4.0;
      float u0=fj/3.0+.08+uV*.2+W/352.0*(uV>.5?5.0:1.0+fj)+.055*sin(W*f*9.0+s1)+.03*sin(W*f*22.0+s1*2.7)+.012*sin(W*f*47.0+s1);
      float x=(fract(vU-u0+.5)-.5)*44.0,wd=(uV>.5?1.0:2.3)*smoothstep(-.15,.8,sin(W*f*13.0+s1*3.1)+.35*sin(W*f*31.0+s1))-.12;
      float th=.16*sin(W*5.5)*smoothstep(.2,.5,sin(W*f*17.0+s1));float d=abs(x)-wd+(br-.5)*.5*step(0.0,x)+th*step(x,0.0);
      LAY(a,d)LAY(b,max(d+.1,(abs(x+wd*.38+.3*sin(W*f*60.0))-wd*.3)))LAY(b,max(d+.15,(.74-br)*2.0))LAY(n0,max(d+.25,abs(x-wd*.45)-.05-.1*step(.6,br)))
      /* flecks thrown off the edge */
      if(uV<.5){vec2 g=vec2(vU*64.0,W*64.0/44.0),id=mod(floor(g),vec2(64.0,512.0));float h=ch(id.x*2.3+id.y*4.9+fj);LAY(h>.95?b:a,(length(fract(g)-.5-(ch(h*31.0)-.5)*.4)-.1-.22*ch(h*7.0))*.69+step(h,.9)*9.0+max(0.0,abs(x)-wd-1.6)*3.0+step(wd,.1)*9.0)}}
    if(o.a<.01)discard;float fg=smoothstep(-46.0,-66.0,vZ);gl_FragColor=vec4(o.rgb,o.a*sw*(1.0-fg)*(uV>.5?smoothstep(2.0,-3.0,vZ):1.0));}`);
     m.material.uniforms.uV={value:v};m.material.uniforms.uRd.value=v?.62:.92;m.material.depthWrite=!1;m.renderOrder=v?1:-4;return m}),

  /* X: real panes. One picture of lights lies beyond the wall; the frosted film shows it blurred, the clear stripes and bevels show it sharp and bent */
   zIce=zWall(`precision highp float;${PF}uniform float uDi,pA,pB,uXo;uniform highp vec3 uSh;uniform sampler2D tL;uniform vec3 uA1,uA2;varying vec3 vWP;varying vec2 vL;varying float vU,vW,vZ;
   float ch(float x){x=fract(x*.1031+.071);x*=x+33.33;x*=x+x;return fract(x);}
   float S(float k){return step(2.5,k)*step(k,3.5);}
   /* a glass tube with gas in it: white hot in the middle, colour round it, and light thrown on the wall */
   vec3 tube_(float d,vec3 k,float px,float on){float w=max(.085,px*.8);return (vec3(.45,.7,.95)*(1.0-smoothstep(w*.5,w*.5+px,d))*.16+k*(1.0-smoothstep(w,w+px*1.5,d))*.36+k*(exp(-d*5.0)*.16+exp(-d*1.25)*.05))*on;}
   void main(){float sa=S(pA),sb=S(pB),m0=prt(),sw=mix(sa,sb,m0);if(sw<.01)discard;
    const float PL=14.0;vec2 g=abs(vL)/uSh.xy,HB=uSh.xy*4.788;float side=step(g.y,g.x),pos=side>.5?step(0.0,vL.x):step(0.0,vL.y),ac=side>.5?vL.y:vL.x,hb=side>.5?HB.y:HB.x,half_=step(0.0,ac),W=vZ-uXo,j=floor(W/PL),A=(fract(W/PL)-.5)*PL,ax=ac-(half_-.5)*hb,wid=side*2.0+pos;
    float px=clamp(max(length(vec2(dFdx(vZ),dFdy(vZ))),(side>.5?length(vec2(dFdx(vL.y),dFdy(vL.y))):length(vec2(dFdx(vL.x),dFdy(vL.x))))),.0005,1.5);
    /* rows of small type running the length of the tunnel, every row at its own speed. Each is a trail: bright at the front, thinning out behind, then a gap, then the next */
    float up=side>.5?vL.y:pos>.5?vL.x:-vL.x,rd=side*pos>.5?1.0:-1.0,dup=side>.5?1.0:pos>.5?1.0:-1.0;const float RH=.33,TL=42.24;
    float pr=floor(up/(2.0*RH)),big=step(ch(pr*3.3+wid*17.0),.07),rh=RH*(1.0+big),row=floor(up/rh)+big*400.0,h=ch(row*1.9+wid*41.0+3.0),h2=ch(h*517.0+1.0),fv=fract(up/rh);
    float sp=vZ-uXo*(.45+1.5*h*h)+h2*300.0,ln=mod(floor(h*997.0),32.0),su=sp*rd/(TL*(1.0+big));vec2 gz=vec2(dFdx(vZ),dFdy(vZ))*rd/(TL*(1.0+big)),gu=(side>.5?vec2(dFdx(vL.y),dFdy(vL.y)):vec2(dFdx(vL.x),dFdy(vL.x))*dup)/(rh*32.0);
    float tv=1.0-(ln+1.0-clamp(fv,.04,.96))/32.0,tx=textureGrad(tL,vec2(su,tv),vec2(gz.x,gu.x),vec2(gz.y,gu.y)).r;
    float LR=30.0+46.0*h2,e0=fract(sp/LR),tr=pow(e0,2.2)*(1.0-smoothstep(.965,1.0,e0)),hd=smoothstep(.8,.96,e0)*(1.0-smoothstep(.965,1.0,e0));
    /* the frame: eight tubes running the length of the tunnel, and a ring every block. One ring in a few has a bad connection */
    float dl=abs(ac),dc=(max(g.x,g.y)-min(g.x,g.y))*(side>.5?uSh.y:uSh.x)*1.1,dr=PL*.5-abs(A),rj=floor(W/PL+.5),fl=step(.78,ch(rj*7.3))*step(.55,ch(floor(uT*17.0)+rj*3.0));vec3 cy=vec3(.03,.42,.86),pk=cy,rc=cy;float ron=1.0-.8*fl;
    vec3 lit=cy*exp(-dl*.75)*.55+pk*exp(-dc*.75)*.5+rc*exp(-dr*.5)*.75*ron;
    /* the arrow lights what it passes */
    vec3 a=vWP-uA1,b=vWP-uA2;float d1=dot(a,a),d2=dot(b,b);vec3 lp=mix(pk,cy,smoothstep(-3.0,3.0,d2-d1))*exp(-min(d1,d2)/42.0);
    vec3 kc=h2<.2?vec3(.11,.61,.94):h2<.3?vec3(.35,.62,.85):vec3(.8,.86,.93);
    vec3 c=vec3(.004,.006,.011)+lit*.06+lp*.07+kc*tr*.05;tx*=step(.3,ch(h*63.0));tr*=step(.3,ch(h*63.0));c+=tx*(kc*(.06+.95*tr)+vec3(1.0)*hd*.5+lit*.28+lp*.6);
    float fog=smoothstep(-20.0,-74.0,vZ);c*=1.0-.75*fog;
    c+=(tube_(dl,cy,px,1.0)+tube_(dc,pk,px,1.0))*(1.0-.45*fog)+tube_(dr,rc,px,ron)*(1.0-.3*fog);
    c=mix(c,vec3(.62,.84,1.0),smoothstep(-46.0,-78.0,vZ)*.8);
    if(uR>1.0){vec2 sd2=gl_FragCoord.xy-uC;float r0=length(sd2),q1=r0-rimR(sd2),w0=uR*.02+3.0;c=mix(c,uHotB,exp(-q1*q1/(w0*w0*9.0))*.55*uRim);c=mix(c,vec3(1.0),exp(-q1*q1/(w0*w0))*.95*uRim);}
    gl_FragColor=vec4(c,sw);}`),
   zPix=zWall(`precision highp float;${PF}uniform float uDi,pA,pB,uSk;uniform highp vec3 uSh;uniform sampler2D tP;uniform vec3 uS0,uS1;varying vec3 vWP;varying vec2 vL;varying float vU,vW,vZ;
   float ch(float x){x=fract(x*.1031+.071);x*=x+33.33;x*=x+x;return fract(x);}
   float S(float k){return step(6.5,k)*step(k,7.5);}
   vec3 paint(float h){return h<.14?vec3(1.0,.27,0.0):h<.28?vec3(1.0,.84,.21):h<.42?vec3(.21,.56,.92):h<.56?vec3(1.0,.22,.5):h<.7?vec3(0.0,.8,.47):h<.85?vec3(1.0):vec3(.42,.36,1.0);}
   /* is this spot under the arrow? its ten squares, laid flat */
   float under(vec2 l){float a=floor(l.x+2.5),b=floor(3.0-l.y);if(a<-.5||a>4.5||b<-.5||b>5.5)return 0.0;if(abs(a-2.0)<.5)return 1.0;if(abs(b-3.0)<.5)return abs(a-2.0)>1.5?1.0:0.0;return abs(b-4.0)<.5&&abs(a-2.0)<1.5?1.0:0.0;}
   void main(){float sa=S(pA),sb=S(pB),m0=prt(),sw=mix(sa,sb,m0);if(sw<.01)discard;
    const float PS=.34375;vec2 g=abs(vL)/uSh.xy;float side=step(g.y,g.x),pos=side>.5?step(0.0,vL.x):step(0.0,vL.y),row=side>.5?1.0-pos:2.0+pos,ac=side>.5?vL.y:vL.x;
    /* the wall is a sheet of picture, and the picture is warped like cloth */
    vec2 wv=vec2(sin(ac*.5+vW*.07)*1.6,sin(vW*.142800+uT*1.1)*1.7+sin(vW*.0714+1.0)*1.2),P=vec2(vW/PS,ac/PS+row*64.0+32.0)+wv,w=max(vec2(length(vec2(dFdx(vW),dFdy(vW))),length(vec2((side>.5?dFdx(vL.y):dFdx(vL.x)),(side>.5?dFdy(vL.y):dFdy(vL.x)))))/PS,vec2(.001));
    vec2 b=floor(P+.5),uv=(b+clamp((P-b)/min(w,vec2(1.0)),-.5,.5))/vec2(1024.0,256.0),cel=floor(P),f=P-cel;
    vec3 c=textureGrad(tP,uv,vec2(dFdx(vW)/PS/1024.0,(side>.5?dFdx(vL.y):dFdx(vL.x))/PS/256.0),vec2(dFdy(vW)/PS/1024.0,(side>.5?dFdy(vL.y):dFdy(vL.x))/PS/256.0)).rgb;float fw=max(w.x,w.y),nr=1.0-smoothstep(.18,.6,fw);
    /* people are still placing pixels: one pops in white, then takes its colour */
    float h=ch(mod(cel.x,1024.0)*1.73+cel.y*57.31),tt=uT*.7+h*17.0,h2=ch(h*771.0+floor(tt)*3.1),ph=fract(tt),on=step(.985,h2)*step(ph,.8)*(1.0-smoothstep(.5,1.4,fw));c=mix(c,mix(vec3(1.0),paint(ch(h2*911.0)),smoothstep(.05,.13,ph)),on);
    /* every pixel is a tile with a lit edge and a shaded one */
    vec2 ed=smoothstep(vec2(0.0),max(vec2(.07),w),f)*smoothstep(vec2(0.0),max(vec2(.07),w),1.0-f);c*=mix(1.0,.76+.24*ed.x*ed.y,nr);c+=(1.0-smoothstep(.07,.2,1.0-f.y))*ed.x*ed.y*.1*nr;c*=mix(1.0,.95+.09*h,nr);
    /* the arrow's shadow, falling pixel by pixel */
    vec2 dc=cel+.5-P;vec3 Pc=vWP+vec3(side>.5?vec2(0.0,dc.y):vec2(dc.y,0.0),dc.x)*PS,v=Pc-uS0;vec2 l=vec2(dot(v.xy,uS1.xy),v.z)/uSk;float ok=1.0-step(5.0,abs(dot(v.xy,vec2(-uS1.y,uS1.x))));float s1=under(l)*ok,s2=ok*max(max(under(l+vec2(.42,0.0)),under(l-vec2(.42,0.0))),max(under(l+vec2(0.0,.42)),under(l-vec2(0.0,.42))));
    c*=1.0-.72*s1;c*=1.0-.42*(1.0-s1)*s2*mod(cel.x+cel.y,2.0);
    c*=.9+.1*smoothstep(.0,.25,1.0-min(g.x,g.y)/max(g.x,g.y));
    c=mix(c,vec3(1.0,.5,.24),smoothstep(-26.0,-66.0,vZ)*.55);c=mix(c,vec3(1.0,.96,.9),smoothstep(-58.0,-92.0,vZ));
    if(uR>1.0){vec2 sd2=gl_FragCoord.xy-uC;float r0=length(sd2),q1=r0-rimR(sd2),w0=uR*.02+3.0;c=mix(c,uHotB,exp(-q1*q1/(w0*w0*9.0))*.55*uRim);c=mix(c,vec3(1.0),exp(-q1*q1/(w0*w0))*.95*uRim);}
    gl_FragColor=vec4(c,sw);}`),
  /* YouTube: rays cut from printed paper. Every edge is nudged by a pixel of noise, which both hides the stair-steps and gives the ink its grain */
   zPsy=zWall(`${PF}uniform float uDi,pA,pB,uPg;varying float vU,vW,vZ;varying vec3 vWP;
   float ch(float x){x=fract(x*.1031+.071);x*=x+33.33;x*=x+x;return fract(x);}
   /* smooth noise that closes up round the tube and repeats down it, so there is never a seam */
   float vn(vec2 p,vec2 N){vec2 i0=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);vec2 a=mod(i0,N),b=mod(i0+1.0,N);
     return mix(mix(ch(a.x*3.17+a.y*7.31),ch(b.x*3.17+a.y*7.31),f.x),mix(ch(a.x*3.17+b.y*7.31),ch(b.x*3.17+b.y*7.31),f.x),f.y);}
   float cst(vec2 p,float N,float R,float q){float an=3.14159/N,a=mod(atan(p.x,p.y)+an,2.0*an)-an;vec2 v=length(p)*vec2(cos(a),abs(sin(a)));vec2 B=q*vec2(cos(an),sin(an)),e0=B-vec2(R,0.0);v.x-=R;return (e0.y*v.x-e0.x*v.y)/length(e0);}
   float rb(vec2 p,vec2 b,float q){vec2 d=abs(p)-b+q;return length(max(d,0.0))+min(max(d.x,d.y),0.0)-q;}
   float tr3(vec2 p,float R){return max(abs(p.x)*.866+p.y*.5,-p.y)-R*.5;}
   mat2 ro2(float a){return mat2(cos(a),sin(a),-sin(a),cos(a));}
   #define PUT(col,dd) {float q_=(dd);float a_=clamp(fwidth(q_),.0005,px*1.5);c=mix(c,col,1.0-smoothstep(-a_,a_,q_));}
   float S(float k){return step(.5,k)*step(k,1.5);}
   const vec3 CO=vec3(.965,.42,.31),RE=vec3(.83,.1,.09),BL=vec3(.02,.62,.83),MU=vec3(.81,.655,.1),GR=vec3(.03,.6,.45),PI=vec3(.87,.46,.7),BK=vec3(.02,.028,.04),CR=vec3(.905,.835,.785);
   vec3 col8(float i0){float k=mod(i0,8.0);return k<.5?BK:k<1.5?MU*1.18:k<2.5?RE*1.1:k<3.5?BL:k<4.5?BK:k<5.5?vec3(1.0,.42,.55):k<6.5?GR:vec3(.97,.86,.2);}
   void main(){float sa=S(pA),sb=S(pB),m0=prt(),sw=mix(sa,sb,m0);if(sw<.01)discard;float k=sa<.5?pB:sb<.5?pA:m0>.5?pB:pA;
    float px=clamp(max(fwidth(vU)*44.0,fwidth(vW)),.0005,1.5);
    vec2 sp=floor(gl_FragCoord.xy);float g1=ch(sp.x*1.71+sp.y*37.13),g2=ch(sp.x*13.37+sp.y*2.93+5.0);
    float jx=clamp(fwidth(vU)*44.0,.0,.6),jy=clamp(fwidth(vW),.0,.9);
    float xr=vU+vW/352.0+(g1-.5)*jx/44.0,W=vW+(g2-.5)*jy,x=xr*44.0,far=smoothstep(.1,.42,px);
    /* rays of uneven width, some with a scalloped, torn edge */
    float torn=smoothstep(.45,.6,vn(vec2(xr*11.0,W/29.333),vec2(11.0,12.0))),wob=torn*((vn(vec2(xr*22.0,W/1.1),vec2(22.0,320.0))-.5)*.34+.1*abs(sin(W*2.142)));
    float q=xr*36.0+.8*sin(xr*18.8496)+.5*sin(xr*43.982+1.0)+wob*1.3,id=mod(floor(q),36.0);
    float yy=W/70.4+ch(id*3.3)+.02*vn(vec2(xr*44.0,W/4.4),vec2(44.0,80.0)),seg=mod(floor(yy),5.0),m=(mod(id*5.0+seg*7.0+floor(ch(id*2.7+seg)*2.0),12.0)+.5)/12.0;
    /* amoeba cut-outs lying over the rays, in stacked rings of colour */
    float wx=vn(vec2(xr*11.0,W/8.8),vec2(11.0,40.0)),b=vn(vec2(xr*5.0+wx*.55,W/17.6+wx*.4),vec2(5.0,20.0))+.05*wx;
    if(b>.69){float lv=floor((b-.69)*17.0),rg0=floor(W/88.0);m=ch(lv*7.7+mod(rg0,4.0)*3.1+4.0);}
    vec3 c;float dk=0.0;
    float n1=vn(vec2(xr*88.0,W/1.76),vec2(88.0,200.0));
    if(m<.17){c=CO;/* red spots, two sizes */
      for(int j=0;j<2;j++){float N=j==0?66.0:120.0;vec2 g=vec2(xr*N,W*N/44.0),i1=mod(floor(g),vec2(N,N*8.0));float h=ch(i1.x*1.9+i1.y*4.3+float(j));vec2 p=fract(g)-.5-(vec2(ch(h*31.0),ch(h*17.0))-.5)*.5;c=mix(c,RE,step(length(p),.12+.24*h)*(1.0-far)*.95);}c=mix(c,vec3(.92,.32,.24),far);}
    else if(m<.3)c=BL;else if(m<.46)c=MU;else if(m<.54)c=GR;else if(m<.67)c=PI;
    else if(m<.79){/* long stripes */float v=fract(xr*52.0+(n1-.5)*.35*torn+.12*sin(W*.6));dk=step(v,.5);c=mix(mix(CR,BK,dk),CR*.45,far);}
    else if(m<.9){/* zebra, across the tunnel */float v=fract(W/3.52+(vn(vec2(xr*22.0,W/7.04),vec2(22.0,50.0))-.5)*1.5);dk=step(v,.5);c=mix(CR,BK,dk);}
    else if(m<.915){dk=1.0;c=BK;}
    else{/* squiggles: every ink at once */float v=xr*96.0+3.4*vn(vec2(xr*44.0,W/2.2),vec2(44.0,160.0))+1.6*n1+uT*.5;c=mix(col8(floor(v)),vec3(.6,.45,.3),far);dk=.5;}
    /* stipple over everything: dark on the colours, pale on the black */
    {vec2 g=vec2(xr*230.0,W*230.0/44.0);g.x+=.5*mod(floor(g.y),2.0);vec2 i1=mod(floor(g),vec2(230.0,1840.0));float h=ch(i1.x*2.3+i1.y*3.7);vec2 p=fract(g)-.5-(vec2(ch(h*19.0),ch(h*7.0))-.5)*.35;float o=step(length(p),.1+.1*h)*(1.0-smoothstep(.04,.12,px));
      c=mix(c,dk>.75?CR:dk>.25?c:c*.42,o*(dk>.75?step(.35,h):.8));}
    c*=.93+.14*g1;
    
    /* the red bar along the floor */
    {float x1=(vU-.75)*44.0,zs=mix(-3.0,-36.0,uPg);vec2 p=vec2(x1,(vZ-zs)*.55);PUT(CR,abs(x1)-1.62)PUT(BK,abs(x1)-1.45)PUT(vec3(.55),abs(x1)-.42)PUT(vec3(1.0,0.0,.17),max(abs(x1)-.42,(zs-vZ)*.5))PUT(vec3(1.0),length(p)-1.35)PUT(vec3(1.0,0.0,.17),length(p)-1.05)}
    c=mix(c,vec3(.05,.02,.04),smoothstep(-14.0,-58.0,vZ)*.78);c=mix(c,vec3(.62,.03,.13),smoothstep(-54.0,-76.0,vZ)*.75);
    if(uR>1.0){vec2 sd2=gl_FragCoord.xy-uC;float r0=length(sd2),q1=r0-rimR(sd2),w0=uR*.02+3.0;c=mix(c,uHotB,exp(-q1*q1/(w0*w0*9.0))*.55*uRim);c=mix(c,vec3(1.0),exp(-q1*q1/(w0*w0))*.95*uRim);}
    gl_FragColor=vec4(c,sw);}`),
  /* the gallery: walls hung edge to edge with posts, in columns of uneven height that slide past one another.
     Pictures turn with the wall, so floor, sides and ceiling all read the right way up */
   zFlu=zWall(`${PF}uniform float uDi,pA,pB;uniform sampler2D tP;varying float vU,vW,vZ;varying vec3 vWP;
   float ch(float x){x=fract(x*.1031+.071);x*=x+33.33;x*=x+x;return fract(x);}
   /* smooth noise that closes up round the tube and repeats down it, so there is never a seam */
   float vn(vec2 p,vec2 N){vec2 i0=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);vec2 a=mod(i0,N),b=mod(i0+1.0,N);
     return mix(mix(ch(a.x*3.17+a.y*7.31),ch(b.x*3.17+a.y*7.31),f.x),mix(ch(a.x*3.17+b.y*7.31),ch(b.x*3.17+b.y*7.31),f.x),f.y);}
   float cst(vec2 p,float N,float R,float q){float an=3.14159/N,a=mod(atan(p.x,p.y)+an,2.0*an)-an;vec2 v=length(p)*vec2(cos(a),abs(sin(a)));vec2 B=q*vec2(cos(an),sin(an)),e0=B-vec2(R,0.0);v.x-=R;return (e0.y*v.x-e0.x*v.y)/length(e0);}
   float rb(vec2 p,vec2 b,float q){vec2 d=abs(p)-b+q;return length(max(d,0.0))+min(max(d.x,d.y),0.0)-q;}
   float tr3(vec2 p,float R){return max(abs(p.x)*.866+p.y*.5,-p.y)-R*.5;}
   mat2 ro2(float a){return mat2(cos(a),sin(a),-sin(a),cos(a));}
   #define PUT(col,dd) {float q_=(dd);float a_=clamp(fwidth(q_),.0005,px*1.5);c=mix(c,col,1.0-smoothstep(-a_,a_,q_));}
   float S(float k){return step(3.5,k)*step(k,4.5);}
   void main(){float sa=S(pA),sb=S(pB),m0=prt(),sw=mix(sa,sb,m0);if(sw<.01)discard;float k=sa<.5?pB:sb<.5?pA:m0>.5?pB:pA;
    float px=clamp(max(fwidth(vU)*44.0,fwidth(vW)),.0005,1.5);const float N=10.0,H0=14.6667;float cw=44.0/N;
    float q=vU*N,id=mod(floor(q),N),hc=ch(id*4.7+1.0),W=vW+mod(uT*(hc-.5)*7.0,352.0)+hc*31.0;
    float yy=W/H0,ro=floor(yy),rm=mod(ro,24.0),fy=fract(yy),sp=.36+.28*ch(id*2.9+rm*6.1),up=step(sp,fy);
    float h0=mix(sp,1.0-sp,up)*H0,y=mix(fy,fy-sp,up)*H0,hh=ch(id*7.3+rm*3.9+up*51.0);
    const float G=.17;vec2 b0=vec2(cw,h0)*.5-G,p=vec2((fract(q)-.5)*cw,y-h0*.5);
    float an=(id+.5)/N*6.28318,cs=cos(an),sn=sin(an),sd=step(.62,abs(cs));
    /* picture coordinates: x to the right, y up, whichever wall this is */
    vec2 t=mix(vec2(p.x,-p.y)*(sn>0.0?-1.0:1.0),(cs>0.0?1.0:-1.0)*vec2(p.y,p.x),sd),ts=mix(b0,b0.yx,sd);
    vec2 gx=vec2(dFdx(vU)*44.0,dFdx(vW)),gy=vec2(dFdy(vU)*44.0,dFdy(vW));vec2 gX=mix(gx,gx.yx,sd),gY=mix(gy,gy.yx,sd);
    float kx=max(ts.x/.75,ts.y)*(1.0+.05*sin(uT*.8+hh*30.0)+.05);vec2 uv=t/(2.0*kx*vec2(.75,1.0))+.5;vec2 du=1.0/(2.0*kx*vec2(.75,1.0));
    float ix=mod(id*17.0+(rm*2.0+up)*11.0,48.0);vec2 cell=vec2(mod(ix,8.0),floor(ix/8.0+.001));uv=clamp(uv,.015,.985);
    vec2 A=vec2(.125,.1666667);vec2 at=vec2((cell.x+uv.x)*A.x,1.0-(cell.y+1.0-uv.y)*A.y);
    vec3 pic=textureGrad(tP,at,gX*du*A,gY*du*A).rgb;
    /* nothing on these walls but pins */
    vec3 c=vec3(1.0,.985,.975);
    {float ds=rb(p-vec2(.07,.12),b0,.55);c*=1.0-.16*(1.0-smoothstep(-.05,.35,ds));}
    PUT(pic,rb(p,b0,.55))
    /* save buttons blink on here and there */
    {float on=step(.9,ch(hh*13.0))*step(.35,sin(uT*1.6+hh*50.0));vec2 z=t-ts+vec2(.95,.62);PUT(vec3(.9,0.0,.137),rb(z,vec2(.72,.36),.36)+(1.0-on)*9.0)PUT(vec3(1.0),rb(z,vec2(.36,.055),.05)+(1.0-on)*9.0)}
    c=mix(c,vec3(1.0,.96,.95),smoothstep(-22.0,-64.0,vZ)*.9);
    if(uR>1.0){vec2 sd2=gl_FragCoord.xy-uC;float r0=length(sd2),q1=r0-rimR(sd2),w0=uR*.02+3.0;c=mix(c,uHotB,exp(-q1*q1/(w0*w0*9.0))*.55*uRim);c=mix(c,vec3(1.0),exp(-q1*q1/(w0*w0))*.95*uRim);}
    gl_FragColor=vec4(c,sw);}`);zFlu.material.uniforms.tP={value:zAtlas()};
  /* prism burst: only while switching between light and dark. Split light flies outwards from where the arrow vanishes */
  const zBurst=new tn(new xi(2,2),new en({depthTest:!1,depthWrite:!1,transparent:!0,uniforms:{...n,uFl:{value:0},uFt:{value:0},uNt:{value:0}},vertexShader:"void main(){gl_Position=vec4(position.xy,0.0,1.0);}",fragmentShader:`${PF}uniform float uDi,uFl,uFt,uNt;
   float h1(float x){return fract(sin(x*127.13)*43758.5453);}
   vec3 spec(float t){return clamp(.5+.62*cos(6.2832*(t+vec3(0.0,.67,.33))),0.0,1.0);}
   /* one fan of beams: N slots round the circle, each with its own width, speed and colours */
   vec3 fan(float a,float r,float N,float seed,float keep,float wide,float spd,float stretch){
     float x=a/6.28318*N,fl=floor(x),f=x-fl-.5,id=mod(fl,N),h=h1(id+seed),g=h1(id*1.7+seed+9.0),k=h1(id*2.3+seed+31.0);if(h<keep)return vec3(0.0);
     float lr=log(r+.03)*stretch-uFt*spd*(.6+.8*g)+k*7.0,q=fract(lr);float along=smoothstep(0.0,.3,q)*(1.0-smoothstep(.42,1.0,q));
     float w=wide*(.35+.65*g);float body=1.0-smoothstep(w*.25,w,abs(f+(k-.5)*.25));
     return mix(spec(q*.95+k*.8+f*.35),vec3(.62,.2,1.0),.28*step(.55,g))*along*body;}
   void main(){vec2 d=gl_FragCoord.xy-uC;vec2 p=d/uDi;float r=length(p),a=atan(p.y,p.x);
     float reach=smoothstep(0.0,.16,r)*(1.0-smoothstep(.25+.95*uFl,.7+1.1*uFl,r));
     vec3 c=fan(a,r,10.0,3.0,.52,.5,.7,.8)*.72+fan(a+.3,r,17.0,17.0,.6,.4,1.0,1.0)*.72+fan(a,r,40.0,41.0,.68,.32,1.5,1.25)*.95+fan(a+.1,r,84.0,77.0,.8,.28,2.1,1.5)*1.15;
     c*=reach*mix(1.0,.62,smoothstep(.5,1.2,r));
     /* soft violet and blue glows drifting out of focus */
     for(int j=0;j<6;j++){float fj=float(j),an=fj*1.047+h1(fj+2.0)*.9,rr=.22+fract(h1(fj+5.0)+uFt*.22)*.95;vec2 u=vec2(cos(an),sin(an)),q=p-u*rr;vec2 b=abs(vec2(dot(q,u),dot(q,vec2(-u.y,u.x))));float bx=(1.0-smoothstep(.05,.2,b.x))*(1.0-smoothstep(.03,.12,b.y));
       c+=mix(vec3(.45,.1,.95),vec3(.12,.28,1.0),h1(fj+8.0))*bx*.5*smoothstep(.15,.35,rr)*(1.0-smoothstep(.8,1.15,rr));}
     float core=exp(-r*r/(.0009+.0045*uFl))*1.5,halo=exp(-r/(.035+.1*uFl))*.95;c+=vec3(1.0)*core+vec3(.45,.85,1.0)*halo;
     c=pow(c,vec3(1.18))*uFl*1.2;float lum=max(c.r,max(c.g,c.b));
     /* dark around the burst so the colours glow; the mode that is opening stays clean inside the portal */
     float night=.97*uNt*smoothstep(0.0,.6,uFl)*(1.0-prt());float A=max(night,1.0-exp(-lum*2.2));vec3 bg=vec3(.012,.007,.035);
     vec3 col=bg*night+c*(1.15);gl_FragColor=vec4(min(col/max(A,.001),vec3(1.0)),A);}`}));
  const zPostU={tS:{value:null},uRs:{value:[1,1]},uO:{value:[0,0]},uSz:{value:[1,1]},uG:{value:0},uPr:{value:0},uC:n.uC,uDi:n.uDi,uT:n.uT},zPostS=new _s;let zRT=null;
  {const q0=new tn(new xi(2,2),new en({depthTest:!1,depthWrite:!1,uniforms:zPostU,vertexShader:"void main(){gl_Position=vec4(position.xy,0.0,1.0);}",fragmentShader:`
   uniform sampler2D tS;uniform vec2 uRs,uO,uSz,uC;uniform float uG,uPr,uDi,uT;
   float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
   vec3 at(vec2 p){p=clamp(p,uO+1.0,uO+uSz-1.0);return texture2D(tS,p/uRs).rgb;}
   /* each step along the smear carries one slice of the spectrum: red leads, violet trails */
   vec3 band(float t){return vec3(smoothstep(.62,.0,t)+.35*smoothstep(.82,1.0,t),1.0-smoothstep(0.0,.42,abs(t-.5)),smoothstep(.38,1.0,t));}
   void main(){vec2 fc=gl_FragCoord.xy,d=fc-uC;float r=length(d)/uDi;vec2 dir=d/max(length(d),1.0);
    /* the glass bends: a slow swell rolling outwards */
    float sw=sin(r*8.5-uT*5.0)*exp(-abs(r-.45)*1.6);fc+=dir*uDi*.075*uG*sw;fc+=vec2(-dir.y,dir.x)*uDi*.03*uG*sin(r*5.0+uT*2.3);
    /* torn bands and slipped blocks, changing eight times a second */
    vec2 g=(fc-uO)/uSz;float tk=floor(uT*8.0),row=floor(g.y*9.0+3.0*h(vec2(tk,1.0))),fine=floor(g.y*46.0);
    float a=step(1.0-.46*uG,h(vec2(row,tk))),b=step(1.0-.2*uG,h(vec2(fine,tk+7.0)));
    fc.x+=uSz.x*uG*(a*(h(vec2(row,tk+3.0))-.5)*.13+b*(h(vec2(fine,tk+5.0))-.5)*.07);
    vec2 cell=floor(g*vec2(11.0,7.0));float bl=step(1.0-.13*uG,h(cell+tk*1.7));fc+=bl*uSz*uG*(vec2(h(cell+tk),h(cell+tk+4.0))-.5)*.1;
    float tear=max(max(a,b*.7),bl);
    /* prism smear towards the light, plus a sideways split where the picture is torn */
    vec3 sum=vec3(0.0),wt=vec3(0.0);vec2 v=(fc-uC);float jt=h(gl_FragCoord.xy+fract(uT))*.9;float len=uPr*(.06+.3*smoothstep(0.0,1.0,r));vec2 sd=vec2(uSz.x*(.006+.016*tear)*uG,0.0);
    for(int k=0;k<16;k++){float t=(float(k)+jt)/16.0;vec3 w=band(t);sum+=w*at(fc-v*len*(t-.18)+sd*(t-.5)*2.0);wt+=w;}
    vec3 c=sum/wt;c*=1.0-.07*uG*step(.5,fract(gl_FragCoord.y*.25));gl_FragColor=vec4(c,1.0);}`}));q0.frustumCulled=!1;zPostS.add(q0)}
  function zDraw(ss){if(zGl<.006&&zPr<.006){_e.clear();_e.render(t,e);return}
    const W=dg.width,Hh=dg.height;if(!zRT)zRT=new je(W,Hh,{samples:zSlow>.022?0:4});if(zRT.width!==W||zRT.height!==Hh)zRT.setSize(W,Hh);
    const x0=Math.floor(H.x*i),y0=Math.floor(ss*i),w0=Math.floor(H.w*i),h0=Math.floor(H.h*i);zRT.viewport.set(x0,y0,w0,h0);zRT.scissor.set(x0,y0,w0,h0);zRT.scissorTest=!0;
    _e.setRenderTarget(zRT);_e.clear();_e.render(t,e);_e.setRenderTarget(null);
    zPostU.tS.value=zRT.texture;zPostU.uRs.value=[W,Hh];zPostU.uO.value=[x0,y0];zPostU.uSz.value=[w0,h0];zPostU.uG.value=zGl;zPostU.uPr.value=zPr;_e.clear();_e.render(zPostS,e)}
  zBurst.frustumCulled=!1;zBurst.renderOrder=1e3;zBurst.visible=!1;t.add(zBurst);
  const FADE="float d=-mv.z;float f=clamp(1.0-(d-5.0)/66.0,0.0,1.0);vHot=1.0-smoothstep(0.0,2.6,abs(p.z-uPulse));";
  const dg0=new Ye;dg0.setAttribute("position",new Pe(new Float32Array(dp),3));dg0.setAttribute("aE",new Pe(new Float32Array(dq),3));dg0.setIndex(dx);
  const dots=new tn(dg0,new en({transparent:!0,depthWrite:!1,side:sn,uniforms:_.uniforms,vertexShader:`attribute vec3 aE;varying float vA;varying float vHot;varying vec2 vC;${ZW}${Nh}
   void main(){vec3 p=position;p.z=warp(mod(p.z+uOff,uLen)-uLen);p.xy=tube(p.xy,p.z)+bend(p.z);vec4 mv=modelViewMatrix*vec4(p,1.0);${FADE}
    vHot=max(vHot,aE.z);vC=aE.xy;mv.xy+=aE.xy*max(.032+.026*aE.z,.8*max(d,.1)/uPx);vA=f*sqrt(f);gl_Position=lens(projectionMatrix*mv);}`,fragmentShader:FR.replace("void main(){","varying vec2 vC;void main(){float q=length(vC);if(q>1.0)discard;").replace("vA*(.5","(1.0-smoothstep(.78,1.0,q))*vA*(.5")}));
  const lg0=new Ye;lg0.setAttribute("position",new Pe(new Float32Array(lp),3));
  const loops=new ys(lg0,new en({transparent:!0,depthWrite:!1,uniforms:_.uniforms,vertexShader:`varying float vA;varying float vHot;${ZW}${Nh}
   void main(){vec3 p=position;p.z=warp(mod(p.z+uOff,uLen)-uLen);p.xy=tube(p.xy,p.z)+bend(p.z);vec4 mv=modelViewMatrix*vec4(p,1.0);${FADE}vA=f*.38;gl_Position=lens(projectionMatrix*mv);}`,fragmentShader:FR}));
  dots.frustumCulled=loops.frustumCulled=!1;t.add(loops);
  {const wp=[],wa=[],wx=[],rp=[],ra=[],N=28;
   for(let D=0;D<s;D++){for(let J=0;J<N;J++){const h=ve(D*3+1,J*5+2);if(h>.17)continue;const c=wp.length/3;
      for(const [u,v] of [[.06,.05],[.94,.05],[.06,.95],[.94,.95]]){const t=(J+u)/N*Math.PI*2;wp.push(Math.cos(t)*o,Math.sin(t)*o,-D*a);wa.push(v*a,.05+.17*ve(D,J),ve(J,D)*6.28)}wx.push(c,c+1,c+2,c+2,c+1,c+3)}
     for(let J=0;J<14;J++){const t=J/14*Math.PI*2;for(const v of [0,1]){rp.push(Math.cos(t)*o,Math.sin(t)*o,-D*a);ra.push(v*a,.2,-1)}}}
   const mk=(p,q,ix)=>{const y=new Ye;y.setAttribute("position",new Pe(new Float32Array(p),3));y.setAttribute("aP",new Pe(new Float32Array(q),3));ix&&y.setIndex(ix);return y};
   const mt=new en({transparent:!0,depthWrite:!1,side:sn,uniforms:_.uniforms,vertexShader:`attribute vec3 aP;uniform float uCalm;varying float vA;varying float vHot;${ZW}${Nh}
    void main(){vec3 p=position;p.z=warp(mod(p.z+uOff,uLen)-uLen-aP.x);p.xy=tube(p.xy,p.z)+bend(p.z);vec4 mv=modelViewMatrix*vec4(p,1.0);${FADE}
     vHot*=.8;vA=f*aP.y*(aP.z<0.0?2.6-1.6*uCalm:uCalm)*(aP.z<0.0?1.0:clamp((d-5.0)/9.0,0.0,1.0))*(aP.z<0.0?1.0:.55+.45*sin(uT*1.3+aP.z)+vHot*2.0);gl_Position=lens(projectionMatrix*mv);}`,fragmentShader:FR});
   const pn=new tn(mk(wp,wa,wx),mt),rl=new ys(mk(rp,ra),mt);pn.frustumCulled=rl.frustumCulled=!1;t.add(pn);t.add(rl)}
  t.add(dots);
  /* solids that live in each dimension, turned on a lathe: profile [radius, height], number of sides */
  const lathe=(pf,N,ro0=0,close=0)=>{const p=[],m=[],ln=[],P=(q,k)=>{const t=(k/N)*Math.PI*2+ro0;return[Math.cos(t)*q[0],q[1],Math.sin(t)*q[0]]},L=pf.length;
    const tri=(A,B,C)=>{const u=B.map((v,q)=>v-A[q]),v=C.map((w,q)=>w-A[q]);const c=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]],l=Math.hypot(...c);if(l<1e-6)return;for(const w of [A,B,C]){p.push(...w);m.push(c[0]/l,c[1]/l,c[2]/l)}};
    for(let q=0;q<(close?L:L-1);q++){const a=pf[q],b=pf[(q+1)%L];for(let k=0;k<N;k++){const A=P(a,k),B=P(a,k+1),C=P(b,k),D=P(b,k+1);tri(A,C,B);tri(B,C,D);if(N<=6&&(a[0]||b[0])&&!(a[1]===b[1]&&(!a[0]||!b[0])))ln.push(...A,...C)}}
    if(N<=6||L<9)for(const q of pf)if(q[0]>.01)for(let k=0;k<N;k++)ln.push(...P(q,k),...P(q,k+1));
    const f=new Ye,e0=new Ye;f.setAttribute("position",new Pe(new Float32Array(p),3));f.setAttribute("aN",new Pe(new Float32Array(m),3));e0.setAttribute("position",new Pe(new Float32Array(ln),3));e0.setAttribute("aN",new Pe(new Float32Array(ln.length),3));return{f,e:e0,lines:ln.length>0}};
  const ball=Array.from({length:13},(q,k)=>[Math.sin(k/12*Math.PI)*.8,Math.cos(k/12*Math.PI)*.8]);
  const SOL={1:[lathe([[0,.3],[1,.3],[1,-.3],[0,-.3]],3),lathe([[0,.12],[1,.12],[1,-.12],[0,-.12]],4,Math.PI/4)],
   2:[lathe([[1,.2],[1,-.2],[.68,-.2],[.68,.2]],36,0,1),lathe(ball,20)],
   3:[lathe([[0,1.1],[.72,0],[0,-1.1]],4),lathe([[0,1.5],[.34,.5],[.34,-.5],[0,-1.5]],4)],
   4:[lathe([[0,1],[.62,1],[.52,.78],[.24,.62],[.3,.08],[.56,-.08],[.05,-.12],[0,-1.1]],18),lathe([[0,.34],[.85,.34],[.85,-.34],[0,-.34]],6)]};
  const sm=[0,1].map(q=>{const u={...n,sd:{value:q},cF:{value:[1,1,1]},cS:{value:[1,1,1]},cL:{value:[1,1,1]}},V=`attribute vec3 aN;varying float vL;varying float vF;${Nh}
     void main(){vec4 mv=modelViewMatrix*vec4(position,1.0);vec3 k=normalize(normalMatrix*(aN+vec3(1e-5)));vL=abs(dot(k,normalize(vec3(.35,.75,.55))));vF=clamp(1.0-(-mv.z-46.0)/30.0,0.0,1.0);gl_Position=lens(projectionMatrix*mv);}`,
     G=`${PF}uniform float sd;uniform vec3 cF,cS,cL;varying float vL;varying float vF;void main(){float sw=prt();sw=sd>.5?sw:1.0-sw;if(sw<.01)discard;`;
    return{u,f:new en({transparent:!0,side:sn,polygonOffset:!0,polygonOffsetFactor:1.5,polygonOffsetUnits:2,uniforms:u,vertexShader:V,fragmentShader:G+"gl_FragColor=vec4(mix(cS,cF,smoothstep(.1,.9,vL)),vF*sw);}"}),
     l:new en({transparent:!0,depthWrite:!1,uniforms:u,vertexShader:V,fragmentShader:G+"gl_FragColor=vec4(cL,vF*sw);}"})}});
  const GN=9,GS=8.4,zGal=[0,1].map(q=>Array.from({length:GN},(_0,j)=>{const m=new tn(new xi(1,1,10,8),new en({transparent:!0,depthWrite:!1,side:sn,uniforms:{...n,sd:{value:q},tx:{value:null},op:{value:0},rf:{value:0},gs:{value:0},gt:{value:0},as:{value:1},kx:{value:0},uA1:{value:new U},uA2:{value:new U}},vertexShader:`varying vec2 vU;varying vec3 vP;${Nh}
     void main(){vU=uv;vP=(modelMatrix*vec4(position,1.0)).xyz;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(position,1.0));}`,fragmentShader:`${PF}uniform float sd,op,rf,gs,gt,as,kx;uniform vec3 uA1,uA2;uniform sampler2D tx;varying vec2 vU;varying vec3 vP;void main(){float sw=prt();sw=sd>.5?sw:1.0-sw;if(sw<.01)discard;
      if(rf>.5){vec2 e=smoothstep(vec2(0.0),vec2(.2),vU)*smoothstep(vec2(0.0),vec2(.2),1.0-vU);gl_FragColor=vec4(0.0,0.0,0.0,e.x*e.y*.5*op*sw);return;}
      vec4 c=texture2D(tx,vU);
      if(gs>.5){/* glass: a lit rim that splits into colour, and a slow sheen sliding across */
        vec2 h=vec2(as,1.0)*.5-.012,p=(vU-.5)*vec2(as,1.0),q=abs(p)-h+.09;float d=length(max(q,0.0))+min(max(q.x,q.y),0.0)-.09;float in0=1.0-smoothstep(-.004,.004,d);
        float up=.45+.55*smoothstep(-.6,.6,dot(p,vec2(-.7,1.0)));vec3 rim=vec3(exp(-abs(d+.006)*70.0),exp(-abs(d+.014)*70.0),exp(-abs(d+.022)*70.0))*up;
        float x0=fract(gt)*3.4-1.2,sh=smoothstep(.16,0.0,abs(p.x+p.y*.55-x0))*.17+smoothstep(.03,0.0,abs(p.x+p.y*.55-x0-.24))*.14;float inner=exp(d*9.0)*.16;
        vec3 g0=mix(vec3(.1,.16,.24),vec3(.34,.47,.62),smoothstep(-.5,.5,p.y));float a=in0*.3;vec3 o=mix(g0,c.rgb,c.a);a=max(a,c.a*in0);o+=rim*vec3(.95,1.0,1.1)+(sh+inner)*in0;a=clamp(a+max(rim.r,max(rim.g,rim.b))*.9+(sh+inner)*in0,0.0,1.0);gl_FragColor=vec4(o,a*sw*op);return;}
      if(kx>.5){vec3 a=vP-uA1,b=vP-uA2;a.z*=.7;b.z*=.7;float la=exp(-dot(a,a)/38.0),lb=exp(-dot(b,b)/38.0);vec2 q=abs((vU-.5)*vec2(2.11,1.0))-vec2(1.055,.5)+.1;float d=length(max(q,0.0))+min(max(q.x,q.y),0.0)-.1;
        vec3 n0=mix(vec3(1.0,.08,.5),vec3(.0,.82,.95),smoothstep(-.12,.12,la-lb))*max(la,lb);c.rgb+=n0*(exp(d*34.0)*2.4+exp(d*7.0)*.55+.05)+vec3(1.0)*exp(-abs(d+.012)*90.0)*max(la,lb)*.6;}
      gl_FragColor=vec4(c.rgb,sw*c.a*op);}`}));
     m.visible=!1;m.frustumCulled=!1;m.renderOrder=2;t.add(m);const f=new tn(m.geometry,m.material.clone());for(const u in n)f.material.uniforms[u]=n[u];f.material.uniforms.rf.value=1;f.visible=!1;f.frustumCulled=!1;f.renderOrder=1;t.add(f);return{m,f,j,b:0,k:0}}));
  let zGT={},zSeen={};const zGTex=k=>zGT[k]=zGT[k]||Array.from({length:zN(k)},(_0,j)=>zTile(k,j));
  function zGalPal(k,c){const q=c==="A"?0:1,on=k===1;for(const g of zGal[q]){if(on&&g.k!==k){g.b=-11-g.j*GS;g.p=g.j+(zSeen[k]||0);g.k=k}if(q===0&&on){const o0=zGal[1][g.j];if(o0.k===k&&zTg===-1&&zSwap){g.b=o0.b;g.p=o0.p}}g.k=on?k:0;g.m.visible=on;if(!on)g.f.visible=!1;if(on){const T=zGTex(k);g.m.material.uniforms.tx.value=T[g.p%T.length]}}}
  function zLay(k,p){const w=oi()?.8:1,L=[Math.PI,0,-Math.PI/2][p%3];
    return k===1?[L,9.2*w,6.92*w]:k===2?[p%2?0:Math.PI,3.7*w,7.26*w]:k===3?[L,8.6*w,4.07*w]:[L,4.1*w,6.06*w]}
  const zWallAt=(a,z,o0)=>{const h=n.uSh.value,q=(b0)=>{const c=Math.abs(Math.cos(b0))/h[0]+1e-4,i0=Math.abs(Math.sin(b0))/h[1]+1e-4;return 4.2*Math.pow(Math.pow(c,h[2])+Math.pow(i0,h[2]),-1/h[2])},w=n.uTw.value*Math.max(0,-z)*.03,
     R=q(a),R1=q(a+.02),R0=q(a-.02);let tx=Math.cos(a+.02+w)*R1-Math.cos(a-.02+w)*R0,ty=Math.sin(a+.02+w)*R1-Math.sin(a-.02+w)*R0;const l0=Math.hypot(tx,ty);o0.x=Math.cos(a+w)*R;o0.y=Math.sin(a+w)*R;o0.tx=tx/l0;o0.ty=ty/l0;o0.nx=-ty/l0;o0.ny=tx/l0;return o0};
  const zW0={},gX=new U,gY=new U,gN=new U,gF=new U;
  const zGz=z=>z+60*Math.pow(ro((z+3.5)/3.5),4);
  function zGallery(J,at,an){const v={x:0,y:0};for(const q of [0,1])for(const g of zGal[q]){if(!g.k)continue;
     const mv=zTg>=0;g.b+=J*(q===0&&mv&&zBz?Math.max(14,ye*.6):g.k===1?14:g.k===3?11:12);
     if(g.b>0){g.b-=GN*GS;if(q===0)zSeen[g.k]=(g.p+1)%zN(g.k);g.p+=GN;const T=zGTex(g.k);g.m.material.uniforms.tx.value=T[g.p%T.length]}
     const e0=q===1?1-zPo:0,z=zGz(g.b)-(zBz?e0*e0*60:e0*e0*30),L0=zLay(g.k,g.p);Ti(z,at,an,v);const f=ro((e.position.z-z-.5)/1)*ro((50+z)/15);
     {const v2={x:0,y:0};Ti(z-2,at,an,v2);zWallAt(L0[0],z,zW0);
      gF.set((v2.x-v.x)/2,(v2.y-v.y)/2,-1).normalize();gN.set(zW0.nx,zW0.ny,0);
      /* lean each tile a little off the wall towards the viewer */
      gN.addScaledVector(gF,-gN.dot(gF)).normalize().normalize();
      if(Math.abs(zW0.nx)>.5){const u0=zW0.ty>0?1:-1;gY.set(zW0.tx*u0,zW0.ty*u0,0);gY.addScaledVector(gN,-gY.dot(gN)).normalize();gX.crossVectors(gY,gN)}
      else{const u0=zW0.tx>0?1:-1;gX.set(zW0.tx*u0,zW0.ty*u0,0);gX.addScaledVector(gN,-gX.dot(gN)).normalize();gY.crossVectors(gN,gX)}
      L.makeBasis(gX,gY,gN);g.m.quaternion.setFromRotationMatrix(L);
      const bob=Math.sin(at*.8+g.p*1.7),off=(g.k===1||g.k===3?.85:1)+bob*.07;g.m.position.set(zW0.x+zW0.nx*off+v.x,zW0.y+zW0.ny*off+v.y,z);g.m.scale.set(L0[1],L0[2],1);const mu=g.m.material.uniforms;mu.op.value=f;mu.gs.value=0;mu.gt.value=at*.16+g.p*.37+z*.02;mu.as.value=L0[1]/L0[2];
      /* its shadow, down on the wall */
      g.f.visible=g.m.visible;g.f.quaternion.copy(g.m.quaternion);g.f.position.set(zW0.x+zW0.nx*.05+v.x,zW0.y+zW0.ny*.05+v.y,z-.25);g.f.scale.set(L0[1]*1.13,L0[2]*1.15,1);g.f.material.uniforms.op.value=f*(g.k===3?.55:1)}
     g.m.renderOrder=2+(z+80)*.01}}
  /* reflections. Each flat wall is a mirror: a copy of the thing stands the same distance behind it, and shows only where your line of sight really crosses that wall */
  {const U0=zPix.material.uniforms;U0.uS0={value:new U};U0.uS1={value:new U};U0.uSk={value:1};
   const c=document.createElement("canvas");c.width=1024;c.height=256;const m=new $i(c);m.colorSpace="";m.anisotropy=8;m.wrapS=1000;m.magFilter=1006;m.minFilter=1008;U0.tP={value:m};const g=new Image;g.onload=()=>{c.getContext("2d").drawImage(g,0,0);m.needsUpdate=!0;try{_e.initTexture(m)}catch{}};g.src="data:image/png;base64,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"}
  /* where the arrow's shadow lands: on the wall it is flying along, thrown a little ahead by the light behind you */
  function zShade(at,an,on){if(!on)return;const v={x:0,y:0},z=gt.position.z-(oi()?6.5:5.8),w=zWallAt(zA,z,{}),U0=zPix.material.uniforms;Ti(z,at,an,v);U0.uS0.value.set(v.x+w.x*1.14+w.tx*2.7,v.y+w.y*1.14+w.ty*2.7,z);U0.uS1.value.set(w.tx,w.ty,0);U0.uSk.value=gt.scale.x*2.3}
  /* the reels. Thirty-two clips live on two video sheets, sixteen to a sheet. One sheet is fetched and decoded at a time, a different one each visit, and it only runs while you are in here */
  const zRe={p:0,v:[],s:[],q:0,was:!1,t:-1};
  {const U0=zCom.material.uniforms;U0.tS={value:null};U0.tV={value:null};U0.uHs={value:0};U0.uHv={value:0};U0.uVt={value:0};U0.uAr={value:[0,1]};
   setTimeout(()=>{for(const k of[0,1]){const g=new Image;g.onload=()=>{const w=document.createElement("canvas");w.width=g.naturalWidth;w.height=g.naturalHeight;w.getContext("2d").drawImage(g,0,0);const m=new $i(w);m.colorSpace="";m.anisotropy=8;zRe.s[k]=m;try{_e.initTexture(m)}catch{}};g.src="media/still"+k+".webp"}},1500)}
  function zReelGet(p){if(zRe.v[p]||zRe.q)return;const v=document.createElement("video");v.muted=v.loop=v.playsInline=!0;v.setAttribute("muted","");v.setAttribute("playsinline","");v.preload="auto";v.width=936;v.height=1664;const o={v,m:null};zRe.v[p]=o;v.onloadeddata=()=>{const m=new $i(v);m.colorSpace="";m.flipY=!1;m.generateMipmaps=!1;m.minFilter=m.magFilter=1006;o.m=m};v.onerror=()=>setTimeout(()=>zRe.v[p]=null,3000);v.src="media/reels"+p+".mp4";v.load()}
  function zReels(J,on){const U0=zCom.material.uniforms;if(!on&&zRe.was){const o=zRe.v[zRe.p];if(o)o.v.pause();U0.uHv.value=0;if(!zBq&&zRe.t>=0)zRe.p=(zRe.p+1)%2;zRe.t=-1}zRe.was=on;
    if(!zBq&&(zCur===1||zTg===1||on))zReelGet(zRe.p);if(!on)return;const S=zRe.s[zRe.p];U0.tS.value=S||null;U0.uHs.value=S?1:0;U0.uAr.value=[Math.cos(zA),Math.sin(zA)];
    const o=zRe.v[zRe.p];if(!o||!o.m||zBq)return;if(o.v.paused){const p=o.v.play();p&&p.catch(()=>{})}
    const t=o.v.currentTime,fr=Math.floor(t*16.667);if(o.v.readyState>1&&fr!==zRe.t){zRe.t=fr;o.m.needsUpdate=!0}U0.tV.value=o.m;U0.uVt.value=t/(o.v.duration||3.6);if(t>0)U0.uHv.value=Math.min(1,U0.uHv.value+J*3)}
  window.__reel=()=>{const o=zRe.v[zRe.p];return[zRe.p,zRe.s.filter(Boolean).length,o?o.v.readyState:-1,o?+o.v.currentTime.toFixed(2):-1,zCom.material.uniforms.uHv.value]};
  {zIce.material.uniforms.tL={value:zWords()};zIce.material.uniforms.uXo={value:0}}
  zIce.material.uniforms.uA1={value:new U};zIce.material.uniforms.uA2={value:new U};
  /* a few old jokes adrift in Reddit, built from pixels, each with its shadow on the wall behind it */
  const zPxl={"shades": "SSSSSSSSSSSSSSSS/.SSwSSSS.SSwSSSS/.SwSSSSS.SwSSSSS/.SSSSSSS.SSSSSSS/..SSSSS...SSSSS.", "key": "SSSSSSSSSSSS/SwwwwwwwwwwS/SwssssssssaS/SwssSSSSssaS/SwssSsssssaS/SwssSSSsssaS/SwssSsssssaS/SwssSsssssaS/SwssssssssaS/SaaaaaaaaaaS/SAAAAAAAAAAS/SSSSSSSSSSSS", "up": ".....SS...../....SrrS..../...SrrrrS.../..SrrrrrrS../.SrrrrrrrrS./SrrrrrrrrrrS/SSSSrrrrSSSS/...SrrrrS.../...SrrrrS.../...SrrrrS.../...SSSSSS..."},zVc={"S": "#17130F", "n": "#6D482F", "Y": "#FFD635", "y": "#FFF3A8", "o": "#FFA800", "w": "#FFFFFF", "s": "#D4D7D9", "a": "#9A9EA3", "A": "#5A5C60", "r": "#FF4500", "b": "#3690EA", "p": "#FF99AA"};
  const zGeo=(P,N,C,I)=>{const g=new Ye;g.setAttribute("position",new Pe(new Float32Array(P),3));g.setAttribute("aN",new Pe(new Float32Array(N),3));g.setAttribute("aC",new Pe(new Float32Array(C),3));g.setIndex(I);return g};
  function zVoxel(name){const R=zPxl[name].split("/"),h=R.length,w=Math.max(...R.map(q=>q.length)),at0=(x,y)=>{const c=(R[y]||"")[x];return c&&c!=="."?c:0},P=[],N=[],C=[],I=[],m=Math.max(w,h),dp=1.25,
    q=(ps,nn,c)=>{const o=P.length/3;ps.forEach(p=>{P.push((p[0]-w/2)/m,(h/2-p[1])/m,p[2]/m);N.push(...nn);C.push(...c)});I.push(o,o+1,o+2,o,o+2,o+3)};
    for(let y=0;y<h;y++)for(let x=0;x<w;x++){const c=at0(x,y);if(!c)continue;const k=zHex(zVc[c]);q([[x,y,dp],[x+1,y,dp],[x+1,y+1,dp],[x,y+1,dp]],[0,0,1],k);q([[x,y,-dp],[x,y+1,-dp],[x+1,y+1,-dp],[x+1,y,-dp]],[0,0,-1],k);
      at0(x+1,y)||q([[x+1,y,dp],[x+1,y,-dp],[x+1,y+1,-dp],[x+1,y+1,dp]],[1,0,0],k);at0(x-1,y)||q([[x,y,-dp],[x,y,dp],[x,y+1,dp],[x,y+1,-dp]],[-1,0,0],k);at0(x,y-1)||q([[x,y,-dp],[x+1,y,-dp],[x+1,y,dp],[x,y,dp]],[0,1,0],k);at0(x,y+1)||q([[x,y+1,dp],[x+1,y+1,dp],[x+1,y+1,-dp],[x,y+1,-dp]],[0,-1,0],k)}
    return zGeo(P,N,C,I)}
  const zFv=`attribute vec3 aN,aC;varying vec3 vN,vC,vQ;varying vec2 vU2;${Nh}void main(){vC=aC;vU2=position.xy;vN=normalize(mat3(modelMatrix)*aN);vec4 w=modelMatrix*vec4(position,1.0);vQ=w.xyz;gl_Position=lens(projectionMatrix*viewMatrix*w);}`,
   zFh=`${PF}uniform float pA,pB,dk,op;varying vec3 vN,vC,vQ;varying vec2 vU2;float S(float k){return step(dk-.5,k)*step(k,dk+.5);}
    float lamb(vec3 n){return .5+.36*max(dot(n,normalize(vec3(-.35,.75,.6))),0.0)+.22*max(dot(n,normalize(vec3(.6,-.1,.8))),0.0);}float spec(vec3 n,float p){vec3 v=normalize(cameraPosition-vQ),h=normalize(v+normalize(vec3(-.35,.75,.6)));return pow(max(dot(n,h),0.0),p);}`,
   zFm=(dk,body,U0)=>new en({transparent:!0,side:sn,uniforms:{...n,dk:{value:dk},op:{value:1},...U0},vertexShader:zFv,fragmentShader:zFh+body}),zFe="float a=mix(S(pA),S(pB),prt())*op;if(a<.01)discard;",
   zFs=()=>{const m=new tn(new xi(1,1),new en({transparent:!0,depthWrite:!1,side:sn,uniforms:{...n,dk:{value:0},op:{value:0}},vertexShader:`varying vec2 vU;${Nh}void main(){vU=uv;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(position,1.0));}`,fragmentShader:`${PF}uniform float pA,pB,dk,op;varying vec2 vU;float S(float k){return step(dk-.5,k)*step(k,dk+.5);}void main(){float a=mix(S(pA),S(pB),prt())*op,d=length(vU-.5)*2.0;gl_FragColor=vec4(0.0,0.0,0.0,a*pow(1.0-smoothstep(0.0,1.0,d),1.3));}`}));m.renderOrder=1;return m};
  const zAdr={7:{n:3,gap:20,sp:15,a:[2.5,.4,-2.75],s:[3.3,3.2,4.4]}},zFo={};
  function zFloatMake(d){const D=zAdr[d];return["up","key","shades"].map((nm,j)=>{const m=new tn(zVoxel(nm),zFm(7,"void main(){"+zFe+"vec3 n0=normalize(vN);gl_FragColor=vec4((vC+.05)*lamb(n0)*1.22+spec(n0,24.0)*.12,a);}",{})),f=zFs();f.material.uniforms.dk.value=d;m.renderOrder=3;m.frustumCulled=f.frustumCulled=!1;m.visible=f.visible=!1;t.add(f);t.add(m);return{m,f,j,b:-20-j*D.gap,a:D.a[j],s:D.s[j]*(oi()?.72:1)}})}
  setTimeout(()=>{for(const d in zAdr)setTimeout(()=>{zFo[d]=zFo[d]||zFloatMake(+d);try{for(const g of zFo[d])g.m.visible=!0;_e.compile(t,e);for(const g of zFo[d])g.m.visible=!1}catch{}},d*260)},3200);
  function zFloat(J,at,an){const v={x:0,y:0},w={};for(const d in zAdr){const D=zAdr[d],k=+d,on=zCur===k||zTg===k;if(!on&&!zFo[d])continue;if(on&&!zFo[d])zFo[d]=zFloatMake(k);
     for(const g of zFo[d]){if(!on||zBq){g.m.visible=g.f.visible=!1;g.b=-20-g.j*D.gap;continue}
      g.b+=J*D.sp;if(g.b>0)g.b-=D.n*D.gap;const z=zGz(g.b),near=ro((z+62)/14);Ti(z,at,an,v);zWallAt(g.a,z,w);g.m.visible=near>.01&&z<6;g.f.visible=g.m.visible&&z<2;if(!g.m.visible)continue;g.m.material.uniforms.op.value=near;
      const R0=.66+.05*Math.sin(at*.9+g.j*2);g.m.position.set(v.x+w.x*R0,v.y+w.y*R0+Math.sin(at*1.2+g.j*1.9)*.16,z);g.m.scale.setScalar(g.s);
      if(k===7)g.m.rotation.set(Math.sin(at*.8+g.j)*.25,Math.sin(at*.9+g.j*1.3)*.6,Math.sin(at*.6+g.j*2)*.2);
      /* its shadow, on the wall behind and a little further on */
      L.makeBasis(gX.set(w.tx,w.ty,0),gY.set(0,0,-1),gN.set(w.nx,w.ny,0));g.f.quaternion.setFromRotationMatrix(L);g.f.position.set(v.x+w.x*1.1,v.y+w.y*1.1,z-1.1);g.f.scale.set(g.s*1.75,g.s*1.9,1);g.f.material.uniforms.op.value=near*.62}}}
  /* a real 3D button: play on one face, pause on the other */
  const zBtn=(()=>{const P=[],N=[],C=[],tri=(a,b,c,k)=>{const u=b.map((v,q)=>v-a[q]),v=c.map((w,q)=>w-a[q]),m=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]],l=Math.hypot(...m)||1;for(const w of [a,b,c]){P.push(...w);N.push(m[0]/l,m[1]/l,m[2]/l);C.push(...k)}},
    prism=(o,z0,z1,k,bv=0)=>{const n=o.length,cx=o.reduce((a,p)=>a+p[0],0)/n,cy=o.reduce((a,p)=>a+p[1],0)/n,sc=p=>[cx+(p[0]-cx)*(1-bv),cy+(p[1]-cy)*(1-bv)];const zm=bv?(z1-z0)*.28:0,F=(z,b)=>o.map(p=>[...(b?sc(p):p),z]),A=F(z0,1),B=F(z0+zm,0),D=F(z1-zm,0),E0=F(z1,1);
      const band=(U,V)=>{for(let q=0;q<n;q++){const w=(q+1)%n;tri(U[q],U[w],V[w],k);tri(U[q],V[w],V[q],k)}};band(B,D);if(bv){band(A,B);band(D,E0)}for(let q=1;q<n-1;q++){tri(E0[0],E0[q],E0[q+1],k);tri(A[0],A[q+1],A[q],k)}},
    ring=(R,n)=>Array.from({length:n},(_0,q)=>[Math.cos(q/n*6.28318)*R,Math.sin(q/n*6.28318)*R]),W=[1,.985,.96];
    prism(ring(1.12,80),-.17,.17,W,.05);prism(ring(1,80),-.26,.26,[1,.1,.2],.08);prism([[-.3,-.5],[.56,0],[-.3,.5]],.2,.42,W,.06);prism([[-.42,-.46],[-.12,-.46],[-.12,.46],[-.42,.46]],-.42,-.2,W,.06);prism([[.12,-.46],[.42,-.46],[.42,.46],[.12,.46]],-.42,-.2,W,.06);
    const g=new Ye;g.setAttribute("position",new Pe(new Float32Array(P),3));g.setAttribute("aN",new Pe(new Float32Array(N),3));g.setAttribute("aC",new Pe(new Float32Array(C),3));
    const m=new tn(g,new en({transparent:!0,uniforms:{...n,op:{value:0}},vertexShader:`attribute vec3 aN,aC;varying vec3 vN,vC,vP;${Nh}
     void main(){vC=aC;vN=normalMatrix*aN;vec4 mv=modelViewMatrix*vec4(position,1.0);vP=mv.xyz;gl_Position=lens(projectionMatrix*mv);}`,fragmentShader:`${PF}uniform float op,pA,pB;varying vec3 vN,vC,vP;float S(float k){return step(.5,k)*step(k,1.5);}
     void main(){float sw=mix(S(pA),S(pB),prt())*op;if(sw<.01)discard;vec3 q=normalize(vN),l=normalize(vec3(-.4,.75,.6)),v=normalize(-vP);float d=.7+.42*max(dot(q,l),0.0),s=pow(max(dot(q,normalize(l+v)),0.0),42.0);vec3 c=vC*d+s*.55+pow(1.0-max(dot(q,v),0.0),3.0)*.22;gl_FragColor=vec4(c,sw);}`}));m.frustumCulled=!1;m.renderOrder=4;m.visible=!1;t.add(m);return{m,z:-34,n:0}})();
  function zBtnMove(J,at,an){const on=zCur===1||zTg===1;zBtn.m.visible=on;if(!on){zBtn.z=-34;zBtn.n=0;return}zBtn.z+=J*10;if(zBtn.z>5){zBtn.z=-58;zBtn.n++}const v={x:0,y:0},a=[2.35,.78,-2.4,-.8][zBtn.n%4];Ti(zBtn.z,at,an,v);zWallAt(a,zBtn.z,zW0);zBtn.m.position.set(zW0.x*.62+v.x,zW0.y*.62+v.y+Math.sin(at*1.1)*.18,zBtn.z);zBtn.m.rotation.set(Math.sin(at*.7)*.22,(()=>{const u=at/2.1,f=u%1,g=f<.62?0:(f-.62)/.38;return Math.PI*(Math.floor(u)%2+g*g*(3-2*g))+Math.sin(at*1.3)*.3-Math.sin(a>1.5||a<-1.5?-.35:.35)})(),Math.sin(at*.9)*.12);zBtn.m.scale.setScalar(1.15);zBtn.m.material.uniforms.op.value=ro((56+zBtn.z)/14)}
  const SN=9,SG=10.5,zSt=[0,1].map(q=>Array.from({length:SN},(_0,j)=>{const m=new tn(new xi(1,1,6,6),new en({transparent:!0,depthWrite:!1,side:sn,uniforms:{...n,sd:{value:q},tx:{value:null},op:{value:0},bo:{value:0}},vertexShader:`varying vec2 vU;${Nh}
     void main(){vU=uv;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(position,1.0));}`,fragmentShader:`${PF}uniform float sd,op,bo;uniform sampler2D tx;varying vec2 vU;void main(){float sw=prt();sw=sd>.5?sw:1.0-sw;if(sw<.01)discard;
      float st=floor(uT*7.0);vec2 w=bo*vec2(sin(vU.y*17.0+st*2.3),cos(vU.x*15.0+st*3.1));vec4 c=texture2D(tx,clamp(vU+w,0.0,1.0));gl_FragColor=vec4(c.rgb*(1.0+bo*18.0),sw*c.a*op);}`}));
     m.visible=!1;m.frustumCulled=!1;m.renderOrder=-1;t.add(m);return{m,j,b:0,k:0}}));
  const zST={},zStTex=k=>zST[k]=zST[k]||zStick(k);
  function zStPal(k,c){const q=c==="A"?0:1,L1=STK[k];for(const g of zSt[q]){const L0=L1&&L1[g.j]?L1:0;if(L0&&g.k!==k)g.b=-6-g.j*SG;if(q===0&&L0&&zSwap&&zSt[1][g.j].k===k)g.b=zSt[1][g.j].b;g.k=L0?k:0;g.m.visible=!!L0;if(L0){const u=g.m.material.uniforms;u.tx.value=zStTex(L0[g.j]);u.bo.value=k===3?.007:0}}}
  function zStickers(J,at,an){const v={x:0,y:0},w=oi()?.55:1;for(const q of [0,1])for(const g of zSt[q]){if(!g.k)continue;
     g.b+=J*(q===0&&zTg>=0&&zBz?Math.max(14,ye*.6):14+5*te);if(g.b>0)g.b-=SN*SG;const e0=q===1?1-zPo:0,z=zGz(g.b)-e0*e0*(zBz?60:30);
     /* kept above and below the gallery, so nothing sits on a thumbnail */
     const u=g.j%2?1:-1,x=[-3.4,4.2,-8.2,8.6,.8,-6,6.2,-9.6,10][g.j]*w,y=u*[6,5.6,4.8,5.2,6.8,6.2,5.9,3.8,4][g.j],c=(3.3+1.6*ve(g.j,31))*(oi()?.75:1),pop=1+.05*Math.sin(at*2.2+g.j*1.7);
     Ti(z,at,an,v);zWallAt(Math.atan2(y,x),z,zW0);g.m.position.set(zW0.x*.74+v.x,zW0.y*.74+v.y+Math.sin(at*.8+g.j)*.15,z);g.m.scale.set(c*pop*.72,c*pop*.72,1);g.m.renderOrder=2+(z+80)*.01;g.m.rotation.set(0,0,Math.sin(at*.5+g.j*2)*.22);
     g.m.material.uniforms.op.value=ro((e.position.z-z-.5)/1)*ro((46+z)/14)}}
  const zSol=[];for(let k=0;k<7;k++)for(const q of [0,1]){const f=new tn(SOL[1][0].f,sm[q].f),e0=new ys(SOL[1][0].e,sm[q].l);f.renderOrder=-3;e0.renderOrder=-2;f.visible=e0.visible=!1;f.frustumCulled=e0.frustumCulled=!1;t.add(f);t.add(e0);zSol.push({f,e:e0,k,q,b:-6-k*16,a:1.1+k*2.399963,sc:.65+.6*ve(k,21),on:0})}
  function zSolPal(k,c){const q=c==="A"?0:1,m=DIM[k],G=SOL[k];sm[q].u.cF.value=zHex(m.f2||m.f);sm[q].u.cS.value=zHex(m.s2||m.s);sm[q].u.cL.value=zHex(m.l);
    for(const o0 of zSol)if(o0.q===q){o0.on=!1;o0.fc=k<3;o0.sp=k===2;o0.tl=k===4?.35:0;o0.big=[0,3.9,4.4,4.6,3.6][k]||4;if(G){const g=G[o0.k===6?0:o0.k%3===2?1:0];o0.f.geometry=g.f;o0.e.geometry=g.e;o0.ln=g.lines}if(STK[k]&&o0.k<6&&o0.k%3)o0.on=!1;o0.f.visible=o0.on;o0.e.visible=o0.on&&o0.ln}}
  function zSolids(J,at,an){const sh=n.uSh.value,tw=n.uTw.value,v={x:0,y:0};for(const o0 of zSol){let z;
     if(o0.k<6){o0.b+=ye*J;if(o0.b>0)o0.b-=96;z=zWarp(o0.b)}else z=-44;
     if(!o0.on)continue;Ti(z,at,an,v);let x=v.x,y=v.y,c=o0.sc;
     if(o0.k<6){const zc=Math.abs(Math.cos(o0.a))/(sh[0]*1.25)+1e-4,zs=Math.abs(Math.sin(o0.a))/sh[1]+1e-4,R=3.15*Math.pow(Math.pow(zc,sh[2])+Math.pow(zs,sh[2]),-1/sh[2]),a0=o0.a+tw*Math.max(0,-z)*.03;x+=Math.cos(a0)*R;y+=Math.sin(a0)*R}else c=o0.big||8;
     for(const g of [o0.f,o0.e]){g.position.set(x,y,z);g.scale.setScalar(c);if(o0.k<6)g.rotation.set(at*(.3+.3*ve(o0.k,4))+o0.k,at*(.4+.3*ve(o0.k,6)),o0.k*2);else if(o0.fc)g.rotation.set(Math.PI/2+Math.sin(at*.5)*.22,o0.sp?at*.15:0,Math.sin(at*.37)*.22);else g.rotation.set(Math.sin(at*.4)*.15,at*.3,o0.tl||0)}}}
  
  const zWarp=z=>{const k=ro((z+9)/9);return z+60*Math.pow(k,6)},zMul=z=>1+40*Math.pow(ro((z+9)/9),5);
  let y=130,f=new Float32Array(y*4*3),p=new Float32Array(y*4*4),T=new Float32Array(y*4*2),C=[];for(let D=0;D<y;D++){let J=D%3!==0,at=ve(D,1)*Math.PI*2,q=-ve(D,2)*l,St=J?3+ve(D,3)*7:5+ve(D,4)*12,ct=J?-(.45+ve(D,5)*.4):1.5+ve(D,6)*.8;for(let Mt=0;Mt<4;Mt++){let It=D*4+Mt;p.set([at,q,St,ct],It*4),T.set([Mt>>1,Mt&1?1:-1],It*2),f.set([0,0,J?1:0],It*3)}let nt=D*4;C.push(nt,nt+1,nt+2,nt+2,nt+1,nt+3)}let A=new Ye;A.setAttribute("position",new Pe(f,3)),A.setAttribute("aS",new Pe(p,4)),A.setAttribute("aUV",new Pe(T,2)),A.setIndex(C);let w=new en({transparent:!0,depthWrite:!1,side:sn,uniforms:{...n,uOff:{value:0},uLen:{value:l},uOn:{value:0},uDark:{value:0},uStretch:{value:1}},vertexShader:`attribute vec4 aS;attribute vec2 aUV;uniform float uOff,uLen,uStretch;varying float vA;varying float vRed;${Nh}
   void main(){float a=aS.x;float len=aS.z*uStretch;float z0=mod(aS.y+uOff*aS.w,uLen)-uLen+4.0;float z=z0+aUV.x*len*(aS.w<0.0?1.0:-1.0);
    vec2 base=vec2(cos(a),sin(a))*${(o*.97).toFixed(2)};vec2 tg=vec2(-sin(a),cos(a));vec3 p=vec3(tube(base,z)+tg*aUV.y*.05,z);p.xy+=bend(z);
    vec4 mv=modelViewMatrix*vec4(p,1.0);float d=-mv.z;vRed=position.z;
    float head=aS.w<0.0?1.0-aUV.x:aUV.x;vA=pow(head,1.6)*clamp(d/3.0,0.0,1.0)*clamp(1.0-d/(uLen-8.0),0.0,1.0);gl_Position=lens(projectionMatrix*mv);}`,fragmentShader:`uniform float uOn;${PF}varying float vA;varying float vRed;void main(){float m=prt();
   gl_FragColor=vec4(mix(mix(uInkA,uInkB,m),mix(uHotA,uHotB,m),vRed),vA*uOn*mix(.7,.9,vRed));}`});t.add(new tn(A,w));let b=[],d=12,S=0,N=new Float32Array(d*6),R=new Ye;R.setAttribute("position",new Pe(N,3));let F=new ys(R,new Ji({color:13904414,transparent:!0,opacity:.75}));let G=[[-Math.PI/2,-1.2],[Math.PI*.2,-5.5],[Math.PI*.95,-9],[Math.PI*1.35,-14]];for(let D=0;D<d;D++){let J=mg(D),at=gg(D),q=new en({transparent:!0,depthWrite:!1,side:sn,uniforms:{...n,tA:{value:J},tB:{value:J},op:{value:1}},vertexShader:`varying vec2 vU;${Nh}
   void main(){vU=uv;gl_Position=lens(projectionMatrix*modelViewMatrix*vec4(position,1.0));}`,fragmentShader:`${PF}uniform sampler2D tA,tB;uniform float op,uHA,uHB;varying vec2 vU;void main(){vec4 c=mix(texture2D(tA,vU),texture2D(tB,vU),prt());gl_FragColor=vec4(c.rgb,c.a*op*mix(uHA,uHB,prt()));}`}),St=new tn(new xi(2.7,1.58,8,6),q);J.colorSpace=at.colorSpace="";t.add(St);let ct=.35+D*2.399963,nt=-5-D*8;b.push({m:St,L:J,D:at,i:D,b:nt,z:zWarp(nt),a0:ct-nt*S,v:2.6+ve(D,9)*1.6})}let L=new ce,k=new U,X=new U,tt=new U,V={x:0,y:0},et={x:0,y:0},Y={x:0,y:0};function it(D,J,at){let q=D.a0,St=o*.93,zz=n.uSh.value,zc=Math.abs(Math.cos(q))/zz[0]+1e-4,zs=Math.abs(Math.sin(q))/zz[1]+1e-4;St*=Math.pow(Math.pow(zc,zz[2])+Math.pow(zs,zz[2]),-1/zz[2]);q+=n.uTw.value*Math.max(0,-D.z)*.03;St*=1-.2*zFc();Ti(D.z,J,at,V),D.m.position.set(Math.cos(q)*St+V.x,Math.sin(q)*St+V.y,D.z),k.set(-Math.sin(q)*St*S,Math.cos(q)*St*S,-1).normalize().negate(),tt.set(-Math.cos(q),-Math.sin(q),0),X.crossVectors(tt,k),L.makeBasis(k,X,tt),D.m.quaternion.setFromRotationMatrix(L);if(zFc()>0){Qt.setFromEuler(zEu.set(Math.sin(q)*.28,-Math.cos(q)*.34,0));D.m.quaternion.slerp(Qt,zFc())}let z1=D.z+1.5*zTr,z2=D.z+4*zTr,ct=D.i*6,nt=D.a0+z1*S,Mt=D.a0+z2*S;Ti(z1,J,at,V),Ti(z2,J,at,et),N[ct]=Math.cos(nt)*St+V.x,N[ct+1]=Math.sin(nt)*St+V.y,N[ct+2]=z1,N[ct+3]=Math.cos(Mt)*St+et.x,N[ct+4]=Math.sin(Mt)*St+et.y,N[ct+5]=z2}
/* arrow geometry: the ten squares fused into one solid; an edge is inked only where the surface turns a corner */
let aqV=[],aqF=[];{
  const has=new Set(Ol.map(([a,b])=>a+","+b)),ids={},em={};
  const vid=p=>{const k=p.join();if(ids[k]==null){ids[k]=aqV.length;aqV.push(p)}return ids[k]};
  const N=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];
  const add=(n,ps)=>{const f={n:N[n],t:n,v:ps.map(vid),k:[],c:[0,1,2].map(i=>(ps[0][i]+ps[2][i])/2)};
    f.v.forEach((a,i)=>{const b=f.v[(i+1)%4],k=Math.min(a,b)+"_"+Math.max(a,b);f.k.push(k);(em[k]=em[k]||[]).push(f)});aqF.push(f)};
  for(const [a,b] of Ol){const l=a-2.5,q=a-1.5,t=3-b,u=2-b,z=.5;
    add(4,[[l,u,z],[q,u,z],[q,t,z],[l,t,z]]);add(5,[[l,u,-z],[q,u,-z],[q,t,-z],[l,t,-z]]);
    has.has((a+1)+","+b)||add(0,[[q,u,z],[q,u,-z],[q,t,-z],[q,t,z]]);
    has.has((a-1)+","+b)||add(1,[[l,u,z],[l,u,-z],[l,t,-z],[l,t,z]]);
    has.has(a+","+(b-1))||add(2,[[l,t,z],[q,t,z],[q,t,-z],[l,t,-z]]);
    has.has(a+","+(b+1))||add(3,[[l,u,z],[q,u,z],[q,u,-z],[l,u,-z]]);}
  for(const f of aqF){f.e=f.k.map(k=>em[k].filter(g=>g.t===f.t).length<2);f.r=f.v.map((a,i)=>(3-Math.max(aqV[a][1],aqV[f.v[(i+1)%4]][1]))/6)}
}
/* landing state: ink flood, card flow, and the arrow in your hand */
let zQs=0,zPg=0,zGl=0,zPr=0,zTs=1,zReal=0,zFlr=0,zFlt=0,zMv=0,zBn=0,zAm=0,zJm=.016,zRl=0,zRr=2,zFade=0,zSx2=0,zSy2=0,zSlow=.016,zChk=performance.now()+1500,zBz=0,zSwap=0,zOff=0,zLt=0,zCe=0,zPo=0,zWh=-1e9,zIn=1,zCur=5,zTg=-1,zTp=0,zDur=1.3,zHome=0,zHold=0,zNext=2,zSz=[1,1],zCx=0,zCy=0,zTx=null,zSv=0,zAuto=0,zS=0,zF=0,zA=Math.PI/2,zW=0,zT=Math.PI/2,zLa=0,zAr=0,zFl=0,zFd=0,zTr=1,zGb=0,zMx=0,zMy=0,zPx=0,zPy=0,zGx=0,zGy=0,zOx=0,zOy=0,zVx=0,zVy=0,zSx=-1e4,zSy=0,zSr=0,zPu=1,zC=new U;
const zHit=D=>Ot==="idle"&&ne<.02&&Math.hypot(D.clientX-zSx,D.clientY-zSy)<Math.max(40,zSr*1.05)&&!D.target.closest?.("a,button");
const zFc=()=>0,zEu=new t.rotation.constructor;const zOnF=()=>Ee||performance.now()-zWh<700;const zDrop=()=>{zGb=0;Ee=!1;Wn.classList.remove("pulling")};
let gt=new Bn;t.add(gt);let zt=new U,Q=new U,mt=innerWidth,vt=innerHeight;function wt(){mt=innerWidth,vt=innerHeight,_e.setSize(mt,vt,!1),Ai.width=Math.round(mt*i),Ai.height=Math.round(vt*i);let D=Je(".bar")?.offsetHeight||58;so.style.top=D+"px",so.style.height=`calc(100svh - ${D}px)`}wt(),addEventListener("resize",wt);let H={x:0,y:0,w:1,h:1},Lt=(D,J,at)=>D+(J-D)*at,ie=Vs?0:1,Pt=performance.now(),Ot=Vs?"idle":"intro",se=0,Vt=0,ye=1,te=0,Ee=!1,re=scrollY,ke=0,ee=-1,ne=0,Ie=()=>{Ot==="intro"&&Ve()};function Ve(){Ot==="intro"&&(Ot="land",se=performance.now(),Wn.classList.remove("introing","paper"),Wn.classList.add("night"))}Je("#skip").addEventListener("click",Ie),addEventListener("keydown",D=>{Ot==="intro"&&(D.key==="Escape"||D.key===" "||D.key==="Enter")&&(D.preventDefault(),Ie())}),addEventListener("touchstart",D=>{D.target.closest("#skip")||Ie()},{passive:!0}),Je("#replay").addEventListener("click",()=>{Ot==="idle"&&ne<=0&&(Ot="intro",Pt=performance.now(),ie=1,zFl=zLa=zCe=zAr=zS=zSv=0,zIn=1,zHome=0,zSet(5),zDrop(),Wn.classList.add("introing"))});let P=D=>D.clientX>=H.x&&D.clientX<=H.x+H.w&&D.clientY>=H.y&&D.clientY<=H.y+H.h;addEventListener("pointerdown",D=>{if(Ot!=="idle"||D.button>0||!P(D)||D.target.closest("a,button"))return;zPx=D.clientX;zPy=D.clientY;zGb=zHit(D)?1:0;Ee=!0;try{Wn.setPointerCapture(D.pointerId)}catch{}Wn.classList.add("pulling")}),addEventListener("pointerup",()=>{Ee=!1;zDrop()}),addEventListener("pointercancel",()=>{Ee=!1;zDrop()}),addEventListener("blur",()=>{Ee=!1;zDrop()}),addEventListener("touchstart",D=>{zGb&&D.cancelable&&D.preventDefault()},{passive:!1}),addEventListener("touchmove",D=>{Ee&&(zGb||te>.3)&&D.cancelable&&D.preventDefault()},{passive:!1}),addEventListener("pointermove",D=>{zMv=1;zPx=D.clientX;zPy=D.clientY;if(D.pointerType==="mouse"||zGb){zMx=zPx/mt*2-1;zMy=zPy/vt*2-1}Wn.classList.toggle("near",!Ee&&D.pointerType==="mouse"&&zHit(D))}),!Vs&&scrollY<10&&!location.hash?Wn.classList.add("introing"):(Ot="idle",ie=0,zFl=zFd=1,zIn=0,Wn.classList.remove("introing")),window.__t5=()=>({v:te,ang:zA,dim:zCur,to:zTg,tp:zTp,phase:Ot,P:ne,dark:ee});let De=new Qe,Qt=new Qe,oe=new U(0,0,1),dt=new U(0,-1,0),he=new U,Rt=new U,Ut=new U,M=new U,x=new U,O=new U,st=new U,j=new U,lt=new U,ht=performance.now(),$=!0,K=0;document.addEventListener("visibilitychange",()=>{$=!document.hidden,ht=performance.now()});function ut(D,J,at,q,St){if(at<=.01)return;let ct=oi()?50:80,nt=Math.hypot(H.w,H.h)*.8*i;Ht.fillStyle=St;let Mt=Math.floor(q*12);for(let It=0;It<ct;It++){if(ve(It,Mt)>.3+at*.65)continue;let kt=It/ct*Math.PI*2+ve(It,Mt+3)*.07,we=nt*(.42+.3*ve(It+5,Mt)-.2*at),Se=.002+.007*ve(It,Mt+7);Ht.beginPath(),Ht.moveTo(D+Math.cos(kt-Se)*nt,J+Math.sin(kt-Se)*nt),Ht.lineTo(D+Math.cos(kt)*we,J+Math.sin(kt)*we),Ht.lineTo(D+Math.cos(kt+Se)*nt,J+Math.sin(kt+Se)*nt),Ht.fill()}}function zRush(D,J,f,q){if(f<=0)return;const R=Math.hypot(H.w,H.h)*1.1*i,n=oi()?90:140,fr=Math.floor(q*24),g=f*f;Ht.fillStyle="#0B0B0C";
  for(let a=0;a<n;a++){const an=(a+ve(a,3)*.9)/n*Math.PI*2,r0=R*Math.pow(1-f,1.3)*(.35+.65*ve(a,fr)),w=.004+.075*g*(.45+.55*ve(a,fr+9)),c=Math.cos,s=Math.sin;
    Ht.beginPath();Ht.moveTo(D+c(an-w)*R,J+s(an-w)*R);Ht.lineTo(D+c(an)*r0,J+s(an)*r0);Ht.lineTo(D+c(an+w)*R,J+s(an+w)*R);Ht.fill()}
  const v=Ht.createRadialGradient(D,J,R*.75*(1-f),D,J,R*(1.02-.9*f));v.addColorStop(0,"rgba(11,11,12,0)");v.addColorStop(1,`rgba(11,11,12,${Math.min(1,g*1.3)})`);Ht.fillStyle=v;Ht.fillRect(H.x*i,H.y*i,H.w*i,H.h*i);
  if(f>.9){Ht.fillStyle=`rgba(11,11,12,${(f-.9)*10})`;Ht.fillRect(H.x*i,H.y*i,H.w*i,H.h*i)}}
function bt(D,J,at,q){if(at<=0)return;let St=Math.hypot(H.w,H.h)*1.05*i,ct=at*at*(3-2*at),nt=St*ct;Ht.fillStyle="#0B0B0C",Ht.beginPath();let Mt=140;for(let It=0;It<=Mt;It++){let kt=It/Mt*Math.PI*2,Se=ve(It%Mt,7)>.8?(.2+.35*ve(It%Mt,9))*(1-ct*.7):0,Re=nt*(1+.08*Math.sin(kt*5+q*2)+.05*Math.sin(kt*13-q)+Se);It?Ht.lineTo(D+Math.cos(kt)*Re,J+Math.sin(kt)*Re):Ht.moveTo(D+Math.cos(kt)*Re,J+Math.sin(kt)*Re)}Ht.closePath(),Ht.fill();for(let It=0;It<26;It++){let kt=ve(It,11)*6.283,we=nt*(1.08+.5*ve(It,12))*(.6+.4*ct),Se=(2+7*ve(It,13))*i*(1-ct*.5);Ht.beginPath(),Ht.arc(D+Math.cos(kt)*we,J+Math.sin(kt)*we,Se,0,6.283),Ht.fill()}}const zMixC=(a,b,t)=>{const x=zHex(a),y=zHex(b);return`rgb(${x.map((v,k)=>Math.round(255*(v+(y[k]-v)*t))).join()})`},
   zPalAt=(P,t)=>{const x=ro(t)*(P.length-1),k=Math.min(P.length-2,Math.floor(x));return zMixC(P[k],P[k+1],x-k)};
  /* how a face is painted: glossy plastic, sunset halftone, neon tube, gingham paper */
  /* Pinterest: a mood board. Every block is one sheet of coloured paper, with its own shades for the sides: top, back, side, underside */
  const zSwt={"2,0":["#FF9FB2","#F47F97","#DE657E","#9C3F53"],"2,1":["#FFC02E","#EDA812","#D18F06","#8F6000"],"2,2":["#2FA36B","#228956","#197347","#0D4A2C"],"2,3":["#FFF1D6","#EEDCB8","#D8C49C","#9C8862"],"2,4":["#FF6B3D","#EA5528","#CC4218","#86270A"],"2,5":["#E60023","#C4001E","#A00018","#6B0010"],"0,3":["#4FB3E8","#369CD2","#2585B9","#14567A"],"4,3":["#FF9FB2","#F47F97","#DE657E","#9C3F53"],"1,4":["#FFC02E","#EDA812","#D18F06","#8F6000"],"3,4":["#1F7F86","#156A70","#0E575C","#06363A"]};
  function zFill(st,f,face,side){const yy=(3-f.c[1])/6,front=f.t>3;
    if(st===1)return front?zPalAt(["#FF6A78","#F5203B","#C90D2A"],yy):f.t===2?"#FFA3AC":f.t===3?"#7E0719":"#A30C22";
    if(st===2)return front?"#FFFDF8":f.t===2?"#EFE9DF":f.t===3?"#A79F94":"#CFC7BB";
    if(st===3)return front?"#0A0714":"#120B26";if(st===1.5)return "#6d5a45";
    if(st===5){const c=zSwt[Math.round(f.c[0]-f.n[0]*.5+2)+","+Math.round(2.5-f.c[1]+f.n[1]*.5)]||zSwt["2,5"];return c[front?0:f.t===2?1:f.t===3?3:2]}
    if(st===4){const ca=Math.round(f.c[0]+2),cb=Math.round(2.5-f.c[1]),h=ca===0||ca===4||cb===5,b0=cb===0;return front?h?"#FFF200":b0?"#6C5BFF":"#FF3D96":f.t===2?h?"#FFFBA0":b0?"#B0A6FF":"#FF9CCB":h?"#C9A800":b0?"#3A2BC0":"#A3155C"}
    return front?face:st>5&&f.t===2?DIM[st].tp:side}
  const zNeon=["#FF2FD0","#B04CFF","#25B7FF","#27F07A"];
  const zHeart=(x,y,z,rot,c)=>{Ht.save();Ht.translate(x,y);Ht.rotate(rot);Ht.fillStyle=c;Ht.beginPath();Ht.moveTo(0,z*.9);Ht.bezierCurveTo(-z*1.5,-z*.1,-z*.8,-z*1.15,0,-z*.35);Ht.bezierCurveTo(z*.8,-z*1.15,z*1.5,-z*.1,0,z*.9);Ht.fill();Ht.restore()};
  /* what each one leaves behind: likes popping off, or petals and paper scraps */
  function zTrail(st,D){const tm=K/8,p=zt.set(0,2.9,0).applyMatrix4(gt.matrixWorld).project(e);if(p.z>1)return;const x0=(H.x+(p.x+1)/2*H.w)*i,y0=(H.y+(1-p.y)/2*H.h)*i,qx=x0-zCx,qy=y0-zCy,ql=Math.max(1,Math.hypot(qx,qy)),ux=qx/ql,uy=qy/ql,U=zSr*i,N=st===2?8:9;
    for(let k=0;k<N;k++){const ph=(tm*(st===2?.85:.6)+k/N)%1,h=ve(k,st),sw=Math.sin(tm*(st===2?5:2.6)+k*2.1)*U*(st===2?.12:.26)*ph,ds=U*(.15+1.9*ph),x=x0+ux*ds-uy*(sw+(h-.5)*U*.5*ph),y=y0+uy*ds+ux*(sw+(h-.5)*U*.5*ph),z=U*(.09+.07*h)*Math.sin(Math.PI*Math.min(1,ph*1.15+.08));if(z<=0)continue;Ht.globalAlpha=D*(1-ph*ph);
      if(st===2)zHeart(x,y,z*1.15,Math.sin(tm*4+k)*.35,["#FF2E63","#FFFFFF","#FFC45C"][k%3]);
      else if(st===5){if(k%3===0)zHeart(x,y,z*1.1,tm*1.5+k,"#E8385C");
      else{Ht.save();Ht.translate(x,y);Ht.rotate(tm*2.2+k);Ht.scale(1,.35+.65*Math.abs(Math.sin(tm*3+k)));Ht.fillStyle=k%3===1?"#FFB3C1":"#7CBD89";Ht.beginPath();Ht.ellipse(0,0,z*1.35,z*.7,0,0,6.3);Ht.fill();Ht.restore()}}
      else{Ht.globalAlpha=D*(ph>.85?(1-ph)/.15:1);Ht.strokeStyle="#0B0716";Ht.lineWidth=z*.3;Ht.fillStyle=["#FFF200","#FF3D96","#8A80FF"][k%3];Ht.beginPath();if(k%3===1)Ht.arc(x,y,z*.8,0,6.3);else for(let q=0;q<10;q++){const b0=q*Math.PI/5+tm*2+k,R=q%2?z*.62:z*1.4;q?Ht.lineTo(x+Math.sin(b0)*R,y-Math.cos(b0)*R):Ht.moveTo(x+Math.sin(b0)*R,y-Math.cos(b0)*R)}Ht.closePath();Ht.stroke();Ht.fill()}}
    Ht.globalAlpha=1}
  /* faces, drawn in perspective on the blocks: eyes on the crossbar, mouth in the middle, extras on the tail and hands */
  function zFace(st,ca,cb,Q,sz,al){const tm=K/8,poly=(cu,cv,ru,rv,c,a0=0,a1=6.2832)=>{Ht.fillStyle=c;Ht.beginPath();for(let k=0;k<=20;k++){const a=a0+(a1-a0)*k/20,z=Q(cu+Math.cos(a)*ru,cv+Math.sin(a)*rv);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])}Ht.fill()},
     arc=(cu,cv,ru,rv,a0,a1,c,w,dash)=>{Ht.strokeStyle=c;Ht.lineWidth=sz*w;if(dash)Ht.setLineDash([sz*.1,sz*.12]);Ht.beginPath();for(let k=0;k<=14;k++){const a=a0+(a1-a0)*k/14,z=Q(cu+Math.cos(a)*ru,cv+Math.sin(a)*rv);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])}Ht.stroke();Ht.setLineDash([])};
    Ht.globalAlpha=al;const left=ca===1,eye=cb===4&&(ca===1||ca===3),look=Math.max(-1,Math.min(1,zW*.45))*.09,bl=(tm+(left?0:.03))%3.4<.13;
    if(st===2){
      if(eye){poly(.5,.47,.43,.45,"#fff");const sp=(left?1:-1)*tm*5.5;Ht.strokeStyle="#3B1690";Ht.lineWidth=sz*.075;Ht.beginPath();for(let k=0;k<=34;k++){const q=k/34,a=q*13+sp,z=Q(.5+Math.cos(a)*.37*q,.47+Math.sin(a)*.39*q);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])}Ht.stroke();
          const lid=bl?.98:.36+.1*Math.sin(tm*1.3);Ht.fillStyle="#8E2A9E";Ht.beginPath();[[0,1],[1,1],[1,1-lid*.9],[.5,1-lid],[0,1-lid*.9]].forEach(([u,v],k)=>{const z=Q(u,v);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])});Ht.fill();arc(.5,.17,.34,.13,Math.PI*1.1,Math.PI*1.9,"#7A1F8C",.07);return 1}
      if(ca===2&&cb===4){const op=.3+.05*Math.sin(tm*1.6);poly(.5,.42,.2,op,"#2A1038");poly(.5,.28,.12,op*.4,"#FF6B8E");return 1}
      if((ca===0||ca===4)&&cb===3){{const fk=.75+.25*Math.sin(tm*13+ca)*Math.sin(tm*7);Ht.fillStyle="#0E0D13";Ht.beginPath();[[.2,.04],[.8,.04],[.8,.96],[.2,.96]].forEach(([u,v],k)=>{const z=Q(u,v);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])});Ht.fill();Ht.globalAlpha=al*fk;Ht.fillStyle="#BFE3FF";Ht.beginPath();[[.27,.12],[.73,.12],[.73,.88],[.27,.88]].forEach(([u,v],k)=>{const z=Q(u,v);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])});Ht.fill();Ht.globalAlpha=al;const c=Q(.5,.18+((tm*.9+ca*.3)%1)*.6);zHeart(c[0],c[1],sz*.13,0,"#FF2E63")}return 1}
      return 0}
    if(st===5){if(eye){if(bl)arc(.5,.52,.25,.12,Math.PI,Math.PI*2,"#7A1C2C",.09);
      else{poly(.5,.5,.35,.35,"#7A1C2C");poly(.5,.5,.29,.29,"#E8385C");arc(.5,.5,.21,.21,0,6.2832,"#FFC2CF",.04);for(const [u,v] of [[-.075,-.075],[.075,.075],[-.075,.075],[.075,-.075]])poly(.5+u+look*.5,.5+v,.035,.035,"#5A0F1E")}
      arc(left?.2:.8,.93,.12,.06,Math.PI*1.05,Math.PI*1.9,"#7A1C2C",.05);return 1}
    if(ca===2&&cb===4){arc(.5,.66,.3,.32,Math.PI*1.12,Math.PI*1.88,"#7A1C2C",.085,1);poly(.13,.62,.1,.085,"#FF8FA3");poly(.87,.62,.1,.085,"#FF8FA3");return 1}
    if((ca===0||ca===4)&&cb===3){const c=Q(.5,.5);zHeart(c[0],c[1],sz*.3,0,"#E8385C");Ht.setLineDash([sz*.07,sz*.07]);Ht.strokeStyle="#fff";Ht.lineWidth=sz*.035;Ht.beginPath();Ht.arc(c[0],c[1],sz*.4,0,6.3);Ht.stroke();Ht.setLineDash([]);return 1}
    return 0}
    const N="#0B0716",pg0=(P,c)=>{Ht.fillStyle=c;Ht.beginPath();P.forEach(([u,v],k)=>{const z=Q(u,v);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])});Ht.fill()},m0=(P)=>left?P:P.map(([u,v])=>[1-u,v]);
    /* mask with tails, eyes that narrow and look where it steers */
    if(eye){pg0([[0,0],[1,0],[1,1],[0,1]],N);const q=bl?.04:1,sq=Math.sin(tm*.9)>.75?.55:1,lk=look*.9;pg0(m0([[.08,.5+.42*q],[.92,.5+.14*q],[.86,.5-.27*q*sq],[.34,.5-.34*q*sq]]).map(([u,v])=>[u+lk,v]),"#fff");return 1}
    if(ca===2&&cb===4){pg0([[0,1],[.5,.8],[1,1],[1,0],[.5,.22],[0,0]],N);return 1}
    /* a cocky grin on the chin */
    if(ca===2&&cb===5){const g=.06*Math.sin(tm*2.2);pg0([[.1,.68],[.94,.8+g],[.84,.42],[.55,.22],[.26,.36]],N);pg0([[.2,.63],[.84,.72+g],[.79,.54],[.24,.47]],"#fff");return 1}
    /* chest badge */
    if(ca===2&&cb===2){const c=Q(.5,.5);poly(.5,.5,.42,.42,N);poly(.5,.5,.35,.35,"#FFE800");Ht.fillStyle="#FF1F3D";Ht.beginPath();for(let k=0;k<10;k++){const a=k*Math.PI/5,R=k%2?.12:.29,z=Q(.5+Math.sin(a)*R,.5+Math.cos(a)*R);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])}Ht.fill();return 1}
    /* gloves: a bolt on the back of each */
    if((ca===0||ca===4)&&cb===3){pg0([[.62,.92],[.22,.44],[.46,.46],[.36,.08],[.78,.6],[.53,.57]],N);return 1}
    return 0}
  /* a ribbon bow for one, a little crown of sparkles for the other, tied on the tail block */
  /* what the last three carry. One small thing each, trailing softly: notes for a dreamer, karma, chat */
  function zKit(st,D,pt){const tm=K/8,U=zSr*i,pj=(x,y,z)=>{zt.set(x,y,z).applyMatrix4(gt.matrixWorld).project(e);return[(H.x+(zt.x+1)/2*H.w)*i,(H.y+(1-zt.y)/2*H.h)*i,zt.z]},T0=pj(0,2.9,0);if(T0[2]>1)return;const qx=T0[0]-zCx,qy=T0[1]-zCy,ql=Math.max(1,Math.hypot(qx,qy)),ux=qx/ql,uy=qy/ql;Ht.save();
    for(let k=0;k<4;k++){const ph=(tm*(st===8?.8:.55)+k/4)%1,ds=U*(.12+1.5*ph),sw=Math.sin(tm*2+k*2.3)*U*.16*ph+(k-1.5)*U*.13*ph,x=T0[0]+ux*ds-uy*sw,y=T0[1]+uy*ds+ux*sw,z=U*.19*Math.sin(Math.PI*Math.min(1,ph*1.1+.1));if(z<=1)continue;Ht.globalAlpha=D*(1-ph*ph);
      if(st===6){if(k%2)zHeart(x,y,z,.2*Math.sin(tm*2+k),"#FF62CE");else{Ht.fillStyle="#fff";Ht.beginPath();for(let q=0;q<8;q++){const a=q*Math.PI/4+tm*.4,R=q%2?z*.36:z*1.15;q?Ht.lineTo(x+Math.sin(a)*R,y-Math.cos(a)*R):Ht.moveTo(x+Math.sin(a)*R,y-Math.cos(a)*R)}Ht.fill()}}
      else if(st===13){Ht.fillStyle=k%2?"#25F4EE":"#FE2C55";Ht.beginPath();Ht.ellipse(x-z*.3,y+z*.7,z*.5,z*.38,-.3,0,7);Ht.fill();Ht.fillRect(x+z*.02,y-z*.9,z*.2,z*1.6);Ht.fillRect(x+z*.02,y-z*.9,z*.8,z*.32)}
      else if(st===14){Ht.fillStyle="#fff";for(let u=0;u<5;u++){const h=z*(.4+1.3*Math.abs(Math.sin(tm*9+u*1.7+k)));Ht.fillRect(x+(u-2.5)*z*.42,y-h/2,z*.24,h)}}
      else if(st===16){Ht.fillStyle="#fff";Ht.beginPath();Ht.moveTo(x-z*.6,y-z*.8);Ht.lineTo(x+z*.9,y);Ht.lineTo(x-z*.6,y+z*.8);Ht.fill()}
      else if(st===7){Ht.fillStyle="#fff";Ht.strokeStyle="#3A0F00";Ht.lineWidth=z*.42;Ht.lineJoin="round";Ht.textAlign="center";Ht.textBaseline="middle";Ht.font="italic 900 "+z*2.3+"px Archivo,sans-serif";Ht.strokeText("+1",x,y);Ht.fillText("+1",x,y)}
      else{const w=z*(2.1+1.5*ve(k,Math.floor(tm*.8+k/4)));Ht.fillStyle="#18181B";Ht.beginPath();Ht.roundRect(x-w/2-z*.5,y-z*.6,w+z,z*1.2,z*.45);Ht.fill();Ht.fillStyle=["#00F593","#BF94FF","#FF7AB8","#6FC7FF"][k];Ht.beginPath();Ht.arc(x-w/2,y,z*.26,0,7);Ht.fill();Ht.fillStyle="#EFEFF1";Ht.beginPath();Ht.roundRect(x-w/2+z*.5,y-z*.14,w-z*.5,z*.28,z*.14);Ht.fill()}}
    Ht.globalAlpha=D;Ht.lineCap=Ht.lineJoin="round";
    if(st===6){/* a sliver of moon keeps it company */const a=tm*.7,x=T0[0]+Math.cos(a)*U*.34,y=T0[1]+Math.sin(a)*U*.2-U*.1,z=U*.13;Ht.fillStyle="#FFE9A8";Ht.strokeStyle="#001935";Ht.lineWidth=z*.3;Ht.beginPath();Ht.arc(x,y,z,.6,5.1);Ht.arc(x+z*.55,y-z*.18,z*.78,4.75,.95,!0);Ht.closePath();Ht.stroke();Ht.fill()}
    else if(st===8){/* headband over the back, boom mic to the mouth */const L=[];for(let k=0;k<=14;k++){const a=Math.PI*k/14,p=pj(-Math.cos(a)*2,-.35+Math.sin(a)*1.75,-.1);if(p[2]>1){Ht.restore();return}L.push(p)}for(const [c,w] of [["#fff",.15],["#0E0E10",.1],["#9146FF",.035]]){Ht.strokeStyle=c;Ht.lineWidth=U*w;Ht.beginPath();L.forEach((p,k)=>k?Ht.lineTo(p[0],p[1]):Ht.moveTo(p[0],p[1]));Ht.stroke()}}
    Ht.restore()}
  /* a ribbon of wet paint pulled out behind the tail */
  function zFlow(D,[c1,c2]){const tm=K/8,p=zt.set(0,2.7,0).applyMatrix4(gt.matrixWorld).project(e);if(p.z>1)return;const x0=(H.x+(p.x+1)/2*H.w)*i,y0=(H.y+(1-p.y)/2*H.h)*i,qx=x0-zCx,qy=y0-zCy,ql=Math.max(1,Math.hypot(qx,qy)),ux=qx/ql,uy=qy/ql,U=zSr*i,N=26;
    const at0=(s,o)=>{const m=U*.42*Math.pow(s,.7),v=Math.sin(s*7-tm*9)*m+Math.sin(s*13-tm*14)*m*.3-zW*U*.12*s*s,d=U*3.6*s;return[x0+ux*d-uy*(v+o),y0+uy*d+ux*(v+o)]},
     rib=(o,w,a,b,c)=>{Ht.fillStyle=c;Ht.beginPath();for(let k=0;k<=N;k++){const s=a+(b-a)*k/N,z=at0(s,U*(o*s+w*Math.sin(Math.PI*Math.min(1,k/N*1.02))*(.7+.3*Math.sin(s*17-tm*16))));k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])}for(let k=N;k>=0;k--){const s=a+(b-a)*k/N,z=at0(s,U*(o*s-w*Math.sin(Math.PI*Math.min(1,k/N*1.02))*(.7+.3*Math.sin(s*11-tm*12+2))));Ht.lineTo(z[0],z[1])}Ht.fill()};
    Ht.save();Ht.globalAlpha=D;rib(.05,.3,0,1,c1);rib(-.42,.13,.12,.86,c1);rib(.5,.1,.2,1,c2);rib(.16,.085,.06,.92,c2);rib(-.12,.035,.1,.7,c2);
    for(let k=0;k<9;k++){const ph=(tm*1.1+k/9)%1,z=at0(ph,U*(ve(k,7)-.5)*1.9*ph);Ht.fillStyle=k%3?c1:c2;Ht.beginPath();Ht.ellipse(z[0],z[1],U*.09*(1-ph*.5),U*.045,Math.atan2(uy,ux),0,6.3);Ht.fill()}Ht.restore()}
  function zCape(D){const tm=K/8,pj=(x,y,z)=>{zt.set(x,y,z).applyMatrix4(gt.matrixWorld).project(e);return[(H.x+(zt.x+1)/2*H.w)*i,(H.y+(1-zt.y)/2*H.h)*i,zt.z]},R=12,C0=8,g=[];
    for(let r0=0;r0<=R;r0++){const v=r0/R,row=[];for(let c=0;c<=C0;c++){const u=c/C0*2-1,fl=v*v;row.push(pj(u*(1.0+1.15*Math.pow(v,.8))+fl*.34*Math.sin(tm*7-v*5)-zW*.16*fl,-1.1+4.9*v+(r0===R?(c%2?.0:.42):0)+fl*.12*Math.sin(tm*9+u*5),-.62-.5*fl+fl*.28*Math.sin(tm*8.5-v*6+u*4)))}g.push(row)}
    if(g.some(q=>q.some(p=>p[2]>1)))return;const ol=[...g.map(q=>q[0]),...g[R].slice(1),...g.map(q=>q[C0]).reverse().slice(1)],path=()=>{Ht.beginPath();ol.forEach((p,k)=>k?Ht.lineTo(p[0],p[1]):Ht.moveTo(p[0],p[1]));Ht.closePath()},U=zSr*i;
    Ht.save();Ht.globalAlpha=D;path();Ht.lineWidth=U*.13;Ht.strokeStyle="#fff";Ht.stroke();Ht.lineWidth=U*.055;Ht.strokeStyle="#1B0616";Ht.stroke();Ht.fillStyle="#00C878";Ht.fill();path();Ht.clip();
    Ht.fillStyle="#D4FF3A";for(let r0=5;r0<R;r0++)for(let c=0;c<C0;c++){const p=g[r0][c],q=g[r0+1][c+1],m=U*.052*(r0-4)/(R-4);Ht.beginPath();Ht.arc((p[0]+q[0])/2,(p[1]+q[1])/2,m,0,6.3);Ht.fill()}
    Ht.strokeStyle="#1B0616";Ht.lineWidth=U*.03;for(const c of [2,4,6]){Ht.beginPath();for(let r0=3;r0<=R;r0++){const p=g[r0][c];r0>3?Ht.lineTo(p[0],p[1]):Ht.moveTo(p[0],p[1])}Ht.stroke()}Ht.restore()}
  function zHat(st,pt){const cs=[0,1,2,3].map(k=>{const q=[[-.5,2.55,.5],[.5,2.55,.5],[.5,2.55,-.5],[-.5,2.55,-.5]][k];zt.set(...q).applyMatrix4(gt.matrixWorld).project(e);return[(H.x+(zt.x+1)/2*H.w)*i,(H.y+(1-zt.y)/2*H.h)*i,zt.z]});if(cs.some(c=>c[2]>1))return;
    const cx=(cs[0][0]+cs[1][0])/2,cy=(cs[0][1]+cs[1][1])/2,dx=cs[1][0]-cs[0][0],dy=cs[1][1]-cs[0][1],z=Math.hypot(dx,dy),tm=K/8;if(z<6*i)return;Ht.save();Ht.translate(cx,cy);Ht.rotate(Math.atan2(dy,dx)+Math.sin(tm*3.4)*.07);
    if(st===5){const fl=1+.07*Math.sin(tm*7);Ht.lineWidth=z*.07;Ht.strokeStyle="#fff";for(const sg of [-1,1]){Ht.fillStyle="#E8385C";Ht.beginPath();Ht.moveTo(0,0);Ht.bezierCurveTo(sg*z*.5,-z*.75*fl,sg*z*1.15*fl,-z*.55,sg*z*1.02*fl,0);Ht.bezierCurveTo(sg*z*1.15*fl,z*.5,sg*z*.5,z*.6*fl,0,0);Ht.stroke();Ht.fill();Ht.fillStyle="#B8152F";Ht.beginPath();Ht.moveTo(sg*z*.12,0);Ht.quadraticCurveTo(sg*z*.5,-z*.26,sg*z*.74,-z*.1);Ht.quadraticCurveTo(sg*z*.5,z*.1,sg*z*.12,0);Ht.fill()}
      Ht.fillStyle="#FF6B84";Ht.beginPath();Ht.roundRect(-z*.2,-z*.22,z*.4,z*.44,z*.12);Ht.stroke();Ht.fill()}
    else for(let k=0;k<3;k++){const a=(k-1)*.95,tw=.7+.3*Math.sin(tm*8+k*2),x=Math.sin(a)*z*.95,y=-Math.cos(a)*z*.75,m=z*(k===1?.36:.25)*tw;Ht.fillStyle=k===1?"#FFFFFF":"#FFE08A";Ht.beginPath();for(let q=0;q<8;q++){const b=q*Math.PI/4,R=q%2?m*.3:m;q?Ht.lineTo(x+Math.sin(b)*R,y-Math.cos(b)*R):Ht.moveTo(x,y-R)}Ht.fill()}
    Ht.restore()}
  /* blocks: sixteen pixels a side, stood on the wall with their tops towards you. Textures from Minetest Game (Luanti), CC BY-SA 3.0, brightened; see CREDITS.txt */
  const zBk=new Image;zBk.src="data:image/png;base64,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";
  const zBw={"2,0":[9,9],"2,1":[6,6],"2,2":[4,4],"2,3":[8,7],"2,4":[0,1],"2,5":[10,10],"0,3":[0,1],"4,3":[0,1],"1,4":[11,11],"3,4":[5,5]};
  function zVox(f,p,al){if(!zBk.naturalWidth)return;const ca=Math.round(f.c[0]-f.n[0]*.5+2),cb=Math.round(2.5-f.c[1]+f.n[1]*.5),w=(zBw[ca+","+cb]||[3,3])[f.t>3?0:1],[o,a,b]=f.t>3?[p[3],p[2],p[0]]:f.t<2?[p[3],p[0],p[2]]:[p[0],p[1],p[3]];
    Ht.save();Ht.globalAlpha=al;Ht.beginPath();p.forEach((q,k)=>k?Ht.lineTo(q[0],q[1]):Ht.moveTo(q[0],q[1]));Ht.closePath();Ht.clip();Ht.imageSmoothingEnabled=!1;Ht.transform((a[0]-o[0])/16,(a[1]-o[1])/16,(b[0]-o[0])/16,(b[1]-o[1])/16,o[0],o[1]);Ht.drawImage(zBk,w*16,0,16,16,-.12,-.12,16.24,16.24);
    /* light: tops are lit, sides fall off towards the ground, every block has a worn bright edge and a dark one, and the precious ones glint */
    const R=(c,o,x,y,w,h)=>{Ht.globalAlpha=al*o;Ht.fillStyle=c;Ht.fillRect(x,y,w,h)};
    if(f.t>3){R("#fff",.34,0,0,16,.7);R("#fff",.2,0,.7,.7,15.3);R("#000",.34,0,15.2,16,.8);R("#000",.22,15.3,0,.7,15.2)}
    else{const d=f.t===2?.1:f.t===3?.48:.26,g=Ht.createLinearGradient(0,0,0,16);g.addColorStop(0,`rgba(12,6,16,${d*.6})`);g.addColorStop(1,`rgba(12,6,16,${d+.26})`);Ht.globalAlpha=al;Ht.fillStyle=g;Ht.fillRect(-1,-1,18,18);R("#fff",.3,0,0,16,.6);R("#000",.3,15.4,0,.6,16);R("#000",.16,0,0,.5,16)}
    if(w===9||w===10||w===4){const q=((K/8*.55+ca*.13+cb*.19)%2.4)*22-8;Ht.globalAlpha=al*.5;Ht.fillStyle="#fff";Ht.beginPath();Ht.moveTo(q,-1);Ht.lineTo(q+3.2,-1);Ht.lineTo(q-5.8,17);Ht.lineTo(q-9,17);Ht.fill()}
    Ht.restore()}
  /* chips of block and loose pixels streaming out behind it */
  function zBits(D){const tm=K/8,N=oi()?10:14,C=["#6AB23F","#865F43","#808082","#4AE2E8","#FF5628","#FACA32","#B08C54","#FF4500","#FFFFFF","#3690EA","#FF3881","#7EED56"],L=[],fk=H.h*i/(2*Math.tan(e.fov*Math.PI/360));
    for(let k=0;k<N;k++){const ph=(tm*(.75+.5*ve(k,3))+ve(k,1))%1,a=ve(k,5)-.5,b=ve(k,7)-.5;zt.set(a*(.85+3.6*ph),3.05+ph*(5+3*ve(k,9)),b*(.85+2.6*ph)-1.5*ph*ph).applyMatrix4(gt.matrixWorld);const dz=-Q.copy(zt).applyMatrix4(e.matrixWorldInverse).z;if(dz<.5)continue;zt.project(e);L.push([(H.x+(zt.x+1)/2*H.w)*i,(H.y+(1-zt.y)/2*H.h)*i,dz,(.16+.34*ve(k,11))*(1-ph*.75)*gt.scale.x*fk/dz,C[k%C.length],ph])}
    L.sort((a,b)=>b[2]-a[2]);Ht.save();for(const [x,y,,z,c,ph] of L){const w=Math.max(2,Math.round(z)),X0=Math.round(x-w/2),Y0=Math.round(y-w/2),q=Math.max(1,Math.round(w*.18));Ht.globalAlpha=D*(ph>.8?(1-ph)*5:1);Ht.fillStyle="#1a120c";Ht.fillRect(X0-1,Y0-1,w+2,w+2);Ht.fillStyle=c;Ht.fillRect(X0,Y0,w,w);Ht.globalAlpha*=.4;Ht.fillStyle="#fff";Ht.fillRect(X0,Y0,w,q);Ht.fillStyle="#000";Ht.fillRect(X0,Y0+w-q,w,q);Ht.fillRect(X0+w-q,Y0,q,w)}Ht.restore()}
  function zDeco(st,f,p,lw,al){if(st===1.5)return zVox(f,p,al);if(f.t<4||al<.05)return;const Q=(u,v)=>[(p[0][0]*(1-u)+p[1][0]*u)*(1-v)+(p[3][0]*(1-u)+p[2][0]*u)*v,(p[0][1]*(1-u)+p[1][1]*u)*(1-v)+(p[3][1]*(1-u)+p[2][1]*u)*v],sz=Math.sqrt(Math.abs((p[1][0]-p[0][0])*(p[3][1]-p[0][1])-(p[1][1]-p[0][1])*(p[3][0]-p[0][0])));
    if(sz<5*i)return;if(st===4&&zFace(st,Math.round(f.c[0]+2),Math.round(2.5-f.c[1]),Q,sz,al)){Ht.globalAlpha=al;return}
    if(st===1){const a=Q(.16,.84),b0=Q(.7,.84);Ht.globalAlpha=al*.7;Ht.strokeStyle="#fff";Ht.lineWidth=sz*.1;Ht.beginPath();Ht.moveTo(a[0],a[1]);Ht.lineTo(b0[0],b0[1]);Ht.stroke()}
    else if(st===2){/* Instagram: every block an instant photo, one sunset running through all of them */const W=["#4B2BC9","#A92BC4","#EE3672","#FF7A45","#FFC857"],q4=(u0,u1,v0,v1)=>[Q(u0,v1),Q(u1,v1),Q(u1,v0),Q(u0,v0)],v=(x,y)=>Math.max(0,Math.min(1,(3-y)/6*.8+(x+2.5)/5*.2)),P=q4(.1,.9,.25,.9),g=Ht.createLinearGradient(P[0][0],P[0][1],P[3][0],P[3][1]);g.addColorStop(0,zPalAt(W,v(f.c[0],f.c[1]+.5)));g.addColorStop(1,zPalAt(W,v(f.c[0],f.c[1]-.5)));const pg=(L0,c)=>{Ht.fillStyle=c;Ht.beginPath();L0.forEach((q,k)=>k?Ht.lineTo(q[0],q[1]):Ht.moveTo(q[0],q[1]));Ht.closePath();Ht.fill()};Ht.globalAlpha=al;pg(P,g);
      /* a slip of light across the gloss, and the picture's own soft inner edge */Ht.globalAlpha=al*.3;pg([Q(.1,.9),Q(.5,.9),Q(.1,.44)],"#fff");Ht.globalAlpha=al*.35;Ht.strokeStyle="#5b2a4d";Ht.lineWidth=Math.max(.6,sz*.02);Ht.beginPath();P.forEach((q,k)=>k?Ht.lineTo(q[0],q[1]):Ht.moveTo(q[0],q[1]));Ht.closePath();Ht.stroke()}
    else if(st>5){const ca=Math.round(f.c[0]+2),cb=Math.round(2.5-f.c[1]),pg=(P,c)=>{Ht.fillStyle=c;Ht.beginPath();P.forEach(([u,v],k)=>{const z=Q(u,v);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])});Ht.fill()};
     const tm=K/8,el=(cu,cv,ru,rv,c)=>{Ht.fillStyle=c;Ht.beginPath();for(let k=0;k<=18;k++){const a=k/18*6.2832,z=Q(cu+Math.cos(a)*ru,cv+Math.sin(a)*rv);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])}Ht.fill()},cv0=(P,c,w)=>{Ht.strokeStyle=c;Ht.lineWidth=sz*w;Ht.beginPath();P.forEach(([u,v],k)=>{const z=Q(u,v);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])});Ht.stroke()},bow=(cu,cv,ru,rv,a0,a1)=>Array.from({length:13},(_0,k)=>{const a=a0+(a1-a0)*k/12;return[cu+Math.cos(a)*ru,cv+Math.sin(a)*rv]}),eye=cb===4&&(ca===1||ca===3),bl=tm%3.1<.13,look=Math.max(-1,Math.min(1,zW*.4))*.1;
     /* Tumblr daydreams: eyes shut, a like in one hand and a reblog in the other */
     if(st>9){if(eye){el(.5,.48,.34,.36,"#fff");el(.5+look*1.6,.46,.17,bl?.03:.19,"#0B0B0C")}else if(ca===2&&cb===4)el(.5,.46,.17,.12,st===13?"#fff":"#0B0B0C")}
      else if(st===6){const nv="#001935";if(eye){cv0(bow(.5,.6,.27,.24,Math.PI*1.08,Math.PI*1.92),nv,.095);el(.5,.2,.17,.09,"#FF9AC8")}
       else if(ca===2&&cb===4)cv0(bow(.5,.62,.2,.2,Math.PI*1.15,Math.PI*1.85),nv,.08);
       else if(ca===0&&cb===3){const c=Q(.5,.5);zHeart(c[0],c[1],sz*(.3+.04*Math.sin(tm*5)),0,"#FF492F")}
       else if(ca===4&&cb===3){const g="#00B85A";cv0([[.24,.42],[.24,.72],[.68,.72]],g,.1);cv0([[.76,.58],[.76,.28],[.32,.28]],g,.1);pg([[.62,.9],[.88,.72],[.62,.54]],g);pg([[.38,.46],[.12,.28],[.38,.1]],g)}}
     /* Reddit has an opinion: one eyebrow up, an upvote in one hand and a downvote in the other */
     else if(st===7){const dk0="#3A0F00";if(eye){el(.5,.44,.36,.36,"#fff");el(.5+look*1.6,.42,.15,bl?.03:.16,dk0);const up=ca===3?.1+.04*Math.sin(tm*2.4):0;cv0(ca===3?[[.14,.84+up*.4],[.86,.94+up]]:[[.14,.9],[.86,.82]],dk0,.1)}
       else if(ca===2&&cb===4)cv0([[.26,.34],[.5,.27],[.78,.42]],dk0,.085);
       else if(ca===0&&cb===3){el(.5,.5,.44,.44,"#fff");pg([[.5,.84],[.84,.48],[.62,.48],[.62,.18],[.38,.18],[.38,.48],[.16,.48]],"#FF4500")}
       else if(ca===4&&cb===3){el(.5,.5,.44,.44,"#fff");pg([[.5,.16],[.84,.52],[.62,.52],[.62,.82],[.38,.82],[.38,.52],[.16,.52]],"#7193FF")}}
     /* Twitch is on air: headphones for hands, square eyes, a light that says so */
     else{const ink="#0E0E10",g="#00F593";if(eye){pg([[.1,.14],[.9,.14],[.9,.86],[.1,.86]],ink);const y0=bl?.46:.26,y1=bl?.54:.74,a=.28+look,b0=.72+look;pg([[a,y0],[b0,y0],[b0,y1],[a,y1]],g);if(!bl)pg([[a+.06,y1-.18],[a+.2,y1-.18],[a+.2,y1-.05],[a+.06,y1-.05]],"#fff")}
       else if(ca===2&&cb===4){const o=.1+.1*Math.abs(Math.sin(tm*6.5)*Math.sin(tm*2.3));pg([[.24,.36-o],[.76,.36-o],[.76,.36+o],[.24,.36+o]],ink)}
       else if((ca===0||ca===4)&&cb===3){el(.5,.5,.46,.46,ink);el(.5,.5,.32,.32,g);el(.5,.5,.19,.19,ink)}
       else if(ca===2&&cb===1){const on=tm%1.2<.75;el(.5,.5,.34,.34,ink);el(.5,.5,.23,.23,on?"#FF2D46":"#5A1020")}}}
    else if(st===5){/* paper: a lighter sheet laid on top, a hair off square */const pg=(L0,c,a)=>{Ht.globalAlpha=al*a;Ht.fillStyle=c;Ht.beginPath();L0.forEach((q,k)=>{const z=Q(q[0],q[1]);k?Ht.lineTo(z[0],z[1]):Ht.moveTo(z[0],z[1])});Ht.closePath();Ht.fill()},t=(ve(Math.round(f.c[0]*3+f.c[1]*7)+40,2)-.5)*.1;pg([[.17+t,.12],[.9,.14+t],[.86+t,.87],[.13,.85-t]],"#000",.1);pg([[.14+t,.16],[.87,.18+t],[.84+t,.9],[.11,.88-t]],"#fff",.13)}
    else if(st===4){const blue=Math.round(2.5-f.c[1])===0;Ht.fillStyle=blue?"#D4FF3A":"#1B0616";Ht.globalAlpha=al*(blue?.9:.3);for(let u=0;u<4;u++)for(let v=0;v<4;v++){const c=Q((u+.5)/4,(v+.5)/4);Ht.beginPath();Ht.arc(c[0],c[1],sz*.105*(1-u*.24),0,6.3);Ht.fill()}}}
  function E(D,dk,at,q){if(D<=.01)return;const st=dk.st||0;gt.updateMatrixWorld();
  const fr=Math.floor(K),line=dk.l,face=dk.f,side=dk.s,lw=at*i*Math.min(1,.3+zSr/90)*(st===4?1.35:1);
  const pt=aqV.map((p,a)=>{zt.set(p[0],p[1],p[2]).applyMatrix4(gt.matrixWorld).project(e);
    const w=k=>(ve(a*3+k,fr)-.5)*(st===3?3:st===1||st===1.5?.25:1.1)*i;return[(H.x+(zt.x+1)/2*H.w)*i+w(0),(H.y+(1-zt.y)/2*H.h)*i+w(1),zt.z]});
  const c=gt.worldToLocal(zC.copy(e.position));
  const vis=[];for(const f of aqF){const x=c.x-f.c[0],y=c.y-f.c[1],z=c.z-f.c[2];
    if(x*f.n[0]+y*f.n[1]+z*f.n[2]<=0||f.v.some(a=>pt[a][2]>1))continue;f.d=x*x+y*y+z*z;vis.push(f)}
  vis.sort((a,b)=>b.d-a.d);Ht.lineCap=Ht.lineJoin="round";
  /* sticker looks: a white cut edge with a soft shadow, laid down before the faces */
  if(st>5&&q>.9)zKit(st,D,pt);if(st===1.5&&q>.9)zBits(D);if(st===4&&q>.9)zTrail(st,D);if(st===4&&q>.9)zCape(D);
  if((st===1||st===2||st>3||st===1.5)&&q>.9)for(const pass of [0,1]){Ht.globalAlpha=D*(pass||st===4?1:.2);Ht.strokeStyle=Ht.fillStyle=pass?"#fff":st===4?"#0B0716":st===5?"#7a1c2c":"#000";Ht.lineWidth=lw*(pass?4.6:6);Ht.beginPath();const o=pass?0:lw*2.4;for(const f of vis){f.v.forEach((a,k)=>k?Ht.lineTo(pt[a][0]+o*.6,pt[a][1]+o):Ht.moveTo(pt[a][0]+o*.6,pt[a][1]+o));Ht.closePath()}Ht.stroke();Ht.fill()}
  if(st===3&&q>.9)for(const [w,a] of [[17,.3],[10,.55],[6,.95]]){Ht.globalAlpha=D*a;Ht.strokeStyle=Ht.fillStyle="#000";Ht.lineWidth=lw*w;Ht.beginPath();for(const f of vis){f.v.forEach((a,k)=>k?Ht.lineTo(pt[a][0],pt[a][1]):Ht.moveTo(pt[a][0],pt[a][1]));Ht.closePath()}Ht.stroke();Ht.fill()}
  for(const f of vis){
    Ht.globalAlpha=D*ro(q*1.6-f.r[0]*.6);Ht.fillStyle=Ht.strokeStyle=zFill(st,f,face,side);Ht.lineWidth=1;
    Ht.beginPath();f.v.forEach((a,k)=>k?Ht.lineTo(pt[a][0],pt[a][1]):Ht.moveTo(pt[a][0],pt[a][1]));Ht.closePath();Ht.fill();Ht.stroke();
    if(st)zDeco(st,f,f.v.map(a=>pt[a]),lw,D*ro(q*1.6-f.r[0]*.6));
    const ln=st===3?zPalAt(zNeon,(3-f.c[1])/6):st===1?"#4A0310":line;Ht.strokeStyle=ln;
    for(let k=0;k<4;k++){const seam=!f.e[k];if(seam&&st===5)continue;const g=ro(q*1.6-f.r[k]*.6);if(g<=0)continue;
      const a=pt[f.v[k]],b=pt[f.v[(k+1)%4]];Ht.globalAlpha=seam?D*.6:D;Ht.lineWidth=(seam?lw*.55:lw)*(st===1.5?.5:1);Ht.beginPath();Ht.moveTo(a[0],a[1]);Ht.lineTo(a[0]+(b[0]-a[0])*g,a[1]+(b[1]-a[1])*g);
      if(st===3){const w1=Ht.lineWidth*=1.45;Ht.globalAlpha=D*.16;Ht.lineWidth=w1*5.5;Ht.stroke();Ht.globalAlpha=D*.3;Ht.lineWidth=w1*2.8;Ht.stroke();Ht.globalAlpha=seam?D*.75:D;Ht.lineWidth=w1;Ht.stroke();if(!seam){Ht.strokeStyle="#fff";Ht.globalAlpha=D*.7;Ht.lineWidth=w1*.3;Ht.stroke();Ht.strokeStyle=ln}}
      else Ht.stroke()}}
  Ht.globalAlpha=D;Ht.globalAlpha=1}function Z(D,J){X.copy(D).negate(),tt.copy(e.position).sub(gt.position),zF>0&&tt.lerp(zC.set(-Math.cos(zA),-Math.sin(zA),0).multiplyScalar(tt.length()),zF),tt.addScaledVector(X,-tt.dot(X)).normalize(),k.crossVectors(X,tt),L.makeBasis(k,X,tt),Qt.setFromRotationMatrix(L),J&&Qt.multiply(De.setFromAxisAngle(x.set(0,1,0),J)),gt.quaternion.copy(Qt)}const zLab=Je("#dim");
  const zTexOf=(o,k)=>k===5?o.L:o.D;
  function zPal(k,c){const m=DIM[k];n["uInk"+c].value=zHex(m.ink);n["uHot"+c].value=zHex(m.hot);[0,1,2].forEach(q=>n["g"+c+q].value=zHex(m.g[q]));n["p"+c].value=k===5?0:k;n["uH"+c].value=k%5?0:1;zSolPal(k,c);zGalPal(k,c);zStPal(k,c);b.forEach(o=>o.m.material.uniforms["t"+c].value=zTexOf(o,k))}
  function zSet(k){zSwap=zTg===k;zCur=k;zTg=-1;zTp=zPo=0;const m=DIM[k];zPal(k,"A");zPal(k,"B");n.uSh.value=[...m.sh];zSz=[...m.sz];n.uR.value=n.uTw.value=n.uWp.value=0;n.uCalm.value=k%5?.28:1;zSwap=0;ee=m.li?0:1;Wn.classList.toggle("night",!m.li);Wn.classList.toggle("paper",!!m.li)}
  function zGo(k,t){zFq=0;zTg=k;zTp=zPo=0;zFade=!zIn&&k===zHome;zBz=k%5===0&&!zFade;zReal=zBz&&!zIn?1:0;zDur=zFade?.8:zBz?1.9:zBq?zBurstT[Math.min(5,5-zBq.length)]*.7:zDr[k]||1.25;if(zFade){zSay(-1);const li=DIM[k].li;Wn.classList.toggle("night",!li);Wn.classList.toggle("paper",!!li)}zPal(k,"B")}
  const zSay=k=>{if(!zLab)return;if(k<0){zLab.classList.remove("on");return}zLab.textContent=k<0?"":DIM[k].n+(k===5?" mode":k===0?"Dark mode":zQk(k)?"":" dimension");zLab.style.color=k<0?"":DIM[k].lab||DIM[k].l;if(k>=0)zLab.classList.toggle("comic",!1);if(k>=0)zLab.classList.toggle("pin",k===4);if(k>=0)zLab.classList.toggle("px",k===7);zLab.classList.toggle("on",k>=0)};
  /* per frame, before drawing: where the portal is and how far it has opened */
  function zUni(at){
    {const go=zTg>=0&&zBz&&zReal,stop=zReal&&zCur%5===0&&zTg<0?Math.pow(zAr,9):0,out=1-Le(.74,1,zPo);
     const tg=zIn?.06*Le(.25,.9,zCe)*(1-Le(.5,1,zPo)):go?Math.pow(Le(.56,.86,zTp),1.3)*(.45+.55*out):.3*stop,
      gg=zIn?.06*Le(.1,.5,zPo)*(1-Le(.55,.95,zPo)):go?Le(.68,.92,zTp):.5*stop,
      pp=zIn?.09*Le(.3,1,zCe)*(1-Le(.6,1,zPo)):go?Math.pow(Le(.52,.9,zTp),1.6)*(.7+.3*out):.6*stop;
     const f=(v,q)=>v+(q-v)*(q>v?.3:.3);zFlr=f(zFlr,tg);zGl=f(zGl,gg);zPr=f(zPr,pp);zFlt+=.016*(.35+.65*zTs)*(.7+1.1*zFlr);
     const u=zBurst.material.uniforms;u.uFl.value=zFlr;u.uNt.value=go?1:0;u.uFt.value=zFlt;zBurst.visible=zFlr>.004}M.set(Y.x,Y.y,me.far).project(e);zCx=(H.x+(M.x+1)/2*H.w)*i;zCy=(H.y+(1-M.y)/2*H.h)*i;const di=Math.hypot(H.w,H.h)*i;
    n.uC.value=[zCx,Ai.height-zCy];n.uCn.value=[M.x,M.y];n.uVw.value=[H.w*i,H.h*i];n.uDi.value=di*.55;
    if(zTg<0)return;const t=zPo,m=t*t*(3-2*t),A=DIM[zCur],B=DIM[zTg];
    if(zFade){n.uR.value=-1-m;n.uTw.value=n.uWp.value=0}else n.uR.value=(di*.6+1.15*Math.hypot(zCx-(H.x+H.w/2)*i,zCy-(H.y+H.h/2)*i))*(.1*t/(1.1-t));if(!zFade)n.uTw.value=(zBz?1.9:.9)*Math.pow(Math.sin(Math.PI*t),2);if(!zFade)n.uWp.value=Math.sin(Math.PI*Math.min(1,t*1.02));
    n.uSh.value=A.sh.map((v,q)=>v+(B.sh[q]-v)*m);n.uCalm.value=(zCur%5?.28:1)*(1-m)+(zTg%5?.28:1)*m;zSz=A.sz.map((v,q)=>v+(B.sz[q]-v)*m)}
  function zPath(at){const R=n.uR.value;for(let q=0;q<=120;q++){const a=q/120*Math.PI*2,p=R*(1+.045*Math.sin(a*5+at*5)+.025*Math.sin(a*11-at*8));q?Ht.lineTo(zCx+Math.cos(a)*p,zCy-Math.sin(a)*p):Ht.moveTo(zCx+Math.cos(a)*p,zCy-Math.sin(a)*p)}Ht.closePath()}
  zSet(Ot==="intro"?5:0);try{_e.compile(t,e)}catch{}
  zReady.then(()=>[1,2,3,4].forEach(k=>setTimeout(()=>{const T=[...(k===4?[]:zGTex(k).slice(0,12)),...(STK[k]||[]).filter(Boolean).map(zStTex)];T.forEach((x,q)=>setTimeout(()=>_e.initTexture(x),80+q*45))},2600+k*900)));
  function ot(D){if(requestAnimationFrame(ot),!$)return;let J=Math.min(.1,(D-ht)/1e3);zSlow=zSlow*.95+J*.05;J=zJm=zJm+(J-zJm)*.3;if(D-zChk>1500){zChk=D;if(zSlow>.026&&i>.8){i=Math.max(.8,i*.78);_e.setPixelRatio(i);wt()}}ht=D;let at=D/1e3,q=window.__ft5!=null?window.__ft5:(D-Pt)/1e3*1.7;K+=J*8;let St=pg.getBoundingClientRect(),ct=so.getBoundingClientRect();ne=0,ke=Lt(ke,Math.abs(scrollY-re)/Math.max(J,.016)/vt,.2),re=scrollY,Ot==="land"&&(ie=1-Le(0,1,(D-se)/800),ie<=0&&(Ot="idle"));let nt=ie*ie*(3-2*ie);H.x=Lt(ct.left,0,nt),H.y=Lt(ct.top,0,nt),H.w=Math.max(1,Lt(ct.width,mt,nt)),H.h=Math.max(1,Lt(ct.height,vt,nt));let Mt=H.y<vt&&H.y+H.h>0,It=Le(.015,.3,ne),kt=Le(.06,.3,ne)*(1-Le(.56,.72,ne)),we=Le(.44,.58,ne),Se=Le(.58,.68,ne),Re=Le(.62,.88,ne);Wn.classList.toggle("diving",ne>.01),Wn.classList.toggle("settled",ne>.84),Wn.classList.toggle("blitz",te>.3||zS>.4||(zTg>=0&&!zFade)||(zCur%5>0&&!(zFade&&zTp>.5)));if(zIn){
    if(Ot==="intro"){zS=Math.max(zS,Le(.65,1.3,q));zCe=Math.max(zCe,Le(1.95,2.8,q));zLa=Math.max(zLa,Math.pow(ro((q-3)/.75),1.8));zFl=Math.max(zFl,ro((q-2.45)/1.3))}
    else{zS=Math.min(1,zS+J/.3);zCe=Math.min(1,zCe+J/.4);zLa=Math.min(1,zLa+J/.8);zFl=Math.min(1,zFl+J/.8)}
    if(zFl>0&&zTg<0)zGo(0,1);zTp=zPo=zFl;
    if(zFl>=1){zSet(0);zIn=0;zLa=zCe=0;zAr=1;zAuto=1;zS=1;zSv=0}
  }else{
    if(Ot!=="intro")zAr=Math.max(0,zAr-J/(zCur%5?1:1.6));
    const on=zOnF()&&Ot==="idle",site=zCur%5>0;if(!on){zLap=0;if(zBq){zBq=null;zSay(-1)}}
    if(zTg>=0&&!on&&zTg!==zHome&&(zTp-=J/zDur*1.5)<=0){zSet(zCur);zLa=zCe=zAr=0;zAuto=0;zSv=0;zHold=0;zOff=0;zNext=zDw[zCur]||2}
    else if(zTg>=0){zTs=1;if(on||zTg===zHome)zTp+=J*zTs/zDur;if(zBz){zCe=Le(.06,.62,zTp);zLa=Math.pow(ro((zTp-.72)/.28),1.6);zPo=ro((zTp-.7)/.3);if(zFq){zCe=Le(.0,.36,zTp);zLa=Math.pow(ro((zTp-.3)/.6),1.6);zPo=1-Math.pow(1-ro((zTp-.1)/.86),2.6)}}else zPo=zBq?1-Math.pow(1-zTp,2.2):zTp;zPo>(zFq?.86:.2)&&!zBq&&zSay(zQk(zTg)&&zPo>.3?zTg:-1);if(zTp>=1){const k=zTg;zSet(k);zLa=zCe=0;zAr=zBz?1:0;if(!zFade){zAuto=on||k%5?0:1;zS=1;zSv=0}zFade=0;zHold=0;zNext=zBq?zBurstT[Math.min(5,5-zBq.length)]*.3:k===zHome?2:zDw[k]||3.8;zOff=0;zLt=0;if(k===0||k===5){if(on&&k!==zHome){zHome=k;zLap++;zNext=2+zLapStep*zLap}if(!on)zSay(-1)}if(on&&!zBq)zSay(k)}}
    else if(on){zOff=0;zLt+=J;site&&!zBq&&zLt>2.6&&zSay(-1);zHold+=J;if(zHold>zNext){if(zBq){zBq.length?zGo(zBq.shift(),0):(zBq=null,zGo(zHome?0:5,2.1),zFq=1,zDur=1.05,zLab&&zLab.classList.add("on"))}else if(zCur===zHome)zGo(1,2.1);else if(zNX[zCur])zGo(zNX[zCur],2.1);else{zBq=zHome?[...zBurstBack]:[...zBurstRun];zGo(zBq.shift(),0);if(zLab){zLab.classList.remove("pin","px");zLab.style.color="#fff";zLab.textContent="and 100+ more sites";zLab.classList.add("on")}}}
      /* still holding in light or dark mode: say how long until it sets off again */
      if(zTg<0&&zCur===zHome&&zLap&&zLt>1.2&&zLab){const w=Math.ceil(zNext-zHold),t=w>0?"Keep holding "+w:"";if(t&&zLab.textContent!==t)zLab.textContent=t;zLab.style.color=DIM[zCur].l;zLab.classList.toggle("on",!!t)}}
    else if(site){zOff+=J;zLt+=J;zLt>2.6&&zSay(-1);if(zOff>.12)zGo(zHome,.8)}
    else{zHold=0;zNext=2;zSay(-1)}
  }
  {const g=Math.max(zReal&&zTg>=0&&zBz?Math.pow(zTp,2.2):Math.pow(zCe,1.6),zReal&&zBz&&zTg<0?Math.pow(zAr,14):zAr*zAr),w=0;kt=Math.max(kt,g,w*.8);if(zReal&&zTg>=0&&zBz)ye=Lt(ye,8+100*Math.pow(zTp,3.2),Math.min(1,J*14));else if(zReal&&zBz&&zAr>.12)ye=Lt(ye,.7,Math.min(1,J*16));else if(g>0)ye=Math.max(ye,46*g);if(w>0)ye=Math.max(ye,30*w)}
  let li=0,an=.2,yn=1,Xn=0,Ei=1,Gs=me.cam(),wi=me.look();if(zBn=Lt(zBn,zCur%5>0&&!zFade&&!(zTg>=0&&zBz)?1:0,Math.min(1,J*(zTg>=0&&zBz?3:.9))),an=(.11+.89*zBn*zBn*(3-2*zBn))*(1-.85*Math.max(zCe,zAr*zAr*(3-2*zAr))),(Ot==="intro"||Ot==="land")&&(yn=window.__ft5!=null?Math.min(1,q/1.6):Le(.1,.65,q),Xn=.5*Le(2.1,2.6,q)*(ee?0:1),Ot==="intro"&&q>3.8&&window.__ft5==null&&Ve()),st.set(...me.rest()),j.set(...me.arc()),Ti(me.far,at,an,Y),lt.set(Y.x,Y.y,me.far),Re<=0){let ue=It,Mn=1-ue;he.set(0,0,0).addScaledVector(st,Mn*Mn).addScaledVector(j,2*Mn*ue).addScaledVector(lt,ue*ue),he.y+=Math.sin(at*1.6)*.05*(1-ue),O.copy(j).sub(st).multiplyScalar(2*Mn).addScaledVector(M.copy(lt).sub(j),2*ue).normalize(),x.set(.12,-1,-.6).normalize(),O.lerp(x,1-Le(0,.12,ue)).normalize(),(()=>{const cx=H.x+H.w/2,cy=H.y+H.h/2,on=zOnF()&&Ot==="idle"?1:0;
   let rT=2;if(on&&Ee){
      const za=Lt(me.rest()[2],oi()?-3.4:-.7,zS);zC.set((zPx-H.x)/H.w*2-1,1-(zPy-H.y)/H.h*2,.5).unproject(e).sub(e.position);
      const tt0=(za-e.position.z)/Math.min(-1e-3,zC.z);Ti(za,at,an,V);const dx=e.position.x+zC.x*tt0-V.x,dy=e.position.y+zC.y*tt0-V.y,q0=Math.hypot(dx,dy);
      if((zMv||zS<.9)&&q0>.7){zMv=0;const na=Math.atan2(dy,dx),dl=na-zT;zT+=Math.atan2(Math.sin(dl),Math.cos(dl))}}
      else{const dl=Math.PI/2-zA;zT=zA+Math.atan2(Math.sin(dl),Math.cos(dl))}
   zRr=Lt(zRr,rT,Math.min(1,J*9));
   if(on)zAuto=0;
   if(Ot==="intro"||zIn){}else if(zTg>=0&&!zFade){zS=Math.min(1,zS+J/.5);zSv=0}else if(zAuto){const v=ro(zAr/.8);zS=v*v*v*(v*(v*6-15)+10);if(zAr<=0)zAuto=0}
   else{const w=on?8:3.4;for(let n=0;n<4;n++){zSv+=(((on||(zCur%5&&!zFade)?1:0)-zS)*w*w-2*w*zSv)*J/4;zS+=zSv*J/4}zS=ro(zS)}
   const h=J/4;for(let n=0;n<4;n++){const df=zT-zA;zW+=(df*(on?64:11)-zW*(on?16:6.6))*h;zW=Math.max(-5.5,Math.min(5.5,zW));zA+=zW*h}if(Ot==="intro"){const w=.26*Le(1,1.4,q);zA=Math.PI/2+Math.sin((q-1)*3.4)*w;zW=Math.cos((q-1)*3.4)*w*8}
   const g=1-Le(0,.06,ue),s=zS;zF=s*g;if(g<=0)return;
   const cc=Math.max(zCe,zAr*zAr*(3-2*zAr)),tl=.42+.4*cc,R=me.rest(),rr=Lt(R[1],zRr,s*s)*(1-.82*cc),c=Math.cos(zA),n=Math.sin(zA),lean=Math.max(-.6,Math.min(.6,zW*.12));
   he.lerp(M.set(c*rr,n*rr+Math.sin(at*1.6)*.05,Lt(R[2],oi()?-3.4:-.7,s)-zLa*11-11*zAr*zAr*zAr),g);Ti(he.z,at,an,V);he.x+=V.x;he.y+=V.y;
   O.lerp(M.set(-c*tl,-n*tl,-1).normalize(),zF).normalize()})(),gt.position.copy(he),Z(O,-.55*(1-zF)+Math.sin(at*.8)*.12*(1-ue)+ue*1.2),Ei=ue>.97?0:1}else{let ue=Re;he.set(0,0,me.far).lerp(M.set(...me.logo()),1-Math.pow(1-ue,3)),gt.position.copy(he),Qt.setFromUnitVectors(dt,oe),De.identity(),gt.quaternion.copy(Qt).slerp(De,Le(.35,1,ue)),gt.rotateY(Math.sin(at*.6)*.25*Le(.8,1,ue)),Ei=Le(0,.08,ue)}gt.scale.setScalar(Re>0?.21:.25);
  gt.scale.setScalar(Re>0?.21:Lt(.25,.4,zF*zF));{const c=DIM[zCur].st,b0=Math.abs(Math.sin(at*4.6));if(c===1.5)gt.scale.multiplyScalar(1.22);else if(c===3)gt.scale.multiplyScalar(1.18);else if(c>5){gt.scale.multiplyScalar(1.32);gt.rotateY(Math.sin(at*2.6)*.16)}else if(c===4)gt.rotateY(Math.sin(at*3.1)*.13)}
  {const f=(1-Le(0,.06,ne))*(Ot==="intro"?0:1)*(1-zF);
   if(f>0){k.setFromMatrixColumn(e.matrixWorld,0);X.setFromMatrixColumn(e.matrixWorld,1);gt.rotateOnWorldAxis(X,zMx*.3*f);gt.rotateOnWorldAxis(k,zMy*.22*f)}}
  zQs=Lt(zQs,(zQk(zCur)||zQk(zTg)||zBq)&&!zFade?1:0,Math.min(1,J*6));zBv=Lt(zBv,zBq?(6-zBq.length)/6:0,Math.min(1,J*8));zPg=zCur===1?ro(zHold/6):zTg===1?0:zPg;let Hs=(zCur%5&&!zFade?24+34*zQs+60*zBv:1.5)+(Ot==="intro"?2.5*Le(.7,1.2,q):0)+kt*30+Math.min(12,ke*16)*(1-Re)+te*(zCur===3&&zTg<0?.8:zCur%5?5:10);ye=Lt(ye,Hs,Math.min(1,J*3)),li=kt*16+te*10+zQs*12+zBv*12+Math.max(zCe,zAr*zAr)*4,Xn=Math.max(Xn,kt*.95*(1-we)+te*.35*(n.uCalm.value>.9?1:0)),Ti(me.lookAhead,at,an,et);let ci=-((Ti(-20,at,an,{x:0,y:0}).x-Ti(-8,at,an,{x:0,y:0}).x)/12)*me.roll*.46*(1-Re),Ws=Le(.1,.35,ne);Rt.set(...Gs).lerp(M.set(0,0,4.6),Ws).lerp(M.set(...me.endCam),Re),Ut.x+=0,zSx2=Lt(zSx2,zMx,Math.min(1,J*4)),zSy2=Lt(zSy2,zMy,Math.min(1,J*4)),Rt.x+=Math.sin(at*23)*.012*kt,Rt.y+=Math.cos(at*19)*.012*kt,Ut.set(...wi).lerp(M.set(et.x*.7,et.y*.7,-12),Ws).lerp(M.set(...me.endLook),Re),(()=>{const pf=zBn;Ut.x+=et.x*.34*pf;Ut.y+=et.y*.3*pf})(),e.position.copy(Rt),e.lookAt(Ut),zRl=Lt(zRl,ci,Math.min(1,J*5)),e.rotateZ(zRl),te=Lt(te,zOnF()&&Ot==="idle"?1:0,Math.min(1,J*4)),e.fov=me.fov()+li-Re*10,e.aspect=H.w/H.h,e.updateProjectionMatrix(),e.updateMatrixWorld(),zPu=H.h/(2*Math.tan(e.fov*Math.PI/360)*Math.max(.1,e.position.distanceTo(gt.position))),zSr=3*gt.scale.x*zPu,zC.copy(gt.position).project(e),zSx=H.x+(zC.x+1)/2*H.w,zSy=H.y+(1-zC.y)/2*H.h,_.uniforms.uPx.value=H.h*i/(2*Math.tan(e.fov*Math.PI/360)),Vt+=ye*J,_.uniforms.uOff.value=Vt%l,zPh=zPh.map((p,q)=>(p+ye*J*zWv[q])%(Math.PI*2)),n.uPh.value=zPh,_.uniforms.uStr.value=Math.min(2.2,ye*.028),_.uniforms.uPulse.value=6-(at%3.6)/3.6*95,w.uniforms.uOff.value=Vt,n.uT.value=at,n.uBend.value=an,_.uniforms.uInk.value=ee?0:1,w.uniforms.uDark.value=ee,w.uniforms.uOn.value=n.uCalm.value*(.32+.45*Math.max(zCur%5?0:te,kt))*(Ot==="intro"?.75:1),w.uniforms.uStretch.value=1+kt*1.8+te;let Xs=Ot==="idle"&&ne<=0&&!Ee?.12:1+kt*.9;zTr=-1;{const u=zCom.material.uniforms.uCo;u.value=(u.value+J*(23+8*te+70*zQs+90*zBv))%352;for(const m of [zFlu,zFast,zPsy,zPix])m.material.uniforms.uCo.value=u.value;zPsy.material.uniforms.uPg.value=zPg;const is=k=>zCur===k||zTg===k,qk=zQk(zCur)||zQk(zTg);zCom.visible=is(2);{const U=zCom.material.uniforms;if(is(2)){const k=zCur===2?ro(zLt/6):0;zDoom.p+=J*(1.5+1.9*k);zDoom.d+=J*(15+11*k);const q=zDoom.p%1;U.uSc.value=(Math.floor(zDoom.p)+1-Math.pow(1-q,3.2))*.5;U.uIg.value=zDoom.d;U.uDo.value=k}else if(zDoom.p){zDoom.p=zDoom.d=0}}zFlu.visible=is(4);zFast.visible=qk;zPsy.visible=is(1);zIce.visible=is(3);if(!is(3))zIce.material.uniforms.uXo.value=0;else{gt.updateMatrixWorld();const U=zIce.material.uniforms;U.uXo.value+=J*30;U.uA1.value.set(0,-2.6,0).applyMatrix4(gt.matrixWorld);U.uA2.value.set(0,2.8,0).applyMatrix4(gt.matrixWorld)}zPix.visible=is(7);n.uRim.value=zBq?.12:1;zShade(at,an,is(7));zFloat(J,at,an);zReels(J,is(2));
     zRb.forEach((m,q)=>{const v=m.material.uniforms.uCo;v.value=(v.value+J*(q?44:27)*(1+1.6*zQs))%352;m.visible=!1&&!(q&&zSlow>.03)})}zGallery(J,at,an);zBtnMove(J,at,an);zStickers(J,at,an);zSolids(J,at,an);for(let ue of b){ue.b+=ye*J;ue.b>0&&(ue.b-=96);ue.z=zWarp(ue.b);{const f=zFc(),g=1+.75*f;ue.m.scale.set(zSz[0]*g*(1+(1-f)*Math.min(1.8,ye*zMul(ue.b)*.02)),zSz[1]*g,1)}let Mn=e.position.z-ue.z;ue.m.material.uniforms.op.value=(ue.i%2?1-zFc():1)*ro((Mn-.3)/.8)*ro((72-Mn)/22),it(ue,at,an)}if(R.attributes.position.needsUpdate=!0,_e.setScissorTest(!1),_e.setClearColor(0,0),_e.clear(),Ht.setTransform(1,0,0,1,0,0),Ht.clearRect(0,0,Ai.width,Ai.height),!Mt)return;let ss=vt-H.y-H.h;_e.setViewport(H.x,ss,H.w,H.h),_e.setScissor(H.x,ss,H.w,H.h),_e.setScissorTest(!0),_e.setClearColor(723724,1),zUni(at),zDraw(ss),Ht.save(),Ht.beginPath(),Ht.rect(H.x*i,H.y*i,H.w*i,H.h*i),Ht.clip(),M.set(Y.x,Y.y,-60).project(e);let qs=(H.x+(M.x+1)/2*H.w)*i,Ys=(H.y+(1-M.y)/2*H.h)*i;{const sp=ye*(1+1.4*Math.max(zCe,zAr*zAr)),am=Math.min(.1,Math.max(0,sp-5)*.00125)*(zSlow>.03?0:1),N=zSlow>.021?4:am>.05?10:7;zAm=Lt(zAm,am,Math.min(1,J*5));
    if(zAm>.006){M.set(e.position.x,e.position.y,-400).project(e);const bx=(H.x+(M.x+1)/2*H.w)*i,by=(H.y+(1-M.y)/2*H.h)*i,W0=Ai.width,H0=Ai.height;
      for(let k0=1;k0<N;k0++){const sc=1+zAm*k0/(N-1);Ht.globalAlpha=1/(k0+1);Ht.drawImage(dg,bx*(1-sc),by*(1-sc),W0*sc,H0*sc)}Ht.globalAlpha=1}}
  ut(qs,Ys,(1-.9*Math.min(1,zFlr*1.3))*Math.max(Xn,zTg>=0&&zBz?Le(.05,.45,zIn?1:zTp)*.95:0)*(1-(zTg>=0?zPo:0)),at,DIM[zCur].ink+(ee?"73":"cc"));
  if(zGl>.05){const gx=Ai.width*.022*zGl*(1+.8*Math.sin(at*31)),gy=Ai.height*.006*zGl*Math.sin(at*23);for(const [sg,cc] of [[-1,"#ff2b6b"],[1,"#19e3ff"]]){Ht.save();Ht.translate(gx*sg,gy*sg);E(.75,{l:cc,f:"rgba(0,0,0,0)",s:"rgba(0,0,0,0)"},2.2,yn);Ht.restore()}}
  if(zTg<0)E(Ei,DIM[zCur],ee?2:2.6,yn);
  else if(zFade){const A=DIM[zCur],B=DIM[zTg],m=zTp*zTp*(3-2*zTp),mx=q=>{const a=zHex(A[q]),b0=zHex(B[q]);return`rgb(${a.map((v,c)=>Math.round(255*(v+(b0[c]-v)*m))).join()})`};E(Ei,{l:mx("l"),f:mx("f"),s:mx("s"),st:m<.5?A.st:B.st},2.2,yn)}
  else{Ht.save();Ht.beginPath();Ht.rect(0,0,Ai.width,Ai.height);zPath(at);Ht.clip("evenodd");E(Ei,DIM[zCur],2.3,yn);Ht.restore();Ht.save();Ht.beginPath();zPath(at);Ht.clip();E(Ei,DIM[zTg],2.3,yn);Ht.restore()}
  Ht.restore()}if(Vs){Wn.classList.remove("introing"),zSet(0),zSr=200;let D=()=>{let J=so.getBoundingClientRect();if(H.x=J.left,H.y=J.top,H.w=J.width,H.h=J.height,b.forEach(q=>it(q,0,.22)),R.attributes.position.needsUpdate=!0,gt.position.set(...me.rest()),gt.scale.setScalar(.25),e.position.set(...me.cam()),e.lookAt(...me.look()),M.set(.12,-1,-.6).normalize(),Z(M,-.55),e.fov=me.fov(),e.aspect=H.w/H.h,e.updateProjectionMatrix(),_.uniforms.uPx.value=H.h*i/(2*Math.tan(e.fov*Math.PI/360)),n.uBend.value=.22,w.uniforms.uOn.value=.38,_e.setScissorTest(!1),_e.setClearColor(0,0),_e.clear(),Ht.setTransform(1,0,0,1,0,0),Ht.clearRect(0,0,Ai.width,Ai.height),H.y>vt||H.y+H.h<0)return;let at=vt-H.y-H.h;_e.setViewport(H.x,at,H.w,H.h),_e.setScissor(H.x,at,H.w,H.h),_e.setScissorTest(!0),_e.setClearColor(723724,1),zUni(0),_e.clear(),_e.render(t,e),Ht.save(),Ht.beginPath(),Ht.rect(H.x*i,H.y*i,H.w*i,H.h*i),Ht.clip(),e.updateMatrixWorld(),E(1,DIM[0],2,1),Ht.restore()};D(),addEventListener("scroll",D,{passive:!0}),addEventListener("resize",()=>{wt(),D()});return}requestAnimationFrame(ot)}
/*! Bundled license information:

three/build/three.core.js:
three/build/three.module.js:
  (**
   * @license
   * Copyright 2010-2026 Three.js Authors
   * SPDX-License-Identifier: MIT
   *)
*/
