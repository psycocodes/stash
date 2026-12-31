// The arrow on its thread: out of the tunnel, down the page from peg to peg, and into the button in the footer. Recovered from the original bundle, so names are short.
import { K } from "./string.js";
import { CELLS } from "./pose.js";

import { Vector3 as N, BoxGeometry as Ai, WebGLRenderer as il, ACESFilmicToneMapping as Rr, Scene as Zi, PerspectiveCamera as je, Mesh as fe, PlaneGeometry as En, MeshBasicMaterial as Ti, Color as Gt, PMREMGenerator as Fs, DirectionalLight as Er, MeshPhysicalMaterial as Cs, Group as Un, Euler as Fn, Quaternion as sn, InstancedMesh as Ji, CylinderGeometry as $i, TorusGeometry as yr, BufferGeometry as Oe, BufferAttribute as Pe, Curve as an, TubeGeometry as Mr, ShaderMaterial as Le, Matrix4 as se, Vector2 as Rt, Matrix3 as Wt, DoubleSide as _n, CustomBlending as wr, OneFactor as Ds, AddEquation as mi, LatheGeometry as vr, Points as As, OrthographicCamera as Ki, OneMinusSrcAlphaFactor as Ar, FramebufferTexture as Rs, LinearFilter as ke } from "three";

var Vr = new N;

function Tn(i, t, e, n, s, r) {
    let a = 2 * Math.PI * s / 4, o = Math.max(r - 2 * s, 0), l = Math.PI / 4;
    Vr.copy(t), Vr[n] = 0, Vr.normalize();
    let c = .5 * a / (a + o), h = 1 - Vr.angleTo(i) / l;
    return 1 === Math.sign(Vr[e]) ? h * c : o / (a + o) + c + c * (1 - h);
}

var zs = class i extends Ai {
    constructor(t = 1, e = 1, n = 1, s = 2, r = .1) {
        let a = 2 * s + 1;
        if (r = Math.min(t / 2, e / 2, n / 2, r), super(1, 1, 1, a, a, a), this.type = "RoundedBoxGeometry", 
        this.parameters = {
            width: t,
            height: e,
            depth: n,
            segments: s,
            radius: r
        }, 1 === a) return;
        let o = this.toNonIndexed();
        this.index = null, this.attributes.position = o.attributes.position, this.attributes.normal = o.attributes.normal, 
        this.attributes.uv = o.attributes.uv;
        let l = new N, c = new N, h = new N(t, e, n).divideScalar(2).subScalar(r), p = this.attributes.position.array, u = this.attributes.normal.array, f = this.attributes.uv.array, _ = p.length / 6, y = new N, m = .5 / a;
        for (let g = 0, S = 0; g < p.length; g += 3, S += 2) switch (l.fromArray(p, g), 
        c.copy(l), c.x -= Math.sign(c.x) * m, c.y -= Math.sign(c.y) * m, c.z -= Math.sign(c.z) * m, 
        c.normalize(), p[g + 0] = h.x * Math.sign(l.x) + c.x * r, p[g + 1] = h.y * Math.sign(l.y) + c.y * r, 
        p[g + 2] = h.z * Math.sign(l.z) + c.z * r, u[g + 0] = c.x, u[g + 1] = c.y, u[g + 2] = c.z, 
        Math.floor(g / _)) {
          case 0:
            y.set(1, 0, 0), f[S + 0] = Tn(y, c, "z", "y", r, n), f[S + 1] = 1 - Tn(y, c, "y", "z", r, e);
            break;

          case 1:
            y.set(-1, 0, 0), f[S + 0] = 1 - Tn(y, c, "z", "y", r, n), f[S + 1] = 1 - Tn(y, c, "y", "z", r, e);
            break;

          case 2:
            y.set(0, 1, 0), f[S + 0] = 1 - Tn(y, c, "x", "z", r, t), f[S + 1] = Tn(y, c, "z", "x", r, n);
            break;

          case 3:
            y.set(0, -1, 0), f[S + 0] = 1 - Tn(y, c, "x", "z", r, t), f[S + 1] = 1 - Tn(y, c, "z", "x", r, n);
            break;

          case 4:
            y.set(0, 0, 1), f[S + 0] = 1 - Tn(y, c, "x", "y", r, t), f[S + 1] = 1 - Tn(y, c, "y", "x", r, e);
            break;

          case 5:
            y.set(0, 0, -1), f[S + 0] = Tn(y, c, "x", "y", r, t), f[S + 1] = 1 - Tn(y, c, "y", "x", r, e);
        }
    }
    static fromJSON(t) {
        return new i(t.width, t.height, t.depth, t.segments, t.radius);
    }
};

var {$: xe, $$: Bi, s: he, T: al, f: ct, clamp: ce, lerp: ot, smooth: G, RED: Be, INK: is, rest: fd, box: zc, lay: p_, at: ni, still: ln} = K, Qc = CELLS, Hs = document.documentElement, P = 0, Zc = !1, Gr = {}, dl = xe("#gl"), ss = xe("#shade"), vn = ss.getContext("2d"), He = new il({
    canvas: dl,
    alpha: !0,
    antialias: !0
});

He.toneMapping = Rr;

He.toneMappingExposure = 1.05;

var hn = new Zi, rs = new je(40, 1, 10, 9e3), be = 1200;

{
    let i = new Zi, t = (n, s, r, a, o, l, c) => {
        let h = new fe(new En(n, s), new Ti({
            color: new Gt(l).multiplyScalar(c),
            side: 2
        }));
        h.position.set(r, a, o), h.lookAt(0, 0, 0), i.add(h);
    };
    i.background = new Gt("#23252b"), t(7, 3.4, -6, 8, 7, "#ffffff", 8), t(2.2, 12, 11, 1, 5, "#e8eeff", 5.5), 
    t(1.6, 10, -11, 0, 5, "#ffffff", 4), t(5, 1.2, 3, 1.5, 13, "#ffffff", 2.4), t(3, 1.4, -4, -4, 12, "#cfd6e4", 1.5), 
    t(16, 5, 0, -10, 4, "#8f96a3", 1.3), t(9, 9, 0, 3, -13, "#aab2c2", 1.6);
    let e = new Fs(He);
    hn.environment = e.fromScene(i, .045).texture;
}

var jc = new Er("#fff", 2.2);

jc.position.set(-.5, .8, .9);

hn.add(jc);

var nn = {
    uY: {
        value: -9
    },
    uDir: {
        value: 1
    },
    uHot: {
        value: 0
    },
    uSoft: {
        value: 0
    },
    uCut: {
        value: 99
    },
    uF: {
        value: [ .043, .043, .047 ]
    },
    uS: {
        value: [ .17, .17, .18 ]
    }
}, as = i => new Cs({
    color: "#dadde3",
    metalness: 1,
    roughness: .24,
    clearcoat: .5,
    clearcoatRoughness: .25,
    ...i
}), ri = as();

ri.onBeforeCompile = i => {
    Object.assign(i.uniforms, nn), i.vertexShader = i.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vL; varying vec3 vLN;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvL = position; vLN = normal;"), 
    i.fragmentShader = i.fragmentShader.replace("#include <common>", "#include <common>\nvarying vec3 vL; varying vec3 vLN; uniform float uY, uDir, uHot, uSoft, uCut; uniform vec3 uF, uS;").replace("#include <clipping_planes_fragment>", "#include <clipping_planes_fragment>\nif (vL.y > uCut + .12 * sin(vL.x * 23.) * sin(vL.z * 19. + vL.y * 7.)) discard;").replace("#include <dithering_fragment>", "#include <dithering_fragment>\n    float e = uDir * (vL.y - uY) + .05 * sin(vL.x * 9.) ; float br = fract(sin(floor(vL.y * 150.) * 12.99 + floor(vL.x * 2.3) * 4.1) * 43758.5); gl_FragColor.rgb *= .93 + .1 * br; vec3 flat_ = abs(vLN.z) > .7 ? uF : uS;\n    gl_FragColor.rgb = mix(mix(gl_FragColor.rgb, flat_, smoothstep(-.03, .03, e)), flat_, uSoft); gl_FragColor.rgb += vec3(1., .22, .12) * uHot * exp(-e * e * 26.);");
};

var Ui = new Un, Ae = new Un;

Ui.add(Ae);

hn.add(Ui);

Ae.position.y = -3;

var ol = Qc.map(([i, t], e) => {
    let n = i - 2, s = 2.5 - t, r = new zs(1, 1, 1, 4, .07);
    {
        let l = r.attributes.position, c = r.attributes.normal;
        for (let h = 0; h < l.count; h++) {
            let p = c.getX(h) + .5 * l.getX(h), u = c.getY(h) + .5 * l.getY(h), f = c.getZ(h) + .5 * l.getZ(h), _ = Math.hypot(p, u, f);
            c.setXYZ(h, p / _, u / _, f / _);
        }
    }
    r.translate(n, s, 0);
    let a = new fe(r, ri), o = l => {
        let c = 43758.5 * Math.sin(91.7 * e + 37.3 * l);
        return c - Math.floor(c) - .5;
    };
    return a.matrixAutoUpdate = !1, a.userData = {
        c: new N(n, s, 0),
        o: new N(.95 * n, .6 * s, 1.5 * o(1)),
        r: new Fn(.9 * o(2), 1.3 * o(3), .7 * o(4))
    }, Ae.add(a), a;
}), cd = K.arrow.V, hd = K.arrow.real, g_ = [ ...new Set(K.arrow.F.flatMap(i => i.k.filter((t, e) => !i.e[e]))) ].map(i => i.split("_").map(Number)), Je = [ ...hd, ...g_ ].map(([i, t], e) => {
    let n = new N(...cd[i]), s = new N(...cd[t]);
    return {
        m: n.clone().add(s).multiplyScalar(.5),
        q: (new sn).setFromUnitVectors(new N(0, 1, 0), s.clone().sub(n).normalize()),
        thin: e >= hd.length,
        out: n.clone().add(s).multiplyScalar(.5).setY(0).normalize()
    };
}), $c = Je.map((i, t) => t).filter(i => !Je[i].thin).sort((i, t) => Je[t].m.y - Je[i].m.y || Math.atan2(Je[i].m.z, Je[i].m.x) - Math.atan2(Je[t].m.z, Je[t].m.x));

$c.forEach((i, t) => Je[i].n = t);

var yn = new Ji(new $i(1, 1, 1, 7), new Ti({
    color: "#fff",
    toneMapped: !1
}), Je.length);

yn.frustumCulled = !1;

Ae.add(yn);

var Vs = new Gt(is), Wr = (new Gt(Be), new Gt("#77767a"));

new Gt;

Je.forEach((i, t) => yn.setColorAt(t, i.thin ? Wr : Vs));

var Ws = new fe(new yr(.34, .085, 14, 40), as({
    roughness: .2
}));

Ws.position.y = 3.3;

Ae.add(Ws);

var Xr = (() => {
    let i = new Oe, t = new Float32Array(3168), e = new Float32Array(1056);
    i.setAttribute("position", new Pe(t, 3)), i.setAttribute("normal", new Pe(new Float32Array(3168), 3)), 
    i.setAttribute("aR", new Pe(e, 1));
    let n = as();
    n.onBeforeCompile = r => {
        r.vertexShader = r.vertexShader.replace("#include <common>", "#include <common>\nattribute float aR; varying float vR;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvR = aR;"), 
        r.fragmentShader = r.fragmentShader.replace("#include <common>", "#include <common>\nvarying float vR;").replace("#include <dithering_fragment>", "#include <dithering_fragment>\ngl_FragColor.rgb = mix(gl_FragColor.rgb, vec3(.831,.165,.118), vR);");
    };
    let s = new fe(i, n);
    return s.frustumCulled = !1, Ae.add(s), s;
})();

var pd = [ 0, 1, 2, 4, 6, 3, 6, 9, 8, 5, 8, 7 ], Fi = new Ji(new $i(1, 1, 1, 9), new Ti({
    color: Be,
    toneMapped: !1
}), pd.length + 1);

Fi.frustumCulled = !1;

Ae.add(Fi);

var qr = new fe(new Mr(new class extends an {
    getPoint(t, e = new N) {
        return e.copy((i => {
            let t = Math.min(1, i / .93), e = ce((i - .93) / .07), n = .52 + 6 * i * 6.2832, s = .565 / Math.pow(Math.pow(Math.abs(Math.cos(n)), 7) + Math.pow(Math.abs(Math.sin(n)), 7), 1 / 7), r = ot(s, .02, e);
            return new N(Math.cos(n) * r, ot(.35, 3.05, t) + .06 * e, Math.sin(n) * r);
        })(t));
    }
    getPointAt(t, e) {
        return this.getPoint(t, e);
    }
    getTangentAt(t, e) {
        return this.getTangent(t, e);
    }
}, 900, .05, 7, !1), new Cs({
    color: Be,
    roughness: .55,
    clearcoat: .3
}));

qr.frustumCulled = !1;

Ae.add(qr);

Array.from({
    length: 340
}, (i, t) => {
    let e = n => {
        let s = 43758.5453 * Math.sin(12.9898 * t + 78.233 * n);
        return s - Math.floor(s);
    };
    return {
        a: 6.2832 * e(1),
        z: .62 + e(2) * e(2) * 4.6,
        side: e(3) < .5 ? -1 : 1,
        bow: .3 + .7 * e(4)
    };
}).sort((i, t) => t.z - i.z);

var Oi = new fe(new En(2, 2), new Le({
    transparent: !0,
    depthTest: !1,
    depthWrite: !1,
    uniforms: {
        inv: {
            value: new se
        },
        uR: {
            value: new Rt
        },
        uC: {
            value: 1
        },
        m: {
            value: 0
        },
        h: {
            value: 0
        },
        a: {
            value: 1
        },
        rt: {
            value: .04
        },
        t: {
            value: 0
        },
        px: {
            value: .01
        },
        rot: {
            value: new Wt
        }
    },
    vertexShader: "void main(){gl_Position=vec4(position.xy,0.,1.);}",
    fragmentShader: "precision highp float; uniform mat4 inv; uniform vec2 uR; uniform float uC,m,h,a,rt,t,px; uniform mat3 rot;\n  float bx(vec3 p, vec3 b, float r){ vec3 q=abs(p)-b+r; return length(max(q,0.))+min(max(q.x,max(q.y,q.z)),0.)-r; }\n  float sm(float x, float y, float k){ float e=max(k-abs(x-y),0.)/k; return min(x,y)-e*e*k*.25; }\n  float arrow(vec3 p){ float r=mix(.07,.34,smoothstep(0.,.55,m)), k=mix(.012,.75,smoothstep(0.,.6,m)); vec3 q=vec3(abs(p.x),p.yz); float sag=m*1.1; vec3 b=vec3(.5);\n    float d=bx(p-vec3(0.,1.5,0.),vec3(.5,1.5,.5),r); d=sm(d,bx(p-vec3(0.,-1.5,0.),vec3(.5,1.5,.5),r),k); d=sm(d,bx(q-vec3(1.*(1.-m*.35),-1.5-sag*.3,0.),b,r),k); d=sm(d,bx(q-vec3(2.*(1.-m*.5),-.5-sag,0.),b,r),k); return d; }\n  float map(vec3 p){ float w=sin(p.y*2.3+t*2.1)*.05*m; vec3 q=p+vec3(w,0.,w*.6); float b=(length((q-vec3(0.,-1.35,0.))*vec3(1.,.8-.12*sin(t*1.7)*m,1.))-1.42); float d=mix(arrow(q),b,smoothstep(.25,1.,m));\n    if(h>.01){ float y0=-.6, y=p.y, top=3.+h, c=mix(.9,1.5,clamp(h/8.,0.,1.)); float r=rt+.62*exp(-max(0.,y-y0)*c)+.42*exp(-max(0.,top-y)*c*1.3)*(1.-clamp(h/9.,0.,1.)); float s=length(p.xz)-r; s=max(s,max(y-top,y0-y)); d=sm(d,s,.02+.5*clamp(h,0.,1.)*max(m,.1)); } return d; }\n  float card(vec3 d, vec3 c, float s, float e){ return smoothstep(s-e,s+e,dot(d,normalize(c))); }\n  vec3 sky(vec3 d){ vec3 c=mix(vec3(.10,.11,.13),vec3(.34,.36,.41),smoothstep(-.1,-1.,d.y))+vec3(.22,.24,.28)*smoothstep(-.1,.9,d.y); c+=vec3(1.55)*card(d,vec3(-.55,.75,.6),.82,.09); c+=vec3(.8,.86,1.)*card(d*vec3(1.,.35,1.),vec3(1.,.05,.45),.87,.07); c+=vec3(.75)*card(d*vec3(1.,.3,1.),vec3(-1.,0.,.35),.93,.03); c+=vec3(.35)*card(d,vec3(.2,.1,1.),.95,.04); return c; }\n  void main(){ vec2 s=(gl_FragCoord.xy-.5*uR); vec3 ro=(inv*vec4(0.,0.,uC,1.)).xyz, rd=normalize((inv*vec4(s,0.,1.)).xyz-ro); vec3 lo=vec3(-3.4,-4.6,-2.4), hi=vec3(3.4,3.2+h,2.4), i0=(lo-ro)/rd, i1=(hi-ro)/rd; vec3 mn=min(i0,i1), mx=max(i0,i1); float n=max(max(mn.x,mn.y),mn.z), f=min(min(mx.x,mx.y),mx.z); if(n>f||f<0.) discard;\n    float T=max(n,0.), near=1e3, d=0.; bool hit=false; for(int i=0;i<84;i++){ d=map(ro+rd*T); near=min(near,d); if(d<.0016){hit=true;break;} T+=d*.8; if(T>f) break; } float cov=hit?1.:1.-smoothstep(0.,px*1.3,near); if(cov<.01) discard; vec3 p=ro+rd*T; vec2 e=vec2(.004,0.); vec3 N=normalize(vec3(map(p+e.xyy)-map(p-e.xyy),map(p+e.yxy)-map(p-e.yxy),map(p+e.yyx)-map(p-e.yyx)));\n    vec3 lc=vec3(p.x-floor(p.x+.5),fract(p.y)-.5,p.z); N=normalize(N+lc*.5*(1.-smoothstep(0.,.5,m))*step(p.y,3.02)); vec3 R=rot*reflect(rd,N); float fr=pow(1.-max(0.,dot(-rd,N)),4.); vec3 c=sky(normalize(R))*(.82+.5*fr); float thin=smoothstep(.5,rt*1.6+.03,length(p.xz))*step(-.4,p.y)*smoothstep(.5,2.,h); vec3 red=vec3(.831,.165,.118); c=mix(pow(c,vec3(.8)),red*(.9+.5*c),thin); if(!hit) c=mix(c,red,step(.6,thin)); gl_FragColor=vec4(c,cov*a); }"
}));

Oi.frustumCulled = !1;

Oi.renderOrder = 9;

hn.add(Oi);

var ks = (() => {
    let i = new Oe, t = (s, r) => i.setAttribute(s, new Pe(new Float32Array(3040 * r), r));
    t("position", 3), t("aA", 2), t("aB", 2), t("aW", 2);
    let e = [];
    for (let s = 0; s < 760; s++) e.push(4 * s, 4 * s + 1, 4 * s + 2, 4 * s, 4 * s + 2, 4 * s + 3);
    i.setIndex(e);
    let n = new fe(i, new Le({
        side: _n,
        transparent: !0,
        depthTest: !1,
        depthWrite: !1,
        blending: wr,
        blendSrc: Ds,
        blendDst: Ds,
        blendEquation: mi,
        uniforms: {
            uR: {
                value: new Rt
            }
        },
        vertexShader: "attribute vec2 aA,aB,aW; uniform vec2 uR; varying vec2 vP,vA,vB,vW; void main(){vP=position.xy;vA=aA;vB=aB;vW=aW;gl_Position=vec4(position.x/uR.x*2.-1.,1.-position.y/uR.y*2.,0.,1.);}",
        fragmentShader: "precision highp float; varying vec2 vP,vA,vB,vW; void main(){vec2 d=vB-vA; float q=dot(vP-vA,d)/max(dot(d,d),1e-4); if(vW.y<0.&&(q<0.||q>1.)) discard; float k=abs(vW.y), h=clamp(q,0.,1.); float x=length(vP-vA-d*h)/vW.x; float fall=1.-smoothstep(.55,1.,x); float i=(exp(-x*x*46.)*.3+.15/(1.+x*x*22.))*fall*k; vec3 c=vec3(1.,.17,.07)*i+vec3(1.,.86,.78)*exp(-x*x*620.)*.75*k; gl_FragColor=vec4(c,max(c.r,max(c.g,c.b)));}"
    }));
    return n.frustumCulled = !1, n.renderOrder = 20, n.n = 0, n.line = (s, r, a, o) => {
        if (n.n >= 760) return;
        let l = Math.hypot(r[0] - s[0], r[1] - s[1]) || 1, c = (r[0] - s[0]) / l * a, h = (r[1] - s[1]) / l * a, p = i.attributes, u = 4 * n.n++;
        [ [ s, -1, -1 ], [ r, 1, -1 ], [ r, 1, 1 ], [ s, -1, 1 ] ].forEach(([f, _, y], m) => {
            p.position.setXYZ(u + m, f[0] + c * _ - h * y, f[1] + h * _ + c * y, 0), p.aA.setXY(u + m, s[0], s[1]), 
            p.aB.setXY(u + m, r[0], r[1]), p.aW.setXY(u + m, a, o);
        });
    }, n.flush = () => {
        i.setDrawRange(0, 6 * n.n);
        for (let s in i.attributes) i.attributes[s].needsUpdate = !0;
        n.visible = n.n > 0, n.material.uniforms.uR.value.set(he.W, he.H), n.n = 0;
    }, hn.add(n), n;
})(), xi = new Un;

{
    [ [ .16, -.16 ], [ .86, -.16 ], [ 1, -.2 ], [ 1, -.13 ], [ .9, -.03 ], [ .9, .03 ], [ 1, .13 ], [ 1, .2 ], [ .86, .16 ], [ .16, .16 ] ].map(n => new Rt(n[0], n[1]));
    let t = new fe(new vr([ [ .72, -.13 ], [ .86, -.16 ], [ 1, -.2 ], [ 1.01, -.12 ], [ .9, -.03 ], [ .9, .03 ], [ 1.01, .12 ], [ 1, .2 ], [ .86, .16 ], [ .72, .13 ], [ .72, -.13 ] ].map(n => new Rt(n[0], n[1])), 72), as());
    t.rotation.x = Math.PI / 2, xi.add(t);
    let e = new fe(new $i(.2, .2, .44, 32), as());
    e.rotation.x = Math.PI / 2, xi.add(e);
    for (let n = 0; n < 5; n++) {
        let s = new fe(new zs(.13, .62, .16, 2, .04), as()), r = n / 5 * 6.2832;
        s.position.set(.47 * Math.sin(r), .47 * Math.cos(r), 0), s.rotation.z = -r, xi.add(s);
    }
}

hn.add(xi);

(() => {
    let i = [];
    for (let t = 0; t < 18; t++) {
        let e = 3 - (t + .5) / 3, n = [];
        for (let s = 0; s < 15; s++) {
            let r = (s + .5) / 3 - 2.5;
            Qc.some(([a, o]) => Math.abs(r - (a - 2)) < .5 && Math.abs(e - (2.5 - o)) < .5) && n.push([ r, e ]);
        }
        i.push(...t % 2 ? n.reverse() : n);
    }
})();

var qs = new fe(new En(1, 1, 420, 150), new Le({
    side: _n,
    transparent: !0,
    uniforms: {
        tip: {
            value: new N
        },
        rm: {
            value: 0
        },
        ht: {
            value: 0
        },
        u0: {
            value: 700
        },
        t: {
            value: 0
        },
        tw: {
            value: 0
        },
        pl: {
            value: .3
        },
        hair: {
            value: 1.35
        },
        bil: {
            value: 1
        },
        flat_: {
            value: 0
        }
    },
    vertexShader: "uniform vec3 tip; uniform float rm,ht,u0,t,tw,pl,hair,bil; varying vec3 vN,vP; varying float vH;\n  vec3 P(float u, float v){ float h=pow(v,1.35)*ht, k=h/u0, th=u*6.2831853+tw*k; float loose=smoothstep(.0,.35,k); float w=sin(k*5.2-t*.8)*.5+sin(k*3.1+t*.5+2.)*.5; float R=rm*pow(k,1.28)*(1.+.13*w*loose*bil);\n    float f=sin(th*8.+1.7*sin(k*3.4-t*.7)+k*1.6)*.55+sin(th*15.-1.2*sin(k*4.6-t*.9)+1.)*.26+sin(th*3.+t*.35+k*2.)*.4; R=R*(1.+pl*f)+hair; vec3 q=vec3(cos(th)*R,h,sin(th)*R*.62); q.x+=bil*loose*k*u0*.13*sin(k*2.6-t*.75); q.z+=bil*loose*k*u0*.08*cos(k*2.2-t*.6); return q; }\n  void main(){ float u=uv.x, v=uv.y; vec3 p=P(u,v), a=P(u+.0012,v)-p, b=P(u,v+.004)-p; vN=normalMatrix*normalize(cross(a,b)); vH=pow(v,1.35)*ht/u0; vec4 m=modelViewMatrix*vec4(p+tip,1.); vP=m.xyz; gl_Position=projectionMatrix*m; }",
    fragmentShader: "precision highp float; varying vec3 vN,vP; varying float vH; uniform float flat_;\n  void main(){ vec3 N=normalize(vN), V=normalize(-vP); if(dot(N,V)<0.) N=-N; vec3 L1=normalize(vec3(-.55,.62,.75)), L2=normalize(vec3(.9,.1,.35)); float d=max(dot(N,L1),0.), d2=max(dot(N,L2),0.), nv=max(dot(N,V),0.); vec3 H1=normalize(L1+V), H2=normalize(L2+V); float s1=pow(max(dot(N,H1),0.),34.), b1=pow(max(dot(N,H1),0.),7.), s2=pow(max(dot(N,H2),0.),16.); float rim=pow(1.-nv,2.6);\n    vec3 c=vec3(.075,.004,.004)+vec3(.60,.045,.03)*d*d*1.05+vec3(.30,.02,.02)*d2*.7; c+=vec3(1.,.27,.18)*b1*.34+vec3(1.,.78,.70)*s1*.62+vec3(1.,.36,.25)*s2*.22+vec3(.75,.06,.04)*rim*.38; c=c/(c*.28+.86); c=pow(c,vec3(.86)); c=mix(c,vec3(.831,.165,.118),flat_); gl_FragColor=vec4(c,1.); }"
}));

qs.frustumCulled = !1;

qs.visible = !1;

hn.add(qs);

var Vc = innerWidth < 760 ? 15e3 : 3e4, Hc = (() => {
    let i = new Oe, t = new Float32Array(3 * Vc), e = new Float32Array(4 * Vc), n = 7, s = () => (n = 16807 * n % 2147483647) / 2147483647;
    for (let a = 0; a < Vc; a++) {
        let [o, l] = Qc[10 * s() | 0], c = o - 2, h = 2.5 - l, p = 6 * s() | 0, u = s() - .5, f = s() - .5, _ = p < 2 ? [ p ? .5 : -.5, u, f ] : p < 4 ? [ u, 2 === p ? .5 : -.5, f ] : [ u, f, 4 === p ? .5 : -.5 ];
        t.set([ c + _[0], h + _[1], _[2] ], 3 * a), e.set([ s(), s(), s(), s() ], 4 * a);
    }
    i.setAttribute("position", new Pe(t, 3)), i.setAttribute("aS", new Pe(e, 4));
    let r = new As(i, new Le({
        transparent: !0,
        depthWrite: !1,
        depthTest: !1,
        uniforms: {
            mb: {
                value: new se
            },
            p: {
                value: 0
            },
            t: {
                value: 0
            },
            wh: {
                value: new Rt
            },
            tail: {
                value: new N
            },
            dpr: {
                value: 1
            },
            al: {
                value: 1
            }
        },
        vertexShader: "attribute vec4 aS; uniform mat4 mb; uniform float p,t,dpr,al; uniform vec2 wh; uniform vec3 tail; varying vec4 vC;\n    float ss(float a,float b,float x){x=clamp((x-a)/(b-a),0.,1.);return x*x*(3.-2.*x);}\n    void main(){ vec3 home=(mb*vec4(position,1.)).xyz; float w0=.13+(3.-position.y)/6.*.2+aS.w*.05, rel=ss(w0,w0+.3,p); bool th=aS.z<.86; float s=aS.x, c0=th?.66+aS.y*.26:.8+(position.y+3.)/6.*.2, con=ss(c0,c0+.26,p);\n      float tt=t*.16+p*2.1, a=s*6.2831853+tt*1.2; float W=min(wh.x,wh.y*1.7), H=wh.y; vec3 F=vec3(sin(a)*.40*W, sin(a*2.+.7+tt*.5)*.17*H+.02*H, cos(a)*.30*W-60.);\n      float fat=mix(.018,.12,pow(.5+.5*sin(s*18.85+tt*2.4),2.))*W; vec3 g=vec3(aS.y-.5,aS.z-.5,aS.w-.5)*2.; g*=.35+.65*length(g); F+=g*fat; F+=vec3(sin(F.y*.011+tt*2.),sin(F.z*.012+tt*1.7+1.),sin(F.x*.009+tt*1.9))*W*.045; F.y+=sin(F.x*.006+tt*3.)*.05*H;\n      vec3 T=th?vec3(tail.x+(aS.w-.5)*1.6,tail.y+aS.y*1.15*H,tail.z):home; float swirl=(1.-con)*con*4.; vec3 q=mix(home,F,rel); vec3 r=mix(q,T,con); r.x+=sin(aS.y*20.+tt*6.)*swirl*.03*W*(th?1.:.3); vec4 e=viewMatrix*vec4(r,1.); gl_Position=projectionMatrix*e; float near=1200./max(200.,-e.z); gl_PointSize=dpr*mix(mix(1.5,1.1+aS.w*1.9,rel),1.9,con)*clamp(near,.6,1.7);\n      vec3 ink=vec3(.945,.937,.918), red=vec3(.831,.165,.118); float lit=.55+.45*sin(a*2.+tt*3.); vec3 col=mix(ink*mix(1.,.55+.45*lit,rel),mix(ink,red,smoothstep(.12,.15,fract(s*7.3+aS.w))*0.+step(.86,aS.w)),rel*(1.-con)); col=mix(col,th?red:vec3(.8,.82,.86),con); vC=vec4(col,al*ss(w0-.03,w0+.02,p)*mix(1.,.9,rel)); }",
        fragmentShader: "precision mediump float; varying vec4 vC; void main(){ float d=length(gl_PointCoord-.5); float a=vC.a*(1.-smoothstep(.32,.5,d)); gl_FragColor=vec4(vC.rgb,a); }"
    }));
    return r.frustumCulled = !1, r.visible = !1, r.renderOrder = 5, hn.add(r), r;
})(), vd = new Zi, th = (new Ki(-1, 1, 1, -1, 0, 1), new fe(new En(2, 2), new Le({
    transparent: !0,
    depthTest: !1,
    blending: wr,
    blendSrc: Ds,
    blendDst: Ar,
    uniforms: {
        A: {
            value: null
        },
        B: {
            value: null
        },
        wh: {
            value: new Rt
        },
        dpr: {
            value: 1
        },
        yw: {
            value: 0
        },
        rot: {
            value: 0
        },
        rip: {
            value: 1
        },
        on: {
            value: 0
        },
        ref: {
            value: 0
        },
        top: {
            value: 1
        },
        t: {
            value: 0
        },
        tail: {
            value: new Rt
        },
        hair: {
            value: 1.35
        },
        wet: {
            value: 1
        }
    },
    vertexShader: "void main(){gl_Position=vec4(position.xy,0.,1.);}",
    fragmentShader: "precision highp float; uniform sampler2D A,B; uniform vec2 wh,tail; uniform float dpr,yw,rot,rip,on,ref,top,t,hair,wet;\n  float n2(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);vec4 h=fract(sin(vec4(dot(i,vec2(127.1,311.7)),dot(i+vec2(1,0),vec2(127.1,311.7)),dot(i+vec2(0,1),vec2(127.1,311.7)),dot(i+vec2(1,1),vec2(127.1,311.7))))*43758.5453);return mix(mix(h.x,h.y,f.x),mix(h.z,h.w,f.x),f.y);}\n  vec4 tx(sampler2D s, vec2 q){ vec2 u=vec2(q.x/wh.x,1.-q.y/wh.y); if(u.x<0.||u.x>1.||u.y<0.||u.y>1.) return vec4(0.); return texture2D(s,u); }\n  void main(){ vec2 px=vec2(gl_FragCoord.x,wh.y*dpr-gl_FragCoord.y)/dpr, pv=vec2(tail.x,yw), d=px-pv; float c=cos(rot), s=sin(rot); vec2 q=vec2(c*d.x+s*d.y,-s*d.x+c*d.y); vec4 o=vec4(0.);\n    if(q.y<0.){ vec4 a=tx(A,pv+q); o=a*top; }\n    else { float k=q.y/wh.y, per=1./(k+.05); float w=(n2(vec2(q.x*.011+t*.10,per*5.+t*.55))-.5)*2.+(n2(vec2(q.x*.03-t*.2,per*13.-t*.9))-.5)*.9; float amp=rip*(1.5+k*30.); vec2 m=pv+vec2(-(q.x+w*amp),-q.y+w*amp*.35); vec4 b=tx(B,m); float dx=abs(m.x-tail.x), line=(1.-smoothstep(hair-.5,hair+.6,dx))*step(m.y,tail.y+2.); vec3 red=vec3(.831,.165,.118); b=mix(b,vec4(red,1.),line*(1.-b.a)); float dim=mix(1.,.92-.22*smoothstep(0.,.6,k),wet); o=b*dim*ref; float glint=pow(max(0.,w*.5+.5),9.)*exp(-abs(q.x)/(wh.x*.24))*exp(-k*3.6)*.5*wet*on; o+=vec4(vec3(.72,.76,.84)*glint,glint*.9)*(1.-o.a); }\n    float ln=exp(-abs(q.y)*1.6)*exp(-pow(abs(q.x)/(wh.x*.34),2.)*2.)*.55*on*wet; o+=vec4(vec3(.85,.88,.94)*ln,ln)*(1.-o.a); gl_FragColor=o; }"
})));

th.frustumCulled = !1;

vd.add(th);

var An = new Ji(new zs(1, 1, 1, 3, .07), as({
    roughness: .22
}), 190);

{
    let i = An.geometry.attributes.normal, t = An.geometry.attributes.position;
    for (let e = 0; e < t.count; e++) {
        let n = i.getX(e) + .5 * t.getX(e), s = i.getY(e) + .5 * t.getY(e), r = i.getZ(e) + .5 * t.getZ(e), a = Math.hypot(n, s, r);
        i.setXYZ(e, n / a, s / a, r / a);
    }
}

An.frustumCulled = !1;

Ae.add(An);

var yd = new Gt("#ffffff");

new Gt("#ff3a24");

for (let i = 0; i < 190; i++) An.setColorAt(i, yd);

var vi = new fe(new En(2, 2), new Le({
    transparent: !0,
    depthTest: !1,
    depthWrite: !1,
    uniforms: {
        inv: {
            value: new se
        },
        uR: {
            value: new Rt
        },
        uC: {
            value: 1
        },
        a: {
            value: 1
        },
        px: {
            value: .01
        },
        rot: {
            value: new Wt
        },
        fil: {
            value: 0
        },
        fr: {
            value: .1
        }
    },
    vertexShader: "void main(){gl_Position=vec4(position.xy,0.,1.);}",
    fragmentShader: "precision highp float; uniform mat4 inv; uniform vec2 uR; uniform float uC,a,px,fil,fr; uniform mat3 rot;\n  float bx(vec3 p, vec3 b){ const float r=.085; vec3 q=abs(p)-b+r; return length(max(q,0.))+min(max(q.x,max(q.y,q.z)),0.)-r; }\n  float map(vec3 p){ vec3 b=vec3(.5), q=vec3(abs(p.x),p.yz); float d=bx(p,vec3(.5,3.,.5)); d=min(d,bx(q-vec3(1.,-1.5,0.),b)); d=min(d,bx(q-vec3(2.,-.5,0.),b)); return d; }\n  vec3 nrm(vec3 p){ vec2 e=vec2(.004,0.); vec3 N=normalize(vec3(map(p+e.xyy)-map(p-e.xyy),map(p+e.yxy)-map(p-e.yxy),map(p+e.yyx)-map(p-e.yyx))); vec3 lc=vec3(p.x-floor(p.x+.5),fract(p.y)-.5,p.z); return normalize(N+lc*.42); }\n  float card(vec3 d, vec3 c, float s, float e){ return smoothstep(s-e,s+e,dot(d,normalize(c))); }\n  vec3 sky(vec3 d){ vec3 c=vec3(.05,.055,.065)+vec3(.16,.18,.22)*smoothstep(-.3,.9,d.y)+vec3(.10,.11,.13)*smoothstep(.2,-1.,d.y); c+=vec3(1.7)*card(d,vec3(-.5,.8,.5),.87,.035); c+=vec3(.75,.84,1.)*card(d*vec3(1.,.28,1.),vec3(1.,.05,.35),.93,.02)*1.15; c+=vec3(.8)*card(d*vec3(1.,.25,1.),vec3(-1.,0.,.3),.95,.015); c+=vec3(.35,.4,.5)*card(d,vec3(.1,-1.,.2),.8,.1); return c; }\n  vec2 core(vec3 o, vec3 d, float L){ vec2 k=d.xz; float t=clamp(-dot(o.xz,k)/max(dot(k,k),1e-4),0.,L); vec3 q=o+d*t; return vec2(length(q.xz),q.y); }\n  vec3 heat(vec2 c){ float up=-3.05+fil*6.2; float on=smoothstep(up+.12,up-.12,c.y); float g=c.x/fr; return (vec3(1.,.20,.11)*exp(-g*g*.9)*1.5+vec3(1.,.62,.5)*exp(-g*g*7.)*.7+vec3(.85,.07,.03)*exp(-c.x*4.5)*.34)*on; }\n  void main(){ vec2 s=(gl_FragCoord.xy-.5*uR); vec3 ro=(inv*vec4(0.,0.,uC,1.)).xyz, rd=normalize((inv*vec4(s,0.,1.)).xyz-ro); vec3 lo=vec3(-2.7,-3.2,-.75), hi=vec3(2.7,3.2,.75), i0=(lo-ro)/rd, i1=(hi-ro)/rd; vec3 mn=min(i0,i1), mx=max(i0,i1); float n=max(max(mn.x,mn.y),mn.z), f=min(min(mx.x,mx.y),mx.z); if(n>f||f<0.) discard;\n    float T=max(n,0.), near=1e3, d=0.; bool hit=false; for(int i=0;i<64;i++){ d=map(ro+rd*T); near=min(near,d); if(d<.0015){hit=true;break;} T+=d; if(T>f) break; } float cov=hit?1.:1.-smoothstep(0.,px*1.3,near); if(cov<.01) discard; vec3 p=ro+rd*T, N=nrm(p), c; float nv=max(dot(-rd,N),0.), F=.05+.95*pow(1.-nv,4.); vec3 refl=sky(normalize(rot*reflect(rd,N)))*F*1.25;\n    vec3 D=refract(rd,N,1./1.48), o=p-N*.02, acc=vec3(0.), th=vec3(1.); for(int b=0;b<3;b++){ float t=.02; for(int i=0;i<26;i++){ float e=-map(o+D*t); if(e<.002) break; t+=max(e,.004); } vec3 q=o+D*t; acc+=th*heat(core(o,D,t)); th*=exp(-t*vec3(.20,.13,.09)); vec3 M=-nrm(q); vec3 E=refract(D,M,1.48); if(dot(E,E)>.01){ acc+=th*sky(normalize(rot*E))*.95; float k=pow(1.-max(dot(-D,M),0.),3.); th*=.12+.6*k; } D=reflect(D,M); o=q+M*.02; }\n    float edge=smoothstep(.62,.05,nv); c=refl*1.35+acc+vec3(.75,.82,.92)*edge*.42; vec3 lc=vec3(p.x-floor(p.x+.5),fract(p.y)-.5,p.z); float seam=smoothstep(.485,.5,abs(lc.y))*step(abs(p.y),2.96); c+=vec3(.7,.76,.85)*seam*.3; c=c/(1.+c*.22); c=pow(c,vec3(.8)); gl_FragColor=vec4(c,cov*a); }"
}));

vi.frustumCulled = !1;

vi.visible = !1;

vi.renderOrder = 9;

hn.add(vi);

var Wc = innerWidth < 760 ? 150 : 300, Xc = (() => {
    let i = new Oe, t = 60 * Wc, e = new Float32Array(3 * t), n = new Float32Array(4 * t), s = a => {
        let o = 43758.5453 * Math.sin(12.9898 * a);
        return o - Math.floor(o);
    };
    for (let a = 0, o = 0; a < 60; a++) for (let l = 0; l < Wc; l++, o++) e.set([ a, l / Wc * 6.2831853, 0 ], 3 * o), 
    n.set([ s(o + 1), s(o + 7.7), s(1.7 * o + 3), a % 2 == 0 && l % 5 == 0 ? 1 : 0 ], 4 * o);
    i.setAttribute("position", new Pe(e, 3)), i.setAttribute("aS", new Pe(n, 4));
    let r = new As(i, new Le({
        transparent: !0,
        depthWrite: !1,
        uniforms: {
            p: {
                value: 0
            },
            t: {
                value: 0
            },
            wh: {
                value: new Rt
            },
            cz: {
                value: 1
            },
            ctr: {
                value: new N
            },
            tail: {
                value: new N
            },
            unit: {
                value: 30
            },
            dpr: {
                value: 1
            },
            al: {
                value: 1
            }
        },
        vertexShader: "attribute vec4 aS; uniform float p,t,cz,unit,dpr,al; uniform vec2 wh; uniform vec3 ctr,tail; varying vec4 vC;\n    float ss(float a,float b,float x){x=clamp((x-a)/(b-a),0.,1.);return x*x*(3.-2.*x);}\n    void main(){ float j=position.x/60., tilt=ss(.12,.62,p), fall=ss(.80+.16*j,1.12+.12*j,p); float W=min(wh.x,wh.y*1.75), R0=wh.y*.5, Rd=unit*2.9+pow(j,1.15)*W*.40, R=mix(R0,Rd,tilt)+ (aS.x-.5)*mix(0.,W*.013,tilt); float z0=cz*(1.-(.32+j*7.6)); vec3 c0=vec3(0.,-.03*wh.y,z0), C=mix(c0,ctr,tilt);\n      float kep=pow(Rd/(unit*2.9),-1.5); float a=position.y+aS.z*tilt*.6+tilt*(t*.55*kep+p*5.5*kep)+fall*fall*9.; R*=pow(1.-fall,1.5); float al_=tilt*1.27, ro=-tilt*.20; vec3 q=vec3(cos(a)*R,sin(a)*R,(aS.y-.5)*mix(0.,W*.006,tilt)); q=vec3(q.x,q.y*cos(al_)-q.z*sin(al_),q.y*sin(al_)+q.z*cos(al_)); q=vec3(q.x*cos(ro)-q.y*sin(ro),q.x*sin(ro)+q.y*cos(ro),q.z); vec3 w=C+q; vec3 jet=vec3(tail.x+(aS.x-.5)*1.4,tail.y+aS.y*1.15*wh.y,tail.z); float up=ss(.45,1.,fall); w=mix(w,jet,up*up);\n      vec4 e=viewMatrix*vec4(w,1.); gl_Position=projectionMatrix*e; float near=cz/max(60.,-e.z); gl_PointSize=dpr*clamp(mix(2.5,mix(1.25,2.1,aS.z*aS.z),tilt)*mix(near,near*near,tilt),.7,6.); float inn=1.-ss(0.,.62,j); vec3 ink=vec3(.945,.937,.918), red=vec3(.831,.165,.118), hot=vec3(1.,.55,.40); vec3 col=mix(ink,mix(mix(ink*.72,red,inn*.92+.08),hot,pow(inn,5.)*.7),tilt); col=mix(col,red,ss(.2,.8,fall)); float gapj=1.-.75*exp(-pow((j-.55)*26.,2.))-.5*exp(-pow((j-.30)*34.,2.)); float dens=mix(aS.w,1.,ss(.15,.5,p)); float far=clamp((9.-(1.-e.z/cz*0.-w.z/cz))*.2,.0,1.); vC=vec4(col,al*dens*mix(clamp((8.4-(.32+j*7.6))/3.,0.,1.)*.95,(.35+.65*aS.x)*gapj*(.75+.45*inn),tilt)*ss(.03,.12,p)); }",
        fragmentShader: "precision mediump float; varying vec4 vC; void main(){ float d=length(gl_PointCoord-.5); float a=vC.a*(1.-smoothstep(.34,.5,d)); if(a<.01) discard; gl_FragColor=vec4(vC.rgb,a); }"
    }));
    return r.frustumCulled = !1, r.visible = !1, r.renderOrder = 6, hn.add(r), r;
})(), os = new fe(new En(2, 2), new Le({
    transparent: !0,
    depthTest: !1,
    depthWrite: !1,
    uniforms: {
        wh: {
            value: new Rt
        },
        dpr: {
            value: 1
        },
        tail: {
            value: new Rt
        },
        t: {
            value: 0
        },
        grow: {
            value: 0
        },
        sp: {
            value: 1
        },
        al: {
            value: 1
        },
        hair: {
            value: 1.35
        }
    },
    vertexShader: "void main(){gl_Position=vec4(position.xy,0.,1.);}",
    fragmentShader: "precision highp float; uniform vec2 wh,tail; uniform float dpr,t,grow,sp,al,hair;\n  float h2(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);} float ns(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*f*(f*(f*6.-15.)+10.);return mix(mix(h2(i),h2(i+vec2(1,0)),f.x),mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x),f.y);} mat2 m2=mat2(.8,.6,-.6,.8); float fb(vec2 p){float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*ns(p);p=m2*p*2.03+7.1;a*=.5;}return s;}\n  void main(){ vec2 px=vec2(gl_FragCoord.x,wh.y*dpr-gl_FragCoord.y)/dpr; float U=wh.y*.62; vec2 q=vec2(px.x-tail.x,tail.y-px.y)/U; if(q.y<-.03) discard; float h=max(q.y,0.), w=(.012+.62*pow(h,.82)*min(1.,wh.x/wh.y*1.1))*sp+hair/U; if(abs(q.x)>w*2.3) discard; float x=q.x/w; float slow=t*.10; vec2 s=vec2(x*.62*(.5+h),h*1.25/(.35+.65*sp)-slow); vec2 a=vec2(fb(s*1.1+vec2(0.,t*.03)),fb(s*1.1+vec2(5.2,1.3-t*.025))); vec2 b=vec2(fb(s*1.2+2.1*a+vec2(1.7,9.2)+t*.02),fb(s*1.2+2.1*a+vec2(8.3,2.8)-t*.018)); float n=fb(s*1.15+2.4*b); x+=((b.x-.5)*2.3+(a.y-.5)*1.1)*min(1.,h*4.)*sp; float ax=abs(x); float env=exp(-x*x*1.15);\n    float v1=1.-abs(2.*fract(n*2.2+a.x*.6)-1.); v1=smoothstep(.15,1.,v1); float sheet=pow(v1,2.2)*.62; float body=smoothstep(.25,.75,n)*.54; float rimm=exp(-pow((ax-1.05-.35*b.y)*5.,2.))*.34*min(1.,h*3.)*sp; float top=smoothstep(grow+.10,grow-.30,h+(b.y-.5)*.7); float den=(env*(body+sheet)+rimm)*top; den*=mix(1.,1.7,smoothstep(.30,.0,h)); den*=mix(1.,.72,smoothstep(.2,.9,h)*sp); float solid=smoothstep(.16,.0,sp); den=mix(den,env*1.4*top,solid); den=clamp(den,0.,1.); vec3 c=mix(vec3(.36,.012,.022),vec3(.62,.045,.045),smoothstep(.04,.45,den)); c=mix(c,vec3(.90,.19,.15),smoothstep(.45,1.,den)*.85); c=mix(c,vec3(.831,.165,.118),solid); gl_FragColor=vec4(c,den*al); }"
}));

os.frustumCulled = !1;

os.visible = !1;

os.renderOrder = -5;

hn.add(os);

var bd = () => he.slim ? 6.5 : 11;

// The arrow is handed over as a pose (see pose.js): it leaves the tunnel from wherever it is there, and ends in the button in the footer.
// one smooth curve, held at the dots. Each stretch between two dots is a string of its own: only the one from the last dot to the
// arrow is moving, and the one it has just left rings out by itself (rung)
var snags = 0; // the first time down the page is silent
var stops = [], gx0 = 0, held0 = 0, loose = 0, tipAt = 0, rung = { a: 0, b: 0, amp: 0 }, lean = 0;
// what is left of the tunnel's dots: they thin out over the first section. u is how far down, z how near
var dust = Array.from({ length: 240 }, (_, k) => { let r = m => (m = Math.sin(m * (k + 1)) * 43758.5453) - Math.floor(m); return { x: r(12.9), u: r(78.2) ** 1.5, z: r(37.7), red: k % 19 === 0 }; });
var wave = (i, a, b, amp) => amp < .05 || i <= a || i >= b ? 0 : amp * Math.sin(.045 * (i - a) + 4 * he.t) * Math.sin(Math.PI * (i - a) / (b - a));
al.mod = (i, p) => {
    p[0] += wave(i, held0, tipAt, loose) + wave(i, rung.a, rung.b, rung.amp);
    return p;
};
var plug = xe("#plug"), plugIn, plugBox, seat = 0, red = 0, flyEl = xe("#fly"), copyEl = xe(".copy"), qa = new sn, ca = new N, ink = new Gt, hex = c => [ 1, 3, 5 ].map(k => parseInt(c.slice(k, k + 2), 16) / 255);
var lift = on => {
    let w = flyEl.contentWindow;
    if (window.stashLift === on || !w?.__pose) return;
    window.stashLift = w.__lift = on, Hs.classList.toggle("lift", on), w.document.documentElement.classList.toggle("lift", on);
};
// move the arrow k of the way from where it is to pose p
var toward = (p, k, i, t, side) => {
    be = ot(be, p.B, k);
    let c = Ui.position.add(ca.set(0, -3 * Ui.scale.x, 0).applyQuaternion(Ae.quaternion));
    c.set(ot(c.x, p.x - i / 2, side), ot(c.y, t / 2 - p.y, k), ot(c.z, 0, k));
    Ui.scale.setScalar(ot(Ui.scale.x, p.S, i < 1000 ? side : k)), Ae.quaternion.slerp(qa.fromArray(p.q), k);
    Ui.position.sub(ca.set(0, -3 * Ui.scale.x, 0).applyQuaternion(Ae.quaternion)), Ae.position.set(0, -3, 0).applyQuaternion(Ae.quaternion);
};

var Vn = new se, qc = new se, Hn = new N, ns = new N, si = new sn, hl = new sn, ul = new N(0, 1, 0), Gn = (new N(1, 1, 1), 
(i, t, e) => {
    void 0 !== Gr[i] ? (t && !Gr[i] && e(), Gr[i] = t) : Gr[i] = t;
});

K.run(function E_() {
    let {W: i, H: t, slim: e} = he;
    !function() {
        let {W: i, H: t} = he;
        He.setPixelRatio(Math.min(devicePixelRatio || 1, 2)), He.setSize(i, t, !1), 
        dl.style.width = i + "px", dl.style.height = t + "px", be = 1.55 * t, rs.aspect = i / t, 
        rs.fov = 2 * Math.atan(t / 2 / be) * 57.29578, rs.position.z = be, rs.updateProjectionMatrix(), 
        ss.width = i / 2, ss.height = t / 2, ss.style.width = i + "px", ss.style.height = t + "px";
    }();
    fd();
    // down the margin from the top, then dot to dot: it leans out into the margin between them and changes sides in the gap
    let secs = Bi(".sec").map(zc), one = zc(xe("#one")), gx = secs[0].x + .5, far = secs[0].x + secs[0].w - .5;
    let under = he.pin + one.y + one.h + 5 - Math.min(he.y, he.pin); // the words are held still for the first he.pin of scrolling
    let B = Math.min(16, .38 * gx), side = a => a.closest(".flip") ? 1 : -1;
    gx0 = gx - B;
    let s = [ { x: gx0, y: 0, s: 0 }, { x: gx0, y: under, s: .9 * he.pin } ];
    stops = Bi(".stitch").map((a, k, all) => {
        let l = zc(a), z = side(a), x = z > 0 ? far : gx, y = l.y + l.h / 2, o = { el: a, x, y, s: y - .5 * t, node: 1 }, top = secs[k].y;
        if (k) {
            let v = side(all[k - 1]), u = v > 0 ? far : gx, low = secs[k - 1].y + secs[k - 1].h;
            s.push({ x: u + v * B, y: ot(s.at(-1).y, low, .6) }, { x: u + .5 * v * B, y: low, s: low - .58 * t }, { x: x + .5 * z * B, y: top, s: top - .42 * t });
        } else s.push({ x: x + .7 * z * B, y: top, s: he.pin + .5 * t });
        s.push(o);
        return o;
    });
    // down beside the big word, then into the button from its left
    let f = zc(xe("#end")), b = zc(plug), end = f.y + f.h - t, r = document.createRange(), foot = secs.at(-1);
    r.selectNodeContents(xe(".giant"));
    let wx = Math.max(15, Math.min(gx - 14, r.getBoundingClientRect().left - 24)), low = foot.y + foot.h;
    plugBox = b, plugIn = { x: b.x, y: b.y + b.h / 2 };
    s.push({ x: gx - B, y: low, s: low - .5 * t }, { x: wx, y: f.y + 8, s: f.y - .42 * t }, { x: wx, y: b.y - 80, s: end - .14 * t });
    // two squares of the shaft stay outside, like a plug in its socket
    s.push({ x: plugIn.x - 2.2 * bd(), y: plugIn.y, s: end - .03 * t, node: 1 });
    // the arrow must reach each point no later than the next one, however tall the screen is
    for (let j = s.length - 2, next = s.at(-1).s; j >= 0; j--) s[j].s !== undefined && (next = s[j].s = Math.min(s[j].s, next - .03 * t));
    p_(s);
}, () => {
    let {W: i, H: t, t: e, slim: n} = he, r = (he.y - he.pin) / t;
    P = Zc && !ln ? ot(P, r, 1 - Math.exp(10 * -he.dt)) : r, Zc = !0;
    let a = fd(), o = bd(), l = ln ? 0 : e, near = G(P, .02, .55);
    lift(!ln && P > .002);
    let from = window.stashLift && P < .5 ? flyEl.contentWindow.__pose() : null, held = 1 - G(P, .06, .42);
    // out of the tunnel it only ever shrinks, straight to the size it has on the thread
    let y = al.tip, end = al.n - 1, near1 = end - 15; // 15 steps of 4px: the tip is just outside the socket
    // it stops there, hangs a moment, then the button pulls it in; scrolling back up lets it go
    seat = ln ? .4 : Math.min(.4, Math.max(0, seat + he.dt * (y > end - 6 ? 1 : -2.5)));
    Gn("plug", seat > .3, () => window.SND?.snap());
    if (y > 0) y = ot(Math.min(y, near1 + .35 * Math.sin(9 * e)), end, G(seat, .3, .4) ** 2);
    let S = ot(a.size, o, near), T = .055 * t * near, R = ot(a.y, .43 * t, near), b = i / 2, d = R - 3 * S, E = .52 + (ln ? 0 : .09 * Math.sin(.8 * e)), O = ot(.3, .16, near) + .04 * Math.sin(.6 * l), D = 0;
    ce((P - .88) / .36);
    if (y > 0) {
        let C = ni(y);
        b = C[0], d = C[1];
        E += .4 * Math.sin(.004 * y), E = ot(E, 2 * Math.PI * Math.round(E / 2 / Math.PI) + .2, G(y, al.n - 60, al.n - 20)); // flat side to you, and square to the button, as it goes in
        // it points the way the thread runs, and square into the button at the end
        let q = ni(Math.max(0, y - 16));
        lean = ot(lean, y > 4 ? Math.atan2(b - q[0], d - q[1]) : 0, 1 - Math.exp(-10 * he.dt));
        D = ot(lean, Math.PI / 2, G(y, al.n - 30, al.n - 3));
    } else lean = 0;
    let last = stops.findLastIndex(c => y >= c.i), from0 = last < 0 ? 0 : stops[last].i;
    if (from0 > held0 && !ln) rung = { a: held0, b: from0, amp: loose }, loose = 0;
    held0 = from0, tipAt = y, rung.amp *= Math.exp(-3.5 * he.dt);
    loose = ln || from ? 0 : ot(loose, Math.min(3, Math.abs(he.vel) * .004), 1 - Math.exp(-5 * he.dt));
    for (let c of stops) c.el.classList.toggle("on", y >= c.i);
    Ws.visible = Xr.visible = Fi.visible = qr.visible = Oi.visible = xi.visible = qs.visible = Hc.visible = An.visible = vi.visible = Xc.visible = os.visible = !1, 
    nn.uCut.value = 99, Ui.visible = !0;
    nn.uDir.value = 1, nn.uY.value = -3.4, nn.uHot.value = 0; // lines all the way, as in the tunnel
    nn.uSoft.value = 0;
    xe(".copy");
    be = 1.55 * t;
    let le = ln ? 0 : 0 * Math.cos(26 * (e - -9)) * Math.exp(5 * -(e - -9)), pe = 1 - T / be;
    d += .7 * le * (y > 0 ? .2 : 1), Ui.position.set((b - i / 2) * pe, -(d - t / 2) * pe, T), 
    Ui.scale.set(1 * S, 1 * S, 1 * S), Ui.rotation.set(0, 0, D), si.setFromAxisAngle(Hn.set(1, 0, 0), O).multiply(hl.setFromAxisAngle(ul, E)), 
    Ui.rotation.set(0, 0, 0), Ae.quaternion.setFromAxisAngle(Hn.set(0, 0, 1), D).multiply(si), Ae.position.set(0, -3, 0).applyQuaternion(Ae.quaternion);
    let light = Hs.classList.contains("light"), base = light ? "#111110" : is;
    nn.uF.value = light ? hex("#F3F1EC") : [ .043, .043, .047 ], nn.uS.value = light ? hex("#d3d0c6") : [ .17, .17, .18 ];
    if (from) {
        toward(from, held, i, t, 1 - G(P, 0, .26)); // aside first, so it never hangs over the words for long
        ink.set(from.l);
        let k = held * held, dye = (a, b) => hex(b).map((v, j) => ot(a[j], v, k));
        nn.uF.value = dye(nn.uF.value, from.f), nn.uS.value = dye(nn.uS.value, from.s);
        Vs.set(base).lerp(ink, k);
    } else Vs.set(base);
    if (P < 1.9) {
        let c = K.b, show = .6 * G(P, .04, .4);
        for (let m of dust) {
            let Y = (.42 + 1.25 * m.u) * t - P * t * (.85 + .3 * m.z) + (ln ? 0 : 5 * Math.sin(.3 * e + 40 * m.x)), w = 1 + 1.6 * m.z;
            if (Y < -4 || Y > t) continue;
            c.globalAlpha = show * (1 - m.u) * (.35 + .65 * m.z), c.fillStyle = m.red ? Be : base, c.fillRect(m.x * i, Y, w, w);
        }
        c.globalAlpha = 1;
    }
    copyEl.style.opacity = from && flyEl.contentDocument.documentElement.classList.contains("blitz") ? 0 : 1;
    // the red runs out of the words and becomes the thread
    let out = ln ? 0 : ce((P - .1) / .26);
    xe("#one").style.setProperty("--u", 100 * out + "%"), Gn("snag", out > 0, () => snags++ && K.note(560, 60));
    // the part of the arrow that is past the button's edge is inside it
    let going = y > al.n - 40, px = plugIn.x;
    dl.style.clipPath = !going ? "" : `polygon(0 0,${px}px 0,${px}px ${t}px,0 ${t}px)`;
    plug.classList.toggle("in", y > al.n - 2);
    // the red spreads from the socket in squares of the arrow's size
    let was = red;
    red = ln ? .8 : Math.min(.8, Math.max(0, red + he.dt * (y > al.n - 2 ? 1 : -2)));
    if (red !== was) {
        let { w, h } = plugBox, d = "";
        for (let X = 0, k = 0; X < w; X += 11) for (let Y = 0; Y < h; Y += 11, k++) {
            let r = Math.sin(127.1 * k) * 43758.5453, far = Math.hypot(X, Y - 16);
            if (red > far / w * .5 + (r - Math.floor(r)) * .22) d += `M${X} ${Y}h11.2v11.2h-11.2z`;
        }
        plug.children[1].style.clipPath = `path("${d || "M0 0"}")`;
    }
    rs.position.z = be, rs.fov = 2 * Math.atan(t / 2 / be) * 57.29578, rs.updateProjectionMatrix();
    let seen = C => (C = 1 - C.z / be, [ i / 2 + Ui.position.x / C, t / 2 - Ui.position.y / C ]);
    if (from) [ b, d ] = seen(Ui.position);
    window.stashTip = [ i / 2 + (Ui.position.x + Ae.position.x * Ui.scale.x) / pe, t / 2 - (Ui.position.y + Ae.position.y * Ui.scale.x) / pe, Ui.scale.x ];
    Je.forEach((C, F) => {
        let L = C.thin ? .011 : Math.max(.029, .8 / Ui.scale.x); // never thinner than a line can be seen
        Hn.copy(C.m), si.copy(C.q);
        let Z = C.thin ? Wr : Vs;
        L *= ce(3 * (C.m.y - nn.uY.value) + .5);
        yn.setMatrixAt(F, Vn.compose(Hn, si, ns.set(L, L > 1e-4 ? 1.03 : 0, L))), yn.setColorAt(F, Z);
    }), yn.instanceMatrix.needsUpdate = !0, yn.instanceColor.needsUpdate = !0;
    if (Fi.visible) {
        let C = [ new N(0, 3.6, 0), ...pd.map(j => ol[j].userData.c.clone().addScaledVector(ol[j].userData.o, 0)) ], F = (n ? 1.1 : 1.35) / S, L = C.length - 1;
        for (let j = 0; j <= L; j++) {
            let Z = ce(0 * L - j);
            if (j === L || Z <= 0) {
                Fi.setMatrixAt(j, Vn.makeScale(0, 0, 0));
                continue;
            }
            let W = C[j], v = C[j + 1], x = Hn.copy(v).sub(W), A = x.length() * Z;
            si.setFromUnitVectors(ul, x.normalize()), Fi.setMatrixAt(j, Vn.compose(ns.copy(W).addScaledVector(x, A / 2), si, new N(F, A, F)));
        }
        Fi.instanceMatrix.needsUpdate = !0;
    }
    if (Oi.visible) {
        Ae.updateWorldMatrix(!0, !1);
        let C = Oi.material.uniforms, F = He.getPixelRatio();
        C.inv.value.copy(Ae.matrixWorld).invert(), C.inv.value.multiply(Vn.makeScale(1 / F, 1 / F, 1)), 
        C.uR.value.set(i * F, t * F), C.uC.value = be, C.px.value = 1 / S, C.rot.value.setFromMatrix4(qc.makeRotationFromQuaternion(Ae.quaternion));
    }
    if (vi.visible) {
        Ae.updateWorldMatrix(!0, !1);
        let C = vi.material.uniforms, F = He.getPixelRatio();
        C.inv.value.copy(Ae.matrixWorld).invert(), C.inv.value.multiply(Vn.makeScale(1 / F, 1 / F, 1)), 
        C.uR.value.set(i * F, t * F), C.uC.value = be, C.px.value = 1 / S, C.rot.value.setFromMatrix4(qc.makeRotationFromQuaternion(Ae.quaternion));
    }
    ks.flush(), jc.intensity = 2.2;
    He.render(hn, rs);
    vn.setTransform(.5, 0, 0, .5, 0, 0), vn.clearRect(0, 0, i, t);
    let Te = G(T / t, .01, .12);
    G(0);
    if (ss.style.filter = `blur(${(7 + .13 * T).toFixed(1)}px)`, 
    ss.style.opacity = .55 * (1 - G(y, al.n - 40, al.n - 10)), Te > .01) {
        let C = G(0, .12, .6);
        vn.fillStyle = vn.strokeStyle = `rgba(${0 | ot(4, 212, C)},${0 | ot(4, 42, C)},${0 | ot(5, 30, C)},${ot(.86 * Te, 1, C)})`;
        let F = .3, L = .42, j = Z => [ i / 2 + Z.x + Z.z * F, t / 2 - Z.y + Z.z * L ];
        for (let Z of ol) {
            Z.updateWorldMatrix(!0, !1);
            let W = Z.userData.c, v = [];
            for (let A = 0; A < 8; A++) v.push(j(Hn.set(W.x + (1 & A ? .5 : -.5), W.y + (2 & A ? .5 : -.5), 4 & A ? .5 : -.5).applyMatrix4(Z.matrixWorld)));
            v.sort((A, H) => A[0] - H[0] || A[1] - H[1]);
            let x = A => {
                let H = [];
                for (let q of A) {
                    for (;H.length > 1 && (H.at(-1)[0] - H.at(-2)[0]) * (q[1] - H.at(-2)[1]) - (H.at(-1)[1] - H.at(-2)[1]) * (q[0] - H.at(-2)[0]) <= 0; ) H.pop();
                    H.push(q);
                }
                return H.pop(), H;
            };
            vn.beginPath(), [ ...x(v), ...x(v.reverse()) ].forEach((A, H) => H ? vn.lineTo(A[0], A[1]) : vn.moveTo(A[0], A[1])), 
            vn.fill();
        }
    }
    let Ke = 2;
    ct.lineCap = ct.lineJoin = "round", ct.strokeStyle = Be, ct.lineWidth = Ke;
    if (from && out > 0) {
        // unpicked letter by letter: the loose end runs up and down the edge of what is still red, and once the last one is out it is reeled in
        let C = xe("#one").getBoundingClientRect(), slack = (1 - G(P, .36, .5)) * t, away = G(P, .36, .46), sway = .35 * Math.sin(2.2 * e);
        let X = ot(C.left + C.width * out, gx0, away), Y = ot(C.top + C.height * (.55 + (out < 1 ? .26 * Math.sin(52 * out) : 0)), -20, G(P, .42, .5));
        // along the letters it has already left, then down: clear of the slogan and the button
        ct.beginPath(), ct.moveTo(X, Y), ct.bezierCurveTo(ot(X, Math.min(C.left, b + .5 * C.width), 1 - away), Y + (.03 + .02 * sway) * slack, b - .03 * slack * (1 + .4 * sway), Math.min(d - .12 * slack, ot(Y + .02 * slack, d, away)), b, d), ct.stroke();
    } else if (y > 0 && !from) K.stroke(ct, 0, y, { w: Ke, step: 1 });
});


(() => {
    ri.color.set("#dadde3"), ri.metalness = 1, ri.roughness = .24, ri.clearcoat = .5, 
    ri.clearcoatRoughness = .25, xe(".copy").style.opacity = "", xe(".copy h1").style.transform = "", 
    Bi(".copy p,.copy button").forEach(r => r.style.opacity = ""), xe("#one").style.opacity = "", 
    xe("#dot") && (xe("#dot").style.opacity = ""), xe("#back").style.filter = "";
    let e = xe("#dark");
    e && (e.style.opacity = 0), Hs.dataset.way = 5;
    "a" !== Hs.dataset.set && (Hs.dataset.set = "a", Zc && dispatchEvent(new Event("resize"))), 
    Hs.classList.remove("paper");
})();
