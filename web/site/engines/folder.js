// The folder in the footer. Recovered from the original bundle, so names are short.
import { WebGLRenderer as to, ACESFilmicToneMapping as Fs, Scene as Oi, PMREMGenerator as Ji, Mesh as Se, BoxGeometry as qn, MeshBasicMaterial as $e, BackSide as Ie, PlaneGeometry as on, Color as jt, DirectionalLight as Ds, AmbientLight as Ns, PerspectiveCamera as Oe, Shape as ki, MeshPhysicalMaterial as Hi, Group as an, ExtrudeGeometry as Vi, CanvasTexture as Xn, SRGBColorSpace as we, CylinderGeometry as ys, LinearFilter as Ce, Vector3 as F, MathUtils as Ja } from "three";
var Bl = window.STASH, v0 = Bl.RM, Fn = document.getElementById("stage"), gi = document.getElementById("now"), tu = document.getElementById("count"), jn = () => innerWidth < 720, qe;
try {
  qe = new to({ antialias: true, alpha: true, powerPreference: "high-performance" });
} catch {
  qe = null;
}
!qe || !qe.capabilities.isWebGL2 ? document.documentElement.classList.add("nogl") : y0();
function y0() {
  qe.setPixelRatio(Math.min(devicePixelRatio, jn() ? 2 : 1.75)), qe.setClearColor(0, 0), qe.toneMapping = Fs, qe.toneMappingExposure = 1.05, Fn.appendChild(qe.domElement), qe.domElement.setAttribute("aria-hidden", "true");
  let i = new Oi(), t = new Ji(qe);
  {
    let K = new Oi();
    K.add(new Se(new qn(30, 30, 30), new $e({ color: 2763046, side: Ie })));
    let tt = (E, ot, at, St, L, Kt, It, Ft) => {
      let S = new Se(new on(E, ot), new $e({ color: new jt(Ft, Ft, Ft * 0.98), side: 2 }));
      S.position.set(at, St, L), S.rotation.set(It, Kt, 0), K.add(S);
    };
    tt(12, 5, -6, 9, 6, 0.6, -1, 6), tt(22, 2.6, 0, 4.6, 15, Math.PI, 0.15, 2.4), tt(1.4, 14, 10, 1, 3, -1.3, 0, 4.5), tt(16, 1.2, 0, -2, 12, 0, 0.2, 1.6), i.environment = t.fromScene(K, 0.02).texture;
  }
  let e = new Ds(16777215, 0.6);
  e.position.set(-4, 6, 5), i.add(e), i.add(new Ns(16777215, 0.25));
  let n = new Oe(30, 1, 0.1, 100), s = 3.2, r = 2.3, a = 0.16, o = 1.25, l = 0.3, c = 0.07;
  function h(K, tt, E, ot) {
    let at = new ki(), St = -K / 2, L = -tt / 2;
    if (at.moveTo(St + E, L), at.lineTo(St + K - E, L), at.quadraticCurveTo(St + K, L, St + K, L + E), at.lineTo(St + K, L + tt - E), at.quadraticCurveTo(St + K, L + tt, St + K - E, L + tt), ot) {
      let Kt = St + o;
      at.lineTo(Kt + 0.22, L + tt), at.quadraticCurveTo(Kt + 0.08, L + tt, Kt, L + tt + l * 0.6), at.quadraticCurveTo(Kt - 0.06, L + tt + l, Kt - 0.2, L + tt + l), at.lineTo(St + E, L + tt + l), at.quadraticCurveTo(St, L + tt + l, St, L + tt + l - E);
    } else at.lineTo(St + E, L + tt), at.quadraticCurveTo(St, L + tt, St, L + tt - E);
    return at.lineTo(St, L + E), at.quadraticCurveTo(St, L, St + E, L), at;
  }
  let d = { depth: c, bevelEnabled: true, bevelThickness: 0.025, bevelSize: 0.025, bevelSegments: 4, curveSegments: 14 }, u = new Hi({ color: 855568, roughness: 0.5, metalness: 0, clearcoat: 1, clearcoatRoughness: 0.16, envMapIntensity: 1 }), p = new Hi({ color: 1579292, roughness: 0.42, metalness: 0, clearcoat: 1, clearcoatRoughness: 0.08, envMapIntensity: 1 }), _ = new an();
  i.add(_);
  let M = new Se(new Vi(h(s, r, a, true), d), u);
  M.position.z = -0.22, _.add(M);
  let m = new an();
  _.add(m);
  let g = new an();
  g.position.set(0, -r / 2, 0.2), _.add(g);
  let A = r - 0.32, w = new Se(new Vi(h(s + 0.02, A, a, false), d), p);
  w.position.set(0, A / 2, 0), g.add(w);
  {
    let K = document.createElement("canvas");
    K.width = 512, K.height = 360;
    let tt = K.getContext("2d"), E = tt.createLinearGradient(0, 0, 0, 360);
    E.addColorStop(0, "rgba(255,255,255,.16)"), E.addColorStop(0.05, "rgba(255,255,255,.07)"), E.addColorStop(0.42, "rgba(255,255,255,0)"), tt.fillStyle = E, tt.fillRect(0, 0, 512, 360), E = tt.createLinearGradient(60, 0, 330, 360), E.addColorStop(0.35, "rgba(255,255,255,0)"), E.addColorStop(0.5, "rgba(255,255,255,.07)"), E.addColorStop(0.62, "rgba(255,255,255,0)"), tt.fillStyle = E, tt.fillRect(0, 0, 512, 360), tt.fillStyle = "rgba(255,255,255,.35)", tt.fillRect(14, 1, 484, 2);
    let ot = new Xn(K);
    ot.colorSpace = we;
    let at = new Se(new on(s - 0.1, A - 0.1), new $e({ map: ot, transparent: true, depthWrite: false, toneMapped: false }));
    at.position.z = c + 0.03, w.add(at);
  }
  let T = new ys(0.045, 0.045, 0.03, 20);
  T.rotateX(Math.PI / 2);
  let C = new $e({ color: 10481892, toneMapped: false });
  for (let [K, tt] of Bl.ARW) {
    let E = new Se(T, C);
    E.position.set(s / 2 - 0.62 + K * 0.12, A / 2 - 0.42 - tt * 0.12, c + 0.04), w.add(E);
  }
  let b = document.createElement("canvas");
  b.width = b.height = 128;
  {
    let K = b.getContext("2d"), tt = K.createRadialGradient(64, 64, 0, 64, 64, 64);
    tt.addColorStop(0, "rgba(20,18,14,.5)"), tt.addColorStop(0.55, "rgba(20,18,14,.16)"), tt.addColorStop(1, "rgba(20,18,14,0)"), K.fillStyle = tt, K.fillRect(0, 0, 128, 128);
  }
  let f = new Se(new on(6.2, 1.6), new $e({ map: new Xn(b), transparent: true, depthWrite: false, toneMapped: false }));
  f.rotation.x = -Math.PI / 2, i.add(f);
  let y = [{ k: "video", site: "youtube.com", w: 1.5, h: 0.85, img: "ocean", dur: "3:42", folder: "YouTube" }, { k: "photo", site: "pinterest.com", w: 0.9, h: 1.18, img: "forest", folder: "Pinterest" }, { k: "post", site: "x.com", w: 1.05, h: 1.12, img: "ink", folder: "X" }, { k: "audio", site: "soundcloud.com", w: 1, h: 1, img: "aurora", folder: "Music" }, { k: "gif", site: "giphy.com", w: 0.95, h: 0.95, img: "bokeh", folder: "GIFs" }, { k: "video", site: "reddit.com", w: 1.5, h: 0.85, img: "lagoon", dur: "0:58", folder: "Reddit" }, { k: "photo", site: "instagram.com", w: 0.92, h: 1.15, img: "glass", folder: "Instagram" }, { k: "audio", site: "bandcamp.com", w: 1, h: 1, img: "ink", folder: "Music" }, { k: "video", site: "vimeo.com", w: 1.5, h: 0.85, img: "aurora", dur: "12:05", folder: "Vimeo" }, { k: "video", site: "tiktok.com", w: 0.8, h: 1.4, img: "glass", dur: "0:21", folder: "TikTok" }, { k: "photo", site: "tumblr.com", w: 0.9, h: 1.18, img: "bokeh", folder: "Tumblr" }, { k: "post", site: "bsky.app", w: 1.05, h: 1.12, img: "lagoon", folder: "Bluesky" }], U = {}, R = (K) => U[K] || (U[K] = new Promise((tt) => {
    let E = new Image();
    E.onload = () => tt(E), E.onerror = () => tt(null), E.src = "img/" + K + ".webp";
  }));
  function N(K, tt, E, ot, at, St) {
    if (!tt) {
      K.fillStyle = "#bbb", K.fillRect(E, ot, at, St);
      return;
    }
    let L = Math.max(at / tt.width, St / tt.height), Kt = tt.width * L, It = tt.height * L;
    K.drawImage(tt, E + (at - Kt) / 2, ot + (St - It) / 2, Kt, It);
  }
  async function k(K) {
    let tt = await R(K.img), E = 220, ot = Math.round(K.w * E), at = Math.round(K.h * E), St = document.createElement("canvas");
    St.width = ot * 2, St.height = at * 2;
    let L = St.getContext("2d");
    L.scale(2, 2);
    let Kt = '500 9.5px "Azeret Mono",monospace';
    if (L.save(), L.beginPath(), L.roundRect(0, 0, ot, at, 10), L.clip(), K.k === "post") L.fillStyle = "#fbfaf7", L.fillRect(0, 0, ot, at), L.fillStyle = "#d8d5cd", L.beginPath(), L.arc(20, 20, 9, 0, 7), L.fill(), L.fillStyle = "#111", L.font = "650 11px Archivo,sans-serif", L.fillText("someone", 35, 18), L.fillStyle = "#8b877e", L.font = Kt, L.fillText("@" + K.site, 35, 30), L.fillStyle = "#2a2925", L.fillRect(12, 44, ot - 30, 4), L.fillRect(12, 54, ot - 70, 4), L.save(), L.beginPath(), L.roundRect(12, 68, ot - 24, at - 80, 7), L.clip(), N(L, tt, 12, 68, ot - 24, at - 80), L.restore();
    else {
      N(L, tt, 0, 0, ot, at);
      let Ft = L.createLinearGradient(0, at * 0.5, 0, at);
      if (Ft.addColorStop(0, "#0000"), Ft.addColorStop(1, "#0008"), L.fillStyle = Ft, L.fillRect(0, 0, ot, at), K.k === "video" && (L.fillStyle = "#fffffff2", L.beginPath(), L.arc(ot / 2, at / 2, 16, 0, 7), L.fill(), L.fillStyle = "#111", L.beginPath(), L.moveTo(ot / 2 - 4, at / 2 - 7), L.lineTo(ot / 2 + 8, at / 2), L.lineTo(ot / 2 - 4, at / 2 + 7), L.fill(), L.fillStyle = "#000a", L.beginPath(), L.roundRect(ot - 42, at - 24, 34, 15, 4), L.fill(), L.fillStyle = "#fff", L.font = Kt, L.fillText(K.dur, ot - 38, at - 13)), K.k === "audio") {
        L.fillStyle = "#fff";
        for (let x = 0; x < 30; x++) {
          let it = (0.25 + 0.75 * Math.abs(Math.sin(x * 1.7) * Math.cos(x * 0.37))) * 30;
          L.fillRect(14 + x * ((ot - 28) / 30), at - 20 - it, (ot - 28) / 30 - 2, it);
        }
      }
      K.k === "gif" && (L.fillStyle = "#fff", L.beginPath(), L.roundRect(ot - 40, 10, 30, 16, 4), L.fill(), L.fillStyle = "#111", L.font = '700 9.5px "Azeret Mono",monospace', L.fillText("GIF", ot - 35, 21.5)), L.font = Kt;
      let S = L.measureText(K.site).width;
      L.fillStyle = "#f4f2ecf0", L.beginPath(), L.roundRect(8, 8, S + 14, 17, 5), L.fill(), L.fillStyle = "#111", L.fillText(K.site, 15, 20);
    }
    L.restore(), L.strokeStyle = "#0000001a", L.lineWidth = 1, L.beginPath(), L.roundRect(0.5, 0.5, ot - 1, at - 1, 10), L.stroke();
    let It = new Xn(St);
    return It.colorSpace = we, It.minFilter = Ce, It.generateMipmaps = false, It.anisotropy = 4, It;
  }
  async function D() {
    let K = [["ocean", 0.2, -0.02, 0.92], ["forest", -0.6, 0.06, 0.96], ["aurora", 0.85, -0.06, 0.9], ["glass", -1.05, 0.02, 0.88]];
    for (let [tt, E, ot, at] of K) {
      let St = await R(tt), L = document.createElement("canvas");
      L.width = 240, L.height = 320;
      let Kt = L.getContext("2d");
      Kt.beginPath(), Kt.roundRect(0, 0, 240, 320, 14), Kt.clip(), N(Kt, St, 0, 0, 240, 320);
      let It = new Xn(L);
      It.colorSpace = we;
      let Ft = new Se(new on(1.2 * at, 1.6 * at), new $e({ map: It, transparent: true, toneMapped: false }));
      Ft.position.set(E, r / 2 - 0.8 * at + 0.02, -0.1 + m.children.length * 0.05), Ft.rotation.z = ot, m.add(Ft);
    }
  }
  let O = [], H = jn() ? 7 : 9, q = 0, V = () => jn() ? { rx: 2.35, rz: 1.5, y: 0.35, tilt: 0.16 } : { rx: 5.5, rz: 2.4, y: 0.3, tilt: 0.15 };
  async function et() {
    await document.fonts.ready, await D();
    for (let K = 0; K < H; K++) {
      let tt = y[K % y.length], E = new Se(new on(tt.w, tt.h), new $e({ map: await k(tt), transparent: true, toneMapped: false, side: 2, opacity: 1 }));
      i.add(E), O.push({ m: E, K: tt, a: K / H * Math.PI * 2, state: "orbit", t: 0, fade: 1 });
    }
  }
  let X = 0;
  function nt(K, tt, E) {
    return E.set(Math.cos(K) * tt.rx, tt.y + Math.sin(K) * tt.rz * Math.sin(tt.tilt) * 2.2, Math.sin(K) * tt.rz);
  }
  let ut = new F(), Et = new F(), Ht = new F(), Y = new F(), pt = null, Rt = 0, Bt = 1.2;
  function yt(K) {
    let tt = null, E = 9;
    for (let ot of O) {
      if (ot.state !== "orbit" || ot.fade < 1) continue;
      let at = ((ot.a + q) % (Math.PI * 2) + Math.PI * 2) % (Math.PI * 2), St = Math.abs(at - Math.PI * 1.5);
      St < E && (E = St, tt = ot);
    }
    tt && (tt.state = "fly", tt.t = 0, tt.from = tt.m.position.clone(), tt.rot = tt.m.rotation.clone(), pt = tt);
  }
  function kt(K) {
    X++, tu && (tu.textContent = X), gi && (gi.innerHTML = `<b>${K.K.k}</b> from ${K.K.site} <span>\u2192 Vault/${K.K.folder}</span>`, gi.classList.remove("pop"), gi.offsetWidth, gi.classList.add("pop"));
  }
  let le = 0, zt = 0, Jt = false, ie = 0, j = 0;
  Fn.addEventListener("pointerdown", (K) => {
    Jt = true, ie = K.clientX, Fn.setPointerCapture(K.pointerId);
  }), Fn.addEventListener("pointermove", (K) => {
    if (!Jt) return;
    let tt = K.clientX - ie;
    ie = K.clientX, zt = tt * 8e-3, le += zt;
  });
  let ht = () => {
    Jt = false;
  };
  Fn.addEventListener("pointerup", ht), Fn.addEventListener("pointercancel", ht), addEventListener("pointermove", (K) => {
    K.pointerType === "mouse" && (j = (K.clientY / innerHeight - 0.5) * 0.18);
  }, { passive: true });
  function lt() {
    let K = Fn.clientWidth, tt = Fn.clientHeight;
    qe.setSize(K, tt, false), n.aspect = K / tt;
    let E = K < 720;
    n.fov = E ? 38 : K / tt < 1.25 ? 36 : 28, n.position.set(0, E ? 0.9 : 0.7, E ? 14.5 : 13.6), n.lookAt(0, E ? -1.25 : -0.35, 0), n.updateProjectionMatrix();
    let ot = E ? 0.95 : 1;
    _.scale.setScalar(ot), f.scale.setScalar(ot), f.position.set(0, -(r / 2 + 0.55) * ot, 0), _.position.y = E ? -0.15 : 0;
  }
  addEventListener("resize", lt), lt();
  let Ct = false, dt = 0, Gt = 0;
  function Nt(K) {
    if (!Ct) return;
    requestAnimationFrame(Nt);
    let tt = Math.min((K - dt) / 1e3 || 0, 0.05);
    dt = K, Gt += tt, $t(tt);
  }
  function $t(K) {
    let tt = V();
    Jt || (zt *= 0.94, le += zt, le += (Math.sin(Gt * 0.35) * 0.22 - 0.18 - le) * 0.02), _.rotation.set(0.06 + Math.sin(Gt * 0.6) * 0.015 + j * 0.4, le, Math.sin(Gt * 0.45) * 0.015), _.position.y = (jn() ? -0.15 : 0) + Math.sin(Gt * 0.9) * 0.05, q += K * 0.16;
    for (let ot of O) if (ot.state === "orbit") {
      nt(ot.a + q, tt, ut), ot.m.position.copy(ut), ot.m.rotation.set(-0.05, Math.sin(ot.a + q) * 0 - (ot.a + q) % (Math.PI * 2) * 0 + -Math.cos(ot.a + q) * 0.45, Math.sin(ot.a * 3 + Gt * 0.5) * 0.06), ot.fade = Math.min(1, ot.fade + K * 0.8), ot.m.material.opacity = ot.fade;
      let at = 0.62 + 0.2 * (1 + Math.sin(ot.a + q)) / 2;
      ot.m.scale.setScalar(at * (jn() ? 0.78 : 1));
    } else if (ot.state === "fly") {
      ot.t += K / 1.25;
      let at = Math.min(ot.t, 1), St = at < 0.5 ? 2 * at * at : 1 - Math.pow(-2 * at + 2, 2) / 2;
      Et.copy(ot.from), Ht.set(ot.from.x * 0.35, jn() ? 3.6 : 3.3, 0.9), Y.set(_.position.x, _.position.y + 0.15, 0.05);
      let L = 1 - St;
      ot.m.position.set(L * L * Et.x + 2 * L * St * Ht.x + St * St * Y.x, L * L * Et.y + 2 * L * St * Ht.y + St * St * Y.y, L * L * Et.z + 2 * L * St * Ht.z + St * St * Y.z), ot.m.rotation.set(ot.rot.x * (1 - St), ot.rot.y * (1 - St) + le * St, ot.rot.z * (1 - St)), ot.m.scale.setScalar(Ja.lerp(ot.m.scale.x, 0.55 * (jn() ? 0.8 : 1), 0.08)), Rt = Math.max(Rt, Ja.smoothstep(at, 0.35, 0.75)), at > 0.9 && (ot.m.material.opacity = 1 - (at - 0.9) / 0.1), at >= 1 && (ot.state = "orbit", ot.fade = 0, ot.m.material.opacity = 0, ot.a = -q + Math.PI * 0.5, kt(ot), pt = null, Bt = Gt + (jn() ? 1.1 : 0.9));
    }
    !pt && Gt > Bt && yt(Gt), pt || (Rt = Math.max(0, Rt - K * 2.2));
    let E = 0.5 * Rt;
    g.rotation.x += (E - g.rotation.x) * (pt ? 0.2 : 0.14), qe.render(i, n);
  }
  et().then(() => {
    if (document.documentElement.classList.add("ready"), v0) {
      $t(0), g.rotation.x = 0.14;
      for (let K of O) K.fade = 1, K.m.material.opacity = 1;
      $t(0), gi && (gi.innerHTML = "<b>video</b> from youtube.com <span>\u2192 Vault/YouTube</span>");
      return;
    }
    Bl.whenVisible(Fn, () => {
      Ct || (Ct = true, dt = performance.now(), requestAnimationFrame(Nt));
    }, () => {
      Ct = false;
    });
  });
}
